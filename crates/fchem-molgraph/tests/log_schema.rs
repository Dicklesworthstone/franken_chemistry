//! The crate's §56.0 JSON-lines emitter (tests/support) against docs/delivery/LOG_SCHEMA.md
//! (BD-018.06): honest lines from every helper conform, and each planted break of a rule is
//! reported. Green proves the emitter's typed fields follow the schema's rules for the
//! fields it writes; it does NOT prove `cargo xtask check-log` accepts a written log (that
//! validator reads a file, and the logs are written on the rch worker), and it is not
//! that validator.

mod support;

use std::time::{Instant, SystemTime, UNIX_EPOCH};
use support::{Input, LogLine, input_digest, rfc3339_utc};

const REV: &str = "0123456789abcdef0123456789abcdef01234567";

fn line<'a>(journey: Option<&'a str>, outcome: &'a str, refusal: Option<&'a str>) -> LogLine<'a> {
    LogLine {
        bead: "BD-036.16",
        journey,
        stage: "identity".to_owned(),
        inputs: vec![
            ("seed".to_owned(), Input::Seed(7)),
            ("fixture".to_owned(), input_digest("OCCCCO")),
        ],
        extra: vec![("smiles".to_owned(), "\"OCCCCO\"".to_owned())],
        outcome,
        refusal,
        git_rev: REV.to_owned(),
        ts: 1_796_071_024,
        elapsed_ms: 3,
    }
}

#[test]
fn rfc3339_timestamps_match_known_dates() {
    for (secs, text) in [
        (0, "1970-01-01T00:00:00Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
        (1_796_071_024, "2026-11-30T20:37:04Z"),
        (4_107_542_399, "2100-02-28T23:59:59Z"),
        (4_107_542_400, "2100-03-01T00:00:00Z"),
    ] {
        assert_eq!(rfc3339_utc(secs), text, "{secs}");
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    assert!(rfc3339_utc(now).starts_with("20"));
}

#[test]
fn honest_lines_conform_and_render_every_required_field() {
    for (journey, outcome, refusal) in [
        (Some("J-B-01"), "Evaluated", None),
        (Some("J-B-01"), "Refused", Some("FCHEM-IO-SMILES-SYNTAX")),
        (Some("J-B-01"), "Failed", None),
        (None, "PASS", None),
        (None, "PASS", Some("FCHEM-IO-SMILES-VALENCE")),
        (None, "FAIL", None),
    ] {
        let line = line(journey, outcome, refusal);
        assert_eq!(line.violations(), Vec::<String>::new(), "{outcome}");
        let text = line.render();
        for field in [
            "\"ts\":\"2026-11-30T20:37:04Z\"",
            "\"run\":",
            "\"bead\":\"BD-036.16\"",
            "\"journey\":",
            "\"stage\":\"identity\"",
            "\"crate\":\"fchem-molgraph\"",
            "\"git_rev\":\"0123456789abcdef0123456789abcdef01234567\"",
            "\"inputs\":{\"seed\":7,\"fixture\":\"b3:",
            "\"outcome\":",
            "\"refusal\":",
            "\"colour\":null",
            "\"grants\":[]",
            "\"policy\":null",
            "\"budget\":{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}",
            "\"elapsed_ms\":3",
            "\"smiles\":\"OCCCCO\"",
        ] {
            assert_eq!(text.matches(field).count(), 1, "{field} in {text}");
        }
        assert!(text.starts_with('{') && text.ends_with('}') && !text.contains('\n'));
    }
}

#[test]
fn planted_schema_breaks_are_reported() {
    let cases: Vec<(&str, LogLine)> = vec![
        (
            "journey line with a check outcome",
            line(Some("J-B-01"), "PASS", None),
        ),
        (
            "check line with a stage outcome",
            line(None, "Evaluated", None),
        ),
        (
            "Refused without a code",
            line(Some("J-B-01"), "Refused", None),
        ),
        (
            "Evaluated with a code",
            line(Some("J-B-01"), "Evaluated", Some("FCHEM-IO-SMILES-SYNTAX")),
        ),
        (
            "numeric refusal code",
            line(None, "FAIL", Some("FCHEM-REF-001")),
        ),
        ("unlisted outcome", line(None, "OK", None)),
        (
            "bead without BD-",
            LogLine {
                bead: "036.16",
                ..line(None, "PASS", None)
            },
        ),
        (
            "bead with three parts",
            LogLine {
                bead: "BD-036.16.1",
                ..line(None, "PASS", None)
            },
        ),
        (
            "empty stage",
            LogLine {
                stage: String::new(),
                ..line(None, "PASS", None)
            },
        ),
        (
            "unrecorded git_rev",
            LogLine {
                git_rev: "unrecorded".to_owned(),
                ..line(None, "PASS", None)
            },
        ),
        (
            "39-hex git_rev",
            LogLine {
                git_rev: REV[..39].to_owned(),
                ..line(None, "PASS", None)
            },
        ),
        (
            "digest that is not 64 hex",
            LogLine {
                inputs: vec![("fixture".to_owned(), Input::Digest("abc".to_owned()))],
                ..line(None, "PASS", None)
            },
        ),
        (
            "seed under another key",
            LogLine {
                inputs: vec![("cases".to_owned(), Input::Seed(3))],
                ..line(None, "PASS", None)
            },
        ),
        (
            "no inputs",
            LogLine {
                inputs: Vec::new(),
                ..line(None, "PASS", None)
            },
        ),
        (
            "extra field shadowing a required one",
            LogLine {
                extra: vec![("outcome".to_owned(), "\"PASS\"".to_owned())],
                ..line(None, "PASS", None)
            },
        ),
    ];
    for (what, planted) in cases {
        assert!(!planted.violations().is_empty(), "not reported: {what}");
    }
}

#[test]
fn log_helpers_emit_conformant_lines() {
    // The helpers assert every rule but git_rev before keeping a line; reaching the end
    // proves they accepted these lines.
    let started = Instant::now();
    let mut log = support::Log::new("log_schema_helpers.jsonl", "BD-036.09");
    log.fixture("log-schema/fixture", "C", true, None, started);
    log.fixture(
        "log-schema/refusal",
        "C(",
        true,
        Some("FCHEM-IO-SMILES-SYNTAX"),
        started,
    );
    log.property("log-schema/property", 11, 5, false, started);
    log.emit();
}

#[test]
#[should_panic(expected = "breaks docs/delivery/LOG_SCHEMA.md")]
fn log_helpers_refuse_a_planted_bad_line() {
    let mut log = support::Log::new("log_schema_planted.jsonl", "BD-036.09").journey("J-B-01");
    // A journey line may not carry a non-journey verdict.
    log.fixture("identity", "C", true, None, Instant::now());
}
