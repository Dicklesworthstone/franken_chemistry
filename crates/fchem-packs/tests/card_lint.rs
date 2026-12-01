//! BD-053.05: the species-thermo and kinetics card lint (G-VV-CG0-09's M0 lint arm). A consistent NASA-9 card passes;
//! a kinetics card with no declared rate convention fails; one failing fixture per remaining check (ds/dT ≠ c_p/T,
//! g ≠ h − Ts, a boundary jump above the declared bound, k_f/k_r ≠ K_c, and a malformed card) fails and names its
//! check; random consistent NASA-9 sets pass every species check at every evaluation point.
//!
//! The N2 card is NASA Glenn's (McBride, Zehe and Gordon 2002, NASA/TP-2002-211556; coefficients as published for
//! "N2 Ref-Elm. Gurvich,1978", ranges 200–1000–6000–20000 K); the declared boundary bound 1e-6 is this fixture's, above
//! the published set's largest jump (about 3e-7, at 6000 K).
//!
//! Green does NOT prove: that a card is true (a consistent card can be wrong); the bridge arm (`fchem-thermo-bridge`,
//! M2) or CG0-05 itself (M2); bit-identical replay across ISAs (`ln` and `exp` are the platform's; same-isa).

mod support;

use fchem_packs::lint::card::{
    CardCheck, CardReport, INTERIOR_POINTS, KineticsCard, SPECIES_TOL, SpeciesCard, ThermoRange,
    lint_kinetics, lint_species,
};
use std::time::Instant;
use support::{CASES, Line, Rng, b3, case_seed, emit as emit_log, json_str, master_seed};

const N2: &str = include_str!("fixtures/cg0_09/n2_nasa9.tsv");
const A2B_M3: &str = include_str!("fixtures/cg0_09/a2b_honest_mol_m3.tsv");
const NO_CONVENTION: &str = include_str!("fixtures/cg0_09/a2b_no_convention.tsv");

/// One line per check the report evaluated, with its worst residual, and one per finding.
fn card_lines(report: &CardReport, input: &[u8], started: Instant) -> Vec<String> {
    let mut lines = Vec::new();
    for (check, worst) in &report.worst {
        let failed = report.failed(*check);
        let mut line = Line::check(
            "BD-053.05",
            format!("lint/cg0-09/{}", check.as_str()),
            started,
        )
        .input("card", b3(input))
        .extra("card_id", json_str(&report.card))
        .extra("worst_residual", json_str(&format!("{:e}", worst.residual)))
        .extra("at", json_str(&worst.at));
        if failed {
            line = line.refused(
                &report
                    .findings
                    .iter()
                    .find(|f| f.check == *check)
                    .expect("finding")
                    .refusal,
            );
        }
        lines.push(line.render());
    }
    for f in report
        .findings
        .iter()
        .filter(|f| !report.worst.contains_key(&f.check))
    {
        lines.push(
            Line::check(
                "BD-053.05",
                format!("lint/cg0-09/{}", f.check.as_str()),
                started,
            )
            .input("card", b3(input))
            .extra("card_id", json_str(&report.card))
            .refused(&f.refusal)
            .render(),
        );
    }
    lines
}

/// The failing checks of a report, each finding's reason naming its check.
fn failing(report: &CardReport) -> Vec<CardCheck> {
    let mut out: Vec<CardCheck> = report.findings.iter().map(|f| f.check).collect();
    for f in &report.findings {
        assert!(
            f.refusal.reason.contains(f.check.as_str()),
            "{} does not name {}",
            f.refusal.reason,
            f.check.as_str()
        );
        assert_eq!(
            f.refusal.code(),
            None,
            "the plan names no §29.6 code for CG0-09"
        );
    }
    out.dedup();
    out
}

#[test]
fn card_unit_consistent_nasa9_card_passes() {
    let started = Instant::now();
    let card = SpeciesCard::parse(N2).expect("N2 card parses");
    assert_eq!(card.ranges.len(), 3);
    assert_eq!(card.ranges[0].points().len(), INTERIOR_POINTS + 2);
    let report = lint_species(&card);
    assert!(report.passed(), "{:#?}", report.findings);
    for check in [CardCheck::DhDt, CardCheck::DsDt, CardCheck::Gibbs] {
        let worst = &report.worst[&check];
        assert!(worst.residual <= SPECIES_TOL, "{check:?} {worst:?}");
    }
    // The NASA-9 values reproduce the published standard entropy, S°(298.15 K) = 191.609 J/(mol·K).
    let s298 = card.ranges[0].s_over_r(298.15) * fchem_packs::lint::card::R;
    assert!((s298 - 191.609).abs() < 0.01, "S(298.15) = {s298}");
    // The explicit-form encoding round-trips and lints the same.
    let again = SpeciesCard::parse(&card.encode()).expect("round trip");
    assert_eq!(again, card);
    assert!(lint_species(&again).passed());
    emit_log(
        "bd053_05_nasa9.jsonl",
        &card_lines(&report, N2.as_bytes(), started),
    );
}

#[test]
fn card_unit_kinetics_card_without_rate_convention_fails() {
    let started = Instant::now();
    let card = KineticsCard::parse(NO_CONVENTION).expect("parses");
    assert!(card.convention.is_none());
    let report = lint_kinetics(&card);
    assert_eq!(failing(&report), vec![CardCheck::RateConvention]);
    let honest = lint_kinetics(&KineticsCard::parse(A2B_M3).expect("parses"));
    assert!(honest.passed(), "{:#?}", honest.findings);
    let mut lines = card_lines(&report, NO_CONVENTION.as_bytes(), started);
    lines.extend(card_lines(&honest, A2B_M3.as_bytes(), started));
    emit_log("bd053_05_convention.jsonl", &lines);
}

#[test]
fn card_unit_each_remaining_check_fails_on_its_fixture_and_names_it() {
    let started = Instant::now();
    let n2 = SpeciesCard::parse(N2).expect("N2");
    let mut lines = Vec::new();
    let mut species = Vec::new();
    // s-coefficients with ds/dT ≠ c_p/T (and so g ≠ h − Ts as well): the T coefficient of S/R in the top range off by
    // 1 ppm, its constant moved to keep S/R continuous at 6000 K so only the identities break.
    let mut ds = n2.clone();
    ds.id = "n2-ds-dt-off".into();
    let delta = ds.ranges[2].s[4] * 1e-6;
    ds.ranges[2].s[4] += delta;
    ds.ranges[2].s[3] -= delta * 6000.0;
    species.push((ds, vec![CardCheck::DsDt, CardCheck::Gibbs]));
    // g ≠ h − Ts alone: the constant of G/R moved by 1.
    let mut gibbs = n2.clone();
    gibbs.id = "n2-gibbs-off".into();
    gibbs.ranges[1].g[3] += 1.0;
    species.push((gibbs, vec![CardCheck::Gibbs]));
    // A boundary jump above the declared bound: the published set's ~3e-7 jump at 6000 K against a 1e-9 bound.
    let mut jump = n2.clone();
    jump.id = "n2-bound-tight".into();
    jump.boundary_bound = Some(1e-9);
    species.push((jump, vec![CardCheck::BoundaryJump]));
    // A malformed card: ranges that are not contiguous.
    let mut gap = n2.clone();
    gap.id = "n2-gap".into();
    gap.ranges[1].t_lo = 1001.0;
    species.push((gap, vec![CardCheck::Structure]));
    for (card, expected) in species {
        let report = lint_species(&card);
        assert_eq!(failing(&report), expected, "{}", card.id);
        lines.extend(card_lines(&report, card.encode().as_bytes(), started));
    }
    // k_f/k_r off K_c by a relative 1e-9 under its declared convention.
    let mut off = KineticsCard::parse(A2B_M3).expect("A2B");
    off.id = "a2b-off".into();
    off.reactions[0].k_r *= 1.0 + 1e-9;
    let report = lint_kinetics(&off);
    assert_eq!(failing(&report), vec![CardCheck::DetailedBalance]);
    assert!(report.findings[0].residual > 1e-12 && report.findings[0].residual < 1e-8);
    lines.extend(card_lines(&report, off.encode().as_bytes(), started));
    emit_log("bd053_05_failing.jsonl", &lines);
}

/// Malformed or extreme cards fail closed instead of passing or panicking:
/// - a card whose terms are finite but whose term-magnitude sum overflows (c_p/R = 1e308 with dh/dT = 1.5e308, g
///   consistent with that h) is not "consistent": an infinite scale must not divide the 5e307 mismatch down to 0;
/// - a reaction order whose conversion exponent 1 − n does not fit an i32 refuses the conversion, and one that just
///   fits (n = 2^31) converts without overflowing;
/// - a range that states an `s` set and then a `nasa9` line is refused: the `nasa9` line would silently replace it.
#[test]
fn card_unit_overflowing_terms_huge_orders_and_mixed_range_forms_fail_closed() {
    let started = Instant::now();
    let mut lines = Vec::new();
    let huge = SpeciesCard {
        id: "overflowing-scale".into(),
        boundary_bound: Some(1e-6),
        ranges: vec![ThermoRange {
            t_lo: 1.0,
            t_hi: 1.1,
            cp: [0.0, 0.0, 1e308, 0.0, 0.0, 0.0, 0.0],
            // H/R = 1.5e308·T, so dh/dT = 1.5·c_p: inconsistent by 5e307.
            h: [0.0, 0.0, 0.0, 1.5e308, 0.0, 0.0, 0.0, 0.0],
            s: [0.0, 0.0, 1e308, 0.0, 0.0, 0.0, 0.0, 0.0],
            // G/R = H/R − T·S/R for that h and s: −1e308·T ln T + 1.5e308·T.
            g: [0.0, 0.0, -1e308, 0.0, 1.5e308, 0.0, 0.0, 0.0, 0.0],
        }],
    };
    let report = lint_species(&huge);
    assert!(
        report.failed(CardCheck::DhDt),
        "dh/dT = 1.5 c_p passed: {:#?}",
        report.worst
    );
    assert!(!report.passed());
    lines.extend(card_lines(&report, huge.encode().as_bytes(), started));

    let huge_order = |n: u32| {
        format!(
            "fchem.kinetics-card.v1\ncard\thuge-order\ntemperature\t298.15\nrate_convention\tconcentration\tmol/L\n\
             standard\tA\t1\tmol/L\nstandard\tB\t1\tmol/L\nreaction\tr\tA:{n}\tB:1\t0\t1\t1\n"
        )
    };
    // n = 2^31: the exponent 1 − n = −2147483647 fits an i32, so the card converts (k_f = 1000^(1−n) underflows to
    // 0) and nothing panics; an i32 order sum read n as i32::MIN and overflowed computing 1 − n.
    let text = huge_order(1 << 31);
    let converted = KineticsCard::parse(&text)
        .expect("parses: coefficients are u32")
        .in_unit(fchem_packs::lint::card::ConcUnit::MolPerM3)
        .expect("1 − 2^31 fits an i32");
    assert_eq!(
        (converted.reactions[0].k_f, converted.reactions[0].k_r),
        (0.0, 1.0)
    );
    // n = u32::MAX: 1 − n does not fit an i32, so the conversion is refused; an i32 order sum read n as −1 and
    // silently scaled k_f by 1000² instead.
    let order = huge_order(u32::MAX);
    let card = KineticsCard::parse(&order).expect("parses: coefficients are u32");
    let refusal = card
        .in_unit(fchem_packs::lint::card::ConcUnit::MolPerM3)
        .expect_err("an exponent past i32 refuses the conversion");
    assert_eq!(refusal.rule, fchem_packs::Rule::CardLint, "{refusal}");
    lines.push(
        Line::check("BD-053.05", "lint/cg0-09/structure", started)
            .input("card", b3(order.as_bytes()))
            .refused(&refusal)
            .render(),
    );

    let n2_first = N2
        .lines()
        .find(|l| l.starts_with("nasa9\t"))
        .expect("N2 nasa9 line");
    let mixed = format!(
        "fchem.species-thermo-card.v1\ncard\tmixed-forms\nboundary_jump_bound\t1e-6\nrange\t200.0\t1000.0\n\
         s\t0\t0\t0\t0\t0\t0\t0\t0\n{n2_first}\n"
    );
    let refusal = SpeciesCard::parse(&mixed).expect_err("an s set and a nasa9 line in one range");
    assert_eq!(refusal.rule, fchem_packs::Rule::CardLint, "{refusal}");
    lines.push(
        Line::check("BD-053.05", "lint/cg0-09/structure", started)
            .input("card", b3(mixed.as_bytes()))
            .refused(&refusal)
            .render(),
    );
    emit_log("bd053_05_fail_closed.jsonl", &lines);
}

fn uniform(rng: &mut Rng, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * (rng.below(1 << 52) as f64 / (1u64 << 52) as f64)
}

/// A random NASA-9 range over [lo, hi] whose c_p/R stays positive: a₃ in [2.5, 10] and every other term at most a
/// tenth of a₃ in magnitude anywhere on the range, so c_p/R ≥ 0.4·a₃; b₁ and b₂ random.
fn random_range(rng: &mut Rng, lo: f64, hi: f64) -> ThermoRange {
    let a3 = uniform(rng, 2.5, 10.0);
    let mut a = [0.0; 7];
    for (slot, power) in [(0usize, -2i32), (1, -1), (3, 1), (4, 2), (5, 3), (6, 4)] {
        let scale = lo.powi(power).abs().max(hi.powi(power).abs());
        a[slot] = uniform(rng, -1.0, 1.0) * 0.1 * a3 / scale;
    }
    a[2] = a3;
    ThermoRange::from_nasa9(
        lo,
        hi,
        a,
        uniform(rng, -1e5, 1e5),
        uniform(rng, -100.0, 100.0),
    )
}

/// Property: random consistent NASA-9 sets (one to three contiguous ranges) pass every species check at every
/// evaluation point. The ranges are independent, so the declared boundary bound is set wide (1e300): the boundary
/// check is the failing fixtures' business, not this property's.
#[test]
fn card_property_random_consistent_nasa9_sets_pass_every_species_check() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0053_0008);
    let mut worst = 0.0_f64;
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let mut t = uniform(&mut rng, 100.0, 2000.0);
        let mut ranges = Vec::new();
        for _ in 0..1 + rng.index(3) {
            let hi = t + uniform(&mut rng, 200.0, 5000.0);
            ranges.push(random_range(&mut rng, t, hi));
            t = hi;
        }
        for r in &ranges {
            for p in r.points() {
                assert!(r.cp_over_r(p) > 0.0, "seed {seed}: c_p/R <= 0 at {p}");
            }
        }
        let card = SpeciesCard {
            id: format!("random-{case}"),
            boundary_bound: Some(1e300),
            ranges,
        };
        let report = lint_species(&card);
        if let Some(f) = report.findings.first() {
            panic!(
                "seed {seed}: {} at {} residual {:e}",
                f.check.as_str(),
                f.at,
                f.residual
            );
        }
        for check in [CardCheck::DhDt, CardCheck::DsDt, CardCheck::Gibbs] {
            worst = worst.max(report.worst[&check].residual);
        }
    }
    let line = Line::check("BD-053.05", "lint/cg0-09/property", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .extra("worst_residual", json_str(&format!("{worst:e}")))
        .render();
    emit_log("bd053_05_property.jsonl", &[line]);
}
