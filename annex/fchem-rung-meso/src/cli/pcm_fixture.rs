//! Synthetic control for the recipe → conserved core → population integration.
//! No physical measurement was acquired. The DSC fixture intentionally exercises
//! the caller-declared measured-card API, with its synthetic origin explicit.

use std::collections::BTreeMap;

use fchem_elements::codec::document_hash;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::refusal::{FormulationCode, FormulationRefusal};
use fchem_formulation::{
    AcidConvention, BasisDecl, CoreDscCard, DscBranch, DscMassBasis, DscScan, FoamGasSupport,
    FormulationSpec, IngredientRef, IsocyanateIndex, LicenseTier, NcoContent, OhNumber,
    OpaqueGrade, PcmLatentBudget, PuBinding, QuantityInput, Role, Slot, SpecRevisionRef, Supplier,
    WaterReaction, compile_bound_pu,
};
use fchem_rung_meso::pcm_inventory::{BoundPcmRecharge, PopulationMaterialBinding};
use fchem_rung_meso::pcm_population::{
    CapsuleClass, CapsulePopulation, DrivingTemperature, GrowthLaw, HazardCard, ThermalReduction,
};

pub const SYNTHETIC_DSC: &str =
    "SYNTHETIC melting-card API fixture; no physical DSC measurement was acquired";

pub fn rational(value: &str) -> Result<Rational> {
    value.parse()
}

pub fn bounds(lo: &str, hi: &str) -> Result<RationalInterval> {
    RationalInterval::new(rational(lo)?, rational(hi)?)
}

pub fn illustrative(value: RationalInterval, source: &str) -> Result<QuantityInput> {
    QuantityInput::illustrative(value, source)
}

fn formulation_error(error: FormulationRefusal) -> Refusal {
    Refusal {
        code: match error.code {
            FormulationCode::Core(code) => code,
            other => RefusalCode::Raised(other.as_str()),
        },
        reason: error.reason,
        next_actions: error.next_actions,
    }
}

fn grade(name: &str) -> Result<IngredientRef> {
    let declaration = format!("SYNTHETIC ingredient specification: {name}");
    let spec = SpecRevisionRef::new(
        document_hash(&declaration),
        "synthetic-1",
        LicenseTier::OpenRedistributable,
    )
    .map_err(formulation_error)?;
    Ok(IngredientRef::OpaqueGrade(
        OpaqueGrade::new(Supplier::NOT_NAMED_BY_SPEC, name, spec).map_err(formulation_error)?,
    ))
}

#[derive(Debug, Clone)]
pub struct Options {
    pub batch_scale: Rational,
    pub retained_co2_fraction: RationalInterval,
    pub enthalpy_j_per_g_core: RationalInterval,
    pub growth_duration_s: Option<RationalInterval>,
    pub surface: bool,
}

impl Options {
    pub fn defaults() -> Result<Self> {
        Ok(Self {
            batch_scale: Rational::ONE,
            retained_co2_fraction: bounds("1/5", "2/5")?,
            enthalpy_j_per_g_core: bounds("180", "190")?,
            growth_duration_s: None,
            surface: false,
        })
    }
}

pub struct ControlFixture {
    pub gas: FoamGasSupport,
    pub dsc: CoreDscCard,
    pub population: CapsulePopulation,
    pub binding: PopulationMaterialBinding,
}

impl ControlFixture {
    pub fn bind(&self) -> Result<BoundPcmRecharge> {
        let budget = PcmLatentBudget::from_foam(&self.gas, "pcm", self.dsc.clone())?;
        BoundPcmRecharge::from_budget(&budget, self.population.clone(), self.binding.clone())
    }
}

pub fn build(options: &Options) -> Result<ControlFixture> {
    let core = grade("synthetic-paraffin-core")?;
    let capsule = IngredientRef::pcm_subassembly(
        core.clone(),
        grade("synthetic-shell")?,
        bounds("7/10", "4/5")?,
    )
    .map_err(formulation_error)?;
    let mut slots = BTreeMap::new();
    let water = fchem_molgraph::read_smiles("O")
        .and_then(|molecule| molecule.id())
        .map_err(|error| {
            Refusal::new(
                RefusalCode::CompositionUnclosed,
                error.to_string(),
                "Use explicitly identified molecular water in the synthetic control.",
            )
        })?;
    for (name, ingredient, role, package) in [
        ("polyol", grade("synthetic-diol")?, Role::Polyol, "A"),
        ("pcm", capsule.clone(), Role::PcmCapsule, "A"),
        ("water", IngredientRef::Molecule(water), Role::Water, "A"),
        ("iso", grade("synthetic-isocyanate")?, Role::Isocyanate, "B"),
    ] {
        slots.insert(
            name.to_owned(),
            Slot::new(ingredient, role, Some(package.into()), None).map_err(formulation_error)?,
        );
    }
    let amounts = BTreeMap::from([
        ("polyol".into(), Rational::integer(60)),
        ("pcm".into(), Rational::integer(30)),
        ("water".into(), Rational::ONE),
        ("iso".into(), Rational::integer(9)),
    ]);
    let recipe = FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams)
        .map_err(formulation_error)?;
    let binding = PuBinding {
        expected_formulation: recipe.id(),
        isocyanate_slot: "iso".into(),
        nco_content: NcoContent::new(illustrative(
            bounds("31", "31")?,
            "synthetic isocyanate NCO percent",
        )?)?,
        target_index: IsocyanateIndex::new(Rational::integer(105))?,
        hydroxyl: BTreeMap::from([(
            "polyol".into(),
            OhNumber::new(illustrative(
                bounds("112", "112")?,
                "synthetic polyol OH number",
            )?)?,
        )]),
        active_h: BTreeMap::new(),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::CountActiveHydrogen,
        inactive: BTreeMap::from([("pcm".into(), "synthetic inert conserved capsule".into())]),
        residual_water_g: Some(QuantityInput::command(Rational::ZERO)),
    };
    let batch_g = Rational::integer(100).checked_mul(options.batch_scale)?;
    let bound = compile_bound_pu(&recipe, batch_g, &binding)?;
    let gas = FoamGasSupport::from_bound(
        &bound,
        WaterReaction::ExhaustLimitingReagent,
        illustrative(
            options.retained_co2_fraction,
            "synthetic retained CO2 fraction",
        )?,
    )?;
    let dsc_declaration = format!(
        "{SYNTHETIC_DSC}; melting J/g core=[{},{}]; scan_rate=10 K/min; reference_cycle=0",
        options.enthalpy_j_per_g_core.lo(),
        options.enthalpy_j_per_g_core.hi(),
    );
    let dsc = CoreDscCard::new(
        core,
        SpecRevisionRef::new(
            document_hash(&dsc_declaration),
            "synthetic-melting-reference-1",
            LicenseTier::OpenRedistributable,
        )
        .map_err(formulation_error)?,
        QuantityInput::measured(options.enthalpy_j_per_g_core, SYNTHETIC_DSC)?,
        DscMassBasis::Core,
        DscScan {
            branch: DscBranch::Melting,
            scan_rate_k_per_min: Rational::integer(10),
            cycle_index: 0,
            thermal_history: "synthetic complete first melt; no observed thermal history".into(),
        },
    )?;
    let thermal = ThermalReduction::new(
        DrivingTemperature::Core,
        bounds("290", "300")?,
        bounds("0", "30000")?,
        illustrative(
            bounds("0", "0")?,
            "synthetic temperature-independent hazard in the declared band",
        )?,
        illustrative(
            bounds("0", "0")?,
            "synthetic perfectly clamped core-temperature limit",
        )?,
        rational("0.01")?,
        rational("0.01")?,
        "synthetic ideal thermostat; heat-removal hardware and energy flow are not predicted",
    )?;
    let rate = if options.surface { "0" } else { "1/60" };
    let surface_rate = if options.surface { "1/60" } else { "0" };
    let hazard = HazardCard::new(
        rational("1/200000")?,
        illustrative(bounds(rate, rate)?, "synthetic reference volume hazard")?,
        illustrative(
            bounds(surface_rate, surface_rate)?,
            "synthetic reference surface hazard",
        )?,
        illustrative(bounds("0", "0")?, "synthetic absent nucleant contribution")?,
        bounds("290", "300")?,
        bounds("1/1000000", "1/200000")?,
    )?;
    let growth = match options.growth_duration_s {
        None => GrowthLaw::Instantaneous,
        Some(duration) => GrowthLaw::Linear {
            duration_s: illustrative(duration, "synthetic finite linear growth duration")?,
            valid_temperature_k: bounds("290", "300")?,
        },
    };
    let mut classes = Vec::new();
    for (name, radius) in [("large", "1/200000"), ("small", "1/1000000")] {
        classes.push(CapsuleClass::new(
            name,
            rational("1/2")?,
            illustrative(bounds(radius, radius)?, "synthetic capsule size class")?,
            "synthetic fixed core/shell; no nucleant; cycle_index=0; initially fully remelted",
            hazard.clone(),
            growth.clone(),
        )?);
    }
    Ok(ControlFixture {
        gas,
        population: CapsulePopulation::new(classes, thermal)?,
        binding: PopulationMaterialBinding {
            expected_formulation: recipe.id(),
            capsule_slot: "pcm".into(),
            expected_capsule: capsule.id(),
            reference_dsc: dsc.record().clone(),
            reference_scan: dsc.scan().clone(),
            recharge_cycle_index: 0,
            specimen_state: "synthetic foam; conserved original PCM core inventory".into(),
            transfer_assumption: "synthetic single cycle: no leakage or damage; all class weights refer to this core's reference melting capacity, recoverable only on a subsequent complete melt".into(),
        },
        dsc,
    })
}
