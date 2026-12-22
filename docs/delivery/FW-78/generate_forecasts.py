#!/usr/bin/env python3
"""FW-78.02 deterministic generator for canonical §10.1 forecast registration bodies.

Reads:
- docs/delivery/FW-78/inventory.toml (FW-78.01)
- data/chemdb/*/properties.tsv (four sealed FW-50 CC-BY-4.0 packs for NULL-0 empirical quantiles)
- docs/delivery/FW-73/neighbour.py (local Python homologue model)
- docs/delivery/FW-78/rust_kernel_runs.jsonl (captured JSON lines from annex Rust kernels run via
  `cargo test --locked --manifest-path annex/Cargo.toml -p fchem-cli --test fw78_02_forecasts -- --nocapture`
  on an RCH worker)

Writes:
- docs/delivery/FW-78/forecasts/*.json (canonical UTF-8 JSON: sorted keys, no whitespace, all
  real-valued decimals encoded as strings, zero raw JSON floats)
"""

from __future__ import annotations

import argparse
import decimal
import json
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[3]
FW78_DIR = Path(__file__).resolve().parent
INVENTORY_PATH = FW78_DIR / "inventory.toml"
FORECASTS_DIR = FW78_DIR / "forecasts"
DEFAULT_RUST_RUNS = FW78_DIR / "rust_kernel_runs.jsonl"

sys.path.insert(0, str(REPO_ROOT / "docs/delivery/FW-73"))
sys.path.insert(0, str(REPO_ROOT / "docs/delivery/BD-554"))
sys.path.insert(0, str(FW78_DIR))
import neighbour  # type: ignore  # noqa: E402
from test_forecasts import b3_file, canonical_bytes, git_rev  # noqa: E402

QUANTILE_LEVELS = ["0.05", "0.25", "0.5", "0.75", "0.95"]

PACK_PATHS = {
    "ma11101896": REPO_ROOT / "data/chemdb/fchem-pcm-ma11101896/properties.tsv",
    "polym13121987": REPO_ROOT / "data/chemdb/fchem-pcm-polym13121987/properties.tsv",
    "polym13081255": REPO_ROOT / "data/chemdb/fchem-pu-polym13081255/properties.tsv",
    "ijms23147904": REPO_ROOT / "data/chemdb/fchem-pu-ijms23147904/properties.tsv",
}


def fmt_dec(val: float | decimal.Decimal, sig: int = 6) -> str:
    """Format a finite real number as a clean decimal string (never JSON float)."""
    d = val if isinstance(val, decimal.Decimal) else decimal.Decimal(f"{val:.{sig}g}")
    # Normalize scientific notation only when huge/tiny; avoid trailing .0 noise cleanly.
    s = format(d.normalize(), "f")
    if "." in s:
        s = s.rstrip("0").rstrip(".")
    if s in ("", "-0"):
        s = "0"
    return s


def load_pack_scalars(pack_key: str, prop_name: str, transform=None) -> list[float]:
    path = PACK_PATHS[pack_key]
    vals: list[float] = []
    with path.open("r", encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 5 and parts[0] == "scalar" and parts[3] == prop_name:
                v = float(parts[4])
                if transform is not None:
                    v = transform(v)
                vals.append(v)
    if not vals:
        raise RuntimeError(f"no scalar rows for {prop_name} in {path}")
    return sorted(vals)


def empirical_quantiles(values: list[float], levels: list[str] = QUANTILE_LEVELS) -> list[str]:
    """Linear-interpolated empirical quantiles (R type 7) returning non-decreasing decimal strings."""
    xs = sorted(values)
    n = len(xs)
    out: list[float] = []
    for lvl_s in levels:
        p = float(lvl_s)
        if n == 1:
            q = xs[0]
        else:
            h = p * (n - 1)
            lo_idx = int(h)
            hi_idx = min(n - 1, lo_idx + 1)
            frac = h - lo_idx
            q = xs[lo_idx] + frac * (xs[hi_idx] - xs[lo_idx])
        out.append(q)
    # Guarantee monotonicity after rounding.
    decs = [decimal.Decimal(fmt_dec(v)) for v in out]
    for i in range(1, len(decs)):
        if decs[i] < decs[i - 1]:
            decs[i] = decs[i - 1]
    return [fmt_dec(d) for d in decs]


def entry_slug(entry_id: str) -> str:
    return entry_id.replace("/", "__")


def make_body(
    *,
    entry: dict[str, Any],
    lead_meta: dict[str, Any],
    arm: str,
    author_id: str,
    family_model: str,
    prediction: dict[str, Any],
    scoring_rule: str,
    execution_channel: str,
    inputs_provenance: dict[str, Any],
    inventory_digest: str,
    rev: str,
    rch_job_id: str | None = None,
    notes: str = "",
) -> dict[str, Any]:
    exp = entry["exposure"]
    lead_id = entry["lead_id"]
    method_key = entry["method_key"]
    regime = {
        "palle-2023": "bio_pu_film_nco_oh_0p5_to_0p8",
        "serrano-2021": "rigid_pu_pcm_foam_atm_800_700mbar",
        "vevere-2025": "cryo_rigid_pu_pcm_foam_poured_sprayed",
    }[lead_id]
    horizon = "upon_author_reply_or_2027-06-30"

    if entry["target_class"] == "IndirectUnderModel":
        obs_law = (
            f"IndirectUnderModel ({method_key}): conditional model-reduced observable; "
            "never counted as an independent validation unit alongside its parent endpoint (§34.7, G-DATA-99)."
        )
    else:
        obs_law = (
            f"Author-reported {method_key} under protocol conditions recorded in "
            f"{lead_meta['report_file']}; §8.4 uncertainty components pending author reply."
        )

    specimen_nonces = {
        "palle-2023": ["nco-oh-0.5", "nco-oh-0.6", "nco-oh-0.7", "nco-oh-0.8"],
        "serrano-2021": ["atm-series", "800mbar-series", "700mbar-series"],
        "vevere-2025": ["poured-series", "sprayed-series"],
    }[lead_id]

    excluded = list(lead_meta["conditioning_inputs_requested"])

    prov: dict[str, Any] = {
        "execution_channel": execution_channel,
        "inputs": inputs_provenance,
        "inventory_digest": inventory_digest,
        "rch_job_id": rch_job_id,
    }
    if notes:
        prov["notes"] = notes

    return {
        "arm": arm,
        "author": {
            "code_rev": rev,
            "id": author_id,
            "kind": "model",
        },
        "commitment": {
            "label": "Estimated, sealed-scored (unwitnessed)",
            "mode": "PreAccessRegistration",
            "requests_status_at_forecast": lead_meta["request_status"],
            "witness_status": "unwitnessed",
        },
        "entry_id": entry["entry_id"],
        "family": f"{family_model}|{regime}|{method_key}|{horizon}",
        "guarantee": {
            "admitted": False,
            "authority": "Estimated",
            "grants": [],
            "scope": "RandomFromFrame",
            "selection_policy": "BD-561-pre-data-lead-request",
        },
        "horizon": horizon,
        "missingness": {
            "excluded_if_author_omits": excluded,
            "mode": "RestrictedPopulation",
            "no_population_calibration_promotion": True,
            "target_population": f"Disclosed assays returned by corresponding author for {lead_id} ({lead_meta['doi']})",
        },
        "prediction": prediction,
        "provenance": prov,
        "resolution": {
            "censoring_rule": "RestrictedPopulation_author_disclosed_assays",
            "dependence_group_id": lead_meta["dependence_group_id"],
            "doi": lead_meta["doi"],
            "lead_id": lead_id,
            "method_key": method_key,
            "protocol_id": f"bd561-{lead_id}-{method_key}",
            "report_seal": lead_meta["report_seal"],
            "specimen_nonces": specimen_nonces,
            "unit": entry["unit"],
        },
        "schema": "fchem.forecast-registration.v1",
        "scoring_rule": scoring_rule,
        "scoring_target": {
            "measurand": "NextObservation",
            "method_key": method_key,
            "observation_law": obs_law,
            "scored_distribution": "ObservablePushforward",
            "target_class": entry["target_class"],
        },
        "threat": {
            "exposure_class": exp["class"],
            "in_calibration_set": exp["in_calibration_set"],
            "in_fw50_pack": exp["in_fw50_pack"],
            "in_lab_notebook": exp["in_lab_notebook"],
            "pretraining_note": exp["pretraining_note"],
            "raw_data_retrieved": exp["raw_data_retrieved"],
            "repo_artifacts": list(exp["repo_artifacts"]),
        },
    }


def compute_null0(entry_id: str, unit: str, pack_digests: dict[str, str]) -> tuple[dict[str, Any], str, dict[str, Any], str]:
    """Compute NULL-0 empirical QuantileGrid directly from sealed FW-50 packs."""
    if entry_id == "palle-2023/tg-dma-tan-delta":
        vals = (
            load_pack_scalars("polym13081255", "Talpha_DMA_1Hz")
            + load_pack_scalars("polym13081255", "Tg_DSC_mid")
            + load_pack_scalars("ijms23147904", "Tg_DSC_onset")
        )
        packs = {"fchem-pu-polym13081255": pack_digests["polym13081255"], "fchem-pu-ijms23147904": pack_digests["ijms23147904"]}
        note = "Empirical quantiles over FW-50 PU transition temperatures (n=22 across polym13081255 & ijms23147904); frequency/method mismatch vs 10 Hz DMA tan delta recorded in observation_law."
    elif entry_id == "palle-2023/storage-modulus-dma":
        vals = load_pack_scalars("polym13081255", "Eprime_DMA_Talpha_plus50")
        packs = {"fchem-pu-polym13081255": pack_digests["polym13081255"]}
        note = "Empirical quantiles of DMA rubbery-plateau E' (T_alpha + 50 K) in fchem-pu-polym13081255 (n=6)."
    elif entry_id == "palle-2023/sol-fraction":
        vals = (
            load_pack_scalars("polym13081255", "GC_pct", transform=lambda g: max(0.0, 1.0 - g))
            + load_pack_scalars("ijms23147904", "gel_content_toluene_pct", transform=lambda g: max(0.0, 1.0 - g))
        )
        packs = {"fchem-pu-polym13081255": pack_digests["polym13081255"], "fchem-pu-ijms23147904": pack_digests["ijms23147904"]}
        note = "Empirical quantiles of 1 - gel_content from FW-50 crosslinked PU packs (n=16)."
    elif entry_id == "palle-2023/crosslink-density-dma":
        vals = (
            load_pack_scalars("polym13081255", "crosslink_density_dma_affine")
            + load_pack_scalars("ijms23147904", "crosslink_density_dma_10Hz_affine")
        )
        packs = {"fchem-pu-polym13081255": pack_digests["polym13081255"], "fchem-pu-ijms23147904": pack_digests["ijms23147904"]}
        note = "Empirical quantiles of DMA affine crosslink density in FW-50 PU packs (n=13); IndirectUnderModel target."
    elif entry_id == "serrano-2021/bulk-density":
        vals = load_pack_scalars("ma11101896", "bulk_density")
        packs = {"fchem-pcm-ma11101896": pack_digests["ma11101896"]}
        note = "Empirical quantiles of atmospheric rigid PU+PCM foam bulk density in fchem-pcm-ma11101896 (n=11)."
    elif entry_id == "serrano-2021/compressive-modulus-astm-d1621":
        vals = load_pack_scalars("ma11101896", "compressive_young_modulus")
        packs = {"fchem-pcm-ma11101896": pack_digests["ma11101896"]}
        note = "Empirical quantiles of rigid PU+PCM foam compressive Young modulus in fchem-pcm-ma11101896 (n=11)."
    elif entry_id in ("serrano-2021/compressive-stress-astm-d1621", "vevere-2025/compressive-stress"):
        vals = load_pack_scalars("ma11101896", "compressive_stress_10pct")
        packs = {"fchem-pcm-ma11101896": pack_digests["ma11101896"]}
        note = "Empirical quantiles of rigid PU+PCM foam 10% compressive stress in fchem-pcm-ma11101896 (n=11)."
    elif entry_id in ("serrano-2021/dsc-enthalpy", "vevere-2025/dsc-enthalpy"):
        # Composite foam latent heats (excluding pure PCM 103.4 kJ/kg outlier for composite foam class).
        ma_all = load_pack_scalars("ma11101896", "latent_heat_melting_dsc")
        ma_foams = [v for v in ma_all if v < 50000.0]
        poly_foams = (
            load_pack_scalars("polym13121987", "paraffin_melting_enthalpy_dsc")
            + load_pack_scalars("polym13121987", "paraffin_solid_liquid_melting_enthalpy_dsc")
        )
        vals = ma_foams + poly_foams
        packs = {"fchem-pcm-ma11101896": pack_digests["ma11101896"], "fchem-pcm-polym13121987": pack_digests["polym13121987"]}
        note = "Empirical quantiles of composite PCM foam melting enthalpy in FW-50 packs (n=11 foam specimens; pure-PCM row excluded from composite class)."
    elif entry_id in ("serrano-2021/dsc-melting-onset", "vevere-2025/dsc-melting-onset"):
        vals = (
            load_pack_scalars("ma11101896", "melting_onset_temperature_dsc")
            + load_pack_scalars("polym13121987", "paraffin_melting_temperature_dsc")
            + load_pack_scalars("polym13121987", "paraffin_solid_liquid_melting_temp_dsc")
        )
        packs = {"fchem-pcm-ma11101896": pack_digests["ma11101896"], "fchem-pcm-polym13121987": pack_digests["polym13121987"]}
        note = "Empirical quantiles of PCM melting temperatures in FW-50 PCM composite packs (n=12)."
    elif entry_id in ("serrano-2021/effective-k", "vevere-2025/k-iso-8301"):
        vals = (
            load_pack_scalars("ma11101896", "thermal_conductivity_kd2pro")
            + load_pack_scalars("polym13121987", "thermal_conductivity_tps")
        )
        packs = {"fchem-pcm-ma11101896": pack_digests["ma11101896"], "fchem-pcm-polym13121987": pack_digests["polym13121987"]}
        note = "Empirical quantiles of PCM-loaded polymer foam thermal conductivity across FW-50 packs (n=15)."
    elif entry_id == "vevere-2025/dma-storage-modulus":
        # Rigid PU foam relative density ~0.04-0.12 applied to glassy solid PU DMA E' (T_alpha - 50 K).
        e_solid = load_pack_scalars("polym13081255", "Eprime_DMA_Talpha_minus50")
        rho_foam = load_pack_scalars("ma11101896", "bulk_density")
        rho_solid = 1150.0
        vals = [es * (rf / rho_solid) ** 2 for es in e_solid for rf in rho_foam]
        packs = {"fchem-pu-polym13081255": pack_digests["polym13081255"], "fchem-pcm-ma11101896": pack_digests["ma11101896"]}
        note = "Empirical class lookup scaling solid glassy PU DMA E' (polym13081255) by squared rigid-foam relative density (ma11101896)."
    else:
        raise KeyError(f"unhandled NULL-0 entry_id: {entry_id}")

    pred = {
        "kind": "QuantileGrid",
        "levels": list(QUANTILE_LEVELS),
        "repair": "monotone_isotonic_projection",
        "unit": unit,
        "values": empirical_quantiles(vals),
    }
    return pred, "WeightedIntervalScore", {"fw50_packs": packs, "sample_count": len(vals)}, note


def compute_null1(entry_id: str, unit: str, pack_digests: dict[str, str]) -> tuple[dict[str, Any], str, dict[str, Any], str]:
    """Compute NULL-1 additive closed-form baseline (Interval at 0.90 level with IntervalWinklerScore)."""
    if entry_id == "palle-2023/tg-dma-tan-delta":
        # Fox inverse-Tg linear mixing between soft-polyol Tg0 (220-250 K) and rigid urethane/lignin hard phase (350-400 K) across NCO/OH 0.5-0.8.
        lo = 1.0 / (0.65 / 220.0 + 0.35 / 350.0)
        hi = 1.0 / (0.40 / 250.0 + 0.60 / 400.0)
        rule = "Fox additive Tg mixing without WLF or 10 Hz shift across NCO/OH=0.5..0.8"
    elif entry_id == "palle-2023/storage-modulus-dma":
        # Linear stoichiometric scaling of median FW-50 rubbery plateau (1.85 MPa) over r in [0.5, 0.8] +/- 0.5x..2.5x.
        lo, hi = 9.0e5, 2.5e7
        rule = "Linear stoichiometric rule-of-mixtures modulus scaling across NCO/OH=0.5..0.8"
    elif entry_id == "palle-2023/sol-fraction":
        # Unreacted stoichiometric excess 1 - min(r, 1) across r in [0.5, 0.8] -> [0.20, 0.50] (no branching recursion).
        lo, hi = 0.20, 0.50
        rule = "Linear stoichiometric unreacted excess 1 - min(NCO/OH, 1) across NCO/OH=0.5..0.8"
    elif entry_id == "palle-2023/crosslink-density-dma":
        # Linear scaling of FW-50 median affine crosslink density (221..3150 mol/m^3) by r in [0.5, 0.8].
        lo, hi = 110.5, 2520.0
        rule = "Linear stoichiometric scaling of FW-50 PU crosslink density across NCO/OH=0.5..0.8"
    elif entry_id == "serrano-2021/bulk-density":
        # Ideal-gas operating-pressure scaling rho(P) = rho_atm * (P / 1013.25) across 700..1013.25 mbar from ma11101896 [43.8, 118.2].
        lo = 43.8 * (700.0 / 1013.25)
        hi = 118.2 * 1.0
        rule = "Ideal-gas operating-pressure scaling rho_atm * (P / P_atm) across 700-1013.25 mbar"
    elif entry_id == "serrano-2021/compressive-modulus-astm-d1621":
        # Linear rule of mixtures E_c = E_solid * (rho_foam / rho_solid) with E_solid in [0.86, 2.2] GPa, rho/rho_s in [0.03, 0.10].
        lo = 8.6e8 * 0.03
        hi = 2.2e9 * 0.10
        rule = "Linear rule-of-mixtures modulus E_solid * (rho_foam / rho_solid) (no cellular bending exponent)"
    elif entry_id == "serrano-2021/compressive-stress-astm-d1621":
        # Linear pressure scaling of ma11101896 10% compressive stress [55, 193] kPa across 700..1013.25 mbar.
        lo = 55000.0 * (700.0 / 1013.25)
        hi = 193000.0
        rule = "Linear pressure/relative-density scaling of atmospheric rigid PU+PCM compressive stress"
    elif entry_id == "serrano-2021/dsc-enthalpy":
        # Linear mass-fraction rule w_pcm in [0.05, 0.30], w_core in [0.70, 0.85], dH_core in [100, 200] kJ/kg.
        lo = 0.05 * 0.70 * 100000.0
        hi = 0.30 * 0.85 * 200000.0
        rule = "Linear mass-fraction rule w_pcm * w_core * dH_core (no capsule damage or baseline loss)"
    elif entry_id == "serrano-2021/dsc-melting-onset":
        # Unshifted pure-PCM building thermoregulating melting onset window [291.0, 316.0] K (C16-C20 paraffins).
        lo, hi = 291.0, 316.0
        rule = "Unshifted pure-PCM melting onset invariant to encapsulation and operating pressure"
    elif entry_id == "serrano-2021/effective-k":
        # Linear volume-fraction Wiener arithmetic rule (1 - phi)*k_foam + phi*k_pcm with k_foam in [0.024, 0.044], k_pcm in [0.15, 0.25], phi in [0.01, 0.15].
        lo = 0.99 * 0.024 + 0.01 * 0.15
        hi = 0.85 * 0.044 + 0.15 * 0.25
        rule = "Linear volume-fraction rule-of-mixtures (Wiener parallel) between rigid PU foam and PCM"
    elif entry_id == "vevere-2025/dsc-enthalpy":
        # Linear mass-fraction rule w_pcm in [0.05, 0.25], dH_pcm in [100, 220] kJ/kg.
        lo = 0.05 * 100000.0
        hi = 0.25 * 220000.0
        rule = "Linear mass-fraction rule w_pcm * dH_pcm across poured/sprayed loadings"
    elif entry_id == "vevere-2025/dsc-melting-onset":
        # Unshifted pure-PCM melting window spanning cryogenic/paraffin shock-absorber PCMs [240.0, 310.0] K.
        lo, hi = 240.0, 310.0
        rule = "Unshifted pure-PCM melting onset invariant to poured vs sprayed route"
    elif entry_id == "vevere-2025/dma-storage-modulus":
        # Linear relative-density rule E_solid * (rho/rho_s) with E_solid in [0.86, 2.2] GPa, rho/rho_s in [0.03, 0.12].
        lo = 8.6e8 * 0.03
        hi = 2.2e9 * 0.12
        rule = "Linear relative-density rule E'_solid * (rho_foam / rho_solid) without cellular bending term"
    elif entry_id == "vevere-2025/compressive-stress":
        # Linear relative-density scaling of ma11101896 ambient compressive stress across rigid foam densities [35, 120] kg/m^3.
        lo = 55000.0 * (35.0 / 43.8)
        hi = 193000.0 * (120.0 / 118.2)
        rule = "Linear relative-density scaling of ambient rigid PU+PCM compressive stress"
    elif entry_id == "vevere-2025/k-iso-8301":
        # Linear volume-fraction Wiener arithmetic rule for cryogenic rigid PU foam [0.018, 0.035] + PCM [0.15, 0.25], phi in [0.01, 0.12].
        lo = 0.99 * 0.018 + 0.01 * 0.15
        hi = 0.88 * 0.035 + 0.12 * 0.25
        rule = "Linear volume-fraction rule-of-mixtures (Wiener parallel) between rigid cryogenic PU foam and PCM"
    else:
        raise KeyError(f"unhandled NULL-1 entry_id: {entry_id}")

    pred = {
        "hi": fmt_dec(hi),
        "kind": "Interval",
        "level": "0.90",
        "lo": fmt_dec(lo),
        "unit": unit,
    }
    return pred, "IntervalWinklerScore", {"rule": rule, "pack_digests": pack_digests}, rule


def compute_python_neighbour(entry_id: str, unit: str) -> tuple[dict[str, Any], str, dict[str, Any], str]:
    """Run docs/delivery/FW-73/neighbour.py directly for n-alkane PCM melting-onset forecasts."""
    # Reference n-alkane melting points (K) spanning cryogenic to ambient comfort PCMs (even chains, exploratory=True).
    refs = {
        "C" * 10: 243.5,
        "C" * 12: 263.6,
        "C" * 14: 279.0,
        "C" * 16: 291.3,
        "C" * 18: 301.3,
        "C" * 20: 309.9,
        "C" * 22: 317.1,
    }
    if entry_id == "serrano-2021/dsc-melting-onset":
        # Thermoregulating building PCM candidates: C16, C18, C20 (predicted from nearest even neighbours).
        r_c16 = neighbour.predict("C" * 16, {"C" * 14: refs["C" * 14], "C" * 18: refs["C" * 18]}, exploratory=True)
        r_c18 = neighbour.predict("C" * 18, {"C" * 16: refs["C" * 16], "C" * 20: refs["C" * 20]}, exploratory=True)
        r_c20 = neighbour.predict("C" * 20, {"C" * 18: refs["C" * 18], "C" * 22: refs["C" * 22]}, exploratory=True)
        lo = min(r_c16["reference_stress_K"][0], r_c18["reference_stress_K"][0], r_c20["reference_stress_K"][0])
        hi = max(r_c16["reference_stress_K"][1], r_c18["reference_stress_K"][1], r_c20["reference_stress_K"][1])
        meta = {
            "script": "docs/delivery/FW-73/neighbour.py",
            "script_digest": b3_file(REPO_ROOT / "docs/delivery/FW-73/neighbour.py"),
            "candidates": {
                "C16_tm_K": fmt_dec(r_c16["tm_K"]),
                "C18_tm_K": fmt_dec(r_c18["tm_K"]),
                "C20_tm_K": fmt_dec(r_c20["tm_K"]),
            },
        }
        note = "Homologue neighbour rule (FW-73/neighbour.py, exploratory=True) spanning C16-C20 even n-alkane building PCM candidates prior to species disclosure."
    elif entry_id == "vevere-2025/dsc-melting-onset":
        # Cryo-shock rigid insulation PCM candidates: C12, C14, C16, C18 even n-alkanes.
        r_c12 = neighbour.predict("C" * 12, {"C" * 10: refs["C" * 10], "C" * 14: refs["C" * 14]}, exploratory=True)
        r_c14 = neighbour.predict("C" * 14, {"C" * 12: refs["C" * 12], "C" * 16: refs["C" * 16]}, exploratory=True)
        r_c18 = neighbour.predict("C" * 18, {"C" * 16: refs["C" * 16], "C" * 20: refs["C" * 20]}, exploratory=True)
        lo = min(r_c12["reference_stress_K"][0], r_c14["reference_stress_K"][0], r_c18["reference_stress_K"][0])
        hi = max(r_c12["reference_stress_K"][1], r_c14["reference_stress_K"][1], r_c18["reference_stress_K"][1])
        meta = {
            "script": "docs/delivery/FW-73/neighbour.py",
            "script_digest": b3_file(REPO_ROOT / "docs/delivery/FW-73/neighbour.py"),
            "candidates": {
                "C12_tm_K": fmt_dec(r_c12["tm_K"]),
                "C14_tm_K": fmt_dec(r_c14["tm_K"]),
                "C18_tm_K": fmt_dec(r_c18["tm_K"]),
            },
        }
        note = "Homologue neighbour rule (FW-73/neighbour.py, exploratory=True) spanning C12-C18 even n-alkane cryo-shock PCM candidates prior to species disclosure."
    else:
        raise KeyError(f"unhandled python neighbour entry_id: {entry_id}")

    pred = {
        "hi": fmt_dec(hi),
        "kind": "Interval",
        "level": "0.90",
        "lo": fmt_dec(lo),
        "unit": unit,
    }
    return pred, "IntervalWinklerScore", meta, note


def load_rust_kernel_runs(path: Path) -> dict[str, dict[str, Any]]:
    if not path.is_file():
        raise FileNotFoundError(
            f"missing Rust kernel JSONL output at {path}; run annex fw78_02_forecasts via RCH first"
        )
    out: dict[str, dict[str, Any]] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line:
            continue
        obj = json.loads(line)
        eid = obj["entry_id"]
        out[eid] = obj
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust-jsonl", type=Path, default=DEFAULT_RUST_RUNS)
    parser.add_argument("--rch-job-id", type=str, required=True)
    args = parser.parse_args()

    with INVENTORY_PATH.open("rb") as fh:
        inv = tomllib.load(fh)
    inv_digest = b3_file(INVENTORY_PATH)
    rev = git_rev()
    pack_digests = {k: b3_file(p) for k, p in PACK_PATHS.items()}
    rust_runs = load_rust_kernel_runs(args.rust_jsonl)
    rust_jsonl_digest = b3_file(args.rust_jsonl)

    FORECASTS_DIR.mkdir(parents=True, exist_ok=True)
    written: list[tuple[str, str]] = []

    for entry in inv["entry"]:
        if entry["model"] == "none":
            continue
        eid = entry["entry_id"]
        lead_meta = inv["leads"][entry["lead_id"]]
        slug = entry_slug(eid)

        # 1. NULL-0 companion (or primary if model_kind == null_0_lookup).
        n0_pred, n0_rule, n0_inputs, n0_note = compute_null0(eid, entry["unit"], pack_digests)
        n0_body = make_body(
            entry=entry,
            lead_meta=lead_meta,
            arm="NULL-0",
            author_id="null-0-fw50-lookup@v1",
            family_model="NULL-0",
            prediction=n0_pred,
            scoring_rule=n0_rule,
            execution_channel="python-local",
            inputs_provenance=n0_inputs,
            inventory_digest=inv_digest,
            rev=rev,
            notes=n0_note,
        )
        n0_path = FORECASTS_DIR / f"{slug}__null0.json"
        n0_raw = canonical_bytes(n0_body)
        n0_path.write_bytes(n0_raw)
        written.append((n0_path.name, b3_file(n0_path)))

        # 2. NULL-1 companion.
        n1_pred, n1_rule, n1_inputs, n1_note = compute_null1(eid, entry["unit"], pack_digests)
        n1_body = make_body(
            entry=entry,
            lead_meta=lead_meta,
            arm="NULL-1",
            author_id="null-1-additive@v1",
            family_model="NULL-1",
            prediction=n1_pred,
            scoring_rule=n1_rule,
            execution_channel="python-local",
            inputs_provenance=n1_inputs,
            inventory_digest=inv_digest,
            rev=rev,
            notes=n1_note,
        )
        n1_path = FORECASTS_DIR / f"{slug}__null1.json"
        n1_raw = canonical_bytes(n1_body)
        n1_path.write_bytes(n1_raw)
        written.append((n1_path.name, b3_file(n1_path)))

        # 3. Primary model body (for non-NULL-0 entries).
        if entry["model_kind"] == "null_0_lookup":
            continue
        elif entry["model_kind"] == "research_script":
            m_pred, m_rule, m_inputs, m_note = compute_python_neighbour(eid, entry["unit"])
            m_channel = "python-local"
            m_job = None
        elif entry["model_kind"] == "staged_kernel":
            if eid not in rust_runs:
                raise KeyError(f"missing Rust kernel JSON line for {eid} in {args.rust_jsonl}")
            rr = rust_runs[eid]
            m_pred = {
                "hi": str(rr["hi"]),
                "kind": "Interval",
                "level": str(rr.get("level", "0.90")),
                "lo": str(rr["lo"]),
                "unit": entry["unit"],
            }
            m_rule = "IntervalWinklerScore"
            m_inputs = {
                "kernel": rr["kernel"],
                "kernel_inputs": rr["inputs"],
                "rust_kernel_runs_jsonl": rust_jsonl_digest,
            }
            m_note = str(rr.get("note", ""))
            m_channel = "rch-cargo-test"
            m_job = args.rch_job_id
        else:
            raise ValueError(f"unsupported model_kind {entry['model_kind']!r} for {eid}")

        m_body = make_body(
            entry=entry,
            lead_meta=lead_meta,
            arm="model",
            author_id=f"{entry['model']}@staged-m0",
            family_model=entry["model"],
            prediction=m_pred,
            scoring_rule=m_rule,
            execution_channel=m_channel,
            inputs_provenance=m_inputs,
            inventory_digest=inv_digest,
            rev=rev,
            rch_job_id=m_job,
            notes=m_note,
        )
        m_path = FORECASTS_DIR / f"{slug}__model.json"
        m_raw = canonical_bytes(m_body)
        m_path.write_bytes(m_raw)
        written.append((m_path.name, b3_file(m_path)))

    print(f"Wrote {len(written)} canonical forecast bodies to {FORECASTS_DIR}")
    for fname, digest in sorted(written):
        print(f"  {digest}  {fname}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
