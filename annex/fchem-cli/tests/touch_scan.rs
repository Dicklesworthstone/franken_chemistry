//! fc-bd-001-azgys. Exercise capture, mass basis, shape, refusals and the public schema.
#![forbid(unsafe_code)]

mod run;

use fchem_cli::json::Value;
use fchem_elements::codec::document_hash;
use run::{assert_valid, fchem, validate};
use std::io::Write;
use std::process::{Command, Stdio};

const FILE: &str = "docs/examples/pcm-retention.toml";
const DEMO: &str = include_str!("../../../docs/examples/pcm-retention.toml");
const BASE: &str = "meso touch --thickness-mm 20 --conductivity 0.04 --density 100 --heat-capacity 1.5 --start 25.85 --skin 27.85 --resistance 0.03 --source synthetic --seconds 1 60";
const SCAN: &str = "--instantaneous-scan - --cycle 50 --scan-gain 1 --scan-mass-mg 8";

fn pipe(input: &str, options: &str, code: i32) -> (String, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(BASE.split_whitespace())
        .args(options.split_whitespace())
        .args(["--format", "json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(code), "{options}: {text}");
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    let object = Value::parse(&text).unwrap();
    (text, object)
}

fn number(v: &Value, key: &str) -> f64 {
    match v.at(key) {
        Some(Value::Number(s)) => s.parse().unwrap(),
        other => panic!("{key}: {other:?}"),
    }
}

#[test]
fn original_and_remaining_mass_give_one_curve_while_retention_is_four_fifths() {
    let mut lines = Vec::new();
    let file = SCAN.replace(" - ", &format!(" {FILE} "));
    let mut answers = Vec::new();
    for (cycle, mass, basis) in [("0", "10", "original"), ("50", "8", "remaining")] {
        let options = file
            .replace("cycle 50", &format!("cycle {cycle}"))
            .replace("mg 8", &format!("mg {mass}"));
        let args = format!("{BASE} {options}");
        let ran = fchem(&args.split_whitespace().collect::<Vec<_>>());
        assert_eq!(ran.exit, 0, "after {} ms: {}", ran.elapsed_ms, ran.line);
        assert_eq!(ran.code(), "none");
        assert_eq!(ran.text("claim_class"), Some("Estimated"));
        assert_eq!(
            ran.envelope.at("passport.authority.admitted"),
            Some(&Value::Null)
        );
        assert_eq!(ran.payload().get("admitted"), Some(&Value::Bool(false)));
        let digest = format!("b3:{}", document_hash(DEMO.as_bytes()).to_hex());
        assert_eq!(ran.text("payload.scan.input_blake3"), Some(digest.as_str()));
        assert_eq!(
            ran.text("payload.scan.sign_convention"),
            Some("endotherm-positive")
        );
        assert_eq!(
            ran.text("payload.scan.baseline_method"),
            Some("SYNTHETIC matched blank and sensible heat")
        );
        assert_eq!(ran.text("payload.scan.gain_mode"), Some("shared"));
        assert_eq!(
            ran.text("payload.scan.recorded_mass_source"),
            Some("SYNTHETIC net mass after pan tare")
        );
        assert_eq!(ran.text("payload.scan.mass_basis"), Some(basis));
        assert_eq!(ran.text("payload.scan.mass_mg"), Some(mass));
        assert_eq!(ran.text("payload.scan.heat_j_g_current"), Some("10"));
        assert_eq!(number(ran.payload(), "scan.skin_share"), 0.5);
        assert_eq!(number(ran.payload(), "scan.available_kj_m2"), 10.0);
        assert_eq!(number(ran.payload(), "most_kj_m2"), 16.0);
        let after = ran.payload().get("after").unwrap().clone();
        assert!(after.at("0.melted_share").is_none());
        assert!(number(&after, "1.heat_kj_m2") > number(&after, "1.if_no_scan_kj_m2"));
        assert!(number(&after, "1.heat_kj_m2") > number(&after, "1.scan_uptake_kj_m2"));
        let fraction = number(&after, "1.scan_heat_share");
        assert!((number(&after, "1.scan_uptake_kj_m2") - fraction * 20.0).abs() < 0.0001);
        answers.push(after);
        if cycle == "50" {
            let (line, piped) = pipe(DEMO, SCAN, 0);
            for key in ["inputs_blake3", "payload"] {
                assert_eq!(ran.envelope.get(key), piped.get(key), "{key}");
            }
            lines.push(line);
        }
        lines.push(ran.line);
    }
    assert_eq!(answers[0], answers[1]);
    let retention = fchem(&["durability", "retention", FILE]);
    assert_eq!(retention.text("payload.cycles.1.retention.lo"), Some("4/5"));
    lines.push(retention.line);
    assert_valid(&lines);
}

#[test]
fn area_and_sign_alone_do_not_set_the_heat_below_skin_temperature() {
    let early = DEMO.replace(r#"["20", "6", "2"]"#, r#"["10", "6", "2"]"#);
    let late = DEMO.replace(r#"["20", "6", "2"]"#, r#"["30", "6", "2"]"#);
    let inverted = early
        .replace("endotherm-positive", "exotherm-positive")
        .replace(r#""7", "2""#, r#""-3", "2""#)
        .replace(r#""6", "2""#, r#""-2", "2""#);
    let (one, a) = pipe(&early, SCAN, 0);
    let (two, b) = pipe(&late, SCAN, 0);
    let (three, c) = pipe(&inverted, SCAN, 0);
    assert_ne!(a.get("inputs_blake3"), b.get("inputs_blake3"));
    assert_ne!(
        a.at("payload.scan.input_blake3"),
        c.at("payload.scan.input_blake3")
    );
    assert_eq!(a.at("payload.after"), c.at("payload.after"));
    // Same triangle area. At 20 s, the missing upper triangle of the
    // early scan is one third of the whole. The late prefix is one third.
    assert!((number(&a, "payload.scan.skin_share") - 2.0 / 3.0).abs() < 1e-10);
    assert!((number(&b, "payload.scan.skin_share") - 1.0 / 3.0).abs() < 1e-10);
    assert!(number(&a, "payload.after.1.heat_kj_m2") > number(&b, "payload.after.1.heat_kj_m2"));
    assert_valid(&[one, two, three]);
}

#[test]
fn missing_weighing_is_explicit_and_synthetic_evidence_cannot_be_promoted() {
    let unweighed = DEMO.replace("remaining_mass_mg = [\"8\", \"8\"]\n", "");
    let (line, v) = pipe(&unweighed, &SCAN.replace("gain 1", "gain 0.99"), 0);
    assert_eq!(
        v.at("payload.scan.mass_basis").and_then(Value::as_str),
        Some("assumed")
    );
    assert_eq!(v.at("payload.scan.mass_support_mg"), Some(&Value::Null));
    assert_eq!(
        v.at("payload.scan.heat_j_g_current")
            .and_then(Value::as_str),
        Some("99/10")
    );
    assert_valid(std::slice::from_ref(&line));
    for (from, to) in [
        (
            r#""source_documents_verified":false"#,
            r#""source_documents_verified":true"#,
        ),
        (r#""mass_basis":"assumed""#, r#""mass_basis":"measured""#),
        (r#""mass_basis":"assumed""#, r#""mass_basis":"remaining""#),
        (
            r#""mass_support_mg":null"#,
            r#""mass_support_mg":{"lo":"8","hi":"8"}"#,
        ),
        (r#""scan_heat_share":"#, r#""melted_share":"#),
        (
            r#""assumption":"instantaneous heating""#,
            r#""assumption":"equilibrium""#,
        ),
        (r#""scan_heat_share":"#, r#""scan_heat_share":1.1,"other":"#),
    ] {
        let fake = line.replacen(from, to, 1);
        assert_ne!(line, fake);
        assert!(validate(&[fake]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
}

#[test]
fn option_help_explains_the_two_different_mass_bases() {
    let touch = fchem(&["meso", "touch", "--help"]);
    let retention = fchem(&["durability", "retention", "--help"]);
    for (ran, options) in [
        (
            &touch,
            &[
                "--instantaneous-scan",
                "--cycle",
                "--scan-gain",
                "--scan-mass-mg",
            ][..],
        ),
        (&retention, &["FILE", "--through-k"][..]),
    ] {
        assert_eq!(ran.exit, 0, "{}", ran.line);
        let help = ran
            .payload()
            .get("arguments")
            .and_then(Value::as_array)
            .unwrap();
        for name in options {
            assert!(
                help.iter()
                    .filter_map(Value::as_str)
                    .any(|s| s.split_whitespace().next() == Some(*name)),
                "{name}: {}",
                ran.line
            );
        }
    }
    assert!(touch.line.contains("remaining_mass_mg"));
    assert!(retention.line.contains("original mass"));
    assert_valid(&[touch.line, retention.line]);
}

#[test]
fn replay_checks_the_curve_and_rejects_the_missing_stdin() {
    let started_ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let folder = base.join(format!("touch-scan-{}-{started_ns}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let save = |path: std::path::PathBuf, line: &str| {
        let mut file = std::fs::File::create_new(&path).unwrap();
        file.write_all(line.as_bytes()).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let args = format!("{BASE} {}", SCAN.replace(" - ", &format!(" {FILE} ")));
    let answer = fchem(&args.split_whitespace().collect::<Vec<_>>());
    assert_eq!(answer.exit, 0, "{}", answer.line);
    let again = fchem(&["replay", &save(folder.join("original.json"), &answer.line)]);
    assert_eq!(again.exit, 0, "{}", again.line);
    assert_eq!(again.payload().get("same"), Some(&Value::Bool(true)));
    let changed = answer
        .line
        .replace(r#""heat_j_g_current":"10""#, r#""heat_j_g_current":"11""#);
    assert_ne!(changed, answer.line);
    let differs = fchem(&["replay", &save(folder.join("changed.json"), &changed)]);
    assert_eq!(
        (differs.exit, differs.code()),
        (2, "FCHEM-GYM-REPLAY-DIFFERS"),
        "{}",
        differs.line
    );
    assert!(
        differs.line.contains("payload.scan.heat_j_g_current"),
        "{}",
        differs.line
    );
    let (piped, _) = pipe(DEMO, SCAN, 0);
    let unknown = fchem(&["replay", &save(folder.join("piped.json"), &piped)]);
    assert_eq!(
        (unknown.exit, unknown.code()),
        (2, "FCHEM-GYM-REPLAY-INCOMPLETE"),
        "{}",
        unknown.line
    );
    assert_valid(&[answer.line, again.line, differs.line, piped, unknown.line]);
}

#[test]
fn local_power_and_input_basis_must_be_identified_before_contact() {
    let bad = "FCHEM-PROT-EXTRACT-UNDEFINED";
    let mass = "FCHEM-PROT-MASS-MISSING";
    let missing = "FCHEM-ID-MISSING-AXIS";
    let negative = DEMO.replace(r#"["40", "2", "2"]"#, r#"["40", "1", "2"]"#);
    let mut lines = Vec::new();
    for (text, options, code) in [
        (negative, SCAN.to_owned(), bad),
        (
            DEMO.replace(
                r#"window_correction_mj = ["0", "0"]"#,
                r#"window_correction_mj = ["0", "1"]"#,
            ),
            SCAN.to_owned(),
            bad,
        ),
        (
            DEMO.replace(
                r#"indicated_mj = ["0", "0"]"#,
                r#"indicated_mj = ["0", "1"]"#,
            ),
            SCAN.to_owned(),
            bad,
        ),
        (
            DEMO.replace(r#"["20", "6", "2"]"#, r#"["20", "2", "2"]"#),
            SCAN.to_owned(),
            bad,
        ),
        (DEMO.to_owned(), SCAN.replace("mg 8", "mg 10"), mass),
        (DEMO.to_owned(), SCAN.replace("cycle 50", "cycle 0"), mass),
        (
            DEMO.to_owned(),
            SCAN.replace("cycle 50", "cycle 5"),
            missing,
        ),
        (DEMO.to_owned(), SCAN.replace("gain 1", "gain 1.02"), bad),
        (
            DEMO.replace("whole-composite", "core"),
            SCAN.to_owned(),
            missing,
        ),
    ] {
        let (line, v) = pipe(&text, &options, 2);
        assert_eq!(
            v.at("refusal.code").and_then(Value::as_str),
            Some(code),
            "{line}"
        );
        assert_eq!(v.get("payload"), Some(&Value::Null));
        lines.push(line);
    }
    for options in [
        SCAN.replace("--cycle 50", ""),
        SCAN.replace("--scan-mass-mg 8", ""),
        SCAN.replace("--scan-gain 1", ""),
        SCAN.replace("cycle 50", "cycle 050"),
        format!("{SCAN} --pcm-share 0.1 --melting 26 28 --fusion-heat 100"),
        format!("{SCAN} --scan-mass-mg 8"),
    ] {
        let (line, v) = pipe(DEMO, &options, 1);
        assert_eq!(
            v.at("refusal.code").and_then(Value::as_str),
            Some("FCHEM-IO-SCHEMA-INVALID")
        );
        lines.push(line);
    }
    assert_valid(&lines);
}
