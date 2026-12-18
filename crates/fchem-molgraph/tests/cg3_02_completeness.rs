//! BD-036.12, G-VV-CG3-02: `MoleculeId` equality coincides with isomorphism, against an
//! independent exhaustive oracle (n ≤ 9), on regular, strongly regular, cage, symmetric
//! repeat-unit and stereo-pair fixtures and their permuted copies; PD-27 fails.
//!
//! Green proves the equivalence on these fixtures with full 256-bit ids. Green does NOT
//! prove completeness beyond nine vertices (the oracle refuses larger graphs) or for
//! stereo specifications that change nothing (fixtures carry meaningful ones only).

mod support;

use fchem_molgraph::{
    AtomSpec, BondOrder, GraphBuilder, MolGraph, Molecule, MoleculeId, read_smiles,
};
use std::time::Instant;
use support::oracle::{ORACLE_MAX_VERTICES, OracleError, isomorphic};
use support::planted::pd27_identity;
use support::{Log, Rng, describe};

/// A carbon skeleton with hydrogens filling each carbon to valence 4.
fn skeleton(n: usize, edges: &[(usize, usize)]) -> MolGraph {
    let mut degree = vec![0u8; n];
    for &(a, b) in edges {
        degree[a] += 1;
        degree[b] += 1;
    }
    let mut b = GraphBuilder::new();
    for d in &degree {
        b.add_atom(AtomSpec::element("C").unwrap().with_hydrogens(4 - d));
    }
    for &(x, y) in edges {
        b.add_bond(x, y, BondOrder::Single).unwrap();
    }
    b.finish().unwrap()
}

fn cycle(offset: usize, n: usize) -> Vec<(usize, usize)> {
    (0..n).map(|i| (offset + i, offset + (i + 1) % n)).collect()
}

fn circulant(n: usize, jumps: &[usize]) -> Vec<(usize, usize)> {
    let mut edges = Vec::new();
    for i in 0..n {
        for &j in jumps {
            let k = (i + j) % n;
            edges.push((i.min(k), i.max(k)));
        }
    }
    edges.sort_unstable();
    edges.dedup();
    edges
}

fn fixtures() -> Vec<(String, MolGraph)> {
    let mut out: Vec<(String, MolGraph)> = Vec::new();
    let k4 = vec![(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    let k33: Vec<(usize, usize)> = (0..3).flat_map(|a| (3..6).map(move |b| (a, b))).collect();
    let prism = vec![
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
    let cube = vec![
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    let mut wagner = cycle(0, 8);
    wagner.extend((0..4).map(|i| (i, i + 4)));
    // Paley(9) = the 3x3 rook's graph: (r, c) adjacent when sharing a row or a column.
    let mut paley = Vec::new();
    for u in 0..9 {
        for v in u + 1..9 {
            if u / 3 == v / 3 || u % 3 == v % 3 {
                paley.push((u, v));
            }
        }
    }
    let mut c3c6 = cycle(0, 3);
    c3c6.extend(cycle(3, 6));
    let mut c4c5 = cycle(0, 4);
    c4c5.extend(cycle(4, 5));
    for (name, n, edges) in [
        ("K4", 4, k4),
        ("K3,3", 6, k33),
        ("prism", 6, prism),
        ("Q3-cube", 8, cube),
        ("Wagner", 8, wagner),
        ("Paley9", 9, paley),
        ("C9(1,2)", 9, circulant(9, &[1, 2])),
        ("C9(1,3)", 9, circulant(9, &[1, 3])),
        ("C3+C6", 9, c3c6),
        ("C4+C5", 9, c4c5),
        ("C9", 9, cycle(0, 9)),
    ] {
        out.push((name.to_string(), skeleton(n, &edges)));
    }
    for smiles in [
        "*CC*",
        "*C(*)C",
        "*OCCO*",
        "*CCO*",
        "F/C=C/F",
        "F/C=C\\F",
        "FC=CF",
        "F[C@H](Cl)Br",
        "F[C@@H](Cl)Br",
        "FC(Cl)Br",
        "C[C@H]1CC[C@@H]1C",
        "C[C@H]1CC[C@H]1C",
    ] {
        out.push((
            smiles.to_string(),
            read_smiles(smiles).unwrap().into_graph(),
        ));
    }
    out
}

/// Every fixture (perceived) and three permuted copies of each.
fn corpus(seed: u64) -> Vec<(String, Molecule)> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    for (name, graph) in fixtures() {
        let molecule = Molecule::perceive(graph).unwrap();
        for copy in 0..3 {
            let perm = rng.permutation(molecule.graph().vertex_count());
            let permuted = Molecule::perceive(molecule.graph().relabeled(&perm).unwrap()).unwrap();
            out.push((format!("{name}#perm{copy}"), permuted));
        }
        out.push((name, molecule));
    }
    out
}

#[test]
fn oracle_on_known_pairs() {
    let mut log = Log::new("cg3_02_oracle.jsonl", "BD-036.12");
    let started = Instant::now();
    let all = fixtures();
    let get = |name: &str| all.iter().find(|(n, _)| n == name).unwrap().1.clone();
    let mut rng = Rng::new(7);
    let cube = get("Q3-cube");
    let relabeled = cube
        .relabeled(&rng.permutation(cube.vertex_count()))
        .unwrap();
    let path = skeleton(4, &[(0, 1), (1, 2), (2, 3)]);
    let star = skeleton(4, &[(0, 1), (0, 2), (0, 3)]);
    let big = skeleton(10, &cycle(0, 10));
    let ok = isomorphic(&cube, &relabeled) == Ok(true)
        && isomorphic(&path, &star) == Ok(false)
        && isomorphic(&cube, &get("Wagner")) == Ok(false)
        && isomorphic(&get("K3,3"), &get("prism")) == Ok(false)
        && isomorphic(&big, &big) == Err(OracleError::TooLarge { vertices: 10 })
        && ORACLE_MAX_VERTICES == 9;
    log.fixture(
        "cg3-02/oracle-known-pairs",
        "Q3; path/star; Q3/Wagner; K3,3/prism; C10",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok);
}

#[test]
fn cg3_02_honest_id_equality_matches_the_oracle() {
    let mut log = Log::new("cg3_02_honest.jsonl", "BD-036.12");
    let seed = support::master_seed(0xC6_3021);
    let started = Instant::now();
    let corpus = corpus(seed);
    let ids: Vec<MoleculeId> = corpus.iter().map(|(_, m)| m.id().unwrap()).collect();
    let mut pairs = 0;
    for i in 0..corpus.len() {
        for j in i..corpus.len() {
            let oracle = isomorphic(corpus[i].1.graph(), corpus[j].1.graph()).unwrap();
            let equal = ids[i] == ids[j];
            assert_eq!(
                equal,
                oracle,
                "seed {seed}: {} vs {}: ids equal {equal}, oracle {oracle}\n{}\n{}",
                corpus[i].0,
                corpus[j].0,
                describe(corpus[i].1.graph()),
                describe(corpus[j].1.graph())
            );
            pairs += 1;
        }
    }
    log.property("cg3-02/honest", seed, pairs, true, started);
    log.emit();
}

#[test]
fn cg3_02_planted_pd27_breaks_the_equivalence() {
    let mut log = Log::new("cg3_02_planted_pd27.jsonl", "BD-036.12");
    let seed = support::master_seed(0xC6_3022);
    let started = Instant::now();
    let corpus = corpus(seed);
    let planted: Vec<[u8; 32]> = corpus.iter().map(|(_, m)| pd27_identity(m)).collect();
    let mut violations = Vec::new();
    for i in 0..corpus.len() {
        for j in i + 1..corpus.len() {
            let oracle = isomorphic(corpus[i].1.graph(), corpus[j].1.graph()).unwrap();
            if (planted[i] == planted[j]) != oracle {
                violations.push(format!("{} vs {}", corpus[i].0, corpus[j].0));
            }
        }
    }
    let gate_fails = !violations.is_empty();
    log.property(
        "cg3-02/planted-pd27",
        seed,
        corpus.len(),
        gate_fails,
        started,
    );
    log.emit();
    assert!(
        gate_fails,
        "seed {seed}: PD-27 matched the oracle on every pair; the arm cannot detect it"
    );
    println!(
        "PD-27 violations (first 5): {:?}",
        &violations[..violations.len().min(5)]
    );
}

/// FW-60.02c: G-VV-CG3-02's null run on its hardest graphs: the regular, strongly regular, cage, repeat-unit and
/// stereo fixtures. Each fixture gets 64 seeded relabelings, each perceived again. Every relabeling is isomorphic to
/// the fixture, so its `MoleculeId` must equal the fixture's. A false alarm is a different id. The planted PD-27
/// identity, with its input-order tie-break, must raise alarms on the same relabelings.
#[test]
fn fw60_02c_cg3_02_null_variants_over_relabelled_fixtures() {
    const RELABELLINGS: usize = 64;
    let seed = support::master_seed(600_222);
    let mut rng = Rng::new(seed);
    let (mut variants, mut false_alarms, mut planted, mut first) =
        (0usize, 0usize, 0usize, Vec::new());
    let fixtures = fixtures();
    for (name, graph) in &fixtures {
        let molecule = Molecule::perceive(graph.clone()).unwrap();
        let (id, pd27): (MoleculeId, [u8; 32]) = (molecule.id().unwrap(), pd27_identity(&molecule));
        for copy in 0..RELABELLINGS {
            let perm = rng.permutation(molecule.graph().vertex_count());
            let permuted = Molecule::perceive(molecule.graph().relabeled(&perm).unwrap()).unwrap();
            variants += 1;
            if permuted.id().unwrap() != id {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!("{name} relabelling {copy}: {perm:?}"));
                }
            }
            planted += usize::from(pd27_identity(&permuted) != pd27);
        }
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CG3-02\"],\"fixtures\":{},\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_pd27_alarms\":{planted}}}",
        fixtures.len()
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(planted > 0, "PD-27 agreed on every relabelling");
}
