//! Exact bounds on the ratio of two quantities whose inputs are only known to lie in ranges.
//!
//! Each side is `scale · Σ upper / Σ lower`. Every term is a fixed factor times the uncertain inputs that enter it,
//! and an input enters at most one term on each side. So with the other inputs held still, each side and the ratio of
//! the two are monotone in an input, also when it enters both sides. A function that is monotone in each input alone
//! takes its extremes at corners of the box of ranges, whichever way each one pulls. That makes every bound here
//! exact. Nothing is sampled or subdivided.
//!
//! A dose that is worked out from an index is a fraction of about twenty digits. A ratio multiplies four sums of such
//! numbers, which `i128` cannot hold. [`Problem::rounded`] is for that case: it rounds every sum at a corner so that the
//! ratio there can only come out too high, or only too low. The exact extremes are at corners, so rounded bounds
//! enclose them.

use fchem_elements::{Rational, RationalInterval, Refusal};

use super::Kind;

/// The largest term of a rounded sum has at least this many steps. A recipe has at most 64 slots with two terms each, so a
/// sum is off by less than one part in 10^10.
pub(super) const STEPS: i128 = 10_000_000_000_000;

/// Decimal digits of a number, one after the other. The number times a power of ten may not fit into `i128`.
struct Digits {
    whole: i128,
    rest: i128,
    denominator: i128,
}

impl Digits {
    fn of(value: Rational) -> Self {
        let (n, d) = (value.numerator(), value.denominator());
        Self {
            whole: n.div_euclid(d),
            rest: n.rem_euclid(d),
            denominator: d,
        }
    }

    fn advance(&mut self) -> Result<(), Refusal> {
        // `Rational` turns an overflow into its typed refusal.
        let ten = Rational::integer(10);
        let rest = Rational::integer(self.rest).checked_mul(ten)?.numerator();
        self.whole = Rational::integer(self.whole)
            .checked_mul(ten)?
            .checked_add(Rational::integer(rest / self.denominator))?
            .numerator();
        self.rest = rest % self.denominator;
        Ok(())
    }
}

/// The sum of terms that are not negative. Each is rounded up, or each down, to one grid of decimals on which the largest
/// term has at least `steps` steps.
pub(super) fn rounded_sum(terms: &[Rational], steps: i128, up: bool) -> Result<Rational, Refusal> {
    let Some(largest) = terms.iter().max().filter(|term| !term.is_zero()) else {
        return Ok(Rational::ZERO);
    };
    let (mut digits, mut places, mut unit) = (Digits::of(*largest), 0, Rational::ONE);
    while digits.whole < steps {
        digits.advance()?;
        places += 1;
        unit = unit.checked_mul(Rational::integer(10))?;
    }
    let mut sum = Rational::ZERO;
    for term in terms {
        let mut digits = Digits::of(*term);
        for _ in 0..places {
            digits.advance()?;
        }
        sum = sum
            .checked_add(Rational::integer(digits.whole))?
            .checked_add(Rational::integer(i128::from(up && digits.rest != 0)))?;
    }
    sum.checked_div(unit)
}

/// One number rounded up or down to at least thirteen digits.
fn shortened(value: Rational, up: bool) -> Result<Rational, Refusal> {
    rounded_sum(&[value], STEPS, up)
}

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
    /// Whether the sums are rounded, because their exact fractions are too long.
    pub(super) rounded: bool,
}

impl Problem {
    pub(super) const fn new(scale: [Rational; 2]) -> Self {
        Self {
            assays: Vec::new(),
            exact: Vec::new(),
            scale,
            terms: Vec::new(),
            pulls: Vec::new(),
            rounded: false,
        }
    }

    /// The same problem with rounded sums. Its bounds enclose the exact ones, and what it settles is settled.
    pub(super) fn rounded(mut self) -> Self {
        self.rounded = true;
        self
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

    /// The upper and lower sum of each side at a corner. Rounded ones give a ratio A/B that is not below the exact ratio
    /// if `up`, and not above it otherwise.
    fn sums(&self, corner: &Corner, up: bool) -> Result<[[Rational; 2]; 2], Refusal> {
        let mut values: Vec<Rational> = self.terms.iter().map(|t| t.factor).collect();
        for (assay, &high) in self.assays.iter().zip(corner) {
            for share in assay.shares.into_iter().flatten() {
                let value = &mut values[share.term];
                *value = value.checked_mul(share.ends[usize::from(high)])?;
            }
        }
        let mut parts: [[Vec<Rational>; 2]; 2] = Default::default();
        for (term, value) in self.terms.iter().zip(values) {
            parts[term.side][usize::from(!term.upper)].push(value);
        }
        let mut sums = [[Rational::ZERO; 2]; 2];
        for side in 0..2 {
            for part in 0..2 {
                let terms = &parts[side][part];
                sums[side][part] = if self.rounded {
                    // The ratio grows with A's upper sum and with B's lower one.
                    rounded_sum(terms, STEPS, up == (side == part))?
                } else {
                    let add = |sum: Rational, term: &Rational| sum.checked_add(*term);
                    terms.iter().try_fold(Rational::ZERO, add)?
                };
            }
        }
        for (side, scale) in sums.iter_mut().zip(self.scale) {
            side[0] = side[0].checked_mul(scale)?;
        }
        Ok(sums)
    }

    /// One side's score at a corner. `up` is the way that rounding moves the ratio A/B, not this score.
    pub(super) fn score(
        &self,
        side: usize,
        corner: &Corner,
        up: bool,
    ) -> Result<Rational, Refusal> {
        let [upper, lower] = self.sums(corner, up)?[side];
        upper.checked_div(lower)
    }

    /// Positive exactly when A is higher at this corner. It is affine in what each input multiplies by.
    fn lead(&self, corner: &Corner, up: bool) -> Result<Rational, Refusal> {
        let [[na, da], [nb, db]] = self.sums(corner, up)?;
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

    /// The exact largest or smallest ratio, and a corner that attains it. A rounded one is rounded outwards.
    pub(super) fn extreme(
        &self,
        largest: bool,
        held: &[(usize, bool)],
    ) -> Result<(Rational, Corner), Refusal> {
        self.best(largest, held, largest)
    }

    /// Whether the sums are rounded and the exact range of the ratio may end at 1, or on the other side of it.
    pub(super) fn hides_a_verdict(&self) -> Result<bool, Refusal> {
        let inside = |largest: bool| Ok::<_, Refusal>(self.best(largest, &[], !largest)?.0);
        Ok(self.rounded && !(inside(false)? < Rational::ONE && Rational::ONE < inside(true)?))
    }

    fn best(
        &self,
        largest: bool,
        held: &[(usize, bool)],
        up: bool,
    ) -> Result<(Rational, Corner), Refusal> {
        let mut found = Vec::new();
        for corner in self.candidates(largest, held) {
            let ratio = self
                .score(0, &corner, up)?
                .checked_div(self.score(1, &corner, up)?)?;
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
            // B's own score is the larger one where the ratio is the smaller one.
            self.score(side, &corner, largest == (side == 0))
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
                        self.score(0, &corner, largest)?
                            .checked_sub(self.score(1, &corner, largest)?)?,
                    );
                }
            }
            ends.sort_unstable();
            return Ok((RationalInterval::new(ends[0], ends[3])?, !self.rounded));
        }
        // Three bounds that each hold. Their overlap does too.
        let one = RationalInterval::point(Rational::ONE);
        let short = |range: RationalInterval| {
            if self.rounded {
                RationalInterval::new(shortened(range.lo(), false)?, shortened(range.hi(), true)?)
            } else {
                Ok(range)
            }
        };
        let (a, b, ratio) = (
            short(self.range(0)?)?,
            short(self.range(1)?)?,
            short(self.ratio()?)?,
        );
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
            // Rounding may only take values away from the ones that settle it.
            let up = !a_higher;
            let (p, q) = (sign(self.lead(&low, up)?)?, sign(self.lead(&high, up)?)?);
            match (p > Rational::ZERO, q > Rational::ZERO) {
                (true, true) => {}
                (false, false) => return Ok(None),
                (at_low, _) => {
                    let along = p.checked_div(p.checked_sub(q)?)?;
                    let root = if self.rounded {
                        let value = assay.value_at(shortened(along, !at_low)?)?;
                        shortened(value, !at_low)?
                    } else {
                        assay.value_at(along)?
                    };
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

#[cfg(test)]
mod tests {
    use super::*;

    fn number(text: &str) -> Rational {
        text.parse().unwrap()
    }

    #[test]
    fn a_rounded_sum_encloses_the_exact_one() {
        // 1/3 + 2/7 + 5/1000003 = 0.6190526189...
        let terms = ["1/3", "2/7", "5/1000003"].map(number);
        let exact = terms
            .iter()
            .fold(Rational::ZERO, |sum, term| sum.checked_add(*term).unwrap());
        let [down, up] = [false, true].map(|up| rounded_sum(&terms, STEPS, up).unwrap());
        assert!(down < exact && exact < up);
        let width = up.checked_sub(down).unwrap();
        assert!(width <= number("3/10000000000000"), "{width}");
        // A number that fits the grid stays what it is.
        let plain = ["12.5", "0.25", "0"].map(number);
        for up in [false, true] {
            assert_eq!(rounded_sum(&plain, STEPS, up).unwrap(), number("12.75"));
            assert_eq!(rounded_sum(&[], STEPS, up).unwrap(), Rational::ZERO);
            assert_eq!(
                rounded_sum(&[Rational::ZERO], STEPS, up).unwrap(),
                Rational::ZERO
            );
        }
        // The product with a power of ten would not fit, but its digits do.
        let long = Rational::new(i128::MAX / 100, i128::MAX / 100 - 1).unwrap();
        let [down, up] = [false, true].map(|up| rounded_sum(&[long], STEPS, up).unwrap());
        assert_eq!((down, up), (Rational::ONE, number("1.0000000000001")));
    }

    /// Two sides with an isocyanate each, two polyols of which one is a lot in common, and water.
    fn problem(draw: &mut u64) -> Problem {
        let mut below = |n: u64| {
            *draw = draw
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            i128::from((*draw >> 33) % n)
        };
        let mut problem = Problem::new([Rational::integer(100); 2]);
        let mut shares = Vec::new();
        for side in 0..2 {
            problem.term(side, false, Rational::new(below(40), 7).unwrap());
            for upper in [true, false, false] {
                shares.push(problem.term(side, upper, Rational::ONE));
            }
        }
        let mut range = |lo: i128| {
            let ends = [lo + below(30), lo + 30 + below(20)];
            RationalInterval::new(Rational::integer(ends[0]), Rational::integer(ends[1])).unwrap()
        };
        let share = |term: usize, range: RationalInterval, by: i128| {
            let by = Rational::new(by, 11).unwrap();
            Some(Share {
                term,
                ends: [range.lo(), range.hi()].map(|end| end.checked_mul(by).unwrap()),
            })
        };
        let (iso_a, iso_b, own_a, own_b, common) =
            (range(1000), range(1000), range(560), range(560), range(300));
        for (name, kind, range, shares) in [
            (
                "A:iso",
                Kind::Nco,
                iso_a,
                [share(shares[0], iso_a, 40), None],
            ),
            (
                "B:iso",
                Kind::Nco,
                iso_b,
                [None, share(shares[3], iso_b, 41)],
            ),
            (
                "A:own",
                Kind::Oh,
                own_a,
                [share(shares[1], own_a, 50), None],
            ),
            (
                "B:own",
                Kind::Oh,
                own_b,
                [None, share(shares[4], own_b, 53)],
            ),
            (
                "A+B:common",
                Kind::Oh,
                common,
                [share(shares[2], common, 30), share(shares[5], common, 23)],
            ),
        ] {
            problem.assay(name.to_owned(), kind, range, shares).unwrap();
        }
        problem.seal()
    }

    /// Two equal sides from the same lot. Exactly, they tie. Rounded, nobody can tell, and the answer must be a refusal.
    #[test]
    fn a_tie_that_rounding_hides_is_refused() {
        let lot = RationalInterval::new(number("1/3"), number("4/7")).unwrap();
        let mut problem = Problem::new([Rational::ONE; 2]);
        let mut shares = [None; 2];
        for (side, share) in shares.iter_mut().enumerate() {
            let term = problem.term(side, true, Rational::ONE);
            problem.term(side, false, number("5/11"));
            let ends = [lot.lo(), lot.hi()];
            *share = Some(Share { term, ends });
        }
        problem
            .assay("A+B:lot".to_owned(), Kind::Nco, lot, shares)
            .unwrap();
        let exact = problem.seal();
        let decide = |problem| super::super::decide(problem, super::super::Quantity::Index);
        let (_, ratio, verdict) = decide(exact.clone()).unwrap();
        assert_eq!(ratio, RationalInterval::point(Rational::ONE));
        assert!(verdict == super::super::Verdict::Equal);
        let refused = decide(exact.rounded()).unwrap_err();
        assert_eq!(refused.code, "FCHEM-NUM-OVERFLOW");
        let what = "whether both recipes have the same isocyanate index, or one of them always has the higher";
        assert!(refused.what.starts_with(what), "{}", refused.what);
        assert!(
            refused.fix.contains("`from_index`: write a number"),
            "{}",
            refused.fix
        );
    }

    /// Where the exact answer fits into `i128`, the rounded one must enclose it closely and settle nothing that it leaves open.
    #[test]
    fn rounded_answers_agree_with_exact_ones() {
        let near = Rational::new(1, 1_000_000_000).unwrap();
        let encloses = |outer: RationalInterval, inner: RationalInterval, what: &str| {
            let room = near.checked_mul(Rational::integer(200)).unwrap();
            let below = inner.lo().checked_sub(outer.lo()).unwrap();
            let above = outer.hi().checked_sub(inner.hi()).unwrap();
            assert!(
                below >= Rational::ZERO && above >= Rational::ZERO,
                "{what}: {outer} {inner}"
            );
            assert!(below < room && above < room, "{what}: {outer} {inner}");
        };
        let (mut draw, mut settled, mut open) = (0xcc1e_2026_1224, 0, 0);
        for _ in 0..300 {
            let exact = problem(&mut draw);
            let rounded = exact.clone().rounded();
            encloses(rounded.ratio().unwrap(), exact.ratio().unwrap(), "ratio");
            for side in 0..2 {
                encloses(
                    rounded.range(side).unwrap(),
                    exact.range(side).unwrap(),
                    "side",
                );
            }
            encloses(
                rounded.difference().unwrap().0,
                exact.difference().unwrap().0,
                "difference",
            );
            // The question only matters if the range holds 1, and none of these ties is close enough to hide.
            let ratio = rounded.ratio().unwrap();
            let holds_one = ratio.lo() <= Rational::ONE && Rational::ONE <= ratio.hi();
            assert_eq!(rounded.hides_a_verdict().unwrap(), !holds_one, "{ratio}");
            for k in 0..exact.assays.len() {
                for a_higher in [false, true] {
                    match (
                        exact.settled(k, a_higher).unwrap(),
                        rounded.settled(k, a_higher).unwrap(),
                    ) {
                        (Some(exact), Some(rounded)) => {
                            encloses(exact.range, rounded.range, "settled");
                            assert_eq!(exact.excluded, rounded.excluded);
                            settled += 1;
                        }
                        (None, None) => open += 1,
                        other => panic!("{other:?}"),
                    }
                }
            }
            assert_eq!(rounded.pairs().unwrap(), exact.pairs().unwrap());
        }
        assert!(
            settled > 100 && open > 100,
            "{settled} settled, {open} open"
        );
    }
}
