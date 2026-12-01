//! BD-034.05: fuzz and round-trip properties, seeded and logged.
//!
//! Green proves: 12,000 seeded byte strings of 0–256 bytes (random, formula-alphabet and mutated-valid) never panic
//! and each yields a formula whose matrix builds, or a typed refusal; 1,500 generated grammar-valid formulas covering
//! every §13.2 construct parse to the generator's own expected counts and charge, and formula -> canonical string ->
//! formula and formula -> §30.1 bytes -> formula are identities.
//! Green does NOT prove: coverage beyond these generators' forms (no coverage-guided fuzzing), or anything about real
//! molecules.

mod support;

use fchem_elements::RefusalCode;
use fchem_elements::codec::{decode, encode};
use fchem_formula::Formula;
use fchem_formula::matrix::CompositionMatrix;
use std::time::Instant;
use support::{Constructs, GenFormula, GenOptions, Rng};

const FUZZ_CASES: usize = 12_000;
const ROUND_TRIP_CASES: usize = 1_500;
const ALPHABET: &[&str] = &[
    "H",
    "C",
    "N",
    "O",
    "Cl",
    "Na",
    "Uuo",
    "Xx",
    "h",
    "(",
    ")",
    "[",
    "]",
    "+",
    "-",
    "·",
    ".",
    "0",
    "1",
    "2",
    "9",
    "65536",
    "170141183460469231731687303715884105728",
    " ",
    "\u{0}",
    "₂",
];

fn fuzz_input(rng: &mut Rng) -> Vec<u8> {
    let length = rng.below(257) as usize;
    match rng.below(3) {
        0 => (0..length).map(|_| rng.next_u64() as u8).collect(),
        1 => {
            let mut bytes = Vec::new();
            while bytes.len() < length {
                bytes.extend_from_slice(
                    ALPHABET[rng.below(ALPHABET.len() as u64) as usize].as_bytes(),
                );
            }
            bytes.truncate(length);
            bytes
        }
        _ => {
            let mut bytes = GenFormula::generate(rng, &GenOptions::default())
                .render()
                .into_bytes();
            for _ in 0..rng.range(1, 3) {
                if bytes.is_empty() {
                    break;
                }
                let at = rng.below(bytes.len() as u64) as usize;
                match rng.below(3) {
                    0 => bytes[at] = rng.next_u64() as u8,
                    1 => bytes.insert(at, rng.next_u64() as u8),
                    _ => {
                        bytes.remove(at);
                    }
                }
            }
            bytes.truncate(256);
            bytes
        }
    }
}

#[test]
fn property_arbitrary_bytes_yield_a_matrix_or_a_typed_refusal() {
    let started = Instant::now();
    let seed = support::master_seed(0x0b0d_0340_5000_0001);
    let mut rng = Rng::new(seed);
    let (mut accepted, mut refused) = (0usize, 0usize);
    for case in 0..FUZZ_CASES {
        let bytes = fuzz_input(&mut rng);
        match Formula::parse_bytes(&bytes) {
            Ok(formula) => {
                accepted += 1;
                assert_eq!(
                    Formula::parse(&formula.canonical()).as_ref(),
                    Ok(&formula),
                    "seed {seed} case {case}: {bytes:?}"
                );
                match CompositionMatrix::build(std::slice::from_ref(&formula)) {
                    Ok(_) => {}
                    Err(refusal) => assert!(
                        refusal.code == RefusalCode::CompositionUnclosed
                            && formula.atoms().keys().any(|a| a.isotope.is_some()),
                        "seed {seed} case {case}: {bytes:?} -> {refusal}"
                    ),
                }
            }
            Err(refusal) => {
                refused += 1;
                assert!(
                    matches!(
                        refusal.code,
                        RefusalCode::FormulaSyntax
                            | RefusalCode::UnknownElement
                            | RefusalCode::Overflow
                    ),
                    "seed {seed} case {case}: {bytes:?} -> untyped {refusal}"
                );
            }
        }
    }
    assert!(
        accepted >= 100,
        "the fuzz inputs must exercise the accepting path too ({accepted})"
    );
    let line = support::LogLine {
        bead: "BD-034.05",
        journey: None,
        stage: "formula/properties/fuzz",
        inputs: format!("{{\"seed\":{seed},\"cases\":{FUZZ_CASES},\"max_bytes\":256}}"),
        outcome: format!("{{\"accepted\":{accepted},\"refused\":{refused}}}"),
        refusal: None,
        started,
    };
    support::emit("bd-034.05-fuzz.jsonl", &[line.render()]);
}

#[test]
fn property_generated_formulas_round_trip_through_counts_and_canonical_forms() {
    let started = Instant::now();
    let seed = support::master_seed(0x0b0d_0340_5000_0002);
    let mut rng = Rng::new(seed);
    let mut seen = Constructs::default();
    for case in 0..ROUND_TRIP_CASES {
        let generated = GenFormula::generate(&mut rng, &GenOptions::default());
        let text = generated.render();
        let (atoms, charge) = generated.expected();
        let parsed = Formula::parse(&text)
            .unwrap_or_else(|e| panic!("seed {seed} case {case}: {text:?} refused: {e}"));
        assert_eq!(parsed.atoms(), &atoms, "seed {seed} case {case}: {text:?}");
        assert_eq!(parsed.charge(), charge, "seed {seed} case {case}: {text:?}");
        let canonical = parsed.canonical();
        let again = Formula::parse(&canonical).unwrap();
        assert_eq!(
            again, parsed,
            "seed {seed} case {case}: {text:?} -> {canonical:?}"
        );
        assert_eq!(again.canonical(), canonical);
        assert_eq!(
            decode::<Formula>(&encode(&parsed)).unwrap(),
            parsed,
            "seed {seed} case {case}"
        );
        // Another spelling of the same composition is the same formula and id.
        let respelled = Formula::parse(&generated.render_shuffled(&mut rng)).unwrap();
        assert_eq!(
            respelled.id(),
            parsed.id(),
            "seed {seed} case {case}: {text:?}"
        );
        let c = generated.constructs();
        seen.hydrate |= c.hydrate;
        seen.paren |= c.paren;
        seen.bracket |= c.bracket;
        seen.isotope |= c.isotope;
        seen.count |= c.count;
        seen.charge |= c.charge;
    }
    assert!(
        seen.hydrate && seen.paren && seen.bracket && seen.isotope && seen.count && seen.charge,
        "the generator must cover every construct: {seen:?}"
    );
    let line = support::LogLine {
        bead: "BD-034.05",
        journey: None,
        stage: "formula/properties/round-trip",
        inputs: format!("{{\"seed\":{seed},\"cases\":{ROUND_TRIP_CASES}}}"),
        outcome: format!(
            "{{\"constructs\":{}}}",
            support::json_str(&format!("{seen:?}"))
        ),
        refusal: None,
        started,
    };
    support::emit("bd-034.05-round-trip.jsonl", &[line.render()]);
}
