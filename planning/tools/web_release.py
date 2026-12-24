"""FW-68.02. Bind Wrangler to the complete merge lane and a fresh publication build."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from time import monotonic

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_web_gates import ROOT, site_digest
from notebook_log import record_check

WEB = ROOT / "web"
REGISTRY = ROOT / "xtask/src/ci/registry.rs"


def required_checks():
    # Read the independent list used by the lane's own omission test.
    source = REGISTRY.read_text(encoding="utf-8")
    table = source.split("pub const EXPECTED: &[(Lane, &str)] = &[", 1)
    if len(table) != 2 or "];" not in table[1]:
        raise ValueError("missing required CI checks")
    names = set()
    for row in table[1].split("];", 1)[0].strip().splitlines():
        match = re.fullmatch(r'\s*\(Lane::(Merge|Nightly|Weekly), "([a-z0-9-]+)"\),', row)
        if not match:
            raise ValueError("unrecognized required CI check")
        if match[1] == "Merge":
            if match[2] in names:
                raise ValueError("duplicate required CI check")
            names.add(match[2])
    if "web-gates" not in names:
        raise ValueError("web-gates missing from merge lane")
    return names


def unique_object(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("repeated field in CI log")
    return result


def merge_site(lines, revision):
    rows = {}
    for line in lines:
        row = json.loads(line, object_pairs_hook=unique_object)
        stage = row["stage"]
        if not (stage.startswith("ci/") or stage == "FW-68.01/web-gates"):
            continue
        if stage in rows or row["git_rev"] != revision or row["outcome"] != "PASS":
            raise ValueError(f"duplicate, stale or unsuccessful CI stage {stage}")
        rows[stage] = row
    lane = rows["ci/lane/merge"]
    required = required_checks()
    if (lane["partial"] is not False or lane["failed"] != [] or lane["unavailable"] != []
            or sorted(lane["checks"]) != sorted(required)):
        raise ValueError("incomplete merge lane")
    for stage, row in rows.items():
        if stage.startswith("ci/") and row["run"] != lane["run"]:
            raise ValueError("mixed CI runs")
    for step in ("ci/merge/registry", "ci/merge/config", "ci/merge/arms/xtask"):
        if step not in rows:
            raise ValueError(f"missing {step}")
    for name in required:
        if rows[f"ci/registry/{name}"]["lane"] != "merge":
            raise ValueError(f"wrong lane for {name}")
        for direction in ("planted", "honest"):
            count, total = rows[f"ci/{name}"]["arms"][direction]
            reports = [r for s, r in rows.items()
                       if s.startswith(f"ci/{name}/") and s.endswith("/" + direction)]
            if (not reports or type(count) is not int or type(total) is not int
                    or count != len(reports) or total != count
                    or any(r["libtest"] != "ok" for r in reports)):
                raise ValueError(f"incomplete {direction} tests for {name}")
    web = rows["FW-68.01/web-gates"]["detail"]
    if (web["exit_code"] != 0 or web["caught"] != 4 or web["expected"] != 4
            or not isinstance(web["exit_codes"], dict)
            or any(type(code) is not int for code in web["exit_codes"].values())
            or web["exit_codes"] != dict(baseline=0, claims=1, language=1, priority=1, module=1)
            or not re.fullmatch("b3:[a-f0-9]{64}", web["site_digest"])):
        raise ValueError("missing site checks")
    return web["site_digest"]


def upload_command(expected, build, actual):
    lines = build.stdout.splitlines()
    if (build.returncode != 0 or expected != actual
            or lines.count("FW-68.02 publication build complete") != 1
            or sum(line.endswith("internal references and the exact Markdown download.") for line in lines) != 1
            or lines.count(f"FW-68.01 checked site {actual}") != 1):
        raise ValueError("publication build failed, skipped checks or differs from merge output")
    return ["wrangler", "deploy"]


def check_engine_fresh(root=ROOT, runner=subprocess.run):
    """Refuse deployment when the pinned WASM engine lags the Rust sources in `root` (fc-bd-001-9nll1)."""
    proc = runner(
        ["bun", "src/engine-pin.ts", "--require-fresh-source", "--root", str(root)],
        cwd=WEB,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        timeout=120,
    )
    if proc.returncode != 0:
        detail = (proc.stderr or "").strip() or (proc.stdout or "").strip() or f"exit {proc.returncode}"
        raise ValueError(f"WebAssembly engine preflight failed. {detail}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--deploy", action="store_true", help="upload after every check succeeds")
    args = parser.parse_args()
    start = monotonic()
    if "OUT_DIR" in os.environ:
        raise ValueError("Unset OUT_DIR for release. Wrangler publishes web/out.")
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    if os.environ.get("FCHEM_GIT_REV", revision) != revision:
        raise ValueError("release revision differs from HEAD")
    ledger = ROOT / "ledger/ci" / f"merge.{revision[:12]}.jsonl"
    sources = [REGISTRY, ledger, WEB / "package.json", WEB / "src/build.ts", WEB / "worker.js",
               WEB / "src/check.ts", WEB / "src/claims.ts", WEB / "src/claim-review.json",
               WEB / "src/engine-pin.ts", WEB / "src/check-wasm.ts", WEB / "src/wasm-source.ts",
               WEB / "src/wasm-manifest.json",
               WEB / "wrangler.jsonc", ROOT / "planning/tools/check_web_gates.py"]
    status = 1
    digest = None
    try:
        check_engine_fresh(ROOT)
        with ledger.open(encoding="utf-8") as rows:
            expected = merge_site(rows, revision)
        build = subprocess.run(["bun", "run", "build:release"], cwd=WEB, text=True,
                               stdout=subprocess.PIPE, timeout=600)
        print(build.stdout, end="")
        build.check_returncode()
        digest = site_digest(WEB / "out")
        command = upload_command(expected, build, digest)
        # Wrangler also reads two files outside the checked assets directory.
        subprocess.run(["git", "diff", "--quiet", revision, "--", "web/worker.js", "web/wrangler.jsonc"],
                       cwd=ROOT, check=True)
        status = 0
    finally:
        record_check(__file__, "FW-68.02", "release-check", start, status, sources,
                     arguments=sys.argv[1:], default_log=ROOT / "docs/delivery/FW-68/log.jsonl",
                     plan_bead="BD-001", revision=revision, site_digest=digest, checks=len(required_checks()))
    if args.deploy:
        subprocess.run(command, cwd=WEB, check=True)


if __name__ == "__main__":
    try:
        main()
    except (KeyError, TypeError, ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f"Publication stopped: {exc}")
