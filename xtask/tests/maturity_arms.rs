//! DR-X2-10 and ADR-017 gate arms for `cargo xtask check-maturity` (BD-024.04), both ways, then the real repository.
//!
//! | Arm | Planted defect (must fail) | Honest control (must pass) |
//! |---|---|---|
//! | Level | "L3-RANK"; "L4-COUPON" | L1–L5 verbatim |
//! | Notation | An M-phase written as a month (TOML, JSON, JSON lines, TSV, Markdown column and `Field | Value` row) | "month n" and "week n", phases in prose and phase columns |
//!
//! The real-repository run must report exactly the recorded OPEN findings, each against its owner: a new finding
//! fails here, and so does fixing a listed one until its row is removed. One line per arm and direction, stage
//! `check-maturity/<arm>/<planted|honest>`; an uncaught plant prints "plant not detected" and fails.
//!
//! What green does NOT prove: that a capability's level is earned, or anything about time fields outside the four
//! scoped trees or prose.

mod lint_support;

use std::path::Path;
use std::time::Instant;

use lint_support::{cli, finding_lines, fixture, keep, log_file_lines, repo_root, tmp};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;
use xtask::json::format_json_string as jstr;

/// Real-repository findings at this revision, each OPEN against its owner: `(finding prefix, owner)`.
// Empty: docs/delivery/SINGLE_ISA_BRANCH.md:41's "M0 exit" date (the only finding at introduction) now reads
// "month 2 (M0 exit ...)". Any new finding fails this test.
const OPEN_FINDINGS: &[(&str, &str)] = &[];

fn run(args: &[&str], tag: &str) -> (i32, Vec<String>, Vec<String>, String) {
    let log = tmp().join(format!("maturity-{tag}-{}.jsonl", std::process::id()));
    let mut full: Vec<&str> = vec!["check-maturity"];
    full.extend_from_slice(args);
    let log_s = log.to_str().expect("utf-8").to_owned();
    full.extend_from_slice(&["--log", &log_s]);
    let (code, out, err) = cli(&full);
    println!("{tag}: exit {code}\n{out}{err}");
    let text = format!("{out}{err}");
    (code, finding_lines(&text), log_file_lines(&log), text)
}

fn arm_line(
    arm: &str,
    dir: &str,
    inputs: &[(&str, &Path)],
    code: i32,
    findings: &[String],
    started: Instant,
) -> String {
    let want_fail = dir == "planted";
    let mut l = RunLine::check("BD-024.04", format!("check-maturity/{arm}/{dir}"), started);
    for (n, p) in inputs {
        l = l.input(n, digest(std::fs::read(p).unwrap_or_default().as_slice()));
    }
    l.outcome(if (code != 0) == want_fail {
        "PASS"
    } else {
        "FAIL"
    })
    .extra("exit", code.to_string())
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
    .expect("arm line")
}

#[test]
fn level_arm_rank_strings_fail_l1_to_l5_pass() {
    let mut lines = Vec::new();
    for (file, dir, level) in [
        ("l3_rank.json", "planted", Some("L3-RANK")),
        ("l4_coupon.json", "planted", Some("L4-COUPON")),
        ("honest.json", "honest", None),
    ] {
        let started = Instant::now();
        let reg = fixture(&format!("maturity/level/{file}"));
        let (code, f, cli_lines, text) = run(
            &[
                "--root",
                repo_root().to_str().expect("utf-8"),
                "--rules",
                "level",
                "--registry",
                reg.to_str().expect("utf-8"),
            ],
            file,
        );
        lines.extend(cli_lines);
        lines.push(arm_line("level", dir, &[(file, &reg)], code, &f, started));
        match level {
            Some(l) => {
                assert!(code == 1, "plant not detected: level {l} passed\n{text}");
                assert_eq!(f.len(), 1, "{f:?}");
                assert!(
                    f[0].starts_with("[maturity/rank-level]")
                        && f[0].contains("capability `fixture.gamma`")
                        && f[0].contains(&format!("level `{l}`"))
                        && f[0].contains("DR-X2-10"),
                    "the rule is named with the entry id and level: {f:?}"
                );
            }
            None => assert_eq!(code, 0, "L1–L5 verbatim must pass\n{text}"),
        }
    }
    readme_maturity_words();
    keep("bd024_04_level_arm.jsonl", &lines);
}

fn readme_maturity_words() {
    use xtask::check_maturity::level::{REGISTRY_PATH, SCHEMA_DOC_PATH};

    let repo = repo_root();
    let registry = repo.join(REGISTRY_PATH);
    let schema = repo.join(SCHEMA_DOC_PATH);
    let readme = std::fs::read_to_string(repo.join("README.md")).expect("read the real README");
    let mut lines = Vec::new();
    for (tag, word) in [
        ("readme-l3", "L3-RANK"),
        ("readme-l4", "L4-COUPON"),
        ("readme", ""),
    ] {
        let started = Instant::now();
        let root = lint_support::scratch(tag);
        let copy = if word.is_empty() {
            readme.clone()
        } else {
            format!("{readme}\nThe film reached {word}.\n")
        };
        std::fs::write(root.join("README.md"), &copy).expect("scratch README");
        let (code, findings, log, text) = run(
            &[
                "--root",
                root.to_str().expect("utf-8"),
                "--rules",
                "level",
                "--registry",
                registry.to_str().expect("utf-8"),
                "--schema-doc",
                schema.to_str().expect("utf-8"),
            ],
            tag,
        );
        let hash = digest(copy.as_bytes());
        let result = log
            .iter()
            .find(|s| s.contains("\"stage\":\"delivery/readme\""))
            .expect("README result");
        assert!(
            result.contains(&hash) && result.contains("\"crate\":null"),
            "{result}"
        );
        let (case, want) = if word.is_empty() {
            ("honest", 0)
        } else {
            ("planted", 1)
        };
        let stage = format!("delivery/readme/maturity-word/{case}");
        assert_eq!(code, want, "{stage} README.md {hash}\n{text}");
        if want == 1 {
            assert_eq!(findings.len(), 1, "{findings:?}");
            assert!(findings[0].starts_with("[maturity/rank-level] README.md:"));
            assert!(findings[0].contains(word));
        }
        lines.push(result.clone());
        lines.push(
            RunLine::delivery("BD-074.05", stage, started)
                .input("README.md", hash)
                .extra("exit_code", code.to_string())
                .render()
                .expect("valid §56.0 line"),
        );
    }
    keep("bd074_05_readme.jsonl", &lines);
}

#[test]
fn notation_arm_m_phase_as_month_fails_month_and_week_pass() {
    let mut lines = Vec::new();
    let planted = fixture("maturity/notation/planted");
    let started = Instant::now();
    let (code, f, cli_lines, text) = run(
        &[
            "--root",
            planted.to_str().expect("utf-8"),
            "--rules",
            "notation",
        ],
        "notation-planted",
    );
    lines.extend(cli_lines);
    lines.push(arm_line(
        "notation",
        "planted",
        &[(
            "planted/docs/delivery/PACKET.md",
            &planted.join("docs/delivery/PACKET.md"),
        )],
        code,
        &f,
        started,
    ));
    assert!(
        code == 1,
        "plant not detected: an M-phase written as a month passed\n{text}"
    );
    let want = [
        "[notation/m-phase-as-time] data/journeys/fixture-journey/events.json:3: field `due` token `M4`",
        "[notation/m-phase-as-time] data/journeys/fixture-journey/register.tsv:3: field `due` token `M1`",
        "[notation/m-phase-as-time] data/journeys/fixture-journey/transcript.jsonl:2: field `deadline` token `M12`",
        "[notation/m-phase-as-time] docs/delivery/PACKET.md:11: field `date` token `M0`",
        "[notation/m-phase-as-time] registries/plan_rows.toml:5: field `row.deadline` token `M2`",
        "[notation/phase-month-mismatch] docs/delivery/PACKET.md:5: field `Deadline` token `M3`",
    ];
    assert_eq!(f.len(), want.len(), "{f:?}");
    for (got, w) in f.iter().zip(want) {
        assert!(got.starts_with(w), "expected {w}\n got {got}");
    }
    let honest = fixture("maturity/notation/honest");
    let started = Instant::now();
    let (code, f, cli_lines, text) = run(
        &[
            "--root",
            honest.to_str().expect("utf-8"),
            "--rules",
            "notation",
        ],
        "notation-honest",
    );
    lines.extend(cli_lines);
    lines.push(arm_line(
        "notation",
        "honest",
        &[(
            "honest/docs/delivery/PACKET.md",
            &honest.join("docs/delivery/PACKET.md"),
        )],
        code,
        &f,
        started,
    ));
    assert_eq!(
        code, 0,
        "\"month n\", \"week n\" and phases in prose must pass\n{text}"
    );
    assert!(
        text.contains("1 not scanned"),
        "the .req task file is listed as not scanned: {text}"
    );
    keep("bd024_04_notation_arm.jsonl", &lines);
}

#[test]
fn real_repository_findings_are_exactly_the_recorded_open_list() {
    let started = Instant::now();
    let repo = repo_root();
    let (code, found, mut lines, text) = run(&["--root", repo.to_str().expect("utf-8")], "real");
    for (f, owner) in OPEN_FINDINGS {
        println!("OPEN: {f}, owner {owner}");
    }
    assert!(
        !found
            .iter()
            .any(|f| f.starts_with("[notation/unreadable]") || f.starts_with("[maturity/")),
        "every in-scope file is read and the registry is clean: {found:?}"
    );
    let unexplained: Vec<&String> = found
        .iter()
        .filter(|f| !OPEN_FINDINGS.iter().any(|(p, _)| f.starts_with(p)))
        .collect();
    let fixed: Vec<&str> = OPEN_FINDINGS
        .iter()
        .filter(|(p, _)| !found.iter().any(|f| f.starts_with(p)))
        .map(|(p, _)| *p)
        .collect();
    assert!(
        unexplained.is_empty(),
        "real-repository findings not on the OPEN list: {unexplained:?}"
    );
    assert!(
        fixed.is_empty(),
        "listed OPEN findings no longer reported (remove their rows): {fixed:?}"
    );
    assert_eq!(found.len(), OPEN_FINDINGS.len());
    assert_eq!(
        code,
        i32::from(!OPEN_FINDINGS.is_empty()),
        "exit code follows the findings"
    );
    assert!(
        text.contains("PASS level registries/capability-maturity.json")
            && text.contains("PASS schema")
    );
    lines.push(
        RunLine::check(
            "BD-024.04",
            "check-maturity/real-repository/honest",
            started,
        )
        .input("stdout_stderr", digest(text.as_bytes()))
        .outcome(if code == 0 { "PASS" } else { "FAIL" })
        .extra(
            "open_findings",
            format!(
                "[{}]",
                OPEN_FINDINGS
                    .iter()
                    .map(|(f, o)| jstr(&format!("{f} -> {o}")))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        )
        .render()
        .expect("summary line"),
    );
    keep("bd024_04_real_repository.jsonl", &lines);
}
