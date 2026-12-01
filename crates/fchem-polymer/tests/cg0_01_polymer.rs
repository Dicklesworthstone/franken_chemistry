//! BD-038.08, G-VV-CG0-01 polymer arm: PD-14 (Mn as an integer) is refused by type. The refusal itself is the
//! `compile_fail,E0308` doctest in `src/mwd.rs` (`MolarMass::exact(2000_i64)`), which rustdoc compiles on every
//! `cargo test` run and which passes only when that line fails to type-check. The planted test here proves that
//! doctest is present, live (not `ignore`d) and pinned to the type-mismatch error; the honest control shows Mn as an
//! exact rational or an interval from the artefact is accepted. PD-13's arm is BD-034's, in `fchem-formula`.
//!
//! Green does NOT prove that no other API path accepts an integer molar mass beyond the public types checked by the
//! compiler, and it writes no `gate_evidence` record (`fchem-claims.json` does not exist yet).

mod support;

use fchem_elements::{Rational, RationalInterval};
use fchem_polymer::{MolarMass, Moments, Mwd, MwdBasis, MwdForm, ParametricFamily};
use std::time::Instant;
use support::{Log, q};

/// The doctest blocks of a source file's module docs: (info string, body).
fn doctests(source: &str) -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in source.lines() {
        let Some(doc) = line.strip_prefix("//!") else {
            continue;
        };
        let doc = doc.strip_prefix(' ').unwrap_or(doc);
        match (current.take(), doc.strip_prefix("```")) {
            (None, Some(info)) => current = Some((info.to_owned(), String::new())),
            (Some(block), Some(_)) => blocks.push(block),
            (Some((info, mut body)), None) => {
                body.push_str(doc);
                body.push('\n');
                current = Some((info, body));
            }
            (None, None) => {}
        }
    }
    blocks
}

/// PD-14's arm is live when a doctest compiles the integer call and must fail with E0308 (mismatched types).
fn pd14_arm_is_live(source: &str) -> bool {
    doctests(source).iter().any(|(info, body)| {
        let flags: Vec<&str> = info.split(',').map(str::trim).collect();
        flags.contains(&"compile_fail")
            && flags.contains(&"E0308")
            && !flags.contains(&"ignore")
            && body.contains("MolarMass::exact(2000_i64)")
    })
}

#[test]
fn cg0_01_planted_pd14_integer_mn_is_a_live_compile_fail_doctest() {
    let started = Instant::now();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/mwd.rs");
    let source = std::fs::read_to_string(&path).unwrap();
    let live = pd14_arm_is_live(&source);
    let mut log = Log::new("bd038_08_cg0_01_planted.jsonl", "BD-038.08");
    log.case(
        "G-VV-CG0-01/polymer/planted",
        &source,
        live,
        None,
        "expected src/mwd.rs to hold a live compile_fail,E0308 doctest calling MolarMass::exact(2000_i64)",
        started,
    );
    log.emit();
    assert!(
        live,
        "PD-14's compile-fail doctest is missing, ignored or not pinned to E0308"
    );
    // The check can fail: an ignored copy, an unpinned copy and a copy without the integer call are not live.
    let block = "//! ```compile_fail,E0308\n//! let mn = MolarMass::exact(2000_i64);\n//! ```\n";
    assert!(pd14_arm_is_live(block));
    assert!(!pd14_arm_is_live(
        &block.replace("compile_fail,E0308", "ignore,compile_fail,E0308")
    ));
    assert!(!pd14_arm_is_live(&block.replace(",E0308", "")));
    assert!(!pd14_arm_is_live(
        &block.replace("2000_i64", "Rational::integer(2000)")
    ));
}

#[test]
fn cg0_01_honest_rational_and_interval_mn_accepted() {
    let mut log = Log::new("bd038_08_cg0_01_honest.jsonl", "BD-038.08");
    let cases = [
        (
            "exact-rational",
            MolarMass::exact(Rational::integer(2000)),
            MolarMass::exact(q("4401/2")),
        ),
        (
            "interval",
            MolarMass::interval(RationalInterval::new(q("1990"), q("2010")).unwrap()),
            MolarMass::exact(q("2200")),
        ),
    ];
    for (name, mn, mw) in cases {
        let started = Instant::now();
        let mwd = Mwd::new(
            MwdBasis::Number,
            MwdForm::Parametric {
                family: ParametricFamily::SchulzZimm,
                moments: Moments::MnMw { mn, mw },
            },
        );
        let ok = mwd.as_ref().is_ok_and(|m| m.mn() == mn.enclosure());
        log.case(
            &format!("G-VV-CG0-01/polymer/honest/{name}"),
            name,
            ok,
            mwd.as_ref().err().map(|r| r.code.as_str()),
            "expected Mn from the artefact, kept exactly as stated",
            started,
        );
        assert!(ok, "{name}: {mwd:?}");
    }
    log.emit();
}
