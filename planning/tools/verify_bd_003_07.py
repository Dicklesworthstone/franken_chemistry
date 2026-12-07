"""BD-003.07: G-SUB-100 build-arm battery planner and honest Unavailable record (plan §46.1, §46.6, PD-250).

Executes the two host-safe planted negative controls (unqualified path refuses before fixture start marker;
cooperative-exception receipt fails hard-envelope admission), and records the boundary-dependent arms
(allocation, process fan-out, CPU fan-out, honest bounded build) honestly as `Unavailable` when BD-003.06
qualified no hard OS boundary (never PASS, never running RULE 1.1-breaching fixtures on an unqualified host).

Usage: python3 -I planning/tools/verify_bd_003_07.py --out docs/delivery/BD-003.07
"""
import datetime
import json
import os
import subprocess
import sys
import tempfile
import time
import tomllib

T0 = time.monotonic()
UNQUALIFIED_CODE = "FCHEM-SUB-HOST-UNQUALIFIED"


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


def admit_hard_envelope(receipt: dict) -> tuple[bool, str | None, str]:
    """§46.1 hard-envelope admission gate: refuses unqualified or cooperative-exception receipts."""
    if receipt.get("build_containment") == "cooperative-exception":
        return False, UNQUALIFIED_CODE, "cooperative-exception receipt cannot satisfy hard-envelope admission (§46.1)"
    if receipt.get("qualified") is not True or receipt.get("host_class") not in ("linux-cgroup2", "linux-rlimit"):
        return False, UNQUALIFIED_CODE, "no qualified OS boundary present (PD-250 / §46.1)"
    return True, None, "qualified"


def dispatch_planted_fixture(receipt: dict, marker_path: str) -> tuple[bool, str | None, str]:
    """Battery planner: refuses to invoke a fixture script before start marker when host is unqualified."""
    ok, code, reason = admit_hard_envelope(receipt)
    if not ok:
        return False, code, reason
    # Only reached on a qualified hard boundary (not executed on unqualified host).
    with open(marker_path, "w", encoding="utf-8") as f:
        f.write("STARTED\n")
    return True, None, "dispatched"


out = opt("--out")
if not out:
    sys.exit(__doc__)
os.makedirs(out, exist_ok=True)
rc_head, head_bytes, head_err = run(["git", "rev-parse", "HEAD"])
if rc_head != 0:
    raise RuntimeError(f"git rev-parse HEAD failed: {head_err.decode(errors='replace')}")
head = head_bytes.decode().strip()

qual_path = "docs/delivery/BD-003.06/qualification_receipt.toml"
qual_bytes = open(qual_path, "rb").read()
qual = tomllib.loads(qual_bytes.decode("utf-8"))

# Control 1 (planted): unqualified path refuses BEFORE fixture start marker is written.
with tempfile.TemporaryDirectory(prefix="fchem_bd003_07_") as tmpdir:
    marker = os.path.join(tmpdir, "fixture_start.marker")
    dispatched, code_unqual, reason_unqual = dispatch_planted_fixture(qual, marker)
    marker_absent = not os.path.exists(marker)
    unqual_ok = (not dispatched) and code_unqual == UNQUALIFIED_CODE and marker_absent

# Control 2 (planted): cooperative-exception receipt fails hard-envelope admission even if qualified=true is forged.
forged_coop = dict(qual)
forged_coop["qualified"] = True
forged_coop["host_class"] = "linux-cgroup2"
forged_coop["build_containment"] = "cooperative-exception"
coop_admitted, code_coop, reason_coop = admit_hard_envelope(forged_coop)
coop_ok = (not coop_admitted) and code_coop == UNQUALIFIED_CODE

# Boundary-dependent arms: because BD-003.06 qualified no hard boundary, PD-250 / §46.6 requires
# recording them as `Unavailable` (never PASS, never running RULE 1.1-breaching fixtures on an unqualified host).
boundary_unqualified = qual.get("qualified") is False and qual.get("outcome") == "no-qualified-boundary"

status_str = "Unavailable" if boundary_unqualified else "FAIL"
unqual_outcome = "PASS" if unqual_ok else "FAIL"
coop_outcome = "PASS" if coop_ok else "FAIL"
marker_written_toml = "false" if marker_absent else "true"

record_toml = f"""# G-SUB-100 build-arm receipt (BD-003.07; plan §46.1, §46.6, PD-250, §54.0 rule 2).
# Outcome: {status_str} — BD-003.06 qualified no hard OS build boundary; handed to BD-003.08.

schema_version = "fchem.g-sub-100-build-arm.v1"
gate = "G-SUB-100"
arm = "build"
bead = "BD-003.07"
recorded_date = "2026-12-04"
owner = "operator"
status = "{status_str}"
qualification_receipt = "{qual_path}"
qualification_receipt_blake3 = "{b3(qual_bytes)}"
acquisition = "Install /etc/rch/worker-execution.conf systemd_slice (MemoryMax=16G, CPUQuota=800%, TasksMax) on rch workers or route builds through RABS on root-session hosts, then re-run BD-003.06 and BD-003.07."

[[arm_result]]
name = "unqualified-path-refuses-before-marker"
kind = "planted"
outcome = "{unqual_outcome}"
refusal = "{UNQUALIFIED_CODE}"
marker_written = {marker_written_toml}
detail = "Battery planner refused dispatch before fixture script start marker."

[[arm_result]]
name = "cooperative-exception-refused-hard-admission"
kind = "planted"
outcome = "{coop_outcome}"
refusal = "{UNQUALIFIED_CODE}"
detail = "Receipt carrying build-containment: cooperative-exception failed hard-envelope admission (§46.1)."

[[arm_result]]
name = "planted-allocation-limit"
kind = "planted"
registered_limit = "16 GiB aggregate"
outcome = "{status_str}"
refusal = "{UNQUALIFIED_CODE}"
detail = "Refused before dispatch (PD-250 / §46.6): running an over-limit allocator without a hard OS boundary would breach RULE 1.1."

[[arm_result]]
name = "planted-process-fanout-limit"
kind = "planted"
registered_limit = "kernel tasks ceiling"
outcome = "{status_str}"
refusal = "{UNQUALIFIED_CODE}"
detail = "Refused before dispatch (PD-250 / §46.6): running a process fan-out bomb without a hard OS boundary would breach RULE 1.1."

[[arm_result]]
name = "planted-cpu-fanout-limit"
kind = "planted"
registered_limit = "8 cores instantaneous CPU eligibility"
outcome = "{status_str}"
refusal = "{UNQUALIFIED_CODE}"
detail = "Refused before dispatch (PD-250 / §46.6): running an unbounded CPU fan-out fixture without a hard OS boundary would breach RULE 1.1."

[[arm_result]]
name = "honest-bounded-build"
kind = "honest"
outcome = "{status_str}"
refusal = "{UNQUALIFIED_CODE}"
detail = "Cannot pass without a qualified OS boundary from BD-003.06 (step 6); handed to BD-003.08."
"""

record_path = os.path.join(out, "g_sub_100_build_arm.toml")
record_bytes = record_toml.encode("utf-8")
with open(record_path, "wb") as f:
    f.write(record_bytes)

inputs = {
    qual_path: b3(qual_bytes),
    record_path: b3(record_bytes),
    "planning/tools/verify_bd_003_07.py": b3(open(__file__, "rb").read()),
}

rows = [
    (
        "g-sub-100-build/unqualified-path-refuses-before-marker",
        "PASS" if unqual_ok else "FAIL",
        code_unqual,
        {"marker_written": not marker_absent, "reason": reason_unqual},
        unqual_ok,
    ),
    (
        "g-sub-100-build/cooperative-exception-refused-hard-admission",
        "PASS" if coop_ok else "FAIL",
        code_coop,
        {"admitted": coop_admitted, "reason": reason_coop},
        coop_ok,
    ),
    (
        "g-sub-100-build/planted-allocation-limit",
        "Unavailable" if boundary_unqualified else "FAIL",
        UNQUALIFIED_CODE,
        {"registered_limit": "16 GiB", "owner": "operator", "pd": "PD-250"},
        boundary_unqualified,
    ),
    (
        "g-sub-100-build/planted-process-fanout-limit",
        "Unavailable" if boundary_unqualified else "FAIL",
        UNQUALIFIED_CODE,
        {"registered_limit": "pids.max", "owner": "operator", "pd": "PD-250"},
        boundary_unqualified,
    ),
    (
        "g-sub-100-build/planted-cpu-fanout-limit",
        "Unavailable" if boundary_unqualified else "FAIL",
        UNQUALIFIED_CODE,
        {"registered_limit": "8 cores", "owner": "operator", "pd": "PD-250"},
        boundary_unqualified,
    ),
    (
        "g-sub-100-build/honest-bounded-build",
        "Unavailable" if boundary_unqualified else "FAIL",
        UNQUALIFIED_CODE,
        {"owner": "operator", "handed_to": "BD-003.08"},
        boundary_unqualified,
    ),
]

all_ok = True
lines = []
for stage, outcome, refusal, detail, ok in rows:
    all_ok &= ok
    if not ok:
        print(f"FAIL {stage}: {detail}", file=sys.stderr)
    lines.append(
        {
            "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
            "run": "verify_bd_003_07",
            "bead": "BD-003.07",
            "journey": None,
            "stage": stage,
            "crate": None,
            "git_rev": head,
            "inputs": inputs,
            "outcome": outcome,
            "refusal": refusal,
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

print(
    f"BD-003.07 arms={len(lines)} ok={all_ok} record={record_path} ({b3(record_bytes)}) "
    f"log={log_path} ({b3(payload)})"
)
sys.exit(0 if all_ok else 1)
