//! One ideal J-B-01 batch with uncertain assays. The 2% limit here is a test input.
mod run;

use std::io::Write as _;
use std::path::Path;

use fchem_cli::json::Value;
use fchem_elements::Rational;
use run::{Ran, assert_valid, fchem, validate};

const RECIPE: &str = "data/journeys/j-b-01-network/recipes/network.toml";
const GRADES: &[&str] = &[
    "--functionality",
    "polyester_diol=2",
    "--functionality",
    "triol=3",
    "--functionality",
    "hdi_trimer=3",
];
const WATER: &[&str] = &["--water-network", "bifunctional-linker"];
const LIMIT: &[&str] = &["--sol-max", "0.02"];
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

fn args<'a>(file: &'a str, p: &'a str, tail: &[&'a str]) -> Vec<&'a str> {
    [
        &["network", "formed", file],
        GRADES,
        WATER,
        &["--conversion", p],
        tail,
    ]
    .concat()
}

fn answer(p: &str, tail: &[&str]) -> Ran {
    let r = fchem(&args(RECIPE, p, tail));
    assert_eq!(r.exit, 0, "{} ms: {}", r.elapsed_ms, r.line);
    assert_eq!(r.text("claim_class"), Some("Estimated"));
    assert_eq!(r.text("payload.schema"), Some("fchem.network-formed.v1"));
    assert_eq!(r.text("passport.domain"), Some("not-checked"));
    assert_eq!(
        r.envelope.at("passport.authority.admitted"),
        Some(&Value::Null)
    );
    assert_eq!(r.envelope.get("admitted"), Some(&Value::Bool(false)));
    assert_eq!(r.envelope.get("grants"), Some(&Value::Array(vec![])));
    assert_eq!(
        r.envelope.get("writes_to_chemdb"),
        Some(&Value::Bool(false))
    );
    r
}

fn q(s: &str) -> Rational {
    s.parse().unwrap()
}

#[test]
fn a_missing_sol_limit_leaves_the_decision_open() {
    let r = answer("0.95,1", &[]);
    assert_eq!(r.text("payload.verdict"), Some("bounds_only"));
    assert_eq!(r.text("payload.gel"), Some("all"));
    assert_eq!(r.text("payload.basis"), Some("grams"));
    assert_eq!(r.text("payload.water"), Some("bifunctional-linker"));
    assert_eq!(r.text("payload.amounts.hdi_trimer"), Some("41.53"));
    assert_eq!(r.text("payload.amounts.water"), Some("0.06"));
    assert_eq!(r.text("payload.zero_sol_foil.matches"), Some("none"));
    for field in ["sol_max", "within_limit", "conversion_guide"] {
        assert_eq!(r.payload().get(field), Some(&Value::Null));
    }
    // B stays in excess over this box. At full conversion the gain is
    // 2 × (diol OH + 2 × triol OH + water equivalents) / NCO equivalents.
    assert_eq!(
        r.text("payload.full_branching.exact_lo"),
        Some("28932570064000/12368834387273")
    );
    assert_eq!(
        r.text("payload.full_branching.exact_hi"),
        Some("6174065375360/2406605785759")
    );
    assert_eq!(r.text("payload.gel_conversion.lo"), Some("0.62433382"));
    assert_eq!(r.text("payload.gel_conversion.hi"), Some("0.65383909"));
    // Independent extinction calculation at the labelled nominal assays,
    // w = 0.003714103166... for 95% conversion.
    let lo = q(r.text("payload.sol_fraction.lo").unwrap());
    let hi = q(r.text("payload.sol_fraction.hi").unwrap());
    assert!(lo < q("0.00371410") && q("0.00371411") < hi && hi < q("0.02"));
    let judged = answer("0.95,1", LIMIT);
    assert_eq!(judged.text("payload.verdict"), Some("all"));
    assert_eq!(
        judged.payload().get("sol_fraction"),
        r.payload().get("sol_fraction")
    );
    assert_ne!(
        r.text("passport.provenance"),
        judged.text("passport.provenance")
    );
    assert_valid(&[r.line, judged.line]);
}

#[test]
fn gel_and_sol_have_different_decisions() {
    let mut lines = Vec::new();
    for (p, limit, gel, sol, both) in [
        ("0.60,0.60", "1", "none", "all", "none"),
        ("0.64,0.64", "1", "mixed", "all", "mixed"),
        ("0.84,0.84", "0.02", "all", "none", "none"),
        ("0.90,0.90", "0.02", "all", "mixed", "mixed"),
        ("1,1", "0", "all", "none", "none"),
    ] {
        let r = answer(p, &["--sol-max", limit]);
        assert_eq!(r.text("payload.gel"), Some(gel), "{p}");
        assert_eq!(r.text("payload.within_limit"), Some(sol), "{p}");
        assert_eq!(r.text("payload.verdict"), Some(both), "{p}");
        lines.push(r.line);
    }
    // As a limiting control, make every species bifunctional. Even at
    // full conversion there is no positive ideal gel.
    let mut linear = args(RECIPE, "1,1", LIMIT);
    linear[6] = "triol=2";
    linear[8] = "hdi_trimer=2";
    let r = fchem(&linear);
    assert_eq!(r.exit, 0, "{}", r.line);
    assert_eq!(r.text("payload.gel"), Some("none"));
    assert_eq!(r.text("payload.sol_fraction.lo"), Some("1.00000000"));
    assert_eq!(r.text("payload.sol_fraction.hi"), Some("1.00000000"));
    lines.push(r.line);
    assert_valid(&lines);
}

#[test]
fn locate_conversion_reports_only_demonstrated_sides() {
    let r = answer("0.84,1", &["--sol-max", "0.02", "--locate-conversion"]);
    assert_eq!(r.text("payload.verdict"), Some("mixed"));
    let low = r.text("payload.conversion_guide.fails_through").unwrap();
    let high = r.text("payload.conversion_guide.passes_from").unwrap();
    assert!(q("0.84") <= q(low) && q(low) < q("0.9"));
    assert!(q("0.9") < q(high) && q(high) <= Rational::ONE);
    let before = answer(&format!("0.84,{low}"), LIMIT);
    let after = answer(&format!("{high},1"), LIMIT);
    assert_eq!(before.text("payload.verdict"), Some("none"));
    assert_eq!(after.text("payload.verdict"), Some("all"));
    let advice = r.text("payload.next").unwrap();
    assert!(advice.contains(low) && advice.contains(high));
    for (from, to) in [
        (r#""gel":"all""#, r#""gel":"maybe""#),
        (r#""passes_from":""#, r#""proposed_cure_time":""#),
        (
            r#""zero_sol_foil":{"#,
            r#""product_grant":true,"zero_sol_foil":{"#,
        ),
    ] {
        let forged = r.line.replacen(from, to, 1);
        assert_ne!(forged, r.line);
        assert!(validate(&[forged]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
    assert_valid(&[before.line, after.line, r.line]);
}

#[test]
fn functionality_water_and_uncertainty_must_be_declared() {
    let mut lines = Vec::new();
    let missing = "FCHEM-ID-MISSING-AXIS";
    let prefix = &["network", "formed", RECIPE][..];
    let c = &["--conversion", "0.95,1"][..];
    for (words, status, code, why) in [
        ([prefix, GRADES, c].concat(), 2, missing, "water"),
        (
            [prefix, &GRADES[..4], WATER, c].concat(),
            2,
            missing,
            "hdi_trimer",
        ),
        ([prefix, GRADES, WATER].concat(), 2, missing, "conversion"),
        (
            args(RECIPE, "0.95", &[]),
            2,
            "FCHEM-CLM-UNSTATED-UNCERTAINTY",
            "one number",
        ),
        (
            args(RECIPE, "0.8,1", &["--functionality", "triol=3"]),
            1,
            USAGE,
            "twice",
        ),
        (
            args(RECIPE, "0.8,1", &["--functionality", "other=2"]),
            1,
            USAGE,
            "other",
        ),
        (
            args(RECIPE, "0.8,1", &["--sol-max", "1.1"]),
            1,
            USAGE,
            "mass fraction",
        ),
        (
            args(RECIPE, "0.8,1", &["--locate-conversion"]),
            1,
            USAGE,
            "--sol-max",
        ),
    ] {
        let r = fchem(&words);
        assert_eq!((r.exit, r.code()), (status, code), "{}", r.line);
        assert!(r.text("refusal.what").unwrap().contains(why), "{}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    let help = fchem(&["network", "formed", "--help"]);
    assert_eq!(help.exit, 0, "{}", help.line);
    assert_eq!(help.text("payload.schema"), Some("fchem.cli-verb-help.v1"));
    let flags = help.payload().get("arguments").unwrap().to_json();
    for flag in [
        "--functionality",
        "--water-network",
        "--conversion",
        "--sol-max",
        "--locate-conversion",
    ] {
        assert!(flags.contains(flag), "{flags}");
    }
    lines.push(help.line);
    assert_valid(&lines);
}

#[test]
fn one_recipe_has_one_identity_across_input_routes_and_replay_catches_a_forged_gel() {
    let words = args(RECIPE, "9.5e-1,1", &["--sol-max", "2e-2"]);
    let file = fchem(&words);
    assert_eq!(file.exit, 0, "{}", file.line);
    let pipe = |mut bytes: &[u8]| {
        let mut words: Vec<_> = words.iter().map(|w| w.to_string()).collect();
        words[2] = "-".to_owned();
        let reply = fchem_cli::run(&words, &mut bytes, false);
        assert_eq!(reply.exit, 0, "{}", reply.stdout);
        Value::parse(reply.stdout.trim_end()).unwrap()
    };
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(RECIPE),
    )
    .unwrap();
    let same = pipe(text.as_bytes());
    for path in ["payload", "inputs_blake3", "passport.provenance"] {
        assert_eq!(file.envelope.at(path), same.at(path), "{path}");
    }
    let less = pipe(
        text.replace(r#"amount = "41.53""#, r#"amount = "35""#)
            .as_bytes(),
    );
    assert_ne!(less.at("inputs_blake3"), same.at("inputs_blake3"));
    assert_ne!(
        less.at("passport.provenance"),
        same.at("passport.provenance")
    );
    assert_eq!(
        less.at("payload.verdict").and_then(Value::as_str),
        Some("mixed")
    );
    let mut reordered = words.clone();
    reordered[3..9].rotate_left(2);
    let other = fchem(&reordered);
    assert_eq!(other.exit, 0, "{}", other.line);
    assert_eq!(file.payload(), other.payload());
    assert_ne!(file.text("inputs_blake3"), other.text("inputs_blake3"));
    assert_eq!(
        file.text("passport.provenance"),
        other.text("passport.provenance")
    );
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let replay = |label: &str, line: &str| {
        let path = base.join(format!("formed-{}-{label}.json", std::process::id()));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let original = replay("original", &file.line);
    assert_eq!(original.exit, 0, "{}", original.line);
    let forged = file.line.replacen(r#""gel":"all""#, r#""gel":"none""#, 1);
    assert_ne!(file.line, forged);
    let changed = replay("forged", &forged);
    assert_eq!(changed.code(), "FCHEM-GYM-REPLAY-DIFFERS");
    assert!(changed.line.contains("payload.gel"), "{}", changed.line);
    assert_valid(&[file.line, other.line, original.line, changed.line]);
}
