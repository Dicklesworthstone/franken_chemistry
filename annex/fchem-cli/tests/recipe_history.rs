//! `fchem migrate recipe-history` through the binary. Every value here is made up.
//!
//! The expected masses are worked out in this file, from the recipe and the series for a film between its surroundings.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::f64::consts::PI;

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{VERBS, Verb};
use run::{Ran, assert_valid, fchem};

const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const UNRESOLVED: &str = "FCHEM-RUNG-SOURCE-UNRESOLVED";
const MONTH: f64 = 2_592_000.0;
const THICKNESS: f64 = 5e-5;
const FOIL: &str = "initial.film_transport.result.species";
const END: &str = "history.result.species";

fn verb() -> &'static Verb {
    let path = ["migrate", "recipe-history"];
    VERBS.iter().find(|verb| verb.path == path).unwrap()
}

fn ask(args: &[&str]) -> Ran {
    fchem(&[verb().path, args].concat())
}

fn place(args: &[&str], word: &str) -> usize {
    args.iter().position(|w| *w == word).unwrap()
}

/// `args` with the word `after` places behind the first `flag` replaced.
fn with<'a>(args: &[&'a str], flag: &str, after: usize, word: &'a str) -> Vec<&'a str> {
    let mut args = args.to_vec();
    let at = place(&args, flag);
    args[at + after] = word;
    args
}

/// `args` with every word `old` replaced.
fn instead<'a>(args: &[&'a str], old: &str, new: &'a str) -> Vec<&'a str> {
    assert!(args.contains(&old), "{old}");
    args.iter()
        .map(|w| if *w == old { new } else { *w })
        .collect()
}

/// The film under its foil only.
fn start() -> Vec<&'static str> {
    let example = verb().example;
    example[..place(example, "--history")].to_vec()
}

/// The loose polyol and the loose isocyanate in kg, if a share `bonded` of the groups holds. Behind a bond the piece ends
/// with chance u = 1 - p + p u², which has the root (1 - p)/p, and a three-armed molecule is loose with u³.
fn loose(bonded: f64) -> [f64; 2] {
    // One OH equivalent is 56105/330 g of the triol, and one NCO equivalent 4201.7/21.8 g of the trimer. Index 100.
    let trimer = 100.0 * 330.0 / 56105.0 * 4201.7 / 21.8;
    [100.0, trimer].map(|parts| 0.3 * parts / (100.0 + trimer) * ((1.0 - bonded) / bonded).powi(3))
}

/// The root of tan q = -q between (n - 1/2) π and n π.
fn root(n: u32) -> f64 {
    let (mut low, mut high) = ((f64::from(n) - 0.5) * PI, f64::from(n) * PI);
    let f = |q: f64| q.sin() + q * q.cos();
    let sign = f(low) > 0.0;
    for _ in 0..100 {
        let middle = f64::midpoint(low, high);
        if (f(middle) > 0.0) == sign {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// Which share of the first amount is in the film after a month under the foil, and after another month under the cloth.
///
/// The foil holds as much as the film. Its series has the terms cos(q x) with tan q = -q, where x runs from the sealed face
/// to the open one. A cloth that keeps nothing at the open face has the terms cos(p x) with p = (m + 1/2) π.
fn in_the_film(d_m2_s: f64) -> [f64; 2] {
    let fourier = d_m2_s * MONTH / (THICKNESS * THICKNESS);
    let mut terms = vec![(0.0, 0.5)];
    for n in 1..300 {
        let q = root(n);
        let weight = 0.5 + (2.0 * q).sin() / (4.0 * q) + q.cos().powi(2);
        terms.push((q, q.sin() / q / weight * (-q * q * fourier).exp()));
    }
    let under_foil = 0.5 + terms[1..].iter().map(|(q, a)| a * q.sin() / q).sum::<f64>();
    let mut under_cloth = 0.0;
    for m in 0..300 {
        let p = (f64::from(m) + 0.5) * PI;
        let overlap: f64 = terms
            .iter()
            .map(|(q, a)| a * ((q - p).sin() / (q - p) + (q + p).sin() / (q + p)) / 2.0)
            .sum();
        under_cloth += 2.0 * overlap * (-p * p * fourier).exp() * p.sin() / p;
    }
    [under_foil, under_cloth]
}

fn number(row: &Value, field: &str) -> f64 {
    match row.get(field) {
        Some(Value::Number(text)) => text.parse().unwrap(),
        other => panic!("{field}: {other:?}"),
    }
}

/// The rows of the polyol and of the isocyanate.
fn rows<'a>(ran: &'a Ran, path: &str) -> [&'a Value; 2] {
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let rows = ran.payload().at(path).unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 2);
    ["loose-polyol", "loose-isocyanate"].map(|id| {
        let named = |row: &&Value| row.get("id").and_then(Value::as_str) == Some(id);
        rows.iter().find(named).unwrap()
    })
}

/// `row` must hold these amounts, in kg, to within a thousandth of `whole`.
fn holds(row: &Value, whole: f64, expected: &[(&str, f64)]) {
    for (field, amount) in expected {
        let found = number(row, field);
        assert!(
            (found - amount).abs() <= 1e-3 * whole,
            "{field}: {found} differs from {amount}"
        );
    }
}

fn log(ran: &Ran, what: &str) {
    common::Line {
        bead: "fc-bd-001-c6m9v",
        stage: "migrate-recipe-history",
        detail: format!("\"what\":{},\"exit\":{}", json::string(what), ran.exit),
        inputs: format!(
            "{{\"arguments\":{},\"seed\":0}}",
            json::string(ran.text("inputs_blake3").unwrap())
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

/// The words of a command line that quotes with ' only.
fn words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    for (at, part) in line.replace("\\\n", " ").split('\'').enumerate() {
        if at % 2 == 1 {
            words.push(part.to_owned());
        } else {
            words.extend(part.split_whitespace().map(str::to_owned));
        }
    }
    words
}

#[test]
fn a_month_under_a_foil_and_one_under_a_cloth_follow_the_series() {
    let ran = ask(verb().example);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    let schema = |path: &str| ran.payload().at(path).and_then(Value::as_str);
    assert_eq!(schema("schema"), Some("fchem.recipe-film-history.v1"));
    assert_eq!(schema("history.result.elapsed.lo"), Some("5184000"));
    let mut grams = [0.0; 5];
    let (foils, ends) = (rows(&ran, FOIL), rows(&ran, END));
    for (which, d) in [1e-15, 2e-16].into_iter().enumerate() {
        let whole = loose(0.8)[which];
        let [first, last] = in_the_film(d).map(|share| share * whole);
        let foil = [("film_mass_kg", first), ("top_mass_kg", whole - first)];
        holds(foils[which], whole, &foil);
        let end = [
            ("film_mass_kg", last),
            ("top_mass_kg", first - last),
            ("retired_mass_kg", whole - first),
            ("wiped_mass_kg", 0.0),
            ("substrate_mass_kg", 0.0),
        ];
        holds(ends[which], whole, &end);
        let all: f64 = end.iter().map(|(name, _)| number(ends[which], name)).sum();
        assert!((all / whole - 1.0).abs() < 1e-8, "{all} of {whole} kg");
        let cells = ends[which].get("cell_masses_kg").unwrap();
        let cells = cells.as_array().unwrap().iter().map(|cell| match cell {
            Value::Number(text) => text.parse::<f64>().unwrap(),
            other => panic!("{other:?}"),
        });
        assert!((cells.sum::<f64>() - number(ends[which], "film_mass_kg")).abs() < 1e-15);
        let found = |row: &Value, field: &str| 1e3 * number(row, field);
        for (sum, part) in grams.iter_mut().zip([
            1e3 * whole,
            found(foils[which], "top_mass_kg"),
            found(foils[which], "film_mass_kg"),
            found(ends[which], "top_mass_kg"),
            found(ends[which], "film_mass_kg"),
        ]) {
            *sum += part;
        }
    }

    // The README shows this command, and its figures are those of this answer.
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    let start_of = "```bash\nfchem migrate recipe-history ";
    let (_, text) = guide.split_once(start_of).unwrap();
    let (command, text) = text.split_once("\n```\n").unwrap();
    let (text, _) = text.split_once("\n### ").unwrap();
    assert_eq!(words(command), verb().example);
    let text = text.replace('\n', " ");
    let [whole, foil, film, cloth, left] = grams.map(|g| format!("{g:.2} g"));
    for figure in [
        format!("can leave loose, which is {whole} here"),
        format!("it takes up {foil}, and {film} stay in the film"),
        format!("The cloth then takes up {cloth}, and {left} are left"),
    ] {
        assert!(text.contains(&figure), "{figure}: {text}");
    }

    // The README example is spatially resolved on 32 cells with zero grid warnings
    // both on the initial foil contact and across the full two-month history.
    for path in ["initial.film_transport.result", "history.result"] {
        assert_eq!(
            ran.payload().at(&format!("{path}.grid_resolved")),
            Some(&Value::Bool(true)),
            "{path}"
        );
        let warnings = ran
            .payload()
            .at(&format!("{path}.grid_warnings"))
            .and_then(Value::as_array)
            .unwrap();
        assert!(warnings.is_empty(), "{path}: {warnings:?}");
    }
    for row in foils.into_iter().chain(ends) {
        let grid = row.get("grid_error_estimate").unwrap();
        assert_eq!(
            grid.get("method").and_then(Value::as_str),
            Some("richardson-2n")
        );
        assert_eq!(grid.get("resolved"), Some(&Value::Bool(true)));
        assert_eq!(grid.get("recommended_cells"), Some(&Value::Null));
        assert!(number(grid, "relative_transfer_error") <= 0.01);
        assert!(number(grid, "diffusion_length_cells") >= 3.0);
    }

    // Without --history the answer is the start of the longer one.
    let short = ask(&start());
    assert_eq!(short.exit, 0, "{}", short.line);
    let of = |ran: &Ran, path: &str| ran.payload().at(path).cloned().unwrap();
    for field in ["schema", "recipe_inventory", "film_transport"] {
        let longer = of(&ran, &format!("initial.{field}"));
        assert_eq!(of(&short, field), longer, "{field}");
    }
    log(&ran, "example");
    log(&short, "without a history");
    assert_valid(&[ran.line, short.line]);
}

/// The film of the example, but under a cloth from the start. Of each loose ingredient the film holds one end of what the
/// cure can leave, and both move with the coefficient `d`.
fn under_a_cloth<'a>(end: &'a str, d: &'a str) -> Vec<&'a str> {
    let mut args = Vec::new();
    let mut words = start().into_iter();
    while let Some(word) = words.next() {
        args.push(match word {
            "--reservoir" => "--sink",
            word => word,
        });
        match word {
            // ID, amount, coefficient, source
            "--select" => {
                args.extend([words.next().unwrap(), end, d]);
                words.nth(1).unwrap();
                args.push(words.next().unwrap());
            }
            // ID, face, role, volume, first mass, partition, transfer, source
            "--reservoir" => {
                args.extend(words.by_ref().take(3));
                words.nth(4).unwrap();
                args.push("made up: takes up all that arrives");
            }
            _ => {}
        }
    }
    args
}

#[test]
fn the_first_contact_agrees_with_migrate_recipe() {
    let other = ["migrate", "recipe"];
    let other = VERBS.iter().find(|verb| verb.path == other).unwrap();
    let released = fchem(&[other.path, other.example].concat());
    let released_rows = rows(&released, "transport.species");
    let mut lines = Vec::new();
    // The least that leaves is from the best cure with the smallest coefficient, and the most from the other two ends.
    for (end, chosen, d, bonded) in [
        ("lo", "least", "1/100000000000000000", 0.95),
        ("hi", "most", "1/1000000000000000", 0.8),
    ] {
        let ran = ask(&under_a_cloth(chosen, d));
        for (which, whole) in loose(bonded).into_iter().enumerate() {
            let left = released_rows[which].get("transferred_mass").unwrap();
            let left = number(left, end);
            let row = rows(&ran, "film_transport.result.species")[which];
            holds(
                row,
                whole,
                &[("top_mass_kg", left), ("film_mass_kg", whole - left)],
            );
        }
        log(&ran, "the first contact of migrate recipe");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// Two days under a cloth for the coating of the plan (§31.5), from the recipe file `file`.
fn plan_coating(file: &str) -> Vec<String> {
    const D: &str = "1/1000000000000000";
    let slots = [
        ("polyester_diol", "2"),
        ("triol", "3"),
        ("hdi_trimer", "3"),
        ("water", ""),
    ];
    let mut all = "--film-basis|retained-batch|made up|--inventory-source|the recipe and the cure\
        |--select-nominals|--conversion|0.9|0.95|illustrative|made up|--water-network|bifunctional-linker\
        |--diffusion-semantics|fick-mutual|polymer|mass-per-current-volume\
        |--immobile-remainder|catalyst|made up: stays"
        .to_owned();
    for (slot, groups) in slots {
        if groups.is_empty() {
            all += "|--water-bin";
        } else {
            all +=
                &format!("|--functionality|{slot}|{groups}|made up|--network-bin|{slot}|{groups}");
        }
        all += &format!(
            "|loose-{slot}|{D}|{D}|illustrative|made up|--bin-support|loose-{slot}|290|310|0|100|cured|made up\
            |--bin-assumption|loose-{slot}|whole molecules|no longer reacts"
        );
    }
    all += &format!(
        "|--bound-pu|--recipe|{file}|--residual-water-g|0|0|illustrative|made up|--exclude|catalyst|no groups\
        |--film|--area-m2|2.2|--thickness-m|0.00005|--cells|16|--temperature-k|300|--state|cured\
        |--geometry-source|made up|--fixed-domain|1|1|1|0|does not swell|--time-s|86400\
        |--time-control|1|43200|0.001|1e-6|1e-12|1e-12|100000"
    );
    for (slot, _) in slots {
        all += &format!(
            "|--select|loose-{slot}|most|{D}|made up|--stable-gamma|loose-{slot}|1|1|illustrative|made up\
            |--sealed|loose-{slot}|substrate|made up|--sink|loose-{slot}|top|counterface|made up"
        );
    }
    all += "|--history|--advance|86400";
    all.split('|').map(str::to_owned).collect()
}

/// What evaporated before the first contact is not in the film. The rest behaves as if the recipe had never had a solvent.
#[test]
fn a_solvent_that_has_evaporated_leaves_the_film() {
    const PLAN: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let recipe = std::fs::read_to_string(root.join(PLAN)).unwrap();
    let without: Vec<&str> = recipe
        .lines()
        .filter(|line| !line.contains("role = \"solvent\""))
        .collect();
    assert_eq!(without.len() + 1, recipe.lines().count());
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("no-solvent-{}.toml", std::process::id()));
    std::fs::write(&file, without.join("\n")).unwrap();

    let plain = plan_coating(file.to_str().unwrap());
    let plain: Vec<&str> = plain.iter().map(String::as_str).collect();
    let mut dried = with(&plain, "--recipe", 1, PLAN);
    dried = with(&dried, "--film-basis", 1, "dried-batch");
    let at = place(&dried, "--film");
    dried.splice(at..at, ["--exclude", "solvent", "no groups"]);
    let at = place(&dried, "--bound-pu");
    dried.splice(at..at, ["--evaporated", "solvent", "made up: dried"]);
    let [dried, plain] = [dried, plain].map(|args| ask(&args));
    for ran in [&dried, &plain] {
        assert_eq!(ran.exit, 0, "{}", ran.line);
    }
    for field in [
        "initial.film_transport",
        "initial.film_density",
        "initial.recipe_inventory.mobile_inventory",
        "history",
    ] {
        let [dried, plain] = [&dried, &plain].map(|ran| ran.payload().at(field));
        assert!(plain.is_some(), "{field}");
        assert_eq!(dried, plain, "{field}");
    }

    let said = |ran: &Ran, field: &str| {
        let field = format!("initial.recipe_inventory.{field}");
        ran.payload()
            .at(&field)
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let mass = |ran: &Ran, field: &str| {
        let text = said(ran, &format!("physical_binding.{field}.lo")).unwrap();
        let (over, under) = text.split_once('/').unwrap_or((&text, "1"));
        over.parse::<f64>().unwrap() / under.parse::<f64>().unwrap()
    };
    // 80 g of polyols, 0.06 g of water, 0.05 g of catalyst, the trimer for index 105, and 40 g of solvent.
    let groups = (70.0 * 112.0 + 10.0 * 330.0) / 56105.0 + 2.0 * 0.06 / 18.015;
    let film = 80.11 + groups * 1.05 * 4201.7 / 21.8;
    for (ran, field, expected) in [
        (&dried, "batch_mass", film + 40.0),
        (&dried, "film_mass", film / 1000.0),
        (&dried, "evaporated.0.mass", 40.0),
        (&plain, "batch_mass", film),
        (&plain, "film_mass", film / 1000.0),
    ] {
        let found = mass(ran, field);
        assert!(
            (found - expected).abs() < 1e-9 * expected,
            "{field}: {found} differs from {expected}"
        );
    }
    let binding = "physical_binding";
    for (ran, basis, slot, scope) in [
        (
            &dried,
            "dried-batch",
            Some("solvent"),
            "declared to have left completely",
        ),
        (
            &plain,
            "retained-batch",
            None,
            "the full physical recipe batch defines",
        ),
    ] {
        let film_basis = said(ran, &format!("{binding}.film_basis"));
        assert_eq!(film_basis.as_deref(), Some(basis));
        let gone = said(ran, &format!("{binding}.evaporated.0.slot"));
        assert_eq!(gone.as_deref(), slot);
        let first = said(ran, "scope_limits.0").unwrap();
        assert!(first.contains(scope), "{scope}: {first}");
    }
    log(&dried, "a solvent that evaporated");
    log(&plain, "the same film without a solvent");
    assert_valid(&[dried.line, plain.line]);
}

#[test]
fn after_a_long_time_equal_volumes_hold_equal_amounts() {
    // A coefficient at which everything is even within two hours, and the smallest amount that the cure can leave.
    let fast = "1/1000000000000";
    let mut args = instead(&start(), "1/1000000000000000", fast);
    args = instead(&args, "1/5000000000000000", fast);
    args = instead(&args, "most", "least");
    // Half of the foil is replaced, and a year follows: the film and the foil share the other three quarters.
    let history = "--history --replace-receiver top 1/2 fresh --advance 31536000";
    args.extend(history.split(' '));
    let ran = ask(&args);
    for (which, whole) in loose(0.95).into_iter().enumerate() {
        let half = [("film_mass_kg", whole / 2.0), ("top_mass_kg", whole / 2.0)];
        holds(rows(&ran, FOIL)[which], whole, &half);
        let end = [
            ("film_mass_kg", 0.375 * whole),
            ("top_mass_kg", 0.375 * whole),
            ("wiped_mass_kg", 0.25 * whole),
            ("retired_mass_kg", 0.0),
        ];
        holds(rows(&ran, END)[which], whole, &end);
    }
    log(&ran, "half a fresh foil");

    let strict = ask(&with(&args, "--time-control", 6, "1e-18"));
    assert_eq!((strict.exit, strict.code()), (2, DOMAIN), "{}", strict.line);
    let advice = strict.text("refusal.fix").unwrap();
    assert!(
        advice.starts_with("Raise the balance tolerance"),
        "{advice}"
    );
    log(&strict, "a balance that no calculation keeps");

    // With one conversion the range is so narrow that a typed decimal hardly ever lies in it. At 350 g the upper ends of
    // the two ranges add up to a hair more than the upper end of their sum.
    let film = "film_transport.result.species";
    let sure = with(&start(), "--conversion", 1, "0.9");
    let sure = with(&sure, "--conversion", 2, "0.9");
    let mut lines = vec![strict.line, ran.line];
    for (batch_g, factor) in [("300", 1.0), ("350", 350.0 / 300.0)] {
        let most = with(&sure, "--batch-g", 1, batch_g);
        for args in [instead(&most, "most", "least"), most] {
            let ran = ask(&args);
            for (which, whole) in loose(0.9).into_iter().enumerate() {
                let row = rows(&ran, film)[which];
                let found = number(row, "film_mass_kg") + number(row, "top_mass_kg");
                let whole = factor * whole;
                assert!((found / whole - 1.0).abs() < 1e-8, "{found} of {whole} kg");
            }
            log(&ran, "one conversion");
            lines.push(ran.line);
        }
    }

    // A complete cure leaves nothing loose, so there is nothing to select.
    let full = with(&start(), "--conversion", 1, "1");
    let full = with(&full, "--conversion", 2, "1");
    let full = ask(&full[..place(&full, "--select")]);
    assert_eq!(full.exit, 0, "{}", full.line);
    let none = full.payload().at(film).and_then(Value::as_array);
    assert_eq!(none.map(<[Value]>::len), Some(0));
    log(&full, "a complete cure");
    lines.push(full.line);

    // The refusal of a mass outside the range names two masses, and both are accepted.
    for kg in ["0.0000205", "0.00219693"] {
        let ran = ask(&with(&start(), "--select", 2, kg));
        let row = rows(&ran, film)[0];
        let found = number(row, "film_mass_kg") + number(row, "top_mass_kg");
        assert!(
            (found / kg.parse::<f64>().unwrap() - 1.0).abs() < 1e-8,
            "{found} of {kg} kg"
        );
        log(&ran, "a mass from the message");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn a_slip_is_refused_with_what_to_do() {
    let example = verb().example;
    // Every temperature in °C, so nothing contradicts anything else.
    let celsius = with(example, "--temperature-k", 1, "27");
    let celsius = instead(&instead(&celsius, "290", "17"), "310", "37");
    // Only the later temperature in °C, and coefficients that are said to hold there.
    let mut cooled = instead(&start(), "290", "17");
    cooled.extend(["--history", "--change-conditions", "27", "a room", "even"]);
    for id in ["loose-polyol", "loose-isocyanate"] {
        cooled.extend(["--keep-sealed", id, "substrate", "x"]);
        cooled.extend(["--retain-partition", id, "top", "1", "0.000001", "x"]);
    }
    cooled.extend(["--end-conditions", "--advance", "1"]);
    // The cloth as a receiver of 100 mL, read as 100 m³.
    let cloth = "--reservoir loose-polyol top counterface 100 0 1 0.000001 cloth";
    let mut wet = example.to_vec();
    let at = place(example, "--sink");
    wet.splice(at..at + 5, cloth.split(' '));
    let mut lines = Vec::new();
    for (args, code, what, fix) in [
        // 50 µm read as 50 m, 0.05 mm read as 0.05 m, and 0.3 kg read as 0.3 g.
        (
            with(example, "--thickness-m", 1, "50"),
            DOMAIN,
            "--batch-g, --area-m2 and --thickness-m do not fit together: 0.3 kg in 5.5 m² × 50 m",
            "50 µm is 0.00005 m",
        ),
        (
            with(example, "--thickness-m", 1, "0.05"),
            DOMAIN,
            "would have 1.09 kg/m³",
            "0.05 mm is 0.00005 m",
        ),
        (
            with(example, "--batch-g", 1, "0.3"),
            DOMAIN,
            "0.0003 kg in 5.5 m²",
            "0.3 kg is 300 g",
        ),
        (
            celsius,
            DOMAIN,
            "--temperature-k: 27 K lies wholly below 150 K",
            "27 °C is 300.15 K",
        ),
        (
            cooled,
            DOMAIN,
            "--change-conditions: 27 K lies wholly below 150 K",
            "27 °C is 300.15 K",
        ),
        (
            with(example, "--reservoir", 4, "275"),
            DOMAIN,
            "--reservoir loose-polyol: 275 m³ on 5.5 m² of film would be more than 1 m thick",
            "275 mL is 0.000275 m³",
        ),
        (
            wet,
            DOMAIN,
            "--reservoir loose-polyol: 100 m³ on 5.5 m² of film would be more than 1 m thick",
            "100 L is 0.1 m³",
        ),
        (
            with(example, "--select", 2, "0.01"),
            UNRESOLVED,
            "\"loose-polyol\" cannot start with 0.01 kg in the film: the inventory leaves it 0.0000205 to 0.00219693 kg",
            "least and most",
        ),
    ] {
        let ran = ask(&args);
        assert_eq!((ran.exit, ran.code()), (2, code), "{}", ran.line);
        let said = ran.text("refusal.what").unwrap();
        assert!(said.contains(what), "{what}: {said}");
        let advice = ran.text("refusal.fix").unwrap();
        assert!(advice.contains(fix), "{fix}: {advice}");
        log(&ran, what);
        lines.push(ran.line);
    }

    // The air above a film can be that deep.
    let air = with(&start(), "--reservoir", 4, "275");
    let air = ask(&with(&air, "--reservoir", 3, "vapour"));
    assert_eq!(air.exit, 0, "{}", air.line);
    log(&air, "a room of air");
    lines.push(air.line);
    assert_valid(&lines);
}

#[test]
fn a_fast_substance_under_a_cloth_finishes_within_100000_tries() {
    let fast = "1/1000000000000";
    let args = instead(verb().example, "1/1000000000000000", fast);
    let args = instead(&args, "1/5000000000000000", fast);
    let ran = ask(&args);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let (foils, ends) = (rows(&ran, FOIL), rows(&ran, END));
    for (which, whole) in loose(0.8).into_iter().enumerate() {
        let half = [("film_mass_kg", 0.5 * whole), ("top_mass_kg", 0.5 * whole)];
        holds(foils[which], whole, &half);
        let end = [
            ("film_mass_kg", 0.0),
            ("top_mass_kg", 0.5 * whole),
            ("retired_mass_kg", 0.5 * whole),
            ("wiped_mass_kg", 0.0),
            ("substrate_mass_kg", 0.0),
        ];
        holds(ends[which], whole, &end);
        let film = number(ends[which], "film_mass_kg");
        assert!((0.0..1e-12).contains(&film), "film left {film} kg");
        let all: f64 = end.iter().map(|(name, _)| number(ends[which], name)).sum();
        assert!((all / whole - 1.0).abs() < 1e-8, "{all} of {whole} kg");
    }
    let attempts: u64 = match ran.payload().at("history.result.attempted_steps") {
        Some(Value::Number(text)) => text.parse().unwrap(),
        other => panic!("attempted_steps: {other:?}"),
    };
    assert!(attempts <= 100_000, "used {attempts} attempts");
    log(&ran, "fast substance under cloth");

    // Exhausted tries below the 100,000 ceiling suggest fewer cells, shorter time, or more tries.
    let low_cap = ask(&with(&args, "--time-control", 7, "10"));
    assert_eq!(
        (low_cap.exit, low_cap.code()),
        (2, DOMAIN),
        "{}",
        low_cap.line
    );
    let low_fix = low_cap.text("refusal.fix").unwrap();
    assert!(low_fix.contains("fewer cells"), "{low_fix}");
    assert!(low_fix.contains("shorter time"), "{low_fix}");
    assert!(low_fix.contains("more tries"), "{low_fix}");
    assert!(low_fix.contains("100000"), "{low_fix}");
    log(&low_cap, "exhausted below attempt ceiling");

    // Exhausted tries already at the 100,000 ceiling do not ask for more tries.
    // Use the slow-D example with 1 s fixed steps on 2 cells so attempt exhaustion
    // is reached cleanly without repeated-step equilibrium rounding drift.
    let max_cap_args = with(verb().example, "--cells", 1, "2");
    let max_cap_args = with(&max_cap_args, "--time-control", 1, "1");
    let max_cap_args = with(&max_cap_args, "--time-control", 2, "1");
    let max_cap = ask(&max_cap_args);
    assert_eq!(
        (max_cap.exit, max_cap.code()),
        (2, DOMAIN),
        "{}",
        max_cap.line
    );
    let max_fix = max_cap.text("refusal.fix").unwrap();
    assert!(max_fix.contains("fewer cells"), "{max_fix}");
    assert!(max_fix.contains("shorter time"), "{max_fix}");
    assert!(max_fix.contains("100000"), "{max_fix}");
    assert!(!max_fix.contains("more tries"), "{max_fix}");
    log(&max_cap, "exhausted at attempt ceiling");

    assert_valid(&[ran.line, low_cap.line, max_cap.line]);
}

/// Share of initial mass remaining in a uniform slab with a sealed face and
/// a perfect sink at the opposite face after a month (`fc-bd-001-5fz1l`).
fn slab_sink_retained(d_m2_s: f64) -> f64 {
    let fourier = d_m2_s * MONTH / (THICKNESS * THICKNESS);
    (0..300_u32)
        .map(|m| {
            let odd = 2.0 * f64::from(m) + 1.0;
            let p = odd * 0.5 * PI;
            8.0 / (PI * PI * odd * odd) * (-p * p * fourier).exp()
        })
        .sum()
}

/// Verify that a reported Richardson relative transfer error agrees with the
/// true error against the analytical continuum series within one-third of it.
fn verify_grid_estimate_matches_series(
    reported_rel_error: f64,
    real_rel_error: f64,
    resolved: bool,
    recommended_cells: Option<usize>,
) -> std::result::Result<(), String> {
    if !reported_rel_error.is_finite() || reported_rel_error <= 0.0 {
        return Err(format!(
            "reported relative error must be finite positive, got {reported_rel_error}"
        ));
    }
    if (reported_rel_error - real_rel_error).abs() > real_rel_error / 3.0 {
        return Err(format!(
            "estimate {reported_rel_error:.6} differs from true series error {real_rel_error:.6} by more than one-third"
        ));
    }
    if resolved {
        return Err("under-resolved 8-cell slow film was wrongly marked resolved".into());
    }
    if recommended_cells.is_none_or(|n| n <= 8) {
        return Err(format!(
            "missing or insufficient recommended_cells: {recommended_cells:?}"
        ));
    }
    Ok(())
}

#[test]
fn slow_substance_on_eight_cells_estimates_grid_error_and_warns_with_sufficient_cells() {
    let slow = "1/100000000000000000";
    // 50 µm film under a perfect-sink cloth from the start, 30 days, 8 cells, D = 1e-17 m²/s.
    let cloth_8 = with(&under_a_cloth("most", slow), "--cells", 1, "8");
    let ran_8 = ask(&cloth_8);
    assert_eq!(ran_8.exit, 0, "{}", ran_8.line);
    assert_eq!(
        ran_8.payload().at("film_transport.result.grid_resolved"),
        Some(&Value::Bool(false))
    );
    let warnings = ran_8
        .payload()
        .at("film_transport.result.grid_warnings")
        .and_then(Value::as_array)
        .unwrap();
    assert_eq!(warnings.len(), 2, "{warnings:?}");

    let expected_released_share = 1.0 - slab_sink_retained(1e-17);
    let mut sufficient_cells = 0_usize;
    let species_8 = rows(&ran_8, "film_transport.result.species");
    for ((which, id), whole) in ["loose-polyol", "loose-isocyanate"]
        .into_iter()
        .enumerate()
        .zip(loose(0.8))
    {
        let row = species_8[which];
        let series_released = expected_released_share * whole;
        let numerical_released = number(row, "top_mass_kg");
        let real_rel_error = (series_released - numerical_released).abs() / series_released;
        assert!(
            real_rel_error > 0.08 && real_rel_error < 0.14,
            "expected ~11% real error at 8 cells, got {real_rel_error}"
        );

        let grid = row.get("grid_error_estimate").unwrap();
        assert_eq!(
            grid.get("method").and_then(Value::as_str),
            Some("richardson-2n")
        );
        assert_eq!(number(grid, "refined_cells") as usize, 16);
        let est_rel_error = number(grid, "relative_transfer_error");
        let resolved = grid.get("resolved") == Some(&Value::Bool(true));
        let rec: Option<usize> = match grid.get("recommended_cells") {
            Some(Value::Number(text)) => Some(text.parse().unwrap()),
            _ => None,
        };
        verify_grid_estimate_matches_series(est_rel_error, real_rel_error, resolved, rec)
            .unwrap_or_else(|msg| panic!("{id}: {msg}"));
        let rec_n = rec.unwrap();
        sufficient_cells = sufficient_cells.max(rec_n);
        assert!(number(grid, "diffusion_length_cells") < 3.0);

        let warning_text = warnings
            .iter()
            .filter_map(Value::as_str)
            .find(|w| w.contains(id))
            .unwrap_or_else(|| panic!("missing warning for {id}: {warnings:?}"));
        assert!(
            warning_text.contains(&rec_n.to_string()),
            "warning must name recommended cell count {rec_n}: {warning_text}"
        );

        // Planted faults in the estimate must be caught by the series oracle.
        assert!(
            verify_grid_estimate_matches_series(0.0, real_rel_error, false, rec).is_err(),
            "zeroed estimate must be caught"
        );
        assert!(
            verify_grid_estimate_matches_series(est_rel_error * 0.5, real_rel_error, false, rec)
                .is_err(),
            "halved estimate must be caught"
        );
        assert!(
            verify_grid_estimate_matches_series(est_rel_error, real_rel_error, true, rec).is_err(),
            "false resolved flag must be caught"
        );
        assert!(
            verify_grid_estimate_matches_series(est_rel_error, real_rel_error, false, None)
                .is_err(),
            "missing recommendation must be caught"
        );
    }

    // Re-running with the warning's recommended cell count actually resolves the film (< 1% error).
    let rec_str = sufficient_cells.to_string();
    let cloth_rec = with(&under_a_cloth("most", slow), "--cells", 1, &rec_str);
    let ran_rec = ask(&cloth_rec);
    assert_eq!(ran_rec.exit, 0, "{}", ran_rec.line);
    assert_eq!(
        ran_rec.payload().at("film_transport.result.grid_resolved"),
        Some(&Value::Bool(true))
    );
    assert!(
        ran_rec
            .payload()
            .at("film_transport.result.grid_warnings")
            .and_then(Value::as_array)
            .unwrap()
            .is_empty()
    );
    for (which, whole) in loose(0.8).into_iter().enumerate() {
        let series_released = expected_released_share * whole;
        let numerical_released = number(
            rows(&ran_rec, "film_transport.result.species")[which],
            "top_mass_kg",
        );
        let rel_err = (series_released - numerical_released).abs() / series_released;
        assert!(
            rel_err < 0.01,
            "recommended {sufficient_cells} cells still had {rel_err} error"
        );
    }

    // Full two-month history (foil + cloth) at 8 cells and 1e-17 m²/s: the history-level
    // grid estimate covers both steps together and agrees with the two-stage series error.
    let hist_args = with(verb().example, "--cells", 1, "8");
    let hist_args = instead(&hist_args, "1/1000000000000000", slow);
    let hist_args = instead(&hist_args, "1/5000000000000000", slow);
    let ran_hist = ask(&hist_args);
    assert_eq!(ran_hist.exit, 0, "{}", ran_hist.line);
    assert_eq!(
        ran_hist.payload().at("history.result.grid_resolved"),
        Some(&Value::Bool(false))
    );
    let hist_warnings = ran_hist
        .payload()
        .at("history.result.grid_warnings")
        .and_then(Value::as_array)
        .unwrap();
    assert_eq!(hist_warnings.len(), 2, "{hist_warnings:?}");
    let [first_in_film_share, end_in_film_share] = in_the_film(1e-17);
    let expected_foil_share = 1.0 - first_in_film_share;
    let expected_cloth_share = first_in_film_share - end_in_film_share;
    let expected_total_out_share = 1.0 - end_in_film_share;
    let hist_species = rows(&ran_hist, END);
    for ((which, id), whole) in ["loose-polyol", "loose-isocyanate"]
        .into_iter()
        .enumerate()
        .zip(loose(0.8))
    {
        let row = hist_species[which];
        let series_foil = expected_foil_share * whole;
        let series_cloth = expected_cloth_share * whole;
        let series_total_out = expected_total_out_share * whole;
        let numerical_foil = number(row, "retired_mass_kg");
        let numerical_cloth = number(row, "top_mass_kg");
        let numerical_total_out = numerical_foil + numerical_cloth;
        let real_total_err = (series_total_out - numerical_total_out).abs() / series_total_out;
        let real_worst_err = (series_total_out - numerical_total_out)
            .abs()
            .max((series_foil - numerical_foil).abs())
            .max((series_cloth - numerical_cloth).abs())
            / series_total_out;
        let grid = row.get("grid_error_estimate").unwrap();
        let est_rel_error = number(grid, "relative_transfer_error");
        let face_errs = grid
            .get("face_net_transfer_errors_kg")
            .and_then(Value::as_array)
            .unwrap();
        let est_total_err: f64 = match &face_errs[1] {
            Value::Number(text) => text.parse::<f64>().unwrap() / series_total_out,
            other => panic!("face_net_transfer_errors_kg[1]: {other:?}"),
        };
        let resolved = grid.get("resolved") == Some(&Value::Bool(true));
        let rec: Option<usize> = match grid.get("recommended_cells") {
            Some(Value::Number(text)) => Some(text.parse().unwrap()),
            _ => None,
        };
        verify_grid_estimate_matches_series(est_total_err, real_total_err, resolved, rec)
            .unwrap_or_else(|msg| panic!("history total transfer {id}: {msg}"));
        verify_grid_estimate_matches_series(est_rel_error, real_worst_err, resolved, rec)
            .unwrap_or_else(|msg| panic!("history worst compartment {id}: {msg}"));
        assert!(
            hist_warnings
                .iter()
                .filter_map(Value::as_str)
                .any(|w| w.contains(id) && w.contains(&rec.unwrap().to_string())),
            "history warning missing {id} / {:?}: {hist_warnings:?}",
            rec
        );
    }

    // A history whose first contact is resolved (8 cells, D=1e-15, 30 days under foil)
    // followed by a brief 1800 s contact under a cloth must still flag the under-resolved
    // second contact in history.result rather than only checking the first contact.
    let late_args = with(verb().example, "--cells", 1, "8");
    let late_args = instead(&late_args, "1/5000000000000000", "1/1000000000000000");
    let late_args = with(&late_args, "--advance", 1, "1800");
    let ran_late = ask(&late_args);
    assert_eq!(ran_late.exit, 0, "{}", ran_late.line);
    assert_eq!(
        ran_late
            .payload()
            .at("initial.film_transport.result.grid_resolved"),
        Some(&Value::Bool(true)),
        "first contact should be resolved on 8 cells at D=1e-15 over 30 days"
    );
    assert_eq!(
        ran_late.payload().at("history.result.grid_resolved"),
        Some(&Value::Bool(false)),
        "short second contact under cloth must be flagged in history.result"
    );
    let late_warnings = ran_late
        .payload()
        .at("history.result.grid_warnings")
        .and_then(Value::as_array)
        .unwrap();
    assert_eq!(late_warnings.len(), 2, "{late_warnings:?}");

    log(&ran_8, "slow substance 8 cells");
    log(&ran_rec, "slow substance recommended cells");
    log(&ran_hist, "slow substance 8 cells full history");
    log(
        &ran_late,
        "resolved first contact under-resolved second contact",
    );
    assert_valid(&[ran_8.line, ran_rec.line, ran_hist.line, ran_late.line]);
}

#[test]
fn literal_history_in_a_source_value_stays_a_value() {
    let plain_film = ask(&start());
    assert_eq!(plain_film.exit, 0, "{}", plain_film.line);

    let film_args = with(&start(), "--functionality", 3, "--history");
    let film_only = ask(&film_args);
    assert_eq!(film_only.exit, 0, "{}", film_only.line);
    assert_eq!(
        film_only.payload().at("schema").and_then(Value::as_str),
        Some("fchem.recipe-film-migration.v1")
    );
    assert_eq!(
        film_only.payload().at("film_transport"),
        plain_film.payload().at("film_transport")
    );

    let with_history = ask(&with(verb().example, "--functionality", 3, "--history"));
    assert_eq!(with_history.exit, 0, "{}", with_history.line);
    assert_eq!(
        with_history.payload().at("schema").and_then(Value::as_str),
        Some("fchem.recipe-film-history.v1")
    );
    assert_eq!(
        with_history.payload().at("initial.film_transport"),
        plain_film.payload().at("film_transport")
    );
    assert_eq!(
        with_history
            .payload()
            .at("history.result.elapsed.lo")
            .and_then(Value::as_str),
        Some("5184000")
    );

    let after_film = ask(&with(&start(), "--geometry-source", 1, "--history"));
    assert_eq!(after_film.exit, 0, "{}", after_film.line);
    assert_eq!(
        after_film.payload().at("schema").and_then(Value::as_str),
        Some("fchem.recipe-film-migration.v1")
    );
    assert_eq!(
        after_film
            .payload()
            .at("film_transport.inputs.geometry.source")
            .and_then(Value::as_str),
        Some("--history")
    );
    assert_eq!(
        after_film.payload().at("film_transport.result"),
        plain_film.payload().at("film_transport.result")
    );

    let after_film_history = ask(&with(verb().example, "--geometry-source", 1, "--history"));
    assert_eq!(after_film_history.exit, 0, "{}", after_film_history.line);
    assert_eq!(
        after_film_history
            .payload()
            .at("schema")
            .and_then(Value::as_str),
        Some("fchem.recipe-film-history.v1")
    );
    assert_eq!(
        after_film_history
            .payload()
            .at("initial.film_transport.inputs.geometry.source")
            .and_then(Value::as_str),
        Some("--history")
    );
    assert_eq!(
        after_film_history
            .payload()
            .at("history.result.elapsed.lo")
            .and_then(Value::as_str),
        Some("5184000")
    );

    let mut bare = film_args.clone();
    bare.push("--history");
    let bare = ask(&bare);
    assert_eq!(
        (bare.exit, bare.code()),
        (2, "FCHEM-ID-MISSING-AXIS"),
        "{}",
        bare.line
    );
    assert!(
        bare.text("refusal.what")
            .unwrap()
            .contains("at least one explicit --history action"),
        "{}",
        bare.line
    );

    let mut incomplete = film_args;
    incomplete.extend(["--history", "--change-boundary", "top", "incomplete"]);
    let incomplete = ask(&incomplete);
    assert_eq!(
        (incomplete.exit, incomplete.code()),
        (2, UNRESOLVED),
        "{}",
        incomplete.line
    );
    assert!(
        incomplete
            .text("refusal.what")
            .unwrap()
            .contains("--end-boundary"),
        "{}",
        incomplete.line
    );

    log(&film_only, "film only with --history source");
    log(&with_history, "history with --history source");
    log(&after_film, "film only with --history geometry source");
    log(
        &after_film_history,
        "history with --history geometry source",
    );
    log(&bare, "bare --history tail");
    log(&incomplete, "incomplete --history tail");
    assert_valid(&[
        plain_film.line,
        film_only.line,
        with_history.line,
        after_film.line,
        after_film_history.line,
        bare.line,
        incomplete.line,
    ]);
}
