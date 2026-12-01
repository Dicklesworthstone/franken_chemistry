//! BD-032.03 (interval molar mass) and the enclosure arm of BD-032.07.
//!
//! Green proves: fixed count vectors give the hand-computed exact bounds and an fs-ivl enclosure that contains them
//! within a few ulps; for 1,000 seeded random count vectors and in-interval point weights, the point molar mass lies
//! inside both enclosures; a planted midpoint (point-value) molar mass is caught by the same property; refusals fire.
//! Green does NOT prove: anything about a sample's purity, identity or isotopic composition (G-ID-92), or that the
//! enclosure is admitted (`Verified` is minted only by fchem-admit, BD-050).

mod support;

use fchem_elements::molar_mass::{
    ElementCounts, MAX_EXACT_COUNT, MassEnclosure, MolarMassUnit, molar_mass,
    relative_molecular_mass,
};
use fchem_elements::table::AtomicWeightTable;
use fchem_elements::{Element, Rational, RationalInterval, RefusalCode};
use std::time::Instant;
use support::Rng;

fn r(text: &str) -> Rational {
    text.parse().unwrap()
}

fn counts(pairs: &[(&str, i128)]) -> ElementCounts {
    pairs
        .iter()
        .map(|(symbol, count)| (Element::parse(symbol).unwrap(), *count))
        .collect()
}

fn table() -> &'static AtomicWeightTable {
    AtomicWeightTable::pinned().unwrap()
}

/// The f64 enclosure contains `value` exactly (compared as rationals, never through float formatting).
fn f64_contains(enclosure: &MassEnclosure, value: Rational) -> bool {
    let lo = Rational::from_f64_exact(enclosure.enclosure().lo()).unwrap();
    let hi = Rational::from_f64_exact(enclosure.enclosure().hi()).unwrap();
    lo <= value && value <= hi
}

fn ulps_between(a: f64, b: f64) -> u64 {
    (a.to_bits() as i64 - b.to_bits() as i64).unsigned_abs()
}

#[test]
fn water_bounds_equal_the_outward_rounded_sum_of_the_table_bounds() {
    let water = relative_molecular_mass(table(), &counts(&[("H", 2), ("O", 1)])).unwrap();
    // 2 × [1.00784, 1.00811] + [15.99903, 15.99977], by hand.
    assert_eq!(
        water.exact(),
        RationalInterval::new(r("18.01471"), r("18.01599")).unwrap()
    );
    assert!(f64_contains(&water, r("18.01471")) && f64_contains(&water, r("18.01599")));
    // Outward rounding widens each bound by a few ulps at most: three fs-ivl operations here.
    let lo = fchem_elements::molar_mass::f64_at_or_below(r("18.01471")).unwrap();
    let hi = fchem_elements::molar_mass::f64_at_or_above(r("18.01599")).unwrap();
    assert!(water.enclosure().lo() <= lo && ulps_between(water.enclosure().lo(), lo) <= 8);
    assert!(water.enclosure().hi() >= hi && ulps_between(water.enclosure().hi(), hi) <= 8);
}

#[test]
fn fixed_count_vectors_match_hand_sums() {
    // CO2: [12.0096, 12.0116] + 2 × [15.99903, 15.99977].
    let co2 = relative_molecular_mass(table(), &counts(&[("C", 1), ("O", 2)])).unwrap();
    assert_eq!(
        co2.exact(),
        RationalInterval::new(r("44.00766"), r("44.01114")).unwrap()
    );
    // NaCl: 22.98976928(2) + [35.446, 35.457].
    let nacl = relative_molecular_mass(table(), &counts(&[("Na", 1), ("Cl", 1)])).unwrap();
    assert_eq!(
        nacl.exact(),
        RationalInterval::new(r("58.43576926"), r("58.44676930")).unwrap()
    );
    // Zero counts contribute nothing.
    let with_zero =
        relative_molecular_mass(table(), &counts(&[("C", 1), ("O", 2), ("Fe", 0)])).unwrap();
    assert_eq!(with_zero.exact(), co2.exact());
}

#[test]
fn molar_mass_is_relative_mass_times_the_pinned_molar_mass_constant() {
    let f2 = counts(&[("F", 2)]);
    let mr = relative_molecular_mass(table(), &f2).unwrap();
    let m_u = table().molar_mass_constant().interval_g_per_mol;
    let grams = molar_mass(table(), &f2, MolarMassUnit::GramPerMole).unwrap();
    assert_eq!(grams.exact(), mr.exact().checked_mul(m_u).unwrap());
    // For F2 the M_u correction is wider than the table's own half-width: Mr × 1 g/mol would not enclose it.
    assert!(grams.exact().lo() < mr.exact().lo() && grams.exact().hi() > mr.exact().hi());
    let kilograms = molar_mass(table(), &f2, MolarMassUnit::KilogramPerMole).unwrap();
    let thousand = RationalInterval::point(Rational::integer(1000));
    assert_eq!(
        kilograms.exact().checked_mul(thousand).unwrap(),
        grams.exact()
    );
    assert!(f64_contains(&grams, grams.exact().lo()) && f64_contains(&grams, grams.exact().hi()));
    assert!(
        f64_contains(&kilograms, kilograms.exact().lo())
            && f64_contains(&kilograms, kilograms.exact().hi())
    );
}

#[test]
fn refusals_are_typed() {
    let unknown = relative_molecular_mass(table(), &counts(&[("Tc", 1), ("O", 4)])).unwrap_err();
    assert_eq!(unknown.code, RefusalCode::UnknownElement);
    assert!(unknown.reason.contains("Tc"));
    for bad in [counts(&[]), counts(&[("H", 0)]), counts(&[("H", -1)])] {
        assert_eq!(
            relative_molecular_mass(table(), &bad).unwrap_err().code,
            RefusalCode::CompositionUnclosed
        );
    }
    let huge =
        relative_molecular_mass(table(), &counts(&[("H", MAX_EXACT_COUNT + 1)])).unwrap_err();
    assert_eq!(huge.code, RefusalCode::Overflow);
    assert!(relative_molecular_mass(table(), &counts(&[("H", MAX_EXACT_COUNT)])).is_ok());
}

/// A point inside `interval`: lo + (hi − lo) × k / 1000.
fn point_inside(interval: RationalInterval, k: i128) -> Rational {
    let width = interval.hi().checked_sub(interval.lo()).unwrap();
    interval
        .lo()
        .checked_add(width.checked_mul(Rational::new(k, 1000).unwrap()).unwrap())
        .unwrap()
}

type MassFn = fn(&AtomicWeightTable, &ElementCounts) -> fchem_elements::Result<MassEnclosure>;

/// The enclosure property over `cases` seeded random cases. Returns the first counterexample, if any.
fn enclosure_property(mass: MassFn, seed: u64, cases: usize) -> Result<(), String> {
    let weighted: Vec<Element> = table().weights().map(|w| w.element).collect();
    let mut rng = Rng::new(seed);
    for case in 0..cases {
        let mut vector = ElementCounts::new();
        for _ in 0..rng.range(1, 6) {
            let element = weighted[rng.below(weighted.len() as u64) as usize];
            vector.insert(element, rng.range(1, 10_000));
        }
        // Endpoints (k = 0, 1000) are drawn deliberately often: they are where a shrunk interval fails first.
        let mut point = Rational::ZERO;
        let mut points = Vec::new();
        for (element, count) in &vector {
            let k = match rng.below(4) {
                0 => 0,
                1 => 1000,
                _ => rng.range(0, 1000),
            };
            let p = point_inside(
                table().standard_atomic_weight(*element).unwrap().interval,
                k,
            );
            points.push((element.symbol(), p.to_string()));
            point = point
                .checked_add(p.checked_mul(Rational::integer(*count)).unwrap())
                .unwrap();
        }
        let enclosure = mass(table(), &vector).map_err(|e| format!("case {case}: {e}"))?;
        if !enclosure.contains(point) || !f64_contains(&enclosure, point) {
            return Err(format!(
                "seed {seed} case {case}: counts {vector:?} points {points:?} point mass {point} \
                 exact {} f64 [{}, {}]",
                enclosure.exact(),
                enclosure.enclosure().lo(),
                enclosure.enclosure().hi()
            ));
        }
    }
    Ok(())
}

#[test]
fn property_interval_molar_mass_encloses_every_point_value() {
    let started = Instant::now();
    let seed = support::master_seed(0x0b0d_0320_3000_0001);
    let outcome = enclosure_property(relative_molecular_mass, seed, 1_000);
    let line = support::LogLine {
        bead: "BD-032.03",
        journey: None,
        stage: "elements/molar-mass/enclosure-property",
        inputs: format!("{{\"seed\":{seed},\"cases\":1000}}"),
        outcome: support::json_str(if outcome.is_ok() { "pass" } else { "fail" }),
        refusal: None,
        started,
    };
    support::emit("bd-032.03-enclosure.jsonl", &[line.render()]);
    if let Err(counterexample) = outcome {
        panic!("enclosure property failed: {counterexample}");
    }
}

/// Planted defect (BD-032.07 enclosure arm): a molar mass that returns the midpoint as a point interval.
fn planted_midpoint_mass(
    table: &AtomicWeightTable,
    counts: &ElementCounts,
) -> fchem_elements::Result<MassEnclosure> {
    let honest = relative_molecular_mass(table, counts)?;
    let mid = honest
        .exact()
        .lo()
        .checked_add(honest.exact().hi())?
        .checked_div(Rational::integer(2))?;
    MassEnclosure::from_exact(RationalInterval::point(mid))
}

#[test]
fn planted_midpoint_molar_mass_is_caught_by_the_enclosure_property() {
    let started = Instant::now();
    let seed = support::master_seed(0x0b0d_0320_3000_0001);
    let detected = enclosure_property(planted_midpoint_mass, seed, 1_000);
    let line = support::LogLine {
        bead: "BD-032.07",
        journey: None,
        stage: "enclosure/midpoint/planted",
        inputs: format!("{{\"seed\":{seed},\"cases\":1000}}"),
        outcome: support::json_str(if detected.is_err() {
            "detected"
        } else {
            "plant not detected"
        }),
        refusal: None,
        started,
    };
    support::emit("bd-032.07-enclosure-planted.jsonl", &[line.render()]);
    assert!(
        detected.is_err(),
        "plant not detected: a midpoint molar mass passed the enclosure property"
    );
}
