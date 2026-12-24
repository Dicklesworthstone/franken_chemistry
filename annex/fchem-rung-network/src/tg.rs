//! Sourced DiBenedetto glass-transition estimates during thermoset cure.
//!
//! Plan §15.2 and Appendix E.4 define the single-phase model and lambda in
//! (0, 1]. Its conversion input is declared; this module predicts no cure rate,
//! elapsed time, vitrification event, phase separation or degradation history.
//! Exact rational evaluation encloses this model, not physical model error.

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};

use crate::{digits, domain};

fn label(value: &str, name: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(domain(
            format!("{name} must be a nonblank label of at most 512 bytes"),
            "Supply explicit, bounded family/phase, Tg-method and validity-source labels.",
        ));
    }
    Ok(())
}

fn sourced(value: &QuantityInput, name: &str) -> Result<()> {
    if value.kind() == InputKind::Command {
        return Err(domain(
            format!("{name} requires a sourced property or state declaration"),
            "Supply a measured, specified, illustrative or traced derived support; a process command does not establish a material property or achieved conversion.",
        ));
    }
    Ok(())
}

/// Lower input limits for catching possible unit errors. They describe the supported range of this model.
pub(crate) const LOWEST_CURED_K: i128 = 130;
/// Lower limit before cure and for use and reference temperatures.
const LOWEST_UNCURED_K: i128 = 100;

/// What is wrong with a glass transition below `lowest`, and what to do.
pub(crate) fn not_in_kelvin(band: RationalInterval, lowest: i128) -> Option<(String, String)> {
    let low = band.lo();
    if low >= Rational::integer(lowest) {
        return None;
    }
    Some((
        format!(
            "a glass transition of {} K is below the {lowest} K input limit for this model",
            digits(low)
        ),
        give_in_kelvin("glass transition", low),
    ))
}

/// Check the low end of a use or reference temperature band and suggest a unit check.
pub(crate) fn below_temperature_limit(
    what: &str,
    band: RationalInterval,
) -> Option<(String, String)> {
    (band.lo() < Rational::integer(LOWEST_UNCURED_K)).then(|| {
        (
            format!(
                "the {what} of {} K is below the {LOWEST_UNCURED_K} K input limit for this model",
                digits(band.lo())
            ),
            give_in_kelvin(what, band.lo()),
        )
    })
}

/// Ask for a temperature in kelvin. `what` names it, and `low` is the value that was most likely in °C.
pub(crate) fn give_in_kelvin(what: &str, low: Rational) -> String {
    let kelvin = Rational::new(27315, 100).and_then(|zero| zero.checked_add(low));
    let example = match kelvin {
        Ok(kelvin) if kelvin > Rational::ZERO => {
            format!(" {} °C is {} K.", digits(low), digits(kelvin))
        }
        _ => String::new(),
    };
    format!("Give the {what} in kelvin.{example}")
}

/// A source-labelled Tg parameter under one declared method and family/phase.
/// Its origin is retained; a measured parameter does not make model predictions
/// measurements. Labels declare an association without authenticating it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TgParameter {
    scope: String,
    method: String,
    temperature_k: QuantityInput,
}

impl TgParameter {
    pub fn new(
        scope: impl Into<String>,
        method: impl Into<String>,
        temperature_k: QuantityInput,
    ) -> Result<Self> {
        let scope = scope.into();
        let method = method.into();
        label(&scope, "Tg family/phase")?;
        label(&method, "Tg method")?;
        sourced(&temperature_k, "Tg parameter")?;
        if let Some((reason, repair)) = not_in_kelvin(temperature_k.bounds(), LOWEST_UNCURED_K) {
            return Err(domain(reason, repair));
        }
        Ok(Self {
            scope,
            method,
            temperature_k,
        })
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }
    pub fn method(&self) -> &str {
        &self.method
    }
    pub fn temperature_k(&self) -> &QuantityInput {
        &self.temperature_k
    }
}

/// Explicitly declared applicability for a single-phase thermoset during cure.
/// This support is an input assertion, not an empirical validation or grant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiBenedettoValidity {
    conversion: RationalInterval,
    source: String,
}

impl DiBenedettoValidity {
    pub fn single_phase_thermoset_cure(
        conversion: RationalInterval,
        source: impl Into<String>,
    ) -> Result<Self> {
        let source = source.into();
        label(&source, "model validity source")?;
        if conversion.lo() < Rational::ZERO || conversion.hi() > Rational::ONE {
            return Err(domain(
                "the declared DiBenedetto conversion domain must lie in [0, 1]",
                "Declare the supported reacted-group conversion interval for the same single-phase thermoset and Tg method as the parameters.",
            ));
        }
        Ok(Self { conversion, source })
    }

    pub fn conversion(&self) -> RationalInterval {
        self.conversion
    }
    pub fn source(&self) -> &str {
        &self.source
    }
}

/// The three sourced parameters of Tg = (1-u) Tg0 + u Tg_infinity,
/// u = lambda p / ((1-p) + lambda p).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiBenedettoModel {
    uncured: TgParameter,
    fully_cured: TgParameter,
    lambda: QuantityInput,
    validity: DiBenedettoValidity,
}

impl DiBenedettoModel {
    pub fn new(
        uncured: TgParameter,
        fully_cured: TgParameter,
        lambda: QuantityInput,
        validity: DiBenedettoValidity,
    ) -> Result<Self> {
        if uncured.scope != fully_cured.scope || uncured.method != fully_cured.method {
            return Err(Refusal::new(
                RefusalCode::RungSlotSemantics,
                "uncured and fully cured Tg parameters have different family/phase or method labels",
                "Supply both endpoint bands for the same family/phase and Tg measurement method; unlike methods require a separate justified transfer model.",
            ));
        }
        let cured = fully_cured.temperature_k.bounds();
        if let Some((reason, repair)) = not_in_kelvin(cured, LOWEST_CURED_K) {
            return Err(domain(format!("fully cured resin: {reason}"), repair));
        }
        // Bands that overlap or touch stay an answer. Only a curing that is certain to lower Tg is refused.
        let (before, after) = (
            uncured.temperature_k.bounds().lo(),
            fully_cured.temperature_k.bounds().hi(),
        );
        if after < before {
            return Err(domain(
                format!(
                    "the glass transition of the fully cured resin, at most {} K, is below that of the uncured one, at least {} K",
                    digits(after),
                    digits(before)
                ),
                "This model requires a possible nondecreasing glass transition. Check whether the two are swapped, or whether the lower one is in °C.",
            ));
        }
        sourced(&lambda, "DiBenedetto lambda")?;
        if lambda.bounds().lo() <= Rational::ZERO || lambda.bounds().hi() > Rational::ONE {
            return Err(domain(
                "DiBenedetto lambda must have its full support in (0, 1]",
                "Supply a positive, source-labelled lambda band no greater than one for the declared thermoset family.",
            ));
        }
        Ok(Self {
            uncured,
            fully_cured,
            lambda,
            validity,
        })
    }

    pub fn uncured(&self) -> &TgParameter {
        &self.uncured
    }
    pub fn fully_cured(&self) -> &TgParameter {
        &self.fully_cured
    }
    pub fn lambda(&self) -> &QuantityInput {
        &self.lambda
    }
    pub fn validity(&self) -> &DiBenedettoValidity {
        &self.validity
    }

    /// Enclose all parameter/conversion combinations inside their supplied
    /// supports. The conversion must use the same reacted-group definition as
    /// the source calibration; bond occupancy after scission is not conversion.
    /// No independence probability law or endpoint ordering is assumed.
    pub fn predict(&self, conversion: QuantityInput) -> Result<TgPrediction> {
        sourced(&conversion, "conversion")?;
        let p = conversion.bounds();
        let declared = self.validity.conversion;
        if p.lo() < declared.lo() || p.hi() > declared.hi() {
            let span = |band: RationalInterval| {
                if band.lo() == band.hi() {
                    digits(band.lo())
                } else {
                    format!("{} to {}", digits(band.lo()), digits(band.hi()))
                }
            };
            let what = format!(
                "the conversion of {} extends outside the declared DiBenedetto validity domain of {}",
                span(p),
                span(declared)
            );
            // A conversion above one is most often a percentage.
            let fix = if p.hi() > Rational::ONE {
                format!(
                    "A conversion is the fraction of the groups that reacted, from 0 to 1: {} % is {}. Give it as a fraction inside the declared domain; no extrapolation is performed.",
                    digits(p.hi()),
                    digits(p.hi().checked_div(Rational::integer(100))?)
                )
            } else {
                "Use a conversion support wholly inside the declared domain, or supply a newly supported parameter/validity record; no extrapolation is performed.".to_owned()
            };
            return Err(domain(what, fix));
        }
        // For 0<lambda<=1 and 0<=p<=1, u is nondecreasing in each argument.
        let u = RationalInterval::new(
            normalized_shift(p.lo(), self.lambda.bounds().lo())?,
            normalized_shift(p.hi(), self.lambda.bounds().hi())?,
        )?;
        let t0 = self.uncured.temperature_k.bounds();
        let tf = self.fully_cured.temperature_k.bounds();
        // Both endpoint coefficients are nonnegative. At their lower (upper)
        // corners, temperature is affine in u, so its extrema are at u's ends.
        // This also handles overlapping or equal endpoint bands without
        // asserting Tg_infinity > Tg0 or dividing by their difference.
        let low =
            interpolate(t0.lo(), tf.lo(), u.lo())?.min(interpolate(t0.lo(), tf.lo(), u.hi())?);
        let high =
            interpolate(t0.hi(), tf.hi(), u.lo())?.max(interpolate(t0.hi(), tf.hi(), u.hi())?);
        Ok(TgPrediction {
            model: self.clone(),
            conversion,
            normalized_shift: u,
            temperature_k: QuantityInput::derived(
                RationalInterval::new(low, high)?,
                "DiBenedetto model evaluation; source parameters, declared validity and conversion retained in TgPrediction",
            )?,
        })
    }
}

fn normalized_shift(p: Rational, lambda: Rational) -> Result<Rational> {
    let numerator = lambda.checked_mul(p)?;
    let denominator = Rational::ONE.checked_sub(p)?.checked_add(numerator)?;
    numerator.checked_div(denominator)
}

fn interpolate(t0: Rational, tf: Rational, u: Rational) -> Result<Rational> {
    Rational::ONE
        .checked_sub(u)?
        .checked_mul(t0)?
        .checked_add(u.checked_mul(tf)?)
}

/// Conditional model envelope with the complete input records retained.
/// Even at p=0 or p=1, the returned quantity is Derived, never Measurement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TgPrediction {
    model: DiBenedettoModel,
    conversion: QuantityInput,
    normalized_shift: RationalInterval,
    temperature_k: QuantityInput,
}

impl TgPrediction {
    pub fn model(&self) -> &DiBenedettoModel {
        &self.model
    }
    pub fn conversion(&self) -> &QuantityInput {
        &self.conversion
    }
    pub fn normalized_shift(&self) -> RationalInterval {
        self.normalized_shift
    }
    pub fn temperature_k(&self) -> &QuantityInput {
        &self.temperature_k
    }
}
