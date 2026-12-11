//! Exact moment bounds over an explicitly declared finite joint mass/functionality support.
//!
//! This is a bounded subset of the BD-562 ambiguity problem. Number fractions are
//! unknown; the support is supplied, sourced and retained. A continuous support is
//! never discretised, and separate mass/functionality marginals are never paired
//! implicitly. The finite-support premise is part of the content identity.

mod identity;
mod linear;

use crate::{Code, Refusal};
use fchem_elements::codec::{Id, IdKind};
use fchem_elements::{Rational, RationalInterval};

type Result<T> = std::result::Result<T, Refusal>;

/// Maximum number of distinct joint population points in this exact solver.
pub const MAX_AMBIGUITY_POPULATIONS: usize = 8;
/// Maximum total number of sourced constraint and exclusion records.
pub const MAX_AMBIGUITY_RECORDS: usize = 12;
/// Maximum complete active-set enumeration; exceeding it returns no partial set.
pub const MAX_AMBIGUITY_ACTIVE_SETS: usize = 50_000;
const MAX_TEXT_BYTES: usize = 4096;

fn invalid(reason: impl Into<String>, repair: impl Into<String>) -> Refusal {
    Refusal {
        code: Code::MwdInvalid,
        reason: reason.into(),
        next_actions: vec![repair.into()],
    }
}

fn text(value: impl Into<String>, field: &str) -> Result<String> {
    let value = value.into();
    if value.trim().is_empty() || value.len() > MAX_TEXT_BYTES {
        return Err(invalid(
            format!("{field} must be nonblank and at most {MAX_TEXT_BYTES} bytes"),
            "Supply the source or explicit assumption for this finite-support model.",
        ));
    }
    Ok(value)
}

/// One possible population: a joint molar mass in g/mol and integer functionality.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PopulationPoint {
    molar_mass_g_mol: Rational,
    functionality: u32,
}

impl PopulationPoint {
    pub fn new(molar_mass_g_mol: Rational, functionality: u32) -> Result<Self> {
        if molar_mass_g_mol <= Rational::ZERO || functionality > 64 {
            return Err(invalid(
                "a finite-support population needs positive molar mass and functionality in 0..=64",
                "Supply a positive molar mass in g/mol and the declared integer reactive functionality.",
            ));
        }
        Ok(Self {
            molar_mass_g_mol,
            functionality,
        })
    }

    pub const fn molar_mass_g_mol(self) -> Rational {
        self.molar_mass_g_mol
    }

    pub const fn functionality(self) -> u32 {
        self.functionality
    }
}

/// One declared architecture shared by this finite-support model.
/// Star arms are structural metadata, not an inferred reactive functionality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmbiguityArchitecture {
    Linear,
    Branched,
    Star { arms: u32 },
    NetworkPrecursor,
}

/// An explicit finite joint support, with its source and finite-support premise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiniteMwdSupport {
    points: Vec<PopulationPoint>,
    architecture: AmbiguityArchitecture,
    source: String,
    premise: String,
}

impl FiniteMwdSupport {
    pub fn new(
        mut points: Vec<PopulationPoint>,
        architecture: AmbiguityArchitecture,
        source: impl Into<String>,
        premise: impl Into<String>,
    ) -> Result<Self> {
        if points.is_empty() || points.len() > MAX_AMBIGUITY_POPULATIONS {
            return Err(invalid(
                format!("finite support must contain 1..={MAX_AMBIGUITY_POPULATIONS} joint points"),
                "Supply a justified finite joint support within the solver budget; do not silently discretise a continuous support.",
            ));
        }
        if matches!(architecture, AmbiguityArchitecture::Star { arms } if arms < 3) {
            return Err(invalid(
                "a star architecture needs at least three declared arms",
                "Supply the sourced architecture and arm count.",
            ));
        }
        points.sort_unstable();
        if points.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid(
                "finite support repeats a joint mass/functionality population",
                "List each joint population once; unknown number fractions are solved over those unique points.",
            ));
        }
        Ok(Self {
            points,
            architecture,
            source: text(source, "finite-support source")?,
            premise: text(premise, "finite-support premise")?,
        })
    }

    pub fn points(&self) -> &[PopulationPoint] {
        &self.points
    }

    pub const fn architecture(&self) -> AmbiguityArchitecture {
        self.architecture
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn premise(&self) -> &str {
        &self.premise
    }
}

/// A moment of the same joint number-fraction distribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MwdMoment {
    /// E[M], in g/mol.
    Mn,
    /// E[M²]/E[M], in g/mol.
    Mw,
    /// E[M³]/E[M²], in g/mol.
    Mz,
    /// E[f].
    NumberFunctionality,
    /// E[f²]/E[f]; undefined if a feasible member has E[f] = 0.
    GroupFunctionality,
}

impl MwdMoment {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mn => "Mn",
            Self::Mw => "Mw",
            Self::Mz => "Mz",
            Self::NumberFunctionality => "f_n",
            Self::GroupFunctionality => "f_w",
        }
    }

    fn coefficients(self, support: &FiniteMwdSupport) -> Result<(Vec<Rational>, Vec<Rational>)> {
        let mut numerator = Vec::with_capacity(support.points.len());
        let mut denominator = Vec::with_capacity(support.points.len());
        for point in &support.points {
            let mass = point.molar_mass_g_mol;
            let functionality = Rational::integer(i128::from(point.functionality));
            let (n, d) = match self {
                Self::Mn => (mass, Rational::ONE),
                Self::Mw => (mass.checked_mul(mass)?, mass),
                Self::Mz => {
                    let square = mass.checked_mul(mass)?;
                    (square.checked_mul(mass)?, square)
                }
                Self::NumberFunctionality => (functionality, Rational::ONE),
                Self::GroupFunctionality => {
                    (functionality.checked_mul(functionality)?, functionality)
                }
            };
            numerator.push(n);
            denominator.push(d);
        }
        Ok((numerator, denominator))
    }
}

/// One sourced exact interval measurement or declared constraint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MomentConstraint {
    moment: MwdMoment,
    bounds: RationalInterval,
    source: String,
}

impl MomentConstraint {
    pub fn new(
        moment: MwdMoment,
        bounds: RationalInterval,
        source: impl Into<String>,
    ) -> Result<Self> {
        let valid = match moment {
            MwdMoment::Mn | MwdMoment::Mw | MwdMoment::Mz => bounds.lo() > Rational::ZERO,
            MwdMoment::NumberFunctionality => bounds.lo() >= Rational::ZERO,
            MwdMoment::GroupFunctionality => bounds.lo() >= Rational::ONE,
        };
        if !valid {
            return Err(invalid(
                format!("{} interval is outside its moment domain", moment.name()),
                "Supply positive molar-mass bounds, nonnegative number functionality, or group functionality at least one.",
            ));
        }
        Ok(Self {
            moment,
            bounds,
            source: text(source, "moment source")?,
        })
    }

    pub const fn moment(&self) -> MwdMoment {
        self.moment
    }

    pub const fn bounds(&self) -> RationalInterval {
        self.bounds
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    fn key(&self) -> (MwdMoment, Rational, Rational, &str) {
        (self.moment, self.bounds.lo(), self.bounds.hi(), &self.source)
    }
}

/// A sourced zero-number-fraction constraint; the original support is retained.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopulationExclusion {
    population: PopulationPoint,
    source: String,
}

impl PopulationExclusion {
    pub fn new(population: PopulationPoint, source: impl Into<String>) -> Result<Self> {
        Ok(Self {
            population,
            source: text(source, "population exclusion source")?,
        })
    }

    pub const fn population(&self) -> PopulationPoint {
        self.population
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}

/// Content identity kind for the versioned finite-support ambiguity model.
#[derive(Debug)]
pub enum MwdAmbiguityKind {}

impl IdKind for MwdAmbiguityKind {
    const KIND: &'static str = "mwd-ambiguity";
}

pub type MwdAmbiguityId = Id<MwdAmbiguityKind>;

/// A nonempty finite-support probability polytope, never a selected distribution.
/// Construction completes exact vertex enumeration or refuses without a result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MwdAmbiguitySet {
    support: FiniteMwdSupport,
    constraints: Vec<MomentConstraint>,
    exclusions: Vec<PopulationExclusion>,
    vertices: Vec<Vec<Rational>>,
    active_sets_checked: usize,
}

/// Exact extrema of a linear or positive-denominator linear-fractional moment.
/// Exactness is conditional on the declared finite support and input intervals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactMomentBounds {
    pub set_id: MwdAmbiguityId,
    pub moment: MwdMoment,
    pub bounds: RationalInterval,
    pub denominator_lower_bound: Rational,
    pub vertex_count: usize,
    pub active_sets_checked: usize,
}

impl ExactMomentBounds {
    pub const METHOD: &'static str = "complete-exact-finite-support-vertices";
}

impl MwdAmbiguitySet {
    pub fn new(support: FiniteMwdSupport, constraints: Vec<MomentConstraint>) -> Result<Self> {
        Self::from_parts(support, constraints, Vec::new())
    }

    /// Construct one final declared model atomically, including sourced exclusions.
    /// This avoids requiring an intermediate model with an undefined group moment.
    pub fn from_declarations(
        support: FiniteMwdSupport,
        constraints: Vec<MomentConstraint>,
        exclusions: Vec<PopulationExclusion>,
    ) -> Result<Self> {
        Self::from_parts(support, constraints, exclusions)
    }

    fn from_parts(
        support: FiniteMwdSupport,
        mut constraints: Vec<MomentConstraint>,
        mut exclusions: Vec<PopulationExclusion>,
    ) -> Result<Self> {
        if constraints.len().saturating_add(exclusions.len()) > MAX_AMBIGUITY_RECORDS {
            return Err(invalid(
                format!("finite-support ambiguity exceeds {MAX_AMBIGUITY_RECORDS} sourced records"),
                "Supply a bounded set of moment and exclusion records; no record is silently dropped.",
            ));
        }
        constraints.sort_by(|a, b| a.key().cmp(&b.key()));
        constraints.dedup();
        exclusions.sort_by(|a, b| {
            (a.population, &a.source).cmp(&(b.population, &b.source))
        });
        exclusions.dedup();
        if exclusions
            .iter()
            .any(|item| support.points.binary_search(&item.population).is_err())
        {
            return Err(invalid(
                "an excluded population is absent from the declared finite support",
                "Name a joint population already present in the original support.",
            ));
        }
        let (vertices, active_sets_checked) =
            linear::vertices(&support, &constraints, &exclusions)?;
        let set = Self {
            support,
            constraints,
            exclusions,
            vertices,
            active_sets_checked,
        };
        if set
            .constraints
            .iter()
            .any(|item| item.moment == MwdMoment::GroupFunctionality)
        {
            // Cross multiplication alone would accept 0/0 at an all-inert member.
            // Refuse that domain instead of deleting a member from the closed set.
            set.moment_bounds(MwdMoment::GroupFunctionality)?;
        }
        Ok(set)
    }

    pub fn id(&self) -> MwdAmbiguityId {
        Id::of(self)
    }

    pub fn support(&self) -> &FiniteMwdSupport {
        &self.support
    }

    pub fn constraints(&self) -> &[MomentConstraint] {
        &self.constraints
    }

    pub fn exclusions(&self) -> &[PopulationExclusion] {
        &self.exclusions
    }

    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    pub const fn active_sets_checked(&self) -> usize {
        self.active_sets_checked
    }

    /// Intersect with one sourced measurement, retaining the original model.
    pub fn with_constraint(&self, constraint: MomentConstraint) -> Result<Self> {
        let mut constraints = self.constraints.clone();
        constraints.push(constraint);
        Self::from_parts(self.support.clone(), constraints, self.exclusions.clone())
    }

    /// Intersect with a sourced zero-fraction constraint on an existing population.
    pub fn without_population(
        &self,
        population: PopulationPoint,
        source: impl Into<String>,
    ) -> Result<Self> {
        let mut exclusions = self.exclusions.clone();
        exclusions.push(PopulationExclusion::new(population, source)?);
        Self::from_parts(self.support.clone(), self.constraints.clone(), exclusions)
    }

    /// Test a supplied number-fraction vector in canonical support order.
    /// Fractions are never normalised or repaired.
    pub fn contains(&self, number_fractions: &[Rational]) -> Result<bool> {
        if number_fractions.len() != self.support.points.len()
            || number_fractions.iter().any(|p| *p < Rational::ZERO)
        {
            return Ok(false);
        }
        let total = number_fractions.iter().try_fold(Rational::ZERO, |sum, p| {
            sum.checked_add(*p)
        })?;
        if total != Rational::ONE {
            return Ok(false);
        }
        for exclusion in &self.exclusions {
            if let Ok(index) = self.support.points.binary_search(&exclusion.population) {
                if !number_fractions[index].is_zero() {
                    return Ok(false);
                }
            }
        }
        for constraint in &self.constraints {
            let (numerator, denominator) = constraint.moment.coefficients(&self.support)?;
            let d = linear::dot(&denominator, number_fractions)?;
            if d <= Rational::ZERO {
                return Ok(false);
            }
            let value = linear::dot(&numerator, number_fractions)?.checked_div(d)?;
            if !constraint.bounds.contains(value) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Bound one supported moment over every member of the declared polytope.
    /// Nonlinear observables must not use these vertices as an extrema shortcut.
    pub fn moment_bounds(&self, moment: MwdMoment) -> Result<ExactMomentBounds> {
        let (numerator, denominator) = moment.coefficients(&self.support)?;
        let mut extrema: Option<(Rational, Rational, Rational)> = None;
        for vertex in &self.vertices {
            let d = linear::dot(&denominator, vertex)?;
            if d <= Rational::ZERO {
                return Err(invalid(
                    format!("{} has a zero-denominator member in the ambiguity set", moment.name()),
                    "Supply a sourced strictly positive lower bound on number-average functionality before querying group moments.",
                ));
            }
            let value = linear::dot(&numerator, vertex)?.checked_div(d)?;
            extrema = Some(match extrema {
                None => (value, value, d),
                Some((lo, hi, d_min)) => (lo.min(value), hi.max(value), d_min.min(d)),
            });
        }
        let (lo, hi, denominator_lower_bound) = extrema.ok_or_else(|| {
            invalid(
                "an ambiguity set has no feasible extreme point",
                "Supply mutually consistent finite-support constraints.",
            )
        })?;
        Ok(ExactMomentBounds {
            set_id: self.id(),
            moment,
            bounds: RationalInterval::new(lo, hi)?,
            denominator_lower_bound,
            vertex_count: self.vertex_count(),
            active_sets_checked: self.active_sets_checked,
        })
    }
}
