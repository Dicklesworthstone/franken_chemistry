//! BD-139.03: DUR4 roster enrollment horizon (`month 36 - H`) and `FCHEM-DUR-OUT-OF-HORIZON` logging.

use xtask::check_durability_horizon::{
    EntryDecision, REFUSAL_OUT_OF_HORIZON, RosterEntry, evaluate_horizon, parse_roster_toml,
    render_log_lines,
};
use xtask::journey::b3::digest;
use xtask::journey::log::validate_log_line;

#[test]
fn bd_139_03_boundary_h36_and_full_56_0_logging() {
    let raw = r#"
horizon_months = 24

[[entry]]
id = "lot-a"
on_test_month = 0

[[entry]]
id = "lot-b-boundary"
on_test_month = 12

[[entry]]
id = "lot-c-late"
on_test_month = 13
"#;
    let (h, entries) = parse_roster_toml(raw).unwrap();
    let v = evaluate_horizon(h, &entries).unwrap();
    assert_eq!(v.deadline_month, 12);
    assert_eq!(v.denominator_count, 2);
    assert_eq!(v.refused_count, 1);
    assert_eq!(v.durability_claim, "none");
    assert_eq!(v.entries[0].decision, EntryDecision::Accepted);
    assert_eq!(v.entries[1].decision, EntryDecision::Accepted);
    assert_eq!(v.entries[2].decision, EntryDecision::RefusedOutOfHorizon);
    assert_eq!(v.entries[2].refusal, Some(REFUSAL_OUT_OF_HORIZON));

    // H = 36 allows month 0 only.
    let h36 = evaluate_horizon(
        36,
        &[
            RosterEntry {
                id: "m0".into(),
                on_test_month: 0,
            },
            RosterEntry {
                id: "m1".into(),
                on_test_month: 1,
            },
        ],
    )
    .unwrap();
    assert_eq!(h36.denominator_count, 1);
    assert_eq!(h36.refused_count, 1);

    // Every emitted JSON-lines object passes the §56.0 schema check (`journey = null`, `bead = "BD-139.03"`).
    let lines = render_log_lines("fixture-h24", &digest(raw.as_bytes()), &v).unwrap();
    assert_eq!(lines.len(), entries.len());
    for (idx, line) in lines.iter().enumerate() {
        let findings: Vec<_> = validate_log_line(idx + 1, line)
            .into_iter()
            .filter(|f| f.field != "git_rev")
            .collect();
        assert!(
            findings.is_empty(),
            "line {} failed §56.0 schema validation: {findings:?}\nline={line}",
            idx + 1
        );
        assert!(line.contains("\"bead\":\"BD-139.03\""), "{line}");
        assert!(line.contains("\"journey\":null"), "{line}");
        assert!(line.contains("\"durability_claim\":\"none\""), "{line}");
    }
    assert!(lines[2].contains(REFUSAL_OUT_OF_HORIZON), "{}", lines[2]);
}

#[test]
fn bd_139_04_late_roster_planted_and_on_time_roster_honest_arms_with_any_h() {
    use std::path::PathBuf;
    use std::time::Instant;
    use xtask::journey::run_log::RunLine;

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let late_raw =
        std::fs::read_to_string(root.join("docs/delivery/BD-139.04/late_roster.toml")).unwrap();
    let ok_raw =
        std::fs::read_to_string(root.join("docs/delivery/BD-139.04/on_time_roster.toml")).unwrap();

    let (h_late, late_entries) = parse_roster_toml(&late_raw).unwrap();
    let late_v = evaluate_horizon(h_late, &late_entries).unwrap();
    assert!(
        late_v.refused_count == 1 && late_v.denominator_count == 0,
        "planted defect not detected (CGR-06): fixture=late-roster H={h_late} deadline={} on_test={} expected=RefusedOutOfHorizon excluded actual={late_v:?}",
        late_v.deadline_month,
        late_entries[0].on_test_month
    );
    assert_eq!(late_v.entries[0].refusal, Some(REFUSAL_OUT_OF_HORIZON));

    let (h_ok, ok_entries) = parse_roster_toml(&ok_raw).unwrap();
    let ok_v = evaluate_horizon(h_ok, &ok_entries).unwrap();
    assert!(
        ok_v.is_ok() && ok_v.denominator_count == 1,
        "honest arm failed: fixture=on-time-roster H={h_ok} deadline={} on_test={} expected=Accepted counted actual={ok_v:?}",
        ok_v.deadline_month,
        ok_entries[0].on_test_month
    );

    // Any-H property (0..=35: post-deadline month exists inside 0..=36; H=36 tests m=1 vs m=0):
    for h in 0..=36 {
        let dl = 36 - h;
        let planted = evaluate_horizon(
            h,
            &[RosterEntry {
                id: "late".into(),
                on_test_month: dl + 1,
            }],
        )
        .unwrap();
        assert!(
            planted.refused_count == 1 && planted.denominator_count == 0,
            "planted defect not detected (CGR-06): H={h} deadline={dl} on_test={} verdict={planted:?}",
            dl + 1
        );
        let honest = evaluate_horizon(
            h,
            &[RosterEntry {
                id: "on-time".into(),
                on_test_month: dl,
            }],
        )
        .unwrap();
        assert_eq!(honest.denominator_count, 1, "H={h} honest={honest:?}");
    }

    // Validate §56.0 arm log lines (`bead = "BD-139.04"`, `journey = null`).
    for (stage, raw, expected_refusal, outcome) in [
        (
            "late-roster",
            &late_raw,
            Some(REFUSAL_OUT_OF_HORIZON),
            "PASS",
        ),
        ("on-time-roster", &ok_raw, None, "PASS"),
    ] {
        let line = RunLine::check("BD-139.04", stage, Instant::now())
            .input(stage, digest(raw.as_bytes()))
            .outcome(outcome)
            .refusal(expected_refusal)
            .render()
            .unwrap();
        let findings: Vec<_> = validate_log_line(1, &line)
            .into_iter()
            .filter(|f| f.field != "git_rev")
            .collect();
        assert!(findings.is_empty(), "invalid BD-139.04 line: {findings:?}");
        assert!(line.contains("\"bead\":\"BD-139.04\""), "{line}");
        assert!(line.contains("\"journey\":null"), "{line}");
    }
}
