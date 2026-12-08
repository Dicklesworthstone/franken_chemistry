#![forbid(unsafe_code)]

#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use mini_json::{JsonValue, parse_json};
use std::process::Command;

fn invoke(mode: &str, mixture: &str, samples: &str) -> JsonValue {
    let output = Command::new(env!("CARGO_BIN_EXE_r003-lab"))
        .args([
            "reactor",
            "--mode",
            mode,
            "--mix",
            mixture,
            "--t-k",
            "1000",
            "--t-end-s",
            "1e-10",
            "--samples",
            samples,
            "--format",
            "json",
        ])
        .output()
        .expect("run r003-lab");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let text = std::str::from_utf8(&output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1);
    parse_json(text).expect("one valid JSON envelope")
}

fn field<'a>(value: &'a JsonValue, key: &str) -> &'a JsonValue {
    value.get(key).expect(key)
}

fn number(value: &JsonValue, key: &str) -> f64 {
    let number = field(value, key).as_f64().expect(key);
    assert!(number.is_finite());
    number
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-10 * expected.abs().max(1e-100),
        "actual={actual:e}, expected={expected:e}"
    );
}

fn verify_endpoints(value: &JsonValue, count: usize) {
    let payload = field(value, "payload");
    let history = field(payload, "trajectory");
    assert_eq!(
        field(history, "schema").as_str(),
        Some("fchem.reactor-trajectory.v1")
    );
    let species = field(history, "species").as_arr().unwrap();
    let samples = field(history, "samples").as_arr().unwrap();
    assert_eq!(samples.len(), count);
    assert_eq!(number(history, "sample_count"), count as f64);
    assert!(samples.len() <= 1001);
    assert_eq!(number(&samples[0], "time_s"), 0.0);
    assert_eq!(number(&samples[0], "temperature_k"), 1000.0);
    assert_eq!(number(samples.last().unwrap(), "time_s"), 1e-10);
    close(
        number(history, "maximum_sample_interval_s"),
        1e-10 / (count - 1) as f64,
    );
    for pair in samples.windows(2) {
        assert!(number(&pair[1], "time_s") > number(&pair[0], "time_s"));
    }
    for sample in samples {
        let amounts = field(sample, "amounts_mol").as_arr().unwrap();
        assert_eq!(amounts.len(), species.len());
        assert!(
            amounts
                .iter()
                .all(|a| a.as_f64().unwrap().is_finite() && a.as_f64().unwrap() >= 0.0)
        );
        assert!(number(sample, "volume_m3") > 0.0);
        assert!(number(sample, "pressure_pa") > 0.0);
        assert!(number(sample, "temperature_k") > 0.0);
    }
    let initial_amounts = field(&samples[0], "amounts_mol").as_arr().unwrap();
    let initial_feed = field(payload, "initial_mixture_mol");
    for (name, amount) in species.iter().zip(initial_amounts) {
        let expected = initial_feed
            .get(name.as_str().unwrap())
            .and_then(JsonValue::as_f64)
            .unwrap_or(0.0);
        assert_eq!(amount.as_f64(), Some(expected));
    }
    let last = samples.last().unwrap();
    let final_state = field(payload, "state");
    for axis in ["temperature_k", "pressure_pa", "volume_m3"] {
        assert_eq!(field(last, axis), field(final_state, axis));
    }
    let final_amounts = field(last, "amounts_mol").as_arr().unwrap();
    let final_species = field(final_state, "species").as_arr().unwrap();
    for ((name, amount), row) in species.iter().zip(final_amounts).zip(final_species) {
        assert_eq!(name, field(row, "species"));
        assert_eq!(amount, field(row, "amount_mol"));
    }
    let peak = field(history, "sampled_peak");
    let peak_index = number(peak, "sample_index") as usize;
    assert!(peak_index < samples.len());
    assert_eq!(
        field(peak, "temperature_k"),
        field(&samples[peak_index], "temperature_k")
    );
    assert_eq!(field(peak, "time_s"), field(&samples[peak_index], "time_s"));
    assert!(number(peak, "temperature_k") >= number(final_state, "temperature_k"));
    assert!(
        samples
            .iter()
            .all(|s| number(s, "temperature_k") <= number(peak, "temperature_k"))
    );
    assert!(
        samples[..peak_index]
            .iter()
            .all(|s| number(s, "temperature_k") < number(peak, "temperature_k"))
    );
    assert_eq!(
        field(peak, "continuous_maximum_claimed").as_bool(),
        Some(false)
    );
    assert!(
        field(history, "sampling_caveat")
            .as_str()
            .unwrap()
            .contains("between samples")
    );
    assert_eq!(field(value, "claim_class").as_str(), Some("Estimated"));
    assert_eq!(field(value, "admitted").as_bool(), Some(false));
}

#[test]
fn isochoric_history_retains_every_state_and_original_volume() {
    let value = invoke("uv", "H2:2,O2:1,N2:7", "4");
    verify_endpoints(&value, 5);
    let samples = field(field(field(&value, "payload"), "trajectory"), "samples")
        .as_arr()
        .unwrap();
    let initial_volume = number(&samples[0], "volume_m3");
    assert!(
        samples
            .iter()
            .all(|s| number(s, "volume_m3") == initial_volume)
    );
}

#[test]
fn isobaric_reactive_history_retains_pressure_and_changing_volume() {
    let value = invoke("hp", "H2:2,O:1,N2:7", "3");
    verify_endpoints(&value, 4);
    let samples = field(field(field(&value, "payload"), "trajectory"), "samples")
        .as_arr()
        .unwrap();
    for sample in samples {
        close(number(sample, "pressure_pa"), 101325.0);
    }
    assert_ne!(
        field(&samples[0], "volume_m3"),
        field(samples.last().unwrap(), "volume_m3")
    );
}

#[test]
fn complete_history_is_invariant_to_mixture_input_order() {
    let first = invoke("uv", "H2:2,O2:1,N2:7", "2");
    let second = invoke("uv", "N2:7,O2:1,H2:2", "2");
    assert_eq!(
        field(&first, "inputs_blake3"),
        field(&second, "inputs_blake3")
    );
    assert_eq!(
        field(field(&first, "payload"), "trajectory"),
        field(field(&second, "payload"), "trajectory")
    );
    verify_endpoints(&first, 3);
}

#[test]
fn inert_history_preserves_earliest_peak_and_sample_bound() {
    let value = invoke("uv", "N2:1", "1000");
    verify_endpoints(&value, 1001);
    let history = field(field(&value, "payload"), "trajectory");
    let peak = field(history, "sampled_peak");
    // The inert energy solve may differ from the input by roundoff; the general
    // earliest-tie check in verify_endpoints uses the emitted values themselves.
    close(number(peak, "temperature_k"), 1000.0);
    let output = Command::new(env!("CARGO_BIN_EXE_r003-lab"))
        .args(["reactor", "--mix", "N2:1", "--samples", "1001"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let value = parse_json(std::str::from_utf8(&output.stdout).unwrap()).unwrap();
    assert_eq!(field(&value, "claim_class").as_str(), Some("Refused"));
}
