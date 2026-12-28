//! Real fraction requests, exact feed balance, input binding and replay.
#![forbid(unsafe_code)]

mod run;

use fchem_cli::json::Value;
use fchem_elements::Rational as Q;
use run::{Ran, assert_valid, fchem, fchem_input, validate};
use std::io::Write;

const FILE: &str = "annex/fchem-cli/examples/inputs/partial-melt.json";
const SAMPLE: &str = include_str!("../examples/inputs/partial-melt.json");
const EVEN: &str = include_str!("../examples/inputs/four-solids.json");
const CELLS: &str = include_str!("../examples/inputs/level-mixture.json");

fn args(path: &str) -> [&str; 8] {
    [
        "screen",
        "liquidus",
        path,
        "--origin",
        "synthetic",
        "--source",
        "invented mixture",
        "--fractions",
    ]
}

fn pipe(text: &str) -> Ran {
    fchem_input(&args("-"), Some(text))
}

fn q(x: &Value, field: &str) -> Q {
    x.at(field).unwrap().as_str().unwrap().parse().unwrap()
}

fn encloses(x: &Value, field: &str, expected: &str) {
    let span = x.get(field).unwrap();
    let (lo, hi) = (q(span, "lo"), q(span, "hi"));
    let reference: Q = expected.parse().unwrap();
    assert!(
        lo <= reference && reference <= hi,
        "{span:?} misses {reference:?}"
    );
    assert!(
        hi.checked_sub(lo).unwrap() <= "0.00000001".parse().unwrap(),
        "{span:?}"
    );
}

#[test]
fn the_same_recipe_can_leave_crystals_in_only_three_ingredients() {
    let file = fchem(&args(FILE));
    let stdin = pipe(SAMPLE);
    let spaced = pipe(&format!("{SAMPLE}\n"));
    let first = fchem(&[
        "screen",
        "liquidus",
        FILE,
        "--fractions",
        "--source",
        "invented mixture",
        "--origin",
        "synthetic",
    ]);
    let middle = fchem(&[
        "screen",
        "liquidus",
        FILE,
        "--origin",
        "synthetic",
        "--fractions",
        "--source",
        "invented mixture",
    ]);
    let plain = fchem(&args(FILE)[..7]);
    assert_eq!(plain.exit, 0, "{}", plain.line);
    assert!(plain.payload().get("fractions").is_none());
    for r in [&file, &stdin, &spaced, &first, &middle] {
        assert_eq!(r.exit, 0, "{} ms: {}", r.elapsed_ms, r.line);
        assert_eq!(r.payload(), file.payload());
        assert_eq!(r.text("claim_class"), Some("Estimated"));
        assert_eq!(
            r.envelope.at("passport.authority.admitted"),
            Some(&Value::Null)
        );
        assert_eq!(
            r.envelope.get("writes_to_chemdb"),
            Some(&Value::Bool(false))
        );
        assert_eq!(r.text("payload.at_target"), Some("excluded"));
        assert_eq!(r.text("payload.fractions.state"), Some("partial"));
    }
    let provenance = file.text("passport.provenance").unwrap();
    for r in [&stdin, &first, &middle] {
        assert_eq!(r.text("passport.provenance"), Some(provenance));
    }
    // Identical decoded amounts still have distinct source bytes or report options.
    for r in [&spaced, &plain] {
        assert_ne!(r.text("passport.provenance").unwrap(), provenance);
    }
    if let Value::Object(fields) = plain.payload() {
        for (key, value) in fields {
            assert_eq!(file.payload().get(key), Some(value), "{key}");
        }
    } else {
        panic!("missing original report");
    }
    assert_eq!(stdin.text("inputs_blake3"), file.text("inputs_blake3"));
    for r in [&spaced, &first, &middle, &plain] {
        assert_ne!(r.text("inputs_blake3"), file.text("inputs_blake3"));
    }
    let report = file.payload().get("fractions").unwrap();
    encloses(report, "liquid_mole_fraction", "0.48285407289089721");
    let recipe = file.payload().get("recipe").unwrap().as_array().unwrap();
    let amounts = report.get("amounts").unwrap().as_array().unwrap();
    assert_eq!((recipe.len(), amounts.len()), (4, 4));
    for (row, amount) in recipe.iter().zip(amounts) {
        assert_eq!(row.get("smiles"), amount.get("smiles"));
        let first = amount.get("smiles").unwrap().as_str() == Some("CC(=O)O");
        let feed = if first { 10 } else { 30 };
        assert_eq!(row.get("parts"), Some(&Value::Number(feed.to_string())));
        encloses(
            amount,
            "liquid_parts",
            if first { "10" } else { "12.76180242969657382" },
        );
        encloses(
            amount,
            "solid_parts",
            if first { "0" } else { "17.23819757030342618" },
        );
        for (left, right) in [
            ("liquid_parts.lo", "solid_parts.hi"),
            ("liquid_parts.hi", "solid_parts.lo"),
        ] {
            assert_eq!(
                q(amount, left).checked_add(q(amount, right)).unwrap(),
                Q::integer(feed)
            );
        }
    }
    assert_valid(&[
        file.line,
        stdin.line,
        spaced.line,
        first.line,
        middle.line,
        plain.line,
    ]);
}

#[test]
fn report_order_preserves_the_passport_but_not_the_exact_invocation() {
    let mut words = args(FILE).to_vec();
    words.extend(["--heat-from", "210K", "--batch-g", "100", "--solidus"]);
    let file = fchem(&words);
    assert_eq!(file.exit, 0, "{}", file.line);
    let other = pipe_reports("100", "210K");
    assert_eq!(other.exit, 0, "{}", other.line);
    assert_eq!(file.payload(), other.payload());
    assert_ne!(file.text("inputs_blake3"), other.text("inputs_blake3"));
    let provenance = file.text("passport.provenance").unwrap();
    assert_eq!(other.text("passport.provenance"), Some(provenance));
    for changed in [pipe_reports("99", "210K"), pipe_reports("100", "211K")] {
        assert_eq!(changed.exit, 0, "{}", changed.line);
        assert_ne!(changed.text("passport.provenance").unwrap(), provenance);
    }
    assert_valid(&[file.line, other.line]);
}

fn pipe_reports(grams: &str, initial: &str) -> Ran {
    fchem_input(
        &[
            "screen",
            "liquidus",
            "-",
            "--solidus",
            "--batch-g",
            grams,
            "--heat-from",
            initial,
            "--fractions",
            "--source",
            "invented mixture",
            "--origin",
            "synthetic",
        ],
        Some(SAMPLE),
    )
}

#[test]
fn the_endpoints_and_a_wide_input_do_not_force_a_phase_split() {
    let mut lines = Vec::new();
    for (input, state, lo, hi) in [
        (SAMPLE.replace("235", "230"), "solid", "0", "0"),
        (SAMPLE.replace("235", "240"), "liquid", "1", "1"),
        (
            EVEN.replace("[4000, 4000]", "[3800, 4200]"),
            "unresolved",
            "0",
            "1",
        ),
    ] {
        let r = pipe(&input);
        assert_eq!(r.text("payload.fractions.state"), Some(state), "{}", r.line);
        assert_eq!(
            r.text("payload.fractions.liquid_mole_fraction.lo"),
            Some(lo)
        );
        assert_eq!(
            r.text("payload.fractions.liquid_mole_fraction.hi"),
            Some(hi)
        );
        lines.push(r.line);
    }
    let cell = pipe(&CELLS.replace("199", "198"));
    assert_eq!(
        cell.text("payload.schema"),
        Some("fchem.screen-cell-liquidus.v1"),
        "{}",
        cell.line
    );
    let report = cell.payload().get("fractions").unwrap();
    assert_eq!(cell.text("payload.fractions.state"), Some("partial"));
    encloses(report, "liquid_mole_fraction", "0.99838721863016561");
    for amount in report.get("amounts").unwrap().as_array().unwrap() {
        let first = amount.get("smiles").unwrap().as_str() == Some("CCO");
        encloses(
            amount,
            "solid_parts",
            if first { "0" } else { "0.16127813698343815" },
        );
    }
    lines.push(cell.line);
    assert_valid(&lines);
}

#[test]
fn option_errors_precede_file_access_and_fusion_does_not_accept_fractions() {
    let missing = "no-such-input-for-fractions.json";
    let mut lines = Vec::new();
    for tail in [
        vec![
            "--fractions",
            "--origin",
            "synthetic",
            "--source",
            "x",
            "--fractions",
        ],
        vec!["--origin", "synthetic", "--source", "--fractions"],
        vec!["--origin", "synthetic", "--source", "x", "--mass"],
        vec!["--origin", "--fractions", "synthetic", "--source", "x"],
        vec!["--fractions", "--origin", "synthetic"],
    ] {
        let mut argv = vec!["screen", "liquidus", missing];
        argv.extend(tail);
        let r = fchem(&argv);
        assert_eq!(r.code(), "FCHEM-IO-SCHEMA-INVALID", "{}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    let mut fusion = args(missing);
    fusion[1] = "fusion";
    let r = fchem(&fusion);
    assert_eq!(r.code(), "FCHEM-IO-SCHEMA-INVALID", "{}", r.line);
    lines.push(r.line);
    let invalid = pipe(&SAMPLE.replacen("101325", "101324", 1));
    assert_eq!(invalid.code(), "FCHEM-RUNG-OUT-OF-DOMAIN");
    assert_eq!(invalid.payload(), &Value::Null);
    lines.push(invalid.line);
    assert_valid(&lines);
}

#[test]
fn replay_recalculates_a_well_formed_but_wrong_state() {
    let r = fchem(&args(FILE));
    assert_eq!(r.exit, 0, "{}", r.line);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).unwrap();
    let tag = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let replay = |kind: &str, line: &str| {
        let path = dir.join(format!(
            "fractions-{}-{tag}-{kind}.json",
            std::process::id()
        ));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let good = replay("original", &r.line);
    assert_eq!(good.exit, 0, "{}", good.line);
    let changed = r
        .line
        .replacen(r#""state":"partial""#, r#""state":"liquid""#, 1);
    assert_ne!(changed, r.line);
    let altered = replay("altered", &changed);
    assert_eq!(
        altered.code(),
        "FCHEM-GYM-REPLAY-DIFFERS",
        "{}",
        altered.line
    );
    for (from, to) in [
        (r#""state":"partial""#, r#""state":"measured""#),
        (r#""liquid_mole_fraction":"#, r#""mass_fraction":"#),
        (r#""solid_parts":"#, r#""solid_parts":false,"extra":"#),
        (
            r#""liquid_parts":{"lo":"10""#,
            r#""liquid_parts":{"lo":"1000001""#,
        ),
        (r#""amounts":"#, r#""amounts":[],"extra":"#),
        (r#""basis":"#, r#""origin":"#),
    ] {
        let bad = r.line.replacen(from, to, 1);
        assert_ne!(bad, r.line);
        assert!(validate(&[bad]).is_err());
    }
    assert_valid(&[r.line, changed, good.line, altered.line]);
}
