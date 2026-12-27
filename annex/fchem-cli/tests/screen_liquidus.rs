//! The liquidus question exercises whole mole portions and actual input bytes.
#![forbid(unsafe_code)]

mod run;
use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, fchem_input, validate};
use std::io::Write;

const FILE: &str = "annex/fchem-cli/examples/inputs/four-solids.json";
const SAMPLE: &str = include_str!("../examples/inputs/four-solids.json");
const SCHEMA: &str = "FCHEM-IO-SCHEMA-INVALID";
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";

fn args(path: &str) -> [&str; 7] {
    [
        "screen",
        "liquidus",
        path,
        "--origin",
        "synthetic",
        "--source",
        "invented mixture",
    ]
}
fn pipe(text: &str) -> Ran {
    fchem_input(&args("-"), Some(text))
}
fn number(n: u32) -> Value {
    Value::Number(n.to_string())
}

#[test]
fn equal_portions_meet_the_ceiling_and_all_four_crystals_can_be_last() {
    let file = fchem(&args(FILE));
    let stdin = pipe(SAMPLE);
    let flags = fchem(&[
        "screen",
        "liquidus",
        FILE,
        "--source",
        "invented mixture",
        "--origin",
        "synthetic",
    ]);
    for r in [&file, &stdin, &flags] {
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
        assert_eq!(r.text("payload.at_target"), Some("supported"));
        assert_eq!(r.text("payload.best_liquidus_K.lo"), Some("232.890809"));
        assert_eq!(r.text("payload.recipe_liquidus_K.hi"), Some("232.89081"));
        let recipe = r.envelope.at("payload.recipe").unwrap().as_array().unwrap();
        assert_eq!(recipe.len(), 4);
        for row in recipe {
            assert_eq!(row.get("parts"), Some(&number(25)));
            assert_eq!(row.get("sufficient_cap"), Some(&number(26)));
            assert_eq!(row.get("necessary_cap"), Some(&number(26)));
            assert_eq!(
                row.at("possible_last.0").and_then(Value::as_str),
                Some("alpha")
            );
        }
        assert_eq!(r.payload(), file.payload());
        assert_eq!(
            r.text("passport.provenance"),
            file.text("passport.provenance")
        );
    }
    assert_eq!(stdin.text("inputs_blake3"), file.text("inputs_blake3"));
    assert_ne!(flags.text("inputs_blake3"), file.text("inputs_blake3"));
    assert_valid(&[file.line, stdin.line, flags.line]);
}

#[test]
fn keep_a_failed_target_distinct_from_an_inconclusive_one() {
    let cold = pipe(&SAMPLE.replace("235", "230"));
    let wide = pipe(&SAMPLE.replace("[4000, 4000]", "[3800, 4200]"));
    let limited = pipe(&SAMPLE.replacen("[0, 100]", "[0, 10]", 1));
    assert_eq!(
        cold.text("payload.at_target"),
        Some("excluded"),
        "{}",
        cold.line
    );
    assert_eq!(
        cold.envelope.at("payload.recipe.0.necessary_cap"),
        Some(&number(23))
    );
    assert_eq!(
        wide.text("payload.at_target"),
        Some("unresolved"),
        "{}",
        wide.line
    );
    assert_eq!(
        wide.envelope.at("payload.recipe.0.sufficient_cap"),
        Some(&number(23))
    );
    assert_eq!(
        wide.envelope.at("payload.recipe.0.necessary_cap"),
        Some(&number(29))
    );
    assert_ne!(cold.text("inputs_blake3"), wide.text("inputs_blake3"));
    assert_eq!(limited.text("payload.at_target"), Some("excluded"));
    assert_eq!(
        limited.text("payload.best_liquidus_K.hi"),
        Some("239.950154")
    );
    for row in limited
        .envelope
        .at("payload.recipe")
        .unwrap()
        .as_array()
        .unwrap()
    {
        let first = row.get("smiles").unwrap().as_str() == Some("CC(=O)O");
        assert_eq!(row.get("parts"), Some(&number(if first { 10 } else { 30 })));
        assert_eq!(
            row.get("possible_last")
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty(),
            first
        );
    }
    assert_valid(&[cold.line, wide.line, limited.line]);
}

#[test]
fn identities_pressures_and_portions_are_checked_before_design() {
    let mut lines = Vec::new();
    for (old, new, code) in [
        ("CCC(=O)O", "OC(=O)C", DOMAIN),
        ("CCC(=O)O", "CC.O", DOMAIN),
        ("CCC(=O)O", "CC(O)C(=O)O", "FCHEM-IO-SMILES-STEREO-AMBIG"),
        ("101325", "101324", DOMAIN),
        ("[200, 350]", "[200, 351]", DOMAIN),
        ("[0, 100]", "[30, 20]", DOMAIN),
        ("[0, 100]", "[1.5, 100]", SCHEMA),
        ("235", "235.0000001", DOMAIN),
        ("235", r#"235, "target_K": 230"#, SCHEMA),
        (r#""total_parts": 100"#, r#""total_parts": 0"#, DOMAIN),
        (r#""parts":"#, r#""mass_g":20,"parts":"#, SCHEMA),
        ("liquidus", "melting", SCHEMA),
    ] {
        let changed = SAMPLE.replacen(old, new, 1);
        assert_ne!(changed, SAMPLE);
        let r = pipe(&changed);
        assert_eq!(r.code(), code, "{new}: {}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    let unknown = fchem(&[
        "screen", "liquidus", "-", "--origin", "blend", "--source", "x",
    ]);
    assert_eq!(unknown.code(), SCHEMA);
    lines.push(unknown.line);
    assert_valid(&lines);
}

#[test]
fn replay_recomputes_portions_and_the_payload_schema_checks_each_row() {
    let r = fchem(&args(FILE));
    assert_eq!(r.exit, 0, "{}", r.line);
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let tag = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let replay = |kind: &str, line: &str| {
        let path = base.join(format!("liquidus-{}-{tag}-{kind}.json", std::process::id()));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let good = replay("answer", &r.line);
    assert_eq!(good.exit, 0, "{}", good.line);
    let different = r.line.replacen(r#""parts":25"#, r#""parts":24"#, 1);
    assert_ne!(different, r.line);
    let altered = replay("changed", &different);
    assert_eq!(altered.code(), "FCHEM-GYM-REPLAY-DIFFERS");
    for (from, to) in [
        (r#""necessary_cap":"#, r#""extra":"#),
        (r#""sufficient_cap":26"#, r#""sufficient_cap":-1"#),
        (r#""at_target":"supported""#, r#""at_target":"measured""#),
        (r#""parts":25"#, r#""parts":true"#),
        (r#""232.890809""#, r#""-2""#),
    ] {
        let bad = r.line.replacen(from, to, 1);
        assert_ne!(bad, r.line);
        assert!(validate(&[bad]).is_err());
    }
    assert_valid(&[r.line, good.line, altered.line]);
}
