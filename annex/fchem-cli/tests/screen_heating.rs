//! One composition and two heat balances through the complete CLI.
#![forbid(unsafe_code)]

mod run;

use fchem_cli::json::Value;
use fchem_elements::Rational as Q;
use run::{Ran, assert_valid, fchem, fchem_input, validate};
use std::io::Write;

const FILE: &str = "annex/fchem-cli/examples/inputs/partial-melt.json";
const SAMPLE: &str = include_str!("../examples/inputs/partial-melt.json");
const REGULAR: &str = include_str!("../examples/inputs/regular-liquid.json");
const CELLS: &str = include_str!("../examples/inputs/level-mixture.json");

fn argv(path: &str) -> Vec<&str> {
    vec![
        "screen",
        "liquidus",
        path,
        "--origin",
        "synthetic",
        "--source",
        "invented mixture",
    ]
}
fn ask(input: &str, start: &str) -> Ran {
    let mut args = argv("-");
    args.extend(["--heat-from", start]);
    fchem_input(&args, Some(input))
}
fn close(r: &Ran, field: &str, value: &str) {
    let number = |bound| {
        r.text(&format!("payload.heating.{field}.{bound}"))
            .unwrap()
            .parse::<Q>()
            .unwrap()
    };
    let (lo, hi) = (number("lo"), number("hi"));
    let expected = value.parse::<Q>().unwrap();
    assert!(
        lo <= expected && expected <= hi,
        "{field} {value}: {}",
        r.line
    );
    assert!(hi.checked_sub(lo).unwrap() <= "0.00001".parse::<Q>().unwrap());
}

#[test]
fn all_reports_use_the_same_recipe_and_the_same_final_inventory() {
    let plain = fchem(&argv(FILE));
    assert_eq!(plain.exit, 0, "{} ms: {}", plain.elapsed_ms, plain.line);
    assert!(plain.payload().get("heating").is_none());
    let mut args = argv(FILE);
    args.extend(["--heat-from", "210K", "--fractions", "--solidus"]);
    let on_disk = fchem(&args);
    args[2] = "-";
    let piped = fchem_input(&args, Some(SAMPLE));
    let reverse = fchem_input(
        &[
            "screen",
            "liquidus",
            "-",
            "--solidus",
            "--source",
            "invented mixture",
            "--fractions",
            "--heat-from",
            "210K",
            "--origin",
            "synthetic",
        ],
        Some(SAMPLE),
    );
    for answer in [&piped, &reverse, &on_disk] {
        assert_eq!(answer.exit, 0, "{}", answer.line);
        assert_eq!(answer.text("claim_class"), Some("Estimated"));
        assert_eq!(
            answer.envelope.at("passport.authority.admitted"),
            Some(&Value::Null)
        );
        assert_eq!(answer.payload(), piped.payload());
        assert_eq!(
            answer.payload().get("recipe"),
            plain.payload().get("recipe")
        );
        assert_eq!(
            answer.payload().at("heating.final_liquid_mole_fraction"),
            answer.payload().at("fractions.liquid_mole_fraction")
        );
        assert_eq!(
            answer.text("payload.heating.initial_liquid_mole_fraction.hi"),
            Some("0")
        );
        assert_eq!(
            answer.text("payload.solidus.temperature_K.lo"),
            Some("232.890809")
        );
        assert_eq!(
            answer.text("payload.heating.comparison"),
            Some("pooled-higher")
        );
        close(answer, "pooled_J_mol", "5794.2488746908");
        close(answer, "separate_J_mol", "0");
        close(answer, "gain_J_mol", "5794.2488746908");
        close(answer, "mixing_change_J_mol", "0");
    }
    assert_eq!(on_disk.text("inputs_blake3"), piped.text("inputs_blake3"));
    let late = ask(&SAMPLE.replace("235", "310"), "235K");
    assert_eq!(late.exit, 0, "{}", late.line);
    assert_eq!(
        late.text("payload.heating.comparison"),
        Some("separate-higher")
    );
    assert_eq!(
        late.payload().at("heating.initial_liquid_mole_fraction"),
        piped.payload().at("heating.final_liquid_mole_fraction")
    );
    close(&late, "gain_J_mol", "-5794.2488746908");
    let warm = ask(SAMPLE, "234K");
    let early = ask(SAMPLE, "210K");
    assert_eq!(warm.exit, 0, "{}", warm.line);
    assert_eq!(early.exit, 0, "{}", early.line);
    assert_ne!(warm.text("inputs_blake3"), early.text("inputs_blake3"));
    assert_ne!(
        warm.payload().get("heating"),
        early.payload().get("heating")
    );
    assert_eq!(
        early.payload().get("heating"),
        piped.payload().get("heating")
    );
    assert_valid(&[
        plain.line,
        on_disk.line,
        piped.line,
        reverse.line,
        warm.line,
        early.line,
        late.line,
    ]);
}

#[test]
fn enthalpy_is_per_mole_of_feed_including_the_excess_once() {
    let whole = REGULAR.replace("278", "320");
    let hot = ask(&whole, "210K");
    assert_eq!(hot.exit, 0, "{}", hot.line);
    // All 30 and 70 portions dissolve. W x(1-x) = 420 J/mol.
    close(&hot, "mixing_change_J_mol", "420");
    close(&hot, "gain_J_mol", "420");
    close(&hot, "pooled_J_mol", "12420");
    let uncertain = ask(&whole.replace("[2000, 2000]", "[-2000, 2000]"), "210K");
    assert_eq!(uncertain.exit, 0, "{}", uncertain.line);
    assert_eq!(
        uncertain.text("payload.heating.comparison"),
        Some("unresolved")
    );
    assert_eq!(
        uncertain.text("payload.heating.gain_J_mol.lo"),
        Some("-420")
    );
    assert_eq!(uncertain.text("payload.heating.gain_J_mol.hi"), Some("420"));
    let levels = ask(CELLS, "180K");
    assert_eq!(levels.exit, 0, "{}", levels.line);
    assert!(levels.payload().get("cells").is_some());
    assert_eq!(levels.text("payload.heating.start_K"), Some("180"));
    close(&levels, "mixing_change_J_mol", "0");
    assert_valid(&[hot.line, uncertain.line, levels.line]);
}

#[test]
fn malformed_syntax_is_rejected_before_file_access_and_grid_limits_are_typed() {
    let mut lines = Vec::new();
    for tail in [
        vec!["--heat-from"],
        vec!["--heat-from", "210"],
        vec!["--heat-from", "25°C"],
        vec!["--heat-from", "--fractions"],
        vec!["--heat-from", "NaNK"],
        vec!["--heat-from", "210K", "--heat-from", "210K"],
    ] {
        let mut args = argv("not-present-for-heating.json");
        args.extend(tail);
        let r = fchem(&args);
        assert_eq!(
            (r.exit, r.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            r.line
        );
        assert!(r.line.contains("--heat-from"));
        lines.push(r.line);
    }
    for start in ["0K", "199.99K", "235K", "236K", "201.1234567K"] {
        let r = ask(SAMPLE, start);
        assert_eq!(
            (r.exit, r.code()),
            (2, "FCHEM-RUNG-OUT-OF-DOMAIN"),
            "{}",
            r.line
        );
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    assert_valid(&lines);
}

#[test]
fn changing_the_heat_breaks_replay_and_the_public_schema_checks_units_and_bounds() {
    let mut args = argv(FILE);
    args.extend(["--heat-from", "210K"]);
    let r = fchem(&args);
    assert_eq!(r.exit, 0, "{}", r.line);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).unwrap();
    let when = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let replay = |name: &str, json: &str| {
        let path = dir.join(format!("heating-{}-{when}-{name}.json", std::process::id()));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(json.as_bytes())
            .unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let ok = replay("base", &r.line);
    assert_eq!(ok.exit, 0, "{}", ok.line);
    let tampered = r.line.replacen(
        r#""gain_J_mol":{"lo":"5794"#,
        r#""gain_J_mol":{"lo":"5793"#,
        1,
    );
    assert_ne!(tampered, r.line);
    let changed = replay("change", &tampered);
    assert_eq!(
        changed.code(),
        "FCHEM-GYM-REPLAY-DIFFERS",
        "{}",
        changed.line
    );
    assert!(changed.line.contains("payload.heating.gain_J_mol.lo"));
    for (a, b) in [
        ("pooled_J_mol", "pooled_J_g"),
        ("initial_liquid_mole_fraction", "initial_mass_fraction"),
        (r#""start_K":"210""#, r#""start_K":"0""#),
        (r#""pooled_J_mol":{"lo":""#, r#""pooled_J_mol":{"lo":"-"#),
        (
            r#""mixing_change_J_mol":{"lo":"0""#,
            r#""mixing_change_J_mol":{"lo":"0.0000001""#,
        ),
        ("pooled-higher", "validated"),
        ("per mole of the original charge", "per mole of liquid"),
    ] {
        let bad = r.line.replacen(a, b, 1);
        assert_ne!(bad, r.line);
        assert!(validate(&[bad]).is_err(), "accepted {a}");
    }
    let help = fchem(&["screen", "liquidus", "--help"]);
    assert!(help.line.contains("--heat-from 210K"));
    let printed = run::fchem_command()
        .args(args)
        .args(["--format", "table"])
        .output()
        .unwrap();
    let table = String::from_utf8(printed.stdout).unwrap();
    assert!(printed.status.success(), "{table}");
    // JSON encloses the full result. The table marks its six significant digits as rounded.
    for expected in [
        "heating.pooled_J_mol ≈5794.25",
        "heating.separate_J_mol 0",
        "heating.mixing_change_J_mol 0",
        "heating.gain_J_mol ≈5794.25",
        "heating.comparison pooled-higher",
    ] {
        assert!(
            table
                .lines()
                .any(|line| line.split_whitespace().eq(expected.split_whitespace())),
            "{expected} missing in {table}"
        );
    }
    assert_valid(&[r.line, tampered, ok.line, changed.line, help.line]);
}
