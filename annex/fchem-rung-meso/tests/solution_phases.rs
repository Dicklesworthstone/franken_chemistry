//! Independent common tangents from a 67-place solve in the two total
//! concentrations, compared with the tilt and phase-volume formulation.
//! The reference checks all exchange potentials, the tangent intercept,
//! closure in both phases and every lever balance to better than 1e-47.

use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::enclosure::{Interval, rational_enclosure as enclose};
use fchem_elements::{Rational as Q, RationalInterval as Band, RefusalCode};
use fchem_polymer::{CalibrationBasis, GpcTrace, Mwd, MwdBasis, MwdForm};
use fchem_rung_meso::migration::coexistence::coexisting_phases;
use fchem_rung_meso::migration::phase_tpd::MAX_BOXES;
use fchem_rung_meso::migration::solution::Solution;
use fchem_rung_meso::migration::solution::phases::{PhasePair, SolutionPhases};

fn input(basis: MwdBasis, weights: &[(i128, i128)]) -> Mwd {
    let trace = GpcTrace::new(
        weights
            .iter()
            .map(|&(n, w)| (Q::integer(100 * n), Q::integer(w))),
    )
    .unwrap();
    Mwd::new(
        basis,
        MwdForm::Tabulated {
            trace,
            calibration: CalibrationBasis::Conventional("illustrative".to_owned()),
        },
    )
    .unwrap()
}

fn by_mass(weights: &[(i128, i128)]) -> Mwd {
    input(MwdBasis::Weight, weights)
}

fn solution(p: &str, chi: &str) -> Solution {
    Solution {
        solvent_segments: Q::ONE,
        segment_g_mol: Q::integer(100),
        polymer_volume: p.parse().unwrap(),
        chi: Band::point(chi.parse().unwrap()),
    }
}

fn balance(s: Solution, result: &SolutionPhases) -> &PhasePair {
    let pair = result.pair.as_ref().expect("two phases");
    assert!(result.stability.trial.is_some());
    assert!(
        pair.boxes_checked > 0 && pair.boxes_checked + result.stability.boxes_checked <= MAX_BOXES
    );
    let share = pair.rich_share;
    let one = Interval::point(1.);
    assert!(0. < share.lo() && share.hi() < 1.);
    assert!(pair.polymer[0].hi() < pair.polymer[1].lo());
    assert!(pair.energy_decrease.lo() > 0.);
    let feed = &result.stability.chains;
    assert_eq!(feed.len(), pair.chains.len());
    let solvent = Q::ONE.checked_sub(s.polymer_volume).unwrap();
    let mut x = Interval::point(0.);
    let mut y = x;
    for (part, a) in std::iter::once((pair.solvent, solvent)).chain(
        pair.chains
            .iter()
            .copied()
            .zip(feed.iter().map(|c| c.volume)),
    ) {
        let total = (one - share) * part.in_poor + share * part.in_rich;
        assert!(total.intersect(enclose(a)).is_some());
        assert!(
            (part.sent_to_rich * enclose(a))
                .intersect(share * part.in_rich)
                .is_some()
        );
        for value in [part.in_poor, part.in_rich, part.sent_to_rich] {
            assert!(0. <= value.lo() && value.hi() <= 1.);
        }
        x = x + part.in_poor;
        y = y + part.in_rich;
    }
    assert!(x.contains(1.) && y.contains(1.));
    assert!(
        pair.chains
            .windows(2)
            .all(|c| c[0].sent_to_rich.hi() < c[1].sent_to_rich.lo())
    );
    pair
}

fn check(s: Solution, m: &Mwd, expected: [f64; 4]) -> PhasePair {
    let result = s.phases(m, MAX_BOXES).unwrap();
    let a = balance(s, &result);
    for (found, want) in [a.polymer[0], a.polymer[1], a.rich_share, a.energy_decrease]
        .into_iter()
        .zip(expected)
    {
        assert!(
            found.contains(want) && found.width() < 1e-7,
            "{found:?} should enclose {want}"
        );
    }
    a.clone()
}

#[test]
fn binary_endpoints_match_independent_stability_brackets() {
    for (n, p, chi, truth) in [
        (
            1,
            "0.5",
            "2.5",
            [
                0.1447941082560648,
                0.8552058917439351,
                0.5,
                0.035852514953871956,
            ],
        ),
        (
            1,
            "0.25",
            "2.5",
            [
                0.1447941082560648,
                0.8552058917439351,
                0.148091422734307,
                0.010414550895008912,
            ],
        ),
        (
            100,
            "0.05",
            "0.8",
            [
                1.6535995049446743e-5,
                0.508411752974876,
                0.0983161570674925,
                0.002779151063468284,
            ],
        ),
    ] {
        let s = solution(p, chi);
        let pair = check(s, &by_mass(&[(n, 1)]), truth);
        let sizes = [Q::integer(n), Q::ONE].map(Band::point);
        let model = FloryHuggins::new(&sizes, &[s.chi]).unwrap();
        let a = s.polymer_volume;
        let feed = Composition::new(vec![a, Q::ONE.checked_sub(a).unwrap()]).unwrap();
        let reference = coexisting_phases(&model, &feed).unwrap();
        assert!(reference[1].share.intersect(pair.rich_share).is_some());
        for (q, end) in pair.polymer.into_iter().zip(reference) {
            assert!(q.intersect(end.fractions[0]).is_some());
        }
    }
}

#[test]
fn a_small_phase_can_carry_nearly_every_long_chain() {
    let m = by_mass(&[(1, 1), (40, 1)]);
    let counts = input(MwdBasis::Number, &[(1, 40), (8, 0), (40, 1)]);
    let s = solution("0.01", "1");
    let a = check(
        s,
        &m,
        [
            0.005038715489015716,
            0.6585964495945886,
            0.007591195470701689,
            0.0004425146549991924,
        ],
    );
    assert!(a.chains[0].sent_to_rich.contains(0.009606435296019192));
    assert!(a.chains[1].sent_to_rich.contains(0.9903004417405117));
    assert!(a.solvent.sent_to_rich.contains(0.002617839480322257));
    assert!(a.chains[1].in_poor.contains(4.886876363460331e-5));
    let b = s.phases(&counts, MAX_BOXES).unwrap().pair.unwrap();
    assert_eq!(a.polymer, b.polymer);
    assert_eq!(a.rich_share, b.rich_share);
    check(
        solution("0.25", "1"),
        &m,
        [
            0.11998427737649353,
            0.6121376067147046,
            0.26417726930413343,
            0.006713913032793892,
        ],
    );
}

#[test]
fn equal_moments_can_change_which_feed_separates() {
    let a = by_mass(&[(1, 1), (3, 9)]);
    let b = by_mass(&[(2, 6), (4, 4)]);
    assert_eq!((a.mn(), a.mw()), (b.mn(), b.mw()));
    let dilute = solution("0.01", "2.1");
    let dense = solution("0.8", "1.71");
    assert!(dilute.phases(&a, MAX_BOXES).unwrap().pair.is_none());
    check(
        dilute,
        &b,
        [
            0.009001019360850735,
            0.9089607552881753,
            0.0011100281482258854,
            2.86774485360714e-5,
        ],
    );
    assert!(dense.phases(&b, MAX_BOXES).unwrap().pair.is_none());
    check(
        dense,
        &a,
        [
            0.07281984578001317,
            0.8021771393434676,
            0.9970149892752418,
            4.9181120247204235e-6,
        ],
    );
}

#[test]
fn even_a_trace_phase_requires_a_global_check() {
    let s = solution("0.01", "1.81");
    let m = by_mass(&[(1, 6), (3, 1), (5, 5)]);
    let pair = check(
        s,
        &m,
        [
            0.009935034587197134,
            0.8745056672980247,
            7.514182224669218e-5,
            9.056063911359907e-8,
        ],
    );
    assert!(pair.rich_share.hi() < 0.0001);
    let first = s.stability(&m, MAX_BOXES).unwrap();
    let short = s.phases(&m, first.boxes_checked).unwrap_err();
    assert_eq!(short.code, RefusalCode::BoundUnproven);
    check(
        solution("0.4", "1.1"),
        &by_mass(&[(1, 1), (5, 1), (20, 2)]),
        [
            0.134571510996362,
            0.6286045525200108,
            0.537268698030863,
            0.006365667275914794,
        ],
    );
}

#[test]
fn a_dilute_feed_with_a_large_solvent_correction() {
    // This dilute tail was missed with starts tied to p and p/2.
    let mut s = solution("0.025", "1.5");
    s.solvent_segments = "0.75".parse().unwrap();
    s.segment_g_mol = Q::integer(400);
    let pair = check(
        s,
        &by_mass(&[(5, 19), (38, 3), (170, 1)]),
        [
            0.023540525482342308,
            0.7191469217013324,
            0.0020981326876675557,
            0.000279356946976031,
        ],
    );
    assert!(pair.chains[2].sent_to_rich.contains(0.9999932959100776));
}

#[test]
fn equal_sizes_near_criticality_and_far_from_the_middle_of_the_gap() {
    for (sites, n, p, chi, reference) in [
        (
            "0.5",
            1,
            "0.5",
            "4.0002",
            [
                0.493876551196762,
                0.506123448803238,
                0.5,
                3.7497750122939966e-9,
            ],
        ),
        (
            "2.5",
            5,
            "0.5",
            "0.80004",
            [
                0.493876551196762,
                0.506123448803238,
                0.5,
                7.499550024587994e-10,
            ],
        ),
        (
            "0.5",
            1,
            "0.08",
            "20",
            [
                4.543914238372453e-5,
                0.9999545608576162,
                0.0799618276513601,
                0.9145520955180576,
            ],
        ),
    ] {
        let mut s = solution(p, chi);
        s.solvent_segments = sites.parse().unwrap();
        s.segment_g_mol = Q::integer(200);
        let m = by_mass(&[(n, 1)]);
        let pair = check(s, &m, reference);
        assert!(pair.boxes_checked <= 64);
        let feed_only = s.stability(&m, MAX_BOXES).unwrap().boxes_checked;
        assert_eq!(
            s.phases(&m, feed_only).unwrap_err().code,
            RefusalCode::BoundUnproven
        );
    }
}

#[test]
fn no_spurious_phase_at_criticality_or_across_interactions() {
    let m = by_mass(&[(1, 1)]);
    for s in [solution("0.5", "2"), solution("0.1", "2.5")] {
        let answer = s.phases(&m, MAX_BOXES).unwrap();
        assert!(answer.pair.is_none() && answer.stability.trial.is_none());
    }
    let mut s = solution("0.5", "2.5");
    s.chi = Band::new(s.chi.lo(), Q::integer(3)).unwrap();
    assert!(s.phases(&m, MAX_BOXES).is_err());
}
