#![forbid(unsafe_code)]
//! Perturb one elementary Arrhenius channel without changing its thermodynamics.
//!
//! Scaling both falloff limits preserves reduced pressure and broadening. The
//! upstream evaluator continues to derive a reversible channel's reverse rate
//! from the same equilibrium constant. Collider efficiencies, stoichiometry,
//! reaction identity, irreversibility and every unselected channel are retained.
//! Every call starts from its supplied unmodified mechanism.

use fs_thermochem::kinetics::{
    ArrheniusRateV1, ElementaryReactionV1, ForwardRateV1, IdealGasKineticsV1, PressureDependenceV1,
    ReactionProgressRateQuantityV1,
};

use crate::kinetics_sensitivity::EvaluationFailure;

fn invalid(message: impl Into<String>) -> EvaluationFailure {
    EvaluationFailure::new("FCHEM-RUNG-OUT-OF-DOMAIN", message)
}

fn scale_rate(
    rate: &ArrheniusRateV1,
    multiplier: f64,
) -> Result<ArrheniusRateV1, EvaluationFailure> {
    let original = rate.reference_rate().value();
    let reference = original * multiplier;
    if !reference.is_finite() || (original > 0.0 && reference == 0.0) {
        return Err(invalid(
            "the selected Arrhenius prefactor overflows or underflows binary64; no rate is clipped or replaced",
        ));
    }
    ArrheniusRateV1::new(
        rate.reference_temperature(),
        ReactionProgressRateQuantityV1::new(reference),
        rate.temperature_exponent(),
        rate.activation_energy(),
    )
    .map_err(|error| invalid(format!("scaled Arrhenius law refused: {error}")))
}

/// Return a fresh mechanism with one complete channel multiplied by multiplier.
///
/// The index is the original mechanism's reaction index. The source is never
/// modified and the multiplier is strictly positive, so this cannot silently
/// disable a reaction or convert an irreversible channel into a reversible one.
/// Electron-impact laws have no Arrhenius prefactor and are refused.
pub fn scale_reaction(
    mechanism: &IdealGasKineticsV1,
    index: usize,
    multiplier: f64,
) -> Result<IdealGasKineticsV1, EvaluationFailure> {
    if !multiplier.is_finite() || multiplier <= 0.0 {
        return Err(invalid(
            "an Arrhenius sensitivity multiplier must be finite and strictly positive",
        ));
    }
    let original = mechanism
        .reactions()
        .get(index)
        .ok_or_else(|| invalid("selected reaction index is outside the mechanism"))?;
    let ForwardRateV1::Arrhenius(rate) = original.forward_rate() else {
        return Err(invalid(
            "electron-impact or non-Arrhenius rate laws do not have a supported Arrhenius-prefactor sensitivity",
        ));
    };
    let pressure = match original.pressure_dependence() {
        PressureDependenceV1::Independent => PressureDependenceV1::Independent,
        PressureDependenceV1::ThirdBody(colliders) => {
            PressureDependenceV1::ThirdBody(colliders.clone())
        }
        PressureDependenceV1::Falloff {
            low_pressure_rate,
            colliders,
            broadening,
        } => PressureDependenceV1::Falloff {
            low_pressure_rate: scale_rate(low_pressure_rate, multiplier)?,
            colliders: colliders.clone(),
            broadening: *broadening,
        },
    };
    let mut replacement = ElementaryReactionV1::new(
        original.reaction().clone(),
        original.reactants().to_vec(),
        original.products().to_vec(),
        scale_rate(rate, multiplier)?,
    )
    .map_err(|error| invalid(format!("scaled elementary channel refused: {error}")))?
    .with_pressure_dependence(pressure);
    if !original.is_reversible() {
        replacement = replacement.irreversible();
    }
    let mut reactions = mechanism.reactions().to_vec();
    reactions[index] = replacement;
    IdealGasKineticsV1::new(
        mechanism.thermodynamics().clone(),
        mechanism.mechanism_id(),
        mechanism.mechanism_version(),
        reactions,
        mechanism.relative_mass_tolerance(),
    )
    .map_err(|error| invalid(format!("scaled mechanism refused: {error}")))
}
