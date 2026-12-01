//! BD-053.08: G-VV-CG0-09 (lint arm). Planted: PD-18 (h-coefficients inconsistent with c_p) and PD-412 (A ⇌ 2B,
//! K_a = 1 at c° = 1000 mol/m³, k_r = k_f/K_a with the c° factor dropped: residual ln 1000 = 6.907755 in mol/m³; in
//! mol/L the same code coincides with the honest pair, so the fixture runs in both units). Honest: a consistent
//! NASA-9 card, and CG0-05's A ⇌ 2B pair (k_f = 1 s⁻¹, k_r = 0.001 m³·mol⁻¹·s⁻¹ = 1 L·mol⁻¹·s⁻¹) in both unit
//! systems. Metamorphic: converting the honest pair between mol/m³ and mol/L leaves the verdict unchanged.
//!
//! Green does NOT prove: CG0-05 (ii) (Wegscheider, Hess closure) or the bridge arm (`fchem-thermo-bridge`, M2); that a
//! card is true; bit-identical replay across ISAs (same-isa: platform `ln`).

mod support;

use fchem_packs::lint::card::{
    CardCheck, CardReport, ConcUnit, KineticsCard, SpeciesCard, lint_kinetics, lint_species,
};
use std::time::Instant;
use support::{Line, b3, emit as emit_log, json_str};

const N2: &str = include_str!("fixtures/cg0_09/n2_nasa9.tsv");
const PD18: &str = include_str!("fixtures/cg0_09/pd18_n2_h_inconsistent.tsv");
const HONEST_M3: &str = include_str!("fixtures/cg0_09/a2b_honest_mol_m3.tsv");
const HONEST_L: &str = include_str!("fixtures/cg0_09/a2b_honest_mol_l.tsv");
const PD412_M3: &str = include_str!("fixtures/cg0_09/pd412_mol_m3.tsv");
const PD412_L: &str = include_str!("fixtures/cg0_09/pd412_mol_l.tsv");

/// ln 1000, the PD-412 residual in mol/m³.
const LN_1000: f64 = 6.907_755_278_982_137;

fn arm_line(arm: &str, units: &str, report: &CardReport, input: &str, started: Instant) -> String {
    let residual = report
        .findings
        .first()
        .map(|f| f.residual)
        .or_else(|| report.worst.values().map(|w| w.residual).reduce(f64::max))
        .unwrap_or(0.0);
    let mut line = Line::check("BD-053.08", format!("cg0-09/{arm}/{units}"), started)
        .input("card", b3(input.as_bytes()))
        .extra("card_id", json_str(&report.card))
        .extra("passed", report.passed().to_string())
        .extra("residual", json_str(&format!("{residual:e}")));
    if let Some(f) = report.findings.first() {
        line = line
            .refused(&f.refusal)
            .extra("check", json_str(f.check.as_str()));
    }
    line.render()
}

#[test]
fn cg0_09_honest_nasa9_card_passes() {
    let started = Instant::now();
    let report = lint_species(&SpeciesCard::parse(N2).expect("N2"));
    assert!(
        report.passed(),
        "consistent NASA-9 card failed: {:#?}",
        report.findings
    );
    emit_log(
        "bd053_08_nasa9.jsonl",
        &[arm_line(
            "nasa9-card",
            "dimensionless",
            &report,
            N2,
            started,
        )],
    );
}

#[test]
fn cg0_09_pd18_h_coefficients_inconsistent_with_cp_fails() {
    let started = Instant::now();
    let card = SpeciesCard::parse(PD18).expect("PD-18");
    let report = lint_species(&card);
    // The right reason: dh/dT ≠ c_p (the T² coefficient of H/R is a₄, not a₄/2).
    assert!(
        report.failed(CardCheck::DhDt),
        "PD-18 uncaught: {report:#?}"
    );
    assert_eq!(report.findings[0].check, CardCheck::DhDt);
    assert!(
        report.findings[0].residual > 1e-6,
        "{:e}",
        report.findings[0].residual
    );
    // Its consistent twin (the same range from the NASA-9 card) passes, so the h coefficient is what fails.
    let n2 = SpeciesCard::parse(N2).expect("N2");
    let mut twin = card.clone();
    twin.ranges[0].h = n2.ranges[0].h;
    assert!(
        lint_species(&twin).passed(),
        "{:#?}",
        lint_species(&twin).findings
    );
    emit_log(
        "bd053_08_pd18.jsonl",
        &[arm_line("pd-18", "dimensionless", &report, PD18, started)],
    );
}

#[test]
fn cg0_09_pd412_fails_in_mol_m3_and_coincides_with_the_honest_pair_in_mol_l() {
    let started = Instant::now();
    let mut lines = Vec::new();
    // mol/m³: the dropped c° factor leaves ln 1000 unexplained.
    let m3 = KineticsCard::parse(PD412_M3).expect("PD-412 mol/m3");
    let report = lint_kinetics(&m3);
    assert!(
        report.failed(CardCheck::DetailedBalance),
        "PD-412 mol/m3 uncaught: {report:#?}"
    );
    let residual = report.findings[0].residual;
    assert!(
        (residual - LN_1000).abs() < 1e-9,
        "residual {residual} is not ln 1000"
    );
    lines.push(arm_line("pd-412", "mol-m3", &report, PD412_M3, started));
    // mol/L: the same code writes the honest pair's numbers, and the lint passes (expected; the mol/m³ run is the arm).
    let l = KineticsCard::parse(PD412_L).expect("PD-412 mol/L");
    let honest_l = KineticsCard::parse(HONEST_L).expect("honest mol/L");
    assert_eq!(
        l.reactions, honest_l.reactions,
        "PD-412 in mol/L coincides with the honest pair"
    );
    let report_l = lint_kinetics(&l);
    assert!(report_l.passed(), "{:#?}", report_l.findings);
    lines.push(arm_line("pd-412", "mol-l", &report_l, PD412_L, started));
    // The mol/m³ card's defect is a real one: expressed in mol/L it still fails by ln 1000.
    let converted = lint_kinetics(&m3.in_unit(ConcUnit::MolPerL).expect("convert"));
    assert!(converted.failed(CardCheck::DetailedBalance));
    assert!((converted.findings[0].residual - LN_1000).abs() < 1e-9);
    lines.push(arm_line(
        "pd-412-converted",
        "mol-l",
        &converted,
        PD412_M3,
        started,
    ));
    emit_log("bd053_08_pd412.jsonl", &lines);
}

#[test]
fn cg0_09_honest_a2b_pair_passes_in_both_unit_systems_and_conversion_keeps_the_verdict() {
    let started = Instant::now();
    let mut lines = Vec::new();
    for (units, text) in [("mol-m3", HONEST_M3), ("mol-l", HONEST_L)] {
        let card = KineticsCard::parse(text).expect("honest pair");
        let report = lint_kinetics(&card);
        assert!(
            report.passed(),
            "honest A <=> 2B in {units}: {:#?}",
            report.findings
        );
        lines.push(arm_line("a2b-honest", units, &report, text, started));
        // Metamorphic: each conversion (and the round trip) keeps the verdict.
        for to in [ConcUnit::MolPerM3, ConcUnit::MolPerL] {
            let converted = card.in_unit(to).expect("convert");
            assert!(
                lint_kinetics(&converted).passed(),
                "{units} -> {}",
                to.as_str()
            );
            let back = KineticsCard::parse(&converted.encode()).expect("round trip");
            assert!(lint_kinetics(&back).passed());
        }
    }
    // The planted card's verdict is unit-invariant too.
    let pd = KineticsCard::parse(PD412_M3).expect("PD-412");
    for to in [ConcUnit::MolPerM3, ConcUnit::MolPerL] {
        assert!(
            !lint_kinetics(&pd.in_unit(to).expect("convert")).passed(),
            "PD-412 in {}",
            to.as_str()
        );
    }
    // The two honest cards are the same pair: mol/m³ converted to mol/L gives k_r = 1 L/(mol·s).
    let m3_as_l = KineticsCard::parse(HONEST_M3)
        .expect("m3")
        .in_unit(ConcUnit::MolPerL)
        .expect("convert");
    assert!((m3_as_l.reactions[0].k_r - 1.0).abs() < 1e-12);
    emit_log("bd053_08_honest_pair.jsonl", &lines);
}
