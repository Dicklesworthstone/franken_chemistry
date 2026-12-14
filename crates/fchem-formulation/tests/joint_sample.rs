//! ADR-090 / INV-DATA-90. The recipe is immutable. Conditional on a finite
//! sample, average whole-batch fractions, never independent marginal ranges.
mod support;

use fchem_formulation::basis::weighed::{BalanceSelection, JointSampleReceipt, WeighedFeed};
use fchem_formulation::recipe::weighed::WeighedBatchInput;
use fchem_formulation::{FormulationCode, Rational, RecipeDecl};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use support::{Input, Log, input_of, master_seed};

const RECIPE: &str = include_str!("data/recipes/illustrative-2k-pu-a.toml");
const WEIGHING: &str = include_str!("data/weighings/illustrative-2k-pu-a.toml");

fn batch() -> WeighedBatchInput {
    WeighedBatchInput::from_toml(&RecipeDecl::from_toml(RECIPE).unwrap(), WEIGHING).unwrap()
}

fn sample(feed: &WeighedFeed) -> JointSampleReceipt {
    let row = |source: &str, upper: bool| BalanceSelection {
        source: source.to_owned(),
        scale: Rational::ONE,
        offset_g: Rational::ZERO,
        readings_g: feed
            .record()
            .indicated_g
            .iter()
            .map(|(k, v)| (k.clone(), if upper { v.hi() } else { v.lo() }))
            .collect(),
    };
    JointSampleReceipt {
        weighing: feed.record().clone(),
        source: "synthetic two-point sample".into(),
        observations: vec![(row("first", false), 1), (row("second", true), 3)],
    }
}

#[test]
fn feed_replay_preserves_absence_and_recomputes_normalization_and_empirical_means() {
    let input = batch();
    let support = input.feed.joint_support();
    let members = BTreeSet::from(["solvent".to_owned(), "triol".to_owned()]);
    for nominal in [false, true] {
        for empirical in [false, true] {
            let mut receipt = sample(&input.feed);
            let mut selected = receipt.observations[0].0.clone();
            selected.source = "labelled nominal".into();
            selected.scale = "1.002".parse().unwrap();
            receipt.observations[1].1 = u32::MAX;
            let original = support
                .realize(nominal.then_some(selected), empirical.then_some(receipt))
                .unwrap();
            let bytes = original.to_replay_bytes();
            let replay = support.replay(&bytes).unwrap();
            assert_eq!(replay.to_replay_bytes(), bytes);
            assert_eq!(replay.commanded(), input.compiled.id());
            assert_eq!(replay.nominal().is_some(), nominal);
            assert_eq!(replay.law().is_some(), empirical);
            if let Some((row, point)) = replay.nominal() {
                assert_eq!(row.source, "labelled nominal");
                assert_eq!(point.fractions, original.nominal().unwrap().1.fractions);
            }
            if let Some(law) = replay.law() {
                assert_eq!(law.count(), 1 + u64::from(u32::MAX));
                assert_eq!(
                    law.mean_fraction(&members).unwrap(),
                    original.law().unwrap().mean_fraction(&members).unwrap()
                );
            }
            let map = replay.support().normalization().unwrap();
            let expected = support.normalization().unwrap();
            assert_eq!(map.certificate(), expected.certificate());
            assert_eq!(
                map.enclose(&members).unwrap().projection().bounds,
                expected.project(&members).unwrap().bounds
            );
        }
    }
}

#[test]
fn replay_rejects_mixed_batches_bad_frames_and_forged_counts() {
    let input = batch();
    let support = input.feed.joint_support();
    let state = support.realize(None, Some(sample(&input.feed))).unwrap();
    let bytes = state.to_replay_bytes();
    for len in 0..bytes.len() {
        assert!(support.replay(&bytes[..len]).is_err(), "prefix {len}");
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(support.replay(&trailing).is_err());
    let mut zero_count = bytes.clone();
    let end = zero_count.len();
    zero_count[end - 4..].copy_from_slice(&0_u32.to_le_bytes());
    assert_eq!(
        support.replay(&zero_count).unwrap_err().code,
        FormulationCode::CompositionEnclosure
    );
    for alternate in [
        WEIGHING.replace("coating batch A", "coating batch B"),
        WEIGHING.replace("common balance", "another balance"),
        WEIGHING.replace("0.99", "0.98"),
        WEIGHING.replace("69.9", "69.8"),
    ] {
        let other =
            WeighedBatchInput::from_toml(&RecipeDecl::from_toml(RECIPE).unwrap(), &alternate)
                .unwrap();
        assert_eq!(other.compiled.id(), input.compiled.id());
        // The observations themselves would still fit the wider box.
        assert!(other.feed.joint_support().replay(&bytes).is_err());
    }
}

#[test]
fn finished_replay_matches_the_counted_feed_and_checkpoint_before_joining_readings() {
    let input = batch();
    let support = input.feed.joint_support();
    let state = support.realize(None, Some(sample(&input.feed))).unwrap();
    let article = input
        .feed
        .finish_article(input.article.unwrap().record)
        .unwrap();
    let readings = BTreeMap::from([
        ("second".into(), Rational::integer(126)),
        ("first".into(), Rational::integer(124)),
    ]);
    let original = state
        .law()
        .unwrap()
        .finish_article(&article, &readings)
        .unwrap();
    let bytes = original.to_replay_bytes();
    let fresh = batch();
    let feed = fresh
        .feed
        .joint_support()
        .replay(&state.to_replay_bytes())
        .unwrap();
    let law = feed.law().unwrap();
    let checkpoint = fresh
        .feed
        .finish_article(fresh.article.unwrap().record)
        .unwrap();
    let restored = law.replay_article(&checkpoint, &bytes).unwrap();
    assert_eq!(restored.to_replay_bytes(), bytes);
    assert_eq!(restored.observations()[0].indicated_g, readings["first"]);
    assert_eq!(restored.observations()[1].count, 3);
    let members = BTreeSet::from(["triol".into()]);
    assert_eq!(
        restored.mean_retained_fraction(&members).unwrap(),
        original.mean_retained_fraction(&members).unwrap()
    );
    // All alternate samples still fit the same balance and article boxes.
    for change in 0..5 {
        let mut other = sample(&input.feed);
        match change {
            0 => other.source.push_str(" B"),
            1 => other.observations.swap(0, 1),
            2 => other.observations[1].1 = 2,
            3 => other.observations[0].0.scale = "1.001".parse().unwrap(),
            _ => other.observations[0].0.source.push_str(" B"),
        }
        let alternate = support.realize(None, Some(other)).unwrap();
        let alternate = alternate.law().unwrap();
        assert!(alternate.replay_article(&article, &bytes).is_err());
    }
    for change in 0..3 {
        let mut record = article.record().clone();
        match change {
            0 => record.source.push_str(" B"),
            1 => record
                .retained_slots
                .get_mut("triol")
                .unwrap()
                .push_str(" B"),
            _ => {
                record.indicated_g = fchem_formulation::RationalInterval::new(
                    Rational::integer(123),
                    Rational::integer(126),
                )
                .unwrap()
            }
        }
        let alternate = input.feed.finish_article(record).unwrap();
        assert!(law.replay_article(&alternate, &bytes).is_err());
    }
    assert!(
        law.replay_article(&article, &state.to_replay_bytes())
            .is_err()
    );
    assert!(
        law.replay_article(&article, &bytes[..bytes.len() - 1])
            .is_err()
    );
    let mut extra = bytes.clone();
    extra.push(0);
    assert!(law.replay_article(&article, &extra).is_err());
    // Replace only the last canonical rational. The checkpoint binding
    // still matches, but 127 g is outside the whole-article interval.
    let mut outside = bytes;
    let n = outside.len();
    outside[n - 32..n - 16].copy_from_slice(&127_i128.to_le_bytes());
    assert_eq!(
        law.replay_article(&article, &outside).unwrap_err().code,
        FormulationCode::CompositionEnclosure
    );
}

#[test]
fn finite_means_use_a_fresh_denominator_per_batch_and_leave_the_support_alone() {
    let input = batch();
    let support = input.feed.joint_support();
    let map = support.normalization().unwrap();
    let members = BTreeSet::from(["catalyst".to_owned()]);
    let receipt = map.enclose(&members).unwrap();
    let submission = sample(&input.feed);
    let selected = submission.observations[0].0.clone();
    let without = support.realize(Some(selected.clone()), None).unwrap();
    assert!(without.law().is_none());
    assert!(support.realize(None, None).unwrap().nominal().is_none());
    let with = support.realize(Some(selected), Some(submission)).unwrap();
    assert_eq!(with.commanded(), input.compiled.id());
    assert_eq!(
        with.nominal().unwrap().1.mass_g,
        without.nominal().unwrap().1.mass_g
    );
    let law = with.law().unwrap();
    assert_eq!(law.count(), 4);
    assert_eq!(law.observations().count(), 2);
    assert_eq!(law.source(), "synthetic two-point sample");
    assert_eq!(law.support().feed().record(), receipt.map().feed().record());
    let mean = law.mean_fraction(receipt.members()).unwrap();
    // Catalyst is 5 cg at each draw. All-low and all-high totals in cg.
    let (lo, hi) = (16121, 16201);
    assert_eq!(mean, Rational::new(5 * (hi + 3 * lo), 4 * lo * hi).unwrap());
    assert_ne!(mean, Rational::new(20, lo + 3 * hi).unwrap());
    assert!(receipt.projection().bounds.contains(mean));
    assert!(law.mean_fraction(&BTreeSet::new()).is_err());
    assert!(
        law.mean_fraction(&BTreeSet::from(["unknown".into()]))
            .is_err()
    );
    let all = input.feed.programmed_g().keys().cloned().collect();
    assert_eq!(law.mean_fraction(&all).unwrap(), Rational::ONE);
}

#[test]
fn finished_law_preserves_pairing_and_normalizes_before_weighting() {
    let input = batch();
    let feed = &input.feed;
    let article = feed.finish_article(input.article.unwrap().record).unwrap();
    let state = feed
        .joint_support()
        .realize(None, Some(sample(feed)))
        .unwrap();
    let law = state.law().unwrap();
    let readings = BTreeMap::from([
        ("second".into(), Rational::integer(126)),
        ("first".into(), Rational::integer(124)),
    ]);
    let finished = law.finish_article(&article, &readings).unwrap();
    assert_eq!(finished.article().record().source, article.record().source);
    assert_eq!(finished.feed_law().count(), 4);
    assert_eq!(finished.observations().len(), 2);
    let first = &finished.observations()[0];
    assert_eq!(first.selection.source, "first");
    assert_eq!(first.count, 1);
    assert_eq!(first.indicated_g, Rational::integer(124));
    assert_eq!(first.article.net_loss_g, Rational::new(3721, 100).unwrap());
    let members = BTreeSet::from(["triol".into()]);
    // First article contains 9.9 g in 124 g, second contains 10.1 g in 126 g.
    let mean = finished.mean_retained_fraction(&members).unwrap();
    assert_eq!(
        mean,
        Rational::new(99 * 126 + 3 * 101 * 124, 40 * 124 * 126).unwrap()
    );
    assert_ne!(
        mean,
        Rational::new(99 + 3 * 101, 10 * (124 + 3 * 126)).unwrap()
    );
    assert!(article.bounds().retained_fractions["triol"].contains(mean));
    assert!(finished.mean_retained_fraction(&BTreeSet::new()).is_err());
    assert!(
        finished
            .mean_retained_fraction(&BTreeSet::from(["solvent".into()]))
            .is_err()
    );
}

#[test]
fn finished_observations_require_all_and_only_the_same_labels_and_batch() {
    let input = batch();
    let feed = &input.feed;
    let record = input.article.unwrap().record;
    let article = feed.finish_article(record.clone()).unwrap();
    let state = feed
        .joint_support()
        .realize(None, Some(sample(feed)))
        .unwrap();
    let law = state.law().unwrap();
    let good = BTreeMap::from([
        ("first".to_owned(), Rational::integer(124)),
        ("second".to_owned(), Rational::integer(126)),
    ]);
    for case in 0..4 {
        let mut readings = good.clone();
        if case < 2 {
            readings.remove("second");
        }
        if case == 1 || case == 2 {
            readings.insert("unmatched".into(), Rational::integer(125));
        }
        if case == 3 {
            readings.insert("second".into(), Rational::integer(127));
        }
        assert_eq!(
            law.finish_article(&article, &readings).unwrap_err().code,
            FormulationCode::CompositionEnclosure,
            "case {case}"
        );
    }
    // Same event names alone do not bind a changed set of indication ranges.
    let mut changed = feed.record().clone();
    changed.indicated_g.insert(
        "triol".into(),
        fchem_formulation::RationalInterval::point(Rational::integer(10)),
    );
    let different = WeighedFeed::bind(&input.compiled, changed).unwrap();
    let other = different.finish_article(record).unwrap();
    assert_eq!(
        law.finish_article(&other, &good).unwrap_err().code,
        FormulationCode::CompositionEnclosure
    );
    assert!(law.finish_article(&article, &good).is_ok());
}

#[test]
fn reject_an_entire_bad_receipt_before_producing_a_law() {
    let input = batch();
    let support = input.feed.joint_support();
    for case in 0..13 {
        let mut r = sample(&input.feed);
        match case {
            0 => r.source.clear(),
            1 => r.weighing.source.push('x'),
            2 => r.weighing.calibration.source.push('x'),
            3 => r.weighing.programmed_total_g = Rational::ONE,
            4 => r.observations.clear(),
            5 => r.observations[1].1 = 0,
            6 => r.observations[1].0.source = "first".into(),
            7 => r.observations[1].0.readings_g.clear(),
            8 => r.observations[1].0.offset_g = Rational::ONE,
            9 => r.observations[1].0.scale = Rational::ZERO,
            10 => r.observations[1].0.source = "modeled-window-extreme".into(),
            11 => r.weighing.indicated_g.clear(),
            _ => r.source.push(' '),
        }
        let err = support.realize(None, Some(r)).unwrap_err();
        assert_eq!(
            err.code,
            FormulationCode::CompositionEnclosure,
            "case {case}"
        );
    }
}

#[test]
fn observation_limit_is_independent_of_total_multiplicity() {
    let input = batch();
    let support = input.feed.joint_support();
    for n in [64, 65] {
        let mut receipt = sample(&input.feed);
        let template = receipt.observations[0].0.clone();
        receipt.observations = (0..n)
            .map(|i| {
                let mut row = template.clone();
                row.source = format!("observation-{i}");
                (row, u32::MAX)
            })
            .collect();
        let result = support.realize(None, Some(receipt));
        if n == 64 {
            assert_eq!(
                result.unwrap().law().unwrap().count(),
                64 * u64::from(u32::MAX)
            );
        } else {
            assert_eq!(
                result.unwrap_err().code,
                FormulationCode::CompositionEnclosure
            );
        }
    }
}

#[test]
fn changing_complete_balance_selections_keeps_command_identity_and_closure() {
    let start = Instant::now();
    let seed = master_seed(55401);
    const CASES: usize = 1_000;
    let input = batch();
    let before = input.compiled.id();
    let feed = &input.feed;
    let article = feed.finish_article(input.article.unwrap().record).unwrap();
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        i128::from((state >> 32) % 21)
    };
    eprintln!(
        "BD-554.01 nominal, counted feed and finished article seed={seed} cases={CASES} command={before:?}"
    );
    for case in 0..CASES {
        let mut receipt = sample(feed);
        let row = &mut receipt.observations[0].0;
        row.scale = Rational::new(990 + next(), 1000).unwrap();
        row.offset_g = Rational::new(next() - 10, 1000).unwrap();
        for (name, value) in &mut row.readings_g {
            if feed.record().indicated_g[name].lo() != feed.record().indicated_g[name].hi() {
                *value = value
                    .checked_add(Rational::new(next(), 100).unwrap())
                    .unwrap();
            }
        }
        let selected = row.clone();
        let recorded = feed
            .joint_support()
            .realize(Some(selected), Some(receipt))
            .unwrap_or_else(|e| panic!("seed {seed} case {case} command {before:?}: {e:?}"));
        let bytes = recorded.to_replay_bytes();
        let state = feed
            .joint_support()
            .replay(&bytes)
            .unwrap_or_else(|e| panic!("seed {seed} case {case} command {before:?}: {e:?}"));
        assert_eq!(state.to_replay_bytes(), bytes, "seed {seed} case {case}");
        assert_eq!(state.commanded(), before, "seed {seed} case {case}");
        assert_eq!(input.compiled.id(), before, "seed {seed} case {case}");
        for (_, point, _) in state.law().unwrap().observations() {
            let sum = point
                .fractions
                .values()
                .try_fold(Rational::ZERO, |s, f| s.checked_add(*f));
            assert_eq!(sum.unwrap(), Rational::ONE, "seed {seed} case {case}");
        }
        let readings = BTreeMap::from([
            ("first".into(), Rational::new(1240 + next(), 10).unwrap()),
            ("second".into(), Rational::integer(125)),
        ]);
        let finished = state
            .law()
            .unwrap()
            .finish_article(&article, &readings)
            .unwrap_or_else(|e| panic!("seed {seed} case {case} command {before:?}: {e:?}"));
        for row in finished.observations() {
            let p = &row.article;
            let mass = row
                .indicated_g
                .checked_mul(row.selection.scale)
                .unwrap()
                .checked_add(row.selection.offset_g)
                .unwrap();
            assert_eq!(p.article_mass_g, mass, "seed {seed} case {case}");
            assert_eq!(
                mass.checked_add(p.net_loss_g).unwrap(),
                row.feed.total_g,
                "seed {seed} case {case}"
            );
            let sum = p
                .retained_fractions
                .values()
                .try_fold(p.remainder_fraction, |s, f| s.checked_add(*f));
            assert_eq!(sum.unwrap(), Rational::ONE, "seed {seed} case {case}");
        }
        assert_eq!(state.commanded(), before, "seed {seed} case {case}");
        assert_eq!(input.compiled.id(), before, "seed {seed} case {case}");
    }
    let mut log = Log::new("joint_sample_identity.jsonl", "BD-554.01");
    log.record(
        "counted-feed-and-finished-article",
        vec![
            ("recipe".into(), input_of(RECIPE)),
            ("weighing".into(), input_of(WEIGHING)),
            (
                "generator".into(),
                input_of(include_str!("joint_sample.rs")),
            ),
            ("seed".into(), Input::Seed(seed)),
            ("cases".into(), input_of(&CASES.to_string())),
        ],
        vec![("cases".into(), CASES.to_string())],
        "PASS",
        None,
        start,
    );
    log.emit();
}
