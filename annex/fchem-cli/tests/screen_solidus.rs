//! First, last and target must refer to one charge in the actual CLI.
#![forbid(unsafe_code)]

mod run;

use fchem_cli::json::Value;
use fchem_elements::Rational as Q;
use run::{Ran, assert_valid, fchem, fchem_input, validate};
use std::io::Write;
use std::process::Command;

const FILE: &str = "annex/fchem-cli/examples/inputs/partial-melt.json";
const SAMPLE: &str = include_str!("../examples/inputs/partial-melt.json");
const REGULAR: &str = include_str!("../examples/inputs/regular-liquid.json");
const CELLS: &str = include_str!("../examples/inputs/level-mixture.json");
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

fn args(path: &str) -> [&str; 9] {
    [
        "screen",
        "liquidus",
        path,
        "--origin",
        "synthetic",
        "--source",
        "invented mixture",
        "--solidus",
        "--fractions",
    ]
}
fn ask(text: &str) -> Ran {
    fchem_input(&args("-"), Some(text))
}
fn contains(object: &Value, key: &str, expected: &str) {
    let bounds = object.get(key).unwrap();
    let number = |k| {
        bounds
            .get(k)
            .unwrap()
            .as_str()
            .unwrap()
            .parse::<Q>()
            .unwrap()
    };
    let x = expected.parse::<Q>().unwrap();
    let (a, b) = (number("lo"), number("hi"));
    assert!(a <= x && x <= b, "{key} {bounds:?} misses {expected}");
    assert!(
        b.checked_sub(a).unwrap() <= "0.000002".parse::<Q>().unwrap(),
        "{key} {bounds:?}"
    );
}

#[test]
fn first_liquid_and_inventory_at_the_target_are_independent_reports() {
    let file = fchem(&args(FILE));
    let stdin = ask(SAMPLE);
    let reordered = fchem(&[
        "screen",
        "liquidus",
        FILE,
        "--fractions",
        "--source",
        "invented mixture",
        "--solidus",
        "--origin",
        "synthetic",
    ]);
    let early = fchem(&[
        "screen",
        "liquidus",
        FILE,
        "--solidus",
        "--fractions",
        "--origin",
        "synthetic",
        "--source",
        "invented mixture",
    ]);
    for r in [&file, &stdin, &reordered, &early] {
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
        assert_eq!(r.payload(), file.payload());
        assert_eq!(r.text("payload.fractions.state"), Some("partial"));
        assert_eq!(r.text("payload.at_target"), Some("excluded"));
    }
    let plain = fchem(&args(FILE)[..7]);
    let first = fchem(&args(FILE)[..8]);
    assert!(plain.payload().get("solidus").is_none());
    assert!(first.payload().get("fractions").is_none());
    assert_eq!(file.text("inputs_blake3"), stdin.text("inputs_blake3"));
    for r in [&early, &reordered, &plain, &first] {
        assert_eq!(r.exit, 0, "{}", r.line);
        assert_ne!(r.text("inputs_blake3"), file.text("inputs_blake3"));
        let Value::Object(fields) = r.payload() else {
            panic!("missing report")
        };
        for (key, value) in fields {
            assert_eq!(file.payload().get(key), Some(value), "{key}");
        }
    }
    assert_eq!(
        first.payload().get("solidus"),
        file.payload().get("solidus")
    );
    let s = file.payload().get("solidus").unwrap();
    contains(s, "temperature_K", "232.890809417921");
    contains(s, "melting_span_K", "7.059343937859");
    contains(s, "max_liquid_mole_fraction", "0.4");
    let recipe = file.payload().get("recipe").unwrap().as_array().unwrap();
    let rows = s.get("first_liquid").unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 4);
    for (x, n) in rows.iter().zip(recipe) {
        assert_eq!(x.get("smiles"), n.get("smiles"));
        contains(x, "mole_fraction", "0.25");
    }
    assert_valid(&[
        file.line,
        stdin.line,
        reordered.line,
        early.line,
        plain.line,
        first.line,
    ]);
}

#[test]
fn cell_and_regular_requests_keep_their_own_reference_and_pressure() {
    let a = ask(CELLS);
    assert_eq!(
        a.text("payload.schema"),
        Some("fchem.screen-cell-liquidus.v1"),
        "{}",
        a.line
    );
    assert_eq!(a.text("payload.pressure_Pa"), Some("100000"));
    let s = a.payload().get("solidus").unwrap();
    contains(s, "temperature_K", "197.631526066903");
    contains(s, "melting_span_K", "0.535938877958");
    let rows = s.get("first_liquid").unwrap().as_array().unwrap();
    for row in rows {
        let x = match row.get("smiles").and_then(Value::as_str).unwrap() {
            "CCO" => "0.3819660112501",
            "CCCO" => "0.6180339887499",
            other => panic!("unexpected {other}"),
        };
        contains(row, "mole_fraction", x);
    }
    let b = ask(REGULAR);
    assert_eq!(
        b.text("payload.liquid_interaction_J_mol.lo"),
        Some("2000"),
        "{}",
        b.line
    );
    let s = b.payload().get("solidus").unwrap();
    contains(s, "temperature_K", "273.145554987508");
    contains(s, "max_liquid_mole_fraction", "0.6");
    let changed = ask(&REGULAR.replace("[2000, 2000]", "[-2000, -2000]"));
    assert_ne!(b.text("inputs_blake3"), changed.text("inputs_blake3"));
    assert_ne!(
        b.text("passport.provenance"),
        changed.text("passport.provenance")
    );
    contains(
        changed.payload().get("solidus").unwrap(),
        "temperature_K",
        "251.293910588508",
    );
    assert_valid(&[a.line, b.line, changed.line]);
}

#[test]
fn do_not_extrapolate_the_first_melt_or_open_a_file_for_invalid_options() {
    let clipped = SAMPLE
        .replace("[200, 350]", "[235, 350]")
        .replace("[4000, 4000]", "[2600, 2600]");
    let old = fchem_input(&args("-")[..7], Some(&clipped));
    assert_eq!(old.exit, 0, "{}", old.line);
    let r = ask(&clipped);
    assert_eq!(
        (r.exit, r.code()),
        (2, "FCHEM-RUNG-OUT-OF-DOMAIN"),
        "{}",
        r.line
    );
    assert!(r.text("refusal.what").unwrap().contains("first melt"));
    assert!(
        r.text("refusal.fix")
            .unwrap()
            .contains("lower temperatures")
    );
    assert_eq!(r.payload(), &Value::Null);
    let mut lines = vec![old.line, r.line];
    for tail in [
        vec![
            "--solidus",
            "--origin",
            "synthetic",
            "--source",
            "x",
            "--solidus",
        ],
        vec![
            "--fractions",
            "--solidus",
            "--source",
            "x",
            "--origin",
            "synthetic",
            "--fractions",
        ],
        vec!["--origin", "--solidus", "synthetic", "--source", "x"],
        vec!["--origin", "synthetic", "--source", "--solidus", "x"],
        vec!["--source", "x", "--origin", "synthetic", "--solidus", "1"],
    ] {
        let mut a = vec!["screen", "liquidus", "absent-solidus-input.json"];
        a.extend(tail);
        let r = fchem(&a);
        assert_eq!((r.exit, r.code()), (1, USAGE), "{}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    assert_valid(&lines);
}

#[test]
fn replay_distinguishes_a_false_first_melt_from_malformed_data() {
    let r = fchem(&args(FILE));
    assert_eq!(r.exit, 0, "{}", r.line);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).unwrap();
    let when = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let replay = |label: &str, line: &str| {
        let path = dir.join(format!(
            "solidus-{}-{when}-{label}.json",
            std::process::id()
        ));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let ok = replay("original", &r.line);
    assert_eq!(
        ok.payload().get("same"),
        Some(&Value::Bool(true)),
        "{}",
        ok.line
    );
    let altered = r.line.replacen(r#""lo":"232.890809""#, r#""lo":"231""#, 1);
    assert_ne!(altered, r.line);
    let wrong = replay("edited", &altered);
    assert_eq!(wrong.code(), "FCHEM-GYM-REPLAY-DIFFERS", "{}", wrong.line);
    assert!(wrong.line.contains("payload.solidus.temperature_K.lo"));
    for (a, b) in [
        (r#""temperature_K":"#, r#""temperature_C":"#),
        (r#""lo":"232.890809""#, r#""lo":"232.8908091""#),
        (r#""melting_span_K":"#, r#""span":"#),
        (r#""first_liquid":"#, r#""composition":"#),
        (
            r#""max_liquid_mole_fraction":{"lo":""#,
            r#""max_liquid_mole_fraction":{"lo":"2"#,
        ),
        (r#""mole_fraction":{"lo":""#, r#""mole_fraction":{"lo":"-"#),
        ("any fraction of the whole charge", "the entire charge"),
    ] {
        let bad = r.line.replacen(a, b, 1);
        assert_ne!(r.line, bad);
        assert!(Value::parse(bad.trim()).is_ok());
        assert!(validate(&[bad]).is_err(), "accepted {a}");
    }
    assert_valid(&[r.line, altered, ok.line, wrong.line]);
}

#[test]
fn show_both_boundaries_in_the_table_and_explain_the_extra_switch() {
    let help = fchem(&["screen", "liquidus", "--help"]);
    assert!(
        help.line
            .contains("--solidus (also find the first melting temperature"),
        "{}",
        help.line
    );
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(args(FILE))
        .args(["--format", "table"])
        .output()
        .unwrap();
    let table = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{table}");
    for label in [
        "232.890809",
        "239.950153",
        "max_liquid_mole_fraction",
        "mole_fraction",
        "first_liquid",
        "melting_span_K",
        "CC(=O)O",
    ] {
        assert!(table.contains(label), "{label} missing in {table}");
    }
    assert_valid(&[help.line]);
}
