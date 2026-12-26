//! All recipes that meet a set of linear limits: whether there is one, and how far they reach.
//!
//! The search uses ordinary floating-point numbers, and nothing it finds counts before exact arithmetic has confirmed it.
//! A recipe is rounded to a few decimals and put into every limit. A bound is confirmed by adding the limits up with
//! weights. Such a sum holds for every recipe whatever the weights are, as long as none is negative. So rounding the
//! weights makes a bound a little less sharp, never wrong, and all numbers stay short.
//!
//! The exact corners of such a space are no way out: with data of four digits, five ingredients are enough to need more
//! digits than `Rational` has.

use fchem_admit::enclosure::farkas::{verify_farkas_certificate, verify_primal_simplex};
use fchem_elements::Rational;
use fchem_formulation::simplex::feasibility::{ConstraintId, LinearConstraint, LinearRecipeFamily};

use crate::envelope::Refused;

pub(super) type Found<T> = Result<T, Refused>;

/// The mass fraction of each ingredient.
pub(super) type Mix = Vec<Rational>;

const TOO_LONG: &str = "FCHEM-NUM-OVERFLOW";
const DENIED: &str = "FCHEM-CLM-VERIFIER-DENY";
const SCOPE: &str = "the limits in the file";

/// Smaller than this, a floating-point number of the search counts as zero.
const TINY: f64 = 1e-11;

/// A sum over the ingredients and the most it may be.
#[derive(Clone)]
pub(super) struct Row {
    pub of: Vec<Rational>,
    pub at_most: Rational,
}

#[derive(Clone)]
pub(super) struct Space {
    pub ingredients: Vec<String>,
    pub rows: Vec<Row>,
    /// What each ratio divides by. No ingredient brings a negative amount, and a recipe needs more than zero.
    pub divisors: Vec<Vec<Rational>>,
}

/// A recipe that keeps away from the limits.
pub(super) struct Middle {
    pub recipe: Mix,
    mix: Vec<f64>,
    /// How far it keeps away from the nearest limit that can be kept away from, as a share of what the limit can differ.
    margin: f64,
}

pub(super) enum Answer {
    Recipes(Middle),
    /// These rows have no recipe in common, and need each other for that.
    Conflict(Vec<usize>),
    /// A divisor is zero in every recipe.
    Zero,
    /// Neither a recipe nor a proof that there is none. The limits meet in a point or along a line at most.
    Unclear,
}

/// The end of a sum over all recipes.
pub(super) struct End {
    /// No recipe has less.
    pub value: Rational,
    /// A recipe that comes close to it.
    pub mix: Mix,
}

/// What the search found, not confirmed. Without a recipe, `mix` is zero.
struct Hit {
    mix: Vec<f64>,
    weights: Vec<Rational>,
}

fn lost(what: &str) -> Refused {
    Refused::internal(format!("the calculation of the limits failed: {what}"))
}

/// What the exact arithmetic refused.
fn refused(code: &str, reason: &str) -> Refused {
    if code == TOO_LONG {
        Refused::typed(
            TOO_LONG,
            format!("a number has too many digits for an exact calculation: {reason}"),
            "Round the numbers in the file. Six significant digits are more than most data sheets support.",
        )
    } else {
        lost(&format!("{code}: {reason}"))
    }
}

pub(super) fn sum(of: &[Rational], mix: &[Rational]) -> Found<Rational> {
    let mut sum = Rational::ZERO;
    for (each, share) in of.iter().zip(mix) {
        sum = sum.checked_add(each.checked_mul(*share)?)?;
    }
    Ok(sum)
}

pub(super) fn negative(of: &[Rational]) -> Found<Vec<Rational>> {
    let signs = of.iter().map(|each| each.checked_neg());
    Ok(signs.collect::<Result<_, _>>()?)
}

/// `over - times * under`, for each ingredient.
pub(super) fn less(over: &[Rational], times: Rational, under: &[Rational]) -> Found<Vec<Rational>> {
    let each = over.iter().zip(under);
    let left = each.map(|(over, under)| over.checked_sub(times.checked_mul(*under)?));
    Ok(left.collect::<Result<_, _>>()?)
}

/// `value` with this many decimals, rounded up or down.
pub(super) fn outward(value: Rational, places: u32, up: bool) -> Found<Rational> {
    let unit = 10_i128.pow(places);
    let scaled = value.checked_mul(Rational::integer(unit))?;
    let whole = scaled.numerator().div_euclid(scaled.denominator());
    let more = i128::from(up && scaled.denominator() != 1);
    Ok(Rational::new(whole + more, unit)?)
}

fn float(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}

fn floats(values: &[Rational]) -> Vec<f64> {
    values.iter().copied().map(float).collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn largest(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |most, value| value.abs().max(most))
}

/// `value` as a decimal number that is off by at most `error`, and never negative.
fn decimal(value: f64, error: f64) -> Found<Rational> {
    let places = (-error.log10()).ceil().clamp(0.0, 30.0) as i32;
    let whole = (value.max(0.0) * 10_f64.powi(places)).round() as i128;
    Ok(Rational::new(whole, 10_i128.pow(places.unsigned_abs()))?)
}

/// `value` as a decimal number that is off by at most `error`, keeping its sign.
fn signed_decimal(value: f64, error: f64) -> Found<Rational> {
    if !value.is_finite() || !error.is_finite() || error <= 0.0 {
        return Err(lost("non-finite rounded bound"));
    }
    let places = (-error.log10()).ceil().clamp(0.0, 30.0) as u32;
    let scaled = (value * 10_f64.powi(places.cast_signed())).round();
    if !scaled.is_finite() || scaled.abs() > 1e36 {
        return Err(refused(
            TOO_LONG,
            "rounded bound exceeds 128-bit integer range",
        ));
    }
    Ok(Rational::new(scaled as i128, 10_i128.pow(places))?)
}

/// Make `gain * z` as large as possible while `rows * z <= most` and `z >= 0`. No number in `most` is negative, so `z = 0`
/// is a start. Returns `z` and the weight of each row. This is the simplex method on one table.
fn climb(rows: &[Vec<f64>], most: &[f64], gain: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let (count, size) = (rows.len(), gain.len());
    let last = size + count;
    // Each line has the unknowns, one unknown for what its row leaves free, and that amount at the present place.
    let mut lines: Vec<Vec<f64>> = Vec::with_capacity(count);
    for (at, (row, most)) in rows.iter().zip(most).enumerate() {
        let mut line = row.clone();
        line.resize(last + 1, 0.0);
        line[size + at] = 1.0;
        line[last] = *most;
        lines.push(line);
    }
    let mut left = gain.to_vec();
    left.resize(last + 1, 0.0);
    let mut held: Vec<usize> = (size..last).collect();
    for step in 0..4000 {
        // The first rule is quick. The second cannot go in circles.
        let quick = step < 400;
        let useful = (0..last).filter(|&at| left[at] > TINY);
        let enter = if quick {
            useful.max_by(|&a, &b| left[a].total_cmp(&left[b]))
        } else {
            useful.min()
        };
        let Some(enter) = enter else { break };
        let mut leave: Option<(usize, f64)> = None;
        for (at, line) in lines.iter().enumerate() {
            if line[enter] <= 1e-9 {
                continue;
            }
            let reach = line[last].max(0.0) / line[enter];
            let better = leave.is_none_or(|(old, least)| {
                let same = (reach - least).abs() <= 1e-13;
                let first = if quick {
                    line[enter] > lines[old][enter]
                } else {
                    held[at] < held[old]
                };
                if same { first } else { reach < least }
            });
            if better {
                leave = Some((at, reach));
            }
        }
        let Some((leave, _)) = leave else { break };
        let pivot = lines[leave][enter];
        lines[leave].iter_mut().for_each(|value| *value /= pivot);
        let line = lines[leave].clone();
        let others = lines.iter_mut().enumerate();
        let others = others.filter(|(at, _)| *at != leave).map(|(_, row)| row);
        for row in others.chain([&mut left]) {
            let times = row[enter];
            if times != 0.0 {
                row.iter_mut().zip(&line).for_each(|(a, b)| *a -= times * b);
                row[enter] = 0.0;
            }
        }
        held[leave] = enter;
    }
    let mut place = vec![0.0; size];
    for (line, &at) in lines.iter().zip(&held) {
        if at < size {
            place[at] = line[last].max(0.0);
        }
    }
    let weights = left[size..last].iter().map(|left| (-left).max(0.0));
    (place, weights.collect())
}

/// What the rows add up to with these weights, below zero, after `fchem-admit` has checked it. `None` if the weights prove
/// nothing. The check does not search.
fn contradiction(family: &LinearRecipeFamily, weights: &[Rational]) -> Found<Option<Rational>> {
    let (rows, most) = family.canonical_matrix();
    match verify_farkas_certificate(family.scope_label(), &rows, &most, weights) {
        Ok(checked) => Ok(checked.dual_objective()),
        Err(why) if why.code.as_str() == DENIED => Ok(None),
        Err(why) => Err(refused(why.code.as_str(), &why.reason)),
    }
}

impl Space {
    fn family(&self) -> Found<LinearRecipeFamily> {
        let rows = self.rows.iter().enumerate().map(|(at, row)| {
            LinearConstraint::new(
                ConstraintId::new(at.to_string())?,
                row.of.clone(),
                row.at_most,
            )
        });
        rows.collect::<Result<_, _>>()
            .and_then(|rows| LinearRecipeFamily::new(SCOPE, self.ingredients.clone(), rows))
            .map_err(|why| refused(why.code.as_str(), &why.reason))
    }

    /// These limits and one more.
    pub fn with(&self, row: Row) -> Self {
        let mut space = self.clone();
        space.rows.push(row);
        space
    }

    /// Whether `mix` is a recipe that meets every limit, by the check of `fchem-admit`, with something of every divisor.
    fn meets(&self, mix: &[Rational]) -> Found<bool> {
        let family = self.family()?;
        let (rows, most) = family.canonical_matrix();
        match verify_primal_simplex(family.scope_label(), &rows, &most, mix) {
            Ok(_) => {}
            Err(why) if why.code.as_str() == DENIED => return Ok(false),
            Err(why) => return Err(refused(why.code.as_str(), &why.reason)),
        }
        for divisor in &self.divisors {
            if sum(divisor, mix)?.is_zero() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Each row as a sum that may not be above zero, in floating-point numbers of at most 1, and what they were divided by.
    fn lines(&self) -> Found<Vec<(Vec<f64>, f64)>> {
        let ones = vec![Rational::ONE; self.ingredients.len()];
        let line = |row: &Row| {
            let line = floats(&less(&row.of, row.at_most, &ones)?);
            let scale = largest(&line);
            let scale = if scale > 0.0 { scale } else { 1.0 };
            Ok((line.iter().map(|each| each / scale).collect(), scale))
        };
        self.rows.iter().map(line).collect()
    }

    /// Look for the recipe with the least of a sum.
    fn search(&self, of: &[f64]) -> Found<Hit> {
        let lines = self.lines()?;
        let most = of.iter().copied().fold(f64::MIN, f64::max);
        let span = most - of.iter().copied().fold(f64::MAX, f64::min);
        let span = if span > 0.0 { span } else { 1.0 };
        // Every ingredient gains something, so the search ends with a whole recipe wherever there is one.
        let gain: Vec<f64> = of.iter().map(|each| 1.0 + (most - each) / span).collect();
        let mut rows: Vec<Vec<f64>> = lines.iter().map(|(line, _)| line.clone()).collect();
        rows.push(vec![1.0; of.len()]);
        let mut room = vec![0.0; lines.len()];
        room.push(1.0);
        let (mix, weights) = climb(&rows, &room, &gain);
        let weights = weights.iter().zip(&lines);
        let weights = weights
            .map(|(weight, (_, scale))| decimal(weight * span / scale, 1e-10 * span / scale))
            .collect::<Found<_>>()?;
        Ok(Hit { mix, weights })
    }

    /// Add the rows up with these weights. If that rules every recipe out, this is how far below zero the sum is.
    fn ruled_out(&self, weights: &[Rational]) -> Found<Option<Rational>> {
        let mut total = vec![Rational::ZERO; self.ingredients.len()];
        for (row, weight) in self.rows.iter().zip(weights) {
            total = less(&total, weight.checked_neg()?, &row.of)?;
        }
        // The shares of a recipe add up to 1 and none is negative. These rows take the rest of the weights.
        let least = total.iter().min().copied().unwrap_or(Rational::ZERO);
        let mut all = weights.to_vec();
        all.push(least.checked_neg()?.max(Rational::ZERO));
        all.push(least.max(Rational::ZERO));
        for each in total {
            all.push(each.checked_sub(least)?);
        }
        contradiction(&self.family()?, &all)
    }

    /// A value that no recipe is below, proven with these weights.
    fn proven(&self, of: &[Rational], weights: &[Rational]) -> Found<Rational> {
        // No mixture has less than its lowest ingredient. So this wish is out of reach, and the proof says by how much.
        let least = of.iter().min().copied().unwrap_or(Rational::ZERO);
        let asked = least.checked_sub(Rational::ONE)?;
        let mut weights = weights.to_vec();
        weights.push(Rational::ONE);
        let wish = Row {
            of: of.to_vec(),
            at_most: asked,
        };
        match self.with(wish).ruled_out(&weights)? {
            Some(below) => Ok(asked.checked_sub(below)?.max(least)),
            None => Ok(least),
        }
    }

    /// A value that no recipe is below. It is the lowest one, but for the rounding of the proof.
    pub fn floor(&self, of: &[Rational]) -> Found<Rational> {
        self.proven(of, &self.search(&floats(of))?.weights)
    }

    /// `mix` with this many decimals, if it then meets every limit. One ingredient takes what the rounding leaves.
    fn rounded(&self, mix: &[f64], places: u32) -> Found<Option<Mix>> {
        let unit = 10_i128.pow(places);
        let whole = mix
            .iter()
            .map(|share| (share.max(0.0) * unit as f64).round() as i128);
        let whole: Vec<i128> = whole.collect();
        let left = unit - whole.iter().sum::<i128>();
        let mut order: Vec<usize> = (0..whole.len()).collect();
        order.sort_by_key(|&at| std::cmp::Reverse(whole[at]));
        for at in order {
            let mut whole = whole.clone();
            whole[at] += left;
            if whole[at] < 0 {
                continue;
            }
            let shares = whole.into_iter().map(|count| Rational::new(count, unit));
            let mix = shares.collect::<Result<Mix, _>>()?;
            if self.meets(&mix)? {
                return Ok(Some(mix));
            }
            if left == 0 {
                break;
            }
        }
        Ok(None)
    }

    /// `mix` with as few decimals as meet every limit. The first try has two decimals of a percent.
    pub fn shortest(&self, mix: &[f64]) -> Found<Option<Mix>> {
        for places in [4, 5, 6, 7, 8, 10, 12] {
            if let Some(mix) = self.rounded(mix, places)? {
                return Ok(Some(mix));
            }
        }
        Ok(None)
    }

    /// Keep away from every limit, and from a zero under a ratio, as far as possible. Where limits leave no room between them,
    /// such as a fixed amount of water, keep away from the others.
    fn middle(&self) -> Found<(Vec<f64>, f64)> {
        let size = self.ingredients.len();
        let mut lines: Vec<Vec<f64>> = self.lines()?.into_iter().map(|(line, _)| line).collect();
        for divisor in &self.divisors {
            let line = floats(divisor);
            let scale = largest(&line);
            lines.push(line.iter().map(|each| -each / scale).collect());
        }
        let mut tight = vec![false; lines.len()];
        loop {
            // The last unknown is the distance. It is at most the sum of the shares, which is at most 1.
            let mut rows = lines.clone();
            for (row, tight) in rows.iter_mut().zip(&tight) {
                row.push(if *tight { 0.0 } else { 1.0 });
            }
            let mut whole = vec![-1.0; size];
            whole.push(1.0);
            rows.push(whole);
            let mut whole = vec![1.0; size];
            whole.push(0.0);
            rows.push(whole);
            let mut most = vec![0.0; lines.len() + 1];
            most.push(1.0);
            let mut gain = vec![1e-3; size];
            gain.push(1.0);
            let (mut mix, weights) = climb(&rows, &most, &gain);
            let margin = mix.pop().unwrap_or_default();
            if margin > 1e-10 {
                return Ok((mix, margin));
            }
            let mut more = false;
            for (tight, weight) in tight.iter_mut().zip(weights) {
                more |= !*tight && weight > 1e-6;
                *tight |= weight > 1e-6;
            }
            if !more {
                return Ok((mix, 0.0));
            }
        }
    }

    /// Whether these rows alone have no recipe in common.
    fn no_recipe(&self, rows: &[usize]) -> Found<bool> {
        let space = Self {
            ingredients: self.ingredients.clone(),
            rows: rows.iter().map(|&row| self.rows[row].clone()).collect(),
            divisors: Vec::new(),
        };
        let hit = space.search(&vec![0.0; self.ingredients.len()])?;
        Ok(space.ruled_out(&hit.weights)?.is_some())
    }

    /// The rows of a proof that there is no recipe, without those that it does not need.
    fn conflict(&self, weights: &[Rational]) -> Found<Option<Vec<usize>>> {
        let used = weights.iter().enumerate();
        let used = used.filter(|(_, weight)| !weight.is_zero());
        let mut rows: Vec<usize> = used.map(|(row, _)| row).collect();
        if rows.is_empty() || !self.no_recipe(&rows)? {
            return Ok(None);
        }
        let mut at = 0;
        while rows.len() > 1 && at < rows.len() {
            let mut fewer = rows.clone();
            fewer.remove(at);
            if self.no_recipe(&fewer)? {
                rows = fewer;
            } else {
                at += 1;
            }
        }
        Ok(Some(rows))
    }

    pub fn answer(&self) -> Found<Answer> {
        let hit = self.search(&vec![0.0; self.ingredients.len()])?;
        if hit.mix.iter().sum::<f64>() < 0.5
            && let Some(rows) = self.conflict(&hit.weights)?
        {
            return Ok(Answer::Conflict(rows));
        }
        let (mix, margin) = self.middle()?;
        if let Some(recipe) = self.shortest(&mix)? {
            return Ok(Answer::Recipes(Middle {
                recipe,
                mix,
                margin,
            }));
        }
        for divisor in &self.divisors {
            if self.floor(&negative(divisor)?)?.is_zero() {
                return Ok(Answer::Zero);
            }
        }
        Ok(Answer::Unclear)
    }

    /// The lowest value of a sum, with a recipe accepted by `accept`. `None` if no such recipe was found.
    pub fn lowest_where(
        &self,
        of: &[Rational],
        middle: &Middle,
        accept: impl Fn(Rational, &Mix) -> Found<bool>,
    ) -> Found<Option<End>> {
        let numbers = floats(of);
        let hit = self.search(&numbers)?;
        let value = self.proven(of, &hit.weights)?;
        for places in [6_i32, 8, 10, 12] {
            // Far enough from the edge for the rounding, where there is room.
            let away = 4.0 * 10_f64.powi(-places) * numbers.len() as f64;
            let step = if middle.margin > away {
                away / middle.margin
            } else {
                0.0
            };
            let each = hit.mix.iter().zip(&middle.mix);
            let mix: Vec<f64> = each.map(|(end, mid)| end + step * (mid - end)).collect();
            if let Some(mix) = self.rounded(&mix, places.unsigned_abs())?
                && accept(value, &mix)?
            {
                return Ok(Some(End { value, mix }));
            }
        }
        Ok(None)
    }

    /// The lowest value of a sum, with a recipe that comes within a hundred-thousandth of the largest number in the sum.
    /// `None` if no such recipe was found.
    pub fn lowest(&self, of: &[Rational], middle: &Middle) -> Found<Option<End>> {
        let near = 1e-5 * largest(&floats(of));
        self.lowest_where(of, middle, |value, mix| {
            Ok(float(sum(of, mix)?.checked_sub(value)?) <= near)
        })
    }

    /// A value that no recipe's `over / under` is below, or above for `highest`, and that recipes come very close to.
    ///
    /// For the ratio r of one recipe, `over - r under` is below zero exactly for recipes with a lower ratio. So the recipe
    /// with the least of it is the next one to try, until there is no lower one (Dinkelbach's method).
    pub fn ratio(
        &self,
        over: &[Rational],
        under: &[Rational],
        highest: bool,
        middle: &Middle,
    ) -> Found<Option<Rational>> {
        let (up, down) = (floats(over), floats(under));
        let sign = if highest { -1.0 } else { 1.0 };
        let start = floats(&middle.recipe);
        let den_mid = dot(&down, &start);
        let middle_ratio = if sum(over, &middle.recipe)?.is_zero() {
            0.0
        } else {
            dot(&up, &start) / den_mid
        };
        let span = largest(&up) / den_mid;
        let mut ratio = middle_ratio;
        for _ in 0..64 {
            let each = up.iter().zip(&down);
            let of: Vec<f64> = each.map(|(up, down)| sign * (up - ratio * down)).collect();
            let mix = self.search(&of)?.mix;
            let next = dot(&up, &mix) / dot(&down, &mix);
            let tol = 1e-13 * ratio.abs().max(next.abs()) + 1e-15 * span;
            let better = sign * (ratio - next) > tol;
            if !next.is_finite() || !better {
                break;
            }
            ratio = next;
        }
        let proves = |bound: Rational| -> Found<bool> {
            let of = less(over, bound, under)?;
            let of = if highest { negative(&of)? } else { of };
            Ok(!self.floor(&of)?.is_negative())
        };
        let mut scale = ratio.abs().max(middle_ratio.abs());
        if scale == 0.0 || scale <= 1e-15 * span {
            scale = span;
        }
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        if ratio.abs() <= 1e-12 * scale && proves(Rational::ZERO)? {
            return Ok(Some(Rational::ZERO));
        }
        for share in [1e-10, 1e-9, 1e-8, 1e-7] {
            let bound = signed_decimal(ratio - sign * share * scale, share * scale / 4.0)?;
            if proves(bound)? {
                return Ok(Some(bound));
            }
        }
        Ok(None)
    }

    /// A recipe between all of these, so that it keeps away from the edges where it can.
    pub fn between(&self, middle: &Middle, ends: &[&Mix]) -> Found<Mix> {
        let parts = (ends.len() + 1) as f64;
        let mut mean = middle.mix.clone();
        for end in ends {
            mean.iter_mut()
                .zip(floats(end))
                .for_each(|(mean, end)| *mean += end);
        }
        mean.iter_mut().for_each(|share| *share /= parts);
        Ok(self
            .shortest(&mean)?
            .unwrap_or_else(|| middle.recipe.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Space {
        fn without(&self, row: usize) -> Self {
            let mut space = self.clone();
            space.rows.remove(row);
            space
        }
    }

    fn whole(numbers: &[i128]) -> Vec<Rational> {
        numbers.iter().copied().map(Rational::integer).collect()
    }

    fn row(of: &[i128], at_most: i128) -> Row {
        Row {
            of: whole(of),
            at_most: Rational::integer(at_most),
        }
    }

    /// At least 60% of the first and at least 50% of the second ingredient.
    fn impossible() -> Space {
        Space {
            ingredients: vec!["a".to_owned(), "b".to_owned()],
            rows: vec![row(&[-100, 0], -60), row(&[0, -100], -50)],
            divisors: Vec::new(),
        }
    }

    #[test]
    fn a_changed_proof_is_refused() {
        let space = impossible();
        let family = space.family().unwrap();
        // 100 a + 100 b >= 110 against a + b <= 1, which counts 100 times.
        let weights = whole(&[1, 1, 100, 0, 0, 0]);
        let below = contradiction(&family, &weights).unwrap();
        assert_eq!(below, Some(Rational::integer(-10)));
        for at in 0..weights.len() {
            let mut changed = weights.clone();
            changed[at] = changed[at].checked_add(Rational::ONE).unwrap();
            assert_eq!(contradiction(&family, &changed).unwrap(), None, "{at}");
        }
        assert_eq!(contradiction(&family, &whole(&[0; 6])).unwrap(), None);
        // The proof belongs to these limits only.
        let mut wider = space.clone();
        wider.rows[0].at_most = Rational::integer(-50);
        let family = wider.family().unwrap();
        assert_eq!(contradiction(&family, &weights).unwrap(), None);
    }

    #[test]
    fn wrong_weights_prove_less_and_nothing_false() {
        // At least 60% of a. The lowest share of a is 60, and the highest share of b is 40.
        let space = impossible().without(1);
        let (a, b) = (whole(&[100, 0]), whole(&[0, -100]));
        for (weight, least_a, least_b) in [(0, 0, -100), (1, 60, -40), (2, 20, -80), (9, 0, -100)] {
            let weights = whole(&[weight]);
            let floor = |of: &[Rational]| space.proven(of, &weights).unwrap();
            assert_eq!(floor(&a), Rational::integer(least_a), "{weight}");
            assert_eq!(floor(&b), Rational::integer(least_b), "{weight}");
        }
        assert_eq!(space.floor(&a).unwrap(), Rational::integer(60));
        assert_eq!(space.floor(&b).unwrap(), Rational::integer(-40));
    }

    #[test]
    fn a_recipe_outside_the_limits_is_not_one() {
        let space = impossible().without(1);
        let mix = |a, b| [Rational::new(a, 10).unwrap(), Rational::new(b, 10).unwrap()];
        assert!(space.meets(&mix(6, 4)).unwrap());
        // Too little of `a`, more than the whole, and less than nothing.
        for mix in [mix(5, 5), mix(7, 4), mix(11, -1)] {
            assert!(!space.meets(&mix).unwrap());
        }
        let mut divided = space;
        divided.divisors.push(whole(&[0, 1]));
        assert!(divided.meets(&mix(6, 4)).unwrap());
        assert!(!divided.meets(&mix(10, 0)).unwrap());
    }

    #[test]
    fn a_point_a_conflict_and_a_third_are_told_apart() {
        // 60% and 40% fit in one point, 60% and 50% do not.
        let mut space = impossible();
        assert!(matches!(space.answer().unwrap(), Answer::Conflict(rows) if rows == [0, 1]));
        space.rows[1].at_most = Rational::integer(-40);
        let Answer::Recipes(middle) = space.answer().unwrap() else {
            panic!("60 and 40 make 100");
        };
        let tenth = |count| Rational::new(count, 10).unwrap();
        assert_eq!(middle.recipe, [tenth(6), tenth(4)]);
        // A third has no decimals, so no recipe with decimals meets it from both sides.
        space.rows = vec![row(&[3, 0], 1), row(&[-3, 0], -1)];
        assert!(matches!(space.answer().unwrap(), Answer::Unclear));
        // Without the first ingredient, nothing is left to divide by.
        space.rows = vec![row(&[1, 0], 0)];
        space.divisors.push(whole(&[1, 0]));
        assert!(matches!(space.answer().unwrap(), Answer::Zero));
    }

    #[test]
    fn numbers_that_get_too_long_are_not_a_fault() {
        let long = Rational::new(1, i128::MAX).unwrap();
        let mut space = impossible().without(1);
        space.rows[0].of = vec![long, Rational::new(1, i128::MAX - 1).unwrap()];
        space.rows[0].at_most = Rational::ONE;
        // Every recipe needs both ingredients, so checking any recipe combines both denominators and overflows.
        space.rows.push(row(&[-10, 0], -1));
        space.rows.push(row(&[0, -10], -1));
        assert_eq!(space.answer().err().unwrap().code, TOO_LONG);
    }

    #[test]
    fn rounding_goes_outward() {
        let third = Rational::new(1, 3).unwrap();
        let hundredths = |count| Rational::new(count, 100).unwrap();
        assert_eq!(outward(third, 2, false).unwrap(), hundredths(33));
        assert_eq!(outward(third, 2, true).unwrap(), hundredths(34));
        let minus = third.checked_neg().unwrap();
        assert_eq!(outward(minus, 2, false).unwrap(), hundredths(-34));
        assert_eq!(outward(hundredths(7), 2, true).unwrap(), hundredths(7));
    }

    #[test]
    fn zero_and_negative_ratios_are_bounded_outwards() {
        // 0.1 <= a <= 0.6, so b = 1 - a lies in [0.4, 0.9] and is strictly positive.
        let space = Space {
            ingredients: vec!["a".to_owned(), "b".to_owned()],
            rows: vec![row(&[-10, 0], -1), row(&[10, 0], 6)],
            divisors: vec![whole(&[0, 1])],
        };
        let Answer::Recipes(middle) = space.answer().unwrap() else {
            panic!("feasible interval");
        };
        let under = whole(&[0, 1]);

        // (a - b) / b spans [-8/9, 1/2].
        let mixed = whole(&[1, -1]);
        let lo = space
            .ratio(&mixed, &under, false, &middle)
            .unwrap()
            .unwrap();
        let hi = space.ratio(&mixed, &under, true, &middle).unwrap().unwrap();
        let exact_lo = Rational::new(-8, 9).unwrap();
        let exact_hi = Rational::new(1, 2).unwrap();
        assert!(
            lo <= exact_lo && float(exact_lo.checked_sub(lo).unwrap()) < 1e-6,
            "{lo}"
        );
        assert!(
            hi >= exact_hi && float(hi.checked_sub(exact_hi).unwrap()) < 1e-6,
            "{hi}"
        );

        // (-a - b) / b = -1/b spans [-5/2, -10/9] (strictly negative).
        let neg = whole(&[-1, -1]);
        let lo = space.ratio(&neg, &under, false, &middle).unwrap().unwrap();
        let hi = space.ratio(&neg, &under, true, &middle).unwrap().unwrap();
        let exact_lo = Rational::new(-5, 2).unwrap();
        let exact_hi = Rational::new(-10, 9).unwrap();
        assert!(
            lo <= exact_lo && float(exact_lo.checked_sub(lo).unwrap()) < 1e-6,
            "{lo}"
        );
        assert!(
            hi >= exact_hi && hi.is_negative() && float(hi.checked_sub(exact_hi).unwrap()) < 1e-6,
            "{hi}"
        );

        // With 0 <= a <= 0.6, a / b reaches exact 0 at a = 0.
        let zero_min = Space {
            ingredients: vec!["a".to_owned(), "b".to_owned()],
            rows: vec![row(&[10, 0], 6)],
            divisors: vec![whole(&[0, 1])],
        };
        let Answer::Recipes(mid_z) = zero_min.answer().unwrap() else {
            panic!("feasible interval");
        };
        let lo = zero_min
            .ratio(&whole(&[1, 0]), &under, false, &mid_z)
            .unwrap()
            .unwrap();
        assert_eq!(lo, Rational::ZERO);
    }
}
