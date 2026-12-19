//! What a batch became, beside the recipe that commanded it (§31.8; ADR-090; INV-DATA-90, tested by G-DATA-90).
//!
//! A [`RealizedComposition`] names its commanded recipe by [`FormulationId`] and is never part of that identity. Each
//! stream's mass is an exact polynomial in the batch's uncertain quantities, and every quantity lives on one
//! [`JointSupport`]. The stream masses add up to the dispensed mass as polynomials, so every realization conserves
//! mass and closes its fractions exactly.
//!
//! A nominal point, a feasible set and a probability law are different answers. Fraction bounds come from the feasible
//! set and are for display: two of them need not occur in the same batch. A [`JointLaw`] needs a sample or a
//! covariance with its source. [`crate::basis::weighed`] holds the sharper single-balance analysis of a feed.
//!
//! Nothing here is measured or admitted. Exact arithmetic on declared bounds is conditional on those bounds.

mod compile;
mod expression;
mod law;
mod replay;
mod solve;
mod support;

pub use expression::{Boxes, Expression, MAX_DEGREE, MAX_TERMS, Values, Var};
pub use law::{Covariance, JointLaw, JointSample, LawReceipt, MAX_DRAWS};
pub use replay::{MAX_REPLAY_BYTES, RealizedCompositionRef, RealizedKind};
pub use solve::{DEFAULT_CELLS, MAX_CELLS};
pub use support::{
    JointSupport, LinearConstraint, MAX_CONSTRAINTS, MAX_VARIABLES, RealizationPoint, Relation,
};

use crate::basis::FEED;
use crate::units::InputKind;
use crate::{
    BasisDecl, EnclosureStatus, FormulationCode, FormulationId, FormulationRefusal,
    FormulationResult, FormulationSpec, QuantityInput, Rational, RationalInterval,
};
use fchem_elements::RefusalCode;
use solve::{Fraction, lower_bound};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_STREAMS: usize = 128;
pub const MAX_BASES: usize = 16;

fn invalid(reason: impl Into<String>, repair: &str) -> FormulationRefusal {
    FormulationRefusal::new(FormulationCode::CompositionEnclosure, reason, repair)
}

fn unclosed(reason: impl Into<String>, repair: &str) -> FormulationRefusal {
    FormulationRefusal::core(RefusalCode::CompositionUnclosed, reason, repair)
}

fn require_text(text: &str, what: &str) -> FormulationResult<()> {
    if text.trim() != text
        || text.is_empty()
        || text.len() > 4096
        || text.chars().any(char::is_control)
    {
        return Err(invalid(
            format!("the {what} {text:?} is blank, padded, too long or has control characters"),
            "Use trimmed text of at most 4096 bytes.",
        ));
    }
    Ok(())
}

/// One dispensed slot: the exact command beside its weighing. Neither overwrites the other. The corrected mass is
/// `scale * indicated + offset`, with the scale and offset shared by every slot on the same balance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeighedMass {
    pub programmed_g: Rational,
    /// Indicated net grams and the weighing record they come from.
    pub measured_g: QuantityInput,
    /// The calibration record of the balance.
    pub balance: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    InArticle,
    Escaped,
}

/// Where part of the dispensed mass ended up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    pub mass_g: Expression,
    pub fate: Fate,
}

/// Whether a basis is a ratio of affine masses on its support. Only the affine class allows linear programming;
/// everything else needs a nonlinear enclosure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpressionClassCertificate {
    AffineOverPositiveAffine,
    GeneralNonlinear,
}

impl ExpressionClassCertificate {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AffineOverPositiveAffine => "AffineOverPositiveAffine",
            Self::GeneralNonlinear => "GeneralNonlinear",
        }
    }
}

/// A lower bound, in grams, that the denominator never goes below on the support. It is always positive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PositiveLowerBoundProof(Rational);

impl PositiveLowerBoundProof {
    pub const fn minimum_g(self) -> Rational {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeMethod {
    /// The exact range of an affine fraction over the box, found at its corners.
    BoxCorners,
    /// The exact range of an affine fraction over the box and the constraints.
    LinearProgram,
    /// Bounds on every cell, after splitting the support into at most this many cells per end. It stops early, often
    /// at one cell, when a supported point already reaches the bound.
    Subdivision { cells: u32 },
    /// The quotient of two interval bounds.
    IntervalQuotient,
}

impl RangeMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BoxCorners => "box-corners",
            Self::LinearProgram => "linear-program",
            Self::Subdivision { .. } => "subdivision",
            Self::IntervalQuotient => "interval-quotient",
        }
    }

    /// Cells per end of the range. Every other method treats the support as one cell.
    pub const fn cells(self) -> u32 {
        match self {
            Self::Subdivision { cells } => cells,
            _ => 1,
        }
    }
}

/// A method a caller can ask for by name with [`RealizedComposition::enclose_with`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Solver {
    /// Only for a fraction certified [`ExpressionClassCertificate::AffineOverPositiveAffine`].
    LinearProgram,
    /// For any fraction. Powers of two use every cell they allow.
    Subdivision { cells: u32 },
}

/// Bounds on one fraction over the joint support, for display. `Exact` means both ends occur in a realization that
/// meets every constraint. Otherwise the true range lies between `attained` and `bounds`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnclosureReceipt {
    method: RangeMethod,
    bounds: RationalInterval,
    attained: RationalInterval,
    residual_gap: Rational,
}

impl EnclosureReceipt {
    pub const fn method(&self) -> RangeMethod {
        self.method
    }
    pub const fn bounds(&self) -> RationalInterval {
        self.bounds
    }
    pub const fn attained(&self) -> RationalInterval {
        self.attained
    }
    /// The larger distance between an end of `bounds` and the matching end of `attained`.
    pub const fn residual_gap(&self) -> Rational {
        self.residual_gap
    }
    pub const fn status(&self) -> EnclosureStatus {
        if self.residual_gap.is_zero() {
            EnclosureStatus::Exact
        } else {
            EnclosureStatus::Conservative
        }
    }
}

/// `w_i = m_i / sum(m_j)` over the streams of one basis, every mass read from the same realization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizationMap {
    class: ExpressionClassCertificate,
    denom_lower_bound: PositiveLowerBoundProof,
    enclosures: BTreeMap<String, EnclosureReceipt>,
}

impl NormalizationMap {
    pub const fn class(&self) -> ExpressionClassCertificate {
        self.class
    }
    pub const fn denom_lower_bound(&self) -> PositiveLowerBoundProof {
        self.denom_lower_bound
    }
    /// One receipt per stream of the basis.
    pub const fn enclosures(&self) -> &BTreeMap<String, EnclosureReceipt> {
        &self.enclosures
    }

    fn new(
        name: &str,
        members: &BTreeSet<String>,
        streams: &BTreeMap<String, Stream>,
        support: &JointSupport,
    ) -> FormulationResult<Self> {
        if members.is_empty() {
            return Err(invalid(
                format!("basis {name:?} has no streams"),
                "Name the streams whose masses add up to the basis.",
            ));
        }
        let (masses, total) = basis_masses(name, members, streams, support)?;
        let minimum = lower_bound(&total, support)?;
        if minimum <= Rational::ZERO {
            return Err(invalid(
                format!(
                    "the total of basis {name:?} is not proved positive; its bound is {minimum} g"
                ),
                "Tighten the bounds so the basis keeps a strictly positive mass throughout.",
            ));
        }
        let class = if total.is_affine() && masses.values().all(Expression::is_affine) {
            ExpressionClassCertificate::AffineOverPositiveAffine
        } else {
            ExpressionClassCertificate::GeneralNonlinear
        };
        let enclosures = masses
            .iter()
            .map(|(member, mass)| {
                let fraction = Fraction::new(mass, &total, minimum, support)?;
                Ok((member.clone(), fraction.enclose()?))
            })
            .collect::<FormulationResult<_>>()?;
        Ok(Self {
            class,
            denom_lower_bound: PositiveLowerBoundProof(minimum),
            enclosures,
        })
    }
}

/// Each member's mass and the basis total, with fixed variables replaced by their values.
fn basis_masses(
    name: &str,
    members: &BTreeSet<String>,
    streams: &BTreeMap<String, Stream>,
    support: &JointSupport,
) -> FormulationResult<(BTreeMap<String, Expression>, Expression)> {
    let mut masses = BTreeMap::new();
    let mut total = Expression::default();
    for member in members {
        let stream = streams.get(member).ok_or_else(|| {
            invalid(
                format!("basis {name:?} names an unknown stream {member:?}"),
                "Use the names of declared streams.",
            )
        })?;
        let mass = stream.mass_g.fixed(support.boxes())?;
        total = total.checked_add(&mass)?;
        masses.insert(member.clone(), mass);
    }
    Ok((masses, total))
}

/// Everything declared about one batch. [`RealizedComposition::bind`] checks it and derives the bases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RealizedInputs {
    /// Total of the programmed feed, in grams.
    pub batch_mass_g: Rational,
    /// Weighed slots. A slot left out keeps its programmed mass.
    pub weighed: BTreeMap<String, WeighedMass>,
    pub streams: BTreeMap<String, Stream>,
    pub support: JointSupport,
    pub law: Option<LawReceipt>,
    pub nominal: Option<RealizationPoint>,
    /// The streams each basis adds up.
    pub bases: BTreeMap<String, BTreeSet<String>>,
}

/// One realization: every mass and every fraction at the same values of the variables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Realization {
    pub mass_g: BTreeMap<String, Rational>,
    /// Basis name, then stream name.
    pub fractions: BTreeMap<String, BTreeMap<String, Rational>>,
}

/// The achieved composition of one batch, as one joint object (§31.8, ADR-090, INV-DATA-90).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RealizedComposition {
    commanded: FormulationId,
    /// As declared, except that a law receipt moves into `law` once it is checked.
    inputs: RealizedInputs,
    law: Option<JointLaw>,
    bases: BTreeMap<String, NormalizationMap>,
}

/// Programmed grams per slot. A recipe written in grams fixes its own total.
fn programmed(
    recipe: &FormulationSpec,
    total: Rational,
) -> FormulationResult<BTreeMap<String, Rational>> {
    if total <= Rational::ZERO
        || matches!(recipe.entry_basis(), BasisDecl::MassGrams)
            && recipe.basis_total(FEED) != Some(total)
    {
        return Err(invalid(
            format!("a programmed batch of {total} g does not match the recipe"),
            "Use the recipe's own total if it is written in grams, or a positive batch mass.",
        ));
    }
    let feed = recipe.basis(FEED).ok_or_else(|| {
        invalid(
            "the recipe has no feed basis",
            "Compile the complete recipe.",
        )
    })?;
    feed.fractions()
        .iter()
        .map(|(slot, fraction)| Ok((slot.clone(), fraction.checked_mul(total)?)))
        .collect()
}

impl RealizedComposition {
    /// Check one batch against its recipe. Refuses `FCHEM-ID-COMPOSITION-UNCLOSED` when the streams do not add up to
    /// the dispensed mass for every value of the variables, and `FCHEM-DATA-COMPOSITION-ENCLOSURE` when a mass can be
    /// negative, a basis total is not proved positive, or a point or law does not fit the support.
    pub fn bind(recipe: &FormulationSpec, mut inputs: RealizedInputs) -> FormulationResult<Self> {
        if inputs.streams.len() > MAX_STREAMS || inputs.bases.len() > MAX_BASES {
            return Err(invalid(
                format!("a batch is limited to {MAX_STREAMS} streams and {MAX_BASES} bases"),
                "Combine streams that no basis or limit tells apart.",
            ));
        }
        let boxes = inputs.support.boxes();
        let mut balance = dispensed(recipe, &inputs)?;
        for (name, stream) in &inputs.streams {
            require_text(name, "stream name")?;
            let floor = lower_bound(&stream.mass_g.fixed(boxes)?, &inputs.support)?;
            if floor.is_negative() {
                return Err(invalid(
                    format!("the mass of stream {name:?} can reach {floor} g"),
                    "Tighten the bounds so no stream can have a negative mass.",
                ));
            }
            balance = balance.checked_sub(&stream.mass_g)?;
        }
        let balance = balance.fixed(boxes)?;
        if !balance.is_zero() {
            let gap = balance.evaluate(inputs.support.witness())?;
            return Err(unclosed(
                format!(
                    "the streams do not add up to the dispensed mass; at the witness {gap} g is unaccounted for"
                ),
                "Give every dispensed gram a stream, including gas that escapes, and count none twice.",
            ));
        }
        let mut bases = BTreeMap::new();
        for (name, members) in &inputs.bases {
            require_text(name, "basis name")?;
            let map = NormalizationMap::new(name, members, &inputs.streams, &inputs.support)?;
            bases.insert(name.clone(), map);
        }
        if let Some(point) = &inputs.nominal {
            require_text(&point.label, "nominal label")?;
            if !inputs.support.contains(&point.values)? {
                return Err(invalid(
                    format!("nominal {:?} lies outside the joint support", point.label),
                    "Give one supported value per variable.",
                ));
            }
        }
        let law = inputs
            .law
            .take()
            .map(|receipt| JointLaw::new(&inputs.support, receipt))
            .transpose()?;
        let realized = Self {
            commanded: recipe.id(),
            inputs,
            law,
            bases,
        };
        if realized.to_bytes().len() > MAX_REPLAY_BYTES {
            return Err(invalid(
                format!(
                    "this batch's record would exceed the {MAX_REPLAY_BYTES} bytes that can be read back"
                ),
                "Keep fewer draws, or only the variables the streams and the law use.",
            ));
        }
        Ok(realized)
    }

    /// Always refuses. Bounds on single fractions do not say which values occur together, so no batch can be rebuilt from
    /// them, and shares drawn from them one by one do not add up to 1.
    pub fn from_marginals(
        basis: &str,
        marginals: &BTreeMap<String, RationalInterval>,
    ) -> FormulationResult<Self> {
        let ends = marginals
            .values()
            .try_fold(RationalInterval::point(Rational::ZERO), |sum, share| {
                sum.checked_add(*share)
            });
        let spread = ends.map_or_else(
            |_| "an unknown total".to_owned(),
            |sum| format!("a total anywhere in {sum}"),
        );
        Err(FormulationRefusal::core(
            RefusalCode::MarginalComposition,
            format!(
                "separate bounds on the shares of basis {basis:?} allow {spread}, not exactly 1"
            ),
            "Bind the streams to one joint support and read every share from the same realization.",
        ))
    }

    /// Bounds on one stream's share of a basis by a chosen method. A linear program is refused for a fraction that is
    /// not certified affine: checking the corners of a curved fraction would miss an interior maximum.
    pub fn enclose_with(
        &self,
        basis: &str,
        stream: &str,
        solver: Solver,
    ) -> FormulationResult<EnclosureReceipt> {
        let unknown = || {
            invalid(
                format!("basis {basis:?} with stream {stream:?} is not declared"),
                "Name a declared basis and one of its streams.",
            )
        };
        let members = self.inputs.bases.get(basis).ok_or_else(unknown)?;
        let map = self.bases.get(basis).ok_or_else(unknown)?;
        let support = &self.inputs.support;
        let (masses, total) = basis_masses(basis, members, &self.inputs.streams, support)?;
        let mass = masses.get(stream).ok_or_else(unknown)?;
        let fraction = Fraction::new(mass, &total, map.denom_lower_bound().minimum_g(), support)?;
        match solver {
            Solver::Subdivision { cells } => fraction.subdivide(cells),
            Solver::LinearProgram
                if fraction.class() != ExpressionClassCertificate::AffineOverPositiveAffine =>
            {
                Err(invalid(
                    format!("the share of {stream:?} is not certified affine over the support"),
                    "Use a subdivision. A linear program would miss an interior maximum.",
                ))
            }
            Solver::LinearProgram => fraction.program()?.ok_or_else(|| {
                invalid(
                    format!("the linear program for {stream:?} reached its limit"),
                    "Use a subdivision, or remove constraints the streams do not need.",
                )
            }),
        }
    }

    /// The recipe this batch was made from. It does not depend on what was achieved.
    pub const fn commanded(&self) -> FormulationId {
        self.commanded
    }
    pub const fn weighed(&self) -> &BTreeMap<String, WeighedMass> {
        &self.inputs.weighed
    }
    pub const fn streams(&self) -> &BTreeMap<String, Stream> {
        &self.inputs.streams
    }
    pub const fn support(&self) -> &JointSupport {
        &self.inputs.support
    }
    pub const fn law(&self) -> Option<&JointLaw> {
        self.law.as_ref()
    }
    pub const fn nominal(&self) -> Option<&RealizationPoint> {
        self.inputs.nominal.as_ref()
    }
    pub const fn bases(&self) -> &BTreeMap<String, NormalizationMap> {
        &self.bases
    }

    /// Reaction extents, in moles, with their bounds.
    pub fn extents(&self) -> impl Iterator<Item = (&str, RationalInterval)> {
        self.of_kind(|var| matches!(var, Var::Extent(_)))
    }
    /// Retained fractions of the products, with their bounds.
    pub fn retained(&self) -> impl Iterator<Item = (&str, RationalInterval)> {
        self.of_kind(|var| matches!(var, Var::Retained(_)))
    }
    /// The other uncertain inputs, with their bounds.
    pub fn uncertain_inputs(&self) -> impl Iterator<Item = (&str, RationalInterval)> {
        self.of_kind(|var| matches!(var, Var::Input(_)))
    }

    fn of_kind(&self, kind: fn(&Var) -> bool) -> impl Iterator<Item = (&str, RationalInterval)> {
        let boxes = self.inputs.support.boxes().iter();
        boxes
            .filter(move |(var, _)| kind(var))
            .map(|(var, range)| (var.name(), *range))
    }

    /// Every mass and fraction at one supported point.
    pub fn evaluate(&self, values: &Values) -> FormulationResult<Realization> {
        if !self.inputs.support.contains(values)? {
            return Err(invalid(
                "the point lies outside the joint support",
                "Give one supported value per variable, meeting every constraint.",
            ));
        }
        let mut mass_g = BTreeMap::new();
        for (name, stream) in &self.inputs.streams {
            mass_g.insert(name.clone(), stream.mass_g.evaluate(values)?);
        }
        let mut fractions = BTreeMap::new();
        for (basis, members) in &self.inputs.bases {
            let mut total = Rational::ZERO;
            for member in members {
                total = total.checked_add(mass_g[member])?;
            }
            let shares = members
                .iter()
                .map(|member| Ok((member.clone(), mass_g[member].checked_div(total)?)))
                .collect::<FormulationResult<BTreeMap<_, _>>>()?;
            fractions.insert(basis.clone(), shares);
        }
        Ok(Realization { mass_g, fractions })
    }
}

/// The dispensed mass: corrected readings for weighed slots, the command for the rest.
fn dispensed(recipe: &FormulationSpec, inputs: &RealizedInputs) -> FormulationResult<Expression> {
    let boxes = inputs.support.boxes();
    let programmed = programmed(recipe, inputs.batch_mass_g)?;
    for (slot, mass) in &inputs.weighed {
        require_text(&mass.balance, "balance record")?;
        if programmed.get(slot) != Some(&mass.programmed_g) {
            return Err(invalid(
                format!("slot {slot:?} is unknown or its programmed mass differs from the recipe"),
                "Keep the commanded mass as issued and record the reading beside it.",
            ));
        }
        if mass.measured_g.kind() == InputKind::Command {
            return Err(invalid(
                format!("the weighed mass of slot {slot:?} is the command, not a reading"),
                "Record the balance reading with its source, or leave the slot unweighed.",
            ));
        }
        if boxes.get(&Var::Weighed(slot.clone())) != Some(&mass.measured_g.bounds())
            || !boxes.contains_key(&Var::Scale(mass.balance.clone()))
            || !boxes.contains_key(&Var::Offset(mass.balance.clone()))
        {
            return Err(invalid(
                format!(
                    "the support lacks slot {slot:?}'s reading or its balance's scale and offset"
                ),
                "Declare the reading's own bounds and one shared scale and offset per balance.",
            ));
        }
    }
    if let Some(var) = boxes
        .keys()
        .find(|var| matches!(var, Var::Weighed(slot) if !inputs.weighed.contains_key(slot)))
    {
        return Err(invalid(
            format!("{var} has no weighing record"),
            "Supply the programmed mass, reading source and balance for this slot.",
        ));
    }
    let mut total = Expression::default();
    for (slot, command) in programmed {
        let mass = match inputs.weighed.get(&slot) {
            None => command.into(),
            Some(weighed) => corrected_mass(&slot, &weighed.balance)?,
        };
        total = total.checked_add(&mass)?;
    }
    Ok(total)
}

/// `scale * indicated + offset` for one slot on one balance.
pub fn corrected_mass(slot: &str, balance: &str) -> FormulationResult<Expression> {
    let scale = Expression::from(Var::Scale(balance.to_owned()));
    let reading = Expression::from(Var::Weighed(slot.to_owned()));
    let offset = Expression::from(Var::Offset(balance.to_owned()));
    Ok(scale.checked_mul(&reading)?.checked_add(&offset)?)
}
