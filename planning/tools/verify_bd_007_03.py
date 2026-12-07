"""BD-007.03: verify FD-08/09/10/18 admission decisions, ADR-121 / OPEN-SUB-03 closure, and emit §56.0 JSONL.

Usage: python3 -I planning/tools/verify_bd_007_03.py --out docs/delivery/BD-007.03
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
FD_ROWS = [
    ("FD-08", ["fs-eproc"]),
    ("FD-09", ["fs-package", "fs-checker", "fs-crosswalk"]),
    ("FD-10", ["fs-govern"]),
    ("FD-18", ["fs-rand"]),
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


def b3(data: bytes) -> str:
    rc, out_b, err_b = run(["b3sum", "--no-names"], data=data)
    if rc != 0:
        raise RuntimeError(f"b3sum failed ({rc}): {err_b.decode(errors='replace')}")
    return "b3:" + out_b.decode().strip()


def check_fd_row(report_text: str, fd_id: str, crates: list[str]) -> tuple[bool, str, str]:
    pattern = re.compile(rf"^\|\s*`{re.escape(fd_id)}`\s*\|([^|]+)\|([^|]+)\|([^|]+)\|([^|]+)\|", re.MULTILINE)
    matches = pattern.findall(report_text)
    if len(matches) != 1:
        return False, "missing", f"expected exactly 1 decision row for {fd_id}, found {len(matches)}"
    crates_col, decision_col, cite_col, harness_col = [c.strip() for c in matches[0]]
    missing_crates = [c for c in crates if c not in crates_col]
    if missing_crates:
        return False, "invalid", f"{fd_id} missing crates {missing_crates}"
    dec_low = decision_col.lower()
    if "admitted" in dec_low:
        decision = "admitted"
    elif "feature-off" in dec_low or "feature off" in dec_low:
        decision = "feature-off"
    else:
        return False, "invalid", f"{fd_id} unrecognized decision `{decision_col}`"
    if "dca8bbb841e4f1303660983800cd6b8f6343fa16" not in cite_col or "0 asupersync" not in cite_col:
        return False, decision, f"{fd_id} lacks closure report citation in `{cite_col}`"
    if decision == "admitted" and "tier-a-smoke" not in harness_col:
        return False, decision, f"{fd_id} admitted row missing BD-005 tier-a-smoke admission note"
    return True, decision, "decision and closure citation verified"


out = opt("--out")
if not out:
    sys.exit(__doc__)
os.makedirs(out, exist_ok=True)

rc_head, head_b, head_err = run(["git", "rev-parse", "HEAD"])
if rc_head != 0:
    raise RuntimeError(f"git rev-parse HEAD failed: {head_err.decode(errors='replace')}")
head = head_b.decode().strip()

report_path = "docs/delivery/BD-007_X_R1_8_CLOSURE_REPORT.md"
plan_path = "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
adrs_path = "plan/spec/adrs.toml"
open_path = "plan/spec/open_items.toml"

report_bytes = open(report_path, "rb").read()
report_text = report_bytes.decode("utf-8")
plan_bytes = open(plan_path, "rb").read()
plan_text = plan_bytes.decode("utf-8")
adrs_bytes = open(adrs_path, "rb").read()
open_bytes = open(open_path, "rb").read()

adrs_doc = tomllib.loads(adrs_bytes.decode("utf-8"))
open_doc = tomllib.loads(open_bytes.decode("utf-8"))

adr121_in_spec = any(a.get("id") == "ADR-121" and "OPEN-SUB-03" in a.get("decision", "") for a in adrs_doc.get("adr", []))
open_sub_03_row = next((o for o in open_doc.get("open_item", []) if o.get("id") == "OPEN-SUB-03"), None)
open_sub_03_closed_spec = bool(open_sub_03_row and "closed_by: ADR-121" in open_sub_03_row.get("deadline", ""))
adr121_in_plan = "| ADR-121 | OPEN-SUB-03 is answered Yes" in plan_text and "Week 1; closed_by: ADR-121" in plan_text
adr_ok = adr121_in_spec and open_sub_03_closed_spec and adr121_in_plan

# Planted negative control: deleting FD-09's decision row must be caught.
planted_text = "\n".join(line for line in report_text.splitlines() if not line.startswith("| `FD-09`"))
p_ok, _, p_msg = check_fd_row(planted_text, "FD-09", ["fs-package", "fs-checker", "fs-crosswalk"])
planted_caught = not p_ok

inputs = {
    report_path: b3(report_bytes),
    adrs_path: b3(adrs_bytes),
    open_path: b3(open_bytes),
    "tests/admission-smoke/a-star-check/Cargo.lock": b3(open("tests/admission-smoke/a-star-check/Cargo.lock", "rb").read()),
    "planning/tools/verify_bd_007_03.py": b3(open(__file__, "rb").read()),
}

rows = []
for fd_id, crates in FD_ROWS:
    ok, decision, msg = check_fd_row(report_text, fd_id, crates)
    rows.append(
        (
            f"x-r1-8/decision/{fd_id}",
            crates[0],
            ok,
            {"fd_row": fd_id, "crates": crates, "decision": decision, "detail": msg},
        )
    )
rows.append(
    (
        "x-r1-8/open-sub-03-adr-121",
        None,
        adr_ok,
        {
            "adr": "ADR-121",
            "adr121_in_spec": adr121_in_spec,
            "open_sub_03_closed_spec": open_sub_03_closed_spec,
            "adr121_in_plan": adr121_in_plan,
        },
    )
)
rows.append(
    (
        "x-r1-8/planted-missing-fd-row",
        None,
        planted_caught,
        {"caught": planted_caught, "detail": p_msg},
    )
)

all_ok = True
lines = []
for stage, crate, ok, detail in rows:
    all_ok &= ok
    if not ok:
        print(f"FAIL {stage}: {detail}", file=sys.stderr)
    lines.append(
        {
            "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
            "run": "verify_bd_007_03",
            "bead": "BD-007.03",
            "journey": None,
            "stage": stage,
            "crate": crate,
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
payload = ("\n".join(json.dumps(r, sort_keys=True) for r in lines) + "\n").encode("utf-8")
with open(log_path, "wb") as f:
    f.write(payload)

print(
    json.dumps(
        {
            "all_ok": all_ok,
            "adr_ok": adr_ok,
            "planted_caught": planted_caught,
            "log_path": log_path,
            "log_blake3": b3(payload),
        },
        indent=2,
    )
)
sys.exit(0 if all_ok else 1)
