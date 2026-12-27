//! The real trace, complete composition witness, passport and saved answer.

mod run;

use std::io::Write;

use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, validate};

const FIRST: &str = "annex/fchem-cli/examples/inputs/two-chains.gpc";
const SECOND: &str = "annex/fchem-cli/examples/inputs/longer-tail.gpc";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";

fn ask(file: &str, phi: &str, chi: &str) -> Ran {
    fchem(&[
        "polymer",
        "solution",
        file,
        "--segment-g-mol",
        "100",
        "--solvent-segments",
        "1",
        "--polymer-volume",
        phi,
        "--chi",
        chi,
        "--source",
        "invented solution",
    ])
}

#[test]
fn equal_averages_and_positive_curvature_can_hide_a_split() {
    let a = ask(FIRST, "0.01", "2.1");
    let b = ask(SECOND, "0.01", "2.1");
    for run in [&a, &b] {
        assert_eq!(run.exit, 0, "{} ms: {}", run.elapsed_ms, run.line);
        assert_eq!(run.text("claim_class"), Some("Estimated"));
        assert_eq!(run.text("passport.domain"), Some("not-checked"));
        assert_eq!(
            run.envelope.at("passport.authority.admitted"),
            Some(&Value::Null)
        );
        assert_eq!(
            run.envelope.get("writes_to_chemdb"),
            Some(&Value::Bool(false))
        );
        assert_eq!(run.text("payload.feed.mn_g_mol"), Some("250"));
        assert_eq!(run.text("payload.feed.mw_g_mol"), Some("280"));
        assert_eq!(run.text("payload.spinodal_chi"), Some("12725/693"));
        assert_eq!(
            run.text("payload.fixed_shape_spinodal_chi"),
            Some("2030/99")
        );
        assert_eq!(run.text("payload.local_curvature"), Some("positive"));
    }
    assert_eq!(a.text("payload.verdict"), Some("stable"));
    assert_eq!(b.text("payload.verdict"), Some("splits"));
    assert_ne!(a.text("passport.provenance"), b.text("passport.provenance"));
    let first = a.payload().get("chains").unwrap().as_array().unwrap();
    assert_eq!(a.payload().get("trial"), Some(&Value::Null));
    assert!(first.iter().all(|x| x.get("trial_volume").is_none()));
    let second = b.payload().get("chains").unwrap().as_array().unwrap();
    assert_eq!(second.len(), 2);
    assert_eq!(second[1].get("mode_share").unwrap().as_str(), Some("4/7"));
    assert!(second.iter().all(|x| x.get("trial_volume").is_some()));
    assert!(
        b.payload()
            .at("trial.tpd.hi")
            .unwrap()
            .to_json()
            .parse::<f64>()
            .unwrap()
            < 0.0
    );
    assert_valid(&[a.line, b.line]);
}

#[test]
fn an_interaction_range_needs_a_global_answer_at_both_ends() {
    let mut checks = Vec::new();
    for (phi, chi, exit, code) in [
        ("0.01", "0..2.1", 2, "FCHEM-CLM-BOUND-UNPROVEN"),
        ("1", "2", 2, DOMAIN),
        ("-0.01", "2", 2, DOMAIN),
        ("0.01", "2..1", 1, USAGE),
        ("1/100", "NaN", 1, USAGE),
        ("0.01", "1..1.2..3", 1, USAGE),
    ] {
        let r = ask(SECOND, phi, chi);
        assert_eq!((r.exit, r.code()), (exit, code), "{}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        if exit == 2 {
            assert!(
                r.text("refusal.deciding_experiment")
                    .unwrap()
                    .contains("chain distribution")
            );
        }
        checks.push(r.line);
    }
    for (chi, verdict) in [("-1..0.7", "stable"), ("2.1..3", "splits")] {
        let r = ask(SECOND, "0.01", chi);
        assert_eq!(r.exit, 0, "{}", r.line);
        assert_eq!(r.text("payload.verdict"), Some(verdict));
        checks.push(r.line);
    }
    for words in [
        vec!["--chi", "0.5", "--chi", "0.8"],
        vec!["--chi", "--source"],
        vec!["--source", "   "],
        vec!["--equal-volume"],
        vec!["--solvent-segments"],
    ] {
        let args = [&["polymer", "solution", FIRST][..], words.as_slice()].concat();
        let r = fchem(&args);
        assert_eq!((r.exit, r.code()), (1, USAGE), "{}", r.line);
        checks.push(r.line);
    }
    assert_valid(&checks);
}

#[test]
fn witness_shape_and_energy_sign_are_enforced() {
    let a = ask(FIRST, "0.01", "2.1");
    let b = ask(SECOND, "0.01", "2.1");
    assert_valid(&[a.line.clone(), b.line.clone()]);
    for (line, old, new) in [
        (&a.line, r#""verdict":"stable""#, r#""verdict":"splits""#),
        (
            &a.line,
            r#""fixed_shape":"stable""#,
            r#""fixed_shape":"undecided""#,
        ),
        (
            &a.line,
            r#""local_curvature":"positive""#,
            r#""local_curvature":"negative""#,
        ),
        (
            &a.line,
            r#""mode_share":"1/28""#,
            r#""mode_share":"1/28","trial_volume":"1""#,
        ),
        (&b.line, r#""trial_volume":""#, r#""trial_volume":"-"#),
        (&b.line, r#""unit":"kT/site""#, r#""unit":"J/mol""#),
        (&b.line, r#""hi":-"#, r#""hi":"#),
        (&b.line, r#""chains":["#, r#""admitted":true,"chains":["#),
    ] {
        let changed = line.replacen(old, new, 1);
        assert_ne!(&changed, line);
        assert!(Value::parse(changed.trim_end()).is_ok(), "{changed}");
        assert!(validate(&[changed]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
}

#[test]
fn declared_kilograms_give_the_same_phase_split_as_grams() {
    let grams = fchem(&phase_args(SECOND));
    let kilo = run::fchem_input(
        &phase_args("-"),
        Some("number kg/mol\nillustrative standard\n0.2 3\n0.4 1\n"),
    );
    assert_eq!(grams.exit, 0, "{}", grams.line);
    assert_eq!(kilo.exit, 0, "{}", kilo.line);
    assert_eq!(grams.payload(), kilo.payload());
    assert_ne!(
        grams.text("passport.provenance"),
        kilo.text("passport.provenance")
    );
    let bad = run::fchem_input(
        &phase_args("-"),
        Some("number g/kg\nillustrative standard\n200 3\n400 1\n"),
    );
    assert_eq!(bad.code(), "FCHEM-IO-MWD-INVALID", "{}", bad.line);
    assert_eq!(bad.payload(), &Value::Null);
    assert_valid(&[grams.line, kilo.line, bad.line]);
}

fn phase_args(file: &str) -> Vec<&str> {
    vec![
        "polymer",
        "solution",
        file,
        "--segment-g-mol",
        "100",
        "--solvent-segments",
        "1",
        "--polymer-volume",
        "0.01",
        "--chi",
        "2.1",
        "--source",
        "invented solution",
        "--phases",
    ]
}

#[test]
fn phase_amounts_use_the_entire_trace_and_keep_the_original_trial_separate() {
    let stable = fchem(&phase_args(FIRST));
    let result = fchem(&phase_args(SECOND));
    let split = ask(SECOND, "0.01", "2.1");
    for run in [&stable, &result, &split] {
        assert_eq!(run.exit, 0, "{}", run.line);
        assert_eq!(run.text("claim_class"), Some("Estimated"));
        assert_eq!(
            run.envelope.at("passport.authority.admitted"),
            Some(&Value::Null)
        );
        assert_eq!(
            run.envelope.get("writes_to_chemdb"),
            Some(&Value::Bool(false))
        );
    }
    assert_eq!(stable.text("payload.verdict"), Some("stable"));
    assert!(stable.payload().get("phases").is_none());
    assert!(split.payload().get("phases").is_none());
    assert_eq!(
        result.text("payload.schema"),
        Some("fchem.polymer-solution-phases.v1")
    );
    assert_eq!(result.text("payload.verdict"), Some("splits"));
    assert_eq!(result.payload().get("trial"), split.payload().get("trial"));
    assert_ne!(
        result.text("passport.provenance"),
        split.text("passport.provenance")
    );
    let mut words = phase_args(SECOND);
    let flag = words.pop().unwrap();
    words.insert(3, flag);
    let other = fchem(&words);
    assert_eq!(result.payload(), other.payload());
    assert_eq!(
        result.text("passport.provenance"),
        other.text("passport.provenance")
    );
    let read = |path: &str| {
        result
            .payload()
            .at(path)
            .unwrap()
            .to_json()
            .parse::<f64>()
            .unwrap()
    };
    for (field, target) in [
        ("phases.rich_share", 0.0011100281482258854),
        ("phases.polymer_in_poor", 0.009001019360850735),
        ("phases.polymer_in_rich", 0.9089607552881753),
        ("phases.energy_decrease", 2.86774485360714e-5),
    ] {
        let low = read(&format!("{field}.lo"));
        let high = read(&format!("{field}.hi"));
        assert!(
            0. < low && low <= target && target <= high && high - low < 1e-7,
            "{field}"
        );
    }
    assert!(read("chains.0.sent_to_rich.hi") < read("chains.1.sent_to_rich.lo"));
    assert!(read("phases.solvent.sent_to_rich.hi") < read("phases.rich_share.lo"));
    assert_valid(&[stable.line, split.line, result.line, other.line]);
}

#[test]
fn ambiguous_phase_requests_and_malformed_answers_are_rejected() {
    let mut cases = Vec::new();
    for (chi, extra) in [
        ("2.1..3", vec![]),
        ("2.1", vec!["--phases"]),
        ("2.1", vec!["yes"]),
        ("2..3", vec!["--locate-limit", "0.01"]),
    ] {
        let mut args = phase_args(SECOND);
        let i = args.iter().position(|word| *word == "--chi").unwrap();
        args[i + 1] = chi;
        args.extend(extra);
        let run = fchem(&args);
        assert_eq!((run.exit, run.code()), (1, USAGE), "{}", run.line);
        assert_eq!(run.payload(), &Value::Null);
        cases.push(run.line);
    }
    let run = fchem(&phase_args(SECOND));
    assert_eq!(run.exit, 0, "{}", run.line);
    for (from, to) in [
        (r#""sent_to_rich":"#, r#""unknown":"#),
        (r#""in_poor":"#, r#""poor":"#),
        (r#""in_rich":"#, r#""rich":"#),
        (r#""rich_share":"#, r#""share":"#),
        (r#""trial_volume":"#, r#""estimate":"#),
        (r#""phase_boxes":"#, r#""phase_boxes":0,"other":"#),
        (r#""energy_decrease":"#, r#""energy_increase":"#),
        (r#""verdict":"splits""#, r#""verdict":"stable""#),
    ] {
        let modified = run.line.replacen(from, to, 1);
        assert_ne!(modified, run.line);
        assert!(Value::parse(modified.trim_end()).is_ok());
        assert!(validate(&[modified]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
    cases.push(run.line);
    assert_valid(&cases);
}

fn limit(file: &str, chi: &str, width: &str) -> Ran {
    fchem(&[
        "polymer",
        "solution",
        file,
        "--segment-g-mol",
        "100",
        "--solvent-segments",
        "1",
        "--polymer-volume",
        "0.01",
        "--chi",
        chi,
        "--locate-limit",
        width,
        "--source",
        "invented solution",
    ])
}

#[test]
fn a_limit_carries_two_proofs_and_no_experimental_grant() {
    for (trace, low, high) in [
        (FIRST, "1125/512", "2251/1024"),
        (SECOND, "2087/1024", "261/128"),
    ] {
        let answer = limit(trace, "2..2.25", "0.001");
        assert_eq!(answer.exit, 0, "{}", answer.line);
        assert_eq!(answer.text("claim_class"), Some("Estimated"));
        assert_eq!(
            answer.envelope.at("passport.authority.admitted"),
            Some(&Value::Null)
        );
        assert_eq!(
            answer.text("payload.schema"),
            Some("fchem.polymer-solution-limit.v1")
        );
        assert_eq!(answer.text("payload.verdict"), Some("bracketed"));
        assert_eq!(answer.text("payload.stable_through_chi"), Some(low));
        assert_eq!(answer.text("payload.splits_from_chi"), Some(high));
        assert_eq!(answer.text("payload.requested_width"), Some("1/1000"));
        assert_eq!(answer.text("payload.feed.chi.lo"), Some("2"));
        assert_eq!(answer.text("payload.feed.chi.hi"), Some("9/4"));
        assert_eq!(answer.text("payload.spinodal_chi"), Some("12725/693"));
        assert!(answer.payload().get("local_curvature").is_none());
        let stable = ask(trace, "0.01", low);
        let split = ask(trace, "0.01", high);
        assert_eq!(stable.text("payload.verdict"), Some("stable"));
        assert_eq!(split.text("payload.verdict"), Some("splits"));
        for field in ["trial", "chains"] {
            assert_eq!(
                answer.payload().get(field),
                split.payload().get(field),
                "{field}"
            );
        }
        assert_valid(&[stable.line, split.line, answer.line]);
    }
}

#[test]
fn a_missing_side_or_invalid_width_cannot_become_a_limit() {
    let mut lines = Vec::new();
    for (range, width, status, why) in [
        ("0..2", "0.001", 2, "remains stable"),
        ("2.1..3", "0.001", 2, "already splits"),
        ("2.1", "0.001", 1, "LOW < HIGH"),
        ("2..2", "1", 1, "LOW < HIGH"),
        ("2..3", "0", 1, "positive"),
        ("2..3", "-1", 1, "positive"),
        ("2..3", "NaN", 1, "needs a number"),
    ] {
        let result = limit(SECOND, range, width);
        assert_eq!(result.exit, status, "{}", result.line);
        assert_eq!(
            result.code(),
            if status == 2 {
                "FCHEM-CLM-BOUND-UNPROVEN"
            } else {
                USAGE
            }
        );
        assert!(
            result.text("refusal.what").unwrap().contains(why),
            "{}",
            result.line
        );
        assert_eq!(result.payload(), &Value::Null);
        lines.push(result.line);
    }
    assert_valid(&lines);
}

#[test]
fn the_limit_schema_requires_both_sides_and_a_negative_complete_trial() {
    let run = limit(SECOND, "2..2.25", "0.001");
    assert_eq!(run.exit, 0, "{}", run.line);
    for (from, to) in [
        (r#""verdict":"bracketed""#, r#""verdict":"stable""#),
        (
            r#""stable_through_chi":"2087/1024""#,
            r#""lower":"2087/1024""#,
        ),
        (r#""splits_from_chi":"261/128""#, r#""splits_from_chi":"0""#),
        (r#""requested_width":"1/1000""#, r#""requested_width":"0""#),
        (r#""trial_volume":""#, r#""unverified_volume":""#),
        (r#""hi":-"#, r#""hi":"#),
        (r#""unit":"kT/site""#, r#""unit":"J/mol""#),
        (r#""chains":["#, r#""cloud_temperature":300,"chains":["#),
    ] {
        let changed = run.line.replacen(from, to, 1);
        assert_ne!(changed, run.line);
        assert!(Value::parse(changed.trim_end()).is_ok());
        assert!(validate(&[changed]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
}

#[test]
fn reordered_inputs_and_a_forged_mode_share() {
    let answer = ask(SECOND, "0.01", "2.1");
    let reordered = fchem(&[
        "polymer",
        "solution",
        SECOND,
        "--source",
        "invented solution",
        "--polymer-volume",
        "0.01",
        "--chi",
        "2.1",
        "--solvent-segments",
        "1",
        "--segment-g-mol",
        "100",
    ]);
    assert_eq!(answer.payload(), reordered.payload());
    assert_eq!(
        answer.text("passport.provenance"),
        reordered.text("passport.provenance")
    );
    assert_ne!(
        answer.text("inputs_blake3"),
        reordered.text("inputs_blake3")
    );
    let changed = ask(SECOND, "0.01", "2.2");
    assert_ne!(
        answer.text("passport.provenance"),
        changed.text("passport.provenance")
    );
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = base.join(format!("solution-{}-{t}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let replay = |name: &str, line: &str| {
        let file = dir.join(name);
        let mut output = std::fs::File::create_new(&file).unwrap();
        output.write_all(line.as_bytes()).unwrap();
        output.sync_all().unwrap();
        fchem(&["replay", file.to_str().unwrap()])
    };
    let phases = fchem(&phase_args(SECOND));
    assert_eq!(phases.exit, 0, "{}", phases.line);
    let verified = replay("phases.json", &phases.line);
    assert_eq!(verified.exit, 0, "{}", verified.line);
    let boxes = phases.payload().at("phases.phase_boxes").unwrap().to_json();
    let substitute = if boxes == "1" { "2" } else { "1" };
    let tampered = phases.line.replacen(
        &format!(r#""phase_boxes":{boxes}"#),
        &format!(r#""phase_boxes":{substitute}"#),
        1,
    );
    assert_ne!(phases.line, tampered);
    let forged_phases = replay("wrong-phases.json", &tampered);
    assert_eq!(forged_phases.code(), "FCHEM-GYM-REPLAY-DIFFERS");
    assert!(forged_phases.line.contains("payload.phases.phase_boxes"));
    assert_valid(&[phases.line, verified.line, tampered, forged_phases.line]);
    let bracket = limit(SECOND, "2..2.25", "0.001");
    let coarse = limit(SECOND, "2..2.25", "0.01");
    assert_eq!((bracket.exit, coarse.exit), (0, 0));
    assert_ne!(
        bracket.text("passport.provenance"),
        coarse.text("passport.provenance")
    );
    let original = replay("limit.json", &bracket.line);
    assert_eq!(original.exit, 0, "{}", original.line);
    let forged_limit = bracket.line.replacen(
        r#""splits_from_chi":"261/128""#,
        r#""splits_from_chi":"2089/1024""#,
        1,
    );
    assert_ne!(forged_limit, bracket.line);
    let changed_limit = replay("changed-limit.json", &forged_limit);
    assert_eq!(changed_limit.code(), "FCHEM-GYM-REPLAY-DIFFERS");
    assert!(changed_limit.line.contains("payload.splits_from_chi"));
    assert_valid(&[bracket.line, coarse.line, original.line, changed_limit.line]);
    let same = replay("original.json", &answer.line);
    assert_eq!(same.exit, 0, "{}", same.line);
    let forged = answer
        .line
        .replacen(r#""mode_share":"4/7""#, r#""mode_share":"5/7""#, 1);
    assert_ne!(answer.line, forged);
    let changed_result = replay("changed.json", &forged);
    assert_eq!(changed_result.code(), "FCHEM-GYM-REPLAY-DIFFERS");
    assert!(changed_result.line.contains("payload.chains.1.mode_share"));
    assert_valid(&[
        answer.line,
        reordered.line,
        changed.line,
        same.line,
        changed_result.line,
    ]);
}
