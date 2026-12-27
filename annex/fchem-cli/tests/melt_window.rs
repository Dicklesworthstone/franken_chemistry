//! Exercise the public command, schema and replay. Pure properties are invented.

mod run;

use std::io::Write;

use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, validate};

const PAIR: &str = "meso melt-window --first A 100 300 200 --second B 100 320 200 --first-share 0.1 0.9 --kelvin 250 310 --source invented";
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

fn run_words(line: &str) -> Ran {
    fchem(&line.split_ascii_whitespace().collect::<Vec<_>>())
}

fn bound(row: &Value, name: &str, expected: f64) {
    let q = row.at(name).unwrap();
    let read = |key: &str| q.get(key).unwrap().to_json().parse::<f64>().unwrap();
    assert!(
        read("lo") <= expected && read("hi") >= expected && read("hi") - read("lo") < 1e-8,
        "{name} {q:?}"
    );
}

#[test]
fn compare_the_same_feeds_in_each_arrangement() {
    let a = run_words(PAIR);
    assert_eq!(a.exit, 0, "{} ms: {}", a.elapsed_ms, a.line);
    assert_eq!(a.text("claim_class"), Some("Estimated"));
    assert_eq!(
        a.envelope.at("passport.authority.admitted"),
        Some(&Value::Null)
    );
    assert!(a.line.contains("NoCalibrationRecord{ideal-binary-melt}"));
    assert_eq!(a.text("payload.inputs.source"), Some("invented"));
    assert_eq!(a.text("payload.comparison"), Some("pooled-higher"));
    assert_eq!(a.text("payload.gain_j_g.min.unit"), Some("J/g"));
    bound(a.payload(), "gain_j_g.min", 20.);
    bound(a.payload(), "gain_j_g.max", 156.93516837342784);
    let kink = a.payload().at("witnesses.2").unwrap();
    assert_eq!(kink.get("at").unwrap().as_str(), Some("hot-second"));
    bound(kink, "first_share", 0.21532415813286077);
    bound(kink, "cold.liquid", 0.);
    bound(kink, "hot.liquid", 1.);
    bound(kink, "pooled_j_g", 200.);
    bound(kink, "gain_j_g", 156.93516837342784);
    let mut lines = vec![a.line];
    for (window, range, verdict) in [
        ("295 310", "0.1 0.9", "both-signs"),
        ("295 310", "1/2 1/2", "separate-higher"),
        ("250 340", "0 1", "equal"),
        ("285 295", "0 1", "pooled-or-equal"),
        ("295 340", "0 1", "separate-or-equal"),
    ] {
        let b = run_words(&PAIR.replace("250 310", window).replace("0.1 0.9", range));
        assert_eq!(b.text("payload.comparison"), Some(verdict), "{}", b.line);
        if verdict == "separate-higher" {
            bound(b.payload(), "witnesses.0.pooled_j_g", 0.);
            bound(b.payload(), "witnesses.0.separate_j_g", 100.);
        }
        lines.push(b.line);
    }
    assert_valid(&lines);
}

#[test]
fn no_implied_units_or_coexistence_fractions() {
    let mut lines = Vec::new();
    for (original, new, code) in [
        ("--source invented", "", USAGE),
        ("--source invented", "--source x --source y", USAGE),
        ("A 100", "B 100", USAGE),
        ("A 100", "A 100g", USAGE),
        ("0.1 0.9", "0.2", USAGE),
        ("0.1 0.9", "1 0", USAGE),
        ("--kelvin", "--temperature", USAGE),
        ("meso melt-window", "meso melt-window word", USAGE),
        ("0.1 0.9", "0 1.1", DOMAIN),
        ("A 100", "A 0", DOMAIN),
        ("300 200", "300 -1", DOMAIN),
        ("250 310", "250 250", DOMAIN),
        ("250 310", "300 310", DOMAIN),
        ("250 310", "250 320", DOMAIN),
        (
            "A 100",
            "A 9999999999999999999999999999999999999999999",
            "FCHEM-NUM-OVERFLOW",
        ),
    ] {
        let r = run_words(&PAIR.replace(original, new));
        assert_eq!(r.exit, if code == USAGE { 1 } else { 2 }, "{}", r.line);
        assert_eq!(r.code(), code, "{}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        if code == DOMAIN {
            assert!(
                r.text("refusal.deciding_experiment")
                    .unwrap()
                    .contains("PROT-DSC-02")
            );
        }
        lines.push(r.line);
    }
    let words: Vec<_> = PAIR.split_ascii_whitespace().collect();
    for invalid in ["   ", "text\ncontrol", &"a".repeat(513)] {
        let mut args = words.clone();
        *args.last_mut().unwrap() = invalid;
        let r = fchem(&args);
        assert_eq!(r.code(), USAGE, "{}", r.line);
        lines.push(r.line);
    }
    let h = fchem(&["meso", "melt-window", "--help"]);
    let help = h.payload().get("arguments").unwrap().to_json();
    for key in [
        "molar mass",
        "J/g",
        "mass fraction",
        "--kelvin",
        "--source",
        "recharge",
    ] {
        assert!(help.contains(key), "{help}");
    }
    lines.push(h.line);
    assert_valid(&lines);
}

#[test]
fn fingerprints_follow_option_groups_and_sources() {
    let a = run_words(PAIR);
    let b = run_words(
        "meso melt-window --source invented --kelvin 250 310 --first-share 0.1 0.9 --second B 100 320 200 --first A 100 300 200",
    );
    let c = run_words(&PAIR.replace("invented", "another"));
    let d = run_words(&PAIR.replace("250 310", "250 311"));
    for run in [&a, &b, &c, &d] {
        assert_eq!(run.exit, 0, "{}", run.line);
        assert!(run.text("inputs_blake3").is_some());
        assert!(run.text("passport.provenance").is_some());
    }
    // Replay retains argument order. The passport groups each flag with its values.
    assert_eq!(a.payload(), b.payload());
    assert_ne!(a.text("inputs_blake3"), b.text("inputs_blake3"));
    assert_eq!(a.text("passport.provenance"), b.text("passport.provenance"));
    for changed in [&c, &d] {
        assert_ne!(a.payload(), changed.payload());
        for key in ["inputs_blake3", "passport.provenance"] {
            assert_ne!(a.text(key), changed.text(key));
        }
    }
    assert_valid(&[a.line, b.line, c.line, d.line]);
}

#[test]
fn reject_inconsistent_signs_units_and_invented_claims() {
    let answer = run_words(PAIR);
    assert_valid(std::slice::from_ref(&answer.line));
    for (before, after) in [
        (
            r#""comparison":"pooled-higher""#,
            r#""comparison":"both-signs""#,
        ),
        (r#""comparison":"pooled-higher""#, r#""comparison":"equal""#),
        (r#""unit":"J/g""#, r#""unit":"J/kg""#),
        (r#""cold":{"liquid":"#, r#""cold":{"other":"#),
        (r#""at":"low""#, r#""at":"middle""#),
        (r#""first_share":{"lo":""#, r#""first_share":{"lo":"X"#),
        (r#""witnesses":["#, r#""recharged":true,"witnesses":["#),
    ] {
        let change = answer.line.replacen(before, after, 1);
        assert_ne!(change, answer.line, "{before}");
        assert!(Value::parse(change.trim_end()).is_ok(), "{change}");
        assert!(validate(&[change]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
}

#[test]
fn a_changed_liquid_fraction_does_not_replay() {
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = base.join(format!("melt-{}-{t}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let record = |name: &str, line: &str| {
        let path = dir.join(name);
        let mut file = std::fs::File::create_new(&path).unwrap();
        file.write_all(line.as_bytes()).unwrap();
        file.sync_all().unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let answer = run_words(PAIR);
    let replay = record("original.json", &answer.line);
    assert_eq!(replay.exit, 0, "{}", replay.line);
    assert_eq!(replay.payload().get("same"), Some(&Value::Bool(true)));
    let changed = answer.line.replacen(
        r#""cold":{"liquid":{"lo":0,"hi":0"#,
        r#""cold":{"liquid":{"lo":0,"hi":1"#,
        1,
    );
    assert_ne!(changed, answer.line);
    let r = record("changed.json", &changed);
    assert_eq!(
        (r.exit, r.code()),
        (2, "FCHEM-GYM-REPLAY-DIFFERS"),
        "{}",
        r.line
    );
    assert!(
        r.line.contains("payload.witnesses.0.cold.liquid.hi"),
        "{}",
        r.line
    );
    assert_valid(&[answer.line, replay.line, r.line]);
}
