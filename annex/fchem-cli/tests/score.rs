//! FW-78.04: `fchem score` through the binary, on synthetic forecasts. The expected scores were computed by hand and by a
//! separate Python calculation in exact fractions.

mod common;
mod run;

use std::path::{Path, PathBuf};

use fchem_cli::json::{self, Value};
use fchem_cli::score::weighted_interval_score;
use fchem_elements::Rational;
use fchem_elements::codec::document_hash;
use run::{Ran, assert_valid, fchem};

const INPUTS: &str = "annex/fchem-cli/examples/inputs/score";
const GRID: &str = "forecasts/synthetic__bulk-density__null0.json";
const MODEL: &str = "forecasts/synthetic__bulk-density__model.json";
const NULL_1: &str = "forecasts/synthetic__bulk-density__null1.json";
const REPRESENTATION: &str = "FCHEM-GYM-SCORE-REPRESENTATION";
const TARGET: &str = "FCHEM-GYM-SCORING-TARGET";
const PRESEAL: &str = "FCHEM-GYM-PRESEAL-INGEST";
const NO_NULL: &str = "FCHEM-GYM-NULL-MISSING";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

/// A copy of the example that a test may change.
struct Copied(PathBuf);

impl Copied {
    fn new(name: &str) -> Self {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/inputs/score");
        let to = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("score-{name}"));
        std::fs::create_dir_all(to.join("forecasts")).unwrap();
        let bodies = std::fs::read_dir(from.join("forecasts")).unwrap();
        let bodies = bodies.map(|entry| Path::new("forecasts").join(entry.unwrap().file_name()));
        for file in bodies.chain(["SEAL.toml", "observations.toml"].map(PathBuf::from)) {
            // `fs::copy` would keep the permissions, and an export can be read-only.
            std::fs::write(to.join(&file), std::fs::read(from.join(&file)).unwrap()).unwrap();
        }
        Self(to)
    }

    /// Replace `old` in a file. Every `old` must be there.
    fn edit(&self, file: &str, old: &str, new: &str) -> &Self {
        let path = self.0.join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(old), "{file} has no {old:?}");
        std::fs::write(path, text.replace(old, new)).unwrap();
        self
    }

    /// Make the seal fit the files again, as somebody would who sealed the changed ones.
    fn reseal(&self) -> &Self {
        let path = self.0.join("SEAL.toml");
        let mut seal = std::fs::read_to_string(&path).unwrap();
        let value = |block: &str, key: &str| {
            let start = format!("{key} = \"");
            let line = block.lines().find_map(|line| line.strip_prefix(&start));
            line.unwrap().trim_end_matches('"').to_owned()
        };
        let mut lines = Vec::new();
        for block in seal.clone().split("[[row]]").skip(1) {
            let file = value(block, "file");
            let body = std::fs::read(self.0.join("forecasts").join(&file)).unwrap();
            let digest = format!("b3:{}", document_hash(&body).to_hex());
            seal = seal.replace(&value(block, "blake3"), &digest);
            let rest = ["family", "lead_id", "status"].map(|key| value(block, key));
            lines.push(format!("{file}\t{digest}\t{}\n", rest.join("\t")));
        }
        lines.sort();
        let root = format!("b3:{}", document_hash(lines.concat().as_bytes()).to_hex());
        let seal = seal.replace(&value(&seal, "root_digest"), &root);
        std::fs::write(path, seal).unwrap();
        self
    }

    fn score(&self, body: &str) -> Ran {
        let paths = [body, "observations.toml", "SEAL.toml"].map(|file| self.0.join(file));
        let words = paths.each_ref().map(|path| path.to_str().unwrap());
        fchem(&["score", words[0], words[1], words[2]])
    }
}

fn number(payload: &Value, path: &str) -> f64 {
    match payload.at(path) {
        Some(Value::Number(text)) => text.parse().unwrap(),
        other => panic!("{path}: {other:?}"),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * b.abs().max(1.0)
}

#[test]
fn the_example_gives_the_scores_computed_by_hand() {
    let files = [GRID, "observations.toml", "SEAL.toml"].map(|file| format!("{INPUTS}/{file}"));
    let ran = fchem(&["score", &files[0], &files[1], &files[2]]);
    assert_eq!((ran.exit, ran.code()), (0, "none"));
    let payload = ran.payload();
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    assert_eq!(
        payload.at("label").and_then(Value::as_str),
        Some("Estimated, sealed-scored (unwitnessed)")
    );
    // NULL-0: twice the quantile loss averages 4.8 for 82 and 7.6 for 104 (one group), 8.2 for 105 and 14.5 for 64.5.
    // model: [70, 100] is 30 wide. 104 adds 20 * 4, 105 adds 20 * 5 and 64.5 adds 20 * 5.5, so (70 + 130 + 140) / 3.
    // NULL-1: [85, 125] is 40 wide. 82 adds 20 * 3 and 64.5 adds 20 * 20.5, so (70 + 40 + 450) / 3.
    let expected = [
        ("NULL-0", 289.0 / 30.0, 60.0, 4.0),
        ("NULL-1", 560.0 / 3.0, 560.0 / 3.0, 2.0),
        ("model", 340.0 / 3.0, 340.0 / 3.0, 1.0),
    ];
    for (i, (arm, mean, common, inside)) in expected.into_iter().enumerate() {
        let at = |key: &str| number(payload, &format!("scores.{i}.{key}"));
        let name = payload.at(&format!("scores.{i}.arm"));
        assert_eq!(name.and_then(Value::as_str), Some(arm));
        assert!(near(at("mean"), mean), "{arm}: {}", at("mean"));
        assert!(near(at("interval_90.mean"), common), "{arm}");
        assert!(near(at("interval_90.inside"), inside), "{arm}");
    }
    // The registered scores alone would mislead. On one scale the grid is ahead by less than a factor of two.
    let lowest = payload.at("lowest_interval_90").and_then(Value::as_array);
    assert_eq!(lowest, Some(&[Value::Text("NULL-0".to_owned())][..]));
    assert!(near(number(payload, "observations.groups"), 3.0));
    assert_valid(std::slice::from_ref(&ran.line));
    common::Line {
        bead: "FW-78.04",
        stage: "score",
        detail: format!(
            "\"entry_id\":\"synthetic-example/bulk-density\",\"synthetic\":true,\"means\":[{}]",
            [0, 1, 2]
                .map(|i| number(payload, &format!("scores.{i}.mean")).to_string())
                .join(",")
        ),
        inputs: format!(
            "{{\"arguments\":{},\"seed\":0}}",
            json::string(ran.text("inputs_blake3").unwrap())
        ),
        outcome: "PASS",
        refusal: None,
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

#[test]
fn neither_the_order_of_the_observations_nor_the_arm_asked_for_changes_a_score() {
    // foam-2 now lies between the two values of foam-1, so counting neighbours as groups would give four groups.
    let plain = Copied::new("plain");
    let turned = Copied::new("turned");
    let path = turned.0.join("observations.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut blocks: Vec<&str> = text.split("\n\n").map(str::trim_end).collect();
    blocks.swap(2, 3);
    assert!(blocks[1].contains("foam-1a") && blocks[3].contains("foam-1b"));
    std::fs::write(&path, blocks.join("\n\n") + "\n").unwrap();
    let answers = [plain.score(GRID), turned.score(GRID), plain.score(MODEL)];
    for ran in &answers {
        assert_eq!(ran.exit, 0, "{}", ran.line);
        for part in ["scores", "lowest_interval_90", "observations"] {
            assert_eq!(ran.payload().get(part), answers[0].payload().get(part));
        }
    }
}

/// One planted defect: its name, the changes, whether to seal the changed files, and the code it must give.
type Defect<'a> = (&'a str, &'a [(&'a str, &'a str, &'a str)], bool, &'a str);

const DEFECTS: &[Defect<'_>] = &[
    (
        "crps-on-a-grid",
        &[(GRID, "\"WeightedIntervalScore\"", "\"CRPS\"")],
        true,
        REPRESENTATION,
    ),
    (
        "interval-score-on-a-grid",
        &[(
            GRID,
            "\"WeightedIntervalScore\"",
            "\"IntervalWinklerScore\"",
        )],
        true,
        REPRESENTATION,
    ),
    (
        "crossing-quantiles",
        &[(GRID, "\"80\",\"90\"", "\"95\",\"90\"")],
        true,
        REPRESENTATION,
    ),
    (
        "levels-without-a-median",
        &[(GRID, "\"0.5\"", "\"0.6\"")],
        true,
        REPRESENTATION,
    ),
    (
        "changed-after-the-seal",
        &[(GRID, "\"90\"", "\"91\"")],
        false,
        PRESEAL,
    ),
    (
        "companion-changed-after-the-seal",
        &[(MODEL, "\"70\"", "\"71\"")],
        false,
        PRESEAL,
    ),
    (
        "seal-row-changed",
        &[("SEAL.toml", "NULL-1|synthetic", "NULL-2|synthetic")],
        false,
        PRESEAL,
    ),
    (
        "post-access",
        &[("SEAL.toml", "\"pre-access\"", "\"post-access\"")],
        true,
        PRESEAL,
    ),
    (
        "excluded",
        &[("SEAL.toml", "scoring = false", "scoring = true")],
        true,
        PRESEAL,
    ),
    (
        "no-null-forecast",
        &[
            ("SEAL.toml", "arm = \"NULL-", "arm = \"other-"),
            (GRID, "\"arm\":\"NULL-", "\"arm\":\"other-"),
            (NULL_1, "\"arm\":\"NULL-", "\"arm\":\"other-"),
        ],
        true,
        NO_NULL,
    ),
    (
        "null-forecast-under-another-entry-in-the-seal",
        &[(
            "SEAL.toml",
            "entry_id = \"synthetic-example/bulk-density\"\narm = \"NULL-1\"",
            "entry_id = \"synthetic-example/another\"\narm = \"NULL-1\"",
        )],
        true,
        PRESEAL,
    ),
    (
        "no-exclusion-mark",
        &[(
            "SEAL.toml",
            "excluded_from_sealed_scoring",
            "excluded_from_scoring",
        )],
        true,
        USAGE,
    ),
    (
        "made-with-the-data",
        &[(
            GRID,
            "\"raw_data_retrieved\":false",
            "\"raw_data_retrieved\":true",
        )],
        true,
        PRESEAL,
    ),
    (
        "a-grid-rule-on-an-interval",
        &[(
            MODEL,
            "\"IntervalWinklerScore\"",
            "\"WeightedIntervalScore\"",
        )],
        true,
        REPRESENTATION,
    ),
    (
        "another-entry",
        &[(
            "observations.toml",
            "\"synthetic-example/bulk-density\"",
            "\"synthetic-example/another\"",
        )],
        false,
        TARGET,
    ),
    (
        "observed-before-the-seal",
        &[("observations.toml", "2026-01-02T", "2025-12-31T")],
        false,
        PRESEAL,
    ),
    (
        "observed-at-the-second-of-the-seal",
        &[("observations.toml", "2026-01-02T", "2026-01-01T")],
        false,
        PRESEAL,
    ),
    (
        "another-unit",
        &[("observations.toml", "kg/m^3", "g/cm^3")],
        false,
        TARGET,
    ),
    (
        "another-method",
        &[(
            "observations.toml",
            "bulk_density_gravimetric",
            "bulk_density_x_ray",
        )],
        false,
        TARGET,
    ),
    (
        "a-fitted-parameter",
        &[
            (GRID, "\"IndependentEndpoint\"", "\"FittedParameter\""),
            (MODEL, "\"IndependentEndpoint\"", "\"FittedParameter\""),
            (NULL_1, "\"IndependentEndpoint\"", "\"FittedParameter\""),
        ],
        true,
        TARGET,
    ),
    (
        "in-the-calibration-set",
        &[(
            GRID,
            "\"in_calibration_set\":false",
            "\"in_calibration_set\":true",
        )],
        true,
        PRESEAL,
    ),
    (
        "an-id-twice",
        &[("observations.toml", "\"foam-1b\"", "\"foam-1a\"")],
        false,
        USAGE,
    ),
    (
        "an-unknown-key",
        &[(
            "observations.toml",
            "group = \"foam-2\"",
            "group = \"foam-2\"\nremark = \"wet\"",
        )],
        false,
        USAGE,
    ),
    (
        "a-value-with-an-exponent",
        &[("observations.toml", "\"105\"", "\"1e2\"")],
        false,
        USAGE,
    ),
    (
        "a-month-that-does-not-exist",
        &[("observations.toml", "2026-01-02T", "2026-13-02T")],
        false,
        USAGE,
    ),
    (
        "a-local-time",
        &[("observations.toml", "T00:00:00Z", "T00:00:00")],
        false,
        USAGE,
    ),
];

#[test]
fn planted_defects_are_refused_with_their_codes() {
    let mut lines = Vec::new();
    for (name, changes, reseal, code) in DEFECTS {
        let copy = Copied::new(name);
        for (file, old, new) in *changes {
            copy.edit(file, old, new);
        }
        if *reseal {
            copy.reseal();
        }
        let ran = copy.score(GRID);
        assert_eq!(ran.code(), *code, "{name}: {}", ran.line);
        assert_eq!(ran.exit, if *code == USAGE { 1 } else { 2 }, "{name}");
        lines.push(ran.line);
    }
    assert_valid(&lines);
    // The honest control: sealing the same files again changes nothing.
    let same = Copied::new("resealed");
    let before = std::fs::read(same.0.join("SEAL.toml")).unwrap();
    same.reseal();
    assert_eq!(std::fs::read(same.0.join("SEAL.toml")).unwrap(), before);
    assert_eq!(same.score(GRID).exit, 0);
}

#[test]
fn a_number_in_another_form_is_told_the_right_one() {
    let refused = |new: &str| {
        let set = Copied::new("forms");
        set.edit("observations.toml", "value = \"82\"", new);
        let ran = set.score(MODEL);
        assert_eq!(ran.exit, 1, "{new}: {}", ran.line);
        let text = |key| ran.text(key).unwrap().to_owned();
        (text("refusal.what"), text("refusal.fix"))
    };
    for bare in ["value = 82", "value = 82.5"] {
        let (what, fix) = refused(bare);
        assert!(what.ends_with("\"value\" is not in quotes"), "{what}");
        assert!(fix.contains("Write value = \"...\""), "{fix}");
    }
    for form in ["82,5", "82 kg/m^3", "82 +- 3", "8.2e1", "nan"] {
        let (what, fix) = refused(&format!("value = \"{form}\""));
        assert!(
            what.contains("\"foam-1a\" is not a plain decimal"),
            "{what}"
        );
        assert!(fix.contains("like \"82.5\""), "{fix}");
    }
    let (what, _) = refused("");
    assert!(what.contains("no text entry \"value\""), "{what}");
}

/// The digest of every file is in the seal here. Only the place of one file is wrong.
#[test]
fn another_sealed_file_cannot_stand_in_for_a_null_forecast() {
    let copy = Copied::new("stand-in");
    std::fs::copy(copy.0.join(NULL_1), copy.0.join(GRID)).unwrap();
    let ran = copy.score(MODEL);
    assert_eq!((ran.exit, ran.code()), (2, PRESEAL), "{}", ran.line);
    let what = ran.text("refusal.what").unwrap();
    assert!(what.contains("null0.json is not the file"), "{what}");
}

/// The root digest joins the texts of all rows. If the family of one row holds the next row, the digest is the same.
#[test]
fn a_row_cannot_swallow_the_next_one() {
    let copy = Copied::new("swallowed");
    let path = copy.0.join("SEAL.toml");
    let seal = std::fs::read_to_string(&path).unwrap();
    let mut blocks: Vec<String> = seal.split("[[row]]").map(str::to_owned).collect();
    let value = |block: &str, key: &str| {
        let line = block.lines().find(|line| line.starts_with(key)).unwrap();
        line.split('"').nth(1).unwrap().to_owned()
    };
    // Rows 2 and 3 are the two null forecasts, in the order of their file names.
    let next = ["file", "blake3", "family"].map(|key| value(&blocks[3], key));
    let own = ["family", "lead_id", "status"].map(|key| value(&blocks[2], key));
    let swallowing = format!("{}\\n{}", own.join("\\t"), next.join("\\t"));
    blocks[2] = blocks[2].replace(&own[0], &swallowing);
    blocks.truncate(3);
    std::fs::write(&path, blocks.join("[[row]]")).unwrap();
    let ran = copy.score(MODEL);
    assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
    let what = ran.text("refusal.what").unwrap();
    assert!(
        what.contains("\"family\" holds a control character"),
        "{what}"
    );
}

#[test]
fn a_tie_names_every_arm_and_a_missing_level_gives_null() {
    // [60.1, 90.1] is as wide as the model's [70, 100], and 90 lies in both. In binary64 the widths differ.
    assert_ne!(90.1_f64 - 60.1, 30.0);
    let copy = Copied::new("tie");
    copy.edit(NULL_1, "\"hi\":\"125\"", "\"hi\":\"90.1\"")
        .edit(NULL_1, "\"lo\":\"85\"", "\"lo\":\"60.1\"")
        .reseal();
    for value in ["82", "104", "105", "64.5"] {
        let old = format!("value = \"{value}\"");
        copy.edit("observations.toml", &old, "value = \"90\"");
    }
    let ran = copy.score(MODEL);
    let lowest = ran.payload().get("lowest_interval_90");
    let names = ["NULL-1", "model"].map(|arm| Value::Text(arm.to_owned()));
    assert_eq!(lowest.and_then(Value::as_array), Some(&names[..]));

    let copy = Copied::new("another-level");
    copy.edit(MODEL, "\"level\":\"0.90\"", "\"level\":\"0.80\"")
        .reseal();
    let ran = copy.score(MODEL);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let model = ran.payload().at("scores.2").unwrap();
    assert_eq!(model.get("interval_90"), Some(&Value::Null));
    // At level 0.80 a miss costs 10 times the distance: (30 + 70) / 2, 80 and 85.
    assert!(near(number(model, "mean"), 215.0 / 3.0));
}

#[test]
fn a_missing_companion_is_an_error() {
    let copy = Copied::new("alone");
    let row = "synthetic__bulk-density__null1.json";
    copy.edit("SEAL.toml", row, "synthetic__bulk-density__gone.json");
    // The digest of the row stays, so a new root digest makes the seal consistent with a file that is not there.
    let seal = std::fs::read_to_string(copy.0.join("SEAL.toml")).unwrap();
    std::fs::copy(
        copy.0.join("forecasts").join(row),
        copy.0.join("forecasts/synthetic__bulk-density__gone.json"),
    )
    .unwrap();
    copy.reseal();
    assert_eq!(copy.score(GRID).exit, 0);
    assert_ne!(
        std::fs::read_to_string(copy.0.join("SEAL.toml")).unwrap(),
        seal
    );
    std::fs::rename(
        copy.0.join("forecasts/synthetic__bulk-density__gone.json"),
        copy.0.join("elsewhere.json"),
    )
    .unwrap();
    let ran = copy.score(GRID);
    assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
}

fn grid(points: &[(i128, f64)]) -> Vec<(Rational, f64)> {
    points
        .iter()
        .map(|(percent, value)| (Rational::new(*percent, 100).unwrap(), *value))
        .collect()
}

fn wis(points: &[(i128, f64)], y: f64) -> f64 {
    weighted_interval_score(&grid(points), y).unwrap()
}

/// The quantile losses need no interval score, so this formula shares nothing with the program's.
#[test]
fn the_weighted_interval_score_is_the_mean_of_twice_the_quantile_losses() {
    let points = [(5, -3.0), (25, -0.5), (50, 0.25), (75, 0.25), (95, 4.0)];
    for step in -40..=40 {
        let y = f64::from(step) / 8.0;
        let losses: f64 = points
            .iter()
            .map(|(percent, q)| {
                let level = *percent as f64 / 100.0;
                let gap = y - q;
                2.0 * if gap >= 0.0 {
                    level * gap
                } else {
                    (level - 1.0) * gap
                }
            })
            .sum();
        assert!(near(wis(&points, y), losses / 5.0), "y = {y}");
    }
}

/// The candidate for the upper quantile with the lowest expected score.
fn best(
    candidates: impl Iterator<Item = f64>,
    points: impl Fn(f64) -> [(i128, f64); 3],
    truth: &[(f64, f64)],
) -> f64 {
    let expected = |q: f64| -> f64 {
        let points = points(q);
        truth.iter().map(|(y, mass)| mass * wis(&points, *y)).sum()
    };
    candidates
        .map(|q| (expected(q), q))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap()
        .1
}

/// Plan §10.2: a proper score is lowest, on average, for the true quantile, also when the truth is skewed or discrete.
#[test]
fn the_true_quantile_scores_best() {
    // Lognormal(0, 1): the 0.9-quantile is exp(1.2816) = 3.60.
    let step = 0.002;
    let lognormal: Vec<(f64, f64)> = (-4000..=4000)
        .map(|i| f64::from(i) * step)
        .map(|z| {
            (
                z.exp(),
                (-0.5 * z * z).exp() * step / std::f64::consts::TAU.sqrt(),
            )
        })
        .collect();
    let mass: f64 = lognormal.iter().map(|(_, mass)| mass).sum();
    assert!((mass - 1.0).abs() < 1e-9);
    let found = best(
        (300..=420).map(|i| f64::from(i) / 100.0),
        |q| [(10, 0.2776), (50, 1.0), (90, q)],
        &lognormal,
    );
    assert!((found - 3.60).abs() < 0.011, "{found}");
    // One third each on 0, 1 and 5: the 0.6-quantile is 1. A rule that ignores this quantile would choose 0.
    let third = 1.0 / 3.0;
    let found = best(
        (0..=24).map(|i| f64::from(i) / 4.0),
        |q| [(40, 0.0), (50, 0.0), (60, q)],
        &[(0.0, third), (1.0, third), (5.0, third)],
    );
    assert!(near(found, 1.0), "{found}");
}

/// A companion is found through the seal, and not among the arguments that are read first.
#[test]
fn a_companion_over_the_size_limit_is_refused_for_its_size() {
    let copy = Copied::new("large");
    let companion = copy.0.join("forecasts/synthetic__bulk-density__null1.json");
    let file = std::fs::OpenOptions::new().write(true).open(companion);
    file.unwrap().set_len(16 * 1024 * 1024 + 1).unwrap();
    let ran = copy.score(GRID);
    assert_eq!(
        (ran.exit, ran.code()),
        (3, "FCHEM-WK-BUDGET"),
        "{}",
        ran.line
    );
    assert!(ran.line.contains("null1.json"), "{}", ran.line);
}
