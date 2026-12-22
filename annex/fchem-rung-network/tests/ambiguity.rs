//! Exact ambiguity-to-gel controls; no parametric MWD or selected member is fitted.

use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::QuantityInput;
use fchem_polymer::{
    AmbiguityArchitecture, FiniteMwdSupport, MomentConstraint, MwdAmbiguitySet, MwdMoment,
    PopulationPoint,
};
use fchem_rung_network::{
    AmbiguityGelPoint, GelSetVerdict, GelThresholdRange, NetworkInput, NetworkSpecies, gel_point,
    gel_point_over_sets,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn set(functionalities: &[u32], mean: Option<&str>) -> MwdAmbiguitySet {
    let support = FiniteMwdSupport::new(
        functionalities
            .iter()
            .map(|f| PopulationPoint::new(q("2000"), *f).unwrap())
            .collect(),
        AmbiguityArchitecture::NetworkPrecursor,
        "synthetic joint-support control",
        "Only the declared mass/functionality populations occur in this control.",
    )
    .unwrap();
    let constraints = mean
        .map(|value| {
            vec![
                MomentConstraint::new(
                    MwdMoment::NumberFunctionality,
                    RationalInterval::point(q(value)),
                    "synthetic number-average functionality",
                )
                .unwrap(),
            ]
        })
        .unwrap_or_default();
    MwdAmbiguitySet::new(support, constraints).unwrap()
}

fn ratio(value: &str) -> QuantityInput {
    QuantityInput::illustrative(
        RationalInterval::point(q(value)),
        "synthetic fixed group ratio",
    )
    .unwrap()
}

fn calculate(a: &MwdAmbiguitySet, b: &MwdAmbiguitySet, r: &str) -> AmbiguityGelPoint {
    gel_point_over_sets(
        a,
        b,
        ratio(r),
        "Synthetic independent families at the fixed group ratio; explicit Cartesian product.",
    )
    .unwrap()
}

fn finite(result: &AmbiguityGelPoint) -> RationalInterval {
    match result.threshold {
        GelThresholdRange::Finite { squared, .. } => squared,
        other => panic!("expected a finite threshold range, found {other:?}"),
    }
}

#[test]
fn plan_triol_and_diol_tetrol_are_inside_one_exact_gel_range() {
    let a = set(&[2, 3, 4], Some("3"));
    let b = set(&[2], None);
    let result = calculate(&a, &b, "1");
    assert_eq!(result.side_a.bounds, bounds("3", "10/3"));
    assert_eq!(finite(&result), bounds("3/7", "1/2"));
    if let GelThresholdRange::Finite { root, .. } = result.threshold {
        assert!(root.contains((3.0f64 / 7.0).sqrt()));
        assert!(root.contains(1.0 / 2.0f64.sqrt()));
    }
    assert_eq!(
        result.positive_gel_at(q("3/5")).unwrap(),
        GelSetVerdict::NoMember
    );
    assert_eq!(
        result.positive_gel_at(q("7/10")).unwrap(),
        GelSetVerdict::SomeMembers
    );
    assert_eq!(
        result.positive_gel_at(q("3/4")).unwrap(),
        GelSetVerdict::EveryMember
    );
    assert_eq!(result.side_a.set_id, a.id());
    assert_eq!(result.side_b.set_id, b.id());
    assert_eq!(result.group_ratio.source(), "synthetic fixed group ratio");
    let triol = a
        .without_population(
            PopulationPoint::new(q("2000"), 4).unwrap(),
            "synthetic tetrol exclusion",
        )
        .unwrap();
    let refined = calculate(&triol, &b, "1");
    assert_eq!(finite(&refined), bounds("1/2", "1/2"));
    assert_eq!(
        refined.positive_gel_at(q("7/10")).unwrap(),
        GelSetVerdict::NoMember
    );
    assert_ne!(refined.side_a.set_id, result.side_a.set_id);
    assert_eq!(refined.side_b.set_id, result.side_b.set_id);
}

#[test]
fn group_moment_refinement_contracts_without_a_point_distribution_fit() {
    let a = set(&[2, 3, 4], Some("3"));
    let b = set(&[2], None);
    let narrower = a
        .with_constraint(
            MomentConstraint::new(
                MwdMoment::GroupFunctionality,
                bounds("3", "13/4"),
                "synthetic additional functionality measurement",
            )
            .unwrap(),
        )
        .unwrap();
    let before = finite(&calculate(&a, &b, "1"));
    let after = finite(&calculate(&narrower, &b, "1"));
    assert_eq!(after, bounds("4/9", "1/2"));
    assert!(after.lo() >= before.lo());
    assert!(after.hi() <= before.hi());
}

#[test]
fn no_branch_unbounded_threshold_and_criticality_are_distinct() {
    let no_branch = calculate(&set(&[1], None), &set(&[3], None), "1");
    assert_eq!(no_branch.threshold, GelThresholdRange::NoBranching);
    assert_eq!(no_branch.threshold_reachable, GelSetVerdict::NoMember);
    assert_eq!(no_branch.positive_gel_at_maximum, GelSetVerdict::NoMember);

    let borderline = calculate(&set(&[1, 2], None), &set(&[2], None), "1");
    assert_eq!(borderline.threshold_reachable, GelSetVerdict::SomeMembers);
    assert_eq!(borderline.positive_gel_at_maximum, GelSetVerdict::NoMember);

    let mixed = calculate(&set(&[1, 2], None), &set(&[3], None), "1");
    match mixed.threshold {
        GelThresholdRange::UnboundedAbove { squared_lower, .. } => {
            assert_eq!(squared_lower, q("1/2"));
        }
        other => panic!("expected an unbounded-above threshold, found {other:?}"),
    }
    assert_eq!(mixed.positive_gel_at_maximum, GelSetVerdict::SomeMembers);

    let critical = calculate(&set(&[2], None), &set(&[2], None), "1");
    assert_eq!(finite(&critical), bounds("1", "1"));
    assert_eq!(critical.threshold_reachable, GelSetVerdict::EveryMember);
    assert_eq!(critical.positive_gel_at_maximum, GelSetVerdict::NoMember);
}

#[test]
fn stoichiometric_limits_and_unsupported_query_domains_refuse() {
    let a = set(&[3], None);
    let b = set(&[3], None);
    for r in ["1/10", "10"] {
        let result = calculate(&a, &b, r);
        assert_eq!(result.threshold_reachable, GelSetVerdict::NoMember);
        assert_eq!(result.positive_gel_at_maximum, GelSetVerdict::NoMember);
    }
    let limiting = calculate(&a, &b, "10");
    assert_eq!(limiting.maximum_conversion_a, q("1/10"));
    assert!(limiting.positive_gel_at(q("11/100")).is_err());
    assert!(limiting.positive_gel_at(q("-1/100")).is_err());
    let uncertain = QuantityInput::illustrative(bounds("1/2", "1"), "varying ratio").unwrap();
    assert!(gel_point_over_sets(&a, &b, uncertain, "explicit product").is_err());
    assert!(gel_point_over_sets(&a, &b, ratio("0"), "explicit product").is_err());
    assert!(
        gel_point_over_sets(&a, &b, QuantityInput::command(q("1")), "explicit product").is_err()
    );
    assert!(gel_point_over_sets(&a, &b, ratio("1"), " ").is_err());
    let possible_inert = set(&[0, 3], None);
    assert!(gel_point_over_sets(&possible_inert, &b, ratio("1"), "explicit product").is_err());
}

#[test]
fn exact_member_controls_match_the_existing_network_solver() {
    let a = set(&[2, 3, 4], Some("3"));
    let b = set(&[2], None);
    let result = calculate(&a, &b, "1");
    let GelThresholdRange::Finite { squared, root } = result.threshold else {
        panic!("control has a finite threshold range");
    };
    let root_lo = Rational::from_f64_exact(root.lo()).unwrap();
    let root_hi = Rational::from_f64_exact(root.hi()).unwrap();
    let lower_square = root_lo.checked_mul(root_lo).unwrap();
    let upper_square = root_hi.checked_mul(root_hi).unwrap();
    for i in 0..=32 {
        let t = Rational::new(i, 64).unwrap();
        let middle = Rational::ONE
            .checked_sub(q("2").checked_mul(t).unwrap())
            .unwrap();
        let populations = [t, middle, t];
        let species = [2, 3, 4]
            .into_iter()
            .zip(populations)
            .map(|(f, amount)| {
                NetworkSpecies::new(
                    format!("a-{f}"),
                    f,
                    amount,
                    amount.checked_mul(q("2000")).unwrap(),
                )
                .unwrap()
            })
            .collect();
        let input = NetworkInput::new(
            species,
            vec![NetworkSpecies::new("b-2", 2, q("3/2"), q("3000")).unwrap()],
            QuantityInput::illustrative(bounds("1", "1"), "synthetic conversion").unwrap(),
        )
        .unwrap();
        let member = gel_point(&input).unwrap().radicand.unwrap();
        assert!(a.contains(&populations).unwrap());
        assert!(squared.contains(member));
        assert!(lower_square <= member);
        assert!(upper_square >= member);
    }
}
