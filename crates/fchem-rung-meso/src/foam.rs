//! Recipe-bound effective bulk foam properties and conditional contact checks.
//!
//! A selected final-after-CO2 composition is paired with explicitly supplied
//! effective bulk conductivity, density and sensible specific heat. No solid
//! mixture rule, gas volume, latent-heat contribution or product validation is
//! inferred. An observed window is a caller's measurement declaration, not an
//! authenticated record or an admission grant.

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::realized::{FoamComposition, FoamRealization};
use fchem_formulation::recipe::FormulationId;
use fchem_formulation::{InputKind, QuantityInput};

use crate::contact::{ContactResult, ThermalBody, ideal_contact};
use crate::domain;

fn label(value: &str, name: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(domain(
            format!("{name} must be a nonblank label of at most 512 bytes"),
            "Identify the specimen and its material state explicitly.",
        ));
    }
    Ok(())
}

fn scale_separation(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::ScaleSeparation,
        reason,
        "Supply a caller-declared measured contact-time window for these exact specimen and counterface declarations and their temperature supports; otherwise use the separately labelled ideal diagnostic.",
    )
}

fn contains(outer: RationalInterval, inner: RationalInterval) -> bool {
    outer.lo() <= inner.lo() && outer.hi() >= inner.hi()
}

/// Effective BULK properties for one selected final foam state.
///
/// The body contains sourced k, bulk rho and sensible cp, including their
/// temperature-validity declaration. Its cp is not a PCM latent budget divided
/// by a transition width. The selected gas loss and core share are exact choices
/// inside the original composition support, not newly measured quantities.
#[derive(Debug, Clone, PartialEq)]
pub struct BulkFoamThermalCard {
    expected_formulation: FormulationId,
    escaped_co2_mass_g: Rational,
    capsule_core_share: Rational,
    specimen_state: String,
    thermal_body: ThermalBody,
}

impl BulkFoamThermalCard {
    pub fn new(
        expected_formulation: FormulationId,
        escaped_co2_mass_g: Rational,
        capsule_core_share: Rational,
        specimen_state: impl Into<String>,
        thermal_body: ThermalBody,
    ) -> Result<Self> {
        let specimen_state = specimen_state.into();
        label(&specimen_state, "foam specimen/state")?;
        if escaped_co2_mass_g < Rational::ZERO
            || capsule_core_share < Rational::ZERO
            || capsule_core_share > Rational::ONE
        {
            return Err(domain(
                "the thermal card needs nonnegative escaped CO2 and a within-capsule core share in [0, 1]",
                "Select a feasible gas loss in grams and a core mass share relative to the capsule.",
            ));
        }
        Ok(Self {
            expected_formulation,
            escaped_co2_mass_g,
            capsule_core_share,
            specimen_state,
            thermal_body,
        })
    }

    pub fn expected_formulation(&self) -> FormulationId {
        self.expected_formulation
    }
    pub fn escaped_co2_mass_g(&self) -> Rational {
        self.escaped_co2_mass_g
    }
    pub fn capsule_core_share(&self) -> Rational {
        self.capsule_core_share
    }
    pub fn specimen_state(&self) -> &str {
        &self.specimen_state
    }
    pub fn thermal_body(&self) -> &ThermalBody {
        &self.thermal_body
    }
}

/// The original joint composition support, selected article and thermal card.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundFoamThermal {
    composition: FoamComposition,
    card: BulkFoamThermalCard,
    realization: FoamRealization,
    implied_bulk_volume_m3: RationalInterval,
}

impl BoundFoamThermal {
    pub fn from_foam(composition: &FoamComposition, card: BulkFoamThermalCard) -> Result<Self> {
        if card.expected_formulation != composition.formulation_id() {
            return Err(domain(
                "the thermal card formulation identity does not match this foam composition",
                "Bind the effective bulk property declaration to the same identified recipe and specimen state.",
            ));
        }
        let realization = composition.evaluate(card.escaped_co2_mass_g, card.capsule_core_share)?;
        let mass_kg = realization
            .final_mass_g
            .checked_div(Rational::integer(1000))?;
        let implied_bulk_volume_m3 =
            RationalInterval::point(mass_kg).checked_div(card.thermal_body.rho_kg_m3().bounds())?;
        Ok(Self {
            composition: composition.clone(),
            card,
            realization,
            implied_bulk_volume_m3,
        })
    }

    pub fn composition(&self) -> &FoamComposition {
        &self.composition
    }
    pub fn card(&self) -> &BulkFoamThermalCard {
        &self.card
    }
    pub fn realization(&self) -> FoamRealization {
        self.realization
    }
    /// Selected retained article mass divided by the sourced BULK density.
    /// This is an implied specimen volume, not a condensed-phase mixture volume.
    pub fn implied_bulk_volume_m3(&self) -> RationalInterval {
        self.implied_bulk_volume_m3
    }

    /// An always-unadmitted ideal diagnostic, independent of observed windows.
    /// The nested contact result uses the counterface as body 1 and the foam
    /// as body 2, so positive heat flux means heat enters the foam.
    pub fn ideal_contact_diagnostic(
        &self,
        counterface_state: impl Into<String>,
        counterface: &ThermalBody,
        foam_temperature: QuantityInput,
        counterface_temperature: QuantityInput,
        time_s: QuantityInput,
    ) -> Result<FoamContactResult> {
        let counterface_state = counterface_state.into();
        label(&counterface_state, "counterface specimen/state")?;
        let contact = ideal_contact(
            counterface,
            self.card.thermal_body(),
            counterface_temperature,
            foam_temperature,
            time_s,
        )?;
        Ok(FoamContactResult {
            foam: self.clone(),
            counterface_state,
            contact,
            observed_window: None,
        })
    }

    /// Evaluate only if the whole query is inside the caller's measured-window
    /// declaration for this exact bound foam, counterface, specimen labels and
    /// temperature bands, including the original joint composition support.
    /// This domain check supplies no physical validation or admission grant.
    pub fn contact_in_observed_window(
        &self,
        counterface_state: impl Into<String>,
        counterface: &ThermalBody,
        foam_temperature: QuantityInput,
        counterface_temperature: QuantityInput,
        time_s: QuantityInput,
        observed: Option<&ObservedContactWindow>,
    ) -> Result<FoamContactResult> {
        let counterface_state = counterface_state.into();
        let observed = observed.ok_or_else(|| {
            scale_separation("this foam contact query has no declared measured time window")
        })?;
        if &observed.bound_foam != self
            || observed.counterface_state != counterface_state
            || &observed.counterface_body != counterface
        {
            return Err(scale_separation(
                "the observed contact window does not match the full bound foam composition, selected article, thermal card and counterface specimen/state declarations",
            ));
        }
        if time_s.bounds().lo() <= Rational::ZERO
            || !contains(observed.measured_time_s.bounds(), time_s.bounds())
        {
            return Err(scale_separation(
                "the whole contact-time query must be positive and inside the declared measured window",
            ));
        }
        if !contains(
            observed.foam_temperature_window_k,
            foam_temperature.bounds(),
        ) || !contains(
            observed.counterface_temperature_window_k,
            counterface_temperature.bounds(),
        ) {
            return Err(scale_separation(
                "the contact temperatures lie outside the matching observed-window declarations",
            ));
        }
        let temperature_hull = RationalInterval::new(
            foam_temperature
                .bounds()
                .lo()
                .min(counterface_temperature.bounds().lo()),
            foam_temperature
                .bounds()
                .hi()
                .max(counterface_temperature.bounds().hi()),
        )?;
        if !contains(
            self.card.thermal_body.valid_temperature_k(),
            temperature_hull,
        ) || !contains(counterface.valid_temperature_k(), temperature_hull)
        {
            return Err(scale_separation(
                "the property temperature supports do not cover the whole observed contact query",
            ));
        }
        let mut result = self.ideal_contact_diagnostic(
            counterface_state,
            counterface,
            foam_temperature,
            counterface_temperature,
            time_s,
        )?;
        result.observed_window = Some(observed.clone());
        Ok(result)
    }
}

/// Caller-declared scope of a measured transient, retaining its source.
///
/// Constructing this value does not authenticate a record, assess a transient
/// fit, establish scale separation, or validate the semi-infinite model. It
/// only makes a declared measured window available to the conditional check.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservedContactWindow {
    bound_foam: BoundFoamThermal,
    counterface_state: String,
    counterface_body: ThermalBody,
    measured_time_s: QuantityInput,
    foam_temperature_window_k: RationalInterval,
    counterface_temperature_window_k: RationalInterval,
}

impl ObservedContactWindow {
    pub fn new(
        bound_foam: &BoundFoamThermal,
        counterface_state: impl Into<String>,
        counterface_body: &ThermalBody,
        measured_time_s: QuantityInput,
        foam_temperature_window_k: RationalInterval,
        counterface_temperature_window_k: RationalInterval,
    ) -> Result<Self> {
        let counterface_state = counterface_state.into();
        label(&counterface_state, "observed counterface specimen/state")
            .map_err(|error| scale_separation(error.reason))?;
        if measured_time_s.kind() != InputKind::Measurement {
            return Err(scale_separation(
                "the contact window needs a caller-declared measurement source, not a specification or illustrative support",
            ));
        }
        if measured_time_s.bounds().lo() < Rational::ZERO
            || measured_time_s.bounds().hi() <= Rational::ZERO
            || foam_temperature_window_k.lo() <= Rational::ZERO
            || counterface_temperature_window_k.lo() <= Rational::ZERO
        {
            return Err(scale_separation(
                "an observed window needs nonnegative times with positive extent and positive kelvin temperature supports",
            ));
        }
        Ok(Self {
            bound_foam: bound_foam.clone(),
            counterface_state,
            counterface_body: counterface_body.clone(),
            measured_time_s,
            foam_temperature_window_k,
            counterface_temperature_window_k,
        })
    }

    /// Exact recipe-bound batch, original support and selected article to which
    /// this caller-declared measured window applies.
    pub fn bound_foam(&self) -> &BoundFoamThermal {
        &self.bound_foam
    }
    pub fn foam_card(&self) -> &BulkFoamThermalCard {
        self.bound_foam.card()
    }
    pub fn counterface_state(&self) -> &str {
        &self.counterface_state
    }
    pub fn counterface_body(&self) -> &ThermalBody {
        &self.counterface_body
    }
    pub fn measured_time_s(&self) -> &QuantityInput {
        &self.measured_time_s
    }
    pub fn foam_temperature_window_k(&self) -> RationalInterval {
        self.foam_temperature_window_k
    }
    pub fn counterface_temperature_window_k(&self) -> RationalInterval {
        self.counterface_temperature_window_k
    }
}

/// Conditional ideal contact output, with its bound recipe and declarations.
#[derive(Debug, Clone, PartialEq)]
pub struct FoamContactResult {
    foam: BoundFoamThermal,
    counterface_state: String,
    contact: ContactResult,
    observed_window: Option<ObservedContactWindow>,
}

impl FoamContactResult {
    pub fn foam(&self) -> &BoundFoamThermal {
        &self.foam
    }
    pub fn counterface_state(&self) -> &str {
        &self.counterface_state
    }
    /// Body 1 is the counterface; body 2 is the bound foam.
    pub fn contact(&self) -> &ContactResult {
        &self.contact
    }
    pub fn observed_window(&self) -> Option<&ObservedContactWindow> {
        self.observed_window.as_ref()
    }
    /// Whether the declaration covers the whole history of the ideal Q(0..t).
    /// A window beginning after zero can cover instantaneous temperature and
    /// flux without covering that cumulative integral. The ideal quantity stays
    /// available through `contact`; this flag confers no validation authority.
    pub fn cumulative_history_in_observed_window(&self) -> bool {
        self.observed_window
            .as_ref()
            .is_some_and(|window| window.measured_time_s.bounds().lo().is_zero())
    }
    pub const fn model_status(&self) -> &'static str {
        "Estimated"
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}
