//! Ideal permanent-network shear responses on a declared reference volume.
//!
//! The affine and phantom members use the same recursion and describe two
//! model assumptions. Their difference gives no physical error bound. A
//! method-keyed measured glass-transition band and explicit temperature margin
//! are required before either modulus is emitted.
//!
//! Strand and junction densities need only the volume. Mass density and M_c
//! additionally require a sourced retained dry mass for the same participating
//! population. The precursor inventory is not assumed to survive cure intact.

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};
use fs_ivl::Interval;
use std::cmp::Ordering;

use crate::gel::rational_enclosure;
use crate::recursion::NetworkSolution;
use crate::tg::{LOWEST_CURED_K, below_temperature_limit, not_in_kelvin};
use crate::{NetworkInput, digits};

/// Exact 2019-SI molar gas constant, J mol⁻¹ K⁻¹ (plan Appendix E).
pub const GAS_CONSTANT_J_PER_MOL_K: &str = "8.31446261815324";

pub(crate) fn invalid(reason: impl Into<String>, repair: &str) -> Refusal {
    Refusal::new(RefusalCode::RungSlotSemantics, reason, repair)
}

fn premise(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::PlateauPremise,
        reason,
        "Supply a measured Tg band with its method and matching family/phase, a positive declared margin, and a use-temperature band strictly above Tg plus that margin.",
    )
}

fn positive(value: RationalInterval, name: &str) -> Result<()> {
    if value.lo() <= Rational::ZERO {
        return Err(invalid(
            format!("{name} must have strictly positive bounds"),
            "Provide a positive interval in the named SI units.",
        ));
    }
    Ok(())
}

fn sourced_reference(value: &QuantityInput, name: &str) -> Result<()> {
    if value.kind() == InputKind::Command {
        return Err(invalid(
            format!(
                "{name} describes an achieved reference state and cannot be established by a command"
            ),
            "Supply a sourced specification, measurement, illustrative support, or independently derived reference quantity for the modeled population.",
        ));
    }
    positive(value.bounds(), name)
}

fn text(value: &str, name: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(premise(format!(
            "{name} must be a nonblank label of at most 512 bytes"
        )));
    }
    Ok(())
}

pub(crate) fn numeric(value: RationalInterval) -> Interval {
    Interval::new(
        rational_enclosure(value.lo()).lo(),
        rational_enclosure(value.hi()).hi(),
    )
}

pub(crate) fn nonnegative(value: Interval) -> Result<Interval> {
    if !value.lo().is_finite() || !value.hi().is_finite() || value.hi() < 0.0 {
        return Err(invalid(
            "network mechanics exceeded the finite numerical enclosure",
            "Rescale the declared volume or check the input masses, conversion and temperature.",
        ));
    }
    Ok(Interval::new(value.lo().max(0.0), value.hi()))
}

fn quotient(value: Interval, divisor: Interval) -> Result<Interval> {
    if value.hi() == 0.0 {
        return Ok(Interval::point(0.0));
    }
    nonnegative(value / divisor)
}

/// The least and the greatest mass of reactants per m³ of the dry batch that a command accepts, in kg.
/// Dense dry organic networks lie between about 800 and 2300. The room below is for fillers in the volume.
const BATCH_KG_M3: [i128; 2] = [200, 3000];

/// Four digits are enough to recognize a mass in a message.
fn four_digits(value: f64) -> String {
    format!("{value:.3e}")
        .parse::<f64>()
        .map_or_else(|_| value.to_string(), |rounded| rounded.to_string())
}

/// M_c = declared retained dry mass / effective strand amount.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StrandMolarMass {
    Finite(Interval),
    NoNetwork,
    /// The precursor inventory does not establish a retained dry mass.
    MissingReferenceMass,
    /// The enclosure includes zero strand amount. It cannot establish a finite
    /// upper molar mass; every finite value obeys the returned lower bound.
    IncludesNoNetwork {
        lower_bound_kg_per_mol: f64,
    },
}

/// Densities on one declared reference volume, retaining input provenance.
///
/// An optional dry mass must refer to the same participating population and
/// reference state as the volume. It does not change the recursion's original
/// precursor-mass sol fractions or infer a reaction-specific mass loss.
/// Both quantities require sourced reference-state declarations. A command
/// specifies an action and cannot establish an achieved volume or retained mass;
/// explicitly illustrative supports remain conditional model inputs.
#[derive(Debug, Clone, PartialEq)]
pub struct NetworkDensity {
    input: NetworkInput,
    reference_volume_m3: QuantityInput,
    reference_mass_g: Option<QuantityInput>,
    strand_mol_m3: Interval,
    junction_mol_m3: Interval,
    phantom_strand_mol_m3: Interval,
    mass_density_kg_m3: Option<Interval>,
    strand_molar_mass: StrandMolarMass,
    least_gel_share: f64,
}

impl NetworkDensity {
    /// Compute molar densities without assuming that precursor mass is retained.
    pub fn from_solution(
        solution: &NetworkSolution,
        reference_volume_m3: QuantityInput,
    ) -> Result<Self> {
        Self::build(solution, reference_volume_m3, None)
    }

    /// Add a sourced retained dry mass in grams for the same modeled population.
    /// No uptake model is implemented, so the mass support must be positive and
    /// cannot exceed the original participating precursor inventory.
    pub fn from_solution_with_mass(
        solution: &NetworkSolution,
        reference_volume_m3: QuantityInput,
        reference_mass_g: QuantityInput,
    ) -> Result<Self> {
        sourced_reference(&reference_mass_g, "retained dry mass in grams")?;
        if reference_mass_g.bounds().hi() > solution.input().total_mass_g() {
            return Err(invalid(
                "retained dry mass exceeds the participating precursor inventory",
                "Supply a retained dry-mass interval for the same modeled population, no greater than its precursor mass; mass uptake requires another model.",
            ));
        }
        Self::build(solution, reference_volume_m3, Some(reference_mass_g))
    }

    fn build(
        solution: &NetworkSolution,
        reference_volume_m3: QuantityInput,
        reference_mass_g: Option<QuantityInput>,
    ) -> Result<Self> {
        sourced_reference(&reference_volume_m3, "declared reference volume in m³")?;
        let volume = numeric(reference_volume_m3.bounds());
        let strands = solution.strand_mol();
        let mass = reference_mass_g
            .as_ref()
            .map(|value| numeric(value.bounds()) / Interval::point(1000.0));
        // M_c cancels the common reference volume. Dividing two marginal
        // densities would add an artificial volume dependence to this ratio.
        let strand_molar_mass = if strands.hi() == 0.0 {
            StrandMolarMass::NoNetwork
        } else if let Some(mass) = mass {
            if strands.lo() <= 0.0 {
                StrandMolarMass::IncludesNoNetwork {
                    lower_bound_kg_per_mol: quotient(mass, Interval::point(strands.hi()))?.lo(),
                }
            } else {
                StrandMolarMass::Finite(quotient(mass, strands)?)
            }
        } else {
            StrandMolarMass::MissingReferenceMass
        };
        Ok(Self {
            input: solution.input().clone(),
            reference_volume_m3,
            reference_mass_g,
            strand_mol_m3: quotient(strands, volume)?,
            junction_mol_m3: quotient(solution.junction_mol(), volume)?,
            phantom_strand_mol_m3: quotient(solution.phantom_strand_mol(), volume)?,
            mass_density_kg_m3: mass.map(|mass| quotient(mass, volume)).transpose()?,
            strand_molar_mass,
            least_gel_share: (1.0 - solution.sol_fraction().hi()).max(0.0),
        })
    }

    /// Refuse a volume or a mass that cannot be that of the whole modeled batch.
    ///
    /// The strands are counted for all of its reactants. A volume in cm³, or the volume and mass of a cut test
    /// piece, puts every density and modulus off by the ratio of the two. The commands ask for this check. A
    /// caller with an abstract reference state can do without it.
    pub fn of_the_whole_batch(self) -> Result<Self> {
        let grams = self.input.total_mass_g();
        let batch_g = rational_enclosure(grams);
        let whole = four_digits(batch_g.lo());
        let volume = self.reference_volume_m3.bounds();
        let [least, greatest] = BATCH_KG_M3;
        for (end, limit, outside, direction) in [
            (volume.hi(), least, Ordering::Less, "less than"),
            (volume.lo(), greatest, Ordering::Greater, "more than"),
        ] {
            // The endpoints are inclusive. Compare exact volumes before any
            // outward rounding. If the volume needs too many digits, compare masses.
            let grams_per_m3 = Rational::integer(1000 * limit);
            let order = match grams.checked_div(grams_per_m3) {
                Ok(bound) => bound.cmp(&end),
                Err(_) => grams.cmp(&end.checked_mul(grams_per_m3)?),
            };
            if order == outside {
                let density = batch_g.lo() / 1000.0 / rational_enclosure(end).lo();
                let mut weight = four_digits(density);
                if weight == limit.to_string() {
                    weight = format!("{direction} {limit}");
                }
                return Err(invalid(
                    format!(
                        "a dry volume of {} m³ does not fit the batch: its {whole} g of reactants would weigh {weight} kg per m³, and {least} to {greatest} is possible",
                        digits(end),
                    ),
                    "Give the volume of the whole dry batch in m³ (1 cm³ is 0.000001 m³), without pores. If you measured a cut piece, scale its volume and mass up to the batch.",
                ));
            }
        }
        let gel_g = self.least_gel_share * batch_g.lo();
        if let Some(mass) = &self.reference_mass_g
            && numeric(mass.bounds()).lo() < gel_g / 2.0
        {
            return Err(invalid(
                format!(
                    "a dry mass of {} g does not fit the batch: the gel alone holds {} g of its {whole} g of reactants",
                    digits(mass.bounds().lo()),
                    four_digits(gel_g),
                ),
                "Give the dry mass of the whole batch in g, for the same state as the volume. If you measured a cut piece, scale its volume and mass up to the batch.",
            ));
        }
        Ok(self)
    }

    pub fn input(&self) -> &NetworkInput {
        &self.input
    }
    pub fn reference_volume_m3(&self) -> &QuantityInput {
        &self.reference_volume_m3
    }
    pub fn reference_mass_g(&self) -> Option<&QuantityInput> {
        self.reference_mass_g.as_ref()
    }
    pub fn strand_mol_m3(&self) -> Interval {
        self.strand_mol_m3
    }
    pub fn junction_mol_m3(&self) -> Interval {
        self.junction_mol_m3
    }
    pub fn phantom_strand_mol_m3(&self) -> Interval {
        self.phantom_strand_mol_m3
    }
    pub fn mass_density_kg_m3(&self) -> Option<Interval> {
        self.mass_density_kg_m3
    }
    pub fn strand_molar_mass(&self) -> StrandMolarMass {
        self.strand_molar_mass
    }
}

/// A caller-declared measurement keyed to its method and material family/phase.
/// Its source label retains the record identity and supplies no admission grant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeasuredTg {
    scope: String,
    method: String,
    temperature_k: QuantityInput,
}

impl MeasuredTg {
    pub fn new(
        scope: impl Into<String>,
        method: impl Into<String>,
        temperature_k: QuantityInput,
    ) -> Result<Self> {
        let scope = scope.into();
        let method = method.into();
        text(&scope, "Tg family/phase")?;
        text(&method, "Tg method")?;
        if temperature_k.kind() != InputKind::Measurement {
            return Err(premise(
                "the Tg band must be a sourced measurement for its stated method",
            ));
        }
        if let Some((reason, repair)) = not_in_kelvin(temperature_k.bounds(), LOWEST_CURED_K) {
            return Err(Refusal::new(RefusalCode::PlateauPremise, reason, repair));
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

/// Caller-declared conditions meeting the model's plateau premise. Scope labels
/// do not authenticate a phase association. A multiphase film needs a separate
/// query for each modeled phase and an appropriate composite law.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlateauQuery {
    scope: String,
    use_temperature_k: QuantityInput,
    frequency_hz: RationalInterval,
    tg: MeasuredTg,
    margin_k: Rational,
}

impl PlateauQuery {
    pub fn new(
        scope: impl Into<String>,
        use_temperature_k: QuantityInput,
        frequency_hz: RationalInterval,
        tg: Option<MeasuredTg>,
        margin_k: Option<Rational>,
    ) -> Result<Self> {
        let scope = scope.into();
        text(&scope, "plateau family/phase")?;
        let tg = tg.ok_or_else(|| {
            premise(format!(
                "the plateau query for {scope:?} has no method-keyed measured Tg band"
            ))
        })?;
        let margin_k = margin_k.ok_or_else(|| {
            premise(format!(
                "the plateau query for {scope:?} has no declared temperature margin"
            ))
        })?;
        if margin_k <= Rational::ZERO {
            return Err(premise("the declared temperature margin must be positive"));
        }
        if tg.scope != scope {
            return Err(premise(format!(
                "Tg scope {:?} differs from the queried family/phase {scope:?}",
                tg.scope
            )));
        }
        if let Some((reason, repair)) =
            below_temperature_limit("use temperature", use_temperature_k.bounds())
        {
            return Err(Refusal::new(RefusalCode::PlateauPremise, reason, repair));
        }
        positive(frequency_hz, "frequency band in Hz")?;
        let threshold = tg.temperature_k.bounds().hi().checked_add(margin_k)?;
        if use_temperature_k.bounds().lo() <= threshold {
            return Err(premise(format!(
                "Tg for {scope:?} by {:?} reaches {} K; the {} K margin requires a use-temperature lower bound strictly above {threshold} K",
                tg.method,
                tg.temperature_k.bounds().hi(),
                margin_k
            )));
        }
        Ok(Self {
            scope,
            use_temperature_k,
            frequency_hz,
            tg,
            margin_k,
        })
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }
    pub fn use_temperature_k(&self) -> &QuantityInput {
        &self.use_temperature_k
    }
    pub fn frequency_hz(&self) -> RationalInterval {
        self.frequency_hz
    }
    pub fn tg(&self) -> &MeasuredTg {
        &self.tg
    }
    pub fn margin_k(&self) -> Rational {
        self.margin_k
    }
}

/// Two chemical-network shear model members, each per declared reference volume.
/// Their permanent parts vanish at every conversion below the gel point.
/// The explicit linear-precursor model in [`crate::entanglement`] can add
/// trapped and relaxing contributions without changing either chemical member.
#[derive(Debug, Clone, PartialEq)]
pub struct PlateauResponse {
    density: NetworkDensity,
    query: PlateauQuery,
    affine_permanent_shear_pa: Interval,
    phantom_permanent_shear_pa: Interval,
}

impl PlateauResponse {
    pub fn from_density(density: NetworkDensity, query: PlateauQuery) -> Result<Self> {
        let rt = rational_enclosure(GAS_CONSTANT_J_PER_MOL_K.parse()?)
            * numeric(query.use_temperature_k.bounds());
        let member = |amount: Interval| {
            if amount.hi() == 0.0 {
                Ok(Interval::point(0.0))
            } else {
                nonnegative(amount * rt)
            }
        };
        Ok(Self {
            affine_permanent_shear_pa: member(density.strand_mol_m3)?,
            phantom_permanent_shear_pa: member(density.phantom_strand_mol_m3)?,
            density,
            query,
        })
    }

    pub fn density(&self) -> &NetworkDensity {
        &self.density
    }
    pub fn query(&self) -> &PlateauQuery {
        &self.query
    }
    pub fn affine_permanent_shear_pa(&self) -> Interval {
        self.affine_permanent_shear_pa
    }
    pub fn phantom_permanent_shear_pa(&self) -> Interval {
        self.phantom_permanent_shear_pa
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}
