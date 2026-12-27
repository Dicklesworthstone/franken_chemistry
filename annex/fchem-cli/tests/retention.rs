//! Exercise whole-coupon PCM cycling through the staged process and the published validator.
#![forbid(unsafe_code)]

mod run;

use fchem_cli::json::Value;
use fchem_elements::codec::document_hash;
use run::{assert_valid, fchem, validate};
use std::io::Write;
use std::process::{Command, Stdio};

const FILE: &str = "docs/examples/pcm-retention.toml";
const DEMO: &str = include_str!("../../../docs/examples/pcm-retention.toml");

fn pipe(text: &str, exit: i32) -> (String, Value) {
    with_options(text, exit, &[])
}

fn with_options(text: &str, exit: i32, options: &[&str]) -> (String, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["durability", "retention", "-"])
        .args(options)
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
        .write_all(text.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let line = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(exit), "{line}");
    assert!(out.stderr.is_empty());
    let parsed = Value::parse(line.trim_end()).unwrap();
    (line, parsed)
}

#[test]
fn file_and_pipe_keep_all_heat_and_one_original_mass() {
    let ran = fchem(&["durability", "retention", FILE]);
    assert_eq!(ran.exit, 0, "after {} ms: {}", ran.elapsed_ms, ran.line);
    assert_eq!(ran.code(), "none");
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    assert_eq!(ran.text("passport.properties.replay"), Some("cross-isa"));
    assert_eq!(
        ran.envelope.at("passport.authority.admitted"),
        Some(&Value::Null)
    );
    assert_eq!(ran.payload().get("admitted"), Some(&Value::Bool(false)));
    assert_eq!(ran.text("payload.product_verdict"), Some("Indeterminate"));
    assert_eq!(ran.text("payload.mass_basis"), Some("original"));
    assert_eq!(ran.text("payload.origin"), Some("synthetic"));
    let digest = format!("b3:{}", document_hash(DEMO.as_bytes()).to_hex());
    assert_eq!(ran.text("payload.input_blake3"), Some(digest.as_str()));
    for (key, expected) in [
        ("cycles.0.retention.lo", "1"),
        ("cycles.0.total_mJ.lo", "99"),
        ("cycles.1.total_mJ.hi", "404/5"),
        ("cycles.1.J_g_original.lo", "198/25"),
        ("cycles.1.remaining_mass_mg.hi", "8"),
        ("cycles.1.retention.lo", "4/5"),
        ("cycles.1.retention.hi", "4/5"),
        ("cycles.1.retention_percent.hi", "80"),
    ] {
        assert_eq!(
            ran.payload().at(key).and_then(Value::as_str),
            Some(expected),
            "{key}"
        );
    }
    let (same, piped) = pipe(DEMO, 0);
    assert_eq!(piped.get("payload"), Some(ran.payload()));
    let (different, per) = pipe(&DEMO.replace("\"shared\"", "\"per_scan\""), 0);
    assert_ne!(piped.get("inputs_blake3"), per.get("inputs_blake3"));
    assert_ne!(
        piped.at("passport.provenance"),
        per.at("passport.provenance")
    );
    assert_eq!(
        per.at("payload.cycles.1.retention.lo")
            .and_then(Value::as_str),
        Some("396/505")
    );
    assert_eq!(
        per.at("payload.cycles.1.retention.hi")
            .and_then(Value::as_str),
        Some("404/495")
    );
    assert_valid(&[ran.line, same, different]);
}

#[test]
fn bad_cycling_records_have_typed_refusals_and_no_partial_curve() {
    let mut lines = Vec::new();
    for (old, new, code) in [
        (
            "mass_basis = \"original\"",
            "mass_basis = \"current\"",
            "FCHEM-ID-MISSING-AXIS",
        ),
        (
            "original_mass_mg =",
            "surviving_mg =",
            "FCHEM-PROT-MASS-MISSING",
        ),
        (
            "baseline_method =",
            "absent =",
            "FCHEM-PROT-BASELINE-UNSTATED",
        ),
        (
            "scans.50.tail",
            "scans.50.missing",
            "FCHEM-PROT-TAIL-UNBOUNDED",
        ),
        ("isolated-melt", "unresolved-mixture", "FCHEM-PROT-OVERLAP"),
        (
            "\"20\", \"7\"",
            "\"20\", \"2\"",
            "FCHEM-PROT-EXTRACT-UNDEFINED",
        ),
        (
            "[scans.0]",
            "service_life = 12\n[scans.0]",
            "FCHEM-DUR-SERVICE-LIFE",
        ),
    ] {
        let (line, refused) = pipe(&DEMO.replace(old, new), 2);
        assert_eq!(
            refused.at("refusal.code").and_then(Value::as_str),
            Some(code),
            "{line}"
        );
        assert!(
            refused
                .at("refusal.fix")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        );
        assert_eq!(refused.get("payload"), Some(&Value::Null));
        lines.push(line);
    }
    // An error from the shared DSC integrator retains its code and recovery
    // advice, with the offending scan identified even when the first succeeds.
    let reversed = DEMO.replace(r#"["20", "6", "2"]"#, r#"["0", "6", "2"]"#);
    let (line, refused) = pipe(&reversed, 2);
    assert_eq!(
        refused.at("refusal.code").and_then(Value::as_str),
        Some("FCHEM-DATA-COMPOSITION-ENCLOSURE")
    );
    assert!(
        refused
            .at("refusal.what")
            .and_then(Value::as_str)
            .is_some_and(|s| s.contains("scans.50: DSC times do not strictly increase"))
    );
    assert!(
        refused
            .at("refusal.fix")
            .and_then(Value::as_str)
            .is_some_and(|s| s.contains("distinct sample times in seconds"))
    );
    assert_eq!(refused.get("payload"), Some(&Value::Null));
    lines.push(line);
    lines.push(pipe("bad", 1).0);
    let extra = fchem(&["durability", "retention", FILE, "--mass-g", "1"]);
    assert_eq!(extra.exit, 1);
    lines.push(extra.line);
    assert_valid(&lines);
}

#[test]
fn ramp_option_adds_a_comparison_without_replacing_full_heats() {
    let args = ["durability", "retention", FILE, "--through-k", "301"];
    let full = fchem(&args[..3]);
    assert!(full.payload().get("ramp").is_none());
    let ran = fchem(&args);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.payload().get("cycles"), full.payload().get("cycles"));
    assert_eq!(
        ran.text("payload.input_blake3"),
        full.text("payload.input_blake3")
    );
    assert_ne!(ran.text("inputs_blake3"), full.text("inputs_blake3"));
    for (path, want) in [
        ("through_K", "301"),
        ("elapsed_s", "20"),
        ("cycles.0.in_window_mJ", "50"),
        ("cycles.1.indicated_mJ.lo", "40"),
        ("cycles.1.J_g_original.hi", "101/25"),
        ("cycles.1.fraction_of_scan.lo", "1/2"),
        ("cycles.1.fraction_of_initial_full.hi", "2/5"),
    ] {
        assert_eq!(ran.text(&format!("payload.ramp.{path}")), Some(want));
    }
    let (line, piped) = with_options(DEMO, 0, &args[3..]);
    assert_eq!(piped.get("payload"), Some(ran.payload()));
    let (blank, zero) = with_options(&DEMO.replace(r#""20", "6""#, r#""20", "2""#), 0, &args[3..]);
    assert_eq!(
        zero.at("payload.ramp.cycles.1.fraction_of_scan"),
        Some(&Value::Null)
    );
    for (from, to) in [
        (r#""through_K":"301""#, r#""through_K":"301 K""#),
        (r#""fraction_of_initial_full":"#, r#""missing":"#),
        (r#""fraction_of_scan":"#, r#""missing":"#),
    ] {
        let broken = ran.line.replace(from, to);
        assert_ne!(broken, ran.line);
        let message = validate(&[broken]).unwrap_err();
        assert!(message.contains("PAYLOAD-SHAPE"), "{message}");
    }
    let table = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .current_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .args(args)
        .args(["--format", "table"])
        .output()
        .unwrap();
    let text = String::from_utf8(table.stdout).unwrap();
    assert!(table.status.success() && table.stderr.is_empty(), "{text}");
    for word in [
        "ramp.through_K",
        "fraction_of_initial_full",
        "fraction_of_scan",
        "retention_percent",
        "No inference of specimen temperature",
    ] {
        assert!(text.contains(word), "{word} in {text}");
    }
    assert_valid(&[line, ran.line, blank]);
}

const WARM: &str = "docs/delivery/FW-82/return-scan.toml";
const WARM_TEXT: &str = include_str!("../../../docs/delivery/FW-82/return-scan.toml");

#[test]
fn the_two_temperature_readout_matches_stdin_and_the_full_record() {
    let args = ["durability", "retention", WARM, "--between-k", "301", "303"];
    let full = fchem(&args[..3]);
    let file = fchem(&args);
    let (line, pipe) = with_options(WARM_TEXT, 0, &args[3..]);
    assert_eq!(file.exit, 0, "{}", file.line);
    assert_eq!(file.text("claim_class"), Some("Estimated"));
    assert_eq!(file.payload().get("ramp"), None);
    assert_eq!(file.payload().get("cycles"), full.payload().get("cycles"));
    assert_eq!(
        file.payload().get("input_blake3"),
        full.payload().get("input_blake3")
    );
    assert_ne!(file.text("inputs_blake3"), full.text("inputs_blake3"));
    assert_eq!(pipe.get("payload"), Some(file.payload()));
    assert_eq!(
        pipe.get("inputs_blake3"),
        file.envelope.get("inputs_blake3")
    );
    assert_eq!(file.text("payload.cycles.1.retention.lo"), Some("4/5"));
    for (path, value) in [
        ("start_K", "301"),
        ("end_K", "303"),
        ("duration_s", "20"),
        ("cycles.0.indicated_mJ", "25"),
        ("cycles.1.indicated_mJ", "60"),
        ("cycles.1.J_g_original.lo", "297/50"),
        ("cycles.1.fraction_of_scan.hi", "3/4"),
        ("cycles.1.fraction_of_initial_full.lo", "3/5"),
        ("cycles.1.retained_in_band.lo", "12/5"),
        ("cycles.1.retained_in_band.hi", "12/5"),
        ("cycles.1.change_J_g_original.lo", "693/200"),
        ("cycles.1.change_J_g_original.hi", "707/200"),
    ] {
        assert_eq!(
            file.text(&format!("payload.band.{path}")),
            Some(value),
            "{path}"
        );
    }
    let table = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .current_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .args(args)
        .args(["--format", "table"])
        .output()
        .unwrap();
    let text = String::from_utf8(table.stdout).unwrap();
    assert!(table.status.success() && table.stderr.is_empty(), "{text}");
    for key in [
        "band.start_K",
        "band.end_K",
        "retained_in_band",
        "change_J_g_original",
        "retention_percent",
        "2.4",
        "excluding omitted tails",
    ] {
        assert!(text.contains(key), "{key} in {text}");
    }
    let altered = DEMO.replace(
        r#"["20", "7", "2"]"#,
        r#"["10", "12", "2"], ["20", "2", "2"]"#,
    );
    let (zero, blank) = with_options(&altered, 0, &args[3..]);
    assert_eq!(
        blank.at("payload.band.cycles.1.retained_in_band"),
        Some(&Value::Null)
    );
    assert_eq!(
        blank
            .at("payload.band.cycles.1.change_J_g_original.hi")
            .and_then(Value::as_str),
        Some("101/25")
    );
    assert_valid(&[file.line, full.line, line, zero]);
}

#[test]
fn refuse_a_missing_reversed_combined_or_unrecorded_band() {
    let mut lines = Vec::new();
    for (flags, exit) in [
        (&["--between-k"][..], 1),
        (&["--between-k", "302"], 1),
        (&["--between-k", "301K", "302"], 1),
        (&["--between-k", "301", "302", "--through-k", "302"], 1),
        (
            &["--between-k", "300", "301", "--between-k", "300", "301"],
            1,
        ),
        (&["--between-k", "302", "301"], 2),
        (&["--between-k", "301", "301"], 2),
        (&["--between-k", "298", "300"], 2),
        (&["--between-k", "300", "304"], 2),
    ] {
        let r = fchem(&[&["durability", "retention", FILE][..], flags].concat());
        assert_eq!(r.exit, exit, "{}", r.line);
        assert_eq!(
            r.code(),
            if exit == 1 {
                "FCHEM-IO-SCHEMA-INVALID"
            } else {
                "FCHEM-PROT-EXTRACT-UNDEFINED"
            }
        );
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    let help = fchem(&["durability", "retention", "--help"]);
    let words = help.payload().get("arguments").unwrap().to_json();
    assert!(words.contains("--between-k LOW HIGH") && words.contains("--through-k TEMPERATURE"));
    lines.push(help.line);
    assert_valid(&lines);
}

#[test]
fn the_band_schema_guards_rational_values_and_distinct_readouts() {
    let r = fchem(&["durability", "retention", WARM, "--between-k", "301", "303"]);
    let cumulative = fchem(&["durability", "retention", WARM, "--through-k", "303"]);
    let extra = format!(
        r#""ramp":{},"band":"#,
        cumulative.payload().get("ramp").unwrap().to_json()
    );
    assert_valid(&[r.line.clone(), cumulative.line]);
    for (from, to) in [
        (r#""start_K":"301""#, r#""start_K":"0""#),
        (r#""retained_in_band":"#, r#""other":"#),
        (r#""change_J_g_original":"#, r#""unrelated":"#),
        (r#""duration_s":"20""#, r#""duration_s":"20s""#),
        (r#""band":"#, extra.as_str()),
        (r#""indicated_mJ":"25""#, r#""indicated_mJ":"-25""#),
    ] {
        let changed = r.line.replacen(from, to, 1);
        assert_ne!(changed, r.line, "{from}");
        assert!(Value::parse(changed.trim_end()).is_ok());
        assert!(validate(&[changed]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
}

fn replay_scan(tag: &str, line: &str) -> run::Ran {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(folder).unwrap();
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let file = folder.join(format!("heating-{}-{time}-{tag}.json", std::process::id()));
    let mut stream = std::fs::File::create_new(&file).unwrap();
    stream.write_all(line.as_bytes()).unwrap();
    stream.sync_all().unwrap();
    fchem(&["replay", file.to_str().unwrap()])
}

#[test]
fn replay_distinguishes_a_changed_band_from_the_same_full_area() {
    let a = fchem(&["durability", "retention", WARM, "--between-k", "301", "303"]);
    let b = fchem(&["durability", "retention", WARM, "--between-k", "299", "301"]);
    assert_eq!(a.payload().get("cycles"), b.payload().get("cycles"));
    assert_ne!(a.text("inputs_blake3"), b.text("inputs_blake3"));
    let exact = replay_scan("original", &a.line);
    assert_eq!(exact.exit, 0, "{}", exact.line);
    let edit = a
        .line
        .replacen(r#""indicated_mJ":"60""#, r#""indicated_mJ":"70""#, 1);
    assert_ne!(a.line, edit);
    let altered = replay_scan("changed", &edit);
    assert_eq!(
        (altered.exit, altered.code()),
        (2, "FCHEM-GYM-REPLAY-DIFFERS")
    );
    assert!(
        altered.line.contains("payload.band.cycles.1.indicated_mJ"),
        "{}",
        altered.line
    );
    assert_valid(&[a.line, b.line, exact.line, altered.line]);
}

const SPLIT: &str = "docs/examples/split-remelt.toml";
const OFFSET: &[&str] = &[
    "--between-k",
    "300.75",
    "301.75",
    "--offset-k",
    "-0.75",
    "1.25",
];

#[test]
fn corrected_band_checks_both_extremes_and_names_the_offset() {
    let args = [&["durability", "retention", SPLIT][..], OFFSET].concat();
    let ran = fchem(&args);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let (pipe, parsed) = with_options(
        include_str!("../../../docs/examples/split-remelt.toml"),
        0,
        OFFSET,
    );
    assert_eq!(parsed.get("payload"), Some(ran.payload()));
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    assert_eq!(ran.text("payload.product_verdict"), Some("Indeterminate"));
    assert_eq!(ran.text("payload.cycles.1.retention.lo"), Some("4/5"));
    assert!(ran.payload().get("band").is_none() && ran.payload().get("ramp").is_none());
    for (key, expected) in [
        ("offset_K.lo", "-3/4"),
        ("offset_K.hi", "5/4"),
        ("start_K", "1203/4"),
        ("end_K", "1207/4"),
        ("duration_s", "10"),
        ("cycles.0.indicated_mJ.hi", "75"),
        ("cycles.1.total_mJ.lo", "99/10"),
        ("cycles.1.change_J_g_original.lo", "-1313/200"),
        ("cycles.1.change_J_g_original.hi", "707/400"),
        ("cycles.1.min_change_offset_K", "1/4"),
        ("cycles.1.max_change_offset_K", "5/4"),
    ] {
        assert_eq!(
            ran.text(&format!("payload.corrected_band.{key}")),
            Some(expected),
            "{key}"
        );
    }
    let table = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .current_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .args(args)
        .args(["--format", "table"])
        .output()
        .unwrap();
    let text = String::from_utf8(table.stdout).unwrap();
    assert!(table.status.success() && table.stderr.is_empty(), "{text}");
    for field in [
        "corrected_band.offset_K",
        "change_J_g_original",
        "min_change_offset_K",
        "max_change_offset_K",
        "retention_percent",
    ] {
        assert!(text.contains(field), "{field}: {text}");
    }
    let help = fchem(&["durability", "retention", "--help"]);
    let words = help.payload().get("arguments").unwrap().to_json();
    assert!(words.contains("--offset-k MIN MAX") && words.contains("Subtract"));
    assert_valid(&[ran.line, pipe, help.line]);
}

#[test]
fn typed_offset_errors_never_fall_back_to_a_point_reading() {
    let mut lines = Vec::new();
    for (flags, exit) in [
        ("--offset-k -1 1", 1),
        ("--through-k 301 --offset-k -1 1", 1),
        ("--between-k 300 302 --offset-k -1", 1),
        ("--between-k 300 302 --offset-k 1 -1", 1),
        ("--between-k 300 302 --offset-k -1C 0", 1),
        ("--between-k 300 302 --offset-k 0 0 --offset-k 0 1", 1),
        ("--between-k 300 302 --offset-k -1.01 0", 2),
        ("--between-k 300 302 --offset-k 0 1.01", 2),
    ] {
        let mut args = vec!["durability", "retention", SPLIT];
        args.extend(flags.split_ascii_whitespace());
        let r = fchem(&args);
        assert_eq!(r.exit, exit, "{}", r.line);
        assert_eq!(
            r.code(),
            if exit == 1 {
                "FCHEM-IO-SCHEMA-INVALID"
            } else {
                "FCHEM-PROT-EXTRACT-UNDEFINED"
            }
        );
        assert_eq!(r.payload(), &Value::Null);
        assert!(
            r.text("refusal.what").unwrap().contains("offset"),
            "{}",
            r.line
        );
        lines.push(r.line);
    }
    assert_valid(&lines);
}

#[test]
fn changing_the_thermometer_witness_breaks_replay() {
    let mut args = [&["durability", "retention", SPLIT][..], OFFSET].concat();
    let a = fchem(&args);
    *args.last_mut().unwrap() = "1";
    let b = fchem(&args);
    assert_eq!(a.exit, 0, "{}", a.line);
    assert_eq!(b.exit, 0, "{}", b.line);
    assert_ne!(a.text("inputs_blake3"), b.text("inputs_blake3"));
    assert_eq!(a.payload().get("cycles"), b.payload().get("cycles"));
    let exact = replay_scan("offset", &a.line);
    assert_eq!(exact.exit, 0, "{}", exact.line);
    let edit = a.line.replace(
        r#""min_change_offset_K":"1/4""#,
        r#""min_change_offset_K":"0""#,
    );
    assert_ne!(edit, a.line);
    let tampered = replay_scan("changed-offset", &edit);
    assert_eq!(
        (tampered.exit, tampered.code()),
        (2, "FCHEM-GYM-REPLAY-DIFFERS")
    );
    assert!(
        tampered
            .line
            .contains("payload.corrected_band.cycles.1.min_change_offset_K"),
        "{}",
        tampered.line
    );
    let plain = fchem(&[
        "durability",
        "retention",
        SPLIT,
        "--between-k",
        "300",
        "302",
    ]);
    let extra = format!(
        r#""band":{},"corrected_band":"#,
        plain.payload().get("band").unwrap().to_json()
    );
    for (from, to) in [
        (r#""min_heat_offset_K":"#, r#""other":"#),
        (r#""max_heat_offset_K":"#, r#""unused":"#),
        (
            r#""min_change_offset_K":"1/4""#,
            r#""min_change_offset_K":"1/0""#,
        ),
        (r#""corrected_band":"#, extra.as_str()),
    ] {
        let changed = a.line.replacen(from, to, 1);
        assert_ne!(changed, a.line);
        assert!(Value::parse(changed.trim_end()).is_ok());
        assert!(validate(&[changed]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
    assert_valid(&[a.line, b.line, exact.line, tampered.line, plain.line]);
}

#[test]
fn reject_ambiguous_and_unmeasured_ramp_cutoffs() {
    let mut results = Vec::new();
    for (options, exit) in [
        (&["--through-k"][..], 1),
        (&["--through-k", "NaN"], 1),
        (&["--through-k", "300", "--through-k", "302"], 1),
        (&["--through-k", "303.1"], 2),
    ] {
        let bad = fchem(&[&["durability", "retention", FILE][..], options].concat());
        assert_eq!(bad.exit, exit, "{}", bad.line);
        assert_eq!(bad.payload(), &Value::Null);
        assert!(bad.text("refusal.fix").is_some());
        results.push(bad.line);
    }
    assert_valid(&results);
}

#[test]
fn the_schema_rejects_promotions_and_lost_cycle_values() {
    let ran = fchem(&["durability", "retention", FILE]);
    assert_valid(std::slice::from_ref(&ran.line));
    for (from, to) in [
        (r#""mass_basis":"original""#, r#""mass_basis":"remaining""#),
        (
            r#""product_verdict":"Indeterminate""#,
            r#""product_verdict":"Pass""#,
        ),
        (
            r#""source_documents_verified":false"#,
            r#""source_documents_verified":true"#,
        ),
        (
            r#""retention":{"lo":"4/5""#,
            r#""retention":{"lo":"unspecified""#,
        ),
        (r#""retention_percent":"#, r#""removed":"#),
    ] {
        let bad = ran.line.replace(from, to);
        assert_ne!(bad, ran.line);
        let message = validate(&[bad]).unwrap_err();
        assert!(message.contains("PAYLOAD-SHAPE"), "{message}");
    }
}
