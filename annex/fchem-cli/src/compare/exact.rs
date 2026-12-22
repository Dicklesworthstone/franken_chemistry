//! Exact bounds on the ratio of two quantities whose inputs are only known to lie in ranges.
//!
//! Each side is `scale · Σ upper / Σ lower`. Every term is a fixed factor times the uncertain inputs that enter it,
//! and an input enters at most one term on each side. So with the other inputs held still, each side and the ratio of
//! the two are monotone in an input, also when it enters both sides. A function that is monotone in each input alone
//! takes its extremes at corners of the box of ranges, whichever way each one pulls. That makes every bound here
//! exact. Nothing is sampled, subdivided or rounded.

use fchem_elements::{Rational, RationalInterval, Refusal};

use super::Kind;

/// One product in a sum.
#[derive(Clone, Copy, Debug)]
struct Term {
    side: usize,
    upper: bool,
    factor: Rational,
}

/// Where an input enters one side: its term, and what it multiplies it by at the low and high end of its range.
#[derive(Clone, Copy, Debug)]
pub(super) struct Share {
    pub(super) term: usize,
    pub(super) ends: [Rational; 2],
}

/// One uncertain input. A lot used on both sides has one value, so it has two shares.
#[derive(Clone, Debug)]
pub(super) struct Assay {
    pub(super) name: String,
    pub(super) kind: Kind,
    pub(super) range: RationalInterval,
    shares: [Option<Share>; 2],
}

impl Assay {
    /// `A:iso NCO content`.
    pub(super) fn label(&self) -> String {
        format!("{} {}", self.name, self.kind.name())
    }

    /// The value a fraction `f` of the way from the low to the high end, measured along what it multiplies by.
    fn value_at(&self, f: Rational) -> Result<Rational, Refusal> {
        let along = |a: Rational, b: Rational| a.checked_add(b.checked_sub(a)?.checked_mul(f)?);
        let (lo, hi) = (self.range.lo(), self.range.hi());
        if self.kind == Kind::EqWeight {
            // Equivalents go as one over the equivalent weight.
            let inverse = |v: Rational| Rational::ONE.checked_div(v);
            return inverse(along(inverse(lo)?, inverse(hi)?)?);
        }
        along(lo, hi)
    }
}

/// Which way an input's high end moves the ratio A/B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pull {
    Up,
    Down,
    /// It cannot move the ratio.
    None,
    /// It enters both sides, so the direction depends on the other inputs.
    Either,
}

/// `true` picks the high end of an input's range.
pub(super) type Corner = Vec<bool>;

/// The values of one input that settle the comparison, and whether the low and the high end are left out.
#[derive(Clone, Copy, Debug)]
pub(super) struct Settled {
    pub(super) range: RationalInterval,
    pub(super) excluded: [bool; 2],
}

/// Two sides, A and B, as functions of the uncertain inputs.
#[derive(Clone, Debug)]
pub(super) struct Problem {
    pub(super) assays: Vec<Assay>,
    /// Inputs stated as a single value.
    pub(super) exact: Vec<String>,
    scale: [Rational; 2],
    terms: Vec<Term>,
    pulls: Vec<Pull>,
}

impl Problem {
    pub(super) const fn new(scale: [Rational; 2]) -> Self {
        Self {
            assays: Vec::new(),
            exact: Vec::new(),
            scale,
            terms: Vec::new(),
            pulls: Vec::new(),
        }
    }

    /// Add a term to a side's upper or lower sum, and return its number.
    pub(super) fn term(&mut self, side: usize, upper: bool, factor: Rational) -> usize {
        self.terms.push(Term {
            side,
            upper,
            factor,
        });
        self.terms.len() - 1
    }

    /// Add an input. One with a single value becomes part of its terms' factors.
    pub(super) fn assay(
        &mut self,
        name: String,
        kind: Kind,
        range: RationalInterval,
        shares: [Option<Share>; 2],
    ) -> Result<(), Refusal> {
        let assay = Assay {
            name,
            kind,
            range,
            shares,
        };
        if range.lo() < range.hi() {
            self.assays.push(assay);
        } else {
            self.exact.push(assay.label());
            for share in shares.into_iter().flatten() {
                let factor = &mut self.terms[share.term].factor;
                *factor = factor.checked_mul(share.ends[0])?;
            }
        }
        Ok(())
    }

    /// Work out which way each input pulls. Call this once every term and input is in.
    pub(super) fn seal(mut self) -> Self {
        self.pulls = self.assays.iter().map(|assay| self.pull(assay)).collect();
        self
    }

    fn pull(&self, assay: &Assay) -> Pull {
        // Whether the high end raises its own side. `None` when it cannot move it.
        let raises = |share: Share| {
            let term = self.terms[share.term];
            (!term.factor.is_zero() && share.ends[0] != share.ends[1])
                .then(|| (share.ends[1] > share.ends[0]) == term.upper)
        };
        let whole_upper = |share: Share| {
            let term = self.terms[share.term];
            let same = |t: &&Term| t.side == term.side && t.upper;
            term.upper && self.terms.iter().filter(same).count() == 1
        };
        let towards = |up: bool| if up { Pull::Up } else { Pull::Down };
        let [a, b] = assay.shares;
        match (a.and_then(raises), b.and_then(raises)) {
            (None, None) => Pull::None,
            (Some(raises_a), None) => towards(raises_a),
            (None, Some(raises_b)) => towards(!raises_b),
            // A factor of everything above the line on both sides cancels.
            (Some(_), Some(_)) if [a, b].into_iter().flatten().all(whole_upper) => Pull::None,
            (Some(_), Some(_)) => Pull::Either,
        }
    }

    /// The inputs whose pull depends on the others. Their corners are enumerated.
    pub(super) fn enumerated(&self) -> Vec<usize> {
        (0..self.assays.len())
            .filter(|&i| self.pulls[i] == Pull::Either)
            .collect()
    }

    /// The upper and lower sum of each side at a corner.
    fn sums(&self, corner: &Corner) -> Result<[[Rational; 2]; 2], Refusal> {
        let mut values: Vec<Rational> = self.terms.iter().map(|t| t.factor).collect();
        for (assay, &high) in self.assays.iter().zip(corner) {
            for share in assay.shares.into_iter().flatten() {
                let value = &mut values[share.term];
                *value = value.checked_mul(share.ends[usize::from(high)])?;
            }
        }
        let mut sums = [[Rational::ZERO; 2]; 2];
        for (term, value) in self.terms.iter().zip(values) {
            let sum = &mut sums[term.side][usize::from(!term.upper)];
            *sum = sum.checked_add(value)?;
        }
        for (side, scale) in sums.iter_mut().zip(self.scale) {
            side[0] = side[0].checked_mul(scale)?;
        }
        Ok(sums)
    }

    pub(super) fn score(&self, side: usize, corner: &Corner) -> Result<Rational, Refusal> {
        let [upper, lower] = self.sums(corner)?[side];
        upper.checked_div(lower)
    }

    /// Positive exactly when A is higher at this corner. It is affine in what each input multiplies by.
    fn lead(&self, corner: &Corner) -> Result<Rational, Refusal> {
        let [[na, da], [nb, db]] = self.sums(corner)?;
        na.checked_mul(db)?.checked_sub(nb.checked_mul(da)?)
    }

    /// Every corner that can hold the largest (or smallest) ratio while `held` stay where they are.
    pub(super) fn candidates(&self, largest: bool, held: &[(usize, bool)]) -> Vec<Corner> {
        let mut base: Corner = self
            .pulls
            .iter()
            .map(|pull| (*pull == Pull::Up) == largest)
            .collect();
        for &(i, high) in held {
            base[i] = high;
        }
        let free: Vec<usize> = self
            .enumerated()
            .into_iter()
            .filter(|i| held.iter().all(|(h, _)| h != i))
            .collect();
        (0..1_usize << free.len())
            .map(|bits| {
                let mut corner = base.clone();
                for (place, &i) in free.iter().enumerate() {
                    corner[i] = bits >> place & 1 == 1;
                }
                corner
            })
            .collect()
    }

    /// The exact largest or smallest ratio, and a corner that attains it.
    pub(super) fn extreme(
        &self,
        largest: bool,
        held: &[(usize, bool)],
    ) -> Result<(Rational, Corner), Refusal> {
        let mut found = Vec::new();
        for corner in self.candidates(largest, held) {
            let ratio = self
                .score(0, &corner)?
                .checked_div(self.score(1, &corner)?)?;
            found.push((ratio, corner));
        }
        // There is always at least one candidate.
        let mut best = found.swap_remove(0);
        for (ratio, corner) in found {
            if (ratio > best.0) == largest && ratio != best.0 {
                best = (ratio, corner);
            }
        }
        Ok(best)
    }

    /// The exact range of the ratio.
    pub(super) fn ratio(&self) -> Result<RationalInterval, Refusal> {
        RationalInterval::new(self.extreme(false, &[])?.0, self.extreme(true, &[])?.0)
    }

    /// One side's own exact range, whatever the other does.
    pub(super) fn range(&self, side: usize) -> Result<RationalInterval, Refusal> {
        let at = |largest: bool| {
            let corner: Corner = self
                .assays
                .iter()
                .map(|assay| {
                    assay.shares[side].is_some_and(|share| {
                        let more = share.ends[1] > share.ends[0];
                        (more == self.terms[share.term].upper) == largest
                    })
                })
                .collect();
            self.score(side, &corner)
        };
        RationalInterval::new(at(false)?, at(true)?)
    }

    /// Bounds on A minus B, and whether they are attained.
    pub(super) fn difference(&self) -> Result<(RationalInterval, bool), Refusal> {
        if self.enumerated().is_empty() {
            // Every input pulls each side one way, except a factor common to both, which multiplies the difference.
            let mut ends = Vec::new();
            for largest in [false, true] {
                for high in [false, true] {
                    let mut corner = self.candidates(largest, &[]).swap_remove(0);
                    for (place, pull) in corner.iter_mut().zip(&self.pulls) {
                        if *pull == Pull::None {
                            *place = high;
                        }
                    }
                    ends.push(
                        self.score(0, &corner)?
                            .checked_sub(self.score(1, &corner)?)?,
                    );
                }
            }
            ends.sort_unstable();
            return Ok((RationalInterval::new(ends[0], ends[3])?, true));
        }
        // Three bounds that each hold. Their overlap does too.
        let one = RationalInterval::point(Rational::ONE);
        let (a, b, ratio) = (self.range(0)?, self.range(1)?, self.ratio()?);
        let bounds = [
            a.checked_sub(b)?,
            b.checked_mul(ratio.checked_sub(one)?)?,
            a.checked_mul(one.checked_sub(one.checked_div(ratio)?)?)?,
        ];
        let lo = bounds
            .iter()
            .map(|b| b.lo())
            .fold(bounds[0].lo(), Rational::max);
        let hi = bounds
            .iter()
            .map(|b| b.hi())
            .fold(bounds[0].hi(), Rational::min);
        Ok((RationalInterval::new(lo, hi)?, false))
    }

    /// The values of input `k` for which A (or B) is higher whatever the other inputs turn out to be.
    ///
    /// For each corner of the others the lead is affine in what `k` multiplies by. So each condition is a half-line,
    /// and together they are one interval with exact ends. An end is excluded when the lead can be zero there.
    pub(super) fn settled(&self, k: usize, a_higher: bool) -> Result<Option<Settled>, Refusal> {
        let assay = &self.assays[k];
        let (mut from, mut to) = (assay.range.lo(), assay.range.hi());
        let mut excluded = [false; 2];
        for low in self.candidates(!a_higher, &[(k, false)]) {
            let mut high = low.clone();
            high[k] = true;
            let sign = |lead: Rational| {
                if a_higher {
                    Ok(lead)
                } else {
                    lead.checked_neg()
                }
            };
            let (p, q) = (sign(self.lead(&low)?)?, sign(self.lead(&high)?)?);
            match (p > Rational::ZERO, q > Rational::ZERO) {
                (true, true) => {}
                (false, false) => return Ok(None),
                (at_low, _) => {
                    let root = assay.value_at(p.checked_div(p.checked_sub(q)?)?)?;
                    if at_low {
                        to = to.min(root);
                        excluded[1] = true;
                    } else {
                        from = from.max(root);
                        excluded[0] = true;
                    }
                }
            }
        }
        if from < to {
            let range = RationalInterval::new(from, to)?;
            Ok(Some(Settled { range, excluded }))
        } else {
            Ok(None)
        }
    }

    /// Pairs of inputs that could settle the comparison when no single one can, and pairs left undecided.
    pub(super) fn pairs(&self) -> Result<[Vec<String>; 2], Refusal> {
        let mut could = Vec::new();
        let mut open = Vec::new();
        for i in 0..self.assays.len() {
            for j in i + 1..self.assays.len() {
                let mut works = false;
                for corner in 0..4 {
                    let held = [(i, corner & 1 == 1), (j, corner & 2 == 2)];
                    works |= self.extreme(false, &held)?.0 > Rational::ONE
                        || self.extreme(true, &held)?.0 < Rational::ONE;
                }
                let name = format!("{} and {}", self.assays[i].label(), self.assays[j].label());
                if works {
                    could.push(name);
                } else if [i, j].iter().any(|&k| self.pulls[k] == Pull::Either) {
                    // Such an input may do its best inside its range, where no corner looks.
                    open.push(name);
                }
            }
        }
        Ok([could, open])
    }
}
