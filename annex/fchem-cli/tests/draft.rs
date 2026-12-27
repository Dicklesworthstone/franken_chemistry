//! `fchem draft` prints the command for one's own recipe. A test fills it in as a reader would, and it has to give the numbers
//! of the command that was written by hand.
#![forbid(unsafe_code)]

mod common;
#[path = "draft/foam.rs"]
mod foam;
mod run;

use std::path::{Path, PathBuf};
use std::process::Command;

use fchem_cli::json::{self, Value};
use run::{Ran, assert_valid, fchem};

const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";
const PLAN: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
/// One coefficient for each loose part, in m²/s, so that a part in the place of another changes the numbers.
const D: [&str; 5] = [
    "1/100000000000000000",
    "2/100000000000000000",
    "3/100000000000000000",
    "5/100000000000000000",
    "7/100000000000000000",
];

/// A soft coating with a matting agent and a slip additive. The names are awkward for a shell. ALL VALUES MADE UP.
fn soft(basis: &str) -> String {
    let spec = "spec = \"blake3:0cf8316dfd439527d814d912faf6d612ceb7ea522d12b9eb7864fb21b5cee519\", spec_revision = \"made-up\", tier = \"T-OPEN\"";
    format!(
        r#"schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = {basis}
conversions = "PU-CONV-1"
target_index = {{ value = "105", count_water = true }}
slot = [
  {{ name = "Mia's diol", role = "polyol", grade = "MADE-UP-DIOL", {spec}, oh_number = [54, 58], nominal = 56, amount = "70" }},
  {{ name = "branched", role = "polyol", grade = "MADE-UP-TRIOL", {spec}, oh_number = [135, 150], nominal = 142, amount = "30" }},
  {{ name = "matting", role = "filler", grade = "MADE-UP-SILICA", {spec}, amount = "7" }},
  {{ name = "slip?", role = "surfactant", grade = "MADE-UP-SLIP", {spec}, amount = "0.6" }},
  {{ name = "water", role = "water", amount = "0.06" }},
  {{ name = "trimer", role = "isocyanate", grade = "MADE-UP-TRIMER", {spec}, nco_pct = [21.3, 22.3], nominal = 21.8, amount = "from_index" }},
]
"#
    )
}

const GRAMS: &str = "\"mass_g\"";
const PARTS: &str = "{ pphp = [\"Mia's diol\", \"branched\"] }";

/// A recipe, and what its maker knows about it.
struct Coating {
    file: String,
    /// Name, groups per molecule and grams of equivalents: what reacts, with the isocyanate last. The rest is in the draft.
    reacts: Vec<(&'static str, i32, f64, f64)>,
    moves: Vec<(&'static str, &'static str)>,
    stays: Vec<&'static str>,
    evaporated: Vec<&'static str>,
    /// Grams of all that is in the film, without the isocyanate.
    others: f64,
}

/// Grams of the isocyanate for `equivalents` of the other groups, from the index and the molar mass of the plan.
fn trimer(equivalents: f64) -> f64 {
    1.05 * equivalents * 4201.7 / 21.8
}

impl Coating {
    fn new(
        file: String,
        polyols: [(&'static str, i32, f64, f64); 2],
        water: f64,
        others: f64,
    ) -> Self {
        let mut reacts: Vec<_> = polyols
            .into_iter()
            .map(|(name, groups, grams, oh)| (name, groups, grams, grams * oh / 56105.0))
            .collect();
        reacts.push(("water", 2, water, 2.0 * water / 18.015));
        let equivalents = reacts.iter().map(|one| one.3).sum();
        reacts.push(("trimer", 3, trimer(equivalents), 1.05 * equivalents));
        Self {
            file,
            reacts,
            moves: Vec::new(),
            stays: Vec::new(),
            evaporated: Vec::new(),
            others,
        }
    }

    fn soft(dir: &Path) -> Self {
        let file = write(dir, "soft.toml", soft(GRAMS));
        let polyols = [("Mia's diol", 2, 70.0, 56.0), ("branched", 3, 30.0, 142.0)];
        Self {
            moves: vec![("slip?", "0.6")],
            stays: vec!["matting"],
            ..Self::new(file, polyols, 0.06, 107.66)
        }
    }

    /// The coating of the plan (§31.5). Its solvent has gone.
    fn plan() -> Self {
        let polyols = [
            ("polyester_diol", 2, 70.0, 112.0),
            ("triol", 3, 10.0, 330.0),
        ];
        let mut one = Self::new(PLAN.to_owned(), polyols, 0.06, 80.11);
        one.reacts[3].0 = "hdi_trimer";
        one.moves = vec![("catalyst", "0.05")];
        one.evaporated = vec!["solvent"];
        one
    }

    fn film(&self) -> f64 {
        self.others + self.reacts[3].2
    }

    /// The loose parts in the order of the draft: what reacts, the water, and what never does.
    fn loose(&self) -> Vec<&'static str> {
        let [first, second, water, last] = [0, 1, 2, 3].map(|at| self.reacts[at].0);
        let mut all = vec![first, second, last, water];
        all.extend(self.moves.iter().map(|one| one.0));
        all
    }

    fn groups(&self, name: &str) -> String {
        let one = self.reacts.iter().find(|one| one.0 == name).unwrap();
        one.1.to_string()
    }

    /// Grams that are bound to nothing when a share `bonded` of the active hydrogen has reacted, by the recursion for random
    /// step growth: a part is loose if none of its groups leads to anything.
    fn unbound(&self, bonded: f64) -> Vec<(&'static str, f64)> {
        let others = &self.reacts[..3];
        let all: f64 = others.iter().map(|one| one.3).sum();
        // From a group of the one kind, and of the other: nothing hangs on it.
        let (mut hydrogen, mut isocyanate) = (0.0, 0.0);
        for _ in 0..100_000 {
            let onward: f64 = others
                .iter()
                .map(|one| one.3 / all * f64::powi(hydrogen, one.1 - 1))
                .sum();
            isocyanate = 1.0 - bonded / 1.05 + bonded / 1.05 * onward;
            hydrogen = 1.0 - bonded + bonded * f64::powi(isocyanate, 2);
        }
        let mut out: Vec<_> = others
            .iter()
            .map(|one| (one.0, one.2 * f64::powi(hydrogen, one.1)))
            .collect();
        out.push((self.reacts[3].0, self.reacts[3].2 * isocyanate.powi(3)));
        out
    }

    /// The command as its maker would write it, with other words for the sources and in another order than the draft.
    fn by_hand(&self, history: bool) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut say = |words: &[&str]| out.extend(words.iter().map(|&word| word.to_owned()));
        say(&["migrate", if history { "recipe-history" } else { "recipe" }]);
        for name in &self.evaporated {
            say(&["--evaporated", name, "flash-off"]);
        }
        let basis = if self.evaporated.is_empty() {
            "retained-batch"
        } else {
            "dried-batch"
        };
        say(&["--film-basis", basis, "weighed", "--select-nominals"]);
        say(&["--inventory-source", "weighed", "--water-network"]);
        say(&[
            "bifunctional-linker",
            "--diffusion-semantics",
            "fick-mutual",
        ]);
        say(&["polymer", "mass-per-current-volume"]);
        say(&["--conversion", "0.9", "0.95", "illustrative", "infrared"]);
        for name in &self.stays {
            say(&["--immobile-remainder", name, "solid"]);
        }
        for (name, d) in self.loose().into_iter().zip(D) {
            let loose = format!("loose-{name}");
            if name == "water" {
                say(&["--water-bin", &loose]);
            } else if let Some((_, grams)) = self.moves.iter().find(|one| one.0 == name) {
                say(&["--excluded-bin", name, &loose, grams, grams]);
            } else {
                let groups = self.groups(name);
                say(&["--functionality", name, &groups, "datasheet"]);
                say(&["--network-bin", name, &groups, &loose]);
            }
            say(&[d, d, "illustrative", "guess", "--bin-support", &loose]);
            say(&["288.15", "308.15", "0", "2000", "cured", "guess"]);
            say(&["--bin-assumption", &loose, "whole", "inert"]);
        }
        let area = area(self.film());
        let film = [
            ["--area-m2", area.as_str()],
            ["--thickness-m", "0.00005"],
            ["--temperature-k", "298.15"],
            ["--state", "cured"],
            ["--time-s", "864000"],
        ];
        let fixed = ["--fixed-domain", "1", "1", "1", "0", "rigid"];
        if !history {
            film.iter().for_each(|words| say(words));
            say(&fixed);
            say(&["--face", "top", "--model", "finite-slab"]);
            say(&["--experiment-source", "a cloth"]);
        }
        say(&["--bound-pu", "--recipe", &self.file]);
        say(&["--residual-water-g", "0", "0", "illustrative", "dry"]);
        let idle = self.moves.iter().map(|one| &one.0).chain(&self.stays);
        for name in idle.chain(&self.evaporated) {
            say(&["--exclude", name, "no groups"]);
        }
        if history {
            say(&["--film", "--cells", "32", "--geometry-source", "even"]);
            film.iter().for_each(|words| say(words));
            say(&fixed);
            say(&["--time-control", "1", "43200", "0.001", "1e-6"]);
            say(&["1e-12", "1e-12", "100000"]);
            for (name, d) in self.loose().into_iter().zip(D) {
                let loose = format!("loose-{name}");
                say(&["--select", &loose, "most", d, "worst case"]);
                say(&["--stable-gamma", &loose, "1", "1", "illustrative", "ideal"]);
                say(&["--sealed", &loose, "substrate", "steel", "--reservoir"]);
                say(&[&loose, "top", "counterface", "0.00004", "0", "0.5"]);
                say(&["1/1000000", "foil"]);
            }
            say(&["--history", "--change-boundary", "top", "a cloth"]);
            for name in self.loose() {
                say(&["--sink", &format!("loose-{name}"), "top", "counterface"]);
                say(&["a cloth"]);
            }
            say(&["--end-boundary", "--advance", "432000"]);
        }
        out
    }

    /// Write what its maker knows in the place of each `?`.
    fn fill(&self, draft: &str) -> String {
        let loose = self.loose();
        fill(draft, |option, line| {
            // The place of the loose part that the line is about.
            let line = line.replace("'\"'\"'", "'");
            let at = loose.iter().position(|name| line.contains(name));
            let d = || D[at.unwrap()].to_owned();
            let groups = || self.groups(loose[at.unwrap()]);
            match option {
                "--conversion" => vec!["0.9".to_owned(), "0.95".to_owned()],
                "--functionality" => vec![groups()],
                "--network-bin" => vec![groups(), d(), d()],
                "--water-bin" | "--excluded-bin" => vec![d(), d()],
                _ => vec![d()],
            }
        })
    }
}

/// As the draft asks for it: grams over µm and g/cm³, for a film of 50 µm with a density of 1.1.
fn area(film_g: f64) -> String {
    format!("{:.2}", film_g / (50.0 * 1.1))
}

/// Write a number in the place of each `?`. `known` gives those of an option that is about one part of the film.
fn fill(draft: &str, known: impl Fn(&str, &str) -> Vec<String>) -> String {
    let (_, film) = draft.split_once("The dry film weighs ").unwrap();
    let film: f64 = film.split_once(" g.").unwrap().0.parse().unwrap();
    let mut out = String::new();
    for line in draft.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        if line.starts_with('#') || !words.contains(&"?") {
            out += line;
        } else {
            let numbers = match words[0] {
                "--area-m2" => vec![area(film)],
                "--thickness-m" => vec!["0.00005".to_owned()],
                "--time-s" => vec!["864000".to_owned()],
                "--advance" => vec!["432000".to_owned()],
                "--reservoir" => vec!["0.00004".to_owned(), "0.5".to_owned()],
                option => known(option, line),
            };
            let mut numbers = numbers.into_iter();
            let full: Vec<String> = words
                .into_iter()
                .map(|word| match word {
                    "?" => numbers.next().unwrap_or_else(|| panic!("{line}")),
                    _ => word.to_owned(),
                })
                .collect();
            assert_eq!(numbers.next(), None, "{line}");
            out += &full.join(" ");
        }
        out.push('\n');
    }
    out
}

/// An empty directory of its own for one test.
fn scratch(name: &str) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    // A repeat run must not clear another run's filled recipe or saved draft.
    for attempt in 0..1000 {
        let dir = base.join(format!("draft-{name}-{}-{attempt}", std::process::id()));
        match std::fs::create_dir(&dir) {
            Ok(()) => return dir,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("create {}: {error}", dir.display()),
        }
    }
    panic!("no free test directory for draft {name}");
}

fn write(dir: &Path, name: &str, bytes: impl AsRef<[u8]>) -> String {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path.to_str().unwrap().to_owned()
}

/// The text that `fchem draft WORDS` prints.
fn draft(words: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .arg("draft")
        .args(words)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{text}");
    assert!(out.stderr.is_empty(), "{words:?}");
    text
}

fn ask(words: &[String]) -> Ran {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    fchem(&words)
}

fn log(ran: &Ran, detail: &str) {
    log_for("fc-bd-001-08au1", ran, detail);
}

fn log_for(bead: &'static str, ran: &Ran, detail: &str) {
    common::Line {
        bead,
        stage: "draft",
        detail: format!("\"case\":{}", json::string(detail)),
        inputs: format!(
            "{{\"command\":{},\"seed\":0}}",
            json::string(ran.text("inputs_blake3").unwrap())
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

/// Every number of a result with its place. The words of the command and of its sources are left out.
fn numbers(value: &Value, place: &str, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(fields) => {
            for (key, one) in fields.iter().filter(|(key, _)| key != "arguments") {
                numbers(one, &format!("{place}.{key}"), out);
            }
        }
        Value::Array(all) => {
            for (at, one) in all.iter().enumerate() {
                numbers(one, &format!("{place}.{at}"), out);
            }
        }
        Value::Number(text) | Value::Text(text) => {
            let digits = |c: char| c.is_ascii_digit() || "-+./e".contains(c);
            if text.starts_with(|c: char| c == '-' || c.is_ascii_digit())
                && text.chars().all(digits)
            {
                out.push((place.to_owned(), text.clone()));
            }
        }
        Value::Bool(_) | Value::Null => {}
    }
}

fn number(value: &Value, path: &str) -> f64 {
    let text = value
        .at(path)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("{path}"));
    let (over, under) = text.split_once('/').unwrap_or((text, "1"));
    over.parse::<f64>().unwrap() / under.parse::<f64>().unwrap()
}

/// A mass of a result in kg, and the grams of my own calculation.
fn weighs(found: f64, grams: f64, what: &str) {
    assert!(
        (found * 1000.0 - grams).abs() <= 1e-6 * grams,
        "{what}: {found} kg is not {grams} g"
    );
}

#[test]
fn a_filled_draft_gives_the_numbers_of_the_command_by_hand() {
    let dir = scratch("filled");
    let mut lines = Vec::new();
    for (name, coating) in [("soft", Coating::soft(&dir)), ("the plan", Coating::plan())] {
        for history in [false, true] {
            let verb = if history { "recipe-history" } else { "recipe" };
            let text = draft(&["migrate", verb, &coating.file]);
            let film = format!("{:.1} g", coating.film());
            assert!(text.contains(&format!("weighs {film}.")), "{film}: {text}");
            let file = write(&dir, "filled.args", coating.fill(&text));
            let drafted = fchem(&["--args", &file]);
            assert_eq!(drafted.exit, 0, "{name} {verb}: {}", drafted.line);
            let by_hand = ask(&coating.by_hand(history));
            assert_eq!(by_hand.exit, 0, "{name} {verb}: {}", by_hand.line);
            let [found, expected] = [&drafted, &by_hand].map(|ran| {
                let mut all = Vec::new();
                numbers(ran.payload(), "", &mut all);
                all
            });
            assert!(found.len() > 400, "{name} {verb}: {} numbers", found.len());
            assert_eq!(found, expected, "{name} {verb}");

            // The film and the loose parts from my own calculation, in kg: the best cure leaves the least.
            let recipe = if history {
                drafted.payload().at("initial.recipe_inventory").unwrap()
            } else {
                drafted.payload()
            };
            let bins = recipe.at("mobile_inventory.bins").unwrap();
            let bins = bins.as_array().unwrap();
            assert_eq!(bins.len(), 5, "{name} {verb}");
            let film = number(recipe, "physical_binding.film_mass.lo");
            weighs(film, coating.film(), &format!("the film of {name}, {verb}"));
            for (end, bonded) in [("lo", 0.95), ("hi", 0.9)] {
                for (slot, grams) in coating.unbound(bonded) {
                    let id = format!("loose-{slot}");
                    let is_it =
                        |bin: &&Value| bin.at("id").and_then(Value::as_str) == Some(id.as_str());
                    let bin = bins.iter().find(is_it).unwrap_or_else(|| panic!("{id}"));
                    let found = number(bin, &format!("declared_bulk_mass.{end}"));
                    weighs(found, grams, &format!("{name} {id} {end}"));
                }
            }
            log(&drafted, &format!("{name}, {verb}"));
            lines.push(drafted.line);
        }
    }
    assert_valid(&lines);
}

/// What stays in the film needs one line instead of all that the draft writes for a part that moves.
#[test]
fn an_additive_stays_as_the_draft_says_it() {
    let dir = scratch("stays");
    let coating = Coating::soft(&dir);
    let whole = 0.6;
    for (basis, batch) in [(GRAMS, None), (PARTS, Some("40"))] {
        let recipe = write(&dir, "recipe.toml", soft(basis));
        let mut words = vec!["migrate", "recipe-history", &recipe];
        words.extend(batch.iter().flat_map(|&size| ["--batch-g", size]));
        let text = draft(&words);
        let moving = coating.fill(&text);
        let instead = "--immobile-remainder 'slip?' 'your reason'";
        let mut staying: Vec<&str> = moving
            .lines()
            .filter(|line| line.starts_with('#') || !line.contains("'loose-slip?'"))
            .collect();
        if batch.is_none() {
            assert!(text.contains(instead), "{text}");
            let at = staying.iter().position(|line| line.contains(instead));
            staying.insert(at.unwrap() + 1, instead);
        } else {
            // A part of a batch is a long fraction, so the draft has written the line already, for what rounding leaves.
            assert!(text.contains("in the line with --immobile-remainder."));
            let line = "--immobile-remainder 'slip?' 'less than 0.000001 g, from rounding'";
            assert!(staying.contains(&line), "{text}");
        }
        for (what, file, parts) in [
            ("moves", moving.clone(), 5),
            ("stays", staying.join("\n"), 4),
        ] {
            let ran = fchem(&["--args", &write(&dir, "one.args", file)]);
            assert_eq!(ran.exit, 0, "{what}: {}", ran.line);
            let recipe = ran.payload().at("initial.recipe_inventory").unwrap();
            let film = batch.map_or(coating.film(), |size| size.parse().unwrap());
            weighs(number(recipe, "physical_binding.film_mass.lo"), film, what);
            let bins = recipe.at("mobile_inventory.bins").unwrap();
            assert_eq!(bins.as_array().unwrap().len(), parts, "{what}");
            let slip = |bin: &&Value| bin.at("id").and_then(Value::as_str) == Some("loose-slip?");
            if let Some(bin) = bins.as_array().unwrap().iter().find(slip) {
                let share = film / coating.film();
                let found = number(bin, "declared_bulk_mass.lo") * 1000.0;
                let lost = whole * share - found;
                assert!((-1e-12..1e-6).contains(&lost), "{found} g, {lost} g lost");
            }
            log(&ran, &format!("an additive that {what}"));
        }
    }
}

/// The name of a case, the changes of the recipe, what the draft holds, and what it does not hold.
type Case<'a> = (
    &'a str,
    Vec<(&'a str, String)>,
    &'a [&'a str],
    &'a [&'a str],
);

/// What the draft writes for an ingredient follows from the recipe file, and the command answers.
#[test]
fn the_recipe_decides_what_becomes_of_an_ingredient() {
    const ROLE: &str = "name = \"slip?\", role = \"surfactant\"";
    const DOSE: &str = ", amount = \"0.6\"";
    const ACID: &str = ", acid_number = [15, 19], nominal = 17, amount = \"0.6\"";
    const WET: &str = "--water-bin loose-water ? ?";
    const MOVES: &str = "--excluded-bin 'slip?' 'loose-slip?' 0.6 0.6 ? ?";
    const SOLID: &str = "--immobile-remainder 'slip?' 'assumed: a solid that stays where it is'";
    const IDLE: &str = "--exclude 'slip?' 'no reactive groups in the recipe'";
    const REACTS: &str = "--functionality 'slip?' ?";
    const GONE: &str = "--evaporated 'slip?' 'assumed: has evaporated completely'";
    let role = |other: &str| vec![(ROLE, format!("name = \"slip?\", {other}"))];
    let dose = |other: &str| vec![(DOSE, other.to_owned())];
    let index = |value: &str| vec![("value = \"105\"", format!("value = \"{value}\""))];
    let mut counted = dose(ACID);
    counted.push((
        "count_water = true",
        "count_water = true, count_acids = true".to_owned(),
    ));
    let cases: [Case; 14] = [
        (
            "a solvent that stays",
            role("role = \"solvent\", volatile = false"),
            &[MOVES, IDLE, "--film-basis retained-batch"],
            &["--evaporated"],
        ),
        (
            "a carrier that leaves",
            role("role = \"surfactant\", volatile = true"),
            &[
                GONE,
                IDLE,
                "--film-basis dried-batch",
                "Of the batch of 138.5 g, 137.9 g are in the film.",
            ],
            &["loose-slip?"],
        ),
        (
            "a matrix",
            role("role = \"matrix\""),
            &[SOLID, IDLE],
            &["loose-slip?"],
        ),
        (
            "a capsule",
            role("role = \"pcm_capsule\""),
            &[SOLID, IDLE],
            &["loose-slip?"],
        ),
        (
            "an acid that is not counted",
            dose(ACID),
            &[MOVES],
            &[IDLE, REACTS],
        ),
        (
            "an acid that is counted",
            counted,
            &[REACTS, "--network-bin 'slip?' ? 'loose-slip?' ? ?"],
            &[IDLE, MOVES],
        ),
        (
            "an OH number that is zero",
            dose(", oh_number = [0, 2], nominal = 0, amount = \"0.6\""),
            &[MOVES],
            &[IDLE, REACTS],
        ),
        (
            "an OH number that is zero and an acid that is not counted",
            dose(
                ", oh_number = [0, 2], oh_number_nominal = 0, acid_number = [15, 19], acid_number_nominal = 17, amount = \"0.6\"",
            ),
            &[MOVES],
            &[IDLE, REACTS],
        ),
        (
            "nothing of it",
            dose(", amount = \"0\""),
            &[WET],
            &["slip?"],
        ),
        (
            "no water",
            vec![("amount = \"0.06\"", "amount = \"0\"".to_owned())],
            &[MOVES],
            &["loose-water", "--water-network"],
        ),
        (
            "another ingredient called water",
            vec![
                ("name = \"water\"", "name = \"moisture\"".to_owned()),
                ("name = \"slip?\"", "name = \"water\"".to_owned()),
            ],
            &[
                "--water-bin loose-moisture ? ?",
                "--excluded-bin water loose-water 0.6 0.6 ? ?",
            ],
            &["slip?"],
        ),
        (
            "too little isocyanate",
            index("80"),
            &[
                "has an index of 80.",
                "multiply it by 0.8 ",
                "not enough for more than 0.8.",
            ],
            &["index of 100", "A result above 1"],
        ),
        (
            "too few grams of isocyanate",
            vec![("amount = \"from_index\"", "amount = \"25.3\"".to_owned())],
            &["not enough for more than 0.86099."],
            &["A result above 1"],
        ),
        (
            "an index of 100",
            index("100"),
            &["index of 100, so it is the same for the NCO groups."],
            &["multiply it by", "not enough"],
        ),
    ];
    let dir = scratch("decides");
    let mut lines = Vec::new();
    for (name, changes, held, not_held) in cases {
        let mut recipe = soft(GRAMS);
        for (old, new) in &changes {
            assert_eq!(recipe.matches(old).count(), 1, "{name}: {old}");
            recipe = recipe.replace(old, new);
        }
        let recipe = write(&dir, "recipe.toml", recipe);
        for verb in ["recipe", "recipe-history"] {
            let text = draft(&["migrate", verb, &recipe]);
            for part in held {
                assert!(text.contains(part), "{name}: {part} is not in {text}");
            }
            for part in not_held {
                assert!(!text.contains(part), "{name}: {part} is in {text}");
            }
            // Where the draft names a limit, that number itself is answered.
            let most = text.split_once("not enough for more than ");
            let most = most.map_or("0.75", |(_, rest)| rest.split_once(".\n").unwrap().0);
            let full = fill(&text, |option, _| {
                let d = || D[0].to_owned();
                match option {
                    "--conversion" => vec!["0.7".to_owned(), most.to_owned()],
                    "--functionality" => vec!["2".to_owned()],
                    "--network-bin" => vec!["2".to_owned(), d(), d()],
                    "--water-bin" | "--excluded-bin" => vec![d(), d()],
                    _ => vec![d()],
                }
            });
            let ran = fchem(&["--args", &write(&dir, "full.args", full)]);
            assert_eq!(ran.exit, 0, "{name}, {verb}: {}", ran.line);
            log(&ran, &format!("{name}, {verb}"));
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

/// What a draft says about an average number of groups, done word by word: 30 % of the molecules have two groups, and the
/// others three.
#[test]
fn an_average_number_of_groups_goes_in_as_the_draft_says() {
    const KINDS: [&str; 2] = ["2", "3"];
    let dir = scratch("average");
    let recipe = write(&dir, "soft.toml", soft(GRAMS));
    let mut lines = Vec::new();
    for verb in ["recipe", "recipe-history"] {
        let mut out: Vec<String> = Vec::new();
        // The lines of one kind stay together.
        let mut twice: Vec<String> = Vec::new();
        let text = draft(&["migrate", verb, &recipe]);
        for line in text.lines().chain([""]) {
            if !line.starts_with('#') && line.contains("loose-branched") {
                twice.push(line.to_owned());
                continue;
            }
            for kind in KINDS {
                let own = format!("loose-branched-{kind}");
                let groups = format!("--network-bin branched {kind}");
                out.extend(twice.iter().map(|line| {
                    line.replace("loose-branched", &own)
                        .replace("--network-bin branched ?", &groups)
                }));
            }
            twice.clear();
            if line.starts_with("--functionality branched ") {
                let kinds = "2 0.3 6/27 3 0.7 21/27";
                out.push(format!(
                    "--functionality-mixture branched 2 'made up' {kinds}"
                ));
            } else {
                out.push(line.to_owned());
            }
        }
        let full = fill(&out.join("\n"), |option, line| {
            let d = || D[0].to_owned();
            let open = line.split(' ').filter(|&word| word == "?").count();
            match option {
                "--conversion" => vec!["0.9".to_owned(), "0.95".to_owned()],
                "--functionality" => vec!["2".to_owned()],
                "--network-bin" if open == 3 => vec!["2".to_owned(), d(), d()],
                "--network-bin" | "--water-bin" | "--excluded-bin" => vec![d(), d()],
                _ => vec![d()],
            }
        });
        let ran = fchem(&["--args", &write(&dir, "average.args", full)]);
        assert_eq!(ran.exit, 0, "{verb}: {}", ran.line);
        for kind in KINDS {
            assert!(
                ran.line.contains(&format!("\"loose-branched-{kind}\"")),
                "{verb} {kind}"
            );
        }
        log(&ran, &format!("an average, {verb}"));
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// The bare `?` of a file: their lines, and the option that each belongs to.
fn open(text: &str) -> Vec<(usize, &str, usize)> {
    let mut out = Vec::new();
    let mut option = "";
    for (at, line) in text.lines().enumerate() {
        // The words of an option can go on in the next lines.
        if line.starts_with("--") {
            option = line.split(' ').next().unwrap();
        }
        let count = line.split(' ').filter(|&word| word == "?").count();
        if !line.starts_with('#') && count > 0 {
            out.push((at + 1, option, count));
        }
    }
    out
}

#[test]
fn an_open_draft_names_every_place_that_is_left() {
    let dir = scratch("open");
    let coating = Coating::soft(&dir);
    let mut lines = Vec::new();
    for (verb, expected) in [("recipe", 21), ("recipe-history", 37)] {
        let text = draft(&["migrate", verb, &coating.file]);
        let full = coating.fill(&text);
        // All of them, and then all but the last one.
        let last = text.rfind(" ?\n").unwrap();
        let line = text[..last].lines().count();
        let mut nearly: Vec<&str> = full.lines().collect();
        nearly[line - 1] = text.lines().nth(line - 1).unwrap();
        let nearly = nearly.join("\n");
        for (text, count) in [(&text, expected), (&nearly, 1)] {
            let places = open(text);
            assert_eq!(places.iter().map(|one| one.2).sum::<usize>(), count);
            let named: Vec<String> = places
                .iter()
                .map(|(line, option, count)| match count {
                    1 => format!("line {line} {option}"),
                    _ => format!("line {line} {option} ({count})"),
                })
                .collect();
            let file = write(&dir, "open.args", text);
            let ran = fchem(&["--args", &file]);
            assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
            let plural = if count == 1 { "place" } else { "places" };
            assert_eq!(
                ran.text("refusal.what").unwrap(),
                format!(
                    "{file} still has {count} open {plural}: {}",
                    named.join(", ")
                )
            );
            log(&ran, &format!("{count} open in {verb}"));
            lines.push(ran.line);
        }
    }
    // Between quotes it is a word, and so it is in a longer one.
    let file = write(&dir, "word.args", "formula parse '?'\n");
    let ran = fchem(&["--args", &file]);
    let said = ran.text("refusal.what").unwrap();
    assert!(!said.contains("open place"), "{said}");
    assert_ne!(ran.exit, 0);
    lines.push(ran.line);
    assert_valid(&lines);
}

#[test]
fn a_recipe_without_a_draft_is_refused_with_the_way_on() {
    let dir = scratch("refused");
    let parts = write(&dir, "parts.toml", soft(PARTS));
    let good = write(&dir, "good.toml", soft(GRAMS));
    let dry: Vec<String> = soft(GRAMS)
        .lines()
        .filter(|line| !line.contains("role = \"water\""))
        .map(str::to_owned)
        .collect();
    let dry = write(&dir, "dry.toml", dry.join("\n"));
    let bytes = write(&dir, "bytes.toml", [0xff, 0xfe]);
    let missing = dir.join("missing.toml").to_str().unwrap().to_owned();
    let receipt = dir.join("receipt.json").to_str().unwrap().to_owned();
    let broken = soft(GRAMS).replace("name = \"branched\"", "name = \"bran\\nched\"");
    let broken = write(&dir, "broken.toml", broken);
    let cases: [(&[&str], &str, &str); 15] = [
        (
            &["migrate", "recipe", &broken],
            "\"bran\\nched\" holds a line break",
            "Rename",
        ),
        (&[], "needs a command and a recipe", "Usage: fchem draft"),
        (
            &["migrate"],
            "no draft for `fchem migrate`",
            "recipe-history",
        ),
        (
            &["meso", "touch", &good],
            "no draft for `fchem meso touch`",
            "migrate recipe, migrate recipe-history, meso foam or meso foam-coupled-recharge",
        ),
        (&["migrate", "recipe"], "needs a recipe file", "RECIPE"),
        (
            &["migrate", "recipe", &good, &parts],
            "takes one recipe",
            "RECIPE",
        ),
        (
            &["migrate", "recipe", &good, "--time-s", "9"],
            "--time-s",
            "[--batch-g GRAMS]",
        ),
        (
            &["migrate", "recipe", &good, "--batch-g"],
            "missing after --batch-g",
            "--batch-g GRAMS",
        ),
        (
            &["migrate", "recipe", &parts],
            "gives parts and not grams",
            "Add --batch-g GRAMS",
        ),
        (
            &["migrate", "recipe", &good, "--batch-g", "99"],
            "requests 99 g",
            "--batch-g",
        ),
        (
            &["migrate", "recipe", &parts, "--batch-g", "0"],
            "a number above zero",
            "--batch-g",
        ),
        (&["migrate", "recipe", &dry], "no water slot", "water slot"),
        (&["migrate", "recipe", &bytes], "not UTF-8", "UTF-8"),
        (&["migrate", "recipe", &missing], "missing.toml", "path"),
        (
            &["migrate", "recipe", &good, "--out-receipt", &receipt],
            "no result",
            "write > FILE",
        ),
    ];
    let mut lines = Vec::new();
    for (words, what, fix) in cases {
        let ran = fchem(&[&["draft"], words].concat());
        assert!([1, 2].contains(&ran.exit), "{words:?}: {}", ran.line);
        assert_eq!(ran.payload(), &Value::Null, "{words:?}");
        let said = ran.text("refusal.what").unwrap();
        assert!(said.contains(what), "{words:?}: {said}");
        let said = ran.text("refusal.fix").unwrap();
        assert!(said.contains(fix), "{words:?}: {said}");
        assert!(!said.contains("batch_mass_g"), "{words:?}: {said}");
        // With `> FILE` the refusal stands in the file, and `--args` shows it.
        let file = write(&dir, "refused.args", &ran.line);
        let again = fchem(&["--args", &file]);
        assert_eq!((again.exit, again.code()), (1, USAGE), "{}", again.line);
        let whole = format!(
            "{file} holds no command but a refusal: {}",
            ran.text("refusal.what").unwrap()
        );
        assert_eq!(again.text("refusal.what"), Some(whole.as_str()));
        assert_eq!(again.text("refusal.fix"), ran.text("refusal.fix"));
        log(&ran, &format!("refused: {what}"));
        lines.extend([ran.line, again.line]);
    }
    assert!(!Path::new(&receipt).exists());
    assert_valid(&lines);
    for words in [&["--help"][..], &["migrate", "recipe", "--help"]] {
        let help = draft(words);
        assert!(help.starts_with("fchem draft migrate recipe RECIPE"));
        assert!(help.contains("--batch-g GRAMS"), "{help}");
        assert!(help.contains("\nfchem draft meso foam RECIPE"), "{help}");
    }
}

/// Without a draft, the first refusal is one of about forty. It shows the way to all of the options at once.
#[test]
fn a_command_without_its_options_names_the_draft() {
    let dir = scratch("named");
    let coating = Coating::soft(&dir);
    let mut lines = Vec::new();
    for (verb, history) in [("recipe", false), ("recipe-history", true)] {
        let way = format!("`fchem draft migrate {verb} RECIPE`");
        let start = ["migrate", verb, "--bound-pu", "--recipe", &coating.file];
        let whole = coating.by_hand(history);
        let without = |option: &str, count: usize| {
            let at = whole.iter().position(|word| word == option).unwrap();
            let mut words = whole.clone();
            words.drain(at..=at + count);
            words
        };
        let mut asked = vec![
            fchem(&start),
            ask(&without("--film-basis", 2)),
            ask(&without("--functionality", 3)),
            ask(&without("--exclude", 2)),
        ];
        for ran in &asked {
            assert_ne!(ran.exit, 0, "{verb}: {}", ran.line);
            let fix = ran.text("refusal.fix").unwrap();
            assert!(fix.contains(&way), "{verb}: {}", ran.line);
            assert!(!fix.contains(";."), "{fix}");
        }
        // A wrong number is a fault of its own, and a new draft would not help.
        let mut wrong = whole.clone();
        let at = wrong
            .iter()
            .position(|word| word == "--conversion")
            .unwrap();
        wrong[at + 1] = "1.5".to_owned();
        wrong[at + 2] = "1.5".to_owned();
        let ran = ask(&wrong);
        assert_ne!(ran.exit, 0);
        assert!(!ran.text("refusal.fix").unwrap().contains(&way));
        asked.push(ran);
        for ran in asked {
            log(&ran, verb);
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

#[test]
fn a_draft_keeps_the_named_recipe_when_run_from_the_same_directory() {
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("draft-path-{}", std::process::id()));
    let mut results = Vec::new();
    for (verb, recipe) in [
        (["migrate", "recipe"], soft(GRAMS)),
        (["meso", "foam"], foam::pad()),
    ] {
        let refused = fchem(&["draft", verb[0], verb[1], "bad\npath.toml"]);
        assert_eq!((refused.exit, refused.code()), (1, USAGE));
        assert!(refused.text("refusal.what").unwrap().contains("line break"));
        results.push(refused.line);

        let dir = root.join(verb[1]);
        std::fs::create_dir_all(&dir).unwrap();
        let run = |args: &[&str]| {
            // No input is piped. Reading "-" as stdin would give the command an empty recipe.
            let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
                .current_dir(&dir)
                .args(args)
                .output()
                .unwrap();
            let text = String::from_utf8(out.stdout).unwrap();
            assert!(out.status.success(), "{args:?}: {text}");
            text
        };
        let coating = (verb[0] == "migrate").then(|| Coating::soft(&dir));
        let unusual = if cfg!(windows) { "A B" } else { "?" };
        let suffix = if coating.is_none() {
            " --batch-g 900"
        } else {
            ""
        };
        for (index, name) in [
            "-",
            "Mia's #1.toml",
            unusual,
            "=recipe.toml",
            "name=recipe.toml",
        ]
        .into_iter()
        .enumerate()
        {
            write(&dir, name, &recipe);
            let mut args = vec!["draft", verb[0], verb[1], name];
            if coating.is_none() {
                args.extend(["--batch-g", "900"]);
            }
            let text = run(&args);
            if matches!(name, "=recipe.toml" | "name=recipe.toml") {
                let shown = if name.starts_with('=') {
                    "'=recipe.toml'"
                } else {
                    name
                };
                let head = format!(
                    "# This is the text of: fchem draft {} {} {shown}{suffix}\n",
                    verb[0], verb[1]
                );
                assert!(text.contains(&head), "{name:?}: {text}");
                assert!(
                    text.contains(&format!("\n--recipe {shown}\n")),
                    "{name:?}: {text}"
                );
            }
            let completed = match &coating {
                Some(example) => example.fill(&text),
                None => foam::fill(&text, None),
            };
            let file = format!("{index}.args");
            write(&dir, &file, completed);
            let out = run(&["--args", &file, "--format", "json"]);
            let reply = Value::parse(out.trim_end()).unwrap();
            let argv = reply
                .at("replay_handle.argv")
                .and_then(Value::as_array)
                .unwrap();
            let expected = if name == "-" { "./-" } else { name };
            assert!(
                argv.windows(2).any(|pair| {
                    pair[0].as_str() == Some("--recipe") && pair[1].as_str() == Some(expected)
                }),
                "{name:?}: {argv:?}"
            );
            results.push(out);
        }
    }
    assert_eq!(results.len(), 12);
    assert_valid(&results);
}

#[test]
fn draft_refuses_reserved_and_control_slot_or_core_values_and_keeps_prefix_names() {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("draft-words-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let core_smiles = "core = { smiles = \"CCCCCCCCCCCCCCCCCC\" }";
    let grade = |supplier: &str, grade: &str, rev: &str| {
        format!(
            "core = {{ supplier = \"{supplier}\", grade = \"{grade}\", spec = \"blake3:0cf8316dfd439527d814d912faf6d612ceb7ea522d12b9eb7864fb21b5cee519\", spec_revision = \"{rev}\", tier = \"T-OPEN\" }}"
        )
    };
    let mut lines = Vec::new();
    for bad in ["--", "--args", "--quiet", "--schema", "--recipe"] {
        let body = soft(GRAMS).replace("name = \"slip?\"", &format!("name = \"{bad}\""));
        let file = write(&dir, "bad-slot.toml", body);
        let ran = fchem(&["draft", "migrate", "recipe", &file]);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{bad}: {}", ran.line);
        assert!(
            ran.text("refusal.what")
                .unwrap()
                .contains("reserved fchem flag")
        );
        lines.push(ran.line);
    }
    for (verb, sup, grd, rev, expected) in [
        ("foam", "Acme\\nCo", "W", "r1", "line break"),
        ("foam", "Co", "--quiet", "r1", "reserved fchem flag"),
        ("foam", "Co", "--recipe", "r1", "reserved fchem flag"),
        ("foam", "Co", "W", "r\\n1", "line break"),
        (
            "foam-coupled-recharge",
            "Co",
            "--weighed-article",
            "r1",
            "reserved fchem flag",
        ),
    ] {
        let body = foam::pad().replace(core_smiles, &grade(sup, grd, rev));
        let file = write(&dir, "bad-core.toml", body);
        let ran = fchem(&["draft", "meso", verb, &file, "--batch-g", "900"]);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, USAGE),
            "{verb} {sup}/{grd}/{rev}: {}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(expected), "{verb}: {what}");
        if expected == "line break" {
            assert!(!what.contains("reserved fchem flag"), "{verb}: {what}");
        }
        lines.push(ran.line);
    }
    // `--weighed-article` is a file flag only for `foam-coupled-recharge`, not for `meso foam`.
    let ok = foam::pad()
        .replace("name = \"silicone\"", "name = \"--weighed-article\"")
        .replace(core_smiles, &grade("--quiet-x", "--weighed-article", "r1"));
    let ok_file = write(&dir, "ok.toml", ok);
    let refused_night = fchem(&[
        "draft",
        "meso",
        "foam-coupled-recharge",
        &ok_file,
        "--batch-g",
        "900",
    ]);
    assert_eq!(
        (refused_night.exit, refused_night.code()),
        (1, USAGE),
        "{}",
        refused_night.line
    );
    assert!(
        refused_night
            .text("refusal.what")
            .unwrap()
            .contains("reserved fchem flag")
    );
    lines.push(refused_night.line);

    let text = draft(&["meso", "foam", &ok_file, "--batch-g", "900"]);
    let ran = fchem(&["--args", &write(&dir, "ok.args", foam::fill(&text, None))]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    lines.push(ran.line);
    assert_valid(&lines);
}

#[test]
fn malformed_batch_g_wins_before_missing_recipe() {
    let missing_path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "fchem-draft-never-created-{}.toml",
        std::process::id()
    ));
    assert!(!missing_path.exists(), "{}", missing_path.display());
    let missing = missing_path.to_str().unwrap();

    let usage_fix = "Usage: fchem draft COMMAND RECIPE [--batch-g GRAMS], where COMMAND is migrate recipe, migrate recipe-history, meso foam or meso foam-coupled-recharge";
    let size_fix = "Write the size of the batch in grams, without a unit, such as `--batch-g 500`.";
    let cases: [(&[&str], &str, &str); 4] = [
        (
            &["draft", "migrate", "recipe", missing, "--batch-g"],
            "a value is missing after --batch-g",
            usage_fix,
        ),
        (
            &["draft", "meso", "foam", missing, "--batch-g", "bad"],
            "--batch-g needs a number above zero, not \"bad\"",
            size_fix,
        ),
        (
            &["draft", "meso", "foam", missing, "--batch-g", "0"],
            "--batch-g needs a number above zero, not \"0\"",
            size_fix,
        ),
        (
            &[
                "draft",
                "migrate",
                "recipe",
                missing,
                "--batch-g",
                "100",
                "--batch-g",
                "200",
            ],
            "--batch-g stands twice, or fchem draft does not take it",
            usage_fix,
        ),
    ];
    let mut lines = Vec::new();
    for (args, what, fix) in cases {
        let ran = fchem(args);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{args:?}: {}", ran.line);
        assert_eq!(ran.payload(), &Value::Null, "{args:?}: {}", ran.line);
        assert_eq!(
            ran.text("refusal.what"),
            Some(what),
            "{args:?}: {}",
            ran.line
        );
        assert_eq!(ran.text("refusal.fix"), Some(fix), "{args:?}: {}", ran.line);
        lines.push(ran.line);
    }

    // Control: a valid --batch-g reaches the missing recipe path and reports the unread file.
    let control = fchem(&["draft", "meso", "foam", missing, "--batch-g", "900"]);
    assert_eq!(
        (control.exit, control.code()),
        (1, USAGE),
        "{}",
        control.line
    );
    assert_eq!(control.payload(), &Value::Null, "{}", control.line);
    let what = control.text("refusal.what").unwrap();
    let unread = format!("cannot read {missing}: ");
    assert!(what.starts_with(&unread), "{what}");
    assert_eq!(
        control.text("refusal.fix"),
        Some("Check the path."),
        "{}",
        control.line
    );
    lines.push(control.line);
    assert_valid(&lines);
}
