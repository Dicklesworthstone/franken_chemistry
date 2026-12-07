"""BD-010.03: generate V0 rustdoc-JSON twice cleanly through plain cargo (rch), prove byte-identity, and extract BD-605 TSV baseline.

Usage: python3 -I planning/tools/verify_bd_010_03_rustdoc_baseline.py --scratch DIR --out docs/delivery/BD-010.03
"""
import datetime
import json
import os
import subprocess
import sys
import time

T0 = time.monotonic()
PINNED_REV = "dca8bbb841e4f1303660983800cd6b8f6343fa16"
V0_CRATES = [
    "fs-qty",
    "fs-blake3",
    "fs-obs",
    "fs-ivl",
    "fs-math",
    "fs-evidence",
    "fs-matdb",
]


def opt(name):
    if name not in sys.argv:
        return None
    idx = sys.argv.index(name)
    return sys.argv[idx + 1] if idx + 1 < len(sys.argv) else None


def run(args, cwd=None, data=None, env=None):
    p = subprocess.run(
        args,
        cwd=cwd,
        input=data,
        capture_output=True,
        timeout=600,
        env=env,
        stdin=None if data is not None else subprocess.DEVNULL,
    )
    return p.returncode, p.stdout, p.stderr


def b3(data: bytes) -> str:
    rc, out_b, err_b = run(["b3sum", "--no-names"], data=data)
    if rc != 0:
        raise RuntimeError(f"b3sum failed ({rc}): {err_b.decode(errors='replace')}")
    return "b3:" + out_b.decode().strip()


def b3_file(path: str) -> str:
    return b3(open(path, "rb").read())


def first_diff_offset(a: bytes, b: bytes) -> int | None:
    n = min(len(a), len(b))
    for i in range(n):
        if a[i] != b[i]:
            return i
    return n if len(a) != len(b) else None


def check_pair_deterministic(a: bytes, b: bytes) -> tuple[bool, int | None]:
    off = first_diff_offset(a, b)
    return off is None, off


scratch = opt("--scratch")
out = opt("--out")
xtask_bin = opt("--xtask") or "target/debug/xtask"
if not scratch or not out:
    sys.exit(__doc__)
os.makedirs(out, exist_ok=True)
run1_target = os.path.join(scratch, "run1_target")
run2_target = os.path.join(scratch, "run2_target")
os.makedirs(run1_target, exist_ok=True)
os.makedirs(run2_target, exist_ok=True)

rc_head, head_b, head_err = run(["git", "rev-parse", "HEAD"])
if rc_head != 0:
    raise RuntimeError(f"git rev-parse HEAD failed: {head_err.decode(errors='replace')}")
head = head_b.decode().strip()

lock_path = "tests/admission-smoke/Cargo.lock"
lock_before = b3_file(lock_path)

env = dict(os.environ)
env.setdefault(
    "RCH_WORKERS",
    "vmi1227854,vmi1153651,vmi1167313,vmi1152480,vmi1264463,hz2,vmi1149989",
)
env["RCH_CHECK_SLOTS"] = "1"
env["RCH_PRIORITY"] = "high"

rows = []
crate_records = []
extract_args = []
all_ok = True

for crate in V0_CRATES:
    mod_name = crate.replace("-", "_")
    pair_bytes = []
    pair_hashes = []
    pair_paths = []
    for run_idx, tdir in enumerate((run1_target, run2_target), start=1):
        t_step = time.monotonic()
        rc, _, err_b = run(
            [
                "cargo",
                "rustdoc",
                "-j",
                "1",
                "-p",
                crate,
                "--locked",
                "--manifest-path",
                "tests/admission-smoke/Cargo.toml",
                "--target-dir",
                tdir,
                "--",
                "-Z",
                "unstable-options",
                "--output-format",
                "json",
            ],
            env=env,
        )
        elapsed_ms = round((time.monotonic() - t_step) * 1000)
        doc_path = os.path.join(tdir, "doc", f"{mod_name}.json")
        if rc != 0 or not os.path.isfile(doc_path):
            all_ok = False
            msg = err_b.decode("utf-8", errors="replace").strip()[-500:]
            print(f"FAIL cargo rustdoc {crate} run{run_idx} (rc={rc}): {msg}", file=sys.stderr)
            rows.append(
                (
                    f"g-sub-03/rustdoc/{crate}/run{run_idx}",
                    crate,
                    False,
                    elapsed_ms,
                    {"rc": rc, "error": msg},
                )
            )
            break
        raw = open(doc_path, "rb").read()
        h = b3(raw)
        pair_bytes.append(raw)
        pair_hashes.append(h)
        pair_paths.append(doc_path)
        rows.append(
            (
                f"g-sub-03/rustdoc/{crate}/run{run_idx}",
                crate,
                True,
                elapsed_ms,
                {"bytes": len(raw), "rustdoc_json_blake3": h, "target_dir_tag": f"run{run_idx}"},
            )
        )
    if len(pair_bytes) == 2:
        # 1. Extract canonical BD-605 public-item TSV independently from run1 and run2 (zero path dependence).
        rc_e1, tsv1_b, err_e1 = run(
            [xtask_bin, "upstream-audit", "--extract-rustdoc", f"{crate}={pair_paths[0]}"]
        )
        rc_e2, tsv2_b, err_e2 = run(
            [xtask_bin, "upstream-audit", "--extract-rustdoc", f"{crate}={pair_paths[1]}"]
        )
        if rc_e1 != 0 or rc_e2 != 0:
            all_ok = False
            print(
                f"FAIL extract-rustdoc {crate}: rc1={rc_e1} ({err_e1.decode(errors='replace')}) rc2={rc_e2} ({err_e2.decode(errors='replace')})",
                file=sys.stderr,
            )
            continue
        tsv_ident, tsv_diff_off = check_pair_deterministic(tsv1_b, tsv2_b)
        # 2. Verify raw rustdoc JSON has zero compiler/HashMap/timestamp drift beyond the distinct --target-dir path
        #    rustdoc embeds into `external_crates.*.path` for dependency .rmeta files.
        norm1 = pair_bytes[0].replace(run1_target.encode("utf-8"), b"<TARGET_DIR>")
        norm2 = pair_bytes[1].replace(run2_target.encode("utf-8"), b"<TARGET_DIR>")
        raw_norm_ident, raw_diff_off = check_pair_deterministic(norm1, norm2)
        both_ok = tsv_ident and raw_norm_ident
        all_ok &= both_ok
        if not both_ok:
            print(
                f"FAIL non-deterministic rustdoc for {crate}: tsv_ident={tsv_ident} (off={tsv_diff_off}), "
                f"raw_norm_ident={raw_norm_ident} (off={raw_diff_off})",
                file=sys.stderr,
            )
        crate_records.append(
            {
                "crate": crate,
                "bytes": len(pair_bytes[0]),
                "run1_raw_blake3": pair_hashes[0],
                "run2_raw_blake3": pair_hashes[1],
                "run1_norm_json_blake3": b3(norm1),
                "run2_norm_json_blake3": b3(norm2),
                "run1_public_items_tsv_blake3": b3(tsv1_b),
                "run2_public_items_tsv_blake3": b3(tsv2_b),
                "byte_identical": both_ok,
                "raw_exact_identical": pair_bytes[0] == pair_bytes[1],
                "doc_path": pair_paths[0],
            }
        )
        extract_args.extend(["--extract-rustdoc", f"{crate}={pair_paths[0]}"])

# Planted determinism arm: mutate 1 byte of both normalized raw JSON and extracted public-item TSV and assert rejection.
planted_ok = False
planted_detail = {}
if crate_records:
    ref_bytes = open(crate_records[0]["doc_path"], "rb").read()
    mut = bytearray(ref_bytes)
    mut[0] ^= 0x01
    ident_p, off_p = check_pair_deterministic(ref_bytes, bytes(mut))
    rc_pt, ref_tsv_b, _ = run(
        [xtask_bin, "upstream-audit", "--extract-rustdoc", f"{crate_records[0]['crate']}={crate_records[0]['doc_path']}"]
    )
    tsv_mut_caught = False
    tsv_off_p = None
    if rc_pt == 0 and ref_tsv_b:
        mut_tsv = bytearray(ref_tsv_b)
        mut_tsv[0] ^= 0x01
        ident_tsv_p, tsv_off_p = check_pair_deterministic(ref_tsv_b, bytes(mut_tsv))
        tsv_mut_caught = (not ident_tsv_p) and (tsv_off_p == 0)
    planted_ok = (not ident_p) and (off_p == 0) and tsv_mut_caught
    planted_detail = {
        "crate": crate_records[0]["crate"],
        "raw_detected_mismatch": not ident_p,
        "raw_first_diff_offset": off_p,
        "tsv_detected_mismatch": tsv_mut_caught,
        "tsv_first_diff_offset": tsv_off_p,
    }
all_ok &= planted_ok
rows.append(
    (
        "g-sub-03/rustdoc/planted-byte-mismatch",
        crate_records[0]["crate"] if crate_records else None,
        planted_ok,
        0,
        planted_detail,
    )
)

lock_after = b3_file(lock_path)
lock_unchanged = lock_before == lock_after
all_ok &= lock_unchanged

baseline_tsv = "docs/delivery/v0_rustdoc_baseline.tsv"
item_counts = {}
baseline_tsv_b3 = None
if all_ok and len(crate_records) == len(V0_CRATES):
    rc_ext, _, err_ext = run(
        [xtask_bin, "upstream-audit", *extract_args, "--out", baseline_tsv]
    )
    if rc_ext != 0:
        all_ok = False
        print(
            f"FAIL xtask upstream-audit --extract-rustdoc ({rc_ext}): {err_ext.decode(errors='replace')}",
            file=sys.stderr,
        )
    else:
        tsv_bytes = open(baseline_tsv, "rb").read()
        # Prepend deterministic metadata header comments (V0Digests::parse_tsv skips `#` lines).
        header = (
            "# BD-010.03 V0 rustdoc-JSON public-item digest baseline (consumed by BD-605 `xtask upstream-audit`).\n"
            f"# project=frankensim rev={PINNED_REV} toolchain=nightly-2026-08-31\n"
            "# columns: crate\\titem_path\\tkind\\tsignature_digest\n"
        ).encode("utf-8")
        full_tsv = header + tsv_bytes
        with open(baseline_tsv, "wb") as f:
            f.write(full_tsv)
        baseline_tsv_b3 = b3(full_tsv)
        for line in tsv_bytes.decode("utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                k = line.split("\t")[0]
                item_counts[k] = item_counts.get(k, 0) + 1

# Emit docs/delivery/BD-010.03/rustdoc_digests.toml
toml_lines = [
    "# BD-010.03 twice-generated V0 rustdoc-JSON determinism receipt (plan §41.6 rule 3, G-SUB-03, G-SUB-105).",
    '# Build containment: "cooperative-exception" (ADR-120 / docs/delivery/BUILD_PATH.md).',
    "",
    'schema_version = "fchem.v0-rustdoc-baseline.v1"',
    'bead = "BD-010.03"',
    'project = "frankensim"',
    f'rev = "{PINNED_REV}"',
    'toolchain = "nightly-2026-08-31"',
    f'lock_before = "{lock_before}"',
    f'lock_after = "{lock_after}"',
    f'lock_unchanged = {"true" if lock_unchanged else "false"}',
    f'baseline_tsv = "{baseline_tsv}"',
    f'baseline_tsv_blake3 = "{baseline_tsv_b3 or "unwritten"}"',
    f'all_byte_identical = {"true" if all_ok else "false"}',
    "",
]
for rec in crate_records:
    toml_lines.extend(
        [
            "[[v0_crate]]",
            f'name = "{rec["crate"]}"',
            f'rustdoc_json_bytes = {rec["bytes"]}',
            f'run1_raw_blake3 = "{rec["run1_raw_blake3"]}"',
            f'run2_raw_blake3 = "{rec["run2_raw_blake3"]}"',
            f'run1_norm_json_blake3 = "{rec["run1_norm_json_blake3"]}"',
            f'run2_norm_json_blake3 = "{rec["run2_norm_json_blake3"]}"',
            f'run1_public_items_tsv_blake3 = "{rec["run1_public_items_tsv_blake3"]}"',
            f'run2_public_items_tsv_blake3 = "{rec["run2_public_items_tsv_blake3"]}"',
            f'raw_exact_identical = {"true" if rec["raw_exact_identical"] else "false"}',
            f'byte_identical = {"true" if rec["byte_identical"] else "false"}',
            f'public_items = {item_counts.get(rec["crate"], 0)}',
            "",
        ]
    )

receipt_path = os.path.join(out, "rustdoc_digests.toml")
receipt_bytes = ("\n".join(toml_lines)).encode("utf-8")
with open(receipt_path, "wb") as f:
    f.write(receipt_bytes)

inputs = {
    lock_path: lock_before,
    receipt_path: b3(receipt_bytes),
    "planning/tools/verify_bd_010_03_rustdoc_baseline.py": b3_file(__file__),
}
if baseline_tsv_b3:
    inputs[baseline_tsv] = baseline_tsv_b3

log_lines = []
for stage, crate, ok, elapsed_ms, detail in rows:
    log_lines.append(
        {
            "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
            "run": "verify_bd_010_03_rustdoc_baseline",
            "bead": "BD-010.03",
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
            "lock_unchanged": lock_unchanged,
            "planted_ok": planted_ok,
            "baseline_tsv": baseline_tsv,
            "baseline_tsv_blake3": baseline_tsv_b3,
            "item_counts": item_counts,
            "total_public_items": sum(item_counts.values()),
            "receipt_path": receipt_path,
            "receipt_blake3": b3(receipt_bytes),
            "log_path": log_path,
            "log_blake3": b3(payload),
        },
        indent=2,
    )
)
sys.exit(0 if all_ok else 1)
