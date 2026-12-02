//! G-VV-CGO-03, parameter transcription (BD-061.04; plan §48.11, §27.1, §33.4, §47.3, §30.8; OPEN-OWN-100; PD-62).
//!
//! The M0 fixture is the SI defining-constant table `tests/fixtures/cgo/cgo03/si-defining-constants.tsv` with its
//! transcription record. The honest record has a checker other than its transcriber, two sources, and an independent
//! numerical check (R = N_A k_B, which this test recomputes from the table by exact integer arithmetic rather than
//! trusting the record). The planted record (PD-62) is the same table signed by its own transcriber.
//!
//! The record's sign-off is a recorded attribution, never an authenticated signature (§47.3): the role labels in the
//! M0 fixture are attributions of a fixture, not agents.
//!
//! What green does NOT prove: who reviewed the table (an attribution is not an identity), or any value the
//! independent check does not cover.

mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fchem_vv::gauntlet::oracle::transcription::{
    Authentication, RecordCheck, TranscriptionRecord, check_record, rule,
};
use fchem_vv::gauntlet::oracle::{b3, verdict};
use fchem_vv::gauntlet::tolerances::ToleranceFile;
use fchem_vv::gauntlet::{AuditVerdict, GateId};
use fchem_vv::harness::log::{LogLine, json_str};
use support::Log;

const HONEST: &str = "si-defining-constants.record.toml";
const PLANTED: &str = "pd62-self-signed.record.toml";

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cgo/cgo03")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(dir().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn table() -> Vec<u8> {
    std::fs::read(dir().join("si-defining-constants.tsv")).expect("the committed table")
}

fn check(subject: &str, text: &str) -> RecordCheck {
    check_record(subject, text, Some(&table()))
}

fn rules(c: &RecordCheck) -> BTreeSet<&'static str> {
    c.findings.iter().map(|f| f.rule).collect()
}

/// Re-seal a mutated record: replace its `record_digest` with its new content address, so the mutation alone is
/// judged.
fn reseal(text: &str) -> String {
    let r = TranscriptionRecord::parse(text).expect("a parseable mutation");
    text.lines()
        .map(|l| {
            if l.starts_with("record_digest =") {
                format!("record_digest = \"{}\"\n", r.content_address())
            } else {
                format!("{l}\n")
            }
        })
        .collect()
}

fn set(text: &str, key: &str, literal: &str) -> String {
    let prefix = format!("{key} =");
    let mut done = false;
    text.lines()
        .map(|l| {
            if !done && l.starts_with(&prefix) {
                done = true;
                format!("{key} = {literal}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect()
}

/// A decimal literal `d.ddd…e±n` as `(mantissa digits, power of ten)`, exactly.
fn exact(s: &str) -> (u128, i32) {
    let (m, e) = s.split_once('e').unwrap_or((s, "0"));
    let e: i32 = e.parse().expect("exponent");
    let (int, frac) = m.split_once('.').unwrap_or((m, ""));
    let digits: u128 = format!("{int}{frac}").parse().expect("mantissa");
    (digits, e - i32::try_from(frac.len()).expect("short"))
}

fn tsv_value(tsv: &str, symbol: &str) -> String {
    tsv.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|c| c[0] == symbol)
        .map(|c| c[2].to_owned())
        .unwrap_or_else(|| panic!("no {symbol} row"))
}

fn line(log: &Log, c: &RecordCheck, expected: &str) -> LogLine {
    let findings: Vec<String> = c
        .findings
        .iter()
        .map(|f| json_str(&f.to_string()))
        .collect();
    LogLine::check("BD-061.04", format!("cgo-03/{}", c.subject), log.started)
        .outcome(if c.is_ok() { "PASS" } else { "FAIL" })
        .input("record", c.digest.clone())
        .input("fixture", b3(&table()))
        .extra("expected", json_str(expected))
        .extra("findings", format!("[{}]", findings.join(",")))
}

#[test]
fn cgo_03_honest_second_agent_record_with_an_independent_check_passes() {
    let mut log = Log::new("bd061_04_cgo03_honest.jsonl");
    let c = check(HONEST, &read(HONEST));
    log.push(line(&log, &c, "PASS"));
    assert!(c.is_ok(), "{:?}", c.findings);
    let r = c.record.as_ref().expect("parsed");
    assert_ne!(r.transcriber(), r.checker());
    assert_eq!(r.sources.len(), 2);
    assert_eq!(r.record_digest, r.content_address());
    // Signed means attributed (§47.3): the only answer is a recorded attribution.
    assert_eq!(r.authentication(), Authentication::RecordedAttributionOnly);

    // The independent check is re-run here, not trusted: R = N_A k_B exactly from the committed table.
    let tsv = String::from_utf8(table()).expect("utf-8");
    let (na, na_e) = exact(&tsv_value(&tsv, "N_A"));
    let (kb, kb_e) = exact(&tsv_value(&tsv, "k_B"));
    let (r_tab, r_e) = exact(&tsv_value(&tsv, "R"));
    assert_eq!(
        (na * kb, na_e + kb_e),
        (r_tab, r_e),
        "R in the table is not N_A k_B"
    );
    let chk = r.independent_check.as_ref().expect("recorded");
    assert_eq!(exact(&chk.expected), (na * kb, na_e + kb_e));
    assert_eq!(chk.observed, tsv_value(&tsv, "R"));
    let tol = ToleranceFile::committed().expect("committed tolerances");
    assert_eq!(
        verdict(GateId::G_VV_CGO_03, &c.findings, &tol),
        AuditVerdict::Pass
    );
    log.push(
        LogLine::check("BD-061.04", "cgo-03/independent-check-rerun", log.started)
            .input("fixture", b3(&table()))
            .extra("quantity", json_str("R = N_A k_B"))
            .extra(
                "recomputed",
                json_str(&format!("{}e{}", na * kb, na_e + kb_e)),
            ),
    );
    log.finish();
}

#[test]
fn cgo_03_planted_pd62_self_signed_record_fails() {
    let mut log = Log::new("bd061_04_cgo03_planted.jsonl");
    let c = check(PLANTED, &read(PLANTED));
    log.push(line(&log, &c, "FAIL"));
    log.finish();
    // Only PD-62: every other field of the record is in order.
    assert_eq!(
        rules(&c),
        BTreeSet::from([rule::SELF_CHECKED]),
        "{:?}",
        c.findings
    );
    let tol = ToleranceFile::committed().expect("committed tolerances");
    assert!(matches!(
        verdict(GateId::G_VV_CGO_03, &c.findings, &tol),
        AuditVerdict::Fail {
            gate: GateId::G_VV_CGO_03,
            ..
        }
    ));
}

#[test]
fn cgo_03_refuses_missing_attribution_too_few_sources_no_check_and_bad_digests() {
    let honest = read(HONEST);
    let mut log = Log::new("bd061_04_cgo03_refusals.jsonl");
    let first_source = honest.find("[[source]]").expect("a source");
    let second_source =
        honest[first_source + 1..].find("[[source]]").expect("two") + first_source + 1;
    let check_at = honest.find("[independent_check]").expect("a check");
    let cases: Vec<(&str, String, &str)> = vec![
        (
            "blank-checker",
            reseal(&set(&honest, "checker", "\"\"")),
            rule::MISSING_ATTRIBUTION,
        ),
        (
            "blank-transcriber",
            reseal(&set(&honest, "transcriber", "\" \"")),
            rule::MISSING_ATTRIBUTION,
        ),
        (
            "blank-rationale",
            reseal(&set(&honest, "rationale", "\"\"")),
            rule::MISSING_ATTRIBUTION,
        ),
        (
            "one-source",
            reseal(&format!(
                "{}{}",
                &honest[..second_source],
                &honest[check_at..]
            )),
            rule::TOO_FEW_SOURCES,
        ),
        (
            "same-source-twice",
            reseal(&format!(
                "{}{}{}",
                &honest[..second_source],
                &honest[first_source..second_source],
                &honest[check_at..]
            )),
            rule::TOO_FEW_SOURCES,
        ),
        (
            "no-independent-check",
            reseal(&honest[..check_at]),
            rule::NO_INDEPENDENT_CHECK,
        ),
        (
            "check-of-unknown-kind",
            reseal(&set(&honest, "kind", "\"second-agent-read\"")),
            rule::NO_INDEPENDENT_CHECK,
        ),
        (
            "check-disagrees",
            reseal(&set(
                &set(&honest, "observed", "\"8.314462618\""),
                "result",
                "\"disagree\"",
            )),
            rule::CHECK_DISAGREES,
        ),
        (
            "record-digest-stale",
            set(&honest, "checker", "\"role:checker-c\""),
            rule::RECORD_DIGEST,
        ),
        (
            "fixture-digest-malformed",
            reseal(&set(&honest, "fixture_digest", "\"md5:00\"")),
            rule::FIXTURE_DIGEST,
        ),
    ];
    for (name, text, expected) in &cases {
        let c = check(name, text);
        log.push(line(&log, &c, "FAIL"));
        assert_eq!(
            rules(&c),
            BTreeSet::from([*expected]),
            "{name}: {:?}",
            c.findings
        );
    }
    // The transcribed table changed under the record, or not available to verify.
    let mut edited = table();
    edited.extend_from_slice(b"c\tspeed of light\t299792459\tm s^-1\n");
    let c = check_record("table-edited", &honest, Some(&edited));
    assert_eq!(rules(&c), BTreeSet::from([rule::FIXTURE_DIGEST]));
    let c = check_record("table-missing", &honest, None);
    assert_eq!(rules(&c), BTreeSet::from([rule::FIXTURE_DIGEST]));
    // Unknown keys and tables, and the wrong schema, do not parse.
    for bad in [
        honest.replace("note =", "signature = \"x\"\nnote ="),
        honest.replace(
            "[independent_check]",
            "[signer]\nname = \"x\"\n\n[independent_check]",
        ),
        honest.replace("record-v1", "record-v0"),
    ] {
        assert_eq!(
            rules(&check("bad", &bad)),
            BTreeSet::from([rule::MALFORMED])
        );
    }
    log.finish();
}
