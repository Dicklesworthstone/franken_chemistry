//! The staged reader must expose the synthetic scan without turning it into a measurement.
#![forbid(unsafe_code)]

mod run;

use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, validate};
use std::process::Command;

const IDEAL: [&str; 18] = [
    "meso",
    "dsc",
    "gf02a",
    "heating",
    "--pcm-fraction",
    "0.3",
    "--mass-mg",
    "10",
    "--area-mm2",
    "100",
    "--rate-k-min",
    "10",
    "--through-k",
    "313.15",
    "--lag-s",
    "0",
    "--gain",
    "1",
];

fn scan(args: &[&str]) -> Ran {
    let ran = fchem(args);
    assert_eq!(ran.exit, 0, "after {} ms: {}", ran.elapsed_ms, ran.line);
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    assert_eq!(ran.text("passport.domain"), Some("inside"));
    assert_eq!(
        ran.text("passport.properties.numerical"),
        Some("EmpiricalEstimate")
    );
    assert_eq!(ran.text("passport.properties.replay"), Some("cross-isa"));
    assert_eq!(
        ran.envelope.at("passport.authority.admitted"),
        Some(&Value::Null)
    );
    assert_eq!(ran.text("payload.authority"), Some("unadmitted"));
    assert_eq!(ran.payload().get("admitted"), Some(&Value::Bool(false)));
    assert_eq!(ran.payload().get("synthetic"), Some(&Value::Bool(true)));
    assert!(
        ran.payload()
            .get("grants")
            .unwrap()
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        ran.line
            .contains("NoCalibrationRecord{synthetic-melt-scan}")
    );
    assert!(ran.line.contains("PROT-DSC-02"));
    ran
}

fn samples(ran: &Ran) -> &[Value] {
    ran.payload().get("samples").unwrap().as_array().unwrap()
}

#[test]
fn the_plateau_area_survives_the_cli_with_its_units_and_edge_correction() {
    let ran = scan(&IDEAL);
    let rows = samples(&ran);
    assert_eq!(rows.len(), 49);
    assert_eq!(rows[16].at("time_s").unwrap().as_str(), Some("36"));
    assert_eq!(rows[32].at("time_s").unwrap().as_str(), Some("60"));
    assert_eq!(rows[48].at("indicated_mW"), rows[0].at("baseline_mW"));
    for (path, expected) in [
        ("reading.peak_K", "299.15 to 303.15"),
        ("reading.window_J_g_core", "200.00"),
        ("reading.omitted_J_g_core", "0.00"),
        ("reading.latent_J_g_coupon", "60.00"),
        ("reading.sensible_J_g_coupon", "33.00"),
        ("reading.total_J_g_coupon", "93.00"),
        ("reading.latent_J_m2", "6000.00"),
        ("reduction.trapezoid_mJ", "675"),
    ] {
        assert_eq!(
            ran.text(&format!("payload.{path}")),
            Some(expected),
            "{path}"
        );
    }
    let exact = |key: &str| ran.payload().at(key).unwrap().to_json();
    assert_eq!(exact("reduction.window_correction_mJ"), r#"["-75","-75"]"#);
    assert_eq!(exact("reduction.latent_mJ"), r#"["600","600"]"#);
    assert_valid(std::slice::from_ref(&ran.line));

    // Plant an unwarranted grant, a lost observation and a broken enclosure.
    for (old, new) in [
        (
            r#""synthetic":true,"admitted":false"#,
            r#""synthetic":true,"admitted":true"#,
        ),
        (
            r#"{"time_s":"0","temperature_K":"5863/20","indicated_mW":"11/4","baseline_mW":"11/4"},"#,
            "",
        ),
        (r#""latent_mJ":["600","600"]"#, r#""latent_mJ":["600"]"#),
    ] {
        let broken = ran.line.replace(old, new);
        assert_ne!(ran.line, broken);
        let error = validate(&[broken]).unwrap_err();
        assert!(error.contains("PAYLOAD-SHAPE"), "{error}");
    }
}

#[test]
fn gain_moves_the_trace_but_only_lag_changes_the_missing_heat() {
    let mut args = IDEAL;
    args[15] = "30";
    let lagged = scan(&args);
    assert_ne!(
        lagged.text("payload.reading.omitted_J_g_core"),
        Some("0.00")
    );
    args[17] = "1.02";
    let higher = scan(&args);
    assert_ne!(
        lagged.text("passport.provenance"),
        higher.text("passport.provenance")
    );
    assert_ne!(samples(&lagged), samples(&higher));
    for name in [
        "window_J_g_core",
        "omitted_J_g_core",
        "full_J_g_core",
        "latent_J_m2",
    ] {
        let path = format!("reduction.{name}");
        assert_eq!(
            lagged.payload().at(&path).unwrap(),
            higher.payload().at(&path).unwrap()
        );
    }
    args[13] = "303.15";
    let short = scan(&args);
    assert_eq!(samples(&short).len(), 33);
    assert_ne!(
        short.text("payload.reading.omitted_J_g_core"),
        higher.text("payload.reading.omitted_J_g_core")
    );
    args[11] = "2";
    let slower = scan(&args);
    assert_ne!(
        short.text("payload.reading.omitted_J_g_core"),
        slower.text("payload.reading.omitted_J_g_core")
    );
    let mut reversed = args[..4].to_vec();
    let (options, remainder) = args[4..].as_chunks::<2>();
    assert!(remainder.is_empty());
    for pair in options.iter().rev() {
        reversed.extend_from_slice(pair);
    }
    let same = scan(&reversed);
    assert_eq!(
        same.text("passport.provenance"),
        slower.text("passport.provenance")
    );
    assert_ne!(same.text("inputs_blake3"), slower.text("inputs_blake3"));
    assert_eq!(same.payload(), slower.payload());
    assert_valid(&[lagged.line, higher.line, short.line, slower.line, same.line]);
}

#[test]
fn the_operator_gets_a_repair_for_each_unsupported_scan() {
    let mut lines = Vec::new();
    for (at, value, code, exit, reason) in [
        (
            3,
            "cooling",
            "FCHEM-PROT-SUPERCOOL-UNMODELLED",
            2,
            "crystallization",
        ),
        (11, "12", "FCHEM-PROT-RATE-EXTRAPOLATION", 2, "rate"),
        (13, "303.149", "FCHEM-PROT-TAIL-UNBOUNDED", 2, "melt"),
        (17, "0", "FCHEM-PROT-OUT-OF-BOX", 2, "gain"),
        (8, "--mass-mg", "FCHEM-IO-SCHEMA-INVALID", 1, "--mass-mg"),
        (9, "12mm", "FCHEM-IO-SCHEMA-INVALID", 1, "12mm"),
        (
            16,
            "--no-such-flag",
            "FCHEM-IO-SCHEMA-INVALID",
            1,
            "--no-such-flag",
        ),
    ] {
        let mut args = IDEAL;
        args[at] = value;
        let ran = fchem(&args);
        assert_eq!((ran.code(), ran.exit), (code, exit), "{}", ran.line);
        assert!(ran.text("refusal.what").unwrap().contains(reason));
        assert!(!ran.text("refusal.fix").unwrap().is_empty());
        assert_eq!(ran.payload(), &Value::Null);
        lines.push(ran.line);
    }
    let missing = fchem(&IDEAL[..16]);
    assert_eq!(missing.code(), "FCHEM-ID-MISSING-AXIS");
    assert!(missing.text("refusal.what").unwrap().contains("--gain"));
    lines.push(missing.line);
    assert_valid(&lines);
}

#[test]
fn help_and_table_make_the_scan_limits_and_hidden_series_discoverable() {
    let help = fchem(&["meso", "dsc", "--help"]);
    assert_eq!(
        help.text("payload.command_help.schema"),
        Some("fchem.virtual-dsc.help.v1")
    );
    assert!(help.line.contains("2 to 10 K/min"));
    assert_valid(&[help.line]);
    let result = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(IDEAL)
        .args(["--format", "table"])
        .output()
        .unwrap();
    assert!(result.status.success());
    let shown = String::from_utf8(result.stdout).unwrap();
    for part in [
        "Estimated | not admitted",
        "reading.omitted_J_g_core",
        "reading.latent_J_m2",
        "6000.00",
        "PROT-DSC-02",
        "reduction, samples",
        "Synthetic melt only",
    ] {
        assert!(shown.contains(part), "{part} absent from {shown}");
    }
}
