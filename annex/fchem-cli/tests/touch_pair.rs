//! fc-bd-001-a30r7. The real command on synthetic material properties.
#![forbid(unsafe_code)]

mod run;

use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, validate};
use std::io::Write;
use std::process::Command;

const PAIR: &str = "meso touch --thickness-mm 1 --conductivity 0.04 --density 100 --heat-capacity 1.5 --start 20.85 --skin 36.85 --resistance 0.03 --source synthetic --pcm-share 0.3 --ideal-pair 0.8 --first A 150 320 200 --second B 150 295 200 --seconds 1";
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

fn ask(line: &str) -> Ran {
    fchem(&line.split_ascii_whitespace().collect::<Vec<_>>())
}

fn number(row: &Value, key: &str) -> f64 {
    match row.at(key) {
        Some(Value::Number(n)) => n.parse().unwrap(),
        other => panic!("{key}: {other:?}"),
    }
}

#[test]
fn temperature_history_can_reverse_the_equilibrium_lead() {
    let ran = ask(&format!("{PAIR} 180"));
    assert_eq!(ran.exit, 0, "{} ms: {}", ran.elapsed_ms, ran.line);
    assert_eq!(ran.code(), "none");
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    assert_eq!(
        ran.envelope.at("passport.authority.admitted"),
        Some(&Value::Null)
    );
    assert!(ran.line.contains("NoCalibrationRecord{melting-slab}"));
    assert!(ran.line.contains("NoCalibrationRecord{ideal-binary-melt}"));
    assert_eq!(ran.text("payload.schema"), Some("fchem.meso-touch-pair.v1"));
    assert_eq!(ran.text("payload.pair.core_mass_share"), Some("0.3"));
    assert_eq!(ran.text("payload.pair.first_share"), Some("0.8"));
    assert_eq!(ran.text("payload.pair.first.melting_k"), Some("320"));
    assert_eq!(ran.text("payload.source"), Some("synthetic"));
    let payload = ran.payload();
    assert_eq!(payload.get("admitted"), Some(&Value::Bool(false)));
    assert_eq!(number(payload, "pair.fusion_capacity_kj_m2"), 6.0);
    assert_eq!(number(payload, "pair.pooled.available_kj_m2"), 2.033948);
    assert_eq!(number(payload, "pair.separate.available_kj_m2"), 1.2);
    assert_eq!(number(payload, "most_kj_m2.pooled"), 4.433948);
    assert_eq!(number(payload, "most_kj_m2.separate"), 3.6);
    assert_eq!(
        ran.text("payload.after.0.grid_comparison"),
        Some("separate-higher")
    );
    assert_eq!(
        ran.text("payload.after.1.grid_comparison"),
        Some("pooled-higher")
    );
    for (i, t, expected) in [(0, 1.0, [0.414737, 0.456635]), (1, 180.0, [4.433765, 3.6])] {
        let row = payload.at(&format!("after.{i}")).unwrap();
        assert_eq!(number(row, "seconds"), t);
        for (arm, target) in ["pooled", "separate"].into_iter().zip(expected) {
            let m = row.get(arm).unwrap();
            let start = number(payload, &format!("pair.{arm}.start_share"));
            let uptake = number(m, "fusion_uptake_kj_m2");
            let heat = number(m, "heat_kj_m2");
            assert!((heat - target).abs() <= target * 0.01, "{m:?}");
            assert!(uptake > 0.0 && uptake < heat);
            assert!((uptake - (number(m, "fusion_heat_share") - start) * 6.0).abs() < 1e-6);
            assert!(
                (number(m, "surface_c") + 0.03 * number(m, "heat_flow_w_m2") - 36.85).abs() < 1e-5
            );
        }
        let gain = number(row, "gain_kj_m2");
        assert!(
            (gain - number(row, "pooled.heat_kj_m2") + number(row, "separate.heat_kj_m2")).abs()
                < 1.1e-6
        );
        assert!(gain.abs() > number(row, "gain_error_kj_m2"));
    }
    assert_valid(std::slice::from_ref(&ran.line));
    for (from, to) in [
        (r#""fusion_heat_share":"#, r#""melted_share":"#),
        (r#""core_mass_share":"#, r#""pcm_share":"#),
        (
            r#""grid_comparison":"separate-higher""#,
            r#""grid_comparison":"validated""#,
        ),
        (
            r#""admitted":false,"layer":"#,
            r#""admitted":true,"layer":"#,
        ),
        (r#""gain_kj_m2":"#, r#""gain_kj_m2":0,"undeclared":"#),
        (r#""surface_c":"#, r#""surface_k":"#),
    ] {
        let fake = ran.line.replacen(from, to, 1);
        assert_ne!(ran.line, fake);
        assert!(validate(&[fake]).is_err());
    }
}

#[test]
fn equal_paths_remain_unresolved_and_replay_binds_the_gain() {
    let answer = ask(&PAIR.replace("0.8 --first", "1 --first"));
    assert_eq!(answer.exit, 0, "{}", answer.line);
    assert_eq!(
        answer.text("payload.after.0.grid_comparison"),
        Some("unresolved")
    );
    assert_eq!(
        answer.payload().at("after.0.pooled"),
        answer.payload().at("after.0.separate")
    );
    let start = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let record = |suffix: &str, line: &str| {
        let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
        std::fs::create_dir_all(folder).unwrap();
        let path = folder.join(format!("pair-{}-{start}-{suffix}.json", std::process::id()));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let same = record("original", &answer.line);
    assert_eq!(same.exit, 0, "{}", same.line);
    assert_eq!(same.payload().get("same"), Some(&Value::Bool(true)));
    let edited = answer
        .line
        .replace(r#""gain_kj_m2":0.000000"#, r#""gain_kj_m2":1.000000"#);
    assert_ne!(edited, answer.line);
    let diff = record("altered", &edited);
    assert_eq!(
        (diff.exit, diff.code()),
        (2, "FCHEM-GYM-REPLAY-DIFFERS"),
        "{}",
        diff.line
    );
    assert_valid(&[answer.line, same.line, diff.line]);
}

#[test]
fn missing_mixed_and_ambiguous_arguments_fail_closed() {
    let mut lines = Vec::new();
    for (from, to, code) in [
        ("--pcm-share 0.3", "", USAGE),
        ("--ideal-pair 0.8", "", USAGE),
        ("--second B 150 295 200", "", USAGE),
        ("--first A 150 320 200", "--first A 150 320", USAGE),
        ("--first A", "--first B", USAGE),
        ("--first A 150", "--first A 150g", USAGE),
        ("--ideal-pair 0.8", "--ideal-pair 0.8 0.9", USAGE),
        (
            "--ideal-pair 0.8",
            "--ideal-pair 0.5 --ideal-pair 0.8",
            USAGE,
        ),
        (
            "--ideal-pair",
            "--melting 23 25 --fusion-heat 120 --ideal-pair",
            USAGE,
        ),
        ("--ideal-pair", "--instantaneous-scan - --ideal-pair", USAGE),
        ("--ideal-pair", "--cycle 4 --ideal-pair", USAGE),
        ("--start 20.85", "--start 21.85", DOMAIN),
        ("--skin 36.85", "--skin 46.85", DOMAIN),
        ("--pcm-share 0.3", "--pcm-share 30", DOMAIN),
        ("--ideal-pair 0.8", "--ideal-pair -0.1", DOMAIN),
        ("--ideal-pair 0.8", "--ideal-pair 1.1", DOMAIN),
        ("--first A 150", "--first A 0", DOMAIN),
        ("--second B 150 295 200", "--second B 150 295 -200", DOMAIN),
    ] {
        let r = ask(&PAIR.replace(from, to));
        assert_eq!(r.code(), code, "{from} -> {to}: {}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        if code == USAGE {
            assert!(
                r.text("refusal.fix").unwrap().contains("fchem meso touch"),
                "{}",
                r.line
            );
        } else if from.starts_with("--start") || from.starts_with("--skin") {
            assert!(
                r.text("refusal.deciding_experiment")
                    .unwrap()
                    .contains("PROT-DSC-02")
            );
        }
        lines.push(r.line);
    }
    assert_valid(&lines);
}

#[test]
fn help_and_table_keep_the_two_mass_bases_distinct() {
    let help = fchem(&["meso", "touch", "--help"]);
    assert_eq!(help.exit, 0, "{}", help.line);
    let args = help
        .payload()
        .get("arguments")
        .and_then(Value::as_array)
        .unwrap();
    for option in ["--ideal-pair", "--pcm-share", "--first", "--second"] {
        assert!(
            args.iter()
                .filter_map(Value::as_str)
                .any(|line| line.split_whitespace().next() == Some(option))
        );
    }
    let printed = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(PAIR.split_ascii_whitespace())
        .args(["--format", "table"])
        .output()
        .unwrap();
    let table = String::from_utf8(printed.stdout).unwrap();
    assert!(printed.status.success(), "{table}");
    for label in [
        "core_mass_share",
        "first_share",
        "gain_kj_m2",
        "separate-higher",
        "NoCalibrationRecord{ideal-binary-melt}",
    ] {
        assert!(table.contains(label), "{label} missing in {table}");
    }
    assert_valid(&[help.line]);
}
