//! Vertex order, as CONTRACT.md's Invariants state it: `parse_smiles` numbers vertices in text order (atoms and `*`
//! attachment sites in one sequence, through branches and ring closures), and perception folds only plain hydrogens,
//! keeping the relative order of every other vertex. fchem-polymer's BigSMILES reader keys typed sites on both.

use fchem_molgraph::{Molecule, Vertex, parse_smiles, read_smiles};

fn labels(vertices: &[Vertex]) -> Vec<String> {
    vertices
        .iter()
        .map(|vertex| match vertex.atom() {
            Some(atom) => match atom.isotope() {
                Some(mass) => format!("{mass}{}", atom.symbol()),
                None => atom.symbol().to_string(),
            },
            None => "*".to_string(),
        })
        .collect()
}

#[test]
fn parse_numbers_vertices_in_text_order() {
    // A branch, a site inside the branch, a ring closure and a bracket isotope.
    let graph = parse_smiles("OC(*)C1CC1N[2H]").expect("parses");
    assert_eq!(
        labels(graph.vertices()),
        ["O", "C", "*", "C", "C", "C", "N", "2H"]
    );
    // Sites are numbered where they are written, not appended.
    let graph = parse_smiles("*CC(*)O*").expect("parses");
    assert_eq!(labels(graph.vertices()), ["*", "C", "C", "*", "O", "*"]);
}

#[test]
fn perception_folds_only_plain_hydrogens_and_keeps_order() {
    // Input vertices: H, O, C, 2H, H, N. The two unlabelled single-bonded H fold into O and C; the deuterium is
    // isotope-labelled, so it stays a vertex in its place.
    let graph = parse_smiles("[H]OC([2H])([H])N").expect("parses");
    assert_eq!(labels(graph.vertices()), ["H", "O", "C", "2H", "H", "N"]);
    let molecule = Molecule::perceive(graph).expect("perceives");
    let vertices = molecule.graph().vertices();
    assert_eq!(labels(vertices), ["O", "C", "2H", "N"]);
    let hydrogens: Vec<u8> = vertices
        .iter()
        .map(|v| v.atom().expect("no site here").hydrogens)
        .collect();
    assert_eq!(
        hydrogens,
        [1, 1, 0, 2],
        "O and C each gain the one folded H; N keeps its implicit two"
    );
    // The same molecule through read_smiles gives the same perceived graph.
    let read = read_smiles("[H]OC([2H])([H])N").expect("reads");
    assert_eq!(read.graph(), molecule.graph());
}

#[test]
fn hydrogens_that_carry_information_stay_vertices_in_order() {
    // H2 (H bonded to H), and a hydrogen on an attachment site, are not plain; both stay where they are written.
    let molecule = read_smiles("[H][H].*[H].C").expect("reads");
    assert_eq!(
        labels(molecule.graph().vertices()),
        ["H", "H", "*", "H", "C"]
    );
}
