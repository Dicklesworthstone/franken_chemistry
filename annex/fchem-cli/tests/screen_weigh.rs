//! A mole recipe has one mass balance, however its phase data is represented.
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
fn weigh(doc: &str, size: &str, extra: &[&str]) -> Ran {
    let mut a = argv("-");
    a.extend(["--batch-g", size]);
    a.extend_from_slice(extra);
    let r = fchem_input(&a, Some(doc));
    assert_eq!(r.exit, 0, "{} ms: {}", r.elapsed_ms, r.line);
    assert_eq!(r.text("claim_class"), Some("Estimated"));
    assert_eq!(
        r.envelope.at("passport.authority.admitted"),
        Some(&Value::Null)
    );
    r
}

fn interval(v: &Value, path: &str) -> (Q, Q) {
    let number = |end| {
        v.at(&format!("{path}.{end}"))
            .unwrap()
            .as_str()
            .unwrap()
            .parse::<Q>()
            .unwrap()
    };
    (number("lo"), number("hi"))
}

fn ingredient<'a>(r: &'a Ran, smiles: &str) -> &'a Value {
    r.payload()
        .at("batch.ingredients")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v.get("smiles").and_then(Value::as_str) == Some(smiles))
        .unwrap()
}

// The reference edges are independent atomic-weight sums, rounded to
// nine decimal places. Allow directed output rounding as well.
fn edges((lo, hi): (Q, Q), left: &str, right: &str) {
    let tol = "0.0000001".parse::<Q>().unwrap();
    assert!(lo <= hi);
    for (x, s) in [(lo, left), (hi, right)] {
        let y = s.parse::<Q>().unwrap();
        assert!(
            y.checked_sub(tol).unwrap() <= x && x <= y.checked_add(tol).unwrap(),
            "{x} versus {s}"
        );
    }
}

#[test]
fn weighing_uses_the_recipe_and_original_feed_denominator() {
    let reports = ["--heat-from", "210K", "--fractions", "--solidus"];
    let w = weigh(SAMPLE, "100", &reports);
    let mut args = argv(FILE);
    args.extend(reports);
    let plain = fchem(&args);
    assert_eq!(plain.exit, 0, "{}", plain.line);
    assert!(plain.payload().get("batch").is_none());
    args.extend(["--batch-g", "100"]);
    let disk = fchem(&args);
    assert_eq!(disk.payload(), w.payload());
    assert_ne!(disk.text("inputs_blake3"), plain.text("inputs_blake3"));
    for key in [
        "heating",
        "recipe",
        "solidus",
        "fractions",
        "recipe_liquidus_K",
    ] {
        assert_eq!(w.payload().get(key), plain.payload().get(key));
    }
    edges(
        interval(w.payload(), "batch.mean_molar_mass_g_mol"),
        "81.086539959",
        "81.096910211",
    );
    edges(
        interval(w.payload(), "batch.heating.gain_J_g"),
        "71.448454197",
        "71.457591822",
    );
    edges(
        interval(ingredient(&w, "CC(=O)O"), "grams"),
        "7.404610801",
        "7.406246995",
    );
    let mut lo = Q::ZERO;
    let mut hi = Q::ZERO;
    for row in w
        .payload()
        .at("batch.ingredients")
        .unwrap()
        .as_array()
        .unwrap()
    {
        let (l, h) = interval(row, "grams");
        lo = lo.checked_add(l).unwrap();
        hi = hi.checked_add(h).unwrap();
        assert!(
            row.get("conditions")
                .and_then(Value::as_str)
                .unwrap()
                .contains("NormalTerrestrial")
        );
    }
    assert!(lo <= Q::integer(100) && hi >= Q::integer(100));
    let twice = weigh(SAMPLE, "200", &reports);
    assert_eq!(
        w.payload().at("batch.heating"),
        twice.payload().at("batch.heating")
    );
    assert_ne!(w.text("inputs_blake3"), twice.text("inputs_blake3"));
    edges(
        interval(ingredient(&twice, "CC(=O)O"), "grams"),
        "14.809221602",
        "14.81249399",
    );
    let late = weigh(
        &SAMPLE.replace("235", "310"),
        "100",
        &["--heat-from", "235K"],
    );
    edges(
        interval(late.payload(), "batch.heating.gain_J_g"),
        "-71.457591822",
        "-71.448454197",
    );
    assert_valid(&[plain.line, w.line, disk.line, twice.line, late.line]);
}

#[test]
fn a_label_changes_the_mass_but_does_not_supply_a_new_phase_curve() {
    let name = "[13CH3]C(=O)O";
    let tagged = SAMPLE.replacen("CC(=O)O", name, 1);
    let w = weigh(&tagged, "100", &["--heat-from", "210K"]);
    let acid = ingredient(&w, name);
    edges(interval(acid, "grams"), "7.517938471", "7.519357485");
    let provenance = acid.get("conditions").and_then(Value::as_str).unwrap();
    assert!(provenance.contains("[13]Cx1") && provenance.contains("AME2020"));
    edges(
        interval(w.payload(), "batch.heating.gain_J_g"),
        "71.361184780",
        "71.370124277",
    );
    assert_eq!(
        w.payload().get("heating"),
        weigh(SAMPLE, "100", &["--heat-from", "210K"])
            .payload()
            .get("heating")
    );
    let old = fchem(&["structure", "inspect", name]);
    let (a, b) = interval(old.payload(), "molar_mass");
    let (l, h) = interval(acid, "molar_mass_g_mol");
    assert!(a <= l && h <= b);
    assert_valid(&[w.line, old.line]);
}

#[test]
fn pure_charge_has_exact_mass_and_cell_counts_do_not_weight_the_feed() {
    let pure = SAMPLE
        .replace("[0, 10]", "[100, 100]")
        .replacen("CC(=O)O", "[2H]O[2H]", 1);
    let w = weigh(&pure, "1/3", &[]);
    assert!(w.payload().at("batch.heating").is_none());
    let only = w
        .payload()
        .at("batch.ingredients")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(only.len(), 1);
    let third = Q::new(1, 3).unwrap();
    assert_eq!(interval(&only[0], "grams"), (third, third));
    edges(
        interval(w.payload(), "batch.mean_molar_mass_g_mol"),
        "20.027233545",
        "20.027973608",
    );
    let cells = weigh(CELLS, "10", &["--heat-from", "100K"]);
    let regular = weigh(REGULAR, "10", &["--heat-from", "210K"]);
    let (a, b) = interval(ingredient(&cells, "CCO"), "grams");
    // 38 molecules of ethanol per 62 of propanol; both cells use
    // the amount in molecules regardless of their replication factors.
    assert!(
        a > "3.19".parse().unwrap() && b < "3.21".parse().unwrap(),
        "{a} {b}"
    );
    assert_valid(&[w.line, cells.line, regular.line]);
}

#[test]
fn invalid_options_precede_the_file_and_isotope_tables_are_required() {
    let mut lines = Vec::new();
    for rest in [
        vec!["--batch-g"],
        vec!["--batch-g", "0"],
        vec!["--batch-g", "-2"],
        vec!["--batch-g", "50mg"],
        vec!["--batch-g", "1", "--batch-g", "2"],
    ] {
        let mut args = argv("absent-before-weighing.json");
        args.extend(rest);
        let r = fchem(&args);
        assert_eq!(
            (r.exit, r.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            r.line
        );
        assert!(r.line.contains("--batch-g"));
        lines.push(r.line);
    }
    let mut args = argv("-");
    args.extend(["--batch-g", "100"]);
    let bad = fchem_input(&args, Some(&SAMPLE.replacen("CC(=O)O", "[14CH4]", 1)));
    assert_eq!(bad.code(), "FCHEM-ID-UNKNOWN-ELEMENT", "{}", bad.line);
    assert_eq!(bad.payload(), &Value::Null);
    lines.push(bad.line);
    assert_valid(&lines);
}

#[test]
fn the_batch_is_bound_to_its_receipt_and_the_schema_knows_its_units() {
    let mut args = argv(FILE);
    args.extend(["--batch-g", "100", "--heat-from", "210K"]);
    let r = fchem(&args);
    assert_eq!(r.exit, 0, "{}", r.line);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).unwrap();
    let when = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let replay = |label: &str, record: &str| {
        let p = dir.join(format!("weigh-{}-{when}-{label}.json", std::process::id()));
        std::fs::File::create_new(&p)
            .unwrap()
            .write_all(record.as_bytes())
            .unwrap();
        fchem(&["replay", p.to_str().unwrap()])
    };
    let ok = replay("base", &r.line);
    assert_eq!(ok.exit, 0, "{}", ok.line);
    let edited = r.line.replacen(
        r#""programmed_total_g":"100""#,
        r#""programmed_total_g":"110""#,
        1,
    );
    assert_ne!(edited, r.line);
    let bad = replay("other", &edited);
    assert_eq!(bad.code(), "FCHEM-GYM-REPLAY-DIFFERS", "{}", bad.line);
    assert!(bad.line.contains("payload.batch.programmed_total_g"));
    for (before, after) in [
        ("mean_molar_mass_g_mol", "molar_mass_kg_mol"),
        ("gain_J_g", "gain_J_mol"),
        ("conditions", "assay"),
        ("NormalTerrestrial", "enriched"),
        (
            r#""programmed_total_g":"100""#,
            r#""programmed_total_g":"0""#,
        ),
        (r#""grams":{"lo":""#, r#""grams":{"lo":"-"#),
    ] {
        let mutated = r.line.replacen(before, after, 1);
        assert_ne!(mutated, r.line);
        assert!(validate(&[mutated]).is_err(), "accepted {before}");
    }
    let printed = run::fchem_command()
        .args(args)
        .args(["--format", "table"])
        .output()
        .unwrap();
    let text = String::from_utf8(printed.stdout).unwrap();
    assert!(printed.status.success(), "{text}");
    // Check both displayed endpoints on the right row. The JSON keeps the full intervals.
    for expected in [
        "batch.programmed_total_g 100",
        "batch.heating.gain_J_g ≈71.4485 to ≈71.4576",
    ] {
        assert!(
            text.lines()
                .any(|line| line.split_whitespace().eq(expected.split_whitespace())),
            "{expected} missing in {text}"
        );
    }
    let acid = "CC(=O)O ≈60.0486 to ≈60.0552 7.4046108 to ≈7.40625";
    assert!(
        text.lines()
            .any(|line| line.split_whitespace().take(7).eq(acid.split_whitespace())),
        "acid mass missing in {text}"
    );
}
