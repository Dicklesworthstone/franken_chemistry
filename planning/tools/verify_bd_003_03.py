"""BD-003.03: verify AGENTS.md and README.md required elements and emit a §56.0 JSONL log.

Usage: python3 -IB planning/tools/verify_bd_003_03.py --out NEW_DIRECTORY
"""
import datetime
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

T0 = time.monotonic()
BASE_COMMIT = "c36ad2feccc70961c1902d08f1004e2d20cfe02d"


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
        check=False,
        timeout=120,
        stdin=None if data is not None else subprocess.DEVNULL,
    )
    return p.returncode, p.stdout + p.stderr


def b3(data):
    rc, out_bytes = run(["b3sum", "--no-names"], data=data)
    if rc != 0:
        raise RuntimeError(f"b3sum failed (exit {rc}): {out_bytes.decode(errors='replace')}")
    return "b3:" + out_bytes.decode().strip()


def resource_rule(agents):
    """Check the BD-003.03 default or its BD-070 ratification in the rule itself."""
    headings = re.split(r"^##[ \t]+", agents, flags=re.MULTILINE)[1:]
    sections = [part for part in headings if re.match(r"RULE 1\.1(?=\s|$)", part)]
    if len(sections) != 1:
        return False, False
    # Line wrapping is immaterial. A substring like "8 cores" also matches "18 cores".
    text = sections[0].partition("\n")[2].replace("**", "")
    body = " ".join(text.split()).removesuffix(" ---")
    limits = body.startswith(
        "Every run, builds and tests included, stays within ≤ 16 GiB, ≤ 8 cores and ≤ 3600 s, "
        "with retries charged cumulatively (plan Part 0, rule 9; §46). "
    )
    approval = (
        "Larger runs, and the budgeted campaigns designed in §46.8, "
        "need the owner's written approval (OPEN-OWN-02). "
    )
    _, found, decision = body.partition(approval)
    binding = bool(found) and decision in (
        "Default: binding, no chains.",
        (
            "Governing ruling (`ADR-124`, `OPEN-OWN-02`, 2026-12-09T04:17:14Z; "
            "`custody: cooperative`, revocable by owner): binding, no chains "
            "(fail-closed default ratified; unapproved chained campaigns refuse `FCHEM-SUB-CAMPAIGN-UNAPPROVED`)."
        ),
    )
    return limits, binding


def fchem_status(readme):
    """BD-003.03 concerns the planned binaries. FW-51.08 also has a staged command."""
    # Check the installation notice itself, not an unrelated "not yet built" elsewhere.
    sections = re.split(r"^##[ \t]+", readme.replace("\r\n", "\n"), flags=re.MULTILINE)[1:]
    notices = [s for s in sections if s.partition("\n")[0].strip() == "Installation"]
    if len(notices) != 1:
        return False
    paragraph = re.split(r"\n[ \t]*\n", notices[0].partition("\n")[2].strip(), maxsplit=1)[0]
    notice = " ".join(paragraph.split()).removesuffix(".")
    quickstarts = [s for s in sections if s.partition("\n")[0].strip() == "Try it"]
    # Two reviewed declarations. The following release-channel clause is optional in both.
    if not quickstarts:
        return notice.removesuffix(", and the plan does not yet specify an installer or release channel") == (
            "No release binary or installer exists yet: the three user-facing binaries — "
            "`fchem` and `fchemd` (from `fchem-cli`, M1) and `fchem-mcp` (separate workspace "
            "`adapters/mcp/`, M2) — are not yet built (§44.2)"
        )
    if len(quickstarts) != 1:
        return False
    blocks = re.findall(r"^```bash[ \t]*\n(.*?)^```[ \t]*$", quickstarts[0], re.MULTILINE | re.DOTALL)
    commands = (line.split() for block in blocks for line in block.splitlines())
    builds = [cmd for cmd in commands if cmd[:2] == ["cargo", "build"]]
    if builds != ["cargo build --release --locked --manifest-path annex/Cargo.toml -p fchem-cli".split()]:
        return False
    return notice.removesuffix(", and the plan does not specify a release channel") == (
        "There is no installer or release yet. [Try it](#try-it) shows how to build the staged "
        "`fchem` command from source. The planned M1 `fchem` and `fchemd` and the M2 `fchem-mcp` "
        "do not exist yet (§44.2)"
    )


def main():
    out = opt("--out")
    if not out:
        sys.exit(__doc__)
    os.makedirs(out, exist_ok=True)
    head = run(["git", "rev-parse", "HEAD"])[1].decode().strip()

    agents_bytes = Path("AGENTS.md").read_bytes()
    readme_bytes = Path("README.md").read_bytes()
    agents = agents_bytes.decode("utf-8")
    readme = readme_bytes.decode("utf-8")
    rc_base, base_agents_bytes = run(["git", "show", f"{BASE_COMMIT}:AGENTS.md"])
    base_agents = base_agents_bytes.decode("utf-8", errors="replace") if rc_base == 0 else ""

    limits, binding = resource_rule(agents)
    checks = [
        (
            "agents-md/rule-1-1-limits",
            "AGENTS.md",
            limits,
            "RULE 1.1 envelope limits (<= 16 GiB, <= 8 cores, <= 3600 s, builds and tests included)",
        ),
        (
            "agents-md/rule-1-1-default-binding",
            "AGENTS.md",
            binding,
            "RULE 1.1 binding default or its ADR-124 ratification, no chains",
        ),
        (
            "agents-md/rch-cargo-rule",
            "AGENTS.md",
            "rch" in agents and "never by absolute path" in agents,
            "every cargo command through rch shim as plain cargo, never by absolute path",
        ),
        (
            "agents-md/no-deletion-rule",
            "AGENTS.md",
            "RULE NUMBER 1: NO FILE DELETION" in agents and "NEVER ALLOWED TO DELETE A FILE" in agents,
            "RULE NUMBER 1 no-file-deletion rule",
        ),
        (
            "agents-md/toolchain-pin",
            "AGENTS.md",
            "nightly-2026-08-31" in agents and "ADR-013" in agents,
            "toolchain pin nightly-2026-08-31 (ADR-013)",
        ),
        (
            "agents-md/out-of-git-stores",
            "AGENTS.md",
            all(tok in agents for tok in ("evidence/", "quarantine/", "cache/upstream/", "cache/raw/", ".deps/")),
            "out-of-git stores list including cache/raw/ (§32.4, §33)",
        ),
        (
            "agents-md/plan-pointer",
            "AGENTS.md",
            "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md" in agents,
            "pointer to COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md",
        ),
        (
            "agents-md/no-existing-rule-removed",
            "AGENTS.md",
            rc_base == 0
            and all(
                heading in agents
                for heading in (
                    "## RULE 0",
                    "## RULE 0.5",
                    "## RULE NUMBER 1: NO FILE DELETION",
                    "## RULE 1.1",
                    "## Irreversible Git & Filesystem Actions",
                    "## Project Mission",
                )
                if heading in base_agents
            ),
            f"all load-bearing rule headings from initial AGENTS.md ({BASE_COMMIT[:7]}) preserved",
        ),
        (
            "readme-md/flagship-ja",
            "README.md",
            "J-A" in readme and "cooling viscoelastic" in readme.lower() and "foam" in readme.lower(),
            "README.md names flagship J-A (cooling viscoelastic PCM-loaded foam)",
        ),
        (
            "readme-md/flagship-jb",
            "README.md",
            "J-B" in readme and "soft-touch" in readme.lower() and "sticky" in readme.lower(),
            "README.md names flagship J-B (soft-touch coating that must not turn sticky)",
        ),
        (
            "readme-md/fchem-not-yet-built",
            "README.md",
            fchem_status(readme),
            "README.md distinguishes the unbuilt release binaries from any staged annex command",
        ),
    ]

    inputs = {
        "AGENTS.md": b3(agents_bytes),
        "README.md": b3(readme_bytes),
        "planning/tools/verify_bd_003_03.py": b3(Path(__file__).read_bytes()),
    }

    lines = []
    all_ok = True
    for stage, path, ok, desc in checks:
        all_ok &= ok
        if not ok:
            print(f"FAIL {stage} ({path}): missing {desc}", file=sys.stderr)
        lines.append(
            {
                "ts": datetime.datetime.now(datetime.UTC).isoformat(timespec="seconds"),
                "run": "verify_bd_003_03",
                "bead": "BD-003.03",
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
                "detail": {"file": path, "requirement": desc},
            }
        )

    log_path = os.path.join(out, "log.jsonl")
    payload = ("\n".join(json.dumps(row, sort_keys=True) for row in lines) + "\n").encode("utf-8")
    try:
        with open(log_path, "xb") as f:
            f.write(payload)
    except FileExistsError:
        sys.exit(f"Log already exists in {out}. Choose a fresh --out directory.")

    digest = b3(payload)
    print(f"BD-003.03 checks={len(lines)} ok={all_ok} log={log_path} digest={digest}")
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
