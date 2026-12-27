//! Equal chemistry does not require equal chain lengths in both phases.

use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_polymer::{
    CalibrationBasis, GpcTrace, MolarMass, Moments, Mwd, MwdBasis, MwdForm, ParametricFamily,
};
use fchem_rung_meso::migration::phase_tpd::{MAX_BOXES, PhaseStabilityVerdict, phase_stability};
use fchem_rung_meso::migration::solution::{FixedShape, MAX_SLICES, Solution};

fn r(s: &str) -> Rational {
    s.parse().unwrap()
}

fn number(n: i128) -> Rational {
    Rational::integer(n)
}

fn trace(basis: MwdBasis, points: &[(i128, i128)]) -> Mwd {
    Mwd::new(
        basis,
        MwdForm::Tabulated {
            trace: GpcTrace::new(
                points
                    .iter()
                    .map(|&(mass, amount)| (number(mass), number(amount))),
            )
            .unwrap(),
            calibration: CalibrationBasis::Conventional("illustrative".to_owned()),
        },
    )
    .unwrap()
}

fn equal_mass() -> Mwd {
    trace(MwdBasis::Weight, &[(100, 1), (4000, 1)])
}

fn solution(volume: &str, chi: &str) -> Solution {
    Solution {
        solvent_segments: number(1),
        segment_g_mol: number(100),
        polymer_volume: r(volume),
        chi: RationalInterval::point(r(chi)),
    }
}

#[test]
fn a_stable_number_average_misses_both_kinds_of_split() {
    // 40 short chains and one long chain. The two masses are equal.
    // At 1% polymer a distant trial is necessary. At 25% even the
    // least-curved local direction already lowers the free energy.
    for (fraction, threshold, short, long) in [
        ("0.01", "11950/4059", "0.005", "0.595"),
        ("0.25", "94/123", "0.125", "0.475"),
    ] {
        let problem = solution(fraction, "1");
        let answer = problem.stability(&equal_mass(), MAX_BOXES).unwrap();
        assert_eq!(answer.chains[0].mode_share, r("1/41"));
        assert_eq!(answer.chains[1].mode_share, r("40/41"));
        assert_eq!(answer.fixed_shape, FixedShape::Stable);
        assert_eq!(answer.spinodal_chi, r(threshold));
        assert!(answer.fixed_shape_spinodal_chi > number(1));

        let feed = Composition::new(vec![
            number(1).checked_sub(r(fraction)).unwrap(),
            r(short),
            r(short),
        ])
        .unwrap();
        let point = RationalInterval::point;
        let model = FloryHuggins::new(
            &[point(number(1)), point(number(1)), point(number(40))],
            &[point(number(1)), point(number(1)), point(number(0))],
        )
        .unwrap();
        let hand = Composition::new(vec![r("0.4"), r(short), r(long)]).unwrap();
        assert!(model.tangent_plane_distance(&feed, &hand).unwrap().hi() < -0.016);
        let proposal = answer.trial.unwrap();
        let y = proposal.composition.fractions();
        assert!(y[2] > y[1] && y[2] > r(short));
        let distance = model
            .tangent_plane_distance(&feed, &proposal.composition)
            .unwrap();
        assert!(proposal.distance.lo() <= distance.lo());
        assert_eq!(proposal.distance.hi(), distance.hi());
        assert!(distance.hi() < 0.0);
    }
}

#[test]
fn number_and_mass_bases_preserve_each_chain_and_ignore_absent_species() {
    let by_number = trace(MwdBasis::Number, &[(100, 40), (4000, 1), (4400, 0)]);
    let by_weight = equal_mass();
    for chi in ["-1", "0", "1/2", "1", "5"] {
        let problem = solution("1/4", chi);
        let a = problem.stability(&by_number, MAX_BOXES).unwrap();
        let b = problem.stability(&by_weight, MAX_BOXES).unwrap();
        assert_eq!(a.chains, b.chains);
        assert_eq!(a.spinodal_chi, b.spinodal_chi);
        assert_eq!(a.fixed_shape, b.fixed_shape);
        assert_eq!(
            a.trial.as_ref().map(|t| &t.composition),
            b.trial.as_ref().map(|t| &t.composition)
        );
        assert_eq!(a.trial.is_some(), r(chi) >= number(1));
    }
}

/// Compare with the original multidimensional search on the same simplex.
#[test]
fn all_decided_binary_and_ternary_controls_agree_with_fw72() {
    let mut counts = [0; 2];
    for sizes in [vec![1], vec![4], vec![1, 2], vec![2, 6]] {
        let mut shape = sizes.clone();
        shape.insert(0, 1);
        let mw = trace(
            MwdBasis::Weight,
            &sizes.iter().map(|n| (100 * n, 1)).collect::<Vec<_>>(),
        );
        for p in ["0.18", "0.5", "0.8"] {
            for chi in ["0.3", "2.5", "4"] {
                let problem = solution(p, chi);
                let point = RationalInterval::point;
                let mut pairs = vec![point(r(chi)); sizes.len()];
                if sizes.len() == 2 {
                    pairs.push(point(number(0)));
                }
                let model = FloryHuggins::new(
                    &shape.iter().map(|&n| point(number(n))).collect::<Vec<_>>(),
                    &pairs,
                )
                .unwrap();
                let mut feed = vec![number(1).checked_sub(r(p)).unwrap()];
                feed.extend(vec![
                    r(p).checked_div(number(sizes.len() as i128)).unwrap();
                    sizes.len()
                ]);
                let feed = Composition::new(feed).unwrap();
                let original = phase_stability(&model, &feed, MAX_BOXES).unwrap();
                let reduced = problem.stability(&mw, MAX_BOXES).unwrap();
                let split = matches!(
                    original.verdict(),
                    PhaseStabilityVerdict::CertifiedUnstable { .. }
                );
                assert_eq!(split, reduced.trial.is_some(), "{sizes:?} {p} {chi}");
                counts[usize::from(split)] += 1;
            }
        }
    }
    assert_eq!(counts, [12, 24]);
}

#[test]
fn matching_mn_mw_and_local_curvature_do_not_fix_the_global_answer() {
    let a = trace(MwdBasis::Number, &[(100, 1), (300, 3)]);
    let b = trace(MwdBasis::Number, &[(200, 3), (400, 1)]);
    assert_eq!((a.mn(), a.mw()), (b.mn(), b.mw()));
    // Independent minimization over the short-chain fraction at each total
    // gives thresholds 2.19805 / 2.03822 and 1.30247 / 1.29176.
    for (p, chi) in [("0.01", "2.1"), ("0.25", "1.297")] {
        let problem = solution(p, chi);
        let first = problem.stability(&a, MAX_BOXES).unwrap();
        let second = problem.stability(&b, MAX_BOXES).unwrap();
        assert_eq!(first.spinodal_chi, second.spinodal_chi);
        assert!(first.spinodal_chi > r(chi));
        assert!(first.trial.is_none());
        assert!(second.trial.unwrap().distance.hi() < 0.0);
    }
}

#[test]
fn many_chain_trial_and_common_chi_bounds_are_checked_on_the_full_simplex() {
    let rows: Vec<_> = (1..=40).map(|i| (100 * i, 1)).collect();
    let mwd = trace(MwdBasis::Weight, &rows);
    let mut problem = solution("1/4", "1");
    problem.chi = RationalInterval::new(r("1"), r("6/5")).unwrap();
    let result = problem.stability(&mwd, MAX_BOXES).unwrap();
    assert_eq!(result.chains.len(), 40);
    assert_eq!(result.spinodal_chi, r("94/123"));
    let trial = result.trial.unwrap();
    assert_eq!(trial.composition.fractions().len(), 41);
    assert!(trial.distance.hi() < 0.0);
    let feed = Composition::new(
        std::iter::once(r("3/4"))
            .chain(vec![r("1/160"); 40])
            .collect(),
    )
    .unwrap();
    let size = std::iter::once(number(1))
        .chain((1..=40).map(number))
        .map(RationalInterval::point)
        .collect::<Vec<_>>();
    for i in 0..=10 {
        let chi = Rational::new(50 + i, 50).unwrap();
        let mut interactions = vec![RationalInterval::point(number(0)); 820];
        interactions[..40].fill(RationalInterval::point(chi));
        let model = FloryHuggins::new(&size, &interactions).unwrap();
        let d = model
            .tangent_plane_distance(&feed, &trial.composition)
            .unwrap();
        // The endpoint-only check can be tighter than summing all 820 pairs.
        assert!(d.lo() <= trial.distance.hi() && d.hi() >= trial.distance.lo());
        assert!(d.hi() < 0.0);
    }
    problem.chi = RationalInterval::new(number(-1), r("1/2")).unwrap();
    let stable = problem.stability(&mwd, MAX_BOXES).unwrap();
    assert!(stable.trial.is_none());
    assert_eq!(stable.fixed_shape, FixedShape::Stable);
}

#[test]
fn ambiguity_a_full_budget_and_invalid_inputs_never_fall_back_to_local_stability() {
    let mw = equal_mass();
    let mut problem = solution("0.01", "1");
    problem.chi = RationalInterval::new(number(0), number(1)).unwrap();
    let mixed = problem.stability(&mw, MAX_BOXES).unwrap_err();
    assert_eq!(mixed.code, RefusalCode::BoundUnproven);
    assert!(mixed.reason.contains("stable") && mixed.reason.contains("splits"));
    let symmetric = trace(MwdBasis::Number, &[(100, 1)]);
    // The exact convexity bound now covers equality without subdivision.
    // Just above it a single box still cannot certify a split.
    let critical = solution("0.5", "2").stability(&symmetric, 1).unwrap();
    assert!(critical.trial.is_none());
    assert_eq!(critical.boxes_checked, 0);
    let unresolved = solution("0.5", "2.001")
        .stability(&symmetric, 1)
        .unwrap_err();
    assert_eq!(unresolved.code, RefusalCode::BoundUnproven);
    assert!(unresolved.reason.contains("boxes"));
    for input in [
        solution("0", "1"),
        solution("1", "1"),
        Solution {
            solvent_segments: number(-1),
            ..problem
        },
        Solution {
            segment_g_mol: number(0),
            ..problem
        },
    ] {
        let invalid = input.validate_feed().unwrap_err();
        assert_eq!(invalid.code, RefusalCode::NetworkDomain);
        assert_eq!(
            input.stability(&mw, MAX_BOXES).unwrap_err().reason,
            invalid.reason
        );
        let range = Solution {
            chi: RationalInterval::new(number(0), number(3)).unwrap(),
            ..input
        };
        assert_eq!(
            range
                .separation_limit(&mw, r("0.1"), MAX_BOXES)
                .unwrap_err()
                .reason,
            invalid.reason
        );
    }
    for budget in [0, MAX_BOXES + 1] {
        assert!(problem.stability(&mw, budget).is_err());
    }
    let moments = Mwd::new(
        MwdBasis::Number,
        MwdForm::Parametric {
            family: ParametricFamily::SchulzZimm,
            moments: Moments::MnMw {
                mn: MolarMass::exact(number(250)),
                mw: MolarMass::exact(number(280)),
            },
        },
    )
    .unwrap();
    assert_eq!(
        problem.stability(&moments, MAX_BOXES).unwrap_err().code,
        RefusalCode::NetworkDomain
    );
    let too_many: Vec<_> = (1..=MAX_SLICES + 1).map(|i| (i as i128 * 100, 1)).collect();
    let refused = problem
        .stability(&trace(MwdBasis::Number, &too_many), MAX_BOXES)
        .unwrap_err();
    assert_eq!(refused.code, RefusalCode::BoundUnproven);
}

fn locate(p: &str, ns: i128, lo: &str, hi: &str) -> Solution {
    Solution {
        chi: RationalInterval::new(r(lo), r(hi)).unwrap(),
        solvent_segments: number(ns),
        ..solution(p, "0")
    }
}

#[test]
fn symmetric_limit_handles_the_exact_critical_interaction_and_the_two_outer_feeds() {
    for n in [1, 4] {
        let mw = trace(MwdBasis::Number, &[(100 * n, 1)]);
        let critical = number(2).checked_div(number(n)).unwrap();
        let input = locate("1/2", n, "0", "4");
        let answer = input.separation_limit(&mw, r("0.001"), MAX_BOXES).unwrap();
        assert_eq!(answer.stable_through, critical);
        assert_eq!(answer.spinodal_chi, critical);
        assert_eq!(answer.bisections, 12);
        assert!(answer.splits_from > critical);
        assert!(answer.trial.distance.hi() < 0.0);
        // Equal segment counts give a symmetric binary with a common
        // horizontal tangent at p and 1-p when χ N = ln((1-p)/p)/(1-2p).
        for p in ["1/4", "3/4"] {
            let input = locate(p, n, "0", "4");
            let answer = input.separation_limit(&mw, r("0.001"), MAX_BOXES).unwrap();
            let limit = r("2.19722457733621938").checked_div(number(n)).unwrap();
            assert!(answer.stable_through < limit && limit < answer.splits_from);
            assert!(answer.spinodal_chi > answer.splits_from);
            let split = answer.trial.composition.fractions();
            assert_eq!(split[0].checked_add(split[1]).unwrap(), number(1));
            assert_eq!(split[1] > r(p), p == "1/4");
        }
    }
}

#[test]
fn two_equal_moment_feeds_change_order_with_concentration() {
    let a = trace(MwdBasis::Number, &[(100, 1), (300, 3)]);
    let b = trace(MwdBasis::Number, &[(200, 3), (400, 1)]);
    // Independent minima of entropy cost / squared displacement. Each
    // threshold uses the distribution at the specified feed concentration.
    for (p, lower, longer) in [
        ("0.01", "2.198052453", "2.038217443"),
        ("0.25", "1.302467325", "1.291761157"),
        ("0.80", "1.703799984", "1.717375604"),
    ] {
        let input = locate(p, 1, "0", "3");
        let first = input.separation_limit(&a, r("0.001"), MAX_BOXES).unwrap();
        let second = input.separation_limit(&b, r("0.001"), MAX_BOXES).unwrap();
        assert_eq!(first.spinodal_chi, second.spinodal_chi);
        assert_eq!(first.splits_from < second.stable_through, p == "0.80");
        assert_eq!(second.splits_from < first.stable_through, p != "0.80");
        for (mw, result, reference) in [(&a, first, lower), (&b, second, longer)] {
            assert!(result.stable_through < r(reference) && r(reference) < result.splits_from);
            assert!(
                result
                    .splits_from
                    .checked_sub(result.stable_through)
                    .unwrap()
                    <= r("0.001")
            );
            assert!(result.splits_from < result.spinodal_chi);
            let eval = |chi| {
                Solution {
                    chi: RationalInterval::point(chi),
                    ..input
                }
                .stability(mw, MAX_BOXES)
                .unwrap()
            };
            assert!(eval(result.stable_through).trial.is_none());
            let witness = eval(result.splits_from).trial.unwrap();
            assert_eq!(witness.composition, result.trial.composition);
            assert_eq!(witness.distance.lo(), result.trial.distance.lo());
            assert_eq!(witness.distance.hi(), result.trial.distance.hi());
            assert!(result.trial.distance.hi() < 0.0);
        }
    }
}

#[test]
fn a_tighter_limit_nests_and_keeps_every_slice_on_either_amount_basis() {
    let by_number = trace(
        MwdBasis::Number,
        &[(100, 2), (500, 8), (600, 3), (700, 0), (800, 1)],
    );
    let by_weight = trace(
        MwdBasis::Weight,
        &[(100, 2), (500, 40), (600, 18), (800, 8)],
    );
    let input = locate("0.01", 3, "0", "3");
    let coarse = input
        .separation_limit(&by_number, r("0.02"), MAX_BOXES)
        .unwrap();
    let a = input
        .separation_limit(&by_number, r("0.001"), MAX_BOXES)
        .unwrap();
    let b = input
        .separation_limit(&by_weight, r("0.001"), MAX_BOXES)
        .unwrap();
    assert!(a.boxes_checked <= MAX_BOXES && a.boxes_checked > coarse.boxes_checked);
    assert!(coarse.stable_through <= a.stable_through && a.splits_from <= coarse.splits_from);
    assert_eq!(a.chains.len(), 4);
    assert_eq!(a.chains, b.chains);
    assert_eq!(a.stable_through, b.stable_through);
    assert_eq!(a.splits_from, b.splits_from);
    assert_eq!(a.trial.composition, b.trial.composition);
    assert_eq!(a.trial.composition.fractions().len(), 5);
    // All probes in one limit query share one budget, including the two ends.
    assert_eq!(
        input
            .separation_limit(&by_weight, r("0.001"), a.boxes_checked - 1)
            .unwrap_err()
            .code,
        RefusalCode::BoundUnproven
    );
}

#[test]
fn no_threshold_when_an_interval_lacks_a_side_or_the_budget_cannot_resolve_it() {
    let mw = equal_mass();
    let ask = |low, high, width, budget| {
        locate("1/100", 1, low, high).separation_limit(&mw, r(width), budget)
    };
    let stable = ask("0", "0.7", "0.01", MAX_BOXES).unwrap_err();
    let splits = ask("1", "2", "0.01", MAX_BOXES).unwrap_err();
    assert!(stable.reason.contains("remains stable"));
    assert!(splits.reason.contains("already splits"));
    for err in [stable, splits, ask("0", "2", "0.001", 1).unwrap_err()] {
        assert_eq!(err.code, RefusalCode::BoundUnproven);
    }
    for err in [
        ask("0", "2", "0", MAX_BOXES).unwrap_err(),
        ask("0", "2", "-1", MAX_BOXES).unwrap_err(),
        ask("1", "1", "0.1", MAX_BOXES).unwrap_err(),
        ask("0", "2", "0.1", 0).unwrap_err(),
    ] {
        assert_eq!(err.code, RefusalCode::NetworkDomain);
    }
    let broad = ask("-0.1", "1", "2", MAX_BOXES).unwrap();
    assert_eq!(broad.bisections, 0);
    assert_eq!(broad.stable_through, r("-0.1"));
    assert_eq!(broad.splits_from, number(1));
    assert!(broad.trial.distance.hi() < 0.0);
}
