//! Full-transition latent energy of a foam with a conserved PCM core (§31.6).
//!
//! This budget assumes fixed capsule mass, full phase access, unchanged core
//! enthalpy, and additive latent energy with no mixing term. The mass-specific
//! result uses the final article after escaped CO₂. No part of the calculation
//! measures heat uptake by the foam, capsule integrity, recharge or heat flow.

use fchem_elements::codec::canonical_bytes;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

use crate::foam::FoamGasSupport;
use crate::realized::FoamComposition;
use crate::recipe::{IngredientRef, SpecRevisionRef};
use crate::{InputKind, QuantityInput, invalid, label, nonnegative};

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
    /// Magnitude of the temperature ramp; the branch carries its direction.
    pub scan_rate_k_per_min: Rational,
    /// May be zero when the record labels the initial scan as cycle zero.
    pub cycle_index: u32,
    pub thermal_history: String,
}

/// A reference to a caller-declared DSC measurement. The immutable record
/// locator and source label do not authenticate unseen measurement data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreDscCard {
    core: IngredientRef,
    record: SpecRevisionRef,
    enthalpy_j_per_g_core: QuantityInput,
    scan: DscScan,
}

impl CoreDscCard {
    pub fn new(
        core: IngredientRef,
        record: SpecRevisionRef,
        enthalpy_j_per_g: QuantityInput,
        basis: DscMassBasis,
        scan: DscScan,
    ) -> Result<Self> {
        if basis != DscMassBasis::Core {
            return Err(invalid(
                "the DSC transition magnitude must be normalized per gram of core",
                "Supply the identified core's DSC record on the core mass basis before applying the capsule core loading.",
            ));
        }
        if enthalpy_j_per_g.kind() != InputKind::Measurement {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                "a core latent budget requires a sourced DSC measurement with stated bounds",
                "Provide the measured full-transition heat magnitude in J/g core from the referenced scan.",
            ));
        }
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
        })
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

/// Nonnegative heat magnitudes at one admissible loss, core share and enthalpy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatentPoint {
    pub total_batch_j: Rational,
    pub per_final_g_j: Rational,
}

/// Coordinate projections of the energy budget. Extremizers are compatible
/// with the declared box of escaped gas, capsule core share and core enthalpy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatentEnclosure {
    pub total_batch_j: RationalInterval,
    pub per_final_g_j: RationalInterval,
}

/// Full-transition additive budget for one branch and thermal history. If the
/// card enthalpy is correlated with the recipe inputs, the declared box gives
/// an outer enclosure for the narrower population; it supplies no probability law.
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
        let slot = &gas.bound().formulation().slots()[capsule_slot];
        let IngredientRef::PcmSubassembly(pcm) = slot.ingredient() else {
            return Err(invalid(
                "the selected capsule has no identified core",
                "Bind the DSC card to the ordered core of a PCM subassembly.",
            ));
        };
        // Molecular graph input order and equivalent population encodings must
        // not create a spurious material mismatch. Commercial grades retain
        // their immutable specification revision in the canonical encoding.
        if canonical_bytes(pcm.core())? != canonical_bytes(card.core())? {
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

    /// Compute Q = m_capsule * core_share * h and q = Q / (feed - escaped).
    /// Keeping Q on the core mass avoids introducing an artificial dependence
    /// of total energy on the uncertain final mass.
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

    /// Every factor is nonnegative; core mass, enthalpy and gas loss can vary
    /// separately on this box. Both heat magnitudes increase in share and
    /// enthalpy. Only the per-final-gram magnitude increases in escaped gas,
    /// whose denominator is certified positive by the bound composition.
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
}
