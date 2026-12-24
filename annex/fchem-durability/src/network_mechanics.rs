//! Damaged-network permanent shear on an explicitly declared dry reference.
//!
//! This adapter composes the existing ledger/scission and plateau owners. A
//! reference belongs to one completed history position and named damaged phase;
//! its geometry, measured Tg and material applicability cannot silently travel
//! to a later state. It does not derive retained mass from reacting-group moles,
//! use scission occupancy as cure conversion, or predict tack or service life.

use crate::{
    HistoryScissionSolution, MAX_HISTORY_STEPS, MigrantState, NetworkScissionMapping, Rational,
    Refusal, RefusalCode, Result, solve_history_scission, text_field, undeclared,
};
use fchem_elements::RationalInterval;
use fchem_formulation::{InputKind, QuantityInput};
use fchem_rung_network::NetworkInput;
use fchem_rung_network::plateau::{NetworkDensity, PlateauQuery, PlateauResponse};

fn material_input(value: &QuantityInput, field: &str) -> Result<()> {
    if value.kind() == InputKind::Command {
        return Err(undeclared(format!(
            "{field} requires a sourced damaged-state declaration, not an unsourced command"
        )));
    }
    text_field(value.source(), field)?;
    positive(value.bounds(), field)
}

fn positive(bounds: RationalInterval, field: &str) -> Result<()> {
    if bounds.lo() <= Rational::ZERO {
        return Err(undeclared(format!("{field} must be strictly positive")));
    }
    Ok(())
}

fn contains(domain: RationalInterval, query: RationalInterval, field: &str) -> Result<()> {
    if query.lo() < domain.lo() || query.hi() > domain.hi() {
        return Err(Refusal::new(
            RefusalCode::PlateauPremise,
            format!("damaged-state {field} query {query} exceeds its declared range {domain}"),
            "Supply measured plateau applicability for this damaged phase covering the entire temperature and frequency support, or query within the declared ranges.",
        ));
    }
    Ok(())
}

/// Optional dry retained mass of the same participating population and state.
/// The mapping is an explicit caller premise, not a calculation from the partial
/// reacting-group inventory or from the original precursor sol fraction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedNetworkMass {
    mass_g: QuantityInput,
    mapping: String,
}

impl RetainedNetworkMass {
    pub fn new(mass_g: QuantityInput, mapping: String) -> Result<Self> {
        material_input(&mass_g, "retained network dry mass")?;
        text_field(&mapping, "retained dry-mass population and state mapping")?;
        Ok(Self { mass_g, mapping })
    }

    pub fn mass_g(&self) -> &QuantityInput {
        &self.mass_g
    }

    pub fn mapping(&self) -> &str {
        &self.mapping
    }
}

/// Authored reference for one checkpoint in one named network history.
///
/// `state_scope` identifies the damaged family/phase and is also the required
/// scope of the query and its measured Tg. `after_steps` counts all physical
/// transitions, including transfers and persistent damage; read-only queries do
/// not advance it. The reference premise declares that the dry volume and Tg
/// describe that history state and the same modeled participating population.
/// Labels and history positions retain caller intent; they authenticate no
/// specimen or measurement. Full supplied ranges are retained without midpoints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DamagedNetworkReference {
    network: String,
    after_steps: usize,
    state_scope: String,
    source: String,
    premise: String,
    dry_volume_m3: QuantityInput,
    retained_mass: Option<RetainedNetworkMass>,
    valid_temperature_k: RationalInterval,
    valid_frequency_hz: RationalInterval,
    domain_source: String,
}

impl DamagedNetworkReference {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        network: String,
        after_steps: usize,
        state_scope: String,
        source: String,
        premise: String,
        dry_volume_m3: QuantityInput,
        valid_temperature_k: RationalInterval,
        valid_frequency_hz: RationalInterval,
        domain_source: String,
    ) -> Result<Self> {
        for (value, field) in [
            (&network, "mechanical reference network"),
            (&state_scope, "damaged family/phase scope"),
            (&source, "damaged-state reference source"),
            (&premise, "damaged-state dry-reference premise"),
            (&domain_source, "damaged-state plateau applicability source"),
        ] {
            text_field(value, field)?;
        }
        if after_steps > MAX_HISTORY_STEPS {
            return Err(undeclared(
                "mechanical reference exceeds the history-step budget",
            ));
        }
        material_input(&dry_volume_m3, "damaged-state dry reference volume")?;
        positive(valid_temperature_k, "plateau temperature applicability")?;
        positive(valid_frequency_hz, "plateau frequency applicability")?;
        Ok(Self {
            network,
            after_steps,
            state_scope,
            source,
            premise,
            dry_volume_m3,
            retained_mass: None,
            valid_temperature_k,
            valid_frequency_hz,
            domain_source,
        })
    }

    pub fn with_retained_mass(mut self, mass: RetainedNetworkMass) -> Self {
        self.retained_mass = Some(mass);
        self
    }

    pub fn network(&self) -> &str {
        &self.network
    }
    pub fn after_steps(&self) -> usize {
        self.after_steps
    }
    pub fn state_scope(&self) -> &str {
        &self.state_scope
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn premise(&self) -> &str {
        &self.premise
    }
    pub fn dry_volume_m3(&self) -> &QuantityInput {
        &self.dry_volume_m3
    }
    pub fn retained_mass(&self) -> Option<&RetainedNetworkMass> {
        self.retained_mass.as_ref()
    }
    pub fn valid_temperature_k(&self) -> RationalInterval {
        self.valid_temperature_k
    }
    pub fn valid_frequency_hz(&self) -> RationalInterval {
        self.valid_frequency_hz
    }
    pub fn domain_source(&self) -> &str {
        &self.domain_source
    }

    /// Check the complete query support and matching damaged-phase identity.
    /// The network owner already checks measured Tg and its strict T margin.
    pub fn validate_query(&self, query: &PlateauQuery) -> Result<()> {
        if query.scope() != self.state_scope {
            return Err(undeclared(
                "plateau query and measured Tg must name the reference's damaged family/phase scope",
            ));
        }
        material_input(query.use_temperature_k(), "plateau use temperature")?;
        contains(
            self.valid_temperature_k,
            query.use_temperature_k().bounds(),
            "temperature",
        )?;
        contains(self.valid_frequency_hz, query.frequency_hz(), "frequency")
    }
}

/// The complete declared scission/reference/plateau chain. The two permanent
/// shear members are model alternatives, not a physical uncertainty bracket.
#[derive(Clone, Debug, PartialEq)]
pub struct HistoryPlateauSolution {
    scission: HistoryScissionSolution,
    reference: DamagedNetworkReference,
    response: PlateauResponse,
}

impl HistoryPlateauSolution {
    pub fn scission(&self) -> &HistoryScissionSolution {
        &self.scission
    }
    pub fn reference(&self) -> &DamagedNetworkReference {
        &self.reference
    }
    pub fn response(&self) -> &PlateauResponse {
        &self.response
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

/// Estimate permanent affine/phantom shear at one declared damaged-state
/// checkpoint. No ledger entry or inventory amount is changed.
pub fn solve_history_plateau(
    state: &MigrantState,
    initial: &NetworkInput,
    mapping: &NetworkScissionMapping,
    reference: &DamagedNetworkReference,
    query: &PlateauQuery,
) -> Result<HistoryPlateauSolution> {
    if reference.network() != mapping.network() {
        return Err(undeclared(
            "mechanical reference names a different network from the scission mapping",
        ));
    }
    if reference.after_steps() != state.ledger().len() {
        return Err(undeclared(format!(
            "damaged-state reference belongs after {} physical steps, but the current history has {}; supply this checkpoint's dry reference and measured Tg",
            reference.after_steps(),
            state.ledger().len()
        )));
    }
    reference.validate_query(query)?;
    let scission = solve_history_scission(state, initial, mapping)?;
    let surviving = scission.network().surviving_network();
    let density = match reference.retained_mass() {
        Some(mass) => NetworkDensity::from_solution_with_mass(
            surviving,
            reference.dry_volume_m3().clone(),
            mass.mass_g().clone(),
        )?,
        None => NetworkDensity::from_solution(surviving, reference.dry_volume_m3().clone())?,
    }
    .of_the_whole_batch()?;
    let response = PlateauResponse::from_density(density, query.clone())?;
    Ok(HistoryPlateauSolution {
        scission,
        reference: reference.clone(),
        response,
    })
}
