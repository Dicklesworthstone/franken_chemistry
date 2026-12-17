//! FW-64.02: two more finite censuses against OEIS, each written for this test and sharing no code
//! with fchem-molgraph.
//!
//! - Monosubstituted alkanes C(n)H(2n+1)X with X = OH and X = Cl, one per alkyl group: A000598.
//! - Alkanes C(n)H(2n+2) counted with their stereoisomers, enantiomers apart: A000628. Every carbon
//!   with three or four carbon neighbours gets each tetrahedral mark, whether or not it is a
//!   stereocentre, so marks on carbons that are not stereocentres must not split an identity.
//!
//! The constants are also recomputed here by Pólya's cycle-index counts, which use no enumeration.
//! The census helpers mirror `alkane_census.rs` rather than import it, so each target stands alone.

use fchem_formula::Formula;
use fchem_molgraph::{AromaticForm, BondOrder, read_smiles, write_canonical_smiles};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

/// A000602 for n = 1..=12 (used only by the planted stereo control and the Pólya check).
const A000602: [usize; 12] = [1, 1, 1, 2, 3, 5, 9, 18, 35, 75, 159, 355];
/// A000598 for n = 1..=12: alkyl groups C(n)H(2n+1), so monosubstituted alkanes.
const A000598: [usize; 12] = [1, 1, 2, 4, 8, 17, 39, 89, 211, 507, 1238, 3057];
/// A000628 for n = 1..=12: alkanes counting stereoisomers, enantiomers counted apart.
const A000628: [usize; 12] = [1, 1, 1, 2, 3, 5, 11, 24, 55, 136, 345, 900];
/// Largest n per class. Chlorides stop earlier to keep the merge lane short.
const N_ALCOHOL: usize = 12;
const N_CHLORIDE: usize = 10;
const N_STEREO: usize = 12;

type Tree = Vec<Vec<usize>>;

// ---- Pólya: generating functions from cycle indices, no enumeration ------------------------------

const TERMS: usize = 13;

fn mul(a: &[i128], b: &[i128]) -> Vec<i128> {
    let mut c = vec![0; TERMS];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().take(TERMS - i).enumerate() {
            c[i + j] += x * y;
        }
    }
    c
}

/// a(x^k).
fn at(a: &[i128], k: usize) -> Vec<i128> {
    let mut c = vec![0; TERMS];
    for (i, x) in a.iter().enumerate().take_while(|(i, _)| i * k < TERMS) {
        c[i * k] = *x;
    }
    c
}

fn exact(num: i128, den: i128) -> i128 {
    assert_eq!(num % den, 0, "{num}/{den} is not an integer");
    num / den
}

/// Rooted counts r (a carbon with three slots, each hydrogen or a smaller group) and unrooted counts
/// t (Otter: vertex-rooted minus edge-rooted plus symmetric edges). `chiral` uses the rotation groups
/// C3 and A4, so mirror images count apart; otherwise S3 and S4.
fn polya(chiral: bool) -> (Vec<i128>, Vec<i128>) {
    let mut r = vec![0; TERMS];
    r[0] = 1;
    for n in 1..TERMS {
        let m = n - 1;
        let r3 = mul(&mul(&r, &r), &r);
        r[n] = if chiral {
            exact(r3[m] + 2 * at(&r, 3)[m], 3)
        } else {
            exact(r3[m] + 3 * mul(&at(&r, 2), &r)[m] + 2 * at(&r, 3)[m], 6)
        };
    }
    let r2 = mul(&r, &r);
    let r4 = mul(&r2, &r2);
    let (r_2, r_3) = (at(&r, 2), at(&r, 3));
    let mut groups = r.clone();
    groups[0] = 0;
    let pairs = mul(&groups, &groups);
    let mut t = vec![0; TERMS];
    for n in 1..TERMS {
        let m = n - 1;
        let vertex = if chiral {
            exact(r4[m] + 8 * mul(&r, &r_3)[m] + 3 * mul(&r_2, &r_2)[m], 12)
        } else {
            exact(
                r4[m]
                    + 6 * mul(&r2, &r_2)[m]
                    + 3 * mul(&r_2, &r_2)[m]
                    + 8 * mul(&r, &r_3)[m]
                    + 6 * at(&r, 4)[m],
                24,
            )
        };
        t[n] = vertex - exact(pairs[n] - r_2[n], 2);
    }
    (r, t)
}

// ---- Skeletons, as in alkane_census.rs ------------------------------------------------------------

fn rooted(tree: &Tree, i: usize, parent: Option<usize>) -> String {
    let mut children: Vec<String> = tree[i]
        .iter()
        .filter(|&&j| Some(j) != parent)
        .map(|&j| rooted(tree, j, Some(i)))
        .collect();
    children.sort();
    format!("({})", children.concat())
}

fn shape(tree: &Tree) -> String {
    (0..tree.len())
        .map(|i| rooted(tree, i, None))
        .min()
        .expect("a tree has a vertex")
}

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

fn skeletons(n_max: usize) -> Vec<Vec<Tree>> {
    let mut all = vec![vec![vec![vec![]]]];
    while all.len() < n_max {
        let next = grow(all.last().unwrap());
        all.push(next);
    }
    for (index, trees) in all.iter().enumerate() {
        assert_eq!(trees.len(), A000602[index], "C{} skeletons", index + 1);
    }
    all
}

// ---- Labelled graphs with tetrahedral marks --------------------------------------------------------

/// A tree of heavy atoms. `mark[i]` is an abstract configuration of a carbon with three or four heavy
/// neighbours: `true` means `@` when the neighbours are listed as the implicit hydrogen (if any)
/// followed by `adj[i]` in order.
#[derive(Clone)]
struct Graph {
    label: Vec<&'static str>,
    adj: Tree,
    mark: Vec<Option<bool>>,
}

impl Graph {
    fn plain(tree: &Tree) -> Self {
        Self {
            label: vec!["C"; tree.len()],
            adj: tree.clone(),
            mark: vec![None; tree.len()],
        }
    }

    fn hydrogens(&self, i: usize) -> usize {
        let valence = match self.label[i] {
            "C" => 4,
            "O" => 2,
            _ => 1,
        };
        valence - self.adj[i].len()
    }
}

/// Whether `written` is an odd permutation of `reference`.
fn odd(reference: &[Option<usize>], written: &[Option<usize>]) -> bool {
    let p: Vec<usize> = written
        .iter()
        .map(|w| {
            reference
                .iter()
                .position(|r| r == w)
                .expect("same neighbours")
        })
        .collect();
    let inversions: usize = (0..p.len())
        .map(|i| p[i + 1..].iter().filter(|&&later| p[i] > later).count())
        .sum();
    inversions % 2 == 1
}

/// SMILES from `i`. A marked atom's symbol follows from the order its neighbours are written in:
/// the preceding atom, then the implicit hydrogen, then the branches and the main chain.
fn spell(g: &Graph, i: usize, parent: Option<usize>, reverse: bool, out: &mut String) {
    let mut children: Vec<usize> = g.adj[i]
        .iter()
        .copied()
        .filter(|&j| Some(j) != parent)
        .collect();
    if reverse {
        children.reverse();
    }
    match g.mark[i] {
        None => out.push_str(g.label[i]),
        Some(bit) => {
            let h = g.hydrogens(i) == 1;
            let mut reference: Vec<Option<usize>> = if h { vec![None] } else { vec![] };
            reference.extend(g.adj[i].iter().map(|&j| Some(j)));
            let mut written: Vec<Option<usize>> = parent.map(Some).into_iter().collect();
            if h {
                written.push(None);
            }
            written.extend(children.iter().map(|&j| Some(j)));
            let symbol = if bit != odd(&reference, &written) {
                "@"
            } else {
                "@@"
            };
            out.push_str(&format!("[C{symbol}{}]", if h { "H" } else { "" }));
        }
    }
    let last = children.len().saturating_sub(1);
    for (k, &j) in children.iter().enumerate() {
        if k < last {
            out.push('(');
        }
        spell(g, j, Some(i), reverse, out);
        if k < last {
            out.push(')');
        }
    }
}

/// Spellings from up to four roots (the first and last atoms, the substituent, a marked carbon) in
/// both branch orders. Tiny molecules also get an explicit hydrogen and an explicit zero charge on a
/// carbon leaf.
fn spellings(g: &Graph) -> BTreeSet<String> {
    let n = g.label.len();
    let mut roots = vec![0, n - 1];
    roots.extend(g.label.iter().position(|l| *l != "C"));
    roots.extend(g.mark.iter().position(Option::is_some));
    let mut texts = BTreeSet::new();
    for reverse in [false, true] {
        for &root in &roots {
            let mut s = String::new();
            spell(g, root, None, reverse, &mut s);
            texts.insert(s);
        }
    }
    if texts.len() < 3 {
        let leaf = (0..n)
            .find(|&i| g.label[i] == "C" && g.adj[i].len() <= 1)
            .expect("a carbon leaf");
        let mut s = String::new();
        spell(g, leaf, None, false, &mut s);
        let h = g.hydrogens(leaf);
        texts.insert(format!("[CH{h}]{}", &s[1..]));
        texts.insert(format!("[CH{h}+0]{}", &s[1..]));
    }
    texts
}

fn labelled_shape(label: &[&str], adj: &Tree) -> String {
    fn visit(label: &[&str], adj: &Tree, i: usize, parent: Option<usize>) -> String {
        let mut children: Vec<String> = adj[i]
            .iter()
            .filter(|&&j| Some(j) != parent)
            .map(|&j| visit(label, adj, j, Some(i)))
            .collect();
        children.sort();
        format!("{}({})", label[i], children.concat())
    }
    (0..adj.len())
        .map(|i| visit(label, adj, i, None))
        .min()
        .expect("a tree has a vertex")
}

/// Reads one spelling: its formula, single bonds, per-atom hydrogens and constitution must match the
/// graph. Returns the identity and canonical spelling, or the refusal.
fn read(text: &str, g: &Graph, hill: &str) -> Result<([u8; 32], String), String> {
    let molecule = read_smiles(text).map_err(|e| e.code.as_str().to_owned())?;
    let expected = Formula::parse(hill).expect("Hill formula").canonical();
    let formula = molecule.formula().map_err(|e| format!("{e:?}"))?;
    assert_eq!(formula.canonical(), expected, "{text}");
    let graph = molecule.graph();
    let n = g.label.len();
    assert_eq!(graph.vertex_count(), n, "{text}");
    assert_eq!(graph.bonds().len(), n - 1, "{text}");
    let mut observed: Tree = vec![Vec::new(); n];
    for bond in graph.bonds() {
        assert_eq!(bond.order, BondOrder::Single, "{text}");
        observed[bond.a].push(bond.b);
        observed[bond.b].push(bond.a);
    }
    let mut labels = Vec::with_capacity(n);
    for (i, vertex) in graph.vertices().iter().enumerate() {
        let atom = vertex
            .atom()
            .unwrap_or_else(|| panic!("{text}: vertex {i}"));
        assert_eq!(atom.charge, 0, "{text}");
        let (label, valence) = match atom.atomic_number() {
            6 => ("C", 4),
            8 => ("O", 2),
            17 => ("Cl", 1),
            z => panic!("{text}: element {z}"),
        };
        assert_eq!(
            usize::from(atom.hydrogens),
            valence - observed[i].len(),
            "{text}"
        );
        labels.push(label);
    }
    assert_eq!(
        labelled_shape(&labels, &observed),
        labelled_shape(&g.label, &g.adj),
        "{text}"
    );
    let id = molecule.id().map_err(|e| e.code.as_str().to_owned())?;
    let canonical = write_canonical_smiles(&molecule, AromaticForm::Perceived)
        .map_err(|e| format!("{e:?}"))?
        .text;
    Ok((*id.as_bytes(), canonical))
}

#[derive(Default)]
struct Tally {
    items: usize,
    spellings: usize,
    distinct: usize,
    refused: BTreeMap<String, usize>,
    split: Vec<String>,
    round_trip: Vec<String>,
}

impl Tally {
    fn json(&self, class: &str, n: usize, expected: usize, ms: u128) -> String {
        let refused: Vec<String> = self
            .refused
            .iter()
            .map(|(code, k)| format!(r#""{code}":{k}"#))
            .collect();
        format!(
            r#"{{"class":"{class}","n":{n},"items":{},"spellings":{},"distinct_ids":{},"expected":{expected},"refused":{{{}}},"invariance_failures":{},"round_trip_failures":{},"elapsed_ms":{ms}}}"#,
            self.items,
            self.spellings,
            self.distinct,
            refused.join(","),
            self.split.len(),
            self.round_trip.len()
        )
    }
}

/// Reads every spelling of every item. Spellings of one item must share one identity; the canonical
/// spelling of each item must read back to it. `identify` stands in for the reader in planted runs.
fn census(
    items: &[Graph],
    mut identify: impl FnMut(&str, &Graph) -> Result<([u8; 32], String), String>,
) -> Tally {
    let mut tally = Tally::default();
    let mut ids = BTreeSet::new();
    for g in items {
        tally.items += 1;
        let texts = spellings(g);
        assert!(texts.len() >= 3, "{texts:?}");
        tally.spellings += texts.len();
        let mut seen = BTreeMap::new();
        for text in &texts {
            match identify(text, g) {
                Ok((id, canonical)) => {
                    seen.entry(id).or_insert((text.clone(), canonical));
                }
                Err(code) => *tally.refused.entry(code).or_default() += 1,
            }
        }
        if seen.len() > 1 {
            tally.split.push(format!("{texts:?}"));
        }
        if let Some((id, (text, canonical))) = seen.iter().next() {
            match identify(canonical, g) {
                Ok((again, _)) if again == *id => {}
                other => tally
                    .round_trip
                    .push(format!("{text} -> {canonical} -> {other:?}")),
            }
        }
        ids.extend(seen.into_keys());
    }
    tally.distinct = ids.len();
    tally
}

fn alkyl_items(trees: &[Tree], x: &'static str) -> Vec<Graph> {
    let mut groups = BTreeMap::new();
    for tree in trees {
        for v in (0..tree.len()).filter(|&v| tree[v].len() <= 3) {
            groups
                .entry(rooted(tree, v, None))
                .or_insert((tree.clone(), v));
        }
    }
    groups
        .into_values()
        .map(|(tree, v)| {
            let mut g = Graph::plain(&tree);
            let x_index = tree.len();
            g.adj[v].push(x_index);
            g.adj.push(vec![v]);
            g.label.push(x);
            g.mark.push(None);
            g
        })
        .collect()
}

fn stereo_items(trees: &[Tree]) -> Vec<Graph> {
    let mut items = Vec::new();
    for tree in trees {
        let centres: Vec<usize> = (0..tree.len()).filter(|&v| tree[v].len() >= 3).collect();
        for mask in 0..1_u32 << centres.len() {
            let mut g = Graph::plain(tree);
            for (k, &v) in centres.iter().enumerate() {
                g.mark[v] = Some((mask >> k) & 1 == 1);
            }
            items.push(g);
        }
    }
    items
}

fn hill(n: usize, x: Option<&str>) -> String {
    let c = if n == 1 { String::new() } else { n.to_string() };
    match x {
        None => format!("C{c}H{}", 2 * n + 2),
        Some("O") => format!("C{c}H{}O", 2 * n + 2),
        Some(_) => format!("C{c}H{}Cl", 2 * n + 1),
    }
}

/// Runs one class for n = 1..=n_max, prints one JSON line per n, and returns the failures.
fn run_class(
    class: &str,
    n_max: usize,
    expected: &[usize],
    items_for: impl Fn(&[Tree]) -> Vec<Graph>,
    x: Option<&str>,
) -> Vec<String> {
    let all = skeletons(n_max);
    let mut failures = Vec::new();
    for n in 1..=n_max {
        let start = Instant::now();
        let items = items_for(&all[n - 1]);
        let formula = hill(n, x);
        let tally = census(&items, |text, g| read(text, g, &formula));
        eprintln!(
            "{}",
            tally.json(class, n, expected[n - 1], start.elapsed().as_millis())
        );
        if tally.distinct != expected[n - 1]
            || !tally.refused.is_empty()
            || !tally.split.is_empty()
            || !tally.round_trip.is_empty()
        {
            failures.push(format!(
                "{class} C{n}: {} ids, expected {}; refused {:?}; split {:?}; round trip {:?}",
                tally.distinct,
                expected[n - 1],
                tally.refused,
                tally.split.iter().take(3).collect::<Vec<_>>(),
                tally.round_trip.iter().take(3).collect::<Vec<_>>()
            ));
        }
    }
    failures
}

#[test]
fn polya_counts_reproduce_the_three_oeis_sequences() {
    let (alkyl, alkanes) = polya(false);
    let (_, steric) = polya(true);
    for n in 1..=12 {
        assert_eq!(alkyl[n], A000598[n - 1] as i128, "A000598 n={n}");
        assert_eq!(alkanes[n], A000602[n - 1] as i128, "A000602 n={n}");
        assert_eq!(steric[n], A000628[n - 1] as i128, "A000628 n={n}");
    }
}

#[test]
fn every_alkyl_group_gives_one_alcohol_and_one_chloride_per_a000598() {
    let mut failures = Vec::new();
    for (class, n_max, x) in [("alcohol", N_ALCOHOL, "O"), ("chloride", N_CHLORIDE, "Cl")] {
        let all = skeletons(n_max);
        for n in 1..=n_max {
            assert_eq!(
                alkyl_items(&all[n - 1], x).len(),
                A000598[n - 1],
                "{class} C{n} groups"
            );
        }
        failures.extend(run_class(
            class,
            n_max,
            &A000598,
            |trees| alkyl_items(trees, x),
            Some(x),
        ));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn every_alkane_stereoisomer_through_c12_is_one_identity_per_a000628() {
    let failures = run_class("stereo", N_STEREO, &A000628, stereo_items, None);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn censuses_reject_dropped_stereo_marks_and_dropped_substituents() {
    let all = skeletons(7);
    // Dropping every tetrahedral mark collapses C7's 11 stereoisomers onto its 9 skeletons.
    let formula = hill(7, None);
    let unmarked = census(&stereo_items(&all[6]), |text, g| {
        read(&text.replace('@', ""), g, &formula)
    });
    assert!(unmarked.refused.is_empty() && unmarked.split.is_empty());
    assert_eq!(unmarked.distinct, A000602[6]);
    assert_ne!(unmarked.distinct, A000628[6]);
    // An identity that ignores the substituent collapses four butanols onto two skeletons.
    let skeleton = |_: &str, g: &Graph| -> Result<([u8; 32], String), String> {
        let n = g.label.len() - 1;
        let tree: Tree = g.adj[..n]
            .iter()
            .map(|a| a.iter().copied().filter(|&j| j < n).collect())
            .collect();
        let mut text = String::new();
        spell(&Graph::plain(&tree), 0, None, false, &mut text);
        let id = read_smiles(&text)
            .and_then(|m| m.id())
            .map_err(|e| e.code.as_str().to_owned())?;
        Ok((*id.as_bytes(), text))
    };
    let dropped = census(&alkyl_items(&all[3], "O"), skeleton);
    assert_eq!(dropped.distinct, A000602[3]);
    assert_ne!(dropped.distinct, A000598[3]);
}
