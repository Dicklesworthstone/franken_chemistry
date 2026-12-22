#![forbid(unsafe_code)]
//! Verification suite for `BD-140.02` through `BD-140.09` (`KILL-SUB-05` checkpoint records,
//! §54.0 rule 7 three-field triples, and all four planted/honest arms: clock-start `BD-140.06`,
//! no-FrankenSim-format `BD-140.07`, acceptance/silence `BD-140.08`, and late-checkpoint `BD-140.09`).
//!
//! Every planted arm MUST fail (asserting `"planted defect not detected (CGR-06)"` if accepted);
//! every honest control MUST pass. Zero tests are `#[ignore]`d (`CGR-06`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use xtask::journey::b3;
use xtask::registry_toml::{TomlValue, parse_toml};

const EXPECTED_UAS: [&str; 6] = ["UA-01", "UA-05", "UA-06", "UA-09", "UA-10", "UA-11"];
const FRANKENSIM_FORBIDDEN_FAMILIES: [&str; 9] = [
    "material-tsv-v1",
    "interface-tsv-v1",
    "constitutive-v1",
    "species-v2",
    "kinetics-v2",
    "formulation-v1",
    "polymer-v1",
    "fs-matdb-pack",
    "frankensim-matdb-v1",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits directly under workspace root")
        .to_path_buf()
}

fn b3_file(rel: &str) -> String {
    let bytes = std::fs::read(repo_root().join(rel))
        .unwrap_or_else(|e| panic!("failed reading `{rel}`: {e}"));
    format!("b3:{}", b3::hex(&b3::hash(&bytes)))
}

fn parse_ymd(s: &str) -> Option<(u32, u32, u32)> {
    let mut parts = s.split('-');
    let y: u32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some((y, m, d))
}

/// Add two quarters (6 calendar months) to a `YYYY-MM-DD` filing date.
fn plus_two_quarters(filed: &str) -> Option<String> {
    let (y, m, d) = parse_ymd(filed)?;
    let total_months = m - 1 + 6;
    let ny = y + total_months / 12;
    let nm = (total_months % 12) + 1;
    Some(format!("{ny:04}-{nm:02}-{d:02}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum AskEvalKind {
    Accepted { merge_or_acceptance_ref: String },
    Refused { reply_ref: String },
    SilentPastCheckpoint,
    Pending { checkpoint_date: String },
    LedgerUnreadableAtCheckpoint,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Rule7Triple {
    test_disposition: &'static str,
    conclusion: &'static str,
    action: &'static str,
    kill_fired: bool,
}

#[derive(Debug, Clone)]
struct KillSub05Case {
    ua: String,
    filed_date: Option<String>,
    checkpoint_date: Option<String>,
    eval_date: String,
    eval_kind: AskEvalKind,
    claimed_disposition: String,
    claimed_conclusion: String,
    claimed_action: String,
    claimed_kill_fired: bool,
    fallback_pack_id: Option<String>,
    presented_as_frankensim: bool,
    ingested_into_frankensim: bool,
}

/// Derive the canonical §54.0 rule 7 triple for a filed ask under BD-140.01 / BD-140.05 rules.
fn expected_rule7_triple(kind: &AskEvalKind) -> Rule7Triple {
    match kind {
        AskEvalKind::Accepted { .. } => Rule7Triple {
            test_disposition: "CriterionMet",
            conclusion: "Inconclusive",
            action: "Continue",
            kill_fired: false,
        },
        AskEvalKind::Refused { .. } | AskEvalKind::SilentPastCheckpoint => Rule7Triple {
            test_disposition: "CriterionNotMet",
            conclusion: "Inconclusive",
            action: "Stop",
            kill_fired: true,
        },
        AskEvalKind::Pending { .. } => Rule7Triple {
            test_disposition: "Pending",
            conclusion: "Inconclusive",
            action: "Continue",
            kill_fired: false,
        },
        AskEvalKind::LedgerUnreadableAtCheckpoint => Rule7Triple {
            test_disposition: "OperationallyBlocked",
            conclusion: "Inconclusive",
            action: "Stop",
            kill_fired: true,
        },
    }
}

/// Validate a single `KILL-SUB-05` ask evaluation record against BD-140.01 / .05 / .06 / .07 / .08 / .09.
fn validate_kill_sub_05_case(c: &KillSub05Case) -> Result<(), String> {
    // BD-140.06: Clock start — an ask without a BD-012 filing date is a BD-012 defect, NEVER a KILL-SUB-05 event.
    let Some(filed) = c.filed_date.as_deref().filter(|s| !s.trim().is_empty()) else {
        if c.claimed_kill_fired {
            return Err(format!(
                "{}: KILL-SUB-05 fired with no BD-012 filing date (BD-012 defect, not a KILL-SUB-05 event)",
                c.ua
            ));
        }
        return Err(format!(
            "{}: missing BD-012 filing date (BD-012 defect; incomplete record)",
            c.ua
        ));
    };
    let expected_cp = plus_two_quarters(filed)
        .ok_or_else(|| format!("{}: invalid filed_date `{filed}`", c.ua))?;
    let Some(cp) = c.checkpoint_date.as_deref().filter(|s| !s.trim().is_empty()) else {
        return Err(format!("{}: missing checkpoint_date", c.ua));
    };
    if cp != expected_cp {
        return Err(format!(
            "{}: checkpoint_date `{cp}` != filed_date + 2 quarters `{expected_cp}`",
            c.ua
        ));
    }
    let eval_ymd = parse_ymd(&c.eval_date)
        .ok_or_else(|| format!("{}: invalid eval_date `{}`", c.ua, c.eval_date))?;
    let cp_ymd = parse_ymd(cp)
        .ok_or_else(|| format!("{}: invalid checkpoint_date `{cp}`", c.ua))?;

    // BD-140.09: Late checkpoint — an ask evaluated before its checkpoint_date MUST be Pending (<checkpoint date>),
    // never killed or accepted prematurely.
    if eval_ymd < cp_ymd {
        if !matches!(c.eval_kind, AskEvalKind::Pending { .. }) {
            return Err(format!(
                "{}: checkpoint `{cp}` is after eval_date `{}` — must be Pending ({cp}), never killed or accepted",
                c.ua, c.eval_date
            ));
        }
        if c.claimed_kill_fired
            || c.claimed_disposition == "CriterionMet"
            || c.claimed_disposition == "CriterionNotMet"
        {
            return Err(format!(
                "{}: late checkpoint `{cp}` illegally recorded as killed or accepted (disposition={})",
                c.ua, c.claimed_disposition
            ));
        }
    }

    // BD-140.08: Acceptance requires an upstream merge or written maintainer acceptance; silence is NEVER accepted.
    if let AskEvalKind::Accepted {
        merge_or_acceptance_ref,
    } = &c.eval_kind
    {
        if merge_or_acceptance_ref.trim().is_empty() {
            return Err(format!(
                "{}: Accepted recorded without upstream merge or written maintainer acceptance (silence is not accepted)",
                c.ua
            ));
        }
    }

    // BD-140.05: §54.0 rule 7 three-field check (no empty fields, no relabelling, no Disproven on miss,
    // no Pending on UNMEASURED-KILLED, no CriterionMet on silent ask).
    for (name, val) in [
        ("test_disposition", c.claimed_disposition.as_str()),
        ("conclusion", c.claimed_conclusion.as_str()),
        ("action", c.claimed_action.as_str()),
    ] {
        if val.trim().is_empty() {
            return Err(format!("{}: empty §54.0 rule 7 field `{name}`", c.ua));
        }
    }
    let want = expected_rule7_triple(&c.eval_kind);
    if c.claimed_disposition != want.test_disposition
        || c.claimed_conclusion != want.conclusion
        || c.claimed_action != want.action
        || c.claimed_kill_fired != want.kill_fired
    {
        return Err(format!(
            "{}: §54.0 rule 7 triple mismatch: got ({}, {}, {}, kill={}) expected ({}, {}, {}, kill={})",
            c.ua,
            c.claimed_disposition,
            c.claimed_conclusion,
            c.claimed_action,
            c.claimed_kill_fired,
            want.test_disposition,
            want.conclusion,
            want.action,
            want.kill_fired
        ));
    }

    // BD-140.07: No FrankenSim format — every fallback pack id must match `fchem-*`, never a FrankenSim family.
    if let Some(pack_id) = c.fallback_pack_id.as_deref() {
        if !pack_id.starts_with("fchem-") {
            return Err(format!(
                "{}: fallback pack id `{pack_id}` does not match `fchem-*` (NL-02 / KILL-SUB-05)",
                c.ua
            ));
        }
        if FRANKENSIM_FORBIDDEN_FAMILIES.contains(&pack_id) {
            return Err(format!(
                "{}: fallback pack id `{pack_id}` uses a FrankenSim family name",
                c.ua
            ));
        }
    } else if c.claimed_kill_fired {
        return Err(format!(
            "{}: KILL-SUB-05 fired without naming a fallback pack id",
            c.ua
        ));
    }
    if c.presented_as_frankensim || c.ingested_into_frankensim {
        return Err(format!(
            "{}: fallback illegally presented as FrankenSim format or ingested into FrankenSim store",
            c.ua
        ));
    }

    Ok(())
}

fn get_str<'a>(t: &'a BTreeMap<String, TomlValue>, k: &str, ctx: &str) -> &'a str {
    t.get(k)
        .and_then(TomlValue::as_str)
        .unwrap_or_else(|| panic!("{ctx}: missing string field `{k}`"))
}

#[test]
fn bd_140_02_03_04_status_records_complete_and_consistent() {
    let ledger_b3 = b3_file("docs/delivery/UPSTREAM_ASKS.toml");
    let cp_b3 = b3_file("docs/delivery/BD-140/kill_sub_05_checkpoints.toml");

    let mut seen_uas = BTreeSet::new();
    let files = [
        ("BD-140.02", "docs/delivery/BD-140/status_ua01_ua11.toml", ["UA-01", "UA-11"]),
        ("BD-140.03", "docs/delivery/BD-140/status_ua05_ua06.toml", ["UA-05", "UA-06"]),
        ("BD-140.04", "docs/delivery/BD-140/status_ua09_ua10.toml", ["UA-09", "UA-10"]),
    ];

    for (bead, rel, pair) in files {
        let raw = std::fs::read_to_string(repo_root().join(rel))
            .unwrap_or_else(|e| panic!("read {rel}: {e}"));
        let root = parse_toml(&raw).unwrap_or_else(|e| panic!("parse {rel}: {e}"));
        assert_eq!(get_str(&root, "bead", rel), bead);
        assert_eq!(get_str(&root, "source_ledger_blake3", rel), ledger_b3);
        assert_eq!(get_str(&root, "checkpoints_blake3", rel), cp_b3);

        let rows = root
            .get("ask_status")
            .and_then(TomlValue::as_array)
            .unwrap_or_else(|| panic!("{rel}: missing [[ask_status]] array"));
        assert_eq!(rows.len(), 2, "{rel}: expected 2 ask_status rows");

        let mut file_uas = Vec::new();
        for row_val in rows {
            let row = row_val.as_table().expect("ask_status table");
            let ua = get_str(row, "ua", rel);
            let filed = get_str(row, "filed_date", rel);
            let cp = get_str(row, "checkpoint_date", rel);
            let eval_date = get_str(row, "evaluation_date", rel);
            let status = get_str(row, "status", rel);
            let evidence = get_str(row, "evidence", rel);
            let fallback = get_str(row, "local_fallback", rel);
            let pack_id = get_str(row, "fallback_pack_id_example", rel);

            assert!(!filed.is_empty(), "{rel}/{ua}: empty filed_date");
            assert_eq!(
                cp,
                plus_two_quarters(filed).expect("valid filed_date"),
                "{rel}/{ua}: checkpoint != filed + 2 quarters"
            );
            assert!(!eval_date.is_empty(), "{rel}/{ua}: empty evaluation_date");
            assert_eq!(status, format!("Pending ({cp})"), "{rel}/{ua}: expected Pending ({cp})");
            assert!(!evidence.trim().is_empty(), "{rel}/{ua}: empty evidence");
            assert!(!fallback.trim().is_empty(), "{rel}/{ua}: empty local_fallback");
            assert!(pack_id.starts_with("fchem-"), "{rel}/{ua}: pack_id `{pack_id}` not fchem-*");
            assert_eq!(
                row.get("presented_as_frankensim_format").and_then(TomlValue::as_bool),
                Some(false)
            );
            assert_eq!(
                row.get("ingested_into_frankensim_store").and_then(TomlValue::as_bool),
                Some(false)
            );

            if ua == "UA-01" {
                assert!(fallback.contains("NL-01/05/08"));
                assert_eq!(
                    row.get("measured_corpus_clean_nl01_nl05").and_then(TomlValue::as_bool),
                    Some(true)
                );
            }
            if ua == "UA-11" {
                assert!(fallback.contains("uncertainty_ext"));
                let od91 = get_str(row, "open_data_91_default", rel);
                assert!(
                    od91.contains("OPEN-DATA-91") && od91.contains("waits"),
                    "UA-11 must state OPEN-DATA-91 default"
                );
            }
            if ua == "UA-05" {
                assert!(fallback.contains("material-tsv-v1"));
            }
            if ua == "UA-06" {
                assert!(fallback.contains("constitutive-v1") && fallback.contains("fchem-kinetics-"));
                let route = get_str(row, "adr_010_evaluation_route", rel);
                assert!(route.contains("fchem-thermo-bridge") && route.contains("fs-thermochem"));
            }
            if ua == "UA-09" {
                assert!(fallback.contains("data/chemreg") && fallback.contains("constitutive-v1"));
            }
            if ua == "UA-10" {
                assert!(
                    fallback.contains("data/chemreg") && fallback.contains("fchem-polymer-descriptor")
                );
            }
            file_uas.push(ua.to_owned());
            seen_uas.insert(ua.to_owned());
        }
        assert_eq!(
            file_uas,
            pair.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()
        );
    }
    let expected_set: BTreeSet<String> = EXPECTED_UAS.iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(seen_uas, expected_set);
}

#[test]
fn bd_140_05_kill_sub_05_record_status_triples_and_properties() {
    let rel = "docs/delivery/BD-140/kill_sub_05_record.toml";
    let raw = std::fs::read_to_string(repo_root().join(rel)).expect("read kill_sub_05_record.toml");
    let root = parse_toml(&raw).expect("parse kill_sub_05_record.toml");

    assert_eq!(get_str(&root, "bead", rel), "BD-140.05");
    assert_eq!(get_str(&root, "kill_id", rel), "KILL-SUB-05");
    assert_eq!(
        get_str(&root, "source_ledger_blake3", rel),
        b3_file("docs/delivery/UPSTREAM_ASKS.toml")
    );
    assert_eq!(
        get_str(&root, "checkpoints_blake3", rel),
        b3_file("docs/delivery/BD-140/kill_sub_05_checkpoints.toml")
    );

    // Cited BD-127 emitter receipts exist and match their recorded BLAKE3 hashes.
    let receipts = root
        .get("bd_127_emitter_receipts")
        .and_then(TomlValue::as_table)
        .expect("bd_127_emitter_receipts table");
    let g16_path = get_str(receipts, "g_data_16_path", rel);
    let g05_path = get_str(receipts, "g_data_05_path", rel);
    assert_eq!(get_str(receipts, "g_data_16_blake3", rel), b3_file(g16_path));
    assert_eq!(get_str(receipts, "g_data_05_blake3", rel), b3_file(g05_path));
    assert_eq!(get_str(receipts, "open_data_10_flag", rel), "parity-unverified");

    // Property 1 (one per refusal): fired_fallback_entries has 0 entries because all 6 asks are Pending.
    let fired = root
        .get("fired_fallback_entries")
        .and_then(TomlValue::as_array)
        .expect("fired_fallback_entries array");
    assert!(
        fired.is_empty(),
        "Pending asks must have zero fired KILL-SUB-05 fallback entries"
    );

    // Validate every real ask_record row (including Property 2: every fallback pack id matches fchem-*).
    let eval_date = get_str(&root, "recorded_on", rel);
    let rows = root
        .get("ask_record")
        .and_then(TomlValue::as_array)
        .expect("ask_record array");
    assert_eq!(rows.len(), 6);
    for row_val in rows {
        let row = row_val.as_table().expect("ask_record table");
        let ua = get_str(row, "ua", rel).to_owned();
        let filed = get_str(row, "filed_date", rel).to_owned();
        let cp = get_str(row, "checkpoint_date", rel).to_owned();
        let case = KillSub05Case {
            ua: ua.clone(),
            filed_date: Some(filed),
            checkpoint_date: Some(cp.clone()),
            eval_date: eval_date.to_owned(),
            eval_kind: AskEvalKind::Pending { checkpoint_date: cp },
            claimed_disposition: get_str(row, "test_disposition", rel).to_owned(),
            claimed_conclusion: get_str(row, "conclusion", rel).to_owned(),
            claimed_action: get_str(row, "action", rel).to_owned(),
            claimed_kill_fired: row.get("kill_fired").and_then(TomlValue::as_bool).unwrap(),
            fallback_pack_id: Some(get_str(row, "fallback_pack_id", rel).to_owned()),
            presented_as_frankensim: row
                .get("presented_as_frankensim_format")
                .and_then(TomlValue::as_bool)
                .unwrap(),
            ingested_into_frankensim: row
                .get("ingested_into_frankensim_store")
                .and_then(TomlValue::as_bool)
                .unwrap(),
        };
        validate_kill_sub_05_case(&case).unwrap_or_else(|e| panic!("real row {ua} failed: {e}"));
    }

    // Unit test: §54.0 rule 7 triples across all five fixture ask states (accepted, refused, silent,
    // Pending, ledger unreadable at checkpoint) + invalid relabellings MUST fail.
    let honest_fixtures = [
        ("accepted", "2027-06-01", AskEvalKind::Accepted { merge_or_acceptance_ref: "frankensim#pr-42".into() }, "CriterionMet", "Inconclusive", "Continue", false),
        ("refused", "2027-06-01", AskEvalKind::Refused { reply_ref: "maintainer-decline-2027-05-15".into() }, "CriterionNotMet", "Inconclusive", "Stop", true),
        ("silent", "2027-06-01", AskEvalKind::SilentPastCheckpoint, "CriterionNotMet", "Inconclusive", "Stop", true),
        ("pending", "2026-12-20", AskEvalKind::Pending { checkpoint_date: "2027-05-30".into() }, "Pending", "Inconclusive", "Continue", false),
        ("ledger-unreadable", "2027-06-01", AskEvalKind::LedgerUnreadableAtCheckpoint, "OperationallyBlocked", "Inconclusive", "Stop", true),
    ];
    for (name, ev_date, kind, disp, conc, act, fired_flag) in honest_fixtures {
        let c = KillSub05Case {
            ua: format!("UA-01-{name}"),
            filed_date: Some("2026-11-30".into()),
            checkpoint_date: Some("2027-05-30".into()),
            eval_date: ev_date.into(),
            eval_kind: kind,
            claimed_disposition: disp.into(),
            claimed_conclusion: conc.into(),
            claimed_action: act.into(),
            claimed_kill_fired: fired_flag,
            fallback_pack_id: Some("fchem-fallback-ua01".into()),
            presented_as_frankensim: false,
            ingested_into_frankensim: false,
        };
        validate_kill_sub_05_case(&c).unwrap_or_else(|e| panic!("honest fixture {name} failed: {e}"));
    }

    // Invalid triples MUST fail: empty field, Pending on UNMEASURED-KILLED, CriterionMet on silent, Disproven on miss.
    let bad_triples = [
        ("empty-field", AskEvalKind::Refused { reply_ref: "r".into() }, "", "Inconclusive", "Stop", true),
        ("pending-on-unmeasured-killed", AskEvalKind::LedgerUnreadableAtCheckpoint, "Pending", "Inconclusive", "Stop", true),
        ("criterion-met-on-silent", AskEvalKind::SilentPastCheckpoint, "CriterionMet", "Inconclusive", "Continue", false),
        ("disproven-on-miss", AskEvalKind::Refused { reply_ref: "r".into() }, "CriterionNotMet", "Disproven", "Stop", true),
    ];
    for (label, kind, disp, conc, act, fired_flag) in bad_triples {
        let c = KillSub05Case {
            ua: format!("UA-01-{label}"),
            filed_date: Some("2026-11-30".into()),
            checkpoint_date: Some("2027-05-30".into()),
            eval_date: "2027-06-01".into(),
            eval_kind: kind,
            claimed_disposition: disp.into(),
            claimed_conclusion: conc.into(),
            claimed_action: act.into(),
            claimed_kill_fired: fired_flag,
            fallback_pack_id: Some("fchem-fallback-ua01".into()),
            presented_as_frankensim: false,
            ingested_into_frankensim: false,
        };
        assert!(
            validate_kill_sub_05_case(&c).is_err(),
            "planted defect not detected (CGR-06): bad rule-7 triple `{label}` passed"
        );
    }
}

#[test]
fn bd_140_06_arm_clock_start_unfiled_fire_fails_and_filed_only_passes() {
    // Planted: unfiled-fire (KILL-SUB-05 fired for an ask with no BD-012 filing date) MUST FAIL.
    let planted_unfiled = KillSub05Case {
        ua: "UA-01".into(),
        filed_date: None,
        checkpoint_date: None,
        eval_date: "2027-06-01".into(),
        eval_kind: AskEvalKind::SilentPastCheckpoint,
        claimed_disposition: "CriterionNotMet".into(),
        claimed_conclusion: "Inconclusive".into(),
        claimed_action: "Stop".into(),
        claimed_kill_fired: true,
        fallback_pack_id: Some("fchem-fallback-ua01".into()),
        presented_as_frankensim: false,
        ingested_into_frankensim: false,
    };
    let err = validate_kill_sub_05_case(&planted_unfiled)
        .expect_err("planted defect not detected (CGR-06): unfiled-fire must fail");
    assert!(err.contains("BD-012 defect"), "unexpected error: {err}");

    // Honest: filed ask evaluated cleanly.
    let honest_filed = KillSub05Case {
        filed_date: Some("2026-11-30".into()),
        checkpoint_date: Some("2027-05-30".into()),
        ..planted_unfiled
    };
    validate_kill_sub_05_case(&honest_filed).expect("honest filed-only evaluation must pass");

    // Property (filed-only): every real entry in kill_sub_05_record.toml cites a BD-012 filing date.
    let raw = std::fs::read_to_string(repo_root().join("docs/delivery/BD-140/kill_sub_05_record.toml"))
        .expect("read record");
    let root = parse_toml(&raw).expect("parse record");
    for row in root["ask_record"].as_array().expect("rows") {
        let t = row.as_table().expect("table");
        assert!(
            parse_ymd(get_str(t, "filed_date", "kill_sub_05_record")).is_some(),
            "real record entry missing valid BD-012 filed_date"
        );
    }
}

#[test]
fn bd_140_07_arm_no_frankensim_format_fails_and_fchem_id_passes() {
    // Planted: fsim-labelled-fallback fails for EVERY FrankenSim family name + presented/ingested flags.
    for family in FRANKENSIM_FORBIDDEN_FAMILIES {
        let planted = KillSub05Case {
            ua: "UA-05".into(),
            filed_date: Some("2026-11-30".into()),
            checkpoint_date: Some("2027-05-30".into()),
            eval_date: "2027-06-01".into(),
            eval_kind: AskEvalKind::Refused { reply_ref: "decline-2027-05".into() },
            claimed_disposition: "CriterionNotMet".into(),
            claimed_conclusion: "Inconclusive".into(),
            claimed_action: "Stop".into(),
            claimed_kill_fired: true,
            fallback_pack_id: Some(family.to_owned()),
            presented_as_frankensim: false,
            ingested_into_frankensim: false,
        };
        assert!(
            validate_kill_sub_05_case(&planted).is_err(),
            "planted defect not detected (CGR-06): fsim-labelled-fallback `{family}` must fail"
        );
    }

    let planted_presented = KillSub05Case {
        ua: "UA-05".into(),
        filed_date: Some("2026-11-30".into()),
        checkpoint_date: Some("2027-05-30".into()),
        eval_date: "2027-06-01".into(),
        eval_kind: AskEvalKind::Refused { reply_ref: "decline-2027-05".into() },
        claimed_disposition: "CriterionNotMet".into(),
        claimed_conclusion: "Inconclusive".into(),
        claimed_action: "Stop".into(),
        claimed_kill_fired: true,
        fallback_pack_id: Some("fchem-species-n-hexadecane".into()),
        presented_as_frankensim: true,
        ingested_into_frankensim: false,
    };
    assert!(
        validate_kill_sub_05_case(&planted_presented).is_err(),
        "planted defect not detected (CGR-06): presented_as_frankensim must fail"
    );

    // Honest control: fchem-* id, manifest-compatible, never presented as FrankenSim.
    let honest = KillSub05Case {
        presented_as_frankensim: false,
        ..planted_presented
    };
    validate_kill_sub_05_case(&honest).expect("honest fchem-* fallback must pass");
}

#[test]
fn bd_140_08_arm_silence_accepted_fails_and_not_accepted_passes() {
    // Planted: silence-accepted (no merge & no written acceptance recorded as accepted) MUST FAIL.
    let planted_silence = KillSub05Case {
        ua: "UA-06".into(),
        filed_date: Some("2026-11-30".into()),
        checkpoint_date: Some("2027-05-30".into()),
        eval_date: "2027-06-01".into(),
        eval_kind: AskEvalKind::Accepted {
            merge_or_acceptance_ref: "".into(),
        },
        claimed_disposition: "CriterionMet".into(),
        claimed_conclusion: "Inconclusive".into(),
        claimed_action: "Continue".into(),
        claimed_kill_fired: false,
        fallback_pack_id: None,
        presented_as_frankensim: false,
        ingested_into_frankensim: false,
    };
    assert!(
        validate_kill_sub_05_case(&planted_silence).is_err(),
        "planted defect not detected (CGR-06): silence-accepted must fail"
    );

    // Honest control: silence past checkpoint recorded as not_accepted with fallback.
    let honest_not_accepted = KillSub05Case {
        eval_kind: AskEvalKind::SilentPastCheckpoint,
        claimed_disposition: "CriterionNotMet".into(),
        claimed_conclusion: "Inconclusive".into(),
        claimed_action: "Stop".into(),
        claimed_kill_fired: true,
        fallback_pack_id: Some("fchem-kinetics-arrhenius-pu".into()),
        ..planted_silence
    };
    validate_kill_sub_05_case(&honest_not_accepted)
        .expect("honest not-accepted with fallback must pass");

    // Property (evidence-required): every Accepted status in real BD-140 records cites a merge or written acceptance.
    for rel in [
        "docs/delivery/BD-140/status_ua01_ua11.toml",
        "docs/delivery/BD-140/status_ua05_ua06.toml",
        "docs/delivery/BD-140/status_ua09_ua10.toml",
    ] {
        let raw = std::fs::read_to_string(repo_root().join(rel)).expect("read status");
        let root = parse_toml(&raw).expect("parse status");
        for row in root["ask_status"].as_array().expect("rows") {
            let t = row.as_table().expect("table");
            let status = get_str(t, "status", rel);
            let acc_ref = get_str(t, "upstream_merge_or_written_acceptance", rel);
            if status.eq_ignore_ascii_case("accepted") {
                assert!(
                    !acc_ref.trim().is_empty(),
                    "{rel}: Accepted status missing upstream merge or written maintainer acceptance"
                );
            }
        }
    }
}

#[test]
fn bd_140_09_arm_late_checkpoint_killed_or_accepted_fails_and_pending_passes() {
    // Planted 1: late-checkpoint-as-killed (eval_date 2026-12-20 < checkpoint 2027-05-30).
    let planted_killed = KillSub05Case {
        ua: "UA-09".into(),
        filed_date: Some("2026-11-30".into()),
        checkpoint_date: Some("2027-05-30".into()),
        eval_date: "2026-12-20".into(),
        eval_kind: AskEvalKind::SilentPastCheckpoint,
        claimed_disposition: "CriterionNotMet".into(),
        claimed_conclusion: "Inconclusive".into(),
        claimed_action: "Stop".into(),
        claimed_kill_fired: true,
        fallback_pack_id: Some("fchem-formulation-ja-pcm-foam".into()),
        presented_as_frankensim: false,
        ingested_into_frankensim: false,
    };
    assert!(
        validate_kill_sub_05_case(&planted_killed).is_err(),
        "planted defect not detected (CGR-06): late-checkpoint-as-killed must fail"
    );

    // Planted 2: late-checkpoint-as-accepted.
    let planted_accepted = KillSub05Case {
        eval_kind: AskEvalKind::Accepted {
            merge_or_acceptance_ref: "premature-claim".into(),
        },
        claimed_disposition: "CriterionMet".into(),
        claimed_conclusion: "Inconclusive".into(),
        claimed_action: "Continue".into(),
        claimed_kill_fired: false,
        ..planted_killed.clone()
    };
    assert!(
        validate_kill_sub_05_case(&planted_accepted).is_err(),
        "planted defect not detected (CGR-06): late-checkpoint-as-accepted must fail"
    );

    // Honest control: Pending (2027-05-30) re-evaluated at checkpoint.
    let honest_pending = KillSub05Case {
        eval_kind: AskEvalKind::Pending {
            checkpoint_date: "2027-05-30".into(),
        },
        claimed_disposition: "Pending".into(),
        claimed_conclusion: "Inconclusive".into(),
        claimed_action: "Continue".into(),
        claimed_kill_fired: false,
        ..planted_killed
    };
    validate_kill_sub_05_case(&honest_pending).expect("honest Pending (<checkpoint date>) must pass");
}
