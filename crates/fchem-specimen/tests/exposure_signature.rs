#![forbid(unsafe_code)]
//! FW-72.08: Chen's identity, subdivision reparameterization invariance, reversed-aging-order Levy-area
//! separation, FCHEM-ID-HISTORY-MISMATCH regime guard, and ExposureHistoryId immutability tests (FW-72.07).

use fchem_elements::Rational;
use fchem_specimen::exposure::{ExposureSegment, SegmentKind, SegmentSpec};
use fchem_specimen::history::ExposureHistory;
use fchem_specimen::history::signature::{ExposureSignature, check_signature_regime};
use fchem_specimen::refusal::{Error, RefusalCode};

fn r(n: i128) -> Rational {
    Rational::integer(n)
}

fn seg(duration_s: Rational, temp_k: i128, rh_num: i128, rh_den: i128, medium: &str) -> ExposureSegment {
    ExposureSegment::new(SegmentSpec {
        kind: SegmentKind::Exposure,
        duration_s,
        temperature_k: r(temp_k),
        ambient_rh: Rational::new(rh_num, rh_den).expect("valid rh"),
        medium: medium.to_owned(),
        strain: r(0),
        irradiance_w_m2: r(0),
    })
    .expect("valid segment")
}

#[test]
fn two_stage_rectangle_loop_has_exact_opposite_levy_area() {
    let ch = vec!["dT".to_owned(), "dRH".to_owned()];
    let dt = r(50);
    let drh = Rational::new(4, 5).expect("4/5");
    let step_t = vec![dt, r(0)];
    let step_rh = vec![r(0), drh];

    let forward = ExposureSignature::from_increments(ch.clone(), &[step_t.clone(), step_rh.clone()])
        .expect("forward");
    let reverse = ExposureSignature::from_increments(ch, &[step_rh, step_t]).expect("reverse");

    // S^(1) is identical
    assert_eq!(forward.level1(), reverse.level1());
    // Levy area is exact +/- (1/2) * dT * dRH = +/- 20
    let expected = Rational::new(1, 2)
        .unwrap()
        .checked_mul(dt)
        .unwrap()
        .checked_mul(drh)
        .unwrap();
    assert_eq!(forward.levy_area(0, 1).unwrap(), expected);
    assert_eq!(reverse.levy_area(0, 1).unwrap(), expected.checked_neg().unwrap());
    assert_eq!(forward.levy_area(1, 0).unwrap(), expected.checked_neg().unwrap());
}

#[test]
fn reversed_jb_aging_orders_have_identical_level1_and_opposite_levy_area() {
    // Pair 1: heat -> humid vs humid -> heat
    let hot = seg(r(3600), 350, 0, 1, "air");
    let humid = seg(r(3600), 295, 9, 10, "air");
    let hot_then_humid = ExposureHistory::new(vec![hot.clone(), humid.clone()]);
    let humid_then_hot = ExposureHistory::new(vec![humid, hot]);

    let ch_hh = ExposureSignature::shared_channels(&[&hot_then_humid, &humid_then_hot]);
    let s_hh = ExposureSignature::from_history_on_channels(&hot_then_humid, &ch_hh).unwrap();
    let s_rh = ExposureSignature::from_history_on_channels(&humid_then_hot, &ch_hh).unwrap();

    assert_eq!(s_hh.level1(), s_rh.level1(), "scalar totals/means must be identical");
    let a_fwd = s_hh.levy_area_by_name("thermal_dose_k_s", "humidity_dose_s").unwrap();
    let a_rev = s_rh.levy_area_by_name("thermal_dose_k_s", "humidity_dose_s").unwrap();
    assert!(!a_fwd.is_zero(), "non-collinear stages must have non-zero Levy area");
    assert_eq!(a_fwd, a_rev.checked_neg().unwrap());

    // Regime comparator refuses reversed order with FCHEM-ID-HISTORY-MISMATCH
    match check_signature_regime(&hot_then_humid, &humid_then_hot, r(0)) {
        Err(Error::Refused(refusal)) => {
            assert_eq!(refusal.code, RefusalCode::HistoryMismatch);
            assert!(refusal.reason.contains("Levy-area"), "reason={}", refusal.reason);
        }
        other => panic!("expected HistoryMismatch, got {other:?}"),
    }

    // Pair 2: ethanol -> dry vs dry -> ethanol
    let ethanol = seg(r(1800), 298, 0, 1, "ethanol");
    let dry = seg(r(1800), 298, 0, 1, "dry-air");
    let eth_dry = ExposureHistory::new(vec![ethanol.clone(), dry.clone()]);
    let dry_eth = ExposureHistory::new(vec![dry, ethanol]);

    let ch_ed = ExposureSignature::shared_channels(&[&eth_dry, &dry_eth]);
    let s_ed = ExposureSignature::from_history_on_channels(&eth_dry, &ch_ed).unwrap();
    let s_de = ExposureSignature::from_history_on_channels(&dry_eth, &ch_ed).unwrap();
    assert_eq!(s_ed.level1(), s_de.level1());
    let a_ed = s_ed.levy_area_by_name("medium:ethanol", "medium:dry-air").unwrap();
    let a_de = s_de.levy_area_by_name("medium:ethanol", "medium:dry-air").unwrap();
    assert!(!a_ed.is_zero());
    assert_eq!(a_ed, a_de.checked_neg().unwrap());

    // ExposureHistoryId remains distinct and unaffected by computing signatures
    let id_before = hot_then_humid.id();
    let _ = ExposureSignature::from_history(&hot_then_humid).unwrap();
    assert_eq!(hot_then_humid.id(), id_before);
    assert_ne!(hot_then_humid.id(), humid_then_hot.id());
    assert_ne!(eth_dry.id(), dry_eth.id());
}

#[test]
fn subdivision_reparameterization_invariance_2_5_10_steps() {
    let base_segs = vec![
        seg(r(600), 340, 1, 5, "air"),
        seg(r(900), 300, 4, 5, "water"),
        seg(r(300), 320, 1, 2, "ethanol"),
    ];
    let base = ExposureHistory::new(base_segs.clone());
    let s_base = ExposureSignature::from_history(&base).unwrap();

    for k in [2i128, 5, 10] {
        let mut sub_segs = Vec::new();
        for s in &base_segs {
            let sub_dt = s.duration_s().checked_div(r(k)).unwrap();
            for _ in 0..k {
                sub_segs.push(
                    ExposureSegment::new(SegmentSpec {
                        kind: s.kind(),
                        duration_s: sub_dt,
                        temperature_k: s.temperature_k(),
                        ambient_rh: s.ambient_rh(),
                        medium: s.medium().to_owned(),
                        strain: s.strain(),
                        irradiance_w_m2: s.irradiance_w_m2(),
                    })
                    .unwrap(),
                );
            }
        }
        let sub_hist = ExposureHistory::new(sub_segs);
        let s_sub = ExposureSignature::from_history(&sub_hist).unwrap();
        assert_eq!(s_sub, s_base, "subdivision by {k} must preserve S^(1) and S^(2) bit-identically");
        assert_eq!(check_signature_regime(&base, &sub_hist, r(0)).unwrap(), r(0));
    }
}

#[test]
fn property_1000_seeded_histories_chen_identity_associativity_and_time_reversal() {
    let media = ["air", "water", "ethanol", "sebum"];
    let mut state: u64 = 0xD1B5_4A32_D192_ED03;
    let mut next = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut mk_hist = || -> ExposureHistory {
        let len = 1 + (next() as usize % 3);
        let mut segs = Vec::with_capacity(len);
        for _ in 0..len {
            let dt = 10 + (next() % 100) as i128;
            let temp = 275 + (next() % 90) as i128;
            let rh_num = (next() % 11) as i128;
            let med = media[(next() as usize) % media.len()];
            segs.push(seg(r(dt), temp, rh_num, 10, med));
        }
        ExposureHistory::new(segs)
    };

    for case in 0..1000usize {
        let x = mk_hist();
        let y = mk_hist();
        let z = mk_hist();

        let mut xy_segs = x.segments().to_vec();
        xy_segs.extend_from_slice(y.segments());
        let xy = ExposureHistory::new(xy_segs.clone());
        xy_segs.extend_from_slice(z.segments());
        let xyz = ExposureHistory::new(xy_segs);

        let mut rev_segs = xyz.segments().to_vec();
        rev_segs.reverse();
        let xyz_rev = ExposureHistory::new(rev_segs);

        let ch = ExposureSignature::shared_channels(&[&x, &y, &z]);
        let sx = ExposureSignature::from_history_on_channels(&x, &ch).unwrap();
        let sy = ExposureSignature::from_history_on_channels(&y, &ch).unwrap();
        let sz = ExposureSignature::from_history_on_channels(&z, &ch).unwrap();
        let sxy = ExposureSignature::from_history_on_channels(&xy, &ch).unwrap();
        let sxyz = ExposureSignature::from_history_on_channels(&xyz, &ch).unwrap();
        let srev = ExposureSignature::from_history_on_channels(&xyz_rev, &ch).unwrap();

        // Chen concatenation: S(X) tensor S(Y) == S(X * Y)
        let sx_sy = sx.chen_concat(&sy).unwrap();
        assert_eq!(sx_sy, sxy, "case {case}: Chen concatenation failed");

        // Associativity: (S(X) * S(Y)) * S(Z) == S(X) * (S(Y) * S(Z)) == S(X * Y * Z)
        let lhs = sx_sy.chen_concat(&sz).unwrap();
        let rhs = sx.chen_concat(&sy.chen_concat(&sz).unwrap()).unwrap();
        assert_eq!(lhs, rhs, "case {case}: Chen associativity failed");
        assert_eq!(lhs, sxyz, "case {case}: triple concatenation mismatch");

        // Time reversal: identical S^(1), exact negated Levy area A_ij(rev) == -A_ij(fwd)
        assert_eq!(srev.level1(), sxyz.level1(), "case {case}: reversed S^(1) mismatch");
        for i in 0..ch.len() {
            for j in (i + 1)..ch.len() {
                let af = sxyz.levy_area(i, j).unwrap();
                let ar = srev.levy_area(i, j).unwrap();
                assert_eq!(ar, af.checked_neg().unwrap(), "case {case}: Levy reversal failed on ({i},{j})");
            }
        }
    }
}

/// FW-68.04: exercise `ExposureSignature::levy_l1_distance` with exact order-reversal symmetry,
/// zero self-distance, and planted-wrong-output / channel-mismatch refusals.
#[test]
fn fw_68_04_levy_l1_distance_honest_and_planted_mismatch() {
    let damp = seg(r(3600), 333, 85, 100, "water");
    let bake = seg(r(1800), 373, 10, 100, "air");
    let h_ab = ExposureHistory::new(vec![damp.clone(), bake.clone()]);
    let h_ba = ExposureHistory::new(vec![bake, damp]);

    let ch = ExposureSignature::shared_channels(&[&h_ab, &h_ba]);
    let s_ab = ExposureSignature::from_history_on_channels(&h_ab, &ch).unwrap();
    let s_ba = ExposureSignature::from_history_on_channels(&h_ba, &ch).unwrap();

    // Honest self-distance is exact zero; order-reversed distance is strictly positive and symmetric.
    let d_self = s_ab.levy_l1_distance(&s_ab).unwrap();
    assert_eq!(d_self, Rational::integer(0));
    let d_ab_ba = s_ab.levy_l1_distance(&s_ba).unwrap();
    let d_ba_ab = s_ba.levy_l1_distance(&s_ab).unwrap();
    assert_eq!(d_ab_ba, d_ba_ab);
    assert!(d_ab_ba > Rational::integer(0), "order reversal must yield positive Levy L1 distance");

    // Cross-check against exact upper-triangular Levy areas: since A(ba) = -A(ab), sum |A(ab)-A(ba)| == 2 * sum |A(ab)|.
    let mut expected = Rational::integer(0);
    for i in 0..ch.len() {
        for j in (i + 1)..ch.len() {
            let a = s_ab.levy_area(i, j).unwrap();
            let abs_a = if a < Rational::integer(0) { a.checked_neg().unwrap() } else { a };
            let two_a = abs_a.checked_add(abs_a).unwrap();
            expected = expected.checked_add(two_a).unwrap();
        }
    }
    assert_eq!(d_ab_ba, expected);

    // Planted wrong outputs must fail:
    // (a) Planted zero distance for non-commuting damp/bake reversal is rejected.
    assert_ne!(d_ab_ba, Rational::integer(0));
    // (b) Comparing signatures on different channel bases fails closed with HistoryMismatch.
    let other_hist = ExposureHistory::new(vec![seg(r(600), 298, 50, 100, "ethanol")]);
    let ch_other = ExposureSignature::shared_channels(&[&other_hist]);
    let s_other = ExposureSignature::from_history_on_channels(&other_hist, &ch_other).unwrap();
    let err = s_ab.levy_l1_distance(&s_other).unwrap_err();
    match err {
        Error::Refused(refusal) => {
            assert_eq!(refusal.code, RefusalCode::HistoryMismatch);
        }
        other => panic!("expected HistoryMismatch refusal, got {other:?}"),
    }
}
