//! A sourced constant mutual diffusivity over a stated T/c/state domain.

use fchem_claim::slot::{ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::enclosure::{Interval, rational_enclosure};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};
use fchem_rung_network::digits;

use super::text_present;
use crate::domain;

/// A value for a message: all its digits, or the nearest double if they do not end.
fn shown(value: Rational) -> String {
    let text = digits(value);
    if text.contains('/') {
        return format!(
            "about {}",
            value.numerator() as f64 / value.denominator() as f64
        );
    }
    text
}

/// A constant-D model declaration, not an empirical diffusion admission.
///
/// The existing claim-owned `DiffusionSpec` supplies the physical semantics.
/// Constancy applies over the entire stated concentration range, including
/// depletion toward a perfect sink; it is never inferred from a single D(T).
#[derive(Clone, Debug, PartialEq)]
pub struct ConstantDiffusion {
    spec: DiffusionSpec,
    d_m2_s: QuantityInput,
    valid_temperature_k: RationalInterval,
    valid_concentration_kg_m3: RationalInterval,
    state: String,
    source: String,
}

impl ConstantDiffusion {
    pub fn new(
        spec: DiffusionSpec,
        d_m2_s: QuantityInput,
        valid_temperature_k: RationalInterval,
        valid_concentration_kg_m3: RationalInterval,
        state: String,
        source: String,
    ) -> Result<Self> {
        if spec.kind() != DiffusionKind::FickMutual
            || spec.frame() != FluxFrame::Polymer
            || spec.basis() != ConcentrationBasis::MassPerCurrentVolume
            || spec
                .dependence()
                .iter()
                .map(|axis| axis.as_str())
                .collect::<Vec<_>>()
                != ["T", "c", "state"]
        {
            return Err(Refusal::new(
                RefusalCode::DiffusionKind,
                "this fixed, nonadvecting sink model requires Fick mutual diffusion in the polymer frame on a kg/current-m³ basis, with exactly the supported T/c/state axes",
                "Supply a matching mutual-diffusion declaration over T, c and state. Self/tracer, Maxwell–Stefan, Onsager and other frames or bases require a registered conversion; equal units do not supply one.",
            ));
        }
        if d_m2_s.kind() == InputKind::Command || d_m2_s.bounds().lo() < Rational::ZERO {
            return Err(Refusal::new(
                RefusalCode::DiffusionKind,
                "a mutual diffusivity must be a sourced, nonnegative material-model support in m²/s",
                "Provide a measured, specified or explicitly illustrative nonnegative mutual-D support. Negative-D evolution needs a separately admitted square-gradient model and cannot be clipped or replaced by its absolute value.",
            ));
        }
        if valid_temperature_k.lo() <= Rational::ZERO
            || valid_concentration_kg_m3.lo() < Rational::ZERO
        {
            return Err(domain(
                "diffusion validity needs positive kelvin and nonnegative kg/current-m³ support",
                "Declare the temperature and concentration region over which the constant mutual-D model applies.",
            ));
        }
        text_present(&state, "diffusion state")?;
        text_present(&source, "constant-D assumption source")?;
        Ok(Self {
            spec,
            d_m2_s,
            valid_temperature_k,
            valid_concentration_kg_m3,
            state,
            source,
        })
    }

    pub fn spec(&self) -> &DiffusionSpec {
        &self.spec
    }
    pub fn d_m2_s(&self) -> &QuantityInput {
        &self.d_m2_s
    }
    pub fn valid_temperature_k(&self) -> RationalInterval {
        self.valid_temperature_k
    }
    pub fn valid_concentration_kg_m3(&self) -> RationalInterval {
        self.valid_concentration_kg_m3
    }
    pub fn state(&self) -> &str {
        &self.state
    }
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The refusal of a query that the declaration does not cover. It names one part that is outside.
    fn uncovered(&self, temperature_k: Rational, [from, to]: [String; 2], state: &str) -> Refusal {
        let kelvin = self.valid_temperature_k;
        let range = self.valid_concentration_kg_m3;
        let reason = if state != self.state {
            format!(
                "the state {state:?} is outside the constant-D declaration, which is for {:?}",
                self.state
            )
        } else if temperature_k < kelvin.lo() || temperature_k > kelvin.hi() {
            format!(
                "{} K is outside the constant-D declaration, which covers {} to {} K",
                shown(temperature_k),
                shown(kelvin.lo()),
                shown(kelvin.hi())
            )
        } else {
            format!(
                "a concentration of {from} to {to} kg/m³ is outside the constant-D declaration, which covers {} to {} kg/m³",
                shown(range.lo()),
                shown(range.hi())
            )
        };
        domain(
            reason,
            "Supply mutual-D support covering the full [0, initial concentration] depletion range at the queried temperature and state; acquire concentration-resolved uptake data if that support is unknown.",
        )
    }

    /// Check an exact query support without introducing rounding ambiguity at
    /// a declared validity boundary. Geometry and mass declarations can supply
    /// this support directly; no physical concentration range is widened.
    pub fn validate_query_exact(
        &self,
        temperature_k: Rational,
        concentration_kg_m3: RationalInterval,
        state: &str,
    ) -> Result<()> {
        if state != self.state
            || temperature_k < self.valid_temperature_k.lo()
            || temperature_k > self.valid_temperature_k.hi()
            || concentration_kg_m3.lo() < self.valid_concentration_kg_m3.lo()
            || concentration_kg_m3.hi() > self.valid_concentration_kg_m3.hi()
        {
            return Err(self.uncovered(
                temperature_k,
                [concentration_kg_m3.lo(), concentration_kg_m3.hi()].map(shown),
                state,
            ));
        }
        Ok(())
    }

    /// Check every queried state, including the full concentration depletion
    /// region. The inward endpoint comparison refuses ambiguous rounding at a
    /// declared validity edge instead of widening a physical support silently.
    pub fn validate_query(
        &self,
        temperature_k: Rational,
        concentration_kg_m3: Interval,
        state: &str,
    ) -> Result<()> {
        let concentration_ok = concentration_kg_m3.lo().is_finite()
            && concentration_kg_m3.hi().is_finite()
            && concentration_kg_m3.lo()
                >= rational_enclosure(self.valid_concentration_kg_m3.lo()).hi()
            && concentration_kg_m3.hi()
                <= rational_enclosure(self.valid_concentration_kg_m3.hi()).lo();
        if state != self.state
            || temperature_k < self.valid_temperature_k.lo()
            || temperature_k > self.valid_temperature_k.hi()
            || !concentration_ok
        {
            return Err(self.uncovered(
                temperature_k,
                [concentration_kg_m3.lo(), concentration_kg_m3.hi()].map(|end| end.to_string()),
                state,
            ));
        }
        Ok(())
    }

    pub const fn admitted(&self) -> bool {
        false
    }
}
