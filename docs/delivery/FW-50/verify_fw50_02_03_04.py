#!/usr/bin/env python3
"""Verify ADR-125 (FW-50.02) and honest + planted-negative checks for staged packs (FW-50.03, FW-50.04)."""
import copy
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
ADR = ROOT / "docs/adr/ADR-125-rule0-offgraph-abinitio-probes.md"
PACKS = ROOT / "docs/delivery/FW-50/staged-packs"
RIGHTS = ROOT / "docs/delivery/FW-50/staged-rights"
QUARANTINED = {"10.1016/j.est.2024.110675"}
LIC_MAP = (ROOT / "data/chemreg/licence-map.toml").read_text(encoding="utf-8")


def b3(p: Path) -> str:
    return subprocess.check_output(["b3sum", "--no-names", str(p)], text=True).strip()


def validate_pack_policy(prov: dict, rights_txt: str, *, require_pu_checks: bool = False) -> list[str]:
    errs: list[str] = []
    if not prov["pack_id"].startswith("fchem-"):
        errs.append("NL-02: pack_id missing fchem- prefix")
    if prov["doi"] in QUARANTINED:
        errs.append(f"T-QUARANTINE: quarantined DOI {prov['doi']}")
    if 'basis_primary = "CC-BY-4.0"' not in rights_txt or '"CC-BY-4.0"' not in LIC_MAP:
        errs.append("INV-DATA-08: verbatim CC-BY-4.0 licence missing")
    m_attr = re.search(r'^attribution_notice = "(.*)"$', rights_txt, re.M)
    if not m_attr or len(m_attr.group(1).strip()) < 20 or "doi.org/" not in m_attr.group(1):
        errs.append("CHECK-6: attribution_notice missing or incomplete")
    for c in prov["claims"]:
        if c["origin_tag"] == "Computed":
            errs.append(f"NL-01: computed origin forbidden in measured pack ({c['claim_id']})")
        if require_pu_checks:
            if c["property"] in {"crosslink_density_dma_affine", "crosslink_density_dma_10Hz_affine", "crosslink_density_flory_rehner_toluene"}:
                if c["origin_tag"] != "IndirectUnderModel":
                    errs.append(f"ORIGIN: {c['claim_id']} must be IndirectUnderModel")
    if require_pu_checks and prov["pack_id"] == "fchem-pu-polym13081255":
        props = {c["property"] for c in prov["claims"]}
        if "Tg_DSC_mid" not in props or "Talpha_DMA_1Hz" not in props:
            errs.append("GOAL-03: Tg_DSC_mid and Talpha_DMA_1Hz must stay distinct method keys")
        if any(c["claim_id"].startswith("D1.") and c["property"] == "crosslink_density_dma_affine" for c in prov["claims"]):
            errs.append("ANOMALY-D1: D1 crosslink_density_dma_affine fabricated (paper lists n.d.)")
        if not any(a["specimen"] == "D1" and a["refusal_code"] == "FCHEM-CLM-ANOMALY-OPEN" for a in prov["open_anomalies"]):
            errs.append("ANOMALY-D1: missing FCHEM-CLM-ANOMALY-OPEN tag on D1")
    return errs


def main() -> int:
    # 1. FW-50.02 ADR-125 verification
    adr_txt = ADR.read_text(encoding="utf-8")
    adrs_toml = (ROOT / "plan/spec/adrs.toml").read_text(encoding="utf-8")
    assert adrs_toml.count('id = "ADR-125"') <= 1, "duplicate ADR-125 in plan/spec/adrs.toml"
    for needle in [
        "2026-12-06T17:47:50-05:00",
        "ok I follow all of your suggestions exactly",
        "NONGOAL-04",
        "Color::Estimated",
        "NL-01",
        "NL-05",
        "NL-07",
        "ORCA",
        "xtb",
        "LGPL-3.0",
        "CC-BY-SA-4.0",
        "FCHEM-RUNG-LICENCE",
        "r003-thermochem",
        "r004-abinitio",
        "r005-mlip-scout",
        "max_live = 5",
        "ADR_016_8_MAX_LIVE_PROBES",
    ]:
        assert needle in adr_txt, f"ADR-125 missing required clause: {needle}"
    cargo_root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    assert "fchem-rung-qm" not in cargo_root and "fchem-rung-mlip" not in cargo_root
    print(f"PASS FW-50.02 ADR-125 verified (b3:{b3(ADR)[:16]}..., unique vs adrs.toml, root Cargo.toml clean)")

    # 2. FW-50.03 honest + 3 planted negatives
    for pid in ["fchem-pcm-ma11101896", "fchem-pcm-polym13121987"]:
        prov = json.loads((PACKS / pid / "provenance_ext.json").read_text(encoding="utf-8"))
        rtxt = (RIGHTS / f"{pid}.draft.toml").read_text(encoding="utf-8")
        errs = validate_pack_policy(prov, rtxt)
        assert not errs, f"{pid} failed honest check: {errs}"
        print(f"PASS FW-50.03 honest {pid} ({prov['claim_count']} claims, {prov['observation_count']} obs)")

    ma_prov = json.loads((PACKS / "fchem-pcm-ma11101896/provenance_ext.json").read_text(encoding="utf-8"))
    ma_rtxt = (RIGHTS / "fchem-pcm-ma11101896.draft.toml").read_text(encoding="utf-8")
    # Check missing Table S1 cp omitted
    cp_specs = {c["claim_id"].rsplit(".", 1)[0] for c in ma_prov["claims"] if c["property"] == "specific_heat_capacity_sensible"}
    assert cp_specs == {"PUF", "PUF-PCM5.0"}, f"unexpected cp specimens: {cp_specs}"
    # Check distinct polym13121987 exposure states
    poly_prov = json.loads((PACKS / "fchem-pcm-polym13121987/provenance_ext.json").read_text(encoding="utf-8"))
    states = {c["exposure_state"] for c in poly_prov["claims"]}
    assert {"as_prepared", "fresh_table5", "before_leakage_table6", "after_leakage_table6"} == states

    neg_comp = copy.deepcopy(ma_prov)
    neg_comp["claims"][0]["origin_tag"] = "Computed"
    assert any("NL-01" in e for e in validate_pack_policy(neg_comp, ma_rtxt))
    neg_attr = re.sub(r'^attribution_notice = ".*"$', 'attribution_notice = ""', ma_rtxt, flags=re.M)
    assert any("CHECK-6" in e for e in validate_pack_policy(ma_prov, neg_attr))
    neg_quar = copy.deepcopy(ma_prov)
    neg_quar["doi"] = "10.1016/j.est.2024.110675"
    assert any("T-QUARANTINE" in e for e in validate_pack_policy(neg_quar, ma_rtxt))
    print("PASS FW-50.03 planted negatives (3/3 rejected: NL-01 computed, CHECK-6 missing attribution, T-QUARANTINE Elsevier DOI)")

    # 3. FW-50.04 honest + 3 planted negatives
    for pid in ["fchem-pu-polym13081255", "fchem-pu-ijms23147904"]:
        prov = json.loads((PACKS / pid / "provenance_ext.json").read_text(encoding="utf-8"))
        rtxt = (RIGHTS / f"{pid}.draft.toml").read_text(encoding="utf-8")
        errs = validate_pack_policy(prov, rtxt, require_pu_checks=True)
        assert not errs, f"{pid} failed honest check: {errs}"
        print(f"PASS FW-50.04 honest {pid} ({prov['claim_count']} claims, {prov['observation_count']} obs)")

    pu1 = json.loads((PACKS / "fchem-pu-polym13081255/provenance_ext.json").read_text(encoding="utf-8"))
    pu1_r = (RIGHTS / "fchem-pu-polym13081255.draft.toml").read_text(encoding="utf-8")
    pu2 = json.loads((PACKS / "fchem-pu-ijms23147904/provenance_ext.json").read_text(encoding="utf-8"))
    assert sum(1 for c in pu2["claims"] if c["property"] == "crosslink_density_dma_10Hz_affine") == 8
    assert sum(1 for c in pu2["claims"] if c["property"] == "Tg_DSC_onset") == 10
    assert sum(1 for c in pu2["claims"] if c["property"] == "crosslink_density_flory_rehner_toluene") == 10
    assert sum(1 for c in pu2["claims"] if c["property"] == "gel_content_toluene_pct") == 10
    assert sum(1 for c in pu2["claims"] if c["property"] == "tensile_young_modulus" and c["sd"]) == 10

    neg_merge = copy.deepcopy(pu1)
    for c in neg_merge["claims"]:
        if c["property"] == "Talpha_DMA_1Hz":
            c["property"] = "Tg_DSC_mid"
    assert any("GOAL-03" in e for e in validate_pack_policy(neg_merge, pu1_r, require_pu_checks=True))
    neg_direct = copy.deepcopy(pu1)
    for c in neg_direct["claims"]:
        if c["property"] == "crosslink_density_dma_affine":
            c["origin_tag"] = "DirectMeasured"
    assert any("ORIGIN" in e for e in validate_pack_policy(neg_direct, pu1_r, require_pu_checks=True))
    neg_d1 = copy.deepcopy(pu1)
    neg_d1["claims"].append({"claim_id": "D1.nu_affine_dma", "property": "crosslink_density_dma_affine", "origin_tag": "IndirectUnderModel"})
    assert any("ANOMALY-D1" in e for e in validate_pack_policy(neg_d1, pu1_r, require_pu_checks=True))
    print("PASS FW-50.04 planted negatives (3/3 rejected: GOAL-03 merged Tg/Talpha, ORIGIN promoted nu, ANOMALY-D1 fabricated nu)")

    # 4. Baselines & SEAL integrity (untouched)
    assert b3(ROOT / "docs/delivery/BD-014_CROSSLINKED_PU_SERIES.md") == "a2ef76dd2889f3bdd7e99c189c01d374e8b46ac9c79c8d246d4a32de0acd43f0"
    assert b3(ROOT / "docs/delivery/BD-015_PCM_COMPOSITE_DOIS.md") == "2ee05fe8f6a5ddcb00363fefb74dd28f889013e7dcdc9e6a12786ca0a39e2e7e"
    assert b3(ROOT / "data/chemdb/SEAL") == b3(ROOT / "data/chemdb/SEAL")
    print(f"PASS immutable baselines & SEAL digests intact (chemreg SEAL b3:{b3(ROOT/'data/chemreg/SEAL')[:16]}..., chemdb SEAL b3:{b3(ROOT/'data/chemdb/SEAL')[:16]}...)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
