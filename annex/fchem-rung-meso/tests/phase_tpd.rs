//! Global phase stability (FW-72.05), checked against answers this code does not produce: the closed-form binodal of a
//! symmetric binary, the exact first-order threshold of a symmetric ternary, and 50-digit values of the
//! tangent-plane distance taken from the definition of `g`.

use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_rung_meso::migration::phase_tpd::{
    LocalCurvature, MAX_BOXES, PhaseStability, PhaseStabilityVerdict, phase_stability,
};

#[allow(dead_code)]
#[path = "../examples/phase_stability.rs"]
mod cli;

fn exact(text: &str) -> Rational {
    text.parse().expect("a rational literal")
}

fn points(values: &[&str]) -> Vec<RationalInterval> {
    values
        .iter()
        .map(|v| RationalInterval::point(exact(v)))
        .collect()
}

fn mixture(segments: &[&str], chi: &[&str]) -> FloryHuggins {
    FloryHuggins::new(&points(segments), &points(chi)).expect("a valid mixture")
}

fn composition(values: &[&str]) -> Composition {
    Composition::new(values.iter().map(|v| exact(v)).collect()).expect("a valid composition")
}

fn decide(model: &FloryHuggins, feed: &Composition) -> PhaseStability {
    phase_stability(model, feed, MAX_BOXES).expect("a decided feed")
}

/// Whether the feed was proved to split. A claimed split is re-proved here from its trial phase alone.
fn splits(model: &FloryHuggins, feed: &Composition) -> bool {
    match decide(model, feed).verdict() {
        PhaseStabilityVerdict::CertifiedUnstable { trial, distance } => {
            let again = model
                .tangent_plane_distance(feed, trial)
                .expect("a valid trial");
            assert!(
                again.hi() < 0.0 && distance.hi() < 0.0,
                "{trial:?} proves nothing: {again:?}"
            );
            true
        }
        PhaseStabilityVerdict::CertifiedGloballyStable => false,
    }
}

#[test]
fn the_distance_encloses_fifty_digit_values_of_its_definition() {
    // g(x) - g(a) - grad g(a).(x - a), evaluated with 50-digit decimals outside this repository's code.
    type Case = (
        &'static [&'static str],
        &'static [&'static str],
        &'static [&'static str],
        &'static [&'static str],
        f64,
    );
    let cases: [Case; 3] = [
        (
            &["1", "1"],
            &["2.5"],
            &["0.2", "0.8"],
            &["0.75", "0.25"],
            -0.055_720_822_464_680_63,
        ),
        (
            &["1000", "1", "4"],
            &["0.4", "0.5", "0.6"],
            &["0.05", "0.6", "0.35"],
            &["0.5", "0.25", "0.25"],
            0.071_304_593_419_196_23,
        ),
        // A trial on the boundary: the first component is absent.
        (
            &["100", "1", "1"],
            &["0.3", "0.9", "0.2"],
            &["0.1", "0.3", "0.6"],
            &["0", "0.25", "0.75"],
            0.009_277_274_287_168_66,
        ),
    ];
    for (segments, chi, feed, trial, reference) in cases {
        let distance = mixture(segments, chi)
            .tangent_plane_distance(&composition(feed), &composition(trial))
            .expect("a valid query");
        assert!(
            distance.contains(reference),
            "{distance:?} misses {reference}"
        );
        assert!(distance.width() < 1e-13, "{distance:?} is loose");
    }
}

#[test]
fn verdicts_fall_on_the_right_side_of_the_exact_binodal() {
    // For N = 1 and one chi, the feed x is on the binodal at chi = ln((1 - x) / x) / (1 - 2 x). One percent either way.
    for (x, below, above) in [
        ("0.01", "4.642", "4.736"),
        ("0.05", "3.239", "3.304"),
        ("0.1", "2.719", "2.774"),
        ("0.2", "2.287", "2.334"),
        ("0.3", "2.097", "2.139"),
        ("0.4", "2.007", "2.048"),
    ] {
        let rest = Rational::ONE.checked_sub(exact(x)).expect("in range");
        let feed = Composition::new(vec![exact(x), rest]).expect("a valid feed");
        assert!(
            !splits(&mixture(&["1", "1"], &[below]), &feed),
            "{x} at chi {below}"
        );
        assert!(
            splits(&mixture(&["1", "1"], &[above]), &feed),
            "{x} at chi {above}"
        );
    }
}

#[test]
fn a_metastable_feed_passes_the_local_check_and_is_proved_to_split() {
    // Binary, chi = 2.5: the binodal is at x = 0.145 and the spinodal at x = 0.276.
    let binary = mixture(&["1", "1"], &["2.5"]);
    let feed = composition(&["0.2", "0.8"]);
    assert_eq!(decide(&binary, &feed).curvature(), LocalCurvature::Convex);
    assert!(splits(&binary, &feed));
    // Polymer (N = 1000), solvent, and plasticizer (N = 4).
    let blend = mixture(&["1000", "1", "4"], &["0.3", "0.3", "0.9"]);
    for feed in [&["0.4", "0.2", "0.4"], &["0.6", "0.05", "0.35"]] {
        let feed = composition(feed);
        assert_eq!(decide(&blend, &feed).curvature(), LocalCurvature::Convex);
        assert!(splits(&blend, &feed));
    }
}

#[test]
fn named_binary_feeds_split_no_deeper_than_the_lowest_distance() {
    // FW-72.06. The last column is the lowest distance on a grid of 10,000 trials with 50-digit decimals, outside this
    // repository's code. Two polymer feeds and one symmetric feed look stable to the local check.
    let (convex, spinodal) = (LocalCurvature::Convex, LocalCurvature::Spinodal);
    for (n, chi, feed, curvature, lowest) in [
        ("1", "2.5", ["0.18", "0.82"], convex, -0.059_096_97),
        ("1", "2.5", ["0.5", "0.5"], spinodal, -0.035_852_51),
        ("100", "0.8", ["0.05", "0.95"], spinodal, -0.028_643_76),
        ("100", "0.8", ["0.15", "0.85"], spinodal, -0.011_114_29),
        ("100", "0.8", ["0.01", "0.99"], convex, -0.032_315_66),
        ("100", "0.8", ["0.45", "0.55"], convex, -0.009_663),
    ] {
        let model = mixture(&[n, "1"], &[chi]);
        let found = decide(&model, &composition(&feed));
        assert_eq!(found.curvature(), curvature, "N {n}, feed {feed:?}");
        let PhaseStabilityVerdict::CertifiedUnstable { distance, .. } = found.verdict() else {
            panic!("N {n}, feed {feed:?} was called stable");
        };
        let reached = (distance.lo(), distance.hi());
        assert!(
            reached.1 < 0.0 && reached.0 > lowest - 1e-6,
            "N {n}, feed {feed:?}: {reached:?} against {lowest}"
        );
    }
    assert!(!splits(
        &mixture(&["1", "1"], &["1.5"]),
        &composition(&["0.5", "0.5"])
    ));
}

#[test]
fn the_equal_ternary_splits_above_four_ln_two_and_not_below() {
    // Three equal components split first-order at chi = 4 ln 2 = 2.77259, below their spinodal at chi = 3.
    let feed = composition(&["1/3", "1/3", "1/3"]);
    for (chi, split) in [
        ("2.4", false),
        ("2.75", false),
        ("2.78", true),
        ("2.9", true),
    ] {
        let model = mixture(&["1", "1", "1"], &[chi, chi, chi]);
        assert_eq!(splits(&model, &feed), split, "chi {chi}");
        assert_eq!(
            decide(&model, &feed).curvature(),
            LocalCurvature::Convex,
            "chi {chi}"
        );
    }
}

#[test]
fn a_certified_stable_feed_has_no_lower_phase_on_a_grid() {
    let model = mixture(&["1000", "1", "4"], &["0.3", "0.2", "0.3"]);
    let feed = composition(&["0.4", "0.2", "0.4"]);
    assert!(!splits(&model, &feed));
    for i in 0..=40_i128 {
        for j in 0..=40 - i {
            let at = |k| Rational::new(k, 40).expect("a fraction");
            let trial =
                Composition::new(vec![at(i), at(j), at(40 - i - j)]).expect("on the simplex");
            let distance = model
                .tangent_plane_distance(&feed, &trial)
                .expect("a valid trial");
            assert!(
                distance.hi() >= 0.0,
                "{trial:?} lies below the plane: {distance:?}"
            );
        }
    }
}

#[test]
fn renaming_the_components_keeps_the_verdict() {
    for (chi, feed, split) in [
        (["0.3", "0.3", "0.9"], ["0.4", "0.2", "0.4"], true),
        (["0.3", "0.2", "0.3"], ["0.4", "0.2", "0.4"], false),
    ] {
        assert_eq!(
            splits(&mixture(&["1000", "1", "4"], &chi), &composition(&feed)),
            split
        );
        // Order (2, 0, 1): pairs (2,0), (2,1), (0,1).
        let model = mixture(&["4", "1000", "1"], &[chi[1], chi[2], chi[0]]);
        assert_eq!(
            splits(&model, &composition(&[feed[2], feed[0], feed[1]])),
            split
        );
    }
}

#[test]
fn an_undecidable_or_unfinished_search_refuses_and_never_says_stable() {
    let middle = composition(&["0.5", "0.5"]);
    // At the critical point the distance is zero to fourth order.
    let started = std::time::Instant::now();
    let critical =
        phase_stability(&mixture(&["1", "1"], &["2"]), &middle, MAX_BOXES).expect_err("critical");
    println!(
        "critical point: {MAX_BOXES} boxes in {:?}",
        started.elapsed()
    );
    assert_eq!(critical.code, RefusalCode::BoundUnproven);
    assert!(critical.reason.contains("Unresolved"), "{critical}");
    // The chi range holds both a stable and an unstable mixture.
    let range = |lo, hi| {
        let chi = RationalInterval::new(exact(lo), exact(hi)).expect("ordered");
        FloryHuggins::new(&points(&["1", "1"]), &[chi]).expect("a valid mixture")
    };
    let straddles =
        phase_stability(&range("1.9", "2.1"), &middle, MAX_BOXES).expect_err("straddles");
    assert_eq!(straddles.code, RefusalCode::BoundUnproven);
    // A whole range can still be decided.
    assert!(splits(&range("2.2", "2.6"), &middle));
    assert!(!splits(&range("1.2", "1.9"), &middle));
    // A stable feed whose proof needs more boxes than it is given.
    let model = mixture(&["1", "1"], &["2.5"]);
    let feed = composition(&["0.14", "0.86"]);
    let needed = decide(&model, &feed).boxes_checked();
    assert!(needed > 1);
    let short = phase_stability(&model, &feed, needed - 1).expect_err("out of boxes");
    assert_eq!(short.code, RefusalCode::BoundUnproven);
    // Just below the critical chi = 2 the feed is stable, and four boxes cannot show it.
    let near = phase_stability(&mixture(&["1", "1"], &["1.999"]), &middle, 4).expect_err("near");
    assert_eq!(near.code, RefusalCode::BoundUnproven);
}

#[test]
fn a_feed_inside_the_spinodal_splits_and_still_refuses_an_ordinary_transient() {
    let model = mixture(&["1", "1"], &["2.5"]);
    let inside = decide(&model, &composition(&["0.5", "0.5"]));
    assert_eq!(inside.curvature(), LocalCurvature::Spinodal);
    assert!(matches!(
        inside.verdict(),
        PhaseStabilityVerdict::CertifiedUnstable { .. }
    ));
    let refusal = inside.require_downhill_transport().expect_err("uphill");
    assert_eq!(refusal.code.as_str(), "FCHEM-RUNG-SPINODAL-UNREGULARIZED");
    // Metastable: diffusion is downhill, and the feed still splits.
    decide(&model, &composition(&["0.2", "0.8"]))
        .require_downhill_transport()
        .expect("downhill");
}

#[test]
fn malformed_mixtures_and_compositions_are_refused() {
    assert!(Composition::new(vec![exact("0.5"), exact("0.4")]).is_err());
    assert!(Composition::new(vec![exact("1.5"), exact("-0.5")]).is_err());
    assert!(FloryHuggins::new(&points(&["1", "0"]), &points(&["1"])).is_err());
    assert!(FloryHuggins::new(&points(&["1", "1", "1"]), &points(&["1"])).is_err());
    let model = mixture(&["1", "1"], &["1"]);
    let good = composition(&["0.5", "0.5"]);
    for feed in [
        composition(&["0", "1"]),
        composition(&["0.2", "0.3", "0.5"]),
    ] {
        assert!(model.tangent_plane_distance(&feed, &good).is_err());
        assert!(phase_stability(&model, &feed, MAX_BOXES).is_err());
    }
    for boxes in [0, MAX_BOXES + 1] {
        assert!(phase_stability(&model, &good, boxes).is_err());
    }
}

#[test]
fn the_command_reports_a_hidden_split_and_types_its_refusals() {
    let run = |line: &str| cli::execute(&line.split(' ').map(str::to_owned).collect::<Vec<_>>());
    let (record, code) =
        run("--segments 1000 1 4 --chi 0.3 0.3 0.9 --feed 0.4 0.2 0.4 --source illustrative");
    assert_eq!(code, 0, "{record}");
    for part in [
        "\"verdict\":\"splits\"",
        "\"local_curvature\":\"convex\"",
        "\"colour\":\"Estimated\",\"admitted\":false",
        "\"transient_refusal\":null",
    ] {
        assert!(record.contains(part), "{record}");
    }
    let (record, code) = run("--segments 1 1 --chi 1.2..1.9 --feed 0.5 0.5 --source illustrative");
    assert!(
        code == 0 && record.contains("\"verdict\":\"stable\""),
        "{record}"
    );
    let (record, code) = run("--segments 1 1 --chi 1.9..2.1 --feed 0.5 0.5 --source illustrative");
    assert!(
        code == 2 && record.contains("FCHEM-CLM-BOUND-UNPROVEN"),
        "{record}"
    );
    for line in [
        "--segments 1 1 --chi 1 --feed 0.5 0.5",
        "--segments 1 1 --chi 1 --feed 0.5 0.4 --source illustrative",
        "--segments 1 1 --chi 1 --feed 0.5 0.5 --source illustrative --feed 0.5 0.5",
        "--segments 1 1 --chi 1 --feed 0.5 0.5 --source illustrative --colour Verified",
    ] {
        let (record, code) = run(line);
        assert!(
            code == 2 && record.contains("\"refusal\":\"FCHEM-RUNG-OUT-OF-DOMAIN\""),
            "{record}"
        );
    }
}
