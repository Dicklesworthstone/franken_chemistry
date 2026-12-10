//! BD-182.06, G-VV-CG3-01 (canonical SMILES arm): 1,000 seeded random atom permutations
//! per generated graph produce one byte-identical canonical SMILES string, and a PD-27
//! planted writer (colour refinement with ties broken by input order) fails on a graph
//! with tied atoms.

mod support;

use fchem_molgraph::{
    AromaticForm, BondOrder, MolGraph, Molecule, Vertex, read_smiles, write_canonical_smiles,
    write_smiles,
};
use std::collections::BTreeSet;
use std::time::Instant;
use support::generator::{ALL_CLASSES, GenConfig, SizeMode, case_seed, generate};
use support::{Input, Log, Rng, input_digest, json_str, master_seed};

/// Planted PD-27 canonical SMILES writer: performs 1-WL colour refinement to a stable
/// partition, then breaks remaining ties by input vertex index before calling `write_smiles`.
fn pd27_write_canonical_smiles(molecule: &Molecule) -> String {
    let g: &MolGraph = molecule.graph();
    let n = g.vertex_count();
    let rank = |keys: &[Vec<u64>]| -> Vec<u64> {
        let mut sorted: Vec<&Vec<u64>> = keys.iter().collect();
        sorted.sort();
        sorted.dedup();
        keys.iter()
            .map(|k| sorted.binary_search(&k).expect("present") as u64)
            .collect()
    };
    let initial: Vec<Vec<u64>> = g
        .vertices()
        .iter()
        .map(|v| match v {
            Vertex::AttachmentSite => vec![1, 0, 0, 0, 0],
            Vertex::Atom(a) => vec![
                0,
                u64::from(a.atomic_number()),
                u64::from(a.isotope().unwrap_or(0)),
                a.charge as u8 as u64,
                u64::from(a.hydrogens),
            ],
        })
        .collect();
    let mut colour = rank(&initial);
    loop {
        let keys: Vec<Vec<u64>> = (0..n)
            .map(|v| {
                let mut nbrs: Vec<u64> = g
                    .neighbors(v)
                    .iter()
                    .map(|&(w, b)| {
                        let o = match g.bonds()[b].order {
                            BondOrder::Single => 1,
                            BondOrder::Double => 2,
                            BondOrder::Triple => 3,
                            BondOrder::Quadruple => 4,
                            BondOrder::Aromatic => 5,
                        };
                        colour[w] * 8 + o
                    })
                    .collect();
                nbrs.sort_unstable();
                let mut key = vec![colour[v]];
                key.extend(nbrs);
                key
            })
            .collect();
        let next = rank(&keys);
        let before = colour.iter().collect::<BTreeSet<_>>().len();
        let after = next.iter().collect::<BTreeSet<_>>().len();
        colour = next;
        if after == before {
            break;
        }
    }
    // PD-27 defect: remaining ties are broken by input vertex index `v`.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&v| (colour[v], v));
    let mut inv = vec![0usize; n];
    for (pos, &v) in order.iter().enumerate() {
        inv[v] = pos;
    }
    let relabeled = Molecule::perceive(g.relabeled(&inv).unwrap()).unwrap();
    write_smiles(&relabeled, AromaticForm::Perceived)
        .unwrap()
        .text
}

#[test]
fn cg3_01_canonical_smiles_planted_pd27_input_order_tie_break_fails() {
    let mut log = Log::new("cg3_01_canonical_smiles_planted.jsonl", "BD-182.06");
    let started = Instant::now();

    // Regular cubic graph with tied 1-WL colours (all 8 carbons share the same colour, while
    // different relabellings induce different DFS spanning-tree ring closure encodings under
    // PD-27 input-order tie-breaking!).
    let base = read_smiles("C12C3C4C1C5C2C3C45").unwrap();
    let n = base.graph().vertex_count();
    let mut rng = Rng::new(master_seed(0xBD18_2006));
    let mut pd27_strings = BTreeSet::new();
    let mut honest_strings = BTreeSet::new();

    for _ in 0..64 {
        let perm = rng.permutation(n);
        let permuted = Molecule::perceive(base.graph().relabeled(&perm).unwrap()).unwrap();
        pd27_strings.insert(pd27_write_canonical_smiles(&permuted));
        honest_strings.insert(
            write_canonical_smiles(&permuted, AromaticForm::Perceived)
                .unwrap()
                .text,
        );
    }

    assert!(
        pd27_strings.len() > 1,
        "PD-27 writer must emit >1 distinct strings on cubane with tied atoms; got {pd27_strings:?}"
    );
    assert_eq!(
        honest_strings.len(),
        1,
        "honest canonical writer must emit exactly 1 string across all permutations; got {honest_strings:?}"
    );

    log.record(
        "cg3-01/planted-pd27-canonical-smiles",
        vec![("fixture".to_owned(), input_digest("C12C3C4C1C5C2C3C45"))],
        vec![
            ("pd27_distinct".to_owned(), pd27_strings.len().to_string()),
            ("honest_distinct".to_owned(), honest_strings.len().to_string()),
        ],
        "PASS",
        None,
        started,
    );
    log.emit();
}

#[test]
fn cg3_01_canonical_smiles_honest_1000_permutations_byte_identical() {
    const PERMUTATIONS: usize = 1_000;
    let seed = master_seed(0xBD18_2006 ^ 0x55AA);
    let mut rng = Rng::new(seed);
    let mut log = Log::new("cg3_01_canonical_smiles_honest.jsonl", "BD-182.06");
    let started = Instant::now();

    // Collect one representable generated graph per feature class (all 12 classes).
    let mut graphs: Vec<(String, Molecule)> = Vec::new();
    for (idx, class) in ALL_CLASSES.iter().enumerate() {
        let mut attempt = 0usize;
        let mol = loop {
            let g = generate(
                case_seed(seed, idx * 100 + attempt),
                &GenConfig {
                    size: SizeMode::AtMost(24),
                    forced: Some(*class),
                },
            );
            let m = Molecule::perceive(g.graph).unwrap();
            if write_canonical_smiles(&m, AromaticForm::Perceived).is_ok() {
                break m;
            }
            attempt += 1;
            assert!(attempt < 100, "could not find representable graph for {}", class.name());
        };
        graphs.push((class.name().to_owned(), mol));
    }

    for (name, mol) in &graphs {
        let expected = write_canonical_smiles(mol, AromaticForm::Perceived)
            .unwrap()
            .text;
        let n = mol.graph().vertex_count();
        let mut distinct = BTreeSet::new();
        distinct.insert(expected.clone());
        for trial in 0..PERMUTATIONS {
            let perm = rng.permutation(n);
            let other = Molecule::perceive(mol.graph().relabeled(&perm).unwrap()).unwrap();
            let actual = write_canonical_smiles(&other, AromaticForm::Perceived)
                .unwrap()
                .text;
            if actual != expected {
                panic!(
                    "CG3-01 canonical SMILES failed: graph={name} seed={seed} trial={trial} expected={expected:?} actual={actual:?}"
                );
            }
            distinct.insert(actual);
        }
        assert_eq!(distinct.len(), 1);
        log.record(
            &format!("cg3-01/honest/{name}"),
            vec![
                ("seed".to_owned(), Input::Seed(seed)),
                ("canonical".to_owned(), input_digest(&expected)),
            ],
            vec![
                ("permutations".to_owned(), PERMUTATIONS.to_string()),
                ("distinct_strings".to_owned(), distinct.len().to_string()),
                ("graph".to_owned(), json_str(name)),
            ],
            "PASS",
            None,
            started,
        );
    }
    log.emit();
}
