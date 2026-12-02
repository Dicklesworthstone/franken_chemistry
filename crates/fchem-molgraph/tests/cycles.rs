use fchem_elements::{Element, RefusalCode};
use fchem_molgraph::{Atom, Bond, BondOrder, MAX_ATOMS, Molecule, smiles};
use std::collections::{BTreeMap, BTreeSet};

fn hydrocarbon(n: usize, pairs: &[(usize, usize)]) -> (Vec<Atom>, Vec<Bond>) {
    let mut atoms = vec![
        Atom {
            element: Element::parse("C").unwrap(),
            isotope: None,
            charge: 0,
            hydrogens: 4,
        };
        n
    ];
    let bonds = pairs
        .iter()
        .map(|&(a, b)| {
            atoms[a].hydrogens -= 1;
            atoms[b].hydrogens -= 1;
            Bond {
                a,
                b,
                order: BondOrder::Single,
            }
        })
        .collect();
    (atoms, bonds)
}

fn permutations(values: &mut [usize], at: usize, f: &mut impl FnMut(&[usize])) {
    if at == values.len() {
        f(values);
        return;
    }
    for i in at..values.len() {
        values.swap(i, at);
        permutations(values, at + 1, f);
        values.swap(i, at);
    }
}

#[test]
fn common_cyclic_ingredients_round_trip_with_all_labels() {
    for text in [
        "C1CCCCC1",
        "O=C1OCCCCC1",
        "O=C=NC1CCCCC1",
        "C1COCCO1",
        "CC1CCC(O)CC1",
        "C1CCC2CCCCC2C1",
        "C1CC2CCC1C2",
        "C1CCC2(CC1)CCCC2",
        "C12C3C4C1C5C2C3C45",
        "C1C[13CH2]CC1",
        "C1CC[NH2+]CC1",
        "C1CCC=CC1",
        "C1CCCCC1.O.[Cl-]",
        "[2H]C1CCCCC1",
    ] {
        let molecule = smiles::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
        let written = smiles::write(&molecule);
        let recovered =
            smiles::parse(&written).unwrap_or_else(|e| panic!("{text} -> {written}: {e}"));
        assert_eq!(molecule, recovered, "{text} -> {written}");
        assert_eq!(molecule.id().unwrap(), recovered.id().unwrap());
        assert_eq!(molecule.formula().unwrap(), recovered.formula().unwrap());
    }
    for (a, b) in [
        ("C1CCCCC1", "C%12CCCCC%12"),
        ("O=C1OCCCCC1", "O=C1CCCCCO1"),
        ("O=C=NC1CCCCC1", "C1CCC(N=C=O)CC1"),
        ("CC1CCC(O)CC1", "OC1CCC(C)CC1"),
        ("C=1CCCCC1", "C1CCCCC=1"),
        ("C=1CCCCC=1", "C1=CCCCC1"),
        ("C1.C1", "CC"),
    ] {
        assert_eq!(
            smiles::parse(a).unwrap().id().unwrap(),
            smiles::parse(b).unwrap().id().unwrap(),
            "{a}, {b}"
        );
    }
    assert_ne!(
        smiles::parse("CC1CCC(O)CC1").unwrap(),
        smiles::parse("CC1CC(O)CCC1").unwrap()
    );
    assert_ne!(
        smiles::parse("C1CCCCC1").unwrap(),
        smiles::parse("C1CCC=CC1").unwrap()
    );
}

#[test]
fn malformed_closures_and_unsupported_aromaticity_or_stereo_refuse() {
    for text in [
        "1C",
        "C1",
        "C1CC1C2",
        "C%",
        "C%1",
        "C%a1",
        "C11",
        "C1C1",
        "C=1CCCCC-1",
        "C(1CC1)",
        "C(=1CCCCC1)",
    ] {
        assert_eq!(
            smiles::parse(text).unwrap_err().code,
            RefusalCode::SmilesSyntax,
            "{text}"
        );
    }
    assert_eq!(
        smiles::parse("C1(C)(C)(C)CC1").unwrap_err().code,
        RefusalCode::SmilesValence
    );
    for text in [
        "c1ccccc1",
        "C1:C:C:C:C:C:1",
        "C1CC[C@H](O)CC1",
        "C1CC/C=C/CC1",
    ] {
        assert_eq!(
            smiles::parse(text).unwrap_err().code,
            RefusalCode::SmilesUnsupported,
            "{text}"
        );
    }
    // Every byte is still safely rejected or consumed in a ring-bearing context.
    for byte in 0u8..=255 {
        let _ = smiles::parse_bytes(&[b'C', b'1', b'C', byte, b'C', b'1']);
    }
}

#[test]
fn cyclic_repeat_units_retain_attachment_placement() {
    let a = smiles::parse_repeat_unit("*C1CCC(*)CC1").unwrap();
    let b = smiles::parse_repeat_unit("C1CC(*)CCC1*").unwrap();
    assert_eq!(a.id().unwrap(), b.id().unwrap());
    assert_eq!(
        a.id().unwrap(),
        smiles::parse_repeat_unit(&smiles::write_repeat_unit(&a))
            .unwrap()
            .id()
            .unwrap()
    );
    assert_ne!(
        a.id().unwrap(),
        smiles::parse_repeat_unit("*C1CC(*)CCC1")
            .unwrap()
            .id()
            .unwrap()
    );
    assert_ne!(
        a.id().unwrap(),
        smiles::parse("CC1CCC(C)CC1").unwrap().id().unwrap()
    );
}

#[test]
fn all_five_vertex_graphs_match_an_independent_exhaustive_oracle() {
    // Full adjacency, across all 120 permutations, is independent of the
    // production tree/necklace/refinement algorithms. Degree fixes each H count.
    let edges: Vec<_> = (0..5)
        .flat_map(|a| ((a + 1)..5).map(move |b| (a, b)))
        .collect();
    let mut oracle_to_id = BTreeMap::new();
    let mut id_to_oracle = BTreeMap::new();
    for mask in 0..(1u16 << edges.len()) {
        let pairs: Vec<_> = edges
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, edge)| *edge)
            .collect();
        let mut matrix = [[false; 5]; 5];
        for &(a, b) in &pairs {
            matrix[a][b] = true;
            matrix[b][a] = true;
        }
        let mut key = u16::MAX;
        permutations(&mut [0, 1, 2, 3, 4], 0, &mut |order| {
            let candidate = edges.iter().fold(0, |bits, &(a, b)| {
                (bits << 1) | u16::from(matrix[order[a]][order[b]])
            });
            key = key.min(candidate);
        });
        let (atoms, bonds) = hydrocarbon(5, &pairs);
        let molecule = Molecule::new(atoms, bonds).unwrap();
        let id = molecule.id().unwrap();
        if let Some(old) = oracle_to_id.insert(key, id) {
            assert_eq!(old, id);
        }
        if let Some(old) = id_to_oracle.insert(id, key) {
            assert_eq!(old, key);
        }
        assert_eq!(molecule, smiles::parse(&smiles::write(&molecule)).unwrap());
    }
    assert_eq!(oracle_to_id.len(), 34);
    assert_eq!(id_to_oracle.len(), 34);
}

#[test]
fn regular_nonisomorphic_graphs_and_permutations_cannot_alias() {
    let prism = [
        (0, 1),
        (1, 2),
        (2, 0),
        (3, 4),
        (4, 5),
        (5, 3),
        (0, 3),
        (1, 4),
        (2, 5),
    ];
    let bipartite = [
        (0, 3),
        (0, 4),
        (0, 5),
        (1, 3),
        (1, 4),
        (1, 5),
        (2, 3),
        (2, 4),
        (2, 5),
    ];
    let mut ids = BTreeSet::new();
    for pairs in [prism, bipartite] {
        let (atoms, bonds) = hydrocarbon(6, &pairs);
        let expected = Molecule::new(atoms.clone(), bonds.clone())
            .unwrap()
            .id()
            .unwrap();
        ids.insert(expected);
        permutations(&mut [0, 1, 2, 3, 4, 5], 0, &mut |order| {
            let mut reordered = atoms.clone();
            for (old, &new) in order.iter().enumerate() {
                reordered[new] = atoms[old];
            }
            let shuffled = bonds
                .iter()
                .rev()
                .map(|bond| Bond {
                    a: order[bond.b],
                    b: order[bond.a],
                    order: bond.order,
                })
                .collect();
            assert_eq!(
                Molecule::new(reordered, shuffled).unwrap().id().unwrap(),
                expected
            );
        });
    }
    assert_eq!(
        ids.len(),
        2,
        "equal degree and refinement colour do not prove isomorphism"
    );
}

#[test]
fn labelled_decorated_cycle_survives_one_thousand_atom_permutations() {
    let original = smiles::parse("[13CH2]1CC(O)(C)CC(=O)N1").unwrap();
    let expected = original.id().unwrap();
    let mut seed = 0x734a_b68d_c275_190fu64;
    for _ in 0..1000 {
        let mut positions: Vec<_> = (0..original.atoms().len()).collect();
        for i in (1..positions.len()).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            positions.swap(i, seed as usize % (i + 1));
        }
        let mut atoms = original.atoms().to_vec();
        for (old, &new) in positions.iter().enumerate() {
            atoms[new] = original.atoms()[old];
        }
        let bonds = original
            .bonds()
            .iter()
            .rev()
            .map(|bond| Bond {
                a: positions[bond.b],
                b: positions[bond.a],
                order: bond.order,
            })
            .collect();
        assert_eq!(Molecule::new(atoms, bonds).unwrap().id().unwrap(), expected);
    }
}

#[test]
fn largest_simple_ring_and_two_digit_writer_labels_round_trip() {
    let text = format!("C1{}1", "C".repeat(MAX_ATOMS - 1));
    let molecule = smiles::parse(&text).unwrap();
    assert_eq!(molecule, smiles::parse(&smiles::write(&molecule)).unwrap());
    let mut pairs = Vec::new();
    for triangle in 0..11 {
        let a = 3 * triangle;
        pairs.extend([(a, a + 1), (a + 1, a + 2), (a + 2, a)]);
        if a > 0 {
            pairs.push((a - 3, a));
        }
    }
    let (mut atoms, bonds) = hydrocarbon(33, &pairs);
    // Synthetic entered isotope labels break symmetry for this writer fixture.
    for (i, atom) in atoms.iter_mut().enumerate() {
        atom.isotope = Some(12 + i as u16);
    }
    let molecule = Molecule::new(atoms, bonds).unwrap();
    let output = smiles::write(&molecule);
    assert!(output.contains("%10"), "{output}");
    assert_eq!(molecule, smiles::parse(&output).unwrap());
}

#[test]
fn hard_graphs_refuse_without_emitting_an_approximate_identity() {
    // Independent twin pairs give exponentially many discrete labellings.
    let pairs: Vec<_> = (0..11)
        .flat_map(|layer| {
            (0..2).flat_map(move |a| (0..2).map(move |b| (2 * layer + a, 2 * (layer + 1) + b)))
        })
        .collect();
    let (atoms, bonds) = hydrocarbon(24, &pairs);
    let error = Molecule::new(atoms, bonds).unwrap_err();
    assert_eq!(error.code, RefusalCode::SmilesUnsupported);
    assert!(error.reason.contains("work limit"));

    let pairs: Vec<_> = (0..100)
        .flat_map(|a| [(a, (a + 1) % 100), (a, (a + 2) % 100)])
        .collect();
    let (atoms, bonds) = hydrocarbon(100, &pairs);
    let error = Molecule::new(atoms, bonds).unwrap_err();
    assert_eq!(error.code, RefusalCode::SmilesUnsupported);
    assert!(error.reason.contains("100 ring-closure"));
}
