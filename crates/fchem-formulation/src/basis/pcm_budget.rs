//! Full-transition latent energy of a foam with a conserved PCM core (§31.6;
//! harmonized from `origin/main` `ebdedd2`..`f099ec3`).

pub mod joint;
pub mod repeat;
pub mod trace;

pub use joint::{
    JointLatentEnclosure, JointLatentPoint, LatentQuantityEnclosure, PcmJointState,
    PcmLatentSegment,
};

use crate::basis::foam::FoamGasSupport;
use crate::basis::realized::FoamComposition;
use crate::formulation::{IngredientRef, SpecRevisionRef};
use crate::units::{InputKind, QuantityInput, invalid, label, nonnegative};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

/// A positive heat magnitude on the named DSC scan branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DscBranch {
    Melting,
    Crystallization,
}

/// Mass used to normalize the DSC integral on the supplied record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DscMassBasis {
    Core,
    Capsule,
    FinalArticle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DscScan {
    pub branch: DscBranch,
    pub scan_rate_k_per_min: Rational,
    pub cycle_index: u32,
    pub thermal_history: String,
}

/// A reference to a caller-declared DSC measurement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreDscCard {
    core: IngredientRef,
    record: SpecRevisionRef,
    enthalpy_j_per_g_core: QuantityInput,
    scan: DscScan,
    extraction: Option<Box<(trace::CoreDscTrace, trace::DscIntegral)>>,
}

impl CoreDscCard {
    pub fn new(
        core: IngredientRef,
        record: SpecRevisionRef,
        enthalpy_j_per_g: QuantityInput,
        basis: DscMassBasis,
        scan: DscScan,
    ) -> Result<Self> {
        Self::require_core_basis(basis)?;
        if enthalpy_j_per_g.kind() != InputKind::Measurement {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                "a core latent budget requires a sourced DSC measurement with stated bounds",
                "Provide the measured full-transition heat magnitude in J/g core from the referenced scan.",
            ));
        }
        Self::build(core, record, enthalpy_j_per_g, scan, None)
    }

    /// Reduce the identified acquisition without changing a derived integral into
    /// a supplied measurement. The returned card retains the full trace and budget.
    pub fn from_trace(
        core: IngredientRef, record: SpecRevisionRef, source: &str, basis: DscMassBasis,
        scan: DscScan, trace: trace::CoreDscTrace,
    ) -> crate::FormulationResult<Self> {
        Self::require_core_basis(basis)?;
        let integral = trace.integrate(scan.branch)?;
        let heat = QuantityInput::derived(integral.full_j_per_g, source)?;
        Ok(Self::build(core, record, heat, scan, Some(Box::new((trace, integral))))?)
    }

    fn require_core_basis(basis: DscMassBasis) -> Result<()> {
        if basis != DscMassBasis::Core {
            return Err(invalid(
                "the DSC transition magnitude must be normalized per gram of core",
                "Supply the identified core's DSC record on the core mass basis before applying the capsule core loading.",
            ));
        }
        Ok(())
    }

    fn build(
        core: IngredientRef, record: SpecRevisionRef, enthalpy_j_per_g: QuantityInput,
        scan: DscScan,
        extraction: Option<Box<(trace::CoreDscTrace, trace::DscIntegral)>>,
    ) -> Result<Self> {
        nonnegative(
            enthalpy_j_per_g.bounds().lo(),
            "DSC transition heat magnitude",
        )?;
        if scan.scan_rate_k_per_min <= Rational::ZERO {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "the DSC scan-rate magnitude must be strictly positive",
                "State the measured scan rate in K/min and select its melting or crystallization branch.",
            ));
        }
        label(&scan.thermal_history, "DSC thermal history")?;
        Ok(Self {
            core,
            record,
            enthalpy_j_per_g_core: enthalpy_j_per_g,
            scan,
            extraction,
        })
    }

    pub fn extraction(&self) -> Option<&(trace::CoreDscTrace, trace::DscIntegral)> {
        self.extraction.as_deref()
    }
    pub fn core(&self) -> &IngredientRef {
        &self.core
    }
    pub fn record(&self) -> &SpecRevisionRef {
        &self.record
    }
    pub fn enthalpy_j_per_g_core(&self) -> &QuantityInput {
        &self.enthalpy_j_per_g_core
    }
    pub fn scan(&self) -> &DscScan {
        &self.scan
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatentPoint {
    pub total_batch_j: Rational,
    pub per_final_g_j: Rational,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatentEnclosure {
    pub total_batch_j: RationalInterval,
    pub per_final_g_j: RationalInterval,
}

/// Full-transition additive latent heat budget for one branch and thermal history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmLatentBudget<'a> {
    gas: &'a FoamGasSupport,
    composition: FoamComposition,
    card: CoreDscCard,
}

impl<'a> PcmLatentBudget<'a> {
    pub fn from_foam(
        gas: &'a FoamGasSupport,
        capsule_slot: &str,
        card: CoreDscCard,
    ) -> Result<Self> {
        let composition = FoamComposition::from_foam(gas, capsule_slot)?;
        let IngredientRef::PcmSubassembly { core, .. } =
            gas.bound().formulation().slots()[capsule_slot].ingredient()
        else {
            return Err(invalid(
                "the selected capsule has no identified core",
                "Bind the DSC card to the ordered core of a PCM subassembly.",
            ));
        };
        if core.id() != card.core().id() {
            return Err(invalid(
                "the DSC card describes a different ingredient than the capsule core",
                "Provide the DSC record for the ordered core, including the matching material specification revision.",
            ));
        }
        Ok(Self {
            gas,
            composition,
            card,
        })
    }

    pub fn gas(&self) -> &FoamGasSupport {
        self.gas
    }
    pub fn composition(&self) -> &FoamComposition {
        &self.composition
    }
    pub fn card(&self) -> &CoreDscCard {
        &self.card
    }
    pub const fn admitted(&self) -> bool {
        false
    }

    pub fn evaluate(
        &self,
        escaped_co2_mass_g: Rational,
        core_share: Rational,
        enthalpy_j_per_g_core: Rational,
    ) -> Result<LatentPoint> {
        if !self
            .card
            .enthalpy_j_per_g_core
            .bounds()
            .contains(enthalpy_j_per_g_core)
        {
            return Err(invalid(
                "selected enthalpy is outside this core DSC card's bounds",
                "Use an enthalpy within the sourced measurement range on the same branch and cycle.",
            ));
        }
        let point = self.composition.evaluate(escaped_co2_mass_g, core_share)?;
        let total_batch_j = point.core_mass_g.checked_mul(enthalpy_j_per_g_core)?;
        Ok(LatentPoint {
            total_batch_j,
            per_final_g_j: total_batch_j.checked_div(point.final_mass_g)?,
        })
    }

    pub fn enclosure(&self) -> Result<LatentEnclosure> {
        let gas = self.composition.escaped_co2_mass_g();
        let share = self.composition.capsule_core_share();
        let h = self.card.enthalpy_j_per_g_core.bounds();
        let lower = self.evaluate(gas.lo(), share.lo(), h.lo())?;
        let upper = self.evaluate(gas.hi(), share.hi(), h.hi())?;
        Ok(LatentEnclosure {
            total_batch_j: RationalInterval::new(lower.total_batch_j, upper.total_batch_j)?,
            per_final_g_j: RationalInterval::new(lower.per_final_g_j, upper.per_final_g_j)?,
        })
    }

    /// Restrict a separate calculation to a sourced finite joint segment inside
    /// this budget's input box. This preserves the original full-box budget; it
    /// neither infers a probability law nor establishes the declared correlation.
    pub fn joint_segment(
        &self,
        start: PcmJointState,
        end: PcmJointState,
        source: impl Into<String>,
    ) -> Result<PcmLatentSegment<'a>> {
        PcmLatentSegment::new(self.clone(), start, end, source.into())
    }
}
