//! Slots weighed on one balance share its calibration error (§31.8, BD-554.02). A scale error multiplies every mass by
//! the same factor, so it leaves the fractions alone; an offset adds the same mass to every slot, so it does not. All
//! readings and calibrations are synthetic. The achieved isocyanate index is tested in `weighed_pu_index.rs`.
#[path = "support/batches.rs"]
mod batches;
mod support;

use batches::{A, B, FOAM, calibrated, on_one_balance, spec, sum, weighed_feed};

use fchem_formulation::basis::FEED;
use fchem_formulation::basis::joint::{Covariance, JointSample, JointSupport, LawReceipt, RealizationPoint, RealizedComposition, Var, corrected_mass};
use fchem_formulation::{Rational as R, RationalInterval as I};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Input, Log, Rng, input_of, master_seed, q};

/// Generator: eight random readings, two random scales, one nonzero offset and a random split over two balances.
/// `FCHEM_TEST_SEED` replays a failing seed.
#[test]
fn a_common_scale_leaves_every_fraction_alone_and_an_offset_does_not() {
    const CASES: usize = 1000;
    let started = Instant::now();
    let seed = master_seed(55_402);
    let mut rng = Rng::new(seed);
    let recipe = spec();
    let slots: Vec<String> = on_one_balance(&recipe).into_keys().collect();
    let count = R::integer(slots.len() as i128);
    let mut unmoved_by_offset = 0;
    for case in 0..CASES {
        let label = format!("seed={seed} case={case}");
        let scales = [0, 1].map(|i| {
            let step = 1 + rng.below(99) as i128;
            R::new(if i == 0 { 900 + step } else { 1000 + step }, 1000).unwrap()
        });
        let offset = R::new([-1, 1][rng.below(2)] * (1 + rng.below(5) as i128), 1000).unwrap();
        // The first slot stays on A and the last on B, so neither balance is empty.
        let order = rng.permutation(slots.len());
        let split = 1 + rng.below(slots.len() - 1);
        let (mut together, mut apart) = (BTreeMap::new(), BTreeMap::new());
        for (position, &slot) in order.iter().enumerate() {
            let reading = R::new(1 + rng.below(9_000) as i128, 100).unwrap();
            together.insert(slots[slot].clone(), (reading, A));
            apart.insert(
                slots[slot].clone(),
                (reading, if position < split { A } else { B }),
            );
        }

        let batch = RealizedComposition::bind(&recipe, weighed_feed(&recipe, &together))
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        let at = |scale, offset| {
            batch
                .evaluate(&calibrated(&together, &[(A, scale, offset)]))
                .unwrap_or_else(|e| panic!("{label}: {e}"))
        };
        let (low, high, shifted) = (
            at(scales[0], R::ZERO),
            at(scales[1], R::ZERO),
            at(scales[0], offset),
        );
        assert_eq!(low.fractions, high.fractions, "{label}: a common scale");
        let factor = scales[1].checked_div(scales[0]).unwrap();
        let total = sum(together.values().map(|(reading, _)| *reading));
        for (slot, (reading, _)) in &together {
            let moved = low.mass_g[slot].checked_mul(factor).unwrap();
            assert_eq!(high.mass_g[slot], moved, "{label} {slot}");
            // An equal added mass moves every share except one that is already 1/n.
            let even = reading.checked_mul(count).unwrap() == total;
            let same = shifted.fractions[FEED][slot] == low.fractions[FEED][slot];
            assert_eq!(same, even, "{label} {slot}: an offset");
            unmoved_by_offset += usize::from(even);
        }

        // On two balances, one balance's scale error no longer cancels.
        let batch = RealizedComposition::bind(&recipe, weighed_feed(&recipe, &apart))
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        let [before, after] = [scales[0], scales[1]].map(|scale_b| {
            let calibration = [(A, R::ONE, R::ZERO), (B, scale_b, R::ZERO)];
            batch
                .evaluate(&calibrated(&apart, &calibration))
                .unwrap_or_else(|e| panic!("{label}: {e}"))
        });
        for (slot, (_, balance)) in &apart {
            let (old, new) = (before.fractions[FEED][slot], after.fractions[FEED][slot]);
            assert_eq!(new > old, *balance == B, "{label} {slot}");
            assert_ne!(new, old, "{label} {slot}");
        }
    }
    let mut log = Log::new("shared_balance.jsonl", "BD-554.02");
    log.record(
        "common-scale-and-offset",
        vec![
            ("seed".into(), Input::Seed(seed)),
            ("recipe".into(), input_of(FOAM)),
            (
                "generator".into(),
                input_of(include_str!("shared_balance.rs")),
            ),
        ],
        vec![
            ("cases".into(), CASES.to_string()),
            (
                "shares_of_exactly_one_nth".into(),
                unmoved_by_offset.to_string(),
            ),
        ],
        "PASS",
        None,
        started,
    );
    log.emit();
}

/// One balance is one source of error in the law, however many slots it weighed.
#[test]
fn the_law_carries_one_source_per_balance() {
    let recipe = spec();
    let readings = on_one_balance(&recipe);
    let mut inputs = weighed_feed(&recipe, &readings);
    let calibration: Vec<&Var> = inputs
        .support
        .boxes()
        .keys()
        .filter(|var| matches!(var, Var::Scale(_) | Var::Offset(_)))
        .collect();
    assert_eq!(calibration.len(), 2, "{calibration:?}");

    let (scale, offset) = (Var::Scale(A.into()), Var::Offset(A.into()));
    let mean = calibrated(&readings, &[(A, R::ONE, R::ZERO)]);
    let covariance = |entries: &[(&Var, &str)]| {
        LawReceipt::Covariance(Covariance {
            source: "synthetic calibration study".into(),
            mean: mean.clone(),
            entries: entries
                .iter()
                .map(|(var, variance)| (((*var).clone(), (*var).clone()), q(variance)))
                .collect(),
        })
    };
    inputs.law = Some(covariance(&[(&scale, "0.0001"), (&offset, "0.000004")]));
    let batch = RealizedComposition::bind(&recipe, inputs.clone()).unwrap();
    assert_eq!(batch.law().unwrap().source(), "synthetic calibration study");

    // A separate error for one slot is not a variable of this batch.
    let private = Var::Scale("balance A, water only".into());
    inputs.law = Some(covariance(&[(&scale, "0.0001"), (&private, "0.0001")]));
    let refusal = RealizedComposition::bind(&recipe, inputs.clone()).unwrap_err();
    assert_eq!(refusal.code.as_str(), "FCHEM-DATA-COMPOSITION-ENCLOSURE");

    // In every draw all masses move by the balance's one factor, so no draw changes a fraction.
    let draws = ["0.97", "1", "1.04"].map(|factor| {
        let values = calibrated(&readings, &[(A, q(factor), R::ZERO)]);
        let label = format!("scale {factor}");
        (RealizationPoint { label, values }, 1)
    });
    inputs.law = Some(LawReceipt::Sample(JointSample {
        source: "synthetic calibration draws".into(),
        draws: draws.to_vec(),
    }));
    let batch = RealizedComposition::bind(&recipe, inputs).unwrap();
    let unit = batch.evaluate(&mean).unwrap();
    for (draw, _) in &draws {
        let drawn = batch.evaluate(&draw.values).unwrap();
        assert_eq!(drawn.fractions, unit.fractions, "{}", draw.label);
        for (slot, mass) in &drawn.mass_g {
            let factor = mass.checked_div(unit.mass_g[slot]).unwrap();
            assert_eq!(factor, draw.values[&scale], "{} {slot}", draw.label);
        }
    }
}

/// Giving one slot its own calibration error leaves the streams short of, or above, what the shared balance dispensed.
#[test]
fn a_private_error_for_one_slot_does_not_close() {
    let recipe = spec();
    let mut inputs = weighed_feed(&recipe, &on_one_balance(&recipe));
    let private = "balance A, water only";
    let mut boxes = inputs.support.boxes().clone();
    boxes.insert(
        Var::Scale(private.into()),
        boxes[&Var::Scale(A.into())].to_owned(),
    );
    boxes.insert(
        Var::Offset(private.into()),
        boxes[&Var::Offset(A.into())].to_owned(),
    );
    inputs.support = JointSupport::boxed(boxes).unwrap();
    assert!(RealizedComposition::bind(&recipe, inputs.clone()).is_ok());
    inputs.streams.get_mut("water").unwrap().mass_g = corrected_mass("water", private).unwrap();
    let refusal = RealizedComposition::bind(&recipe, inputs).unwrap_err();
    assert_eq!(refusal.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
}

#[test]
fn readings_never_change_the_programmed_masses() {
    let recipe = spec();
    let command = recipe.id();
    let mut readings = on_one_balance(&recipe);
    let expected: BTreeMap<String, R> = recipe
        .basis(FEED)
        .unwrap()
        .fractions()
        .iter()
        .map(|(slot, share)| (slot.clone(), share.checked_mul(R::integer(165)).unwrap()))
        .collect();
    for water in ["1.5", "1.81", "40"] {
        readings.insert("water".into(), (q(water), A));
        let batch = RealizedComposition::bind(&recipe, weighed_feed(&recipe, &readings)).unwrap();
        for (slot, mass) in batch.weighed() {
            assert_eq!(mass.programmed_g, expected[slot], "{slot}");
            assert_eq!(mass.measured_g.bounds(), I::point(readings[slot].0));
        }
        assert_eq!(batch.commanded(), command);
    }
}

/// Masses whose exact total needs more than 128-bit integers are refused, not rounded.
#[test]
fn a_total_too_fine_for_the_arithmetic_is_refused() {
    let recipe = spec();
    let mut readings = on_one_balance(&recipe);
    let denominators = [7, 9, 21, 33, 87, 93, 97, 103].map(|low| 1_000_000_000 + low);
    for ((reading, _), denominator) in readings.values_mut().zip(denominators) {
        *reading = R::new(10 * denominator + 1, denominator).unwrap();
    }
    let refusal = RealizedComposition::bind(&recipe, weighed_feed(&recipe, &readings)).unwrap_err();
    assert_eq!(refusal.code.as_str(), "FCHEM-NUM-OVERFLOW", "{refusal}");
}
