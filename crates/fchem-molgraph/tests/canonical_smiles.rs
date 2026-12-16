//! The canonical writer must preserve structure and agree across input labellings.
mod support;

use fchem_molgraph::{
    AromaticForm, IoCode, Molecule, WriteError, canonicalization_entries, read_smiles,
    write_canonical_smiles, write_smiles,
};
use support::{Rng, master_seed};

#[test]
fn cyclooctene_directions_survive_a_walk_cut_at_the_alkene_ligand() {
    let cis = read_smiles(r"C1CC/C=C\CCC1").unwrap();
    let trans = read_smiles("C1CC/C=C/CCC1").unwrap();
    let unspecified = read_smiles("C1CCC=CCCC1").unwrap().id().unwrap();
    assert_ne!(cis.id().unwrap(), trans.id().unwrap());
    for (reference, spellings) in [
        (cis, ["C/1=C/CCCCCC1", r"C1=C/CCCCCC\1", r"C/1=C/CCCCCC\1"]),
        (
            trans,
            [r"C\1=C/CCCCCC1", "C1=C/CCCCCC/1", r"C\1=C/CCCCCC/1"],
        ),
    ] {
        let expected = reference.id().unwrap();
        assert_ne!(expected, unspecified);
        for form in [AromaticForm::Perceived, AromaticForm::Kekule] {
            let canonical = write_canonical_smiles(&reference, form).unwrap().text;
            assert_eq!(read_smiles(&canonical).unwrap().id().unwrap(), expected);
            for input in spellings {
                let molecule = read_smiles(input).unwrap();
                assert_eq!(molecule.id().unwrap(), expected, "{input}");
                let plain = write_smiles(&molecule, form).unwrap().text;
                assert!(plain.contains("/1") || plain.contains(r"\1"), "{plain}");
                assert_eq!(read_smiles(&plain).unwrap().id().unwrap(), expected);
                assert_eq!(
                    write_canonical_smiles(&molecule, form).unwrap().text,
                    canonical
                );
            }
        }
    }
}

#[test]
fn shared_marks_propagate_across_a_triene_in_any_atom_order() {
    let mut distinct = std::collections::BTreeSet::new();
    for bits in 0..8 {
        let mark = |mask| if bits & mask == 0 { '/' } else { '\\' };
        let (a, b, c) = (mark(1), mark(2), mark(4));
        let text = format!("F/C=C{a}C=C{b}C=C{c}Cl");
        // Reversing the traversal and flipping all four directions cancel.
        let reverse = format!("Cl{c}C=C{b}C=C{a}C=C/F");
        let m = read_smiles(&text).unwrap();
        let id = m.id().unwrap();
        assert!(distinct.insert(id), "{text}");
        let reordered = m.graph().relabeled(&[0, 1, 2, 6, 7, 3, 4, 5]).unwrap();
        let form = AromaticForm::Perceived;
        let expected = write_canonical_smiles(&m, form).unwrap().text;
        assert_eq!(read_smiles(&expected).unwrap().id().unwrap(), id);
        for alternative in [
            read_smiles(&reverse).unwrap(),
            Molecule::perceive(reordered).unwrap(),
        ] {
            assert_eq!(alternative.id().unwrap(), id);
            let plain = write_smiles(&alternative, form).unwrap();
            assert_eq!(read_smiles(&plain.text).unwrap().id().unwrap(), id);
            assert_eq!(
                write_canonical_smiles(&alternative, form).unwrap().text,
                expected
            );
        }
    }
}

#[test]
fn one_thousand_permutations_preserve_text_and_input_atom_mapping() {
    let seed = master_seed(0x0bd1_8205);
    let mut rng = Rng::new(seed);
    for input in [
        "CCO",
        "[13CH3][NH3+].[Cl-]",
        "*CC(*)c1ccccc1",
        "c1ccc2ccccc2c1",
        "C12C3C4C1C5C2C3C45",
        "N[C@@H](C)C(=O)O",
        "C/C=C/C=C/C",
        "FC=CF",
    ] {
        let molecule = read_smiles(input).unwrap();
        let n = molecule.graph().vertex_count();
        for form in [AromaticForm::Perceived, AromaticForm::Kekule] {
            let expected = write_canonical_smiles(&molecule, form).unwrap();
            let decoded = read_smiles(&expected.text).unwrap();
            assert_eq!(decoded.id().unwrap(), molecule.id().unwrap(), "{input}");
            for trial in 0..1000 {
                let perm = rng.permutation(n);
                let other = Molecule::perceive(molecule.graph().relabeled(&perm).unwrap()).unwrap();
                let output = write_canonical_smiles(&other, form).unwrap();
                assert_eq!(
                    output.text, expected.text,
                    "{input} {form:?} seed={seed} trial={trial}"
                );
                assert_eq!(
                    decoded.graph().relabeled(&output.atom_order).unwrap(),
                    *other.graph(),
                    "{input} {form:?} atom order seed={seed} trial={trial}"
                );
            }
        }
    }
}

#[test]
fn canonical_text_depends_on_stereo_meaning_and_aromatic_form() {
    let text = |input: &str, form| {
        write_canonical_smiles(&read_smiles(input).unwrap(), form)
            .unwrap()
            .text
    };
    let aromatic = AromaticForm::Perceived;
    for (a, b) in [
        ("[C@](F)(F)(Cl)Br", "FC(F)(Cl)Br"),
        ("F[C@H](Cl)Br", "Br[C@@H](Cl)F"),
        ("F/C=C/F", r"F\C=C\F"),
        ("CO.CCO", "OCC.OC"),
        ("c1ccccc1", "C1=CC=CC=C1"),
    ] {
        assert_eq!(text(a, aromatic), text(b, aromatic), "{a} / {b}");
    }
    for a in ["F/C=C/F", r"F/C=C\F"] {
        assert_ne!(text(a, aromatic), text("FC=CF", aromatic));
    }
    assert_ne!(text("F/C=C/F", aromatic), text(r"F/C=C\F", aromatic));
    assert_ne!(
        text("F[C@H](Cl)Br", aromatic),
        text("F[C@@H](Cl)Br", aromatic)
    );
    assert!(text("c1ccccc1", aromatic).contains('c'));
    assert!(text("c1ccccc1", AromaticForm::Kekule).contains('='));
}

#[test]
fn canonical_write_obeys_identity_cap_before_labelling() {
    let molecule = read_smiles(&"C".repeat(201)).unwrap();
    let before = canonicalization_entries();
    let error = write_canonical_smiles(&molecule, AromaticForm::Perceived).unwrap_err();
    assert!(matches!(error, WriteError::Canonicalization(r) if r.code == IoCode::GraphSizeCap));
    assert_eq!(canonicalization_entries(), before);
}

#[test]
fn input_order_writer_fails_the_permutation_control() {
    let a = read_smiles("CC(C)O").unwrap();
    let b = read_smiles("OC(C)C").unwrap();
    let form = AromaticForm::Perceived;
    assert_ne!(
        write_smiles(&a, form).unwrap().text,
        write_smiles(&b, form).unwrap().text
    );
    assert_eq!(
        write_canonical_smiles(&a, form).unwrap().text,
        write_canonical_smiles(&b, form).unwrap().text
    );
}

#[test]
fn writer_errors_name_the_input_vertex() {
    use fchem_molgraph::{AtomSpec, GraphBuilder};
    let mut graph = GraphBuilder::new();
    graph.add_atom(AtomSpec::element("O").unwrap().with_hydrogens(2));
    let labelled = graph.add_atom(
        AtomSpec::element("C")
            .unwrap()
            .with_isotope(1000)
            .unwrap()
            .with_hydrogens(4),
    );
    let molecule = Molecule::perceive(graph.finish().unwrap()).unwrap();
    let error = write_canonical_smiles(&molecule, AromaticForm::Perceived).unwrap_err();
    assert!(matches!(error, WriteError::NotRepresentable { atom, .. } if atom == labelled));
}

#[test]
fn property_1000_seeded_canonical_smiles_roundtrip_and_smiles_codes_unchanged() {
    use std::time::Instant;
    use support::generator::{ALL_CLASSES, GenConfig, SizeMode, case_seed, generate};
    use support::{Input, Log, input_digest, json_str};

    const CASES: usize = 1_000;
    let seed = master_seed(0xBD18_2005);
    let mut log = Log::new("canonical_smiles_roundtrip.jsonl", "BD-182.05");
    let started = Instant::now();

    // Confirm existing OpenSMILES refusal codes are completely unchanged (BD-182.05 Done-when).
    assert_eq!(read_smiles("C(C").unwrap_err().code, IoCode::SmilesSyntax);
    assert_eq!(
        read_smiles("[CH5]").unwrap_err().code,
        IoCode::SmilesValence
    );
    assert_eq!(
        read_smiles("F/C(\\F)=C/F").unwrap_err().code,
        IoCode::SmilesStereoAmbig
    );

    let mut roundtripped = 0usize;
    let mut non_representable = 0usize;
    for case in 0..CASES {
        let class = ALL_CLASSES[case % ALL_CLASSES.len()];
        let generated = generate(
            case_seed(seed, case),
            &GenConfig {
                size: SizeMode::AtMost(24),
                forced: Some(class),
            },
        );
        let mol = Molecule::perceive(generated.graph).unwrap();
        let expected_id = mol.id().unwrap();
        match write_canonical_smiles(&mol, AromaticForm::Perceived) {
            Ok(out) => {
                let decoded = read_smiles(&out.text).unwrap_or_else(|e| {
                    panic!(
                        "seed={seed} case={case} class={} canonical SMILES {:?} failed re-read: {e}",
                        class.name(),
                        out.text
                    )
                });
                let decoded_id = decoded.id().unwrap();
                assert_eq!(
                    decoded_id,
                    expected_id,
                    "seed={seed} case={case} class={} round-trip MoleculeId mismatch on {:?} (orig_atoms={}, dec_atoms={})",
                    class.name(),
                    out.text,
                    mol.graph().vertex_count(),
                    decoded.graph().vertex_count()
                );
                roundtripped += 1;
            }
            Err(
                WriteError::IndeterminacyNotRepresentable
                | WriteError::StereoNotExpressible { .. }
                | WriteError::NotRepresentable { .. },
            ) => {
                non_representable += 1;
            }
            Err(other) => {
                panic!(
                    "seed={seed} case={case} class={} unexpected write error: {other}",
                    class.name()
                );
            }
        }
    }
    assert!(
        roundtripped >= 700,
        "expected majority of 1,000 generated graphs to round-trip canonically; got {roundtripped}"
    );
    log.record(
        "canonical-smiles/property-roundtrip",
        vec![
            ("seed".to_owned(), Input::Seed(seed)),
            (
                "sizing".to_owned(),
                input_digest(&format!("seed={seed};cases={CASES}")),
            ),
        ],
        vec![
            ("cases".to_owned(), CASES.to_string()),
            ("roundtripped".to_owned(), roundtripped.to_string()),
            (
                "non_representable".to_owned(),
                non_representable.to_string(),
            ),
            ("generator".to_owned(), json_str("all-12-molgraph-classes")),
        ],
        "PASS",
        None,
        started,
    );
    log.emit();
}

#[test]
fn partial_ring_spec_drops_to_unspecified_possible_and_roundtrips() {
    use fchem_molgraph::StereoState;

    // 1,4-dimethylcyclohexane with only one centre marked '@' specifies neither cis nor trans;
    // dropping the meaningless '@' must leave both centres UnspecifiedPossible (matching the
    // unmarked graph) so MoleculeId and canonical SMILES round-trip agree identically.
    let partial = read_smiles("C[C@H]1CCC(C)CC1").unwrap();
    let unmarked = read_smiles("CC1CCC(C)CC1").unwrap();
    let partial_states: Vec<StereoState> = partial
        .stereo_elements()
        .unwrap()
        .into_iter()
        .map(|a| a.state)
        .collect();
    let unmarked_states: Vec<StereoState> = unmarked
        .stereo_elements()
        .unwrap()
        .into_iter()
        .map(|a| a.state)
        .collect();
    assert_eq!(
        partial_states,
        vec![
            StereoState::UnspecifiedPossible,
            StereoState::UnspecifiedPossible
        ]
    );
    assert_eq!(partial_states, unmarked_states);
    assert_eq!(partial.id().unwrap(), unmarked.id().unwrap());

    let canonical = write_canonical_smiles(&partial, AromaticForm::Perceived).unwrap();
    let unmarked_canonical = write_canonical_smiles(&unmarked, AromaticForm::Perceived).unwrap();
    assert_eq!(canonical.text, unmarked_canonical.text);
    assert_eq!(
        read_smiles(&canonical.text).unwrap().id().unwrap(),
        partial.id().unwrap()
    );
}
