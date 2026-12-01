use fchem_elements::{Element, RefusalCode};
use fchem_molgraph::{Atom, Bond, BondOrder, MAX_ATOMS, Molecule};
use std::collections::BTreeSet;

fn atom(symbol: &str, hydrogens: u8) -> Atom {
    Atom {
        element: Element::parse(symbol).unwrap(),
        isotope: None,
        charge: 0,
        hydrogens,
    }
}

fn bond(a: usize, b: usize) -> Bond {
    Bond {
        a,
        b,
        order: BondOrder::Single,
    }
}

fn hydrocarbon(n: usize, pairs: &[(usize, usize)]) -> Molecule {
    let mut atoms = vec![atom("C", 4); n];
    for &(i, j) in pairs {
        atoms[i].hydrogens -= 1;
        atoms[j].hydrogens -= 1;
    }
    Molecule::new(atoms, pairs.iter().map(|&(i, j)| bond(i, j)).collect()).unwrap()
}

#[test]
fn topology_and_component_multiplicity_are_identity() {
    let butane = hydrocarbon(4, &[(0, 1), (1, 2), (2, 3)]);
    let isobutane = hydrocarbon(4, &[(0, 1), (0, 2), (0, 3)]);
    assert_ne!(butane.id().unwrap(), isobutane.id().unwrap());
    let methane = hydrocarbon(1, &[]);
    let pair = hydrocarbon(2, &[]);
    assert_ne!(methane.id().unwrap(), pair.id().unwrap());
    let acid = atom("O", 2);
    let alcohol = Molecule::new(vec![atom("C", 3), atom("O", 1), acid], vec![bond(0, 1)]).unwrap();
    let shuffled = Molecule::new(vec![acid, atom("O", 1), atom("C", 3)], vec![bond(2, 1)]).unwrap();
    assert_eq!(alcohol, shuffled);
    assert_eq!(alcohol.id().unwrap(), shuffled.id().unwrap());
}

#[test]
fn isotope_charge_and_hydrogen_convention_are_preserved() {
    let water = Molecule::new(vec![atom("O", 2)], vec![]).unwrap();
    let full = Molecule::new(
        vec![atom("H", 0), atom("O", 0), atom("H", 0)],
        vec![bond(0, 1), bond(1, 2)],
    )
    .unwrap();
    assert_eq!(water, full);
    assert_eq!(full.atoms(), &[atom("O", 2)]);
    assert!(full.bonds().is_empty());
    let d = Atom {
        isotope: Some(2),
        ..atom("H", 0)
    };
    let hdo = Molecule::new(vec![d, atom("O", 1)], vec![bond(0, 1)]).unwrap();
    assert_ne!(water.id().unwrap(), hdo.id().unwrap());
    let hydroxide = Molecule::new(
        vec![Atom {
            charge: -1,
            ..atom("O", 1)
        }],
        vec![],
    )
    .unwrap();
    assert_ne!(water.id().unwrap(), hydroxide.id().unwrap());
    let h2 = Molecule::new(vec![atom("H", 0); 2], vec![bond(0, 1)]).unwrap();
    assert_eq!(h2.atoms().len(), 2);
    let h = atom("H", 0);
    let proton = Molecule::new(vec![Atom { charge: 1, ..h }], vec![]).unwrap();
    let hydride = Molecule::new(vec![Atom { charge: -1, ..h }], vec![]).unwrap();
    assert_ne!(proton.id().unwrap(), hydride.id().unwrap());
}

#[test]
fn bond_order_and_placement_survive_encoding() {
    let make = |order: BondOrder, hydrogens| {
        Molecule::new(
            vec![atom("C", hydrogens); 2],
            vec![Bond { a: 0, b: 1, order }],
        )
        .unwrap()
        .id()
        .unwrap()
    };
    assert_eq!(
        [
            make(BondOrder::Single, 3),
            make(BondOrder::Double, 2),
            make(BondOrder::Triple, 1)
        ]
        .into_iter()
        .collect::<BTreeSet<_>>()
        .len(),
        3
    );
    let chain = |orders: [BondOrder; 3], h: [u8; 4]| {
        let atoms = h.into_iter().map(|n| atom("C", n)).collect();
        let bonds = orders
            .into_iter()
            .enumerate()
            .map(|(a, order)| Bond { a, b: a + 1, order })
            .collect();
        Molecule::new(atoms, bonds).unwrap()
    };
    use BondOrder::{Double as D, Single as S};
    assert_ne!(
        chain([D, S, S], [2, 1, 2, 3]),
        chain([S, D, S], [3, 1, 1, 3])
    );
}

#[test]
fn invalid_domains_refuse_before_an_identity_exists() {
    assert_eq!(
        Molecule::new(vec![], vec![]).unwrap_err().code,
        RefusalCode::SmilesSyntax
    );
    assert_eq!(
        Molecule::new(vec![atom("C", 5)], vec![]).unwrap_err().code,
        RefusalCode::SmilesValence
    );
    assert_eq!(
        Molecule::new(vec![atom("C", 3)], vec![]).unwrap_err().code,
        RefusalCode::SmilesValence
    );
    assert_eq!(
        Molecule::new(vec![atom("Fe", 0)], vec![]).unwrap_err().code,
        RefusalCode::SmilesUnsupported
    );
    assert_eq!(
        Molecule::new(vec![atom("C", 4)], vec![bond(0, 1)])
            .unwrap_err()
            .code,
        RefusalCode::SmilesSyntax
    );
    assert_eq!(
        Molecule::new(vec![atom("C", 4)], vec![bond(0, 0)])
            .unwrap_err()
            .code,
        RefusalCode::SmilesSyntax
    );
    let duplicate = Molecule::new(vec![atom("C", 2); 2], vec![bond(0, 1), bond(1, 0)]).unwrap_err();
    assert_eq!(duplicate.code, RefusalCode::SmilesSyntax);
    let mixed_ring = Molecule::new(
        vec![atom("C", 2), atom("C", 2), atom("C", 2), atom("C", 4)],
        vec![bond(0, 1), bond(1, 2), bond(2, 0)],
    )
    .unwrap_err();
    assert_eq!(mixed_ring.code, RefusalCode::SmilesUnsupported);
    assert_eq!(
        Molecule::new(
            vec![Atom {
                isotope: Some(0),
                ..atom("O", 2)
            }],
            vec![]
        )
        .unwrap_err()
        .code,
        RefusalCode::SmilesSyntax
    );
    assert_eq!(
        Molecule::new(vec![atom("C", 4); MAX_ATOMS + 1], vec![])
            .unwrap_err()
            .code,
        RefusalCode::GraphSizeCap
    );
    let steps: Vec<_> = (1..MAX_ATOMS).map(|j| (j - 1, j)).collect();
    assert!(hydrocarbon(MAX_ATOMS, &steps).id().is_ok());
}

// An independent isomorphism oracle for all 125 labelled trees on five atoms:
// lexicographically least adjacency bit vector across every vertex permutation.
fn permutations(indices: &mut [usize], start: usize, f: &mut impl FnMut(&[usize])) {
    if start == indices.len() {
        f(indices);
        return;
    }
    for i in start..indices.len() {
        indices.swap(start, i);
        permutations(indices, start + 1, f);
        indices.swap(start, i);
    }
}

#[test]
fn all_five_carbon_trees_match_an_exhaustive_adjacency_oracle() {
    let mut observed = BTreeSet::new();
    let mut isomers = BTreeSet::new();
    let mut labelled_trees = 0;
    let edges: Vec<_> = (0..5)
        .flat_map(|i| ((i + 1)..5).map(move |j| (i, j)))
        .collect();
    for bits in 0..(1u16 << edges.len()) {
        if bits.count_ones() != 4 {
            continue;
        }
        let mut pairs = Vec::new();
        let mut adjacent = [[false; 5]; 5];
        for (k, &(i, j)) in edges.iter().enumerate() {
            if bits & (1 << k) != 0 {
                adjacent[i][j] = true;
                adjacent[j][i] = true;
                pairs.push((i, j));
            }
        }
        let mut seen = [false; 5];
        let mut todo = vec![0];
        while let Some(i) = todo.pop() {
            if seen[i] {
                continue;
            }
            seen[i] = true;
            todo.extend((0..5).filter(|&j| adjacent[i][j]));
        }
        if !seen.into_iter().all(|x| x) {
            continue;
        }
        let mut key = u16::MAX;
        permutations(&mut [0, 1, 2, 3, 4], 0, &mut |p| {
            let candidate = edges.iter().fold(0, |bits, &(i, j)| {
                (bits << 1) | u16::from(adjacent[p[i]][p[j]])
            });
            key = key.min(candidate);
        });
        labelled_trees += 1;
        let mol = hydrocarbon(5, &pairs);
        let id = mol.id().unwrap();
        isomers.insert(id);
        observed.insert((key, id));
    }
    assert_eq!(labelled_trees, 125);
    assert_eq!(isomers.len(), 3);
    assert_eq!(observed.len(), 3);
}

#[test]
fn labelled_amino_diol_identity_survives_every_vertex_permutation() {
    let atoms = [
        Atom {
            isotope: Some(18),
            ..atom("O", 1)
        },
        atom("C", 2),
        atom("C", 2),
        atom("N", 1),
        atom("C", 2),
        atom("C", 2),
        atom("O", 1),
    ];
    let original = Molecule::new(atoms.to_vec(), (1..7).map(|i| bond(i - 1, i)).collect()).unwrap();
    let expected = original.id().unwrap();
    let mut checked = 0;
    permutations(&mut [0, 1, 2, 3, 4, 5, 6], 0, &mut |positions| {
        let mut reordered = atoms;
        for (old, &new) in positions.iter().enumerate() {
            reordered[new] = atoms[old];
        }
        let bonds = (1..7)
            .rev()
            .map(|i| bond(positions[i], positions[i - 1]))
            .collect();
        let result = Molecule::new(reordered.to_vec(), bonds).unwrap();
        assert_eq!(result.id().unwrap(), expected);
        checked += 1;
    });
    assert_eq!(checked, 5040);
}
