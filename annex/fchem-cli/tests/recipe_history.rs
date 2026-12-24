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

#[test]
fn after_a_long_time_equal_volumes_hold_equal_amounts() {
    // A coefficient at which everything is even within two hours, and the smallest amount that the cure can leave.
    let fast = "1/1000000000000";
    let mut args = instead(&start(), "1/1000000000000000", fast);
    args = instead(&args, "1/5000000000000000", fast);
    args = instead(&args, "most", "least");
    // Half of the foil is replaced: the film and the foil share the other three quarters.
    let history = "--history --replace-receiver top 1/2 fresh --advance 2592000";
    args.extend(history.split(' '));
    // With 32 cells the rounding of two months adds up to more than the mass balance allows.
    let fine = ask(&args);
    assert_eq!((fine.exit, fine.code()), (2, DOMAIN), "{}", fine.line);
    let advice = fine.text("refusal.fix").unwrap();
    assert!(advice.starts_with("Use fewer cells."), "{advice}");
    log(&fine, "too many cells for a fast substance");
    let ran = ask(&with(&args, "--cells", 1, "4"));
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

    // With one conversion the range is so narrow that a typed decimal hardly ever lies in it. At 350 g the upper ends of
    // the two ranges add up to a hair more than the upper end of their sum.
    let film = "film_transport.result.species";
    let sure = with(&start(), "--conversion", 1, "0.9");
    let sure = with(&sure, "--conversion", 2, "0.9");
    let mut lines = vec![fine.line, ran.line];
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
