//! Exact checks on the illustrative §31.6 batch. These exercise conditional
//! arithmetic only. The generated points do not define a probability law.
mod support;

use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::basis::weighed::{BalanceCalibration, WeighedFeed, WeighingRecord};
use fchem_formulation::recipe::RecipePuContext;
use fchem_formulation::{
    FoamComposition, FoamGasSupport, QuantityInput, RecipeDecl, WaterReaction,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Input, Log, Rng, input_of, master_seed, q};

const FOAM: &str = include_str!("data/recipes/illustrative-visco-pcm-b.toml");

#[test]
fn final_mass_must_be_strictly_positive_on_the_closed_support() {
    let id = RecipeDecl::from_toml(FOAM)
        .unwrap()
        .compile()
        .unwrap()
        .spec
        .id();
    let make = |feed, loss| {
        FoamComposition::new(
            id,
            feed,
            R::ZERO,
            I::new(R::ZERO, loss).unwrap(),
            I::point(R::ONE),
        )
    };
    for (feed, loss) in [(R::ZERO, R::ZERO), (R::ONE, R::ONE), (R::ONE, q("1.01"))] {
        let err = make(feed, loss).unwrap_err();
        assert_eq!(err.code, RefusalCode::CompositionEnclosure);
        assert!(err.next_actions.iter().any(|a| a.contains("loss support")));
    }
    let valid = make(R::ONE, q("0.999")).unwrap();
    assert_eq!(valid.marginals().unwrap().final_mass_g.lo(), q("0.001"));
    assert_eq!(
        valid.evaluate(q("0.999"), R::ONE).unwrap().matrix_fraction,
        R::ONE
    );
    // A surviving article too small for its capsule is a distinct closure error.
    let err = FoamComposition::new(id, R::ONE, q("0.2"), I::point(q("0.9")), I::point(R::ONE))
        .unwrap_err();
    assert_eq!(err.code, RefusalCode::CompositionUnclosed);
}

fn record(
    bead: &'static str,
    file: &'static str,
    stage: &str,
    seed: u64,
    cases: usize,
    start: Instant,
) {
    let mut log = Log::new(file, bead);
    log.record(
        stage,
        vec![
            ("recipe".into(), input_of(FOAM)),
            ("seed".into(), Input::Seed(seed)),
            ("cases".into(), input_of(&cases.to_string())),
            (
                "generator".into(),
                input_of(include_str!("realized_support.rs")),
            ),
        ],
        vec![("cases".into(), cases.to_string())],
        "PASS",
        None,
        start,
    );
    log.emit();
}

#[test]
fn reaction_and_article_close_on_the_same_ten_thousand_rational_points() {
    let start = Instant::now();
    let recipe = RecipeDecl::from_toml(FOAM).unwrap();
    let spec = recipe.compile().unwrap().spec;
    let command = spec.id();
    let bound = recipe
        .bind_pu(&RecipePuContext {
            batch_mass_g: spec.basis_total("feed"),
            residual_water_g: QuantityInput::command(R::ZERO),
            inactive: ["surfactant", "catalysts", "mpcm"]
                .into_iter()
                .map(|k| (k.into(), "illustrative inactive slot".into()))
                .collect(),
        })
        .unwrap();
    let gas = FoamGasSupport::from_bound(
        bound.bound(),
        WaterReaction::ExhaustLimitingReagent,
        QuantityInput::illustrative(I::new(R::ZERO, R::ONE).unwrap(), "synthetic retention")
            .unwrap(),
    )
    .unwrap();
    let article = FoamComposition::from_foam(&gas, "mpcm").unwrap();
    let bounds = article.marginals().unwrap();
    let water = bound.bound().balance().water_equivalents.lo();
    let other = gas.nonwater_demand_equivalents().hi();
    let supply = gas.supplied_nco_equivalents().lo();
    // Water competes with nonwater sites for a common supply of NCO groups.
    let low = supply.checked_sub(other).unwrap().max(R::ZERO).min(water);
    let span = supply.min(water).checked_sub(low).unwrap();
    assert!(span > R::ZERO);
    const CASES: usize = 10_000;
    let seed = master_seed(55403);
    let mut rng = Rng::new(seed);
    for case in 0..CASES {
        let mut draw = || R::new(rng.below(101) as i128, 100);
        let mut check = || -> fchem_elements::Result<bool> {
            let extent = low
                .checked_add(span.checked_mul(draw()?)?)?
                .checked_div(R::integer(2))?;
            let state = gas.evaluate(water, other, supply, extent, draw()?)?;
            let share = q("0.8").checked_add(q("0.1").checked_mul(draw()?)?)?;
            let p = article.evaluate(state.escaped_co2_mass_g, share)?;
            Ok(state.generated_co2_mass_g
                == state
                    .retained_co2_mass_g
                    .checked_add(state.escaped_co2_mass_g)?
                && p.final_mass_g.checked_add(state.escaped_co2_mass_g)? == bound.batch_mass_g()
                && p.core_mass_g.checked_add(p.shell_mass_g)? == article.capsule_mass_g()
                && p.matrix_mass_g.checked_add(article.capsule_mass_g())? == p.final_mass_g
                && p.core_fraction.checked_add(p.shell_fraction)? == p.capsule_fraction
                && p.capsule_fraction.checked_add(p.matrix_fraction)? == R::ONE
                && bounds.final_mass_g.contains(p.final_mass_g)
                && bounds.core_fraction.contains(p.core_fraction)
                && bounds.shell_fraction.contains(p.shell_fraction)
                && bounds.matrix_fraction.contains(p.matrix_fraction)
                && bounds.capsule_fraction.contains(p.capsule_fraction)
                && article.formulation_id() == command
                && spec.id() == command)
        };
        let result = check();
        assert!(
            matches!(result, Ok(true)),
            "seed={seed} case={case} before={command:?} after={:?} result={result:?}",
            article.formulation_id()
        );
    }
    record(
        "BD-554.03",
        "foam_joint.jsonl",
        "section-31-6-joint-mass",
        seed,
        CASES,
        start,
    );
}

#[test]
fn shared_scale_cancels_but_offset_changes_unequal_dispenses() {
    let start = Instant::now();
    let recipe = RecipeDecl::from_toml(FOAM).unwrap().compile().unwrap().spec;
    let command = recipe.id();
    let support = I::new(R::ONE, R::integer(100)).unwrap();
    let feed = WeighedFeed::bind(
        &recipe,
        WeighingRecord {
            formulation: command,
            source: "generated reading box".into(),
            programmed_total_g: recipe.basis_total("feed").unwrap(),
            calibration: BalanceCalibration {
                source: "synthetic calibration".into(),
                scale: I::new(R::ONE, R::integer(3)).unwrap(),
                offset_g: I::new(q("-0.5"), q("0.5")).unwrap(),
            },
            indicated_g: recipe
                .slots()
                .keys()
                .map(|k| (k.clone(), support))
                .collect(),
        },
    )
    .unwrap();
    let bounds = feed.fraction_bounds().unwrap();
    const CASES: usize = 1_000;
    let seed = master_seed(55402);
    let mut rng = Rng::new(seed);
    for case in 0..CASES {
        let mut readings: BTreeMap<_, _> = recipe
            .slots()
            .keys()
            .map(|k| (k.clone(), R::integer(1 + rng.below(100) as i128)))
            .collect();
        // Two different readings guarantee a nonzero offset is observable.
        readings.insert("water".into(), R::ONE);
        readings.insert("mpcm".into(), R::integer(15));
        let scale = R::new(101 + rng.below(200) as i128, 100).unwrap();
        let offset = R::new(
            1 + rng.below(50) as i128,
            if case % 2 == 0 { 100 } else { -100 },
        )
        .unwrap();
        let check = || -> fchem_formulation::FormulationResult<bool> {
            let raw = feed.evaluate(&readings, R::ONE, R::ZERO)?;
            let scaled = feed.evaluate(&readings, scale, R::ZERO)?;
            let shifted = feed.evaluate(&readings, scale, offset)?;
            Ok(raw.fractions == scaled.fractions
                && raw.fractions != shifted.fractions
                && shifted
                    .fractions
                    .iter()
                    .all(|(k, &v)| bounds[k].contains(v))
                && scaled.total_g == raw.total_g.checked_mul(scale)?
                && recipe.id() == command
                && feed.programmed_g() == recipe.amounts())
        };
        let result = check();
        assert!(
            matches!(result, Ok(true)),
            "seed={seed} case={case} before={command:?} after={:?} result={result:?}",
            recipe.id()
        );
    }
    record(
        "BD-554.02",
        "balance_scale.jsonl",
        "one-balance",
        seed,
        CASES,
        start,
    );
}
