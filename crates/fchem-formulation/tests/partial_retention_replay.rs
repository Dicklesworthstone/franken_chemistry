//! Sourced retention fractions beside the unchanged recipe and counted weighings.
#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../examples/recipe.rs"]
mod cli;

use fchem_formulation::basis::weighed::{BalanceSelection, JointSampleReceipt};
use fchem_formulation::recipe::weighed::WeighedBatchInput;
use fchem_formulation::{Rational, RecipeDecl};
use std::collections::{BTreeMap, BTreeSet};

const RECIPE: &str = include_str!("data/recipes/illustrative-2k-pu-a.toml");
const RECORD: &str = include_str!("data/weighings/illustrative-2k-pu-a.toml");
const RECIPE_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/recipes/illustrative-2k-pu-a.toml"
);

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}
fn record(fraction: &str, source: &str) -> String {
    format!(
        "{RECORD}\n[article.partial_retention.solvent]\nfraction = \"{fraction}\"\nsource = \"{source}\"\n"
    )
}
fn batch(record: &str) -> WeighedBatchInput {
    WeighedBatchInput::from_toml(&RecipeDecl::from_toml(RECIPE).unwrap(), record).unwrap()
}
fn readings() -> BTreeMap<String, Rational> {
    [
        ("polyester_diol", "70"),
        ("triol", "10"),
        ("solvent", "40"),
        ("catalyst", "0.05"),
        ("water", "0.06"),
        ("hdi_trimer", "41.5"),
    ]
    .into_iter()
    .map(|(name, mass)| (name.into(), q(mass)))
    .collect()
}
fn run(record: &str, options: &str) -> cli::CliOutcome {
    let mut args = vec!["weighed".into(), RECIPE_PATH.into(), "-".into()];
    args.extend(options.split_ascii_whitespace().map(str::to_owned));
    cli::execute(&args, &mut record.as_bytes())
}

#[test]
fn source_document_drives_partial_loss_and_preserves_the_recipe() {
    let text = record("1/4", "synthetic residual-solvent premise");
    let input = batch(&text);
    let legacy = batch(RECORD);
    assert_eq!(input.compiled.id(), legacy.compiled.id());
    assert_eq!(input.feed.programmed_g(), legacy.feed.programmed_g());
    let article = input.article.as_ref().unwrap().bind(&input.feed).unwrap();
    let point = article
        .evaluate(&readings(), q("125"), q("1"), q("0"))
        .unwrap();
    // Independently: feed=161.61, article=125, solvent out=40*(1-1/4)=30 g.
    assert_eq!(point.net_loss_g, q("36.61"));
    assert_eq!(point.outgoing_mass_g["solvent"], q("30"));
    assert_eq!(point.retained_mass_g["solvent"], q("10"));
    assert_eq!(point.unassigned_loss_g, q("6.61"));
    assert_eq!(point.retained_fractions["solvent"], q("2/25"));
    assert_eq!(point.remainder_fraction, q("2099/2500"));
    let out = run(
        &text,
        "--balance-point 1 0 selected \
        --feed-reading polyester_diol 70 --feed-reading triol 10 --feed-reading solvent 40 \
        --feed-reading catalyst 0.05 --feed-reading water 0.06 --feed-reading hdi_trimer 41.5 \
        --article-reading 125",
    );
    assert_eq!(out.exit_code, 0, "{}", out.output);
    for field in [
        r#""retention_source":"synthetic residual-solvent premise","retained_input_fraction":"1/4","conditional":true"#,
        r#""unassigned_net_loss_g":"661/100""#,
        r#""net_loss_g":"3661/100""#,
        r#""slot":"solvent","fraction":"2/25","retained_mass_g":"10","outgoing_mass_g":"30""#,
        r#""admitted":false"#,
    ] {
        assert!(
            out.output.contains(field),
            "missing {field}: {}",
            out.output
        );
    }
}

#[test]
fn counted_articles_average_retained_shares_and_replay_all_retention_premises() {
    let input = batch(&record("1/4", "synthetic retention A"));
    let sample = JointSampleReceipt {
        weighing: input.feed.record().clone(),
        source: "synthetic counted articles".into(),
        observations: [("first", 1), ("second", 3)]
            .into_iter()
            .map(|(name, n)| {
                (
                    BalanceSelection {
                        source: name.into(),
                        scale: q("1"),
                        offset_g: q("0"),
                        readings_g: readings(),
                    },
                    n,
                )
            })
            .collect(),
    };
    let state = input
        .feed
        .joint_support()
        .realize(None, Some(sample))
        .unwrap();
    let law = state.law().unwrap();
    let article = input.article.as_ref().unwrap().bind(&input.feed).unwrap();
    let final_readings = BTreeMap::from([("first".into(), q("124")), ("second".into(), q("126"))]);
    let finished = law.finish_article(&article, &final_readings).unwrap();
    let members = BTreeSet::from(["solvent".into()]);
    // (10/124 + 3*10/126)/4, not pooled retained mass / pooled article mass.
    assert_eq!(
        finished.mean_retained_fraction(&members).unwrap(),
        q("415/5208")
    );
    assert_ne!(
        finished.mean_retained_fraction(&members).unwrap(),
        q("20/251")
    );
    let bytes = finished.to_replay_bytes();
    let replay = law.replay_article(&article, &bytes).unwrap();
    assert_eq!(replay.to_replay_bytes(), bytes);
    assert_eq!(
        replay.mean_retained_fraction(&members).unwrap(),
        q("415/5208")
    );
    for changed in [
        record("1/2", "synthetic retention A"),
        record("1/4", "synthetic retention B"),
        RECORD.into(),
    ] {
        let alternate = batch(&changed);
        let other = alternate
            .article
            .as_ref()
            .unwrap()
            .bind(&alternate.feed)
            .unwrap();
        assert!(law.replay_article(&other, &bytes).is_err());
    }
    assert!(
        finished
            .mean_retained_fraction(&BTreeSet::from(["water".into()]))
            .is_err()
    );
}

#[test]
fn malformed_or_inconsistent_retention_refuses_before_any_report() {
    let valid = record("1/4", "synthetic retention");
    let cases = [
        record("-1/4", "synthetic retention"),
        record("5/4", "synthetic retention"),
        record("1/4", " "),
        record("0", "all solvent removed, contradicting final mass"),
        valid.replace("partial_retention.solvent", "partial_retention.catalyst"),
        valid.replace("partial_retention.solvent", "partial_retention.absent"),
        valid.replace("fraction = \"1/4\"", "fraction = [\"1/5\", \"1/3\"]"),
        valid.replace(
            "source = \"synthetic retention\"",
            "unexpected = \"synthetic retention\"",
        ),
    ];
    for text in cases {
        let out = run(&text, "");
        assert_eq!(out.exit_code, 2, "{}", out.output);
        assert!(!out.output.contains("\"ok\":true"));
        assert!(!out.output.contains("fraction_projection"));
    }
    let complete = run(&record("1", "explicit full solvent retention"), "");
    assert_eq!(complete.exit_code, 0, "{}", complete.output);
}
