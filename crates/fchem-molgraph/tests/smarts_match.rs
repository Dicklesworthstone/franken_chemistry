//! BD-182.02: Substructure matching under `AROMATICITY_MODEL` and `H_CONVENTION`,
//! unit tests per primitive (matching and non-matching fixtures), INV-RUNG-08 unspecified
//! stereo non-match, and 1,000-case seeded pattern self-match property.

mod support;

use fchem_molgraph::{
    AROMATICITY_MODEL, BondOrder, H_CONVENTION, Molecule, Vertex, match_smarts, parse_smarts,
    read_smiles,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::generator::{GenConfig, SizeMode, case_seed, generate};
use support::{Input, Log, Rng, input_digest, json_str, master_seed};

fn run_match(smiles: &str, smarts: &str) -> (usize, usize) {
    let mol = read_smiles(smiles).unwrap_or_else(|e| panic!("bad SMILES {smiles:?}: {e}"));
    let pat = parse_smarts(smarts).unwrap_or_else(|e| panic!("bad SMARTS {smarts:?}: {e}"));
    let res = match_smarts(&mol, &pat).unwrap();
    assert_eq!(res.aromaticity_model(), AROMATICITY_MODEL);
    assert_eq!(res.h_convention(), H_CONVENTION);
    (res.embedding_count(), res.unique_match_count())
}

#[test]
fn stereo_cap_is_neither_a_negative_match_nor_a_positive_under_negation() {
    use fchem_molgraph::{IoCode, SIZE_CAP_HEAVY_ATOMS, canonicalization_entries};

    let chain = "C".repeat(SIZE_CAP_HEAVY_ATOMS);
    let at_cap = read_smiles(&chain).unwrap();
    let above = read_smiles(&format!("{chain}C")).unwrap();
    let stereo = parse_smarts("F[C@H](Cl)Br").unwrap();
    assert!(stereo.matches(&at_cap).unwrap().is_empty());
    let before = canonicalization_entries();
    for query in [
        stereo,
        parse_smarts("[!@]").unwrap(),
        parse_smarts("[!$(F[C@H](Cl)Br)]").unwrap(),
    ] {
        let refusal = match_smarts(&above, &query).unwrap_err();
        assert_eq!(refusal.code, IoCode::GraphSizeCap);
    }
    assert_eq!(canonicalization_entries(), before);
    assert_eq!(
        parse_smarts("C")
            .unwrap()
            .matches(&above)
            .unwrap()
            .embedding_count(),
        SIZE_CAP_HEAVY_ATOMS + 1
    );
}

#[test]
fn tetrahedral_chirality_handles_explicit_isotope_h_and_four_neighbor_h1_queries() {
    let cases: &[(&str, &str, &str, usize, usize)] = &[
        // 4 explicit neighbors with H1 in the bracket must not push a phantom 5th H slot.
        (
            "4nbr-h1-explicit-deuterium-same",
            "F[C@]([2H])(Cl)Br",
            "F[C@H1]([2#1])(Cl)Br",
            1,
            1,
        ),
        (
            "4nbr-h1-explicit-deuterium-opposite",
            "F[C@@]([2H])(Cl)Br",
            "F[C@H1]([2#1])(Cl)Br",
            0,
            0,
        ),
        (
            "4nbr-h1-explicit-deuterium-reordered-opposite",
            "[2H][C@](F)(Cl)Br",
            "F[C@H1]([2#1])(Cl)Br",
            0,
            0,
        ),
        (
            "4nbr-h1-explicit-deuterium-unspecified-nomatch",
            "FC([2H])(Cl)Br",
            "F[C@H1]([2#1])(Cl)Br",
            0,
            0,
        ),
        // Negated !@ must NOT invert into a false positive on the matching enantiomer.
        (
            "4nbr-negated-h1-explicit-deuterium-same-nomatch",
            "F[C@]([2H])(Cl)Br",
            "F[C;!@;H1]([2#1])(Cl)Br",
            0,
            0,
        ),
        (
            "4nbr-negated-h1-explicit-deuterium-opposite-match",
            "F[C@@]([2H])(Cl)Br",
            "F[C;!@;H1]([2#1])(Cl)Br",
            1,
            1,
        ),
        // 4 explicit heavy neighbors with H1 in an OR branch (H1,H0) must still check 4 slots.
        (
            "4nbr-or-h1-h0-quaternary-same",
            "F[C@](Cl)(Br)I",
            "F[C@;H1,H0](Cl)(Br)I",
            1,
            1,
        ),
        (
            "4nbr-or-h1-h0-quaternary-opposite",
            "F[C@@](Cl)(Br)I",
            "F[C@;H1,H0](Cl)(Br)I",
            0,
            0,
        ),
        (
            "4nbr-negated-or-h1-h0-quaternary-same-nomatch",
            "F[C@](Cl)(Br)I",
            "F[C;!@;H1,H0](Cl)(Br)I",
            0,
            0,
        ),
        (
            "4nbr-negated-or-h1-h0-quaternary-opposite-match",
            "F[C@@](Cl)(Br)I",
            "F[C;!@;H1,H0](Cl)(Br)I",
            1,
            1,
        ),
        // 3 explicit query neighbors + H must resolve an explicit isotope H ligand under H_CONVENTION.
        (
            "3nbr-h-matches-explicit-deuterium-same",
            "F[C@]([2H])(Cl)Br",
            "F[C@H](Cl)Br",
            1,
            1,
        ),
        (
            "3nbr-h-rejects-explicit-deuterium-opposite",
            "F[C@@]([2H])(Cl)Br",
            "F[C@H](Cl)Br",
            0,
            0,
        ),
        (
            "3nbr-h-reordered-explicit-deuterium-opposite",
            "[2H][C@](F)(Cl)Br",
            "F[C@H](Cl)Br",
            0,
            0,
        ),
        (
            "3nbr-h-reordered-explicit-deuterium-same",
            "[2H][C@](F)(Cl)Br",
            "F[C@@H](Cl)Br",
            1,
            1,
        ),
        (
            "3nbr-root-chiral-h-matches-explicit-deuterium-same",
            "[2H][C@](F)(Cl)Br",
            "[C@H](F)(Cl)Br",
            1,
            1,
        ),
        (
            "3nbr-root-chiral-h-rejects-explicit-deuterium-opposite",
            "F[C@]([2H])(Cl)Br",
            "[C@H](F)(Cl)Br",
            0,
            0,
        ),
        (
            "3nbr-negated-h-explicit-deuterium-same-nomatch",
            "F[C@]([2H])(Cl)Br",
            "F[C;!@;H1](Cl)Br",
            0,
            0,
        ),
        (
            "3nbr-negated-h-explicit-deuterium-opposite-match",
            "F[C@@]([2H])(Cl)Br",
            "F[C;!@;H1](Cl)Br",
            1,
            1,
        ),
        (
            "3nbr-h-explicit-deuterium-unspecified-nomatch",
            "FC([2H])(Cl)Br",
            "F[C@H](Cl)Br",
            0,
            0,
        ),
        // Mixed implicit 1H + explicit 2H chiral center (`F[C@H]([2H])Cl`).
        (
            "3nbr-h2-with-explicit-deuterium-same",
            "F[C@H]([2H])Cl",
            "F[C@H2]([2#1])Cl",
            1,
            1,
        ),
        (
            "3nbr-h2-with-explicit-deuterium-opposite",
            "F[C@@H]([2H])Cl",
            "F[C@H2]([2#1])Cl",
            0,
            0,
        ),
        // Negative control: unmapped heavy ligand (I) must NOT stand in for a bracket H slot.
        (
            "3nbr-unmapped-heavy-ligand-not-hydrogen",
            "F[C@](I)(Cl)Br",
            "F[C@](Cl)Br",
            0,
            0,
        ),
    ];

    for &(label, smiles, smarts, exp_emb, exp_uniq) in cases {
        let got = run_match(smiles, smarts);
        assert_eq!(
            got,
            (exp_emb, exp_uniq),
            "case {label}: SMARTS {smarts:?} on {smiles:?}: expected ({exp_emb}, {exp_uniq}), got {got:?}"
        );
    }
}

#[test]
fn unit_tests_every_primitive_matching_and_non_matching() {
    let mut log = Log::new("smarts_match_primitives.jsonl", "BD-182.02");
    // (label, smiles, smarts, expected_embeddings, expected_unique_sets)
    let cases: &[(&str, &str, &str, usize, usize)] = &[
        // Element / atomic number
        ("atomic-num-match", "CCO", "[#6]", 2, 2),
        ("atomic-num-nomatch", "O", "[#6]", 0, 0),
        // Connectivity + H count (plan BD-182.02 explicit fixture)
        ("hydroxyl-match", "CCO", "[OX2H]", 1, 1),
        ("hydroxyl-nomatch-ether", "COC", "[OX2H]", 0, 0),
        // Aromaticity under AROMATICITY_MODEL (fchem.aromaticity.kekule-resonance v1)
        ("aromatic-c-match-benzene", "c1ccccc1", "c", 6, 6),
        ("aromatic-c-nomatch-cyclohexane", "C1CCCCC1", "c", 0, 0),
        ("aliphatic-C-match-cyclohexane", "C1CCCCC1", "C", 6, 6),
        ("aliphatic-C-nomatch-benzene", "c1ccccc1", "C", 0, 0),
        ("any-aromatic-match", "c1ccncc1", "a", 6, 6),
        ("any-aromatic-nomatch-pyrrole-kekule", "c1cc[nH]c1", "a", 0, 0),
        ("any-aliphatic-match", "CCO", "A", 3, 3),
        ("any-aliphatic-nomatch-benzene", "c1ccccc1", "A", 0, 0),
        // Wildcard & attachment site
        ("attachment-site-match", "*CC(*)", "[#0]", 2, 2),
        ("attachment-site-nomatch", "CCC", "[#0]", 0, 0),
        ("wildcard-atoms-only", "*CC(*)", "*", 2, 2),
        // Formal charge
        ("charge-pos-match", "[NH4+].[Cl-]", "[+1]", 1, 1),
        ("charge-pos-nomatch", "N", "[+1]", 0, 0),
        ("charge-neg-match", "[NH4+].[Cl-]", "[-1]", 1, 1),
        ("charge-neg-nomatch", "ClC", "[-1]", 0, 0),
        // Hydrogens H / h
        ("total-H3-match", "CCO", "[CH3]", 1, 1),
        ("total-H3-nomatch", "C=C", "[CH3]", 0, 0),
        ("implicit-h-match", "CCO", "[Ch]", 2, 2),
        ("implicit-h-nomatch", "CC(=O)C", "[C;h0]", 1, 1),
        // Degree D & Valence v
        ("degree-D3-match", "CC(=O)C", "[CD3]", 1, 1),
        ("degree-D3-nomatch", "CCC", "[CD3]", 0, 0),
        ("valence-v4-aromatic-match", "c1ccccc1", "[#6v4]", 6, 6),
        ("valence-v3-match-amine", "CN", "[#7v3]", 1, 1),
        ("valence-v3-nomatch-ethane", "CC", "[v3]", 0, 0),
        // Isotope
        ("isotope-13C-match", "[13CH3]O", "[13C]", 1, 1),
        ("isotope-13C-nomatch", "CO", "[13C]", 0, 0),
        // Boolean operators
        ("bool-not-match", "CCO", "[!#6;!#1]", 1, 1),
        ("bool-not-nomatch", "CCC", "[!#6;!#1]", 0, 0),
        ("bool-or-andlow-match", "NCCO", "[O,N;H1,H2]", 2, 2),
        // Bonds: single, double, triple, aromatic, any, ring, non-ring
        ("bond-double-match", "CC(=O)O", "C=O", 1, 1),
        ("bond-double-nomatch", "CCO", "C=O", 0, 0),
        ("bond-triple-match", "C=CC#N", "C#N", 1, 1),
        ("bond-triple-nomatch", "CCN", "C#N", 0, 0),
        ("bond-single-symmetry-counts", "CC", "C-C", 2, 1),
        ("bond-aromatic-match", "c1ccccc1", "c:c", 12, 6),
        ("bond-aromatic-nomatch", "C1CCCCC1", "c:c", 0, 0),
        ("bond-any-match", "C=O", "C~O", 1, 1),
        ("bond-any-nomatch", "CC", "C~O", 0, 0),
        // Ring membership R, R0, R2, r5, r6, x2, x3, ring-bond @ on naphthalene fusion
        ("ring-R-match-cyclohexane", "C1CCCCC1", "[R]", 6, 6),
        ("ring-R-nomatch-hexane", "CCCCCC", "[R]", 0, 0),
        ("ring-R0-match-hexane", "CCCCCC", "[R0]", 6, 6),
        ("ring-R0-nomatch-cyclohexane", "C1CCCCC1", "[R0]", 0, 0),
        ("ring-fusion-naphthalene", "c1ccc2ccccc2c1", "[c;R2]@[c;R2]", 2, 1),
        ("ring-fusion-nomatch-biphenyl", "c1ccccc1-c2ccccc2", "[c;R2]@[c;R2]", 0, 0),
        ("exocyclic-bond-biphenyl", "c1ccccc1-c2ccccc2", "c!@c", 2, 1),
        ("smallest-ring-r5-match", "C1CCCC1", "[r5]", 5, 5),
        ("smallest-ring-r5-nomatch", "C1CCCCC1", "[r5]", 0, 0),
        ("smallest-ring-r6-match", "C1CCCCC1", "[r6]", 6, 6),
        ("ring-bond-count-x3-naphthalene", "c1ccc2ccccc2c1", "[x3]", 2, 2),
        ("cubane-canonical-R3", "C12C3C4C1C5C2C3C45", "[R3;r4]", 8, 8),
        // Vismara (1997) cages with tied higher-length relevant cycles (pentaprismane, hexaprismane, aza-pentaprismane)
        ("pentaprismane-all-R3", "C12C3C4C5C1C6C5C4C3C26", "[R3;r4]", 10, 10),
        ("pentaprismane-no-R2", "C12C3C4C5C1C6C5C4C3C26", "[R2]", 0, 0),
        ("hexaprismane-all-R3", "C12C3C4C5C6C1C7C6C5C4C3C27", "[R3;r4]", 12, 12),
        ("hexaprismane-no-R2", "C12C3C4C5C6C1C7C6C5C4C3C27", "[R2]", 0, 0),
        ("aza-pentaprismane-N-top-R3", "N12C3C4C5C1C6C5C4C3C26", "[N;R3]", 1, 1),
        ("aza-pentaprismane-N-bot-R3", "C12C3C4C5C1C6C5C4C3N26", "[N;R3]", 1, 1),
        // 8 four-rings in a macrocycle (2^8 = 256 tied relevant macrocycles: exact DP without path-cap cutoff)
        (
            "macrocycle-8-squares-bridgeheads-R255",
            "C91CC(C1)C2CC(C2)C3CC(C3)C4CC(C4)C5CC(C5)C6CC(C6)C7CC(C7)C8CC9(C8)",
            "[R255]",
            16,
            16,
        ),
        (
            "macrocycle-8-squares-sides-R129",
            "C91CC(C1)C2CC(C2)C3CC(C3)C4CC(C4)C5CC(C5)C6CC(C6)C7CC(C7)C8CC9(C8)",
            "[R129]",
            16,
            16,
        ),
        // Recursive environments $(...) (plan BD-182.02 explicit fixture)
        ("recursive-carbonyl-c-match", "CC(=O)C", "[C;$(C=O)]", 1, 1),
        ("recursive-carbonyl-c-nomatch", "CCC", "[C;$(C=O)]", 0, 0),
        ("recursive-negated-methyls", "CC(=O)C", "[C;!$(C=O)]", 2, 2),
        ("recursive-nested-hydroxyl-o", "CC(=O)O", "[O;$(O[C;$(C=O)])]", 1, 1),
        // Stereochemistry (INV-RUNG-08: unspecified stereo NEVER matches @ or @@)
        ("stereo-specified-same-match", "F[C@H](Cl)Br", "F[C@H](Cl)Br", 1, 1),
        ("stereo-specified-equivalent-order", "F[C@H](Cl)Br", "Br[C@@H](Cl)F", 1, 1),
        ("stereo-specified-opposite-nomatch", "F[C@@H](Cl)Br", "F[C@H](Cl)Br", 0, 0),
        ("stereo-unspecified-nomatch-at", "FC(Cl)Br", "F[C@H](Cl)Br", 0, 0),
        ("stereo-unspecified-nomatch-atat", "FC(Cl)Br", "F[C@@H](Cl)Br", 0, 0),
        ("stereo-not-stereogenic-nomatch", "FC(F)(Cl)Br", "F[C@](F)(Cl)Br", 0, 0),
    ];

    for &(label, smiles, smarts, exp_emb, exp_uniq) in cases {
        let started = Instant::now();
        let (emb, uniq) = run_match(smiles, smarts);
        assert_eq!(
            (emb, uniq),
            (exp_emb, exp_uniq),
            "case {label}: SMARTS {smarts:?} on {smiles:?} under {} / {}: expected ({exp_emb}, {exp_uniq}), got ({emb}, {uniq})",
            AROMATICITY_MODEL,
            H_CONVENTION
        );
        log.record(
            "smarts-match",
            vec![
                ("smiles".to_owned(), input_digest(smiles)),
                ("smarts".to_owned(), input_digest(smarts)),
            ],
            vec![
                ("case".to_owned(), json_str(label)),
                ("embeddings".to_owned(), emb.to_string()),
                ("unique_sets".to_owned(), uniq.to_string()),
            ],
            "PASS",
            None,
            started,
        );
    }
    log.emit();
}

/// Build a subset SMARTS pattern from a connected subgraph of `molecule` (up to `max_nodes`
/// vertices grown by BFS from `start`), using exact atomic numbers, aromatic/aliphatic
/// markers, attachment-site `#0`, and explicit bond orders.
fn subgraph_to_smarts(molecule: &Molecule, start: usize, max_nodes: usize) -> String {
    let g = molecule.graph();
    let n = g.vertex_count();
    let mut visited = vec![false; n];
    let mut sub_verts = Vec::new();
    let mut queue = std::collections::VecDeque::new();
    visited[start] = true;
    queue.push_back(start);
    while let Some(u) = queue.pop_front() {
        sub_verts.push(u);
        if sub_verts.len() >= max_nodes {
            break;
        }
        for &(w, _) in g.neighbors(u) {
            if !visited[w] && sub_verts.len() + queue.len() < max_nodes {
                visited[w] = true;
                queue.push_back(w);
            }
        }
    }
    let in_sub: BTreeMap<usize, usize> = sub_verts
        .iter()
        .enumerate()
        .map(|(i, &v)| (v, i))
        .collect();

    // Emit a spanning tree over `sub_verts` (ignoring ring closures inside the subgraph if any
    // exceed 9; every tree subgraph of a molecule is strictly a valid subgraph of it!).
    let mut tree_visited = vec![false; sub_verts.len()];
    let mut out = String::new();
    fn emit(
        idx: usize,
        sub_verts: &[usize],
        in_sub: &BTreeMap<usize, usize>,
        molecule: &Molecule,
        tree_visited: &mut [bool],
        out: &mut String,
    ) {
        tree_visited[idx] = true;
        let v = sub_verts[idx];
        let g = molecule.graph();
        match g.vertices()[v] {
            Vertex::AttachmentSite => out.push_str("[#0]"),
            Vertex::Atom(atom) => {
                let z = atom.atomic_number();
                let is_arom = g
                    .neighbors(v)
                    .iter()
                    .any(|&(_, b)| g.bonds()[b].order == BondOrder::Aromatic);
                let arom_flag = if is_arom { "a" } else { "A" };
                out.push_str(&format!("[#{z}&{arom_flag}]"));
            }
        }
        let mut children = Vec::new();
        for &(nbr, b_idx) in g.neighbors(v) {
            if let Some(&ni) = in_sub.get(&nbr)
                && !tree_visited[ni]
            {
                tree_visited[ni] = true;
                children.push((ni, g.bonds()[b_idx].order));
            }
        }
        for (k, (ni, order)) in children.iter().enumerate() {
            let is_last = k + 1 == children.len();
            if !is_last {
                out.push('(');
            }
            out.push(match order {
                BondOrder::Single => '-',
                BondOrder::Double => '=',
                BondOrder::Triple => '#',
                BondOrder::Quadruple => '$',
                BondOrder::Aromatic => ':',
            });
            emit(*ni, sub_verts, in_sub, molecule, tree_visited, out);
            if !is_last {
                out.push(')');
            }
        }
    }
    emit(0, &sub_verts, &in_sub, molecule, &mut tree_visited, &mut out);
    out
}

#[test]
fn property_1000_seeded_pattern_self_match() {
    const CASES: usize = 1_000;
    let seed = master_seed(0xBD18_2002);
    let mut rng = Rng::new(seed);
    let mut log = Log::new("smarts_match_self_property.jsonl", "BD-182.02");
    let started = Instant::now();

    for case in 0..CASES {
        let generated = generate(
            case_seed(seed, case),
            &GenConfig {
                size: SizeMode::AtMost(18),
                forced: None,
            },
        );
        let mol = Molecule::perceive(generated.graph).unwrap();
        let n = mol.graph().vertex_count();
        let start = rng.below(n);
        let sub_size = 1 + rng.below(n.min(6));
        let smarts = subgraph_to_smarts(&mol, start, sub_size);
        let pat = parse_smarts(&smarts).unwrap_or_else(|e| {
            panic!("seed={seed} case={case} failed to parse self-pattern {smarts:?}: {e}")
        });
        let res = match_smarts(&mol, &pat).unwrap();
        assert!(
            res.unique_match_count() >= 1 && res.embedding_count() >= 1,
            "seed={seed} case={case} self-pattern {smarts:?} failed to match source graph"
        );
    }

    log.record(
        "smarts-match/property-self-match",
        vec![
            ("seed".to_owned(), Input::Seed(seed)),
            (
                "sizing".to_owned(),
                input_digest(&format!("seed={seed};cases={CASES}")),
            ),
        ],
        vec![
            ("cases".to_owned(), CASES.to_string()),
            ("generator".to_owned(), json_str("seeded-molgraph-subgraph")),
        ],
        "PASS",
        None,
        started,
    );
    log.emit();
}
