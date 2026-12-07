#!/usr/bin/env python3
"""Generate/validate the 4 golden OED fixtures, canonical PreAnalysisSeal BLAKE3 key-order
invariance, refusal catalogue grounding, and 5 planted negatives (FW-53.01)."""
from __future__ import annotations

import copy
import datetime as dt
import json
import math
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
SCHEMAS_DIR = HERE / "schemas"
FIXTURES_PATH = HERE / "golden_oed_fixtures.json"
CATALOGUE_PATH = ROOT / "plan" / "rendered" / "sec29_6_refusal_catalogue.md"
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
    out = subprocess.check_output(["b3sum", "--no-names", "-"], input=data)
    return "b3:" + out.decode("ascii").strip()


def compute_seal_id(seal: dict) -> str:
    payload = {k: seal[k] for k in SEAL_FIELDS}
    canon = json.dumps(payload, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return b3_bytes(f"{SEAL_DOMAIN}\n{canon}".encode("utf-8"))


def parse_ts(ts: str) -> dt.datetime:
    return dt.datetime.fromisoformat(ts.replace("Z", "+00:00"))


def validate_bundle(bundle: dict, reg_codes: set[str]) -> list[str]:
    errs: list[str] = []
    seal = bundle.get("seal")
    rec = bundle.get("receipt")
    if not isinstance(seal, dict):
        return ["FCHEM-GYM-NO-PREANALYSIS: missing PreAnalysisSeal"]
    if seal.get("schema") != "fchem.oed.pre-analysis-seal.v1":
        errs.append("bad seal schema")
    if seal.get("domain_separator") != SEAL_DOMAIN:
        errs.append("bad seal domain_separator")
    if "stopping_rule" not in seal or not isinstance(seal["stopping_rule"], dict):
        errs.append("FCHEM-GYM-NO-PREANALYSIS: missing stopping_rule")
    else:
        sr = seal["stopping_rule"]
        for k in ("bf_threshold", "max_rounds", "eig_min_bits", "min_ess"):
            if k not in sr:
                errs.append(f"FCHEM-GYM-NO-PREANALYSIS: stopping_rule missing {k}")
    nb = seal.get("null_baselines")
    if not isinstance(nb, list) or "NULL-0" not in nb or "NULL-1" not in nb:
        errs.append("FCHEM-GYM-NULL-MISSING: null_baselines must declare both NULL-0 and NULL-1")

    # HypothesisSet
    hs = seal.get("hypothesis_set", {})
    mechs = hs.get("mechanisms", [])
    if not isinstance(mechs, list) or not (2 <= len(mechs) <= 16):
        errs.append(f"HYPOTHESIS-COUNT: expected 2..=16 mechanisms, got {len(mechs)}")
    else:
        wsum = sum(m["prior_weight"] for m in mechs)
        if abs(wsum - 1.0) > 1e-12:
            errs.append(f"PRIOR-SIMPLEX: prior weights sum to {wsum:.12f}, expected 1.0")
        if any(not (0.0 < m["prior_weight"] < 1.0) for m in mechs):
            errs.append("PRIOR-SIMPLEX: each prior weight must lie strictly in (0, 1)")
        for m in mechs:
            for p in m.get("parameters", []):
                if p["low"] >= p["high"]:
                    errs.append(f"PARAM-BOUNDS: {m['id']}.{p['name']} low >= high")
                if p["prior_kind"] == "LogUniform" and p["low"] <= 0.0:
                    errs.append(f"PARAM-BOUNDS: LogUniform {m['id']}.{p['name']} requires low > 0")

    # InstrumentNoiseModel
    nm = seal.get("noise_model", {})
    for ch in nm.get("channels", []):
        if ch.get("sigma_abs", 0.0) <= 0.0:
            errs.append(f"FCHEM-GYM-PSEUDOREPLICATION: channel {ch.get('observable')} has sigma_abs <= 0")
        if ch.get("sigma_rel", 0.0) < 0.0:
            errs.append(f"NOISE-NEG: channel {ch.get('observable')} has sigma_rel < 0")
        if "Censored" in ch.get("family", "") and ch.get("loq") is None:
            errs.append(f"NOISE-LOQ: censored channel {ch.get('observable')} requires non-null loq")
    blocks = nm.get("replicate_blocks", [])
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

    # ExperimentDesignSpace
    ds = seal.get("design_space", {})
    if ds.get("wall_budget_s", 0) > 3600 or ds.get("wall_budget_s", 0) <= 0:
        errs.append("RULE 1.1: design_space.wall_budget_s out of 1..=3600")
    if not (1 <= ds.get("max_batch_size", 0) <= 16):
        errs.append("DESIGN-BATCH: max_batch_size must be in 1..=16")

    # Seal hash integrity
    if all(k in seal for k in SEAL_FIELDS):
        expected_id = compute_seal_id(seal)
        if seal.get("seal_id") != expected_id:
            errs.append(f"SEAL-MISMATCH: {seal.get('seal_id')} != {expected_id}")

    # DiscriminationReceipt
    if not isinstance(rec, dict):
        errs.append("missing receipt")
        return errs
    if rec.get("claim_class") not in {"Estimated", "Refused"}:
        errs.append(f"EPISTEMIC: receipt claim_class must be Estimated|Refused, got {rec.get('claim_class')!r}")
    if rec.get("admitted") is not False or rec.get("grants") != [] or rec.get("writes_to_chemdb") is not False:
        errs.append("EPISTEMIC: OED receipt cannot be admitted, hold grants, or write to chemdb")
    if rec.get("seal_id") != seal.get("seal_id"):
        errs.append("FCHEM-GYM-NO-PREANALYSIS: receipt.seal_id does not match PreAnalysisSeal")
    obs_at = rec.get("observed_at")
    if obs_at is not None and "sealed_at" in seal:
        if parse_ts(obs_at) <= parse_ts(seal["sealed_at"]):
            errs.append("FCHEM-GYM-PRESEAL-INGEST: observed_at predates or equals sealed_at")
    if mechs and isinstance(rec.get("posterior_weights"), dict):
        psum = sum(rec["posterior_weights"].values())
        if abs(psum - 1.0) > 1e-9:
            errs.append(f"POSTERIOR-SIMPLEX: posterior_weights sum to {psum}")
    nats = rec.get("eig_nats", 0.0)
    bits = rec.get("eig_bits", 0.0)
    if abs(bits - nats / math.log(2.0)) > 1e-6:
        errs.append(f"EIG-UNIT: eig_bits ({bits}) != eig_nats/ln(2) ({nats/math.log(2.0)})")
    if mechs and nats > math.log(len(mechs)) + 1e-9:
        errs.append(f"EIG-BOUND: eig_nats ({nats}) exceeds ln(K)={math.log(len(mechs)):.6f}")
    if rec.get("verdict") == "Refused":
        ref = rec.get("refusal")
        if not isinstance(ref, dict) or ref.get("code") not in reg_codes:
            errs.append(f"REFUSAL-CODE: invalid/unregistered refusal code {ref}")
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
    # Check all 5 schema JSON files parse cleanly
    schema_files = sorted(SCHEMAS_DIR.glob("*.schema.json"))
    assert len(schema_files) == 5, f"expected 5 schema files, got {len(schema_files)}"
    for sf in schema_files:
        s = json.loads(sf.read_text(encoding="utf-8"))
        assert s["$schema"] == "https://json-schema.org/draft/2020-12/schema"

    reg = set(re.findall(r"FCHEM-[A-Z0-9]+-[A-Z0-9-]+", CATALOGUE_PATH.read_text(encoding="utf-8")))
    # Check OED_SCHEMAS.md refusal codes
    doc_txt = (HERE / "OED_SCHEMAS.md").read_text(encoding="utf-8")
    for code in sorted(set(re.findall(r"FCHEM-[A-Z0-9]+-[A-Z0-9-]+", doc_txt))):
        assert code in reg, f"OED_SCHEMAS.md cites unregistered code: {code}"

    goldens = make_golden_fixtures()
    FIXTURES_PATH.write_text(json.dumps({"fixtures": goldens}, indent=2) + "\n", encoding="utf-8")

    for g in goldens:
        errs = validate_bundle(g, reg)
        assert not errs, f"golden {g['name']} failed: {errs}"
        # Key-order invariance check on PreAnalysisSeal
        rev = reverse_keys(g["seal"])
        assert compute_seal_id(rev) == g["seal"]["seal_id"], f"key-order invariance failed on {g['name']}"
        print(f"PASS golden {g['name']} (verdict={g['receipt']['verdict']}, seal={g['seal']['seal_id'][:19]}..., key-order invariant)")

    base = goldens[0]
    # Neg 1a: singleton hypothesis
    n1a = copy.deepcopy(base)
    n1a["seal"]["hypothesis_set"]["mechanisms"] = n1a["seal"]["hypothesis_set"]["mechanisms"][:1]
    assert any("HYPOTHESIS-COUNT" in e for e in validate_bundle(n1a, reg))
    # Neg 1b: priors summing to 1.15
    n1b = copy.deepcopy(base)
    n1b["seal"]["hypothesis_set"]["mechanisms"][0]["prior_weight"] = 0.49
    assert any("PRIOR-SIMPLEX" in e for e in validate_bundle(n1b, reg))
    # Neg 2: outcome timestamp predates PreAnalysisSeal -> FCHEM-GYM-PRESEAL-INGEST
    n2 = copy.deepcopy(base)
    n2["receipt"]["observed_at"] = "2026-12-06T19:59:59+00:00"
    assert any("FCHEM-GYM-PRESEAL-INGEST" in e for e in validate_bundle(n2, reg))
    # Neg 3a: sigma == 0
    n3a = copy.deepcopy(base)
    n3a["seal"]["noise_model"]["channels"][0]["sigma_abs"] = 0.0
    assert any("FCHEM-GYM-PSEUDOREPLICATION" in e for e in validate_bundle(n3a, reg))
    # Neg 3b: duplicate lot marked independent (pseudoreplication)
    n3b = copy.deepcopy(base)
    n3b["seal"]["noise_model"]["replicate_blocks"][1]["specimen_lot_id"] = "lot-L2-A"
    assert any("FCHEM-GYM-PSEUDOREPLICATION" in e for e in validate_bundle(n3b, reg))
    # Neg 4: missing NULL-0 baseline
    n4 = copy.deepcopy(base)
    n4["seal"]["null_baselines"] = ["NULL-1"]
    assert any("FCHEM-GYM-NULL-MISSING" in e for e in validate_bundle(n4, reg))
    # Neg 5: missing stopping_rule
    n5 = copy.deepcopy(base)
    del n5["seal"]["stopping_rule"]
    assert any("FCHEM-GYM-NO-PREANALYSIS" in e for e in validate_bundle(n5, reg))
    print("PASS planted negatives (7/7 rejected: singleton, prior_sum=1.15, PRESEAL-INGEST, sigma==0, pseudoreplication, NULL-MISSING, NO-PREANALYSIS)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
