"""BD-010.02: compute V0 per-crate & row-level §41.5 normal_build_inputs_blake3 hashes via xtask, with planted arms.

Usage: python3 -I planning/tools/verify_bd_010_02_source_hashes.py --checkout PATH --out docs/delivery/BD-010.02
"""
import datetime
import json
import os
import shutil
import subprocess
import sys
import tempfile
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
FD_ROWS = [
    ("FD-01", ["fs-qty", "fs-blake3", "fs-obs", "fs-ivl", "fs-math"]),
    ("FD-02", ["fs-evidence"]),
    ("FD-03", ["fs-matdb"]),
    ("FD-04", ["fs-thermochem"]),
    ("FD-05", ["fs-vvreg"]),
    ("FD-08", ["fs-eproc"]),
    ("FD-09", ["fs-package", "fs-checker", "fs-crosswalk"]),
    ("FD-10", ["fs-govern"]),
    ("FD-15", ["fs-mms", "fs-casebook", "fs-detaudit"]),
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


def b3(data):
    rc, out_b, err_b = run(["b3sum", "--no-names"], data=data)
    if rc != 0:
        raise RuntimeError(f"b3sum failed ({rc}): {err_b.decode(errors='replace')}")
    return "b3:" + out_b.decode().strip()


def hash_inputs(xtask_bin: str, clone_dir: str, crates: list[str]) -> str:
    rc, out_b, err_b = run(
        [
            xtask_bin,
            "check-stack-lock",
            "--hash-normal-inputs",
            clone_dir,
            "--crates",
            ",".join(crates),
        ]
    )
    if rc != 0:
        raise RuntimeError(
            f"xtask --hash-normal-inputs failed for {crates} ({rc}): {err_b.decode(errors='replace')}"
        )
    digest = out_b.decode("utf-8").strip()
    if not digest.startswith("b3:") or len(digest) != 67:
        raise RuntimeError(f"unexpected digest `{digest}` for {crates}")
    return digest


checkout = opt("--checkout")
out = opt("--out")
xtask_bin = opt("--xtask") or "target/debug/xtask"
if not checkout or not out:
    sys.exit(__doc__)
os.makedirs(out, exist_ok=True)

rc_head, head_b, head_err = run(["git", "rev-parse", "HEAD"])
if rc_head != 0:
    raise RuntimeError(f"git rev-parse HEAD failed: {head_err.decode(errors='replace')}")
head = head_b.decode().strip()

# Verify checkout is at the exact pinned FrankenSim rev.
rc_pin, pin_b, pin_err = run(["git", "-C", checkout, "rev-parse", "HEAD"])
if rc_pin != 0:
    raise RuntimeError(f"git rev-parse HEAD in `{checkout}` failed: {pin_err.decode(errors='replace')}")
actual_rev = pin_b.decode().strip()
if actual_rev != PINNED_REV:
    raise RuntimeError(f"checkout rev `{actual_rev}` != pinned `{PINNED_REV}`")

# 1. Per-crate V0 hashes computed TWICE to prove determinism.
v0_hashes = {}
v0_recompute_ok = {}
for crate in V0_CRATES:
    h1 = hash_inputs(xtask_bin, checkout, [crate])
    h2 = hash_inputs(xtask_bin, checkout, [crate])
    v0_hashes[crate] = h1
    v0_recompute_ok[crate] = h1 == h2

# 2. Row-level hashes for FD-01..05, FD-08..10, FD-15, FD-18 (matching BD-004 / BD-605).
row_hashes = {}
for row_id, crates in FD_ROWS:
    h1 = hash_inputs(xtask_bin, checkout, crates)
    h2 = hash_inputs(xtask_bin, checkout, crates)
    if h1 != h2:
        raise RuntimeError(f"non-deterministic row hash for {row_id}: {h1} != {h2}")
    row_hashes[row_id] = h1

# 3. Planted integrity arm: 1-byte edit to fs-qty/src/lib.rs in a scratch copy MUST change the hash.
with tempfile.TemporaryDirectory(prefix="fchem_bd010_02_tamper_") as tmp:
    scratch_qty = os.path.join(tmp, "crates", "fs-qty")
    shutil.copytree(os.path.join(checkout, "crates", "fs-qty"), scratch_qty)
    honest_copy = hash_inputs(xtask_bin, tmp, ["fs-qty"])
    lib_rs = os.path.join(scratch_qty, "src", "lib.rs")
    raw = open(lib_rs, "rb").read()
    with open(lib_rs, "wb") as f:
        f.write(raw + b"\n// planted-1-byte-tamper\n")
    tampered_hash = hash_inputs(xtask_bin, tmp, ["fs-qty"])
    tamper_ok = (honest_copy == v0_hashes["fs-qty"]) and (tampered_hash != v0_hashes["fs-qty"])

# 4. Boundary-separation arm (§41.5): path `src/a` + bytes `bc` vs path `src/ab` + bytes `c`.
with tempfile.TemporaryDirectory(prefix="fchem_bd010_02_bound_") as tmp:
    a_dir = os.path.join(tmp, "a")
    b_dir = os.path.join(tmp, "b")
    os.makedirs(os.path.join(a_dir, "src"))
    os.makedirs(os.path.join(b_dir, "src"))
    manifest = '[package]\nname = "syn-crate"\nversion = "0.1.0"\n[dependencies]\n[features]\n'
    open(os.path.join(a_dir, "Cargo.toml"), "w", encoding="utf-8").write(manifest)
    open(os.path.join(b_dir, "Cargo.toml"), "w", encoding="utf-8").write(manifest)
    open(os.path.join(a_dir, "src", "a"), "wb").write(b"bc")
    open(os.path.join(b_dir, "src", "ab"), "wb").write(b"c")
    hb_a = hash_inputs(xtask_bin, a_dir, ["syn-crate"])
    hb_b = hash_inputs(xtask_bin, b_dir, ["syn-crate"])
    boundary_ok = hb_a != hb_b

# 5. Canonical-TOML reordering & inline-vs-standard table equivalence arm (§41.5).
with tempfile.TemporaryDirectory(prefix="fchem_bd010_02_toml_") as tmp:
    t1_dir = os.path.join(tmp, "t1")
    t2_dir = os.path.join(tmp, "t2")
    os.makedirs(os.path.join(t1_dir, "src"))
    os.makedirs(os.path.join(t2_dir, "src"))
    open(os.path.join(t1_dir, "src", "lib.rs"), "wb").write(b"pub fn x() {}\n")
    open(os.path.join(t2_dir, "src", "lib.rs"), "wb").write(b"pub fn x() {}\n")
    m1 = (
        '[package]\nname = "toml-eq"\nversion = "0.1.0"\n'
        '[dependencies]\n'
        'beta = { path = "../beta", default-features = false }\n'
        'alpha = "1.0"\n'
        '[features]\n'
        'z = ["a", "b"]\n'
        'default = []\n'
    )
    m2 = (
        '# reordered with comments and standard subtable\n'
        '[package]\nname = "toml-eq"\nversion = "0.1.0"\n'
        '[features]\n'
        'default = []\n'
        'z = ["a", "b"]\n'
        '[dependencies]\n'
        'alpha = "1.0"\n'
        '[dependencies.beta]\n'
        'default-features = false\n'
        'path = "../beta"\n'
    )
    open(os.path.join(t1_dir, "Cargo.toml"), "w", encoding="utf-8").write(m1)
    open(os.path.join(t2_dir, "Cargo.toml"), "w", encoding="utf-8").write(m2)
    ht_1 = hash_inputs(xtask_bin, t1_dir, ["toml-eq"])
    ht_2 = hash_inputs(xtask_bin, t2_dir, ["toml-eq"])
    canonical_toml_ok = ht_1 == ht_2

# Emit docs/delivery/v0_source_hashes.toml
toml_lines = [
    "# BD-010.02 V0 per-crate and FD-row §41.5 normal_build_inputs_blake3 source-hash baseline.",
    "# Domain: fchem-normal-build-inputs-v1 (tags 0x00/0x10/0x01/0x02/0x11; canonical TOML [dependencies]/[features]).",
    "# Computed directly through `xtask check-stack-lock --hash-normal-inputs` (byte-identical to BD-004/BD-020/BD-605).",
    "",
    'schema_version = "fchem.v0-source-hashes.v1"',
    'bead = "BD-010.02"',
    'project = "frankensim"',
    f'rev = "{PINNED_REV}"',
    'domain = "fchem-normal-build-inputs-v1"',
    "",
]
for crate in V0_CRATES:
    toml_lines.extend(
        [
            "[[v0_crate]]",
            f'name = "{crate}"',
            f'normal_build_inputs_blake3 = "{v0_hashes[crate]}"',
            "",
        ]
    )
for row_id, crates in FD_ROWS:
    crates_toml = ", ".join(f'"{c}"' for c in crates)
    toml_lines.extend(
        [
            "[[fd_row]]",
            f'id = "{row_id}"',
            f"crates = [{crates_toml}]",
            f'normal_build_inputs_blake3 = "{row_hashes[row_id]}"',
            "",
        ]
    )

baseline_path = "docs/delivery/v0_source_hashes.toml"
baseline_bytes = ("\n".join(toml_lines)).encode("utf-8")
with open(baseline_path, "wb") as f:
    f.write(baseline_bytes)

inputs = {
    baseline_path: b3(baseline_bytes),
    "franken-stack.lock": b3(open("franken-stack.lock", "rb").read()),
    "planning/tools/verify_bd_010_02_source_hashes.py": b3(open(__file__, "rb").read()),
}

rows = []
for crate in V0_CRATES:
    ok = v0_recompute_ok[crate]
    rows.append(
        (
            f"g-sub-03/source-hash/{crate}",
            crate,
            ok,
            {"rev": PINNED_REV, "normal_build_inputs_blake3": v0_hashes[crate], "recompute_equal": ok},
        )
    )
rows.append(
    (
        "g-sub-03/source-hash/planted-tamper",
        "fs-qty",
        tamper_ok,
        {"honest": honest_copy, "tampered": tampered_hash, "detected": tamper_ok},
    )
)
rows.append(
    (
        "g-sub-03/source-hash/boundary-separation",
        None,
        boundary_ok,
        {"a_bc": hb_a, "ab_c": hb_b, "distinct": boundary_ok},
    )
)
rows.append(
    (
        "g-sub-03/source-hash/canonical-toml-equivalence",
        None,
        canonical_toml_ok,
        {"inline": ht_1, "reordered_standard": ht_2, "equal": canonical_toml_ok},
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
            "run": "verify_bd_010_02_source_hashes",
            "bead": "BD-010.02",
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
            "baseline_path": baseline_path,
            "baseline_blake3": b3(baseline_bytes),
            "log_path": log_path,
            "log_blake3": b3(payload),
            "v0_hashes": v0_hashes,
            "row_hashes": row_hashes,
            "tamper_ok": tamper_ok,
            "boundary_ok": boundary_ok,
            "canonical_toml_ok": canonical_toml_ok,
        },
        indent=2,
    )
)
sys.exit(0 if all_ok else 1)
