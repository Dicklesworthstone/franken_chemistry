//! Inverse humidity steps with the real executable.
#![forbid(unsafe_code)]
mod run;
use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, validate};
use std::io::Write;

const FILE: &str = "annex/fchem-cli/examples/inputs/humidity-step.mass";
const SAMPLE: &str = include_str!("../examples/inputs/humidity-step.mass");
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const MISSING: &str = "FCHEM-ID-MISSING-AXIS";
const SCHEMA: &str = "FCHEM-IO-SCHEMA-INVALID";

fn pipe(doc: &str, fit: bool) -> Ran {
    let mut args = vec!["polymer", "uptake", "-"];
    if fit {
        args.push("--fit");
    }
    run::fchem_input(&args, Some(doc))
}

#[test]
fn file_stdin_and_read_only_answers_agree_on_the_mass_history() {
    let file = fchem(&["polymer", "uptake", FILE, "--fit"]);
    let piped = pipe(SAMPLE, true);
    let raw = pipe(SAMPLE, false);
    for r in [&file, &piped, &raw] {
        assert_eq!(r.exit, 0, "{} ms: {}", r.elapsed_ms, r.line);
        assert_eq!(r.text("claim_class"), Some("Estimated"));
        assert_eq!(
            r.envelope.at("passport.authority.admitted"),
            Some(&Value::Null)
        );
        assert_eq!(
            r.envelope.get("writes_to_chemdb"),
            Some(&Value::Bool(false))
        );
        assert_eq!(r.text("payload.origin"), Some("synthetic"));
        assert_eq!(r.text("payload.change_mg.lo"), Some("3.992997"));
        assert_eq!(r.text("payload.change_mg.hi"), Some("4.006997"));
        assert_eq!(
            r.text("payload.worst_abs_rate_mg_s"),
            Some("4049/6000000000")
        );
        assert_eq!(r.payload().at("meets_rate_limit"), Some(&Value::Bool(true)));
        assert_eq!(r.payload().get("readings"), file.payload().get("readings"));
    }
    assert_eq!(piped.payload(), file.payload());
    assert_eq!(piped.text("inputs_blake3"), file.text("inputs_blake3"));
    assert_ne!(piped.text("inputs_blake3"), raw.text("inputs_blake3"));
    assert_eq!(raw.payload().get("fit"), Some(&Value::Null));
    let changed = pipe(&SAMPLE.replace("100 100\n", "100 101\n"), true);
    assert_eq!(changed.exit, 0, "{}", changed.line);
    assert_ne!(changed.text("inputs_blake3"), file.text("inputs_blake3"));
    assert_ne!(
        changed.text("passport.provenance"),
        file.text("passport.provenance")
    );
    let path = "fit.apparent_mutual_m2_s";
    assert_ne!(changed.payload().at(path), file.payload().at(path));
    assert_eq!(
        file.text("payload.fit.apparent_mutual_m2_s.unit"),
        Some("m^2/s")
    );
    assert_valid(&[file.line, piped.line, raw.line, changed.line]);
}

#[test]
fn failed_fit_preserves_the_same_readings_without_a_diffusivity() {
    let foil = SAMPLE
        .replace("99.995 100.005", "99.95 100.05")
        .replace("100.223676 100.227676", "100.189 100.191")
        .replace("100.449352 100.453352", "100.489 100.491");
    let without = |word: &str| {
        SAMPLE
            .lines()
            .filter(|l| !l.starts_with(word))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut lines = Vec::new();
    for (input, code) in [
        (foil, DOMAIN),
        (
            SAMPLE.replace("0.000002", "0.00000001"),
            "FCHEM-PROT-NOT-EQUILIBRATED",
        ),
        (without("model "), MISSING),
        (without("equilibrium_"), MISSING),
        (
            SAMPLE.replace("100.449352 100.453352", "100.00 100.01"),
            DOMAIN,
        ),
    ] {
        let read = pipe(&input, false);
        let fit = pipe(&input, true);
        assert_eq!(read.exit, 0, "{}", read.line);
        assert_eq!((fit.exit, fit.code()), (2, code), "{}", fit.line);
        assert_eq!(fit.text("claim_class"), Some("Refused"));
        assert_eq!(fit.payload(), read.payload());
        assert_eq!(fit.payload().get("fit"), Some(&Value::Null));
        assert!(fit.text("refusal.deciding_experiment").is_some());
        lines.extend([fit.line, read.line]);
    }
    assert_valid(&lines);
}

#[test]
fn units_identity_and_protocol_are_checked_before_a_fit() {
    let mut lines = Vec::new();
    for (from, to, code) in [
        ("origin synthetic", "origin Verified", SCHEMA),
        ("specimen invented", "specimen a\nspecimen b", SCHEMA),
        ("source synthetic", "method synthetic", MISSING),
        ("time_s mass_lo_mg", "time_s mass_lo_g", SCHEMA),
        ("humidity_fraction 0 0.75", "humidity_fraction 0 75", DOMAIN),
        ("exposed_faces 1", "exposed_faces 3", DOMAIN),
        ("fick-mutual", "tracer", "FCHEM-RUNG-DIFFUSION-KIND"),
        ("thickness_um 100 100", "thickness_um 101 100", SCHEMA),
        ("25 100.223676", "0 100.223676", DOMAIN),
        ("103.997937", "NaN", SCHEMA),
        ("late_start_s 44000", "late_start_s 50000", DOMAIN),
        ("late_start_s 44000", "late_start_s 44001", DOMAIN),
        ("equilibrium_source", "other", MISSING),
        (
            "temperature_k 298.15",
            "temperature_k 298.15\nextraneous 3",
            SCHEMA,
        ),
    ] {
        let changed = SAMPLE.replacen(from, to, 1);
        assert_ne!(changed, SAMPLE);
        let r = pipe(&changed, true);
        assert_eq!(r.code(), code, "{from}: {}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    assert_valid(&lines);
}

#[test]
fn a_blank_tail_does_not_change_the_observations_but_changes_replay() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).unwrap();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut envelopes = Vec::new();
    for fit in [false, true] {
        let base = format!("film-{}-{stamp}-{fit}", std::process::id());
        let file = dir.join(format!("{base}.mass"));
        let saved = dir.join(format!("{base}.json"));
        let receipt = saved.to_str().unwrap();
        let mut input = std::fs::File::create_new(&file).unwrap();
        let doc = format!("{}\r\n \t\r\n", SAMPLE.replace('\n', "\r\n"));
        input.write_all(doc.as_bytes()).unwrap();
        let mut args = vec!["polymer", "uptake", file.to_str().unwrap()];
        if fit {
            args.push("--fit");
        }
        let mut save = args.clone();
        save.extend(["--out-receipt", receipt]);
        let original = pipe(SAMPLE, fit);
        let crlf = pipe(&doc, fit);
        let recorded = fchem(&save);
        let same = fchem(&["replay", receipt]);
        assert_eq!(same.exit, 0, "{}", same.line);
        input.write_all(b"\n").unwrap();
        let padded = fchem(&args);
        for result in [&original, &recorded, &crlf, &padded] {
            assert_eq!(result.exit, 0, "{}", result.line);
            assert_eq!(result.payload(), original.payload());
        }
        assert_eq!(recorded.text("inputs_blake3"), crlf.text("inputs_blake3"));
        assert_ne!(original.text("inputs_blake3"), crlf.text("inputs_blake3"));
        assert_ne!(padded.text("inputs_blake3"), recorded.text("inputs_blake3"));
        let replay = fchem(&["replay", receipt]);
        assert_eq!(
            (replay.exit, replay.code()),
            (2, "FCHEM-GYM-REPLAY-INCOMPLETE"),
            "{}",
            replay.line
        );
        envelopes.extend([
            original.line,
            recorded.line,
            crlf.line,
            padded.line,
            same.line,
            replay.line,
        ]);
    }
    assert_valid(&envelopes);
}

#[test]
fn a_blank_tail_cannot_hide_an_interior_gap_or_evade_the_byte_limit() {
    let at_limit = format!("{SAMPLE}{}", "\n".repeat(65536 - SAMPLE.len()));
    let last = pipe(&at_limit, false);
    assert_eq!(last.exit, 0, "{}", last.line);
    let extra = pipe(&format!("{at_limit}\n"), false);
    assert_eq!(
        (extra.exit, extra.code()),
        (3, "FCHEM-WK-BUDGET"),
        "{}",
        extra.line
    );
    let mut lines = vec![last.line, extra.line];
    for (field, row) in [("origin synthetic", 2), ("25 100.223676", 16)] {
        let r = pipe(&SAMPLE.replace(field, &format!(" \t\n{field}")), true);
        assert_eq!((r.exit, r.code()), (1, SCHEMA));
        assert!(
            r.line.contains(&format!("empty line {row} inside")),
            "{}",
            r.line
        );
        lines.push(r.line);
    }
    assert_valid(&lines);
}

#[test]
fn a_kelvin_label_is_confirmed_before_the_trace_can_be_used() {
    let step =
        |word: &str| SAMPLE.replace("temperature_k 298.15", &format!("temperature_k {word}"));
    let mut lines = Vec::new();
    for fit in [false, true] {
        let original = pipe(SAMPLE, fit);
        assert_eq!(original.exit, 0, "{}", original.line);
        for (word, expected) in [
            ("298.15K", "298.15"),
            ("25K", "25"),
            ("200", "200"),
            ("1/3K", "1/3"),
        ] {
            let result = pipe(&step(word), fit);
            assert_eq!(result.exit, 0, "{word} {}", result.line);
            assert_eq!(result.text("payload.temperature_k"), Some(expected));
            assert_eq!(
                result.payload().to_json(),
                original.payload().to_json().replace(
                    r#""temperature_k":"298.15""#,
                    &format!(r#""temperature_k":"{expected}""#)
                )
            );
            assert_ne!(result.text("inputs_blake3"), original.text("inputs_blake3"));
            lines.push(result.line);
        }
        for word in ["25", "25°C", "25C", "199.99", "25KK", "25k", "25 K", "K"] {
            let r = pipe(&step(word), fit);
            assert_eq!((r.exit, r.code()), (1, SCHEMA), "{word} {}", r.line);
            assert_eq!(r.payload(), &Value::Null);
            if matches!(word, "25" | "25°C" | "25C") {
                assert!(r.line.contains("25 °C is 298.15 K."), "{}", r.line);
                assert!(r.line.contains("25K"));
            }
            lines.push(r.line);
        }
        for word in ["-1", "0", "0K"] {
            let r = pipe(&step(word), fit);
            assert_eq!((r.exit, r.code()), (2, DOMAIN), "{word} {}", r.line);
            lines.push(r.line);
        }
        lines.push(original.line);
    }
    assert_valid(&lines);
}

#[test]
fn a_changed_bound_breaks_replay_and_the_schema_requires_both_witnesses() {
    let file = fchem(&["polymer", "uptake", FILE, "--fit"]);
    assert_eq!(file.exit, 0, "{}", file.line);
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let replay = |label: &str, data: &str| {
        let path = base.join(format!(
            "uptake-{}-{stamp}-{label}.json",
            std::process::id()
        ));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(data.as_bytes())
            .unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let same = replay("same", &file.line);
    assert_eq!(same.exit, 0, "{}", same.line);
    let lo = file
        .payload()
        .at("fit.apparent_mutual_m2_s.lo")
        .unwrap()
        .to_json();
    let tampered = file.line.replacen(
        &format!(r#""apparent_mutual_m2_s":{{"lo":{lo}"#),
        r#""apparent_mutual_m2_s":{"lo":0.0000000000001"#,
        1,
    );
    assert_ne!(file.line, tampered);
    let altered = replay("diff", &tampered);
    assert_eq!(
        altered.code(),
        "FCHEM-GYM-REPLAY-DIFFERS",
        "{}",
        altered.line
    );
    for (a, b) in [
        (r#""fast":"#, r#""extra":"#),
        (r#""slow":"#, r#""early":"#),
        (r#""unit":"m^2/s""#, r#""unit":"m/s""#),
        (r#""meets_rate_limit":true"#, r#""meets_rate_limit":false"#),
    ] {
        let bad = file.line.replacen(a, b, 1);
        assert_ne!(bad, file.line);
        assert!(validate(&[bad]).is_err());
    }
    assert_valid(&[file.line, same.line, tampered, altered.line]);
}
