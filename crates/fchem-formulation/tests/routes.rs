use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational, RefusalCode};
use fchem_formulation::recipe::{
    FormulationSpec, IngredientRef, RecipeBasis, Role, Slot, SourceTier, SpecRevisionRef,
};
use fchem_formulation::route::{
    CandidateDesign, EnvironmentKnot, EnvironmentProfile, Interpolation, MAX_OPERATIONS,
    MAX_PROFILE_KNOTS, Operation, ProcessRoute,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}
fn names(values: &[&str]) -> BTreeSet<String> {
    values.iter().map(|x| (*x).into()).collect()
}
fn mix(stream: &str) -> Operation {
    Operation::Mix {
        stream: stream.into(),
        duration_s: q("60"),
        speed_rpm: q("300"),
    }
}
fn cure(temperature: &str) -> Operation {
    Operation::Cure {
        stream: "feed".into(),
        environment: EnvironmentProfile::constant(q("3600"), q(temperature), q("1/2")).unwrap(),
    }
}
fn recipe(revision: &str) -> FormulationSpec {
    let mut slots = BTreeMap::new();
    let mut amounts = BTreeMap::new();
    for (name, package, amount) in [
        ("polyol", "A", "70"),
        ("additive", "A", "10"),
        ("iso", "B", "40"),
    ] {
        let spec = SpecRevisionRef::new(
            "ab".repeat(32),
            revision,
            SourceTier::AttributedFactsBounded,
        )
        .unwrap();
        let ingredient = IngredientRef::opaque_grade("illustrative", name, spec).unwrap();
        slots.insert(
            name.into(),
            Slot::new(ingredient, Role::Polyol, package, "feed").unwrap(),
        );
        amounts.insert(name.into(), q(amount));
    }
    FormulationSpec::new(slots, amounts, RecipeBasis::MassGrams).unwrap()
}

#[test]
fn same_recipe_different_cure_is_a_different_candidate() {
    let formulation = recipe("1");
    let first_route = ProcessRoute::on_feed(vec![mix("feed"), cure("298.15")]).unwrap();
    let second_route = ProcessRoute::on_feed(vec![mix("feed"), cure("333.15")]).unwrap();
    let first = CandidateDesign::new(&formulation, &first_route).unwrap();
    let second = CandidateDesign::new(&formulation, &second_route).unwrap();
    assert_eq!(first.formulation(), second.formulation());
    assert_ne!(first.route(), second.route());
    assert_ne!(first.id().unwrap(), second.id().unwrap());
    assert!(first.architecture().is_none());
    assert!(
        first
            .id()
            .unwrap()
            .to_string()
            .starts_with("fchem:candidate:")
    );
}

#[test]
fn recipe_revision_changes_candidate_but_not_route() {
    let route = ProcessRoute::on_feed(vec![mix("feed"), cure("298.15")]).unwrap();
    let first = CandidateDesign::new(&recipe("1"), &route).unwrap();
    let second = CandidateDesign::new(&recipe("2"), &route).unwrap();
    assert_ne!(first.formulation(), second.formulation());
    assert_eq!(first.route(), second.route());
    assert_ne!(first.id().unwrap(), second.id().unwrap());
}

#[test]
fn process_order_is_never_sorted_out_of_identity() {
    let route = ProcessRoute::on_feed(vec![mix("feed"), cure("298.15")]).unwrap();
    let reversed = ProcessRoute::on_feed(vec![cure("298.15"), mix("feed")]).unwrap();
    assert_ne!(route.id().unwrap(), reversed.id().unwrap());
}

#[test]
fn environment_interpolation_and_every_knot_are_hashed() {
    let knots = vec![
        EnvironmentKnot {
            time_s: q("0"),
            temperature_k: q("298.15"),
            relative_humidity: q("0.5"),
        },
        EnvironmentKnot {
            time_s: q("60"),
            temperature_k: q("333.15"),
            relative_humidity: q("0.4"),
        },
    ];
    let make = |mode, knots| {
        ProcessRoute::on_feed(vec![Operation::Cure {
            stream: "feed".into(),
            environment: EnvironmentProfile::new(mode, knots).unwrap(),
        }])
        .unwrap()
        .id()
        .unwrap()
    };
    let baseline = make(Interpolation::Linear, knots.clone());
    assert_ne!(baseline, make(Interpolation::Previous, knots.clone()));
    for field in 0..3 {
        let mut changed = knots.clone();
        match field {
            0 => changed[1].time_s = q("61"),
            1 => changed[1].temperature_k = q("334.15"),
            _ => changed[1].relative_humidity = q("0.41"),
        }
        assert_ne!(baseline, make(Interpolation::Linear, changed));
    }
}

#[test]
fn malformed_environment_profiles_refuse_without_repair() {
    let baseline = vec![
        EnvironmentKnot {
            time_s: q("0"),
            temperature_k: q("298.15"),
            relative_humidity: q("0.5"),
        },
        EnvironmentKnot {
            time_s: q("60"),
            temperature_k: q("333.15"),
            relative_humidity: q("0.4"),
        },
    ];
    for field in 0..5 {
        let mut knots = baseline.clone();
        match field {
            0 => knots[0].time_s = q("1"),
            1 => knots[1].time_s = q("0"),
            2 => knots[1].temperature_k = q("0"),
            3 => knots[1].relative_humidity = q("1.01"),
            _ => knots[1].relative_humidity = q("-0.01"),
        }
        assert_eq!(
            EnvironmentProfile::new(Interpolation::Linear, knots)
                .unwrap_err()
                .code,
            RefusalCode::CompositionUnclosed
        );
    }
    assert!(EnvironmentProfile::new(Interpolation::Linear, vec![]).is_err());
    assert!(
        EnvironmentProfile::new(
            Interpolation::Linear,
            vec![baseline[0].clone(); MAX_PROFILE_KNOTS + 1]
        )
        .is_err()
    );
    assert!(EnvironmentProfile::constant(q("0"), q("298.15"), q("1/2")).is_err());
}

#[test]
fn package_merge_split_and_separate_processing_preserve_stream_topology() {
    let operations = vec![
        mix("A"),
        Operation::Merge {
            inputs: names(&["B", "A"]),
            output: "mixed".into(),
        },
        Operation::Split {
            input: "mixed".into(),
            outputs: BTreeMap::from([("control".into(), q("1/4")), ("test".into(), q("3/4"))]),
        },
        Operation::Apply {
            stream: "control".into(),
            wet_thickness_um: q("100"),
        },
        Operation::Foam {
            stream: "test".into(),
            duration_s: q("120"),
            pressure_pa: q("101325"),
        },
        Operation::PostCure {
            stream: "test".into(),
            environment: EnvironmentProfile::constant(q("600"), q("333.15"), q("0")).unwrap(),
        },
        Operation::Cut {
            stream: "test".into(),
            dimensions_mm: [q("10"), q("20"), q("2")],
        },
    ];
    let route = ProcessRoute::new(names(&["A", "B"]), operations).unwrap();
    assert_eq!(route.final_streams(), &names(&["control", "test"]));
    assert!(CandidateDesign::new(&recipe("1"), &route).is_ok());
}

#[test]
fn route_cannot_consume_unknown_or_already_consumed_streams() {
    assert!(ProcessRoute::on_feed(vec![mix("unknown")]).is_err());
    let merge = Operation::Merge {
        inputs: names(&["A", "B"]),
        output: "combined".into(),
    };
    assert!(ProcessRoute::new(names(&["A", "B"]), vec![merge.clone(), mix("A")]).is_err());
    assert!(ProcessRoute::new(names(&["A"]), vec![merge]).is_err());
    let bad_alias = Operation::Merge {
        inputs: names(&["A", "B"]),
        output: "A".into(),
    };
    assert!(ProcessRoute::new(names(&["A", "B"]), vec![bad_alias]).is_err());
    let recreated = vec![
        Operation::Merge {
            inputs: names(&["A", "B"]),
            output: "combined".into(),
        },
        Operation::Split {
            input: "combined".into(),
            outputs: BTreeMap::from([("A".into(), q("1/2")), ("new".into(), q("1/2"))]),
        },
    ];
    assert!(ProcessRoute::new(names(&["A", "B"]), recreated).is_err());
}

#[test]
fn split_fractions_must_be_positive_and_close_exactly() {
    for (left, right) in [("0.4", "0.5"), ("-0.1", "1.1"), ("0", "1")] {
        let op = Operation::Split {
            input: "feed".into(),
            outputs: BTreeMap::from([("left".into(), q(left)), ("right".into(), q(right))]),
        };
        assert_eq!(
            ProcessRoute::on_feed(vec![op]).unwrap_err().code,
            RefusalCode::CompositionUnclosed
        );
    }
}

#[test]
fn candidate_refuses_missing_extra_or_misnamed_packages() {
    for inputs in [
        names(&["A"]),
        names(&["A", "B", "extra"]),
        names(&["a", "b"]),
    ] {
        let stream = inputs.iter().next().unwrap().clone();
        let route = ProcessRoute::new(inputs, vec![mix(&stream)]).unwrap();
        assert!(CandidateDesign::new(&recipe("1"), &route).is_err());
    }
}

#[test]
fn whole_feed_does_not_alias_a_package_named_feed() {
    let original = recipe("1");
    let slots = original
        .slots()
        .iter()
        .map(|(name, slot)| {
            let package = if slot.package() == "A" {
                "feed"
            } else {
                slot.package()
            };
            (
                name.clone(),
                Slot::new(
                    slot.ingredient().clone(),
                    slot.role(),
                    package,
                    slot.stage(),
                )
                .unwrap(),
            )
        })
        .collect();
    let formulation =
        FormulationSpec::new(slots, original.amounts().clone(), RecipeBasis::MassGrams).unwrap();
    let whole = ProcessRoute::on_feed(vec![mix("feed")]).unwrap();
    let one_package = ProcessRoute::new(names(&["feed"]), vec![mix("feed")]).unwrap();
    assert!(CandidateDesign::new(&formulation, &whole).is_ok());
    assert!(CandidateDesign::new(&formulation, &one_package).is_err());
    assert_ne!(whole.id().unwrap(), one_package.id().unwrap());
    let all_packages = ProcessRoute::new(names(&["feed", "B"]), vec![mix("feed")]).unwrap();
    assert!(CandidateDesign::new(&formulation, &all_packages).is_ok());
}

#[test]
fn declared_zero_only_packages_are_retained_in_package_binding() {
    let original = recipe("1");
    let mut slots = original.slots().clone();
    let mut amounts = original.amounts().clone();
    slots.insert(
        "unused".into(),
        Slot::new(
            slots["polyol"].ingredient().clone(),
            Role::Polyol,
            "zero",
            "feed",
        )
        .unwrap(),
    );
    amounts.insert("unused".into(), Rational::ZERO);
    let formulation = FormulationSpec::new(slots, amounts, RecipeBasis::MassGrams).unwrap();
    let complete = ProcessRoute::new(names(&["A", "B", "zero"]), vec![mix("A")]).unwrap();
    let omitted = ProcessRoute::new(names(&["A", "B"]), vec![mix("A")]).unwrap();
    assert!(CandidateDesign::new(&formulation, &complete).is_ok());
    assert!(CandidateDesign::new(&formulation, &omitted).is_err());
}

#[test]
fn route_envelope_and_nonphysical_commands_are_rejected() {
    assert!(ProcessRoute::on_feed(vec![]).is_err());
    assert!(ProcessRoute::on_feed(vec![mix("feed"); MAX_OPERATIONS + 1]).is_err());
    for op in [
        Operation::Mix {
            stream: "feed".into(),
            duration_s: q("0"),
            speed_rpm: q("300"),
        },
        Operation::Mix {
            stream: "feed".into(),
            duration_s: q("1"),
            speed_rpm: q("-1"),
        },
        Operation::Apply {
            stream: "feed".into(),
            wet_thickness_um: q("0"),
        },
        Operation::Foam {
            stream: "feed".into(),
            duration_s: q("1"),
            pressure_pa: q("0"),
        },
        Operation::Cut {
            stream: "feed".into(),
            dimensions_mm: [q("1"), q("-1"), q("1")],
        },
    ] {
        assert!(ProcessRoute::on_feed(vec![op]).is_err());
    }
}
