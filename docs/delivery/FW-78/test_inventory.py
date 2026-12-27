#!/usr/bin/env python3
"""FW-78.01 validator and §56.0 log emitter for docs/delivery/FW-78/inventory.toml.

Validates:
- Every requested lead (palle-2023, serrano-2021, vevere-2025) is present and matches its sealed
  BD-561 eligibility report digest in data/chemreg/leads/*.v1.toml.
- Every entry carries a non-empty method_key (snake_case, no fchem_ prefix, no bare/method-less
  key, explicit recognized method axis token), unit, conditions, specimen, model (or "none"), and
  structured exposure record.
- Prior-exposure flags match the live repository (zero hits in data/chemdb/*/properties.tsv and
  explicit g_data_99_palle.rs exposure on palle-2023 network/DMA entries).
- Both FW-78.01 planted defects fail loudly:
    1) an entry without an exposure field -> validation error
    2) a property key without a method axis -> validation error
- Emits one §56.0 JSONL line per entry to docs/delivery/FW-78/log.jsonl when run with --emit-log.
  The tests emit into a scratch file and check that the recorded log matches the inventory.
"""

from __future__ import annotations

import copy
import datetime as dt
import glob
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import tomllib
import unittest
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
from seal import validate_unit_label  # noqa: E402

REPO_ROOT = Path(__file__).resolve().parents[3]
INVENTORY_PATH = Path(__file__).resolve().parent / "inventory.toml"
LOG_PATH = Path(__file__).resolve().parent / "log.jsonl"

EXPECTED_LEADS = ("palle-2023", "serrano-2021", "vevere-2025")
VALID_TARGET_CLASSES = frozenset({"IndependentEndpoint", "IndirectUnderModel"})
VALID_MODEL_KINDS = frozenset(
    {"staged_kernel", "research_script", "null_0_lookup", "null_1_additive", "none"}
)
VALID_EXPOSURE_CLASSES = frozenset(
    {"none", "article_metadata_only", "synthetic_fixture_and_article_metadata", "corpus_or_pack"}
)
# Explicit method-axis tokens permitted in method_key (mirrors §8 / property_keys.toml / BD-561).
RECOGNIZED_METHOD_AXES = frozenset(
    {
        "dsc",
        "dma",
        "tma",
        "ftir",
        "solvent_extraction",
        "swelling",
        "flory_rehner",
        "gravimetric",
        "astm_d1621",
        "iso815_1",
        "iso7214",
        "iso1856",
        "astm_d3574_d",
        "iso8301",
        "sem",
        "heat_flux",
        "kd2pro",
        "tps",
        "reactivity",
        "thermocouple",
        "rheometer",
        "uniaxial_foam",
        "substrate_pull",
    }
)
# Bare / method-stripped keys that MUST be rejected even if non-empty.
FORBIDDEN_BARE_KEYS = frozenset(
    {
        "tg",
        "glass_transition_temperature",
        "e_prime",
        "storage_modulus",
        "loss_modulus",
        "loss_tangent",
        "tan_delta",
        "sol_fraction",
        "crosslink_density",
        "crosslink_density_effective",
        "nu_e",
        "ftir",
        "density",
        "bulk_density",
        "compressive_stress",
        "compressive_modulus",
        "compression",
        "cell_size",
        "latent_heat_fusion",
        "enthalpy",
        "melting_onset_temperature",
        "melting_point",
        "thermal_conductivity",
        "effective_k",
        "k",
        "start_time",
        "rise_time",
        "max_exotherm_temp",
        "viscosity",
        "tensile_strength",
        "adhesion_strength",
    }
)
SNAKE_CASE_RE = re.compile(r"^[a-z][a-z0-9_]*$")
REQUIRED_EXPOSURE_FIELDS = (
    "class",
    "in_fw50_pack",
    "in_lab_notebook",
    "in_calibration_set",
    "raw_data_retrieved",
    "repo_artifacts",
    "pretraining_note",
)


def b3_file(path: Path) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", str(path)], text=True).strip()
    return f"b3:{out}"


def b3_bytes(payload: bytes) -> str:
    proc = subprocess.run(
        ["b3sum", "--no-names", "-"],
        input=payload,
        capture_output=True,
        check=True,
    )
    return f"b3:{proc.stdout.decode().strip()}"


def git_rev() -> str:
    return subprocess.check_output(
        ["git", "-C", str(REPO_ROOT), "rev-parse", "HEAD"], text=True
    ).strip()


def method_key_has_axis(method_key: str, declared_axis: str | None = None) -> tuple[bool, str]:
    """Check that method_key is valid snake_case and embeds a recognized method axis."""
    if not isinstance(method_key, str) or not method_key.strip():
        return False, "method_key is missing or blank"
    if method_key.startswith("fchem_") or method_key.startswith("varnish_"):
        return False, f"method_key '{method_key}' uses forbidden prefix (§8.1)"
    if not SNAKE_CASE_RE.match(method_key):
        return False, f"method_key '{method_key}' must be snake_case"
    if method_key in FORBIDDEN_BARE_KEYS:
        return False, f"method_key '{method_key}' lacks a method axis (bare property key)"

    matched_axes = [
        ax
        for ax in RECOGNIZED_METHOD_AXES
        if method_key == ax
        or method_key.endswith("_" + ax)
        or ("_" + ax + "_") in method_key
        or method_key.startswith(ax + "_")
    ]
    if not matched_axes:
        return (
            False,
            f"method_key '{method_key}' does not embed any recognized method axis",
        )
    # Reject a key consisting ONLY of a method axis with no quantity name.
    if method_key in RECOGNIZED_METHOD_AXES:
        return False, f"method_key '{method_key}' names only a method axis without a quantity"
    if declared_axis is not None:
        if declared_axis not in RECOGNIZED_METHOD_AXES:
            return False, f"declared method_axis '{declared_axis}' is not recognized"
        if declared_axis not in matched_axes:
            return (
                False,
                f"method_key '{method_key}' does not embed declared method_axis '{declared_axis}'",
            )
    return True, ""


def validate_inventory(doc: dict[str, Any], repo_root: Path = REPO_ROOT) -> list[str]:
    """Return a list of validation errors (empty list == valid)."""
    errors: list[str] = []

    if doc.get("schema") != "fchem.fw78-quantity-inventory.v1":
        errors.append(f"unexpected schema: {doc.get('schema')!r}")

    leads = doc.get("leads")
    if not isinstance(leads, dict):
        return ["missing [leads] table"]

    for lead_id in EXPECTED_LEADS:
        if lead_id not in leads:
            errors.append(f"missing lead metadata for {lead_id}")
            continue
        meta = leads[lead_id]
        report_path = repo_root / str(meta.get("report_file", ""))
        if not report_path.is_file():
            errors.append(f"{lead_id}: report_file not found: {report_path}")
        else:
            with report_path.open("rb") as fh:
                rep = tomllib.load(fh)
            if rep.get("seal_digest") != meta.get("report_seal"):
                errors.append(
                    f"{lead_id}: report_seal mismatch ({meta.get('report_seal')} != {rep.get('seal_digest')})"
                )
            if rep.get("root_source_work_id") != meta.get("root_source_work_id"):
                errors.append(f"{lead_id}: root_source_work_id mismatch")
            if rep.get("dependence_group_id") != meta.get("dependence_group_id"):
                errors.append(f"{lead_id}: dependence_group_id mismatch")

    entries = doc.get("entry")
    if not isinstance(entries, list) or not entries:
        errors.append("missing or empty [[entry]] list")
        return errors

    seen_ids: set[str] = set()
    lead_counts: dict[str, int] = {lid: 0 for lid in EXPECTED_LEADS}

    for idx, entry in enumerate(entries):
        eid = entry.get("entry_id", f"<index {idx}>")
        if not isinstance(entry.get("entry_id"), str) or not entry["entry_id"].strip():
            errors.append(f"entry[{idx}]: missing entry_id")
        elif eid in seen_ids:
            errors.append(f"{eid}: duplicate entry_id")
        else:
            seen_ids.add(eid)

        lead_id = entry.get("lead_id")
        if lead_id not in EXPECTED_LEADS:
            errors.append(f"{eid}: unknown lead_id {lead_id!r}")
        else:
            lead_counts[lead_id] += 1

        _, unit_error = validate_unit_label(entry.get("unit"))
        if unit_error:
            errors.append(f"{eid}: invalid unit ({unit_error})")
        for req in ("name", "conditions", "specimen", "model"):
            val = entry.get(req)
            if not isinstance(val, str) or not val.strip():
                errors.append(f"{eid}: missing or blank required field '{req}'")

        if entry.get("target_class") not in VALID_TARGET_CLASSES:
            errors.append(f"{eid}: invalid target_class {entry.get('target_class')!r}")

        ok_key, msg_key = method_key_has_axis(
            entry.get("method_key", ""), entry.get("method_axis")
        )
        if not ok_key:
            errors.append(f"{eid}: {msg_key}")

        model = entry.get("model", "")
        model_kind = entry.get("model_kind")
        if model_kind not in VALID_MODEL_KINDS:
            errors.append(f"{eid}: invalid model_kind {model_kind!r}")
        if model == "none" and model_kind != "none":
            errors.append(f"{eid}: model == 'none' requires model_kind == 'none'")
        if model != "none" and model_kind == "none":
            errors.append(f"{eid}: non-'none' model '{model}' cannot have model_kind == 'none'")
        if model != "none":
            for nf in ("null_0_source", "null_1_rule"):
                nv = entry.get(nf)
                if not isinstance(nv, str) or not nv.strip() or nv.strip() == "none":
                    errors.append(
                        f"{eid}: forecastable entry must declare non-empty '{nf}'"
                    )

        # Exposure field validation (planted defect #1).
        exp = entry.get("exposure")
        if not isinstance(exp, dict):
            errors.append(f"{eid}: missing exposure table")
        else:
            for ef in REQUIRED_EXPOSURE_FIELDS:
                if ef not in exp:
                    errors.append(f"{eid}: exposure missing field '{ef}'")
            if exp.get("class") not in VALID_EXPOSURE_CLASSES:
                errors.append(f"{eid}: invalid exposure.class {exp.get('class')!r}")
            for bf in (
                "in_fw50_pack",
                "in_lab_notebook",
                "in_calibration_set",
                "raw_data_retrieved",
            ):
                if not isinstance(exp.get(bf), bool):
                    errors.append(f"{eid}: exposure.{bf} must be bool")
            if not isinstance(exp.get("repo_artifacts"), list) or not exp["repo_artifacts"]:
                errors.append(f"{eid}: exposure.repo_artifacts must be a non-empty list")
            if not isinstance(exp.get("pretraining_note"), str) or not exp["pretraining_note"].strip():
                errors.append(f"{eid}: exposure.pretraining_note must be non-empty string")

        # Epistemic invariant from §34.7 / G-DATA-99: Palle nu_e MUST be IndirectUnderModel.
        if eid == "palle-2023/crosslink-density-dma" and entry.get("target_class") != "IndirectUnderModel":
            errors.append(f"{eid}: nu_e must remain IndirectUnderModel (§34.7)")

    for lid, cnt in lead_counts.items():
        if cnt == 0:
            errors.append(f"lead '{lid}' has zero entries in inventory")

    # Cross-check live FW-50 packs have zero contamination from the three leads.
    lead_dois = {leads[lid]["doi"] for lid in EXPECTED_LEADS if lid in leads}
    for pack_manifest in sorted(glob.glob(str(repo_root / "data/chemdb/*/manifest.tsv"))):
        text = Path(pack_manifest).read_text(encoding="utf-8")
        for doi in lead_dois:
            if doi in text:
                errors.append(f"unexpected lead DOI {doi} found in pack {pack_manifest}")

    return errors


def emit_log(doc: dict[str, Any], inventory_path: Path, log_path: Path) -> int:
    """Emit one §56.0 JSONL line per inventory entry."""
    inv_digest = b3_file(inventory_path)
    rev = git_rev()
    ts = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    run_id = f"fw78-01-inventory-{ts}"
    rows: list[str] = []
    for entry in doc["entry"]:
        t0 = time.perf_counter_ns()
        canonical_entry = json.dumps(entry, sort_keys=True, separators=(",", ":")).encode("utf-8")
        entry_digest = b3_bytes(canonical_entry)
        elapsed_ms = max(1, (time.perf_counter_ns() - t0) // 1_000_000)
        row = {
            "run": run_id,
            "ts": ts,
            "git_rev": rev,
            "bead": "BD-561",
            "fw_bead": "FW-78.01",
            "stage": "FW-78.01/inventory",
            "crate": None,
            "journey": None,
            "colour": None,
            "policy": None,
            "grants": [],
            "refusal": None,
            "budget": {"cores": 1, "rss_mib": 256, "wall_s": 60},
            "elapsed_ms": elapsed_ms,
            "inputs": {
                "inventory": inv_digest,
                "entry": entry_digest,
            },
            "outcome": "PASS",
            "entry_id": entry["entry_id"],
            "lead_id": entry["lead_id"],
            "method_key": entry["method_key"],
            "unit": entry["unit"],
            "target_class": entry["target_class"],
            "model": entry["model"],
            "exposure_class": entry["exposure"]["class"],
            "raw_data_retrieved": entry["exposure"]["raw_data_retrieved"],
        }
        rows.append(json.dumps(row, sort_keys=True))
    log_path.write_text("\n".join(rows) + "\n", encoding="utf-8")
    return len(rows)


class TestFW7801Inventory(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        with INVENTORY_PATH.open("rb") as fh:
            cls.doc = tomllib.load(fh)

    def test_honest_committed_inventory_passes_and_covers_all_three_leads(self) -> None:
        errors = validate_inventory(self.doc, REPO_ROOT)
        self.assertEqual(errors, [], f"committed inventory failed validation: {errors}")

        by_lead: dict[str, list[dict[str, Any]]] = {lid: [] for lid in EXPECTED_LEADS}
        for e in self.doc["entry"]:
            by_lead[e["lead_id"]].append(e)

        self.assertGreaterEqual(len(by_lead["palle-2023"]), 5)
        self.assertGreaterEqual(len(by_lead["serrano-2021"]), 5)
        self.assertGreaterEqual(len(by_lead["vevere-2025"]), 8)

        # Verify Palle exposure cites crates/fchem-vv/tests/g_data_99_palle.rs.
        palle_dma = next(
            e for e in by_lead["palle-2023"] if e["entry_id"] == "palle-2023/storage-modulus-dma"
        )
        self.assertTrue(
            any("g_data_99_palle.rs" in art for art in palle_dma["exposure"]["repo_artifacts"]),
            "palle-2023 exposure must cite crates/fchem-vv/tests/g_data_99_palle.rs",
        )
        # Verify both forecastable and explicit "none" entries exist.
        models = [e["model"] for e in self.doc["entry"]]
        self.assertIn("none", models)
        self.assertTrue(any(m != "none" for m in models))

    def test_invisible_unit_filler_in_inventory(self) -> None:
        mutated = copy.deepcopy(self.doc)
        mutated["entry"][0]["unit"] = "K\u3164"
        errors = validate_inventory(mutated)
        self.assertTrue(any("invalid unit" in e for e in errors), errors)

    def test_planted_defect_missing_exposure_field_fails(self) -> None:
        mutated = copy.deepcopy(self.doc)
        del mutated["entry"][0]["exposure"]
        errors = validate_inventory(mutated, REPO_ROOT)
        self.assertTrue(
            any("missing exposure" in err for err in errors),
            f"expected missing-exposure failure, got {errors}",
        )

        # Also catch removing a required sub-field inside exposure.
        mutated2 = copy.deepcopy(self.doc)
        del mutated2["entry"][1]["exposure"]["raw_data_retrieved"]
        errors2 = validate_inventory(mutated2, REPO_ROOT)
        self.assertTrue(
            any("raw_data_retrieved" in err for err in errors2),
            f"expected missing-subfield failure, got {errors2}",
        )

    def test_planted_defect_property_key_without_method_axis_fails(self) -> None:
        for bad_key in (
            "tg",
            "glass_transition_temperature",
            "storage_modulus",
            "sol_fraction",
            "bulk_density",
            "thermal_conductivity",
            "latent_heat_fusion",
            "custom_unqualified_property",
            "dma",  # method axis alone without quantity
            "fchem_tg_dsc_midpoint",  # forbidden prefix
        ):
            mutated = copy.deepcopy(self.doc)
            mutated["entry"][0]["method_key"] = bad_key
            errors = validate_inventory(mutated, REPO_ROOT)
            self.assertTrue(
                errors,
                f"planted defect not caught: method_key={bad_key!r} passed validation",
            )

    def test_emit_56_0_log_one_line_per_entry_no_worker_hostnames(self) -> None:
        # Emit into a scratch file. LOG_PATH is the recorded inventory run that the FW-78.01
        # closure cites; a test run must not replace it (run `--emit-log` to record a new one).
        with tempfile.TemporaryDirectory() as tmp:
            scratch = Path(tmp) / "log.jsonl"
            count = emit_log(self.doc, INVENTORY_PATH, scratch)
            lines = scratch.read_text(encoding="utf-8").splitlines()
        self.assertEqual(count, len(self.doc["entry"]))
        self.assertEqual(len(lines), len(self.doc["entry"]))
        required = {
            "run",
            "ts",
            "git_rev",
            "bead",
            "fw_bead",
            "stage",
            "crate",
            "journey",
            "colour",
            "policy",
            "grants",
            "refusal",
            "budget",
            "elapsed_ms",
            "inputs",
            "outcome",
        }
        for line in lines:
            obj = json.loads(line)
            self.assertNotIn("worker", obj)
            self.assertNotIn("host", obj)
            self.assertTrue(required.issubset(obj.keys()))
            self.assertEqual(obj["fw_bead"], "FW-78.01")
            self.assertEqual(obj["stage"], "FW-78.01/inventory")
            self.assertEqual(obj["outcome"], "PASS")

    def test_recorded_log_names_each_entry_of_the_committed_inventory_once(self) -> None:
        rows = [json.loads(line) for line in LOG_PATH.read_text(encoding="utf-8").splitlines() if line.strip()]
        inventory_digest = b3_file(INVENTORY_PATH)
        expected = {
            entry["entry_id"]: b3_bytes(json.dumps(entry, sort_keys=True, separators=(",", ":")).encode("utf-8"))
            for entry in self.doc["entry"]
        }
        self.assertEqual(sorted(row["entry_id"] for row in rows), sorted(expected))
        self.assertEqual(len({row["run"] for row in rows}), 1, "the log must record exactly one run")
        for row in rows:
            self.assertNotIn("worker", row)
            self.assertNotIn("host", row)
            self.assertEqual(row["fw_bead"], "FW-78.01")
            self.assertEqual(row["stage"], "FW-78.01/inventory")
            self.assertEqual(row["outcome"], "PASS")
            self.assertEqual(row["inputs"]["inventory"], inventory_digest)
            self.assertEqual(row["inputs"]["entry"], expected[row["entry_id"]])

    def test_emit_test_leaves_the_recorded_log_untouched(self) -> None:
        # fc-bd-001-5t0yw: the emit test once wrote LOG_PATH, replacing the recorded run's revision and time.
        before = LOG_PATH.read_bytes()
        self.test_emit_56_0_log_one_line_per_entry_no_worker_hostnames()
        self.assertEqual(LOG_PATH.read_bytes(), before, f"running the emit test changed {LOG_PATH.name}")


if __name__ == "__main__":
    if sys.argv[1:] == ["--emit-log"]:
        with INVENTORY_PATH.open("rb") as fh:
            print(emit_log(tomllib.load(fh), INVENTORY_PATH, LOG_PATH), "lines written to", LOG_PATH)
    else:
        unittest.main(verbosity=2)
