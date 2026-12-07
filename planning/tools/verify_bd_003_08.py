"""BD-003.08: verify the build-path disposition record for BD-016 and emit §56.0 JSONL evidence.

Usage: python3 -I planning/tools/verify_bd_003_08.py --out docs/delivery/BD-003.08
"""
import datetime
import json
import os
import re
import subprocess
import sys
import time
import tomllib

T0 = time.monotonic()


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


def check_disposition_text(text: str, arm_status: str) -> tuple[bool, list[str]]:
    errors = []
    m = re.findall(r"\*\*Disposition:\s*([^*]+)\*\*", text)
    if len(m) != 1:
        errors.append(f"expected exactly 1 Disposition marker, found {len(m)}")
        return False, errors
    disp = m[0].strip()
    is_coop = "cooperative exception" in disp.lower()
    is_qual = disp.lower() == "qualified"
    is_unavail = disp.lower() == "unavailable"
    if sum([is_coop, is_qual, is_unavail]) != 1:
        errors.append(f"disposition `{disp}` does not map cleanly to exactly one of qualified/cooperative exception/Unavailable")
    if is_qual and arm_status != "PASS":
        errors.append(f"qualified disposition is illegal when G-SUB-100 build arm status is `{arm_status}` (§46.1)")
    if is_coop:
        for req in (
            "ADR-120",
            "BD-002",
            "docs/delivery/BD-003.07/g_sub_100_build_arm.toml",
            "Scope.",
            "Limits, all cooperative.",
            "Expiry.",
            "build-containment: cooperative-exception",
            "jobs = 8",
            "3600 s",
            "Without a qualified boundary or this exception, only metadata and bounded-by-construction workloads would run",
            "OPEN-SUB-100 and OPEN-SUB-170 stay open",
        ):
            if req not in text:
                errors.append(f"missing required clause `{req}`")
    if is_unavail:
        for req in (
            "BD-002",
            "docs/delivery/BD-003.07/g_sub_100_build_arm.toml",
            "blocked",
            "never failed",
            "only metadata and bounded-by-construction workloads",
        ):
            if req not in text:
                errors.append(f"Unavailable disposition missing required clause `{req}`")
    return len(errors) == 0, errors


out = opt("--out")
if not out:
    sys.exit(__doc__)
os.makedirs(out, exist_ok=True)
rc_head, head_bytes, head_err = run(["git", "rev-parse", "HEAD"])
if rc_head != 0:
    raise RuntimeError(f"git rev-parse HEAD failed: {head_err.decode(errors='replace')}")
head = head_bytes.decode().strip()

bp_path = "docs/delivery/BUILD_PATH.md"
arm_path = "docs/delivery/BD-003.07/g_sub_100_build_arm.toml"
bp_bytes = open(bp_path, "rb").read()
arm_bytes = open(arm_path, "rb").read()
bp_text = bp_bytes.decode("utf-8")
arm_doc = tomllib.loads(arm_bytes.decode("utf-8"))
arm_status = arm_doc.get("status", "")

honest_ok, honest_errs = check_disposition_text(bp_text, arm_status)

# Planted negative control: claiming `qualified` when BD-003.07 is Unavailable MUST fail (§46.1).
planted_text = bp_text.replace(
    "**Disposition: OPEN-OWN-01's cooperative exception**",
    "**Disposition: qualified**",
    1,
)
planted_passed, planted_errs = check_disposition_text(planted_text, arm_status)
planted_caught = (not planted_passed) and any("illegal" in e for e in planted_errs)

# Planted negative control 2 (§56.1 R7 control): deleting the disposition clause MUST fail.
missing_text = bp_text.replace("**Disposition: OPEN-OWN-01's cooperative exception**", "", 1)
missing_passed, missing_errs = check_disposition_text(missing_text, arm_status)
missing_caught = (not missing_passed) and any("expected exactly 1 Disposition marker" in e for e in missing_errs)

inputs = {
    bp_path: b3(bp_bytes),
    arm_path: b3(arm_bytes),
    "planning/tools/verify_bd_003_08.py": b3(open(__file__, "rb").read()),
}

checks = [
    (
        "build-path-disposition/honest-record",
        honest_ok,
        {"arm_status": arm_status, "errors": honest_errs},
    ),
    (
        "build-path-disposition/planted-coop-as-qualified",
        planted_caught,
        {"caught": planted_caught, "errors": planted_errs},
    ),
    (
        "build-path-disposition/planted-missing-disposition",
        missing_caught,
        {"caught": missing_caught, "errors": missing_errs},
    ),
]

all_ok = True
lines = []
for stage, ok, detail in checks:
    all_ok &= ok
    if not ok:
        print(f"FAIL {stage}: {detail}", file=sys.stderr)
    lines.append(
        {
            "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
            "run": "verify_bd_003_08",
            "bead": "BD-003.08",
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

print(f"BD-003.08 checks={len(lines)} ok={all_ok} log={log_path} ({b3(payload)})")
sys.exit(0 if all_ok else 1)
