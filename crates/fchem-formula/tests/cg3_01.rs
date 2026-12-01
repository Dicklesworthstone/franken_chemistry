//! BD-034.06, G-VV-CG3-01 (formula part): permuting group order within each formula and species order within a
//! reaction set leaves the canonical matrix encoding, the fs-qty `ElementalMatrix` and `ChargeVector` identities and the
//! balance verdict bitwise identical. 100 seeded reaction sets of 2–6 generated species, 1,000 permutations each.
//! Planted arm (PD-540): a builder that labels species by their spelling, in input order, must be caught by the same
//! property.
//!
//! Green does NOT prove: invariance under permutations the generator cannot express (hydrate-part reordering is not
//! drawn), or the CG3-01 arms other crates own.

mod support;

use fchem_elements::Rational;
use fchem_elements::codec::encode;
use fchem_formula::conservation::verify_reaction;
use fchem_formula::matrix::CompositionMatrix;
use fchem_formula::{Atom, Formula};
use std::time::Instant;
use support::{GenFormula, GenOptions, Group, Part, Rng};

const CASES: usize = 100;
const PERMUTATIONS: usize = 1_000;

struct Case {
    species: Vec<(GenFormula, Rational)>,
}

/// A generated formula holding exactly these atoms, one explicit-count group per atom, and this charge.
fn from_atoms(atoms: &std::collections::BTreeMap<Atom, i128>, charge: i128) -> GenFormula {
    let groups = atoms
        .iter()
        .map(|(atom, count)| Group::Atom {
            element: atom.element,
            isotope: atom.isotope,
            count: Some(*count),
        })
        .collect();
    GenFormula {
        parts: vec![(
            None,
            Part {
                groups,
                charge,
                explicit_unit_charge: false,
            },
        )],
    }
}

/// Reactants with integer weights, their exact sum as the product (balanced), or the sum with one extra H
/// (unbalanced); every coefficient divided by a common 1–3, so rational scaling is exercised too.
fn generate_case(rng: &mut Rng) -> Case {
    let options = GenOptions {
        isotopes: rng.chance(10),
        charges: true,
        hydrates: true,
        max_depth: 2,
    };
    let scale = rng.range(1, 3);
    let mut species = Vec::new();
    let mut product = std::collections::BTreeMap::new();
    let mut charge = 0i128;
    for _ in 0..rng.range(1, 5) {
        let reactant = GenFormula::generate(rng, &options);
        let weight = rng.range(1, 3);
        let (atoms, z) = reactant.expected();
        for (atom, count) in atoms {
            *product.entry(atom).or_insert(0) += weight * count;
        }
        charge += weight * z;
        species.push((reactant, Rational::new(-weight, scale).unwrap()));
    }
    if rng.chance(50) {
        let hydrogen = Atom {
            element: fchem_elements::Element::parse("H").unwrap(),
            isotope: None,
        };
        *product.entry(hydrogen).or_insert(0) += 1;
    }
    species.push((
        from_atoms(&product, charge),
        Rational::new(1, scale).unwrap(),
    ));
    Case { species }
}

type Builder = fn(&[(String, Rational)]) -> Vec<u8>;

/// The honest outputs: canonical matrix bytes, fs-qty matrix and charge identities, and the verdict.
fn honest(terms: &[(String, Rational)]) -> Vec<u8> {
    let parsed: Vec<(Formula, Rational)> = terms
        .iter()
        .map(|(text, c)| (Formula::parse(text).unwrap(), *c))
        .collect();
    let formulas: Vec<Formula> = parsed.iter().map(|(f, _)| f.clone()).collect();
    let mut out = Vec::new();
    match CompositionMatrix::build(&formulas) {
        Ok(matrix) => {
            out.extend(encode(&matrix));
            out.extend(matrix.elemental_matrix().unwrap().identity().as_bytes());
            out.extend(matrix.charge_vector().unwrap().identity().as_bytes());
        }
        Err(refusal) => out.extend(format!("{refusal:?}").into_bytes()),
    }
    out.extend(format!("{:?}", verify_reaction(&parsed)).into_bytes());
    out
}

/// PD-540: species labelled by their spelling (a naming convention) and kept in input order.
fn planted_order_dependent(terms: &[(String, Rational)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (text, coefficient) in terms {
        let formula = Formula::parse(text).unwrap();
        out.extend(text.as_bytes());
        out.extend(coefficient.to_string().into_bytes());
        for count in formula.atoms().values() {
            out.extend(count.to_le_bytes());
        }
    }
    out
}

/// The permutation property: `Err` carries the first counterexample with both orderings.
fn permutation_property(builder: Builder, seed: u64) -> Result<usize, String> {
    let mut rng = Rng::new(seed);
    let mut checked = 0usize;
    for case_index in 0..CASES {
        let case = generate_case(&mut rng);
        let base_terms: Vec<(String, Rational)> =
            case.species.iter().map(|(g, c)| (g.render(), *c)).collect();
        let base = builder(&base_terms);
        for permutation in 0..PERMUTATIONS {
            let mut order: Vec<usize> = (0..case.species.len()).collect();
            rng.shuffle(&mut order);
            let terms: Vec<(String, Rational)> = order
                .iter()
                .map(|&i| {
                    (
                        case.species[i].0.render_shuffled(&mut rng),
                        case.species[i].1,
                    )
                })
                .collect();
            if builder(&terms) != base {
                return Err(format!(
                    "seed {seed} case {case_index} permutation {permutation}: base {base_terms:?} vs permuted {terms:?}"
                ));
            }
            checked += 1;
        }
    }
    Ok(checked)
}

#[test]
fn cg3_01_honest_outputs_are_bitwise_identical_over_1000_permutations() {
    let started = Instant::now();
    let seed = support::master_seed(0x0b0d_0340_6000_0001);
    let outcome = permutation_property(honest, seed);
    let line = support::LogLine {
        bead: "BD-034.06",
        journey: None,
        stage: "G-VV-CG3-01/permutation/honest",
        inputs: format!("{{\"seed\":{seed},\"cases\":{CASES},\"permutations\":{PERMUTATIONS}}}"),
        outcome: support::json_str(&match &outcome {
            Ok(checked) => format!("pass: {checked} permutations identical"),
            Err(_) => "fail".to_owned(),
        }),
        refusal: None,
        started,
    };
    support::emit("bd-034.06-cg3-01-honest.jsonl", &[line.render()]);
    assert_eq!(outcome, Ok(CASES * PERMUTATIONS));
}

#[test]
fn cg3_01_planted_pd540_order_dependent_builder_is_detected() {
    let started = Instant::now();
    let seed = support::master_seed(0x0b0d_0340_6000_0001);
    let outcome = permutation_property(planted_order_dependent, seed);
    let line = support::LogLine {
        bead: "BD-034.06",
        journey: None,
        stage: "G-VV-CG3-01/permutation/planted",
        inputs: format!("{{\"seed\":{seed},\"cases\":{CASES},\"permutations\":{PERMUTATIONS}}}"),
        outcome: support::json_str(if outcome.is_err() {
            "detected"
        } else {
            "plant not detected"
        }),
        refusal: None,
        started,
    };
    support::emit("bd-034.06-cg3-01-planted.jsonl", &[line.render()]);
    assert!(outcome.is_err(), "plant not detected");
}
