//! The capability-maturity schema and the level lint (BD-024.01, BD-024.02; plan §6.6, §37.5; DR-X2-10).
//!
//! - BD-024.01: the committed registry is empty and valid, its levels table and the JSON Schema document name the
//!   fields and FrankenSim's five levels verbatim (one line, stage `capability-maturity/schema`); schema documents
//!   that admit "L3-RANK" or misspell a name are refused.
//! - BD-024.02: the level parser (L1…L5 accepted; "L3-RANK", "L4-COUPON", "L6", "l3" rejected), the registry rules
//!   over fixtures, malformed JSON failing with its parse position, and the permutation property: a seeded generator
//!   re-serialises the passing and failing fixtures with random whitespace and object-key order, 1,000 cases, and
//!   the findings never change. One line per case, stage `check-maturity/level/<case>`.
//!
//! What green does NOT prove: that any capability's level is earned (no entries exist at M0; evidence refs are
//! recorded, not resolved), or anything about maturity words in prose.

mod lint_support;

use std::fmt::Write as _;
use std::time::Instant;

use lint_support::{SplitMix, keep, master_seed, read_fixture, repo_root};
use xtask::check_maturity::Rule;
use xtask::check_maturity::level::{
    LEVELS, LevelError, REGISTRY_PATH, SCHEMA_DOC_PATH, check_registry, check_schema_doc,
    parse_level,
};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;
use xtask::json::{JsonValue, format_json_string as jstr, parse_json_strict};

/// FrankenSim's names, as read from `docs/MATURITY_LEVELS.md` at the pinned rev (lines 33, 44, 55, 64, 77).
const VERBATIM: [&str; 5] = [
    "Experimental component",
    "Numerically verified",
    "Integrated workflow",
    "Experimentally validated",
    "Supported product",
];

fn line(
    case: &str,
    inputs: &[(&str, String)],
    ok: bool,
    findings: &[String],
    started: Instant,
) -> String {
    let mut l = RunLine::check("BD-024.02", format!("check-maturity/level/{case}"), started);
    for (n, d) in inputs {
        l = l.input(n, d.clone());
    }
    l.outcome(if ok { "PASS" } else { "FAIL" })
        .extra(
            "findings",
            format!(
                "[{}]",
                findings
                    .iter()
                    .map(|f| jstr(f))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        )
        .render()
        .expect("line")
}

#[test]
fn bd024_01_schema_names_fields_and_levels_verbatim() {
    let started = Instant::now();
    assert_eq!(
        LEVELS.iter().map(|(_, n)| *n).collect::<Vec<_>>(),
        VERBATIM,
        "the validator's names are FrankenSim's"
    );
    assert_eq!(
        LEVELS.iter().map(|(l, _)| *l).collect::<Vec<_>>(),
        ["L1", "L2", "L3", "L4", "L5"]
    );
    let root = repo_root();
    assert!(
        !root.join("capability-maturity.json").exists(),
        "registries/, never the root (§44.1)"
    );
    let reg = std::fs::read_to_string(root.join(REGISTRY_PATH)).expect("registry");
    let doc = std::fs::read_to_string(root.join(SCHEMA_DOC_PATH)).expect("schema document");
    let (rf, entries) = check_registry(REGISTRY_PATH, &reg);
    let df = check_schema_doc(SCHEMA_DOC_PATH, &doc);
    for f in rf.iter().chain(&df) {
        println!("{f}");
    }
    assert!(rf.is_empty() && df.is_empty());
    assert_eq!(
        entries, 6,
        "only the six exact kernels have entries (BD-075.13; m0_exit_claims.rs names them)"
    );
    for name in VERBATIM {
        assert!(
            doc.contains(&format!("\"{name}\"")) && reg.contains(&format!("\"{name}\"")),
            "{name}"
        );
    }
    for field in [
        "\"id\"",
        "\"level\"",
        "\"evidence\"",
        "\"owner_crate\"",
        "\"level_name\"",
    ] {
        assert!(doc.contains(field), "the schema document names {field}");
    }
    // Planted schema documents: an enum admitting L3-RANK, and a misspelled name, are refused.
    let rank = doc.replacen(
        "\"enum\": [\"L1\", \"L2\", \"L3\", \"L4\", \"L5\"]",
        "\"enum\": [\"L1\", \"L2\", \"L3\", \"L3-RANK\", \"L4\", \"L5\"]",
        1,
    );
    assert_ne!(rank, doc, "the plant edits the level enum");
    let rank_f = check_schema_doc("planted", &rank);
    assert!(
        rank_f
            .iter()
            .any(|f| f.rule == Rule::SchemaDoc && f.subject == "$defs.level.enum"),
        "{rank_f:?}"
    );
    let renamed = doc.replacen(
        "{ \"const\": \"Numerically verified\" }",
        "{ \"const\": \"Numerically Verified\" }",
        1,
    );
    assert_ne!(renamed, doc);
    let ren_f = check_schema_doc("planted", &renamed);
    assert!(
        ren_f
            .iter()
            .any(|f| f.subject == "properties.levels.properties.L2.const"),
        "{ren_f:?}"
    );
    keep(
        "bd024_01_schema.jsonl",
        &[
            RunLine::check("BD-024.01", "capability-maturity/schema", started)
                .input(REGISTRY_PATH, digest(reg.as_bytes()))
                .input(SCHEMA_DOC_PATH, digest(doc.as_bytes()))
                .outcome("PASS")
                .extra(
                    "levels",
                    format!(
                        "[{}]",
                        VERBATIM
                            .iter()
                            .map(|n| jstr(n))
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                )
                .extra("planted_docs_refused", "2".to_owned())
                .render()
                .expect("line"),
        ],
    );
}

#[test]
fn bd024_02_level_parser_and_registry_rules() {
    let mut lines = Vec::new();
    for (l, name) in LEVELS {
        assert_eq!(parse_level(l), Ok(name));
    }
    assert_eq!(parse_level("L3-RANK"), Err(LevelError::Rank));
    assert_eq!(parse_level("L4-COUPON"), Err(LevelError::Rank));
    assert_eq!(parse_level("L6"), Err(LevelError::NotALevel));
    assert_eq!(parse_level("l3"), Err(LevelError::NotALevel));
    for (case, file, want) in [
        ("honest-l1-l5", "honest.json", vec![]),
        ("l3-rank", "l3_rank.json", vec![Rule::RankLevel]),
        ("l4-coupon", "l4_coupon.json", vec![Rule::RankLevel]),
        ("l6", "l6.json", vec![Rule::Level]),
        ("lowercase-l3", "lowercase_l3.json", vec![Rule::Level]),
        (
            "rank-in-levels-table",
            "rank_in_levels_table.json",
            vec![Rule::RankLevel],
        ),
        (
            "bad-level-name",
            "bad_level_name.json",
            vec![Rule::LevelName],
        ),
        (
            "renamed-levels-table",
            "renamed_levels_table.json",
            vec![Rule::LevelName],
        ),
        ("duplicate-id", "duplicate_id.json", vec![Rule::Schema]),
        ("missing-field", "missing_field.json", vec![Rule::Schema]),
        ("empty-evidence", "empty_evidence.json", vec![Rule::Schema]),
    ] {
        let started = Instant::now();
        let text = read_fixture(&format!("maturity/level/{file}"));
        let (findings, _) = check_registry(file, &text);
        let got: Vec<Rule> = findings.iter().map(|f| f.rule).collect();
        for f in &findings {
            println!("{case}: {f}");
        }
        let shown: Vec<String> = findings.iter().map(ToString::to_string).collect();
        lines.push(line(
            case,
            &[(file, digest(text.as_bytes()))],
            findings.is_empty(),
            &shown,
            started,
        ));
        assert_eq!(got, want, "{case}");
        if matches!(case, "l3-rank" | "l4-coupon") {
            let f = &findings[0];
            let level = if case == "l3-rank" {
                "L3-RANK"
            } else {
                "L4-COUPON"
            };
            assert!(
                f.subject == "capability `fixture.gamma`"
                    && f.detail.contains(level)
                    && f.detail.contains("DR-X2-10"),
                "a rejection prints the entry id and the level string: {f}"
            );
        }
    }
    keep("bd024_02_level_cases.jsonl", &lines);
}

#[test]
fn bd024_02_malformed_registry_fails_with_its_parse_position() {
    let started = Instant::now();
    let text = read_fixture("maturity/level/malformed.json");
    let (findings, _) = check_registry("malformed.json", &text);
    for f in &findings {
        println!("{f}");
    }
    assert_eq!(findings.len(), 1);
    let f = &findings[0];
    assert_eq!(f.rule, Rule::Malformed);
    assert_eq!(
        f.line, 3,
        "the parse position names the line of the stray comma"
    );
    assert!(f.detail.contains("line 3 column"), "{f}");
    for bad in [
        "",
        "[]",
        "{\"schema\":\"fchem.capability-maturity/1\"}",
        "{\"a\":1,\"a\":1}",
    ] {
        assert!(
            !check_registry("bad", bad).0.is_empty(),
            "never passes by default: {bad:?}"
        );
    }
    keep(
        "bd024_02_malformed.jsonl",
        &[line(
            "malformed",
            &[("malformed.json", digest(text.as_bytes()))],
            false,
            &[f.to_string()],
            started,
        )],
    );
}

const WS: [&str; 7] = ["", " ", "  ", "\n", "\t", "\r\n", "\n    "];

fn ws(rng: &mut SplitMix, out: &mut String) {
    out.push_str(WS[usize::try_from(rng.below(WS.len() as u64)).expect("index")]);
}

/// Re-serialise with random whitespace between tokens and a random object-key order (array order kept).
fn reserialise(v: &JsonValue, rng: &mut SplitMix, out: &mut String) {
    match v {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => {
            let _ = write!(out, "{b}");
        }
        JsonValue::Number(n) => out.push_str(n),
        JsonValue::String(s) => out.push_str(&jstr(s)),
        JsonValue::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                ws(rng, out);
                reserialise(x, rng, out);
                ws(rng, out);
            }
            out.push(']');
        }
        JsonValue::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            for i in (1..keys.len()).rev() {
                let j = usize::try_from(rng.below(i as u64 + 1)).expect("index");
                keys.swap(i, j);
            }
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                ws(rng, out);
                out.push_str(&jstr(k));
                ws(rng, out);
                out.push(':');
                ws(rng, out);
                reserialise(&o[*k], rng, out);
                ws(rng, out);
            }
            out.push('}');
        }
    }
}

#[test]
fn bd024_02_whitespace_and_key_order_never_change_the_verdict() {
    let started = Instant::now();
    let seed = master_seed(0x5EED_0024_0002);
    const CASES: u64 = 1_000;
    let fixtures = [
        "honest.json",
        "l3_rank.json",
        "l4_coupon.json",
        "l6.json",
        "lowercase_l3.json",
        "rank_in_levels_table.json",
        "bad_level_name.json",
        "duplicate_id.json",
        "missing_field.json",
    ];
    let canon: Vec<(String, JsonValue, Vec<String>)> = fixtures
        .iter()
        .map(|f| {
            let text = read_fixture(&format!("maturity/level/{f}"));
            let v = parse_json_strict(&text).expect("fixture parses");
            let findings = check_registry("p", &text)
                .0
                .iter()
                .map(ToString::to_string)
                .collect();
            (text, v, findings)
        })
        .collect();
    assert!(
        canon[0].2.is_empty() && canon[1..].iter().all(|c| !c.2.is_empty()),
        "passing and failing fixtures"
    );
    let mut master = SplitMix(seed);
    for case in 0..CASES {
        let case_seed = master.next_u64();
        let idx = usize::try_from(case % fixtures.len() as u64).expect("index");
        let (text, v, want) = &canon[idx];
        let mut rng = SplitMix(case_seed);
        let mut perm = String::new();
        ws(&mut rng, &mut perm);
        reserialise(v, &mut rng, &mut perm);
        ws(&mut rng, &mut perm);
        let got: Vec<String> = check_registry("p", &perm)
            .0
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            &got, want,
            "case {case}: fixture {} case seed {case_seed} (master seed {seed}) changed the verdict\n--- original ---\n{text}\n--- permuted ---\n{perm}",
            fixtures[idx]
        );
    }
    println!(
        "permutation property: {CASES} cases over {} fixtures, master seed {seed}",
        fixtures.len()
    );
    let mut l = RunLine::check("BD-024.02", "check-maturity/level/permutation", started)
        .input("seed", format!("seed:{seed}"));
    for (f, (text, _, _)) in fixtures.iter().zip(&canon) {
        l = l.input(f, digest(text.as_bytes()));
    }
    keep(
        "bd024_02_permutation.jsonl",
        &[l.outcome("PASS")
            .extra("cases", CASES.to_string())
            .render()
            .expect("line")],
    );
}
