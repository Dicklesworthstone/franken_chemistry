"""BD-005.03: execute §41.7 source-admission controls (missing-revision, wrong-blob, changed-input; planted & honest).

Uses `xtask check-stack-lock --hash-normal-inputs` and plain `cargo check` (rch) on isolated scratch copies
under `--scratch` (never touching `.deps/` or committed lockfiles). Emits §56.0 JSONL with `refusal: null` (D1P-017).

Usage: python3 -I planning/tools/verify_bd_005_03_source_admission.py --checkout PATH --scratch DIR --out docs/delivery/BD-005.03
"""
import datetime
import json
import os
import shutil
import subprocess
import sys
import time
import tomllib

T0 = time.monotonic()
PINNED_REV = "dca8bbb841e4f1303660983800cd6b8f6343fa16"
MISSING_REV = "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef"
LOCK_PATHS = [
    "Cargo.lock",
    "tests/admission-smoke/Cargo.lock",
    "tests/admission-smoke/a-star-check/Cargo.lock",
]


def opt(name):
    if name not in sys.argv:
        return None
    idx = sys.argv.index(name)
    return sys.argv[idx + 1] if idx + 1 < len(sys.argv) else None


GIT_REDIRECTS = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY")


def run(args, cwd=None, data=None, env=None):
    if env is None and cwd is not None and args[:1] == ["git"]:
        # Every git call with a cwd here builds a throwaway origin. With an absolute GIT_DIR in the
        # environment, its init, config, add and commit would write to that repository instead.
        env = {k: v for k, v in os.environ.items() if k not in GIT_REDIRECTS}
    p = subprocess.run(
        args,
        cwd=cwd,
        input=data,
        capture_output=True,
        timeout=300,
        env=env,
        stdin=None if data is not None else subprocess.DEVNULL,
    )
    return p.returncode, p.stdout, p.stderr


def run_checked(args, cwd=None, data=None, env=None):
    rc, out_b, err_b = run(args, cwd=cwd, data=data, env=env)
    if rc != 0:
        raise RuntimeError(
            f"command {args} failed (rc={rc}): {err_b.decode('utf-8', errors='replace').strip()}"
        )
    return out_b


def b3(data: bytes) -> str:
    rc, out_b, err_b = run(["b3sum", "--no-names"], data=data)
    if rc != 0:
        raise RuntimeError(f"b3sum failed ({rc}): {err_b.decode(errors='replace')}")
    return "b3:" + out_b.decode().strip()


def b3_file(path: str) -> str:
    return b3(open(path, "rb").read())


def hash_crate(xtask_bin: str, clone_dir: str, crate: str) -> str:
    rc, out_b, err_b = run(
        [xtask_bin, "check-stack-lock", "--hash-normal-inputs", clone_dir, "--crates", crate]
    )
    if rc != 0:
        raise RuntimeError(f"hash_crate({crate}) failed ({rc}): {err_b.decode(errors='replace')}")
    return out_b.decode("utf-8").strip()


def restore_and_admit(
    origin_repo: str,
    target_rev: str,
    expected_crate: str,
    expected_hash: str,
    xtask_bin: str,
    scratch_dst: str,
) -> tuple[str, str | None, str]:
    """§41.7 gate: restore exact rev (never branch HEAD) and verify exact normal_build_inputs_blake3 before compile."""
    rc_cat, _, _ = run(["git", "-C", origin_repo, "cat-file", "-e", f"{target_rev}^{{commit}}"])
    if rc_cat != 0:
        return "Unavailable", None, f"declared revision `{target_rev}` absent from origin (never falls back to HEAD)"
    rc_clone, _, err_c = run(["git", "clone", "--no-checkout", origin_repo, scratch_dst])
    if rc_clone != 0:
        return "Unavailable", None, f"clone failed: {err_c.decode(errors='replace').strip()}"
    rc_co, _, err_co = run(["git", "-C", scratch_dst, "checkout", "--detach", target_rev])
    if rc_co != 0:
        return "Unavailable", None, f"checkout failed: {err_co.decode(errors='replace').strip()}"
    actual_hash = hash_crate(xtask_bin, scratch_dst, expected_crate)
    if actual_hash != expected_hash:
        return "FAIL", actual_hash, f"byte mismatch: recorded `{expected_hash}` != actual `{actual_hash}`"
    return "PASS", actual_hash, "source revision and bytes verified"


def check_receipt_reuse(recorded_closure_hash: str, current_closure_hash: str) -> tuple[str, str]:
    """§41.7 old-receipt reuse check: exact equality of declared input closure required."""
    if recorded_closure_hash != current_closure_hash:
        return "FAIL", f"changed input closure (`{recorded_closure_hash}` != `{current_closure_hash}`): old receipt rejected"
    return "PASS", "closure unchanged: receipt accepted"


checkout = opt("--checkout")
scratch_root = opt("--scratch")
out = opt("--out")
xtask_bin = opt("--xtask") or "target/debug/xtask"
if not checkout or not scratch_root or not out:
    sys.exit(__doc__)
os.makedirs(out, exist_ok=True)
xtask_bin = os.path.abspath(xtask_bin)
tmp = os.path.abspath(os.path.join(scratch_root, f"run_{int(time.time())}"))
os.makedirs(tmp, exist_ok=True)

rc_head, head_b, head_err = run(["git", "rev-parse", "HEAD"])
if rc_head != 0:
    raise RuntimeError(f"git rev-parse HEAD failed: {head_err.decode(errors='replace')}")
head = head_b.decode().strip()

rc_pin, pin_b, pin_err = run(["git", "-C", checkout, "rev-parse", "HEAD"])
if rc_pin != 0 or pin_b.decode().strip() != PINNED_REV:
    raise RuntimeError(
        f"checkout rev mismatch: got `{pin_b.decode(errors='replace').strip()}` (rc={rc_pin}, {pin_err.decode(errors='replace')}), expected `{PINNED_REV}`"
    )

locks_before = {p: b3_file(p) for p in LOCK_PATHS}
v0_doc = tomllib.loads(open("docs/delivery/v0_source_hashes.toml", "r", encoding="utf-8").read())
if v0_doc.get("rev") != PINNED_REV:
    raise RuntimeError(f"v0_source_hashes.toml rev `{v0_doc.get('rev')}` != `{PINNED_REV}`")
expected_blake3_hash = next(
    row["normal_build_inputs_blake3"] for row in v0_doc["v0_crate"] if row["name"] == "fs-blake3"
)

# Build a clean minimal local origin git repo containing exact pinned fs-blake3 bytes (matching BD-010.02 hash)
# so every §41.7 control runs in a hermetically clean scratch environment without touching `.deps/`.
origin_dir = os.path.join(tmp, "origin")
os.makedirs(os.path.join(origin_dir, "crates"))
shutil.copytree(
    os.path.join(checkout, "crates", "fs-blake3"),
    os.path.join(origin_dir, "crates", "fs-blake3"),
)
shutil.copyfile(os.path.join(checkout, "LICENSE"), os.path.join(origin_dir, "LICENSE"))
with open(os.path.join(origin_dir, "Cargo.toml"), "w", encoding="utf-8") as f:
    f.write(
        '[workspace]\nresolver = "3"\nmembers = ["crates/fs-blake3"]\n\n'
        '[workspace.package]\nversion = "0.0.1"\nedition = "2024"\nlicense-file = "LICENSE"\n'
        'repository = "https://github.com/Dicklesworthstone/frankensim"\nauthors = ["FrankenSim"]\n\n'
        '[workspace.lints.rust]\nunsafe_code = "forbid"\n'
    )
run_checked(["git", "init", "-q"], cwd=origin_dir)
run_checked(["git", "config", "user.email", "test@example.com"], cwd=origin_dir)
run_checked(["git", "config", "user.name", "Fchem Test"], cwd=origin_dir)
run_checked(["git", "add", "."], cwd=origin_dir)
run_checked(["git", "commit", "-q", "-m", "pinned fs-blake3"], cwd=origin_dir)
origin_rev = run_checked(["git", "-C", origin_dir, "rev-parse", "HEAD"]).decode().strip()

# Arm 1a (planted): Missing revision with a usable branch HEAD MUST return Unavailable BEFORE compiling.
t1 = time.monotonic()
st_miss_p, _, msg_miss_p = restore_and_admit(
    origin_dir, MISSING_REV, "fs-blake3", expected_blake3_hash, xtask_bin, os.path.join(tmp, "co_miss")
)
e_miss_p = round((time.monotonic() - t1) * 1000)
miss_planted_ok = st_miss_p == "Unavailable" and not os.path.exists(os.path.join(tmp, "co_miss"))

env_rch = dict(os.environ)
env_rch.setdefault(
    "RCH_WORKERS",
    "vmi1227854,vmi1153651,vmi1167313,vmi1152480,vmi1264463,hz2,vmi1149989",
)
env_rch["RCH_CHECK_SLOTS"] = "1"
env_rch["RCH_PRIORITY"] = "high"

# Arm 1b (honest): Declared revision restores from origin, verifies bytes, and compiles via plain cargo.
t2 = time.monotonic()
honest_co = os.path.join(tmp, "co_honest")
st_miss_h, h_honest, msg_miss_h = restore_and_admit(
    origin_dir, origin_rev, "fs-blake3", expected_blake3_hash, xtask_bin, honest_co
)
compile_honest_rc = -1
if st_miss_h == "PASS":
    compile_honest_rc, _, compile_err = run(
        [
            "cargo",
            "check",
            "-j",
            "1",
            "--tests",
        ],
        cwd=honest_co,
        env=env_rch,
    )
    if compile_honest_rc != 0:
        msg_miss_h = compile_err.decode("utf-8", errors="replace").strip()[-300:]
e_miss_h = round((time.monotonic() - t2) * 1000)
miss_honest_ok = st_miss_h == "PASS" and compile_honest_rc == 0

# Arm 2a (planted): Wrong blob at a recorded path MUST FAIL admission BEFORE compiling (refusal: null).
t3 = time.monotonic()
wrong_origin = os.path.join(tmp, "origin_wrong")
shutil.copytree(origin_dir, wrong_origin)
wb_lib = os.path.join(wrong_origin, "crates", "fs-blake3", "src", "lib.rs")
with open(wb_lib, "ab") as f:
    f.write(b"\n// wrong-blob-planted\n")
run_checked(["git", "add", "."], cwd=wrong_origin)
run_checked(["git", "commit", "-q", "-m", "wrong blob"], cwd=wrong_origin)
wrong_rev = run_checked(["git", "-C", wrong_origin, "rev-parse", "HEAD"]).decode().strip()
st_wb_p, h_wb_p, msg_wb_p = restore_and_admit(
    wrong_origin, wrong_rev, "fs-blake3", expected_blake3_hash, xtask_bin, os.path.join(tmp, "co_wrong")
)
e_wb_p = round((time.monotonic() - t3) * 1000)
wb_planted_ok = st_wb_p == "FAIL" and h_wb_p != expected_blake3_hash

# Arm 2b (honest): Recreated honest checkout matches recorded bytes.
t4 = time.monotonic()
st_wb_h, h_wb_h, msg_wb_h = restore_and_admit(
    origin_dir, origin_rev, "fs-blake3", expected_blake3_hash, xtask_bin, os.path.join(tmp, "co_wb_honest")
)
e_wb_h = round((time.monotonic() - t4) * 1000)
wb_honest_ok = st_wb_h == "PASS" and h_wb_h == expected_blake3_hash

# Arm 3a (planted): Changed relevant input STILL COMPILES, yet MUST FAIL old-receipt reuse!
t5 = time.monotonic()
changed_co = os.path.join(tmp, "co_changed")
shutil.copytree(honest_co, changed_co)
ch_lib = os.path.join(changed_co, "crates", "fs-blake3", "src", "lib.rs")
with open(ch_lib, "ab") as f:
    f.write(b"\n// changed-relevant-input-still-compiles\n")
changed_hash = hash_crate(xtask_bin, changed_co, "fs-blake3")
rc_ch_compile, _, ch_err = run(
    [
        "cargo",
        "check",
        "-j",
        "1",
        "--tests",
    ],
    cwd=changed_co,
    env=env_rch,
)
st_ch_p, msg_ch_p = check_receipt_reuse(expected_blake3_hash, changed_hash)
e_ch_p = round((time.monotonic() - t5) * 1000)
ch_planted_ok = rc_ch_compile == 0 and st_ch_p == "FAIL"

# Arm 3b (honest): Matching unchanged closure accepts old receipt reuse.
t6 = time.monotonic()
unchanged_hash = hash_crate(xtask_bin, honest_co, "fs-blake3")
st_ch_h, msg_ch_h = check_receipt_reuse(expected_blake3_hash, unchanged_hash)
e_ch_h = round((time.monotonic() - t6) * 1000)
ch_honest_ok = st_ch_h == "PASS"

locks_after = {p: b3_file(p) for p in LOCK_PATHS}
locks_unchanged = locks_before == locks_after

arms = [
    ("source-admission/missing-revision/planted", "Unavailable", miss_planted_ok, e_miss_p, {"detail": msg_miss_p, "expected_gate_outcome": "Unavailable", "caught": miss_planted_ok}),
    ("source-admission/missing-revision/honest", "PASS", miss_honest_ok, e_miss_h, {"detail": msg_miss_h, "compile_rc": compile_honest_rc, "hash": h_honest}),
    ("source-admission/wrong-blob/planted", "FAIL", wb_planted_ok, e_wb_p, {"detail": msg_wb_p, "expected_gate_outcome": "FAIL", "caught": wb_planted_ok, "actual_hash": h_wb_p}),
    ("source-admission/wrong-blob/honest", "PASS", wb_honest_ok, e_wb_h, {"detail": msg_wb_h, "hash": h_wb_h}),
    ("source-admission/changed-input/planted", "FAIL", ch_planted_ok, e_ch_p, {"detail": msg_ch_p, "new_api_compiled": rc_ch_compile == 0, "expected_gate_outcome": "FAIL", "caught": ch_planted_ok}),
    ("source-admission/changed-input/honest", "PASS", ch_honest_ok, e_ch_h, {"detail": msg_ch_h, "hash": unchanged_hash}),
]

inputs = {
    **locks_before,
    "docs/delivery/v0_source_hashes.toml": b3_file("docs/delivery/v0_source_hashes.toml"),
    "planning/tools/verify_bd_005_03_source_admission.py": b3_file(__file__),
}

all_ok = locks_unchanged
log_lines = []
for stage, expected_outcome, ok, elapsed_ms, detail in arms:
    all_ok &= ok
    if not ok:
        print(f"FAIL {stage}: {detail}", file=sys.stderr)
    # Per BD-005.03 / D1P-017: planted arms record their expected gate status ("Unavailable"/"FAIL") and refusal=null.
    actual_outcome = expected_outcome if ok else "FAIL"
    log_lines.append(
        {
            "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
            "run": "verify_bd_005_03_source_admission",
            "bead": "BD-005.03",
            "journey": None,
            "stage": stage,
            "crate": "fs-blake3",
            "git_rev": head,
            "inputs": inputs,
            "outcome": actual_outcome,
            "refusal": None,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
            "elapsed_ms": elapsed_ms,
            "detail": detail,
        }
    )

log_path = os.path.join(out, "log.jsonl")
payload = ("\n".join(json.dumps(r, sort_keys=True) for r in log_lines) + "\n").encode("utf-8")
with open(log_path, "wb") as f:
    f.write(payload)

print(
    json.dumps(
        {
            "all_ok": all_ok,
            "locks_unchanged": locks_unchanged,
            "arms": {stage: {"ok": ok, "gate_outcome": expected_outcome} for stage, expected_outcome, ok, _, _ in arms},
            "log_path": log_path,
            "log_blake3": b3(payload),
        },
        indent=2,
    )
)
sys.exit(0 if all_ok else 1)
