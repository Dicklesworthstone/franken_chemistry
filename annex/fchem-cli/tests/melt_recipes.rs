//! Public whole-step search, provenance and replay with invented properties.

mod run;

use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, validate};
use std::io::Write;

const BASE: &str = "meso melt-recipes --first A 100 300 200 --second B 100 320 200 --batch-g 100 --step-g 1 --error-g 0.5 --window 250 310 110 --window 310 330 65 --source invented";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";

fn run_words(line: &str) -> Ran {
    fchem(&line.split_ascii_whitespace().collect::<Vec<_>>())
}

#[test]
fn user_can_check_the_example_with_the_forward_command() {
    let answer = run_words(BASE);
    assert_eq!(answer.exit, 0, "{} ms: {}", answer.elapsed_ms, answer.line);
    assert_eq!(answer.text("claim_class"), Some("Estimated"));
    assert_eq!(
        answer.envelope.at("passport.authority.admitted"),
        Some(&Value::Null)
    );
    assert!(
        answer
            .line
            .contains("NoCalibrationRecord{ideal-binary-melt}")
    );
    let record = answer.payload();
    assert_eq!(record.at("batch_steps").unwrap().to_json(), "100");
    assert_eq!(record.at("bands.1.low").unwrap().to_json(), "13");
    assert_eq!(record.at("bands.1.high").unwrap().to_json(), "14");
    assert_eq!(answer.text("payload.bands.1.pooled"), Some("covers"));
    assert_eq!(answer.text("payload.bands.1.separate"), Some("can-miss"));
    assert_eq!(answer.text("payload.bands.3.separate"), Some("covers"));
    let example = record.at("bands.1.example").unwrap();
    let get = |key| example.at(key).unwrap().as_str().unwrap();
    assert_eq!((get("first_g"), get("second_g")), ("13", "87"));
    let lo = get("first_share.lo");
    let hi = get("first_share.hi");
    assert_eq!((lo, hi), ("0.125", "0.135"));
    let mut lines = vec![];
    for (i, span) in ["250 310", "310 330"].iter().enumerate() {
        let command = format!(
            "meso melt-window --first A 100 300 200 --second B 100 320 200 --first-share {lo} {hi} --kelvin {span} --source invented"
        );
        let direct = run_words(&command);
        assert_eq!(direct.exit, 0, "{}", direct.line);
        let row = example.at(&format!("minima.{i}")).unwrap();
        assert_eq!(row.get("pooled_j_g"), direct.payload().at("pooled_j_g.min"));
        let q = row
            .get("separate_j_g")
            .unwrap()
            .as_str()
            .unwrap()
            .parse::<f64>()
            .unwrap();
        let isolated = direct.payload().at("separate_j_g.min").unwrap();
        let read = |key| isolated.get(key).unwrap().to_json().parse::<f64>().unwrap();
        assert!(read("lo") <= q && q <= read("hi"));
        lines.push(direct.line);
    }
    let help = fchem(&["meso", "melt-recipes", "--help"]);
    let desc = help.payload().get("arguments").unwrap().to_json();
    for key in [
        "--batch-g",
        "--step-g",
        "--error-g",
        "--window",
        "--source",
        "J/g",
        "independently",
    ] {
        assert!(desc.contains(key), "{desc}");
    }
    lines.extend([answer.line, help.line]);
    assert_valid(&lines);
}

#[test]
fn order_of_windows_matters_but_location_of_named_inputs_does_not() {
    let a = run_words(BASE);
    let b = run_words(
        "meso melt-recipes --window 250 310 110 --source invented --step-g 1 --second B 100 320 200 --error-g 0.5 --window 310 330 65 --batch-g 100 --first A 100 300 200",
    );
    let c = run_words(&BASE.replace(
        "250 310 110 --window 310 330 65",
        "310 330 65 --window 250 310 110",
    ));
    let d = run_words(&BASE.replace("invented", "hypothetical"));
    let wider = run_words(&BASE.replace("0.5", "2"));
    let mut rows = Vec::new();
    assert_eq!(a.payload(), b.payload());
    assert_ne!(a.text("inputs_blake3"), b.text("inputs_blake3"));
    assert_eq!(a.text("passport.provenance"), b.text("passport.provenance"));
    assert_eq!(
        c.text("payload.bands.1.example.minima.0.separate_j_g"),
        Some("173")
    );
    assert_eq!(wider.text("payload.bands.1.pooled"), Some("can-miss"));
    assert_eq!(wider.text("payload.bands.1.separate"), Some("covers"));
    assert_eq!(wider.payload().at("bands.1.low").unwrap().to_json(), "57");
    for changed in [c, d, wider] {
        assert_eq!(changed.exit, 0, "{}", changed.line);
        assert_ne!(a.payload(), changed.payload());
        for key in ["inputs_blake3", "passport.provenance"] {
            assert_ne!(a.text(key), changed.text(key));
        }
        rows.push(changed.line);
    }
    rows.extend([a.line, b.line]);
    assert_valid(&rows);
}

#[test]
fn no_missing_tolerance_or_silent_drop_of_a_bad_window() {
    let mut lines = Vec::new();
    for (old, new, code) in [
        ("--step-g 1", "", USAGE),
        ("--error-g 0.5", "", USAGE),
        ("--source invented", "", USAGE),
        ("--window 250 310 110 --window 310 330 65", "", USAGE),
        ("--error-g 0.5", "--error-g 1 --error-g 2", USAGE),
        ("310 330 65", "310 330", USAGE),
        ("310 330 65", "310 330 65J/kg", USAGE),
        ("--first A", "--first B", USAGE),
        ("100 300", "100g 300", USAGE),
        ("--batch-g 100", "--batch-g 99.99", DOMAIN),
        ("310 330 65", "310 310 65", DOMAIN),
        ("310 330 65", "310 330 -1", DOMAIN),
        ("250 310", "300 310", DOMAIN),
        ("--error-g 0.5", "--error-g 50", DOMAIN),
        ("--step-g 1", "--step-g 0.00000001", DOMAIN),
        (
            "--batch-g 100",
            "--batch-g 1000000000000000000000000000000000000000",
            "FCHEM-NUM-OVERFLOW",
        ),
    ] {
        let bad = run_words(&BASE.replace(old, new));
        assert_eq!(bad.code(), code, "{}", bad.line);
        assert_eq!(bad.exit, if code == USAGE { 1 } else { 2 });
        assert_eq!(bad.payload(), &Value::Null);
        if code == USAGE {
            assert!(
                bad.text("refusal.fix")
                    .unwrap()
                    .contains("meso melt-recipes")
            );
        } else if code == DOMAIN {
            assert!(
                bad.text("refusal.deciding_experiment")
                    .unwrap()
                    .contains("PROT-DSC-02")
            );
        }
        lines.push(bad.line);
    }
    let nine = run_words(&format!("{BASE}{}", " --window 250 310 1".repeat(7)));
    assert_eq!(nine.code(), USAGE);
    lines.push(nine.line);
    assert_valid(&lines);
}

#[test]
fn shape_and_replay_catch_changed_status_or_bounds() {
    let a = run_words(BASE);
    for (before, after) in [
        (r#""pooled":"covers""#, r#""pooled":"safe""#),
        (r#""separate":"can-miss""#, r#""separate":true"#),
        (r#""low":1,"#, r#""low":-1,"#),
        (r#""unit":"J/g""#, r#""unit":"J/kg""#),
        (r#""error_g":"0.5""#, r#""error_g":"-1""#),
        (r#""minima":["#, r#""admitted":true,"minima":["#),
    ] {
        let changed = a.line.replacen(before, after, 1);
        assert_ne!(changed, a.line, "{before}");
        assert!(Value::parse(changed.trim()).is_ok());
        assert!(validate(&[changed]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).unwrap();
    let when = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let replay = |tag: &str, content: &str| {
        let path = dir.join(format!("doses-{}-{when}-{tag}.json", std::process::id()));
        let mut f = std::fs::File::create_new(&path).unwrap();
        f.write_all(content.as_bytes()).unwrap();
        f.sync_all().unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let original = replay("exact", &a.line);
    assert_eq!(original.payload().get("same"), Some(&Value::Bool(true)));
    let changed = a.line.replacen(r#""high":14,"#, r#""high":15,"#, 1);
    assert_ne!(changed, a.line);
    let wrong = replay("widened", &changed);
    assert_eq!((wrong.exit, wrong.code()), (2, "FCHEM-GYM-REPLAY-DIFFERS"));
    assert!(wrong.line.contains("payload.bands.1.high"));
    assert_valid(&[a.line, original.line, wrong.line]);
}

#[test]
fn confirming_one_window_does_not_clear_the_next_or_a_feed() {
    let marked = BASE.replace("250 310 110", "150K 310 110");
    let ok = run_words(&marked);
    assert_eq!(ok.exit, 0, "{}", ok.line);
    assert_eq!(ok.text("payload.inputs.windows.0.cold_k"), Some("150"));
    let bad = run_words(
        &marked
            .replace("310 330 65", "20 35 65")
            .replace("100 300", "100 28.2"),
    );
    assert_eq!((bad.exit, bad.code()), (1, USAGE), "{}", bad.line);
    let what = bad.text("refusal.what").unwrap();
    assert!(
        what.contains("--first") && what.contains("--window #2") && !what.contains("--window #1"),
        "{what}"
    );
    let fix = bad.text("refusal.fix").unwrap();
    for tag in [
        "28.2 °C is 301.35 K",
        "20 °C is 293.15 K",
        "35 °C is 308.15 K",
        "meso melt-recipes",
    ] {
        assert!(fix.contains(tag), "{fix}");
    }
    assert!(!fix.contains("150 °C"));
    let typed = run_words(&BASE.replace("310 330 65", "310 330 65K"));
    assert_eq!(typed.code(), USAGE);
    let negative = run_words(&BASE.replace("250 310", "-10 310"));
    assert_eq!(negative.code(), DOMAIN);
    assert!(
        negative
            .text("refusal.fix")
            .unwrap()
            .contains("-10 °C is 263.15 K")
    );
    assert_valid(&[ok.line, bad.line, typed.line, negative.line]);
}

#[test]
fn the_requested_window_heat_can_also_arrive_in_joules_per_kg() {
    let first = BASE.replace("250 310 110", "250 310 110000J/g");
    let slipped = run_words(
        &first
            .replace("310 330 65", "310 330 65000")
            .replace("100 300", "0.1 300")
            .replace("320 200", "320 200000J/kg"),
    );
    assert_eq!(
        (slipped.exit, slipped.code()),
        (1, USAGE),
        "{}",
        slipped.line
    );
    assert_eq!(slipped.payload(), &Value::Null);
    let what = slipped.text("refusal.what").unwrap();
    for field in ["--window #2 minimum", "--first molar", "--second heat"] {
        assert!(what.contains(field), "{what}");
    }
    assert!(!what.contains("--window #1"));
    let fix = slipped.text("refusal.fix").unwrap();
    for tip in [
        "65000 J/kg is 65 J/g",
        "0.1 kg/mol is 100 g/mol",
        "200000 J/kg is 200 J/g",
        "meso melt-recipes",
    ] {
        assert!(fix.contains(tip), "{fix}");
    }
    let high = run_words(&first);
    assert_eq!(high.exit, 0, "{}", high.line);
    assert_eq!(
        high.text("payload.inputs.windows.0.minimum_j_g"),
        Some("110000")
    );
    assert_eq!(high.text("payload.bands.0.pooled"), Some("can-miss"));
    let edge = run_words(&BASE.replace("310 330 65", "310 330 3000"));
    assert_eq!(edge.exit, 0, "{}", edge.line);
    let plain = run_words(&BASE.replace("310 330 65", "310 330 0"));
    let marked = run_words(
        &BASE
            .replace("310 330 65", "310 330 0J/g")
            .replace("310 110", "310 110J/g"),
    );
    assert_eq!(plain.exit, 0, "{}", plain.line);
    assert_eq!(plain.payload(), marked.payload(), "{}", marked.line);
    assert_ne!(plain.text("inputs_blake3"), marked.text("inputs_blake3"));
    let negative = run_words(&BASE.replace("310 330 65", "310 330 -1J/g"));
    assert_eq!(negative.code(), DOMAIN);
    let grams = run_words(&BASE.replace("--step-g 1", "--step-g 1g/mol"));
    assert_eq!(grams.code(), USAGE);
    let help = fchem(&["meso", "melt-recipes", "--help"]);
    assert!(help.line.contains("each minimum above 3000 J/g"));
    assert_valid(&[
        slipped.line,
        high.line,
        edge.line,
        plain.line,
        marked.line,
        negative.line,
        grams.line,
        help.line,
    ]);
}
