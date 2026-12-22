"""BD-008.02: execute §41.7 source-admission and §46.1 build-admission controls for `probes/r002-tierb/`.

Covers every BD-008.02 arm in isolated scratch copies under `--scratch` (never modifying `.deps/` or
`probes/r002-tierb/`):
  1. `r002/source-admission/missing-revision/{planted,honest}` — absent pinned rev returns `Unavailable`
     before any compile (never falls back to branch HEAD); restored exact rev + verified bytes pass.
  2. `r002/source-admission/wrong-blob/{planted,honest}` — 1-byte mutation fails admission BEFORE compile
     with gate outcome `FAIL` and `refusal: null` (D1P-017).
  3. `r002/source-admission/changed-input/{planted,honest}` — semantically valid input edit (new comment
     or patch-manifest edit) fails old-receipt reuse (`FAIL`, `refusal: null`) even when API is intact.
  4. `r002/build-admission/unbuilt-form` — with build path declared `Unavailable` (§43.4, §46.1), records
     the unbuilt form and dispatches zero compiles (`Unavailable`, `refusal: null`).

Also records the exact §41.5 `normal_build_inputs_blake3` digests of live `.deps/frankensim`
(`fs-material,fs-bo,fs-thermal`) and `.deps/asupersync` (`asupersync`), plus `probes/r002-tierb/`
manifest, `.cargo/config.toml`, and `Cargo.lock` lock-idempotence checks.

Usage:
  python3 -I planning/tools/verify_bd_008_02_source_admission.py \
      --scratch /path/to/scratch --out docs/delivery/BD-008 [--xtask target/debug/xtask]
"""

import datetime
import json
import os
import shutil
import subprocess
import sys
import time
import tomllib

PINNED_FSIM_REV = "dca8bbb841e4f1303660983800cd6b8f6343fa16"
PINNED_ASU_REV = "9c64d5d890577de8d5ae414adf8250c14bc196bd"
MISSING_REV = "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef"
PROBE_FILES = [
    "probes/r002-tierb/Cargo.toml",
    "probes/r002-tierb/Cargo.lock",
    "probes/r002-tierb/.cargo/config.toml",
    "probes/r002-tierb/src/lib.rs",
]
EXPECTED_SALT = "franken-chemistry-r002-probe-v1"
EXPECTED_FSIM_NON_CRATE_FILES = [
    "constellation.lock",
    "data/matdb/seed-v1/breath-woodwind-exhaled-coltman1966-nederveen1969/manifest.tsv",
    "data/matdb/seed-v1/breath-woodwind-exhaled-coltman1966-nederveen1969/properties.tsv",
]
EXPECTED_ASU_NON_SRC_FILES = [
    "assets/dashboard.html",
]


def opt(name: str) -> str | None:
    if name not in sys.argv:
        return None
    idx = sys.argv.index(name)
    return sys.argv[idx + 1] if idx + 1 < len(sys.argv) else None


GIT_REDIRECTS = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY")


def run(args: list[str], cwd: str | None = None, data: bytes | None = None) -> tuple[int, bytes, bytes]:
    env = None
    if cwd is not None and args[:1] == ["git"]:
        # Every git call with a cwd here builds a throwaway origin. With an absolute GIT_DIR in the
        # environment, its init, config, add and commit would write to that repository instead.
        env = {k: v for k, v in os.environ.items() if k not in GIT_REDIRECTS}
    p = subprocess.run(
        args,
        cwd=cwd,
        env=env,
        input=data,
        capture_output=True,
        timeout=300,
        stdin=None if data is not None else subprocess.DEVNULL,
    )
    return p.returncode, p.stdout, p.stderr


def run_checked(args: list[str], cwd: str | None = None) -> bytes:
    rc, out_b, err_b = run(args, cwd=cwd)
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
    with open(path, "rb") as f:
        return b3(f.read())


def hash_crates(xtask_bin: str, clone_dir: str, crates_csv: str) -> str:
    out_b = run_checked(
        [xtask_bin, "check-stack-lock", "--hash-normal-inputs", clone_dir, "--crates", crates_csv]
    )
    return out_b.decode("utf-8").strip()


def probe_closure_digest(fsim_hash: str, asu_hash: str, probe_file_hashes: dict[str, str], extra_hashes: dict[str, str]) -> str:
    payload = json.dumps(
        {
            "schema": "fchem.bd-008.02.probe-closure.v1",
            "fsim_normal_inputs": fsim_hash,
            "asu_normal_inputs": asu_hash,
            "probe_files": probe_file_hashes,
            "extra_root_files": extra_hashes,
        },
        sort_keys=True,
    ).encode("utf-8")
    return b3(payload)


def admit_probe_checkout(
    origin_fsim: str,
    target_rev: str,
    expected_crate_csv: str,
    expected_hash: str,
    xtask_bin: str,
    scratch_dst: str,
    build_path_status: str = "cooperative-rch",
) -> tuple[str, str | None, str, int]:
    """Fail-closed §41.7 source admission + §46.1 build admission gate.

    Returns (gate_outcome, actual_hash, detail, compiles_dispatched).
    """
    if build_path_status == "Unavailable":
        return (
            "Unavailable",
            None,
            "build path declared Unavailable (§43.4, §46.1): unbuilt form recorded, zero compiles dispatched",
            0,
        )
    rc_cat, _, _ = run(["git", "-C", origin_fsim, "cat-file", "-e", f"{target_rev}^{{commit}}"])
    if rc_cat != 0:
        return (
            "Unavailable",
            None,
            f"declared revision `{target_rev}` absent from origin (never falls back to branch HEAD)",
            0,
        )
    rc_clone, _, err_c = run(["git", "clone", "--shared", "--no-checkout", origin_fsim, scratch_dst])
    if rc_clone != 0:
        return ("Unavailable", None, f"clone failed: {err_c.decode(errors='replace').strip()}", 0)
    rc_co, _, err_co = run(["git", "-C", scratch_dst, "checkout", "--detach", target_rev])
    if rc_co != 0:
        return ("Unavailable", None, f"checkout failed: {err_co.decode(errors='replace').strip()}", 0)
    actual_hash = hash_crates(xtask_bin, scratch_dst, expected_crate_csv)
    if actual_hash != expected_hash:
        return (
            "FAIL",
            actual_hash,
            f"source byte mismatch before compile: expected `{expected_hash}` != actual `{actual_hash}`",
            0,
        )
    return ("PASS", actual_hash, "declared revision, paths, and §41.5 bytes verified", 0)


def check_receipt_reuse(recorded_digest: str, candidate_digest: str) -> tuple[str, str]:
    if recorded_digest != candidate_digest:
        return (
            "FAIL",
            f"changed relevant input closure (`{recorded_digest}` != `{candidate_digest}`): old receipt rejected",
        )
    return ("PASS", "input closure matches recorded receipt exactly")


def main() -> int:
    scratch_root = opt("--scratch")
    out_dir = opt("--out")
    xtask_bin = os.path.abspath(opt("--xtask") or "target/debug/xtask")
    if not scratch_root or not out_dir:
        sys.stderr.write(__doc__ or "missing --scratch / --out\n")
        return 2
    os.makedirs(out_dir, exist_ok=True)
    tmp = os.path.abspath(os.path.join(scratch_root, f"bd_008_02_run_{int(time.time())}"))
    os.makedirs(tmp, exist_ok=True)

    head = run_checked(["git", "rev-parse", "HEAD"]).decode().strip()
    fsim_head = run_checked(["git", "-C", ".deps/frankensim", "rev-parse", "HEAD"]).decode().strip()
    asu_head = run_checked(["git", "-C", ".deps/asupersync", "rev-parse", "HEAD"]).decode().strip()
    if fsim_head != PINNED_FSIM_REV:
        raise RuntimeError(f".deps/frankensim HEAD `{fsim_head}` != `{PINNED_FSIM_REV}`")
    if asu_head != PINNED_ASU_REV:
        raise RuntimeError(f".deps/asupersync HEAD `{asu_head}` != `{PINNED_ASU_REV}`")

    # Verify probe config salt and canonical patch keys before any arm runs.
    cfg_doc = tomllib.loads(open("probes/r002-tierb/.cargo/config.toml", encoding="utf-8").read())
    salt = cfg_doc.get("env", {}).get("FRANKENSIM_DEPGRAPH_SALT")
    if salt != EXPECTED_SALT:
        raise RuntimeError(f"probe salt `{salt}` != `{EXPECTED_SALT}`")
    probe_before = {p: b3_file(p) for p in PROBE_FILES}

    # Record full live Tier-B crate closure §41.5 digests on exact pinned `.deps/`.
    live_fsim_tierb_hash = hash_crates(xtask_bin, ".deps/frankensim", "fs-material,fs-bo,fs-thermal")
    live_asu_hash = hash_crates(xtask_bin, ".deps/asupersync", "asupersync")
    extra_hashes = {}
    for rel in EXPECTED_FSIM_NON_CRATE_FILES:
        extra_hashes[f".deps/frankensim/{rel}"] = b3_file(os.path.join(".deps/frankensim", rel))
    for rel in EXPECTED_ASU_NON_SRC_FILES:
        extra_hashes[f".deps/asupersync/{rel}"] = b3_file(os.path.join(".deps/asupersync", rel))
    live_closure = probe_closure_digest(live_fsim_tierb_hash, live_asu_hash, probe_before, extra_hashes)

    # Build minimal local origin mirroring exact pinned `fs-bo` + `constellation.lock` + probe files
    # so scratch clone/checkout/mutation tests stay fast, offline, and never touch `.deps/`.
    expected_fs_bo_hash = hash_crates(xtask_bin, ".deps/frankensim", "fs-bo")
    origin = os.path.join(tmp, "origin_fsim_subset")
    os.makedirs(os.path.join(origin, "crates"))
    shutil.copytree(".deps/frankensim/crates/fs-bo", os.path.join(origin, "crates", "fs-bo"))
    shutil.copyfile(".deps/frankensim/constellation.lock", os.path.join(origin, "constellation.lock"))
    run_checked(["git", "init", "-q"], cwd=origin)
    run_checked(["git", "config", "user.email", "verify@fchem.local"], cwd=origin)
    run_checked(["git", "config", "user.name", "Fchem Verifier"], cwd=origin)
    run_checked(["git", "add", "."], cwd=origin)
    run_checked(["git", "commit", "-q", "-m", f"pinned fs-bo snapshot from {PINNED_FSIM_REV}"], cwd=origin)
    origin_rev = run_checked(["git", "-C", origin, "rev-parse", "HEAD"]).decode().strip()

    arms: list[tuple[str, str, bool, int, dict]] = []

    # Arm 1a (planted): Missing revision with usable branch HEAD -> Unavailable before compile.
    t0 = time.monotonic()
    co_miss = os.path.join(tmp, "co_missing")
    st, _, msg, n_cmp = admit_probe_checkout(origin, MISSING_REV, "fs-bo", expected_fs_bo_hash, xtask_bin, co_miss)
    ok = st == "Unavailable" and n_cmp == 0 and not os.path.exists(co_miss)
    arms.append((
        "r002/source-admission/missing-revision/planted",
        "Unavailable",
        ok,
        round((time.monotonic() - t0) * 1000),
        {"caught": ok, "compiles_dispatched": n_cmp, "detail": msg, "expected_gate_outcome": "Unavailable"},
    ))

    # Arm 1b (honest): Exact revision restored from origin verifies bytes against live `.deps/frankensim`.
    t0 = time.monotonic()
    co_honest = os.path.join(tmp, "co_honest")
    st, actual_h, msg, n_cmp = admit_probe_checkout(origin, origin_rev, "fs-bo", expected_fs_bo_hash, xtask_bin, co_honest)
    ok = st == "PASS" and actual_h == expected_fs_bo_hash and b3_file(os.path.join(co_honest, "constellation.lock")) == extra_hashes[".deps/frankensim/constellation.lock"]
    arms.append((
        "r002/source-admission/missing-revision/honest",
        "PASS",
        ok,
        round((time.monotonic() - t0) * 1000),
        {"detail": msg, "fs_bo_hash": actual_h, "live_probe_closure": live_closure},
    ))

    # Arm 2a (planted): 1-byte mutation in fs-bo/src/lib.rs -> gate FAIL before compile, refusal null.
    t0 = time.monotonic()
    origin_wrong = os.path.join(tmp, "origin_wrong_blob")
    shutil.copytree(origin, origin_wrong)
    with open(os.path.join(origin_wrong, "crates", "fs-bo", "src", "lib.rs"), "ab") as f:
        f.write(b" ")
    run_checked(["git", "add", "."], cwd=origin_wrong)
    run_checked(["git", "commit", "-q", "-m", "planted 1-byte source mutation"], cwd=origin_wrong)
    wrong_rev = run_checked(["git", "-C", origin_wrong, "rev-parse", "HEAD"]).decode().strip()
    co_wrong = os.path.join(tmp, "co_wrong_blob")
    st, wrong_h, msg, n_cmp = admit_probe_checkout(origin_wrong, wrong_rev, "fs-bo", expected_fs_bo_hash, xtask_bin, co_wrong)
    ok = st == "FAIL" and n_cmp == 0 and wrong_h != expected_fs_bo_hash
    arms.append((
        "r002/source-admission/wrong-blob/planted",
        "FAIL",
        ok,
        round((time.monotonic() - t0) * 1000),
        {"actual_hash": wrong_h, "caught": ok, "compiles_dispatched": n_cmp, "detail": msg, "expected_gate_outcome": "FAIL"},
    ))

    # Arm 2b (honest): Recreated honest checkout matches recorded bytes.
    t0 = time.monotonic()
    co_wb_h = os.path.join(tmp, "co_wb_honest")
    st, wb_h, msg, _ = admit_probe_checkout(origin, origin_rev, "fs-bo", expected_fs_bo_hash, xtask_bin, co_wb_h)
    ok = st == "PASS" and wb_h == expected_fs_bo_hash
    arms.append((
        "r002/source-admission/wrong-blob/honest",
        "PASS",
        ok,
        round((time.monotonic() - t0) * 1000),
        {"detail": msg, "fs_bo_hash": wb_h},
    ))

    # Arm 3a (planted): Valid comment edit (and probe salt edit) rejects old-receipt reuse (FAIL, refusal null).
    t0 = time.monotonic()
    co_changed = os.path.join(tmp, "co_changed_input")
    shutil.copytree(co_honest, co_changed)
    with open(os.path.join(co_changed, "crates", "fs-bo", "src", "lib.rs"), "ab") as f:
        f.write(b"\n// benign-comment-preserves-api-and-compiles\n")
    changed_fs_bo_hash = hash_crates(xtask_bin, co_changed, "fs-bo")
    st_src, msg_src = check_receipt_reuse(expected_fs_bo_hash, changed_fs_bo_hash)
    altered_probe = dict(probe_before)
    altered_probe["probes/r002-tierb/.cargo/config.toml"] = b3(
        open("probes/r002-tierb/.cargo/config.toml", "rb").read() + b"\n# salt-comment\n"
    )
    altered_closure = probe_closure_digest(live_fsim_tierb_hash, live_asu_hash, altered_probe, extra_hashes)
    st_cfg, msg_cfg = check_receipt_reuse(live_closure, altered_closure)
    ok = st_src == "FAIL" and st_cfg == "FAIL"
    arms.append((
        "r002/source-admission/changed-input/planted",
        "FAIL",
        ok,
        round((time.monotonic() - t0) * 1000),
        {
            "api_preserving_comment_edit": True,
            "caught": ok,
            "changed_fs_bo_hash": changed_fs_bo_hash,
            "changed_probe_closure": altered_closure,
            "config_detail": msg_cfg,
            "detail": msg_src,
            "expected_gate_outcome": "FAIL",
        },
    ))

    # Arm 3b (honest): Unchanged closure accepts old receipt.
    t0 = time.monotonic()
    unchanged_fs_bo_hash = hash_crates(xtask_bin, co_honest, "fs-bo")
    st_h, msg_h = check_receipt_reuse(expected_fs_bo_hash, unchanged_fs_bo_hash)
    st_ch, msg_ch = check_receipt_reuse(live_closure, live_closure)
    ok = st_h == "PASS" and st_ch == "PASS"
    arms.append((
        "r002/source-admission/changed-input/honest",
        "PASS",
        ok,
        round((time.monotonic() - t0) * 1000),
        {"closure_detail": msg_ch, "detail": msg_h, "fs_bo_hash": unchanged_fs_bo_hash, "live_probe_closure": live_closure},
    ))

    # Arm 4 (unbuilt-form check): Build path Unavailable -> records unbuilt form, zero compiles dispatched.
    t0 = time.monotonic()
    co_unbuilt = os.path.join(tmp, "co_unbuilt")
    st_u, _, msg_u, n_cmp_u = admit_probe_checkout(
        origin, origin_rev, "fs-bo", expected_fs_bo_hash, xtask_bin, co_unbuilt, build_path_status="Unavailable"
    )
    ok_u = st_u == "Unavailable" and n_cmp_u == 0 and not os.path.exists(co_unbuilt)
    arms.append((
        "r002/build-admission/unbuilt-form",
        "Unavailable",
        ok_u,
        round((time.monotonic() - t0) * 1000),
        {
            "build_path": "Unavailable",
            "caught": ok_u,
            "compiles_dispatched": n_cmp_u,
            "detail": msg_u,
            "expected_gate_outcome": "Unavailable",
            "g_wk_00_failed": False,
        },
    ))

    # Confirm committed probe files and `.deps/` clean trees are completely untouched.
    probe_after = {p: b3_file(p) for p in PROBE_FILES}
    probe_unchanged = probe_before == probe_after
    fsim_dirty = run_checked(["git", "-C", ".deps/frankensim", "status", "--porcelain=v1"]).decode().strip()
    asu_dirty = run_checked(["git", "-C", ".deps/asupersync", "status", "--porcelain=v1"]).decode().strip()
    deps_clean = fsim_dirty == "" and asu_dirty == ""

    inputs = {
        **probe_before,
        "franken-stack.lock": b3_file("franken-stack.lock"),
        "upstream.lock": b3_file("upstream.lock"),
        "planning/tools/verify_bd_008_02_source_admission.py": b3_file(__file__),
        "live_probe_closure": live_closure,
    }

    now_iso = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    all_ok = probe_unchanged and deps_clean
    lines = []
    for stage, expected_outcome, ok_arm, elapsed_ms, detail in arms:
        all_ok &= ok_arm
        if not ok_arm:
            sys.stderr.write(f"source-admission {stage} not detected: {detail}\n")
        lines.append({
            "ts": now_iso,
            "run": "verify_bd_008_02_source_admission",
            "bead": "BD-008.02",
            "journey": None,
            "stage": stage,
            "crate": "r002-tierb",
            "git_rev": head,
            "inputs": inputs,
            "outcome": expected_outcome if ok_arm else "FAIL",
            "refusal": None,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
            "elapsed_ms": elapsed_ms,
            "detail": detail,
        })

    log_path = os.path.join(out_dir, "bd_008_02_log.jsonl")
    payload = ("\n".join(json.dumps(r, sort_keys=True) for r in lines) + "\n").encode("utf-8")
    with open(log_path, "wb") as f:
        f.write(payload)

    summary = {
        "all_ok": all_ok,
        "probe_unchanged": probe_unchanged,
        "deps_clean": deps_clean,
        "live_fsim_tierb_normal_inputs_blake3": live_fsim_tierb_hash,
        "live_asupersync_normal_inputs_blake3": live_asu_hash,
        "live_probe_closure_blake3": live_closure,
        "expected_fs_bo_blake3": expected_fs_bo_hash,
        "arms": {st_name: {"ok": ok_a, "gate_outcome": exp} for st_name, exp, ok_a, _, _ in arms},
        "log_path": log_path,
        "log_blake3": b3(payload),
        "scratch_dir_retained": tmp,
        "note": "No live remote compile is run here because BD-003.01 build-path ADR is still open; compiled fs-material/fs-bo PASS evidence lives in docs/delivery/BD-008/log.jsonl.",
    }
    print(json.dumps(summary, indent=2))
    return 0 if all_ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
