#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/support/kinetics_sensitivity.rs"]
mod kinetics_sensitivity;
#[path = "../examples/support/mechanism_scaling.rs"]
mod mechanism_scaling;

use fs_qty::Temperature;
use fs_qty::chemistry::{ReactionId, SpeciesId};
use fs_thermochem::MolarEnergyQuantityV1;
use fs_thermochem::kinetics::gri30::{Gri30Calorics, cantera_gri30};
use fs_thermochem::kinetics::hydrogen::{HydrogenCalorics, cantera_h2o2};
use fs_thermochem::kinetics::{
    ArrheniusRateV1, ElementaryReactionV1, ForwardRateV1, IdealGasKineticsV1, KineticWorkspaceV1,
    PressureDependenceV1, ReactionProgressRateQuantityV1,
};
use mechanism_scaling::scale_reaction;

fn hydrogen() -> IdealGasKineticsV1 {
    cantera_h2o2(HydrogenCalorics::ContinuousAt300K).unwrap()
}

fn rates(mechanism: &IdealGasKineticsV1, concentrations: &[f64]) -> Vec<f64> {
    let mut workspace = KineticWorkspaceV1::new(mechanism).unwrap();
    mechanism
        .evaluate(
            Temperature::new(1000.0),
            concentrations,
            &mut workspace,
            || false,
        )
        .unwrap();
    workspace.reaction_rates().to_vec()
}

fn concentrations(mechanism: &IdealGasKineticsV1, scale: f64) -> Vec<f64> {
    (0..mechanism.thermodynamics().models().len())
        .map(|index| scale * (index + 1) as f64 / 100.0)
        .collect()
}

fn close(actual: f64, expected: f64) {
    let tolerance = 2e-10 * expected.abs().max(f64::MIN_POSITIVE);
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:e} != {expected:e}"
    );
}

fn check_one_channel(mechanism: &IdealGasKineticsV1, index: usize, density: f64, factor: f64) {
    let before = rates(mechanism, &concentrations(mechanism, density));
    let scaled = scale_reaction(mechanism, index, factor).unwrap();
    let after = rates(&scaled, &concentrations(&scaled, density));
    assert_eq!(before.len(), after.len());
    assert_ne!(
        before[index], 0.0,
        "control must exercise a nonzero selected channel"
    );
    for (j, (&a, &b)) in before.iter().zip(&after).enumerate() {
        if j == index {
            close(b, a * factor);
        } else {
            assert_eq!(a.to_bits(), b.to_bits(), "unselected channel {j} changed");
        }
    }
    assert_eq!(
        rates(mechanism, &concentrations(mechanism, density)),
        before
    );
}

#[test]
fn elementary_and_third_body_scaling_only_change_the_selected_channel() {
    let mechanism = hydrogen();
    let independent = mechanism
        .reactions()
        .iter()
        .position(|r| matches!(r.pressure_dependence(), PressureDependenceV1::Independent))
        .unwrap();
    let third_body = mechanism
        .reactions()
        .iter()
        .position(|r| matches!(r.pressure_dependence(), PressureDependenceV1::ThirdBody(_)))
        .unwrap();
    for index in [independent, third_body] {
        check_one_channel(&mechanism, index, 1.0, 1.01);
        check_one_channel(&mechanism, index, 1.0, 0.99);
    }
}

#[test]
fn falloff_scales_the_whole_rate_in_both_pressure_limits() {
    let mechanism = hydrogen();
    let index = mechanism
        .reactions()
        .iter()
        .position(|r| {
            matches!(
                r.pressure_dependence(),
                PressureDependenceV1::Falloff { .. }
            )
        })
        .unwrap();
    // Ten orders of concentration sample the small- and large-collider limits.
    // Scaling only k_infinity would fail in the low-pressure limit.
    for density in [1e-5, 1.0, 1e5] {
        check_one_channel(&mechanism, index, density, 1.01);
        check_one_channel(&mechanism, index, density, 0.99);
    }
    let scaled = scale_reaction(&mechanism, index, 1.01).unwrap();
    match (
        mechanism.reactions()[index].pressure_dependence(),
        scaled.reactions()[index].pressure_dependence(),
    ) {
        (
            PressureDependenceV1::Falloff {
                low_pressure_rate: old,
                colliders: old_c,
                broadening: old_b,
            },
            PressureDependenceV1::Falloff {
                low_pressure_rate: new,
                colliders: new_c,
                broadening: new_b,
            },
        ) => {
            close(
                new.reference_rate().value(),
                old.reference_rate().value() * 1.01,
            );
            assert_eq!(format!("{old_c:?}"), format!("{new_c:?}"));
            assert_eq!(format!("{old_b:?}"), format!("{new_b:?}"));
        }
        _ => panic!("falloff law was not retained"),
    }
}

fn simple(reference_rate: f64, reversible: bool) -> IdealGasKineticsV1 {
    let bank = hydrogen();
    let species = |name| SpeciesId::new(name).unwrap();
    let rate = ArrheniusRateV1::new(
        Temperature::new(1000.0),
        ReactionProgressRateQuantityV1::new(reference_rate),
        0.5,
        MolarEnergyQuantityV1::new(1000.0),
    )
    .unwrap();
    let mut reaction = ElementaryReactionV1::new(
        ReactionId::new("hydrogen-transfer-control").unwrap(),
        vec![(species("H2"), 1), (species("O"), 1)],
        vec![(species("H"), 1), (species("OH"), 1)],
        rate,
    )
    .unwrap();
    if !reversible {
        reaction = reaction.irreversible();
    }
    IdealGasKineticsV1::new(
        bank.thermodynamics().clone(),
        "sensitivity-control",
        7,
        vec![reaction],
        bank.relative_mass_tolerance(),
    )
    .unwrap()
}

fn one_side(mechanism: &IdealGasKineticsV1, names: &[&str]) -> Vec<f64> {
    mechanism
        .thermodynamics()
        .elemental_matrix()
        .species()
        .iter()
        .map(|id| {
            if names.contains(&id.as_str()) {
                1.0
            } else {
                0.0
            }
        })
        .collect()
}

#[test]
fn thermodynamic_reverse_to_forward_ratio_is_invariant() {
    let mechanism = simple(1.0, true);
    let scaled = scale_reaction(&mechanism, 0, 1.25).unwrap();
    let reactants = one_side(&mechanism, &["H2", "O"]);
    let products = one_side(&mechanism, &["H", "OH"]);
    let forward = rates(&mechanism, &reactants)[0];
    let reverse = -rates(&mechanism, &products)[0];
    let scaled_forward = rates(&scaled, &reactants)[0];
    let scaled_reverse = -rates(&scaled, &products)[0];
    assert!(forward > 0.0 && reverse > 0.0);
    close(scaled_forward, 1.25 * forward);
    close(scaled_reverse, 1.25 * reverse);
    close(scaled_forward / scaled_reverse, forward / reverse);
}

#[test]
fn mechanism_metadata_stoichiometry_and_irreversibility_are_preserved() {
    let mechanism = cantera_gri30(Gri30Calorics::ContinuousAt300K).unwrap();
    let index = mechanism
        .reactions()
        .iter()
        .position(|r| !r.is_reversible())
        .unwrap();
    let scaled = scale_reaction(&mechanism, index, 1.01).unwrap();
    assert_eq!(scaled.mechanism_id(), mechanism.mechanism_id());
    assert_eq!(scaled.mechanism_version(), mechanism.mechanism_version());
    assert_eq!(
        scaled.relative_mass_tolerance(),
        mechanism.relative_mass_tolerance()
    );
    assert_eq!(
        scaled.thermodynamics().elemental_matrix().species(),
        mechanism.thermodynamics().elemental_matrix().species()
    );
    assert_eq!(scaled.reactions().len(), 325);
    assert_eq!(
        scaled
            .reactions()
            .iter()
            .filter(|r| !r.is_reversible())
            .count(),
        16
    );
    for (original, changed) in mechanism.reactions().iter().zip(scaled.reactions()) {
        assert_eq!(original.reaction(), changed.reaction());
        assert_eq!(original.reactants(), changed.reactants());
        assert_eq!(original.products(), changed.products());
        assert_eq!(original.is_reversible(), changed.is_reversible());
    }
    if let (ForwardRateV1::Arrhenius(original), ForwardRateV1::Arrhenius(changed)) = (
        mechanism.reactions()[index].forward_rate(),
        scaled.reactions()[index].forward_rate(),
    ) {
        assert_eq!(
            original.reference_temperature().value(),
            changed.reference_temperature().value()
        );
        assert_eq!(
            original.temperature_exponent(),
            changed.temperature_exponent()
        );
        assert_eq!(
            original.activation_energy().value(),
            changed.activation_energy().value()
        );
    } else {
        panic!("GRI-3.0 control must use an Arrhenius channel");
    }
    let irreversible = simple(1.0, false);
    let changed = scale_reaction(&irreversible, 0, 2.0).unwrap();
    assert_eq!(rates(&changed, &one_side(&changed, &["H", "OH"]))[0], 0.0);
}

#[test]
fn bad_multiplier_and_index_refuse_without_modifying_the_source() {
    let mechanism = simple(1.0, true);
    for factor in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(scale_reaction(&mechanism, 0, factor).is_err());
    }
    assert!(scale_reaction(&mechanism, 1, 1.0).is_err());
    assert!(scale_reaction(&mechanism, usize::MAX, 1.0).is_err());
    let unchanged = scale_reaction(&mechanism, 0, 1.0).unwrap();
    assert_eq!(
        rates(&mechanism, &concentrations(&mechanism, 1.0)),
        rates(&unchanged, &concentrations(&unchanged, 1.0))
    );
}

#[test]
fn prefactor_overflow_and_underflow_refuse_while_declared_zero_stays_zero() {
    assert!(scale_reaction(&simple(f64::MAX, true), 0, 2.0).is_err());
    assert!(scale_reaction(&simple(f64::MIN_POSITIVE, true), 0, f64::MIN_POSITIVE).is_err());
    let zero = scale_reaction(&simple(0.0, true), 0, 1.01).unwrap();
    assert_eq!(rates(&zero, &concentrations(&zero, 1.0))[0], 0.0);
}
