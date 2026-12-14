//! BD-043.03: record check of the closed `chemreg` phase/morphology vocabulary (`data/chemreg/phase_vocabulary.toml`).
//!
//! Green proves: the committed file parses under the strict reader, holds exactly the reviewed entries (the four
//! §30.3 examples with definitions, and no entry without a review record), and every planted defect (an unreviewed
//! entry, a missing example, a duplicate tag, a non-example claiming the plan origin, a malformed tag) fails the check,
//! while a fully reviewed extension passes. Green does NOT prove the definitions are chemically complete; review does.

mod support;

use fchem_registry::state::{EntryOrigin, PLAN_EXAMPLES, PhaseVocabulary, VOCABULARY_TEXT};
use std::time::Instant;
use support::{LogLine, b3};

const BEAD: &str = "BD-043.03";

#[test]
fn chemreg_vocabulary_record_check_passes_on_the_committed_file() {
    let started = Instant::now();
    let vocabulary = PhaseVocabulary::check(VOCABULARY_TEXT).unwrap_or_else(|f| panic!("{f}"));
    assert_eq!(PhaseVocabulary::committed().ok(), Some(&vocabulary));
    let mut lines = Vec::new();
    let mut count = 0;
    for entry in vocabulary.entries() {
        count += 1;
        assert!(
            !entry.definition.trim().is_empty(),
            "{}: missing definition",
            entry.tag
        );
        match &entry.origin {
            EntryOrigin::Plan => {
                assert!(PLAN_EXAMPLES.contains(&entry.tag.as_str()), "{}", entry.tag)
            }
            EntryOrigin::Reviewed { reviewed_by, .. } => assert!(!reviewed_by.is_empty()),
        }
        lines.push(
            LogLine::check(BEAD, "chemreg-vocabulary", started)
                .input("vocabulary", b3(VOCABULARY_TEXT.as_bytes()))
                .extra("tag", support::json_str(&entry.tag))
                .extra("line", entry.line.to_string())
                .render(),
        );
    }
    for example in PLAN_EXAMPLES {
        assert!(
            vocabulary.contains(example),
            "§30.3 example {example} missing"
        );
    }
    assert_eq!(
        count, 4,
        "M0 holds exactly the four §30.3 examples; any other entry needs review first"
    );
    support::emit("bd-043-03-chemreg-vocabulary.jsonl", &lines);
}

fn with_extra_entry(entry: &str) -> String {
    format!("{VOCABULARY_TEXT}\n{entry}\n")
}

#[test]
fn review_requires_a_calendar_date_and_plain_toml() {
    let extension = |date: &str| {
        with_extra_entry(&format!(
            "[[entry]]\ntag = \"glassy-film\"\ndefinition = \"A glassy film.\"\n\
             reviewed_by = \"reviewer\"\nreview_date\t=\t\"{date}\"\nreview_reason = \"new state\""
        ))
    };
    for date in ["2000-02-29", "2024-02-29", "2026-04-30", "2026-12-31"] {
        let text = extension(date).replace('\n', "\r\n");
        assert!(PhaseVocabulary::check(&text).is_ok(), "{date}");
    }
    for date in [
        "1900-02-29",
        "2100-02-29",
        "2026-02-29",
        "2024-02-30",
        "2026-04-31",
        "2026-00-01",
        "2026-13-01",
        "2026-01-00",
        "2026-+1-01",
        "2026-01-é",
    ] {
        let fault = PhaseVocabulary::check(&extension(date)).expect_err(date);
        assert!(fault.detail.contains("review_date"), "{fault}");
    }
    let text = extension("2026-12-01");
    for invalid in ["new\0state", "new\rstate", "new\u{7f}state"] {
        assert!(PhaseVocabulary::check(&text.replace("new state", invalid)).is_err());
    }
    assert!(PhaseVocabulary::check(&text.replace("review_date\t", "review_date\u{a0}")).is_err());
}

#[test]
fn chemreg_vocabulary_planted_defects_fail_and_a_reviewed_extension_passes() {
    let started = Instant::now();
    let planted = [
        (
            "unreviewed entry",
            with_extra_entry("[[entry]]\ntag = \"glassy-film\"\ndefinition = \"A glassy film.\""),
            "without a review record",
        ),
        (
            "partial review",
            with_extra_entry(
                "[[entry]]\ntag = \"glassy-film\"\ndefinition = \"A glassy film.\"\nreviewed_by = \"someone\"",
            ),
            "without a review record",
        ),
        (
            "non-example claiming the plan origin",
            with_extra_entry(
                "[[entry]]\ntag = \"glassy-film\"\ndefinition = \"A glassy film.\"\norigin = \"plan-30.3\"",
            ),
            "is not a §30.3 example",
        ),
        (
            "duplicate tag",
            with_extra_entry(
                "[[entry]]\ntag = \"unstated\"\ndefinition = \"Again.\"\norigin = \"plan-30.3\"",
            ),
            "repeats the entry",
        ),
        (
            "missing example",
            VOCABULARY_TEXT
                .split("\n\n")
                .filter(|block| !block.contains("tag = \"cured-network\""))
                .collect::<Vec<_>>()
                .join("\n\n"),
            "is missing",
        ),
        (
            "malformed tag",
            with_extra_entry(
                "[[entry]]\ntag = \"Glassy Film\"\ndefinition = \"x\"\nreviewed_by = \"a\"\nreview_date = \"2026-12-01\"\nreview_reason = \"r\"",
            ),
            "is not 1-64 bytes",
        ),
        (
            "bad review date",
            with_extra_entry(
                "[[entry]]\ntag = \"glassy-film\"\ndefinition = \"x\"\nreviewed_by = \"a\"\nreview_date = \"1 Dec 2026\"\nreview_reason = \"r\"",
            ),
            "is not YYYY-MM-DD",
        ),
    ];
    let mut lines = Vec::new();
    for (name, text, expect) in &planted {
        let fault = PhaseVocabulary::check(text).expect_err(name);
        assert!(
            fault.detail.contains(expect),
            "{name}: fault {fault} does not name {expect:?}"
        );
        lines.push(
            LogLine::check(
                BEAD,
                format!("chemreg-vocabulary/planted/{}", name.replace(' ', "-")),
                started,
            )
            .input("vocabulary", b3(text.as_bytes()))
            .extra("fault", support::json_str(&fault.to_string()))
            .render(),
        );
    }
    let reviewed = with_extra_entry(
        "[[entry]]\ntag = \"glassy-film\"\ndefinition = \"A glassy amorphous film.\"\nreviewed_by = \"chemreg-review\"\nreview_date = \"2026-12-01\"\nreview_reason = \"honest control\"",
    );
    let extended = PhaseVocabulary::check(&reviewed).expect("a reviewed extension passes");
    assert!(extended.contains("glassy-film"));
    // A checked text still mints no tag: only the committed file does.
    assert!(fchem_registry::PhaseTag::parse("glassy-film").is_err());
    support::emit("bd-043-03-chemreg-vocabulary-planted.jsonl", &lines);
}
