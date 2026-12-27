#!/usr/bin/env python3
"""FW-75.10 independent 6-input G-RUNG-01 composite truth table and Rust/Python parity verifier.

Cross-checks the M0 G-RUNG-01 composite rule (§13.5, §50.2) across:
  1. An independent 6-input truth table (4^6 = 4,096 states + 2^6 absent-leaf masks + permutations),
     computed without calling either production evaluator.
  2. Python `docs/delivery/BD-075/exit_record.py` (`_g_rung_01_line`, `gate_line`, `render`).
  3. Compiled Rust `xtask check-gates` CLI on disposable synthetic workspaces AND a read-only
     `git archive` export of a candidate revision (both reusable-digest and `--require-exact-commit`
     modes), plus claim-row battery separation checks.

Standard library only; run with `python3 -I`.
"""
from __future__ import annotations

import argparse
import contextlib
from collections import Counter
import copy
from datetime import datetime, timezone
import importlib.util
import io
import itertools
import json
import os
from pathlib import Path
import random
import shutil
import subprocess
import sys
import tarfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(ROOT / "docs/delivery/records")]
import bind_candidate as bc  # noqa: E402
import verify_index as vi  # noqa: E402

REUSE_BASE_REV = "216f64a09aeee862e1fcac8e867ee627ff0e9107"
REUSE_HEAD_REV = "6c229059cbf9ed041402450305b96eebed116f0d"

SIX_POSITIONS: tuple[str, ...] = (
    "G-VV-CG0-01",
    "G-VV-CG0-04",
    "G-VV-CG0-12",
    "G-VV-CG3-01",
    "G-VV-CG3-02",
    "G-RUNG-01/round-trip",
)
FOUR_STATES: tuple[str, ...] = (
    "CriterionMet",
    "Pending",
    "CriterionNotMet",
    "NotApplicable",
)
DEFAULT_XTASK = bc.DEFAULT_XTASK_BIN
CANDIDATE_SHA = "c" * 40
OLD_SHA = "a" * 40
FAKE_B3 = "b3:" + "1" * 64


def load_exit_record():
    spec = importlib.util.spec_from_file_location("exit_record", ROOT / "docs/delivery/BD-075/exit_record.py")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


# ---------------------------------------------------------------------------
# Independent 6-input truth table oracle (never calls production code)
# ---------------------------------------------------------------------------


def independent_oracle(six_states: tuple[str | None, ...]) -> str:
    """Pure §13.5 / §50.2 6-input composite rule.

    A missing/None leaf is treated as Pending. CriterionNotMet or NotApplicable
    dominates; all six CriterionMet yields CriterionMet; every other state is Pending.
    """
    if len(six_states) != 6:
        raise ValueError(f"expected 6 leaf states, got {len(six_states)}")
    norm = tuple("Pending" if s is None else s for s in six_states)
    for s in norm:
        if s not in FOUR_STATES:
            raise ValueError(f"unknown disposition {s!r}")
    if any(s in ("CriterionNotMet", "NotApplicable") for s in norm):
        return "CriterionNotMet"
    if all(s == "CriterionMet" for s in norm):
        return "CriterionMet"
    return "Pending"


def check_independent_4096_table() -> dict:
    """Enumerate all 4^6 = 4,096 states and verify exact counts + single/mixed/permutation properties."""
    counts: Counter[str] = Counter()
    for state in itertools.product(FOUR_STATES, repeat=6):
        counts[independent_oracle(state)] += 1

    expected = {"CriterionMet": 1, "Pending": 63, "CriterionNotMet": 4032}
    if dict(counts) != expected:
        raise AssertionError(f"4^6 oracle counts {dict(counts)} != {expected}")

    # Single-position checks on oracle itself (explicit raises so python3 -O never strips checks).
    all_met = ("CriterionMet",) * 6
    if independent_oracle(all_met) != "CriterionMet":
        raise AssertionError("all-CriterionMet oracle check failed")
    for i in range(6):
        for bad, want in (("Pending", "Pending"), (None, "Pending"), ("CriterionNotMet", "CriterionNotMet"), ("NotApplicable", "CriterionNotMet")):
            mut = list(all_met)
            mut[i] = bad
            got = independent_oracle(tuple(mut))
            if got != want:
                raise AssertionError(f"position {i} -> {bad}: got {got}, want {want}")

    # Mixed pending + miss must yield CriterionNotMet under every permutation.
    mixed = ("Pending", "CriterionNotMet", "CriterionMet", "CriterionMet", "Pending", "CriterionMet")
    for perm in set(itertools.permutations(mixed)):
        if independent_oracle(perm) != "CriterionNotMet":
            raise AssertionError(f"mixed pending+miss permutation failed: {perm}")

    return {"total_states": 4096, "counts": dict(counts), "ok": True}


def _apply_python_leaf(f: dict, key: str, state: str | None) -> None:
    if state is None:
        f["gates"].pop(key, None)
        return
    if state == "CriterionMet":
        f["gates"][key] = {
            "path": f"docs/delivery/{key}.json",
            "digest": FAKE_B3,
            "commit": f["candidate"],
            "date": "2026-12-23",
            "planted": "FAIL",
            "honest": "PASS",
        }
    elif state == "Pending":
        f["gates"][key] = {
            "path": f"docs/delivery/{key}.json",
            "digest": FAKE_B3,
            "commit": OLD_SHA,
            "date": "2026-12-22",
            "planted": "FAIL",
            "honest": "PASS",
            "carried": False,
        }
    elif state == "CriterionNotMet":
        f["gates"][key] = {
            "path": f"docs/delivery/{key}.json",
            "digest": FAKE_B3,
            "commit": f["candidate"],
            "date": "2026-12-23",
            "planted": "PASS",
            "honest": "PASS",
        }
    elif state == "NotApplicable":
        f["gates"][key] = {
            "path": f"docs/delivery/{key}.json",
            "digest": FAKE_B3,
            "commit": f["candidate"],
            "date": "2026-12-23",
            "planted": "NotApplicable",
            "honest": "NotApplicable",
        }
    else:
        raise ValueError(f"unknown state {state!r}")


def check_python_4096_parity(er) -> dict:
    """Verify exit_record._g_rung_01_line against the independent oracle across all 4,096 states,
    all 64 absent-leaf masks, and random permutations."""
    base = er.honest()
    keys = (*er.G_RUNG_01_COMPONENTS, "G-RUNG-01")
    mismatches: list[dict] = []
    counts: Counter[str] = Counter()

    for state in itertools.product(FOUR_STATES, repeat=6):
        f = {"candidate": base["candidate"], "require_exact_commit": False, "build_arm": "Unavailable", "gates": {}}
        for k, s in zip(keys, state):
            _apply_python_leaf(f, k, s)
        got = er.gate_line(f, "G-RUNG-01").disposition
        want = independent_oracle(state)
        counts[got] += 1
        if got != want:
            mismatches.append({"state": list(state), "expected": want, "actual": got})

    # All 2^6 = 64 absent-leaf masks: absent must match explicit Pending.
    absent_mismatches = 0
    for mask in itertools.product((False, True), repeat=6):
        state_abs = tuple(None if m else "CriterionMet" for m in mask)
        state_pen = tuple("Pending" if m else "CriterionMet" for m in mask)
        f_abs = {"candidate": base["candidate"], "require_exact_commit": False, "build_arm": "Unavailable", "gates": {}}
        f_pen = {"candidate": base["candidate"], "require_exact_commit": False, "build_arm": "Unavailable", "gates": {}}
        for k, sa, sp in zip(keys, state_abs, state_pen):
            _apply_python_leaf(f_abs, k, sa)
            _apply_python_leaf(f_pen, k, sp)
        if er.gate_line(f_abs, "G-RUNG-01").disposition != er.gate_line(f_pen, "G-RUNG-01").disposition:
            absent_mismatches += 1
        if er.gate_line(f_abs, "G-RUNG-01").disposition != independent_oracle(state_abs):
            absent_mismatches += 1

    # Permutation property: any state containing CriterionNotMet remains CriterionNotMet under random shuffles.
    rng = random.Random(7510)
    perm_mismatches = 0
    for _ in range(100):
        sample = ["CriterionNotMet"] + [rng.choice(FOUR_STATES) for _ in range(5)]
        rng.shuffle(sample)
        f = {"candidate": base["candidate"], "require_exact_commit": False, "build_arm": "Unavailable", "gates": {}}
        for k, s in zip(keys, sample):
            _apply_python_leaf(f, k, s)
        if er.gate_line(f, "G-RUNG-01").disposition != "CriterionNotMet":
            perm_mismatches += 1

    return {
        "total_states": 4096,
        "counts": dict(counts),
        "mismatches": mismatches[:10],
        "mismatch_count": len(mismatches),
        "absent_masks_checked": 64,
        "absent_mismatches": absent_mismatches,
        "permutation_checks": 100,
        "perm_mismatches": perm_mismatches,
        "ok": len(mismatches) == 0 and absent_mismatches == 0 and perm_mismatches == 0,
    }


# ---------------------------------------------------------------------------
# Synthetic Rust xtask check-gates + Python exit_record challenge suite
# ---------------------------------------------------------------------------


def _build_synthetic_workspace(dst: Path, er, *, target_rev: str = CANDIDATE_SHA) -> dict:
    """Create a minimal disposable workspace accepted by `xtask check-gates` with all 29 M0 gates
    and G-RUNG-01 populated and CriterionMet at `target_rev`."""
    for rel in (
        "crates/fchem-vv/registers/g_vv_staging.toml",
        "crates/fchem-vv/registers/gates.txt",
        "plan/spec/gates.toml",
        "docs/delivery/SINGLE_ISA_BRANCH.md",
    ):
        src = ROOT / rel
        out = dst / rel
        out.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, out)

    claims = bc.loads_strict((ROOT / "fchem-claims.json").read_text(encoding="utf-8"), "fchem-claims.json")
    m0_gates = [f"G-VV-{c}" for c in er.CG]
    ev: dict[str, dict] = {}
    for gid in m0_gates:
        rec = {
            "commit": target_rev,
            "date": "2026-12-23",
            "method": "measured",
            "planted_outcome": "FAIL",
            "honest_outcome": "PASS",
            "artefact_digest": FAKE_B3,
            "outcome": "PASS",
        }
        if gid == "G-VV-CG5-02":
            rec["cross_isa_arm"] = "NotApplicable"
        ev[gid] = rec
    rt_rec = {
        "commit": target_rev,
        "date": "2026-12-23",
        "method": "measured",
        "planted_outcome": "FAIL",
        "honest_outcome": "PASS",
        "artefact_digest": FAKE_B3,
        "outcome": "PASS",
    }
    ev["G-RUNG-01"] = {
        **rt_rec,
        "components": list(er.G_RUNG_01_COMPONENTS),
        "round_trip": copy.deepcopy(rt_rec),
    }
    claims["gate_evidence"] = ev
    (dst / "fchem-claims.json").write_text(json.dumps(claims, indent=2) + "\n", encoding="utf-8")
    # Record-only fixtures use exact commits. They need no checkout or history.
    return claims


def _env_without_git() -> dict[str, str]:
    """The environment without GIT_*: the merge lane sets GIT_DIR, which would give a fixture the lane's history."""
    return {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}


def _run_xtask_check_gates(
    xtask_bin: Path,
    workspace_root: Path,
    target_rev: str,
    *,
    strict_m0: bool = False,
    require_exact_commit: bool = False,
    receipt_store: Path | None = None,
    env: dict[str, str] | None = None,
) -> tuple[int, dict, list[str]]:
    cmd = [
        str(xtask_bin),
        "check-gates",
        "--workspace-root",
        str(workspace_root),
        "--target-rev",
        target_rev,
        "--json",
    ]
    if receipt_store is not None:
        cmd.extend(["--receipt-store", str(receipt_store)])
    if strict_m0:
        cmd.append("--strict-m0")
    if require_exact_commit:
        cmd.append("--require-exact-commit")
    proc = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=360)
    try:
        data = json.loads(proc.stdout) if proc.stdout.strip() else {}
    except json.JSONDecodeError:
        data = {"parse_error": proc.stdout[:200], "stderr": proc.stderr[:200]}
    return proc.returncode, data, cmd


def _python_from_claims(er, claims: dict, target_rev: str, *, require_exact_commit: bool = False) -> dict:
    f = er.honest()
    f["candidate"] = target_rev
    f["require_exact_commit"] = require_exact_commit
    for gid, rec in claims["gate_evidence"].items():
        f["gates"][gid] = {
            "path": f"synthetic/{gid}.json",
            "digest": rec["artefact_digest"],
            "commit": rec["commit"],
            "date": rec["date"],
            "planted": rec["planted_outcome"],
            "honest": rec["honest_outcome"],
            "carried": bool(rec.get("_carried", False)),
        }
    for gid in [*er.G_RUNG_01_COMPONENTS, "G-RUNG-01"]:
        if gid not in claims["gate_evidence"]:
            f["gates"].pop(gid, None)
    return f


def run_synthetic_cli_challenges(er, xtask_bin: Path) -> list[dict]:
    """Run honest control + 6 single-stale + 6 single-miss + mixed + false-pass + claim-separation
    through BOTH compiled Rust `xtask check-gates` AND Python `exit_record.py`."""
    results: list[dict] = []
    keys = (*er.G_RUNG_01_COMPONENTS, "G-RUNG-01")

    def run_case(
        case_id: str,
        mutate_claims,
        expected_six: tuple[str | None, ...],
        *,
        strict_m0: bool = True,
        require_exact_commit: bool = True,
        expect_rust_exit_nonzero: bool = False,
        expect_python_reason_substr: str = "",
    ) -> None:
        t0 = time.monotonic()
        with bc.staged_fixture("fchem-fw75-10-") as ws:
            claims = _build_synthetic_workspace(ws, er, target_rev=CANDIDATE_SHA)
            mutate_claims(claims, ws)
            (ws / "fchem-claims.json").write_text(json.dumps(claims, indent=2) + "\n", encoding="utf-8")
            rc, rust_json, cmd = _run_xtask_check_gates(
                xtask_bin, ws, CANDIDATE_SHA, strict_m0=strict_m0, require_exact_commit=require_exact_commit,
                env=_env_without_git(),
            )
            f = _python_from_claims(er, claims, CANDIDATE_SHA, require_exact_commit=require_exact_commit)
            py_line = er.gate_line(f, "G-RUNG-01")
            py_reasons = er.reasons(f)
            oracle = independent_oracle(expected_six)
            rust_disp = rust_json.get("g_rung_01", f"no answer (exit {rc})")
            py_disp = py_line.disposition

            diffs: list[str] = []
            if rust_disp != oracle:
                diffs.append(f"rust g_rung_01={rust_disp} != oracle {oracle}")
            if py_disp != oracle:
                diffs.append(f"python g_rung_01={py_disp} != oracle {oracle}")
            if expect_rust_exit_nonzero and rc == 0:
                diffs.append("expected non-zero rust exit code, got 0")
            if not expect_rust_exit_nonzero and rc != 0:
                diffs.append(f"expected rust exit code 0, got {rc} (findings={rust_json.get('findings')})")
            if expect_python_reason_substr and not any(expect_python_reason_substr in r for r in py_reasons):
                diffs.append(f"python reasons missing {expect_python_reason_substr!r}: {py_reasons}")

            results.append(
                {
                    "case": case_id,
                    "command": " ".join(cmd),
                    "expected": oracle,
                    "actual_rust": rust_disp,
                    "actual_python": py_disp,
                    "rust_exit": rc,
                    "rust_m0_met": rust_json["m0_met"],
                    "rust_m0_pending": rust_json["m0_pending"],
                    "rust_m0_not_met": rust_json["m0_not_met"],
                    "rust_findings": len(rust_json.get("findings") or ()),
                    "python_value": py_line.value,
                    "python_why": py_line.why,
                    "first_diff": diffs[0] if diffs else None,
                    "ok": len(diffs) == 0,
                    "elapsed_ms": max(1, round(1000 * (time.monotonic() - t0))),
                }
            )

    # 1. Populated honest control.
    run_case(
        "synthetic/honest-control",
        lambda c, _w: None,
        ("CriterionMet",) * 6,
        strict_m0=True,
        expect_rust_exit_nonzero=False,
    )

    # 2. All 6 single-position stale challenges (outer G-RUNG-01 stays fresh when mutating a component!).
    def _set_leaf_field(claims: dict, gid: str, field: str, val: str) -> None:
        claims["gate_evidence"][gid][field] = val
        if gid == "G-RUNG-01" and isinstance(claims["gate_evidence"][gid].get("round_trip"), dict):
            claims["gate_evidence"][gid]["round_trip"][field] = val

    for idx, gid in enumerate(keys):
        six = list(("CriterionMet",) * 6)
        six[idx] = "Pending"
        substr = f"{gid}:" if gid != "G-RUNG-01" else "G-RUNG-01: exact-commit required"
        run_case(
            f"synthetic/single-stale/{gid}",
            lambda c, _w, g=gid: _set_leaf_field(c, g, "commit", OLD_SHA),
            tuple(six),
            strict_m0=True,
            expect_rust_exit_nonzero=True,
            expect_python_reason_substr=substr,
        )

    # 3. All 6 single-position failing challenges (planted arm passes!).
    for idx, gid in enumerate(keys):
        six = list(("CriterionMet",) * 6)
        six[idx] = "CriterionNotMet"
        substr = f"G-RUNG-01: §13.5 composite failed ({gid}:" if gid != "G-RUNG-01" else "G-RUNG-01: an arm gave"
        run_case(
            f"synthetic/single-miss/{gid}",
            lambda c, _w, g=gid: _set_leaf_field(c, g, "planted_outcome", "PASS"),
            tuple(six),
            strict_m0=True,
            expect_rust_exit_nonzero=True,
            expect_python_reason_substr=substr,
        )

    # 4. Mixed Pending (CG0-04 stale) + Miss (CG3-01 planted pass) under fresh outer G-RUNG-01 -> Miss dominates!
    def _mutate_mixed(c, _w):
        c["gate_evidence"]["G-VV-CG0-04"]["commit"] = OLD_SHA
        c["gate_evidence"]["G-VV-CG3-01"]["planted_outcome"] = "PASS"

    run_case(
        "synthetic/mixed-pending-and-miss",
        _mutate_mixed,
        ("CriterionMet", "Pending", "CriterionMet", "CriterionNotMet", "CriterionMet", "CriterionMet"),
        strict_m0=True,
        expect_rust_exit_nonzero=True,
        expect_python_reason_substr="G-RUNG-01: §13.5 composite failed (G-VV-CG3-01:",
    )

    # 5. Missing leaf (G-VV-CG0-12 absent) under fresh outer G-RUNG-01 -> Pending!
    run_case(
        "synthetic/absent-leaf/G-VV-CG0-12",
        lambda c, _w: c["gate_evidence"].pop("G-VV-CG0-12", None),
        ("CriterionMet", "CriterionMet", None, "CriterionMet", "CriterionMet", "CriterionMet"),
        strict_m0=True,
        expect_rust_exit_nonzero=True,
        expect_python_reason_substr="G-RUNG-01: §13.5 composite incomplete (G-VV-CG0-12:",
    )

    # 6. Claim-row battery separation: mutate one green claim row's own gate_evidence while keeping
    # all 29 standalone M0 gates + G-RUNG-01 green. Standalone check-gates remains 29/29 CriterionMet,
    # proving standalone receipts and claim-row batteries are never conflated.
    def _mutate_claim_row_only(c, _w):
        for row in c["rows"]:
            if row.get("gate") == "green" and row.get("gate_evidence"):
                first_g = next(iter(row["gate_evidence"]))
                row["gate_evidence"][first_g]["last_run"] = "receipt:docs/delivery/BD-063/receipts/NONEXISTENT.json"
                break

    run_case(
        "synthetic/claim-row-separation",
        _mutate_claim_row_only,
        ("CriterionMet",) * 6,
        strict_m0=True,
        expect_rust_exit_nonzero=False,
    )

    return results


def _receipt_counts(exp: Path, rev: str, git_env: dict, claims: dict) -> tuple[dict, bool]:
    """Use the handoff verifier's two outcome vocabularies, row scopes and history."""
    decls = vi.parse_gate_inputs(exp / vi.GATE_INPUTS_PATH)
    inputs = vi.InputSnapshot(exp)

    def fresh(gate, cell, row=None):
        ref = cell.get("last_run", "")
        if not ref.startswith("receipt:"):
            return False
        key = "/".join(row[k] for k in ("subject_family", "numerical_image", "qoi")) if row else gate
        try:
            raw, digest, _ = bc._resolve_receipt_body(ref, exp, exp, vi)
            _, receipt = bc._verify_single_receipt(
                raw=raw, actual_b3=digest, expected_gate=gate, expected_row=key,
                expected_artefact_digest=cell.get("artefact_digest"), candidate_rev=rev, policy="reuse",
                is_claim_row=row is not None, view_dir=exp, history_env=git_env, decls=decls, inputs=inputs, vi=vi,
            )
        except (OSError, ValueError):
            return False
        if row is None:
            return cell.get("commit") == receipt["revision"] and cell.get("artefact_digest") == digest
        return receipt.get("tested_subject") == receipt.get("target_subject") == row["subject_family"]

    green = [r for r in claims["rows"] if r.get("gate") == "green"]
    cells = [[fresh(gate, row["gate_evidence"].get(gate, {}), row) for gate in row["gate_battery"]]
             for row in green]
    trip = claims["gate_evidence"].get("G-RUNG-01", {}).get("round_trip") or {}
    return {
        "green_rows": len(green),
        "fully_fresh_rows": sum(bool(row) and all(row) for row in cells),
        "fresh_row_receipts": sum(sum(row) for row in cells),
        "total_row_receipts": sum(map(len, cells)),
    }, fresh("G-RUNG-01", trip)


def run_candidate_export_check(
    er, xtask_bin: Path, rev: str, *, run_rust_reuse_on_full_export: bool = True
) -> list[dict]:
    """Export `rev` read-only via FW-75.11 minimal export + read-only history pack (no worktree, no clone)
    and compare Rust `xtask check-gates` vs Python `exit_record.py` in BOTH reusable-digest and
    exact-commit modes, plus raw round-trip receipt freshness and green claim-row battery counts."""
    full_rev = bc.git_run(ROOT, ["rev-parse", "--verify", f"{rev}^{{commit}}"]).decode().strip()
    out: list[dict] = []

    with bc.staged_fixture("fchem-fw75-10-exp-") as root_td:
        exp = root_td / "view"
        hist = root_td / "history"
        bc._export_candidate_tree(ROOT, full_rev, exp)
        bc.export_readonly_history(ROOT, full_rev, hist)
        git_env = bc.clean_git_env(hist, exp)

        # Claim-row battery audit on the exported tree (separate denominator from standalone gates).
        claims = bc.loads_strict((exp / "fchem-claims.json").read_text(encoding="utf-8"), "exp/fchem-claims.json")
        row_counts, raw_rt_reusable = _receipt_counts(exp, full_rev, git_env, claims)

        for mode_name, exact in (("reusable-digest", False), ("exact-commit", True)):
            t0 = time.monotonic()
            run_rust_here = exact or run_rust_reuse_on_full_export
            if run_rust_here:
                rc, rust_json, cmd = _run_xtask_check_gates(
                    xtask_bin, exp, full_rev, strict_m0=False, require_exact_commit=exact, env=git_env
                )
            else:
                rc, rust_json, cmd = 0, None, ["skipped:debug-xtask-full-export-reuse"]

            f = er.gather(full_rev, require_exact_commit=exact, xtask=xtask_bin)
            py_m0 = {f"G-VV-{c}": er.gate_line(f, f"G-VV-{c}").disposition for c in er.CG}
            py_met = sum(v == er.MET for v in py_m0.values())
            py_pending = sum(v == er.PENDING for v in py_m0.values())
            py_not_met = sum(v == er.MISS for v in py_m0.values())
            py_rt = er._receipt_gate_line(f, "G-RUNG-01").disposition
            py_comp = er.gate_line(f, "G-RUNG-01").disposition
            six_states = tuple(py_m0[cid] for cid in er.G_RUNG_01_COMPONENTS) + (py_rt,)
            oracle = independent_oracle(six_states)

            # Confirm draft summary green count does NOT falsely include G-RUNG-01 when composite != CriterionMet.
            draft_text = er.render(f)
            gates_summary_line = next(
                (ln for ln in draft_text.splitlines() if ln.startswith("- **Gates.**")), ""
            )
            green_section = gates_summary_line.split("Red (")[0] if "Red (" in gates_summary_line else gates_summary_line
            g_rung_in_green = "G-RUNG-01" in green_section

            diffs: list[str] = []
            verified = f["verification"]
            if "error" in verified or not verified.get("batteries"):
                diffs.append(verified.get("error", "missing canonical claim counts"))
            elif verified["batteries"]["ok"] and len(verified["batteries"]["green"]) != row_counts["fully_fresh_rows"]:
                diffs.append("green battery count differs from the independently verified quantity receipts")
            if rust_json is not None:
                if rust_json["leaves"] != verified["leaves"]:
                    diffs.append("leaf status changed between consumers")
                if rust_json["g_rung_01"] != oracle:
                    diffs.append(f"rust g_rung_01={rust_json['g_rung_01']} != oracle {oracle}")
                if rust_json["m0_met"] != py_met:
                    diffs.append(f"m0_met rust={rust_json['m0_met']} != python={py_met}")
                if rust_json["m0_pending"] != py_pending:
                    diffs.append(f"m0_pending rust={rust_json['m0_pending']} != python={py_pending}")
                if rust_json["m0_not_met"] != py_not_met:
                    diffs.append(f"m0_not_met rust={rust_json['m0_not_met']} != python={py_not_met}")
            if py_comp != oracle:
                diffs.append(f"python g_rung_01={py_comp} != oracle {oracle}")
            if (py_comp == er.MET) != g_rung_in_green:
                diffs.append(f"summary green listing mismatch: composite={py_comp}, in_green={g_rung_in_green}")

            out.append(
                {
                    "case": f"candidate/{full_rev[:12]}/{mode_name}",
                    "command": " ".join(cmd),
                    "expected": oracle,
                    "actual_rust": rust_json["g_rung_01"] if rust_json is not None else "skipped-debug-reuse",
                    "actual_python": py_comp,
                    "raw_round_trip_reusable": raw_rt_reusable,
                    "six_leaf_states": dict(zip(SIX_POSITIONS, six_states)),
                    "rust_exit": rc,
                    "rust_m0_counts": (
                        {
                            "met": rust_json["m0_met"],
                            "pending": rust_json["m0_pending"],
                            "not_met": rust_json["m0_not_met"],
                        }
                        if rust_json is not None
                        else None
                    ),
                    "python_m0_counts": {
                        "met": py_met,
                        "pending": py_pending,
                        "not_met": py_not_met,
                    },
                    "claim_rows_separate": row_counts,
                    "first_diff": diffs[0] if diffs else None,
                    "ok": len(diffs) == 0,
                    "elapsed_ms": max(1, round(1000 * (time.monotonic() - t0))),
                }
            )
    return out


def _build_six_leaf_activation(tree: Path, rev: str) -> dict:
    """Build an honest synthetic activation covering the 5 G-RUNG-01 components + G-RUNG-01 round_trip."""
    ag = bc.load_activate_gates()
    decls = vi.parse_gate_inputs(tree / bc.GATE_INPUTS_REL)
    own = ag.declared_files(tree)
    gates_out: dict[str, dict] = {}
    for gid in (*bc.G_RUNG_01_COMPONENTS, "G-RUNG-01"):
        decl = decls[gid]
        sample_reads: list[str] = []
        for _role, rel in decl["inputs"]:
            if rel.endswith("/"):
                p = tree / rel.rstrip("/")
                first_file = next((f for f in sorted(p.rglob("*")) if f.is_file()), None)
                if first_file is not None:
                    sample_reads.append(first_file.relative_to(tree).as_posix())
                    break
            elif (tree / rel).is_file():
                sample_reads.append(rel)
                break
        if not sample_reads:
            sample_reads = ["Cargo.toml"]
        tag = gid.lower().replace("-", "_")
        gates_out[gid] = {
            "state": "live",
            "problems": [],
            "reads": sample_reads,
            "outside": [],
            "arms": [
                {"kind": "planted", "tests": [f"xtask/tests/synthetic.rs::{tag}_planted"]},
                {"kind": "honest", "tests": [f"xtask/tests/synthetic.rs::{tag}_honest"]},
            ],
        }
    return {
        "schema": ag.SCHEMA,
        "revision": rev,
        "date": "2026-12-23",
        "env": {"isa": "x86_64", "host_class": "rch-linux"},
        "files": own,
        "gates": gates_out,
    }


def run_fw75_11_handoff_composite_challenges(er, xtask_bin: Path, rev: str) -> list[dict]:
    """FW-75.10 Step 4: resolve selected bodies through the FW-75.11 `bind_candidate.py` handoff and
    challenge all 7 end-to-end composite integrity cases (all-six-met + unreferenced extra store file,
    explicit FAIL under fresh parent, wrong nested round_trip, duplicate component, omitted component,
    absent ancestry + exact carry refusal, and stale body at exact SHA tag)."""
    full_rev = bc.git_run(ROOT, ["rev-parse", "--verify", f"{rev}^{{commit}}"]).decode().strip()
    out: list[dict] = []
    root_td = bc.staging_dir("fchem-fw75-10-ho-")
    try:
        with contextlib.chdir(root_td):
            ref_tree = root_td / "ref_tree"
            bc._export_candidate_tree(ROOT, full_rev, ref_tree)
            act_path = root_td / "six_leaf_act.json"
            act_path.write_text(json.dumps(_build_six_leaf_activation(ref_tree, full_rev), indent=1), encoding="utf-8")

            clean_bundle = root_td / "clean_six_bundle"
            clean_idx = bc.build_bundle(
                repo_root=ROOT,
                candidate_rev=full_rev,
                activation_paths=[act_path],
                dest_dir=clean_bundle,
                policy="exact",
            )

            def clone_bundle(tag: str) -> Path:
                dst = root_td / f"mut_{tag}"
                shutil.copytree(clean_bundle, dst)
                bc.chmod_writable_tree(dst)
                return dst

            def plant(bundle: Path, registry: dict) -> None:
                # Keep the synthetic handoff internally indexed so a stale index
                # cannot hide which component the verifier actually rejected.
                path = bundle / "view" / bc.CLAIMS_REL
                path.write_text(json.dumps(registry, indent=2) + "\n", encoding="utf-8")
                ix = bundle / "candidate_index.json"
                index = bc.loads_strict(ix.read_text(encoding="utf-8"), "mutation index")
                index["digests"]["view_claims_b3"] = vi.b3_file(path)
                ix.write_text(json.dumps(index, indent=2) + "\n", encoding="utf-8")

            def eval_consumers(bdir: Path, *, target: str = full_rev, exact: bool = True):
                bc_rep = bc.verify_bundle(
                    bdir, policy_override="exact" if exact else "reuse", strict_m0=False, run_consumers=False
                )
                git_env = bc.clean_git_env(bdir / "history", bdir / "view")
                cg_rc, cg_json, cg_cmd = _run_xtask_check_gates(
                    xtask_bin,
                    bdir / "view",
                    target,
                    strict_m0=False,
                    require_exact_commit=exact,
                    receipt_store=bdir / "bodies",
                    env=git_env,
                )
                f_er = er.gather(target, require_exact_commit=exact, xtask=xtask_bin, candidate_index=bdir / "candidate_index.json")
                py_disp = er.gate_line(f_er, "G-RUNG-01").disposition
                return bc_rep, (cg_rc, cg_json, cg_cmd), py_disp

            # 1. All 6 leaves met + unreferenced extra valid body in bodies/ changes NO disposition or bytes!
            t0 = time.monotonic()
            bc_b, (rc_b, cg_b, cmd_b), py_b = eval_consumers(clean_bundle)
            b_extra = clone_bundle("extra_unreferenced")
            extra_bytes = b'{"schema":"unreferenced-extra-store-file","ok":true}\n'
            extra_hex = vi.b3_bytes(extra_bytes).removeprefix("b3:")
            (b_extra / "bodies" / extra_hex).write_bytes(extra_bytes)
            bc_a, (rc_a, cg_a, _), py_a = eval_consumers(b_extra)
            diffs_1: list[str] = []
            if not bc_b["ok"] or not bc_a["ok"]:
                diffs_1.append(f"verify_bundle failed: before={bc_b['findings']} after={bc_a['findings']}")
            if bc_b["resolved_bytes"] != bc_a["resolved_bytes"]:
                diffs_1.append("unreferenced store body changed resolved_bytes")
            if cg_b.get("g_rung_01") != "CriterionMet" or cg_a.get("g_rung_01") != "CriterionMet":
                diffs_1.append(f"rust g_rung_01 before={cg_b.get('g_rung_01')} after={cg_a.get('g_rung_01')}")
            if py_b != "CriterionMet" or py_a != "CriterionMet":
                diffs_1.append(f"python g_rung_01 before={py_b} after={py_a}")
            out.append({
                "case": "handoff/all-six-met-and-unreferenced-extra-body",
                "command": " ".join(cmd_b),
                "expected": "CriterionMet (unchanged by unreferenced extra body)",
                "actual_rust": f"before={cg_b.get('g_rung_01')},after={cg_a.get('g_rung_01')}",
                "actual_python": f"before={py_b},after={py_a}",
                "rust_exit": rc_a,
                "first_diff": diffs_1[0] if diffs_1 else None,
                "ok": len(diffs_1) == 0,
                "elapsed_ms": max(1, round(1000 * (time.monotonic() - t0))),
            })

            # 2. Explicit FAIL under a fresh parent (G-VV-CG0-04 FAIL while outer G-RUNG-01 stays PASS).
            t0 = time.monotonic()
            b2 = clone_bundle("explicit_fail_under_fresh_parent")
            cl2 = bc.loads_strict((b2 / "view" / bc.CLAIMS_REL).read_text(encoding="utf-8"), "cl2")
            cl2["gate_evidence"]["G-VV-CG0-04"]["outcome"] = "FAIL"
            cl2["gate_evidence"]["G-VV-CG0-04"]["honest_outcome"] = "FAIL"
            plant(b2, cl2)
            bc_2, (rc_2, cg_2, cmd_2), py_2 = eval_consumers(b2)
            diffs_2: list[str] = []
            if bc_2["ok"]:
                diffs_2.append("bind_candidate accepted explicit component FAIL under outer PASS")
            if cg_2.get("g_rung_01") != "CriterionNotMet":
                diffs_2.append(f"rust g_rung_01={cg_2.get('g_rung_01')} != CriterionNotMet")
            if py_2 != "CriterionNotMet":
                diffs_2.append(f"python g_rung_01={py_2} != CriterionNotMet")
            out.append({
                "case": "handoff/explicit-fail-under-fresh-parent",
                "command": " ".join(cmd_2),
                "expected": "CriterionNotMet (outer PASS refused)",
                "actual_rust": cg_2.get("g_rung_01"),
                "actual_python": py_2,
                "rust_exit": rc_2,
                "first_diff": diffs_2[0] if diffs_2 else None,
                "ok": len(diffs_2) == 0,
                "elapsed_ms": max(1, round(1000 * (time.monotonic() - t0))),
            })

            # 3. Wrong nested round_trip (corrupted round_trip body digest at exact SHA).
            t0 = time.monotonic()
            b3 = clone_bundle("wrong_nested_round_trip")
            rt_hex = clean_idx["bindings"]["gates"]["G-RUNG-01"]["b3"].removeprefix("b3:")
            rt_rc = bc.loads_strict((b3 / "bodies" / rt_hex).read_text(encoding="utf-8"), "rt_rc")
            rt_rc["digests"]["dependency"] = "b3:" + "f" * 64
            bad_rt_bytes = (json.dumps(rt_rc, indent=1) + "\n").encode("utf-8")
            bad_rt_b3 = vi.b3_bytes(bad_rt_bytes)
            (b3 / "bodies" / bad_rt_b3.removeprefix("b3:")).write_bytes(bad_rt_bytes)
            cl3 = bc.loads_strict((b3 / "view" / bc.CLAIMS_REL).read_text(encoding="utf-8"), "cl3")
            cl3["gate_evidence"]["G-RUNG-01"]["round_trip"]["artefact_digest"] = bad_rt_b3
            cl3["gate_evidence"]["G-RUNG-01"]["round_trip"]["last_run"] = f"ledger:{bad_rt_b3}"
            plant(b3, cl3)
            bc_3, (rc_3, cg_3, cmd_3), py_3 = eval_consumers(b3)
            diffs_3: list[str] = []
            if bc_3["ok"]:
                diffs_3.append("bind_candidate accepted corrupted nested round_trip body")
            if py_3 == "CriterionMet":
                diffs_3.append(f"python exit_record accepted corrupted round_trip body: {py_3}")
            if cg_3.get("g_rung_01") != "CriterionNotMet":
                diffs_3.append(f"xtask check-gates did not refuse the corrupted round_trip body: {cg_3.get('g_rung_01')}")
            out.append({
                "case": "handoff/wrong-nested-round-trip",
                "command": " ".join(cmd_3),
                "expected": "rejected (!= CriterionMet)",
                "actual_rust": str(cg_3.get("g_rung_01")),
                "actual_python": py_3,
                "rust_exit": rc_3,
                "first_diff": diffs_3[0] if diffs_3 else None,
                "ok": len(diffs_3) == 0,
                "elapsed_ms": max(1, round(1000 * (time.monotonic() - t0))),
            })

            # 4 & 5. Duplicate component and omitted component in G-RUNG-01.components.
            for label, bad_comps in (
                ("duplicate-component", ["G-VV-CG0-01", "G-VV-CG0-01", "G-VV-CG0-12", "G-VV-CG3-01", "G-VV-CG3-02"]),
                ("omitted-component", ["G-VV-CG0-01", "G-VV-CG0-04", "G-VV-CG0-12", "G-VV-CG3-01"]),
            ):
                t0 = time.monotonic()
                bm = clone_bundle(label)
                clm = bc.loads_strict((bm / "view" / bc.CLAIMS_REL).read_text(encoding="utf-8"), label)
                clm["gate_evidence"]["G-RUNG-01"]["components"] = bad_comps
                plant(bm, clm)
                bc_m, (rc_m, cg_m, cmd_m), py_m = eval_consumers(bm)
                diffs_m: list[str] = []
                if bc_m["ok"]:
                    diffs_m.append(f"bind_candidate accepted {label}")
                if py_m != "CriterionNotMet":
                    diffs_m.append(f"python exit_record returned {py_m} != CriterionNotMet on {label}")
                if rc_m == 0 or not any(
                    "component" in str(f.get("rule", "")) for f in (cg_m.get("findings") or [])
                ):
                    diffs_m.append(f"rust check-gates failed to flag {label}: rc={rc_m}, findings={cg_m.get('findings')}")
                out.append({
                    "case": f"handoff/{label}",
                    "command": " ".join(cmd_m),
                    "expected": "rejected (malformed components)",
                    "actual_rust": f"exit={rc_m},findings={len(cg_m.get('findings') or [])}",
                    "actual_python": py_m,
                    "rust_exit": rc_m,
                    "first_diff": diffs_m[0] if diffs_m else None,
                    "ok": len(diffs_m) == 0,
                    "elapsed_ms": max(1, round(1000 * (time.monotonic() - t0))),
                })

            # 6. Absent ancestry under reuse policy AND exact policy refusing carried receipts!
            t0 = time.monotonic()
            base_tree = root_td / "reuse_base_tree"
            bc._export_candidate_tree(ROOT, REUSE_BASE_REV, base_tree)
            reuse_act = root_td / "reuse_six_act.json"
            reuse_act.write_text(json.dumps(_build_six_leaf_activation(base_tree, REUSE_BASE_REV), indent=1), encoding="utf-8")
            b_reuse = root_td / "reuse_bundle"
            bc.build_bundle(
                repo_root=ROOT,
                candidate_rev=REUSE_HEAD_REV,
                activation_paths=[reuse_act],
                dest_dir=b_reuse,
                base_rev=REUSE_BASE_REV,
                policy="reuse",
            )
            bc_ok_reuse, (rc_ok_r, cg_ok_r, cmd_r), py_ok_r = eval_consumers(b_reuse, target=REUSE_HEAD_REV, exact=False)
            bc_exact_refuse, (rc_ex_r, cg_ex_r, _), py_ex_r = eval_consumers(b_reuse, target=REUSE_HEAD_REV, exact=True)
            b_no_hist = root_td / "reuse_no_history"
            shutil.copytree(b_reuse, b_no_hist, ignore=shutil.ignore_patterns("history"))
            bc_no_hist = bc.verify_bundle(b_no_hist, policy_override="reuse", strict_m0=False, run_consumers=False)
            diffs_6: list[str] = []
            if not bc_ok_reuse["ok"] or cg_ok_r.get("g_rung_01") != "CriterionMet" or py_ok_r != "CriterionMet":
                diffs_6.append(f"valid reuse failed: bc={bc_ok_reuse['ok']} rust={cg_ok_r.get('g_rung_01')} py={py_ok_r}")
            if bc_exact_refuse["ok"] or cg_ex_r.get("g_rung_01") == "CriterionMet" or py_ex_r == "CriterionMet":
                diffs_6.append(f"exact policy failed to reject carry: bc={bc_exact_refuse['ok']} rust={cg_ex_r.get('g_rung_01')} py={py_ex_r}")
            if bc_no_hist["ok"] or bc_no_hist.get("history_valid"):
                diffs_6.append(f"absent history not rejected: {bc_no_hist}")
            out.append({
                "case": "handoff/absent-ancestry-and-exact-carry-refusal",
                "command": " ".join(cmd_r),
                "expected": "reuse=CriterionMet, exact=Pending/refused, absent_history=refused",
                "actual_rust": f"reuse={cg_ok_r.get('g_rung_01')},exact={cg_ex_r.get('g_rung_01')}",
                "actual_python": f"reuse={py_ok_r},exact={py_ex_r},absent_history_valid={bc_no_hist.get('history_valid')}",
                "rust_exit": rc_ex_r,
                "first_diff": diffs_6[0] if diffs_6 else None,
                "ok": len(diffs_6) == 0,
                "elapsed_ms": max(1, round(1000 * (time.monotonic() - t0))),
            })

            # 7. Stale body at an exact SHA tag (matching commit == rev on corrupted G-VV-CG0-04 digest!).
            t0 = time.monotonic()
            b7 = clone_bundle("stale_body_exact_sha")
            g04_hex = clean_idx["bindings"]["gates"]["G-VV-CG0-04"]["b3"].removeprefix("b3:")
            g04_rc = bc.loads_strict((b7 / "bodies" / g04_hex).read_text(encoding="utf-8"), "g04_rc")
            g04_rc["digests"]["dependency"] = "b3:" + "e" * 64
            bad_04_bytes = (json.dumps(g04_rc, indent=1) + "\n").encode("utf-8")
            bad_04_b3 = vi.b3_bytes(bad_04_bytes)
            (b7 / "bodies" / bad_04_b3.removeprefix("b3:")).write_bytes(bad_04_bytes)
            idx7 = bc.loads_strict((b7 / "candidate_index.json").read_text(encoding="utf-8"), "idx7")
            idx7["bindings"]["gates"]["G-VV-CG0-04"]["b3"] = bad_04_b3
            idx7["bindings"]["gates"]["G-VV-CG0-04"]["ref"] = f"ledger:{bad_04_b3}"
            (b7 / "candidate_index.json").write_text(json.dumps(idx7, indent=2) + "\n", encoding="utf-8")
            cl7 = bc.loads_strict((b7 / "view" / bc.CLAIMS_REL).read_text(encoding="utf-8"), "cl7")
            cl7["gate_evidence"]["G-VV-CG0-04"]["artefact_digest"] = bad_04_b3
            cl7["gate_evidence"]["G-VV-CG0-04"]["last_run"] = f"ledger:{bad_04_b3}"
            plant(b7, cl7)
            bc_7, (rc_7, cg_7, cmd_7), py_7 = eval_consumers(b7)
            diffs_7: list[str] = []
            if bc_7["ok"]:
                diffs_7.append("bind_candidate accepted stale body at exact SHA")
            if py_7 == "CriterionMet":
                diffs_7.append(f"python exit_record accepted stale body at exact SHA: {py_7}")
            if cg_7.get("g_rung_01") != "CriterionNotMet":
                diffs_7.append(f"xtask check-gates did not refuse the stale body at exact SHA: {cg_7.get('g_rung_01')}")
            out.append({
                "case": "handoff/stale-body-at-exact-sha",
                "command": " ".join(cmd_7),
                "expected": "rejected (!= CriterionMet)",
                "actual_rust": str(cg_7.get("g_rung_01")),
                "actual_python": py_7,
                "rust_exit": rc_7,
                "first_diff": diffs_7[0] if diffs_7 else None,
                "ok": len(diffs_7) == 0,
                "elapsed_ms": max(1, round(1000 * (time.monotonic() - t0))),
            })
    finally:
        bc._chmod_readonly_tree(root_td)
    return out


def emit_jsonl(
    out_path: Path,
    *,
    cases: list[dict],
    script_digest: str,
    exit_record_digest: str,
    git_rev: str,
) -> str:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    run_id = f"fw75-10-composite-parity-{git_rev[:12]}"
    lines: list[str] = []
    for c in cases:
        rec = {
            "ts": ts,
            "run": run_id,
            "bead": "BD-063",
            "journey": None,
            "stage": f"FW-75.10/{c['case']}",
            "crate": "xtask",
            "git_rev": git_rev,
            "inputs": {
                "check_composite_parity": script_digest,
                "exit_record": exit_record_digest,
            },
            "outcome": "PASS" if c["ok"] else "FAIL",
            "refusal": None,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 120, "rss_mib": 512, "cores": 1},
            "elapsed_ms": int(c.get("elapsed_ms", 1)),
            "fw_bead": "FW-75.10",
            "expected": c.get("expected"),
            "actual_rust": c.get("actual_rust"),
            "actual_python": c.get("actual_python"),
            "first_diff": c.get("first_diff"),
            "exit_code": c.get("rust_exit"),
            "command": c.get("command"),
        }
        lines.append(json.dumps(rec, sort_keys=True))
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return vi.b3_file(out_path)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="FW-75.10 independent G-RUNG-01 6-input parity cross-check")
    parser.add_argument("--rev", default="HEAD", help="Candidate commit to cross-check (default: HEAD)")
    parser.add_argument("--xtask", type=Path, default=DEFAULT_XTASK, help="Path to compiled xtask binary")
    parser.add_argument("--skip-rust-reuse", action="store_true", help="Skip Rust check-gates reusable-digest scan on export")
    parser.add_argument("--skip-handoff", action="store_true", help="Skip FW-75.11 handoff composite challenges")
    parser.add_argument("--log", type=Path, default=None, help="Write §56.0 JSONL log here")
    parser.add_argument("--json", action="store_true", help="Emit JSON report")
    args = parser.parse_args(argv)
    args.xtask = args.xtask.resolve()

    er = load_exit_record()
    git_rev = bc.git_run(ROOT, ["rev-parse", "--verify", f"{args.rev}^{{commit}}"]).decode().strip()

    t0 = time.monotonic()
    oracle_res = check_independent_4096_table()
    py_4096 = check_python_4096_parity(er)
    table_elapsed = max(1, round(1000 * (time.monotonic() - t0)))

    all_cases: list[dict] = [
        {
            "case": "oracle/4096-truth-table",
            "command": "check_independent_4096_table()",
            "expected": "1 met, 63 pending, 4032 not_met",
            "actual_rust": None,
            "actual_python": f"{oracle_res['counts']}",
            "rust_exit": 0,
            "first_diff": None if oracle_res["ok"] else "oracle count mismatch",
            "ok": oracle_res["ok"],
            "elapsed_ms": table_elapsed,
        },
        {
            "case": "python/4096-plus-64-absent-plus-100-perm",
            "command": "check_python_4096_parity(exit_record)",
            "expected": "0 mismatches",
            "actual_rust": None,
            "actual_python": f"mismatches={py_4096['mismatch_count']}, absent={py_4096['absent_mismatches']}, perm={py_4096['perm_mismatches']}",
            "rust_exit": 0,
            "first_diff": None if py_4096["ok"] else str(py_4096["mismatches"][:1]),
            "ok": py_4096["ok"],
            "elapsed_ms": table_elapsed,
        },
    ]

    skipped_rust = False
    if args.xtask.is_file():
        all_cases.extend(run_synthetic_cli_challenges(er, args.xtask))
        all_cases.extend(
            run_candidate_export_check(
                er, args.xtask, git_rev, run_rust_reuse_on_full_export=not args.skip_rust_reuse
            )
        )
        if not args.skip_handoff:
            all_cases.extend(run_fw75_11_handoff_composite_challenges(er, args.xtask, git_rev))
    else:
        skipped_rust = True

    ok = all(c["ok"] for c in all_cases) and not skipped_rust
    log_digest = None
    if args.log is not None:
        log_digest = emit_jsonl(
            args.log,
            cases=all_cases,
            script_digest=vi.b3_file(Path(__file__).resolve()),
            exit_record_digest=vi.b3_file(ROOT / "docs/delivery/BD-075/exit_record.py"),
            git_rev=git_rev,
        )

    payload = {
        "schema": "fchem-fw75-10-composite-parity-v1",
        "git_rev": git_rev,
        "xtask_bin": str(args.xtask),
        "skipped_rust": skipped_rust,
        "oracle_4096": oracle_res,
        "python_4096": py_4096,
        "cases": all_cases,
        "passed": sum(1 for c in all_cases if c["ok"]),
        "total": len(all_cases),
        "ok": ok,
        "log_digest": log_digest,
    }
    if args.json:
        print(json.dumps(payload, indent=2, sort_keys=True))
    else:
        print(
            f"FW-75.10 composite parity ({git_rev[:12]}): {payload['passed']}/{payload['total']} cases passed "
            f"(4096 table: 1 met, 63 pending, 4032 not_met; skipped_rust={skipped_rust})"
        )
        for c in all_cases:
            tag = "PASS" if c["ok"] else "FAIL"
            extra = f" diff={c['first_diff']}" if c.get("first_diff") else ""
            print(f"  [{tag}] {c['case']}: expected={c['expected']} rust={c['actual_rust']} py={c['actual_python']}{extra}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
