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

/// One number cell respelled as the same decimal with its point moved and its exponent adjusted. It is the same
/// decimal value, so `str::parse` gives the same double.
fn respell(cell: &str, shift: i64) -> String {
    let (sign, body) = cell.strip_prefix('-').map_or(("", cell), |b| ("-", b));
    let (mantissa, exp) = body
        .split_once(['e', 'E'])
        .map_or((body, 0), |(m, e)| (m, e.parse::<i64>().unwrap()));
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{int}{frac}");
    // value = digits × 10^(exp − frac.len()); write it as (digits × 10^-k) × 10^(exp − frac.len() + k).
    let k = (frac.len() as i64 + shift).max(0) as usize;
    let padded = format!("{digits:0>width$}", width = k + 1);
    let (whole, part) = padded.split_at(padded.len() - k);
    let e = exp - frac.len() as i64 + k as i64;
    let number = if part.is_empty() {
        whole.to_owned()
    } else {
        format!("{whole}.{part}")
    };
    if e == 0 {
        format!("{sign}{number}")
    } else {
        format!("{sign}{number}e{e}")
    }
}

/// FW-60.02d: the null runs of G-VV-CG0-09's lint arm.
/// - Kinetics: 1,024 seeded honest pairs aA ⇌ bB. Each draws the temperature, ΔG°, k_f, the stoichiometry and the
///   rate unit. Each species' standard is written as 1000 mol/m3 or 1 mol/L, which are equal. k_r = k_f/K_c is
///   computed here from the definition, with the lint's pinned R. Each card is linted as written and after `in_unit`
///   to the other unit: two variants.
/// - Species: 1,024 respellings of the honest NASA-9 card, where every number keeps its decimal value with its point
///   and exponent moved.
///
/// A false alarm is a failed lint. The planted checks:
/// - PD-412, which drops c°, must fail on every pair where c° does not cancel: mol/m3 with a ≠ b;
/// - a text-dependent check must alarm on every respelling.
#[test]
fn fw60_02d_cg0_09_null_variants() {
    use fchem_packs::lint::card::R;
    const CARDS: usize = 1_024;
    let seed = support::master_seed(600_214);
    let mut rng = support::Rng::new(seed);
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut pd412_applicable, mut pd412_alarms) = (0usize, 0usize);
    for case in 0..CARDS {
        let (a, b) = (1 + rng.below(3) as i32, 1 + rng.below(3) as i32);
        let (unit, c0) = if rng.below(2) == 0 {
            ("mol/m3", 1000.0f64)
        } else {
            ("mol/L", 1.0)
        };
        let t = format!("{}.{:02}", 250 + rng.below(1250), rng.below(100));
        let delta_g = rng.below(100_001) as i64 - 50_000;
        let k_f = format!("{}e{}", 1 + rng.below(9_999), rng.below(7) as i64 - 3);
        let (t_val, k_f_val): (f64, f64) = (t.parse().unwrap(), k_f.parse().unwrap());
        let ln_ka = -(delta_g as f64) / (R * t_val);
        let ln_kc = ln_ka + f64::from(b - a) * c0.ln();
        let k_r = (k_f_val.ln() - ln_kc).exp();
        let standard = |sp: &str, rng: &mut support::Rng| {
            if rng.below(2) == 0 {
                format!("standard\t{sp}\t1000\tmol/m3\n")
            } else {
                format!("standard\t{sp}\t1\tmol/L\n")
            }
        };
        let (sa, sb) = (standard("A", &mut rng), standard("B", &mut rng));
        let standards = if rng.below(2) == 0 {
            format!("{sa}{sb}")
        } else {
            format!("{sb}{sa}")
        };
        let card = |k_r: f64| {
            format!(
                "fchem.kinetics-card.v1\ncard\tnull-{case}\ntemperature\t{t}\nrate_convention\tconcentration\t{unit}\n\
                 {standards}reaction\tr\tA:{a}\tB:{b}\t{delta_g}\t{k_f}\t{k_r:e}\n"
            )
        };
        let honest = KineticsCard::parse(&card(k_r)).expect("honest card parses");
        let other = if unit == "mol/m3" {
            ConcUnit::MolPerL
        } else {
            ConcUnit::MolPerM3
        };
        for report in [
            lint_kinetics(&honest),
            lint_kinetics(&honest.in_unit(other).expect("converts")),
        ] {
            variants += 1;
            if !report.passed() {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!(
                        "kinetics case {case}: {:#?}\n{}",
                        report.findings,
                        card(k_r)
                    ));
                }
            }
        }
        // PD-412: k_r = k_f/K_a, the standard-concentration factor dropped.
        let planted =
            KineticsCard::parse(&card((k_f_val.ln() - ln_ka).exp())).expect("planted card parses");
        if unit == "mol/m3" && a != b {
            pd412_applicable += 1;
            pd412_alarms += usize::from(lint_kinetics(&planted).failed(CardCheck::DetailedBalance));
        }
    }
    let (mut text_alarms, mut respelled) = (0usize, 0usize);
    for case in 0..CARDS {
        let text: String = N2
            .lines()
            .map(|line| {
                let mut cells: Vec<String> = line.split('\t').map(str::to_owned).collect();
                if matches!(cells[0].as_str(), "range" | "nasa9" | "boundary_jump_bound") {
                    for cell in cells.iter_mut().skip(1) {
                        *cell = respell(cell, rng.below(9) as i64 - 4);
                    }
                }
                cells.join("\t") + "\n"
            })
            .collect();
        respelled += 1;
        variants += 1;
        match SpeciesCard::parse(&text) {
            Ok(card) if lint_species(&card).passed() => {}
            other => {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!("species case {case}: {other:?}\n{text}"));
                }
            }
        }
        text_alarms += usize::from(text != N2);
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CG0-09\"],\"kinetics_cards\":{CARDS},\"species_respellings\":{respelled},\
         \"variants\":{variants},\"false_alarms\":{false_alarms},\"planted_pd412_applicable\":{pd412_applicable},\
         \"planted_pd412_alarms\":{pd412_alarms},\"planted_text_alarms\":{text_alarms}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert_eq!(
        pd412_alarms, pd412_applicable,
        "PD-412 passed where c° does not cancel"
    );
    assert!(pd412_applicable > 0 && text_alarms > 0);
}
