//! Exact polynomials in the uncertain quantities of one batch, and their ranges over a box (§31.8, ADR-090).
//!
//! An expression that is affine in each variable separately takes its extremes at corners of a box, and so does a
//! ratio of two of them with a positive denominator, because each is monotone in every variable while the others are
//! held. That gives exact ranges over the box without a grid. It says nothing about linear constraints between the
//! variables; the caller checks whether a corner satisfies them.

use fchem_elements::codec::{Decoder, Encoder, Field, malformed};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const MAX_DEGREE: usize = 4;
pub const MAX_TERMS: usize = 512;
/// Variables whose slope has no definite sign are tried at both ends, at most this many times per range.
const MAX_BRANCHES: u32 = 4096;
/// Each round moves to a strictly better corner, so a handful suffices.
const MAX_ROUNDS: u32 = 64;

/// One uncertain quantity of a batch. The kind is part of the identity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Var {
    /// Indicated net grams of one weighed slot.
    Weighed(String),
    /// Scale of one balance calibration; every slot weighed on that balance shares it.
    Scale(String),
    /// Offset of one balance calibration, in grams.
    Offset(String),
    /// Extent of one reaction, in moles.
    Extent(String),
    /// Retained mass fraction of one product.
    Retained(String),
    /// Any other uncertain input, such as a core fraction or an OH number.
    Input(String),
}

pub type Values = BTreeMap<Var, Rational>;
pub type Boxes = BTreeMap<Var, RationalInterval>;

impl Var {
    const fn kind(&self) -> &'static str {
        match self {
            Self::Weighed(_) => "weighed",
            Self::Scale(_) => "scale",
            Self::Offset(_) => "offset",
            Self::Extent(_) => "extent",
            Self::Retained(_) => "retained",
            Self::Input(_) => "input",
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Weighed(name)
            | Self::Scale(name)
            | Self::Offset(name)
            | Self::Extent(name)
            | Self::Retained(name)
            | Self::Input(name) => name,
        }
    }
}

impl fmt::Display for Var {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.kind(), self.name())
    }
}

impl Field for Var {
    fn encode_payload(&self, encoder: &mut Encoder) {
        self.to_string().encode_payload(encoder);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let text = String::decode_payload(decoder)?;
        let (kind, name) = text
            .split_once(':')
            .ok_or_else(|| malformed("a variable has no kind"))?;
        let name = name.to_owned();
        Ok(match kind {
            "weighed" => Self::Weighed(name),
            "scale" => Self::Scale(name),
            "offset" => Self::Offset(name),
            "extent" => Self::Extent(name),
            "retained" => Self::Retained(name),
            "input" => Self::Input(name),
            _ => return Err(malformed("a variable has an unknown kind")),
        })
    }
}

/// A polynomial with exact coefficients. Monomials are sorted and no coefficient is zero, so two expressions are equal
/// exactly when they are the same polynomial.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expression {
    terms: BTreeMap<Vec<Var>, Rational>,
}

impl From<Var> for Expression {
    fn from(var: Var) -> Self {
        Self {
            terms: BTreeMap::from([(vec![var], Rational::ONE)]),
        }
    }
}

impl From<Rational> for Expression {
    fn from(value: Rational) -> Self {
        let mut out = Self::default();
        if !value.is_zero() {
            out.terms.insert(Vec::new(), value);
        }
        out
    }
}

impl Field for Expression {
    fn encode_payload(&self, encoder: &mut Encoder) {
        self.terms.encode_payload(encoder);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let mut out = Self::default();
        for (monomial, coefficient) in BTreeMap::<Vec<Var>, Rational>::decode_payload(decoder)? {
            if coefficient.is_zero() || !monomial.is_sorted() {
                return Err(malformed("a monomial is zero or not sorted"));
            }
            out.add_term(monomial, coefficient)?;
        }
        Ok(out)
    }
}

fn missing(var: &Var) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionEnclosure,
        format!("{var} has no value on this support"),
        "Declare bounds for every variable the streams use, and give every point a value for each of them.",
    )
}

impl Expression {
    fn add_term(&mut self, monomial: Vec<Var>, coefficient: Rational) -> Result<()> {
        let sum = match self.terms.remove(&monomial) {
            Some(old) => old.checked_add(coefficient)?,
            None => coefficient,
        };
        if sum.is_zero() {
            return Ok(());
        }
        if monomial.len() > MAX_DEGREE || self.terms.len() >= MAX_TERMS {
            return Err(Refusal::new(
                RefusalCode::CompositionEnclosure,
                format!(
                    "a stream mass, or a sum formed from the batch's masses, exceeds degree {MAX_DEGREE} or {MAX_TERMS} terms"
                ),
                "Split the batch into fewer coupled quantities.",
            ));
        }
        self.terms.insert(monomial, sum);
        Ok(())
    }

    pub fn checked_add(&self, other: &Self) -> Result<Self> {
        let mut out = self.clone();
        for (monomial, coefficient) in &other.terms {
            out.add_term(monomial.clone(), *coefficient)?;
        }
        Ok(out)
    }

    pub fn checked_scale(&self, factor: Rational) -> Result<Self> {
        let mut out = Self::default();
        for (monomial, coefficient) in &self.terms {
            out.add_term(monomial.clone(), coefficient.checked_mul(factor)?)?;
        }
        Ok(out)
    }

    pub fn checked_sub(&self, other: &Self) -> Result<Self> {
        self.checked_add(&other.checked_scale(Rational::integer(-1))?)
    }

    pub fn checked_mul(&self, other: &Self) -> Result<Self> {
        let mut out = Self::default();
        for (left, a) in &self.terms {
            for (right, b) in &other.terms {
                let mut monomial = [left.as_slice(), right.as_slice()].concat();
                monomial.sort();
                out.add_term(monomial, a.checked_mul(*b)?)?;
            }
        }
        Ok(out)
    }

    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    pub fn is_affine(&self) -> bool {
        self.terms.keys().all(|monomial| monomial.len() <= 1)
    }

    pub fn variables(&self) -> BTreeSet<&Var> {
        self.terms.keys().flatten().collect()
    }

    /// The variables that occur in a product.
    pub(super) fn coupled_variables(&self) -> BTreeSet<&Var> {
        let products = self.terms.keys().filter(|monomial| monomial.len() > 1);
        products.flatten().collect()
    }

    /// The constant and the coefficient of each variable, or `None` when some term is a product.
    pub(super) fn linear(&self) -> Option<(Rational, BTreeMap<Var, Rational>)> {
        let mut constant = Rational::ZERO;
        let mut slopes = BTreeMap::new();
        for (monomial, coefficient) in &self.terms {
            match monomial.as_slice() {
                [] => constant = *coefficient,
                [var] => {
                    slopes.insert(var.clone(), *coefficient);
                }
                _ => return None,
            }
        }
        Some((constant, slopes))
    }

    /// The partial derivative for each variable at one point.
    pub(super) fn gradient(&self, values: &Values) -> Result<BTreeMap<Var, Rational>> {
        let mut slopes = BTreeMap::new();
        for (monomial, coefficient) in &self.terms {
            for (at, var) in monomial.iter().enumerate() {
                let mut product = *coefficient;
                for (other, factor) in monomial.iter().enumerate() {
                    if other != at {
                        let value = values.get(factor).ok_or_else(|| missing(factor))?;
                        product = product.checked_mul(*value)?;
                    }
                }
                let slope = slopes.entry(var.clone()).or_insert(Rational::ZERO);
                *slope = slope.checked_add(product)?;
            }
        }
        Ok(slopes)
    }

    /// The value at one point, with every variable read from the same realization.
    pub fn evaluate(&self, values: &Values) -> Result<Rational> {
        let mut total = Rational::ZERO;
        for (monomial, coefficient) in &self.terms {
            let mut product = *coefficient;
            for var in monomial {
                let value = values.get(var).ok_or_else(|| missing(var))?;
                product = product.checked_mul(*value)?;
            }
            total = total.checked_add(product)?;
        }
        Ok(total)
    }

    /// The same expression with every variable whose box is a single value replaced by it.
    pub(super) fn fixed(&self, boxes: &Boxes) -> Result<Self> {
        let mut out = Self::default();
        for (monomial, coefficient) in &self.terms {
            let mut coefficient = *coefficient;
            let mut free = Vec::new();
            for var in monomial {
                let range = boxes.get(var).ok_or_else(|| missing(var))?;
                if range.lo() == range.hi() {
                    coefficient = coefficient.checked_mul(range.lo())?;
                } else {
                    free.push(var.clone());
                }
            }
            out.add_term(free, coefficient)?;
        }
        Ok(out)
    }

    /// Bounds from interval arithmetic, term by term. Sound, and loose when a variable appears in several terms.
    pub(super) fn interval(&self, boxes: &Boxes) -> Result<RationalInterval> {
        let mut total = RationalInterval::point(Rational::ZERO);
        for (monomial, coefficient) in &self.terms {
            let mut product = RationalInterval::point(*coefficient);
            for var in monomial {
                product = product.checked_mul(*boxes.get(var).ok_or_else(|| missing(var))?)?;
            }
            total = total.checked_add(product)?;
        }
        Ok(total)
    }

    /// The variable in the most products, and whether every variable appears at most once per term.
    fn coupled(&self) -> (Option<Var>, bool) {
        let mut counts = BTreeMap::<&Var, usize>::new();
        let mut multilinear = true;
        for monomial in self.terms.keys().filter(|monomial| monomial.len() > 1) {
            multilinear &= monomial.windows(2).all(|pair| pair[0] != pair[1]);
            for var in monomial {
                *counts.entry(var).or_default() += 1;
            }
        }
        let most = counts.into_iter().max_by_key(|(_, count)| *count);
        (most.map(|(var, _)| var.clone()), multilinear)
    }

    /// `self = var * slope + rest`, for an expression in which `var` is never squared.
    fn split(&self, var: &Var) -> Result<(Self, Self)> {
        let (mut slope, mut rest) = (Self::default(), Self::default());
        for (monomial, coefficient) in &self.terms {
            match monomial.iter().position(|v| v == var) {
                Some(at) => {
                    let mut others = monomial.clone();
                    others.remove(at);
                    slope.add_term(others, *coefficient)?;
                }
                None => rest.add_term(monomial.clone(), *coefficient)?,
            }
        }
        Ok((slope, rest))
    }

    /// The largest value over the box and a corner that attains it. `None` when a variable is squared or too many
    /// slopes change sign, so that corners would prove nothing or cost too much.
    pub(super) fn maximum(&self, boxes: &Boxes) -> Result<Option<(Rational, Values)>> {
        if !self.coupled().1 {
            return Ok(None);
        }
        let mut corner = Values::new();
        let mut branches = MAX_BRANCHES;
        let value = self.climb(boxes, &mut corner, &mut branches)?;
        Ok(value.map(|value| (value, corner)))
    }

    fn climb(
        &self,
        boxes: &Boxes,
        corner: &mut Values,
        branches: &mut u32,
    ) -> Result<Option<Rational>> {
        let Some(var) = self.coupled().0 else {
            let mut total = Rational::ZERO;
            for (monomial, coefficient) in &self.terms {
                let Some(var) = monomial.first() else {
                    total = total.checked_add(*coefficient)?;
                    continue;
                };
                let range = boxes.get(var).ok_or_else(|| missing(var))?;
                let end = if coefficient.is_negative() {
                    range.lo()
                } else {
                    range.hi()
                };
                corner.insert(var.clone(), end);
                total = total.checked_add(coefficient.checked_mul(end)?)?;
            }
            return Ok(Some(total));
        };
        let range = *boxes.get(&var).ok_or_else(|| missing(&var))?;
        let (slope, rest) = self.split(&var)?;
        let sign = slope.interval(boxes)?;
        let at = |end: Rational| rest.checked_add(&slope.checked_scale(end)?);
        if sign.lo() >= Rational::ZERO || sign.hi() <= Rational::ZERO {
            let end = if sign.lo() >= Rational::ZERO {
                range.hi()
            } else {
                range.lo()
            };
            corner.insert(var, end);
            return at(end)?.climb(boxes, corner, branches);
        }
        let Some(left) = branches.checked_sub(1) else {
            return Ok(None);
        };
        *branches = left;
        let mut best: Option<(Rational, Values)> = None;
        for end in [range.lo(), range.hi()] {
            let mut trial = corner.clone();
            trial.insert(var.clone(), end);
            let Some(value) = at(end)?.climb(boxes, &mut trial, branches)? else {
                return Ok(None);
            };
            if best.as_ref().is_none_or(|(old, _)| value > *old) {
                best = Some((value, trial));
            }
        }
        Ok(best.map(|(value, trial)| {
            *corner = trial;
            value
        }))
    }
}

/// The largest `numerator / denominator` over the box and a point that attains it, starting from a point of the box.
/// The denominator must be positive on the whole box. Each round looks for a corner with
/// `numerator - value * denominator > 0`; when there is none, `value` is the maximum.
pub(super) fn maximum_ratio(
    numerator: &Expression,
    denominator: &Expression,
    boxes: &Boxes,
    start: &Values,
) -> Result<Option<(Rational, Values)>> {
    let at = |point: &Values| {
        numerator
            .evaluate(point)?
            .checked_div(denominator.evaluate(point)?)
    };
    let mut best = start.clone();
    let mut value = at(&best)?;
    for _ in 0..MAX_ROUNDS {
        let excess = numerator.checked_sub(&denominator.checked_scale(value)?)?;
        let Some((gain, corner)) = excess.maximum(boxes)? else {
            return Ok(None);
        };
        if gain <= Rational::ZERO {
            return Ok(Some((value, best)));
        }
        best = start.clone();
        best.extend(corner);
        value = at(&best)?;
    }
    Ok(None)
}
