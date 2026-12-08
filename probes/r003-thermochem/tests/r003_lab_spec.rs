#![forbid(unsafe_code)]
#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use mini_json::{JsonValue, parse_json};
use std::process::{Command, Output};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_r003-lab"))
        .args(args)
        .output()
        .expect("run r003-lab")
}

fn record(output: &Output) -> JsonValue {
    let text = std::str::from_utf8(&output.stdout).expect("UTF-8 stdout");
    assert_eq!(text.lines().count(), 1, "one envelope: {text}");
    parse_json(text).expect("valid envelope JSON")
}

fn field<'a>(value: &'a JsonValue, key: &str) -> &'a JsonValue {
    value.get(key).expect(key)
}

fn success(spec: &str) -> JsonValue {
    let output = invoke(&["titrate", "--spec", spec]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    assert_eq!(field(&value, "claim_class").as_str(), Some("Estimated"));
    assert_eq!(field(&value, "admitted").as_bool(), Some(false));
    assert_eq!(field(&value, "writes_to_chemdb").as_bool(), Some(false));
    assert!(field(&value, "grants").as_arr().unwrap().is_empty());
    value
}

fn refusal(args: &[&str], exit: i32, code: &str) {
    let output = invoke(args);
    assert_eq!(
        output.status.code(),
        Some(exit),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    assert_eq!(field(&value, "claim_class").as_str(), Some("Refused"));
    assert_eq!(field(field(&value, "refusal"), "code").as_str(), Some(code));
    assert_eq!(field(&value, "payload"), &JsonValue::Null);
}

#[test]
fn phosphate_curve_closes_charge_and_acid_inventory_at_every_point() {
    let value = success(include_str!("../specs/titration-phosphate.json"));
    let payload = field(&value, "payload");
    let points = field(payload, "points").as_arr().unwrap();
    assert_eq!(points.len(), 8);
    let mut previous = -1.0;
    for point in points {
        let ph = field(point, "ph").as_f64().unwrap();
        assert!(ph > previous);
        previous = ph;
        assert!(field(point, "charge_residual_m").as_f64().unwrap().abs() < 1e-14);
        assert!(
            field(point, "acid_inventory_residual_m")
                .as_f64()
                .unwrap()
                .abs()
                < 1e-14
        );
        assert!(field(point, "ionic_strength_m").as_f64().unwrap() <= 0.05);
        let species = field(point, "acid_species").as_arr().unwrap();
        let acid_sum: f64 = species
            .iter()
            .map(|s| field(s, "concentration_m").as_f64().unwrap())
            .sum();
        assert!((acid_sum - field(point, "total_acid_m").as_f64().unwrap()).abs() < 1e-14);
    }
    // Second half-equivalence is a useful independently known buffer landmark.
    assert!((field(&points[3], "ph").as_f64().unwrap() - 7.198).abs() < 0.001);
    assert_eq!(field(payload, "temperature_k").as_f64(), Some(298.15));
    assert!(
        field(field(&value, "five_explicits"), "regime")
            .as_str()
            .unwrap()
            .contains("0.05 mol/L")
    );
}

#[test]
fn neutral_water_and_closed_carbonate_have_explicit_semantics() {
    let water = success(
        r#"{"schema":"r003.titrate.v1","acid":"acetate","acid_m":0,"acid_ml":25,"base_m":0,"base_ml":[0]}"#,
    );
    let ph = field(
        &field(field(&water, "payload"), "points").as_arr().unwrap()[0],
        "ph",
    )
    .as_f64()
    .unwrap();
    assert!((ph - 13.997 / 2.0).abs() < 1e-13);
    let carbonate = success(
        r#"{"schema":"r003.titrate.v1","acid":"carbonate","acid_m":0.01,"acid_ml":25,"base_m":0.01,"base_ml":[0,12.5,25,37.5,50]}"#,
    );
    let payload = field(&carbonate, "payload");
    assert!(
        field(payload, "scope")
            .as_str()
            .unwrap()
            .contains("no gas exchange")
    );
    assert!(
        field(payload, "parameter_provenance")
            .as_str()
            .unwrap()
            .contains("apparent CO2*")
    );
}

#[test]
fn equivalent_json_file_and_reordered_volumes_share_scientific_identity() {
    let from_file = success(concat!(
        "@",
        env!("CARGO_MANIFEST_DIR"),
        "/specs/titration-phosphate.json"
    ));
    let reordered = success(
        r#"{"base_ml":[87.5,75,62.5,50,37.5,25,12.5,0],"base_m":1e-2,"acid_ml":25,"acid_m":0.010,"acid":"phosphate","schema":"r003.titrate.v1"}"#,
    );
    assert_eq!(
        field(&from_file, "inputs_blake3"),
        field(&reordered, "inputs_blake3")
    );
    assert_eq!(field(&from_file, "payload"), field(&reordered, "payload"));
    let changed = success(
        r#"{"schema":"r003.titrate.v1","acid":"phosphate","acid_m":0.02,"acid_ml":25,"base_m":0.01,"base_ml":[0]}"#,
    );
    assert_ne!(
        field(&from_file, "inputs_blake3"),
        field(&changed, "inputs_blake3")
    );
}

#[test]
fn high_ionic_strength_and_temperature_extrapolation_are_physical_refusals() {
    for spec in [
        r#"{"schema":"r003.titrate.v1","acid":"acetate","acid_m":0,"acid_ml":1,"base_m":1,"base_ml":[1]}"#,
        r#"{"schema":"r003.titrate.v1","acid":"phosphate","acid_m":0.01,"acid_ml":25,"base_m":0.01,"base_ml":[0],"temperature_k":310}"#,
        r#"{"schema":"r003.titrate.v1","acid":"phosphate","acid_m":-0.01,"acid_ml":25,"base_m":0.01,"base_ml":[0]}"#,
    ] {
        refusal(&["titrate", "--spec", spec], 2, "FCHEM-CLM-OUT-OF-REGIME");
    }
}

#[test]
fn specification_errors_are_not_silently_ignored() {
    for spec in [
        r#"{"schema":"r003.titrate.v1","acid":"phosphate","acid_m":0.01,"acid_ml":25,"base_m":0.01,"base_ml":[0,0]}"#,
        r#"{"schema":"r003.titrate.v1","acid":"phosphate","acid_m":0.01,"acid_ml":25,"base_m":0.01,"base_ml":[0],"ionic_strength_m":0}"#,
        r#"{"schema":"r003.titrate.v1","acid":"phosphate","acid_m":0.01,"acid_ml":25,"base_m":0.01,"base_ml":[0],"base_m":1}"#,
        r#"{"schema":"r003.titrate.v1"}"#,
        "[]",
    ] {
        refusal(&["titrate", "--spec", spec], 1, "FCHEM-IO-SCHEMA-INVALID");
    }
    refusal(&["titrate"], 1, "FCHEM-IO-SCHEMA-INVALID");
    refusal(&["titrate", "--mix", "H2:1"], 1, "FCHEM-IO-SCHEMA-INVALID");
    refusal(
        &["reactor", "--mix", "H2:1", "--spec", "{}"],
        1,
        "FCHEM-IO-SCHEMA-INVALID",
    );
}

#[test]
fn titration_has_discovery_and_a_readable_table() {
    let help = record(&invoke(&["--help-json"]));
    assert!(field(&help, "commands").get("titrate").is_some());
    let output = invoke(&[
        "titrate",
        "--spec",
        include_str!("../specs/titration-phosphate.json"),
        "--format",
        "table",
    ]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Estimated"));
    assert!(text.contains("Phosphate") || text.contains("phosphate"));
    assert!(text.contains("ionic strength"));
}
