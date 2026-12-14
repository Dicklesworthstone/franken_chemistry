#!/usr/bin/env python3
"""Check the archived OED fixtures, pre-analysis seals and seven negative cases (FW-53.01)."""
from __future__ import annotations

import copy
import datetime as dt
import json
import math
import re
import runpy
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
SCHEMAS_DIR = HERE / "schemas"
FIXTURES_PATH = HERE / "golden_oed_fixtures.json"
CATALOGUE_PATH = ROOT / "plan" / "rendered" / "sec29_6_refusal_catalogue.md"
fields = runpy.run_path(str(HERE.parent / "fixture_schema.py"))
SCHEMAS = {p.name.split(".")[0]: fields["load_json"](p) for p in SCHEMAS_DIR.glob("*.schema.json")}
SEAL_DOMAIN = "org.franken-chemistry.oed.pre-analysis-seal.v1"
SEAL_FIELDS = (
    "design_space",
    "hypothesis_set",
    "noise_model",
    "null_baselines",
    "predicted_marginals",
    "sealed_at",
    "seed",
    "stopping_rule",
)


def b3_bytes(data: bytes) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", "-"], input=data, timeout=30)
    return "b3:" + out.decode("ascii").strip()


def compute_seal_id(seal: dict) -> str:
    payload = {k: seal[k] for k in SEAL_FIELDS}
    canon = json.dumps(payload, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)
    return b3_bytes(f"{SEAL_DOMAIN}\n{canon}".encode("utf-8"))


def parse_ts(ts: str) -> tuple[dt.datetime, int]:
    """Match the OED probe's explicit offsets and nanosecond ordering."""
    match = re.fullmatch(
        r"([0-9]{4}-[0-9]{2}-[0-9]{2}[Tt][0-9]{2}:[0-9]{2}:[0-9]{2})"
        r"(?:\.([0-9]+))?([Zz]|[+-](?:[01][0-9]|2[0-3]):[0-5][0-9])", ts)
    if not match:
        raise ValueError("expected an RFC 3339 timestamp with an explicit offset")
    seconds, fraction, offset = match.groups()
    zone = "+00:00" if offset in ("Z", "z") else offset
    return dt.datetime.fromisoformat(seconds + zone), int((fraction or "")[:9].ljust(9, "0"))


def shape_errors(seal, rec):
    # The top-level seal references three other documents as plain objects.
    # Check each against its own schema before using any nested values.
    documents = [
        ("pre_analysis_seal", seal, "seal"),
        ("discrimination_receipt", rec, "receipt"),
        ("hypothesis_set", seal.get("hypothesis_set"), "hypothesis_set"),
        ("instrument_noise_model", seal.get("noise_model"), "noise_model"),
        ("experiment_design_space", seal.get("design_space"), "design_space"),
    ]
    for name, doc, path in documents:
        for error in fields["field_errors"](SCHEMAS[name], doc, path):
            yield f"FCHEM-IO-SCHEMA-INVALID: {error}"


def validate_bundle(bundle: dict, reg_codes: set[str]) -> list[str]:
    if not isinstance(bundle, dict):
        return ["FCHEM-IO-SCHEMA-INVALID: expected a bundle object"]
    seal = bundle.get("seal")
    rec = bundle.get("receipt")
    if not isinstance(seal, dict):
        return ["FCHEM-GYM-NO-PREANALYSIS: missing PreAnalysisSeal"]
    errs = list(shape_errors(seal, rec))
    # Keep the domain-specific diagnoses independent of schema error wording.
    rule = seal.get("stopping_rule")
    if (any(key not in seal for key in SEAL_FIELDS) or not isinstance(rule, dict)
            or not {"bf_threshold", "max_rounds", "eig_min_bits", "min_ess"} <= rule.keys()):
        errs.append("FCHEM-GYM-NO-PREANALYSIS: incomplete pre-analysis seal")
    nb = seal.get("null_baselines")
    if not isinstance(nb, list) or "NULL-0" not in nb or "NULL-1" not in nb:
        errs.append("FCHEM-GYM-NULL-MISSING: null_baselines must declare both NULL-0 and NULL-1")
    if errs:
        hs, noise = seal.get("hypothesis_set"), seal.get("noise_model")
        mechs = hs.get("mechanisms") if isinstance(hs, dict) else None
        if not isinstance(mechs, list) or not 2 <= len(mechs) <= 16:
            errs.append("HYPOTHESIS-COUNT: expected 2 to 16 mechanisms")
        channels = noise.get("channels") if isinstance(noise, dict) else None
        if isinstance(channels, list) and any(
            isinstance(ch, dict) and fields["number"](ch.get("sigma_abs")) and ch["sigma_abs"] <= 0
            for ch in channels
        ):
            errs.append("FCHEM-GYM-PSEUDOREPLICATION: sigma_abs must be positive")
        return errs

    mechs = seal["hypothesis_set"]["mechanisms"]
    ids = {m["id"] for m in mechs}
    if len(ids) != len(mechs):
        errs.append("HYPOTHESIS-COUNT: mechanism IDs must be distinct")
    wsum = math.fsum(m["prior_weight"] for m in mechs)
    if abs(wsum - 1.0) > 1e-12:
        errs.append(f"PRIOR-SIMPLEX: prior weights sum to {wsum:.12f}, expected 1.0")
    for mechanism in mechs:
        for p in mechanism["parameters"]:
            if p["low"] >= p["high"] or (p["prior_kind"] == "LogUniform" and p["low"] <= 0):
                errs.append(f"PARAM-BOUNDS: invalid bounds for {mechanism['id']}.{p['name']}")

    nm = seal["noise_model"]
    for ch in nm["channels"]:
        if "Censored" in ch["family"] and ch["loq"] is None:
            errs.append(f"NOISE-LOQ: censored channel {ch['observable']} requires non-null loq")
    blocks = nm["replicate_blocks"]
    seen_blocks: set[str] = set()
    seen_indep_lots: set[str] = set()
    for b in blocks:
        bid = b["block_id"]
        lot = b["specimen_lot_id"]
        if bid in seen_blocks:
            errs.append(f"FCHEM-GYM-PSEUDOREPLICATION: duplicate block_id {bid!r}")
        seen_blocks.add(bid)
        if b.get("independent"):
            if lot in seen_indep_lots:
                errs.append(f"FCHEM-GYM-PSEUDOREPLICATION: duplicate independent block sharing lot {lot!r}")
            seen_indep_lots.add(lot)

    for factor in seal["design_space"]["factors"]:
        if factor["kind"] == "continuous":
            if "low" not in factor or "high" not in factor or factor["low"] >= factor["high"]:
                errs.append(f"PARAM-BOUNDS: invalid continuous factor {factor['name']}")
        elif not factor.get("values"):
            errs.append(f"PARAM-BOUNDS: missing discrete values for {factor['name']}")

    try:
        expected_id = compute_seal_id(seal)
    except (TypeError, ValueError, RecursionError) as error:
        return [f"FCHEM-IO-SCHEMA-INVALID: invalid seal data ({error})"]
    if seal["seal_id"] != expected_id:
        errs.append(f"SEAL-MISMATCH: {seal['seal_id']} != {expected_id}")
    if rec["seal_id"] != seal["seal_id"]:
        errs.append("FCHEM-GYM-NO-PREANALYSIS: receipt.seal_id does not match PreAnalysisSeal")

    refused = rec["verdict"] == "Refused"
    if refused != (rec["claim_class"] == "Refused") or refused != (rec["refusal"] is not None):
        errs.append("EPISTEMIC: refusal, verdict and claim class disagree")
    if refused and (not rec["refusal"] or rec["refusal"]["code"] not in reg_codes):
        errs.append("REFUSAL-CODE: missing or unregistered refusal code")

    # An experiment can be refused before collection. A reported outcome
    # always needs an observation time strictly after the commitment.
    try:
        sealed = parse_ts(seal["sealed_at"])
        if rec["observed_at"] is None:
            if not refused:
                errs.append("FCHEM-GYM-PRESEAL-INGEST: missing observed_at for outcome")
        elif parse_ts(rec["observed_at"]) <= sealed:
            errs.append("FCHEM-GYM-PRESEAL-INGEST: observed_at predates or equals sealed_at")
    except ValueError as error:
        errs.append(f"FCHEM-IO-SCHEMA-INVALID: invalid experiment timestamp ({error})")

    weights = rec["posterior_weights"]
    if (weights.keys() != ids or not all(fields["number"](w) and 0 <= w <= 1 for w in weights.values())
            or abs(math.fsum(weights.values()) - 1.0) > 1e-9):
        errs.append("POSTERIOR-SIMPLEX: expected probabilities summing to one over the sealed mechanisms")
    nats, bits = rec["eig_nats"], rec["eig_bits"]
    if nats > math.log(len(mechs)) + 1e-9 or bits > math.log2(len(mechs)) + 1e-6:
        errs.append("EIG-BOUND: information exceeds the mechanism count bound")
    elif abs(bits - nats / math.log(2.0)) > 1e-6:
        errs.append("EIG-UNIT: eig_bits differs from eig_nats/ln(2)")
    return errs


def make_golden_fixtures() -> list[dict]:
    def finalize(name: str, seal_body: dict, rec_body: dict) -> dict:
        seal = {
            "schema": "fchem.oed.pre-analysis-seal.v1",
            "domain_separator": SEAL_DOMAIN,
            **seal_body,
        }
        seal["seal_id"] = compute_seal_id(seal)
        rec = {
            "schema": "fchem.oed.discrimination-receipt.v1",
            "admitted": False,
            "grants": [],
            "writes_to_chemdb": False,
            "seal_id": seal["seal_id"],
            **rec_body,
        }
        return {"name": name, "seal": seal, "receipt": rec}

    ln2 = math.log(2.0)

    jb = finalize(
        "jb_3mech",
        {
            "sealed_at": "2026-12-06T20:00:00+00:00",
            "seed": 20261209,
            "hypothesis_set": {
                "schema": "fchem.oed.hypothesis-set.v1",
                "set_id": "jb-l2-tack-3mech",
                "mechanisms": [
                    {"id": "M_hyd", "name": "RH-activated hydrolysis scission", "prior_weight": 0.34, "forward_adapter_id": "jb.hyd.v1", "parameters": [{"name": "Ea_hyd", "unit": "kJ/mol", "prior_kind": "Uniform", "low": 50.0, "high": 120.0}]},
                    {"id": "M_mig", "name": "Fickian plasticizer exudation", "prior_weight": 0.33, "forward_adapter_id": "jb.mig.v1", "parameters": [{"name": "D0", "unit": "m2/s", "prior_kind": "LogUniform", "low": 1e-16, "high": 1e-12}]},
                    {"id": "M_uv", "name": "Photo-oxidative scission", "prior_weight": 0.33, "forward_adapter_id": "jb.uv.v1", "parameters": [{"name": "k_uv", "unit": "1/s", "prior_kind": "LogUniform", "low": 1e-9, "high": 1e-5}]},
                ],
            },
            "noise_model": {
                "schema": "fchem.oed.noise-model.v1",
                "model_id": "jb-multi-assay-noise",
                "channels": [
                    {"observable": "Eprime_32C", "unit": "Pa", "family": "LogNormal", "sigma_abs": 5e4, "sigma_rel": 0.05, "loq": None},
                    {"observable": "GC_pct", "unit": "%", "family": "Gaussian", "sigma_abs": 1.0, "sigma_rel": 0.0, "loq": None},
                    {"observable": "wipe_mass_mg", "unit": "mg", "family": "CensoredGaussian", "sigma_abs": 0.05, "sigma_rel": 0.02, "loq": 0.10},
                ],
                "replicate_blocks": [
                    {"block_id": "blk-1", "specimen_lot_id": "lot-L2-A", "n_technical_replicates": 3, "independent": True},
                    {"block_id": "blk-2", "specimen_lot_id": "lot-L2-B", "n_technical_replicates": 3, "independent": True},
                ],
            },
            "design_space": {
                "schema": "fchem.oed.design-space.v1",
                "space_id": "jb-aging-box",
                "factors": [
                    {"name": "T", "unit": "K", "kind": "continuous", "low": 298.15, "high": 358.15},
                    {"name": "RH", "unit": "%", "kind": "continuous", "low": 0.0, "high": 95.0},
                    {"name": "irradiance", "unit": "W/m2", "kind": "discrete", "values": [0.0, 50.0]},
                ],
                "assays": [
                    {"assay_id": "dma_gel_wipe", "cost": 1.0, "wall_s": 60, "observables": ["Eprime_32C", "GC_pct", "wipe_mass_mg"], "is_dark_control": False},
                    {"assay_id": "dark_control", "cost": 0.8, "wall_s": 60, "observables": ["Eprime_32C", "GC_pct", "wipe_mass_mg"], "is_dark_control": True},
                ],
                "cost_budget": 3.0,
                "wall_budget_s": 600,
                "max_batch_size": 3,
            },
            "stopping_rule": {"bf_threshold": 10.0, "max_rounds": 3, "eig_min_bits": 0.05, "min_ess": 200.0},
            "null_baselines": ["NULL-0", "NULL-1"],
            "predicted_marginals": {"M_hyd": -2.14, "M_mig": -4.88, "M_uv": -5.12},
        },
        {
            "claim_class": "Estimated",
            "observed_at": "2026-12-06T21:00:00+00:00",
            "verdict": "Separated",
            "posterior_weights": {"M_hyd": 0.94, "M_mig": 0.03, "M_uv": 0.03},
            "pairwise_log10_bf": {"M_hyd/M_mig": 1.49, "M_hyd/M_uv": 1.49},
            "proper_scores": {"log_score": 0.0619, "brier_score": 0.0054},
            "eig_nats": round(0.92 * ln2, 8),
            "eig_bits": 0.92,
            "null_comparison": {"null_0_eig_bits": 0.41, "null_1_eig_bits": 0.35, "margin_over_null_0_bits": 0.51, "margin_over_null_1_bits": 0.57},
            "power_estimate": {"power": 0.94, "false_positive_rate": 0.02, "n_trials": 300},
            "next_experiments": [{"assay_id": "dark_control", "T_K": 348.15, "RH_pct": 85.0, "irradiance": 0.0}],
            "refusal": None,
        },
    )

    cure = finalize(
        "cure_3mech",
        {
            "sealed_at": "2026-12-06T20:05:00+00:00",
            "seed": 20261210,
            "hypothesis_set": {
                "schema": "fchem.oed.hypothesis-set.v1",
                "set_id": "dsc-cure-3mech",
                "mechanisms": [
                    {"id": "nth_order", "name": "n-th order (1-alpha)^n", "prior_weight": 0.34, "forward_adapter_id": "cure.nth.v1", "parameters": [{"name": "n", "unit": "1", "prior_kind": "Uniform", "low": 0.8, "high": 2.5}]},
                    {"id": "kamal_sourour", "name": "Autocatalytic Kamal-Sourour", "prior_weight": 0.33, "forward_adapter_id": "cure.ks.v1", "parameters": [{"name": "m", "unit": "1", "prior_kind": "Uniform", "low": 0.2, "high": 1.5}]},
                    {"id": "diffusion_rabinowitch", "name": "Diffusion-limited vitrification", "prior_weight": 0.33, "forward_adapter_id": "cure.diff.v1", "parameters": [{"name": "C_diff", "unit": "1", "prior_kind": "Uniform", "low": 10.0, "high": 40.0}]},
                ],
            },
            "noise_model": {
                "schema": "fchem.oed.noise-model.v1",
                "model_id": "dsc-heatflow-noise",
                "channels": [{"observable": "heat_flow_w_g", "unit": "W/g", "family": "Gaussian", "sigma_abs": 0.005, "sigma_rel": 0.01, "loq": None}],
                "replicate_blocks": [{"block_id": "dsc-blk-1", "specimen_lot_id": "resin-01", "n_technical_replicates": 2, "independent": True}],
            },
            "design_space": {
                "schema": "fchem.oed.design-space.v1",
                "space_id": "dsc-ramp-iso",
                "factors": [
                    {"name": "q_h", "unit": "K/min", "kind": "discrete", "values": [2, 5, 10, 20]},
                    {"name": "T_iso", "unit": "K", "kind": "continuous", "low": 333.15, "high": 403.15},
                ],
                "assays": [{"assay_id": "dsc_scan", "cost": 1.0, "wall_s": 120, "observables": ["heat_flow_w_g"]}],
                "cost_budget": 4.0,
                "wall_budget_s": 600,
                "max_batch_size": 4,
            },
            "stopping_rule": {"bf_threshold": 10.0, "max_rounds": 4, "eig_min_bits": 0.05, "min_ess": 200.0},
            "null_baselines": ["NULL-0", "NULL-1"],
            "predicted_marginals": {"nth_order": -3.1, "kamal_sourour": -2.4, "diffusion_rabinowitch": -3.9},
        },
        {
            "claim_class": "Estimated",
            "observed_at": "2026-12-06T20:30:00+00:00",
            "verdict": "Indeterminate",
            "posterior_weights": {"nth_order": 0.25, "kamal_sourour": 0.65, "diffusion_rabinowitch": 0.10},
            "pairwise_log10_bf": {"kamal_sourour/nth_order": 0.415},
            "proper_scores": {"log_score": 0.4308, "brier_score": 0.195},
            "eig_nats": round(0.58 * ln2, 8),
            "eig_bits": 0.58,
            "null_comparison": {"null_0_eig_bits": 0.29, "null_1_eig_bits": 0.22, "margin_over_null_0_bits": 0.29, "margin_over_null_1_bits": 0.36},
            "power_estimate": {"power": 0.88, "false_positive_rate": 0.03, "n_trials": 100},
            "next_experiments": [{"assay_id": "dsc_scan", "q_h": 2, "T_iso": 353.15}],
            "refusal": None,
        },
    )

    h2o2 = finalize(
        "h2o2_2mech",
        {
            "sealed_at": "2026-12-06T20:10:00+00:00",
            "seed": 20261211,
            "hypothesis_set": {
                "schema": "fchem.oed.hypothesis-set.v1",
                "set_id": "h2o2-troe-2mech",
                "mechanisms": [
                    {"id": "H_A", "name": "ohmech baseline H+O2+M Troe Fc=0.5", "prior_weight": 0.5, "forward_adapter_id": "gas.ohmech.ha", "parameters": [{"name": "Fc", "unit": "1", "prior_kind": "TruncatedNormal", "low": 0.3, "high": 0.7, "mean": 0.5, "sd": 0.05}]},
                    {"id": "H_B", "name": "altered H+O2+M collider efficiency", "prior_weight": 0.5, "forward_adapter_id": "gas.ohmech.hb", "parameters": [{"name": "Fc", "unit": "1", "prior_kind": "TruncatedNormal", "low": 0.6, "high": 0.95, "mean": 0.8, "sd": 0.05}]},
                ],
            },
            "noise_model": {
                "schema": "fchem.oed.noise-model.v1",
                "model_id": "shock-tube-tau-noise",
                "channels": [{"observable": "tau_ign_s", "unit": "s", "family": "CensoredLogNormal", "sigma_abs": 1e-6, "sigma_rel": 0.12, "loq": 5e-6}],
                "replicate_blocks": [{"block_id": "st-1", "specimen_lot_id": "gas-bottle-1", "n_technical_replicates": 2, "independent": True}],
            },
            "design_space": {
                "schema": "fchem.oed.design-space.v1",
                "space_id": "h2o2-2nd-limit",
                "factors": [
                    {"name": "T", "unit": "K", "kind": "continuous", "low": 750.0, "high": 1200.0},
                    {"name": "P", "unit": "Pa", "kind": "continuous", "low": 1e3, "high": 5e6},
                ],
                "assays": [{"assay_id": "shock_tube", "cost": 1.0, "wall_s": 30, "observables": ["tau_ign_s"]}],
                "cost_budget": 3.0,
                "wall_budget_s": 300,
                "max_batch_size": 2,
            },
            "stopping_rule": {"bf_threshold": 10.0, "max_rounds": 3, "eig_min_bits": 0.05, "min_ess": 200.0},
            "null_baselines": ["NULL-0", "NULL-1"],
            "predicted_marginals": {"H_A": -1.05, "H_B": -3.82},
        },
        {
            "claim_class": "Estimated",
            "observed_at": "2026-12-06T20:20:00+00:00",
            "verdict": "Separated",
            "posterior_weights": {"H_A": 0.96, "H_B": 0.04},
            "pairwise_log10_bf": {"H_A/H_B": 1.38},
            "proper_scores": {"log_score": 0.0408, "brier_score": 0.0032},
            "eig_nats": round(0.74 * ln2, 8),
            "eig_bits": 0.74,
            "null_comparison": {"null_0_eig_bits": 0.18, "null_1_eig_bits": 0.12, "margin_over_null_0_bits": 0.56, "margin_over_null_1_bits": 0.62},
            "power_estimate": {"power": 0.95, "false_positive_rate": 0.01, "n_trials": 200},
            "next_experiments": [{"assay_id": "shock_tube", "T_K": 860.0, "P_Pa": 120000.0}],
            "refusal": None,
        },
    )

    unobs = finalize(
        "unobservable_foil",
        {
            "sealed_at": "2026-12-06T20:15:00+00:00",
            "seed": 20261212,
            "hypothesis_set": {
                "schema": "fchem.oed.hypothesis-set.v1",
                "set_id": "jb-single-assay-foil",
                "mechanisms": [
                    {"id": "M_hyd", "name": "Hydrolysis", "prior_weight": 0.5, "forward_adapter_id": "jb.hyd.v1", "parameters": []},
                    {"id": "M_mig", "name": "Migration", "prior_weight": 0.5, "forward_adapter_id": "jb.mig.v1", "parameters": []},
                ],
            },
            "noise_model": {
                "schema": "fchem.oed.noise-model.v1",
                "model_id": "single-eprime-noise",
                "channels": [{"observable": "Eprime_32C", "unit": "Pa", "family": "Gaussian", "sigma_abs": 2e5, "sigma_rel": 0.10, "loq": None}],
                "replicate_blocks": [{"block_id": "single-1", "specimen_lot_id": "lot-L2-A", "n_technical_replicates": 1, "independent": True}],
            },
            "design_space": {
                "schema": "fchem.oed.design-space.v1",
                "space_id": "degenerate-single-point",
                "factors": [{"name": "T", "unit": "K", "kind": "discrete", "values": [305.15]}],
                "assays": [{"assay_id": "eprime_only", "cost": 1.0, "wall_s": 10, "observables": ["Eprime_32C"]}],
                "cost_budget": 1.0,
                "wall_budget_s": 60,
                "max_batch_size": 1,
            },
            "stopping_rule": {"bf_threshold": 10.0, "max_rounds": 1, "eig_min_bits": 0.05, "min_ess": 200.0},
            "null_baselines": ["NULL-0", "NULL-1"],
            "predicted_marginals": {"M_hyd": -1.2, "M_mig": -1.2},
        },
        {
            "claim_class": "Refused",
            "observed_at": None,
            "verdict": "Refused",
            "posterior_weights": {"M_hyd": 0.5, "M_mig": 0.5},
            "pairwise_log10_bf": {"M_hyd/M_mig": 0.0},
            "proper_scores": None,
            "eig_nats": round(0.008 * ln2, 8),
            "eig_bits": 0.008,
            "null_comparison": {"null_0_eig_bits": 0.008, "null_1_eig_bits": 0.008, "margin_over_null_0_bits": 0.0, "margin_over_null_1_bits": 0.0},
            "power_estimate": {"power": 0.05, "false_positive_rate": 0.05, "n_trials": 100},
            "next_experiments": [],
            "refusal": {
                "code": "FCHEM-GYM-UNOBSERVABLE",
                "what": "max_d EIG(d) = 0.008 bits < eig_min_bits = 0.05 bits; single unaged E'(32 C) cannot separate M_hyd from M_mig.",
                "fix": "Add gel-content (GC%) and surface wipe-mass assays across varying RH & dark-control temperature conditions (see also FCHEM-DUR-UNPOWERED-DETECTOR).",
                "deciding_experiment": "Damp-heat + dry-heat paired aging with DMA E'(32 C) + THF gel content + wipe mass.",
            },
        },
    )
    return [jb, cure, h2o2, unobs]


def reverse_keys(obj):
    if isinstance(obj, dict):
        return {k: reverse_keys(obj[k]) for k in reversed(list(obj.keys()))}
    if isinstance(obj, list):
        return [reverse_keys(x) for x in obj]
    return obj


def main() -> int:
    if len(SCHEMAS) != 5 or any(s.get("$schema") != "https://json-schema.org/draft/2020-12/schema"
                                for s in SCHEMAS.values()):
        raise ValueError("expected five draft 2020-12 schemas")
    reg = set(re.findall(r"FCHEM-[A-Z0-9]+-[A-Z0-9-]+", CATALOGUE_PATH.read_text(encoding="utf-8")))
    doc_txt = (HERE / "OED_SCHEMAS.md").read_text(encoding="utf-8")
    for code in sorted(set(re.findall(r"FCHEM-[A-Z0-9]+-[A-Z0-9-]+", doc_txt))):
        if code not in reg:
            raise ValueError(f"OED_SCHEMAS.md cites unregistered code: {code}")

    # Validate the committed archive. Never rewrite it during verification.
    goldens = fields["load_json"](FIXTURES_PATH)["fixtures"]
    if not goldens or goldens != make_golden_fixtures():
        raise ValueError("archived fixtures differ from the reference cases")
    for g in goldens:
        errs = validate_bundle(g, reg)
        if errs:
            raise ValueError(f"golden {g['name']} failed: {errs}")
        rev = reverse_keys(g["seal"])
        if compute_seal_id(rev) != g["seal"]["seal_id"]:
            raise ValueError(f"key-order invariance failed on {g['name']}")
        print(f"PASS golden {g['name']} (verdict={g['receipt']['verdict']}, seal={g['seal']['seal_id'][:19]}..., key-order invariant)")

    def expect_error(case, tag):
        errors = validate_bundle(case, reg)
        if not any(tag in error for error in errors):
            raise ValueError(f"expected {tag} in {errors}")

    base = goldens[0]
    # Neg 1a: singleton hypothesis
    n1a = copy.deepcopy(base)
    n1a["seal"]["hypothesis_set"]["mechanisms"] = n1a["seal"]["hypothesis_set"]["mechanisms"][:1]
    expect_error(n1a, "HYPOTHESIS-COUNT")
    # Neg 1b: priors summing to 1.15
    n1b = copy.deepcopy(base)
    n1b["seal"]["hypothesis_set"]["mechanisms"][0]["prior_weight"] = 0.49
    expect_error(n1b, "PRIOR-SIMPLEX")
    # Neg 2: outcome timestamp predates PreAnalysisSeal -> FCHEM-GYM-PRESEAL-INGEST
    n2 = copy.deepcopy(base)
    n2["receipt"]["observed_at"] = "2026-12-06T19:59:59+00:00"
    expect_error(n2, "FCHEM-GYM-PRESEAL-INGEST")
    # Neg 3a: sigma == 0
    n3a = copy.deepcopy(base)
    n3a["seal"]["noise_model"]["channels"][0]["sigma_abs"] = 0.0
    expect_error(n3a, "FCHEM-GYM-PSEUDOREPLICATION")
    # Neg 3b: duplicate lot marked independent (pseudoreplication)
    n3b = copy.deepcopy(base)
    n3b["seal"]["noise_model"]["replicate_blocks"][1]["specimen_lot_id"] = "lot-L2-A"
    expect_error(n3b, "FCHEM-GYM-PSEUDOREPLICATION")
    # Neg 4: missing NULL-0 baseline
    n4 = copy.deepcopy(base)
    n4["seal"]["null_baselines"] = ["NULL-1"]
    expect_error(n4, "FCHEM-GYM-NULL-MISSING")
    # Neg 5: missing stopping_rule
    n5 = copy.deepcopy(base)
    del n5["seal"]["stopping_rule"]
    expect_error(n5, "FCHEM-GYM-NO-PREANALYSIS")
    print("PASS planted negatives (7/7 rejected: singleton, prior_sum=1.15, PRESEAL-INGEST, sigma==0, pseudoreplication, NULL-MISSING, NO-PREANALYSIS)")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
        sys.exit(f"FAIL {error}")
