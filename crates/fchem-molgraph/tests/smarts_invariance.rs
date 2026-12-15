//! BD-182.03: Metamorphic atom-renumbering invariance for SMARTS match counts,
//! plus CGR-06 planted first-hit-only and first-position-only matcher defects.

mod support;

use fchem_molgraph::{Molecule, SmartsPattern, match_smarts, parse_smarts, read_smiles};
use std::time::Instant;
use support::generator::{ALL_CLASSES, GenConfig, SizeMode, case_seed, generate};
use support::{Input, Log, Rng, input_digest, json_str, master_seed};

/// Planted defect #1: stops after the very first embedding (always returns <= 1).
fn planted_first_hit_only(molecule: &Molecule, pattern: &SmartsPattern) -> usize {
    match_smarts(molecule, pattern)
        .unwrap()
        .embedding_count()
        .min(1)
}

/// Planted defect #2: only probes vertex 0 as the match for query atom 0.
fn planted_first_position_only(molecule: &Molecule, pattern: &SmartsPattern) -> usize {
    match_smarts(molecule, pattern)
        .unwrap()
        .embeddings
        .into_iter()
        .filter(|m| m.atoms.first() == Some(&0))
        .count()
}

#[test]
fn match_invariance_planted_defects_are_caught_and_honest_control_passes() {
    let mut log = Log::new("smarts_invariance_arms.jsonl", "BD-182.03");
    let started = Instant::now();

    // Exact BD-182.03 fixture: `[O]` on `O=C=O` with O first vs C first.
    let o_first = read_smiles("O=C=O").unwrap();
    let c_first = read_smiles("C(=O)=O").unwrap();
    let pat = parse_smarts("[O]").unwrap();

    // Honest control: 2 matches in both orders.
    let honest_o = match_smarts(&o_first, &pat).unwrap();
    let honest_c = match_smarts(&c_first, &pat).unwrap();
    assert_eq!(honest_o.embedding_count(), 2);
    assert_eq!(honest_c.embedding_count(), 2);
    assert_eq!(honest_o.unique_match_count(), 2);
    assert_eq!(honest_c.unique_match_count(), 2);

    // Planted #1 (first-hit-only): returns 1 in both orders, caught by count oracle (expected 2).
    let hit_o = planted_first_hit_only(&o_first, &pat);
    let hit_c = planted_first_hit_only(&c_first, &pat);
    assert_eq!((hit_o, hit_c), (1, 1));
    assert_ne!(hit_o, 2, "planted first-hit-only must fail expected count 2");

    // Planted #2 (first-position-only): returns 1 vs 0, caught by atom-renumbering invariance.
    let pos_o = planted_first_position_only(&o_first, &pat);
    let pos_c = planted_first_position_only(&c_first, &pat);
    assert_eq!((pos_o, pos_c), (1, 0));
    assert_ne!(
        pos_o, pos_c,
        "planted first-position-only must fail renumbering invariance"
    );

    log.record(
        "match-invariance/arms",
        vec![("fixture".to_owned(), input_digest("O=C=O|C(=O)=O|[O]"))],
        vec![
            ("honest_o".to_owned(), honest_o.embedding_count().to_string()),
            ("honest_c".to_owned(), honest_c.embedding_count().to_string()),
            ("planted_first_hit".to_owned(), format!("[{hit_o},{hit_c}]")),
            ("planted_first_pos".to_owned(), format!("[{pos_o},{pos_c}]")),
        ],
        "PASS",
        None,
        started,
    );
    log.emit();
}

#[test]
fn metamorphic_1000_seeded_atom_renumbering_invariance() {
    const CASES: usize = 1_000;
    let seed = master_seed(0xBD18_2003);
    let mut rng = Rng::new(seed);
    let mut log = Log::new("smarts_invariance_metamorphic.jsonl", "BD-182.03");
    let started = Instant::now();

    let patterns: Vec<(&str, SmartsPattern)> = [
        "[#6]",
        "[#8,#7]",
        "[C;R0]",
        "[c;R]",
        "[R]",
        "[R2]",
        "[r5,r6]",
        "[x2]",
        "[#6X4]",
        "[#6v4]",
        "[#0]",
        "C=O",
        "[#6]-[#6]",
        "[#6]@!:[#6]",
        "[#6;$([#6]=[#8,#7,#6])]",
        "F[C@H](Cl)Br",
    ]
    .into_iter()
    .map(|s| (s, parse_smarts(s).unwrap()))
    .collect();

    // Include cubane and chiral fixtures alongside generated graphs across all 12 classes.
    let fixed_molecules: Vec<Molecule> = [
        "C12C3C4C1C5C2C3C45",
        "C12C3C4C5C1C6C5C4C3C26",
        "N12C3C4C5C1C6C5C4C3C26",
        "C12C3C4C5C6C1C7C6C5C4C3C27",
        "c1ccc2ccccc2c1",
        "F[C@H](Cl)Br",
        "FC(Cl)Br",
        "*CC(*)c1ccccc1",
    ]
    .into_iter()
    .map(|s| read_smiles(s).unwrap())
    .collect();

    for case in 0..CASES {
        let mol = if case < fixed_molecules.len() * 4 {
            fixed_molecules[case % fixed_molecules.len()].clone()
        } else {
            let class = ALL_CLASSES[case % ALL_CLASSES.len()];
            let g = generate(
                case_seed(seed, case),
                &GenConfig {
                    size: SizeMode::AtMost(24),
                    forced: Some(class),
                },
            );
            Molecule::perceive(g.graph).unwrap()
        };
        let (pat_text, pat) = &patterns[rng.below(patterns.len())];
        let perm = rng.permutation(mol.graph().vertex_count());
        let relabeled = Molecule::perceive(mol.graph().relabeled(&perm).unwrap()).unwrap();

        let a = match_smarts(&mol, pat).unwrap();
        let b = match_smarts(&relabeled, pat).unwrap();
        assert_eq!(
            (a.embedding_count(), a.unique_match_count()),
            (b.embedding_count(), b.unique_match_count()),
            "seed={seed} case={case} pattern={pat_text:?} perm={perm:?} changed counts: ({}, {}) vs ({}, {})",
            a.embedding_count(),
            a.unique_match_count(),
            b.embedding_count(),
            b.unique_match_count()
        );
    }

    log.record(
        "match-invariance/metamorphic",
        vec![
            ("seed".to_owned(), Input::Seed(seed)),
            (
                "sizing".to_owned(),
                input_digest(&format!("seed={seed};cases={CASES};patterns={}", patterns.len())),
            ),
        ],
        vec![
            ("cases".to_owned(), CASES.to_string()),
            ("generator".to_owned(), json_str("all-classes-plus-cages-and-stereo")),
        ],
        "PASS",
        None,
        started,
    );
    log.emit();
}

#[test]
fn vismara_cage_and_macrocycle_renumbering_invariance() {
    let seed = master_seed(0xBD18_2003 ^ 0xCA6E);
    let mut rng = Rng::new(seed);

    // Explicit SM-1 regression counterexamples: aza-pentaprismane and 1-fluoropentaprismane
    // in isomorphic top-vs-bottom atom numberings.
    let aza_top = read_smiles("N12C3C4C5C1C6C5C4C3C26").unwrap();
    let aza_bot = read_smiles("C12C3C4C5C1C6C5C4C3N26").unwrap();
    assert_eq!(aza_top.id().unwrap(), aza_bot.id().unwrap());
    for sm in ["[N;R3]", "[N;R2]", "[R3]", "[R2]", "[r4]"] {
        let pat = parse_smarts(sm).unwrap();
        let a = match_smarts(&aza_top, &pat).unwrap();
        let b = match_smarts(&aza_bot, &pat).unwrap();
        assert_eq!(
            (a.embedding_count(), a.unique_match_count()),
            (b.embedding_count(), b.unique_match_count()),
            "aza-pentaprismane mismatch on {sm}"
        );
    }
    assert_eq!(
        match_smarts(&aza_top, &parse_smarts("[N;R3]").unwrap())
            .unwrap()
            .embedding_count(),
        1
    );
    assert_eq!(
        match_smarts(&aza_bot, &parse_smarts("[N;R3]").unwrap())
            .unwrap()
            .embedding_count(),
        1
    );

    let f_top = read_smiles("FC12C3C4C5C1C6C5C4C3C26").unwrap();
    let f_bot = read_smiles("C12C3C4C5C1C6C5C4C3C26F").unwrap();
    assert_eq!(f_top.id().unwrap(), f_bot.id().unwrap());
    let cf_r3 = parse_smarts("[C;R3]F").unwrap();
    assert_eq!(match_smarts(&f_top, &cf_r3).unwrap().embedding_count(), 1);
    assert_eq!(match_smarts(&f_bot, &cf_r3).unwrap().embedding_count(), 1);

    // Random permutations across pentaprismane, aza-pentaprismane, hexaprismane, and the
    // 256-relevant-macrocycle 8-square ring.
    let cages = [
        ("pentaprismane", "C12C3C4C5C1C6C5C4C3C26"),
        ("aza-pentaprismane", "N12C3C4C5C1C6C5C4C3C26"),
        ("hexaprismane", "C12C3C4C5C6C1C7C6C5C4C3C27"),
        (
            "macrocycle-8-squares",
            "C91CC(C1)C2CC(C2)C3CC(C3)C4CC(C4)C5CC(C5)C6CC(C6)C7CC(C7)C8CC9(C8)",
        ),
    ];
    let pats: Vec<(&str, SmartsPattern)> = ["[R3]", "[R2]", "[R129]", "[R255]", "[N;R3]", "[r4]"]
        .into_iter()
        .map(|s| (s, parse_smarts(s).unwrap()))
        .collect();

    for (name, smi) in cages {
        let base = read_smiles(smi).unwrap();
        let baseline: Vec<(usize, usize)> = pats
            .iter()
            .map(|(_, p)| {
                let m = match_smarts(&base, p).unwrap();
                (m.embedding_count(), m.unique_match_count())
            })
            .collect();
        for trial in 0..50 {
            let perm = rng.permutation(base.graph().vertex_count());
            let relabeled = Molecule::perceive(base.graph().relabeled(&perm).unwrap()).unwrap();
            for ((pat_s, pat), &exp) in pats.iter().zip(baseline.iter()) {
                let got = match_smarts(&relabeled, pat).unwrap();
                assert_eq!(
                    (got.embedding_count(), got.unique_match_count()),
                    exp,
                    "seed={seed} cage={name} trial={trial} pat={pat_s} perm={perm:?}"
                );
            }
        }
    }
}
