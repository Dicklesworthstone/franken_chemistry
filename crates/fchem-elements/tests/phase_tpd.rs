//! FW-72.06: one trial phase proves a split, a forged one proves nothing, and the empty boundary is evaluated exactly.
//! Reference distances are 50-digit values of the definition, computed outside this repository's code.

use fchem_elements::enclosure::Interval;
use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::{Rational, RationalInterval};

/// The distance of a binary trial `x` for the feed `a`, both as the fraction of the first component.
fn distance(segments: [i128; 2], chi: &str, a: &str, x: &str) -> Interval {
    let binary = |text: &str| {
        let x: Rational = text.parse().unwrap();
        Composition::new(vec![x, Rational::ONE.checked_sub(x).unwrap()]).unwrap()
    };
    FloryHuggins::new(
        &segments.map(|n| RationalInterval::point(Rational::integer(n))),
        &[RationalInterval::point(chi.parse().unwrap())],
    )
    .unwrap()
    .tangent_plane_distance(&binary(a), &binary(x))
    .unwrap()
}

#[test]
fn a_real_trial_phase_proves_the_split_and_a_forged_one_does_not() {
    // A metastable feed: the binodal of chi = 2.5 is at 0.1448 and the spinodal at 0.2764.
    let real = distance([1, 1], "2.5", "0.18", "0.8552");
    assert!(real.contains(-0.058_088_383_829_009_09), "{real:?}");
    assert!(real.hi() < 0.0 && real.width() < 1e-13, "{real:?}");
    // At chi = 1.5 the mixture is stable, so no trial can prove otherwise.
    let forged = distance([1, 1], "1.5", "0.5", "0.8");
    assert!(forged.contains(0.057_744_757_021_757_43), "{forged:?}");
    assert!(forged.lo() > 0.0, "{forged:?}");
    for percent in 0..=100 {
        let trial = format!("{percent}/100");
        let found = distance([1, 1], "1.5", "0.5", &trial);
        assert!(found.hi() >= 0.0, "{trial}: {found:?}");
    }
}

#[test]
fn a_trial_without_the_polymer_or_with_a_trace_of_it_stays_finite() {
    // N = 100 in solvent at chi = 0.8: the feed 0.45 splits towards the empty boundary.
    let limit = -0.009_662_999_244_379_55;
    let empty = distance([100, 1], "0.8", "0.45", "0");
    assert!(empty.contains(limit) && empty.hi() < 0.0, "{empty:?}");
    let trace = distance([100, 1], "0.8", "0.45", "1/1000000000000000000000000000000");
    for found in [empty, trace] {
        assert!((found.lo() - limit).abs() < 1e-13, "{found:?}");
        assert!((found.hi() - limit).abs() < 1e-13, "{found:?}");
    }
}
