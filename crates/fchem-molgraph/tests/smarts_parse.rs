//! BD-182.01: SMARTS subset parser unit tests, refusal catalogue checks, recursion bound,
//! and 1,000-case seeded parse -> print -> parse round-trip property.

mod support;

use fchem_molgraph::{
    IoCode, MAX_RECURSION_DEPTH, SmartsPattern, parse_smarts,
};
use std::path::Path;
use std::time::Instant;
use support::{Input, Log, Rng, input_digest, json_str, master_seed};

#[test]
fn all_enumerated_primitives_parse_cleanly() {
    let mut log = Log::new("smarts_parse_primitives.jsonl", "BD-182.01");
    let cases = [
        "*",
        "A",
        "a",
        "C",
        "c",
        "N",
        "n",
        "O",
        "o",
        "S",
        "s",
        "P",
        "p",
        "B",
        "b",
        "F",
        "Cl",
        "Br",
        "I",
        "[#0]",
        "[#6]",
        "[#7]",
        "[#8]",
        "[#16]",
        "[Si]",
        "[Na+]",
        "[Cl-]",
        "[Fe+2]",
        "[O--]",
        "[C+0]",
        "[H]",
        "[H+]",
        "[2H]",
        "[2&H1]",
        "[13CH3]",
        "[OX2H]",
        "[OX2H1]",
        "[CH0]",
        "[Ch]",
        "[Ch2]",
        "[CD3]",
        "[CX4]",
        "[Cv4]",
        "[R]",
        "[R0]",
        "[R2]",
        "[r]",
        "[r5]",
        "[r6]",
        "[Cr6]",
        "[Ar6]",
        "[Cr]",
        "[x]",
        "[x2]",
        "[!#6;!#1]",
        "[O,N;H1]",
        "[C&X4;R0]",
        "[!C&!N]",
        "C-C",
        "C=O",
        "C#N",
        "C$C",
        "c:c",
        "C~O",
        "c@c",
        "C!@C",
        "C-@C",
        "C=,:C",
        "C-;@C",
        "C1CCC1",
        "c1ccc2ccccc2c1",
        "C(O)(N)C",
        "[Na+].[Cl-]",
        "F[C@H](Cl)Br",
        "F[C@@H](Cl)Br",
        "[C;$(C=O)]",
        "[O;$(O[C;$(C=O)])]",
        "[C;!$(C=O)]",
    ];
    for text in cases {
        let started = Instant::now();
        let pat = parse_smarts(text).unwrap_or_else(|e| panic!("failed to parse {text:?}: {e}"));
        let printed = pat.to_smarts();
        let reparsed = parse_smarts(&printed)
            .unwrap_or_else(|e| panic!("failed to reparse printed {printed:?} from {text:?}: {e}"));
        assert_eq!(
            pat, reparsed,
            "round-trip mismatch for {text:?} -> {printed:?}"
        );
        log.record(
            "smarts-parse",
            vec![("pattern".to_owned(), input_digest(text))],
            vec![
                ("pattern".to_owned(), json_str(text)),
                ("printed".to_owned(), json_str(&printed)),
            ],
            "PASS",
            None,
            started,
        );
    }
    log.emit();
}

#[test]
fn unsupported_constructs_refuse_smarts_unsupported_with_offset() {
    let mut log = Log::new("smarts_parse_refusals.jsonl", "BD-182.01");
    let bad_cases = [
        ("", "empty"),
        ("[]", "empty bracket"),
        ("C()", "empty branch"),
        ("(C).(O)", "component-level grouping"),
        ("(CCO)", "outer component grouping"),
        ("C>>O", "reaction SMARTS"),
        ("C>O", "reaction token"),
        ("[C:1]", "atom-map class"),
        ("[C@?]", "permissive chirality"),
        ("[C@@?]", "permissive clockwise chirality"),
        ("[C@TH1]", "explicit TH chirality"),
        ("[C@AL1]", "allene chirality"),
        ("[C@SP1]", "square-planar chirality"),
        ("[C@TB1]", "trigonal-bipyramidal chirality"),
        ("[C@OH1]", "octahedral chirality"),
        ("C/C=C/C", "directional bond /"),
        (r"C\C=C\C", "directional bond \\"),
        ("C%10CCC%10", "multi-digit ring closure"),
        ("C0CCC0", "ring closure 0"),
        ("[Q]", "unknown uppercase token Q"),
        ("[z2]", "out-of-subset heteroatom neighbor z"),
        ("[Z1]", "out-of-subset aliphatic heteroatom Z"),
        ("[^2]", "out-of-subset hybridization ^"),
        ("[0C]", "zero isotope"),
        ("[#119]", "out-of-range atomic number"),
        ("[r2]", "ring size < 3"),
        ("C1CC", "unclosed ring"),
        ("C11", "self-loop ring"),
        ("C=1CC-1", "conflicting ring bond expressions"),
        ("C12CC12", "duplicate bond"),
        ("[C", "unclosed bracket"),
        ("C(O", "unclosed branch"),
        ("C)O", "unmatched closing paren"),
        ("$(C=O)", "recursive outside brackets"),
        ("[$(C=O]", "unclosed recursive SMARTS"),
        ("C=", "dangling bond"),
        ("C.", "dangling dot"),
        ("C O", "whitespace"),
        ("C\u{00e9}", "non-ASCII"),
    ];
    for (text, label) in bad_cases {
        let started = Instant::now();
        let err = parse_smarts(text)
            .expect_err(&format!("expected refusal for {label} ({text:?})"));
        assert_eq!(
            err.code,
            IoCode::SmartsUnsupported,
            "{label} ({text:?}) raised wrong code: {err}"
        );
        assert!(
            err.offset.is_some(),
            "{label} ({text:?}) missing byte offset: {err}"
        );
        log.record(
            "smarts-parse",
            vec![("pattern".to_owned(), input_digest(text))],
            vec![
                ("case".to_owned(), json_str(label)),
                ("offset".to_owned(), err.offset.unwrap().to_string()),
            ],
            "PASS",
            Some(err.code.as_str()),
            started,
        );
    }
    log.emit();
}

#[test]
fn recursion_depth_bound_enforced_exactly() {
    fn nested(depth: usize) -> String {
        let mut s = "C".to_owned();
        for _ in 0..depth {
            s = format!("[C;$({s})]");
        }
        s
    }

    let ok_pat = nested(MAX_RECURSION_DEPTH);
    let parsed = parse_smarts(&ok_pat)
        .unwrap_or_else(|e| panic!("depth {MAX_RECURSION_DEPTH} must parse: {e}"));
    assert_eq!(parsed.recursion_depth(), MAX_RECURSION_DEPTH);

    let too_deep = nested(MAX_RECURSION_DEPTH + 1);
    let err = parse_smarts(&too_deep)
        .expect_err("depth MAX_RECURSION_DEPTH + 1 must refuse FCHEM-IO-SMARTS-UNSUPPORTED");
    assert_eq!(err.code, IoCode::SmartsUnsupported);

    // Excessive '!' negation nesting refuses without stack overflow.
    let many_bangs = format!("[{}C]", "!".repeat(10_000));
    let bang_err = parse_smarts(&many_bangs)
        .expect_err("10,000 consecutive '!' must refuse FCHEM-IO-SMARTS-UNSUPPORTED");
    assert_eq!(bang_err.code, IoCode::SmartsUnsupported);

    // Cumulative MAX_QUERY_ATOMS holds across nested $(...) environments (not just per level).
    let inner_100 = "C".repeat(100);
    let cumulative_over = format!("[C;$({inner_100});$({inner_100})]");
    let cap_err = parse_smarts(&cumulative_over)
        .expect_err("201 cumulative query atoms across $(...) must refuse FCHEM-IO-SMARTS-UNSUPPORTED");
    assert_eq!(cap_err.code, IoCode::SmartsUnsupported);
}

#[test]
fn every_emitted_io_code_exists_in_plan_catalogue_section_29_6() {
    let plan_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md");
    let plan = std::fs::read_to_string(&plan_path).expect("read comprehensive plan");
    for code in IoCode::ALL {
        let canonical = code.as_str();
        let suffix = canonical
            .strip_prefix("FCHEM-IO")
            .expect("IoCode starts with FCHEM-IO");
        assert!(
            plan.contains(canonical) || plan.contains(suffix),
            "refusal code {canonical} missing from plan §29.6 catalogue"
        );
    }
}

fn gen_atom_prim(rng: &mut Rng, depth: usize) -> String {
    let choices = if depth < MAX_RECURSION_DEPTH { 16 } else { 15 };
    match rng.below(choices) {
        0 => "*".into(),
        1 => "A".into(),
        2 => "a".into(),
        3 => ["C", "N", "O", "S", "P", "F", "Cl", "Br", "I", "Si"][rng.below(10)].into(),
        4 => ["c", "n", "o", "s", "p"][rng.below(5)].into(),
        5 => format!("#{}", [0, 1, 6, 7, 8, 9, 15, 16, 17, 35][rng.below(10)]),
        6 => format!("H{}", rng.below(4)),
        7 => if rng.chance(1, 3) { "h".into() } else { format!("h{}", rng.below(4)) },
        8 => format!("D{}", 1 + rng.below(4)),
        9 => format!("X{}", 1 + rng.below(4)),
        10 => format!("v{}", 1 + rng.below(5)),
        11 => ["+1", "-1", "+2", "-2", "+0"][rng.below(5)].into(),
        12 => format!("{}", [2, 13, 15, 18][rng.below(4)]),
        13 => match rng.below(4) {
            0 => "R".into(),
            1 => "R0".into(),
            2 => "R1".into(),
            _ => "R2".into(),
        },
        14 => match rng.below(4) {
            0 => "r".into(),
            1 => "r5".into(),
            2 => "r6".into(),
            _ => format!("x{}", 1 + rng.below(3)),
        },
        _ => format!("$({})", gen_pattern(rng, depth + 1, 3)),
    }
}

fn gen_atom_expr(rng: &mut Rng, depth: usize) -> String {
    let terms = 1 + rng.below(3);
    let mut parts = Vec::with_capacity(terms);
    for _ in 0..terms {
        let mut p = gen_atom_prim(rng, depth);
        if rng.chance(1, 5) {
            p = format!("!{p}");
        }
        parts.push(p);
    }
    let sep = ["&", ",", ";"][rng.below(3)];
    format!("[{}]", parts.join(sep))
}

fn gen_bond_expr(rng: &mut Rng) -> String {
    match rng.below(10) {
        0 => String::new(),
        1 => "-".into(),
        2 => "=".into(),
        3 => "#".into(),
        4 => ":".into(),
        5 => "~".into(),
        6 => "@".into(),
        7 => "!@".into(),
        8 => "-;@".into(),
        _ => "=,:".into(),
    }
}

fn gen_pattern(rng: &mut Rng, depth: usize, max_atoms: usize) -> String {
    let n = 1 + rng.below(max_atoms);
    let mut out = gen_atom_expr(rng, depth);
    let mut open_ring = false;
    if n >= 3 && rng.chance(1, 3) {
        out.push('1');
        open_ring = true;
    }
    let mut main_chain_steps = 0usize;
    for i in 1..n {
        let is_branch = i + 1 < n && rng.chance(1, 3);
        let bond = gen_bond_expr(rng);
        let atom = gen_atom_expr(rng, depth);
        if is_branch {
            out.push('(');
            out.push_str(&bond);
            out.push_str(&atom);
            out.push(')');
        } else {
            out.push_str(&bond);
            out.push_str(&atom);
            main_chain_steps += 1;
            if open_ring && i + 1 == n && main_chain_steps >= 2 {
                out.push('1');
                open_ring = false;
            }
        }
    }
    if open_ring {
        while main_chain_steps < 2 {
            out.push_str(&gen_bond_expr(rng));
            out.push_str(&gen_atom_expr(rng, depth));
            main_chain_steps += 1;
        }
        out.push('1');
    }
    out
}

#[test]
fn property_1000_seeded_parse_print_parse_roundtrip() {
    const CASES: usize = 1_000;
    let seed = master_seed(0xBD18_2001);
    let mut rng = Rng::new(seed);
    let mut log = Log::new("smarts_parse_property.jsonl", "BD-182.01");
    let started = Instant::now();

    for case in 0..CASES {
        let text = gen_pattern(&mut rng, 0, 6);
        let pat: SmartsPattern = parse_smarts(&text)
            .unwrap_or_else(|e| panic!("seed={seed} case={case} failed to parse {text:?}: {e}"));
        let printed = pat.to_smarts();
        let reparsed = parse_smarts(&printed).unwrap_or_else(|e| {
            panic!("seed={seed} case={case} failed to reparse {printed:?} (from {text:?}): {e}")
        });
        assert_eq!(
            pat, reparsed,
            "seed={seed} case={case} AST mismatch on {text:?} -> {printed:?}"
        );
    }

    log.record(
        "smarts-parse/property-roundtrip",
        vec![
            ("seed".to_owned(), Input::Seed(seed)),
            (
                "sizing".to_owned(),
                input_digest(&format!("seed={seed};cases={CASES};max_depth={MAX_RECURSION_DEPTH}")),
            ),
        ],
        vec![
            ("cases".to_owned(), CASES.to_string()),
            ("generator".to_owned(), json_str("subset-grammar-prng")),
        ],
        "PASS",
        None,
        started,
    );
    log.emit();
}
