//! BD-036.07: the OpenSMILES reader and its three typed refusals.
//!
//! Green proves: the documented fixtures read to the stated atoms, bonds, components and
//! sites; grammar failures refuse `-SYNTAX`, valence violations `-VALENCE` (no graph, no H
//! count or charge altered), conflicting stereo `-STEREO-AMBIG`; over seeded random strings
//! the reader never panics, never repairs and is deterministic. Green does NOT prove the
//! PolyMetriX zero-panic criterion (BD-039) or coverage of every OpenSMILES extension (the
//! exclusions are listed in CONTRACT.md).

mod support;

use fchem_molgraph::{
    BondOrder, IoCode, StereoState, Vertex, check_valence, parse_smiles, read_smiles,
};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;
use support::{Log, Rng, describe};

#[test]
fn accepted_inputs_yield_the_documented_graphs() {
    let mut log = Log::new("bd036_07_accepts.jsonl", "BD-036.07");
    // (name, SMILES, vertices, bonds, components, sites, hydrogen counts in input order)
    type Accepted<'a> = (&'a str, &'a str, usize, usize, usize, usize, &'a [u8]);
    let cases: [Accepted; 6] = [
        ("plain", "CCO", 3, 2, 1, 0, &[3, 2, 1]),
        ("bracket", "[CH4]", 1, 0, 1, 0, &[4]),
        ("isotope", "[2H]O[2H]", 3, 2, 1, 0, &[0, 0, 0]),
        (
            "charged-two-components",
            "CC(=O)[O-].[Na+]",
            5,
            3,
            2,
            0,
            &[3, 0, 0, 0, 0],
        ),
        (
            "sites",
            "*CC(*)c1ccccc1",
            10,
            10,
            1,
            2,
            &[0, 2, 1, 0, 0, 1, 1, 1, 1, 1],
        ),
        (
            "explicit-ring-bond",
            "C=1CCCCC1",
            6,
            6,
            1,
            0,
            &[1, 2, 2, 2, 2, 1],
        ),
    ];
    for (name, smiles, vertices, bonds, components, sites, hydrogens) in cases {
        let started = Instant::now();
        let molecule = read_smiles(smiles).unwrap();
        let g = molecule.graph();
        let found: Vec<u8> = g.vertices().iter().map(Vertex::hydrogens).collect();
        let ok = g.vertex_count() == vertices
            && g.bonds().len() == bonds
            && g.component_count() == components
            && g.attachment_sites().len() == sites
            && found == hydrogens;
        log.fixture(&format!("smiles-reader/{name}"), smiles, ok, None, started);
        assert!(ok, "{name} {smiles}: {}", describe(g));
    }
    let started = Instant::now();
    let salt = read_smiles("CC(=O)[O-].[Na+]").unwrap();
    let charges: Vec<i8> = salt
        .graph()
        .vertices()
        .iter()
        .map(|v| v.atom().unwrap().charge)
        .collect();
    let deuterium = read_smiles("[2H]O[2H]").unwrap();
    let isotopes: Vec<Option<u16>> = deuterium
        .graph()
        .vertices()
        .iter()
        .map(|v| v.atom().unwrap().isotope())
        .collect();
    let ring = read_smiles("*CC(*)c1ccccc1").unwrap();
    let aromatic = ring
        .graph()
        .bonds()
        .iter()
        .filter(|b| b.order == BondOrder::Aromatic)
        .count();
    let ok = charges == [0, 0, 0, -1, 1] && isotopes == [Some(2), None, Some(2)] && aromatic == 6;
    log.fixture(
        "smiles-reader/charges-isotopes-aromatic",
        "salt; D2O; site ring",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "{charges:?} {isotopes:?} {aromatic}");
}

#[test]
fn grammar_failures_refuse_syntax() {
    let mut log = Log::new("bd036_07_syntax.jsonl", "BD-036.07");
    let cases = [
        ("unclosed-ring", "C1CC"),
        ("unbalanced-branch", "C(C"),
        ("unbalanced-close", "C)C"),
        ("empty", ""),
        ("trailing-bond", "C="),
        ("double-dot", "C..C"),
        ("leading-bond", "=C"),
        ("empty-branch", "C()C"),
        ("unterminated-bracket", "[CH4"),
        ("atom-class", "[CH4:1]"),
        ("square-planar", "[C@SP1](F)(Cl)(Br)I"),
        ("isotope-zero", "[0CH4]"),
        ("hydrogen-on-hydrogen", "[HH1]"),
        ("counted-h-on-isotope", "[2HH]"),
        ("zero-h-on-proton", "[HH0+]"),
        ("folded-h-with-count", "[HH0]C"),
        ("two-h-on-h", "[HH2]"),
        ("extended-ring-number", "C%(100)CC%(100)"),
        ("title-after-space", "CCO ethanol"),
        ("smarts-tilde", "C~C"),
        ("smarts-atomic-number", "[#6]"),
        ("smarts-or", "C,N"),
        ("non-ascii", "C\u{e9}"),
        ("self-ring-closure", "C11"),
        ("duplicate-bond", "C1C1"),
        ("conflicting-ring-bonds", "C=1CCCCC#1"),
        ("unknown-element", "[Xx]"),
        ("charge-too-large", "[C+16]"),
        ("site-with-property", "[*+]C"),
        ("lowercase-not-aromatic", "x"),
    ];
    for (name, smiles) in cases {
        let started = Instant::now();
        let result = read_smiles(smiles);
        let ok = matches!(&result, Err(r) if r.code == IoCode::SmilesSyntax && r.offset.is_some());
        log.fixture(
            &format!("smiles-reader/syntax-{name}"),
            smiles,
            ok,
            Some("FCHEM-IO-SMILES-SYNTAX"),
            started,
        );
        assert!(ok, "{name} {smiles:?}: {result:?}");
    }
    log.emit();
}

#[test]
fn valence_violation_refuses_and_nothing_is_altered() {
    let mut log = Log::new("bd036_07_valence.jsonl", "BD-036.07");
    for (name, smiles, atom) in [
        ("pentavalent-carbon", "C(C)(C)(C)(C)C", 0),
        ("bracket-h-overload", "[CH5]", 0),
        ("aromatic-bond-on-aliphatic", "C:C", 0),
        ("tetravalent-oxygen", "CO(C)(C)C", 1),
    ] {
        let started = Instant::now();
        let refusal = read_smiles(smiles).unwrap_err();
        let raw = parse_smiles(smiles);
        // The raw graph (when one exists) keeps exactly what was written: the overloaded
        // atom keeps its hydrogen count and charge; nothing is fitted.
        let unaltered = match &raw {
            Ok(g) => {
                let a = g.vertex(atom).unwrap().atom().unwrap();
                a.charge == 0
                    && (smiles != "[CH5]" || a.hydrogens == 5)
                    && (smiles != "C(C)(C)(C)(C)C" || a.hydrogens == 0)
            }
            Err(r) => r.code == IoCode::SmilesValence,
        };
        let ok = refusal.code == IoCode::SmilesValence && refusal.atom == Some(atom) && unaltered;
        log.fixture(
            &format!("smiles-reader/valence-{name}"),
            smiles,
            ok,
            Some("FCHEM-IO-SMILES-VALENCE"),
            started,
        );
        assert!(
            ok,
            "{name}: {refusal} / raw {:?}",
            raw.map(|g| describe(&g))
        );
    }
    log.emit();
}

#[test]
fn conflicting_or_unreadable_stereo_refuses_stereo_ambig() {
    let mut log = Log::new("bd036_07_stereo_ambig.jsonl", "BD-036.07");
    for (name, smiles) in [
        ("conflicting-marks", "F/C(\\F)=C/F"),
        ("ring-closure-conflict", "C/1=C/CCCCCC/1"),
        ("ring-closure-reverse-conflict", r"F\1.C\1=C/F"),
        ("ring-and-chain-conflict", "F/1.C1(\\Cl)=C/F"),
        ("chiral-ch2", "F[C@H2]C"),
        ("chiral-three-ligands", "[C@H](C)=O"),
        ("cumulene-opposed", "F/C=C=C=C/F"),
        ("cumulene-same-side", r"F/C=C=C=C\F"),
        ("cumulene-branch", r"C(\F)=C=C=C/F"),
        ("cumulene-ring-label", "F/1.C1=C=C=C/F"),
        ("cumulene-shared-mark", "F/C=C=C=C/C=C/F"),
    ] {
        let started = Instant::now();
        let result = read_smiles(smiles);
        let ok = matches!(&result, Err(r) if r.code == IoCode::SmilesStereoAmbig);
        log.fixture(
            &format!("smiles-reader/stereo-{name}"),
            smiles,
            ok,
            Some("FCHEM-IO-SMILES-STEREO-AMBIG"),
            started,
        );
        assert!(ok, "{name} {smiles}: {result:?}");
    }
    log.emit();
}

#[test]
fn ring_label_directions_are_relative_to_the_atom_carrying_the_label() {
    let mut log = Log::new("bd036_07_ring_directions.jsonl", "BD-036.07");
    let id = |s: &str| read_smiles(s).unwrap().id().unwrap();
    assert_ne!(id("F/C=C/F"), id(r"F/C=C\F"));
    assert_ne!(id("F/C=C/F"), id("FC=CF"));
    for (name, spelling, reference) in [
        ("open", "F/1.C1=C/F", "F/C=C/F"),
        ("close", r"F1.C\1=C/F", "F/C=C/F"),
        ("both", r"F/1.C\1=C/F", "F/C=C/F"),
        ("reverse", r"F\1.C/1=C/F", r"F/C=C\F"),
        ("percent", "F%23.C/%23=C/F", r"F/C=C\F"),
        ("partial", "F/1.C1=CF", "FC=CF"),
        ("single-ring-mark", "C/1=C=C1", "C1=C=C1"),
        ("single-tree-mark", "C=1/C=C1", "C1=C=C1"),
        ("unmarked-axis", "FC=C=C=CF", "F/C=C=C=CF"),
        ("separate-axis", "F/C=C/C.C=C=C", "C=C=C.F/C=C/C"),
        ("conjugated", "F/C=C/C=C/F", r"F\C=C\C=C\F"),
        ("small-ring", "C/1=C/CCCCC1", "C1=CCCCCC1"),
    ] {
        let started = Instant::now();
        let ok = id(spelling) == id(reference);
        log.fixture(
            &format!("smiles-reader/ring-direction-{name}"),
            spelling,
            ok,
            None,
            started,
        );
        assert!(ok, "{spelling} must agree with {reference}");
    }
    assert!(matches!(
        read_smiles("C/1CCCCC=1"),
        Err(r) if r.code == IoCode::SmilesSyntax
    ));
    log.emit();
}

#[test]
fn stereo_states_and_aromatic_spellings_read_as_documented() {
    let mut log = Log::new("bd036_07_stereo_states.jsonl", "BD-036.07");
    let started = Instant::now();
    let state = |s: &str| read_smiles(s).unwrap().stereo_elements().unwrap()[0].state;
    let ok = state("F/C=C/F") == StereoState::Specified
        && state("F/C=C\\F") == StereoState::Specified
        && state("FC=CF") == StereoState::UnspecifiedPossible
        && state("CC(C)=CC") == StereoState::NotStereogenic
        && state("F/C=CF") == StereoState::UnspecifiedPossible
        && read_smiles("F/C=C/F").unwrap().id() != read_smiles("F/C=C\\F").unwrap().id()
        && read_smiles("c1ccccc1").unwrap() == read_smiles("C1=CC=CC=C1").unwrap();
    log.fixture(
        "smiles-reader/stereo-states-and-benzene",
        "F/C=C/F F/C=C\\F FC=CF CC(C)=CC",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok);
}

/// Marks across a double bond on a ring of at most seven atoms set no configuration (the
/// ring fixes it; v1 hashes none there), at an eight-atom ring they do, and conflicting
/// marks still refuse. The re-read raw graph is compared with the unmarked spelling.
#[test]
fn marks_across_a_small_ring_double_bond_set_no_configuration() {
    let mut log = Log::new("bd036_07_small_ring_marks.jsonl", "BD-036.07");
    let started = Instant::now();
    let specs = |s: &str| parse_smiles(s).unwrap().double_bond_specs().len();
    let six = parse_smiles("F/C1=C/CCCC1").unwrap() == parse_smiles("FC1=CCCCC1").unwrap();
    let seven = specs("F/C1=C/CCCCC1") == 0;
    let eight = specs("F/C1=C/CCCCCC1") == 1;
    let conflict = matches!(
        read_smiles("F/C1(\\F)=CCCCC1"),
        Err(r) if r.code == IoCode::SmilesStereoAmbig
    );
    let ok = six && seven && eight && conflict;
    log.fixture(
        "smiles-reader/small-ring-marks",
        "F/C1=C/CCCC1 F/C1=C/CCCCC1 F/C1=C/CCCCCC1 F/C1(\\F)=CCCCC1",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(
        ok,
        "six {six} seven {seven} eight {eight} conflict {conflict}"
    );
}

const ALPHABET: &[u8] = b"CCCCNOScnos()[]=#/\\@+-.123%*HlBr0F";

fn random_input(rng: &mut Rng) -> String {
    let len = 1 + rng.below(24);
    if rng.chance(1, 10) {
        // Arbitrary bytes, lossily made UTF-8 (the reader also refuses non-ASCII).
        let bytes: Vec<u8> = (0..len).map(|_| rng.below(256) as u8).collect();
        return String::from_utf8_lossy(&bytes).into_owned();
    }
    (0..len)
        .map(|_| ALPHABET[rng.below(ALPHABET.len())] as char)
        .collect()
}

fn mutate(rng: &mut Rng, valid: &str) -> String {
    let mut bytes = valid.as_bytes().to_vec();
    match rng.below(3) {
        0 if !bytes.is_empty() => {
            let at = rng.below(bytes.len());
            bytes.remove(at);
        }
        1 => {
            let at = rng.below(bytes.len() + 1);
            bytes.insert(at, ALPHABET[rng.below(ALPHABET.len())]);
        }
        _ if !bytes.is_empty() => {
            let at = rng.below(bytes.len());
            bytes[at] = ALPHABET[rng.below(ALPHABET.len())];
        }
        _ => {}
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn never_panics_never_repairs_and_is_deterministic() {
    let mut log = Log::new("bd036_07_fuzz.jsonl", "BD-036.07");
    let seed = support::master_seed(0x0BD0_3607);
    let cases = 20_000;
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let seeds = [
        "CC(=O)[O-].[Na+]",
        "F/C=C/F",
        "N[C@@H](C)C(=O)O",
        "c1ccc2ccccc2c1",
        "*CC(*)c1ccccc1",
        "[2H]O[2H]",
        "C1CC1.C1CCCCC1",
    ];
    let (mut accepted, mut refused) = (0usize, 0usize);
    for case in 0..cases {
        let input = if rng.chance(1, 2) {
            random_input(&mut rng)
        } else {
            let base = seeds[rng.below(seeds.len())];
            mutate(&mut rng, base)
        };
        let first = catch_unwind(AssertUnwindSafe(|| read_smiles(&input)));
        let Ok(first) = first else {
            panic!("seed {seed} case {case}: the reader panicked on {input:?}");
        };
        let second = read_smiles(&input);
        assert_eq!(
            first, second,
            "seed {seed} case {case}: not deterministic on {input:?}"
        );
        match first {
            Err(refusal) => {
                assert!(
                    matches!(
                        refusal.code,
                        IoCode::SmilesSyntax | IoCode::SmilesValence | IoCode::SmilesStereoAmbig
                    ),
                    "seed {seed} case {case}: {refusal}"
                );
                refused += 1;
            }
            Ok(molecule) => {
                check_valence(molecule.graph()).unwrap_or_else(|r| {
                    panic!("seed {seed} case {case}: {input:?} accepted outside valence: {r}")
                });
                let raw = parse_smiles(&input).unwrap();
                let folded = raw.vertex_count() != molecule.graph().vertex_count();
                if !folded {
                    for (v, (a, b)) in raw
                        .vertices()
                        .iter()
                        .zip(molecule.graph().vertices())
                        .enumerate()
                    {
                        assert_eq!(
                            a.atom().map(|x| (x.charge, x.hydrogens)),
                            b.atom().map(|x| (x.charge, x.hydrogens)),
                            "seed {seed} case {case}: {input:?} atom {v} was repaired"
                        );
                    }
                }
                accepted += 1;
            }
        }
    }
    let ok = accepted > 0 && refused > 0;
    log.property("smiles-reader-fuzz", seed, cases, ok, started);
    log.emit();
    assert!(ok, "seed {seed}: accepted {accepted}, refused {refused}");
}
