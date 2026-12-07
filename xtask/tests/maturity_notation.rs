//! The ADR-014/ADR-017 notation lint (BD-024.03; plan §0.1 rule 3, §52.2 RISK-13, §54.14).
//!
//! Unit cases: "month 2" and "week 1" accepted in a time field; "M2" in a time field rejected; "at M2" in prose
//! accepted; a phase written beside a month outside its ADR-017 range rejected; and the same rules through each file
//! format the lint reads (TOML, JSON, JSON lines, Markdown columns and `Field | Value` rows, TSV), with the file,
//! line, field and token of every hit. One line per case, stage `check-maturity/notation/<case>`.
//!
//! What green does NOT prove: that every time field is written as "month n" or "week n" (only `M<n>` misuse is
//! detected), or anything about time fields outside the four scoped trees.

mod lint_support;

use std::time::Instant;

use lint_support::keep;
use xtask::check_maturity::Rule;
use xtask::check_maturity::notation::{PHASES, check_time_value, scan_file};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;
use xtask::json::format_json_string as jstr;

fn line(case: &str, input: &str, ok: bool, hits: &[String], started: Instant) -> String {
    RunLine::check(
        "BD-024.03",
        format!("check-maturity/notation/{case}"),
        started,
    )
    .input(case, digest(input.as_bytes()))
    .outcome(if ok { "PASS" } else { "FAIL" })
    .extra(
        "hits",
        format!(
            "[{}]",
            hits.iter().map(|h| jstr(h)).collect::<Vec<_>>().join(",")
        ),
    )
    .render()
    .expect("line")
}

#[test]
fn bd024_03_time_field_values() {
    assert_eq!(
        PHASES,
        [
            (0, 2),
            (2, 6),
            (6, 12),
            (12, 18),
            (18, 24),
            (24, 30),
            (30, 36)
        ],
        "ADR-017's table"
    );
    let mut lines = Vec::new();
    for (case, value, want) in [
        ("month-2", "month 2", vec![]),
        ("week-1", "week 1", vec![]),
        ("m2-in-time-field", "M2", vec![Rule::MPhaseAsTime]),
        (
            "m2-with-month-2",
            "M2 (month 2)",
            vec![Rule::PhaseMonthMismatch],
        ),
        ("month-4-m1", "Month 4 (M1)", vec![]),
        (
            "month-6-before-m2-work",
            "Filed week 1; answer by month 6, before the M2 coating-kinetics work",
            vec![],
        ),
        (
            "m0-exit-no-month",
            "M0 exit, at the decision point",
            vec![Rule::MPhaseAsTime],
        ),
        ("month-2-m0-exit", "month 2 (M0 exit)", vec![]),
        ("m12-for-month-12", "M12", vec![Rule::MPhaseAsTime]),
        (
            "m9-beside-month-9",
            "M9, month 9",
            vec![Rule::PhaseMonthMismatch],
        ),
        ("calendar-date-with-phase", "2027-01-15 (M3)", vec![]),
        (
            "ids-are-not-phases",
            "Month 2 (G-WEDGE-00); MR47; SRM-QM",
            vec![],
        ),
        (
            "two-phases-one-outside",
            "month 3 for M1, M4",
            vec![Rule::PhaseMonthMismatch],
        ),
    ] {
        let started = Instant::now();
        let hits = check_time_value("deadline", value);
        let got: Vec<Rule> = hits.iter().map(|h| h.rule).collect();
        let shown: Vec<String> = hits
            .iter()
            .map(|h| format!("{}: {}", h.token, h.detail))
            .collect();
        for s in &shown {
            println!("{case}: {s}");
        }
        lines.push(line(case, value, hits.is_empty(), &shown, started));
        assert_eq!(got, want, "{case}: {value:?}");
    }
    keep("bd024_03_values.jsonl", &lines);
}

/// `(case, file name, text, expected (rule, line, field) hits, time fields read)`.
type FormatCase = (
    &'static str,
    &'static str,
    &'static str,
    Vec<(Rule, usize, &'static str)>,
    usize,
);

#[test]
fn bd024_03_formats_fields_and_prose() {
    let mut lines = Vec::new();
    let cases: Vec<FormatCase> = vec![
        (
            "toml-deadline-m2",
            "registries/rows.toml",
            "# prose: the row is due at M2\n[[row]]\nid = \"M2\"\nphase = \"M2\"\nlatest_close_month = 12\n\
             deadline = \"M2\"\n",
            vec![(Rule::MPhaseAsTime, 6, "row.deadline")],
            2,
        ),
        (
            "toml-honest",
            "registries/rows.toml",
            "[[row]]\nid = \"M1\"\ndue = \"week 4\"\nnote = \"at M2\"\n[window]\nmonths = \"months 6–12 (M2)\"\n",
            vec![],
            2,
        ),
        (
            "toml-nested-under-time-key",
            "data/journeys/x/journey.toml",
            "[deadline]\nwhen = \"M3\"\nwhy = \"ok\"\n",
            vec![(Rule::MPhaseAsTime, 2, "deadline.when")],
            2,
        ),
        (
            "toml-phase-deadline-table-honest",
            "registries/capacity.toml",
            "[[phase_deadline]]\nphase = \"M0\"\nlatest_close_hours = 320\n",
            vec![],
            1,
        ),
        (
            "toml-phase-deadline-table-invalid-phase-planted",
            "registries/capacity.toml",
            "[[phase_deadline]]\nphase = \"M9\"\nlatest_close_hours = 320\n",
            vec![(Rule::PhaseMonthMismatch, 2, "phase_deadline.phase")],
            1,
        ),
        (
            "toml-phase-deadline-table-no-sibling-time-planted",
            "registries/capacity.toml",
            "[[phase_deadline]]\nphase = \"M2\"\n",
            vec![(Rule::MPhaseAsTime, 2, "phase_deadline.phase")],
            1,
        ),
        (
            "toml-phase-deadline-arbitrary-int-sibling-planted",
            "registries/capacity.toml",
            "[deadline]\nid = 1\nphase = \"M2\"\n",
            vec![(Rule::MPhaseAsTime, 3, "deadline.phase")],
            2,
        ),
        (
            "toml-phase-deadline-prose-phase-planted",
            "registries/capacity.toml",
            "[[phase_deadline]]\nphase = \"by M2\"\nlatest_close_hours = 320\n",
            vec![(Rule::MPhaseAsTime, 2, "phase_deadline.phase")],
            2,
        ),
        (
            "json-due",
            "data/journeys/x/a.json",
            "{\n  \"phase\": \"M2\",\n  \"due\": \"M4\",\n  \"candidate\": \"M1\",\n  \"updatedAt\": \"M1\"\n}\n",
            vec![(Rule::MPhaseAsTime, 3, "due")],
            1,
        ),
        (
            "jsonl-deadline",
            "data/journeys/x/t.jsonl",
            "{\"stage\": \"M1\", \"due\": \"week 1\"}\n{\"deadline\": \"M2\"}\n",
            vec![(Rule::MPhaseAsTime, 2, "deadline")],
            2,
        ),
        (
            "markdown-columns-and-rows",
            "docs/delivery/P.md",
            "At M2 the work starts (prose).\n\n| ID | Deadline | Phase |\n|---|---|---|\n| a | M3 (month 3) | M2 |\n\
             | b | Month 7 (M2) | M2 |\n\n| Field | Value |\n|---|---|\n| date | M0 exit |\n| gate | M2 |\n\n\
             ```\n| Deadline |\n|---|\n| M2 |\n```\n",
            vec![
                (Rule::MPhaseAsTime, 10, "date"),
                (Rule::PhaseMonthMismatch, 5, "Deadline"),
            ],
            3,
        ),
        (
            "markdown-code-span-pipe",
            "docs/delivery/Q.md",
            "| Name | Due |\n|---|---|\n| `a|b` | week 2 |\n| c | M5 |\n",
            vec![(Rule::MPhaseAsTime, 4, "Due")],
            2,
        ),
        (
            "tsv-due-column",
            "data/journeys/x/r.tsv",
            "# comment at M2\nid\tphase\tdue\na\tM2\tmonth 7\nb\tM1\tM1\n",
            vec![(Rule::MPhaseAsTime, 4, "due")],
            2,
        ),
    ];
    for (case, file, text, want, fields) in cases {
        let started = Instant::now();
        let scan = scan_file(file, text).unwrap_or_else(|e| panic!("{case}: {e}"));
        let got: Vec<(Rule, usize, String)> = scan
            .findings
            .iter()
            .map(|f| {
                (
                    f.rule,
                    f.line,
                    f.subject.split('`').nth(1).unwrap_or("").to_owned(),
                )
            })
            .collect();
        let shown: Vec<String> = scan.findings.iter().map(ToString::to_string).collect();
        for s in &shown {
            println!("{case}: {s}");
        }
        lines.push(line(case, text, scan.findings.is_empty(), &shown, started));
        let want: Vec<(Rule, usize, String)> = want
            .into_iter()
            .map(|(r, l, f)| (r, l, f.to_owned()))
            .collect();
        assert_eq!(got, want, "{case}");
        assert_eq!(scan.time_fields, fields, "{case}: time fields read");
        for f in &scan.findings {
            assert!(
                f.file == file && f.line > 0 && f.subject.contains("token `M"),
                "a hit names file, line, field and token: {f}"
            );
        }
    }
    for (file, text) in [
        ("registries/bad.toml", "deadline = \n"),
        ("data/journeys/x/bad.json", "{\"due\": "),
        (
            "data/journeys/x/bad.jsonl",
            "{\"due\": \"week 1\"}\nnot json\n",
        ),
        ("data/journeys/x/task.req", "(task)"),
    ] {
        assert!(
            scan_file(file, text).is_err(),
            "an unreadable file is refused, never passed: {file}"
        );
    }
    keep("bd024_03_formats.jsonl", &lines);
}
