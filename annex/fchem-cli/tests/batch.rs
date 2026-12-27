//! `fchem formulate recipe FILE --batch-g GRAMS` through the binary. Every value here is made up.
//!
//! The expected grams are worked out here from the numbers in the two recipe files and the molar masses of the plan.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::collections::BTreeMap;
use std::path::Path;

use fchem_cli::json::{self, Value};
use fchem_elements::Rational;
use run::{Ran, assert_valid, fchem};

const FOAM: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
const COATING: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";

fn number(text: &str) -> Rational {
    text.parse().unwrap()
}

/// For the figures of the README, which are rounded.
fn decimal(value: Rational) -> f64 {
    let text = value.to_string();
    let (above, below) = text.split_once('/').unwrap_or((&text, "1"));
    above.parse::<f64>().unwrap() / below.parse::<f64>().unwrap()
}

fn product(factors: &[&str]) -> Rational {
    factors.iter().fold(Rational::ONE, |product, factor| {
        product.checked_mul(number(factor)).unwrap()
    })
}

fn sum(terms: impl IntoIterator<Item = Rational>) -> Rational {
    terms
        .into_iter()
        .fold(Rational::ZERO, |sum, term| sum.checked_add(term).unwrap())
}

/// A recipe file as its author reads it: the amounts, and the dose of isocyanate that the target index asks for.
fn amounts(file: &str) -> BTreeMap<&'static str, Rational> {
    // OH numbers count mg of KOH (56.105 g/mol) per gram. One water takes two NCO, one diethanolamine three.
    let (amounts, active, dose) = if file == FOAM {
        (
            &[
                ("polyol_a", "70"),
                ("polyol_b", "30"),
                ("water", "1.8"),
                ("deoa", "0.5"),
                ("surfactant", "1"),
                ("catalysts", "0.3"),
                ("mpcm", "15"),
            ][..],
            sum([
                product(&["70", "56", "1/56105"]),
                product(&["30", "170", "1/56105"]),
                product(&["1.8", "2", "1000/18015"]),
                product(&["0.5", "3", "100/10514"]),
            ]),
            // Index 90, and 31.0 % NCO at 42.017 g/mol.
            ("pmdi", product(&["90/100", "42.017", "100/31"])),
        )
    } else {
        (
            &[
                ("polyester_diol", "70"),
                ("triol", "10"),
                ("solvent", "40"),
                ("catalyst", "0.05"),
                ("water", "0.06"),
            ][..],
            sum([
                product(&["70", "112", "1/56105"]),
                product(&["10", "330", "1/56105"]),
                product(&["0.06", "2", "1000/18015"]),
            ]),
            // Index 105, and 21.8 % NCO.
            ("hdi_trimer", product(&["105/100", "42.017", "1000/218"])),
        )
    };
    let mut all: BTreeMap<_, _> = amounts
        .iter()
        .map(|&(name, amount)| (name, number(amount)))
        .collect();
    all.insert(dose.0, active.checked_mul(dose.1).unwrap());
    all
}

fn log(ran: &Ran, case: &str) {
    common::Line {
        bead: "fc-bd-001-jn9pk",
        stage: "batch",
        detail: format!("\"case\":{},\"exit\":{}", json::string(case), ran.exit),
        inputs: ran.text("inputs_blake3").map_or_else(
            || "{}".to_owned(),
            |digest| format!("{{\"arguments\":{}}}", json::string(digest)),
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        elapsed_ms: ran.elapsed_ms,
        git_rev: ran.text("git_rev"),
    }
    .print();
}

/// Name and grams of every entry of a list in `batch`.
fn grams(ran: &Ran, list: &str, key: &str) -> Vec<(String, Rational)> {
    let entries = ran.payload().at(&format!("batch.{list}")).unwrap();
    entries
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            let text = |key: &str| entry.get(key).and_then(Value::as_str).unwrap();
            (text(key).to_owned(), number(text("programmed_g")))
        })
        .collect()
}

#[test]
fn the_grams_are_those_of_the_recipe_file() {
    let mut lines = Vec::new();
    for file in [FOAM, COATING] {
        let recipe = amounts(file);
        let total = sum(recipe.values().copied());
        let plain = fchem(&["formulate", "recipe", file]);
        assert!(plain.payload().get("batch").is_none());
        for size in ["500", "1", "0.35", "1/3", "20000"] {
            let ran = fchem(&["formulate", "recipe", file, "--batch-g", size]);
            assert_eq!(ran.exit, 0, "{}", ran.line);
            let scale = number(size).checked_div(total).unwrap();
            let expected: Vec<_> = recipe
                .iter()
                .map(|(name, amount)| {
                    let grams = amount.checked_mul(scale).unwrap();
                    ((*name).to_owned(), grams)
                })
                .collect();
            let mut slots = grams(&ran, "slots", "name");
            slots.sort_by(|a, b| a.0.cmp(&b.0));
            assert_eq!(slots, expected, "{file} {size}");
            assert_eq!(sum(slots.iter().map(|slot| slot.1)), number(size));
            assert_eq!(
                number(ran.text("payload.batch.programmed_total_g").unwrap()),
                number(size)
            );

            // Part A of the coating is everything but the isocyanate. The foam has no parts.
            let packages = grams(&ran, "packages", "package");
            let own = ran.text("payload.batch.recipe_total_g");
            if file == COATING {
                let trimer = recipe["hdi_trimer"].checked_mul(scale).unwrap();
                let rest = number(size).checked_sub(trimer).unwrap();
                assert_eq!(packages, [("A".to_owned(), rest), ("B".to_owned(), trimer)]);
                assert_eq!(own.map(number), Some(total));
            } else {
                assert!(packages.is_empty() && own.is_none(), "{}", ran.line);
            }

            // Everything else is the answer without the option.
            let (Value::Object(with), Value::Object(without)) = (ran.payload(), plain.payload())
            else {
                panic!("{}", ran.line)
            };
            let rest: Vec<_> = with.iter().filter(|(key, _)| key != "batch").collect();
            assert_eq!(rest, without.iter().collect::<Vec<_>>());
            log(&ran, &format!("{size} g"));
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

#[test]
fn a_dose_or_comparison_cannot_drop_a_reactive_assay() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let original = std::fs::read_to_string(root.join(COATING)).unwrap();
    let save = |name: &str, text: &str| {
        use std::io::Write;
        let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
        std::fs::create_dir_all(base).unwrap();
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = base.join(format!("mixed-{name}-{}-{nonce}.toml", std::process::id()));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        path.to_str().unwrap().to_owned()
    };
    let catalyst = original.replace(
        r#"amount = "0.05""#,
        r#"nco_pct = [15, 16], nominal = 15.5, amount = "0.05""#,
    );
    let mut lines = Vec::new();
    for (name, kind, mixed) in [
        ("catalyst", "nco_pct", catalyst.clone()),
        (
            "water",
            "oh_number",
            original.replace(
                r#"amount = "0.06""#,
                r#"oh_number = [50, 60], nominal = 55, amount = "0.06""#,
            ),
        ),
        (
            "hdi_trimer",
            "oh_number",
            original.replace(
                "nominal = 21.8",
                "nco_pct_nominal = 21.8, oh_number = [50, 60], oh_number_nominal = 55",
            ),
        ),
    ] {
        let path = save(name, &mixed);
        for (i, ran) in [
            fchem(&["formulate", "recipe", &path]),
            fchem(&["formulate", "recipe", &path, "--batch-g", "500"]),
            fchem(&["compare", "index", &path, COATING]),
            fchem(&["compare", "index", COATING, &path]),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(
                (ran.exit, ran.code()),
                (2, "FCHEM-ID-COMPOSITION-UNCLOSED"),
                "{}",
                ran.line
            );
            assert_eq!(ran.payload(), &Value::Null);
            let why = ran.text("refusal.what").unwrap();
            assert!(why.contains(name) && why.contains(kind), "{why}");
            if i >= 2 {
                assert!(
                    why.contains(if i == 2 { "recipe A" } else { "recipe B" }),
                    "{why}"
                );
            }
            lines.push(ran.line);
        }
    }
    // A zero command contributes nothing. A recipe with no PU target states amounts without giving a dose.
    let zero = save(
        "zero",
        &catalyst.replace(r#"amount = "0.05""#, r#"amount = "0""#),
    );
    let bare = save(
        "bare",
        &catalyst
            .replace("target_index = { value = \"105\", count_water = true }", "")
            .replace("from_index", "41"),
    );
    for ran in [
        fchem(&["formulate", "recipe", &zero, "--batch-g", "500"]),
        fchem(&["compare", "index", COATING, &zero]),
        fchem(&["formulate", "recipe", &bare]),
    ] {
        assert_eq!(ran.exit, 0, "{}", ran.line);
        lines.push(ran.line);
    }

    // The weighing has no [pu] table. The programmed feed and latent heat per
    // gram still depend on the balance when it chooses the amount of PMDI.
    let foam = std::fs::read_to_string(root.join(FOAM)).unwrap().replace(
        r#"amount = "0.3""#,
        r#"nco_pct = [15, 16], nominal = 15.5, amount = "0.3""#,
    );
    let dosed = save("dosed", &foam);
    let exact = save(
        "fixed",
        &foam.replace("from_index", &amounts(FOAM)["pmdi"].to_string()),
    );
    let record =
        "crates/fchem-formulation/tests/data/weighings/illustrative-visco-pcm-b-paired.toml";
    for path in [&dosed, &exact] {
        for ran in [
            fchem(&["formulate", "weighed", path, record, "--check-command"]),
            fchem(&[
                "compare",
                "latent",
                FOAM,
                path,
                "--core-heat",
                "mpcm=215,245",
            ]),
        ] {
            if path == &dosed {
                assert_eq!(
                    (ran.exit, ran.code()),
                    (2, "FCHEM-ID-COMPOSITION-UNCLOSED"),
                    "{}",
                    ran.line
                );
                let why = ran.text("refusal.what").unwrap();
                assert!(
                    why.contains("catalysts") && why.contains("nco_pct"),
                    "{why}"
                );
                assert_eq!(ran.payload(), &Value::Null);
            } else {
                assert_eq!(ran.exit, 0, "{}", ran.line);
            }
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

/// A recipe may leave out to which part an ingredient belongs. The parts still add up to the batch.
#[test]
fn an_ingredient_of_no_part_stands_beside_the_parts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(COATING)).unwrap();
    let line = text
        .lines()
        .find(|line| line.contains("name = \"solvent\""))
        .unwrap();
    let without = line.replacen(" package = \"A\",", "", 1);
    assert_ne!(line, without);
    let file =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("apart-{}.toml", std::process::id()));
    std::fs::write(&file, text.replacen(line, &without, 1)).unwrap();
    let ran = fchem(&[
        "formulate",
        "recipe",
        file.to_str().unwrap(),
        "--batch-g",
        "500",
    ]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let recipe = amounts(COATING);
    let scale = number("500")
        .checked_div(sum(recipe.values().copied()))
        .unwrap();
    let of = |name: &str| recipe[name].checked_mul(scale).unwrap();
    let rest = [of("solvent"), of("hdi_trimer")]
        .into_iter()
        .fold(number("500"), |rest, grams| {
            rest.checked_sub(grams).unwrap()
        });
    let packages = ran.payload().at("batch.packages").and_then(Value::as_array);
    let rows: Vec<_> = packages
        .unwrap()
        .iter()
        .map(|row| {
            let grams = row.get("programmed_g").and_then(Value::as_str).unwrap();
            (row.get("package").and_then(Value::as_str), number(grams))
        })
        .collect();
    assert_eq!(
        rows,
        [
            (Some("A"), rest),
            (Some("B"), of("hdi_trimer")),
            (None, of("solvent"))
        ]
    );
    log(&ran, "an ingredient without a part");
    assert_valid(&[ran.line]);
}

#[test]
fn a_batch_weighed_by_these_grams_passes_the_check() {
    let ran = fchem(&["formulate", "recipe", FOAM, "--batch-g", "500"]);
    let id = ran.text("payload.formulation_id").unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("batch-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (moved, status) in [("0", "compatible"), ("1", "incompatible")] {
        let readings: String = grams(&ran, "slots", "name")
            .into_iter()
            .map(|(name, grams)| {
                let grams = match &name[..] {
                    "polyol_a" => grams.checked_sub(number(moved)).unwrap(),
                    "polyol_b" => grams.checked_add(number(moved)).unwrap(),
                    _ => grams,
                };
                format!("{name} = \"{grams}\"\n")
            })
            .collect();
        let record = dir.join(format!("moved-{moved}.toml"));
        let head = format!(
            "schema = \"fchem.weighing.v1\"\norigin = \"illustrative\"\nformulation_id = \"{id}\"\n\
             programmed_total_g = \"500\"\nsource = \"made up\"\ncalibration_source = \"made up\"\n\
             scale = [\"0.999\", \"1.001\"]\noffset_g = [\"-0.001\", \"0.001\"]\n\n[indicated_g]\n"
        );
        std::fs::write(&record, head + &readings).unwrap();
        let checked = fchem(&[
            "formulate",
            "weighed",
            FOAM,
            record.to_str().unwrap(),
            "--check-command",
        ]);
        assert_eq!(checked.exit, 0, "{}", checked.line);
        assert_eq!(
            checked.text("payload.command_match.status"),
            Some(status),
            "{moved} g moved"
        );
        log(&checked, &format!("{moved} g moved"));
    }
}

#[test]
fn zero_padding_does_not_change_an_exponent_batch() {
    let padding = "0".repeat(100);
    for size in [
        format!("5.{padding}e2"),
        format!("{padding}5E+2"),
        format!("{padding}0.05{padding}e4"),
    ] {
        let ran = fchem(&["formulate", "recipe", FOAM, "--batch-g", &size]);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        assert_eq!(ran.text("payload.batch.programmed_total_g"), Some("500"));
    }
}

#[test]
fn a_size_that_is_no_size_is_refused() {
    let mut lines = Vec::new();
    for size in ["0", "-5", "500 g", "", "1e", "1e3 g", "much", "1/0"] {
        let ran = fchem(&["formulate", "recipe", FOAM, "--batch-g", size]);
        assert_eq!((ran.exit, ran.code()), (1, "FCHEM-IO-SCHEMA-INVALID"));
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what == format!("--batch-g needs a number above zero, not {size:?}"),
            "{what}"
        );
        lines.push(ran.line);
    }
    for args in [
        &["--batch-g"][..],
        &[FOAM, "--batch-g"],
        &["--batch-g", "500", FOAM],
        &[FOAM, "--batch-g", "500", "600"],
        &[FOAM, "--grams", "500"],
    ] {
        let ran = fchem(&[&["formulate", "recipe"], args].concat());
        assert_eq!((ran.exit, ran.code()), (1, "FCHEM-IO-SCHEMA-INVALID"));
        let fix = ran.text("refusal.fix").unwrap();
        assert!(
            fix.contains("`fchem formulate recipe FILE --batch-g 500`"),
            "{args:?}: {fix}"
        );
        lines.push(ran.line);
    }
    for size in ["1e40", "1e-39", "99999999999999999999999999999999999999999"] {
        let ran = fchem(&["formulate", "recipe", FOAM, "--batch-g", size]);
        assert_eq!((ran.exit, ran.code()), (2, "FCHEM-NUM-OVERFLOW"));
        let fix = ran.text("refusal.fix").unwrap();
        assert!(fix.starts_with("Give the numbers fewer digits."), "{fix}");
        lines.push(ran.line);
    }
    // The exact grams must fit into 128 bits.
    let long = "500.1234567890123456789012345678901";
    let ran = fchem(&["formulate", "recipe", FOAM, "--batch-g", long]);
    assert_eq!((ran.exit, ran.code()), (2, "FCHEM-NUM-OVERFLOW"));
    let fix = ran.text("refusal.fix").unwrap();
    assert!(fix.starts_with("Give the numbers fewer digits."), "{fix}");
    log(&ran, "too many digits");
    lines.push(ran.line);
    assert_valid(&lines);
}

#[test]
fn the_readme_shows_the_command_and_its_grams() {
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    let (_, text) = guide
        .split_once("### How many grams of each ingredient does a batch need?\n\n```bash\n")
        .unwrap();
    let (command, text) = text.split_once("\n```\n").unwrap();
    let (text, _) = text.split_once("\n### ").unwrap();
    assert_eq!(
        command,
        format!("fchem formulate recipe {FOAM} --batch-g 500")
    );
    let args: Vec<_> = command.split(' ').skip(1).collect();
    let ran = fchem(&args);
    let slots: BTreeMap<_, _> = grams(&ran, "slots", "name").into_iter().collect();
    for (name, words) in [
        ("polyol_a", "of the first polyol"),
        ("water", "of water"),
        ("pmdi", "of isocyanate"),
    ] {
        let figure = format!("{:.2} g", decimal(slots[name]));
        let text = text.replace('\n', " ");
        assert!(text.contains(&format!("{figure} {words}")), "{figure}");
    }
}
