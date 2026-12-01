//! BD-036.08: the plain (non-canonical) SMILES writer.
//!
//! Green proves: for every reader fixture the writer emits text the reader accepts and
//! that reads back to an equal graph; each hashed field survives one write and re-read;
//! benzene stays aromatic; a non-default indeterminacy flag is refused, not dropped.
//! Green does NOT prove canonical output (the writer is not canonical and is never an
//! identity) or the id-level round trip over random graphs (`g_rung_01_round_trip.rs`).

mod support;

use fchem_molgraph::{
    AromaticForm, AtomSpec, BondOrder, Determination, DoubleBondConfig, DoubleBondSpec,
    GraphBuilder, Indeterminacy, Ligand, MolGraph, Molecule, StereoState, WriteError, read_smiles,
    write_smiles,
};
use std::collections::BTreeSet;
use std::time::Instant;
use support::{Log, describe};

pub const READER_FIXTURES: [&str; 22] = [
    "CCO",
    "[CH4]",
    "[2H]O[2H]",
    "CC(=O)[O-].[Na+]",
    "*CC(*)c1ccccc1",
    "C=1CCCCC1",
    "F/C=C/F",
    "F/C=C\\F",
    "FC=CF",
    "CC(C)=CC",
    "c1ccccc1",
    "C1=CC=CC=C1",
    "c1ccc2ccccc2c1",
    "c1ccncc1",
    "O=c1cccc[nH]1",
    "c1ccc2[nH]ccc2c1",
    "N[C@@H](C)C(=O)O",
    "F[C@H](Cl)Br",
    "C[C@H]1CC[C@@H](C)CC1",
    "C12C3C4C1C5C2C3C45",
    "[13CH3][NH3+].[Cl-]",
    "C/C=C/C=C/C",
];

/// Write in `form`, read back, and compare the raw re-read graph (relabelled to the
/// original atom order) with the written graph, and the perceived molecules.
fn round_trip(molecule: &Molecule, form: AromaticForm) -> Result<Molecule, String> {
    let output = write_smiles(molecule, form).map_err(|e| e.to_string())?;
    let reread = read_smiles(&output.text).map_err(|r| format!("{:?}: {r}", output.text))?;
    let relabeled = reread
        .graph()
        .relabeled(&output.atom_order)
        .map_err(|e| e.to_string())?;
    let back = Molecule::perceive(relabeled).map_err(|r| r.to_string())?;
    if &back != molecule {
        return Err(format!(
            "{:?} read back differently:\n{}\n{}",
            output.text,
            describe(back.graph()),
            describe(molecule.graph())
        ));
    }
    Ok(back)
}

#[test]
fn every_reader_fixture_writes_and_reads_back_equal() {
    let mut log = Log::new("bd036_08_fixtures.jsonl", "BD-036.08");
    for smiles in READER_FIXTURES {
        for form in [AromaticForm::Perceived, AromaticForm::Kekule] {
            let started = Instant::now();
            let molecule = read_smiles(smiles).unwrap();
            let result = round_trip(&molecule, form);
            log.fixture(
                &format!("smiles-writer/{form:?}"),
                smiles,
                result.is_ok(),
                None,
                started,
            );
            assert!(result.is_ok(), "{smiles} {form:?}: {}", result.unwrap_err());
        }
    }
    log.emit();
}

#[test]
fn each_hashed_field_survives_one_write_and_reread() {
    let mut log = Log::new("bd036_08_fields.jsonl", "BD-036.08");
    let fields = [
        ("isotope", "[13CH3]CO"),
        ("charge", "C[NH3+]"),
        ("explicit-h-count", "[PH5]"),
        ("second-component", "CCO.O"),
        ("site", "*OCC*"),
        ("stereo-specified", "F/C=C/F"),
        ("stereo-possible", "FC=CF"),
        ("stereo-not-stereogenic", "CC(C)=CC"),
        ("aromatic-system", "c1ccc2ccccc2c1"),
        ("tetrahedral", "N[C@@H](C)C(=O)O"),
    ];
    for (field, smiles) in fields {
        let started = Instant::now();
        let molecule = read_smiles(smiles).unwrap();
        let text = write_smiles(&molecule, AromaticForm::Perceived)
            .unwrap()
            .text;
        let back = read_smiles(&text).unwrap();
        let states = |m: &Molecule| -> Vec<StereoState> {
            m.stereo_elements()
                .unwrap()
                .iter()
                .map(|a| a.state)
                .collect()
        };
        let ok = back.id().unwrap() == molecule.id().unwrap() && states(&back) == states(&molecule);
        log.fixture(
            &format!("smiles-writer/field-{field}"),
            smiles,
            ok,
            None,
            started,
        );
        assert!(ok, "{field}: {smiles} -> {text}");
    }
    log.emit();
}

#[test]
fn benzene_stays_aromatic() {
    let mut log = Log::new("bd036_08_benzene.jsonl", "BD-036.08");
    let started = Instant::now();
    let molecule = read_smiles("C1=CC=CC=C1").unwrap();
    let text = write_smiles(&molecule, AromaticForm::Perceived)
        .unwrap()
        .text;
    let reread = read_smiles(&text).unwrap();
    let aromatic = reread
        .graph()
        .bonds()
        .iter()
        .filter(|b| b.order == BondOrder::Aromatic)
        .count();
    let ok = text == "c1ccccc1" && aromatic == 6;
    log.fixture("smiles-writer/benzene-aromatic", &text, ok, None, started);
    log.emit();
    assert!(ok, "{text}");
}

fn flagged() -> MolGraph {
    let mut b = GraphBuilder::new();
    b.add_atom(AtomSpec::element("C").unwrap().with_hydrogens(4));
    b.set_indeterminacy(Indeterminacy {
        tautomer: Determination::Asserted,
        protonation: Determination::Undetermined,
    });
    b.finish().unwrap()
}

#[test]
fn a_flag_smiles_cannot_carry_is_refused_not_dropped() {
    let mut log = Log::new("bd036_08_flag.jsonl", "BD-036.08");
    let started = Instant::now();
    let molecule = Molecule::perceive(flagged()).unwrap();
    let result = write_smiles(&molecule, AromaticForm::Perceived);
    let ok = result == Err(WriteError::IndeterminacyNotRepresentable);
    log.fixture(
        "smiles-writer/indeterminacy-refused",
        "C tautomer asserted",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "{result:?}");
}

/// Ring atoms that carry a specified double bond's reference ligand chain (the vinyl
/// anchors), in `molecule`'s vertex indices.
fn vinyl_anchors(molecule: &Molecule) -> BTreeSet<usize> {
    let g = molecule.graph();
    let mut anchors = BTreeSet::new();
    for spec in g.double_bond_specs() {
        for (end, partner) in [(spec.begin, spec.end), (spec.end, spec.begin)] {
            for &(x, _) in g.neighbors(end) {
                let aromatic = g
                    .neighbors(x)
                    .iter()
                    .any(|&(_, b)| g.bonds()[b].order == BondOrder::Aromatic);
                if x != partner && aromatic {
                    anchors.insert(x);
                }
            }
        }
    }
    anchors
}

/// Kekulé output of specified vinyl groups on adjacent aromatic ring atoms. When the Kekulé
/// form puts the ring double bond between the two anchors, both of its ends carry marks;
/// those marks must not read back as a configuration of the ring bond (the case of
/// BD-036.10's generated seed 393217 case 182). Each fixture is also written from its
/// reversed atom order, so the Kekulé assignment differs; at least one variant must put a
/// ring double bond between two anchors, or the check would be vacuous.
#[test]
fn kekule_form_with_specified_vinyls_on_adjacent_ring_atoms_round_trips() {
    let mut log = Log::new("bd036_08_kekule_vinyls.jsonl", "BD-036.08");
    let fixtures = [
        "Cl/C=C/c1ccccc1/C=C/Cl",
        "Cl/C=C/c1c(/C=C/Cl)cccc1",
        "Cl/C=C/c1ccc2ccccc2c1/C=C\\Cl",
        "Cl/C=C/c1c(/C=C\\Cl)ccc2ccccc12",
        "Cl/C=C/c1cc2ccccc2cc1/C=C/Cl",
    ];
    let mut exercised = 0;
    for smiles in fixtures {
        let read = read_smiles(smiles).unwrap();
        let n = read.graph().vertex_count();
        let reversed: Vec<usize> = (0..n).map(|v| n - 1 - v).collect();
        let variants = [
            read.clone(),
            Molecule::perceive(read.graph().relabeled(&reversed).unwrap()).unwrap(),
        ];
        for (k, molecule) in variants.iter().enumerate() {
            let started = Instant::now();
            let anchors = vinyl_anchors(molecule);
            let kekule = molecule.kekule_graph().unwrap();
            if kekule.bonds().iter().any(|b| {
                b.order == BondOrder::Double && anchors.contains(&b.a) && anchors.contains(&b.b)
            }) {
                exercised += 1;
            }
            let result = round_trip(molecule, AromaticForm::Kekule);
            log.fixture(
                &format!("smiles-writer/kekule-vinyls-{k}"),
                smiles,
                result.is_ok(),
                None,
                started,
            );
            if let Err(problem) = result {
                panic!("{smiles} variant {k}: {problem}");
            }
        }
    }
    log.emit();
    assert!(
        exercised > 0,
        "no variant put a ring double bond between two vinyl anchors"
    );
}

/// 1,2-difluorocyclohexene with a configuration given through the API on its ring double
/// bond.
fn difluorocyclohexene(specified: bool) -> Molecule {
    let mut b = GraphBuilder::new();
    let ring: Vec<usize> = [0, 0, 2, 2, 2, 2]
        .iter()
        .map(|&h| b.add_atom(AtomSpec::element("C").unwrap().with_hydrogens(h)))
        .collect();
    let f0 = b.add_atom(AtomSpec::element("F").unwrap());
    let f1 = b.add_atom(AtomSpec::element("F").unwrap());
    for (i, &a) in ring.iter().enumerate() {
        let order = if i == 0 {
            BondOrder::Double
        } else {
            BondOrder::Single
        };
        b.add_bond(a, ring[(i + 1) % ring.len()], order).unwrap();
    }
    b.add_bond(ring[0], f0, BondOrder::Single).unwrap();
    b.add_bond(ring[1], f1, BondOrder::Single).unwrap();
    if specified {
        b.add_double_bond_stereo(DoubleBondSpec {
            begin: ring[0],
            end: ring[1],
            begin_ref: Ligand::Vertex(f0),
            end_ref: Ligand::Vertex(f1),
            config: DoubleBondConfig::Cis,
        });
    }
    Molecule::perceive(b.finish().unwrap()).unwrap()
}

/// Planted negative for the fixed-ring rule: the reader sets no configuration across a
/// double bond of a ring of at most seven atoms, so the writer refuses such a configuration
/// rather than drop it. It was never hashed: the id equals the unspecified molecule's, which
/// writes normally.
#[test]
fn a_configuration_on_a_small_ring_double_bond_is_refused_not_dropped() {
    let mut log = Log::new("bd036_08_small_ring_spec.jsonl", "BD-036.08");
    let started = Instant::now();
    let specified = difluorocyclohexene(true);
    let plain = difluorocyclohexene(false);
    let result = write_smiles(&specified, AromaticForm::Perceived);
    let refused = matches!(
        &result,
        Err(WriteError::StereoNotExpressible { reason, .. }) if reason.contains("ring")
    );
    let unhashed = specified.id().unwrap() == plain.id().unwrap();
    let plain_writes = write_smiles(&plain, AromaticForm::Perceived).is_ok();
    let ok = refused && unhashed && plain_writes;
    log.fixture(
        "smiles-writer/small-ring-configuration-refused",
        "FC1=C(F)CCCC1 cis via API",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(
        ok,
        "{result:?}; unhashed {unhashed}; plain writes {plain_writes}"
    );
}
