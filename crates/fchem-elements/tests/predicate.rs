//! BD-551.03: the predicate refusal `FCHEM-ID-ISOTOPE-CONVENTION` and the ordinary-material enclosure property.
//!
//! Green proves: a material declared normal (or undeclared) gets the ordinary claim; one declared isotopically modified
//! without isotope data (an unlabelled atom of a modified element) refuses `FCHEM-ID-ISOTOPE-CONVENTION`, as do a
//! modification naming no element and a normal declaration over a labelled formula; with isotope data (every atom of
//! the modified element labelled) the request gets a separate isotope-specific claim; and over 1,000 seeded random
//! formulas, every choice of atomic weights inside each element's interval (endpoints included) and of `M_u` inside its
//! interval gives a molar mass inside the claimed enclosure.
//! Green does NOT prove: that a declaration is true of a lot (it is the requester's statement; measured isotope
//! constraints are K-OBS's, deny-all at M0), nor anything about a batch's purity, identity or isotopic composition.

mod support;

use fchem_elements::isotope::{
    AtomKey, BasisKind, IsotopicDeclaration, LabelledCounts, check_predicate, molar_mass_claim,
};
use fchem_elements::molar_mass::{ElementCounts, MolarMassUnit, molar_mass};
use fchem_elements::nuclide::{NUCLIDE_PACK_TEXT, NuclideMassTable};
use fchem_elements::table::{AtomicWeightTable, PACK_TEXT};
use fchem_elements::{Element, Rational, RefusalCode};
use std::time::Instant;
use support::log56::{Line, b3, seed};
use support::{Rng, json_str, master_seed};

const BEAD: &str = "BD-551.03";

fn el(symbol: &str) -> Element {
    Element::parse(symbol).unwrap()
}

fn tables() -> (&'static AtomicWeightTable, &'static NuclideMassTable) {
    (
        AtomicWeightTable::pinned().unwrap(),
        NuclideMassTable::pinned().unwrap(),
    )
}

fn labelled(atoms: &[(&str, Option<u16>, i128)]) -> LabelledCounts {
    atoms
        .iter()
        .map(|(s, a, n)| {
            (
                AtomKey {
                    element: el(s),
                    mass_number: *a,
                },
                *n,
            )
        })
        .collect()
}

/// Unit: the predicate's cases, each through `check_predicate` and through `molar_mass_claim`.
#[test]
fn the_predicate_admits_normal_material_refuses_modified_material_without_isotope_data() {
    let started = Instant::now();
    let (table, nuclides) = tables();
    let butanediol = labelled(&[("C", None, 4), ("H", None, 10), ("O", None, 2)]);
    let d2 = labelled(&[
        ("C", None, 4),
        ("H", None, 8),
        ("H", Some(2), 2),
        ("O", None, 2),
    ]);
    let d2_fully_labelled = labelled(&[
        ("C", None, 4),
        ("H", Some(1), 8),
        ("H", Some(2), 2),
        ("O", None, 2),
    ]);
    let h = || IsotopicDeclaration::modified([el("H")]);
    let cases: Vec<(
        &str,
        &LabelledCounts,
        IsotopicDeclaration,
        Result<BasisKind, ()>,
    )> = vec![
        (
            "normal",
            &butanediol,
            IsotopicDeclaration::NormalTerrestrial,
            Ok(BasisKind::Standard),
        ),
        (
            "undeclared",
            &butanediol,
            IsotopicDeclaration::Undeclared,
            Ok(BasisKind::Standard),
        ),
        ("enriched-without-isotope-data", &butanediol, h(), Err(())),
        ("enriched-partly-labelled", &d2, h(), Err(())),
        (
            "enriched-with-isotope-data",
            &d2_fully_labelled,
            h(),
            Ok(BasisKind::IsotopeSpecific),
        ),
        (
            "modified-naming-no-element",
            &butanediol,
            IsotopicDeclaration::modified([]),
            Err(()),
        ),
        (
            "normal-but-labelled",
            &d2,
            IsotopicDeclaration::NormalTerrestrial,
            Err(()),
        ),
        (
            "labelled-undeclared",
            &d2,
            IsotopicDeclaration::Undeclared,
            Ok(BasisKind::IsotopeSpecific),
        ),
        (
            "modified-element-absent",
            &butanediol,
            IsotopicDeclaration::modified([el("N")]),
            Ok(BasisKind::Standard),
        ),
    ];
    let ordinary = molar_mass_claim(
        table,
        nuclides,
        &butanediol,
        &IsotopicDeclaration::Undeclared,
        MolarMassUnit::GramPerMole,
    )
    .unwrap();
    let mut lines = Vec::new();
    for (case, counts, declared, expected) in cases {
        let checked = check_predicate(counts, &declared);
        let claimed = molar_mass_claim(
            table,
            nuclides,
            counts,
            &declared,
            MolarMassUnit::GramPerMole,
        );
        let line = Line::check(BEAD, format!("predicate/{case}"), started)
            .input("pack", b3(PACK_TEXT.as_bytes()))
            .input("nuclides", b3(NUCLIDE_PACK_TEXT.as_bytes()))
            .extra("declared", json_str(&declared.label()));
        match expected {
            Ok(kind) => {
                assert_eq!(checked, Ok(kind), "{case}");
                let claim = claimed.unwrap_or_else(|e| panic!("{case}: {e}"));
                assert_eq!(
                    claim.is_isotope_specific(),
                    kind == BasisKind::IsotopeSpecific,
                    "{case}"
                );
                assert_eq!(claim.declared, declared, "{case}");
                if kind == BasisKind::Standard {
                    assert_eq!(
                        claim.enclosure, ordinary.enclosure,
                        "{case}: the ordinary interval"
                    );
                } else {
                    assert!(
                        claim.enclosure.exact().lo() > ordinary.enclosure.exact().hi(),
                        "{case}: a separate, heavier claim"
                    );
                }
                lines.push(
                    line.extra("claim", json_str(&claim.enclosure.exact().to_string()))
                        .extra("conditions", json_str(&claim.conditions()))
                        .render(),
                );
            }
            Err(()) => {
                let refusal = checked.expect_err(case);
                assert_eq!(refusal.code, RefusalCode::IsotopeConvention, "{case}");
                assert_eq!(refusal.code.as_str(), "FCHEM-ID-ISOTOPE-CONVENTION");
                assert!(!refusal.next_actions.is_empty(), "{case}: a repair");
                let refusal = claimed.expect_err(case);
                assert_eq!(refusal.code, RefusalCode::IsotopeConvention, "{case}");
                lines.push(
                    line.refusal(Some(refusal.code.as_str()))
                        .extra("reason", json_str(&refusal.reason))
                        .render(),
                );
            }
        }
    }
    support::emit("bd551_03_predicate.jsonl", &lines);
}

/// A rational `j/steps` of the way from `lo` to `hi` (both endpoints reachable).
fn inside(lo: Rational, hi: Rational, j: i128, steps: i128) -> Rational {
    lo.checked_add(
        hi.checked_sub(lo)
            .unwrap()
            .checked_mul(Rational::new(j, steps).unwrap())
            .unwrap(),
    )
    .unwrap()
}

/// Property: for 1,000 seeded random formulas over the weighted elements, every draw of atomic weights inside each
/// element's interval (endpoints included) and of `M_u` inside its interval gives a molar mass inside the ordinary
/// claim's exact enclosure, and the `f64` enclosure contains the exact one. A failing case prints its seed, the formula,
/// the weights, the point value and the enclosure. Replay with `FCHEM_TEST_SEED`.
#[test]
fn the_ordinary_material_interval_encloses_every_point_value_under_the_table() {
    let started = Instant::now();
    let master = master_seed(0x0551_0003);
    let mut rng = Rng::new(master);
    let (table, nuclides) = tables();
    let weighted: Vec<Element> = table.weights().map(|w| w.element).collect();
    let m_u = table.molar_mass_constant().interval_g_per_mol;
    const CASES: u64 = 1_000;
    const DRAWS: u64 = 4;
    const STEPS: i128 = 1_000;
    let mut endpoints = 0u64;
    for case in 0..CASES {
        let mut counts = ElementCounts::new();
        for _ in 0..rng.range(1, 5) {
            let e = weighted[rng.below(weighted.len() as u64) as usize];
            *counts.entry(e).or_insert(0) += rng.range(1, 40);
        }
        let labelled: LabelledCounts = counts
            .iter()
            .map(|(e, n)| (AtomKey::unlabelled(*e), *n))
            .collect();
        let claim = molar_mass_claim(
            table,
            nuclides,
            &labelled,
            &IsotopicDeclaration::NormalTerrestrial,
            MolarMassUnit::GramPerMole,
        )
        .unwrap_or_else(|e| panic!("seed {master} case {case}: {counts:?}: {e}"));
        assert_eq!(
            claim.enclosure,
            molar_mass(table, &counts, MolarMassUnit::GramPerMole).unwrap()
        );
        let exact = claim.enclosure.exact();
        let f = claim.enclosure.enclosure();
        assert!(
            fchem_elements::molar_mass::f64_at_or_below(exact.lo()).unwrap() >= f.lo()
                && fchem_elements::molar_mass::f64_at_or_above(exact.hi()).unwrap() <= f.hi(),
            "seed {master} case {case}: f64 {f:?} does not contain exact {exact}"
        );
        for _ in 0..DRAWS {
            let mut weights = Vec::new();
            let mut sum = Rational::ZERO;
            for (e, n) in &counts {
                let w = table.standard_atomic_weight(*e).unwrap().interval;
                // Endpoints with probability 1/4 each side; otherwise a grid point strictly inside.
                let j = match rng.below(4) {
                    0 => 0,
                    1 => STEPS,
                    _ => rng.range(1, STEPS - 1),
                };
                endpoints += u64::from(j == 0 || j == STEPS);
                let point = inside(w.lo(), w.hi(), j, STEPS);
                weights.push((*e, point));
                sum = sum
                    .checked_add(Rational::integer(*n).checked_mul(point).unwrap())
                    .unwrap();
            }
            let mj = match rng.below(3) {
                0 => 0,
                1 => STEPS,
                _ => rng.range(1, STEPS - 1),
            };
            let mu = inside(m_u.lo(), m_u.hi(), mj, STEPS);
            let value = sum.checked_mul(mu).unwrap();
            assert!(
                claim.enclosure.contains(value),
                "seed {master} case {case}: formula {counts:?}, weights {weights:?}, M_u {mu}: point {value} outside \
                 enclosure {exact}"
            );
        }
    }
    assert!(endpoints > 0, "the generator reached interval endpoints");
    let line = Line::check(BEAD, "predicate/enclosure-property", started)
        .input("pack", b3(PACK_TEXT.as_bytes()))
        .input("seed", seed(master))
        .extra("formulas", CASES.to_string())
        .extra("draws_per_formula", DRAWS.to_string())
        .extra("endpoint_draws", endpoints.to_string())
        .render();
    support::emit("bd551_03_enclosure.jsonl", &[line]);
}
