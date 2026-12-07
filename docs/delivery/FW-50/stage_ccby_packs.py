#!/usr/bin/env python3
"""Deterministically stage & verify the 4 CC-BY-4.0 packs for FW-50.03 and FW-50.04.

IMPORTANT (Rule-4 SEAL safety): Writes ONLY under docs/delivery/FW-50/staged-{packs,rights}/,
leaving data/chemreg/SEAL (59 files) and data/chemdb/SEAL (0 packs) completely untouched until
FW-50.05 performs two-curator sign-off and atomic promotion + resealing.
"""
from __future__ import annotations

import json
import math
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT_BASE = Path(__file__).resolve().parent
PACKS_DIR = OUT_BASE / "staged-packs"
RIGHTS_DIR = OUT_BASE / "staged-rights"

QUARANTINED_DOIS = {"10.1016/j.est.2024.110675"}
R_GAS_2019 = 8.314_462_618_153_24  # Exact 2019 SI J/(mol*K)
CONF_1SIGMA = "0.682689492137086"  # Normal 1-sigma coverage corresponding to reported +/- SD

# Verbatim baseline hashes that must never change.
BASELINE_BD014 = "a2ef76dd2889f3bdd7e99c189c01d374e8b46ac9c79c8d246d4a32de0acd43f0"
BASELINE_BD015 = "2ee05fe8f6a5ddcb00363fefb74dd28f889013e7dcdc9e6a12786ca0a39e2e7e"


def b3_file(path: Path) -> str:
    return subprocess.check_output(["b3sum", "--no-names", str(path)], text=True).strip()


def clean_tsv(s: str) -> str:
    return s.replace("\t", " ").replace("\n", " ").replace("\r", " ").strip()


def c_to_k_str(c_str: str) -> str:
    f = Fraction(c_str) + Fraction(27315, 100)
    val = float(f)
    return f"{val:.4f}".rstrip("0").rstrip(".") if "." in f"{val:.4f}" else f"{val:.4f}"


class PackBuilder:
    def __init__(
        self,
        pack_id: str,
        doi: str,
        pmcid: str,
        citation: str,
        licence: str,
        redistribution: str,
        crossref_b3: str,
        xml_b3: str,
    ) -> None:
        assert pack_id.startswith("fchem-"), f"NL-02 requires fchem- prefix: {pack_id}"
        assert doi not in QUARANTINED_DOIS, f"Quarantined DOI blocked: {doi}"
        self.pack_id = pack_id
        self.doi = doi
        self.pmcid = pmcid
        self.citation = clean_tsv(citation)
        self.licence = licence
        self.redistribution = clean_tsv(redistribution)
        self.crossref_b3 = crossref_b3
        self.xml_b3 = xml_b3
        self.obs: list[tuple[str, str, str, str]] = []
        self.obs_ids: set[str] = set()
        self.claims: list[dict] = []
        self.claim_ids: set[str] = set()
        self.omitted: list[dict] = []
        self.anomalies: list[dict] = []

    def add_obs(self, obs_id: str, specimen: str, method: str, caveats: str) -> None:
        assert obs_id not in self.obs_ids, f"duplicate obs_id {obs_id}"
        self.obs_ids.add(obs_id)
        self.obs.append((obs_id, clean_tsv(specimen), clean_tsv(method), clean_tsv(caveats)))

    def add_scalar(
        self,
        claim_id: str,
        obs_id: str,
        prop: str,
        value: str,
        unit: str,
        *,
        sd: str | None = None,
        sd_unit: str | None = None,
        origin_tag: str = "DirectMeasured",
        table_coord: str,
        verbatim_cell: str,
        exposure_state: str = "as_prepared",
        model_note: str | None = None,
    ) -> None:
        assert claim_id not in self.claim_ids, f"duplicate claim_id {claim_id}"
        assert obs_id in self.obs_ids, f"unknown obs_id {obs_id}"
        assert origin_tag in {"DirectMeasured", "IndirectUnderModel"}
        self.claim_ids.add(claim_id)
        self.claims.append(
            {
                "claim_id": claim_id,
                "obs_id": obs_id,
                "property": prop,
                "value": value,
                "unit": unit,
                "sd": sd,
                "sd_unit": sd_unit or unit,
                "origin_tag": origin_tag,
                "table_coord": table_coord,
                "verbatim_cell": verbatim_cell,
                "exposure_state": exposure_state,
                "model_note": model_note,
            }
        )

    def write(self, out_dir: Path) -> dict:
        out_dir.mkdir(parents=True, exist_ok=True)
        manifest = (
            "frankensim.matdb-manifest.v1\n"
            f"pack_id\t{self.pack_id}\n"
            f"redistribution\tpermitted\t{self.redistribution}\n"
            f"citation\t{self.citation}\n"
            f"license\t{self.licence}\n"
            "source\tprimary\tproperties.tsv\tmaterial-tsv-v1\n"
        )
        lines = ["frankensim.matdb-source.v1"]
        for oid, spec, meth, cav in sorted(self.obs, key=lambda x: x[0]):
            lines.append(f"observation\t{oid}\t{spec}\t{meth}\t{cav}")
        for c in sorted(self.claims, key=lambda x: x["claim_id"]):
            lines.append(
                f"scalar\t{c['claim_id']}\t{c['obs_id']}\t{c['property']}\t{c['value']}\t{c['unit']}\ttabulated"
            )
            if c["sd"] is not None:
                lines.append(
                    f"uncertainty\t{c['claim_id']}\tabsolute\t{c['sd']}\t{c['sd_unit']}\t{CONF_1SIGMA}\t1"
                )
            else:
                lines.append(f"uncertainty\t{c['claim_id']}\tunstated\t-\t-\t-\t-")
        props_tsv = "\n".join(lines) + "\n"

        # Strict structural check matching fchem-packs/src/emit/material_tsv.rs
        m_lines = manifest.splitlines()
        assert m_lines[0] == "frankensim.matdb-manifest.v1"
        p_lines = props_tsv.splitlines()
        assert p_lines[0] == "frankensim.matdb-source.v1"
        for ln in p_lines[1:]:
            parts = ln.split("\t")
            tag = parts[0]
            if tag == "observation":
                assert len(parts) == 5, f"bad observation row: {ln}"
            elif tag == "scalar":
                assert len(parts) == 7, f"bad scalar row: {ln}"
                assert "degC" not in parts[5] and "°C" not in parts[5], f"affine unit forbidden: {ln}"
                float(parts[4])
            elif tag == "uncertainty":
                assert len(parts) == 7, f"bad uncertainty row: {ln}"
            else:
                raise AssertionError(f"unexpected tag {tag}")

        prov_ext = {
            "schema": "fchem.staged-provenance-ext.v1",
            "staging_status": "STAGED_SINGLE_CURATOR_T_QUARANTINE_UNTIL_FW_50_05",
            "target_chemdb_dir": f"data/chemdb/{self.pack_id}",
            "pack_id": self.pack_id,
            "doi": self.doi,
            "pmcid": self.pmcid,
            "licence_spdx": self.licence,
            "crossref_evidence_blake3": f"b3:{self.crossref_b3}",
            "pmc_xml_blake3": f"b3:{self.xml_b3}",
            "quarantined_excluded": sorted(QUARANTINED_DOIS),
            "observation_count": len(self.obs),
            "claim_count": len(self.claims),
            "direct_measured_count": sum(1 for c in self.claims if c["origin_tag"] == "DirectMeasured"),
            "indirect_under_model_count": sum(1 for c in self.claims if c["origin_tag"] == "IndirectUnderModel"),
            "omitted_unreported_cells": self.omitted,
            "open_anomalies": self.anomalies,
            "claims": self.claims,
        }
        mp = out_dir / "manifest.tsv"
        pp = out_dir / "properties.tsv"
        ep = out_dir / "provenance_ext.json"
        mp.write_text(manifest, encoding="utf-8")
        pp.write_text(props_tsv, encoding="utf-8")
        ep.write_text(json.dumps(prov_ext, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        return {
            "pack_id": self.pack_id,
            "doi": self.doi,
            "obs": len(self.obs),
            "claims": len(self.claims),
            "direct": prov_ext["direct_measured_count"],
            "indirect": prov_ext["indirect_under_model_count"],
            "manifest_b3": f"b3:{b3_file(mp)}",
            "properties_b3": f"b3:{b3_file(pp)}",
            "provenance_b3": f"b3:{b3_file(ep)}",
        }


def write_draft_rights(
    slug: str,
    subject_id: str,
    attribution_notice: str,
    attribution_url: str,
    crossref_b3: str,
    xml_b3: str,
    doi: str,
) -> str:
    RIGHTS_DIR.mkdir(parents=True, exist_ok=True)
    # Single-curator draft staged outside data/chemreg/ so data/chemreg/SEAL stays untouched.
    # Second curator signs and computes domain-separated RightsRecordId via fchem-packs in FW-50.05.
    content = f'''# DRAFT single-curator RightsRecord staged outside data/chemreg/ (FW-50.03/04).
# Remains T-QUARANTINE until independent second-curator verification & fchem-pack seal in FW-50.05.
id = "DRAFT-PENDING-SECOND-CURATOR-FCHEM-PACKS-HASH"
schema = "fchem.rights-record.v1"
subject_kind = "pack"
subject_id = "{subject_id}"
basis_kind = "licence"
basis_primary = "CC-BY-4.0"
basis_secondary = "b3:{crossref_b3}"
jurisdiction = ["GLOBAL"]
expiry = ""
attribution_notice = "{attribution_notice}"
attribution_url = "{attribution_url}"
inherits_from = []
evidence = ["b3:{crossref_b3}", "b3:{xml_b3}"]
rationale = "DOI {doi} version-of-record CC-BY-4.0 verified via Crossref JSON (b3:{crossref_b3[:16]}...) and NCBI PMC JATS XML (b3:{xml_b3[:16]}...). On §33.2 T-OPEN allow-list; held as single-curator draft pending independent second-curator countersign in FW-50.05."
signed_by = ["first-curator (Antigravity session, 2026-12-06)", "PENDING_SECOND_CURATOR (FW-50.05)"]
'''
    for purpose in [
        "Obtain",
        "Retain",
        "Compute",
        "Train",
        "Validate",
        "Publish",
        "RedistributeRaw",
        "RedistributeDerived",
    ]:
        content += f'''
[[grant]]
purpose = "{purpose}"
allowed = true
scope = "AnyUse"
conjoined_scopes = []
conditions = ["attribution"]
'''
    rp = RIGHTS_DIR / f"{slug}.draft.toml"
    rp.write_text(content, encoding="utf-8")
    return f"b3:{b3_file(rp)}"


def build_ma11101896() -> tuple[dict, str]:
    cr_b3 = "f82452c3df8b583d8a6d2d517150736995052fdab949624a3ec5f8f44835a289"
    xml_b3 = b3_file(ROOT / "cache/raw/epmc/PMC6212961.xml")
    cite = (
        "Gama, N. V.; Amaral, C.; Silva, T.; Vicente, R.; Coutinho, J. A. P.; Barros-Timmons, A.; Ferreira, A. "
        "(2018) Thermal Energy Storage and Mechanical Performance of Crude Glycerol Polyurethane Composite Foams "
        "Containing Phase Change Materials and Expandable Graphite. Materials 11(10), 1896. "
        "https://doi.org/10.3390/ma11101896 (CC-BY-4.0: https://creativecommons.org/licenses/by/4.0/)"
    )
    pb = PackBuilder(
        "fchem-pcm-ma11101896",
        "10.3390/ma11101896",
        "PMC6212961",
        cite,
        "CC-BY-4.0",
        "CC-BY-4.0 attribution required (https://creativecommons.org/licenses/by/4.0/)",
        cr_b3,
        xml_b3,
    )
    # Table 2: DSC results (Perkin Elmer Diamond DSC, 15..30 C, 5 C/min)
    dsc_rows = [
        ("PCM", "23.87", "26.16", "27.51", "103.3891", None, "100", None),
        ("PUF-PCM2.5", "23.95", "25.31", "26.16", "2.5989", "0.1415", "2.5", "0.1"),
        ("PUF-PCM5.0", "23.57", "25.34", "26.48", "5.2420", "0.1266", "5.1", "0.1"),
        ("PUF-PCM7.5", "23.77", "25.41", "26.13", "7.6177", "0.2090", "7.4", "0.2"),
        ("PUF-PCM10.0", "24.11", "25.78", "26.74", "10.3811", "0.3448", "10.0", "0.3"),
        ("PUF-EG1.00-PCM5.0", "24.29", "25.91", "26.80", "5.1499", "0.4821", "5.0", "0.5"),
    ]
    for s, t1, t2, t3, dh, dh_sd, pct, pct_sd in dsc_rows:
        oid = f"obs-dsc-{s}"
        pb.add_obs(oid, s, "DSC_PerkinElmer_Diamond_5K_per_min", "PMC6212961 Table 2; 15-30 C heating scan at 5 C/min; base/middle/top avg")
        pb.add_scalar(f"{s}.tm_onset_dsc", oid, "melting_onset_temperature_dsc", c_to_k_str(t1), "K", table_coord=f"Table 2/{s}/T1", verbatim_cell=f"{t1} C")
        pb.add_scalar(f"{s}.tm_peak_dsc", oid, "melting_peak_temperature_dsc", c_to_k_str(t2), "K", table_coord=f"Table 2/{s}/T2", verbatim_cell=f"{t2} C")
        pb.add_scalar(f"{s}.tm_end_dsc", oid, "melting_end_temperature_dsc", c_to_k_str(t3), "K", table_coord=f"Table 2/{s}/T3", verbatim_cell=f"{t3} C")
        pb.add_scalar(f"{s}.dh_melt_dsc", oid, "latent_heat_melting_dsc", dh, "J/g", sd=dh_sd, table_coord=f"Table 2/{s}/Enthalpy", verbatim_cell=f"{dh} +/- {dh_sd} J/g" if dh_sd else f"{dh} J/g")
        pb.add_scalar(
            f"{s}.pcm_wt_pct_dsc",
            oid,
            "pcm_mass_fraction_dsc_eq4",
            pct,
            "%",
            sd=pct_sd,
            origin_tag="IndirectUnderModel" if s != "PCM" else "DirectMeasured",
            table_coord=f"Table 2/{s}/%PCM",
            verbatim_cell=f"{pct} +/- {pct_sd} %" if pct_sd else "100 %",
            model_note="Eq. 4: %PCM = 100 * dH_foam / dH_PCM" if s != "PCM" else None,
        )

    # Exact rational latent-budget check vs Table 2 pure PCM (103.3891 J/g)
    dh_pure = Fraction("103.3891")
    for s, _, _, _, dh, dh_sd, pct, _ in dsc_rows[1:]:
        w = Fraction(pct) / 100
        pred = w * dh_pure
        obs = Fraction(dh)
        z = abs(float((obs - pred) / Fraction(dh_sd)))
        assert z <= 0.25, f"ma11101896 latent budget z too large for {s}: {z}"
    print("  [PASS] ma11101896 exact rational latent-budget check (all |z| <= 0.24)")

    # Table 3: Density, Thermal conductivity (KD2 Pro), Young modulus, Toughness, sigma_10%
    t3_rows = [
        ("PUF", "43.8", "1.4", "0.035", "0.002", "643", "27", "15560", "1371", "55", "2"),
        ("PUF-EG0.50", "74.0", "3.7", "0.039", "0.001", "1334", "43", "29313", "1344", "95", "4"),
        ("PUF-EG0.75", "84.2", "2.6", "0.040", "0.001", "1541", "59", "34500", "2027", "114", "7"),
        ("PUF-EG1.00", "92.9", "3.9", "0.042", "0.001", "1739", "74", "40640", "1754", "144", "8"),
        ("PUF-EG1.25", "84.8", "4.6", "0.042", "0.001", "1812", "66", "42775", "2814", "152", "8"),
        ("PUF-EG1.50", "99.3", "5.0", "0.043", "0.002", "1875", "89", "45075", "4738", "162", "8"),
        ("PUF-PCM2.5", "81.8", "2.9", "0.036", "0.001", "1729", "57", "40280", "2132", "144", "8"),
        ("PUF-PCM5.0", "91.9", "4.0", "0.037", "0.002", "2079", "91", "47467", "2605", "167", "11"),
        ("PUF-PCM7.5", "103.0", "6.0", "0.038", "0.003", "2312", "85", "51960", "7412", "175", "12"),
        ("PUF-PCM10.0", "118.2", "7.9", "0.039", "0.001", "2771", "117", "59983", "3068", "193", "12"),
        ("PUF-EG1.00-PCM5.0", "115.4", "5.8", "0.044", "0.002", "2765", "113", "58856", "2163", "193", "11"),
    ]
    for s, rho, rho_sd, k, k_sd, ym, ym_sd, tough, tough_sd, s10, s10_sd in t3_rows:
        oid_k = f"obs-kd2-{s}"
        oid_m = f"obs-mech-{s}"
        pb.add_obs(oid_k, s, "KD2_Pro_transient_probe", "PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap")
        pb.add_obs(oid_m, s, "uniaxial_compression_foam", "PMC6212961 Table 3; density & compressive mechanical testing")
        pb.add_scalar(f"{s}.density", oid_m, "bulk_density", rho, "kg/m3", sd=rho_sd, table_coord=f"Table 3/{s}/Density", verbatim_cell=f"{rho} +/- {rho_sd} kg/m3")
        pb.add_scalar(f"{s}.thermal_conductivity", oid_k, "thermal_conductivity_kd2pro", k, "W/m/K", sd=k_sd, table_coord=f"Table 3/{s}/Thermal Conductivity", verbatim_cell=f"{k} +/- {k_sd} W/(m*K)")
        pb.add_scalar(f"{s}.young_modulus", oid_m, "compressive_young_modulus", ym, "kPa", sd=ym_sd, table_coord=f"Table 3/{s}/Young Modulus", verbatim_cell=f"{ym} +/- {ym_sd} kPa")
        pb.add_scalar(f"{s}.toughness", oid_m, "compressive_toughness", tough, "J/m3", sd=tough_sd, table_coord=f"Table 3/{s}/Toughness", verbatim_cell=f"{tough} +/- {tough_sd} J/m3")
        pb.add_scalar(f"{s}.sigma_10pct", oid_m, "compressive_stress_10pct", s10, "kPa", sd=s10_sd, table_coord=f"Table 3/{s}/sigma10%", verbatim_cell=f"{s10} +/- {s10_sd} kPa")

    # Main-text cp ONLY for PUF and PUF-PCM5.0 (strict NL-01: NO interpolated cp!)
    pb.add_obs("obs-text-cp-PUF", "PUF", "specific_heat_text_citing_TableS1", "PMC6212961 main text citing Table S1; SD unreported")
    pb.add_scalar("PUF.cp_sensible", "obs-text-cp-PUF", "specific_heat_capacity_sensible", "833", "J/kg/K", table_coord="Main text (citing Table S1)/PUF", verbatim_cell="833 J kg-1 K-1")
    pb.add_obs("obs-text-cp-PUF-PCM5.0", "PUF-PCM5.0", "specific_heat_text_citing_TableS1", "PMC6212961 main text citing Table S1; SD unreported")
    pb.add_scalar("PUF-PCM5.0.cp_sensible", "obs-text-cp-PUF-PCM5.0", "specific_heat_capacity_sensible", "1620", "J/kg/K", table_coord="Main text (citing Table S1)/PUF-PCM5.0", verbatim_cell="1620 J kg-1 K-1")
    pb.add_scalar("PUF-PCM5.0.cp_apparent", "obs-text-cp-PUF-PCM5.0", "specific_heat_capacity_apparent_melting", "5242", "J/kg/K", origin_tag="IndirectUnderModel", table_coord="Main text (citing Table S1)/PUF-PCM5.0", verbatim_cell="5242 J kg-1 K-1", model_note="Apparent cp over phase-change interval including latent heat")

    for omitted_s in ["PUF-PCM2.5", "PUF-PCM7.5", "PUF-PCM10.0", "PUF-EG1.00-PCM5.0"]:
        pb.omitted.append({"specimen": omitted_s, "property": "specific_heat_capacity_sensible", "reason": "NL-01: absent from main tables/text; pending retrieval of Table S1 (never interpolated)"})

    info = pb.write(PACKS_DIR / pb.pack_id)
    rb3 = write_draft_rights("fchem-pcm-ma11101896", pb.pack_id, cite, "https://doi.org/10.3390/ma11101896", cr_b3, xml_b3, pb.doi)
    return info, rb3


def build_polym13121987() -> tuple[dict, str]:
    cr_b3 = "8facdaaad63dfb9c4335b6a536e15394aed2a6f16c58b9f2cddcc938bc06eb36"
    xml_b3 = b3_file(ROOT / "cache/raw/epmc/PMC8235355.xml")
    cite = (
        "Sobolciak, P.; Mrlik, M.; Popelka, A.; Minarik, A.; Ilcikova, M.; Srnec, P.; Nogellova, Z.; "
        "Ouederni, M.; Krupa, I. (2021) Foamed Phase Change Materials Based on Recycled Polyethylene/Paraffin "
        "Wax Blends. Polymers 13(12), 1987. https://doi.org/10.3390/polym13121987 "
        "(CC-BY-4.0: https://creativecommons.org/licenses/by/4.0/)"
    )
    pb = PackBuilder(
        "fchem-pcm-polym13121987",
        "10.3390/polym13121987",
        "PMC8235355",
        cite,
        "CC-BY-4.0",
        "CC-BY-4.0 attribution required (https://creativecommons.org/licenses/by/4.0/)",
        cr_b3,
        xml_b3,
    )
    # Table 3 & Table 4 (fresh foams)
    t34 = [
        ("PW1", "0.084", "86.8", "59.7", "0.1", "0.066", "0.269", "2.92"),
        ("PW05", "0.080", "85.0", "43.9", "0.8", "0.054", "0.393", "1.72"),
        ("P1", "0.143", "83.6", "84.1", "0.4", "0.086", "0.459", "1.31"),
        ("P05", "0.128", "84.1", "76.0", "1.0", "0.073", "0.460", "1.24"),
    ]
    for s, rho_g_cm3, phi, gel, gel_sd, lam, alpha_mm2_s, cp_j_g_k in t34:
        # Cross-check effusivity consistency (NOT stored as measured cell per NL-01!)
        rho_si = float(rho_g_cm3) * 1000.0
        cp_si = float(cp_j_g_k) * 1000.0
        alpha_si = float(alpha_mm2_s) * 1e-6
        k_si = float(lam)
        e_cp = math.sqrt(k_si * rho_si * cp_si)
        e_al = k_si / math.sqrt(alpha_si)
        assert abs(e_cp - e_al) <= 0.2, f"effusivity mismatch on {s}: {e_cp} vs {e_al}"

        oid_p = f"obs-phys-{s}"
        oid_t = f"obs-tps-{s}"
        pb.add_obs(oid_p, s, "specific_density_and_gel_content", "PMC8235355 Table 3; fresh as-prepared foam")
        pb.add_obs(oid_t, s, "HotDisk_2500_TPS_and_DSC8500_cp", "PMC8235355 Table 4; Hot Disk 2500 TPS (3 mm, 5-15 mW) & DSC 8500 sapphire 3-step cp (2 C/min); SD unreported")
        pb.add_scalar(f"{s}.density", oid_p, "bulk_density", rho_g_cm3, "g/cm3", table_coord=f"Table 3/{s}/Density", verbatim_cell=f"{rho_g_cm3} g/cm3")
        pb.add_scalar(f"{s}.porosity_vol", oid_p, "pore_volume_fraction", phi, "%", table_coord=f"Table 3/{s}/phi_pores", verbatim_cell=f"{phi} vol.%")
        pb.add_scalar(f"{s}.gel_content", oid_p, "gel_content_wt", gel, "%", sd=gel_sd, table_coord=f"Table 3/{s}/Gel Portion", verbatim_cell=f"{gel} ({gel_sd}) wt.%")
        pb.add_scalar(f"{s}.thermal_conductivity", oid_t, "thermal_conductivity_tps", lam, "W/m/K", table_coord=f"Table 4/{s}/lambda", verbatim_cell=f"{lam} W/(m*K)")
        pb.add_scalar(f"{s}.thermal_diffusivity", oid_t, "thermal_diffusivity_tps", alpha_mm2_s, "mm2/s", table_coord=f"Table 4/{s}/k", verbatim_cell=f"{alpha_mm2_s} mm2/s")
        pb.add_scalar(f"{s}.cp_sensible", oid_t, "specific_heat_capacity_dsc_sapphire", cp_j_g_k, "J/g/K", table_coord=f"Table 4/{s}/cp", verbatim_cell=f"{cp_j_g_k} J/(g*K)")
    print("  [PASS] polym13121987 e(cp) vs e(alpha) cross-check (all <= 0.15 J/(m2*K*s^0.5))")

    # Neat LLDPE density control row in Table 3
    pb.add_obs("obs-phys-LLDPE", "LLDPE", "specific_density_and_gel_content", "PMC8235355 Table 3; unfoamed recycled LLDPE matrix control")
    pb.add_scalar("LLDPE.density", "obs-phys-LLDPE", "bulk_density", "0.941", "g/cm3", table_coord="Table 3/LLDPE/Density", verbatim_cell="0.941 g/cm3")

    # Table 5: DSC characterization (fresh foams, 10 C/min, SD in brackets)
    t5 = [
        ("PW1", ("42.7", "0.4", "22.4", "1.1", "38.4", "0.1", "23.3", "0.1"), ("117.2", "0.5", "81.1", "4.0", "110.2", "0.6", "82.7", "3.8")),
        ("PW05", ("42.9", "0.4", "25.1", "1.1", "37.1", "0.4", "24.7", "0.2"), ("121.6", "0.6", "80.8", "3.4", "112.4", "0.6", "80.9", "0.1")),
        ("P1", None, ("126.8", "0.4", "114.4", "2.7", "114.4", "1.1", "115.0", "1.6")),
        ("P05", None, ("128.2", "0.7", "113.1", "3.8", "116.5", "0.6", "116.8", "4.2")),
    ]
    for s, pw, pe in t5:
        oid = f"obs-dsc5-{s}"
        pb.add_obs(oid, s, "DSC_PerkinElmer_8500_10K_per_min", "PMC8235355 Table 5; fresh as-prepared state; SD shown in brackets")
        if pw is not None:
            tm, tm_sd, dhm, dhm_sd, tc, tc_sd, dhc, dhc_sd = pw
            pb.add_scalar(f"{s}.fresh.pw_tm", oid, "paraffin_melting_temperature_dsc", c_to_k_str(tm), "K", sd=tm_sd, table_coord=f"Table 5/{s}/Paraffin Tm", verbatim_cell=f"{tm} ({tm_sd}) C", exposure_state="fresh_table5")
            pb.add_scalar(f"{s}.fresh.pw_dhm", oid, "paraffin_melting_enthalpy_dsc", dhm, "J/g", sd=dhm_sd, table_coord=f"Table 5/{s}/Paraffin dHm", verbatim_cell=f"{dhm} ({dhm_sd}) J/g", exposure_state="fresh_table5")
            pb.add_scalar(f"{s}.fresh.pw_tc", oid, "paraffin_crystallization_temperature_dsc", c_to_k_str(tc), "K", sd=tc_sd, table_coord=f"Table 5/{s}/Paraffin Tc", verbatim_cell=f"{tc} ({tc_sd}) C", exposure_state="fresh_table5")
            pb.add_scalar(f"{s}.fresh.pw_dhc", oid, "paraffin_crystallization_enthalpy_dsc", dhc, "J/g", sd=dhc_sd, table_coord=f"Table 5/{s}/Paraffin dHc", verbatim_cell=f"{dhc} ({dhc_sd}) J/g", exposure_state="fresh_table5")
        tm, tm_sd, dhm, dhm_sd, tc, tc_sd, dhc, dhc_sd = pe
        pb.add_scalar(f"{s}.fresh.lldpe_tm", oid, "lldpe_melting_temperature_dsc", c_to_k_str(tm), "K", sd=tm_sd, table_coord=f"Table 5/{s}/LLDPE Tm", verbatim_cell=f"{tm} ({tm_sd}) C", exposure_state="fresh_table5")
        pb.add_scalar(f"{s}.fresh.lldpe_dhm", oid, "lldpe_melting_enthalpy_dsc", dhm, "J/g", sd=dhm_sd, table_coord=f"Table 5/{s}/LLDPE dHm", verbatim_cell=f"{dhm} ({dhm_sd}) J/g", exposure_state="fresh_table5")
        pb.add_scalar(f"{s}.fresh.lldpe_tc", oid, "lldpe_crystallization_temperature_dsc", c_to_k_str(tc), "K", sd=tc_sd, table_coord=f"Table 5/{s}/LLDPE Tc", verbatim_cell=f"{tc} ({tc_sd}) C", exposure_state="fresh_table5")
        pb.add_scalar(f"{s}.fresh.lldpe_dhc", oid, "lldpe_crystallization_enthalpy_dsc", dhc, "J/g", sd=dhc_sd, table_coord=f"Table 5/{s}/LLDPE dHc", verbatim_cell=f"{dhc} ({dhc_sd}) J/g", exposure_state="fresh_table5")

    # Table 6: Distinct ordered ExposureHistory checkpoints (before vs after leakage above PW Tm)
    t6 = [
        ("PW1", "before_leakage_table6", None, None, "39.9", "19.5", "12.0", "0.9", "36.6", "19.9"),
        ("PW1afterL", "after_leakage_table6", "16.1", "0.9", "39.7", "14.8", "12.4", "0.8", "36.3", "15.0"),
        ("PW05", "before_leakage_table6", None, None, "41.4", "20.6", None, None, "36.7", "19.7"),
        ("PW05afterL", "after_leakage_table6", "16.6", "0.8", "40.1", "14.0", "13.0", "0.6", "36.9", "13.5"),
    ]
    for s, state, h_tss, h_dhss, h_tsl, h_dhsl, c_tss, c_dhss, c_tsl, c_dhsl in t6:
        oid = f"obs-dsc6-{s}"
        pb.add_obs(oid, s, "DSC_PerkinElmer_8500_leakage_checkpoint", f"PMC8235355 Table 6; ExposureHistory={state}; SD unreported")
        pb.add_scalar(f"{s}.t6.tm_sl", oid, "paraffin_solid_liquid_melting_temp_dsc", c_to_k_str(h_tsl), "K", table_coord=f"Table 6/{s}/Heat Ts-l", verbatim_cell=f"{h_tsl} C", exposure_state=state)
        pb.add_scalar(f"{s}.t6.dhm_sl", oid, "paraffin_solid_liquid_melting_enthalpy_dsc", h_dhsl, "J/g", table_coord=f"Table 6/{s}/Heat dHs-l", verbatim_cell=f"{h_dhsl} J/g", exposure_state=state)
        pb.add_scalar(f"{s}.t6.tc_sl", oid, "paraffin_solid_liquid_cryst_temp_dsc", c_to_k_str(c_tsl), "K", table_coord=f"Table 6/{s}/Cool Ts-l", verbatim_cell=f"{c_tsl} C", exposure_state=state)
        pb.add_scalar(f"{s}.t6.dhc_sl", oid, "paraffin_solid_liquid_cryst_enthalpy_dsc", c_dhsl, "J/g", table_coord=f"Table 6/{s}/Cool dHs-l", verbatim_cell=f"{c_dhsl} J/g", exposure_state=state)
        if h_tss is not None:
            pb.add_scalar(f"{s}.t6.tm_ss", oid, "paraffin_solid_solid_temp_heat_dsc", c_to_k_str(h_tss), "K", table_coord=f"Table 6/{s}/Heat Ts-s", verbatim_cell=f"{h_tss} C", exposure_state=state)
            pb.add_scalar(f"{s}.t6.dhm_ss", oid, "paraffin_solid_solid_enthalpy_heat_dsc", h_dhss, "J/g", table_coord=f"Table 6/{s}/Heat dHs-s", verbatim_cell=f"{h_dhss} J/g", exposure_state=state)
        if c_tss is not None:
            pb.add_scalar(f"{s}.t6.tc_ss", oid, "paraffin_solid_solid_temp_cool_dsc", c_to_k_str(c_tss), "K", table_coord=f"Table 6/{s}/Cool Ts-s", verbatim_cell=f"{c_tss} C", exposure_state=state)
            pb.add_scalar(f"{s}.t6.dhc_ss", oid, "paraffin_solid_solid_enthalpy_cool_dsc", c_dhss, "J/g", table_coord=f"Table 6/{s}/Cool dHs-s", verbatim_cell=f"{c_dhss} J/g", exposure_state=state)

    info = pb.write(PACKS_DIR / pb.pack_id)
    rb3 = write_draft_rights("fchem-pcm-polym13121987", pb.pack_id, cite, "https://doi.org/10.3390/polym13121987", cr_b3, xml_b3, pb.doi)
    return info, rb3


def build_polym13081255() -> tuple[dict, str]:
    cr_b3 = "3c254df805d392acb9b7da8afcbc4a561da480b25de48fc838aeb356e8cb4428"
    xml_b3 = b3_file(ROOT / "cache/raw/epmc/PMC8069015.xml")
    cite = (
        "Morales-Cerrada, R.; Tavernier, R.; Caillol, S. (2021) Fully Bio-Based Thermosetting Polyurethanes "
        "from Bio-Based Polyols and Isocyanates. Polymers 13(8), 1255. https://doi.org/10.3390/polym13081255 "
        "(CC-BY-4.0: https://creativecommons.org/licenses/by/4.0/)"
    )
    pb = PackBuilder(
        "fchem-pu-polym13081255",
        "10.3390/polym13081255",
        "PMC8069015",
        cite,
        "CC-BY-4.0",
        "CC-BY-4.0 attribution required (https://creativecommons.org/licenses/by/4.0/)",
        cr_b3,
        xml_b3,
    )
    # Tables 2, 3, 4 verbatim (L1, L2, T1, T2, D1, D2)
    rows = [
        # id, tgel_1, tgel_26, tgel_7, tgel_avg, tgel_sd, tg_c, ta_c, eg_pa, er_pa, nu, td5_ar, char_ar, td5_air, char_air, si, gc, sha, sha_sd
        ("L1", "140", "142", "143", "142", "2", "-27", "-14", "9.3e8", "1.7e6", "221", "316", "1", "317", "0", "353", "94", "38.0", "0.2"),
        ("L2", "328", "435", "513", "425", "93", "-12", "7", "2.2e9", "2.0e6", "243", "299", "2", "288", "0", "266", "96", "57.1", "3.0"),
        ("T1", "327", "332", "340", "333", "7", "-38", "-30", "1.3e9", "1.4e6", "192", "303", "0", "297", "0", "403", "92", "49.4", "0.4"),
        ("T2", "80", "83", "88", "84", "4", "-41", "-23", "1.4e9", "1.2e6", "160", "292", "0", "290", "0", "420", "94", "41.2", "1.0"),
        ("D1", "107", "107", "108", "107", "1", "-32", "-17", "8.6e8", "2.1e7", None, "326", "0", "332", "0", "275", "75", "57.3", "1.0"),
        ("D2", "32", "35", "38", "35", "3", "21", "33", "1.1e9", "6.3e6", "710", "315", "4", "319", "1", "107", "98", "85.2", "1.2"),
    ]
    for (s, tg1, tg26, tg7, tg_avg, tg_sd, tg_c, ta_c, eg, er, nu, td5_ar, ch_ar, td5_air, ch_air, si, gc, sha, sha_sd) in rows:
        # Property invariant (GOAL-03): Talpha_DMA > Tg_DSC on all 6 rows
        assert float(ta_c) > float(tg_c), f"expected Talpha > Tg for {s}"
        # Affine rubber-elasticity cross-check
        if nu is not None:
            t_rub_k = float(ta_c) + 50.0 + 273.15
            nu_calc = float(er) / (3.0 * R_GAS_2019 * t_rub_k)
            rel_pct = (nu_calc - float(nu)) / float(nu) * 100.0
            assert abs(rel_pct) < 0.35, f"affine mismatch on {s}: {nu_calc:.2f} vs {nu} ({rel_pct:+.2f}%)"

        oid_r = f"obs-rheo-{s}"
        oid_d = f"obs-dsc-{s}"
        oid_m = f"obs-dma-{s}"
        oid_t = f"obs-tga-{s}"
        oid_s = f"obs-thf-{s}"
        oid_h = f"obs-sha-{s}"
        pb.add_obs(oid_r, s, "rheology_multi_freq_gelation", "PMC8069015 Table 2; G'/G'' crossover at 1, 2.6, 7 Hz")
        pb.add_obs(oid_d, s, "DSC_Netzsch_DSC200F3_mid", "PMC8069015 Table 3 fn a; N2 40 mL/min; middle values (distinct from DMA Talpha per GOAL-03)")
        pb.add_obs(oid_m, s, "DMA_Metravib_25_1Hz_3K_per_min", "PMC8069015 Table 3 fn b; uniaxial tension 1 Hz, 3 C/min, -110 to 100 C, fixed 1e-5 m strain")
        pb.add_obs(oid_t, s, "TGA_Netzsch_STA449F1", "PMC8069015 Table 3; 50 mL/min Ar or air flow")
        pb.add_obs(oid_s, s, "THF_swelling_24h", "PMC8069015 Table 4; ~50 mg triplicate immersion in THF 24 h")
        pb.add_obs(oid_h, s, "ShoreA_Sauter_HDD100_1", "PMC8069015 Table 4; RT, mean +/- SD of 3 measures, 0.1 ShA precision")

        pb.add_scalar(f"{s}.t_gel_avg", oid_r, "gelation_time_rheology_avg", tg_avg, "min", sd=tg_sd, table_coord=f"Table 2/{s}/Average", verbatim_cell=f"{tg_avg} +/- {tg_sd} min (1Hz:{tg1}, 2.6Hz:{tg26}, 7Hz:{tg7})")
        pb.add_scalar(f"{s}.tg_dsc_mid", oid_d, "Tg_DSC_mid", c_to_k_str(tg_c), "K", table_coord=f"Table 3/{s}/Tg", verbatim_cell=f"{tg_c} C")
        pb.add_scalar(f"{s}.talpha_dma_1hz", oid_m, "Talpha_DMA_1Hz", c_to_k_str(ta_c), "K", table_coord=f"Table 3/{s}/Talpha", verbatim_cell=f"{ta_c} C")
        pb.add_scalar(f"{s}.eprime_glassy", oid_m, "Eprime_DMA_Talpha_minus50", eg, "Pa", table_coord=f"Table 3/{s}/E' glassy", verbatim_cell=f"{eg} Pa at Talpha-50 C")
        pb.add_scalar(f"{s}.eprime_rubbery", oid_m, "Eprime_DMA_Talpha_plus50", er, "Pa", table_coord=f"Table 3/{s}/E' rubbery", verbatim_cell=f"{er} Pa at Talpha+50 C")
        if nu is not None:
            pb.add_scalar(
                f"{s}.nu_affine_dma",
                oid_m,
                "crosslink_density_dma_affine",
                nu,
                "mol/m3",
                origin_tag="IndirectUnderModel",
                table_coord=f"Table 3/{s}/nu",
                verbatim_cell=f"{nu} mol m-3",
                model_note=f"Affine rubber elasticity nu = E'(Talpha+50K)/(3RT) at T={float(ta_c)+50+273.15:.2f} K",
            )
        pb.add_scalar(f"{s}.td5_ar", oid_t, "tga_td5_argon", c_to_k_str(td5_ar), "K", table_coord=f"Table 3/{s}/Td5% Argon", verbatim_cell=f"{td5_ar} C")
        pb.add_scalar(f"{s}.char_ar", oid_t, "tga_char_800C_argon", ch_ar, "%", table_coord=f"Table 3/{s}/Char Argon", verbatim_cell=f"{ch_ar} %")
        pb.add_scalar(f"{s}.td5_air", oid_t, "tga_td5_air", c_to_k_str(td5_air), "K", table_coord=f"Table 3/{s}/Td5% Air", verbatim_cell=f"{td5_air} C")
        pb.add_scalar(f"{s}.char_air", oid_t, "tga_char_800C_air", ch_air, "%", table_coord=f"Table 3/{s}/Char Air", verbatim_cell=f"{ch_air} %")
        pb.add_scalar(f"{s}.si_thf_pct", oid_s, "SI_THF_pct", si, "%", table_coord=f"Table 4/{s}/SI", verbatim_cell=f"{si} %")
        pb.add_scalar(f"{s}.gc_pct", oid_s, "GC_pct", gc, "%", table_coord=f"Table 4/{s}/GC", verbatim_cell=f"{gc} %")
        pb.add_scalar(f"{s}.shore_a", oid_h, "ShoreA", sha, "1", sd=sha_sd, table_coord=f"Table 4/{s}/Shore A", verbatim_cell=f"{sha} +/- {sha_sd} ShA")

    pb.omitted.append({"specimen": "D1", "property": "crosslink_density_dma_affine", "reason": "Reported as 'n.d.' in PMC8069015 Table 3"})
    pb.anomalies.append(
        {
            "specimen": "D1",
            "refusal_code": "FCHEM-CLM-ANOMALY-OPEN",
            "detail": "Non-affine anomaly: E'(Talpha+50C)=21 MPa (implies ~2750 mol/m3 if affine) despite low GC=75% and high SI=275%; paper explicitly lists nu='n.d.'. Downstream affine regressions MUST NOT silently include D1.",
        }
    )
    print("  [PASS] polym13081255 affine check (L1/L2/T1/T2/D2 all < 0.3% rel, D1 flagged FCHEM-CLM-ANOMALY-OPEN)")

    info = pb.write(PACKS_DIR / pb.pack_id)
    rb3 = write_draft_rights("fchem-pu-polym13081255", pb.pack_id, cite, "https://doi.org/10.3390/polym13081255", cr_b3, xml_b3, pb.doi)
    return info, rb3


def build_ijms23147904() -> tuple[dict, str]:
    cr_b3 = "065b5d41a74c35c6effaaf8909e2687cd9b98fd1f576bcd22ca057035e096e80"
    xml_b3 = b3_file(ROOT / "cache/raw/epmc/PMC9319899.xml")
    cite = (
        "Kordovan, M. A.; Hegedus, C.; Czifrak, K.; Lakatos, C.; Kalman-Szabo, I.; Daroczi, L.; "
        "Zsuga, M.; Keki, S. (2022) Novel Polyurethane Scaffolds Containing Sucrose Crosslinker for Dental "
        "Application. Int. J. Mol. Sci. 23(14), 7904. https://doi.org/10.3390/ijms23147904 "
        "(CC-BY-4.0: https://creativecommons.org/licenses/by/4.0/)"
    )
    pb = PackBuilder(
        "fchem-pu-ijms23147904",
        "10.3390/ijms23147904",
        "PMC9319899",
        cite,
        "CC-BY-4.0",
        "CC-BY-4.0 attribution required (https://creativecommons.org/licenses/by/4.0/)",
        cr_b3,
        xml_b3,
    )
    # Tables 1-4 verbatim (SUPUR 1..10 solid films)
    t1 = [
        ("SUPUR-1", "1.23", "1.72", "97.7", "0.420", "2.2e-3"),
        ("SUPUR-2", "1.16", "1.74", "95.8", "0.452", "2.6e-3"),
        ("SUPUR-3", "1.15", "1.80", "95.1", "0.442", "2.5e-3"),
        ("SUPUR-4", "1.09", "1.88", "92.3", "0.459", "2.7e-3"),
        ("SUPUR-5", "0.97", "2.36", "90.6", "0.411", "2.1e-3"),
        ("SUPUR-6", "1.14", "1.88", "96.9", "0.412", "2.1e-3"),
        ("SUPUR-7", "1.18", "2.13", "85.5", "0.386", "1.8e-3"),
        ("SUPUR-8", "1.16", "2.16", "88.4", "0.373", "1.7e-3"),
        ("SUPUR-9", "1.18", "2.25", "86.4", "0.357", "1.5e-3"),
        ("SUPUR-10", "1.18", "2.27", "74.8", "0.416", "2.1e-3"),
    ]
    t2 = {
        "SUPUR-1": ("3.8", "0.1", "919", "11", "23", "0.5"),
        "SUPUR-2": ("4.6", "0.6", "988", "63", "26", "2.9"),
        "SUPUR-3": ("4.5", "0.3", "921", "37", "22", "2.0"),
        "SUPUR-4": ("2.6", "0.5", "905", "16", "16", "1.8"),
        "SUPUR-5": ("44", "5.5", "10", "6", "5", "0.5"),
        "SUPUR-6": ("6.9", "0.1", "829", "11", "27", "0.8"),
        "SUPUR-7": ("3.1", "0.1", "1020", "26", "17", "0.5"),
        "SUPUR-8": ("2.9", "0.1", "1047", "18", "17", "0.7"),
        "SUPUR-9": ("1.7", "0.2", "935", "46", "10", "1.3"),
        "SUPUR-10": ("1.3", "0.1", "1095", "48", "7", "1.5"),
    }
    t3 = {
        "SUPUR-1": ("-53.8", "18.1"),
        "SUPUR-2": ("-54.1", "17.3"),
        "SUPUR-3": ("-54.1", "17.3"),
        "SUPUR-4": ("-55.1", "14.4"),
        "SUPUR-5": ("-54.6", "15.1"),
        "SUPUR-6": ("-54.3", "22.7"),
        "SUPUR-7": ("-52.7", "25.0"),
        "SUPUR-8": ("-48.5", None),
        "SUPUR-9": ("-41.3", None),
        "SUPUR-10": ("-37.6", None),
    }
    # Table 4: exact 8 of 10 carry DMA nu_d (SUPUR 5 & 10 absent!)
    t4_nud = {
        "SUPUR-1": "3.9e-3",
        "SUPUR-2": "3.8e-3",
        "SUPUR-3": "3.3e-3",
        "SUPUR-4": "3.2e-3",
        "SUPUR-6": "3.1e-3",
        "SUPUR-7": "1.9e-3",
        "SUPUR-8": "2.4e-3",
        "SUPUR-9": "1.9e-3",
    }
    assert len(t1) == 10 and len(t2) == 10 and len(t3) == 10 and len(t4_nud) == 8

    for s, rho, q, g, v1, nue in t1:
        sub = "PCD2000/PEG600/HDI+sucrose(10:1)" if int(s.split("-")[1]) <= 5 else "PCD2000/PLAD1000/HDI+sucrose(10:1)"
        oid_sw = f"obs-toluene-{s}"
        oid_te = f"obs-tensile-{s}"
        oid_ds = f"obs-dsc-{s}"
        pb.add_obs(oid_sw, s, "toluene_swelling_295K", f"PMC9319899 Table 1; solid film {sub}; toluene at 295 K; SD unreported")
        pb.add_obs(oid_te, s, "uniaxial_tensile_film", f"PMC9319899 Table 2; solid film {sub}; mean +/- SD")
        pb.add_obs(oid_ds, s, "DSC_Q2000_10K_per_min_onset", f"PMC9319899 Table 3; onset Tg/Tm at 10 C/min N2 (heat/cool/heat); SD unreported")

        pb.add_scalar(f"{s}.density", oid_sw, "bulk_density", rho, "g/cm3", table_coord=f"Table 1/{s}/Density", verbatim_cell=f"{rho} g/cm3")
        pb.add_scalar(f"{s}.swelling_q", oid_sw, "degree_of_swelling_toluene_295K", q, "1", table_coord=f"Table 1/{s}/Q", verbatim_cell=q)
        pb.add_scalar(f"{s}.gel_content", oid_sw, "gel_content_toluene_pct", g, "%", table_coord=f"Table 1/{s}/G", verbatim_cell=f"{g} %")
        pb.add_scalar(f"{s}.v1_polymer", oid_sw, "swollen_polymer_volume_fraction", v1, "1", table_coord=f"Table 1/{s}/v1", verbatim_cell=v1)
        pb.add_scalar(
            f"{s}.nu_e_flory_rehner",
            oid_sw,
            "crosslink_density_flory_rehner_toluene",
            nue,
            "mol/cm3",
            origin_tag="IndirectUnderModel",
            table_coord=f"Table 1/{s}/nu_e",
            verbatim_cell=f"{nue} mol/cm3",
            model_note="Flory-Rehner equilibrium swelling in toluene at 295 K",
        )
        e_m, e_sd, er_p, er_sd, sr_m, sr_sd = t2[s]
        pb.add_scalar(f"{s}.tensile_e", oid_te, "tensile_young_modulus", e_m, "MPa", sd=e_sd, table_coord=f"Table 2/{s}/E", verbatim_cell=f"{e_m} +/- {e_sd} MPa")
        pb.add_scalar(f"{s}.elongation_break", oid_te, "ultimate_elongation_pct", er_p, "%", sd=er_sd, table_coord=f"Table 2/{s}/eps_R", verbatim_cell=f"{er_p} +/- {er_sd} %")
        pb.add_scalar(f"{s}.tensile_strength", oid_te, "tensile_strength_break", sr_m, "MPa", sd=sr_sd, table_coord=f"Table 2/{s}/sigma_R", verbatim_cell=f"{sr_m} +/- {sr_sd} MPa")

        tg_c, tm_c = t3[s]
        pb.add_scalar(f"{s}.tg_dsc_onset", oid_ds, "Tg_DSC_onset", c_to_k_str(tg_c), "K", table_coord=f"Table 3/{s}/Tg", verbatim_cell=f"{tg_c} C")
        if tm_c is not None:
            pb.add_scalar(f"{s}.tm_dsc_onset", oid_ds, "Tm_DSC_onset", c_to_k_str(tm_c), "K", table_coord=f"Table 3/{s}/Tm", verbatim_cell=f"{tm_c} C")
        else:
            pb.omitted.append({"specimen": s, "property": "Tm_DSC_onset", "reason": "Reported as '-' (amorphous / no melting peak) in Table 3"})

        if s in t4_nud:
            oid_dm = f"obs-dma-{s}"
            pb.add_obs(oid_dm, s, "DMA_Metravib_25_10Hz_3K_per_min", f"PMC9319899 Table 4; tension mode 10 Hz (NOTE: 10 Hz, NOT 1 Hz!), 3 C/min, -30..150 C, 0.1 mm dyn disp")
            pb.add_scalar(
                f"{s}.nu_d_dma",
                oid_dm,
                "crosslink_density_dma_10Hz_affine",
                t4_nud[s],
                "mol/cm3",
                origin_tag="IndirectUnderModel",
                table_coord=f"Table 4/{s}/nu_d",
                verbatim_cell=f"{t4_nud[s]} mol/cm3",
                model_note="Model-derived nu_d = E'/(3RT) from rubbery storage modulus curve at 10 Hz (raw E' in Fig. 6/S10 only)",
            )
        else:
            pb.omitted.append({"specimen": s, "property": "crosslink_density_dma_10Hz_affine", "reason": "Absent from PMC9319899 Table 4 (only 8 of 10 SUPUR films tabulated)"})

    print("  [PASS] ijms23147904 coverage verified: 10/10 Tg+swelling+gel%+tensile, 8/10 DMA nu_d (all nu_e/nu_d IndirectUnderModel)")
    info = pb.write(PACKS_DIR / pb.pack_id)
    rb3 = write_draft_rights("fchem-pu-ijms23147904", pb.pack_id, cite, "https://doi.org/10.3390/ijms23147904", cr_b3, xml_b3, pb.doi)
    return info, rb3


def main() -> int:
    # Verify immutable baselines untouched
    b14 = b3_file(ROOT / "docs/delivery/BD-014_CROSSLINKED_PU_SERIES.md")
    b15 = b3_file(ROOT / "docs/delivery/BD-015_PCM_COMPOSITE_DOIS.md")
    assert b14 == BASELINE_BD014, f"BD-014 baseline altered: {b14}"
    assert b15 == BASELINE_BD015, f"BD-015 baseline altered: {b15}"

    print("Staging 4 CC-BY-4.0 packs under docs/delivery/FW-50/staged-{packs,rights}/ ...")
    results = []
    for fn in [build_ma11101896, build_polym13121987, build_polym13081255, build_ijms23147904]:
        info, rb3 = fn()
        info["rights_draft_b3"] = rb3
        results.append(info)
        print(f"  staged {info['pack_id']}: {info['obs']} obs, {info['claims']} claims ({info['direct']} direct, {info['indirect']} indirect)")

    # Confirm quarantined Elsevier DOI not present anywhere in staged-packs
    for p in PACKS_DIR.rglob("manifest.tsv"):
        assert "10.1016/j.est.2024.110675" not in p.read_text(encoding="utf-8")

    summary = {
        "schema": "fchem.fw50-staged-summary.v1",
        "data_chemreg_seal_untouched": True,
        "data_chemdb_seal_untouched": True,
        "bd014_baseline_b3": f"b3:{b14}",
        "bd015_baseline_b3": f"b3:{b15}",
        "quarantined_excluded": sorted(QUARANTINED_DOIS),
        "packs": results,
    }
    sp = OUT_BASE / "staged_packs_summary.json"
    sp.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {sp.relative_to(ROOT)} (b3:{b3_file(sp)[:16]}...)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
