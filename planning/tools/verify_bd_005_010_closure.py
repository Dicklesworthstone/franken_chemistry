"""BD-005.02 / BD-010.01: verify tests/admission-smoke/ lock discipline (honest + planted) and V0 closure (honest + planted).

Usage: python3 -I planning/tools/verify_bd_005_010_closure.py --out docs/delivery/BD-005_BD-010
"""
import collections
import datetime
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time

T0 = time.monotonic()
V0_CRATES = [
    "fs-qty",
    "fs-blake3",
    "fs-obs",
    "fs-ivl",
    "fs-math",
    "fs-evidence",
    "fs-matdb",
]
EXTRA_FS_CRATES = ["fs-thermochem", "fs-vvreg"]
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


def run(args, cwd=None, data=None):
    p = subprocess.run(
        args,
        cwd=cwd,
        input=data,
        capture_output=True,
        timeout=180,
        stdin=None if data is not None else subprocess.DEVNULL,
    )
    return p.returncode, p.stdout, p.stderr


def b3(data):
    rc, out_bytes, err_bytes = run(["b3sum", "--no-names"], data=data)
    if rc != 0:
        raise RuntimeError(f"b3sum failed (exit {rc}): {err_bytes.decode(errors='replace')}")
    return "b3:" + out_bytes.decode().strip()


def b3_file(path):
    return b3(open(path, "rb").read())


def walk_closure(meta: dict, root_name: str) -> dict:
    pkgs = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    matches = [p["id"] for p in meta["packages"] if p["name"] == root_name]
    if len(matches) != 1:
        raise RuntimeError(f"expected 1 package named {root_name}, found {len(matches)}")
    root_id = matches[0]
    seen = set()
    q = collections.deque([root_id])
    while q:
        cur = q.popleft()
        for dep in nodes[cur]["deps"]:
            kinds = dep.get("dep_kinds", [])
            if kinds and all(k.get("kind") == "dev" for k in kinds):
                continue
            did = dep["pkg"]
            if did not in seen:
                seen.add(did)
                q.append(did)
    asupersync = []
    registry = []
    for pid in sorted(seen):
        p = pkgs[pid]
        src = p.get("source") or ""
        if p["name"] == "asupersync":
            asupersync.append(f"{p['name']}@{p['version']} ({src})")
        if src.startswith("registry+"):
            registry.append(f"{p['name']}@{p['version']} ({src})")
    return {
        "crate": root_name,
        "transitive_deps": len(seen),
        "asupersync": asupersync,
        "registry": registry,
    }


out = opt("--out")
if not out:
    sys.exit(__doc__)
os.makedirs(out, exist_ok=True)
rc_head, head_bytes, head_err = run(["git", "rev-parse", "HEAD"])
if rc_head != 0:
    raise RuntimeError(f"git rev-parse HEAD failed: {head_err.decode(errors='replace')}")
head = head_bytes.decode().strip()

before_hashes = {p: b3_file(p) for p in LOCK_PATHS}

# Honest metadata resolution from inside tests/admission-smoke/ with --locked.
rc_meta, meta_out, meta_err = run(
    ["cargo", "metadata", "--format-version", "1", "--locked"],
    cwd="tests/admission-smoke",
)
if rc_meta != 0:
    print(f"FAIL cargo metadata --locked: {meta_err.decode(errors='replace')}", file=sys.stderr)
    sys.exit(1)
meta = json.loads(meta_out.decode("utf-8"))

after_hashes = {p: b3_file(p) for p in LOCK_PATHS}
locks_unchanged = before_hashes == after_hashes

# Planted lock-discipline arm (BD-005.02): mutate Cargo.lock in a scratch copy so --locked MUST fail.
with tempfile.TemporaryDirectory(prefix="fchem_bd005_lock_planted_") as tmp:
    scratch_ws = os.path.join(tmp, "admission-smoke")
    shutil.copytree("tests/admission-smoke", scratch_ws, ignore=shutil.ignore_patterns("target", "a-star-check"))
    # Create dummy LICENSE at ../../LICENSE relative to scratch_ws/tier-a-smoke
    shutil.copyfile("LICENSE", os.path.join(tmp, "LICENSE"))
    # Point license-file to ../LICENSE in scratch copy so manifest itself is valid before lock check.
    ws_toml = os.path.join(scratch_ws, "Cargo.toml")
    txt = open(ws_toml, "r", encoding="utf-8").read().replace('license-file = "../../LICENSE"', 'license-file = "../LICENSE"')
    txt = txt.replace('exclude = ["a-star-check"]', 'exclude = []')
    open(ws_toml, "w", encoding="utf-8").write(txt)
    # Bump member version in scratch Cargo.toml so Cargo.lock mismatches under --locked.
    open(ws_toml, "w", encoding="utf-8").write(txt.replace('version = "0.1.0"', 'version = "0.1.1"'))
    rc_planted, _, err_planted = run(
        ["cargo", "metadata", "--format-version", "1", "--locked"],
        cwd=scratch_ws,
    )
    planted_err_str = err_planted.decode("utf-8", errors="replace").strip()
    lock_planted_caught = rc_planted != 0 and ("lock" in planted_err_str.lower() or "needs to be updated" in planted_err_str.lower())

# Honest V0 + V1/FD-05 + tier-a-smoke closure walks.
v0_reports = [walk_closure(meta, name) for name in V0_CRATES]
extra_reports = [walk_closure(meta, name) for name in EXTRA_FS_CRATES]
tier_a_report = walk_closure(meta, "tier-a-smoke")

# Planted closure arm (BD-010.01): inject a synthetic registry package into fs-qty's scratch metadata closure.
planted_meta = json.loads(meta_out.decode("utf-8"))
fake_pkg_id = "registry+https://github.com/rust-lang/crates.io-index#planted-reg@0.0.1"
planted_meta["packages"].append(
    {
        "id": fake_pkg_id,
        "name": "planted-reg",
        "version": "0.0.1",
        "source": "registry+https://github.com/rust-lang/crates.io-index",
    }
)
planted_meta["resolve"]["nodes"].append({"id": fake_pkg_id, "deps": []})
qty_id = [p["id"] for p in planted_meta["packages"] if p["name"] == "fs-qty"][0]
for node in planted_meta["resolve"]["nodes"]:
    if node["id"] == qty_id:
        node["deps"].append({"pkg": fake_pkg_id, "dep_kinds": [{"kind": None}]})
planted_qty = walk_closure(planted_meta, "fs-qty")
closure_planted_caught = len(planted_qty["registry"]) == 1

inputs = {
    **before_hashes,
    "planning/tools/verify_bd_005_010_closure.py": b3_file(__file__),
}

rows = []
for rep in v0_reports:
    ok = len(rep["asupersync"]) == 0 and len(rep["registry"]) == 0
    rows.append((f"g-sub-03/closure/{rep['crate']}", rep["crate"], ok, rep))
for rep in extra_reports:
    ok = len(rep["asupersync"]) == 0 and len(rep["registry"]) == 0
    rows.append((f"g-sub-03/closure/{rep['crate']}", rep["crate"], ok, rep))
rows.append(
    (
        "g-sub-03/closure/tier-a-smoke-asupersync-free",
        "tier-a-smoke",
        len(tier_a_report["asupersync"]) == 0,
        tier_a_report,
    )
)
rows.append(
    (
        "g-sub-03/closure/planted-registry-in-v0",
        "fs-qty",
        closure_planted_caught,
        {"caught": closure_planted_caught, "detected_registry": planted_qty["registry"]},
    )
)
rows.append(
    (
        "g-sub-01/lock-idempotence",
        None,
        locks_unchanged,
        {"before": before_hashes, "after": after_hashes},
    )
)
rows.append(
    (
        "g-sub-01/lock-planted-fails",
        None,
        lock_planted_caught,
        {"rc": rc_planted, "stderr_head": planted_err_str[:240]},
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
            "run": "verify_bd_005_010_closure",
            "bead": "BD-010.01",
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
payload = ("\n".join(json.dumps(row, sort_keys=True) for row in lines) + "\n").encode("utf-8")
with open(log_path, "wb") as f:
    f.write(payload)

summary = {
    "locks_unchanged": locks_unchanged,
    "lock_planted_caught": lock_planted_caught,
    "closure_planted_caught": closure_planted_caught,
    "v0_reports": v0_reports,
    "extra_reports": extra_reports,
    "tier_a_asupersync_count": len(tier_a_report["asupersync"]),
    "tier_a_transitive_deps": tier_a_report["transitive_deps"],
    "log_blake3": b3(payload),
}
print(json.dumps(summary, indent=2))
sys.exit(0 if all_ok else 1)
