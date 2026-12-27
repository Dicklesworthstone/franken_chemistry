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
    let answer = run_words(&PAIR.replace("100 300 200", "100g/mol 300K 200J/g"));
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

#[test]
fn a_celsius_slip_can_erase_a_real_gain_in_the_requested_model() {
    // 3y0c4. The supplied numbers are an example, not a measured result.
    let calculate = |a: &str, b: &str, temperatures: &str| {
        run_words(&format!(
            "meso melt-window --first A 254.50 {a} 244 --second B 282.55 {b} 247 --first-share 0.5 0.5 --kelvin {temperatures} --source example"
        ))
    };
    let good = calculate("301.35", "309.75", "293.15 308.15");
    assert_eq!(good.exit, 0, "{}", good.line);
    assert_eq!(good.text("payload.comparison"), Some("pooled-higher"));
    bound(good.payload(), "pooled_j_g.min", 245.5);
    bound(good.payload(), "separate_j_g.max", 122.);
    bound(good.payload(), "gain_j_g.min", 123.5);
    let mut lines = vec![good.line];
    for (points, interval) in [(true, false), (false, true), (true, true)] {
        let (a, b) = if points {
            ("28.2", "36.6")
        } else {
            ("301.35", "309.75")
        };
        let r = calculate(a, b, if interval { "20 35" } else { "293.15 308.15" });
        assert_eq!((r.exit, r.code()), (1, USAGE), "{}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        let why = r.text("refusal.what").unwrap();
        let fix = r.text("refusal.fix").unwrap();
        assert!(why.contains("200 K"), "{why}");
        for (active, option, suggestion) in [
            (points, "--first", "28.2 °C is 301.35 K"),
            (points, "--second", "36.6 °C is 309.75 K"),
            (interval, "--kelvin", "20 °C is 293.15 K"),
            (interval, "--kelvin", "35 °C is 308.15 K"),
        ] {
            assert_eq!(why.contains(option), active, "{why}");
            assert_eq!(fix.contains(suggestion), active, "{fix}");
        }
        lines.push(r.line);
    }
    // If these really are cold materials, keep both zero and nonzero results.
    let confirmed = calculate("28.2K", "36.6K", "20K 35K");
    assert_eq!(confirmed.exit, 0, "{}", confirmed.line);
    bound(confirmed.payload(), "gain_j_g.min", 0.003836393544035615);
    let cold = calculate("301.35", "309.75", "20K 35K");
    let hot = calculate("28.2K", "36.6K", "293.15 308.15");
    for r in [cold, hot] {
        assert_eq!(r.text("payload.comparison"), Some("equal"), "{}", r.line);
        bound(r.payload(), "pooled_j_g.max", 0.);
        bound(r.payload(), "separate_j_g.max", 0.);
        lines.push(r.line);
    }
    lines.push(confirmed.line);
    assert_valid(&lines);
}

#[test]
fn every_low_temperature_needs_its_own_unit() {
    let ok = run_words(&PAIR.replace("250 310", "200 310"));
    assert_eq!(ok.exit, 0, "{}", ok.line);
    let mut lines = vec![ok.line];
    for (from, to, field, tip) in [
        ("100 300", "100 1/2", "--first", "0.5 °C is 273.65 K"),
        (
            "100 320",
            "100 199.999",
            "--second",
            "199.999 °C is 473.149 K",
        ),
        ("250 310", "150K 175", "--kelvin", "175 °C is 448.15 K"),
        ("250 310", "100 310", "--kelvin", "100 °C is 373.15 K"),
    ] {
        let r = run_words(&PAIR.replace(from, to));
        assert_eq!(r.code(), USAGE, "{}", r.line);
        assert!(r.text("refusal.what").unwrap().contains(field));
        assert!(r.text("refusal.fix").unwrap().contains(tip));
        lines.push(r.line);
    }
    let marked = run_words(&PAIR.replace("250 310", "399/2K 310"));
    assert_eq!(
        marked.text("payload.inputs.cold_k"),
        Some("199.5"),
        "{}",
        marked.line
    );
    let normal = run_words(PAIR);
    let other = run_words(
        &PAIR
            .replace("100 300", "100 300K")
            .replace("250 310", "250K 310K"),
    );
    assert_eq!(normal.payload(), other.payload());
    assert_ne!(normal.text("inputs_blake3"), other.text("inputs_blake3"));
    assert_ne!(
        normal.text("passport.provenance"),
        other.text("passport.provenance")
    );
    for (from, to) in [
        ("100 300", "100 28.2C"),
        ("250 310", "20KK 35K"),
        ("100 300", "100 K"),
        ("250 310", "20k 35K"),
        ("100 300", "100K 300"),
        ("0.1 0.9", "0.1K 0.9"),
    ] {
        let r = run_words(&PAIR.replace(from, to));
        assert_eq!(r.code(), USAGE, "{}", r.line);
        lines.push(r.line);
    }
    for (from, to) in [
        ("250 310", "0K 310"),
        ("100 320", "100 -1K"),
        ("250 310", "150K 100K"),
    ] {
        let r = run_words(&PAIR.replace(from, to));
        assert_eq!(r.code(), DOMAIN, "{}", r.line);
        lines.push(r.line);
    }
    lines.extend([normal.line, other.line, marked.line]);
    assert_valid(&lines);
}

#[test]
fn a_single_heat_in_joules_per_kg_can_reverse_the_ranking() {
    let point = PAIR.replace("0.1 0.9", "0.5 0.5");
    let warm = point.replace("250 310", "295 310");
    let a = run_words(&warm);
    let b = run_words(&warm.replace("300 200", "300 200000J/g"));
    let c = run_words(&point);
    let d = run_words(&point.replace("100 ", "0.1g/mol "));
    for (r, sign, gain) in [
        (&a, "separate-higher", -100.),
        (&b, "pooled-higher", 100.),
        (&c, "pooled-higher", 100.),
        (&d, "separate-higher", -100.),
    ] {
        assert_eq!(r.exit, 0, "{}", r.line);
        assert_eq!(r.text("payload.comparison"), Some(sign));
        bound(r.payload(), "gain_j_g.min", gain);
    }
    assert_eq!(b.text("payload.inputs.first.fusion_j_g"), Some("200000"));
    assert_eq!(d.text("payload.inputs.second.g_mol"), Some("0.1"));
    let mut lines = vec![a.line, b.line, c.line, d.line];
    for (from, to, field, fix) in [
        (
            "300 200",
            "300 200000",
            "--first heat",
            "200000 J/kg is 200 J/g",
        ),
        (
            "320 200",
            "320 3000.000001",
            "--second heat",
            "3000.000001 J/kg is 3.000000001 J/g",
        ),
        (
            "100 300",
            "0.999999 300",
            "--first molar",
            "0.999999 kg/mol is 999.999 g/mol",
        ),
        (
            "100 320",
            "1/10 320",
            "--second molar",
            "0.1 kg/mol is 100 g/mol",
        ),
        (
            "300 200",
            "300 200J/kg",
            "--first heat",
            "200 J/kg is 0.2 J/g",
        ),
        (
            "100 320",
            "1kg/mol 320",
            "--second molar",
            "1 kg/mol is 1000 g/mol",
        ),
    ] {
        let bad = run_words(&warm.replace(from, to));
        assert_eq!((bad.exit, bad.code()), (1, USAGE), "{}", bad.line);
        assert_eq!(bad.payload(), &Value::Null);
        assert!(
            bad.text("refusal.what").unwrap().contains(field),
            "{}",
            bad.line
        );
        assert!(
            bad.text("refusal.fix").unwrap().contains(fix),
            "{}",
            bad.line
        );
        lines.push(bad.line);
    }
    assert_valid(&lines);
}

#[test]
fn confirming_a_feed_changes_neither_its_value_nor_the_other_feeds_checks() {
    let bare = PAIR.replace("100 ", "1 ").replace(" 200 ", " 3000 ");
    let stamped = bare
        .replace(" 1 ", " 1g/mol ")
        .replace(" 3000 ", " 3000J/g ");
    let a = run_words(&bare);
    let b = run_words(&stamped);
    assert_eq!(a.exit, 0, "{}", a.line);
    assert_eq!(a.payload(), b.payload(), "{}", b.line);
    assert_ne!(a.text("inputs_blake3"), b.text("inputs_blake3"));
    assert_ne!(a.text("passport.provenance"), b.text("passport.provenance"));
    let mixed = run_words(
        &PAIR
            .replace("100 300 200", "1/10g/mol 300K 200000")
            .replace("100 320 200", "0.1 46.85 200000J/g"),
    );
    assert_eq!((mixed.exit, mixed.code()), (1, USAGE));
    let what = mixed.text("refusal.what").unwrap();
    for field in ["--first heat", "--second molar", "--second melting"] {
        assert!(what.contains(field), "{what}");
    }
    assert!(
        !what.contains("--first molar") && !what.contains("--second heat"),
        "{what}"
    );
    let fix = mixed.text("refusal.fix").unwrap();
    for tip in ["append g/mol", "append J/g", "46.85 °C is 320 K"] {
        assert!(fix.contains(tip), "{fix}");
    }
    let mut lines = vec![a.line, b.line, mixed.line];
    for (from, to, code) in [
        ("100 300", "0g/mol 300", DOMAIN),
        ("320 200", "320 -1J/g", DOMAIN),
        ("100 320", "1g/molg/mol 320", USAGE),
        ("300 200", "300 200J/gJ/g", USAGE),
        ("300 200", "300 200g/mol", USAGE),
        ("0.1 0.9", "0.1g/mol 0.9", USAGE),
    ] {
        let r = run_words(&PAIR.replace(from, to));
        assert_eq!(r.code(), code, "{}", r.line);
        lines.push(r.line);
    }
    let help = fchem(&["meso", "melt-window", "--help"]);
    assert!(help.line.contains("0.1 kg/mol is 100 g/mol"));
    assert!(help.line.contains("200000 J/kg is 200 J/g"));
    lines.push(help.line);
    assert_valid(&lines);
}
