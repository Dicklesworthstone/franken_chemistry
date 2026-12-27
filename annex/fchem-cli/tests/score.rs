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

    /// Give the synthetic example three declared quantiles and four identical readings.
    fn triplet(&self, [low, high]: [&str; 2], [left, mid, right]: [&str; 3], y: &str) -> &Self {
        self.edit(
            GRID,
            r#""levels":["0.05","0.25","0.5","0.75","0.95"]"#,
            &format!(r#""levels":["{low}","0.5","{high}"]"#),
        )
        .edit(
            GRID,
            r#""values":["60","80","90","100","120"]"#,
            &format!(r#""values":["{left}","{mid}","{right}"]"#),
        );
        for value in ["82", "104", "105", "64.5"] {
            self.edit(
                "observations.toml",
                &format!("value = \"{value}\""),
                &format!("value = \"{y}\""),
            );
        }
        self
    }

    fn fw78_palle(name: &str) -> Self {
        let from =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/delivery/FW-78/forecasts");
        let to = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("score-fw78-{name}"));
        std::fs::create_dir_all(to.join("forecasts")).unwrap();
        let arms = [
            (
                "palle-2023__sol-fraction__model.json",
                "model",
                "annex:fchem-rung-network::recursion|bio_pu_film_nco_oh_0p5_to_0p8|sol_fraction_solvent_extraction|upon_author_reply_or_2027-06-30",
            ),
            (
                "palle-2023__sol-fraction__null0.json",
                "NULL-0",
                "NULL-0|bio_pu_film_nco_oh_0p5_to_0p8|sol_fraction_solvent_extraction|upon_author_reply_or_2027-06-30",
            ),
            (
                "palle-2023__sol-fraction__null1.json",
                "NULL-1",
                "NULL-1|bio_pu_film_nco_oh_0p5_to_0p8|sol_fraction_solvent_extraction|upon_author_reply_or_2027-06-30",
            ),
        ];
        let mut lines = Vec::new();
        let mut rows = String::new();
        for (file, arm, family) in arms {
            let bytes = std::fs::read(from.join(file)).unwrap();
            std::fs::write(to.join("forecasts").join(file), &bytes).unwrap();
            let digest = format!("b3:{}", document_hash(&bytes).to_hex());
            lines.push(format!(
                "{file}\t{digest}\t{family}\tpalle-2023\tpre-access\n"
            ));
            rows.push_str(&format!(
                "\n[[row]]\nfile = \"{file}\"\nblake3 = \"{digest}\"\nfamily = \"{family}\"\nlead_id = \"palle-2023\"\nentry_id = \"palle-2023/sol-fraction\"\narm = \"{arm}\"\nstatus = \"pre-access\"\nexcluded_from_sealed_scoring = false\n"
            ));
        }
        lines.sort();
        let root = format!("b3:{}", document_hash(lines.concat().as_bytes()).to_hex());
        let seal = format!(
            "schema = \"fchem.fw78-forecast-seal.v1\"\nsealed_at = \"2026-12-22T10:32:33Z\"\nwitness_status = \"unwitnessed\"\nbody_count = 3\nroot_digest = \"{root}\"\n{rows}"
        );
        std::fs::write(to.join("SEAL.toml"), seal).unwrap();
        std::fs::write(
            to.join("observations.toml"),
            "schema = \"fchem.forecast-observations.v1\"\nentry_id = \"palle-2023/sol-fraction\"\nmethod_key = \"sol_fraction_solvent_extraction\"\nunit = \"1\"\ningested_at = \"2026-12-23T00:00:00Z\"\nsource = \"synthetic test observation\"\n\n[[observation]]\nid = \"s-1\"\ngroup = \"g-1\"\nvalue = \"0.2\"\n",
        )
        .unwrap();
        Self(to)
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
fn a_sealed_prediction_cannot_silently_change_the_scoring_rule() {
    let mut lines = Vec::new();
    for (i, (file, extra, field)) in [
        (
            GRID,
            r#""weights":{"median":"1/2","pairs":["1/20","1/4"]}"#,
            "weights",
        ),
        (GRID, r#""repair":"drop_crossing""#, "repair"),
        (GRID, r#""repair":123"#, "repair"),
        (GRID, r#""lo":"60""#, "lo"),
        (MODEL, r#""weights":{"median":"1/2"}"#, "weights"),
        (MODEL, r#""levels":["0.05","0.95"]"#, "levels"),
    ]
    .into_iter()
    .enumerate()
    {
        let copy = Copied::new(&format!("prediction-shape-{i}"));
        let changed = format!(r#""prediction":{{{extra},"#);
        copy.edit(file, r#""prediction":{"#, &changed).reseal();
        for chosen in [MODEL, GRID] {
            let ran = copy.score(chosen);
            assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
            assert_eq!(ran.payload(), &Value::Null);
            let why = ran.text("refusal.what").unwrap();
            assert!(why.contains("prediction") && why.contains(field), "{why}");
            lines.push(ran.line);
        }
    }
    let palle = "forecasts/palle-2023__sol-fraction__null0.json";
    let repair = r#""repair":"monotone_isotonic_projection","#;
    let strict = Copied::fw78_palle("strict-grid");
    let ran = strict
        .edit(palle, repair, r#""repair":"strict_refusal_on_crossing","#)
        .reseal()
        .score(palle);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    lines.push(ran.line);
    let missing = Copied::fw78_palle("missing-grid-repair");
    let ran = missing.edit(palle, repair, "").reseal().score(palle);
    assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
    assert!(
        ran.text("refusal.what")
            .unwrap()
            .contains("prediction.repair")
    );
    lines.push(ran.line);
    // A median has a useful standalone absolute-error score, but one
    // quantile does not meet the registered v1 grid's minimum length.
    let single = Copied::fw78_palle("median-only");
    let ran = single
        .edit(
            palle,
            r#""levels":["0.05","0.25","0.5","0.75","0.95"]"#,
            r#""levels":["0.5"]"#,
        )
        .edit(
            palle,
            r#""values":["0.02225","0.0415","0.0685","0.121","0.2505"]"#,
            r#""values":["0.0685"]"#,
        )
        .reseal()
        .score(palle);
    assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
    assert!(
        ran.text("refusal.what")
            .unwrap()
            .contains("prediction.levels")
    );
    assert_eq!(ran.payload(), &Value::Null);
    lines.push(ran.line);
    assert_valid(&lines);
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

#[test]
fn score_requires_real_calendar_dates_before_comparing_instants() {
    let run = |name: &str, sealed: &str, ingested: &str| {
        Copied::new(&format!("calendar-{name}"))
            .edit("SEAL.toml", "2026-01-01", sealed)
            .edit("observations.toml", "2026-01-02", ingested)
            .score(MODEL)
    };
    let control = Copied::new("calendar-control").score(MODEL);
    assert_eq!(control.exit, 0, "{}", control.line);
    let mut lines = Vec::new();
    for (name, sealed, ingested) in [
        ("leap-century", "2000-02-29", "2000-03-01"),
        ("leap", "2028-02-28", "2028-02-29"),
        ("end-of-april", "2026-04-30", "2026-05-01"),
        ("end-of-july", "2026-07-31", "2026-08-01"),
    ] {
        let ran = run(name, sealed, ingested);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        assert_eq!(ran.payload().get("scores"), control.payload().get("scores"));
        lines.push(ran.line);
    }
    for (name, sealed, ingested, field) in [
        ("short", "2026-02-28", "2026-02-29", "ingested_at"),
        ("century", "2100-02-28", "2100-02-29", "ingested_at"),
        ("april", "2026-04-30", "2026-04-31", "ingested_at"),
        ("february", "2026-02-30", "2026-03-01", "sealed_at"),
        ("june", "2026-06-31", "2026-07-01", "sealed_at"),
        ("month-zero", "2026-00-31", "2026-01-01", "sealed_at"),
        ("day-zero", "2026-04-30", "2026-05-00", "ingested_at"),
    ] {
        let ran = run(name, sealed, ingested);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
        assert_eq!(ran.payload(), &Value::Null);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(field), "{what}");
        lines.push(ran.line);
    }
    for (name, ingested) in [("same", "2028-02-29"), ("older", "2028-02-28")] {
        let ran = run(name, "2028-02-29", ingested);
        assert_eq!((ran.exit, ran.code()), (2, PRESEAL), "{}", ran.line);
        assert_eq!(ran.payload(), &Value::Null);
        lines.push(ran.line);
    }
    assert_valid(&lines);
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
fn each_arm_must_resolve_its_registered_scoring_method() {
    let control = Copied::new("method-control").reseal().score(MODEL);
    assert_eq!(control.exit, 0, "{}", control.line);
    let mut lines = vec![control.line];
    // Change only the scoring target. The resolution and observations still agree.
    let old = r#""method_key":"bulk_density_gravimetric","scored_distribution""#;
    for (name, arm, field, code) in [
        (
            "model",
            MODEL,
            r#""method_key":"bulk_density_x_ray","#,
            TARGET,
        ),
        (
            "null",
            NULL_1,
            r#""method_key":"bulk_density_x_ray","#,
            TARGET,
        ),
        ("missing", MODEL, "", USAGE),
        ("nontext", NULL_1, r#""method_key":null,"#, USAGE),
        ("empty", MODEL, r#""method_key":"","#, USAGE),
        ("blank", NULL_1, r#""method_key":"   ","#, USAGE),
        (
            "padded",
            MODEL,
            r#""method_key":"bulk_density_gravimetric ","#,
            USAGE,
        ),
    ] {
        let copy = Copied::new(&format!("method-{name}"));
        let new = format!(r#"{field}"scored_distribution""#);
        let ran = copy.edit(arm, old, &new).reseal().score(MODEL);
        assert_eq!(ran.code(), code, "{name}: {}", ran.line);
        assert_eq!(ran.exit, if code == TARGET { 2 } else { 1 }, "{name}");
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("scoring_target.method_key"), "{what}");
        if code == TARGET {
            assert!(what.contains("resolution.method_key"), "{what}");
        }
        lines.push(ran.line);
    }
    // Invisible method_key must be refused whether shared by all arms or in observations alone.
    for (name, bad) in [
        ("zwsp-only", "\u{200b}"),
        ("filler-suffix", "bulk_density_gravimetric\u{3164}"),
    ] {
        let json_new = format!(r#""method_key":"{bad}""#);
        let obs_new = format!("method_key = \"{bad}\"");
        for (scope, edit_arms) in [("all", true), ("obs", false)] {
            let copy = Copied::new(&format!("method-invisible-{scope}-{name}"));
            if edit_arms {
                for arm in [MODEL, GRID, NULL_1] {
                    copy.edit(arm, r#""method_key":"bulk_density_gravimetric""#, &json_new);
                }
                copy.reseal();
            }
            copy.edit(
                "observations.toml",
                r#"method_key = "bulk_density_gravimetric""#,
                &obs_new,
            );
            let ran = copy.score(MODEL);
            assert_eq!(
                (ran.exit, ran.code()),
                (1, USAGE),
                "{scope}/{name}: {}",
                ran.line
            );
            assert_eq!(ran.payload(), &Value::Null, "{scope}/{name}: {}", ran.line);
            let what = ran.text("refusal.what").unwrap();
            assert!(what.contains("method_key"), "{scope}/{name}: {what}");
            if !edit_arms {
                assert!(what.contains("observations.toml"), "{scope}/{name}: {what}");
            }
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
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
    for form in ["82,5", "165/2", "82 kg/m^3", "82 +- 3", "8.2e1", "nan"] {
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

#[test]
fn registered_tails_survive_conversion_to_binary64() {
    let mut lines = Vec::new();
    // At a point forecast the mean of twice the three pinball losses
    // is the absolute error, for any symmetric choice of levels.
    for (digits, point, y) in [(16, 0, 9), (18, 18, 9), (18, 9, 9)] {
        let copy = Copied::new(&format!("tail-{digits}-{point}"));
        let low = format!("0.{}1", "0".repeat(digits - 1));
        let high = format!("0.{}", "9".repeat(digits));
        let level = format!("0.{}8", "9".repeat(digits - 1));
        let point_text = point.to_string();
        copy.triplet([&low, &high], [&point_text; 3], &y.to_string())
            .edit(MODEL, r#""lo":"70""#, &format!(r#""lo":"{point}""#))
            .edit(MODEL, r#""hi":"100""#, &format!(r#""hi":"{point}""#))
            .edit(MODEL, r#""level":"0.90""#, &format!(r#""level":"{level}""#))
            .reseal();
        let ran = copy.score(MODEL);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        let gap = f64::from(y - point).abs();
        let penalty = gap * if digits == 16 { 1e16 } else { 1e18 };
        assert!(
            near(number(ran.payload(), "scores.0.mean"), gap),
            "{}",
            ran.line
        );
        assert!(
            near(number(ran.payload(), "scores.2.mean"), penalty),
            "{}",
            ran.line
        );
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn score_compares_decimals_before_rounding_distances() {
    let mut lines = Vec::new();
    for (case, a, b, gap) in [
        ("unit", "1", "1.00000000000000001", 1e-17),
        ("hundred", "100", "100.0000000000000001", 1e-16),
        ("large", "9007199254740992", "9007199254740993", 1.0),
    ] {
        assert_eq!(a.parse::<f64>().unwrap(), b.parse::<f64>().unwrap());
        for (label, lo, hi, y, scores) in [
            ("above", a, a, b, Some((gap, 20.0 * gap, 0.0))),
            ("below", b, b, a, Some((gap, 20.0 * gap, 0.0))),
            ("at", a, a, a, Some((0.0, 0.0, 4.0))),
            ("width", a, b, b, Some((gap, gap, 4.0))),
            ("inverted", b, a, b, None),
            ("crossing", a, a, b, None),
        ] {
            let copy = Copied::new(&format!("decimal-{case}-{label}"));
            let grid = if label == "crossing" {
                [b, a, b]
            } else {
                [lo; 3]
            };
            copy.triplet(["0.05", "0.95"], grid, y)
                .edit(MODEL, r#""lo":"70""#, &format!(r#""lo":"{lo}""#))
                .edit(MODEL, r#""hi":"100""#, &format!(r#""hi":"{hi}""#))
                .reseal();
            let ran = copy.score(MODEL);
            if let Some((wis, winkler, inside)) = scores {
                assert_eq!(ran.exit, 0, "{}", ran.line);
                for (key, expected) in [
                    ("scores.0.mean", wis),
                    ("scores.2.mean", winkler),
                    ("scores.2.interval_90.mean", winkler),
                ] {
                    let got = number(ran.payload(), key);
                    assert!(
                        (got - expected).abs() <= 1e-12 * expected,
                        "{case} {label} {key}: {got} vs {expected}"
                    );
                }
                assert_eq!(number(ran.payload(), "scores.2.interval_90.inside"), inside);
            } else {
                assert_eq!((ran.exit, ran.code()), (2, REPRESENTATION), "{}", ran.line);
                assert_eq!(ran.payload(), &Value::Null);
            }
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

#[test]
fn the_width_of_a_rare_tail_pair_still_counts_inside_the_interval() {
    let q = Rational::new(1, 1_000_000_000_000_000_000).unwrap();
    let grid = [
        (q, 8.0),
        (Rational::new(1, 2).unwrap(), 9.0),
        (Rational::ONE.checked_sub(q).unwrap(), 10.0),
    ];
    // At the median the only loss is from the two distant levels.
    let wis = weighted_interval_score(&grid, 9.0).unwrap();
    assert!(near(wis * 1e18, 4.0 / 3.0), "{wis}");
    for observation in [7.0, 11.0] {
        let wis = weighted_interval_score(&grid, observation).unwrap();
        assert!(near(wis, 4.0 / 3.0), "{wis}");
    }
}

#[test]
fn invalid_levels_and_nonfinite_scores_are_refused() {
    for points in [
        [(0, 1.0), (50, 2.0), (100, 3.0)],
        [(-5, 1.0), (50, 2.0), (105, 3.0)],
    ] {
        let err = weighted_interval_score(&grid(&points), 1.0).unwrap_err();
        assert_eq!(err.code, REPRESENTATION);
    }
    for (median, y) in [
        (f64::NAN, 0.0),
        (0.0, f64::INFINITY),
        (f64::NEG_INFINITY, 0.0),
        (-f64::MAX, f64::MAX),
    ] {
        let err = weighted_interval_score(&grid(&[(50, median)]), y).unwrap_err();
        assert_eq!(err.code, "FCHEM-NUM-NONFINITE");
    }
    let mut lines = Vec::new();
    for level in ["0", "1", "1.000000000000000001"] {
        let copy = Copied::new(&format!("interval-invalid-{level}"));
        copy.edit(MODEL, r#""level":"0.90""#, &format!(r#""level":"{level}""#))
            .reseal();
        let ran = copy.score(MODEL);
        assert_eq!((ran.exit, ran.code()), (2, REPRESENTATION), "{}", ran.line);
        assert_eq!(ran.payload(), &Value::Null);
        lines.push(ran.line);
    }
    assert_valid(&lines);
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

/// fc-bd-001-wwru6: a density of -105 kg/m^3 was scored like any other value.
#[test]
fn a_value_below_zero_is_refused_where_its_quantity_cannot_be_negative() {
    let below = Copied::new("below-zero");
    below.edit("observations.toml", "value = \"105\"", "value = \"-105\"");
    let ran = below.score(MODEL);
    assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
    let what = ran.text("refusal.what").unwrap();
    assert!(what.contains("\"foam-2\" is -105 kg/m^3"), "{what}");
    assert!(what.contains("a density cannot be negative"), "{what}");
    assert!(
        ran.text("refusal.fix").unwrap().contains("sign"),
        "{}",
        ran.line
    );
    // The same value in a unit whose quantity may be negative is scored.
    let signed = Copied::new("below-zero-signed");
    for file in [MODEL, GRID, NULL_1, "observations.toml"] {
        signed.edit(file, "kg/m^3", "J/kg");
    }
    signed.reseal();
    signed.edit("observations.toml", "value = \"105\"", "value = \"-105\"");
    let scored = signed.score(MODEL);
    assert_eq!(scored.exit, 0, "{}", scored.line);
    assert_valid(&[ran.line, scored.line]);
}

#[test]
fn companion_arms_must_agree_on_horizon_and_exposure_class() {
    let control = Copied::new("companion-meta-control");
    for arm in [MODEL, GRID, NULL_1] {
        control
            .edit(
                arm,
                r#""horizon":"synthetic""#,
                r#""horizon":"upon_author_reply_or_2027-06-30""#,
            )
            .edit(
                arm,
                r#""exposure_class":"synthetic""#,
                r#""exposure_class":"article_metadata_only""#,
            );
    }
    control.reseal();
    let mut lines = Vec::new();
    for chosen in [GRID, NULL_1, MODEL] {
        let ran = control.score(chosen);
        assert_eq!(ran.exit, 0, "{chosen}: {}", ran.line);
        let payload = ran.payload();
        assert_eq!(
            payload.at("horizon").and_then(Value::as_str),
            Some("upon_author_reply_or_2027-06-30"),
            "{chosen}"
        );
        assert_eq!(
            payload.at("exposure.class").and_then(Value::as_str),
            Some("article_metadata_only"),
            "{chosen}"
        );
        lines.push(ran.line);
    }

    // Mismatched horizon or exposure_class on any arm must be refused regardless of the arm asked for.
    for (kind, field, old, mismatch) in [
        (
            "horizon",
            "horizon",
            r#""horizon":"synthetic""#,
            r#""horizon":"30d""#,
        ),
        (
            "exposure",
            "threat.exposure_class",
            r#""exposure_class":"synthetic""#,
            r#""exposure_class":"article_metadata_only""#,
        ),
    ] {
        for (arm_label, edited_arm) in [("null0", GRID), ("null1", NULL_1), ("model", MODEL)] {
            let copy = Copied::new(&format!("companion-meta-{kind}-{arm_label}"));
            copy.edit(edited_arm, old, mismatch).reseal();
            for chosen in [GRID, NULL_1, MODEL] {
                let ran = copy.score(chosen);
                assert_eq!(
                    (ran.exit, ran.code()),
                    (2, TARGET),
                    "{kind}/{arm_label} via {chosen}: {}",
                    ran.line
                );
                let what = ran.text("refusal.what").unwrap();
                assert!(
                    what.contains(field),
                    "{kind}/{arm_label} via {chosen}: {what}"
                );
                lines.push(ran.line);
            }
        }
    }

    // Missing, non-text or blank horizon or exposure_class on a companion must fail regardless of the arm asked for.
    for (name, field, old, new) in [
        (
            "horizon-missing",
            "horizon",
            r#""horizon":"synthetic","#,
            "",
        ),
        (
            "horizon-nontext",
            "horizon",
            r#""horizon":"synthetic""#,
            r#""horizon":null"#,
        ),
        (
            "horizon-blank",
            "horizon",
            r#""horizon":"synthetic""#,
            r#""horizon":"   ""#,
        ),
        (
            "exposure-missing",
            "threat.exposure_class",
            r#""exposure_class":"synthetic","#,
            "",
        ),
        (
            "exposure-nontext",
            "threat.exposure_class",
            r#""exposure_class":"synthetic""#,
            r#""exposure_class":null"#,
        ),
        (
            "exposure-empty",
            "threat.exposure_class",
            r#""exposure_class":"synthetic""#,
            r#""exposure_class":"""#,
        ),
        (
            "note-missing",
            "threat.pretraining_note",
            r#""pretraining_note":"Synthetic. Nothing was predicted or measured.","#,
            "",
        ),
    ] {
        let copy = Copied::new(&format!("companion-meta-bad-{name}"));
        copy.edit(NULL_1, old, new).reseal();
        for chosen in [MODEL, NULL_1] {
            let ran = copy.score(chosen);
            assert_eq!(
                (ran.exit, ran.code()),
                (1, USAGE),
                "{name} via {chosen}: {}",
                ran.line
            );
            let what = ran.text("refusal.what").unwrap();
            assert!(what.contains(field), "{name} via {chosen}: {what}");
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

#[test]
fn unit_rejects_empty_and_padded_forms_while_preserving_internal_spaces() {
    let clean = Copied::new("unit-clean-control").reseal().score(MODEL);
    assert_eq!(clean.exit, 0, "{}", clean.line);
    assert_eq!(
        clean.payload().at("unit").and_then(Value::as_str),
        Some("kg/m^3")
    );
    let clean_payload = clean.payload().clone();
    let mut lines = vec![clean.line];

    // Legitimate internal spacing (e.g. "W/(m K)") stays valid, produces identical scores,
    // and still enforces NEVER_NEGATIVE.
    let spaced = Copied::new("unit-internal-space");
    for file in [MODEL, GRID, NULL_1, "observations.toml"] {
        spaced.edit(file, "kg/m^3", "W/(m K)");
    }
    spaced.reseal();
    let spaced_ran = spaced.score(MODEL);
    assert_eq!(spaced_ran.exit, 0, "{}", spaced_ran.line);
    let spaced_payload = spaced_ran.payload();
    assert_eq!(
        spaced_payload.at("unit").and_then(Value::as_str),
        Some("W/(m K)")
    );
    assert_eq!(
        spaced_payload.get("lowest_interval_90"),
        clean_payload.get("lowest_interval_90")
    );
    for i in 0..3 {
        for key in ["arm", "rule", "mean", "interval_90"] {
            let path = format!("scores.{i}.{key}");
            assert_eq!(spaced_payload.at(&path), clean_payload.at(&path), "{path}");
        }
    }
    lines.push(spaced_ran.line);

    let spaced_neg = Copied::new("unit-internal-space-negative");
    for file in [MODEL, GRID, NULL_1, "observations.toml"] {
        spaced_neg.edit(file, "kg/m^3", "W/(m K)");
    }
    spaced_neg
        .reseal()
        .edit("observations.toml", "value = \"105\"", "value = \"-105\"");
    let spaced_neg_ran = spaced_neg.score(MODEL);
    assert_eq!(
        (spaced_neg_ran.exit, spaced_neg_ran.code()),
        (1, USAGE),
        "{}",
        spaced_neg_ran.line
    );
    assert!(
        spaced_neg_ran
            .text("refusal.what")
            .unwrap()
            .contains("thermal conductivity cannot be negative")
    );
    lines.push(spaced_neg_ran.line);

    // Direct reproduction: uniformly padded unit across all arms + observations cannot bypass NEVER_NEGATIVE.
    let padded_all = Copied::new("unit-padded-all-negative");
    for file in [MODEL, GRID, NULL_1, "observations.toml"] {
        padded_all.edit(file, "kg/m^3", "kg/m^3 ");
    }
    padded_all
        .reseal()
        .edit("observations.toml", "value = \"105\"", "value = \"-105\"");
    for chosen in [MODEL, GRID] {
        let ran = padded_all.score(chosen);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, USAGE),
            "padded-all via {chosen}: {}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("resolution.unit"), "{what}");
        lines.push(ran.line);
    }

    for (name, unit) in [("micro", "µm"), ("celsius", "°C")] {
        let copy = Copied::new(&format!("unit-readable-{name}"));
        for file in [MODEL, GRID, NULL_1, "observations.toml"] {
            copy.edit(file, "kg/m^3", unit);
        }
        let ran = copy.reseal().score(MODEL);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        assert_eq!(ran.payload().at("unit").and_then(Value::as_str), Some(unit));
        lines.push(ran.line);
    }

    // A hidden suffix on all arms is just as invalid as padding.
    for (name, bad) in [
        ("leading", " kg/m^3"),
        ("empty", ""),
        ("blank", "   "),
        ("internal-padded", "W/(m K) "),
        ("zero-width", "K\u{200b}"),
        ("direction", "K\u{202e}"),
        ("mark", "K\u{feff}"),
        ("joiner", "kg/m\u{34f}^3"),
        ("filler", "K\u{3164}"),
        ("leading-filler", "K\u{115f}"),
        ("trailing-filler", "K\u{1160}"),
        ("halfwidth", "K\u{ffa0}"),
        ("braille-blank", "K\u{2800}"),
        ("khmer-vowel", "K\u{17b4}"),
        ("free-selector", "K\u{180f}"),
        ("variant", "K\u{fe0f}"),
        ("variant-supplement", "K\u{e01ef}"),
    ] {
        let copy = Copied::new(&format!("unit-res-{name}"));
        for file in [MODEL, GRID, NULL_1, "observations.toml"] {
            copy.edit(file, "kg/m^3", bad);
        }
        copy.reseal();
        let ran = copy.score(MODEL);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, USAGE),
            "res-{name}: {}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("resolution.unit"), "{name}: {what}");
        lines.push(ran.line);
    }

    // Companion-only padded resolution.unit is rejected even when a clean arm is asked.
    let companion = Copied::new("unit-companion-padded");
    companion.edit(NULL_1, "kg/m^3", "kg/m^3 ").reseal();
    let companion_ran = companion.score(MODEL);
    assert_eq!(
        (companion_ran.exit, companion_ran.code()),
        (1, USAGE),
        "{}",
        companion_ran.line
    );
    assert!(
        companion_ran
            .text("refusal.what")
            .unwrap()
            .contains("resolution.unit")
    );
    lines.push(companion_ran.line);

    // Padded or empty observation unit is rejected as schema-invalid even when all forecasts are clean.
    for (name, bad) in [
        ("trailing", "kg/m^3 "),
        ("leading", " kg/m^3"),
        ("empty", ""),
        ("blank", "   "),
    ] {
        let copy = Copied::new(&format!("unit-obs-{name}"));
        copy.edit(
            "observations.toml",
            "unit = \"kg/m^3\"",
            &format!("unit = \"{bad}\""),
        );
        let ran = copy.score(MODEL);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, USAGE),
            "obs-{name}: {}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("unit"), "obs-{name}: {what}");
        lines.push(ran.line);
    }

    assert_valid(&lines);
}

#[test]
fn lowest_interval_90_ties_against_the_true_minimum() {
    let run_near_tie = |name: &str, hi0: &str, hi1: &str, hi_model: &str| {
        let copy = Copied::new(name);
        copy.edit(
            GRID,
            r#""values":["60","80","90","100","120"]"#,
            &format!(r#""values":["60","70","80","85","{hi0}"]"#),
        )
        .edit(NULL_1, r#""hi":"125""#, &format!(r#""hi":"{hi1}""#))
        .edit(NULL_1, r#""lo":"85""#, r#""lo":"60""#)
        .edit(MODEL, r#""hi":"100""#, &format!(r#""hi":"{hi_model}""#))
        .edit(MODEL, r#""lo":"70""#, r#""lo":"60""#)
        .reseal();
        for value in ["82", "104", "105", "64.5"] {
            let old = format!("value = \"{value}\"");
            copy.edit("observations.toml", &old, "value = \"80\"");
        }
        copy.score(MODEL)
    };
    let mut lines = Vec::new();

    // False negative under single-pass anchor: NULL-1 is within 1e-12 of the true minimum (model),
    // but > 1e-12 away from NULL-0 which arrived first.
    let fn_ran = run_near_tie(
        "tie-false-negative",
        "90.00000000003",
        "90.00000000001",
        "89.99999999999",
    );
    assert_eq!(fn_ran.exit, 0, "{}", fn_ran.line);
    let expected = ["NULL-1", "model"].map(|arm| Value::Text(arm.to_owned()));
    let lowest = fn_ran.payload().get("lowest_interval_90");
    assert_eq!(lowest.and_then(Value::as_array), Some(&expected[..]));
    lines.push(fn_ran.line);

    // False positive under single-pass anchor: NULL-1 is > 1e-12 above the true minimum (model),
    // even though both are within 1e-12 of NULL-0 which arrived first.
    let fp_ran = run_near_tie(
        "tie-false-positive",
        "90",
        "90.000000000025",
        "89.999999999975",
    );
    assert_eq!(fp_ran.exit, 0, "{}", fp_ran.line);
    let expected = ["NULL-0", "model"].map(|arm| Value::Text(arm.to_owned()));
    let lowest = fp_ran.payload().get("lowest_interval_90");
    assert_eq!(lowest.and_then(Value::as_array), Some(&expected[..]));
    lines.push(fp_ran.line);

    // Honest control: one strictly lower arm beyond tie tolerance wins alone.
    let clear_ran = run_near_tie("tie-clear-winner", "90", "89", "90");
    assert_eq!(clear_ran.exit, 0, "{}", clear_ran.line);
    let expected = ["NULL-1"].map(|arm| Value::Text(arm.to_owned()));
    let lowest = clear_ran.payload().get("lowest_interval_90");
    assert_eq!(lowest.and_then(Value::as_array), Some(&expected[..]));
    lines.push(clear_ran.line);

    // Zero comparables: no arm contains the 0.90 level, so lowest_interval_90 is empty.
    let none = Copied::new("tie-no-comparable");
    none.edit(
        GRID,
        r#""levels":["0.05","0.25","0.5","0.75","0.95"]"#,
        r#""levels":["0.10","0.25","0.5","0.75","0.90"]"#,
    )
    .edit(NULL_1, r#""level":"0.90""#, r#""level":"0.80""#)
    .edit(MODEL, r#""level":"0.90""#, r#""level":"0.80""#)
    .reseal();
    let none_ran = none.score(MODEL);
    assert_eq!(none_ran.exit, 0, "{}", none_ran.line);
    let payload = none_ran.payload();
    for i in 0..3 {
        assert_eq!(
            payload.at(&format!("scores.{i}.interval_90")),
            Some(&Value::Null),
            "scores.{i}"
        );
    }
    let empty: &[Value] = &[];
    let lowest = payload.get("lowest_interval_90");
    assert_eq!(lowest.and_then(Value::as_array), Some(empty));
    lines.push(none_ran.line);

    assert_valid(&lines);
}

#[test]
fn observation_group_and_id_reject_empty_and_outer_whitespace() {
    let obs = "observations.toml";
    let clean = Copied::new("obs-label-clean").score(MODEL);
    assert_eq!(clean.exit, 0, "{}", clean.line);
    assert_eq!(
        clean
            .payload()
            .at("observations.source")
            .and_then(Value::as_str),
        Some("synthetic example")
    );
    let inner = Copied::new("obs-label-inner-space");
    inner.edit(obs, r#"group = "foam-1""#, r#"group = "foam 1""#);
    inner.edit(obs, r#"id = "foam-1a""#, r#"id = "foam 1a""#);
    let mut lines = Vec::new();
    for chosen in [GRID, NULL_1, MODEL] {
        let ran = inner.score(chosen);
        assert_eq!(ran.exit, 0, "{chosen}: {}", ran.line);
        for part in ["scores", "lowest_interval_90", "observations"] {
            assert_eq!(ran.payload().get(part), clean.payload().get(part));
        }
        lines.push(ran.line);
    }
    lines.push(clean.line);
    // Use the same spelling consistently, even if the name uses no-break
    // spaces. A second spelling must not change the mean or evade uniqueness.
    let spaced = Copied::new("obs-label-consistent-nbsp");
    let spaced = spaced.edit(obs, "foam-1", "foam\u{a0}1").score(MODEL);
    assert_eq!(spaced.exit, 0, "{}", spaced.line);
    assert_eq!(
        spaced.payload().get("scores"),
        inner.score(MODEL).payload().get("scores")
    );
    lines.push(spaced.line);

    let row = |id: &str, group: &str| format!("id = \"{id}\"\ngroup = \"{group}\"");
    for (field, id, group) in [
        ("group", "foam 1b", "foam\u{a0}1"),
        ("id", "foam\u{a0}1a", "foam 1"),
    ] {
        let copy = Copied::new(&format!("obs-alias-{field}"));
        copy.edit(obs, "foam-1", "foam 1");
        copy.edit(obs, &row("foam 1b", "foam 1"), &row(id, group));
        let ran = copy.score(MODEL);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
        assert_eq!(ran.payload(), &Value::Null);
        assert!(
            ran.text("refusal.what")
                .unwrap()
                .contains(&format!("observation {field}"))
        );
        lines.push(ran.line);
    }

    // Change just the second replicate. Letting the extra space or invisible char through would create a fourth group.
    let old = row("foam-1b", "foam-1");
    for (i, bad) in [
        "foam-1 ",
        " foam-1",
        "foam 1\u{a0}",
        "",
        "  ",
        "\u{200b}",
        "\u{3164}",
        "foam\u{200b}1",
        "foam\u{3164}1",
        "foam-1\u{200b}",
        "foam-1\u{3164}",
    ]
    .iter()
    .enumerate()
    {
        for (field, new) in [("group", row("foam-1b", bad)), ("id", row(bad, "foam-1"))] {
            let copy = Copied::new(&format!("obs-{field}-{i}"));
            let ran = copy.edit(obs, &old, &new).score(MODEL);
            assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
            assert_eq!(ran.payload(), &Value::Null, "{field}-{i}: {}", ran.line);
            let what = ran.text("refusal.what").unwrap();
            assert!(what.contains(&format!("observation {field}")), "{what}");
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

#[test]
fn real_fw78_sealed_entries_score_and_enforce_declared_fields() {
    let fw78 = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/delivery/FW-78");
    let seal = fw78.join("SEAL.toml");
    let palle_model = "forecasts/palle-2023__sol-fraction__model.json";
    let palle_null0 = "forecasts/palle-2023__sol-fraction__null0.json";
    let palle_null1 = "forecasts/palle-2023__sol-fraction__null1.json";

    // Honest control against the untouched 42-row FW-78 seal (3-arm and 2-arm entries).
    let control = Copied::fw78_palle("control");
    let palle_obs = control.0.join("observations.toml");
    let mut lines = Vec::new();
    let real_runs = [palle_model, palle_null0, palle_null1].map(|rel| {
        let body = fw78.join(rel);
        let ran = fchem(&[
            "score",
            body.to_str().unwrap(),
            palle_obs.to_str().unwrap(),
            seal.to_str().unwrap(),
        ]);
        assert_eq!(ran.exit, 0, "{rel}: {}", ran.line);
        ran
    });
    for ran in &real_runs {
        for part in ["scores", "lowest_interval_90", "exposure", "horizon"] {
            assert_eq!(ran.payload().get(part), real_runs[0].payload().get(part));
        }
        lines.push(ran.line.clone());
    }
    let serrano_obs = control.0.join("serrano-observations.toml");
    std::fs::write(
        &serrano_obs,
        "schema = \"fchem.forecast-observations.v1\"\nentry_id = \"serrano-2021/bulk-density\"\nmethod_key = \"bulk_density_gravimetric\"\nunit = \"kg/m^3\"\ningested_at = \"2026-12-23T00:00:00Z\"\nsource = \"synthetic test observation\"\n\n[[observation]]\nid = \"d-1\"\ngroup = \"g-1\"\nvalue = \"90\"\n",
    )
    .unwrap();
    let serrano = fchem(&[
        "score",
        fw78.join("forecasts/serrano-2021__bulk-density__null0.json")
            .to_str()
            .unwrap(),
        serrano_obs.to_str().unwrap(),
        seal.to_str().unwrap(),
    ]);
    assert_eq!(serrano.exit, 0, "{}", serrano.line);
    lines.push(serrano.line);

    // Copied 3-arm FW-78 control reproduces the real seal's scores.
    let copy_control = control.score(palle_model);
    assert_eq!(copy_control.exit, 0, "{}", copy_control.line);
    for part in ["scores", "lowest_interval_90", "exposure", "horizon"] {
        assert_eq!(
            copy_control.payload().get(part),
            real_runs[0].payload().get(part)
        );
    }
    lines.push(copy_control.line);

    // Single-field regressions on declared forecast and companion metadata.
    let cases = [
        (
            "guarantee-authority",
            palle_model,
            r#""authority":"Estimated""#,
            r#""authority":"Validated""#,
            2,
            TARGET,
            "guarantee.authority",
        ),
        (
            "guarantee-admitted",
            palle_null0,
            r#""admitted":false"#,
            r#""admitted":true"#,
            2,
            TARGET,
            "guarantee.admitted",
        ),
        (
            "guarantee-grants",
            palle_null1,
            r#""grants":[]"#,
            r#""grants":["G-1"]"#,
            2,
            TARGET,
            "guarantee.grants",
        ),
        (
            "guarantee-scope-mismatch",
            palle_null1,
            r#""scope":"RandomFromFrame""#,
            r#""scope":"FrozenPolicyPicks""#,
            2,
            TARGET,
            "guarantee",
        ),
        (
            "guarantee-omitted-on-companion",
            palle_null0,
            r#""guarantee":{"admitted":false,"authority":"Estimated","grants":[],"scope":"RandomFromFrame","selection_policy":"BD-561-pre-data-lead-request"},"#,
            "",
            2,
            TARGET,
            "guarantee",
        ),
        (
            "commitment-requests-status",
            palle_model,
            r#""requests_status_at_forecast":"QUEUED""#,
            r#""requests_status_at_forecast":"RECEIVED""#,
            2,
            PRESEAL,
            "commitment.requests_status_at_forecast",
        ),
        (
            "commitment-mode",
            palle_null0,
            r#""mode":"PreAccessRegistration""#,
            r#""mode":"PostAccess""#,
            2,
            PRESEAL,
            "commitment.mode",
        ),
        (
            "extraneous-commitment",
            palle_null0,
            r#""mode":"PreAccessRegistration""#,
            r#""mode":"PreAccessRegistration","witnessed":true"#,
            1,
            USAGE,
            "commitment",
        ),
        (
            "unwitnessed-external-mode",
            palle_null1,
            r#""mode":"PreAccessRegistration""#,
            r#""mode":"ExternalTimeWitness""#,
            2,
            PRESEAL,
            "commitment.mode",
        ),
        (
            "commitment-witness-mismatch",
            palle_model,
            r#""witness_status":"unwitnessed""#,
            r#""witness_status":"external_timestamp""#,
            2,
            PRESEAL,
            "commitment.witness_status",
        ),
        (
            "commitment-label",
            palle_null1,
            r#""label":"Estimated, sealed-scored (unwitnessed)""#,
            r#""label":"Validated""#,
            2,
            TARGET,
            "commitment.label",
        ),
        (
            "missingness-promotion",
            palle_model,
            r#""no_population_calibration_promotion":true"#,
            r#""no_population_calibration_promotion":false"#,
            2,
            TARGET,
            "missingness.no_population_calibration_promotion",
        ),
        (
            "missingness-mode-mismatch",
            palle_null0,
            r#""mode":"RestrictedPopulation""#,
            r#""mode":"PartialIdBounds""#,
            2,
            TARGET,
            "missingness",
        ),
        (
            "resolution-doi-mismatch",
            palle_null0,
            r#""doi":"10.3390/polym15051154""#,
            r#""doi":"10.3390/polym99999999""#,
            2,
            TARGET,
            "resolution.doi",
        ),
        (
            "resolution-protocol-mismatch",
            palle_null1,
            r#""protocol_id":"bd561-palle-2023-sol_fraction_solvent_extraction""#,
            r#""protocol_id":"bd561-other""#,
            2,
            TARGET,
            "resolution.protocol_id",
        ),
        (
            "resolution-nonces-mismatch",
            palle_null0,
            r#""nco-oh-0.8""#,
            r#""nco-oh-0.9""#,
            2,
            TARGET,
            "resolution.specimen_nonces",
        ),
        (
            "observation-law-mismatch",
            palle_null1,
            r#""observation_law":"Author-reported sol_fraction_solvent_extraction under protocol conditions recorded in data/chemreg/leads/palle-2023.v1.toml; §8.4 uncertainty components pending author reply.""#,
            r#""observation_law":null"#,
            2,
            TARGET,
            "scoring_target.observation_law",
        ),
        (
            "pretraining-note-mismatch",
            palle_null0,
            r#""pretraining_note":"Open-access 2023 article summary may be within general LLM pretraining; individual sol-fraction replicates and extraction raw weights remain unretrieved.""#,
            r#""pretraining_note":"Summary table inspected before sealing.""#,
            2,
            TARGET,
            "threat.pretraining_note",
        ),
    ];
    for (name, edited, old, new, exit, code, field) in cases {
        let copy = Copied::fw78_palle(name);
        copy.edit(edited, old, new).reseal();
        let pair = if edited == palle_model {
            [palle_model, palle_null0]
        } else {
            [palle_model, edited]
        };
        for chosen in pair {
            let ran = copy.score(chosen);
            assert_eq!(
                (ran.exit, ran.code()),
                (exit, code),
                "{name} via {chosen}: {}",
                ran.line
            );
            assert_eq!(ran.payload(), &Value::Null, "{name} via {chosen}");
            let what = ran.text("refusal.what").unwrap();
            assert!(what.contains(field), "{name} via {chosen}: {what}");
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

#[test]
fn removing_commitments_from_all_arms_cannot_turn_a_registration_into_an_example() {
    let copy = Copied::fw78_palle("stripped-commitment");
    let arms = [
        "forecasts/palle-2023__sol-fraction__model.json",
        "forecasts/palle-2023__sol-fraction__null0.json",
        "forecasts/palle-2023__sol-fraction__null1.json",
    ];
    for arm in arms {
        copy.edit(
            arm,
            r#""commitment":{"label":"Estimated, sealed-scored (unwitnessed)","mode":"PreAccessRegistration","requests_status_at_forecast":"QUEUED","witness_status":"unwitnessed"},"#,
            "",
        );
    }
    let stripped = copy.reseal().score(arms[0]);
    let declared = Copied::new("registration-with-example-files")
        .edit(
            "SEAL.toml",
            "body_count = 3",
            "bead = \"FW-78.03\"\nbody_count = 3",
        )
        .score(MODEL);
    let mut lines = Vec::new();
    for ran in [stripped, declared] {
        assert_eq!((ran.exit, ran.code()), (2, PRESEAL), "{}", ran.line);
        assert!(ran.text("refusal.what").unwrap().contains("commitment"));
        assert_eq!(ran.payload(), &Value::Null);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn optional_seal_summaries_must_match_the_rows_and_the_unwitnessed_label() {
    let mut lines = Vec::new();
    for (name, field, value, exit, code) in [
        ("upgraded-seal", "label", "\"Validated(foam)\"", 2, TARGET),
        ("phantom-post", "post_access_count", "1", 1, USAGE),
        ("negative-post", "post_access_count", "-1", 1, USAGE),
        ("bool-post", "post_access_count", "false", 1, USAGE),
    ] {
        let copy = Copied::new(name);
        copy.edit(
            "SEAL.toml",
            "body_count = 3",
            &format!("body_count = 3\n{field} = {value}"),
        );
        let ran = copy.score(MODEL);
        assert_eq!((ran.exit, ran.code()), (exit, code), "{name}: {}", ran.line);
        assert_eq!(ran.payload(), &Value::Null);
        assert!(
            ran.text("refusal.what").unwrap().contains(field),
            "{}",
            ran.line
        );
        lines.push(ran.line);
    }

    // A truthful count preserves the more specific refusal for the affected arm.
    let mixed = Copied::new("one-post-access-arm");
    mixed
        .edit(
            "SEAL.toml",
            "body_count = 3",
            "body_count = 3\npost_access_count = 1",
        )
        .edit(
            "SEAL.toml",
            "arm = \"model\"\nstatus = \"pre-access\"\nexcluded_from_sealed_scoring = false",
            "arm = \"model\"\nstatus = \"post-access\"\nexcluded_from_sealed_scoring = true",
        )
        .reseal();
    let refused = mixed.score(MODEL);
    assert_eq!(
        (refused.exit, refused.code()),
        (2, PRESEAL),
        "{}",
        refused.line
    );
    lines.push(refused.line);
    assert_valid(&lines);
}

#[test]
fn split_lead_companions_and_blank_provenance_labels_are_refused() {
    let mut lines = Vec::new();
    // Move model to another lead while keeping the same entry_id: scoring NULL-0 must not silently drop model.
    let split = Copied::new("split-lead");
    split
        .edit(
            MODEL,
            r#""lead_id":"synthetic-example""#,
            r#""lead_id":"other-lead""#,
        )
        .edit(
            "SEAL.toml",
            "family = \"model|synthetic|bulk_density_gravimetric\"\nlead_id = \"synthetic-example\"",
            "family = \"model|synthetic|bulk_density_gravimetric\"\nlead_id = \"other-lead\"",
        )
        .reseal();
    for chosen in [GRID, MODEL] {
        let ran = split.score(chosen);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, TARGET),
            "split via {chosen}: {}",
            ran.line
        );
        assert_eq!(ran.payload(), &Value::Null);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("other-lead"), "{what}");
        lines.push(ran.line);
    }

    // Companion pretraining_note mismatch on synthetic example must refuse regardless of asked arm.
    let note = Copied::new("synthetic-note-mismatch");
    note.edit(
        GRID,
        r#""pretraining_note":"Synthetic. Nothing was predicted or measured.""#,
        r#""pretraining_note":"Different disclosure on NULL-0.""#,
    )
    .reseal();
    for chosen in [MODEL, GRID] {
        let ran = note.score(chosen);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, TARGET),
            "note via {chosen}: {}",
            ran.line
        );
        assert_eq!(ran.payload(), &Value::Null);
        assert!(
            ran.text("refusal.what")
                .unwrap()
                .contains("threat.pretraining_note")
        );
        lines.push(ran.line);
    }

    // Empty, dot-dot or duplicate seal file name, duplicate digest, body_count mismatch,
    // blank witness_status, and blank/padded observation source.
    let dup_digest = Copied::new("seal-duplicate-digest");
    let model_text = std::fs::read_to_string(dup_digest.0.join(MODEL)).unwrap();
    let model_digest = format!("b3:{}", document_hash(model_text.as_bytes()).to_hex());
    let dup_seal_path = dup_digest.0.join("SEAL.toml");
    let dup_seal = std::fs::read_to_string(&dup_seal_path).unwrap()
        + &format!(
            "\n[[row]]\nfile = \"shadow__model.json\"\nblake3 = \"{model_digest}\"\nfamily = \"model|synthetic|bulk_density_gravimetric\"\nlead_id = \"other-lead\"\nentry_id = \"other-lead/other\"\narm = \"model\"\nstatus = \"post-access\"\nexcluded_from_sealed_scoring = true\n"
        );
    std::fs::write(
        &dup_seal_path,
        dup_seal.replace("body_count = 3", "body_count = 4"),
    )
    .unwrap();
    let ran = dup_digest.score(MODEL);
    assert_eq!(
        (ran.exit, ran.code()),
        (1, USAGE),
        "dup-digest: {}",
        ran.line
    );
    assert_eq!(ran.payload(), &Value::Null);
    assert!(ran.text("refusal.what").unwrap().contains("same digest"));
    lines.push(ran.line);

    // Padded or empty arms must not bypass duplicate-arm guard or enter lowest_interval_90.
    for (name, extra_arm) in [
        ("padded-model-arm", "model "),
        ("leading-space-arm", " model"),
        ("empty-arm", ""),
    ] {
        let copy = Copied::new(name);
        let extra_file = "synthetic__bulk-density__model2.json";
        let extra_body = std::fs::read_to_string(copy.0.join(MODEL))
            .unwrap()
            .replace(r#""arm":"model""#, &format!(r#""arm":"{extra_arm}""#))
            .replace(r#""lo":"70""#, r#""lo":"64.5""#)
            .replace(r#""hi":"100""#, r#""hi":"105""#);
        std::fs::write(copy.0.join("forecasts").join(extra_file), &extra_body).unwrap();
        let extra_digest = format!("b3:{}", document_hash(extra_body.as_bytes()).to_hex());
        let seal_path = copy.0.join("SEAL.toml");
        let seal_text = std::fs::read_to_string(&seal_path).unwrap()
            + &format!(
                "\n[[row]]\nfile = \"{extra_file}\"\nblake3 = \"{extra_digest}\"\nfamily = \"model|synthetic|bulk_density_gravimetric\"\nlead_id = \"synthetic-example\"\nentry_id = \"synthetic-example/bulk-density\"\narm = \"{extra_arm}\"\nstatus = \"pre-access\"\nexcluded_from_sealed_scoring = false\n"
            );
        std::fs::write(
            &seal_path,
            seal_text.replace("body_count = 3", "body_count = 4"),
        )
        .unwrap();
        copy.reseal();
        let extra_path = format!("forecasts/{extra_file}");
        for chosen in [MODEL, extra_path.as_str()] {
            let ran = copy.score(chosen);
            assert_eq!(
                (ran.exit, ran.code()),
                (1, USAGE),
                "{name} via {chosen}: {}",
                ran.line
            );
            assert_eq!(ran.payload(), &Value::Null, "{name} via {chosen}");
            assert!(
                ran.text("refusal.what")
                    .unwrap()
                    .contains("unsupported arm")
                    && ran
                        .text("refusal.what")
                        .unwrap()
                        .contains(&format!("{extra_arm:?}")),
                "{name} via {chosen}: {}",
                ran.line
            );
            lines.push(ran.line);
        }
    }

    for (name, file, old, new, field) in [
        (
            "seal-empty-file",
            "SEAL.toml",
            r#"file = "synthetic__bulk-density__model.json""#,
            r#"file = """#,
            "invalid seal file name",
        ),
        (
            "seal-dotdot-file",
            "SEAL.toml",
            r#"file = "synthetic__bulk-density__model.json""#,
            r#"file = "..""#,
            "invalid seal file name",
        ),
        (
            "seal-duplicate-file",
            "SEAL.toml",
            r#"file = "synthetic__bulk-density__null1.json""#,
            r#"file = "synthetic__bulk-density__model.json""#,
            "same file",
        ),
        (
            "seal-body-count-mismatch",
            "SEAL.toml",
            "body_count = 3",
            "body_count = 4",
            "body_count",
        ),
        (
            "seal-blank-witness",
            "SEAL.toml",
            r#"witness_status = "unwitnessed""#,
            r#"witness_status = "   ""#,
            "witness_status",
        ),
        (
            "obs-blank-source",
            "observations.toml",
            r#"source = "synthetic example""#,
            r#"source = """#,
            "source",
        ),
        (
            "obs-padded-source",
            "observations.toml",
            r#"source = "synthetic example""#,
            r#"source = "synthetic example ""#,
            "source",
        ),
        (
            "obs-zwsp-only-source",
            "observations.toml",
            r#"source = "synthetic example""#,
            "source = \"\u{200b}\"",
            "source",
        ),
        (
            "obs-filler-only-source",
            "observations.toml",
            r#"source = "synthetic example""#,
            "source = \"\u{3164}\"",
            "source",
        ),
        (
            "obs-zwsp-embedded-source",
            "observations.toml",
            r#"source = "synthetic example""#,
            "source = \"synthetic\u{200b} example\"",
            "source",
        ),
        (
            "obs-filler-embedded-source",
            "observations.toml",
            r#"source = "synthetic example""#,
            "source = \"synthetic\u{3164} example\"",
            "source",
        ),
    ] {
        let copy = Copied::new(name);
        let ran = copy.edit(file, old, new).score(MODEL);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{name}: {}", ran.line);
        assert_eq!(ran.payload(), &Value::Null, "{name}");
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(field), "{name}: {what}");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn unsupported_arms_are_refused_while_two_null_and_model_controls_score() {
    let mut lines = Vec::new();

    // Ordinary 3-arm control (NULL-0, NULL-1, model) scores cleanly.
    let model_control = Copied::new("arm-model-control").reseal().score(MODEL);
    assert_eq!(model_control.exit, 0, "{}", model_control.line);
    let model_arms: Vec<&str> = model_control
        .payload()
        .at("scores")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .map(|row| row.at("arm").and_then(Value::as_str).unwrap())
        .collect();
    assert_eq!(model_arms, ["NULL-0", "NULL-1", "model"]);
    lines.push(model_control.line);

    // Two-null control (NULL-0 and NULL-1 only, matching baseline-only FW-78 entries) scores cleanly.
    let two_null = Copied::new("arm-two-null-control");
    let two_seal_path = two_null.0.join("SEAL.toml");
    let two_seal = std::fs::read_to_string(&two_seal_path).unwrap();
    let mut blocks = two_seal.split("[[row]]");
    let header = blocks
        .next()
        .unwrap()
        .replace("body_count = 3", "body_count = 2");
    let kept: Vec<&str> = blocks
        .filter(|block| !block.contains("arm = \"model\""))
        .collect();
    assert_eq!(kept.len(), 2);
    std::fs::write(
        &two_seal_path,
        format!("{header}[[row]]{}", kept.join("[[row]]")),
    )
    .unwrap();
    two_null.reseal();
    for (chosen, asked_arm) in [(GRID, "NULL-0"), (NULL_1, "NULL-1")] {
        let ran = two_null.score(chosen);
        assert_eq!(ran.exit, 0, "two-null via {chosen}: {}", ran.line);
        let payload = ran.payload();
        assert_eq!(
            payload.at("asked_arm").and_then(Value::as_str),
            Some(asked_arm)
        );
        let arms: Vec<&str> = payload
            .at("scores")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .map(|row| row.at("arm").and_then(Value::as_str).unwrap())
            .collect();
        assert_eq!(arms, ["NULL-0", "NULL-1"]);
        assert!(near(number(payload, "scores.0.interval_90.mean"), 60.0));
        assert!(near(
            number(payload, "scores.1.interval_90.mean"),
            560.0 / 3.0
        ));
        assert_eq!(
            payload.get("lowest_interval_90").and_then(Value::as_array),
            Some(&[Value::Text("NULL-0".to_owned())][..])
        );
        lines.push(ran.line);
    }

    // Re-sealed extra arm outside FW-78.02's closed {model, NULL-0, NULL-1} set must be refused.
    let with_null2 = Copied::new("arm-null2-refused");
    let null2_file = "synthetic__bulk-density__null2.json";
    let null2_body = std::fs::read_to_string(with_null2.0.join(MODEL))
        .unwrap()
        .replace(r#""arm":"model""#, r#""arm":"NULL-2""#)
        .replace(
            r#""family":"model|synthetic|bulk_density_gravimetric""#,
            r#""family":"NULL-2|synthetic|bulk_density_gravimetric""#,
        )
        .replace(r#""lo":"70""#, r#""lo":"64.5""#)
        .replace(r#""hi":"100""#, r#""hi":"105""#);
    std::fs::write(with_null2.0.join("forecasts").join(null2_file), &null2_body).unwrap();
    let null2_digest = format!("b3:{}", document_hash(null2_body.as_bytes()).to_hex());
    let seal_path = with_null2.0.join("SEAL.toml");
    let seal_text = std::fs::read_to_string(&seal_path).unwrap()
        + &format!(
            "\n[[row]]\nfile = \"{null2_file}\"\nblake3 = \"{null2_digest}\"\nfamily = \"NULL-2|synthetic|bulk_density_gravimetric\"\nlead_id = \"synthetic-example\"\nentry_id = \"synthetic-example/bulk-density\"\narm = \"NULL-2\"\nstatus = \"pre-access\"\nexcluded_from_sealed_scoring = false\n"
        );
    std::fs::write(
        &seal_path,
        seal_text.replace("body_count = 3", "body_count = 4"),
    )
    .unwrap();
    with_null2.reseal();
    let null2_path = format!("forecasts/{null2_file}");
    for chosen in [MODEL, null2_path.as_str()] {
        let ran = with_null2.score(chosen);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, USAGE),
            "null2 via {chosen}: {}",
            ran.line
        );
        assert_eq!(ran.payload(), &Value::Null, "null2 via {chosen}");
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what.contains("unsupported arm") && what.contains("\"NULL-2\""),
            "null2 via {chosen}: {what}"
        );
        lines.push(ran.line);
    }

    // Re-sealed renamed model arm outside {model, NULL-0, NULL-1} must be refused regardless of asked arm.
    let named = Copied::new("arm-named-model-refused");
    named
        .edit(MODEL, r#""arm":"model""#, r#""arm":"sr2-meso""#)
        .edit("SEAL.toml", r#"arm = "model""#, r#"arm = "sr2-meso""#)
        .reseal();
    for chosen in [MODEL, GRID] {
        let ran = named.score(chosen);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, USAGE),
            "named via {chosen}: {}",
            ran.line
        );
        assert_eq!(ran.payload(), &Value::Null, "named via {chosen}");
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what.contains("unsupported arm") && what.contains("\"sr2-meso\""),
            "named via {chosen}: {what}"
        );
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn irregular_internal_unit_whitespace_cannot_bypass_never_negative() {
    let mut lines = Vec::new();

    // Honest control: legitimate single-space unit scores cleanly and preserves its unit string.
    let clean_spaced = Copied::new("unit-inner-clean-control");
    for file in [MODEL, GRID, NULL_1, "observations.toml"] {
        clean_spaced.edit(file, "kg/m^3", "W/(m K)");
    }
    let clean_ran = clean_spaced.reseal().score(MODEL);
    assert_eq!(clean_ran.exit, 0, "{}", clean_ran.line);
    assert_eq!(
        clean_ran.payload().at("unit").and_then(Value::as_str),
        Some("W/(m K)")
    );
    lines.push(clean_ran.line);

    // Negative observations match NEVER_NEGATIVE with normalized internal whitespace or Kelvin sign.
    for (name, bad_unit, quantity) in [
        ("double-space-k", "W/(m  K)", "a thermal conductivity"),
        ("nbsp-k", "W/(m\u{a0}K)", "a thermal conductivity"),
        ("double-space-cp", "J/(kg  K)", "a heat capacity"),
        ("kelvin-sign", "\u{212a}", "a temperature in kelvin"),
        ("kelvin-sign-k", "W/(m*\u{212a})", "a thermal conductivity"),
        ("kelvin-sign-cp", "J/(kg \u{212a})", "a heat capacity"),
    ] {
        let copy = Copied::new(&format!("unit-inner-{name}"));
        for file in [MODEL, GRID, NULL_1, "observations.toml"] {
            copy.edit(file, "kg/m^3", bad_unit);
        }
        copy.reseal()
            .edit("observations.toml", "value = \"105\"", "value = \"-105\"");
        let ran = copy.score(MODEL);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{name}: {}", ran.line);
        assert_eq!(ran.payload(), &Value::Null, "{name}");
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what.contains(&format!("{quantity} cannot be negative")),
            "{name}: {what}"
        );
        lines.push(ran.line);
    }

    // Units are NOT merged for target matching: "W/(m K)" forecast vs "W/(m  K)" observations still refuses.
    let unmerged = Copied::new("unit-inner-not-merged");
    for file in [MODEL, GRID, NULL_1] {
        unmerged.edit(file, "kg/m^3", "W/(m K)");
    }
    unmerged
        .reseal()
        .edit("observations.toml", "kg/m^3", "W/(m  K)");
    let unmerged_ran = unmerged.score(MODEL);
    assert_eq!(
        (unmerged_ran.exit, unmerged_ran.code()),
        (2, TARGET),
        "{}",
        unmerged_ran.line
    );
    assert_eq!(unmerged_ran.payload(), &Value::Null);
    assert!(unmerged_ran.text("refusal.what").unwrap().contains("unit"));
    lines.push(unmerged_ran.line);

    // Positive observations with matching double-spaced unit keep the unit verbatim (no silent rewriting).
    let positive = Copied::new("unit-inner-positive-preserved");
    for file in [MODEL, GRID, NULL_1, "observations.toml"] {
        positive.edit(file, "kg/m^3", "W/(m  K)");
    }
    let positive_ran = positive.reseal().score(MODEL);
    assert_eq!(positive_ran.exit, 0, "{}", positive_ran.line);
    assert_eq!(
        positive_ran.payload().at("unit").and_then(Value::as_str),
        Some("W/(m  K)")
    );
    lines.push(positive_ran.line);

    assert_valid(&lines);
}

#[test]
fn witness_status_enforces_fw78_vocabulary_and_labels_unverified_timestamp() {
    let palle_model = "forecasts/palle-2023__sol-fraction__model.json";
    let palle_null0 = "forecasts/palle-2023__sol-fraction__null0.json";
    let palle_null1 = "forecasts/palle-2023__sol-fraction__null1.json";
    let palle_arms = [palle_model, palle_null0, palle_null1];
    let mut lines = Vec::new();

    // Honest unwitnessed control: keeps standard 7 limitations with no external_timestamp note.
    let original = Copied::fw78_palle("witness-control");
    let control = original.score(palle_model);
    assert_eq!(control.exit, 0, "{}", control.line);
    assert_eq!(
        control
            .payload()
            .at("seal.witness_status")
            .and_then(Value::as_str),
        Some("unwitnessed")
    );
    let control_limits = control
        .payload()
        .at("limitations")
        .and_then(Value::as_array)
        .unwrap();
    assert_eq!(control_limits.len(), 7);
    assert!(
        !control_limits
            .iter()
            .filter_map(Value::as_str)
            .any(|s| s.contains("external_timestamp"))
    );
    lines.push(control.line.clone());

    // Resealed positive control: schema-permitted external_timestamp preserves descriptive scoring
    // without minting authority and explicitly marks the witness unverified (UA-16).
    let ext = Copied::fw78_palle("witness-external-timestamp");
    for arm in palle_arms {
        ext.edit(
            arm,
            r#""witness_status":"unwitnessed""#,
            r#""witness_status":"external_timestamp""#,
        );
    }
    ext.edit(
        "SEAL.toml",
        r#"witness_status = "unwitnessed""#,
        r#"witness_status = "external_timestamp""#,
    )
    .reseal();

    // Editing a commitment changes the body of every forecast. Only its digest
    // can change in the score row. Check both identities against the actual files.
    let digest = |copy: &Copied, file: &str| {
        let bytes = std::fs::read(copy.0.join(file)).unwrap();
        Value::Text(format!("b3:{}", document_hash(bytes).to_hex()))
    };
    let root = |copy: &Copied| {
        let seal = std::fs::read_to_string(copy.0.join("SEAL.toml")).unwrap();
        let quoted = seal
            .lines()
            .find_map(|s| s.strip_prefix("root_digest = "))
            .unwrap();
        Value::parse(quoted).unwrap()
    };
    let (before, after) = (root(&original), root(&ext));
    assert_ne!(before, after);
    assert_eq!(control.payload().at("seal.root_blake3"), Some(&before));
    let mut expected = control.payload().get("scores").unwrap().clone();
    let Value::Array(rows) = &mut expected else {
        panic!("scores must list all three arms")
    };
    let files = [
        ("NULL-0", palle_null0),
        ("NULL-1", palle_null1),
        ("model", palle_model),
    ];
    assert_eq!(rows.len(), files.len());
    for (row, (arm, file)) in rows.iter_mut().zip(files) {
        assert_eq!(row.get("arm").and_then(Value::as_str), Some(arm));
        let old = digest(&original, file);
        let new = digest(&ext, file);
        assert_ne!(old, new);
        assert_eq!(row.get("forecast_blake3"), Some(&old));
        let Value::Object(fields) = row else {
            panic!("missing score for {arm}")
        };
        fields
            .iter_mut()
            .find(|(key, _)| key == "forecast_blake3")
            .unwrap()
            .1 = new;
    }
    for chosen in palle_arms {
        let ran = ext.score(chosen);
        assert_eq!(ran.exit, 0, "ext via {chosen}: {}", ran.line);
        assert_eq!(ran.text("claim_class"), Some("Estimated"));
        assert_eq!(ran.envelope.get("admitted"), Some(&Value::Bool(false)));
        assert_eq!(ran.envelope.get("grants"), Some(&Value::Array(Vec::new())));
        let blockers = ran
            .envelope
            .at("passport.blockers")
            .and_then(Value::as_array)
            .unwrap();
        assert!(blockers.contains(&Value::Text("NoSealWitness{ua-16}".to_owned())));
        let payload = ran.payload();
        assert_eq!(
            payload.at("label").and_then(Value::as_str),
            Some("Estimated, sealed-scored (unwitnessed)")
        );
        assert_eq!(
            payload.at("seal.witness_status").and_then(Value::as_str),
            Some("external_timestamp")
        );
        assert_eq!(payload.at("seal.root_blake3"), Some(&after));
        assert_eq!(payload.get("scores"), Some(&expected));
        assert_eq!(
            payload.get("lowest_interval_90"),
            control.payload().get("lowest_interval_90")
        );
        let limits = payload.at("limitations").and_then(Value::as_array).unwrap();
        assert_eq!(limits.len(), 8);
        assert!(limits.iter().filter_map(Value::as_str).any(|s| {
            s.contains("external_timestamp") && s.contains("unverified") && s.contains("UA-16")
        }));
        lines.push(ran.line);
    }

    // Synthetic seal without commitment also accepts external_timestamp descriptively with the note.
    let synth_ext = Copied::new("witness-synth-ext");
    synth_ext.edit(
        "SEAL.toml",
        r#"witness_status = "unwitnessed""#,
        r#"witness_status = "external_timestamp""#,
    );
    let synth_ran = synth_ext.score(MODEL);
    assert_eq!(synth_ran.exit, 0, "{}", synth_ran.line);
    assert_eq!(
        synth_ran
            .payload()
            .at("seal.witness_status")
            .and_then(Value::as_str),
        Some("external_timestamp")
    );
    assert!(
        synth_ran
            .payload()
            .at("limitations")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .any(|s| s.contains("external_timestamp") && s.contains("unverified"))
    );
    lines.push(synth_ran.line);

    // Negative controls: unknown or padded witness_status in SEAL.toml is refused (even unresealed).
    for (name, bad) in [
        ("witnessed", "witnessed"),
        ("rfc3161", "RFC3161-verified"),
        ("padded", "unwitnessed "),
    ] {
        let copy = Copied::new(&format!("witness-seal-{name}"));
        let ran = copy
            .edit(
                "SEAL.toml",
                r#"witness_status = "unwitnessed""#,
                &format!(r#"witness_status = "{bad}""#),
            )
            .score(MODEL);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{name}: {}", ran.line);
        assert_eq!(ran.payload(), &Value::Null, "{name}");
        assert!(ran.text("refusal.what").unwrap().contains("witness_status"));
        lines.push(ran.line);
    }

    // Resealed FW-78 negative controls: unknown commitment/seal status and seal-vs-forecast mismatch.
    let bad_both = Copied::fw78_palle("witness-bad-both");
    for arm in palle_arms {
        bad_both.edit(
            arm,
            r#""witness_status":"unwitnessed""#,
            r#""witness_status":"witnessed""#,
        );
    }
    bad_both
        .edit(
            "SEAL.toml",
            r#"witness_status = "unwitnessed""#,
            r#"witness_status = "witnessed""#,
        )
        .reseal();
    let bad_both_ran = bad_both.score(palle_model);
    assert_eq!(
        (bad_both_ran.exit, bad_both_ran.code()),
        (1, USAGE),
        "{}",
        bad_both_ran.line
    );
    assert_eq!(bad_both_ran.payload(), &Value::Null);
    assert!(
        bad_both_ran
            .text("refusal.what")
            .unwrap()
            .contains("witness_status")
    );
    lines.push(bad_both_ran.line);

    let bad_comm = Copied::fw78_palle("witness-bad-companion");
    bad_comm
        .edit(
            palle_null1,
            r#""witness_status":"unwitnessed""#,
            r#""witness_status":"witnessed""#,
        )
        .reseal();
    let bad_comm_ran = bad_comm.score(palle_model);
    assert_eq!(
        (bad_comm_ran.exit, bad_comm_ran.code()),
        (1, USAGE),
        "{}",
        bad_comm_ran.line
    );
    assert_eq!(bad_comm_ran.payload(), &Value::Null);
    assert!(
        bad_comm_ran
            .text("refusal.what")
            .unwrap()
            .contains("commitment.witness_status")
    );
    lines.push(bad_comm_ran.line);

    let mismatch = Copied::fw78_palle("witness-seal-mismatch");
    mismatch.edit(
        "SEAL.toml",
        r#"witness_status = "unwitnessed""#,
        r#"witness_status = "external_timestamp""#,
    );
    let mismatch_ran = mismatch.score(palle_model);
    assert_eq!(
        (mismatch_ran.exit, mismatch_ran.code()),
        (2, PRESEAL),
        "{}",
        mismatch_ran.line
    );
    assert_eq!(mismatch_ran.payload(), &Value::Null);
    assert!(
        mismatch_ran
            .text("refusal.what")
            .unwrap()
            .contains("commitment.witness_status")
    );
    lines.push(mismatch_ran.line);

    assert_valid(&lines);
}

#[test]
fn lead_id_rejects_padded_whitespace_and_invisible_keys() {
    let palle_model = "forecasts/palle-2023__sol-fraction__model.json";
    let palle_null0 = "forecasts/palle-2023__sol-fraction__null0.json";
    let palle_null1 = "forecasts/palle-2023__sol-fraction__null1.json";
    let palle_arms = [palle_model, palle_null0, palle_null1];
    let mut lines = Vec::new();

    let clean = Copied::fw78_palle("lead-id-clean").score(palle_model);
    assert_eq!(clean.exit, 0, "{}", clean.line);
    lines.push(clean.line);

    for (name, bad) in [
        ("trailing-space", "palle-2023 "),
        ("internal-space", "palle 2023"),
        ("zero-width", "palle-2023\u{200b}"),
        ("filler", "palle-2023\u{3164}"),
    ] {
        let copy = Copied::fw78_palle(&format!("lead-id-{name}"));
        let json_new = format!(r#""lead_id":"{bad}""#);
        let toml_new = format!("lead_id = \"{bad}\"");
        for arm in palle_arms {
            copy.edit(arm, r#""lead_id":"palle-2023""#, &json_new);
        }
        copy.edit("SEAL.toml", r#"lead_id = "palle-2023""#, &toml_new)
            .reseal();
        let ran = copy.score(palle_model);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{name}: {}", ran.line);
        assert_eq!(ran.payload(), &Value::Null);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("lead_id"), "{name}: {what}");
        lines.push(ran.line);
    }

    assert_valid(&lines);
}

#[test]
fn seal_rejects_mixed_lead_access_and_malformed_sibling_status() {
    fn refusal_what<'a>(label: &str, ran: &'a Ran) -> &'a str {
        assert_eq!(ran.payload(), &Value::Null, "{label}: {}", ran.line);
        ran.text("refusal.what").unwrap()
    }

    let sibling_file = "synthetic__sibling__model.json";
    let with_sibling = |name: &str,
                        lead_id: &str,
                        entry_id: &str,
                        status: &str,
                        exclusion_line: Option<&str>,
                        post_access_count: usize| {
        let copy = Copied::new(name);
        let body = std::fs::read_to_string(copy.0.join(MODEL))
            .unwrap()
            .replace(
                r#""entry_id":"synthetic-example/bulk-density""#,
                &format!(r#""entry_id":"{entry_id}""#),
            )
            .replace(
                r#""lead_id":"synthetic-example""#,
                &format!(r#""lead_id":"{lead_id}""#),
            );
        std::fs::write(copy.0.join("forecasts").join(sibling_file), &body).unwrap();
        let digest = format!("b3:{}", document_hash(body.as_bytes()).to_hex());
        let exclusion = exclusion_line
            .map(|line| format!("{line}\n"))
            .unwrap_or_default();
        let seal_path = copy.0.join("SEAL.toml");
        let seal_text = std::fs::read_to_string(&seal_path).unwrap().replace(
            "body_count = 3",
            &format!("body_count = 4\npost_access_count = {post_access_count}"),
        ) + &format!(
            "\n[[row]]\nfile = \"{sibling_file}\"\nblake3 = \"{digest}\"\nfamily = \"model|synthetic|bulk_density_gravimetric\"\nlead_id = \"{lead_id}\"\nentry_id = \"{entry_id}\"\narm = \"model\"\nstatus = \"{status}\"\n{exclusion}"
        );
        std::fs::write(&seal_path, seal_text).unwrap();
        copy.reseal();
        copy
    };

    let mut lines = Vec::new();
    let expected_lowest = [Value::Text("NULL-0".to_owned())];

    // Honest controls: a consistent pre-access sibling on the same lead, and a validly excluded
    // post-access sibling on a different lead, both leave the requested entry scorable.
    for (name, lead_id, entry_id, status, exclusion, post_access_count) in [
        (
            "sibling-same-lead-pre-control",
            "synthetic-example",
            "synthetic-example/sibling-prop",
            "pre-access",
            "excluded_from_sealed_scoring = false",
            0,
        ),
        (
            "sibling-other-lead-post-control",
            "other-lead",
            "other-lead/sibling-prop",
            "post-access",
            "excluded_from_sealed_scoring = true",
            1,
        ),
    ] {
        let copy = with_sibling(
            name,
            lead_id,
            entry_id,
            status,
            Some(exclusion),
            post_access_count,
        );
        let ran = copy.score(MODEL);
        assert_eq!((ran.exit, ran.code()), (0, "none"), "{name}: {}", ran.line);
        assert_eq!(
            ran.payload()
                .at("lowest_interval_90")
                .and_then(Value::as_array),
            Some(&expected_lowest[..]),
            "{name}: {}",
            ran.line
        );
        lines.push(ran.line);
    }

    // 1. Contradictory multi-entry lead: requested entry is pre-access while an unrequested sibling
    //    on the same lead_id is post-access (with truthful root_digest and post_access_count = 1).
    let mixed_lead = with_sibling(
        "sibling-same-lead-post-contradiction",
        "synthetic-example",
        "synthetic-example/sibling-prop",
        "post-access",
        Some("excluded_from_sealed_scoring = true"),
        1,
    );
    for chosen in [MODEL, GRID] {
        let ran = mixed_lead.score(chosen);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, PRESEAL),
            "{chosen}: {}",
            ran.line
        );
        let what = refusal_what("mixed-lead", &ran);
        assert!(
            what.contains("synthetic-example") && what.contains("both pre-access and post-access"),
            "mixed-lead via {chosen}: {what}"
        );
        lines.push(ran.line);
    }

    // 2. Post-access unrequested sibling on another lead with false, non-boolean, or omitted
    //    excluded_from_sealed_scoring (truthful root_digest and post_access_count = 1).
    for (name, exclusion_line, usage_only) in [
        (
            "sibling-post-false-exclusion",
            Some("excluded_from_sealed_scoring = false"),
            false,
        ),
        (
            "sibling-post-nonbool-exclusion",
            Some(r#"excluded_from_sealed_scoring = "true""#),
            true,
        ),
        ("sibling-post-missing-exclusion", None, true),
    ] {
        let copy = with_sibling(
            name,
            "other-lead",
            "other-lead/sibling-prop",
            "post-access",
            exclusion_line,
            1,
        );
        let ran = copy.score(MODEL);
        let expected = if usage_only { (1, USAGE) } else { (2, PRESEAL) };
        assert_eq!((ran.exit, ran.code()), expected, "{name}: {}", ran.line);
        let what = refusal_what(name, &ran);
        assert!(
            what.contains("excluded_from_sealed_scoring") && what.contains(sibling_file),
            "{name}: {what}"
        );
        lines.push(ran.line);
    }

    // 3. Invalid status vocabulary on an unrequested sibling (truthful root_digest,
    //    post_access_count = 0 so it cannot fail on a stale summary count).
    for (name, bad_status) in [
        ("sibling-status-padded", "post-access "),
        ("sibling-status-upper", "POST-ACCESS"),
        ("sibling-status-unknown", "replied"),
    ] {
        let copy = with_sibling(
            name,
            "other-lead",
            "other-lead/sibling-prop",
            bad_status,
            Some("excluded_from_sealed_scoring = true"),
            0,
        );
        let ran = copy.score(MODEL);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{name}: {}", ran.line);
        let what = refusal_what(name, &ran);
        assert!(
            what.contains("invalid status")
                && what.contains(bad_status)
                && what.contains(sibling_file),
            "{name}: {what}"
        );
        lines.push(ran.line);
    }

    assert_valid(&lines);
}

#[test]
fn entry_id_and_family_reject_invisible_and_whitespace_labels() {
    let arms = [(MODEL, "model"), (GRID, "NULL-0"), (NULL_1, "NULL-1")];
    let entry = "synthetic-example/bulk-density";
    let mut lines = Vec::new();

    // Ordinary synthetic positive control scores cleanly with intact entry_id and family labels.
    let clean = Copied::new("entry-family-clean").reseal().score(MODEL);
    assert_eq!((clean.exit, clean.code()), (0, "none"), "{}", clean.line);
    assert_eq!(
        clean.payload().at("entry_id").and_then(Value::as_str),
        Some(entry)
    );
    lines.push(clean.line);

    // 1. entry_id with invisible U+200B or whitespace across all inputs, and in observations alone
    //    with an otherwise clean seal, must be refused as schema-invalid (exit 1).
    let (old_json, old_toml, old_obs) = (
        format!(r#""entry_id":"{entry}""#),
        format!(r#"entry_id = "{entry}""#),
        format!("\"{entry}\""),
    );
    for (name, bad) in [
        ("zwsp-only", "\u{200b}".to_owned()),
        ("zwsp-suffix", format!("{entry}\u{200b}")),
        ("whitespace-only", "   ".to_owned()),
        ("trailing-space", format!("{entry} ")),
    ] {
        let (new_json, new_toml) = (
            format!(r#""entry_id":"{bad}""#),
            format!(r#"entry_id = "{bad}""#),
        );
        for (scope, edit_seal) in [("all", true), ("obs", false)] {
            let copy = Copied::new(&format!("entry-id-{scope}-{name}"));
            if edit_seal {
                for (arm, _) in arms {
                    copy.edit(arm, &old_json, &new_json);
                }
                copy.edit("SEAL.toml", &old_toml, &new_toml).reseal();
            }
            copy.edit("observations.toml", &old_obs, &format!("\"{bad}\""));
            let ran = copy.score(MODEL);
            let tag = format!("entry_id/{scope}/{name}");
            assert_eq!((ran.exit, ran.code()), (1, USAGE), "{tag}: {}", ran.line);
            assert_eq!(ran.payload(), &Value::Null, "{tag}: {}", ran.line);
            let what = ran.text("refusal.what").unwrap();
            assert!(what.contains("entry_id"), "{tag}: {what}");
            if !edit_seal {
                assert!(what.contains("observations.toml"), "{tag}: {what}");
            }
            lines.push(ran.line);
        }
    }

    // 2. family with invisible U+200B or whitespace across all forecast bodies and SEAL.toml
    //    (re-sealed with truthful digests and root_digest) must be refused as schema-invalid.
    for (name, replace_whole, token) in [
        ("zwsp-only", true, "\u{200b}"),
        ("zwsp-suffix", false, "\u{200b}"),
        ("whitespace-only", true, "   "),
        ("trailing-space", false, " "),
    ] {
        let copy = Copied::new(&format!("family-all-{name}"));
        for (arm, prefix) in arms {
            let orig = format!("{prefix}|synthetic|bulk_density_gravimetric");
            let bad = if replace_whole {
                token.to_owned()
            } else {
                format!("{orig}{token}")
            };
            copy.edit(
                arm,
                &format!(r#""family":"{orig}""#),
                &format!(r#""family":"{bad}""#),
            );
            copy.edit(
                "SEAL.toml",
                &format!(r#"family = "{orig}""#),
                &format!(r#"family = "{bad}""#),
            );
        }
        let ran = copy.reseal().score(MODEL);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, USAGE),
            "family/{name}: {}",
            ran.line
        );
        assert_eq!(ran.payload(), &Value::Null, "family/{name}: {}", ran.line);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("family"), "family/{name}: {what}");
        lines.push(ran.line);
    }

    assert_valid(&lines);
}

#[test]
fn malformed_score_cli_refuses_usage_before_capturing_missing_input() {
    let missing_path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "fchem-score-never-created-{}.json",
        std::process::id()
    ));
    assert!(!missing_path.exists(), "{}", missing_path.display());
    let missing = missing_path.to_str().unwrap();
    assert!(!missing.starts_with('-'), "{missing}");
    let obs = format!("{INPUTS}/observations.toml");
    let seal = format!("{INPUTS}/SEAL.toml");
    let usage_fix = "Usage: fchem score FORECAST.json OBSERVATIONS.toml SEAL.toml";

    let run_raw = |args: &[&str]| run::fchem_exact(args, None);

    let mut lines = Vec::new();
    let arity_what = "score takes a forecast, its observations and the seal";
    for (name, args, expected_what) in [
        ("arity-one", vec!["score", missing], arity_what),
        ("arity-two", vec!["score", missing, &obs], arity_what),
        ("arity-with-stdin", vec!["score", missing, "-"], arity_what),
        (
            "bad-option-after-stdin",
            vec!["score", "-", "--bad", missing],
            "unknown option --bad",
        ),
        (
            "bad-option-before-stdin",
            vec!["score", missing, "-x", "-"],
            "unknown option -x",
        ),
        (
            "arity-four",
            vec!["score", missing, &obs, &seal, "extra"],
            arity_what,
        ),
        (
            "single-dash-unknown",
            vec!["score", missing, "-x", &seal],
            "unknown option -x",
        ),
        (
            "single-dash-help-nonlast",
            vec!["score", missing, "-h", &seal],
            "unknown option -h",
        ),
        (
            "double-dash-unknown",
            vec!["score", missing, "--unknown", &seal],
            "unknown option --unknown",
        ),
        (
            "double-dash-help-nonlast",
            vec!["score", missing, "--help", &seal],
            "unknown option --help",
        ),
        (
            "separator-double-dash",
            vec!["score", missing, "--", "--", &seal],
            "unknown option --",
        ),
        (
            "separator-global-flag",
            vec!["score", missing, "--", "--json", &seal],
            "unknown option --json",
        ),
        (
            "separator-extra-arity",
            vec!["score", missing, &obs, "--", "--format", "json"],
            arity_what,
        ),
    ] {
        let ran = run_raw(&args);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{name}: {}", ran.line);
        assert_eq!(ran.text("claim_class"), Some("Refused"), "{name}");
        assert_eq!(ran.payload(), &Value::Null, "{name}");
        assert_eq!(ran.envelope.get("passport"), Some(&Value::Null), "{name}");
        let what = ran.text("refusal.what").unwrap();
        assert_eq!(what, expected_what, "{name}: {}", ran.line);
        assert!(
            !what.contains("cannot read") && !what.contains(missing),
            "{name}: {what}"
        );
        assert_eq!(
            ran.text("refusal.fix"),
            Some(usage_fix),
            "{name}: {}",
            ran.line
        );
        lines.push(ran.line);
    }

    let stdin = run_raw(&["score", missing, "-", &seal]);
    assert_eq!((stdin.exit, stdin.code()), (1, USAGE), "{}", stdin.line);
    assert_eq!(
        stdin.text("refusal.what"),
        Some("`fchem score` does not read standard input")
    );
    lines.push(stdin.line);

    let help = run_raw(&["score", missing, "--help"]);
    assert_eq!(help.exit, 0, "{}", help.line);
    lines.push(help.line);

    // Positive controls: well-formed 3-argument invocations (plain and after `--`) reach source
    // capture and refuse on the missing first file.
    let unread = format!("cannot read {missing}: ");
    for (name, args) in [
        ("control-missing-first", vec!["score", missing, &obs, &seal]),
        (
            "control-separator-missing-first",
            vec!["score", "--", missing, &obs, &seal],
        ),
    ] {
        let ran = run_raw(&args);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{name}: {}", ran.line);
        assert_eq!(ran.text("claim_class"), Some("Refused"), "{name}");
        assert_eq!(ran.payload(), &Value::Null, "{name}");
        assert_eq!(ran.envelope.get("passport"), Some(&Value::Null), "{name}");
        let what = ran.text("refusal.what").unwrap();
        assert!(what.starts_with(&unread), "{name}: {what}");
        assert_eq!(
            ran.text("refusal.fix"),
            Some("Check the path."),
            "{name}: {}",
            ran.line
        );
        lines.push(ran.line);
    }

    assert!(!missing_path.exists(), "{}", missing_path.display());
    assert_valid(&lines);
}
