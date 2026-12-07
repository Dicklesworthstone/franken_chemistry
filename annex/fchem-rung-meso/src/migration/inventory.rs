//! Conditional, nonreacting mobile mass bins and exact reservoir bookkeeping.
//!
//! A network sol share attributes mass to a precursor, not to an identified
//! diffusing molecule. Every bin therefore retains the caller's chemistry and
//! fragment-size assumption. Mass is never promoted to a reacting mole ledger.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

use super::ConstantDiffusion;

pub const MAX_MOBILE_BINS: usize = 64;
pub const MAX_LEDGER_TRANSFERS: usize = 4096;

fn invalid(reason: impl Into<String>, repair: &str) -> Refusal {
    Refusal::new(RefusalCode::NetworkDomain, reason, repair)
}

fn unresolved(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SourceUnresolved,
        reason,
        "Supply species-resolved or explicitly assumed nonreacting bins with mass support and source faces; extract GPC or LC-MS can constrain unresolved fragment composition.",
    )
}

fn text(value: &str, field: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(invalid(
            format!("{field} must contain 1..=512 bytes of nonblank text"),
            "Retain a bounded identifier or source declaration for each mobile-bin assumption and transfer.",
        ));
    }
    Ok(())
}

/// The face through which an external migrant entered the declared inventory.
/// This provenance is distinct from a later transport boundary condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Face {
    Top,
    Substrate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobileOrigin {
    /// A mass contribution constrained by the inventory's chemical sol total.
    ChemicalSol,
    /// A declared additive, separate from the chemical-network sol constraint.
    Additive,
    /// Already present in the film, with its original intake face declared.
    External { face: Face },
}

impl MobileOrigin {
    /// A missing intake face is an unresolved source, not an implicit top face.
    pub fn external(face: Option<Face>) -> Result<Self> {
        face.map(|face| Self::External { face })
            .ok_or_else(|| unresolved("an external migrant requires its intake face"))
    }
}

/// An explicitly assumed mass bin that no booked reaction or binding touches.
/// All its initial amount is already in the bulk film.
#[derive(Debug, Clone, PartialEq)]
pub struct MobileSpecies {
    id: String,
    origin: MobileOrigin,
    declared_bulk_mass_kg: RationalInterval,
    bulk_mass_kg: RationalInterval,
    diffusion: ConstantDiffusion,
    bin_assumption: String,
    nonreacting_source: String,
}

impl MobileSpecies {
    pub fn new(
        id: impl Into<String>,
        origin: MobileOrigin,
        bulk_mass_kg: RationalInterval,
        diffusion: ConstantDiffusion,
        bin_assumption: impl Into<String>,
        nonreacting_source: impl Into<String>,
    ) -> Result<Self> {
        let id = id.into();
        let bin_assumption = bin_assumption.into();
        let nonreacting_source = nonreacting_source.into();
        text(&id, "mobile-bin identifier")?;
        text(&bin_assumption, "fragment or chemistry bin assumption")?;
        text(&nonreacting_source, "nonreacting mass-bin premise")?;
        if bulk_mass_kg.lo() < Rational::ZERO || bulk_mass_kg.hi() <= Rational::ZERO {
            return Err(invalid(
                "a mobile mass bin needs nonnegative support with a positive upper bound",
                "Declare kilograms already present in the bulk film; omit an identically absent bin.",
            ));
        }
        Ok(Self {
            id,
            origin,
            declared_bulk_mass_kg: bulk_mass_kg,
            bulk_mass_kg,
            diffusion,
            bin_assumption,
            nonreacting_source,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn origin(&self) -> MobileOrigin {
        self.origin
    }
    /// The caller's original mass support, before imposing the sol-total constraint.
    pub fn declared_bulk_mass_kg(&self) -> RationalInterval {
        self.declared_bulk_mass_kg
    }
    /// A marginal support. Chemical-sol bins still share the inventory's total
    /// constraint; their interval endpoints must not be selected independently.
    pub fn bulk_mass_kg(&self) -> RationalInterval {
        self.bulk_mass_kg
    }
    pub fn diffusion(&self) -> &ConstantDiffusion {
        &self.diffusion
    }
    pub fn bin_assumption(&self) -> &str {
        &self.bin_assumption
    }
    pub fn nonreacting_source(&self) -> &str {
        &self.nonreacting_source
    }
}

/// A box of mobile-bin masses with a shared chemical-sol total constraint.
/// Additives and previously entered external migrants are independent of that
/// total. Every supported inventory fits inside the declared film mass.
#[derive(Debug, Clone, PartialEq)]
pub struct MobileSpeciesInventory {
    film_mass_kg: Rational,
    declared_chemical_sol_mass_kg: RationalInterval,
    chemical_sol_mass_kg: RationalInterval,
    species: Vec<MobileSpecies>,
    source: String,
}

impl MobileSpeciesInventory {
    pub fn new(
        film_mass_kg: Rational,
        chemical_sol_mass_kg: RationalInterval,
        mut species: Vec<MobileSpecies>,
        source: impl Into<String>,
    ) -> Result<Self> {
        let source = source.into();
        text(&source, "mobile-inventory source")?;
        if film_mass_kg <= Rational::ZERO || chemical_sol_mass_kg.lo() < Rational::ZERO {
            return Err(invalid(
                "film mass must be positive and chemical-sol mass must be nonnegative",
                "Declare both quantities in kilograms on the same physical film basis.",
            ));
        }
        if species.len() > MAX_MOBILE_BINS {
            return Err(invalid(
                "mobile inventory exceeds 64 bins",
                "Supply a bounded bin resolution with explicit chemistry and diffusivity assumptions.",
            ));
        }
        let mut seen = BTreeSet::new();
        let mut sol_lo = Rational::ZERO;
        let mut sol_hi = Rational::ZERO;
        let mut other_hi = Rational::ZERO;
        let mut sol_count = 0;
        for bin in &species {
            if !seen.insert(bin.id.as_str()) {
                return Err(invalid(
                    format!("duplicate mobile-bin identifier {:?}", bin.id),
                    "Use a unique identifier for each nonoverlapping mass bin.",
                ));
            }
            if bin.origin == MobileOrigin::ChemicalSol {
                sol_count += 1;
                sol_lo = sol_lo.checked_add(bin.bulk_mass_kg.lo())?;
                sol_hi = sol_hi.checked_add(bin.bulk_mass_kg.hi())?;
            } else {
                other_hi = other_hi.checked_add(bin.bulk_mass_kg.hi())?;
            }
        }
        if sol_count == 0 && chemical_sol_mass_kg.hi() > Rational::ZERO {
            return Err(unresolved(
                "a scalar chemical-sol mass without chemical-sol bins cannot supply a migration flux",
            ));
        }
        let lo = chemical_sol_mass_kg.lo().max(sol_lo);
        let hi = chemical_sol_mass_kg.hi().min(sol_hi);
        if lo > hi {
            return Err(unresolved(
                "the chemical-sol bin masses have no feasible split consistent with the declared sol total",
            ));
        }
        let total = RationalInterval::new(lo, hi)?;
        if hi.checked_add(other_hi)? > film_mass_kg {
            return Err(invalid(
                "some supported mobile inventories exceed the declared film mass",
                "Reconcile the film basis and the chemical-sol, additive and external-migrant mass supports; the same mass must not be counted twice.",
            ));
        }

        // Exact projections of a box intersected with one sum interval. Keep
        // the shared sum constraint as well: projected marginal boxes alone
        // would introduce impossible simultaneous endpoint selections.
        for bin in &mut species {
            if bin.origin != MobileOrigin::ChemicalSol {
                continue;
            }
            let other_sol_hi = sol_hi.checked_sub(bin.bulk_mass_kg.hi())?;
            let other_sol_lo = sol_lo.checked_sub(bin.bulk_mass_kg.lo())?;
            bin.bulk_mass_kg = RationalInterval::new(
                bin.bulk_mass_kg.lo().max(lo.checked_sub(other_sol_hi)?),
                bin.bulk_mass_kg.hi().min(hi.checked_sub(other_sol_lo)?),
            )?;
        }
        species.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(Self {
            film_mass_kg,
            declared_chemical_sol_mass_kg: chemical_sol_mass_kg,
            chemical_sol_mass_kg: total,
            species,
            source,
        })
    }

    pub fn species(&self) -> &[MobileSpecies] {
        &self.species
    }
    pub fn film_mass_kg(&self) -> Rational {
        self.film_mass_kg
    }
    pub fn declared_chemical_sol_mass_kg(&self) -> RationalInterval {
        self.declared_chemical_sol_mass_kg
    }
    pub fn chemical_sol_mass_kg(&self) -> RationalInterval {
        self.chemical_sol_mass_kg
    }
    /// Chemical-network sol on this film's mass basis, excluding additives.
    /// This is not a protocol-dependent extractables fraction.
    pub fn chemical_sol_fraction(&self) -> Result<RationalInterval> {
        self.chemical_sol_mass_kg
            .checked_div(RationalInterval::point(self.film_mass_kg))
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    /// Mass underidentification after imposing the shared total. Uncertainty
    /// in the diffusivity provider is a separate source of model uncertainty.
    pub fn is_underidentified(&self) -> bool {
        self.species
            .iter()
            .any(|bin| bin.bulk_mass_kg.lo() != bin.bulk_mass_kg.hi())
    }
}

/// All reservoirs in the nonreacting mass balance (§16.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reservoir {
    Bulk,
    Surface,
    Wipe,
    Counterface,
    ExternalMedium,
    Vapour,
}

impl Reservoir {
    pub const ALL: [Self; 6] = [
        Self::Bulk,
        Self::Surface,
        Self::Wipe,
        Self::Counterface,
        Self::ExternalMedium,
        Self::Vapour,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MassTransfer {
    from: Reservoir,
    to: Reservoir,
    amount_kg: Rational,
    source: String,
}

impl MassTransfer {
    pub fn from(&self) -> Reservoir {
        self.from
    }
    pub fn to(&self) -> Reservoir {
        self.to
    }
    pub fn amount_kg(&self) -> Rational {
        self.amount_kg
    }
    pub fn source(&self) -> &str {
        &self.source
    }
}

/// Exact bookkeeping for one nonreacting bin at a selected mass realization.
/// It records declared transfers, not predicted rates or a molar reaction
/// balance. Each mutation conserves this bin's amount across all six reservoirs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MassLedger {
    id: String,
    nonreacting_source: String,
    initial_amounts_kg: BTreeMap<Reservoir, Rational>,
    amounts_kg: BTreeMap<Reservoir, Rational>,
    total_mass_kg: Rational,
    transfers: Vec<MassTransfer>,
}

impl MassLedger {
    pub fn new(
        id: impl Into<String>,
        initial_amounts_kg: BTreeMap<Reservoir, Rational>,
        nonreacting_source: impl Into<String>,
    ) -> Result<Self> {
        let id = id.into();
        let nonreacting_source = nonreacting_source.into();
        text(&id, "ledger bin identifier")?;
        text(&nonreacting_source, "nonreacting ledger premise")?;
        let mut amounts_kg = BTreeMap::new();
        let mut total = Rational::ZERO;
        for reservoir in Reservoir::ALL {
            let amount = initial_amounts_kg
                .get(&reservoir)
                .copied()
                .unwrap_or(Rational::ZERO);
            if amount < Rational::ZERO {
                return Err(invalid(
                    "a reservoir contains a negative mass",
                    "Book nonnegative kilograms for the same nonreacting bin in every reservoir.",
                ));
            }
            total = total.checked_add(amount)?;
            amounts_kg.insert(reservoir, amount);
        }
        Ok(Self {
            id,
            nonreacting_source,
            initial_amounts_kg: amounts_kg.clone(),
            amounts_kg,
            total_mass_kg: total,
            transfers: Vec::new(),
        })
    }

    pub fn all_bulk(
        id: impl Into<String>,
        mass_kg: Rational,
        nonreacting_source: impl Into<String>,
    ) -> Result<Self> {
        Self::new(
            id,
            BTreeMap::from([(Reservoir::Bulk, mass_kg)]),
            nonreacting_source,
        )
    }

    /// Validation and all fallible arithmetic precede mutation. Failed
    /// transfers preserve amounts, provenance and the transfer history.
    pub fn transfer(
        &mut self,
        from: Reservoir,
        to: Reservoir,
        amount_kg: Rational,
        source: impl Into<String>,
    ) -> Result<()> {
        let source = source.into();
        text(&source, "mass-transfer source")?;
        if from == to || amount_kg < Rational::ZERO {
            return Err(invalid(
                "a transfer needs distinct reservoirs and a nonnegative mass",
                "Declare the two reservoirs and nonnegative kilograms moved between them.",
            ));
        }
        if self.transfers.len() == MAX_LEDGER_TRANSFERS {
            return Err(invalid(
                "the bounded mass ledger already contains 4096 transfers",
                "Use a bounded experiment history or a separate checkpointed ledger for longer histories.",
            ));
        }
        let available = self.amount_kg(from);
        if amount_kg > available {
            return Err(invalid(
                "the requested transfer overdraws its source reservoir",
                "Transfer at most the amount currently present; external supply must be booked in its own reservoir first.",
            ));
        }
        let remaining = available.checked_sub(amount_kg)?;
        let received = self.amount_kg(to).checked_add(amount_kg)?;
        self.amounts_kg.insert(from, remaining);
        self.amounts_kg.insert(to, received);
        self.transfers.push(MassTransfer {
            from,
            to,
            amount_kg,
            source,
        });
        Ok(())
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn nonreacting_source(&self) -> &str {
        &self.nonreacting_source
    }
    pub fn initial_amounts_kg(&self) -> &BTreeMap<Reservoir, Rational> {
        &self.initial_amounts_kg
    }
    pub fn amounts_kg(&self) -> &BTreeMap<Reservoir, Rational> {
        &self.amounts_kg
    }
    pub fn amount_kg(&self, reservoir: Reservoir) -> Rational {
        self.amounts_kg[&reservoir]
    }
    pub fn total_mass_kg(&self) -> Rational {
        self.total_mass_kg
    }
    pub fn transfers(&self) -> &[MassTransfer] {
        &self.transfers
    }
}
