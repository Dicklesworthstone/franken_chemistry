//! The canonical writer must preserve structure and agree across input labellings.
mod support;

use fchem_molgraph::{
    AromaticForm, IoCode, Molecule, WriteError, canonicalization_entries, read_smiles,
    write_canonical_smiles, write_smiles,
};
use support::{Rng, master_seed};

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
