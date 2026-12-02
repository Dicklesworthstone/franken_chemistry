#![forbid(unsafe_code)]
//! BD-059.08, rule 5 conformance: each case file under `tests/fixtures/chem_claims_rule5/` (booleans in flags and
//! enums, nested empties, escapes, duplicate keys; `accept-*` and `refuse-*`) through every pinned consumer of
//! `fchem-claims.json` this crate can reach: the registry reader (`Registry::parse`, which `check-chem-claims` uses),
//! CGR-07's `claims-rows` extractor, the journey runner's `claims_row_keys`, and the `check-chem-claims` binary. Every
//! consumer agrees on every case and on the parsed row keys; booleans and duplicate keys are refused everywhere. A
//! seeded whitespace metamorphic test re-serialises the committed registry and reads the same value.
//!
//! What green does NOT prove: conformance of a consumer outside this crate. FrankenSim's parser at the pinned rev is not
//! reachable from the std-only xtask, and fchem-vv's test-support key reader (`tests/support/mod.rs::claims_rows`) reads
//! only the key fields, so it would not refuse a boolean flag; both are recorded OPEN in the BD-059.08 comment, never
//! counted here.

mod chem_claims_support;

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use chem_claims_support::{CASES, Rng, base_seed, claims_text, d, line, log, root};
use xtask::check_chem_claims::model::Registry;
use xtask::json::{JsonValue, format_json_string, parse_json};
use xtask::ratchet::non_deletion::{Extractor, extract};

const SEED: u64 = 0x5eed_0059_0008;

fn cases() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/chem_claims_rule5");
    let mut v: Vec<(String, String)> = std::fs::read_dir(&dir)
        .expect("case dir")
        .flatten()
        .map(|e| {
            (
                e.file_name().into_string().expect("utf-8 name"),
                std::fs::read_to_string(e.path()).expect("case"),
            )
        })
        .collect();
    v.sort();
    v
}

/// Each consumer's verdict: `Some(keys)` when it reads the case, `None` when it refuses it.
fn consumers(name: &str, text: &str) -> Vec<(&'static str, Option<BTreeSet<String>>)> {
    let reader = Registry::parse(text)
        .ok()
        .map(|r| r.rows.iter().map(|x| x.key.to_string()).collect());
    let nd = extract(&Extractor::ClaimsRows, text).ok().map(|e| {
        e.ids
            .iter()
            .filter(|i| !i.contains(" battery "))
            .map(|i| i.trim_start_matches("row ").to_owned())
            .collect()
    });
    let path =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rule5-{}-{name}", std::process::id()));
    std::fs::write(&path, text).expect("write case");
    let journey = xtask::journey::run::claims_row_keys(&path)
        .ok()
        .map(|k| k.into_iter().collect());
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(root())
        .args(["check-chem-claims", "--no-base", "--json", "--claims"])
        .arg(&path)
        .output()
        .expect("run xtask");
    let cli = (out.status.code() != Some(2)).then(|| {
        let v = parse_json(String::from_utf8_lossy(&out.stdout).trim()).expect("--json output");
        v.as_object()
            .and_then(|o| o.get("rows"))
            .and_then(JsonValue::as_array)
            .expect("rows")
            .iter()
            .filter_map(|r| r.as_object()?.get("key")?.as_str().map(str::to_owned))
            .collect()
    });
    vec![
        ("registry-reader", reader),
        ("cgr-07-claims-rows", nd),
        ("journey-claims-row-keys", journey),
        ("check-chem-claims-cli", cli),
    ]
}

#[test]
fn rule_5_every_pinned_consumer_agrees_on_every_case() {
    let all = cases();
    assert!(all.len() >= 12, "case files: {}", all.len());
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    for (name, text) in &all {
        let t = Instant::now();
        let verdicts = consumers(name, text);
        let accept = name.starts_with("accept-");
        let agree = verdicts.iter().all(|(_, v)| v == &verdicts[0].1);
        let right = verdicts.iter().all(|(_, v)| v.is_some() == accept);
        let ok = agree && right;
        if !ok {
            fail.push(format!(
                "{name}: expected {}, observed {:?}",
                if accept { "accepted" } else { "refused" },
                verdicts
                    .iter()
                    .map(|(c, v)| (c, v.is_some()))
                    .collect::<Vec<_>>()
            ));
        }
        for (consumer, v) in &verdicts {
            lines.push(line(
                "BD-059.08",
                &format!("chem-claims/rule-5/{consumer}"),
                &[("case", d(text))],
                v.is_some() == accept,
                t,
            ));
        }
    }
    // The escapes case reads to the same string through the reader (the other consumers read keys only).
    let t = Instant::now();
    let esc = all
        .iter()
        .find(|(n, _)| n == "accept-escapes.json")
        .expect("escapes case");
    let notes = Registry::parse(&esc.1).map(|r| r.rows[0].notes.clone());
    // `été` is é, t, é: one word, upper- and lower-case hex digits.
    let want = "q\"uote back\\slash nl\n tab\t sol/idus \u{e9}t\u{e9} 😀 \u{1} \u{8}\u{c}\r";
    let ok = notes.as_deref() == Ok(want);
    if !ok {
        fail.push(format!("escapes: {notes:?}"));
    }
    lines.push(line(
        "BD-059.08",
        "chem-claims/rule-5/escapes-value",
        &[("case", d(&esc.1))],
        ok,
        t,
    ));
    log("bd059_08_rule_5.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

/// Serialise `v` with random whitespace between every token.
fn spaced(v: &JsonValue, rng: &mut Rng, out: &mut String) {
    const WS: [&str; 6] = ["", " ", "\n", "\t", "\r\n", "  \n\t "];
    let ws = |rng: &mut Rng, out: &mut String| out.push_str(WS[rng.below(WS.len())]);
    ws(rng, out);
    match v {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonValue::Number(n) => out.push_str(n),
        JsonValue::String(s) => out.push_str(&format_json_string(s)),
        JsonValue::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                spaced(x, rng, out);
            }
            ws(rng, out);
            out.push(']');
        }
        JsonValue::Object(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                ws(rng, out);
                out.push_str(&format_json_string(k));
                ws(rng, out);
                out.push(':');
                spaced(x, rng, out);
            }
            ws(rng, out);
            out.push('}');
        }
    }
    ws(rng, out);
}

#[test]
fn rule_5_metamorphic_whitespace_never_changes_the_parsed_registry() {
    let seed = base_seed(SEED);
    let text = claims_text();
    let want = Registry::parse(&text).expect("reads");
    let tree = parse_json(&text).expect("json");
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    for case in 0..CASES {
        let t = Instant::now();
        let mut rng = Rng(seed ^ case.wrapping_mul(0xa54f_f53a));
        let mut s = String::new();
        spaced(&tree, &mut rng, &mut s);
        let got = Registry::parse(&s);
        let ok = got.as_ref() == Ok(&want);
        if !ok {
            fail.push(format!("seed {seed} case {case}: {:?}", got.err()));
        }
        lines.push(line(
            "BD-059.08",
            "chem-claims/rule-5/metamorphic-whitespace",
            &[("seed", format!("seed:{seed}")), ("text", d(&s))],
            ok,
            t,
        ));
    }
    log("bd059_08_whitespace.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}
