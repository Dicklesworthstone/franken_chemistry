//! BD-032.07: the G-VV-CG3-04 fixture (unit-system invariance through the atomic-weight data path).
//!
//! Honest arm: the molar mass constant supplied as an SI input (kg/mol) and as a g/mol input gives the same molar
//! mass, exactly in rationals and within 4 ulp per conversion in fs-ivl `f64`, in both output units.
//! Planted arm: a g/mol vs kg/mol mislabel (the g/mol number tagged kg/mol, and the reverse) must be detected by the
//! same invariance check; on the stored pack, the same slip refuses at load (tests/table.rs).
//! Green does NOT prove: the kcal/kJ arm (PD-29), which is fchem-packs' (BD-052).

mod support;

use fchem_elements::molar_mass::{
    ElementCounts, MassEnclosure, MolarMassUnit, UnitInterval, convert, molar_mass_with,
};
use fchem_elements::table::AtomicWeightTable;
use fchem_elements::{Element, Rational, RationalInterval};
use std::time::Instant;

const ULP_PER_CONVERSION: u64 = 4;

fn counts(pairs: &[(&str, i128)]) -> ElementCounts {
    pairs
        .iter()
        .map(|(s, n)| (Element::parse(s).unwrap(), *n))
        .collect()
}

fn fixtures() -> Vec<(&'static str, ElementCounts)> {
    vec![
        ("water", counts(&[("H", 2), ("O", 1)])),
        ("difluorine", counts(&[("F", 2)])),
        (
            "caesium-phosphate",
            counts(&[("Cs", 3), ("P", 1), ("O", 4)]),
        ),
        ("uranium-hexafluoride", counts(&[("U", 1), ("F", 6)])),
        ("butanediol", counts(&[("C", 4), ("H", 10), ("O", 2)])),
    ]
}

fn ulps(a: f64, b: f64) -> u64 {
    (a.to_bits() as i64 - b.to_bits() as i64).unsigned_abs()
}

/// The CG3-04 check: two routes to one quantity agree exactly (rational) and within the ulp budget (f64).
fn invariant(a: &MassEnclosure, b: &MassEnclosure, conversions: u64) -> Result<(), String> {
    if a.exact() != b.exact() {
        return Err(format!(
            "exact enclosures differ: {} vs {}",
            a.exact(),
            b.exact()
        ));
    }
    let budget = ULP_PER_CONVERSION * conversions;
    let (lo, hi) = (
        ulps(a.enclosure().lo(), b.enclosure().lo()),
        ulps(a.enclosure().hi(), b.enclosure().hi()),
    );
    if lo > budget || hi > budget {
        return Err(format!(
            "f64 bounds differ by {lo}/{hi} ulp, budget {budget}"
        ));
    }
    Ok(())
}

fn m_u_inputs(table: &AtomicWeightTable) -> (UnitInterval, UnitInterval) {
    let grams = table.molar_mass_constant().interval_g_per_mol;
    let thousand = RationalInterval::point(Rational::integer(1000));
    let kilograms = grams.checked_div(thousand).unwrap();
    (
        UnitInterval {
            value: grams,
            unit: MolarMassUnit::GramPerMole,
        },
        UnitInterval {
            value: kilograms,
            unit: MolarMassUnit::KilogramPerMole,
        },
    )
}

#[test]
fn cg3_04_honest_si_and_gram_inputs_agree_through_runtime_paths() {
    let started = Instant::now();
    let table = AtomicWeightTable::pinned().unwrap();
    let (grams, si) = m_u_inputs(table);
    let mut lines = Vec::new();
    for (name, vector) in fixtures() {
        for out in [MolarMassUnit::GramPerMole, MolarMassUnit::KilogramPerMole] {
            let via_grams = molar_mass_with(table, &vector, grams, out).unwrap();
            let via_si = molar_mass_with(table, &vector, si, out).unwrap();
            // The SI route converts its input once more than the g/mol route; allow up to two conversions.
            invariant(&via_grams, &via_si, 2)
                .unwrap_or_else(|e| panic!("{name} in {}: {e}", out.symbol()));
            // Round trip through the other unit and back: two more conversions.
            let other = match out {
                MolarMassUnit::GramPerMole => MolarMassUnit::KilogramPerMole,
                MolarMassUnit::KilogramPerMole => MolarMassUnit::GramPerMole,
            };
            let there = convert(via_grams, out, other).unwrap();
            let back = convert(there, other, out).unwrap();
            assert_eq!(back.exact(), via_grams.exact(), "{name}");
            assert!(back.enclosure().lo() <= via_grams.enclosure().lo());
            assert!(back.enclosure().hi() >= via_grams.enclosure().hi());
            invariant(&back, &via_grams, 2).unwrap_or_else(|e| panic!("{name} round trip: {e}"));
        }
        lines.push(
            support::LogLine {
                bead: "BD-032.07",
                journey: None,
                stage: "G-VV-CG3-04/unit-invariance/honest",
                inputs: format!("{{\"fixture\":{}}}", support::json_str(name)),
                outcome: "\"pass\"".to_owned(),
                refusal: None,
                started,
            }
            .render(),
        );
    }
    support::emit("bd-032.07-cg3-04-honest.jsonl", &lines);
}

#[test]
fn cg3_04_planted_gram_kilogram_mislabel_is_detected() {
    let started = Instant::now();
    let table = AtomicWeightTable::pinned().unwrap();
    let (grams, si) = m_u_inputs(table);
    // The slip: a number in one unit carried under the other unit's tag.
    let grams_tagged_si = UnitInterval {
        value: grams.value,
        unit: MolarMassUnit::KilogramPerMole,
    };
    let si_tagged_grams = UnitInterval {
        value: si.value,
        unit: MolarMassUnit::GramPerMole,
    };
    let mut lines = Vec::new();
    for (name, vector) in fixtures() {
        let reference = molar_mass_with(table, &vector, grams, MolarMassUnit::GramPerMole).unwrap();
        for (plant, input) in [
            ("g/mol tagged kg/mol", grams_tagged_si),
            ("kg/mol tagged g/mol", si_tagged_grams),
        ] {
            let planted =
                molar_mass_with(table, &vector, input, MolarMassUnit::GramPerMole).unwrap();
            let verdict = invariant(&reference, &planted, 2);
            lines.push(
                support::LogLine {
                    bead: "BD-032.07",
                    journey: None,
                    stage: "G-VV-CG3-04/unit-invariance/planted",
                    inputs: format!(
                        "{{\"fixture\":{},\"plant\":{}}}",
                        support::json_str(name),
                        support::json_str(plant)
                    ),
                    outcome: support::json_str(if verdict.is_err() {
                        "detected"
                    } else {
                        "plant not detected"
                    }),
                    refusal: None,
                    started,
                }
                .render(),
            );
            assert!(verdict.is_err(), "plant not detected: {name} with {plant}");
        }
    }
    support::emit("bd-032.07-cg3-04-planted.jsonl", &lines);
}

/// FW-60.02d: the honest arm's null run, over 1,024 seeded formulas instead of five. Each formula gives four
/// variants: in both output units, M_u entered in g/mol against kg/mol, and a round trip through the other unit. A
/// false alarm is an invariance failure on a variant. The planted mislabel, the g/mol number tagged kg/mol, must fail
/// on the same formulas, which shows the variants reach the check.
#[test]
fn fw60_02d_cg3_04_null_variants_over_seeded_formulas() {
    const ELEMENTS: [&str; 20] = [
        "H", "C", "N", "O", "F", "Na", "Mg", "Al", "Si", "P", "S", "Cl", "K", "Ca", "Fe", "Cu",
        "Zn", "Br", "I", "U",
    ];
    const FORMULAS: usize = 1_024;
    let seed = support::master_seed(600_211);
    let mut rng = support::Rng::new(seed);
    let table = AtomicWeightTable::pinned().unwrap();
    let (grams, si) = m_u_inputs(table);
    let mislabel = UnitInterval {
        value: grams.value,
        unit: MolarMassUnit::KilogramPerMole,
    };
    let (mut variants, mut false_alarms, mut planted, mut first) =
        (0usize, 0usize, 0usize, Vec::new());
    for _ in 0..FORMULAS {
        let mut picked: Vec<(&str, i128)> = Vec::new();
        for _ in 0..1 + rng.below(5) {
            let element = ELEMENTS[rng.below(ELEMENTS.len() as u64) as usize];
            if picked.iter().all(|(e, _)| *e != element) {
                picked.push((element, rng.range(1, 60)));
            }
        }
        let vector = counts(&picked);
        for out in [MolarMassUnit::GramPerMole, MolarMassUnit::KilogramPerMole] {
            let via_grams = molar_mass_with(table, &vector, grams, out).unwrap();
            let via_si = molar_mass_with(table, &vector, si, out).unwrap();
            let other = match out {
                MolarMassUnit::GramPerMole => MolarMassUnit::KilogramPerMole,
                MolarMassUnit::KilogramPerMole => MolarMassUnit::GramPerMole,
            };
            let back = convert(convert(via_grams, out, other).unwrap(), other, out).unwrap();
            for check in [
                invariant(&via_grams, &via_si, 2),
                invariant(&back, &via_grams, 2),
            ] {
                variants += 1;
                if let Err(e) = check {
                    false_alarms += 1;
                    if first.len() < 5 {
                        first.push(format!("{picked:?} in {}: {e}", out.symbol()));
                    }
                }
            }
            let slipped = molar_mass_with(table, &vector, mislabel, out).unwrap();
            planted += usize::from(invariant(&slipped, &via_si, 2).is_err());
        }
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CG3-04\"],\"arm\":\"elements-molar-mass\",\"formulas\":{FORMULAS},\
         \"variants\":{variants},\"false_alarms\":{false_alarms},\"planted_mislabel_alarms\":{planted}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert_eq!(
        planted,
        2 * FORMULAS,
        "the planted mislabel passed on some formula"
    );
}
