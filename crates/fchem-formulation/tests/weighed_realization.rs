//! ADR-090 and INV-DATA-90. Exercise the feed and finished article on the
//! same balance, with a synthetic conversion and retention history. This
//! checks conservation conditional on that history, never PU kinetics.
mod support;

use fchem_formulation::basis::weighed::{
    ArticleRecord, BalanceCalibration, WeighedFeed, WeighingRecord,
};
use fchem_formulation::{
    FoamComposition, FormulationResult, Rational as R, RationalInterval as I, RecipeDecl,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Input, Log, Rng, input_of, master_seed, q};

const RECIPE: &str = include_str!("data/recipes/illustrative-visco-pcm-b.toml");

#[test]
fn a_shared_calibration_and_loss_history_change_the_article_but_never_the_command() {
    let started = Instant::now();
    let spec = RecipeDecl::from_toml(RECIPE)
        .unwrap()
        .compile()
        .unwrap()
        .spec;
    let command = spec.id();
    let original = spec.amounts().clone();
    // Independent batch readings, in centigrams. Never derive the command from these.
    let center = BTreeMap::from([
        ("polyol_a", 7000),
        ("polyol_b", 3000),
        ("deoa", 50),
        ("water", 180),
        ("catalysts", 30),
        ("surfactant", 100),
        ("mpcm", 1500),
        ("pmdi", 4640),
    ]);
    let indicated_g = center
        .iter()
        .map(|(&k, &v)| {
            (
                k.to_owned(),
                I::new(R::new(v - 1, 100).unwrap(), R::new(v + 1, 100).unwrap()).unwrap(),
            )
        })
        .collect();
    let feed = WeighedFeed::bind(
        &spec,
        WeighingRecord {
            formulation: command,
            programmed_total_g: R::integer(165),
            indicated_g,
            source: "illustrative dispenses".into(),
            calibration: BalanceCalibration {
                source: "common synthetic calibration".into(),
                scale: I::new(q("0.999"), q("1.001")).unwrap(),
                offset_g: I::new(q("-0.001"), q("0.001")).unwrap(),
            },
        },
    )
    .unwrap();
    let article = feed
        .finish_article(ArticleRecord {
            feed_source: feed.record().source.clone(),
            calibration_source: feed.record().calibration.source.clone(),
            source: "synthetic finished article".into(),
            indicated_g: I::new(R::integer(160), R::integer(164)).unwrap(),
            retained_slots: BTreeMap::from([("mpcm".into(), "assume intact capsules".into())]),
        })
        .unwrap();
    let seed = master_seed(55401);
    let mut rng = Rng::new(seed);
    const CASES: usize = 1000;
    let mut first = None;
    let mut varied = false;
    for case in 0..CASES {
        let mut check = || -> FormulationResult<bool> {
            let mut readings = BTreeMap::new();
            for (&k, &v) in &center {
                readings.insert(k.to_owned(), R::new(v + rng.below(3) as i128 - 1, 100)?);
            }
            let scale = R::new(999 + rng.below(3) as i128, 1000)?;
            let offset = R::new(rng.below(3) as i128 - 1, 1000)?;
            let batch = feed.evaluate(&readings, scale, offset)?;
            let extent = R::new(60 + rng.below(31) as i128, 1000)?;
            let retained = R::new(rng.below(41) as i128, 100)?;
            let share = R::new(80 + rng.below(11) as i128, 100)?;
            let loss = q("44.009")
                .checked_mul(extent)?
                .checked_mul(R::ONE.checked_sub(retained)?)?;
            let reading = batch
                .total_g
                .checked_sub(loss)?
                .checked_sub(offset)?
                .checked_div(scale)?;
            let measured = article.evaluate(&readings, reading, scale, offset)?;
            let foam = FoamComposition::new(
                command,
                batch.total_g,
                batch.mass_g["mpcm"],
                I::point(loss),
                I::point(share),
            )?;
            let p = foam.evaluate(loss, share)?;
            let capsule = measured.retained_fractions["mpcm"];
            varied |= *first.get_or_insert(p.core_fraction) != p.core_fraction;
            Ok(measured.net_loss_g == loss
                && p.final_mass_g == measured.article_mass_g
                && p.capsule_fraction == capsule
                && p.core_fraction == capsule.checked_mul(share)?
                && p.matrix_fraction == measured.remainder_fraction
                && article.bounds().net_loss_g.contains(loss)
                && article.bounds().retained_fractions["mpcm"].contains(capsule)
                && foam.formulation_id() == command
                && feed.record().formulation == command
                && spec.amounts() == &original
                && spec.id() == command)
        };
        let result = check();
        assert!(
            matches!(result, Ok(true)),
            "seed={seed} case={case} before={command:?} after={:?} result={result:?}",
            spec.id()
        );
    }
    assert!(
        varied,
        "seed={seed} produced a constant realized core fraction"
    );
    let mut log = Log::new("weighed_realization.jsonl", "BD-554.01");
    log.record(
        "weighed-article-identity",
        vec![
            ("recipe".into(), input_of(RECIPE)),
            ("seed".into(), Input::Seed(seed)),
            ("cases".into(), input_of(&CASES.to_string())),
            (
                "generator".into(),
                input_of(include_str!("weighed_realization.rs")),
            ),
        ],
        vec![("cases".into(), CASES.to_string())],
        "PASS",
        None,
        started,
    );
    log.emit();
}
