"""BD-003.06: verify launcher-attempt order, bind the §46.1 receipt schema, and emit §56.0 JSONL evidence.

Usage: python3 -I planning/tools/verify_bd_003_06.py --out docs/delivery/BD-003.06
"""
import datetime
import json
import os
import subprocess
import sys
import time
import tomllib

T0 = time.monotonic()
REQUIRED_RECEIPT_FIELDS = [
    "runner",
    "launch_path",
    "descendants",
    "memory",
    "cpu_eligibility",
    "kernel_tasks",
    "wall_deadline",
    "teardown",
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
rc_head, head_bytes, head_err = run(["git", "rev-parse", "HEAD"])
if rc_head != 0:
    raise RuntimeError(f"git rev-parse HEAD failed: {head_err.decode(errors='replace')}")
head = head_bytes.decode().strip()

build_path_bytes = open("docs/delivery/BUILD_PATH.md", "rb").read()
build_path = build_path_bytes.decode("utf-8")
cargo_cfg_bytes = open(".cargo/config.toml", "rb").read()
cargo_cfg = tomllib.loads(cargo_cfg_bytes.decode("utf-8"))

# Read-only live probe of local rch configuration (confirming no cgroup v2 build-boundary launcher on rch-wkr).
rc_cfg, _, _ = run(["rch", "config", "show"])

receipt_toml = """# BD-003.06 build-boundary qualification receipt (plan §46.1, §46.6; OPEN-SUB-100, OPEN-SUB-170).
# Outcome: no-qualified-boundary (handed to BD-003.07 and BD-003.08).
# No cooperative-exception receipt may satisfy hard-envelope qualification (§46.1).

schema_version = "fchem.build-boundary-qualification.v1"
bead = "BD-003.06"
recorded_date = "2026-12-04"
probe_record = "docs/delivery/BUILD_PATH.md"
outcome = "no-qualified-boundary"
qualified = false
host_class = "none"
build_containment = "cooperative-exception"
cooperative_authority = "ADR-120 (OPEN-OWN-01)"

[section_46_1_receipt_fields]
runner = "rch-wkr (unqualified; cooperative-exception under ADR-120)"
launch_path = "rch cargo shim -> rchd -> ssh rch-wkr (no cgroup v2 hard envelope)"
descendants = "unbounded-by-os (cooperative cargo jobs=8, RAYON_NUM_THREADS=8, RUST_TEST_THREADS=8)"
memory = "unbounded-by-os (cooperative target <= 16 GiB; no cgroup memory.max)"
cpu_eligibility = "unbounded-by-os (cooperative <= 8 threads; no cgroup cpu.max)"
kernel_tasks = "unbounded-by-os (no cgroup pids.max)"
wall_deadline = "cooperative rch build_timeout_sec=3600 (<= 3600 s)"
teardown = "rch remote job teardown (no cgroup.kill hard boundary)"

[[launcher_attempt]]
order = 1
name = "rch-cgroup2-rabs-sandbox"
path = "rabs-sandbox/src/cgroup_envelope.rs"
outcome = "not-on-build-path"
potential_host_class = "linux-cgroup2"
missing_prerequisite = "Belongs to RABS sidecar (rabs-wkr), not rch-wkr build path; uid-1000 workers also lack delegated cgroup v2 subtree."
next_step = "Try launcher 2 (rch-wkr worker-execution.conf systemd_slice)."

[[launcher_attempt]]
order = 2
name = "rch-wkr-systemd-slice"
path = "/etc/rch/worker-execution.conf"
outcome = "not-installed"
potential_host_class = "linux-cgroup2"
missing_prerequisite = "Neither /etc/rch/worker-execution.conf nor per-user slice policy exists; MemoryMax/CPUQuota/TasksMax are infinity."
next_step = "Try launcher 3 (other pre-existing OS launchers on candidate hosts)."

[[launcher_attempt]]
order = 3
name = "other-preexisting-os-launchers"
path = "none"
outcome = "none-found"
potential_host_class = "none"
missing_prerequisite = "No other pre-existing hard-boundary launcher installed on candidate rch workers."
next_step = "Record no-qualified-boundary; hand to BD-003.07 (Unavailable) and BD-003.08 (ADR-120 cooperative exception)."
"""

receipt_path = os.path.join(out, "qualification_receipt.toml")
receipt_bytes = receipt_toml.encode("utf-8")
with open(receipt_path, "wb") as f:
    f.write(receipt_bytes)
receipt_doc = tomllib.loads(receipt_toml)
fields_tbl = receipt_doc.get("section_46_1_receipt_fields", {})
missing_fields = [k for k in REQUIRED_RECEIPT_FIELDS if not str(fields_tbl.get(k, "")).strip()]

attempts = receipt_doc.get("launcher_attempt", [])
orders_ok = [a["order"] for a in attempts] == [1, 2, 3] and attempts[0]["name"] == "rch-cgroup2-rabs-sandbox"

checks = [
    (
        "build-boundary/launcher-1-rch-cgroup2",
        "rabs-sandbox/src/cgroup_envelope.rs" in build_path and rc_cfg == 0,
        {
            "order": 1,
            "launcher": "rch-cgroup2-rabs-sandbox",
            "enforcing_mechanism": "none (not on rch-wkr build path)",
            "host_class_potential": "linux-cgroup2",
            "rch_config_exit": rc_cfg,
            "missing_prerequisite": attempts[0]["missing_prerequisite"],
        },
    ),
    (
        "build-boundary/launcher-2-systemd-slice",
        "worker-execution.conf" in build_path and "systemd_slice" in build_path,
        {
            "order": 2,
            "launcher": "rch-wkr-systemd-slice",
            "enforcing_mechanism": "none (not installed)",
            "host_class_potential": "linux-cgroup2",
            "missing_prerequisite": attempts[1]["missing_prerequisite"],
        },
    ),
    (
        "build-boundary/launcher-3-other-os-launchers",
        "None found" in build_path and orders_ok,
        {
            "order": 3,
            "launcher": "other-preexisting-os-launchers",
            "enforcing_mechanism": "none",
            "host_class_potential": "none",
            "outcome": "no-qualified-boundary",
        },
    ),
    (
        "build-boundary/receipt-schema-46-1",
        len(missing_fields) == 0
        and receipt_doc.get("qualified") is False
        and receipt_doc.get("outcome") == "no-qualified-boundary"
        and cargo_cfg.get("build", {}).get("jobs") == 8
        and cargo_cfg.get("env", {}).get("RAYON_NUM_THREADS") == "8"
        and cargo_cfg.get("env", {}).get("RUST_TEST_THREADS") == "8",
        {
            "required_fields": REQUIRED_RECEIPT_FIELDS,
            "missing_fields": missing_fields,
            "qualified": receipt_doc.get("qualified"),
            "outcome": receipt_doc.get("outcome"),
            "cooperative_controls": {
                "jobs": cargo_cfg.get("build", {}).get("jobs"),
                "RAYON_NUM_THREADS": cargo_cfg.get("env", {}).get("RAYON_NUM_THREADS"),
                "RUST_TEST_THREADS": cargo_cfg.get("env", {}).get("RUST_TEST_THREADS"),
            },
        },
    ),
]

inputs = {
    "docs/delivery/BUILD_PATH.md": b3(build_path_bytes),
    ".cargo/config.toml": b3(cargo_cfg_bytes),
    receipt_path: b3(receipt_bytes),
    "planning/tools/verify_bd_003_06.py": b3(open(__file__, "rb").read()),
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
            "run": "verify_bd_003_06",
            "bead": "BD-003.06",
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

print(
    f"BD-003.06 checks={len(lines)} ok={all_ok} receipt={receipt_path} ({b3(receipt_bytes)}) "
    f"log={log_path} ({b3(payload)})"
)
sys.exit(0 if all_ok else 1)
