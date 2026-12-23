#!/usr/bin/env python3
"""FW-60.07: Read-only reconciliation of null-test coverage and mutation counts against
`crates/fchem-vv/fchem-gate-tolerances.toml` at a named Git revision or explicit file set.

Diagnostic only: has no authority to qualify a gate, move a tolerance, open a phase, populate
a missing run, or substitute for independent BD-137 review. Preserves every historical failure,
retry, unavailable environment, and pending scope intact. Never assigns product `FCHEM-*`
refusal codes for missing audit evidence.

Usage:
  python3 -I docs/delivery/FW-60/reconcile_gates.py --rev c2fe160a [--json]
  python3 -I docs/delivery/FW-60/reconcile_gates.py --registry <TOML> --log <JSONL> [--mutation-audit <MD>] [--json]
"""
from __future__ import annotations

import argparse
from fractions import Fraction
import json
import os
import re
import subprocess
import sys
import time
import tomllib
from pathlib import Path
from typing import Any

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO / "docs" / "delivery" / "records"))
from verify_index import _b3_pure_hex  # noqa: E402

SCHEMA = "fchem.fw60-07-gate-reconciliation.v1"
KILL_VV_04_THRESHOLD = Fraction(1, 5)  # strictly > 20% non-equivalent survivors triggers redesign
STAGE_ALIASES = {
    "cg1-02": "G-VV-CG1-02",
}
VALID_SEMANTICS = frozenset({"exact", "numerical", "statistical"})
KNOWN_PENDING_MUTATION_SCOPES = (
    {"crate": "fchem-formulation", "scope": "basis/weighed and recipe (17 files, 928 mutants)", "status": "in_progress"},
    {"crate": "fchem-claim", "scope": "all 51 source files (4,713 mutants)", "status": "pending"},
)


class ReconciliationError(ValueError):
    """Raised on malformed TOML, malformed JSONL, duplicate keys, or inconsistent totals."""


def b3_bytes(data: bytes) -> str:
    return "b3:" + _b3_pure_hex(data)


def _no_dup_pairs(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    out: dict[str, Any] = {}
    for k, v in pairs:
        if k in out:
            raise ReconciliationError(f"duplicate JSON key {k!r}")
        out[k] = v
    return out


def load_bytes_from_rev(rev: str, rel_path: str, repo: Path = REPO) -> tuple[bytes, str]:
    full_rev = subprocess.check_output(
        ["git", "-C", str(repo), "rev-parse", "--verify", rev],
        text=True,
        timeout=30,
    ).strip()
    raw = subprocess.check_output(
        ["git", "-C", str(repo), "show", f"{full_rev}:{rel_path}"],
        timeout=60,
    )
    return raw, full_rev


def parse_gate_registry(toml_bytes: bytes, label: str = "registry") -> dict[str, Any]:
    """Parse `fchem-gate-tolerances.toml` strictly via tomllib.

    Separates top-level gates from explicit named arms and preserves exact / numerical / statistical
    denominators without ever inferring arm coverage from a parent or counting comments.
    """
    try:
        data = tomllib.loads(toml_bytes.decode("utf-8"))
    except (UnicodeDecodeError, tomllib.TOMLDecodeError) as exc:
        raise ReconciliationError(f"{label}: malformed TOML: {exc}") from exc

    gates_tbl = data.get("gate")
    if not isinstance(gates_tbl, dict) or not gates_tbl:
        raise ReconciliationError(f"{label}: missing or empty [gate] table")

    top_level: dict[str, dict[str, Any]] = {}
    arms: dict[str, dict[str, Any]] = {}
    arm_only_parents: list[str] = []

    def extract_entry(entry_id: str, tbl: dict[str, Any], is_arm: bool) -> dict[str, Any]:
        sem = tbl.get("semantics")
        if sem not in VALID_SEMANTICS:
            raise ReconciliationError(f"{label}: {entry_id} has invalid or missing semantics {sem!r}")
        hist = tbl.get("history") or []
        phases = [h.get("phase") for h in hist if isinstance(h, dict) and isinstance(h.get("phase"), str)]
        entry: dict[str, Any] = {
            "id": entry_id,
            "is_arm": is_arm,
            "semantics": sem,
            "quantity": tbl.get("quantity"),
            "bound": tbl.get("bound"),
            "phases": phases,
            "initial_phase": phases[0] if phases else None,
        }
        if sem == "numerical":
            for fld in ("error_enclosure", "honest_residual", "planted_residual", "margin_class", "detection_floor", "floor_evidence"):
                entry[fld] = tbl.get(fld)
            if entry["bound"] is None or not isinstance(entry["bound"], (int, float)):
                raise ReconciliationError(f"{label}: numerical entry {entry_id} missing numeric bound")
        elif sem == "statistical":
            entry["accept_max_honest_failures"] = tbl.get("accept_max_honest_failures")
            entry["oc_record"] = tbl.get("oc_record")
        return entry

    for gid in sorted(gates_tbl):
        body = gates_tbl[gid]
        if not isinstance(body, dict):
            raise ReconciliationError(f"{label}: gate {gid!r} must be a table")
        has_top = "semantics" in body
        arm_tbl = body.get("arm")
        if has_top:
            top_level[gid] = extract_entry(gid, body, is_arm=False)
        elif isinstance(arm_tbl, dict) and arm_tbl:
            arm_only_parents.append(gid)
        else:
            raise ReconciliationError(f"{label}: gate {gid!r} declares neither top-level semantics nor arms")

        if arm_tbl is not None:
            if not isinstance(arm_tbl, dict):
                raise ReconciliationError(f"{label}: gate {gid!r} arm table must be a dict")
            for arm_name in sorted(arm_tbl):
                arm_body = arm_tbl[arm_name]
                if not isinstance(arm_body, dict):
                    raise ReconciliationError(f"{label}: arm {gid}::{arm_name} must be a table")
                full_arm = f"{gid}::{arm_name}"
                arms[full_arm] = extract_entry(full_arm, arm_body, is_arm=True)

    def sem_counts(entries: dict[str, dict[str, Any]]) -> dict[str, int]:
        out = {"exact": 0, "numerical": 0, "statistical": 0, "total": len(entries)}
        for e in entries.values():
            out[e["semantics"]] += 1
        return out

    return {
        "schema": data.get("schema"),
        "registry_b3": b3_bytes(toml_bytes),
        "top_level": top_level,
        "arms": arms,
        "arm_only_parents": sorted(arm_only_parents),
        "counts": {
            "top_level": sem_counts(top_level),
            "arms": sem_counts(arms),
        },
    }


def parse_fw60_log(jsonl_bytes: bytes, label: str = "log") -> tuple[list[dict[str, Any]], str]:
    try:
        text = jsonl_bytes.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ReconciliationError(f"{label}: invalid UTF-8: {exc}") from exc
    rows: list[dict[str, Any]] = []
    for lineno, line in enumerate(text.splitlines(), 1):
        if not line.strip():
            continue
        try:
            obj = json.loads(line, object_pairs_hook=_no_dup_pairs)
        except (json.JSONDecodeError, ReconciliationError) as exc:
            raise ReconciliationError(f"{label}:{lineno}: malformed JSONL row: {exc}") from exc
        if not isinstance(obj, dict):
            raise ReconciliationError(f"{label}:{lineno}: expected JSON object")
        rows.append(obj)
    return rows, b3_bytes(jsonl_bytes)


def extract_null_variant_target(stage: str) -> tuple[str, bool] | None:
    """Return `(canonical_id, used_alias)` for `FW-60.02/<ID>/null-variants` stages, else None."""
    m = re.fullmatch(r"FW-60\.02/([^/]+)/null-variants", stage)
    if not m:
        return None
    raw_id = m.group(1)
    if raw_id in STAGE_ALIASES:
        return STAGE_ALIASES[raw_id], True
    return raw_id, False


def _extract_run_fields(row: dict[str, Any]) -> dict[str, Any]:
    """Normalize both historical top-level and current `detail`-wrapped FW-60.02 log rows."""
    det = row.get("detail") if isinstance(row.get("detail"), dict) else {}
    def pick(*keys: str) -> Any:
        for k in keys:
            if k in det and det[k] is not None:
                return det[k]
            if k in row and row[k] is not None:
                return row[k]
        return None

    return {
        "ts": row.get("ts"),
        "run": row.get("run"),
        "git_rev": row.get("git_rev"),
        "crate": row.get("crate"),
        "outcome": row.get("outcome"),
        "elapsed_ms": row.get("elapsed_ms"),
        "fw_bead": pick("fw_bead"),
        "command": pick("command"),
        "transform": pick("transform", "preset", "transform_family", "generator"),
        "seed": pick("seed"),
        "variants": pick("variants", "variant_count", "n_variants"),
        "false_alarms": pick("false_alarms", "honest_false_alarms"),
        "planted_false_alarms": pick("planted_false_alarms"),
        "honest_residual_max": pick("honest_residual_max", "max_honest_residual"),
        "margin_to_bound": pick("margin_to_bound"),
        "order_drift_max": pick("order_drift_max"),
        "control": pick("control", "scope"),
        "reason": pick("reason"),
    }


def parse_mutation_equiv_proofs(md_text: str | None) -> dict[str, int]:
    r"""Count written equivalent-mutant rows documented per crate in `docs/rigor/MUTATION_AUDIT.md`.

    Handles both multi-crate headings (`## Crate N: fchem-...`) and the historical single-crate
    `b021e73` layout (`## Scope of this run` naming one crate before `### Equivalent (N)`).
    Uses unescaped-pipe splitting so markdown `\|\|` operator literals never truncate line refs.
    """
    if not md_text:
        return {}
    proofs: dict[str, int] = {}
    current_crate: str | None = None
    in_scope_run = False
    in_equiv = False
    for line in md_text.splitlines():
        if line.startswith("## Scope of this run"):
            in_scope_run = True
            in_equiv = False
            continue
        if line.startswith("## Crate "):
            m = re.search(r"`(fchem-[a-z0-9-]+)`", line)
            current_crate = m.group(1) if m else None
            in_scope_run = False
            in_equiv = False
            continue
        if in_scope_run and current_crate is None:
            m = re.search(r"`(fchem-[a-z0-9-]+)`", line)
            if m:
                current_crate = m.group(1)
        if line.startswith("### Equivalent"):
            m = re.search(r"`(fchem-[a-z0-9-]+)`", line)
            if m:
                current_crate = m.group(1)
            in_equiv = True
            in_scope_run = False
            continue
        if line.startswith("## ") or line.startswith("### "):
            in_equiv = False
            in_scope_run = False
            continue
        if in_equiv and current_crate and line.startswith("| `"):
            cells = re.split(r"(?<!\\)\|", line)
            if len(cells) >= 3:
                cell0 = cells[1].strip()
                line_refs = re.findall(r":\d+", cell0)
                proofs[current_crate] = proofs.get(current_crate, 0) + max(1, len(line_refs))
    return proofs


def _fmt_frac(f: Fraction | None) -> dict[str, Any] | None:
    if f is None:
        return None
    return {
        "numerator": f.numerator,
        "denominator": f.denominator,
        "exact": f"{f.numerator}/{f.denominator}",
        "pct": round(float(f) * 100.0, 4),
        "exceeds_kill_vv_04": f > KILL_VV_04_THRESHOLD,
    }


def reconcile_mutations(
    rows: list[dict[str, Any]],
    mutation_audit_text: str | None = None,
    *,
    require_written_equiv_proof: bool = True,
) -> dict[str, Any]:
    """Cross-foot FW-60.03 mutation records with exact integers and timeout sensitivity."""
    written_equiv = parse_mutation_equiv_proofs(mutation_audit_text)
    records_out: list[dict[str, Any]] = []
    seen_stage_crate: set[tuple[str, str]] = set()
    by_crate: dict[str, dict[str, Any]] = {}
    problems: list[str] = []

    for row in rows:
        stage = str(row.get("stage") or "")
        if not stage.startswith("FW-60.03/mutation-audit"):
            continue
        crate = str(row.get("crate") or "")
        if not crate:
            raise ReconciliationError(f"mutation record at stage {stage!r} is missing crate scope")
        key = (stage, crate)
        if key in seen_stage_crate:
            raise ReconciliationError(f"overlapping/duplicate mutation scope record for ({stage!r}, {crate!r})")
        seen_stage_crate.add(key)

        det = row.get("detail")
        if not isinstance(det, dict):
            raise ReconciliationError(f"mutation record {stage!r} missing detail object")
        before = det.get("before")
        after = det.get("after")
        if not isinstance(before, dict) or not isinstance(after, dict):
            raise ReconciliationError(f"mutation record {stage!r} missing before/after blocks")

        def cross_foot(blk: dict[str, Any], phase_lbl: str) -> tuple[int, int, int, int, int, int]:
            for fld in ("mutants", "unviable", "caught", "timeouts", "missed"):
                val = blk.get(fld)
                if not isinstance(val, int) or isinstance(val, bool) or val < 0:
                    raise ReconciliationError(f"{stage} ({phase_lbl}): invalid non-negative int for {fld}={val!r}")
            mutants = blk["mutants"]
            unviable = blk["unviable"]
            caught = blk["caught"]
            timeouts = blk["timeouts"]
            missed = blk["missed"]
            viable = mutants - unviable
            if viable < 0:
                raise ReconciliationError(f"{stage} ({phase_lbl}): unviable ({unviable}) > mutants ({mutants})")
            if caught + timeouts + missed != viable:
                raise ReconciliationError(
                    f"{stage} ({phase_lbl}): caught({caught}) + timeouts({timeouts}) + missed({missed}) != viable({viable})"
                )
            return mutants, unviable, viable, caught, timeouts, missed

        b_mut, b_unv, b_via, b_cgt, b_to, b_mis = cross_foot(before, "before")
        a_mut, a_unv, a_via, a_cgt, a_to, a_mis = cross_foot(after, "after")
        if b_mut != a_mut or b_unv != a_unv:
            raise ReconciliationError(
                f"{stage}: before/after mutant population changed ({b_mut}/{b_unv} vs {a_mut}/{a_unv})"
            )

        argued_equiv = det.get("argued_equivalent", 0)
        if not isinstance(argued_equiv, int) or isinstance(argued_equiv, bool) or argued_equiv < 0:
            raise ReconciliationError(f"{stage}: invalid argued_equivalent={argued_equiv!r}")
        if argued_equiv > a_mis:
            raise ReconciliationError(f"{stage}: argued_equivalent ({argued_equiv}) > after.missed ({a_mis})")

        unargued_list = det.get("unargued_survivors")
        unargued_declared = len(unargued_list) if isinstance(unargued_list, list) else (a_mis - argued_equiv)

        # No written independent justification -> cannot count as equivalent!
        has_written_doc = mutation_audit_text is not None
        if argued_equiv == 0:
            proved_equiv = 0
            unproved_equiv = 0
        elif require_written_equiv_proof and has_written_doc:
            avail = written_equiv.get(crate, 0)
            proved_equiv = min(argued_equiv, avail)
            unproved_equiv = argued_equiv - proved_equiv
            if unproved_equiv > 0:
                problems.append(
                    f"{stage} ({crate}): {unproved_equiv} claimed equivalent mutant(s) lack written justification in MUTATION_AUDIT.md"
                )
        elif require_written_equiv_proof and not has_written_doc:
            proved_equiv = 0
            unproved_equiv = argued_equiv
            problems.append(f"{stage} ({crate}): no MUTATION_AUDIT.md provided to verify {argued_equiv} equivalent mutant(s)")
        else:
            proved_equiv = argued_equiv
            unproved_equiv = 0

        non_equiv_before = max(0, b_mis - proved_equiv)
        non_equiv_after = a_mis - proved_equiv
        non_equiv_denom = a_via - proved_equiv
        if a_via == 0:
            raise ReconciliationError(f"{stage}: empty viable denominator (viable=0)")
        if non_equiv_denom == 0 and non_equiv_after > 0:
            raise ReconciliationError(f"{stage}: invalid non-equivalent denominator")

        rec_summary = {
            "stage": stage,
            "crate": crate,
            "git_rev": row.get("git_rev"),
            "ts": row.get("ts"),
            "elapsed_ms": row.get("elapsed_ms"),
            "mutants": a_mut,
            "unviable": a_unv,
            "viable": a_via,
            "before": {"caught": b_cgt, "timeouts": b_to, "missed": b_mis, "non_equiv_missed": non_equiv_before},
            "after": {"caught": a_cgt, "timeouts": a_to, "missed": a_mis, "non_equiv_missed": non_equiv_after},
            "argued_equivalent": argued_equiv,
            "proved_equivalent": proved_equiv,
            "unproved_equivalent": unproved_equiv,
            "unargued_declared": unargued_declared,
            "before_rate_per_viable": _fmt_frac(Fraction(non_equiv_before, b_via)),
            "after_rate_per_viable": _fmt_frac(Fraction(non_equiv_after, a_via)),
            "after_rate_per_non_equiv_viable": _fmt_frac(Fraction(non_equiv_after, non_equiv_denom)) if non_equiv_denom > 0 else None,
            "timeout_sensitivity_all_unresolved": {
                "before_per_viable": _fmt_frac(Fraction(non_equiv_before + b_to, b_via)),
                "after_per_viable": _fmt_frac(Fraction(non_equiv_after + a_to, a_via)),
                "after_per_non_equiv_viable": _fmt_frac(Fraction(non_equiv_after + a_to, non_equiv_denom)) if non_equiv_denom > 0 else None,
            },
        }
        records_out.append(rec_summary)

        agg = by_crate.setdefault(
            crate,
            {
                "records": 0,
                "mutants": 0,
                "unviable": 0,
                "viable": 0,
                "before_caught": 0,
                "before_timeouts": 0,
                "before_missed": 0,
                "after_caught": 0,
                "after_timeouts": 0,
                "after_missed": 0,
                "proved_equivalent": 0,
                "unproved_equivalent": 0,
                "non_equiv_before": 0,
                "non_equiv_after": 0,
                "elapsed_ms_total": 0,
            },
        )
        agg["records"] += 1
        agg["mutants"] += a_mut
        agg["unviable"] += a_unv
        agg["viable"] += a_via
        agg["before_caught"] += b_cgt
        agg["before_timeouts"] += b_to
        agg["before_missed"] += b_mis
        agg["after_caught"] += a_cgt
        agg["after_timeouts"] += a_to
        agg["after_missed"] += a_mis
        agg["proved_equivalent"] += proved_equiv
        agg["unproved_equivalent"] += unproved_equiv
        agg["non_equiv_before"] += non_equiv_before
        agg["non_equiv_after"] += non_equiv_after
        if isinstance(row.get("elapsed_ms"), int):
            agg["elapsed_ms_total"] += row["elapsed_ms"]

    crate_rollups: dict[str, Any] = {}
    for crate, agg in sorted(by_crate.items()):
        v = agg["viable"]
        ne_d = v - agg["proved_equivalent"]
        crate_rollups[crate] = {
            **agg,
            "before_rate_per_viable": _fmt_frac(Fraction(agg["non_equiv_before"], v)) if v > 0 else None,
            "after_rate_per_viable": _fmt_frac(Fraction(agg["non_equiv_after"], v)) if v > 0 else None,
            "after_rate_per_non_equiv_viable": _fmt_frac(Fraction(agg["non_equiv_after"], ne_d)) if ne_d > 0 else None,
            "timeout_sensitivity_all_unresolved": {
                "before_per_viable": _fmt_frac(Fraction(agg["non_equiv_before"] + agg["before_timeouts"], v)) if v > 0 else None,
                "after_per_viable": _fmt_frac(Fraction(agg["non_equiv_after"] + agg["after_timeouts"], v)) if v > 0 else None,
                "after_per_non_equiv_viable": _fmt_frac(Fraction(agg["non_equiv_after"] + agg["after_timeouts"], ne_d)) if ne_d > 0 else None,
            },
        }

    return {
        "timeout_policy": "primary_counts_timeouts_as_detected; all_timeouts_unresolved_sensitivity_reported_separately",
        "kill_vv_04_rule": "strictly > 1/5 (20%) non-equivalent survivors triggers family redesign",
        "record_count": len(records_out),
        "audited_crates": sorted(crate_rollups.keys()),
        "records": records_out,
        "by_crate": crate_rollups,
        "pending_scopes": list(KNOWN_PENDING_MUTATION_SCOPES),
        "problems": problems,
    }


def reconcile(
    toml_bytes: bytes,
    log_bytes: bytes,
    mutation_audit_bytes: bytes | None = None,
    *,
    source_rev: str | None = None,
    active_phase: str = "M0",
    require_arms: bool = True,
    require_written_equiv_proof: bool = True,
) -> dict[str, Any]:
    """Reconcile registry, FW-60 null-test runs, numerical floors, and mutation records."""
    reg = parse_gate_registry(toml_bytes)
    rows, log_b3 = parse_fw60_log(log_bytes)
    mut_md_text = mutation_audit_bytes.decode("utf-8") if mutation_audit_bytes is not None else None
    mut_md_b3 = b3_bytes(mutation_audit_bytes) if mutation_audit_bytes is not None else None

    # Group all FW-60.02/*/null-variants runs by canonical gate/arm ID, preserving attempt history.
    runs_by_target: dict[str, list[dict[str, Any]]] = {}
    aliases_used: dict[str, str] = {}
    unavailable_other: list[dict[str, Any]] = []
    total_null_rows = 0
    total_null_pass_rows = 0
    total_null_fail_rows = 0
    total_elapsed_ms = 0

    for row in rows:
        if isinstance(row.get("elapsed_ms"), int):
            total_elapsed_ms += row["elapsed_ms"]
        stage = str(row.get("stage") or "")
        if row.get("outcome") == "Unavailable":
            unavailable_other.append(
                {"stage": stage, "ts": row.get("ts"), "git_rev": row.get("git_rev"), "reason": _extract_run_fields(row)["reason"]}
            )
        parsed_target = extract_null_variant_target(stage)
        if parsed_target is None:
            continue
        target_id, used_alias = parsed_target
        total_null_rows += 1
        if used_alias:
            aliases_used[stage.split("/")[1]] = target_id
        info = _extract_run_fields(row)
        if info["outcome"] == "PASS":
            total_null_pass_rows += 1
        elif info["outcome"] == "FAIL":
            total_null_fail_rows += 1
        runs_by_target.setdefault(target_id, []).append(info)

    all_registry_ids = set(reg["top_level"].keys()) | set(reg["arms"].keys())
    obsolete_or_unknown_ids = sorted(set(runs_by_target.keys()) - all_registry_ids)

    def evaluate_target(entry_id: str, entry: dict[str, Any]) -> dict[str, Any]:
        attempts = runs_by_target.get(entry_id, [])
        passes = [a for a in attempts if a["outcome"] == "PASS"]
        fails = [a for a in attempts if a["outcome"] == "FAIL"]
        unavails = [a for a in attempts if a["outcome"] == "Unavailable"]
        latest = attempts[-1] if attempts else None

        sem = entry["semantics"]
        init_phase = entry.get("initial_phase")
        out_of_phase = init_phase in ("M2", "M3") and active_phase in ("M0", "M1")

        if sem == "statistical":
            status = "statistical_oc_separate"
        elif passes:
            status = "repaired_pass" if fails else "covered_pass"
        elif fails:
            status = "failed_unrepaired"
        elif unavails:
            status = "unavailable_env"
        elif out_of_phase:
            status = "out_of_phase_missing_run"
        else:
            status = "missing_run"

        numerical_check: dict[str, Any] | None = None
        if sem == "numerical":
            bound = entry["bound"]
            floor = entry.get("detection_floor")
            reg_honest = entry.get("honest_residual")
            obs_res = latest.get("honest_residual_max") if latest else None
            obs_margin = latest.get("margin_to_bound") if latest else None
            margin_ok: bool | None = None
            if isinstance(obs_res, (int, float)) and isinstance(bound, (int, float)):
                margin_ok = obs_res <= bound
            numerical_check = {
                "bound": bound,
                "detection_floor": floor,
                "registry_honest_residual": reg_honest,
                "registry_planted_residual": entry.get("planted_residual"),
                "observed_honest_residual_max": obs_res,
                "observed_margin_to_bound": obs_margin,
                "within_bound": margin_ok,
                "floor_above_bound": (isinstance(floor, (int, float)) and floor > bound),
            }

        return {
            "id": entry_id,
            "is_arm": entry["is_arm"],
            "semantics": sem,
            "initial_phase": init_phase,
            "status": status,
            "attempt_count": len(attempts),
            "pass_count": len(passes),
            "fail_count": len(fails),
            "unavailable_count": len(unavails),
            "latest_rev": latest.get("git_rev") if latest else None,
            "latest_variants": latest.get("variants") if latest else None,
            "latest_false_alarms": latest.get("false_alarms") if latest else None,
            "numerical_check": numerical_check,
        }

    top_results = {gid: evaluate_target(gid, e) for gid, e in sorted(reg["top_level"].items())}
    arm_results = {aid: evaluate_target(aid, e) for aid, e in sorted(reg["arms"].items())}

    exact_top = [r for r in top_results.values() if r["semantics"] == "exact"]
    exact_top_covered = [r["id"] for r in exact_top if r["status"] in ("covered_pass", "repaired_pass")]
    exact_top_missing = [r["id"] for r in exact_top if r["status"] not in ("covered_pass", "repaired_pass")]

    exact_arms = [r for r in arm_results.values() if r["semantics"] == "exact"]
    exact_arms_covered = [r["id"] for r in exact_arms if r["status"] in ("covered_pass", "repaired_pass")]
    exact_arms_missing = [r["id"] for r in exact_arms if r["status"] not in ("covered_pass", "repaired_pass")]

    num_top = [r for r in top_results.values() if r["semantics"] == "numerical"]
    num_arms = [r for r in arm_results.values() if r["semantics"] == "numerical"]
    stat_top = [r for r in top_results.values() if r["semantics"] == "statistical"]

    mutations = reconcile_mutations(
        rows,
        mutation_audit_text=mut_md_text,
        require_written_equiv_proof=require_written_equiv_proof,
    )

    unresolved_reasons: list[str] = []
    for gid in exact_top_missing:
        unresolved_reasons.append(f"top-level exact gate {gid}: {top_results[gid]['status']}")
    if require_arms:
        for aid in exact_arms_missing:
            unresolved_reasons.append(f"named exact arm {aid}: {arm_results[aid]['status']}")
    for r in num_top:
        if r["status"] not in ("covered_pass", "repaired_pass"):
            unresolved_reasons.append(f"numerical gate {r['id']}: {r['status']}")
        elif r["numerical_check"] and r["numerical_check"]["within_bound"] is False:
            unresolved_reasons.append(f"numerical gate {r['id']}: observed honest_residual_max exceeds bound")
    if require_arms:
        for r in num_arms:
            if r["status"] not in ("covered_pass", "repaired_pass"):
                unresolved_reasons.append(f"numerical arm {r['id']}: {r['status']}")
    for ob in obsolete_or_unknown_ids:
        unresolved_reasons.append(f"log references gate/arm {ob} not present in registry")
    unresolved_reasons.extend(mutations["problems"])

    complete = len(unresolved_reasons) == 0

    return {
        "schema": SCHEMA,
        "diagnostic_only": True,
        "authority_note": "Read-only reconciliation; no authority to qualify a gate, alter a tolerance, open a phase, or replace independent BD-137 review.",
        "source_rev": source_rev,
        "active_phase": active_phase,
        "digests": {
            "registry_b3": reg["registry_b3"],
            "log_b3": log_b3,
            "mutation_audit_b3": mut_md_b3,
        },
        "inventory": reg["counts"],
        "arm_only_parents": reg["arm_only_parents"],
        "null_variant_reconciliation": {
            "total_null_rows": total_null_rows,
            "pass_rows": total_null_pass_rows,
            "fail_rows_preserved": total_null_fail_rows,
            "unavailable_rows_preserved": len(unavailable_other),
            "aliases_used": aliases_used,
            "exact_top_level": {
                "covered": len(exact_top_covered),
                "total": len(exact_top),
                "missing": exact_top_missing,
            },
            "exact_arms": {
                "covered": len(exact_arms_covered),
                "total": len(exact_arms),
                "missing": exact_arms_missing,
            },
            "numerical_top_level": {
                "covered": sum(1 for r in num_top if r["status"] in ("covered_pass", "repaired_pass")),
                "total": len(num_top),
                "missing": [r["id"] for r in num_top if r["status"] not in ("covered_pass", "repaired_pass")],
            },
            "numerical_arms": {
                "covered": sum(1 for r in num_arms if r["status"] in ("covered_pass", "repaired_pass")),
                "total": len(num_arms),
                "missing": [r["id"] for r in num_arms if r["status"] not in ("covered_pass", "repaired_pass")],
            },
            "statistical_top_level": {
                "total": len(stat_top),
                "ids": [r["id"] for r in stat_top],
            },
            "obsolete_or_unknown_log_ids": obsolete_or_unknown_ids,
            "top_level_details": top_results,
            "arm_details": arm_results,
        },
        "mutations": mutations,
        "elapsed_ms_recorded_total": total_elapsed_ms,
        "complete": complete,
        "exit_code": 0 if complete else 1,
        "unresolved_reasons": unresolved_reasons,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rev", help="Git revision to read immutable registry, log, and mutation audit from")
    parser.add_argument("--registry", type=Path, help="Explicit path to fchem-gate-tolerances.toml")
    parser.add_argument("--log", type=Path, help="Explicit path to FW-60/log.jsonl")
    parser.add_argument("--mutation-audit", type=Path, help="Explicit path to docs/rigor/MUTATION_AUDIT.md")
    parser.add_argument("--phase", default="M0", help="Active phase label (default: M0)")
    parser.add_argument("--top-level-only", action="store_true", help="Do not fail exit status on uncovered named arms")
    parser.add_argument("--json", action="store_true", help="Emit full JSON report")
    args = parser.parse_args(argv)

    try:
        source_rev: str | None = None
        if args.rev:
            if args.registry or args.log:
                raise ReconciliationError("specify either --rev or --registry/--log, not both")
            toml_bytes, source_rev = load_bytes_from_rev(args.rev, "crates/fchem-vv/fchem-gate-tolerances.toml")
            log_bytes, _ = load_bytes_from_rev(args.rev, "docs/delivery/FW-60/log.jsonl")
            try:
                mut_bytes, _ = load_bytes_from_rev(args.rev, "docs/rigor/MUTATION_AUDIT.md")
            except subprocess.CalledProcessError:
                mut_bytes = None
        else:
            if not args.registry or not args.log:
                raise ReconciliationError("supply either --rev <REV> or both --registry <TOML> and --log <JSONL>")
            toml_bytes = args.registry.read_bytes()
            log_bytes = args.log.read_bytes()
            mut_bytes = args.mutation_audit.read_bytes() if args.mutation_audit else None

        report = reconcile(
            toml_bytes,
            log_bytes,
            mut_bytes,
            source_rev=source_rev,
            active_phase=args.phase,
            require_arms=not args.top_level_only,
        )
    except (OSError, subprocess.SubprocessError, ReconciliationError) as exc:
        print(f"reconcile_gates error: {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        nv = report["null_variant_reconciliation"]
        ex_t = nv["exact_top_level"]
        ex_a = nv["exact_arms"]
        nu_t = nv["numerical_top_level"]
        nu_a = nv["numerical_arms"]
        st_t = nv["statistical_top_level"]
        print(
            f"FW-60.07 reconciliation rev={report['source_rev'] or 'files'} "
            f"registry={report['digests']['registry_b3']} log={report['digests']['log_b3']}"
        )
        print(
            f"  exact top-level: {ex_t['covered']}/{ex_t['total']} (missing={ex_t['missing']}); "
            f"exact arms: {ex_a['covered']}/{ex_a['total']}"
        )
        print(
            f"  numerical top-level: {nu_t['covered']}/{nu_t['total']} (missing={nu_t['missing']}); "
            f"numerical arms: {nu_a['covered']}/{nu_a['total']} (missing={nu_a['missing']}); "
            f"statistical: {st_t['total']} ({st_t['ids']})"
        )
        print(
            f"  preserved history: {nv['pass_rows']} PASS rows, {nv['fail_rows_preserved']} FAIL rows, "
            f"{nv['unavailable_rows_preserved']} Unavailable rows; aliases={nv['aliases_used']}"
        )
        mut = report["mutations"]
        print(
            f"  mutations: {mut['record_count']} records across {len(mut['audited_crates'])} crates "
            f"({', '.join(mut['audited_crates'])}); pending={[p['crate'] for p in mut['pending_scopes']]}"
        )
        for c, info in mut["by_crate"].items():
            b = info["before_rate_per_viable"]
            a = info["after_rate_per_viable"]
            ts = info["timeout_sensitivity_all_unresolved"]["after_per_viable"]
            print(
                f"    {c}: viable={info['viable']} before={b['exact']}({b['pct']}%) "
                f"after={a['exact']}({a['pct']}%) equiv={info['proved_equivalent']} "
                f"all_timeouts_unresolved_after={ts['exact']}({ts['pct']}%)"
            )
        print(f"  status={'COMPLETE' if report['complete'] else 'INCOMPLETE'} (exit={report['exit_code']}, unresolved={len(report['unresolved_reasons'])})")
    return report["exit_code"]


if __name__ == "__main__":
    raise SystemExit(main())
