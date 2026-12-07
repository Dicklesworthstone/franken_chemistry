"""BD-003.04: verify workspace skeleton files, .gitignore non-weakening, and cargo metadata --no-deps receipt.

Usage: python3 -I planning/tools/verify_bd_003_04.py --out docs/delivery/BD-003.04
"""
import datetime
import json
import os
import subprocess
import sys
import time
import tomllib

T0 = time.monotonic()
BASE_COMMIT = "c36ad2feccc70961c1902d08f1004e2d20cfe02d"
EXPECTED_EXCLUDE = [
    "workers/fsim-worker",
    "adapters/mcp",
    "probes",
    "tests/admission-smoke",
    ".deps",
    "annex",
]


def opt(name):
    if name not in sys.argv:
        return None
    idx = sys.argv.index(name)
    return sys.argv[idx + 1] if idx + 1 < len(sys.argv) else None


def run(args, data=None):
    p = subprocess.run(
        args,
        input=data,
        capture_output=True,
        timeout=120,
        stdin=None if data is not None else subprocess.DEVNULL,
    )
    return p.returncode, p.stdout, p.stderr


def b3(data):
    rc, out_bytes, err_bytes = run(["b3sum", "--no-names"], data=data)
    if rc != 0:
        raise RuntimeError(f"b3sum failed (exit {rc}): {err_bytes.decode(errors='replace')}")
    return "b3:" + out_bytes.decode().strip()


out = opt("--out")
if not out:
    sys.exit(__doc__)
os.makedirs(out, exist_ok=True)
head = run(["git", "rev-parse", "HEAD"])[1].decode().strip()

gitignore_bytes = open(".gitignore", "rb").read()
cargo_toml_bytes = open("Cargo.toml", "rb").read()
toolchain_bytes = open("rust-toolchain.toml", "rb").read()
cargo_cfg_bytes = open(".cargo/config.toml", "rb").read()
lifts_bytes = open("registries/lifts.toml", "rb").read()

gitignore_lines = [l.strip() for l in gitignore_bytes.decode("utf-8").splitlines() if l.strip() and not l.strip().startswith("#")]
rc_base_gi, base_gi_bytes, _ = run(["git", "show", f"{BASE_COMMIT}:.gitignore"])
base_gi_lines = (
    [l.strip() for l in base_gi_bytes.decode("utf-8").splitlines() if l.strip() and not l.strip().startswith("#")]
    if rc_base_gi == 0
    else []
)
removed_gi = [l for l in base_gi_lines if l not in gitignore_lines]

cargo_doc = tomllib.loads(cargo_toml_bytes.decode("utf-8"))
ws = cargo_doc.get("workspace", {})
exclude = ws.get("exclude", [])
members = ws.get("members", [])

toolchain_doc = tomllib.loads(toolchain_bytes.decode("utf-8"))
tc = toolchain_doc.get("toolchain", {})

cfg_doc = tomllib.loads(cargo_cfg_bytes.decode("utf-8"))
build_jobs = cfg_doc.get("build", {}).get("jobs")
env_tbl = cfg_doc.get("env", {})

# Run cargo metadata --format-version 1 --no-deps through plain `cargo` (rch shim)
rc_which, which_out, _ = run(["which", "cargo"])
cargo_bin = which_out.decode("utf-8", errors="replace").strip()
t_meta = time.monotonic()
rc_meta, meta_stdout, meta_stderr = run(["cargo", "metadata", "--format-version", "1", "--no-deps"])
meta_elapsed_ms = round((time.monotonic() - t_meta) * 1000)

meta_path = os.path.join(out, "cargo_metadata_no_deps.json")
with open(meta_path, "wb") as f:
    f.write(meta_stdout)
meta_digest = b3(meta_stdout)

meta_ok = False
meta_pkg_count = 0
if rc_meta == 0:
    try:
        parsed = json.loads(meta_stdout.decode("utf-8"))
        meta_pkg_count = len(parsed.get("packages", []))
        meta_ok = meta_pkg_count == len(members) and len(members) > 0
    except Exception:
        meta_ok = False

checks = [
    (
        "skeleton/gitignore-out-of-git-stores",
        rc_base_gi == 0
        and all(req in gitignore_lines for req in ("/evidence/", "/quarantine/", "/cache/", "/.deps/", "/target/"))
        and len(removed_gi) == 0,
        {
            "base_commit_readable": rc_base_gi == 0,
            "required_present": all(req in gitignore_lines for req in ("/evidence/", "/quarantine/", "/cache/", "/.deps/", "/target/")),
            "covers_cache_upstream_and_raw_via": "/cache/",
            "removed_since_base": removed_gi,
        },
    ),
    (
        "skeleton/cargo-toml-exclude-exact",
        exclude == EXPECTED_EXCLUDE,
        {
            "expected_exclude": EXPECTED_EXCLUDE,
            "actual_exclude": exclude,
            "members_count": len(members),
            "deviation_note": "Plan-sanctioned (§44.1): members is no longer [] because xtask (BD-017) and the 12 M0 crates now exist; memberless-refusal receipts no longer apply.",
        },
    ),
    (
        "skeleton/rust-toolchain-pin",
        tc.get("channel") == "nightly-2026-08-31"
        and "rustfmt" in tc.get("components", [])
        and "clippy" in tc.get("components", []),
        {"channel": tc.get("channel"), "components": tc.get("components")},
    ),
    (
        "skeleton/cargo-config-cooperative-controls",
        build_jobs == 8 and env_tbl.get("RAYON_NUM_THREADS") == "8" and "fs-la" not in cargo_cfg_bytes.decode("utf-8"),
        {
            "jobs": build_jobs,
            "RAYON_NUM_THREADS": env_tbl.get("RAYON_NUM_THREADS"),
            "RUST_TEST_THREADS": env_tbl.get("RUST_TEST_THREADS"),
        },
    ),
    (
        "skeleton/registries-lifts-toml",
        tomllib.loads(lifts_bytes.decode("utf-8")).get("lift") == [],
        {"path": "registries/lifts.toml", "empty": True},
    ),
    (
        "skeleton/cargo-metadata-no-deps",
        rc_which == 0 and rc_meta == 0 and meta_ok and "rch/shims/cargo" in cargo_bin,
        {
            "command": "cargo metadata --format-version 1 --no-deps",
            "cargo_resolved_path": cargo_bin,
            "exit": rc_meta,
            "packages": meta_pkg_count,
            "elapsed_ms": meta_elapsed_ms,
            "stdout_file": meta_path,
            "stdout_blake3": meta_digest,
            "stderr_len": len(meta_stderr),
        },
    ),
]

inputs = {
    ".gitignore": b3(gitignore_bytes),
    "Cargo.toml": b3(cargo_toml_bytes),
    "rust-toolchain.toml": b3(toolchain_bytes),
    ".cargo/config.toml": b3(cargo_cfg_bytes),
    "registries/lifts.toml": b3(lifts_bytes),
    "planning/tools/verify_bd_003_04.py": b3(open(__file__, "rb").read()),
    "stdout:cargo_metadata_no_deps.json": meta_digest,
}

lines = []
all_ok = True
for stage, ok, detail in checks:
    all_ok &= ok
    if not ok:
        print(f"FAIL {stage}: {detail}", file=sys.stderr)
    lines.append(
        {
            "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
            "run": "verify_bd_003_04",
            "bead": "BD-003.04",
            "journey": None,
            "stage": stage,
            "crate": None,
            "git_rev": head,
            "inputs": inputs,
            "outcome": "PASS" if ok else "FAIL",
            "refusal": None,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
            "elapsed_ms": round((time.monotonic() - T0) * 1000),
            "detail": detail,
        }
    )

log_path = os.path.join(out, "log.jsonl")
payload = ("\n".join(json.dumps(row, sort_keys=True) for row in lines) + "\n").encode("utf-8")
with open(log_path, "wb") as f:
    f.write(payload)

digest = b3(payload)
print(f"BD-003.04 checks={len(lines)} ok={all_ok} log={log_path} digest={digest}")
sys.exit(0 if all_ok else 1)
