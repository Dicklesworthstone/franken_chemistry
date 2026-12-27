#!/usr/bin/env python3
"""FW-78.02 validator, propriety checker, and §56.0 log emitter for docs/delivery/FW-78/forecasts/*.json.

Validates:
- Every forecast body against the §10.1 JSON Schema (forecast_schema.json) without external packages.
- Strict canonical JSON bytes: sorted keys, UTF-8, no insignificant whitespace, zero raw JSON floats
  (all decimals encoded as strings).
- §10.2 proper-score representation compatibility: refuses e.g. CRPS on a QuantileGrid with
  FCHEM-GYM-SCORE-REPRESENTATION, and enforces PD-432 ScoringTarget observation-law rules.
- Every forecastable entry in FW-78.01 inventory.toml has its primary model body (where model_kind
  != null_0_lookup) plus both NULL-0 and NULL-1 companions.
- Every exposure artifact and flag listed in FW-78.01 inventory.toml appears intact in `threat`.
- Property / metamorphic checks: re-canonicalising is a no-op; recursive key reordering preserves
  canonical bytes and BLAKE3 digest.
- Planted defect tests (all 3 from FW-78.02):
    1) CRPS on a quantile-grid body -> refused (FCHEM-GYM-SCORE-REPRESENTATION)
    2) a body without its NULL-0 companion -> fails
    3) an exposure listed in FW-78.01 missing from `threat` -> fails
- Emits one §56.0 JSONL line per forecast body to docs/delivery/FW-78/forecasts_log.jsonl.
"""

from __future__ import annotations

import copy
import datetime as dt
import decimal
import json
import random
import re
import subprocess
import sys
import tempfile
import time
import tomllib
import unittest
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[3]
FW78_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(FW78_DIR))
from seal import commitment_error, prediction_error, valid_lead_id, validate_unit_label  # noqa: E402

INVENTORY_PATH = FW78_DIR / "inventory.toml"
SCHEMA_PATH = FW78_DIR / "forecast_schema.json"
FORECASTS_DIR = FW78_DIR / "forecasts"
LOG_PATH = FW78_DIR / "forecasts_log.jsonl"

CODE_SCORE_REPRESENTATION = "FCHEM-GYM-SCORE-REPRESENTATION"
CODE_SCORING_TARGET = "FCHEM-GYM-SCORING-TARGET"

# §10.2 exact representation -> permitted proper scoring rules.
PROPER_RULES_BY_KIND: dict[str, frozenset[str]] = {
    "QuantileGrid": frozenset({"WeightedIntervalScore", "WeightedPinballLoss"}),
    "Distribution": frozenset({"CRPS", "LogScore"}),
    "Interval": frozenset({"IntervalWinklerScore"}),
    "Probability": frozenset({"BrierScore", "LogScore"}),
    "PairProbabilities": frozenset({"BrierScore", "LogScore"}),
    "Ordinal": frozenset({"NoneOrdinalDiagnosticOnly"}),
}

REQUIRED_TOP_LEVEL = frozenset(
    {
        "schema",
        "entry_id",
        "arm",
        "family",
        "guarantee",
        "prediction",
        "scoring_target",
        "scoring_rule",
        "horizon",
        "resolution",
        "missingness",
        "threat",
        "author",
        "commitment",
        "provenance",
    }
)
DECIMAL_STR_RE = re.compile(r"^-?[0-9]+(\.[0-9]+)?([eE][+-]?[0-9]+)?$")
B3_RE = re.compile(r"^b3:[0-9a-f]{64}$")


def b3_bytes(payload: bytes) -> str:
    proc = subprocess.run(
        ["b3sum", "--no-names", "-"],
        input=payload,
        capture_output=True,
        check=True,
    )
    return f"b3:{proc.stdout.decode().strip()}"


def b3_file(path: Path) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", str(path)], text=True).strip()
    return f"b3:{out}"


def git_rev() -> str:
    return subprocess.check_output(
        ["git", "-C", str(REPO_ROOT), "rev-parse", "HEAD"], text=True
    ).strip()


def canonical_bytes(obj: Any) -> bytes:
    """Canonical JSON: UTF-8, sorted keys, no insignificant whitespace, no raw floats."""
    assert_no_raw_floats(obj)
    text = json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)
    return text.encode("utf-8")


def assert_no_raw_floats(obj: Any, path: str = "$") -> None:
    if isinstance(obj, float):
        raise ValueError(f"raw JSON float forbidden at {path}: {obj!r}; encode decimals as strings")
    if isinstance(obj, dict):
        for k, v in obj.items():
            assert_no_raw_floats(v, f"{path}.{k}")
    elif isinstance(obj, list):
        for i, v in enumerate(obj):
            assert_no_raw_floats(v, f"{path}[{i}]")


def check_decimal_str(val: Any, label: str) -> decimal.Decimal:
    if not isinstance(val, str) or not DECIMAL_STR_RE.match(val):
        raise ValueError(f"{label} must be a decimal string, got {val!r}")
    return decimal.Decimal(val)


def validate_body(
    body: dict[str, Any],
    inventory_entries: dict[str, dict[str, Any]],
    raw_bytes: bytes | None = None,
) -> list[str]:
    """Validate one §10.1 forecast registration body. Returns list of error strings."""
    errors: list[str] = []

    if not isinstance(body, dict):
        return ["body must be a JSON object"]

    # Check zero raw floats.
    try:
        assert_no_raw_floats(body)
    except ValueError as exc:
        errors.append(str(exc))

    # Canonical byte check if raw_bytes supplied.
    if raw_bytes is not None and not errors:
        expected = canonical_bytes(body)
        if raw_bytes != expected:
            errors.append("body is not in canonical JSON form (sorted keys, UTF-8, no whitespace)")

    # Exact top-level keys matching forecast_schema.json.
    keys = set(body.keys())
    missing = REQUIRED_TOP_LEVEL - keys
    extra = keys - REQUIRED_TOP_LEVEL
    if missing:
        errors.append(f"missing top-level fields: {sorted(missing)}")
    if extra:
        errors.append(f"unexpected top-level fields: {sorted(extra)}")
    if missing:
        return errors

    if body["schema"] != "fchem.forecast-registration.v1":
        errors.append(f"unexpected schema: {body['schema']!r}")
    if body["arm"] not in ("model", "NULL-0", "NULL-1"):
        errors.append(f"invalid arm: {body['arm']!r}")
    if not isinstance(body["family"], str) or not body["family"].strip():
        errors.append("blank family")
    if not isinstance(body["horizon"], str) or not body["horizon"].strip():
        errors.append("blank horizon")

    # Guarantee (§6.0 / §10.1).
    g = body["guarantee"]
    if not isinstance(g, dict):
        errors.append("guarantee must be object")
    else:
        if g.get("authority") != "Estimated":
            errors.append(f"guarantee.authority must be 'Estimated', got {g.get('authority')!r}")
        if g.get("admitted") is not False:
            errors.append("guarantee.admitted must be false")
        if g.get("grants") != []:
            errors.append("guarantee.grants must be []")
        if g.get("scope") not in ("RandomFromFrame", "FrozenPolicyPicks"):
            errors.append(f"invalid guarantee.scope: {g.get('scope')!r}")

    # Prediction representation + §10.2 propriety check.
    pred = body["prediction"]
    rule = body["scoring_rule"]
    if not isinstance(pred, dict) or not isinstance(pred.get("kind"), str) or pred["kind"] not in PROPER_RULES_BY_KIND:
        errors.append(f"invalid prediction.kind: {pred!r}")
    else:
        kind = pred["kind"]
        if error := prediction_error(body):
            errors.append(error)
        allowed_rules = PROPER_RULES_BY_KIND[kind]
        if rule not in allowed_rules:
            errors.append(
                f"{CODE_SCORE_REPRESENTATION}: scoring_rule '{rule}' is improper for prediction.kind '{kind}' (allowed: {sorted(allowed_rules)})"
            )
        if kind == "QuantileGrid":
            levels = pred.get("levels")
            values = pred.get("values")
            if not isinstance(levels, list) or not isinstance(values, list) or len(levels) != len(values) or len(levels) < 2:
                errors.append("QuantileGrid levels and values must be equal-length lists (>= 2)")
            else:
                try:
                    d_levels = [check_decimal_str(x, "level") for x in levels]
                    d_values = [check_decimal_str(x, "value") for x in values]
                    if any(l <= 0 or l >= 1 for l in d_levels):
                        errors.append("QuantileGrid levels must lie strictly in (0, 1)")
                    if any(d_levels[i] >= d_levels[i + 1] for i in range(len(d_levels) - 1)):
                        errors.append("QuantileGrid levels must be strictly increasing")
                    if any(d_values[i] > d_values[i + 1] for i in range(len(d_values) - 1)):
                        errors.append("QuantileGrid values must be non-decreasing (no quantile crossing)")
                except ValueError as exc:
                    errors.append(str(exc))
        elif kind == "Interval":
            try:
                lvl = check_decimal_str(pred.get("level"), "Interval.level")
                lo = check_decimal_str(pred.get("lo"), "Interval.lo")
                hi = check_decimal_str(pred.get("hi"), "Interval.hi")
                if not (decimal.Decimal("0") < lvl < decimal.Decimal("1")):
                    errors.append(f"Interval.level must be in (0, 1), got {lvl}")
                if lo > hi:
                    errors.append(f"Interval lo ({lo}) > hi ({hi})")
            except ValueError as exc:
                errors.append(str(exc))

    # Scoring target (§10.1 / §10.2 PD-432).
    st = body["scoring_target"]
    if not isinstance(st, dict):
        errors.append("scoring_target must be object")
    else:
        if st.get("measurand") not in ("NextObservation", "LatentProperty"):
            errors.append(f"invalid scoring_target.measurand: {st.get('measurand')!r}")
        if st.get("scored_distribution") not in (
            "ObservablePushforward",
            "DirectLatentReference",
            "ErrorCorrectedScore",
        ):
            errors.append(f"invalid scored_distribution: {st.get('scored_distribution')!r}")
        if st.get("measurand") == "LatentProperty" and not st.get("observation_law") and st.get("scored_distribution") != "DirectLatentReference":
            errors.append(
                f"{CODE_SCORING_TARGET}: LatentProperty without observation_law requires DirectLatentReference"
            )

    # Missingness contract.
    miss = body["missingness"]
    if not isinstance(miss, dict):
        errors.append("missingness must be object")
    else:
        if miss.get("mode") != "RestrictedPopulation":
            errors.append(f"FW-78.02 requires missingness.mode == 'RestrictedPopulation', got {miss.get('mode')!r}")
        if miss.get("no_population_calibration_promotion") is not True:
            errors.append("missingness.no_population_calibration_promotion must be true")
        if not isinstance(miss.get("excluded_if_author_omits"), list) or not miss["excluded_if_author_omits"]:
            errors.append("missingness.excluded_if_author_omits must be non-empty list")

    # Commitment (§27.3).
    if error := commitment_error(body):
        errors.append(error)

    # Resolution & inventory cross-check + exposure completeness check (planted defect #3).
    eid = body["entry_id"]
    if eid not in inventory_entries:
        errors.append(f"entry_id '{eid}' not found in FW-78.01 inventory.toml")
    else:
        inv_entry = inventory_entries[eid]
        if inv_entry["model"] == "none":
            errors.append(f"entry_id '{eid}' has model == 'none' in inventory.toml")
        res = body["resolution"]
        if not isinstance(res, dict):
            errors.append("resolution must be object")
        else:
            if not valid_lead_id(res.get("lead_id")):
                errors.append(f"invalid resolution.lead_id for {eid}")
            elif res["lead_id"] != inv_entry["lead_id"]:
                errors.append(f"resolution.lead_id mismatch for {eid}")
            if res.get("method_key") != inv_entry["method_key"]:
                errors.append(f"resolution.method_key mismatch for {eid}")
            _, unit_error = validate_unit_label(res.get("unit"))
            if unit_error:
                errors.append(f"invalid resolution.unit for {eid} ({unit_error})")
            elif res["unit"] != inv_entry["unit"]:
                errors.append(f"resolution.unit mismatch for {eid}")
            if not B3_RE.match(str(res.get("report_seal", ""))):
                errors.append(f"resolution.report_seal invalid for {eid}")
        if isinstance(st, dict):
            if st.get("method_key") != inv_entry["method_key"]:
                errors.append(f"scoring_target.method_key mismatch for {eid}")
            if st.get("target_class") != inv_entry["target_class"]:
                errors.append(f"scoring_target.target_class mismatch for {eid}")

        threat = body["threat"]
        inv_exp = inv_entry["exposure"]
        if not isinstance(threat, dict):
            errors.append("threat must be object")
        else:
            if threat.get("exposure_class") != inv_exp["class"]:
                errors.append(
                    f"threat.exposure_class ({threat.get('exposure_class')!r}) != inventory ({inv_exp['class']!r})"
                )
            for flag in ("in_fw50_pack", "in_lab_notebook", "in_calibration_set", "raw_data_retrieved"):
                if threat.get(flag) != inv_exp[flag]:
                    errors.append(f"threat.{flag} mismatch against FW-78.01 inventory")
            threat_arts = set(threat.get("repo_artifacts") or [])
            missing_arts = [a for a in inv_exp["repo_artifacts"] if a not in threat_arts]
            if missing_arts:
                errors.append(
                    f"exposure listed in FW-78.01 missing from threat.repo_artifacts: {missing_arts}"
                )
            if not isinstance(threat.get("pretraining_note"), str) or not threat["pretraining_note"].strip():
                errors.append("threat.pretraining_note is blank")

    # Provenance check.
    prov = body["provenance"]
    if not isinstance(prov, dict):
        errors.append("provenance must be object")
    else:
        if not B3_RE.match(str(prov.get("inventory_digest", ""))):
            errors.append("provenance.inventory_digest must be a b3 digest")
        if prov.get("execution_channel") not in ("python-local", "rch-cargo-test"):
            errors.append(f"invalid provenance.execution_channel: {prov.get('execution_channel')!r}")

    return errors


def validate_forecast_set(
    bodies_by_path: dict[str, tuple[dict[str, Any], bytes]],
    inventory_doc: dict[str, Any],
) -> list[str]:
    """Validate the full set of forecast bodies against inventory.toml, including NULL-0/NULL-1 companions."""
    errors: list[str] = []
    inv_entries = {e["entry_id"]: e for e in inventory_doc["entry"]}

    arms_seen: dict[str, set[str]] = {}
    for rel_name, (body, raw) in sorted(bodies_by_path.items()):
        body_errs = validate_body(body, inv_entries, raw_bytes=raw)
        for err in body_errs:
            errors.append(f"{rel_name}: {err}")
        eid = body.get("entry_id")
        arm = body.get("arm")
        if isinstance(eid, str) and isinstance(arm, str):
            arms = arms_seen.setdefault(eid, set())
            if arm in arms:
                errors.append(f"{rel_name}: duplicate arm {arm} for entry {eid!r}")
            arms.add(arm)

    for eid, inv_entry in sorted(inv_entries.items()):
        if inv_entry["model"] == "none":
            if eid in arms_seen:
                errors.append(f"entry '{eid}' has model == 'none' but forecast bodies exist")
            continue
        present = arms_seen.get(eid, set())
        if "NULL-0" not in present:
            errors.append(f"missing NULL-0 companion for forecastable entry '{eid}'")
        if "NULL-1" not in present:
            errors.append(f"missing NULL-1 companion for forecastable entry '{eid}'")
        if inv_entry["model_kind"] != "null_0_lookup" and "model" not in present:
            errors.append(f"missing primary model body for forecastable entry '{eid}'")

    return errors


def load_forecasts(forecasts_dir: Path = FORECASTS_DIR) -> dict[str, tuple[dict[str, Any], bytes]]:
    out: dict[str, tuple[dict[str, Any], bytes]] = {}
    for path in sorted(forecasts_dir.glob("*.json")):
        raw = path.read_bytes()
        obj = json.loads(raw.decode("utf-8"))
        out[path.name] = (obj, raw)
    return out


def shuffle_keys_recursive(obj: Any, rng: random.Random) -> Any:
    if isinstance(obj, dict):
        items = list(obj.items())
        rng.shuffle(items)
        return {k: shuffle_keys_recursive(v, rng) for k, v in items}
    if isinstance(obj, list):
        return [shuffle_keys_recursive(v, rng) for v in obj]
    return obj


def emit_56_0_log(
    bodies_by_path: dict[str, tuple[dict[str, Any], bytes]],
    inventory_path: Path,
    log_path: Path,
) -> int:
    inv_digest = b3_file(inventory_path)
    rev = git_rev()
    ts = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    run_id = f"fw78-02-forecast-{ts}"
    rows: list[str] = []
    for rel_name, (body, raw) in sorted(bodies_by_path.items()):
        t0 = time.perf_counter_ns()
        body_digest = b3_bytes(raw)
        elapsed_ms = max(1, (time.perf_counter_ns() - t0) // 1_000_000)
        row = {
            "run": run_id,
            "ts": ts,
            "git_rev": rev,
            "bead": "BD-561",
            "fw_bead": "FW-78.02",
            "stage": "FW-78.02/forecast",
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
                "forecast_body": body_digest,
            },
            "outcome": "PASS",
            "file": f"docs/delivery/FW-78/forecasts/{rel_name}",
            "entry_id": body["entry_id"],
            "arm": body["arm"],
            "family": body["family"],
            "prediction_kind": body["prediction"]["kind"],
            "scoring_rule": body["scoring_rule"],
            "execution_channel": body["provenance"]["execution_channel"],
        }
        rows.append(json.dumps(row, sort_keys=True))
    log_path.write_text("\n".join(rows) + "\n", encoding="utf-8")
    return len(rows)


class TestFW7802Forecasts(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        with INVENTORY_PATH.open("rb") as fh:
            cls.inventory = tomllib.load(fh)
        cls.schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
        cls.bodies = load_forecasts(FORECASTS_DIR)
        cls.inv_entries = {e["entry_id"]: e for e in cls.inventory["entry"]}

    def test_matching_invisible_suffix_in_inventory_and_resolution_is_invalid(self) -> None:
        unit = "K\u3164"
        inventory = {eid: {**entry, "unit": unit} for eid, entry in self.inv_entries.items()}
        for name, (body, raw) in self.bodies.items():
            with self.subTest(file=name):
                self.assertEqual(validate_body(body, self.inv_entries, raw), [])
                changed = {**body, "resolution": {**body["resolution"], "unit": unit}}
                errors = validate_body(changed, inventory, canonical_bytes(changed))
                self.assertTrue(any("invalid resolution.unit" in e for e in errors), errors)

    def test_matching_padded_lead_is_invalid_even_when_inventory_agrees(self) -> None:
        for name, (body, _) in self.bodies.items():
            with self.subTest(file=name):
                eid = body["entry_id"]
                lead = body["resolution"]["lead_id"] + "\u200b"
                changed = {**body, "resolution": {**body["resolution"], "lead_id": lead}}
                inventory = {eid: {**self.inv_entries[eid], "lead_id": lead}}
                errors = validate_body(changed, inventory, canonical_bytes(changed))
                self.assertTrue(any("invalid resolution.lead_id" in e for e in errors), errors)

    def test_registration_rejects_a_pre_access_claim_that_contradicts_its_fields(self) -> None:
        body, _ = next(iter(self.bodies.values()))
        for key, value in (
            ("mode", "ExternalTimeWitness"),
            ("mode", "PostAccess"),
            ("requests_status_at_forecast", "REPLIED"),
            ("witness_status", "verified"),
            ("label", "Validated"),
        ):
            with self.subTest(key=key, value=value):
                changed = {**body, "commitment": {**body["commitment"], key: value}}
                errors = validate_body(changed, self.inv_entries, canonical_bytes(changed))
                self.assertTrue(any(f"commitment.{key}" in e for e in errors), errors)

    def test_reject_undeclared_weights_and_fields_from_another_arm_kind(self) -> None:
        for kind, extra in (("QuantileGrid", "lo"), ("Interval", "levels")):
            original = next(b for b, _ in self.bodies.values() if b["prediction"]["kind"] == kind)
            for key, value in (("weights", {"median": "1/2", "pairs": ["1/20", "1/4"]}), (extra, "0")):
                with self.subTest(kind=kind, key=key):
                    changed = {**original, "prediction": {**original["prediction"], key: value}}
                    errors = validate_body(changed, self.inv_entries, canonical_bytes(changed))
                    self.assertTrue(any(f"unexpected {kind} prediction" in e and key in e for e in errors), errors)

    def test_second_filename_cannot_supply_the_same_arm_twice(self) -> None:
        for arm in ("model", "NULL-0", "NULL-1"):
            with self.subTest(arm=arm):
                extra = next(item for item in self.bodies.values() if item[0]["arm"] == arm)
                errors = validate_forecast_set({**self.bodies, "second.json": extra}, self.inventory)
                self.assertIn("duplicate arm", " ".join(errors))
                self.assertIn(extra[0]["entry_id"], " ".join(errors))

    def test_honest_committed_set_passes_schema_propriety_and_companions(self) -> None:
        self.assertGreater(len(self.bodies), 0, "no forecast JSON files found in forecasts/")
        errors = validate_forecast_set(self.bodies, self.inventory)
        self.assertEqual(errors, [], f"committed forecast set failed validation: {errors}")

        # Verify expected count: 12 non-NULL-0 forecastables * 3 + 3 NULL-0 forecastables * 2 = 42.
        forecastables = [e for e in self.inventory["entry"] if e["model"] != "none"]
        expected_count = sum(2 if e["model_kind"] == "null_0_lookup" else 3 for e in forecastables)
        self.assertEqual(len(self.bodies), expected_count)

    def test_property_recanonicalisation_noop_and_key_reordering_invariance(self) -> None:
        rng = random.Random(20261222)
        for rel_name, (body, raw) in sorted(self.bodies.items()):
            recanon = canonical_bytes(body)
            self.assertEqual(raw, recanon, f"{rel_name}: re-canonicalisation changed bytes")
            for _ in range(5):
                shuffled = shuffle_keys_recursive(body, rng)
                self.assertEqual(
                    canonical_bytes(shuffled),
                    raw,
                    f"{rel_name}: key reordering changed canonical bytes",
                )
                self.assertEqual(
                    b3_bytes(canonical_bytes(shuffled)),
                    b3_bytes(raw),
                    f"{rel_name}: key reordering changed digest",
                )

    def test_planted_defect_crps_on_quantile_grid_refused(self) -> None:
        # Pick any QuantileGrid body and tamper its scoring_rule to CRPS.
        qg_name, (qg_body, _) = next(
            (name, pair)
            for name, pair in sorted(self.bodies.items())
            if pair[0]["prediction"]["kind"] == "QuantileGrid"
        )
        tampered = copy.deepcopy(qg_body)
        tampered["scoring_rule"] = "CRPS"
        errs = validate_body(tampered, self.inv_entries, raw_bytes=canonical_bytes(tampered))
        self.assertTrue(
            any(CODE_SCORE_REPRESENTATION in err for err in errs),
            f"planted defect not caught on {qg_name}: CRPS on QuantileGrid produced {errs}",
        )

        # Also check CRPS on an Interval body refuses FCHEM-GYM-SCORE-REPRESENTATION.
        iv_pair = next(
            ((name, pair) for name, pair in sorted(self.bodies.items()) if pair[0]["prediction"]["kind"] == "Interval"),
            None,
        )
        if iv_pair is not None:
            iv_name, (iv_body, _) = iv_pair
            tampered_iv = copy.deepcopy(iv_body)
            tampered_iv["scoring_rule"] = "CRPS"
            errs_iv = validate_body(tampered_iv, self.inv_entries, raw_bytes=canonical_bytes(tampered_iv))
            self.assertTrue(
                any(CODE_SCORE_REPRESENTATION in err for err in errs_iv),
                f"planted defect not caught on {iv_name}: CRPS on Interval produced {errs_iv}",
            )

    def test_planted_defect_missing_null0_companion_fails(self) -> None:
        # Remove one NULL-0 file from the forecast set.
        null0_key = next(
            name for name, (body, _) in sorted(self.bodies.items()) if body["arm"] == "NULL-0"
        )
        subset = {k: v for k, v in self.bodies.items() if k != null0_key}
        errs = validate_forecast_set(subset, self.inventory)
        self.assertTrue(
            any("missing NULL-0 companion" in err for err in errs),
            f"planted defect not caught: dropping {null0_key} gave {errs}",
        )

    def test_planted_defect_missing_fw7801_exposure_in_threat_fails(self) -> None:
        # Pick palle-2023 storage-modulus body and drop g_data_99_palle.rs from threat.repo_artifacts.
        palle_name, (palle_body, _) = next(
            (name, pair)
            for name, pair in sorted(self.bodies.items())
            if pair[0]["entry_id"] == "palle-2023/storage-modulus-dma"
        )
        tampered = copy.deepcopy(palle_body)
        tampered["threat"]["repo_artifacts"] = [
            art for art in tampered["threat"]["repo_artifacts"] if "g_data_99_palle.rs" not in art
        ]
        errs = validate_body(tampered, self.inv_entries, raw_bytes=canonical_bytes(tampered))
        self.assertTrue(
            any("missing from threat.repo_artifacts" in err for err in errs),
            f"planted defect not caught on {palle_name}: dropping exposure gave {errs}",
        )

    def test_emit_56_0_log_one_line_per_body(self) -> None:
        # Emit into a scratch file. LOG_PATH records the sealed generation run (FW-78.03), and
        # rewriting it here would replace that run's revision and time with this test's.
        with tempfile.TemporaryDirectory() as scratch:
            out = Path(scratch) / "forecasts_log.jsonl"
            count = emit_56_0_log(self.bodies, INVENTORY_PATH, out)
            self.assertEqual(count, len(self.bodies))
            lines = out.read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(lines), len(self.bodies))
        for line in lines:
            obj = json.loads(line)
            self.assertNotIn("worker", obj)
            self.assertNotIn("host", obj)
            self.assertEqual(obj["fw_bead"], "FW-78.02")
            self.assertEqual(obj["stage"], "FW-78.02/forecast")
            self.assertEqual(obj["outcome"], "PASS")
            self.assertTrue(B3_RE.match(obj["inputs"]["forecast_body"]))

    def test_recorded_log_names_each_sealed_body_once(self) -> None:
        # Check the recorded run instead of regenerating it: one line per sealed body, with its digest.
        recorded = {}
        for line in LOG_PATH.read_text(encoding="utf-8").splitlines():
            obj = json.loads(line)
            self.assertNotIn(obj["file"], recorded, f"{obj['file']} logged twice")
            recorded[obj["file"]] = obj["inputs"]["forecast_body"]
        expected = {f"docs/delivery/FW-78/forecasts/{name}": b3_bytes(raw)
                    for name, (_body, raw) in self.bodies.items()}
        self.assertEqual(recorded, expected)

    def test_emit_test_leaves_the_recorded_log_untouched(self) -> None:
        # fc-bd-001-4ojc4: the emit test once wrote LOG_PATH, replacing the sealed run's revision, time and
        # elapsed_ms with its own while every body digest stayed the same, so the test above could not see it.
        before = LOG_PATH.read_bytes()
        self.test_emit_56_0_log_one_line_per_body()
        self.assertEqual(LOG_PATH.read_bytes(), before, f"running the emit test changed {LOG_PATH.name}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
