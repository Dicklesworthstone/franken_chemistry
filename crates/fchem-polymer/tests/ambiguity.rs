//! Exact finite-support controls for the bounded BD-562 implementation.

use fchem_elements::codec;
use fchem_elements::{Rational, RationalInterval};
use fchem_polymer::{
    AmbiguityArchitecture, Code, FiniteMwdSupport, MomentConstraint, MwdAmbiguitySet,
    MwdMoment, PopulationExclusion, PopulationPoint,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn point(mass: i128, functionality: u32) -> PopulationPoint {
    PopulationPoint::new(Rational::integer(mass), functionality).unwrap()
}

fn support(points: Vec<PopulationPoint>) -> FiniteMwdSupport {
    FiniteMwdSupport::new(
        points,
        AmbiguityArchitecture::NetworkPrecursor,
        "synthetic exact control; not a measured material",
        "Only the listed joint populations are possible in this control.",
    )
    .unwrap()
}

fn measured(kind: MwdMoment, lo: &str, hi: &str, source: &str) -> MomentConstraint {
    MomentConstraint::new(kind, bounds(lo, hi), source).unwrap()
}

fn triol_set() -> MwdAmbiguitySet {
    MwdAmbiguitySet::new(
        support(vec![point(2000, 2), point(2000, 3), point(2000, 4)]),
        vec![
            measured(MwdMoment::Mn, "2000", "2000", "synthetic Mn"),
            measured(MwdMoment::Mw, "2000", "2000", "synthetic Mw"),
            measured(MwdMoment::NumberFunctionality, "3", "3", "synthetic f_n"),
        ],
    )
    .unwrap()
}

fn moment(set: &MwdAmbiguitySet, kind: MwdMoment) -> RationalInterval {
    set.moment_bounds(kind).unwrap().bounds
}

#[test]
fn equal_mn_mw_leave_both_plan_distributions_and_two_additional_vertices() {
    let set = MwdAmbiguitySet::new(
        support([500, 1000, 2500, 3000, 4000].map(|m| point(m, 3)).to_vec()),
        vec![
            measured(MwdMoment::Mn, "2000", "2000", "§13.4 synthetic Mn"),
            measured(MwdMoment::Mw, "2500", "2500", "§13.4 synthetic Mw"),
        ],
    )
    .unwrap();
    for fractions in [
        ["0", "1/2", "0", "1/2", "0"],
        ["2/7", "0", "2/3", "0", "1/21"],
        ["3/10", "0", "1/2", "1/5", "0"],
        ["0", "4/9", "4/9", "0", "1/9"],
    ] {
        assert!(set.contains(&fractions.map(q)).unwrap());
    }
    assert_eq!(set.vertex_count(), 4);
    let mz = set.moment_bounds(MwdMoment::Mz).unwrap();
    assert_eq!(mz.bounds, bounds("2650", "2900"));
    assert_eq!(mz.denominator_lower_bound, q("5000000"));
    assert_eq!(mz.set_id, set.id());
    assert_eq!(moment(&set, MwdMoment::Mn), bounds("2000", "2000"));
    assert_eq!(moment(&set, MwdMoment::Mw), bounds("2500", "2500"));
}

#[test]
fn functionality_measurement_and_exclusion_only_intersect_the_original_set() {
    let original = triol_set();
    assert!(original.contains(&[q("0"), q("1"), q("0")]).unwrap());
    assert!(original.contains(&[q("1/2"), q("0"), q("1/2")]).unwrap());
    assert_eq!(
        moment(&original, MwdMoment::GroupFunctionality),
        bounds("3", "10/3"),
    );
    let measured_set = original
        .with_constraint(measured(
            MwdMoment::GroupFunctionality,
            "3",
            "13/4",
            "additional synthetic group measurement",
        ))
        .unwrap();
    assert_eq!(
        moment(&measured_set, MwdMoment::GroupFunctionality),
        bounds("3", "13/4"),
    );
    assert!(!measured_set.contains(&[q("1/2"), q("0"), q("1/2")]).unwrap());
    let refined = measured_set
        .without_population(point(2000, 4), "synthetic tetrol exclusion")
        .unwrap();
    assert_eq!(
        moment(&refined, MwdMoment::GroupFunctionality),
        bounds("3", "3"),
    );
    assert_eq!(refined.vertex_count(), 1);
    assert_eq!(original.vertex_count(), 2);
    assert_eq!(refined.support(), original.support());
    assert_eq!(refined.exclusions()[0].source(), "synthetic tetrol exclusion");
    assert_eq!(refined.constraints(), measured_set.constraints());
    assert_ne!(refined.id(), original.id());
    let contradictory = measured(MwdMoment::Mn, "2100", "2100", "contradiction");
    assert!(original.with_constraint(contradictory).is_err());
    assert!(
        refined
            .without_population(point(2000, 3), "exclude remaining population")
            .is_err()
    );
}

#[test]
fn joint_mass_functionality_pairing_survives_constraints() {
    let set = MwdAmbiguitySet::new(
        support(vec![point(1000, 2), point(2000, 4)]),
        vec![measured(
            MwdMoment::Mn,
            "1500",
            "1500",
            "synthetic joint control",
        )],
    )
    .unwrap();
    assert_eq!(set.vertex_count(), 1);
    assert!(set.contains(&[q("1/2"), q("1/2")]).unwrap());
    assert!(!set.contains(&[q("1/3"), q("2/3")]).unwrap());
    assert_eq!(moment(&set, MwdMoment::NumberFunctionality), bounds("3", "3"));
    assert_eq!(moment(&set, MwdMoment::GroupFunctionality), bounds("10/3", "10/3"));
}

#[test]
fn zero_group_distributions_are_retained_and_undefined_group_moments_refuse() {
    let set = MwdAmbiguitySet::new(
        support(vec![point(1000, 0), point(1000, 2)]),
        vec![],
    )
    .unwrap();
    assert!(set.contains(&[q("1"), q("0")]).unwrap());
    assert_eq!(moment(&set, MwdMoment::NumberFunctionality), bounds("0", "2"));
    let refusal = set.moment_bounds(MwdMoment::GroupFunctionality).unwrap_err();
    assert_eq!(refusal.code, Code::MwdInvalid);
    assert!(refusal.reason.contains("zero-denominator"));
    let undefined = measured(
        MwdMoment::GroupFunctionality,
        "2",
        "2",
        "0/0 is not a group moment",
    );
    assert!(set.with_constraint(undefined).is_err());
    let positive = set
        .with_constraint(measured(
            MwdMoment::NumberFunctionality,
            "1/2",
            "2",
            "positive group count",
        ))
        .unwrap();
    assert_eq!(moment(&positive, MwdMoment::GroupFunctionality), bounds("2", "2"));
    let declared = MwdAmbiguitySet::from_declarations(
        set.support().clone(),
        vec![measured(
            MwdMoment::GroupFunctionality,
            "2",
            "2",
            "group measurement with simultaneous exclusion",
        )],
        vec![PopulationExclusion::new(point(1000, 0), "all-inert state excluded").unwrap()],
    )
    .unwrap();
    assert_eq!(declared.vertex_count(), 1);
    assert_eq!(moment(&declared, MwdMoment::GroupFunctionality), bounds("2", "2"));
    assert!(declared.contains(&[q("0"), q("1")]).unwrap());
}

#[test]
fn exact_degenerate_and_redundant_equalities_do_not_destroy_vertices() {
    let set = triol_set();
    let repeated = set
        .with_constraint(measured(
            MwdMoment::NumberFunctionality,
            "3",
            "3",
            "independent second source",
        ))
        .unwrap();
    assert_eq!(set.vertex_count(), 2);
    assert_eq!(repeated.vertex_count(), 2);
    assert_eq!(
        moment(&set, MwdMoment::GroupFunctionality),
        moment(&repeated, MwdMoment::GroupFunctionality),
    );
    assert_ne!(set.id(), repeated.id());
    let singleton = MwdAmbiguitySet::new(support(vec![point(2000, 3)]), vec![]).unwrap();
    assert_eq!(singleton.vertex_count(), 1);
    assert_eq!(singleton.active_sets_checked(), 1);
    assert_eq!(moment(&singleton, MwdMoment::Mw), bounds("2000", "2000"));
}

#[test]
fn canonical_identity_retains_sources_and_is_independent_of_input_order() {
    let set = triol_set();
    let mut points = set.support().points().to_vec();
    let mut constraints = set.constraints().to_vec();
    points.reverse();
    constraints.reverse();
    let reordered = MwdAmbiguitySet::new(support(points), constraints).unwrap();
    assert_eq!(set.id(), reordered.id());
    assert_eq!(codec::encode(&set), codec::encode(&reordered));
    assert_eq!(
        codec::decode::<MwdAmbiguitySet>(&codec::encode(&set)).unwrap(),
        set,
    );
    let constraint = measured(MwdMoment::GroupFunctionality, "3", "13/4", "extra measurement");
    let first = set
        .with_constraint(constraint.clone())
        .unwrap()
        .without_population(point(2000, 4), "extra exclusion")
        .unwrap();
    let second = set
        .without_population(point(2000, 4), "extra exclusion")
        .unwrap()
        .with_constraint(constraint)
        .unwrap();
    assert_eq!(first.id(), second.id());
    assert_eq!(
        codec::decode::<MwdAmbiguitySet>(&codec::encode(&first)).unwrap(),
        first,
    );
    let other_source = FiniteMwdSupport::new(
        set.support().points().to_vec(),
        set.support().architecture(),
        "different source, same mathematical support",
        set.support().premise(),
    )
    .unwrap();
    let changed_source = MwdAmbiguitySet::new(other_source, set.constraints().to_vec()).unwrap();
    assert_ne!(set.id(), changed_source.id());
    let mut trailing = codec::encode(&set);
    trailing.push(0);
    assert!(codec::decode::<MwdAmbiguitySet>(&trailing).is_err());
}

#[test]
fn infeasible_inputs_budgets_and_overflow_refuse_without_a_partial_set() {
    for (points, source, premise) in [
        (vec![point(1000, 2)], "", "premise"),
        (vec![point(1000, 2)], "source", " "),
        (vec![point(1000, 2), point(1000, 2)], "source", "premise"),
    ] {
        assert!(
            FiniteMwdSupport::new(points, AmbiguityArchitecture::Linear, source, premise)
                .is_err()
        );
    }
    assert!(PopulationPoint::new(Rational::ZERO, 2).is_err());
    assert!(PopulationPoint::new(q("1000"), 65).is_err());
    let populations = support(vec![point(1000, 2), point(3000, 2)]);
    assert!(
        MwdAmbiguitySet::new(
            populations.clone(),
            vec![
                measured(MwdMoment::Mn, "2000", "2000", "synthetic Mn"),
                measured(MwdMoment::Mw, "1900", "1900", "contradictory Mw"),
            ],
        )
        .is_err()
    );
    let outside = measured(MwdMoment::Mn, "4000", "4000", "outside support");
    assert!(MwdAmbiguitySet::new(populations.clone(), vec![outside]).is_err());
    let set = MwdAmbiguitySet::new(populations, vec![]).unwrap();
    assert!(!set.contains(&[q("1"), q("1")]).unwrap());
    assert!(!set.contains(&[q("-1"), q("2")]).unwrap());
    assert!(!set.contains(&[q("1")]).unwrap());
    assert!(set.without_population(point(2000, 2), "absent population").is_err());

    let many = support((1..=8).map(|i| point(i128::from(i), i)).collect());
    let constraints = (0..12)
        .map(|i| {
            MomentConstraint::new(
                MwdMoment::NumberFunctionality,
                RationalInterval::new(Rational::ZERO, Rational::integer(10 + i)).unwrap(),
                format!("synthetic distinct interval {i}"),
            )
            .unwrap()
        })
        .collect();
    let refusal = MwdAmbiguitySet::new(many, constraints).unwrap_err();
    assert_eq!(refusal.code, Code::MwdInvalid);
    assert!(refusal.reason.contains("active sets"));

    let huge = MwdAmbiguitySet::new(support(vec![point(i128::MAX, 2)]), vec![]).unwrap();
    assert_eq!(
        huge.moment_bounds(MwdMoment::Mw).unwrap_err().code.as_str(),
        "FCHEM-NUM-OVERFLOW",
    );
}

#[test]
fn seeded_exact_members_are_enclosed_and_refinement_never_widens() {
    let original = triol_set();
    let initial = moment(&original, MwdMoment::GroupFunctionality);
    let mut seed = 0x0562_13a4u64;
    for _ in 0..128 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let t = Rational::new(i128::from(seed % 1001), 2000).unwrap();
        let middle = Rational::ONE
            .checked_sub(q("2").checked_mul(t).unwrap())
            .unwrap();
        let fw = q("3")
            .checked_add(q("2/3").checked_mul(t).unwrap())
            .unwrap();
        assert!(original.contains(&[t, middle, t]).unwrap());
        assert!(initial.contains(fw));
        let constraint = MomentConstraint::new(
            MwdMoment::GroupFunctionality,
            RationalInterval::new(q("3"), fw).unwrap(),
            format!("synthetic refinement {seed}"),
        )
        .unwrap();
        let refined = original.with_constraint(constraint).unwrap();
        let actual = moment(&refined, MwdMoment::GroupFunctionality);
        assert_eq!(actual, RationalInterval::new(q("3"), fw).unwrap());
        assert!(actual.lo() >= initial.lo());
        assert!(actual.hi() <= initial.hi());
    }
}
