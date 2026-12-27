//! `fchem draft meso foam` and `fchem draft meso foam-coupled-recharge`: filled in, they give the numbers of the command that
//! was written by hand, and those of a calculation from the recipe alone.

use fchem_cli::json::Value;

use super::{Ran, USAGE, ask, assert_valid, draft, fchem, log_for, numbers, open, scratch, write};

const PLAN: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
const RISEN: [&str; 2] = ["meso", "foam"];
const NIGHT: [&str; 2] = ["meso", "foam-coupled-recharge"];
const BATCH: f64 = 900.0;
const HEATED: &str = "efefefefefefefefefefefefefefefefefefefefefefefefefefefefefefefef";
const COOLED: &str = "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd";
/// The night: watts per kelvin, the rate per second at 296 K, and the kelvin for a factor of e.
const WATTS: f64 = 0.8;
const RATE: f64 = 0.00005;
const THETA: f64 = 4.0;
const CORE: &str = "core = { smiles = \"CCCCCCCCCCCCCCCCCC\" }";
const SHARE: &str = "core_mass_fraction = [0.82, 0.88]\ncore_mass_fraction_nominal = 0.85";
const STEPS: &str =
    "ops = [\"premix polyol+water\", \"add MDI\", \"free-rise\", \"cure 24 h 296 K\"]";
const BEADS: &str =
    "  { name = \"wax beads\", role = \"pcm_capsule\", subassembly = \"wax\", amount = \"20\" },\n";

/// A viscoelastic foam with capsules. The names are awkward for a shell. ALL VALUES MADE UP.
pub(super) fn pad() -> String {
    let spec = "spec = \"blake3:0cf8316dfd439527d814d912faf6d612ceb7ea522d12b9eb7864fb21b5cee519\", spec_revision = \"made-up\", tier = \"T-OPEN\"";
    format!(
        r#"schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = {{ pphp = ["visco", "Mia's polyol"] }}
conversions = "PU-CONV-1"
target_index = {{ value = "88", count_water = true }}
slot = [
  {{ name = "visco", role = "polyol", grade = "MADE-UP-VISCO", {spec}, oh_number = [225, 245], nominal = 235, amount = "60" }},
  {{ name = "Mia's polyol", role = "polyol", grade = "MADE-UP-SOFT", {spec}, oh_number = [33, 37], nominal = 35, amount = "40" }},
  {{ name = "water", role = "water", amount = "1.6" }},
  {{ name = "silicone", role = "surfactant", grade = "MADE-UP-SILICONE", {spec}, amount = "0.8" }},
  {{ name = "amine & tin", role = "catalyst", grade = "MADE-UP-CATALYST", {spec}, amount = "0.3" }},
{BEADS}  {{ name = "MDI", role = "isocyanate", grade = "MADE-UP-MDI", {spec}, nco_pct = [31, 32], nominal = 31.5, amount = "from_index" }},
]
[subassembly.wax]
{CORE}
shell = {{ grade = "MADE-UP-SHELL", {spec} }}
{SHARE}
[route]
{STEPS}
"#
    )
}

/// A recipe, and what its maker knows about it. Amounts in parts, with the lowest, nominal and highest value of a data sheet.
struct Foam {
    file: String,
    polyols: [(f64, [f64; 3]); 2],
    /// Equivalents of groups in an amine.
    amine: f64,
    water: f64,
    others: f64,
    capsules: f64,
    core: [f64; 3],
    nco: [f64; 3],
    index: f64,
    /// The slot of the capsules, and all that has no reactive groups.
    slot: &'static str,
    idle: [&'static str; 3],
    /// The step in which it rises, counted from 0.
    rises: &'static str,
    /// The grams of CO₂ that the draft names, and the ones it takes.
    co2: [&'static str; 3],
}

impl Foam {
    fn pad(file: String) -> Self {
        Self {
            file,
            polyols: [(60.0, [225.0, 235.0, 245.0]), (40.0, [33.0, 35.0, 37.0])],
            amine: 0.0,
            water: 1.6,
            others: 1.1,
            capsules: 20.0,
            core: [0.82, 0.85, 0.88],
            nco: [31.0, 31.5, 32.0],
            index: 0.88,
            slot: "wax beads",
            idle: ["silicone", "amine & tin", "wax beads"],
            rises: "2",
            co2: ["11.79", "19.98", "15.885"],
        }
    }

    /// The foam of the plan (§31.6).
    fn plan() -> Self {
        Self {
            file: PLAN.to_owned(),
            polyols: [(70.0, [54.0, 56.0, 58.0]), (30.0, [160.0, 170.0, 180.0])],
            amine: 0.5 / (105.14 / 3.0),
            water: 1.8,
            others: 0.5 + 1.0 + 0.3,
            capsules: 15.0,
            core: [0.8, 0.85, 0.9],
            nco: [30.5, 31.0, 31.5],
            index: 0.9,
            slot: "mpcm",
            idle: ["surfactant", "catalysts", "mpcm"],
            rises: "3",
            co2: ["17.97", "24.08", "21.025"],
        }
    }

    /// Grams of capsules, and the least and the most CO₂ in g: water gets the NCO groups that the others leave, or all it wants.
    fn made(&self) -> (f64, [f64; 2]) {
        let groups = |at: usize| {
            let of_polyols = self.polyols.iter().map(|one| one.0 * one.1[at] / 56105.0);
            of_polyols.sum::<f64>() + self.amine
        };
        let water = self.water / 18.015;
        let dose = self.index * (groups(1) + 2.0 * water) * 4201.7 / self.nco[1];
        let polyols: f64 = self.polyols.iter().map(|one| one.0).sum();
        let scale = BATCH / (polyols + self.water + self.others + self.capsules + dose);
        let most = |groups: f64| 44.009 * scale * (groups / 2.0).clamp(0.0, water);
        let nco = |at: usize| dose * self.nco[at] / 4201.7;
        (
            self.capsules * scale,
            [most(nco(0) - groups(2)), most(nco(2))],
        )
    }

    /// The command as its maker would write it, with other words for the sources and in another order than the draft.
    fn by_hand(&self, verb: [&str; 2]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut say = |words: &[&str]| out.extend(words.iter().map(|&word| word.to_owned()));
        say(&verb);
        let (wax, guess) = ("CCCCCCCCCCCCCCCCCC", ["illustrative", "guess"]);
        let twice = |flag: &'static str, value: &'static str| [flag, value, value];
        if verb == NIGHT {
            say(&["--growth", "instantaneous", "--stage", "night", "28800"]);
            say(&["28800", "illustrative", "clock", "295", "295"]);
            say(&["illustrative", "thermometer", "0.8", "0.8"]);
            say(&["illustrative", "blanket", "--controls", "60"]);
            say(&["0.000001", "0.000001", "0.000001", "0.000001", "1000000"]);
            say(&["--physical-point", self.co2[2], "0.85", "190", "1.5", "one"]);
            say(&["--population-binding", self.slot, &self.capsule(), "1"]);
            say(&["all of it", "the same each time"]);
            say(&["--crystallization-dsc", "J/g-core", "180", "200", "scan"]);
            say(&["none", COOLED, "T-QUARANTINE", "crystallization", "5"]);
            say(&["3", "after heating", "molecule", wax]);
            say(&["--crystallization-transfer", "it holds"]);
            say(&twice("--melting-onset-k", "300"));
            say(&guess);
            say(&twice("--initial-temperature-k", "296"));
            say(&guess);
            say(&["--temperature-domain", "288", "299"]);
            say(&["--specific-sensible-capacity", "1.4", "1.6"]);
            say(&guess);
            say(&["--sensible-capacity-assumption", "constant"]);
            say(&["--melting-share", "capsules", "1"]);
            say(&["--initial-state", "fully-remelted"]);
            say(&["--energy-allocation", "one kind"]);
            say(&twice("--relaxation-ratio", "0.05"));
            say(&guess);
            say(&["--relaxation-limit", "0.1", "--thermal-assumption", "even"]);
            say(&["--class", "capsules", "1", "0.000005", "0.000005"]);
            say(&["illustrative", "microscope", "intact"]);
            say(&["--hazard", "capsules", "0.000005", "296", "296"]);
            say(&["illustrative", "bath", "4", "4", "illustrative", "fit"]);
            say(&["288", "299", "0.000005", "0.000005", "exponential"]);
            for (flag, value) in [
                ("--nucleant-rate", "0"),
                ("--surface-rate", "0"),
                ("--volume-rate", "0.00005"),
            ] {
                say(&[flag, "capsules", value, value]);
                say(&guess);
            }
            say(&["--foam"]);
        }
        say(&["--core-dsc", "J/g-core", "190", "210", "scan", "none"]);
        say(&[HEATED, "T-QUARANTINE", "melting", "10", "2"]);
        say(&["after cooling", "molecule", wax]);
        say(&["--whole-batch-at-foam", self.rises, "all of it"]);
        say(&twice("--retained-co2-fraction", "0"));
        say(&["illustrative", "aired", "--loss-model", "co2-only"]);
        say(&["--water-reaction", "exhaust-limiting-reagent"]);
        say(&["--bound-pu", "--recipe", &self.file, "--batch-g", "900"]);
        say(&twice("--residual-water-g", "0"));
        say(&["illustrative", "dry"]);
        for name in self.idle.iter().rev() {
            say(&["--exclude", name, "no groups"]);
        }
        out
    }

    /// The id of the capsules, as another command gives it.
    fn capsule(&self) -> String {
        let ran = fchem(&["formulate", "recipe", &self.file, "--batch-g", "900"]);
        let slots = ran.payload().at("slots").and_then(Value::as_array);
        let slot = slots
            .unwrap()
            .iter()
            .find(|slot| slot.to_json().contains(&format!("\"{}\"", self.slot)))
            .unwrap()
            .to_json();
        let start = slot.find("fchem:ingredient:").unwrap();
        slot[start..].split('"').next().unwrap().to_owned()
    }
}

/// What the comments of a draft ask for, in the order of its open places.
fn asked(option: &str) -> Vec<&'static str> {
    match option {
        "--core-dsc" => vec!["190", "210", HEATED, "10", "2"],
        "--crystallization-dsc" => vec!["180", "200", COOLED, "5", "3"],
        "--specific-sensible-capacity" => vec!["1.4", "1.6"],
        "--physical-point" => vec!["190", "1.5"],
        "--initial-temperature-k" => vec!["296", "296"],
        "--melting-onset-k" => vec!["300", "300"],
        "--temperature-domain" => vec!["288", "299"],
        "--relaxation-ratio" => vec!["0.05", "0.05"],
        "--volume-rate" => vec!["0.00005", "0.00005"],
        "--hazard" => vec!["296", "296", "4", "4", "288", "299"],
        "--stage" => vec!["295", "295", "0.8", "0.8"],
        _ => Vec::new(),
    }
}

/// Write a number in the place of each `?`. `first` is what the recipe leaves open in --physical-point.
pub(super) fn fill(draft: &str, first: Option<&'static str>) -> String {
    let mut out = String::new();
    let (mut option, mut values) = ("", Vec::new().into_iter());
    for line in draft.lines() {
        if line.starts_with('#') {
            out += line;
        } else {
            if line.starts_with("--") {
                assert_eq!(values.next(), None, "{option} has fewer open places");
                option = line.split(' ').next().unwrap();
                let mut all = asked(option);
                if option == "--physical-point" {
                    all.splice(0..0, first);
                }
                values = all.into_iter();
            }
            let words = line.split(' ').map(|word| match word {
                "?" => values.next().unwrap_or_else(|| panic!("{option}: {line}")),
                _ => word,
            });
            out += &words.collect::<Vec<_>>().join(" ");
        }
        out.push('\n');
    }
    assert_eq!(values.next(), None, "{option} has fewer open places");
    out
}

fn of_recipe(verb: [&str; 2], file: &str, grams: &str) -> String {
    draft(&[verb[0], verb[1], file, "--batch-g", grams])
}

fn log(ran: &Ran, detail: &str) {
    log_for("fc-bd-001-umicb", ran, detail);
}

/// A number of a result, which stands as a fraction in quotes or as a decimal.
fn number(value: &Value, path: &str) -> f64 {
    let text = match value.at(path) {
        Some(Value::Text(text) | Value::Number(text)) => text,
        other => panic!("{path}: {other:?}"),
    };
    let (over, under) = text.split_once('/').unwrap_or((text, "1"));
    over.parse::<f64>().unwrap() / under.parse::<f64>().unwrap()
}

fn is(found: f64, expected: f64, within: f64, what: &str) {
    assert!(
        (found - expected).abs() <= within * expected.abs(),
        "{what}: {found} is not {expected}"
    );
}

/// The share of the core that has solidified after eight hours, and the temperature then: the heat of the capsules warms the
/// foam, the room at 295 K cools it, and the rate falls by a factor of e for each THETA kelvin.
fn morning(heat_j: f64, joules_per_kelvin: f64) -> (f64, f64) {
    let slope = |(warmth, left): (f64, f64)| {
        let gone = RATE * (-(warmth - 296.0) / THETA).exp() * left;
        (
            (heat_j * gone - WATTS * (warmth - 295.0)) / joules_per_kelvin,
            -gone,
        )
    };
    let step = 4.0;
    let mut now = (296.0, 1.0);
    for _ in 0..7200 {
        let on = |by: f64, along: (f64, f64)| (now.0 + by * along.0, now.1 + by * along.1);
        let first = slope(now);
        let second = slope(on(step / 2.0, first));
        let third = slope(on(step / 2.0, second));
        let last = slope(on(step, third));
        let mean = |at: fn((f64, f64)) -> f64| {
            (at(first) + 2.0 * at(second) + 2.0 * at(third) + at(last)) / 6.0
        };
        now = on(step, (mean(|one| one.0), mean(|one| one.1)));
    }
    (1.0 - now.1, now.0)
}

#[test]
fn a_filled_foam_draft_gives_the_numbers_of_the_command_by_hand() {
    let dir = scratch("foam-filled");
    let mut lines = Vec::new();
    for foam in [Foam::pad(write(&dir, "pad.toml", pad())), Foam::plan()] {
        let (capsules, co2) = foam.made();
        let [least, most, middle] = foam.co2.map(|text| text.parse::<f64>().unwrap());
        // The ends in the draft lie in the range and close to its ends.
        assert!(co2[0] <= least && most <= co2[1], "{co2:?}");
        assert!(most - least >= 0.99 * (co2[1] - co2[0]), "{co2:?}");
        is(middle, f64::midpoint(least, most), 1e-9, "the middle");
        for verb in [RISEN, NIGHT] {
            let case = format!("{} {}", verb[1], foam.slot);
            let text = of_recipe(verb, &foam.file, "900");
            assert!(
                text.contains(&format!("{} to {} g of CO₂", foam.co2[0], foam.co2[1])),
                "{case}: {text}"
            );
            // The places of a scan are explained once.
            assert_eq!(text.matches("`b3sum FILE`").count(), 1, "{case}: {text}");
            let file = write(&dir, "filled.args", fill(&text, None));
            let drafted = fchem(&["--args", &file]);
            assert_eq!(drafted.exit, 0, "{case}: {}", drafted.line);
            let by_hand = ask(&foam.by_hand(verb));
            assert_eq!(by_hand.exit, 0, "{case}: {}", by_hand.line);
            let [found, expected] = [&drafted, &by_hand].map(|ran| {
                let mut all = Vec::new();
                numbers(ran.payload(), "", &mut all);
                all
            });
            assert!(found.len() > 100, "{case}: {} numbers", found.len());
            assert_eq!(found, expected, "{case}");

            // From the recipe alone: the foam, the CO₂ and the heat of the capsules.
            let all = drafted.payload();
            if verb == RISEN {
                let mass = "composition.marginals.final_mass";
                for (end, gone, share, joules) in [
                    ("lo", 1, foam.core[0], 190.0),
                    ("hi", 0, foam.core[2], 210.0),
                ] {
                    let place = format!("gas.escaped_co2.{end}");
                    is(number(all, &place), co2[1 - gone], 1e-9, &case);
                    let place = format!("{mass}.{end}");
                    is(number(all, &place), BATCH - co2[gone], 1e-9, &case);
                    let place = format!("latent_budget.total_batch.{end}");
                    is(number(all, &place), capsules * share * joules, 1e-9, &case);
                }
            } else {
                let core = capsules * foam.core[1];
                let (solid, warmth) = morning(core * 190.0, (BATCH - middle) * 1.5);
                assert!((0.7..0.9).contains(&solid), "{case}: {solid}");
                let stage = "coupled.stages.0";
                let place = format!("{stage}.crystallized_energy_fraction");
                is(number(all, &place), solid, 1e-6, &case);
                let place = format!("{stage}.temperature_k");
                is(number(all, &place), warmth, 1e-7, &case);
                let back = "final_next_melt_capacity.available_total";
                for (end, joules) in [("lo", 190.0), ("hi", 210.0)] {
                    let place = format!("{back}.{end}");
                    is(number(all, &place), core * joules * solid, 1e-6, &case);
                }
            }
            log(&drafted, &case);
            lines.push(drafted.line);
        }
    }
    assert_valid(&lines);
}

#[test]
fn an_open_foam_draft_names_every_place_that_is_left() {
    let dir = scratch("foam-open");
    let file = write(&dir, "pad.toml", pad());
    let mut lines = Vec::new();
    for (verb, count) in [(RISEN, 5), (NIGHT, 34)] {
        let text = of_recipe(verb, &file, "900");
        let places = open(&text);
        assert_eq!(places.iter().map(|one| one.2).sum::<usize>(), count);
        let named: Vec<String> = places
            .iter()
            .map(|(line, option, count)| match count {
                1 => format!("line {line} {option}"),
                _ => format!("line {line} {option} ({count})"),
            })
            .collect();
        let args = write(&dir, "open.args", text);
        let ran = fchem(&["--args", &args]);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
        assert_eq!(
            ran.text("refusal.what").unwrap(),
            format!("{args} still has {count} open places: {}", named.join(", "))
        );
        log(&ran, &format!("{count} open in {}", verb[1]));
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// The recipe with one part changed.
fn changed(recipe: &str, old: &str, new: &str) -> String {
    assert_eq!(recipe.matches(old).count(), 1, "{old}");
    recipe.replace(old, new)
}

/// What the draft writes follows from the recipe file, and the command answers.
#[test]
fn the_recipe_decides_what_a_foam_draft_holds() {
    const SPEC: &str = "spec = \"blake3:0cf8316dfd439527d814d912faf6d612ceb7ea522d12b9eb7864fb21b5cee519\", spec_revision = \"r 2\", tier = \"T-FACTS\"";
    const ESTER: &str = "molecule 'CCCCCCCCCCCCCCCCCC(=O)OC'";
    const MOLECULE: &str =
        "fchem:molecule:7976bf8ec7a782caf2ece1c49f0a195c18cd782ec392db4bcb4fffeb1e99ac61";
    let polymer = format!("fchem:polymer:{}", "12".repeat(32));
    let as_polymer = format!("\n  polymer id {polymer}\n");
    let grade = format!("core = {{ grade = \"WAX 28\", supplier = \"Wax & Co\", {SPEC} }}");
    let solvent = format!(
        "{BEADS}  {{ name = \"pentane\", role = \"solvent\", smiles = \"CCCCC\", amount = \"6\" }},\n"
    );
    let one = |old: &'static str, new: &str| vec![(old, new.to_owned())];
    let wax = pad();
    let wax = &wax[wax.find("[subassembly.wax]").unwrap()..wax.find("[route]").unwrap()];
    // The name of the case, the changes, what the draft holds, what it does not hold, and an open share of the core.
    type Case<'a> = (
        &'a str,
        Vec<(&'a str, String)>,
        Vec<&'a str>,
        Vec<&'a str>,
        Option<&'static str>,
    );
    let bare = vec![(BEADS, String::new()), (wax, String::new())];
    let cases: [Case; 11] = [
        (
            "a core with characters for a shell",
            one(CORE, "core = { smiles = \"CCCCCCCCCCCCCCCCCC(=O)OC\" }"),
            vec![ESTER, "The core in the last line is the one of the recipe."],
            vec![],
            None,
        ),
        (
            "a core with a grade",
            one(CORE, &grade),
            vec![
                "\n  grade 'Wax & Co' 'WAX 28' 'r 2' 0cf8316dfd439527d814d912faf6d612ceb7ea522d12b9eb7864fb21b5cee519 T-FACTS\n",
            ],
            vec!["\n  molecule"],
            None,
        ),
        (
            "a core with the id of a polymer",
            one(CORE, &format!("core = {{ polymer = \"{polymer}\" }}")),
            vec![as_polymer.as_str()],
            vec!["\n  molecule"],
            None,
        ),
        (
            "a core with the id of a molecule",
            one(CORE, &format!("core = {{ molecule = \"{MOLECULE}\" }}")),
            vec!["\n  molecule ?\n", "Write its SMILES in the last line."],
            vec!["The core in the last line is the one of the recipe."],
            None,
        ),
        (
            "a core that is the id of a polymer",
            one(CORE, &format!("core = \"{polymer}\"")),
            vec![as_polymer.as_str()],
            vec!["\n  molecule"],
            None,
        ),
        (
            "a core that is the id of a molecule",
            one(CORE, &format!("core = \"{MOLECULE}\"")),
            vec!["\n  molecule ?\n", "Write its SMILES in the last line."],
            vec!["The core in the last line is the one of the recipe."],
            None,
        ),
        (
            "an exact share of the core",
            vec![
                (SHARE, "core_mass_fraction = [0.85, 0.85]".to_owned()),
                ("value = \"88\"", "value = \"100\"".to_owned()),
            ],
            vec![
                "the core share of 0.85.",
                "g of CO₂ free. The ranges of the data sheets leave that open.",
            ],
            vec!["leaves it open", "not enough for all"],
            None,
        ),
        (
            "an open share of the core",
            one(SHARE, "core_mass_fraction = [0.82, 0.88]"),
            vec!["by the core share.\n"],
            vec!["the core share of"],
            Some("0.84"),
        ),
        (
            "a solvent",
            one(BEADS, &solvent),
            vec![
                "# The recipe says that pentane evaporates. This command counts its 29.6",
                "make --batch-g smaller by as much",
                "g of CO₂ free. The isocyanate is not enough for all, and it is open",
                "--exclude pentane 'no reactive groups in the recipe'",
            ],
            vec![],
            None,
        ),
        (
            "a single amount of CO₂",
            vec![
                ("nco_pct = [31, 32]", "nco_pct = [31.5, 31.5]".to_owned()),
                (
                    "oh_number = [225, 245]",
                    "oh_number = [235, 235]".to_owned(),
                ),
                ("oh_number = [33, 37]", "oh_number = [35, 35]".to_owned()),
                ("name = \"water\"", "name = \"spring\"".to_owned()),
                ("value = \"88\"", "value = \"105\"".to_owned()),
            ],
            vec!["# The batch sets 18.89 g of CO₂ free.\n"],
            vec!["evaporates", "leave that open", "it is open"],
            None,
        ),
        (
            "no capsules",
            bare,
            vec!["--whole-batch-at-foam 2 "],
            vec!["--core-dsc", "J/g"],
            None,
        ),
    ];
    let dir = scratch("foam-decides");
    let mut lines = Vec::new();
    for (name, changes, held, not_held, share) in cases {
        let mut recipe = pad();
        for (old, new) in &changes {
            recipe = changed(&recipe, old, new);
        }
        let file = write(&dir, "recipe.toml", recipe);
        for verb in [RISEN, NIGHT] {
            if verb == NIGHT && name == "no capsules" {
                continue;
            }
            let text = of_recipe(verb, &file, "900");
            for part in &held {
                assert!(text.contains(part), "{name}: {part} is not in {text}");
            }
            for part in &not_held {
                assert!(!text.contains(part), "{name}: {part} is in {text}");
            }
            assert_eq!(open(&text).is_empty(), name == "no capsules", "{text}");
            // The user writes the SMILES of the core that has only an id.
            let text = text.replace("\n  molecule ?\n", "\n  molecule CCCCCCCCCCCCCCCCCC\n");
            if let Some(share) = share.filter(|_| verb == NIGHT) {
                assert!(
                    text.contains("The recipe leaves it open from 0.82 to 0.88."),
                    "{text}"
                );
                assert!(text.contains(" ? ? ? 'assumed: one value"), "{share}");
            }
            let full = write(&dir, "full.args", fill(&text, share));
            let ran = fchem(&["--args", &full]);
            assert_eq!(ran.exit, 0, "{name}, {}: {}", verb[1], ran.line);
            log(&ran, &format!("{name}, {}", verb[1]));
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

/// The draft says how a solvent that has left comes out of the foam. Done word by word, everything else stays the same.
#[test]
fn a_solvent_leaves_the_foam_as_the_draft_says() {
    let dir = scratch("foam-solvent");
    let solvent = format!(
        "{BEADS}  {{ name = \"pentane\", role = \"solvent\", smiles = \"CCCCC\", amount = \"6\" }},\n"
    );
    let wet = write(&dir, "wet.toml", changed(&pad(), BEADS, &solvent));
    let dry = write(&dir, "dry.toml", pad());
    let answer = |file: &str, grams: &str| {
        let text = of_recipe(RISEN, file, grams);
        let ran = fchem(&["--args", &write(&dir, "one.args", fill(&text, None))]);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        log(&ran, &format!("a foam from {grams} g"));
        (text, ran)
    };
    let (text, with) = answer(&wet, "900");
    let (_, after) = text.split_once("This command counts its ").unwrap();
    let grams: f64 = after.split_once(" g ").unwrap().0.parse().unwrap();
    let (_, without) = answer(&dry, &format!("{:.2}", 900.0 - grams));
    let mass = "composition.marginals.final_mass.lo";
    let [first, second] = [&with, &without].map(|ran| number(ran.payload(), mass));
    is(first - second, grams, 1e-3, "the solvent");
    let heat = "latent_budget.total_batch.lo";
    let [first, second] = [&with, &without].map(|ran| number(ran.payload(), heat));
    is(first, second, 1e-4, "the heat of the capsules");
    assert_valid(&[with.line, without.line]);
}

#[test]
fn a_foam_without_a_draft_is_refused_with_the_way_on() {
    let dir = scratch("foam-refused");
    let grade = "core = { grade = \"WAX 28\", spec = \"blake3:0cf8316dfd439527d814d912faf6d612ceb7ea522d12b9eb7864fb21b5cee519\", spec_revision = \"r1\", tier = \"T-OPEN\" }";
    let route = format!("[route]\n{STEPS}\n");
    let twice = STEPS.replace("\"add MDI\"", "\"foam\"");
    let still = STEPS.replace("\"free-rise\", ", "");
    let supplier = grade.replace("{ grade", "{ supplier = \"Wax & Co\", grade");
    // The name of the case, the change, what is said, the way on, and the recipe after it.
    let cases = [
        (
            "no capsules",
            (BEADS, ""),
            "holds no capsules",
            "`fchem draft meso foam RECIPE`",
            None,
        ),
        (
            "no route",
            (route.as_str(), ""),
            "no process step in which the foam rises",
            "ops = [\"mix\", \"foam\"] in the next one",
            Some("[route]\nops = [\"mix\", \"foam\"]\n"),
        ),
        (
            "no rise",
            (STEPS, still.as_str()),
            "no process step in which the foam rises",
            "free-rise, foam or mould-rise",
            Some(STEPS),
        ),
        (
            "two rises",
            (STEPS, twice.as_str()),
            "rises in more than one process step",
            "Leave one of these steps",
            Some(STEPS),
        ),
        (
            "a grade without a supplier",
            (CORE, grade),
            "a grade without a supplier",
            "Add supplier = ",
            Some(supplier.as_str()),
        ),
    ];
    let mut lines = Vec::new();
    for (name, (old, new), what, fix, after) in cases {
        let mut recipe = changed(&pad(), old, new);
        if name == "no capsules" {
            let start = recipe.find("[subassembly.wax]").unwrap();
            let stop = recipe.find("[route]").unwrap();
            recipe.replace_range(start..stop, "");
        }
        let file = write(&dir, "recipe.toml", recipe);
        let words = ["draft", NIGHT[0], NIGHT[1], &file, "--batch-g", "900"];
        let ran = fchem(&words);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{name}: {}", ran.line);
        let said = ran.text("refusal.what").unwrap();
        assert!(said.contains(what), "{name}: {said}");
        let said = ran.text("refusal.fix").unwrap();
        assert!(said.contains(fix), "{name}: {said}");
        log(&ran, name);
        lines.push(ran.line);
        // Done as it says, there is a draft.
        if let Some(after) = after {
            write(&dir, "recipe.toml", changed(&pad(), old, after));
            assert!(draft(&words[1..]).contains("\nmeso foam-coupled-recharge\n"));
        } else {
            assert!(of_recipe(RISEN, &file, "900").contains("\nmeso foam\n"));
        }
    }
    let file = write(&dir, "recipe.toml", pad());
    let ran = fchem(&["draft", "meso", "foam", &file]);
    assert_ne!(ran.exit, 0);
    let said = ran.text("refusal.fix").unwrap();
    assert!(said.contains("Add --batch-g GRAMS"), "{said}");
    lines.push(ran.line);
    assert_valid(&lines);
}

/// The first refusal names one option of about forty. It shows the way to all of them too.
#[test]
fn a_foam_command_without_its_options_names_the_draft() {
    let dir = scratch("foam-named");
    let foam = Foam::pad(write(&dir, "pad.toml", pad()));
    let mut lines = Vec::new();
    for (verb, options) in [
        (RISEN, &["--loss-model", "--exclude", "--bound-pu"][..]),
        (
            NIGHT,
            &[
                "--crystallization-dsc",
                "--volume-rate",
                "--class",
                "--stage",
                "--melting-share",
                "--foam",
                "--bound-pu",
                "--loss-model",
            ],
        ),
    ] {
        let way = format!("`fchem draft {} RECIPE`", verb.join(" "));
        let whole = foam.by_hand(verb);
        let mut asked = vec![fchem(&verb)];
        for option in options {
            let at = whole.iter().position(|word| word == option).unwrap();
            let next = whole[at + 1..]
                .iter()
                .position(|word| word.starts_with("--"));
            let mut words = whole.clone();
            words.drain(at..next.map_or(whole.len(), |next| at + 1 + next));
            asked.push(ask(&words));
        }
        for ran in asked {
            assert_ne!(ran.exit, 0, "{}", ran.line);
            let fix = ran.text("refusal.fix").unwrap();
            assert!(fix.contains(&way), "{}", ran.line);
            log(&ran, verb[1]);
            lines.push(ran.line);
        }
    }
    // A weighed article has a record instead of a recipe, and no draft.
    let ran = fchem(&["meso", "foam-coupled-recharge", "--weighed-article"]);
    assert_ne!(ran.exit, 0);
    assert!(!ran.text("refusal.fix").unwrap().contains("fchem draft"));
    lines.push(ran.line);
    assert_valid(&lines);
}

#[test]
fn recipe_data_that_looks_like_a_flag_keeps_the_real_diagnosis() {
    let mut args = Foam::plan().by_hand(RISEN);
    let index = |flag: &str| args.iter().position(|word| word == flag).unwrap();
    let (source, reason, heat) = (
        index("--residual-water-g") + 4,
        index("--exclude") + 2,
        index("--core-dsc") + 2,
    );
    args[source] = "--dry".to_owned();
    args[reason] = "--quiet-x".to_owned();

    let mut j_kg = args.clone();
    j_kg[heat] = "190000".to_owned();
    j_kg[heat + 1] = "210000".to_owned();
    let domain = ask(&j_kg);
    assert_eq!(
        (domain.exit, domain.code()),
        (2, "FCHEM-RUNG-OUT-OF-DOMAIN"),
        "{}",
        domain.line
    );
    assert!(domain.text("refusal.what").unwrap().contains("--core-dsc"));
    assert!(domain.text("refusal.fix").unwrap().contains("190000 J/kg"));

    args.push("--no-such-flag".to_owned());
    let typo = ask(&args);
    assert_eq!(
        (typo.exit, typo.code(), typo.text("refusal.what")),
        (1, USAGE, Some("unknown option \"--no-such-flag\"")),
        "{}",
        typo.line
    );
    assert_valid(&[domain.line, typo.line]);
}
