//! FW-64.01: every acyclic saturated carbon skeleton with 1 to 12 carbons, read from several
//! spellings each, against OEIS A000602 (https://oeis.org/A000602, offset 0). The tree enumerator
//! and spelling writer are written for this test and share no code with fchem-molgraph. The browser
//! twin is `web/src/alkane-census.test.ts`. Constitutional isomers only: no rings, heteroatoms or
//! stereo.

use fchem_formula::Formula;
use fchem_molgraph::{AromaticForm, BondOrder, read_smiles, write_canonical_smiles};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

/// A000602 for n = 1..=12.
const A000602: [usize; 12] = [1, 1, 1, 2, 3, 5, 9, 18, 35, 75, 159, 355];

type Tree = Vec<Vec<usize>>;

/// A rooted tree is an unordered multiset of smaller rooted trees. Balanced delimiters make the
/// sorted children uniquely decodable. The least encoding over every root forgets the root.
fn shape(tree: &Tree) -> String {
    fn visit(tree: &Tree, i: usize, parent: Option<usize>) -> String {
        let mut children: Vec<String> = tree[i]
            .iter()
            .filter(|&&j| Some(j) != parent)
            .map(|&j| visit(tree, j, Some(i)))
            .collect();
        children.sort();
        format!("({})", children.concat())
    }
    (0..tree.len())
        .map(|i| visit(tree, i, None))
        .min()
        .expect("a tree has a vertex")
}

/// Deleting a leaf of any skeleton with two or more carbons leaves a smaller skeleton in which the
/// former neighbour has degree below 4, so adding a leaf to every such vertex reaches every skeleton.
fn grow(previous: &[Tree]) -> Vec<Tree> {
    let mut unique = BTreeMap::new();
    for tree in previous {
        for i in 0..tree.len() {
            if tree[i].len() == 4 {
                continue;
            }
            let mut next = tree.clone();
            next[i].push(tree.len());
            next.push(vec![i]);
            unique.insert(shape(&next), next);
        }
    }
    unique.into_values().collect()
}

fn write(tree: &Tree, i: usize, parent: Option<usize>, reverse: bool) -> String {
    let mut children: Vec<usize> = tree[i]
        .iter()
        .copied()
        .filter(|&j| Some(j) != parent)
        .collect();
    if reverse {
        children.reverse();
    }
    let last = children.len().saturating_sub(1);
    let mut out = String::from("C");
    for (k, &j) in children.iter().enumerate() {
        let child = write(tree, j, Some(i), reverse);
        if k == last {
            out.push_str(&child);
        } else {
            out.push('(');
            out.push_str(&child);
            out.push(')');
        }
    }
    out
}

/// One spelling from every root in both branch orders. Symmetry collapses the traversals of the
/// smallest skeletons, so those also get explicit hydrogen and an explicit zero charge.
fn spellings(tree: &Tree) -> BTreeSet<String> {
    let mut texts = BTreeSet::new();
    for reverse in [false, true] {
        for i in 0..tree.len() {
            texts.insert(write(tree, i, None, reverse));
        }
    }
    if texts.len() < 3 {
        let tail = write(tree, 0, None, false)[1..].to_owned();
        let h = 4 - tree[0].len();
        texts.insert(format!("[CH{h}]{tail}"));
        texts.insert(format!("[CH{h}+0]{tail}"));
    }
    texts
}

/// Reads one spelling and checks everything but its identity against the enumerated tree: formula,
/// heavy-atom count, single bonds, per-atom hydrogens and the graph's shape.
fn read(text: &str, tree: &Tree, key: &str) -> ([u8; 32], String) {
    let n = tree.len();
    let molecule = read_smiles(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    let hill = if n == 1 {
        "CH4".to_owned()
    } else {
        format!("C{n}H{}", 2 * n + 2)
    };
    let expected = Formula::parse(&hill).expect("Hill formula").canonical();
    let formula = molecule
        .formula()
        .unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert_eq!(formula.canonical(), expected, "{text}");

    let graph = molecule.graph();
    assert_eq!(graph.heavy_atom_count(), n, "{text}");
    assert_eq!(graph.vertex_count(), n, "{text}");
    assert_eq!(graph.bonds().len(), n - 1, "{text}");
    let mut observed: Tree = vec![Vec::new(); n];
    for bond in graph.bonds() {
        assert_eq!(bond.order, BondOrder::Single, "{text}");
        observed[bond.a].push(bond.b);
        observed[bond.b].push(bond.a);
    }
    // n - 1 edges and connected implies a tree.
    let mut connected = vec![false; n];
    let mut stack = vec![0];
    while let Some(i) = stack.pop() {
        if !std::mem::replace(&mut connected[i], true) {
            stack.extend(observed[i].iter().copied());
        }
    }
    assert!(connected.iter().all(|&c| c), "{text}");
    // Counts alone could miss an interchange of two skeletons.
    assert_eq!(shape(&observed), key, "{text}");
    for (i, vertex) in graph.vertices().iter().enumerate() {
        let atom = vertex
            .atom()
            .unwrap_or_else(|| panic!("{text}: vertex {i} is not an atom"));
        assert_eq!(atom.atomic_number(), 6, "{text}");
        assert_eq!(atom.charge, 0, "{text}");
        assert_eq!(usize::from(atom.hydrogens), 4 - observed[i].len(), "{text}");
    }

    let id = molecule.id().unwrap_or_else(|e| panic!("{text}: {e}"));
    let canonical = write_canonical_smiles(&molecule, AromaticForm::Perceived)
        .unwrap_or_else(|e| panic!("{text}: {e:?}"))
        .text;
    assert!(
        !canonical.is_empty() && canonical.bytes().all(|b| matches!(b, b'C' | b'(' | b')')),
        "{text} -> {canonical}"
    );
    (*id.as_bytes(), canonical)
}

/// Spellings read and distinct identities, or the first failure: two spellings of one skeleton
/// with different identities, or a number of identities that differs from `expected`.
fn census<K: Ord>(
    trees: &[Tree],
    expected: usize,
    mut identify: impl FnMut(&str, &Tree, &str) -> K,
) -> Result<(usize, usize), String> {
    let mut ids = BTreeSet::new();
    let mut inputs = 0;
    for tree in trees {
        let key = shape(tree);
        let texts = spellings(tree);
        assert!(texts.len() >= 3, "{key}");
        inputs += texts.len();
        let mut seen: Vec<K> = texts.iter().map(|t| identify(t, tree, &key)).collect();
        seen.sort();
        seen.dedup();
        if seen.len() != 1 {
            return Err(format!("invariance failure for {texts:?}"));
        }
        ids.extend(seen);
    }
    if ids.len() != expected {
        return Err(format!(
            "count mismatch, got {} expected {expected}",
            ids.len()
        ));
    }
    Ok((inputs, ids.len()))
}

#[test]
fn census_rejects_erased_branches_and_literal_input_identity() {
    let butanes = grow(&grow(&grow(&[vec![vec![]]])));
    assert_eq!(butanes.len(), 2);
    let erased = census(&butanes, 2, |text, _, _| text.replace(|c| c != 'C', ""));
    assert!(erased.is_err_and(|e| e.starts_with("count mismatch")));
    let literal = census(&butanes, 2, |text, _, _| text.to_owned());
    assert!(literal.is_err_and(|e| e.starts_with("invariance failure")));
}

#[test]
fn all_acyclic_saturated_carbon_skeletons_through_c12_agree_with_a000602() {
    let mut trees: Vec<Tree> = vec![vec![vec![]]];
    let mut all = BTreeSet::new();
    let (mut spelled, mut skeletons) = (0, 0);
    let started = Instant::now();
    for (index, &expected) in A000602.iter().enumerate() {
        let n = index + 1;
        let start = Instant::now();
        if index > 0 {
            trees = grow(&trees);
        }
        assert_eq!(trees.len(), expected, "C{n} skeletons");
        let mut canonical_by_key: BTreeMap<String, String> = BTreeMap::new();
        let (inputs, distinct) = census(&trees, expected, |text, tree, key| {
            let (id, canonical) = read(text, tree, key);
            match canonical_by_key.get(key) {
                Some(first) => assert_eq!(&canonical, first, "{text}"),
                None => {
                    // The canonical spelling reads back to the same identity and spelling.
                    assert_eq!(
                        read(&canonical, tree, key),
                        (id, canonical.clone()),
                        "{text}"
                    );
                    canonical_by_key.insert(key.to_owned(), canonical);
                    assert!(all.insert(id), "{text}: an identity seen at a smaller n");
                }
            }
            id
        })
        .unwrap_or_else(|e| panic!("C{n}: {e}"));
        spelled += inputs;
        skeletons += distinct;
        eprintln!(
            r#"{{"n":{n},"spellings":{inputs},"distinct_ids":{distinct},"expected":{expected},"elapsed_ms":{}}}"#,
            start.elapsed().as_millis()
        );
    }
    assert_eq!(skeletons, A000602.iter().sum::<usize>());
    assert_eq!(all.len(), skeletons);
    eprintln!(
        r#"{{"census":"A000602","n_max":12,"skeletons":{skeletons},"spellings":{spelled},"elapsed_ms":{}}}"#,
        started.elapsed().as_millis()
    );
}
