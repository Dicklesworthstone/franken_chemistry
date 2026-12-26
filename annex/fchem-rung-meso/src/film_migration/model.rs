//! Physical declarations for a conditional, nonreacting finite-film transient.
//!
//! A run selects a sourced realization of the inventory and transport inputs.
//! Original uncertainty supports remain attached; a point trajectory is not an
//! enclosure of all those supports. Partition coefficients use the convention
//! `K = c_reservoir / c_film` at equilibrium, on current-volume mass bases.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};
use fchem_rung_network::digits;

use crate::domain;
use crate::migration::inventory::MAX_MOBILE_BINS;
use crate::migration::{
    ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpeciesInventory, text_present,
};

pub const MIN_FILM_CELLS: usize = 2;
pub const MAX_FILM_CELLS: usize = 256;

fn unresolved(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SourceUnresolved,
        reason,
        "Supply an explicitly sourced mass and diffusivity realization for every named bin, preserving the inventory's mass supports and shared chemical-sol total. Declare the intake face and separate initial reservoir charge for an incoming external species.",
    )
}

/// Uniform, fixed, nonadvecting mesh on a declared physical film basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilmGeometry {
    area_m2: Rational,
    thickness_m: Rational,
    cells: usize,
    temperature_k: Rational,
    state: String,
    kinematics: FixedDomain,
    source: String,
    volume_m3: Rational,
    cell_width_m: Rational,
    cell_volume_m3: Rational,
}

impl FilmGeometry {
    pub fn new(
        area_m2: Rational,
        thickness_m: Rational,
        cells: usize,
        temperature_k: Rational,
        state: String,
        kinematics: FixedDomain,
        source: String,
    ) -> Result<Self> {
        if area_m2 <= Rational::ZERO
            || thickness_m <= Rational::ZERO
            || temperature_k <= Rational::ZERO
            || !(MIN_FILM_CELLS..=MAX_FILM_CELLS).contains(&cells)
        {
            return Err(domain(
                "finite-film geometry needs positive area, thickness and kelvin, and 2..=256 cells",
                "Declare the physical film area and thickness in SI units, a positive temperature, and a bounded mesh resolution.",
            ));
        }
        text_present(&state, "film state")?;
        text_present(&source, "film geometry source")?;
        let count = Rational::integer(cells as i128);
        let volume_m3 = area_m2.checked_mul(thickness_m)?;
        let cell_width_m = thickness_m.checked_div(count)?;
        let cell_volume_m3 = volume_m3.checked_div(count)?;
        Ok(Self {
            area_m2,
            thickness_m,
            cells,
            temperature_k,
            state,
            kinematics,
            source,
            volume_m3,
            cell_width_m,
            cell_volume_m3,
        })
    }

    pub fn area_m2(&self) -> Rational {
        self.area_m2
    }
    pub fn thickness_m(&self) -> Rational {
        self.thickness_m
    }
    pub fn cells(&self) -> usize {
        self.cells
    }
    pub fn temperature_k(&self) -> Rational {
        self.temperature_k
    }
    pub fn state(&self) -> &str {
        &self.state
    }
    pub fn kinematics(&self) -> &FixedDomain {
        &self.kinematics
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn volume_m3(&self) -> Rational {
        self.volume_m3
    }
    pub fn cell_width_m(&self) -> Rational {
        self.cell_width_m
    }
    pub fn cell_volume_m3(&self) -> Rational {
        self.cell_volume_m3
    }

    /// Internal 2N mesh for the Richardson spatial-error check (`2N <= 512`).
    pub(crate) fn refined_double(&self) -> Result<Self> {
        let cells = self.cells.checked_mul(2).ok_or_else(|| {
            domain(
                "refined finite-film cell count overflow",
                "Use a smaller bounded mesh resolution.",
            )
        })?;
        let count = Rational::integer(cells as i128);
        let cell_width_m = self.thickness_m.checked_div(count)?;
        let cell_volume_m3 = self.volume_m3.checked_div(count)?;
        Ok(Self {
            area_m2: self.area_m2,
            thickness_m: self.thickness_m,
            cells,
            temperature_k: self.temperature_k,
            state: self.state.clone(),
            kinematics: self.kinematics.clone(),
            source: self.source.clone(),
            volume_m3: self.volume_m3,
            cell_width_m,
            cell_volume_m3,
        })
    }
}

/// An explicit positive coefficient realization, retaining its original support.
/// The selection source is distinct from the physical input's source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedCoefficient {
    support: Box<QuantityInput>,
    selected: Rational,
    source: String,
}

impl SelectedCoefficient {
    pub fn new(support: QuantityInput, selected: Rational, source: String) -> Result<Self> {
        text_present(&source, "coefficient realization source")?;
        if support.kind() == InputKind::Command
            || support.bounds().lo() <= Rational::ZERO
            || selected <= Rational::ZERO
            || !support.bounds().contains(selected)
        {
            return Err(domain(
                "partition and transfer coefficients need a sourced, strictly positive support and an explicitly selected member of it",
                "Provide positive K = c_reservoir/c_film or polymer-side h in m/s with its original support and selection rationale. Use a sealed boundary to declare zero transfer; no midpoint is inferred.",
            ));
        }
        Ok(Self {
            support: Box::new(support),
            selected,
            source,
        })
    }

    pub fn support(&self) -> &QuantityInput {
        &self.support
    }
    pub fn selected(&self) -> Rational {
        self.selected
    }
    pub fn source(&self) -> &str {
        &self.source
    }
}

/// A face reservoir's physical role. Its face remains part of its identity:
/// top and substrate reservoirs with the same role are separate compartments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FilmReservoir {
    Substrate,
    Surface,
    Counterface,
    ExternalMedium,
    Vapour,
}

/// A boundary on one declared face, validated when constructing a `FilmProblem`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilmBoundary {
    Sealed {
        source: String,
    },
    /// Zero concentration at the film face, with all outgoing mass retained
    /// in the named receiving compartment. This is not an evaporative rate law.
    PerfectSink {
        reservoir: FilmReservoir,
        source: String,
    },
    /// Effective linear evaporation into explicitly zero ambient concentration:
    /// j_out = h * c_film_face. The sourced positive h is already expressed
    /// on the film-side kg/m³ basis, in m/s, throughout the declared T/c/state
    /// region. It is not a gas-side coefficient or an inferred volatility law.
    /// Escaped mass accumulates in a non-returning vapour ledger.
    Evaporating {
        transfer_m_s: SelectedCoefficient,
        ambient_concentration_kg_m3: Rational,
        source: String,
    },
    /// Well-mixed, finite reservoir with constant volume, a partition jump and
    /// a finite polymer-side transfer coefficient. The surface resistance is
    /// `1/h`, in series with the cell-to-face half-cell resistance `dx/(2D)`.
    Partition {
        reservoir: FilmReservoir,
        volume_m3: Rational,
        initial_mass_kg: Rational,
        partition: SelectedCoefficient,
        transfer_m_s: SelectedCoefficient,
        source: String,
    },
}

impl FilmBoundary {
    pub fn source(&self) -> &str {
        match self {
            Self::Sealed { source }
            | Self::PerfectSink { source, .. }
            | Self::Evaporating { source, .. }
            | Self::Partition { source, .. } => source,
        }
    }

    pub fn reservoir(&self) -> Option<FilmReservoir> {
        match self {
            Self::Sealed { .. } => None,
            Self::Evaporating { .. } => Some(FilmReservoir::Vapour),
            Self::PerfectSink { reservoir, .. } | Self::Partition { reservoir, .. } => {
                Some(*reservoir)
            }
        }
    }

    pub fn initial_mass_kg(&self) -> Rational {
        match self {
            Self::Partition {
                initial_mass_kg, ..
            } => *initial_mass_kg,
            Self::Sealed { .. } | Self::PerfectSink { .. } | Self::Evaporating { .. } => {
                Rational::ZERO
            }
        }
    }

    /// Reservoir concentration expressed on the film side of the partition.
    /// Together with the initial cell concentrations this supplies the exact
    /// passive-system maximum-principle domain for the constant-D assumption.
    pub fn initial_film_equivalent_concentration_kg_m3(&self) -> Result<Rational> {
        match self {
            Self::Partition {
                volume_m3,
                initial_mass_kg,
                partition,
                ..
            } => initial_mass_kg.checked_div(volume_m3.checked_mul(partition.selected())?),
            Self::Evaporating {
                ambient_concentration_kg_m3,
                ..
            } => Ok(*ambient_concentration_kg_m3),
            Self::Sealed { .. } | Self::PerfectSink { .. } => Ok(Rational::ZERO),
        }
    }

    fn validate(&self) -> Result<()> {
        text_present(self.source(), "film boundary source")?;
        if let Self::Partition {
            volume_m3,
            initial_mass_kg,
            ..
        } = self
            && (*volume_m3 <= Rational::ZERO || *initial_mass_kg < Rational::ZERO)
        {
            return Err(domain(
                "a finite partition reservoir needs positive volume and nonnegative initial mass",
                "Declare its constant current volume in m³ and the species' initial reservoir mass in kg; an empty receiving reservoir has exactly zero initial mass.",
            ));
        }
        if let Self::Evaporating {
            ambient_concentration_kg_m3,
            ..
        } = self
            && !ambient_concentration_kg_m3.is_zero()
        {
            return Err(domain(
                "the effective evaporation boundary requires explicitly zero ambient concentration",
                "Declare ambient concentration exactly zero in kg/m³ and a sourced film-side h. Nonzero gas concentration, condensation, vapour-pressure and gas/polymer partition closures are outside this linear sink model.",
            ));
        }
        Ok(())
    }
}

/// Fresh coefficient declarations for the same physical receiver or collector.
/// Variant, reservoir role, volume, and material are retained; this type has no
/// amount field and cannot remove a receiver or introduce a new charge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetainedBoundaryConditions {
    Sealed {
        source: String,
    },
    PerfectSink {
        source: String,
    },
    Evaporating {
        transfer_m_s: SelectedCoefficient,
        source: String,
    },
    Partition {
        partition: SelectedCoefficient,
        transfer_m_s: SelectedCoefficient,
        source: String,
    },
}

impl RetainedBoundaryConditions {
    pub fn source(&self) -> &str {
        match self {
            Self::Sealed { source }
            | Self::PerfectSink { source }
            | Self::Evaporating { source, .. }
            | Self::Partition { source, .. } => source,
        }
    }

    fn resolve(&self, previous: &FilmBoundary) -> Result<FilmBoundary> {
        text_present(self.source(), "retained boundary-condition source")?;
        let boundary = match (self, previous) {
            (Self::Sealed { source }, FilmBoundary::Sealed { .. }) => FilmBoundary::Sealed {
                source: source.clone(),
            },
            (Self::PerfectSink { source }, FilmBoundary::PerfectSink { reservoir, .. }) => {
                FilmBoundary::PerfectSink {
                    reservoir: *reservoir,
                    source: source.clone(),
                }
            }
            (
                Self::Evaporating {
                    transfer_m_s,
                    source,
                },
                FilmBoundary::Evaporating {
                    ambient_concentration_kg_m3,
                    ..
                },
            ) => FilmBoundary::Evaporating {
                transfer_m_s: transfer_m_s.clone(),
                ambient_concentration_kg_m3: *ambient_concentration_kg_m3,
                source: source.clone(),
            },
            (
                Self::Partition {
                    partition,
                    transfer_m_s,
                    source,
                },
                FilmBoundary::Partition {
                    reservoir,
                    volume_m3,
                    initial_mass_kg,
                    ..
                },
            ) => FilmBoundary::Partition {
                reservoir: *reservoir,
                volume_m3: *volume_m3,
                // This remains the source declaration, not the live amount.
                // The conditions-change history operation preserves live mass.
                initial_mass_kg: *initial_mass_kg,
                partition: partition.clone(),
                transfer_m_s: transfer_m_s.clone(),
                source: source.clone(),
            },
            _ => {
                return Err(domain(
                    "retained conditions must match the currently active boundary type at each face",
                    "Supply coefficients for the same sealed, perfect-sink, evaporating, or partition boundary. Use an explicit boundary change to retire an old receiver and introduce a different environment.",
                ));
            }
        };
        boundary.validate()?;
        Ok(boundary)
    }
}

/// Exact initial masses in the film. `Uniform` is the total film species mass;
/// `Cells` contains control-volume masses, not point concentrations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BulkProfile {
    Uniform(Rational),
    Cells(Vec<Rational>),
}

impl BulkProfile {
    pub fn resolve(&self, cells: usize) -> Result<Vec<Rational>> {
        if !(MIN_FILM_CELLS..=MAX_FILM_CELLS).contains(&cells) {
            return Err(domain(
                "the initial profile needs 2..=256 cells",
                "Use the validated film geometry's cell count.",
            ));
        }
        let masses = match self {
            Self::Uniform(total) if *total >= Rational::ZERO => {
                vec![total.checked_div(Rational::integer(cells as i128))?; cells]
            }
            Self::Cells(values)
                if values.len() == cells && values.iter().all(|mass| *mass >= Rational::ZERO) =>
            {
                values.clone()
            }
            _ => {
                return Err(domain(
                    "initial film profiles need nonnegative mass and exactly one amount per cell",
                    "Supply a nonnegative uniform total in kg or a nonnegative cell-mass vector matching the mesh; negative values are never clipped.",
                ));
            }
        };
        // Even individually representable masses may have an unrepresentable
        // total. Refuse before an approximate numeric path can hide overflow.
        sum_masses(&masses)?;
        Ok(masses)
    }
}

/// One conditional realization, never an automatic midpoint of uncertain data.
/// `gamma` declares a strictly positive thermodynamic-factor support over the
/// same T/c/state region used by this species' constant mutual-D declaration.
/// Gamma is a stability premise; it does not multiply an already mutual D.
#[derive(Clone, Debug, PartialEq)]
pub struct FilmSelection {
    pub profile: BulkProfile,
    pub diffusivity_m2_s: Rational,
    pub gamma: QuantityInput,
    pub substrate: FilmBoundary,
    pub top: FilmBoundary,
    pub source: String,
}

/// A newly sourced constant-transport phase on the same fixed film and species.
/// The selected mutual D is explicit within its own support. Gamma establishes
/// the declared stable region; it is not multiplied into an already mutual D.
#[derive(Clone, Debug, PartialEq)]
pub struct TransportPhase {
    diffusion: ConstantDiffusion,
    diffusivity_m2_s: Rational,
    gamma: QuantityInput,
    source: String,
}

impl TransportPhase {
    pub fn new(
        diffusion: ConstantDiffusion,
        diffusivity_m2_s: Rational,
        gamma: QuantityInput,
        source: String,
    ) -> Result<Self> {
        text_present(&source, "transport phase selection source")?;
        validate_transport_values(&diffusion, diffusivity_m2_s, &gamma)?;
        Ok(Self {
            diffusion,
            diffusivity_m2_s,
            gamma,
            source,
        })
    }
    pub fn diffusion(&self) -> &ConstantDiffusion {
        &self.diffusion
    }
    pub fn diffusivity_m2_s(&self) -> Rational {
        self.diffusivity_m2_s
    }
    pub fn gamma(&self) -> &QuantityInput {
        &self.gamma
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub(crate) fn from_species(species: &FilmSpecies) -> Self {
        Self {
            diffusion: species.diffusion.clone(),
            diffusivity_m2_s: species.selection.diffusivity_m2_s,
            gamma: species.selection.gamma.clone(),
            source: species.selection.source.clone(),
        }
    }
    fn apply(&self, selection: &mut FilmSelection) {
        selection.diffusivity_m2_s = self.diffusivity_m2_s;
        selection.gamma = self.gamma.clone();
        selection.source = self.source.clone();
    }
}

/// A species initially outside the film. It is separate from old inventory
/// bins, whose masses are already in the bulk; no fictitious bulk uncertainty
/// interval is introduced to permit an initially empty film.
#[derive(Clone, Debug, PartialEq)]
pub struct ExternalFilmBin {
    pub id: String,
    pub diffusion: ConstantDiffusion,
    pub selection: FilmSelection,
    pub intake_face: Option<Face>,
    pub bin_assumption: String,
    pub nonreacting_source: String,
}

/// Validated, resolved data for one independent nonreacting mass equation.
#[derive(Clone, Debug, PartialEq)]
pub struct FilmSpecies {
    id: String,
    profile_masses_kg: Vec<Rational>,
    diffusion: ConstantDiffusion,
    selection: FilmSelection,
    origin: MobileOrigin,
    bin_assumption: String,
    nonreacting_source: String,
    external_source_only: bool,
    maximum_concentration_kg_m3: Rational,
}

impl FilmSpecies {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn profile_masses_kg(&self) -> &[Rational] {
        &self.profile_masses_kg
    }
    pub fn diffusion(&self) -> &ConstantDiffusion {
        &self.diffusion
    }
    pub fn selection(&self) -> &FilmSelection {
        &self.selection
    }
    /// For source-only external bins the face identifies the original intake;
    /// later history boundary changes book their own introduced charges and
    /// faces. Use `is_external_source_only` to distinguish the original source
    /// declaration from bins that were already present inside the film.
    pub fn origin(&self) -> MobileOrigin {
        self.origin
    }
    pub fn bin_assumption(&self) -> &str {
        &self.bin_assumption
    }
    pub fn nonreacting_source(&self) -> &str {
        &self.nonreacting_source
    }
    pub fn is_external_source_only(&self) -> bool {
        self.external_source_only
    }
    pub fn maximum_concentration_kg_m3(&self) -> Rational {
        self.maximum_concentration_kg_m3
    }
}

/// A complete sourced model declaration plus one feasible physical realization.
/// The original inventory and all its coupled uncertainty remain inspectable.
#[derive(Clone, Debug, PartialEq)]
pub struct FilmProblem {
    inventory: MobileSpeciesInventory,
    geometry: FilmGeometry,
    species: Vec<FilmSpecies>,
    selections: BTreeMap<String, FilmSelection>,
    external: Vec<ExternalFilmBin>,
}

/// A range of masses for a message.
fn span(range: RationalInterval) -> String {
    rounded_span(range)
        .unwrap_or_else(|_| format!("{} to {}", digits(range.lo()), digits(range.hi())))
}

/// Both ends with the same number of decimals, about six digits of the upper one. They are rounded inwards, so that both
/// lie in the range. If the range is too narrow for that, the message says about how much it is.
fn rounded_span(range: RationalInterval) -> Result<String> {
    let mut scale = Rational::ONE;
    while scale < Rational::integer(1_000_000_000_000)
        && range.hi().checked_mul(scale)? < Rational::integer(100_000)
    {
        scale = scale.checked_mul(Rational::integer(10))?;
    }
    let end = |value: Rational, side: i128| -> Result<Rational> {
        let scaled = value.checked_mul(scale)?;
        let whole = side * (side * scaled.numerator()).div_euclid(scaled.denominator());
        Rational::integer(whole).checked_div(scale)
    };
    let (least, most) = (end(range.lo(), -1)?, end(range.hi(), 1)?);
    Ok(if least < most {
        format!("{} to {}", digits(least), digits(most))
    } else if least == most {
        digits(least)
    } else {
        let about = range.hi().numerator() as f64 / range.hi().denominator() as f64;
        let about: f64 = format!("{about:.5e}").parse().unwrap_or(about);
        format!("about {about}")
    })
}

impl FilmProblem {
    pub fn from_inventory(
        inventory: &MobileSpeciesInventory,
        geometry: FilmGeometry,
        selections: BTreeMap<String, FilmSelection>,
        external: Vec<ExternalFilmBin>,
    ) -> Result<Self> {
        if inventory.species().len() + external.len() > MAX_MOBILE_BINS {
            return Err(domain(
                "the film and external source inventory together exceed 64 bins",
                "Use at most 64 unique nonreacting species bins across the initial film and external sources.",
            ));
        }
        let expected: BTreeSet<&str> = inventory.species().iter().map(|bin| bin.id()).collect();
        let supplied: BTreeSet<&str> = selections.keys().map(String::as_str).collect();
        if expected != supplied {
            return Err(unresolved(
                "film selections must cover exactly the named initial-bulk inventory bins",
            ));
        }

        let mut seen = expected;
        let mut species = Vec::with_capacity(inventory.species().len() + external.len());
        let mut chemical_total = Rational::ZERO;
        for bin in inventory.species() {
            // Exact coverage has been checked; indexing cannot invent a bin or
            // choose a default realization for an unresolved mass support.
            let selection = &selections[bin.id()];
            let (profile_masses_kg, maximum_concentration_kg_m3) =
                validate_selection(selection, bin.diffusion(), &geometry)?;
            let selected_mass = sum_masses(&profile_masses_kg)?;
            if !bin.bulk_mass_kg().contains(selected_mass) {
                return Err(Refusal::new(
                    RefusalCode::SourceUnresolved,
                    format!(
                        "{:?} cannot start with {} kg in the film: the inventory leaves it {} kg",
                        bin.id(),
                        digits(selected_mass),
                        span(bin.bulk_mass_kg())
                    ),
                    "In a command, the words least and most in `--select` give the two ends of the range. A typed mass has to lie inside it, and a mass after the word about is rounded.",
                ));
            }
            if bin.origin() == MobileOrigin::ChemicalSol {
                chemical_total = chemical_total.checked_add(selected_mass)?;
            }
            species.push(FilmSpecies {
                id: bin.id().to_owned(),
                profile_masses_kg,
                diffusion: bin.diffusion().clone(),
                selection: selection.clone(),
                origin: bin.origin(),
                bin_assumption: bin.bin_assumption().to_owned(),
                nonreacting_source: bin.nonreacting_source().to_owned(),
                external_source_only: false,
                maximum_concentration_kg_m3,
            });
        }
        if !inventory.chemical_sol_mass_kg().contains(chemical_total) {
            return Err(unresolved(format!(
                "the selected masses of the unbound bins make {} kg together, and the inventory leaves {} kg for them",
                digits(chemical_total),
                span(inventory.chemical_sol_mass_kg())
            )));
        }

        for bin in &external {
            text_present(&bin.id, "external species identifier")?;
            text_present(&bin.bin_assumption, "external species bin assumption")?;
            text_present(
                &bin.nonreacting_source,
                "external species nonreacting premise",
            )?;
            if !seen.insert(&bin.id) {
                return Err(unresolved(format!(
                    "duplicate film or external species identifier {:?}",
                    bin.id
                )));
            }
            let face = bin.intake_face.ok_or_else(|| {
                unresolved(format!(
                    "external species {:?} has no declared intake face",
                    bin.id
                ))
            })?;
            let (profile_masses_kg, maximum_concentration_kg_m3) =
                validate_selection(&bin.selection, &bin.diffusion, &geometry)?;
            if sum_masses(&profile_masses_kg)? != Rational::ZERO {
                return Err(unresolved(
                    "a source-only external species must have exactly zero initial film mass",
                ));
            }
            let (intake, opposite) = match face {
                Face::Top => (&bin.selection.top, &bin.selection.substrate),
                Face::Substrate => (&bin.selection.substrate, &bin.selection.top),
            };
            if intake.initial_mass_kg() <= Rational::ZERO
                || opposite.initial_mass_kg() != Rational::ZERO
            {
                return Err(unresolved(
                    "a source-only external bin needs a positive finite reservoir charge at its declared intake face and no initial charge at the other face",
                ));
            }
            species.push(FilmSpecies {
                id: bin.id.clone(),
                profile_masses_kg,
                diffusion: bin.diffusion.clone(),
                selection: bin.selection.clone(),
                origin: MobileOrigin::External { face },
                bin_assumption: bin.bin_assumption.clone(),
                nonreacting_source: bin.nonreacting_source.clone(),
                external_source_only: true,
                maximum_concentration_kg_m3,
            });
        }
        species.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(Self {
            inventory: inventory.clone(),
            geometry,
            species,
            selections,
            external,
        })
    }

    /// Change one face's sourced transport declarations for continuation of a
    /// live history. Original profiles, inventory constraints, diffusion,
    /// stability, geometry and source provenance remain intact. The history
    /// separately retires the old receiver masses and introduces the new
    /// declared charge; this method neither reconstructs nor resets the film.
    pub(crate) fn with_face_boundaries(
        &self,
        face: Face,
        boundaries: &BTreeMap<String, FilmBoundary>,
    ) -> Result<Self> {
        let expected: BTreeSet<&str> = self.species.iter().map(|bin| bin.id()).collect();
        let supplied: BTreeSet<&str> = boundaries.keys().map(String::as_str).collect();
        if expected != supplied {
            return Err(unresolved(
                "a boundary change must cover exactly every existing film species, including external source-only bins",
            ));
        }
        let mut next = self.clone();
        for species in &mut next.species {
            let boundary = &boundaries[species.id()];
            boundary.validate()?;
            // A passive fixed-coefficient phase cannot exceed the maximum of
            // its previous concentration envelope and the fresh reservoir's
            // film-equivalent concentration. Keep that exact envelope across
            // phases instead of treating floating evolved profiles as exact
            // initial physical measurements or forgetting a prior exposure.
            let maximum = species
                .maximum_concentration_kg_m3
                .max(boundary.initial_film_equivalent_concentration_kg_m3()?);
            species.diffusion.validate_query_exact(
                self.geometry.temperature_k(),
                RationalInterval::new(Rational::ZERO, maximum)?,
                self.geometry.state(),
            )?;
            species.maximum_concentration_kg_m3 = maximum;
            set_face_boundary(&mut species.selection, face, boundary.clone());
        }
        // Keep all three views of a source declaration synchronized. Calling
        // from_inventory here would incorrectly reapply t=0 source-only and
        // inventory-support rules to an already evolved physical film.
        for (id, selection) in &mut next.selections {
            set_face_boundary(selection, face, boundaries[id].clone());
        }
        for external in &mut next.external {
            set_face_boundary(
                &mut external.selection,
                face,
                boundaries[&external.id].clone(),
            );
        }
        Ok(next)
    }

    /// Retain all compartments while imposing a new uniform temperature and
    /// declared interface coefficients. The existing constant-D and positive
    /// Gamma premises must cover the new T/c region; no D(T), thermal geometry,
    /// or material-state change is inferred. Original profiles stay provenance.
    pub(crate) fn with_retained_conditions(
        &self,
        temperature_k: Rational,
        conditions: &BTreeMap<String, [RetainedBoundaryConditions; 2]>,
    ) -> Result<Self> {
        self.with_phase_conditions(temperature_k, conditions, None)
    }

    pub(crate) fn with_transport_conditions(
        &self,
        temperature_k: Rational,
        conditions: &BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        transport: &BTreeMap<String, TransportPhase>,
    ) -> Result<Self> {
        self.with_phase_conditions(temperature_k, conditions, Some(transport))
    }

    fn with_phase_conditions(
        &self,
        temperature_k: Rational,
        conditions: &BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        transport: Option<&BTreeMap<String, TransportPhase>>,
    ) -> Result<Self> {
        if temperature_k <= Rational::ZERO {
            return Err(domain(
                "imposed film temperature must be positive kelvin",
                "Declare a positive uniform temperature inside every species' existing constant-diffusion domain.",
            ));
        }
        let expected: BTreeSet<&str> = self.species.iter().map(|bin| bin.id()).collect();
        let supplied: BTreeSet<&str> = conditions.keys().map(String::as_str).collect();
        if expected != supplied {
            return Err(unresolved(
                "a retained conditions change must cover exactly every existing film species and both of its faces",
            ));
        }
        if transport.is_some_and(|phases| {
            phases.keys().map(String::as_str).collect::<BTreeSet<_>>() != expected
        }) {
            return Err(unresolved(
                "a transport phase must supply exactly every existing species, including external source-only bins",
            ));
        }
        let mut next = self.clone();
        let mut resolved = BTreeMap::new();
        for species in &mut next.species {
            if let Some(transport) = transport {
                let phase = &transport[species.id()];
                species.diffusion = phase.diffusion.clone();
                phase.apply(&mut species.selection);
            }
            let requested = &conditions[species.id()];
            let previous = [&species.selection.substrate, &species.selection.top];
            let boundaries = [
                requested[0].resolve(previous[0])?,
                requested[1].resolve(previous[1])?,
            ];
            let prior_maximum = species.maximum_concentration_kg_m3;
            let mut maximum = prior_maximum;
            for (old, new) in previous.into_iter().zip(&boundaries) {
                if let (
                    FilmBoundary::Partition {
                        partition: old_partition,
                        ..
                    },
                    FilmBoundary::Partition {
                        partition: new_partition,
                        ..
                    },
                ) = (old, new)
                {
                    // At unchanged volume, retained receiver concentration on
                    // the new film basis is bounded by old_max * K_old/K_new.
                    // Use the same prior envelope independently for each face,
                    // not a product of unrelated face ratios. No floating live
                    // amount is recast as an exact physical concentration.
                    let ratio = old_partition
                        .selected()
                        .checked_div(new_partition.selected())?;
                    maximum = maximum.max(prior_maximum.checked_mul(ratio)?);
                }
            }
            species.diffusion.validate_query_exact(
                temperature_k,
                RationalInterval::new(Rational::ZERO, maximum)?,
                self.geometry.state(),
            )?;
            species.maximum_concentration_kg_m3 = maximum;
            species.selection.substrate = boundaries[0].clone();
            species.selection.top = boundaries[1].clone();
            resolved.insert(species.id().to_owned(), boundaries);
        }
        for (id, selection) in &mut next.selections {
            if let Some(transport) = transport {
                transport[id].apply(selection);
            }
            selection.substrate = resolved[id][0].clone();
            selection.top = resolved[id][1].clone();
        }
        for external in &mut next.external {
            if let Some(transport) = transport {
                let phase = &transport[&external.id];
                external.diffusion = phase.diffusion.clone();
                phase.apply(&mut external.selection);
            }
            external.selection.substrate = resolved[&external.id][0].clone();
            external.selection.top = resolved[&external.id][1].clone();
        }
        next.geometry.temperature_k = temperature_k;
        Ok(next)
    }

    pub fn inventory(&self) -> &MobileSpeciesInventory {
        &self.inventory
    }
    pub fn geometry(&self) -> &FilmGeometry {
        &self.geometry
    }
    pub fn species(&self) -> &[FilmSpecies] {
        &self.species
    }
    pub fn selections(&self) -> &BTreeMap<String, FilmSelection> {
        &self.selections
    }
    pub fn external(&self) -> &[ExternalFilmBin] {
        &self.external
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

fn set_face_boundary(selection: &mut FilmSelection, face: Face, boundary: FilmBoundary) {
    match face {
        Face::Substrate => selection.substrate = boundary,
        Face::Top => selection.top = boundary,
    }
}

fn sum_masses(masses: &[Rational]) -> Result<Rational> {
    masses
        .iter()
        .try_fold(Rational::ZERO, |total, mass| total.checked_add(*mass))
}

fn validate_selection(
    selection: &FilmSelection,
    diffusion: &ConstantDiffusion,
    geometry: &FilmGeometry,
) -> Result<(Vec<Rational>, Rational)> {
    text_present(&selection.source, "film realization source")?;
    validate_transport_values(diffusion, selection.diffusivity_m2_s, &selection.gamma)?;
    selection.substrate.validate()?;
    selection.top.validate()?;
    let profile = selection.profile.resolve(geometry.cells())?;
    let mut maximum = Rational::ZERO;
    for mass in &profile {
        maximum = maximum.max(mass.checked_div(geometry.cell_volume_m3())?);
    }
    for boundary in [&selection.substrate, &selection.top] {
        maximum = maximum.max(boundary.initial_film_equivalent_concentration_kg_m3()?);
    }
    diffusion.validate_query_exact(
        geometry.temperature_k(),
        RationalInterval::new(Rational::ZERO, maximum)?,
        geometry.state(),
    )?;
    Ok((profile, maximum))
}

fn validate_transport_values(
    diffusion: &ConstantDiffusion,
    diffusivity_m2_s: Rational,
    gamma: &QuantityInput,
) -> Result<()> {
    if diffusivity_m2_s < Rational::ZERO || !diffusion.d_m2_s().bounds().contains(diffusivity_m2_s)
    {
        return Err(unresolved(
            "the explicit mutual-D selection lies outside the species' original support",
        ));
    }
    if gamma.kind() == InputKind::Command {
        return Err(unresolved(
            "a commanded thermodynamic factor does not establish a sourced non-spinodal region",
        ));
    }
    if gamma.bounds().lo() <= Rational::ZERO {
        return Err(Refusal::new(
            RefusalCode::SpinodalUnregularized,
            "the thermodynamic-factor support does not establish Gamma > 0 throughout the declared T/c/state region",
            "Supply a sourced strictly positive thermodynamic-factor support over the complete trajectory domain. Uphill transport requires an admitted square-gradient chemical-potential model; ordinary Fick evolution cannot clip, negate or ignore the unstable support.",
        ));
    }
    Ok(())
}
