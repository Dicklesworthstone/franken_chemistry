//! Conditional retention survives the measured-article recharge bridge.

#[allow(dead_code)]
#[path = "../examples/foam_recharge/fixture.rs"]
mod fixture;

use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::DscBranch;
use fchem_formulation::basis::weighed::{
    ArticleDscTransfer, ArticleRecord, BalanceCalibration, RetainedFraction, WeighedFeed,
    WeighingRecord,
};
use fchem_rung_meso::pcm_history::{HistoryKinetics, HistorySegment};
use fchem_rung_meso::pcm_inventory::weighed::WeighedHistoryRecharge;
use std::collections::BTreeMap;

fn r(value: &str) -> Rational {
    fixture::rational(value).unwrap()
}

fn bounds(lo: &str, hi: &str) -> RationalInterval {
    fixture::bounds(lo, hi).unwrap()
}

fn weighing(f: &fixture::ControlFixture) -> (WeighedFeed, Rational) {
    let recipe = f.gas.bound().formulation();
    let mut readings: BTreeMap<_, _> = recipe
        .amounts()
        .iter()
        .map(|(name, mass)| (name.clone(), RationalInterval::point(*mass)))
        .collect();
    readings.insert("pcm".into(), bounds("20", "20"));
    readings.insert("water".into(), bounds("8", "8"));
    let total = readings.values().fold(Rational::ZERO, |sum, reading| {
        sum.checked_add(reading.lo()).unwrap()
    });
    let feed = WeighedFeed::bind(
        recipe,
        WeighingRecord {
            formulation: recipe.id(),
            source: "synthetic downstream feed".into(),
            programmed_total_g: r("100"),
            indicated_g: readings,
            calibration: BalanceCalibration {
                source: "synthetic shared scale".into(),
                scale: bounds("1", "2"),
                offset_g: bounds("0", "0"),
            },
        },
    )
    .unwrap();
    (feed, total)
}

fn record(indicated: Rational) -> ArticleRecord {
    ArticleRecord {
        feed_source: "synthetic downstream feed".into(),
        calibration_source: "synthetic shared scale".into(),
        source: "synthetic final article".into(),
        indicated_g: RationalInterval::point(indicated),
        retained_slots: BTreeMap::new(),
    }
}

fn transfer() -> ArticleDscTransfer {
    ArticleDscTransfer {
        branch: DscBranch::Melting,
        capsule_slot: "pcm".into(),
        core_retention_source: "synthetic intact core premise".into(),
        enthalpy_transfer_source: "synthetic complete melting scan".into(),
    }
}

fn stage(f: &fixture::ControlFixture) -> HistorySegment {
    HistorySegment::new(
        "synthetic hold",
        fixture::illustrative(bounds("295", "295"), "synthetic temperature").unwrap(),
        fixture::illustrative(bounds("60", "60"), "synthetic duration").unwrap(),
        f.population.thermal().clone(),
        f.population
            .classes()
            .iter()
            .map(|c| {
                (
                    c.name().to_owned(),
                    HistoryKinetics::new(c.hazard().clone(), c.growth().clone()),
                )
            })
            .collect(),
    )
    .unwrap()
}

#[test]
fn noncapsule_partial_retention_preserves_provenance_and_shared_mass_ledger() {
    let f = fixture::build(&fixture::Options::defaults().unwrap()).unwrap();
    let (feed, total) = weighing(&f);
    let mut final_record = record(total.checked_sub(r("6")).unwrap());
    final_record
        .retained_slots
        .insert("pcm".into(), "synthetic complete capsule retention".into());
    let partial = BTreeMap::from([(
        "water".into(),
        RetainedFraction {
            fraction: r("1/2"),
            source: "synthetic conditional water retention, not a reaction measurement".into(),
        },
    )]);
    let article = feed
        .finish_article_with_partial_retention(final_record, partial.clone())
        .unwrap();
    let run = WeighedHistoryRecharge::from_article(
        f.gas.bound().formulation(),
        &article,
        &transfer(),
        &f.dsc,
        &f.population,
        f.binding.clone(),
        &[stage(&f)],
    )
    .unwrap();

    assert_eq!(article.partial_retention(), &partial);
    assert_eq!(run.partial_retention(), &partial);
    assert_eq!(run.article().source, article.record().source);
    assert_eq!(run.article().feed_source, article.record().feed_source);
    assert_eq!(
        run.article().calibration_source,
        article.record().calibration_source
    );
    assert_eq!(run.article().indicated_g, article.record().indicated_g);
    assert_eq!(
        run.article().retained_slots,
        article.record().retained_slots
    );
    // On each shared scale s, 8s = 4s retained + 4s outgoing, and
    // 6s total loss = 4s assigned + 2s unassigned. Independent interval
    // subtraction would incorrectly widen the last projection to [-2, 8].
    let result = run.article_bounds();
    assert_eq!(result.retained_mass_g["water"], bounds("4", "8"));
    assert_eq!(result.outgoing_mass_g["water"], bounds("4", "8"));
    assert_eq!(result.net_loss_g, bounds("6", "12"));
    assert_eq!(result.unassigned_loss_g, bounds("2", "4"));
    assert_eq!(result.retained_mass_g["pcm"], bounds("20", "40"));
    assert_eq!(result.outgoing_mass_g["pcm"], bounds("0", "0"));
    // The unchanged, fully retained capsule inventory remains the energy basis.
    assert_eq!(run.full_capacity().total_j, bounds("2520", "6080"));
    assert_eq!(run.capacities().len(), 1);
}

#[test]
fn partial_capsule_retention_binds_mass_but_refuses_intact_core_recharge() {
    let f = fixture::build(&fixture::Options::defaults().unwrap()).unwrap();
    let (feed, total) = weighing(&f);
    let article = feed
        .finish_article_with_partial_retention(
            record(total.checked_sub(r("12")).unwrap()),
            BTreeMap::from([(
                "pcm".into(),
                RetainedFraction {
                    fraction: r("1/2"),
                    source: "synthetic capsule mass retention without a retained-core model".into(),
                },
            )]),
        )
        .unwrap();
    assert_eq!(article.bounds().retained_mass_g["pcm"], bounds("10", "20"));
    assert_eq!(article.bounds().outgoing_mass_g["pcm"], bounds("10", "20"));
    assert_eq!(article.bounds().unassigned_loss_g, bounds("2", "4"));
    assert!(
        article
            .intact_core_capacity(f.gas.bound().formulation(), &transfer(), &f.dsc)
            .is_err()
    );
    assert!(
        WeighedHistoryRecharge::from_article(
            f.gas.bound().formulation(),
            &article,
            &transfer(),
            &f.dsc,
            &f.population,
            f.binding.clone(),
            &[stage(&f)],
        )
        .is_err()
    );
}
