//! Binary regular liquid requests exercise the same recipe, amount and replay paths.
#![forbid(unsafe_code)]

mod run;
use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, fchem_input, validate};
use std::io::Write;

const FILE: &str = "annex/fchem-cli/examples/inputs/regular-liquid.json";
const SAMPLE: &str = include_str!("../examples/inputs/regular-liquid.json");
const MANY: &str = include_str!("../examples/inputs/four-solids.json");
const CELLS: &str = include_str!("../examples/inputs/level-mixture.json");
const SCHEMA: &str = "FCHEM-IO-SCHEMA-INVALID";
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";

fn args(path: &str) -> [&str; 8] {
    [
        "screen",
        "liquidus",
        path,
        "--origin",
        "synthetic",
        "--source",
        "invented regular liquid",
        "--fractions",
    ]
}
fn pipe(text: &str) -> Ran {
    fchem_input(&args("-"), Some(text))
}
fn interaction(data: &str, w: &str) -> String {
    data.replacen(
        r#""components":"#,
        &format!(r#""liquid_interaction_J_mol":{w},"components":"#),
        1,
    )
}

#[test]
fn signed_range_is_bound_to_the_input_and_controls_both_caps_and_inventory() {
    let file = fchem(&args(FILE));
    let stdin = pipe(SAMPLE);
    let plain = fchem(&args(FILE)[..7]);
    for r in [&file, &stdin, &plain] {
        assert_eq!(r.exit, 0, "{} ms: {}", r.elapsed_ms, r.line);
        assert_eq!(r.text("claim_class"), Some("Estimated"));
        assert_eq!(
            r.envelope.at("passport.authority.admitted"),
            Some(&Value::Null)
        );
        assert_eq!(r.text("payload.schema"), Some("fchem.screen-liquidus.v1"));
        assert_eq!(r.text("payload.liquid_interaction_J_mol.lo"), Some("2000"));
        assert_eq!(r.text("payload.liquid_interaction_J_mol.hi"), Some("2000"));
        assert_eq!(r.text("payload.at_target"), Some("excluded"));
        assert_eq!(r.text("payload.best_liquidus_K.lo"), Some("283.48286"));
        assert_eq!(r.text("payload.recipe_liquidus_K.hi"), Some("283.482861"));
        assert_eq!(
            r.envelope.at("payload.recipe"),
            file.envelope.at("payload.recipe")
        );
        assert!(r.text("payload.limits.0").unwrap().contains("W x(1-x)"));
        assert!(!r.line.contains("ideal-liquid-pure-crystals"));
    }
    assert_eq!(file.payload(), stdin.payload());
    assert_eq!(file.text("inputs_blake3"), stdin.text("inputs_blake3"));
    assert!(plain.payload().get("fractions").is_none());
    assert_eq!(file.text("payload.fractions.state"), Some("partial"));
    let mut lines = Vec::new();
    for (w, verdict, state, cap) in [
        ("[-2000, -2000]", "supported", "liquid", "72"),
        ("[-2000, 2000]", "unresolved", "unresolved", "59"),
    ] {
        let v = pipe(&SAMPLE.replace("[2000, 2000]", w));
        assert_eq!(v.exit, 0, "{}", v.line);
        assert_ne!(stdin.text("inputs_blake3"), v.text("inputs_blake3"));
        assert_ne!(
            stdin.text("passport.provenance"),
            v.text("passport.provenance")
        );
        assert_eq!(v.text("payload.liquid_interaction_J_mol.lo"), Some("-2000"));
        assert_eq!(v.text("payload.at_target"), Some(verdict));
        assert_eq!(v.text("payload.fractions.state"), Some(state));
        assert_eq!(
            v.envelope.at("payload.recipe.0.sufficient_cap"),
            Some(&Value::Number(cap.into()))
        );
        lines.push(v.line);
    }
    lines.extend([file.line, stdin.line, plain.line]);
    assert_valid(&lines);
}

#[test]
fn a_cell_coefficient_is_per_mole_of_molecules() {
    let ideal = pipe(CELLS);
    let zero = pipe(&interaction(CELLS, "[0,0]"));
    let shifted = pipe(&interaction(CELLS, "[1000,1000]"));
    for r in [&ideal, &zero, &shifted] {
        assert_eq!(r.exit, 0, "{}", r.line);
        assert_eq!(
            r.text("payload.schema"),
            Some("fchem.screen-cell-liquidus.v1")
        );
        assert_eq!(
            r.envelope.at("payload.cells"),
            ideal.envelope.at("payload.cells")
        );
    }
    assert!(ideal.payload().get("liquid_interaction_J_mol").is_none());
    assert_eq!(zero.text("payload.liquid_interaction_J_mol.lo"), Some("0"));
    for field in [
        "recipe",
        "best_liquidus_K",
        "recipe_liquidus_K",
        "fractions",
        "at_target",
    ] {
        assert_eq!(ideal.payload().get(field), zero.payload().get(field));
    }
    assert_eq!(ideal.text("payload.at_target"), Some("supported"));
    assert_eq!(shifted.text("payload.at_target"), Some("excluded"));
    assert_eq!(
        shifted.text("payload.best_liquidus_K.lo"),
        Some("215.16567")
    );
    assert_eq!(shifted.text("payload.fractions.state"), Some("solid"));
    assert!(
        validate(&[shifted
            .line
            .replace(r#""hi":"1000""#, r#""hi":"1.2345678""#)])
        .is_err()
    );
    assert_valid(&[ideal.line, zero.line, shifted.line]);
}

#[test]
fn no_implicit_fallback_to_ideal_for_incomplete_or_unstable_inputs() {
    let mut lines = Vec::new();
    for (w, code) in [
        ("0", SCHEMA),
        ("null", SCHEMA),
        ("[1]", SCHEMA),
        ("[1,2,3]", SCHEMA),
        ("[2,1]", SCHEMA),
        (r#"["0","1"]"#, SCHEMA),
        ("[0,0.0000001]", DOMAIN),
        ("[0,3325.785048]", DOMAIN),
        ("[-12000,0]", DOMAIN),
    ] {
        let r = pipe(&SAMPLE.replace("[2000, 2000]", w));
        assert_eq!(r.code(), code, "{w}: {}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    for (bad, code) in [
        (interaction(SAMPLE, "[0,0]"), SCHEMA),
        (interaction(MANY, "[0,0]"), DOMAIN),
        (interaction(CELLS, "[-1930,0]"), DOMAIN),
        (
            SAMPLE.replace("liquid_interaction_J_mol", "interaction"),
            SCHEMA,
        ),
    ] {
        let r = pipe(&bad);
        assert_eq!(r.code(), code, "{}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    assert_valid(&lines);
}

#[test]
fn replay_recomputes_the_claimed_interaction_even_if_the_schema_accepts_it() {
    let r = fchem(&args(FILE));
    assert_eq!(r.exit, 0, "{}", r.line);
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(root).unwrap();
    let tag = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let replay = |label: &str, s: &str| {
        let path = root.join(format!("regular-{}-{tag}-{label}.json", std::process::id()));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(s.as_bytes())
            .unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let same = replay("original", &r.line);
    assert_eq!(same.exit, 0, "{}", same.line);
    let changed = r.line.replacen(r#""lo":"2000""#, r#""lo":"1900""#, 1);
    assert_ne!(changed, r.line);
    let other = replay("changed", &changed);
    assert_eq!(other.code(), "FCHEM-GYM-REPLAY-DIFFERS", "{}", other.line);
    for (from, to) in [
        (r#""liquid_interaction_J_mol":"#, r#""unlisted":"#),
        (r#""lo":"2000""#, r#""lo":2000"#),
        (r#""hi":"2000""#, r#""hi":"1000000000001""#),
        (r#""lo":"2000","hi":"2000""#, r#""lo":"2000""#),
        (
            r#","liquid_interaction_J_mol":{"lo":"2000","hi":"2000"}"#,
            "",
        ),
        ("W x(1-x)", "ideal mixing"),
    ] {
        let bad = r.line.replacen(from, to, 1);
        assert_ne!(bad, r.line);
        assert!(validate(&[bad]).is_err());
    }
    assert_valid(&[r.line, changed, same.line, other.line]);
}
