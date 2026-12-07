#!/usr/bin/env python3
"""Verify BD-006 (G-SUB-02) singleton, closure, and fs-* rules live on BD-005's actual lock.

Runs the real `xtask check-runtime-identity` and `xtask check-substrate` binaries against live
`cargo metadata --format-version 1 --locked --manifest-path tests/admission-smoke/Cargo.toml`
and against three planted metadata mutations derived from that live metadata:
  1. BD-006.02: runtime-identity approved asupersync id (honest + planted wrong 0.6.2 id)
  2. BD-006.03: harness asupersync singleton count (honest 1x 0.7.0 + planted extra ^0.6 / 0.6.2)
  3. BD-006.04: tier-a-smoke zero-asupersync closure (honest 0 + planted asupersync dep)
  4. BD-006.05: fs-* at-most-one-per-name (honest unique + planted git-vs-path fs-blake3 split)

Writes scratch JSON under `target/bd006_scratch/` (gitignored; zero file deletions) and emits a
§56.0-compliant JSONL log checked by `xtask check-log`.
"""
from __future__ import annotations

import argparse
import copy
import datetime as dt
import json
import pathlib
import subprocess
import sys
import time


def b3_bytes(data: bytes) -> str:
    res = subprocess.run(["b3sum", "--no-names", "-"], input=data, capture_output=True, check=True)
    return "b3:" + res.stdout.decode("utf-8").strip()


def b3_file(path: pathlib.Path) -> str:
    return b3_bytes(path.read_bytes())


def git_rev(repo: pathlib.Path) -> str:
    rev = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip()
    if len(rev) != 40:
        raise RuntimeError(f"unexpected git HEAD: {rev!r}")
    return rev


def run_xtask_json(repo: pathlib.Path, args: list[str]) -> tuple[int, dict, str]:
    xtask = repo / "target/debug/xtask"
    if not xtask.is_file():
        raise RuntimeError(f"missing {xtask}; build xtask first")
    res = subprocess.run([str(xtask), *args], cwd=repo, capture_output=True, text=True)
    lines = [ln for ln in res.stdout.splitlines() if ln.strip().startswith("{")]
    if not lines:
        raise RuntimeError(
            f"xtask {' '.join(args)} emitted no JSON (rc={res.returncode}):\n"
            f"STDOUT:\n{res.stdout}\nSTDERR:\n{res.stderr}"
        )
    return res.returncode, json.loads(lines[-1]), res.stdout


def extract_rules(payload: dict) -> list[str]:
    findings = payload.get("findings") or []
    rules: list[str] = []
    for f in findings:
        if isinstance(f, dict):
            rules.append(str(f.get("rule", "")))
        elif isinstance(f, str):
            if f.startswith("[") and "]" in f:
                rules.append(f[1 : f.index("]")])
            else:
                rules.append(f)
    return rules


def make_log_line(
    *,
    run_id: str,
    bead: str,
    stage: str,
    rev: str,
    inputs: dict[str, str],
    outcome: str,
    elapsed_ms: int,
    extra: dict,
) -> dict:
    ts = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"
    row = {
        "ts": ts,
        "run": run_id,
        "bead": bead,
        "journey": None,
        "stage": stage,
        "crate": "xtask",
        "git_rev": rev,
        "inputs": inputs,
        "outcome": outcome,
        "refusal": None,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"wall_s": 120, "rss_mib": 2048, "cores": 2},
        "elapsed_ms": max(1, elapsed_ms),
    }
    row.update(extra)
    return row


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default=".", help="Repository root")
    ap.add_argument("--out", default="docs/delivery/BD-006", help="Output directory")
    ap.add_argument("--scratch", default="target/bd006_scratch", help="Scratch directory for metadata JSON")
    args = ap.parse_args()

    repo = pathlib.Path(args.repo).resolve()
    out_dir = (repo / args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    scratch_dir = (repo / args.scratch).resolve()
    scratch_dir.mkdir(parents=True, exist_ok=True)

    rev = git_rev(repo)
    run_id = f"bd-006-verify-{int(time.time())}"
    harness_manifest = repo / "tests/admission-smoke/Cargo.toml"
    harness_lock = repo / "tests/admission-smoke/Cargo.lock"
    runtime_identity = repo / "registries/runtime-identity.toml"
    stack_lock = repo / "franken-stack.lock"

    lock_before = b3_file(harness_lock)
    base_inputs = {
        "harness_lock": lock_before,
        "runtime_identity": b3_file(runtime_identity),
        "stack_lock": b3_file(stack_lock),
    }

    # Capture live cargo metadata from BD-005's actual locked workspace.
    t0 = time.monotonic()
    meta_proc = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", str(harness_manifest)],
        cwd=repo,
        capture_output=True,
        text=True,
    )
    if meta_proc.returncode != 0:
        raise RuntimeError(f"cargo metadata failed ({meta_proc.returncode}): {meta_proc.stderr}")
    lock_after = b3_file(harness_lock)
    if lock_after != lock_before:
        raise RuntimeError(f"tests/admission-smoke/Cargo.lock mutated: {lock_before} -> {lock_after}")

    live_meta_text = meta_proc.stdout
    live_meta = json.loads(live_meta_text)
    live_meta_path = scratch_dir / "harness_live_metadata.json"
    live_meta_path.write_text(live_meta_text, encoding="utf-8")
    live_meta_hash = b3_bytes(live_meta_text.encode("utf-8"))

    # Locate real packages in BD-005's lock.
    asup_pkgs = [p for p in live_meta["packages"] if p["name"] == "asupersync"]
    if len(asup_pkgs) != 1 or asup_pkgs[0]["version"] != "0.7.0":
        raise RuntimeError(f"expected exactly 1 asupersync 0.7.0 in harness metadata, got {asup_pkgs}")
    asup_id = asup_pkgs[0]["id"]

    runtime_smoke_pkg = next(p for p in live_meta["packages"] if p["name"] == "runtime-smoke")
    tier_a_pkg = next(p for p in live_meta["packages"] if p["name"] == "tier-a-smoke")
    fs_blake3_pkg = next(p for p in live_meta["packages"] if p["name"] == "fs-blake3")

    log_lines: list[dict] = []

    # ------------------------------------------------------------------
    # 1. BD-006.02: runtime-identity approved asupersync id (honest + planted)
    # ------------------------------------------------------------------
    t = time.monotonic()
    rc, payload, _ = run_xtask_json(
        repo,
        [
            "check-runtime-identity",
            "--no-rustdoc",
            "--metadata",
            f"harness={live_meta_path}",
            "--json",
        ],
    )
    ok_id_honest = rc == 0 and payload.get("ok") is True
    log_lines.append(
        make_log_line(
            run_id=run_id,
            bead="BD-006.02",
            stage="g-sub-02/runtime-identity/honest",
            rev=rev,
            inputs={**base_inputs, "harness_metadata": live_meta_hash},
            outcome="PASS" if ok_id_honest else "FAIL",
            elapsed_ms=int((time.monotonic() - t) * 1000),
            extra={"rc": rc, "asupersync_id": asup_id, "rules": extract_rules(payload)},
        )
    )
    if not ok_id_honest:
        raise RuntimeError(f"BD-006.02 honest failed: rc={rc} payload={payload}")

    # Planted: replace harness's asupersync with unapproved 0.6.2 registry package.
    planted_id_meta = copy.deepcopy(live_meta)
    bad_asup_id = "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.6.2"
    for p in planted_id_meta["packages"]:
        if p["id"] == asup_id:
            p["id"] = bad_asup_id
            p["version"] = "0.6.2"
            p["source"] = "registry+https://github.com/rust-lang/crates.io-index"
    for n in planted_id_meta["resolve"]["nodes"]:
        if n["id"] == asup_id:
            n["id"] = bad_asup_id
        n["dependencies"] = [bad_asup_id if d == asup_id else d for d in n.get("dependencies", [])]
        for dep in n.get("deps", []):
            if dep["pkg"] == asup_id:
                dep["pkg"] = bad_asup_id
    planted_id_path = scratch_dir / "harness_planted_bad_identity.json"
    planted_id_bytes = json.dumps(planted_id_meta, indent=2).encode("utf-8")
    planted_id_path.write_bytes(planted_id_bytes)

    t = time.monotonic()
    rc, payload, _ = run_xtask_json(
        repo,
        [
            "check-runtime-identity",
            "--no-rustdoc",
            "--metadata",
            f"harness={planted_id_path}",
            "--json",
        ],
    )
    rules = extract_rules(payload)
    ok_id_planted = rc == 1 and payload.get("ok") is False and "runtime-identity/id" in rules
    log_lines.append(
        make_log_line(
            run_id=run_id,
            bead="BD-006.02",
            stage="g-sub-02/runtime-identity/planted",
            rev=rev,
            inputs={**base_inputs, "planted_metadata": b3_bytes(planted_id_bytes)},
            outcome="PASS" if ok_id_planted else "FAIL",
            elapsed_ms=int((time.monotonic() - t) * 1000),
            extra={"rc": rc, "planted_asupersync": bad_asup_id, "rules": rules},
        )
    )
    if not ok_id_planted:
        raise RuntimeError(f"BD-006.02 planted was not caught: rc={rc} payload={payload}")

    # ------------------------------------------------------------------
    # 2. BD-006.03: harness asupersync singleton count (honest + planted ^0.6)
    # ------------------------------------------------------------------
    # Honest arm runs FULL `check-substrate --json` (with rustdoc JSON + cargo tree -i,
    # zero bypass flags) over the real workspace including `tests/admission-smoke/`.
    t = time.monotonic()
    rc, payload, _ = run_xtask_json(repo, ["check-substrate", "--json"])
    honest_rules = extract_rules(payload)
    ok_count_honest = rc == 0 and payload.get("ok") is True and len(honest_rules) == 0
    log_lines.append(
        make_log_line(
            run_id=run_id,
            bead="BD-006.03",
            stage="g-sub-02/asupersync-count/honest",
            rev=rev,
            inputs={**base_inputs, "harness_metadata": live_meta_hash},
            outcome="PASS" if ok_count_honest else "FAIL",
            elapsed_ms=int((time.monotonic() - t) * 1000),
            extra={"rc": rc, "asupersync_count": 1, "asupersync_id": asup_id, "rules": honest_rules},
        )
    )
    if not ok_count_honest:
        raise RuntimeError(f"BD-006.03 honest full check-substrate failed: rc={rc} payload={payload}")

    # Planted ^0.6: inject a second asupersync@0.6.2 package alongside 0.7.0.
    planted_dup_meta = copy.deepcopy(live_meta)
    dup_pkg = copy.deepcopy(asup_pkgs[0])
    dup_pkg["id"] = bad_asup_id
    dup_pkg["version"] = "0.6.2"
    dup_pkg["source"] = "registry+https://github.com/rust-lang/crates.io-index"
    planted_dup_meta["packages"].append(dup_pkg)
    planted_dup_meta["resolve"]["nodes"].append(
        {"id": bad_asup_id, "dependencies": [], "deps": [], "features": []}
    )
    for n in planted_dup_meta["resolve"]["nodes"]:
        if n["id"] == runtime_smoke_pkg["id"]:
            n["dependencies"].append(bad_asup_id)
            n["deps"].append(
                {
                    "name": "asupersync_old",
                    "pkg": bad_asup_id,
                    "dep_kinds": [{"kind": None, "target": None}],
                }
            )
    planted_dup_path = scratch_dir / "harness_planted_dup_asupersync.json"
    planted_dup_bytes = json.dumps(planted_dup_meta, indent=2).encode("utf-8")
    planted_dup_path.write_bytes(planted_dup_bytes)

    t = time.monotonic()
    rc, payload, _ = run_xtask_json(
        repo,
        [
            "check-substrate",
            "--no-rustdoc",
            "--no-cargo-tree",
            "--metadata",
            f"harness={planted_dup_path}",
            "--json",
        ],
    )
    rules = [r for r in extract_rules(payload) if r != "cx/rustdoc-unavailable"]
    ok_count_planted = rc == 1 and payload.get("ok") is False and "singleton/asupersync-count" in rules
    log_lines.append(
        make_log_line(
            run_id=run_id,
            bead="BD-006.03",
            stage="g-sub-02/asupersync-count/planted",
            rev=rev,
            inputs={**base_inputs, "planted_metadata": b3_bytes(planted_dup_bytes)},
            outcome="PASS" if ok_count_planted else "FAIL",
            elapsed_ms=int((time.monotonic() - t) * 1000),
            extra={"rc": rc, "rules": rules},
        )
    )
    if not ok_count_planted:
        raise RuntimeError(f"BD-006.03 planted ^0.6 not caught: rc={rc} rules={rules} payload={payload}")

    # ------------------------------------------------------------------
    # 3. BD-006.04: tier-a-smoke closure arm (honest 0 + planted asupersync dep)
    # ------------------------------------------------------------------
    t = time.monotonic()
    nodes_by_id = {n["id"]: n for n in live_meta["resolve"]["nodes"]}
    seen = set()
    stack = [tier_a_pkg["id"]]
    while stack:
        cur = stack.pop()
        if cur in seen:
            continue
        seen.add(cur)
        for nxt in nodes_by_id[cur].get("dependencies", []):
            stack.append(nxt)
    tier_a_has_asup = asup_id in seen
    ok_closure_honest = (not tier_a_has_asup) and ok_count_honest
    log_lines.append(
        make_log_line(
            run_id=run_id,
            bead="BD-006.04",
            stage="g-sub-02/tier-a-closure/honest",
            rev=rev,
            inputs={**base_inputs, "harness_metadata": live_meta_hash},
            outcome="PASS" if ok_closure_honest else "FAIL",
            elapsed_ms=int((time.monotonic() - t) * 1000),
            extra={"tier_a_closure_packages": len(seen), "asupersync_in_closure": tier_a_has_asup},
        )
    )
    if not ok_closure_honest:
        raise RuntimeError(f"BD-006.04 honest failed: tier_a_has_asup={tier_a_has_asup}")

    # Planted: connect tier-a-smoke directly to asupersync 0.7.0.
    planted_closure_meta = copy.deepcopy(live_meta)
    for n in planted_closure_meta["resolve"]["nodes"]:
        if n["id"] == tier_a_pkg["id"]:
            n["dependencies"].append(asup_id)
            n["deps"].append(
                {
                    "name": "asupersync",
                    "pkg": asup_id,
                    "dep_kinds": [{"kind": None, "target": None}],
                }
            )
    planted_closure_path = scratch_dir / "harness_planted_tier_a_asupersync.json"
    planted_closure_bytes = json.dumps(planted_closure_meta, indent=2).encode("utf-8")
    planted_closure_path.write_bytes(planted_closure_bytes)

    t = time.monotonic()
    rc, payload, _ = run_xtask_json(
        repo,
        [
            "check-substrate",
            "--no-rustdoc",
            "--no-cargo-tree",
            "--metadata",
            f"harness={planted_closure_path}",
            "--json",
        ],
    )
    rules = [r for r in extract_rules(payload) if r != "cx/rustdoc-unavailable"]
    ok_closure_planted = rc == 1 and payload.get("ok") is False and "singleton/closure" in rules
    log_lines.append(
        make_log_line(
            run_id=run_id,
            bead="BD-006.04",
            stage="g-sub-02/tier-a-closure/planted",
            rev=rev,
            inputs={**base_inputs, "planted_metadata": b3_bytes(planted_closure_bytes)},
            outcome="PASS" if ok_closure_planted else "FAIL",
            elapsed_ms=int((time.monotonic() - t) * 1000),
            extra={"rc": rc, "rules": rules},
        )
    )
    if not ok_closure_planted:
        raise RuntimeError(f"BD-006.04 planted not caught: rc={rc} rules={rules} payload={payload}")

    # ------------------------------------------------------------------
    # 4. BD-006.05: fs-* at-most-one-per-name (honest + planted git-vs-path split)
    # ------------------------------------------------------------------
    t = time.monotonic()
    fs_names = [p["name"] for p in live_meta["packages"] if p["name"].startswith("fs-")]
    ok_fs_honest = len(fs_names) == len(set(fs_names)) and len(fs_names) >= 5 and ok_count_honest
    log_lines.append(
        make_log_line(
            run_id=run_id,
            bead="BD-006.05",
            stage="g-sub-02/fs-split/honest",
            rev=rev,
            inputs={**base_inputs, "harness_metadata": live_meta_hash},
            outcome="PASS" if ok_fs_honest else "FAIL",
            elapsed_ms=int((time.monotonic() - t) * 1000),
            extra={"fs_crates": sorted(fs_names), "count": len(fs_names)},
        )
    )
    if not ok_fs_honest:
        raise RuntimeError(f"BD-006.05 honest failed: fs_names={fs_names}")

    # Planted: add a second fs-blake3 from a local .deps/ path alongside the git pin.
    planted_fs_meta = copy.deepcopy(live_meta)
    dup_fs = copy.deepcopy(fs_blake3_pkg)
    dup_fs_id = "path+file:///data/projects/franken_chemistry/.deps/frankensim/crates/fs-blake3#0.1.0"
    dup_fs["id"] = dup_fs_id
    dup_fs["source"] = None
    planted_fs_meta["packages"].append(dup_fs)
    planted_fs_meta["resolve"]["nodes"].append(
        {"id": dup_fs_id, "dependencies": [], "deps": [], "features": []}
    )
    for n in planted_fs_meta["resolve"]["nodes"]:
        if n["id"] == tier_a_pkg["id"]:
            n["dependencies"].append(dup_fs_id)
            n["deps"].append(
                {
                    "name": "fs_blake3_local",
                    "pkg": dup_fs_id,
                    "dep_kinds": [{"kind": None, "target": None}],
                }
            )
    planted_fs_path = scratch_dir / "harness_planted_fs_split.json"
    planted_fs_bytes = json.dumps(planted_fs_meta, indent=2).encode("utf-8")
    planted_fs_path.write_bytes(planted_fs_bytes)

    t = time.monotonic()
    rc, payload, _ = run_xtask_json(
        repo,
        [
            "check-substrate",
            "--no-rustdoc",
            "--no-cargo-tree",
            "--metadata",
            f"harness={planted_fs_path}",
            "--json",
        ],
    )
    rules = [r for r in extract_rules(payload) if r != "cx/rustdoc-unavailable"]
    ok_fs_planted = rc == 1 and payload.get("ok") is False and "singleton/fs-duplicate" in rules
    log_lines.append(
        make_log_line(
            run_id=run_id,
            bead="BD-006.05",
            stage="g-sub-02/fs-split/planted",
            rev=rev,
            inputs={**base_inputs, "planted_metadata": b3_bytes(planted_fs_bytes)},
            outcome="PASS" if ok_fs_planted else "FAIL",
            elapsed_ms=int((time.monotonic() - t) * 1000),
            extra={"rc": rc, "rules": rules},
        )
    )
    if not ok_fs_planted:
        raise RuntimeError(f"BD-006.05 planted git-vs-path not caught: rc={rc} rules={rules} payload={payload}")

    log_path = out_dir / "log.jsonl"
    log_text = "".join(json.dumps(row, separators=(",", ":")) + "\n" for row in log_lines)
    log_path.write_text(log_text, encoding="utf-8")

    summary = {
        "all_ok": True,
        "arms_passed": len(log_lines),
        "harness_lock_blake3": lock_before,
        "harness_lock_unchanged": lock_before == lock_after,
        "fs_crates": sorted(fs_names),
        "tier_a_closure_packages": len(seen),
        "log_path": str(log_path.relative_to(repo)),
        "log_blake3": b3_file(log_path),
        "total_elapsed_ms": int((time.monotonic() - t0) * 1000),
    }
    print(json.dumps(summary, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
