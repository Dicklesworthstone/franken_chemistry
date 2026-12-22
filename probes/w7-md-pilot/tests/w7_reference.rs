//! Unit tests for `BD-120.01`: frozen pre-run reference liquid (`probes/w7-md-pilot/w7-reference.toml`)
//! and sealed density band (`probes/w7-md-pilot/w7-reference.seal`).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use w7_md_pilot::b3;
use w7_md_pilot::log::{ProbeLogLine, maybe_emit_log_line};
use w7_md_pilot::reference::{
    DEFAULT_BAND_RULE, MAX_BAND_RELATIVE_FRACTION, ReferenceError, W7Reference,
    verify_sealed_reference,
};

fn probe_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!(
        "w7-md-pilot-bd120-01-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create test scratch directory");
    dir
}

/// BD-120.01: Committed `w7-reference.toml` and `w7-reference.seal` verify cleanly, satisfy the
/// MVC-0 item-1 pure n-alkane & ≤10 % uncertainty-derived band rules, and emit `band-seal`.
#[test]
fn bd_120_01_sealed_reference_loads_and_verifies() {
    let started = Instant::now();
    let ref_path = probe_root().join("w7-reference.toml");
    let seal_path = probe_root().join("w7-reference.seal");

    let (reference, seal) = verify_sealed_reference(&ref_path, &seal_path)
        .expect("committed w7-reference.toml and w7-reference.seal must verify");

    assert_eq!(reference.mvc_tier, "MVC-0");
    assert_eq!(reference.mvc_item, "item-1-pure-n-alkane");
    assert_eq!(reference.substance_name, "n-hexadecane");
    assert_eq!(reference.formula, "C16H34");
    assert!((14..=25).contains(&reference.carbon_number));
    assert_eq!(reference.pilot_chains * reference.ua_sites_per_chain, 2_000);
    assert!((reference.temperature_k - 298.15).abs() < 1e-12);
    assert!((reference.pressure_pa - 101_325.0).abs() < 1e-9);
    assert_eq!(reference.phase, "liquid");
    assert!((reference.density_kg_m3 - 769.87).abs() < 1e-12);
    assert!((reference.stated_uncertainty_kg_m3 - 0.31).abs() < 1e-12);
    assert_eq!(reference.band_rule, DEFAULT_BAND_RULE);
    assert!(
        reference.band_half_width_kg_m3 <= MAX_BAND_RELATIVE_FRACTION * reference.density_kg_m3
    );
    assert!((reference.band_lower_kg_m3 - 769.56).abs() < 1e-9);
    assert!((reference.band_upper_kg_m3 - 770.18).abs() < 1e-9);
    assert!(reference.parameter_dev_only);
    assert!(!reference.parameter_shippable);
    assert_eq!(reference.receipt_label, "verification only");
    assert_eq!(reference.ledger_ingestion, "BD-142");
    assert_eq!(reference.source_blake3, seal.reference_blake3);
    assert!(seal.sealed_before_run);

    // Closed band containment checks.
    assert!(reference.density_within_band(769.87));
    assert!(reference.density_within_band(769.56));
    assert!(reference.density_within_band(770.18));
    assert!(!reference.density_within_band(769.559));
    assert!(!reference.density_within_band(770.181));
    assert!(!reference.density_within_band(f64::NAN));

    let line = ProbeLogLine::new("BD-120.01", "band-seal", started)
        .input("reference", reference.source_blake3.clone())
        .input("seal", seal.seal_blake3.clone())
        .extra_str("substance", &reference.substance_name)
        .extra_str("reference_digest", &reference.source_blake3)
        .extra_raw("density_kg_m3", format!("{:.2}", reference.density_kg_m3))
        .extra_raw("band_lower_kg_m3", format!("{:.2}", reference.band_lower_kg_m3))
        .extra_raw("band_upper_kg_m3", format!("{:.2}", reference.band_upper_kg_m3))
        .render();
    assert!(line.contains("\"journey\":null"));
    assert!(line.contains("\"colour\":null"));
    assert!(line.contains("\"grants\":[]"));
    maybe_emit_log_line(&line);
}

/// BD-120.01: A band edited or widened after the seal is refused, printing both sealed and current digests.
#[test]
fn bd_120_01_band_edited_or_widened_after_seal_is_refused() {
    let started = Instant::now();
    let ref_path = probe_root().join("w7-reference.toml");
    let seal_path = probe_root().join("w7-reference.seal");
    let raw_ref = std::fs::read_to_string(&ref_path).expect("read committed w7-reference.toml");
    let raw_seal = std::fs::read_to_string(&seal_path).expect("read committed w7-reference.seal");
    let sealed_digest = b3::digest(raw_ref.as_bytes());

    let dir = unique_temp_dir("band-edited");
    let edited_ref_path = dir.join("w7-reference.toml");
    let copied_seal_path = dir.join("w7-reference.seal");

    // Widen the band after sealing (still <= 10 %, e.g. ±5.0 kg/m^3 -> [764.87, 774.87]).
    let widened = raw_ref
        .replace("stated_uncertainty_kg_m3 = 0.31", "stated_uncertainty_kg_m3 = 5.00")
        .replace("half_width_kg_m3 = 0.31", "half_width_kg_m3 = 5.00")
        .replace("lower_kg_m3 = 769.56", "lower_kg_m3 = 764.87")
        .replace("upper_kg_m3 = 770.18", "upper_kg_m3 = 774.87");
    assert_ne!(widened, raw_ref, "widened fixture must differ from sealed reference");
    let current_digest = b3::digest(widened.as_bytes());
    std::fs::write(&edited_ref_path, widened.as_bytes()).expect("write widened reference");
    std::fs::write(&copied_seal_path, raw_seal.as_bytes()).expect("write copied seal");

    let err = verify_sealed_reference(&edited_ref_path, &copied_seal_path)
        .expect_err("band edited/widened after seal must be refused");
    match &err {
        ReferenceError::SealDigestMismatch {
            sealed_digest: s,
            current_digest: c,
            sealed_band,
            current_band,
            ..
        } => {
            assert_eq!(s, &sealed_digest);
            assert_eq!(c, &current_digest);
            assert!((sealed_band.0 - 769.56).abs() < 1e-9);
            assert!((current_band.0 - 764.87).abs() < 1e-9);
        }
        other => panic!("expected SealDigestMismatch, got {other:?}"),
    }
    let msg = err.to_string();
    assert!(
        msg.contains(&sealed_digest) && msg.contains(&current_digest),
        "failure message must print both sealed and current digests: {msg}"
    );

    // Even a benign 1-byte comment edit after sealing is refused.
    let comment_edit_path = dir.join("w7-reference-comment-edit.toml");
    let comment_edited = format!("{raw_ref}# post-seal edit\n");
    std::fs::write(&comment_edit_path, comment_edited.as_bytes()).expect("write comment edit");
    let err2 = verify_sealed_reference(&comment_edit_path, &copied_seal_path)
        .expect_err("any post-seal edit must be refused");
    assert!(matches!(err2, ReferenceError::SealDigestMismatch { .. }));

    let line = ProbeLogLine::new("BD-120.01", "band-edited", started)
        .input("sealed_reference", sealed_digest)
        .input("edited_reference", current_digest)
        .input("seal", b3::digest(raw_seal.as_bytes()))
        .extra_str("refusal_kind", "SealDigestMismatch")
        .render();
    maybe_emit_log_line(&line);
}

/// BD-120.01: A reference not frozen in `w7-reference.toml` (or missing its seal) before the run is refused.
#[test]
fn bd_120_01_absent_reference_or_seal_is_refused() {
    let started = Instant::now();
    let dir = unique_temp_dir("reference-absent");
    let missing_ref = dir.join("w7-reference.toml");
    let seal_path = probe_root().join("w7-reference.seal");
    let ref_path = probe_root().join("w7-reference.toml");
    let missing_seal = dir.join("w7-reference.seal");

    let err_no_ref = verify_sealed_reference(&missing_ref, &seal_path)
        .expect_err("absent w7-reference.toml must be refused");
    assert!(
        matches!(err_no_ref, ReferenceError::ReferenceAbsent { .. }),
        "expected ReferenceAbsent, got {err_no_ref:?}"
    );

    let err_no_seal = verify_sealed_reference(&ref_path, &missing_seal)
        .expect_err("absent w7-reference.seal must be refused");
    assert!(
        matches!(err_no_seal, ReferenceError::SealAbsent { .. }),
        "expected SealAbsent, got {err_no_seal:?}"
    );

    let raw_seal = std::fs::read(&seal_path).expect("read seal");
    let line = ProbeLogLine::new("BD-120.01", "reference-absent", started)
        .input("seal", b3::digest(&raw_seal))
        .extra_str("refusal_kind", "ReferenceAbsent")
        .render();
    maybe_emit_log_line(&line);
}

/// BD-120.01: A band wider than 10 % of the reference density (or decoupled from stated uncertainty)
/// is refused at declaration time.
#[test]
fn bd_120_01_band_wider_than_10_percent_refused_at_declaration() {
    let ref_path = probe_root().join("w7-reference.toml");
    let raw_ref = std::fs::read_to_string(&ref_path).expect("read committed w7-reference.toml");

    // 1. Half-width = 80.0 kg/m^3 (> 10% of 769.87 = 76.987 kg/m^3) -> BandExceedsTenPercentCap.
    let over_10pct = raw_ref
        .replace("stated_uncertainty_kg_m3 = 0.31", "stated_uncertainty_kg_m3 = 80.00")
        .replace("half_width_kg_m3 = 0.31", "half_width_kg_m3 = 80.00")
        .replace("lower_kg_m3 = 769.56", "lower_kg_m3 = 689.87")
        .replace("upper_kg_m3 = 770.18", "upper_kg_m3 = 849.87");
    let err_cap = W7Reference::parse_bytes(over_10pct.as_bytes())
        .expect_err("band > 10% of reference density must be refused at declaration");
    assert!(
        matches!(err_cap, ReferenceError::BandExceedsTenPercentCap { .. }),
        "expected BandExceedsTenPercentCap, got {err_cap:?}"
    );

    // 2. Raising max_relative_half_width above 0.10 -> BandExceedsTenPercentCap.
    let raised_cap = raw_ref.replace(
        "max_relative_half_width = 0.10",
        "max_relative_half_width = 0.15",
    );
    let err_raised = W7Reference::parse_bytes(raised_cap.as_bytes())
        .expect_err("max_relative_half_width > 0.10 must be refused");
    assert!(matches!(
        err_raised,
        ReferenceError::BandExceedsTenPercentCap { .. }
    ));

    // 3. Inflating band half-width above stated uncertainty (even under 10%) -> BandRuleViolation.
    let inflated = raw_ref
        .replace("half_width_kg_m3 = 0.31", "half_width_kg_m3 = 10.00")
        .replace("lower_kg_m3 = 769.56", "lower_kg_m3 = 759.87")
        .replace("upper_kg_m3 = 770.18", "upper_kg_m3 = 779.87");
    let err_inflated = W7Reference::parse_bytes(inflated.as_bytes())
        .expect_err("band wider than stated uncertainty must be refused");
    assert!(matches!(
        err_inflated,
        ReferenceError::BandRuleViolation { .. }
    ));

    // 4. Stated uncertainty > 10% capped at exact 10% (76.987 kg/m^3) IS accepted at the exact cap.
    let capped_ok = raw_ref
        .replace("stated_uncertainty_kg_m3 = 0.31", "stated_uncertainty_kg_m3 = 90.00")
        .replace("half_width_kg_m3 = 0.31", "half_width_kg_m3 = 76.987")
        .replace("lower_kg_m3 = 769.56", "lower_kg_m3 = 692.883")
        .replace("upper_kg_m3 = 770.18", "upper_kg_m3 = 846.857");
    let parsed_capped = W7Reference::parse_bytes(capped_ok.as_bytes())
        .expect("stated uncertainty > 10% capped at exact 10% must parse cleanly");
    assert!((parsed_capped.band_half_width_kg_m3 - 76.987).abs() < 1e-9);
}
