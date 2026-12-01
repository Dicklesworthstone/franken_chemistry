//! BD-036.04: the declared aromaticity model.
//!
//! Green proves: the model id and version are exposed, non-empty and in CONTRACT.md;
//! Kekulé and aromatic spellings of benzene, naphthalene and pyridine perceive to one
//! graph; cyclohexene stays non-aromatic; an aromatic input without an assignment refuses;
//! over seeded random graphs the Kekulé and aromatic forms perceive to one graph and
//! perception is idempotent. Green does NOT prove agreement with any other toolkit's
//! aromaticity (this is a resonance model; pyrrole stays Kekulé by design).

mod support;

use fchem_molgraph::{
    AROMATICITY_MODEL, BondOrder, GraphBuilder, IoCode, MolGraph, Molecule, Vertex, parse_smiles,
    read_smiles,
};
use std::time::Instant;
use support::generator::{Class, GenConfig, SizeMode, case_seed, generate};
use support::{Log, describe};

#[test]
fn model_id_and_version_are_exposed_and_documented() {
    let mut log = Log::new("bd036_04_model.jsonl", "BD-036.04");
    let started = Instant::now();
    let contract =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/CONTRACT.md")).unwrap();
    let ok = !AROMATICITY_MODEL.id.is_empty()
        && AROMATICITY_MODEL.version >= 1
        && contract.contains(AROMATICITY_MODEL.id)
        && contract.contains(&format!("version {}", AROMATICITY_MODEL.version));
    log.fixture(
        "aromaticity/model-id",
        &AROMATICITY_MODEL.to_string(),
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "{AROMATICITY_MODEL} must be documented in CONTRACT.md");
}

fn aromatic_bonds(g: &MolGraph) -> usize {
    g.bonds()
        .iter()
        .filter(|b| b.order == BondOrder::Aromatic)
        .count()
}

#[test]
fn kekule_and_aromatic_spellings_perceive_to_one_graph() {
    let mut log = Log::new("bd036_04_spellings.jsonl", "BD-036.04");
    // Same atom order in each pair, so perceived graphs compare directly.
    let pairs = [
        ("benzene", "C1=CC=CC=C1", "c1ccccc1", 6),
        ("benzene-other-kekule", "C1C=CC=CC=1", "c1ccccc1", 6),
        ("naphthalene", "C1=CC=C2C=CC=CC2=C1", "c1ccc2ccccc2c1", 11),
        ("pyridine", "C1=CC=NC=C1", "c1ccncc1", 6),
    ];
    for (name, kekule, aromatic, expected) in pairs {
        let started = Instant::now();
        let a = read_smiles(kekule).unwrap();
        let b = read_smiles(aromatic).unwrap();
        let ok = a == b && aromatic_bonds(a.graph()) == expected;
        log.fixture(
            &format!("aromaticity/{name}"),
            &format!("{kekule} {aromatic}"),
            ok,
            None,
            started,
        );
        assert!(
            ok,
            "{name}: {} vs {}",
            describe(a.graph()),
            describe(b.graph())
        );
    }
    for (name, smiles) in [
        ("cyclohexene", "C1=CCCCC1"),
        ("pyrrole", "C1=CC=CN1"),
        ("butadiene", "C=CC=C"),
    ] {
        let started = Instant::now();
        let m = read_smiles(smiles).unwrap();
        let ok = aromatic_bonds(m.graph()) == 0;
        log.fixture(
            &format!("aromaticity/{name}-stays-kekule"),
            smiles,
            ok,
            None,
            started,
        );
        assert!(ok, "{name}: {}", describe(m.graph()));
    }
    log.emit();
}

#[test]
fn aromatic_input_without_an_assignment_refuses() {
    let mut log = Log::new("bd036_04_no_assignment.jsonl", "BD-036.04");
    for (name, smiles) in [
        ("cyclopentadienyl-five-pi", "c1cccc1"),
        ("acyclic-aromatic", "cc"),
        ("odd-pyrrole-no-h", "c1ccnc1"),
    ] {
        let started = Instant::now();
        let result = read_smiles(smiles);
        let ok = matches!(&result, Err(r) if r.code == IoCode::SmilesValence);
        log.fixture(
            &format!("aromaticity/{name}"),
            smiles,
            ok,
            Some("FCHEM-IO-SMILES-VALENCE"),
            started,
        );
        assert!(ok, "{name}: {result:?}");
    }
    log.emit();
}

/// Rebuild a graph with the same atoms and bond orders (and no stereo) from its parts.
fn rebuild(g: &MolGraph) -> MolGraph {
    let mut b = GraphBuilder::new();
    for v in g.vertices() {
        match v {
            Vertex::AttachmentSite => {
                b.add_site();
            }
            Vertex::Atom(atom) => {
                b.add_atom(*atom);
            }
        }
    }
    for bond in g.bonds() {
        b.add_bond(bond.a, bond.b, bond.order).unwrap();
    }
    for spec in g.tetrahedral_specs() {
        b.add_tetrahedral(*spec);
    }
    for spec in g.double_bond_specs() {
        b.add_double_bond_stereo(*spec);
    }
    b.finish().unwrap()
}

#[test]
fn kekule_and_aromatic_forms_agree_and_perception_is_idempotent() {
    let mut log = Log::new("bd036_04_property.jsonl", "BD-036.04");
    let seed = support::master_seed(0x0BD0_3604);
    let cases = 200;
    let started = Instant::now();
    let config = GenConfig {
        size: SizeMode::Normal,
        forced: Some(Class::Aromatic),
    };
    for case in 0..cases {
        let generated = generate(case_seed(seed, case), &config);
        let perceived = Molecule::perceive(generated.graph.clone()).unwrap();
        // Idempotence and the aromatic-input path: perceive the perceived graph again.
        let again = Molecule::perceive(rebuild(perceived.graph())).unwrap();
        assert_eq!(again, perceived, "seed {seed} case {case}: not idempotent");
        // The Kekulé form of the perceived molecule perceives back to it.
        let kekule = perceived.kekule_graph().unwrap();
        assert_eq!(aromatic_bonds(&kekule), 0, "seed {seed} case {case}");
        let from_kekule = Molecule::perceive(kekule).unwrap();
        assert_eq!(
            from_kekule,
            perceived,
            "seed {seed} case {case}: model {AROMATICITY_MODEL}: Kekulé form perceived differently\n{}\n{}",
            describe(from_kekule.graph()),
            describe(perceived.graph())
        );
        assert!(
            aromatic_bonds(perceived.graph()) >= 6,
            "seed {seed} case {case}: the aromatic fragment was not perceived"
        );
    }
    log.property(
        "aromaticity/kekule-aromatic-idempotent",
        seed,
        cases,
        true,
        started,
    );
    log.emit();
}

#[test]
fn resonance_needs_an_alternating_cycle_not_a_ring_size() {
    let mut log = Log::new("bd036_04_alternation.jsonl", "BD-036.04");
    let started = Instant::now();
    // Biphenyl: the inter-ring bond is single in every Kekulé structure.
    let g = parse_smiles("C1=CC=C(C=C1)C1=CC=CC=C1").unwrap();
    let m = Molecule::perceive(g).unwrap();
    let singles = m
        .graph()
        .bonds()
        .iter()
        .filter(|b| b.order == BondOrder::Single)
        .count();
    let ok = aromatic_bonds(m.graph()) == 12 && singles == 1;
    log.fixture(
        "aromaticity/biphenyl",
        "C1=CC=C(C=C1)C1=CC=CC=C1",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "{}", describe(m.graph()));
}
