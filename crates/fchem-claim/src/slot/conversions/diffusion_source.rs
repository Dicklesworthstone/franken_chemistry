//! Diffusion-kind and mobile-species source-flux §12.3 conversion laws (BD-350.07; PD-151).
//!
//! - Dilute self/tracer `D*` → Fick `D`: applies ONLY within an explicit declared dilute bound `φ_1 <= φ_dilute_max`
//!   with discrepancy `+∞` until fitted on `(rung, measured uptake)` pairs.
//! - Finite-loading self `D*` → Fick `D` (Darken / binary Maxwell–Stefan with `Γ`): waits for an admitted `Γ`
//!   provider (`BD-353`, M2); at M1 any finite-loading request without an admitted `Γ` provider refuses
//!   `FCHEM-RUNG-DIFFUSION-KIND` (`PD-151`). Inside the spinodal (`Γ <= 0`), uphill transport is never clipped to
//!   `> 0` or `|D|`: an unregularized transient refuses `FCHEM-RUNG-SPINODAL-UNREGULARIZED`.
//! - Inventory → source flux: a point flux from a scalar `w_sol` refuses `FCHEM-RUNG-SOURCE-UNRESOLVED`; an unbooked
//!   species amount change across ANY of the six §12.3 reservoirs (`bulk`, `surface`, `wipe`, `counterface`, `vapour`,
//!   `external`) refuses `FCHEM-DUR-TRANSITION-UNDECLARED`.

use super::super::conversion_table::ConversionDiscrepancy;
use crate::refusal::{Refusal, RefusalCode, Result};
use std::collections::BTreeSet;

/// Sealed witness for a discrepancy fitted on `(rung, measured uptake)` pairs (§12.3).
///
/// Uninhabited at M1 (BD-350): no caller can forge a zero or finite fitted discrepancy before an
/// admitted uptake-calibration receipt exists, so dilute `D* -> D_Fick` always carries `+∞`
/// (`ConversionDiscrepancy::UnfittedInfinite`) until fitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmittedDiscrepancyReceipt {}

/// Input to §12.3 dilute self/tracer `D*` → Fick mutual `D`.
#[derive(Clone, Debug, PartialEq)]
pub struct DiluteDiffusionInput {
    /// Self / tracer diffusivity `D*_1` in m²/s (`> 0`).
    pub d_self_m2_s: f64,
    /// Migrant volume fraction `φ_1` in `[0, 1]`.
    pub loading_phi: f64,
    /// Explicit declared dilute bound `φ_dilute_max` in `(0, 1)`.
    pub dilute_bound_phi_max: f64,
    /// Sealed receipt for a discrepancy fitted on `(rung, measured uptake)` pairs; `None` yields `+∞`.
    pub fitted_discrepancy: Option<AdmittedDiscrepancyReceipt>,
}

impl DiluteDiffusionInput {
    pub fn validate(&self) -> Result<()> {
        if !self.d_self_m2_s.is_finite() || self.d_self_m2_s <= 0.0 {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("self diffusivity D*={} m^2/s must be finite and positive", self.d_self_m2_s),
                "Supply a finite positive self diffusivity D* in m^2/s.",
            ));
        }
        if !self.loading_phi.is_finite() || !(0.0..=1.0).contains(&self.loading_phi) {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("migrant loading phi={} must lie in [0, 1]", self.loading_phi),
                "Supply a valid volume-fraction loading phi in [0, 1].",
            ));
        }
        if !self.dilute_bound_phi_max.is_finite()
            || self.dilute_bound_phi_max <= 0.0
            || self.dilute_bound_phi_max >= 1.0
        {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!(
                    "explicit dilute bound phi_max={} must lie strictly in (0, 1)",
                    self.dilute_bound_phi_max
                ),
                "Declare an explicit dilute loading bound 0 < phi_max < 1.",
            ));
        }
        if let Some(never) = input_never(&self.fitted_discrepancy) {
            match *never {}
        }
        Ok(())
    }
}

fn input_never<T>(opt: &Option<T>) -> Option<&T> {
    opt.as_ref()
}

/// Output of §12.3 dilute self/tracer `D*` → Fick `D`.
#[derive(Clone, Debug, PartialEq)]
pub struct DiluteDiffusionOutput {
    pub d_fick_m2_s: f64,
    pub discrepancy: ConversionDiscrepancy,
    pub declarations: Vec<String>,
}

/// Convert self/tracer `D*` to Fick mutual `D` in the declared dilute limit (`φ_1 <= φ_dilute_max`).
///
/// Outside the dilute bound, refuses `FCHEM-RUNG-DIFFUSION-KIND` (finite loading requires an admitted `Γ`
/// provider, §12.3, PD-151). Unfitted discrepancy is `+∞` (`ConversionDiscrepancy::UnfittedInfinite`).
pub fn convert_self_to_fick_dilute(input: &DiluteDiffusionInput) -> Result<DiluteDiffusionOutput> {
    input.validate()?;
    if input.loading_phi > input.dilute_bound_phi_max {
        return Err(Refusal::new(
            RefusalCode::DiffusionKind,
            format!(
                "loading phi={} exceeds declared dilute bound phi_max={}: dilute D* -> D_Fick closure refuses \
                 at finite loading without an admitted thermodynamic-factor Gamma provider (§12.3; PD-151)",
                input.loading_phi, input.dilute_bound_phi_max
            ),
            "Use the finite-loading Darken/Maxwell-Stefan conversion with an admitted Gamma provider (BD-353) or measure mutual uptake directly.",
        ));
    }
    let discrepancy = match &input.fitted_discrepancy {
        None => ConversionDiscrepancy::UnfittedInfinite,
        Some(never) => match *never {},
    };
    Ok(DiluteDiffusionOutput {
        d_fick_m2_s: input.d_self_m2_s,
        discrepancy,
        declarations: vec![
            format!(
                "dilute closure: phi={} <= phi_dilute_max={}",
                input.loading_phi, input.dilute_bound_phi_max
            ),
            "discrepancy is +inf until fitted on (rung, measured uptake) pairs (§12.3)".to_owned(),
        ],
    })
}

/// Sealed handle for an admitted thermodynamic-factor `Γ = ∂ln a_1 / ∂ln φ_1` provider (§16.7, BD-353).
///
/// Uninhabited at M1 (BD-350): no public constructor exists until `BD-353` admits a free-energy `Γ` provider,
/// so every finite-loading self-D → Fick request refuses `FCHEM-RUNG-DIFFUSION-KIND` at admission (`PD-151`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmittedGammaProvider {}

/// Optional square-gradient regularization declaration for spinodal (`Γ <= 0`) transients (§12.3, §16.4).
#[derive(Clone, Debug, PartialEq)]
pub struct SpinodalRegularization {
    pub kappa_j_m5_mol2: f64,
    pub mobility: f64,
    pub boundary_conditions: String,
}

impl SpinodalRegularization {
    pub fn validate(&self) -> Result<()> {
        if !self.kappa_j_m5_mol2.is_finite()
            || self.kappa_j_m5_mol2 <= 0.0
            || !self.mobility.is_finite()
            || self.mobility <= 0.0
            || self.boundary_conditions.trim().is_empty()
        {
            return Err(Refusal::new(
                RefusalCode::SpinodalUnregularized,
                "spinodal regularization requires finite positive kappa, positive mobility, and declared boundary conditions",
                "Supply an admitted square-gradient free energy (kappa > 0, M > 0, BCs).",
            ));
        }
        Ok(())
    }
}

/// Input to §12.3 finite-loading self `D*` → Fick `D` (Darken / binary Maxwell–Stefan).
#[derive(Clone, Debug, PartialEq)]
pub struct FiniteLoadingDiffusionInput {
    pub d_self_m2_s: f64,
    pub loading_phi: f64,
    /// `None` at M1 (no admitted `Γ` provider before `BD-353`).
    pub gamma_provider: Option<AdmittedGammaProvider>,
    /// Optional raw thermodynamic factor check (for spinodal guard when `gamma <= 0`).
    pub unregularized_gamma_hint: Option<f64>,
    pub spinodal_regularization: Option<SpinodalRegularization>,
}

/// Refuse finite-loading self `D*` → Fick `D` while no admitted `Γ` provider exists (M1 / BD-350.07; PD-151).
///
/// Also enforces §12.3's spinodal rule: if a non-positive `Γ <= 0` is reported without an admitted
/// square-gradient regularization, refuses `FCHEM-RUNG-SPINODAL-UNREGULARIZED` (never clipping `Γ` or `|D|`).
pub fn convert_self_to_fick_finite_loading(input: &FiniteLoadingDiffusionInput) -> Result<f64> {
    if !input.d_self_m2_s.is_finite()
        || input.d_self_m2_s <= 0.0
        || !input.loading_phi.is_finite()
        || !(0.0..=1.0).contains(&input.loading_phi)
    {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "finite-loading diffusion conversion requires finite D* > 0 and loading phi in [0, 1]",
            "Supply valid positive D* and phi in [0, 1].",
        ));
    }
    if let Some(gamma) = input.unregularized_gamma_hint {
        if !gamma.is_finite() {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                "thermodynamic factor Gamma must be finite",
                "Supply a finite thermodynamic factor Gamma.",
            ));
        }
        if gamma <= 0.0 {
            let Some(reg) = &input.spinodal_regularization else {
                return Err(Refusal::new(
                    RefusalCode::SpinodalUnregularized,
                    format!(
                        "thermodynamic factor Gamma={gamma} <= 0 (spinodal uphill transport): never clipped to \
                         D > 0 or |D|; transient requires an admitted square-gradient free energy (§12.3, §16.4)"
                    ),
                    "Supply an admitted square-gradient free energy with positive physical kappa, mobility, and boundary conditions.",
                ));
            };
            reg.validate()?;
        }
    }
    match &input.gamma_provider {
        None => Err(Refusal::new(
            RefusalCode::DiffusionKind,
            format!(
                "finite-loading self D* ({} m^2/s at phi={}) cannot fill a Fick mutual diffusivity slot \
                 without an admitted thermodynamic-factor Gamma provider (§12.3; PD-151; waits for BD-353)",
                input.d_self_m2_s, input.loading_phi
            ),
            "Admit a free-energy Gamma = d(ln a_1)/d(ln phi_1) provider (BD-353) or measure mutual uptake D_Fick directly.",
        )),
        Some(never) => match *never {},
    }
}

text_enum!(
    /// The six §12.3 reservoirs across which every mobile species closes its amount balance (§39.2; R6X review, S10).
    SourceReservoir {
        Bulk => "bulk",
        Surface => "surface",
        Wipe => "wipe",
        Counterface => "counterface",
        Vapour => "vapour",
        External => "external",
    }
);

/// Species amount (mol) distributed across all six §12.3 reservoirs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReservoirAmounts {
    pub bulk: f64,
    pub surface: f64,
    pub wipe: f64,
    pub counterface: f64,
    pub vapour: f64,
    pub external: f64,
}

impl ReservoirAmounts {
    pub const ZERO: Self = Self {
        bulk: 0.0,
        surface: 0.0,
        wipe: 0.0,
        counterface: 0.0,
        vapour: 0.0,
        external: 0.0,
    };

    pub fn get(&self, r: SourceReservoir) -> f64 {
        match r {
            SourceReservoir::Bulk => self.bulk,
            SourceReservoir::Surface => self.surface,
            SourceReservoir::Wipe => self.wipe,
            SourceReservoir::Counterface => self.counterface,
            SourceReservoir::Vapour => self.vapour,
            SourceReservoir::External => self.external,
        }
    }

    pub fn total(&self) -> f64 {
        self.bulk + self.surface + self.wipe + self.counterface + self.vapour + self.external
    }

    pub fn validate(&self, label: &str) -> Result<()> {
        for r in SourceReservoir::ALL {
            let v = self.get(*r);
            if !v.is_finite() || v < 0.0 {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    format!("{label} reservoir {} amount {v} mol must be finite and non-negative", r.as_str()),
                    "Supply finite non-negative molar amounts for all six reservoirs.",
                ));
            }
        }
        Ok(())
    }
}

/// One booked stoichiometric reaction contribution `ν_{ir} ξ_r(t)` in a declared reservoir.
#[derive(Clone, Debug, PartialEq)]
pub struct BookedReaction {
    pub reaction_id: String,
    pub reservoir: SourceReservoir,
    pub stoich_extent_delta_mol: f64,
}

impl BookedReaction {
    pub fn validate(&self) -> Result<()> {
        if self.reaction_id.trim().is_empty() || !self.stoich_extent_delta_mol.is_finite() {
            return Err(Refusal::new(
                RefusalCode::TransitionUndeclared,
                "booked reaction requires a non-blank reaction_id and finite stoich_extent_delta_mol",
                "Declare the reaction id and finite stoichiometric extent change nu_ir * xi_r(t).",
            ));
        }
        Ok(())
    }
}

/// One booked physical transfer between two distinct reservoirs among the six §12.3 reservoirs.
#[derive(Clone, Debug, PartialEq)]
pub struct BookedTransfer {
    pub transition_id: String,
    pub from: SourceReservoir,
    pub to: SourceReservoir,
    pub amount_mol: f64,
}

impl BookedTransfer {
    pub fn validate(&self) -> Result<()> {
        if self.transition_id.trim().is_empty()
            || self.from == self.to
            || !self.amount_mol.is_finite()
            || self.amount_mol < 0.0
        {
            return Err(Refusal::new(
                RefusalCode::TransitionUndeclared,
                "booked transfer requires a non-blank transition_id, distinct from/to reservoirs, and finite amount_mol >= 0",
                "Declare a valid MigrantTransition between two distinct reservoirs.",
            ));
        }
        Ok(())
    }
}

/// Per-species amount balance across all six §12.3 reservoirs (`n_i(t) - n_i(0) = Σ_r ν_{ir} ξ_r(t) + net_transfer_i(t)`).
#[derive(Clone, Debug, PartialEq)]
pub struct SpeciesAmountBalance {
    pub species_id: String,
    pub initial_mol: ReservoirAmounts,
    pub final_mol: ReservoirAmounts,
    pub booked_reactions: Vec<BookedReaction>,
    pub booked_transfers: Vec<BookedTransfer>,
    /// Species' extremal migration flux contribution range `(min, max)` in kg/(m²·s) (`min <= max`).
    pub flux_range_kg_m2_s: (f64, f64),
}

impl SpeciesAmountBalance {
    pub fn validate_and_check_balance(&self, tol_mol: f64) -> Result<()> {
        if self.species_id.trim().is_empty() {
            return Err(Refusal::new(
                RefusalCode::SourceUnresolved,
                "species balance entry has blank species_id",
                "Name every species in the resolved mobile-species inventory.",
            ));
        }
        if !tol_mol.is_finite() || tol_mol < 0.0 {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("balance tolerance {tol_mol} must be finite and non-negative"),
                "Supply a finite non-negative balance tolerance in mol.",
            ));
        }
        let (f_lo, f_hi) = self.flux_range_kg_m2_s;
        if !f_lo.is_finite() || !f_hi.is_finite() || f_lo < 0.0 || f_lo > f_hi {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!(
                    "species {} flux range ({f_lo}, {f_hi}) must satisfy 0 <= lo <= hi",
                    self.species_id
                ),
                "Supply a valid non-negative extremal flux range per species.",
            ));
        }
        self.initial_mol.validate(&format!("{} initial", self.species_id))?;
        self.final_mol.validate(&format!("{} final", self.species_id))?;
        for rxn in &self.booked_reactions {
            rxn.validate()?;
        }
        for tr in &self.booked_transfers {
            tr.validate()?;
        }
        for &reservoir in SourceReservoir::ALL {
            let actual_delta = self.final_mol.get(reservoir) - self.initial_mol.get(reservoir);
            let rxn_delta: f64 = self
                .booked_reactions
                .iter()
                .filter(|r| r.reservoir == reservoir)
                .map(|r| r.stoich_extent_delta_mol)
                .sum();
            let inflow: f64 = self
                .booked_transfers
                .iter()
                .filter(|t| t.to == reservoir)
                .map(|t| t.amount_mol)
                .sum();
            let outflow: f64 = self
                .booked_transfers
                .iter()
                .filter(|t| t.from == reservoir)
                .map(|t| t.amount_mol)
                .sum();
            let expected_delta = rxn_delta + inflow - outflow;
            let residual = (actual_delta - expected_delta).abs();
            if !(actual_delta.is_finite()
                && rxn_delta.is_finite()
                && inflow.is_finite()
                && outflow.is_finite()
                && expected_delta.is_finite()
                && residual.is_finite()
                && residual <= tol_mol)
            {
                return Err(Refusal::new(
                    RefusalCode::TransitionUndeclared,
                    format!(
                        "species {} reservoir `{}` changed by {:.6e} mol but booked reactions/transfers account for \
                         {:.6e} mol (residual {:.6e} > tol {:.6e}; §12.3, §39.2)",
                        self.species_id,
                        reservoir.as_str(),
                        actual_delta,
                        expected_delta,
                        residual,
                        tol_mol
                    ),
                    "Book every species reaction extent or inter-reservoir transfer (bulk, surface, wipe, counterface, vapour, external) explicitly.",
                ));
            }
        }
        Ok(())
    }
}

/// What a provider offers to the §12.3 `inventory-to-source-flux` conversion.
#[derive(Clone, Debug, PartialEq)]
pub enum SourceOffer {
    /// A point flux computed from a scalar total sol fraction `w_sol` — ALWAYS refuses `FCHEM-RUNG-SOURCE-UNRESOLVED`!
    ScalarSolFractionPointFlux { w_sol: f64, claimed_point_flux_kg_m2_s: f64 },
    /// A species-resolved inventory with six-reservoir amount balance per species.
    SpeciesResolvedInventory {
        species: Vec<SpeciesAmountBalance>,
        tolerance_mol: f64,
    },
}

/// Output of §12.3 `inventory-to-source-flux`.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceFluxOutput {
    /// Summed extremal flux range `(min, max)` across all species in kg/(m²·s).
    pub total_flux_range_kg_m2_s: (f64, f64),
    pub species_count: usize,
    pub declarations: Vec<String>,
}

/// Validate a migration-source offer and sum its per-species extremal flux range (§12.3; BD-350.07).
///
/// Refuses:
/// - `FCHEM-RUNG-SOURCE-UNRESOLVED` for a point flux from scalar `w_sol` or an empty inventory;
/// - `FCHEM-DUR-TRANSITION-UNDECLARED` for any species amount changing in any of the six reservoirs
///   (`bulk`, `surface`, `wipe`, `counterface`, `vapour`, `external`) with no booked reaction or transfer.
pub fn convert_inventory_to_source_flux(offer: &SourceOffer) -> Result<SourceFluxOutput> {
    match offer {
        SourceOffer::ScalarSolFractionPointFlux {
            w_sol,
            claimed_point_flux_kg_m2_s,
        } => Err(Refusal::new(
            RefusalCode::SourceUnresolved,
            format!(
                "point migration flux ({claimed_point_flux_kg_m2_s} kg/(m^2*s)) from scalar sol fraction \
                 w_sol={w_sol} is forbidden: w_sol is a constraint on the inventory, never a species-resolved \
                 migration source (§12.2, §12.3, S04)"
            ),
            "Supply a species-resolved MobileSpeciesInventory (PROT-SOL-01 with GPC/LC-MS or SR1b sol inventory) \
             or propagate the underidentified admissible set to an extremal flux range.",
        )),
        SourceOffer::SpeciesResolvedInventory {
            species,
            tolerance_mol,
        } => {
            if species.is_empty() {
                return Err(Refusal::new(
                    RefusalCode::SourceUnresolved,
                    "species-resolved inventory is empty",
                    "Supply at least one resolved species with its six-reservoir amount balance.",
                ));
            }
            let mut lo = 0.0;
            let mut hi = 0.0;
            let mut seen = BTreeSet::new();
            for entry in species {
                entry.validate_and_check_balance(*tolerance_mol)?;
                if !seen.insert(entry.species_id.trim()) {
                    return Err(Refusal::new(
                        RefusalCode::SourceUnresolved,
                        format!(
                            "duplicate species `{}` in species-resolved migration inventory",
                            entry.species_id
                        ),
                        "List each mobile species once with its consolidated six-reservoir balance.",
                    ));
                }
                lo += entry.flux_range_kg_m2_s.0;
                hi += entry.flux_range_kg_m2_s.1;
            }
            if !lo.is_finite() || !hi.is_finite() || lo < 0.0 || lo > hi {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    format!("summed extremal flux range ({lo}, {hi}) overflowed or is invalid"),
                    "Supply finite per-species extremal flux ranges whose sum stays within binary64.",
                ));
            }
            Ok(SourceFluxOutput {
                total_flux_range_kg_m2_s: (lo, hi),
                species_count: species.len(),
                declarations: vec![
                    format!("species_resolved_count={}", species.len()),
                    "reservoirs_closed=[bulk, surface, wipe, counterface, vapour, external]".to_owned(),
                ],
            })
        }
    }
}
