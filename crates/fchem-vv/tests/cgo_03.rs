//! G-VV-CGO-03, parameter transcription (BD-061.04; plan §48.11, §27.1, §33.4, §47.3, §30.8; OPEN-OWN-100; PD-62).
//!
//! The M0 fixture is the SI defining-constant table `tests/fixtures/cgo/cgo03/si-defining-constants.tsv` with its
//! transcription record. The honest record has a checker other than its transcriber, two sources, and an independent
//! numerical check (R = N_A k_B, which this test recomputes from the table by exact integer arithmetic rather than
//! trusting the record). The planted record (PD-62) is the same table signed by its own transcriber.
//!
//! The CIAAW atomic-weight pack has its own record (BD-075.13). Its checker made a second transcription without seeing
//! the pack; the test compares the two exactly and reruns the recorded numerical check. The planted record is signed by
//! the transcriber, and planted misreadings of the second table must show up in the comparison.
//!
//! The record's sign-off is a recorded attribution, never an authenticated signature (§47.3): the role labels in the
//! M0 fixture are attributions of a fixture, not agents.
//!
//! What green does NOT prove: who reviewed the table (an attribution is not an identity), or any value the
//! independent check does not cover.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fchem_elements::table::AtomicWeightTable;
use fchem_elements::{Rational, RationalInterval};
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

const CIAAW: &str = "ciaaw-2024.record.toml";

/// One element of the second transcription: its weight, and the abridged weight CIAAW publishes separately.
struct Second {
    weight: RationalInterval,
    abridged: RationalInterval,
}

fn second_table() -> String {
    read("../../../../../fchem-xcheck/data/ciaaw-2024-second.tsv")
}

fn second(tsv: &str) -> BTreeMap<String, Second> {
    let mut rows = tsv.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = rows.next().expect("a header").split('\t').collect();
    let around = |value: &str, pm: &str| {
        let (v, u): (Rational, Rational) = (value.parse().unwrap(), pm.parse().unwrap());
        RationalInterval::new(v.checked_sub(u).unwrap(), v.checked_add(u).unwrap()).unwrap()
    };
    rows.map(|row| {
        let cells: Vec<&str> = row.split('\t').collect();
        let get = |name: &str| cells[header.iter().position(|h| *h == name).expect("a column")];
        let weight = match get("kind") {
            "interval" => {
                RationalInterval::new(get("low").parse().unwrap(), get("high").parse().unwrap())
                    .unwrap()
            }
            "value" => around(get("value"), get("uncertainty")),
            other => panic!("kind {other}"),
        };
        let abridged = around(get("abridged"), get("abridged_pm"));
        (get("symbol").to_owned(), Second { weight, abridged })
    })
    .collect()
}

/// The elements whose weight differs between the pack and the second table, or that only one of them has.
fn unequal(pack: &AtomicWeightTable, other: &BTreeMap<String, Second>) -> BTreeSet<String> {
    let mut left: BTreeSet<String> = other.keys().cloned().collect();
    let mut found = BTreeSet::new();
    for w in pack.weights() {
        let symbol = w.element.symbol();
        left.remove(symbol);
        if other.get(symbol).map(|s| s.weight) != Some(w.interval) {
            found.insert(symbol.to_owned());
        }
    }
    found.extend(left);
    found
}

fn check_ciaaw(text: &str) -> RecordCheck {
    let pack = std::fs::read(dir().join("../../../../../fchem-elements/data/ciaaw-2024.tsv"))
        .expect("the committed pack");
    check_record(CIAAW, text, Some(&pack))
}

#[test]
fn cgo_03_honest_ciaaw_pack_matches_a_second_transcription() {
    let mut log = Log::new("bd075_13_cgo03_ciaaw_honest.jsonl");
    let c = check_ciaaw(&read(CIAAW));
    assert!(c.is_ok(), "{:?}", c.findings);
    let r = c.record.as_ref().expect("parsed");
    let pack = AtomicWeightTable::pinned().expect("the pinned pack");
    assert_eq!(r.fixture_digest, format!("b3:{}", pack.digest().to_hex()));
    assert_eq!(Some(r.transcriber().name()), pack.meta("transcribed_by"));

    let other = second(&second_table());
    assert_eq!(unequal(pack, &other), BTreeSet::new());
    let inside = pack
        .weights()
        .filter(|w| {
            let a = other[w.element.symbol()].abridged;
            a.lo() <= w.interval.lo() && w.interval.hi() <= a.hi()
        })
        .count();
    let chk = r.independent_check.as_ref().expect("recorded");
    let found = format!("{inside} of {}", pack.weights().count());
    assert_eq!((&chk.expected, &chk.observed), (&found, &found));
    let tol = ToleranceFile::committed().expect("committed tolerances");
    assert_eq!(
        verdict(GateId::G_VV_CGO_03, &c.findings, &tol),
        AuditVerdict::Pass
    );
    log.push(line(&log, &c, "PASS").extra("inside_abridged", json_str(&found)));
    log.finish();
}

#[test]
fn cgo_03_planted_self_signed_ciaaw_record_or_misread_weight_fails() {
    let mut log = Log::new("bd075_13_cgo03_ciaaw_planted.jsonl");
    let honest = read(CIAAW);
    let transcriber = check_ciaaw(&honest)
        .record
        .expect("parsed")
        .transcriber()
        .name()
        .to_owned();
    let c = check_ciaaw(&reseal(&set(&honest, "checker", &json_str(&transcriber))));
    log.push(line(&log, &c, "FAIL"));
    log.finish();
    assert_eq!(
        rules(&c),
        BTreeSet::from([rule::SELF_CHECKED]),
        "{:?}",
        c.findings
    );

    let pack = AtomicWeightTable::pinned().expect("the pinned pack");
    let table = second_table();
    for (symbol, from, to) in [
        // The next column is part of the pattern: iron's abridged weight is 55.845 too.
        ("Fe", "\t55.845\t2\t", "\t55.846\t2\t"),
        ("C", "\t12.0096\t", "\t12.0069\t"),
        ("Yb", "\t0.010\t", "\t0.10\t"),
    ] {
        let row = table
            .lines()
            .find(|l| l.starts_with(&format!("{symbol}\t")))
            .expect("a row");
        assert_eq!(row.matches(from).count(), 1, "{symbol}");
        let misread = table.replace(row, &row.replace(from, to));
        assert_eq!(
            unequal(pack, &second(&misread)),
            BTreeSet::from([symbol.to_owned()])
        );
    }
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

#[path = "support/nulls.rs"]
mod nulls;

/// FW-60.02b: G-VV-CGO-03's null run over 1,024 seeded respellings of the honest record: root keys and each table's
/// keys in another order, `[independent_check]` moved among the `[[source]]` blocks (which keep their order: the
/// content address covers sources in record order), bare or quoted keys, padding, indentation, blank and comment lines,
/// trailing comments, `\uXXXX` escapes and CRLF line ends. `record_digest` is the BLAKE3 of the canonical form of the
/// parsed fields, so every respelling keeps it. The record holds no number to respell. The transcribed TSV admits no
/// variant: `fixture_digest` pins its bytes, so a respelled table is a different fixture by contract.
///
/// A false alarm is a respelling whose check differs from the committed record's (pass, subject, parsed record,
/// findings) or whose gate verdict is not Pass. The planted checks depend on format: a content address taken over the
/// record's bytes (its §56.0 digest), and a positional one that reads each field at its committed position. Both must
/// alarm on the same variants.
#[test]
fn fw60_02b_cgo_03_null_variants_over_the_respelled_record() {
    use fchem_vv::gauntlet::toml::{self, Document, Value};
    const VARIANTS: u64 = 1_024;
    let seed = support::master_seed(600_243);
    let table = table();
    let tol = ToleranceFile::committed().expect("committed tolerances");
    let honest = read(HONEST);
    let doc = toml::parse(&honest).expect("the committed record parses");
    let want = check_record(HONEST, &honest, Some(&table));
    assert!(want.is_ok(), "{:?}", want.findings);
    let view = |c: &RecordCheck| {
        (
            c.is_ok(),
            c.subject.clone(),
            c.record.clone(),
            c.findings.clone(),
        )
    };
    let positional = |d: &Document| -> Vec<Value> {
        d.root
            .iter()
            .chain(d.tables.iter().flat_map(|t| t.entries.iter()))
            .map(|(_, v)| v.clone())
            .collect()
    };
    let opts = nulls::TomlOpts {
        tables: nulls::Tables::ArraysKeepOrder,
        int_as_float: &[],
    };
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut planted_digest, mut planted_order, mut check_moved) = (0usize, 0usize, 0usize);
    for i in 0..VARIANTS {
        let mut rng = support::Rng::new(support::case_seed(seed, i));
        let text = nulls::toml_variant(&doc, &mut rng, &opts);
        variants += 1;
        let c = check_record(HONEST, &text, Some(&table));
        if view(&c) != view(&want)
            || verdict(GateId::G_VV_CGO_03, &c.findings, &tol) != AuditVerdict::Pass
        {
            false_alarms += 1;
            if first.len() < 5 {
                first.push(format!("case {i}: {:?}\n{text}", c.findings));
            }
        }
        planted_digest += usize::from(c.digest != want.digest);
        let parsed = toml::parse(&text);
        planted_order += usize::from(parsed.as_ref().map(positional) != Ok(positional(&doc)));
        check_moved += usize::from(parsed.is_ok_and(|d| {
            d.tables
                .last()
                .is_none_or(|t| t.path != ["independent_check"])
        }));
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CGO-03\"],\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_digest_alarms\":{planted_digest},\
         \"planted_order_alarms\":{planted_order},\"independent_check_moved\":{check_moved},\
         \"tsv_variants\":0}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(
        planted_digest > 0 && planted_order > 0 && check_moved > 0,
        "a planted check raised no alarm, or no table moved"
    );
}
