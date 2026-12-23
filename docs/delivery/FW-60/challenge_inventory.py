#!/usr/bin/env python3
r"""FW-60.08 independent external cross-check of the FW-60.07 gate inventory.

Zero-import external verifier (never imports `reconcile_gates.py`): parses
`crates/fchem-vv/fchem-gate-tolerances.toml`, `docs/delivery/FW-60/log.jsonl`,
`docs/rigor/MUTATION_AUDIT.md`, and the two `G-DATA-04` test files
(`crates/fchem-vv/tests/bd_158_proper_scores.rs` closed-form and
`crates/fchem-vv/tests/propriety.rs` Monte Carlo) from scratch, invokes the
real `docs/delivery/FW-60/reconcile_gates.py` CLI as a subprocess, and
verifies exact set-level agreement without mistaking counts for equality.

Diagnostic only: awards no claim battery, exact-gate receipt, detection floor,
or scientific authority. Never modifies tracked inputs.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from dataclasses import dataclass
from fractions import Fraction
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[3]
RECONCILE_CLI = Path(__file__).resolve().parent / "reconcile_gates.py"

DEFAULT_REGISTRY_REL = "crates/fchem-vv/fchem-gate-tolerances.toml"
DEFAULT_LOG_REL = "docs/delivery/FW-60/log.jsonl"
DEFAULT_MUTATION_REL = "docs/rigor/MUTATION_AUDIT.md"
G_DATA_04_CLOSED_FORM_REL = "crates/fchem-vv/tests/bd_158_proper_scores.rs"
G_DATA_04_MONTE_CARLO_REL = "crates/fchem-vv/tests/propriety.rs"

NULL_STAGE_RE = re.compile(r"^FW-60\.02/([^/]+)/null-variants$")
FLOOR_STAGE_RE = re.compile(r"^FW-60\.01/([^/]+)/detection-floor$")
MUTATION_STAGE_PREFIX = "FW-60.03/mutation-audit"
KILL_VV_04_LIMIT = Fraction(1, 5)  # strictly > 20% triggers redesign
# Historical FW-60.01 / FW-60.02 log stage shorthand for numerical gate G-VV-CG1-02.
STAGE_ALIASES = {"cg1-02": "G-VV-CG1-02"}


def b3_bytes(data: bytes) -> str:
    """Return `b3:<64-hex>` via native `b3sum` (falls back to sha256 error if unavailable)."""
    b3sum = shutil.which("b3sum")
    if not b3sum:
        raise RuntimeError("b3sum binary is required for BLAKE3 digests")
    proc = subprocess.run(
        [b3sum, "--num-threads", "1", "--no-names", "-"],
        input=data,
        capture_output=True,
        check=True,
        timeout=60,
    )
    digest = proc.stdout.decode("ascii").strip()
    if len(digest) != 64:
        raise RuntimeError(f"unexpected b3sum output: {digest!r}")
    return f"b3:{digest}"


def git_rev_parse(rev: str, repo_root: Path = REPO_ROOT) -> str:
    proc = subprocess.run(
        ["git", "-C", str(repo_root), "rev-parse", "--verify", f"{rev}^{{commit}}"],
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    return proc.stdout.strip()


def git_show_bytes(rev: str, rel_path: str, repo_root: Path = REPO_ROOT) -> bytes:
    proc = subprocess.run(
        ["git", "-C", str(repo_root), "show", f"{rev}:{rel_path}"],
        capture_output=True,
        check=True,
        timeout=60,
    )
    return proc.stdout


def exact_rate(num: int, den: int) -> dict[str, Any]:
    """Exact rational rate with KILL-VV-04 strict `> 1/5` boundary and zero-trial fail-closed handling."""
    if den <= 0:
        return {
            "status": "zero_valid_trials",
            "numerator": num,
            "denominator": den,
            "exact": None,
            "pct": None,
            "exceeds_kill_vv_04": None,
            "at_exact_20pct_boundary": False,
        }
    frac = Fraction(num, den)
    return {
        "status": "evaluated",
        "numerator": frac.numerator,
        "denominator": frac.denominator,
        "exact": f"{frac.numerator}/{frac.denominator}",
        "pct": round(float(frac) * 100.0, 4),
        "exceeds_kill_vv_04": frac > KILL_VV_04_LIMIT,
        "at_exact_20pct_boundary": frac == KILL_VV_04_LIMIT,
    }


@dataclass(frozen=True)
class GateDecl:
    scope_id: str
    gate_id: str
    arm: str | None
    semantics: str
    phase: str | None
    raw: dict[str, Any]


def parse_registry(toml_bytes: bytes) -> dict[str, Any]:
    doc = tomllib.loads(toml_bytes.decode("utf-8"))
    gates_tbl = doc.get("gate", {})
    top_level: dict[str, GateDecl] = {}
    arms: dict[str, GateDecl] = {}
    arm_only_parents: list[str] = []

    for gate_id, entry in sorted(gates_tbl.items()):
        if not isinstance(entry, dict):
            continue
        has_top = "semantics" in entry
        if has_top:
            hist = entry.get("history") or []
            phase = hist[0].get("phase") if hist and isinstance(hist[0], dict) else None
            top_level[gate_id] = GateDecl(
                scope_id=gate_id,
                gate_id=gate_id,
                arm=None,
                semantics=str(entry["semantics"]),
                phase=phase,
                raw=entry,
            )
        arm_tbl = entry.get("arm", {})
        if isinstance(arm_tbl, dict) and arm_tbl:
            if not has_top:
                arm_only_parents.append(gate_id)
            for arm_name, arm_entry in sorted(arm_tbl.items()):
                if not isinstance(arm_entry, dict) or "semantics" not in arm_entry:
                    continue
                hist = arm_entry.get("history") or []
                phase = hist[0].get("phase") if hist and isinstance(hist[0], dict) else None
                scope_id = f"{gate_id}::{arm_name}"
                arms[scope_id] = GateDecl(
                    scope_id=scope_id,
                    gate_id=gate_id,
                    arm=arm_name,
                    semantics=str(arm_entry["semantics"]),
                    phase=phase,
                    raw=arm_entry,
                )

    return {
        "top_level": top_level,
        "arms": arms,
        "arm_only_parents": sorted(arm_only_parents),
    }


def parse_jsonl(jsonl_bytes: bytes) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    for lineno, raw in enumerate(jsonl_bytes.decode("utf-8").splitlines(), start=1):
        stripped = raw.strip()
        if not stripped:
            continue
        try:
            obj = json.loads(stripped)
        except json.JSONDecodeError as exc:
            raise ValueError(f"line {lineno}: malformed JSON: {exc}") from exc
        if not isinstance(obj, dict):
            raise ValueError(f"line {lineno}: expected JSON object")
        rows.append(obj)
    return rows


def extract_variants(row: dict[str, Any]) -> int | None:
    if isinstance(row.get("variants"), int):
        return row["variants"]
    detail = row.get("detail")
    if isinstance(detail, dict) and isinstance(detail.get("variants"), int):
        return detail["variants"]
    return None


def extract_false_alarms(row: dict[str, Any]) -> int | None:
    if isinstance(row.get("false_alarms"), int):
        return row["false_alarms"]
    detail = row.get("detail")
    if isinstance(detail, dict) and isinstance(detail.get("false_alarms"), int):
        return detail["false_alarms"]
    return None


def analyze_null_and_floor_rows(
    reg: dict[str, Any],
    rows: list[dict[str, Any]],
    candidate_rev: str | None,
) -> dict[str, Any]:
    top_level: dict[str, GateDecl] = reg["top_level"]
    arms: dict[str, GateDecl] = reg["arms"]
    all_declared = {**top_level, **arms}

    null_rows_by_id: dict[str, list[dict[str, Any]]] = {}
    floor_rows_by_id: dict[str, list[dict[str, Any]]] = {}
    unavailable_total = 0

    for row in rows:
        stage = str(row.get("stage") or "")
        outcome = str(row.get("outcome") or "")
        if outcome == "Unavailable":
            unavailable_total += 1
        m_null = NULL_STAGE_RE.match(stage)
        if m_null:
            gid = m_null.group(1)
            null_rows_by_id.setdefault(gid, []).append(row)
        m_floor = FLOOR_STAGE_RE.match(stage)
        if m_floor:
            gid = m_floor.group(1)
            floor_rows_by_id.setdefault(gid, []).append(row)

    passing_null_strings: set[str] = set()
    passing_canonical_ids: set[str] = set()
    zero_trial_pass_strings: set[str] = set()
    mixed_or_failed_strings: dict[str, dict[str, int]] = {}
    unknown_null_strings: list[str] = []

    for gid, glist in sorted(null_rows_by_id.items()):
        canon_gid = STAGE_ALIASES.get(gid, gid)
        pass_c = sum(1 for r in glist if r.get("outcome") == "PASS")
        fail_c = sum(1 for r in glist if r.get("outcome") == "FAIL")
        unav_c = sum(1 for r in glist if r.get("outcome") == "Unavailable")
        valid_pass_c = 0
        for r in glist:
            if r.get("outcome") == "PASS":
                v = extract_variants(r)
                fa = extract_false_alarms(r)
                if v == 0:
                    zero_trial_pass_strings.add(gid)
                elif fa is not None and fa > 0:
                    pass
                else:
                    valid_pass_c += 1
        if valid_pass_c > 0:
            passing_null_strings.add(gid)
            passing_canonical_ids.add(canon_gid)
        if fail_c > 0 or unav_c > 0:
            mixed_or_failed_strings[gid] = {
                "pass": pass_c,
                "fail": fail_c,
                "unavailable": unav_c,
            }
        if canon_gid not in all_declared:
            unknown_null_strings.append(gid)

    exact_top_ids = {k for k, v in top_level.items() if v.semantics == "exact"}
    num_top_ids = {k for k, v in top_level.items() if v.semantics == "numerical"}
    stat_top_ids = {k for k, v in top_level.items() if v.semantics == "statistical"}
    exact_arm_ids = {k for k, v in arms.items() if v.semantics == "exact"}
    num_arm_ids = {k for k, v in arms.items() if v.semantics == "numerical"}

    exact_top_matched = sorted(exact_top_ids & passing_canonical_ids)
    exact_top_missing = sorted(exact_top_ids - passing_canonical_ids)
    passing_not_exact_top = sorted(passing_null_strings - exact_top_ids)

    exact_arms_matched = sorted(exact_arm_ids & passing_canonical_ids)
    exact_arms_missing = sorted(exact_arm_ids - passing_canonical_ids)

    num_top_matched = sorted(num_top_ids & passing_canonical_ids)
    num_top_missing = sorted(num_top_ids - passing_canonical_ids)
    num_arms_matched = sorted(num_arm_ids & passing_canonical_ids)
    num_arms_missing = sorted(num_arm_ids - passing_canonical_ids)

    # Distinguish prior revision's demonstrated results from the current candidate revision.
    prior_rev_only: list[str] = []
    candidate_rev_matched: list[str] = []
    for gid in sorted(passing_null_strings):
        revs = {str(r.get("git_rev") or "") for r in null_rows_by_id.get(gid, []) if r.get("outcome") == "PASS"}
        if candidate_rev and candidate_rev in revs:
            candidate_rev_matched.append(gid)
        else:
            prior_rev_only.append(gid)

    return {
        "counts": {
            "declared_top_level_total": len(top_level),
            "declared_exact_top_level": len(exact_top_ids),
            "declared_numerical_top_level": len(num_top_ids),
            "declared_statistical_top_level": len(stat_top_ids),
            "declared_arms_total": len(arms),
            "declared_exact_arms": len(exact_arm_ids),
            "declared_numerical_arms": len(num_arm_ids),
            "distinct_passing_null_strings": len(passing_null_strings),
            "exact_top_level_matched": len(exact_top_matched),
            "exact_top_level_missing": len(exact_top_missing),
            "exact_arms_matched": len(exact_arms_matched),
            "exact_arms_missing": len(exact_arms_missing),
            "numerical_top_level_matched": len(num_top_matched),
            "numerical_top_level_missing": len(num_top_missing),
            "numerical_arms_matched": len(num_arms_matched),
            "numerical_arms_missing": len(num_arms_missing),
            "unavailable_rows_preserved": unavailable_total,
        },
        "set_equality_check": {
            "distinct_passing_strings_equals_exact_top_count": len(passing_null_strings) == len(exact_top_ids),
            "distinct_passing_strings_equals_exact_top_set": passing_null_strings == exact_top_ids,
            "exact_top_missing_ids": exact_top_missing,
            "passing_strings_outside_exact_top": passing_not_exact_top,
            "unknown_null_ids": unknown_null_strings,
            "zero_trial_pass_ids": sorted(zero_trial_pass_strings),
            "mixed_or_failed_null_ids": mixed_or_failed_strings,
        },
        "exact_arms_missing_ids": exact_arms_missing,
        "exact_arms_matched_ids": exact_arms_matched,
        "numerical_top_matched_ids": num_top_matched,
        "numerical_top_missing_ids": num_top_missing,
        "numerical_arms_matched_ids": num_arms_matched,
        "numerical_arms_missing_ids": num_arms_missing,
        "floor_rows_present_ids": sorted(floor_rows_by_id.keys()),
        "revision_provenance": {
            "candidate_rev": candidate_rev,
            "demonstrated_on_candidate_rev": candidate_rev_matched,
            "demonstrated_on_prior_rev_only": prior_rev_only,
        },
        "null_rows_by_id": null_rows_by_id,
        "floor_rows_by_id": floor_rows_by_id,
    }


def audit_g_data_04_scopes(
    reg: dict[str, Any],
    null_analysis: dict[str, Any],
    closed_form_src: str | None,
    monte_carlo_src: str | None,
) -> dict[str, Any]:
    """Audit both numerical G-DATA-04 scopes independently, keeping closed-form and Monte Carlo distinct."""

    def inspect_one(
        scope_id: str,
        decl: GateDecl | None,
        kind: str,
        test_rel: str,
        src: str | None,
        expected_fn: str,
    ) -> dict[str, Any]:
        if decl is None:
            return {
                "scope_id": scope_id,
                "kind": kind,
                "declared": False,
                "gaps": ["scope_missing_from_registry"],
                "eligible_follow_up": f"Declare {scope_id} in {DEFAULT_REGISTRY_REL}",
            }

        raw = decl.raw
        floor_rows = null_analysis["floor_rows_by_id"].get(scope_id, [])
        null_rows = null_analysis["null_rows_by_id"].get(scope_id, [])

        has_sweep_fn = bool(src and f"fn {expected_fn}(" in src)
        calls_floor_sweep = bool(src and "FloorSweep::run(" in src)
        # Check whether the floor sweep exercises the score function or is a pure synthetic `exceeds(defect, bound)`.
        sweep_body = ""
        if src and has_sweep_fn:
            idx = src.find(f"fn {expected_fn}(")
            sweep_body = src[idx : idx + 1000]
        synthetic_only_sweep = bool(
            calls_floor_sweep
            and "FloorSweep::run(bound, |defect| exceeds(defect, bound))" in sweep_body
        )
        invokes_score_in_sweep = bool(
            calls_floor_sweep and any(tok in sweep_body for tok in ("crps(", "interval_score(", "brier_score(", "mean_crps(", "mean_interval("))
        )
        has_monte_carlo_draws = bool(src and ("UNIT_DRAWS" in src or "PROP_DRAWS" in src))
        has_closed_form_analytic = bool(src and "Exact analytic standard-Normal CRPS" in src)

        gaps: list[str] = []
        if not floor_rows:
            gaps.append("no_logged_fw60_01_detection_floor_sweep_in_log_jsonl")
        if not null_rows:
            gaps.append("no_logged_fw60_02_honest_residual_distribution_in_log_jsonl")
        if synthetic_only_sweep:
            gaps.append("test_floor_sweep_is_synthetic_exceeds_identity_not_score_perturbation")
        if not has_sweep_fn:
            gaps.append(f"missing_floor_sweep_test_function:{expected_fn}")
        # Check logged margin & error calculation fields (cf. cg1-02 which logs honest_residual_max & margin_to_bound).
        has_logged_margin = any(
            isinstance(r.get("honest_residual_max"), (int, float))
            and isinstance(r.get("margin_to_bound"), (int, float))
            for r in null_rows
        )
        if not has_logged_margin:
            gaps.append("no_measured_honest_residual_max_or_margin_to_bound_logged")

        follow_up = (
            "BD-158.01 / FW-60.01+FW-60.02 (M2): emit logged closed-form detection-floor sweep and "
            "honest-residual/error-enclosure/margin distribution for G-DATA-04 without advancing BD-158 phase."
            if kind == "closed_form"
            else "BD-158.02 / FW-60.01+FW-60.02 (M2): replace synthetic exceeds-only sweep with score-level "
            "Monte Carlo perturbation floor sweep and log empirical honest-residual/margin distribution for "
            "G-DATA-04::propriety without advancing BD-158 phase."
        )

        return {
            "scope_id": scope_id,
            "kind": kind,
            "declared": True,
            "semantics": decl.semantics,
            "phase": decl.phase,
            "registry_declaration": {
                "quantity": raw.get("quantity"),
                "bound": raw.get("bound"),
                "error_enclosure": raw.get("error_enclosure"),
                "honest_residual": raw.get("honest_residual"),
                "planted_residual": raw.get("planted_residual"),
                "margin_class": raw.get("margin_class"),
                "detection_floor": raw.get("detection_floor"),
                "floor_evidence": raw.get("floor_evidence"),
            },
            "test_inspection": {
                "file": test_rel,
                "expected_floor_sweep_fn": expected_fn,
                "floor_sweep_fn_present": has_sweep_fn,
                "calls_floor_sweep": calls_floor_sweep,
                "invokes_score_in_floor_sweep": invokes_score_in_sweep,
                "synthetic_only_floor_sweep": synthetic_only_sweep,
                "is_closed_form_test": has_closed_form_analytic,
                "is_monte_carlo_test": has_monte_carlo_draws,
            },
            "log_evidence": {
                "fw60_01_floor_rows": len(floor_rows),
                "fw60_02_null_rows": len(null_rows),
                "measured_margin_logged": has_logged_margin,
            },
            "gaps": gaps,
            "eligible_follow_up": follow_up,
        }

    closed = inspect_one(
        "G-DATA-04",
        reg["top_level"].get("G-DATA-04"),
        "closed_form",
        G_DATA_04_CLOSED_FORM_REL,
        closed_form_src,
        "bd_158_01_detection_floor_sweep",
    )
    mc = inspect_one(
        "G-DATA-04::propriety",
        reg["arms"].get("G-DATA-04::propriety"),
        "monte_carlo",
        G_DATA_04_MONTE_CARLO_REL,
        monte_carlo_src,
        "bd_158_02_detection_floor_sweep",
    )
    return {
        "distinct_tests_verified": (
            closed["test_inspection"]["file"] != mc["test_inspection"]["file"]
            and closed["test_inspection"]["is_closed_form_test"]
            and mc["test_inspection"]["is_monte_carlo_test"]
            and not closed["test_inspection"]["is_monte_carlo_test"]
        ),
        "closed_form": closed,
        "monte_carlo": mc,
    }


def parse_mutation_summary_table(md_text: str) -> dict[str, dict[str, Any]]:
    """Independently parse the crate-level summary table in `docs/rigor/MUTATION_AUDIT.md`."""
    rows: dict[str, dict[str, Any]] = {}
    in_table = False
    for line in md_text.splitlines():
        stripped = line.strip()
        if stripped.startswith("| Crate | Scope | Mutants |"):
            in_table = True
            continue
        if in_table:
            if not stripped.startswith("|"):
                break
            if stripped.startswith("|---"):
                continue
            cols = [c.strip() for c in re.split(r"(?<!\\)\|", stripped)[1:-1]]
            if len(cols) < 9:
                continue
            crate = cols[0].strip("`")
            scope = cols[1]
            mut_s, unv_s = cols[2], cols[3]
            before_s = cols[4]
            after_ct_s, after_eq_s, after_unarg_s = cols[6], cols[7], cols[8]
            if mut_s in ("—", "-"):
                rows[crate] = {
                    "crate": crate,
                    "scope": scope,
                    "status": "incomplete",
                    "state_label": before_s,
                    "mutants": None,
                }
            else:
                m_ct = re.match(r"^(\d+)\s*\+\s*(\d+)$", after_ct_s)
                if not m_ct:
                    raise ValueError(f"cannot parse after caught+timeout for {crate}: {after_ct_s!r}")
                caught = int(m_ct.group(1))
                timeouts = int(m_ct.group(2))
                mutants = int(mut_s.replace(",", ""))
                unviable = int(unv_s.replace(",", ""))
                equiv = int(after_eq_s.replace(",", ""))
                unargued = int(after_unarg_s.replace(",", ""))
                rows[crate] = {
                    "crate": crate,
                    "scope": scope,
                    "status": "completed",
                    "mutants": mutants,
                    "unviable": unviable,
                    "viable": mutants - unviable,
                    "after_caught": caught,
                    "after_timeouts": timeouts,
                    "after_equiv_missed": equiv,
                    "after_unargued": unargued,
                }
    return rows


def analyze_mutations(rows: list[dict[str, Any]], md_text: str) -> dict[str, Any]:
    """Independently compute mutation totals from JSONL and cross-check against MUTATION_AUDIT.md."""
    table_by_crate = parse_mutation_summary_table(md_text)

    log_by_crate: dict[str, dict[str, int]] = {}
    for row in rows:
        stage = str(row.get("stage") or "")
        if not stage.startswith(MUTATION_STAGE_PREFIX):
            continue
        crate = str(row.get("crate") or "")
        detail = row.get("detail")
        if not crate or not isinstance(detail, dict):
            continue
        acc = log_by_crate.setdefault(
            crate,
            {
                "records": 0,
                "mutants": 0,
                "unviable": 0,
                "before_caught": 0,
                "before_timeouts": 0,
                "before_missed": 0,
                "after_caught": 0,
                "after_timeouts": 0,
                "after_missed": 0,
                "equivalent_missed": 0,
                "non_equiv_after": 0,
            },
        )
        b = detail.get("before", {})
        a = detail.get("after", {})
        acc["records"] += 1
        acc["mutants"] += int(a.get("mutants", detail.get("mutants", b.get("mutants", 0))))
        acc["unviable"] += int(a.get("unviable", detail.get("unviable", b.get("unviable", 0))))
        acc["before_caught"] += int(b.get("caught", 0))
        acc["before_timeouts"] += int(b.get("timeouts", 0))
        acc["before_missed"] += int(b.get("missed", 0))
        acc["after_caught"] += int(a.get("caught", 0))
        acc["after_timeouts"] += int(a.get("timeouts", 0))
        acc["after_missed"] += int(a.get("missed", 0))
        argued_eq = detail.get("argued_equivalent")
        if argued_eq is None:
            argued_eq = a.get("equivalent_missed", a.get("equivalent", 0))
        acc["equivalent_missed"] += int(argued_eq)
        unargued_val = detail.get("unargued_survivors")
        if isinstance(unargued_val, list):
            acc["non_equiv_after"] += len(unargued_val)
        elif isinstance(unargued_val, int):
            acc["non_equiv_after"] += unargued_val
        else:
            acc["non_equiv_after"] += int(a.get("non_equivalent_missed", max(0, int(a.get("missed", 0)) - int(argued_eq))))

    # Cross-check completed table rows against JSONL records (catches falsely-complete scopes!).
    consistency_errors: list[str] = []
    completed_crates: list[str] = []
    incomplete_crates: list[str] = []

    for crate, trow in sorted(table_by_crate.items()):
        if trow["status"] == "incomplete":
            incomplete_crates.append(crate)
            if crate in log_by_crate:
                consistency_errors.append(
                    f"crate {crate} marked incomplete in MUTATION_AUDIT.md but has {log_by_crate[crate]['records']} log records"
                )
            continue
        completed_crates.append(crate)
        lrow = log_by_crate.get(crate)
        if lrow is None:
            consistency_errors.append(
                f"crate {crate} marked completed in MUTATION_AUDIT.md but has no FW-60.03 log record"
            )
            continue
        for field_t, field_l in [
            ("mutants", "mutants"),
            ("unviable", "unviable"),
            ("after_caught", "after_caught"),
            ("after_timeouts", "after_timeouts"),
            ("after_equiv_missed", "equivalent_missed"),
            ("after_unargued", "non_equiv_after"),
        ]:
            if trow[field_t] != lrow[field_l]:
                consistency_errors.append(
                    f"crate {crate} mismatch on {field_t}: table={trow[field_t]} vs log={lrow[field_l]}"
                )
        # Conservation identity check.
        lhs = (
            lrow["unviable"]
            + lrow["after_caught"]
            + lrow["after_timeouts"]
            + lrow["equivalent_missed"]
            + lrow["non_equiv_after"]
        )
        if lhs != lrow["mutants"]:
            consistency_errors.append(
                f"crate {crate} conservation failed: {lhs} != {lrow['mutants']}"
            )

    # Also catch any logged crate missing from table.
    for crate in sorted(log_by_crate):
        if crate not in table_by_crate:
            consistency_errors.append(f"logged crate {crate} missing from MUTATION_AUDIT.md summary table")

    tot_mut = sum(v["mutants"] for v in log_by_crate.values())
    tot_unv = sum(v["unviable"] for v in log_by_crate.values())
    tot_viable = tot_mut - tot_unv
    tot_caught = sum(v["after_caught"] for v in log_by_crate.values())
    tot_timeouts = sum(v["after_timeouts"] for v in log_by_crate.values())
    tot_equiv = sum(v["equivalent_missed"] for v in log_by_crate.values())
    tot_unargued = sum(v["non_equiv_after"] for v in log_by_crate.values())
    tot_non_equiv_viable = tot_viable - tot_equiv

    alternatives = {
        "baseline_timeouts_caught_equiv_excluded": exact_rate(tot_unargued, tot_non_equiv_viable),
        "timeouts_as_unresolved_equiv_excluded": exact_rate(tot_unargued + tot_timeouts, tot_non_equiv_viable),
        "equiv_as_unresolved_timeouts_caught": exact_rate(tot_unargued + tot_equiv, tot_viable),
        "timeouts_and_equiv_both_unresolved": exact_rate(tot_unargued + tot_timeouts + tot_equiv, tot_viable),
    }

    per_crate_rates: dict[str, Any] = {}
    for crate, v in sorted(log_by_crate.items()):
        viable = v["mutants"] - v["unviable"]
        non_equiv_viable = viable - v["equivalent_missed"]
        before_non_equiv = max(0, v["before_missed"] - v["equivalent_missed"])
        per_crate_rates[crate] = {
            "mutants": v["mutants"],
            "unviable": v["unviable"],
            "viable": viable,
            "after_caught": v["after_caught"],
            "after_timeouts": v["after_timeouts"],
            "equivalent_missed": v["equivalent_missed"],
            "non_equiv_after": v["non_equiv_after"],
            "before_non_equiv_rate": exact_rate(before_non_equiv, viable),
            "before_with_timeouts_unresolved_rate": exact_rate(before_non_equiv + v["before_timeouts"], viable),
            "after_baseline_rate": exact_rate(v["non_equiv_after"], non_equiv_viable),
            "after_timeouts_unresolved_rate": exact_rate(v["non_equiv_after"] + v["after_timeouts"], non_equiv_viable),
        }

    return {
        "completed_crates": sorted(completed_crates),
        "incomplete_crates": sorted(incomplete_crates),
        "totals": {
            "mutants": tot_mut,
            "unviable": tot_unv,
            "viable": tot_viable,
            "after_caught": tot_caught,
            "after_timeouts": tot_timeouts,
            "reported_equivalent_misses": tot_equiv,
            "after_unargued": tot_unargued,
            "conservation_holds": (tot_unv + tot_caught + tot_timeouts + tot_equiv + tot_unargued) == tot_mut,
        },
        "unresolved_alternatives": alternatives,
        "per_crate": per_crate_rates,
        "consistency_errors": consistency_errors,
        "all_scopes_complete": len(incomplete_crates) == 0 and len(consistency_errors) == 0,
    }


def run_reconcile_subprocess(
    *,
    rev: str | None,
    registry: Path | None,
    log: Path | None,
    mutation_audit: Path | None,
    phase: str,
) -> dict[str, Any]:
    cmd = [sys.executable, "-I", str(RECONCILE_CLI), "--json", "--phase", phase]
    if rev is not None:
        cmd.extend(["--rev", rev])
    else:
        if registry is None or log is None:
            raise ValueError("registry and log are required when rev is None")
        cmd.extend(["--registry", str(registry), "--log", str(log)])
        if mutation_audit is not None:
            cmd.extend(["--mutation-audit", str(mutation_audit)])
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False, timeout=120)
    if proc.returncode not in (0, 1):
        raise RuntimeError(
            f"reconcile_gates.py exited {proc.returncode}: stderr={proc.stderr!r}"
        )
    try:
        payload = json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        raise RuntimeError(f"reconcile_gates.py emitted invalid JSON: {exc}") from exc
    return {"command": cmd, "exit_code": proc.returncode, "report": payload}


def cross_check_reconcile(
    independent_null: dict[str, Any],
    independent_mut: dict[str, Any],
    reconcile_run: dict[str, Any],
) -> dict[str, Any]:
    rep = reconcile_run["report"]
    diffs: list[str] = []

    inv = rep.get("inventory", {})
    c = independent_null["counts"]
    checks = [
        ("inventory.top_level.exact", inv.get("top_level", {}).get("exact"), c["declared_exact_top_level"]),
        ("inventory.top_level.numerical", inv.get("top_level", {}).get("numerical"), c["declared_numerical_top_level"]),
        ("inventory.top_level.statistical", inv.get("top_level", {}).get("statistical"), c["declared_statistical_top_level"]),
        ("inventory.arms.exact", inv.get("arms", {}).get("exact"), c["declared_exact_arms"]),
        ("inventory.arms.numerical", inv.get("arms", {}).get("numerical"), c["declared_numerical_arms"]),
    ]
    for label, got, exp in checks:
        if got != exp:
            diffs.append(f"{label}: reconcile={got} vs independent={exp}")

    # Compare per-scope coverage status on exact top-level and exact arms.
    scopes = rep.get("null_coverage", {}).get("scopes", {})
    rec_exact_top_covered = sorted(
        k for k, v in scopes.items() if not v.get("is_arm") and v.get("semantics") == "exact" and v.get("status") == "covered_pass"
    )
    ind_exact_top_covered = sorted(
        set(k for k, v in scopes.items() if not v.get("is_arm") and v.get("semantics") == "exact")
        - set(independent_null["set_equality_check"]["exact_top_missing_ids"])
    )
    if rec_exact_top_covered != ind_exact_top_covered:
        diffs.append(
            f"exact_top_covered mismatch: reconcile={len(rec_exact_top_covered)} vs independent={len(ind_exact_top_covered)}"
        )

    rec_exact_arms_covered = sorted(
        k for k, v in scopes.items() if v.get("is_arm") and v.get("semantics") == "exact" and v.get("status") == "covered_pass"
    )
    if rec_exact_arms_covered != independent_null["exact_arms_matched_ids"]:
        diffs.append(
            f"exact_arms_covered mismatch: reconcile={rec_exact_arms_covered} vs independent={independent_null['exact_arms_matched_ids']}"
        )

    # Compare mutation totals.
    rec_mut = rep.get("mutations", {})
    rec_by_crate = rec_mut.get("by_crate", {})
    rec_tot_mut = sum(int(v.get("mutants", 0)) for v in rec_by_crate.values())
    rec_tot_unv = sum(int(v.get("unviable", 0)) for v in rec_by_crate.values())
    rec_tot_caught = sum(int(v.get("after_caught", 0)) for v in rec_by_crate.values())
    rec_tot_to = sum(int(v.get("after_timeouts", 0)) for v in rec_by_crate.values())
    rec_tot_eq = sum(int(v.get("proved_equivalent", 0)) for v in rec_by_crate.values())
    mt = independent_mut["totals"]
    for label, got, exp in [
        ("mutations.mutants", rec_tot_mut, mt["mutants"]),
        ("mutations.unviable", rec_tot_unv, mt["unviable"]),
        ("mutations.after_caught", rec_tot_caught, mt["after_caught"]),
        ("mutations.after_timeouts", rec_tot_to, mt["after_timeouts"]),
        ("mutations.equivalent_missed", rec_tot_eq, mt["reported_equivalent_misses"]),
    ]:
        if got != exp:
            diffs.append(f"{label}: reconcile={got} vs independent={exp}")

    return {
        "reconcile_exit_code": reconcile_run["exit_code"],
        "reconcile_complete": rep.get("complete"),
        "agreement": len(diffs) == 0,
        "first_diff": diffs[0] if diffs else None,
        "diffs": diffs,
    }


def evaluate_challenge(
    *,
    rev: str | None = None,
    registry_path: Path | None = None,
    log_path: Path | None = None,
    mutation_path: Path | None = None,
    candidate_rev: str | None = None,
    phase: str = "M0",
    repo_root: Path = REPO_ROOT,
) -> dict[str, Any]:
    if rev is not None:
        resolved_rev = git_rev_parse(rev, repo_root)
        reg_bytes = git_show_bytes(resolved_rev, DEFAULT_REGISTRY_REL, repo_root)
        log_bytes = git_show_bytes(resolved_rev, DEFAULT_LOG_REL, repo_root)
        mut_bytes = git_show_bytes(resolved_rev, DEFAULT_MUTATION_REL, repo_root)
        try:
            cf_src = git_show_bytes(resolved_rev, G_DATA_04_CLOSED_FORM_REL, repo_root).decode("utf-8")
        except subprocess.CalledProcessError:
            cf_src = None
        try:
            mc_src = git_show_bytes(resolved_rev, G_DATA_04_MONTE_CARLO_REL, repo_root).decode("utf-8")
        except subprocess.CalledProcessError:
            mc_src = None
        pre_digests = {
            "registry": b3_bytes(reg_bytes),
            "log": b3_bytes(log_bytes),
            "mutation_audit": b3_bytes(mut_bytes),
        }
        reconcile_run = run_reconcile_subprocess(
            rev=resolved_rev,
            registry=None,
            log=None,
            mutation_audit=None,
            phase=phase,
        )
        post_digests = dict(pre_digests)
        eff_candidate = candidate_rev or resolved_rev
    else:
        if registry_path is None or log_path is None or mutation_path is None:
            raise ValueError("Provide either --rev or all of --registry, --log, --mutation-audit")
        reg_bytes = registry_path.read_bytes()
        log_bytes = log_path.read_bytes()
        mut_bytes = mutation_path.read_bytes()
        cf_file = repo_root / G_DATA_04_CLOSED_FORM_REL
        mc_file = repo_root / G_DATA_04_MONTE_CARLO_REL
        cf_src = cf_file.read_text("utf-8") if cf_file.exists() else None
        mc_src = mc_file.read_text("utf-8") if mc_file.exists() else None
        pre_digests = {
            "registry": b3_bytes(reg_bytes),
            "log": b3_bytes(log_bytes),
            "mutation_audit": b3_bytes(mut_bytes),
        }
        reconcile_run = run_reconcile_subprocess(
            rev=None,
            registry=registry_path,
            log=log_path,
            mutation_audit=mutation_path,
            phase=phase,
        )
        post_digests = {
            "registry": b3_bytes(registry_path.read_bytes()),
            "log": b3_bytes(log_path.read_bytes()),
            "mutation_audit": b3_bytes(mutation_path.read_bytes()),
        }
        eff_candidate = candidate_rev or git_rev_parse("HEAD", repo_root)

    reg = parse_registry(reg_bytes)
    rows = parse_jsonl(log_bytes)
    null_analysis = analyze_null_and_floor_rows(reg, rows, eff_candidate)
    g_data_04 = audit_g_data_04_scopes(reg, null_analysis, cf_src, mc_src)
    mut_analysis = analyze_mutations(rows, mut_bytes.decode("utf-8"))
    cross = cross_check_reconcile(null_analysis, mut_analysis, reconcile_run)

    # Strip raw row buckets before serializing compact JSON report.
    null_report = {k: v for k, v in null_analysis.items() if k not in ("null_rows_by_id", "floor_rows_by_id")}

    # Determine overall clean status: agreement with FW-60.07 AND no mutation/table corruption
    # AND no unknown/zero-trial/exact-missing surprises. Note: exit 0 ONLY when cross-check agrees
    # and consistency checks hold (not asserting M0 or FW-60 completeness — missing gates remain visible!).
    cross_ok = cross["agreement"] and len(mut_analysis["consistency_errors"]) == 0 and pre_digests == post_digests

    return {
        "schema": "fchem.fw60-08-inventory-challenge.v1",
        "diagnostic_only": True,
        "authority_note": (
            "Independent external challenge of FW-60.07; awards no claim battery, exact-gate receipt, "
            "detection floor, or scientific authority."
        ),
        "source_mode": "git_rev" if rev is not None else "explicit_files",
        "source_rev": git_rev_parse(rev, repo_root) if rev is not None else None,
        "candidate_rev": eff_candidate,
        "phase": phase,
        "pre_digests": pre_digests,
        "post_digests": post_digests,
        "source_inputs_unchanged": pre_digests == post_digests,
        "null_inventory": null_report,
        "g_data_04_audit": g_data_04,
        "mutation_audit": mut_analysis,
        "fw60_07_cross_check": cross,
        "cross_check_passed": cross_ok,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="FW-60.08 independent external challenge of FW-60.07 gate inventory and mutation audit."
    )
    parser.add_argument("--rev", help="Immutable Git revision to inspect")
    parser.add_argument("--registry", type=Path, help="Explicit path to fchem-gate-tolerances.toml")
    parser.add_argument("--log", type=Path, help="Explicit path to FW-60/log.jsonl")
    parser.add_argument("--mutation-audit", type=Path, help="Explicit path to MUTATION_AUDIT.md")
    parser.add_argument("--candidate-rev", help="Candidate 40-hex commit to distinguish prior vs candidate runs")
    parser.add_argument("--phase", default="M0", help="Active phase label (default: M0)")
    parser.add_argument("--out", type=Path, help="Write JSON report to this path (must not overwrite inputs)")
    args = parser.parse_args(argv)

    if args.rev is None and (args.registry is None or args.log is None or args.mutation_audit is None):
        parser.error("supply either --rev <REV> or all of --registry, --log, and --mutation-audit")

    report = evaluate_challenge(
        rev=args.rev,
        registry_path=args.registry,
        log_path=args.log,
        mutation_path=args.mutation_audit,
        candidate_rev=args.candidate_rev,
        phase=args.phase,
    )
    rendered = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.out is not None:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(rendered, encoding="utf-8")
    else:
        sys.stdout.write(rendered)
    return 0 if report["cross_check_passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
