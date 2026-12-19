//! Bounds on one fraction when linear constraints cut the box (§31.8; BD-554.04, BD-554.05).
//!
//! The search only suggests where the ends are. Each bound is then proved without it: by weak duality for a linear
//! program, which holds for any multipliers of the right sign, and by the corners of every cell for a subdivision. A
//! faulty search could give a loose bound that says so, never a false one.

use super::expression::{Boxes, Expression, Values, Var, maximum_ratio};
use super::support::{JointSupport, LinearConstraint, Relation};
use super::{EnclosureReceipt, ExpressionClassCertificate, RangeMethod, invalid};
use crate::{FormulationCode, FormulationResult, Rational, RationalInterval};
use fchem_elements::RefusalCode;
use std::collections::{BTreeMap, BTreeSet};

/// Cells per end of a range when a basis is first bound.
pub const DEFAULT_CELLS: u32 = 256;
pub const MAX_CELLS: u32 = 65_536;
const MAX_PIVOTS: u32 = 4096;
const MAX_ROUNDS: u32 = 64;
const TIGHTENING_PASSES: u32 = 4;

/// `sum(coefficient * variable) <= bound`.
type Row = (BTreeMap<Var, Rational>, Rational);

/// `None` when exact arithmetic ran out of digits. Every other refusal stands.
fn if_it_fits<T>(result: FormulationResult<T>) -> FormulationResult<Option<T>> {
    match result {
        Err(refusal) if refusal.code == FormulationCode::Core(RefusalCode::Overflow) => Ok(None),
        other => other.map(Some),
    }
}

fn rows(constraints: &[LinearConstraint]) -> FormulationResult<Vec<Row>> {
    let mut rows = Vec::new();
    for constraint in constraints {
        rows.push((constraint.terms.clone(), constraint.bound));
        if constraint.relation == Relation::Equal {
            let mut terms = BTreeMap::new();
            for (var, coefficient) in &constraint.terms {
                terms.insert(var.clone(), coefficient.checked_neg()?);
            }
            rows.push((terms, constraint.bound.checked_neg()?));
        }
    }
    Ok(rows)
}

/// Each basic variable as an affine function of the free ones, with the constant last. The last row is the objective.
struct Dictionary {
    rows: Vec<Vec<Rational>>,
    basic: Vec<usize>,
    free: Vec<usize>,
}

impl Dictionary {
    fn pivot(&mut self, leaving: usize, entering: usize) -> FormulationResult<()> {
        let inverse = Rational::ONE.checked_div(self.rows[leaving][entering])?;
        let mut solved = Vec::with_capacity(self.free.len() + 1);
        for (column, value) in self.rows[leaving].iter().enumerate() {
            solved.push(if column == entering {
                inverse
            } else {
                value.checked_mul(inverse)?.checked_neg()?
            });
        }
        for (index, row) in self.rows.iter_mut().enumerate() {
            let factor = row[entering];
            if index == leaving || factor.is_zero() {
                continue;
            }
            for (column, (value, other)) in row.iter_mut().zip(&solved).enumerate() {
                let change = factor.checked_mul(*other)?;
                *value = if column == entering {
                    change
                } else {
                    value.checked_add(change)?
                };
            }
        }
        self.rows[leaving] = solved;
        std::mem::swap(&mut self.basic[leaving], &mut self.free[entering]);
        Ok(())
    }

    /// The least-index criss-cross method. It needs no feasible start and cannot cycle. `false` when it finds no
    /// feasible point or reaches its pivot limit.
    fn solve(&mut self) -> FormulationResult<bool> {
        let constant = self.free.len();
        let objective = self.basic.len();
        for _ in 0..MAX_PIVOTS {
            let short = (0..objective)
                .filter(|&row| self.rows[row][constant].is_negative())
                .min_by_key(|&row| self.basic[row]);
            let gain = (0..constant)
                .filter(|&column| self.rows[objective][column] > Rational::ZERO)
                .min_by_key(|&column| self.free[column]);
            let pivot = match (short, gain) {
                (None, None) => return Ok(true),
                (Some(row), gain)
                    if gain.is_none_or(|column| self.basic[row] < self.free[column]) =>
                {
                    (0..constant)
                        .filter(|&column| self.rows[row][column] > Rational::ZERO)
                        .min_by_key(|&column| self.free[column])
                        .map(|column| (row, column))
                }
                (_, Some(column)) => (0..objective)
                    .filter(|&row| self.rows[row][column].is_negative())
                    .min_by_key(|&row| self.basic[row])
                    .map(|row| (row, column)),
                (Some(_), None) => None,
            };
            let Some((row, column)) = pivot else {
                return Ok(false);
            };
            self.pivot(row, column)?;
        }
        Ok(false)
    }
}

/// A suggested vertex of the box and the rows, and one multiplier per row. The caller proves what it uses.
fn suggest(
    objective: &BTreeMap<Var, Rational>,
    boxes: &Boxes,
    rows: &[Row],
) -> FormulationResult<Option<(Values, Vec<Rational>)>> {
    let names: Vec<&Var> = rows
        .iter()
        .flat_map(|(terms, _)| terms.keys())
        .chain(objective.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|var| boxes[*var].lo() != boxes[*var].hi())
        .collect();
    // Every variable is its lower bound plus a nonnegative step, and every row gets a nonnegative slack.
    let mut table = Vec::new();
    for (terms, bound) in rows {
        let mut slack = *bound;
        for (var, coefficient) in terms {
            slack = slack.checked_sub(coefficient.checked_mul(boxes[var].lo())?)?;
        }
        let mut row = Vec::with_capacity(names.len() + 1);
        for var in &names {
            row.push(match terms.get(*var) {
                Some(coefficient) => coefficient.checked_neg()?,
                None => Rational::ZERO,
            });
        }
        row.push(slack);
        table.push(row);
    }
    for (index, var) in names.iter().enumerate() {
        let mut row = vec![Rational::ZERO; names.len()];
        row[index] = Rational::integer(-1);
        row.push(boxes[*var].hi().checked_sub(boxes[*var].lo())?);
        table.push(row);
    }
    let mut goal: Vec<Rational> = names
        .iter()
        .map(|var| objective.get(*var).copied().unwrap_or(Rational::ZERO))
        .collect();
    goal.push(Rational::ZERO);
    let slacks = table.len();
    table.push(goal);
    let mut dictionary = Dictionary {
        rows: table,
        basic: (names.len()..names.len() + slacks).collect(),
        free: (0..names.len()).collect(),
    };
    if !dictionary.solve()? {
        return Ok(None);
    }
    let mut point: Values = names
        .iter()
        .map(|var| ((*var).clone(), boxes[*var].lo()))
        .collect();
    for (row, index) in dictionary.rows.iter().zip(&dictionary.basic) {
        if let Some(var) = names.get(*index) {
            let value = boxes[*var].lo().checked_add(row[names.len()])?;
            point.insert((*var).clone(), value);
        }
    }
    let mut multipliers = vec![Rational::ZERO; rows.len()];
    for (index, cost) in dictionary.free.iter().zip(&dictionary.rows[slacks]) {
        let slack = index.checked_sub(names.len());
        if let Some(multiplier) = slack.and_then(|slack| multipliers.get_mut(slack)) {
            *multiplier = cost.checked_neg()?;
        }
    }
    Ok(Some((point, multipliers)))
}

/// An upper bound on an affine expression over the box and the rows, and the vertex that suggested it. `None` when the
/// expression is not affine or no vertex was found.
///
/// For any multipliers `y >= 0`, `c x <= y b + (c - y A) x` on the rows, and the box bounds the last term.
fn affine_maximum(
    objective: &Expression,
    boxes: &Boxes,
    rows: &[Row],
) -> FormulationResult<Option<(Rational, Values)>> {
    let Some((constant, mut rest)) = objective.linear() else {
        return Ok(None);
    };
    let Some((point, multipliers)) = suggest(&rest, boxes, rows)? else {
        return Ok(None);
    };
    let mut bound = constant;
    for ((terms, limit), multiplier) in rows.iter().zip(multipliers) {
        if multiplier <= Rational::ZERO {
            continue;
        }
        bound = bound.checked_add(multiplier.checked_mul(*limit)?)?;
        for (var, coefficient) in terms {
            let left = rest.entry(var.clone()).or_insert(Rational::ZERO);
            *left = left.checked_sub(multiplier.checked_mul(*coefficient)?)?;
        }
    }
    for (var, coefficient) in &rest {
        let end = if coefficient.is_negative() {
            boxes[var].lo()
        } else {
            boxes[var].hi()
        };
        bound = bound.checked_add(coefficient.checked_mul(end)?)?;
    }
    Ok(Some((bound, point)))
}

/// `value` moved up or down to a multiple of a power of two, by at most 1/4096 of `width`. Tightening divides often, and
/// without this its edges would soon need more digits than there are. Values that are already coarse do not move.
fn coarse(value: Rational, width: Rational, up: bool) -> Rational {
    let mut grid = 4096_i128;
    while grid < 1 << 40
        && width
            .numerator()
            .checked_mul(grid)
            .is_some_and(|steps| steps / 4096 < width.denominator())
    {
        grid *= 2;
    }
    let denominator = value.denominator();
    if denominator <= grid {
        return value;
    }
    let whole = value.numerator().div_euclid(denominator);
    let part = value.numerator().rem_euclid(denominator);
    let rounded = || {
        let scaled = part.checked_mul(grid)?;
        let steps = scaled / denominator + i128::from(up && scaled % denominator != 0);
        let numerator = whole.checked_mul(grid)?.checked_add(steps)?;
        Rational::new(numerator, grid).ok()
    };
    rounded().unwrap_or(value)
}

/// Shrink one row's variables to what the others leave them. `false` when nothing in the box meets the row.
fn narrow(boxes: &mut Boxes, (terms, bound): &Row) -> FormulationResult<bool> {
    let mut least = Vec::with_capacity(terms.len());
    let mut sum = Rational::ZERO;
    for (var, coefficient) in terms {
        let end = if coefficient.is_negative() {
            boxes[var].hi()
        } else {
            boxes[var].lo()
        };
        let term = coefficient.checked_mul(end)?;
        sum = sum.checked_add(term)?;
        least.push(term);
    }
    if sum > *bound {
        return Ok(false);
    }
    for ((var, coefficient), term) in terms.iter().zip(least) {
        let most = bound
            .checked_sub(sum.checked_sub(term)?)?
            .checked_div(*coefficient)?;
        let range = boxes[var];
        let width = range.hi().checked_sub(range.lo())?;
        if width.is_zero() {
            continue;
        }
        let (lo, hi) = if coefficient.is_negative() {
            (range.lo().max(coarse(most, width, false)), range.hi())
        } else {
            (range.lo(), range.hi().min(coarse(most, width, true)))
        };
        boxes.insert(var.clone(), RationalInterval::new(lo, hi)?);
    }
    Ok(true)
}

/// The box after a few passes over the rows, or `None` when some row rules all of it out. Only points that break a row
/// are removed. A row whose arithmetic overflows is skipped.
fn tighten(boxes: &Boxes, rows: &[Row]) -> FormulationResult<Option<Boxes>> {
    let mut tight = boxes.clone();
    for _ in 0..TIGHTENING_PASSES {
        let before = tight.clone();
        for row in rows {
            if if_it_fits(narrow(&mut tight, row))? == Some(false) {
                return Ok(None);
            }
        }
        if tight == before {
            break;
        }
    }
    Ok(Some(tight))
}

/// A proved lower bound over a box: the minimum when corners decide it, else an interval bound.
fn box_minimum(expression: &Expression, boxes: &Boxes) -> FormulationResult<Rational> {
    let negated = expression.checked_scale(Rational::integer(-1))?;
    Ok(match negated.maximum(boxes)? {
        Some((value, _)) => value.checked_neg()?,
        None => expression.interval(boxes)?.lo(),
    })
}

/// A proved lower bound over the whole support, constraints included. It is the exact minimum for an affine expression.
pub(super) fn lower_bound(
    expression: &Expression,
    support: &JointSupport,
) -> FormulationResult<Rational> {
    let over_box = box_minimum(expression, support.boxes())?;
    let rows = rows(support.constraints())?;
    if rows.is_empty() {
        return Ok(over_box);
    }
    let sharper = || -> FormulationResult<Option<Rational>> {
        if expression.is_affine() {
            let negated = expression.checked_scale(Rational::integer(-1))?;
            return match affine_maximum(&negated, support.boxes(), &rows)? {
                Some((bound, _)) => Ok(Some(bound.checked_neg()?)),
                None => Ok(None),
            };
        }
        match tighten(support.boxes(), &rows)? {
            Some(tight) => box_minimum(expression, &tight).map(Some),
            None => Ok(None),
        }
    };
    Ok(match if_it_fits(sharper())?.flatten() {
        Some(bound) => over_box.max(bound),
        None => over_box,
    })
}

/// One cell of a subdivision. `bound` is no smaller than any fraction inside it.
struct Cell {
    boxes: Boxes,
    bound: Rational,
    corner: Option<Values>,
}

/// `mass / total` over the support. No mass is negative there and `total` is at least `minimum > 0`.
pub(super) struct Fraction<'a> {
    mass: &'a Expression,
    total: &'a Expression,
    minimum: Rational,
    support: &'a JointSupport,
    rows: Vec<Row>,
}

impl<'a> Fraction<'a> {
    pub(super) fn new(
        mass: &'a Expression,
        total: &'a Expression,
        minimum: Rational,
        support: &'a JointSupport,
    ) -> FormulationResult<Self> {
        let rows = rows(support.constraints())?;
        Ok(Self {
            mass,
            total,
            minimum,
            support,
            rows,
        })
    }

    pub(super) fn class(&self) -> ExpressionClassCertificate {
        if self.mass.is_affine() && self.total.is_affine() {
            ExpressionClassCertificate::AffineOverPositiveAffine
        } else {
            ExpressionClassCertificate::GeneralNonlinear
        }
    }

    /// A fraction certified affine takes its exact range from the box's corners, or from a linear program when the
    /// constraints rule those out. Any other fraction is subdivided (ADR-090). Interval bounds are the last resort.
    pub(super) fn enclose(&self) -> FormulationResult<EnclosureReceipt> {
        let affine = self.class() == ExpressionClassCertificate::AffineOverPositiveAffine;
        let corners = if affine {
            if_it_fits(self.corners())?.flatten()
        } else {
            None
        };
        if let Some(receipt) = corners
            && receipt.residual_gap().is_zero()
        {
            return Ok(receipt);
        }
        if affine
            && !self.rows.is_empty()
            && let Some(receipt) = if_it_fits(self.program())?.flatten()
        {
            return Ok(receipt);
        }
        if (!affine || !self.rows.is_empty())
            && let Some(receipt) = if_it_fits(self.subdivide(DEFAULT_CELLS))?
        {
            return Ok(receipt);
        }
        corners.map_or_else(|| self.quotient(), Ok)
    }

    fn at(&self, point: &Values) -> FormulationResult<Rational> {
        Ok(self
            .mass
            .evaluate(point)?
            .checked_div(self.total.evaluate(point)?)?)
    }

    fn receipt(
        method: RangeMethod,
        bounds: RationalInterval,
        attained: RationalInterval,
    ) -> FormulationResult<EnclosureReceipt> {
        let below = attained.lo().checked_sub(bounds.lo())?;
        let above = bounds.hi().checked_sub(attained.hi())?;
        Ok(EnclosureReceipt {
            method,
            bounds,
            attained,
            residual_gap: below.max(above),
        })
    }

    /// The exact range of an affine fraction over the box. `None` when the total can vanish inside the box.
    fn corners(&self) -> FormulationResult<Option<EnclosureReceipt>> {
        let boxes = self.support.boxes();
        if box_minimum(self.total, boxes)? <= Rational::ZERO {
            return Ok(None);
        }
        let witness = self.support.witness();
        let negated = self.mass.checked_scale(Rational::integer(-1))?;
        let Some((hi, top)) = maximum_ratio(self.mass, self.total, boxes, witness)? else {
            return Ok(None);
        };
        let Some((lo, bottom)) = maximum_ratio(&negated, self.total, boxes, witness)? else {
            return Ok(None);
        };
        let mut attained = RationalInterval::point(self.at(witness)?);
        for point in [bottom, top] {
            if self.support.satisfies_constraints(&point)? {
                let value = self.at(&point)?;
                attained =
                    RationalInterval::new(attained.lo().min(value), attained.hi().max(value))?;
            }
        }
        let bounds = RationalInterval::new(lo.checked_neg()?, hi)?;
        Self::receipt(RangeMethod::BoxCorners, bounds, attained).map(Some)
    }

    /// The quotient of two interval bounds.
    fn quotient(&self) -> FormulationResult<EnclosureReceipt> {
        let boxes = self.support.boxes();
        let top = self.mass.interval(boxes)?;
        let bottom = self.total.interval(boxes)?.hi();
        let bounds = RationalInterval::new(
            top.lo().max(Rational::ZERO).checked_div(bottom)?,
            top.hi().checked_div(self.minimum)?.min(Rational::ONE),
        )?;
        let attained = RationalInterval::point(self.at(self.support.witness())?);
        Self::receipt(RangeMethod::IntervalQuotient, bounds, attained)
    }

    /// The exact range of an affine fraction over the support. `None` when the search stalls.
    pub(super) fn program(&self) -> FormulationResult<Option<EnclosureReceipt>> {
        let negated = self.mass.checked_scale(Rational::integer(-1))?;
        let Some(hi) = self.program_maximum(self.mass)? else {
            return Ok(None);
        };
        let Some(lo) = self.program_maximum(&negated)? else {
            return Ok(None);
        };
        let bounds = RationalInterval::new(lo.checked_neg()?, hi)?;
        Self::receipt(RangeMethod::LinearProgram, bounds, bounds).map(Some)
    }

    /// Each round looks for a supported point with `numerator - value * total > 0`. When none exists, `value` bounds
    /// the fraction, and the last point already attains it.
    fn program_maximum(&self, numerator: &Expression) -> FormulationResult<Option<Rational>> {
        let boxes = self.support.boxes();
        let at = |point: &Values| -> FormulationResult<Rational> {
            Ok(numerator
                .evaluate(point)?
                .checked_div(self.total.evaluate(point)?)?)
        };
        let mut value = at(self.support.witness())?;
        for _ in 0..MAX_ROUNDS {
            let excess = numerator.checked_sub(&self.total.checked_scale(value)?)?;
            let Some((gain, vertex)) = affine_maximum(&excess, boxes, &self.rows)? else {
                return Ok(None);
            };
            if gain <= Rational::ZERO {
                return Ok(Some(value));
            }
            let mut point = self.support.witness().clone();
            point.extend(vertex);
            if !self.support.contains(&point)? {
                return Ok(None);
            }
            let next = at(&point)?;
            if next <= value {
                return Ok(None);
            }
            value = next;
        }
        Ok(None)
    }

    /// Bounds from at most `cells` cells per end, each bounded at its own corners. They only get tighter with more cells.
    pub(super) fn subdivide(&self, cells: u32) -> FormulationResult<EnclosureReceipt> {
        if !(1..=MAX_CELLS).contains(&cells) {
            return Err(invalid(
                format!("a subdivision uses 1 to {MAX_CELLS} cells, not {cells}"),
                "Choose a power of two in that range.",
            ));
        }
        let negated = self.mass.checked_scale(Rational::integer(-1))?;
        let (hi, top) = self.search(self.mass, cells)?;
        let (lo, bottom) = self.search(&negated, cells)?;
        let bounds =
            RationalInterval::new(lo.checked_neg()?.max(Rational::ZERO), hi.min(Rational::ONE))?;
        let attained = RationalInterval::new(bottom.checked_neg()?, top)?;
        Self::receipt(RangeMethod::Subdivision { cells }, bounds, attained)
    }

    /// An upper bound on `numerator / total` over the support, and the largest value found in it.
    fn search(
        &self,
        numerator: &Expression,
        cells: u32,
    ) -> FormulationResult<(Rational, Rational)> {
        let at = |point: &Values| -> FormulationResult<Rational> {
            Ok(numerator
                .evaluate(point)?
                .checked_div(self.total.evaluate(point)?)?)
        };
        let boxes = self.support.boxes();
        let root = tighten(boxes, &self.rows)?.unwrap_or_else(|| boxes.clone());
        let positive =
            if_it_fits(box_minimum(self.total, &root))?.is_some_and(|least| least > Rational::ZERO);
        let coupled: Vec<Var> = {
            let mut vars = numerator.coupled_variables();
            vars.extend(self.total.coupled_variables());
            if vars.is_empty() {
                vars.extend(numerator.variables());
                vars.extend(self.total.variables());
            }
            vars.into_iter().cloned().collect()
        };
        let mut best = at(self.support.witness())?;
        let (bound, corner) = self.cell_bound(numerator, &root, positive)?;
        let mut level = vec![Cell {
            boxes: root,
            bound,
            corner,
        }];
        let (mut parts, mut depth) = (1_u32, 0);
        loop {
            for corner in level.iter().filter_map(|cell| cell.corner.as_ref()) {
                if if_it_fits(self.support.satisfies_constraints(corner))? == Some(true)
                    && let Some(value) = if_it_fits(at(corner))?
                {
                    best = best.max(value);
                }
            }
            if let Some(cell) = level.iter().max_by_key(|cell| cell.bound)
                && let Some(point) = if_it_fits(self.climb(numerator, best, &cell.boxes))?.flatten()
                && let Some(value) = if_it_fits(at(&point))?
            {
                best = best.max(value);
            }
            // A cell that cannot beat the best value found cannot change the answer.
            level.retain(|cell| cell.bound > best);
            if level.is_empty() || parts > cells / 2 {
                break;
            }
            parts *= 2;
            let mut finer = Vec::with_capacity(2 * level.len());
            for cell in level {
                finer.extend(self.halve(numerator, cell, &coupled, depth, positive)?);
            }
            level = finer;
            depth += 1;
        }
        let bound = level
            .iter()
            .map(|cell| cell.bound)
            .fold(best, Rational::max);
        Ok((bound, best))
    }

    /// Both halves of a cell along the next coupled variable, tightened, without those the constraints rule out.
    fn halve(
        &self,
        numerator: &Expression,
        cell: Cell,
        coupled: &[Var],
        depth: usize,
        positive: bool,
    ) -> FormulationResult<Vec<Cell>> {
        let wide = (0..coupled.len())
            .map(|step| &coupled[(depth + step) % coupled.len()])
            .find(|var| cell.boxes[*var].lo() != cell.boxes[*var].hi());
        let Some(var) = wide else {
            return Ok(vec![cell]);
        };
        let range = cell.boxes[var];
        let middle = range
            .lo()
            .checked_add(range.hi())
            .and_then(|sum| sum.checked_div(Rational::integer(2)));
        let Some(middle) = if_it_fits(middle.map_err(Into::into))? else {
            return Ok(vec![cell]);
        };
        let mut halves = Vec::with_capacity(2);
        for (lo, hi) in [(range.lo(), middle), (middle, range.hi())] {
            let mut boxes = cell.boxes.clone();
            boxes.insert(var.clone(), RationalInterval::new(lo, hi)?);
            let Some(boxes) = tighten(&boxes, &self.rows)? else {
                continue;
            };
            // The parent's bound still holds when this cell's own arithmetic overflows.
            let (bound, corner) = if_it_fits(self.cell_bound(numerator, &boxes, positive))?
                .unwrap_or((cell.bound, None));
            halves.push(Cell {
                boxes,
                bound: bound.min(cell.bound),
                corner,
            });
        }
        Ok(halves)
    }

    /// An upper bound on `numerator / total` over one cell, and the corner that reaches it, when corners decide it.
    fn cell_bound(
        &self,
        numerator: &Expression,
        cell: &Boxes,
        positive: bool,
    ) -> FormulationResult<(Rational, Option<Values>)> {
        if positive {
            let start: Values = cell
                .iter()
                .map(|(var, range)| (var.clone(), range.lo()))
                .collect();
            let found = maximum_ratio(numerator, self.total, cell, &start).map_err(Into::into);
            if let Some((value, corner)) = if_it_fits(found)?.flatten() {
                return Ok((value, Some(corner)));
            }
        }
        let top = numerator.interval(cell)?.hi();
        let total = self.total.interval(cell)?;
        let bottom = if top.is_negative() {
            total.hi()
        } else {
            total.lo()
        };
        Ok((top.checked_div(bottom.max(self.minimum))?, None))
    }

    /// A supported vertex of the cell, in the direction that raises the fraction at the cell's middle.
    fn climb(
        &self,
        numerator: &Expression,
        value: Rational,
        cell: &Boxes,
    ) -> FormulationResult<Option<Values>> {
        let mut middle = Values::new();
        for (var, range) in cell {
            let sum = range.lo().checked_add(range.hi())?;
            middle.insert(var.clone(), sum.checked_div(Rational::integer(2))?);
        }
        let excess = numerator.checked_sub(&self.total.checked_scale(value)?)?;
        let Some((vertex, _)) = suggest(&excess.gradient(&middle)?, cell, &self.rows)? else {
            return Ok(None);
        };
        let mut point = self.support.witness().clone();
        point.extend(vertex);
        Ok(self.support.contains(&point)?.then_some(point))
    }
}
