//! Do all duties of a record hold for one and the same material (FW-81.03)?
//!
//! Each duty alone may be possible, and yet no single melting point may satisfy both. So this looks at states: one value
//! for every error of the record. An error that two inputs share is one value for both. The verdict follows plan §22.3
//! over all states in the declared ranges:
//!
//! - `Satisfied`: in every state every margin is above zero.
//! - `Violated`: in every state some margin is below zero.
//! - `Indeterminate`: both kinds of state exist, or the search could not decide some part of the ranges.
//!
//! No material freezes above its melting point. If both temperatures were measured, a state that says so is left out.
//!
//! The search covers the ranges with boxes. The table is bilinear between its points, so the least and the greatest
//! value in a box are exact, and a verdict about a box holds for each state in it. A box with no verdict is cut in two.
//! The allowance of the table widens every margin once. Nothing here is a probability.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use fchem_elements::{Rational, RationalInterval, RefusalCode, Result};

use super::{Dwell, RANGE, Standing, Study, Table, Verdict};
use crate::domain;
use crate::handoff::{Freezing, Input, Question, Resolved};

/// How many boxes one search may look at.
const MAX_BOXES: usize = 4000;
/// A side of a box is not cut below this share of an error's half-width. Exact fractions grow with every cut, and where a
/// margin only touches zero no cut ever decides.
const FINEST: i128 = 2048;
/// With more independent errors than this, not every corner is tried first.
const MAX_CORNERS: usize = 8;

/// One value that the table needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Slot {
    Melting,
    Fusion,
    Freezing,
    ReferenceMelting,
    ReferenceFusion,
}

const SLOTS: usize = 5;

/// One value for each [`Slot`], in °C or J/g.
pub type State = [Rational; SLOTS];

/// An input of the record that a measurement can settle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unsure {
    Melting,
    Fusion,
    Supercooling,
    /// The freezing temperature, if that was measured itself.
    Freezing,
    ReferenceMelting,
    ReferenceFusion,
}

impl Unsure {
    pub const ALL: [Self; 6] = [
        Self::Melting,
        Self::Fusion,
        Self::Supercooling,
        Self::Freezing,
        Self::ReferenceMelting,
        Self::ReferenceFusion,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Melting => "melting",
            Self::Fusion => "fusion-heat",
            Self::Supercooling => "supercooling",
            Self::Freezing => "freezing",
            Self::ReferenceMelting => "reference melting",
            Self::ReferenceFusion => "reference fusion-heat",
        }
    }

    /// The input of a record that this names, if the record has it.
    fn of(self, record: &Resolved) -> Option<&Input> {
        let reference = record.reference.as_ref();
        match (self, &record.rival.freezing) {
            (Self::Melting, _) => Some(&record.rival.melting),
            (Self::Fusion, _) => Some(&record.rival.fusion),
            (Self::Supercooling, Some(Freezing::Below(input)))
            | (Self::Freezing, Some(Freezing::Own(input))) => Some(input),
            (Self::Supercooling | Self::Freezing, _) => None,
            (Self::ReferenceMelting, _) => reference.map(|r| &r.melting),
            (Self::ReferenceFusion, _) => reference.map(|r| &r.fusion),
        }
    }
}

/// A state with the margin of each duty in it, in the order of the duties.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    pub state: State,
    pub margins: Vec<RationalInterval>,
}

/// What one search found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub verdict: Verdict,
    /// A state in which every margin is above zero, whatever the table's error does within its allowance.
    pub holds: Option<Witness>,
    /// A state in which some margin is below zero in the same sense.
    pub fails: Option<Witness>,
    /// A state so close to zero that the table's own error decides. One is enough for `Indeterminate`.
    pub unclear: Option<Witness>,
    /// The boxes looked at.
    pub boxes: usize,
    /// The boxes left without a verdict when the search stopped.
    pub open: usize,
}

/// The answer for one duty alone, over the same states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Single {
    pub duty: String,
    /// At the center values, without the allowance.
    pub center: Rational,
    pub standing: Standing,
    pub allowance: Rational,
    /// The margin over the whole ranges, with the allowance. It can be too wide: shared errors count twice here, and
    /// states in which the foam freezes above its melting point are not left out.
    pub range: RationalInterval,
    pub found: Found,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joint {
    pub all: Found,
    pub each: Vec<Single>,
    /// If the verdict is open: the smallest sets of inputs that settle it when a better measurement confirms their
    /// center values. Empty if not even that would.
    pub settled_by: Vec<Vec<Unsure>>,
}

/// One independent error, from -1 to 1 times its half-width.
#[derive(Clone, Debug)]
struct Error {
    /// How far it moves each slot at 1.
    moves: State,
}

type Region = Vec<[Rational; 2]>;

struct Space<'a> {
    study: &'a Study,
    questions: Vec<Question>,
    center: State,
    /// Whether a duty needs the freezing temperature. If none does, its slot is empty.
    freezes: bool,
    errors: Vec<Error>,
}

fn add(a: Rational, b: Rational) -> Result<Rational> {
    a.checked_add(b)
}

/// The verdict for a set of states with these ranges of the margins. A margin that touches zero decides nothing.
#[must_use]
pub fn of_margins(margins: &[RationalInterval]) -> Verdict {
    if margins.iter().any(|m| m.hi() < Rational::ZERO) {
        Verdict::Violated
    } else if margins.iter().all(|m| m.lo() > Rational::ZERO) {
        Verdict::Satisfied
    } else {
        Verdict::Indeterminate
    }
}

/// The verdict when any of several possibilities can be the real one: theirs if they agree, else `Indeterminate`.
#[must_use]
pub fn together(parts: impl IntoIterator<Item = Verdict>) -> Verdict {
    let mut parts = parts.into_iter();
    match parts.next() {
        Some(first) if parts.all(|part| part == first) => first,
        _ => Verdict::Indeterminate,
    }
}

/// The name of the shared error that is the whole error of `input`, if there is one.
fn only_error(input: &Input) -> Option<&String> {
    let some = |half: Option<Rational>| half.is_none_or(|half| !half.is_zero());
    let mut names = input
        .widths
        .iter()
        .filter(|width| some(width.half))
        .map(|width| width.shared.as_ref());
    let first = names.next()??;
    names.all(|name| name == Some(first)).then_some(first)
}

impl<'a> Space<'a> {
    /// The states of a record in which the inputs `exact` have their center values.
    ///
    /// If all of the error of such an input is one that other inputs share, that error is then zero for them too. If it has
    /// further errors, only their sum is known to be zero. The shared one keeps its whole range for the others, which can
    /// leave a verdict open that the sum would decide, and never decides one wrongly.
    fn new(study: &'a Study, record: &Resolved, exact: &[Unsure]) -> Result<Self> {
        let rival = &record.rival;
        let zero = Rational::ZERO;
        let known: BTreeSet<&String> = exact
            .iter()
            .filter_map(|name| only_error(name.of(record)?))
            .collect();
        let mut center = [rival.melting.center, rival.fusion.center, zero, zero, zero];
        let mut errors: BTreeMap<String, State> = BTreeMap::new();
        let mut take = |input: &Input, name: Unsure, slots: &[(Slot, i128)]| -> Result<()> {
            if exact.contains(&name) {
                return Ok(());
            }
            for (i, width) in input.widths.iter().enumerate() {
                if width.shared.as_ref().is_some_and(|s| known.contains(s)) {
                    continue;
                }
                // `Record::resolve` lets only bounded errors through.
                let half = width.half.unwrap_or(zero);
                let key = match &width.shared {
                    Some(shared) => format!("shared {shared}"),
                    None => format!("own {name:?} {i}"),
                };
                let moves = errors.entry(key).or_insert([zero; SLOTS]);
                for (slot, sign) in slots {
                    let part = half.checked_mul(Rational::integer(*sign))?;
                    moves[*slot as usize] = add(moves[*slot as usize], part)?;
                }
            }
            Ok(())
        };
        let melting: &[(Slot, i128)] = match &rival.freezing {
            Some(Freezing::Below(cold)) => {
                center[2] = rival.melting.center.checked_sub(cold.center)?;
                take(cold, Unsure::Supercooling, &[(Slot::Freezing, -1)])?;
                &[(Slot::Melting, 1), (Slot::Freezing, 1)]
            }
            Some(Freezing::Own(own)) => {
                center[2] = own.center;
                take(own, Unsure::Freezing, &[(Slot::Freezing, 1)])?;
                &[(Slot::Melting, 1)]
            }
            None => &[(Slot::Melting, 1)],
        };
        take(&rival.melting, Unsure::Melting, melting)?;
        take(&rival.fusion, Unsure::Fusion, &[(Slot::Fusion, 1)])?;
        if let Some(reference) = &record.reference {
            center[3] = reference.melting.center;
            center[4] = reference.fusion.center;
            let slot = [(Slot::ReferenceMelting, 1)];
            take(&reference.melting, Unsure::ReferenceMelting, &slot)?;
            let slot = [(Slot::ReferenceFusion, 1)];
            take(&reference.fusion, Unsure::ReferenceFusion, &slot)?;
        }
        Ok(Self {
            study,
            questions: record.duties.iter().map(|duty| duty.question).collect(),
            center,
            freezes: rival.freezing.is_some(),
            errors: errors
                .into_values()
                .filter(|moves| moves.iter().any(|m| !m.is_zero()))
                .map(|moves| Error { moves })
                .collect(),
        })
    }

    fn whole(&self) -> Result<Region> {
        let one = Rational::ONE;
        Ok(vec![[one.checked_neg()?, one]; self.errors.len()])
    }

    /// The range of each slot in a box.
    fn slots(&self, part: &Region) -> Result<[(Rational, Rational); SLOTS]> {
        let mut out = self.center.map(|x| (x, x));
        for (error, [lo, hi]) in self.errors.iter().zip(part) {
            for (slot, by) in out.iter_mut().zip(error.moves) {
                let (a, b) = (by.checked_mul(*lo)?, by.checked_mul(*hi)?);
                *slot = (add(slot.0, a.min(b))?, add(slot.1, a.max(b))?);
            }
        }
        Ok(out)
    }

    /// The range of melting minus freezing in a box. An error that moves both is counted once, so both ends are reached.
    fn gap(&self, part: &Region) -> Result<(Rational, Rational)> {
        let (melting, freezing) = (Slot::Melting as usize, Slot::Freezing as usize);
        let center = self.center[melting].checked_sub(self.center[freezing])?;
        let mut gap = (center, center);
        for (error, [lo, hi]) in self.errors.iter().zip(part) {
            let by = error.moves[melting].checked_sub(error.moves[freezing])?;
            let (a, b) = (by.checked_mul(*lo)?, by.checked_mul(*hi)?);
            gap = (add(gap.0, a.min(b))?, add(gap.1, a.max(b))?);
        }
        Ok(gap)
    }

    /// The corner of a box with the widest gap. If any state of the box is possible, this one is.
    fn likeliest(&self, part: &Region) -> Result<Vec<Rational>> {
        let (melting, freezing) = (Slot::Melting as usize, Slot::Freezing as usize);
        let sides = self.errors.iter().zip(part);
        sides
            .map(|(error, [lo, hi])| {
                let by = error.moves[melting].checked_sub(error.moves[freezing])?;
                Ok(if by.is_negative() { *lo } else { *hi })
            })
            .collect()
    }

    /// Whether a box holds a state in which the material does not freeze above its melting point.
    fn possible(&self, part: &Region) -> Result<bool> {
        Ok(!self.freezes || !self.gap(part)?.1.is_negative())
    }

    /// The range of each margin in a box, with the allowance of the table.
    fn margins(&self, part: &Region) -> Result<Vec<RationalInterval>> {
        let [melting, fusion, freezing, old_melting, old_fusion] = self.slots(part)?;
        self.questions
            .iter()
            .map(|question| match question {
                Question::Contact(dwell) => {
                    let heat = &self.study.contact[*dwell as usize];
                    let new = over(heat, melting, fusion)?;
                    new.checked_sub(over(heat, old_melting, old_fusion)?)
                }
                Question::Recharge { target } => over(&self.study.recharge, freezing, fusion)?
                    .checked_sub(RationalInterval::point(*target)),
            })
            .collect()
    }

    /// What the table does not cover is refused as a whole. Nothing is cut off.
    fn supported(&self, record: &Resolved) -> Result<()> {
        let whole = self.whole()?;
        self.margins(&whole)?;
        let [melting, ..] = self.slots(&whole)?;
        if !self.freezes {
            return Ok(());
        }
        if melting.1 > self.study.liquid_below_c {
            return Err(domain(
                "the layer may not start fully liquid at skin temperature, as the study assumes",
                RANGE,
            ));
        }
        if let Some(Freezing::Below(cold)) = &record.rival.freezing
            && cold.center < cold.error
        {
            return Err(domain(
                "the supercooling with its error goes below zero",
                "Check the error, or give the measured freezing temperature instead.",
            ));
        }
        if !self.possible(&whole)? {
            return Err(domain(
                "with every value of the errors the foam would freeze above its melting point",
                "Check the two temperatures, their samples and the error that they share.",
            ));
        }
        if self.gap(&whole)?.1 > self.study.supercooling_max {
            return Err(domain(
                format!(
                    "the supercooling leaves the study's range, 0 to {} K",
                    self.study.supercooling_max
                ),
                RANGE,
            ));
        }
        Ok(())
    }

    fn point(&self, at: &[Rational]) -> Result<Witness> {
        let part: Region = at.iter().map(|x| [*x, *x]).collect();
        Ok(Witness {
            state: self.slots(&part)?.map(|(x, _)| x),
            margins: self.margins(&part)?,
        })
    }

    /// How much each error can move the margins, as a share of what all errors do. It only decides where to cut.
    fn weights(&self) -> Result<Vec<Rational>> {
        let size = |m: &RationalInterval| m.hi().checked_sub(m.lo());
        let zero = Rational::ZERO;
        let whole = self.margins(&self.whole()?)?;
        let still = self.margins(&vec![[zero, zero]; self.errors.len()])?;
        (0..self.errors.len())
            .map(|i| {
                let mut only = vec![[zero, zero]; self.errors.len()];
                only[i] = [Rational::ONE.checked_neg()?, Rational::ONE];
                let mut weight = zero;
                for ((one, all), least) in self.margins(&only)?.iter().zip(&whole).zip(&still) {
                    let all = size(all)?.checked_sub(size(least)?)?;
                    if !all.is_zero() {
                        let one = size(one)?.checked_sub(size(least)?)?;
                        // Three digits are enough, and they keep the numbers short.
                        let share = one.checked_mul(Rational::integer(1000))?.checked_div(all)?;
                        let share = share.numerator().div_euclid(share.denominator());
                        weight = add(weight, Rational::integer(share))?;
                    }
                }
                Ok(weight)
            })
            .collect()
    }

    fn search(&self) -> Result<Found> {
        let mut found = Found {
            verdict: Verdict::Indeterminate,
            holds: None,
            fails: None,
            unclear: None,
            boxes: 0,
            open: 0,
        };
        let note = |witness: Witness, found: &mut Found| {
            let [melting, _, freezing, ..] = witness.state;
            if self.freezes && freezing > melting {
                return;
            }
            let place = match of_margins(&witness.margins) {
                Verdict::Satisfied => &mut found.holds,
                Verdict::Violated => &mut found.fails,
                Verdict::Indeterminate => &mut found.unclear,
            };
            place.get_or_insert(witness);
        };
        let (one, two) = (Rational::ONE, Rational::integer(2));
        let count = self.errors.len();
        note(self.point(&vec![Rational::ZERO; count])?, &mut found);
        for corner in 0..(1_u32 << count.min(MAX_CORNERS)) {
            let at = (0..count).map(|i| {
                if corner >> i.min(31) & 1 == 1 {
                    Ok(one)
                } else {
                    one.checked_neg()
                }
            });
            note(self.point(&at.collect::<Result<Vec<_>>>()?)?, &mut found);
        }
        let weights = self.weights()?;
        let finest = Rational::new(1, FINEST)?;
        let mut decided = Vec::new();
        let mut left = VecDeque::from([self.whole()?]);
        while let Some(part) = left.pop_front() {
            if found.unclear.is_some() || (found.holds.is_some() && found.fails.is_some()) {
                // A state without an answer, or two with opposite ones: no further cut can change the verdict.
                return Ok(found);
            }
            if found.boxes == MAX_BOXES {
                found.open += left.len() + 1;
                return Ok(found);
            }
            found.boxes += 1;
            if !self.possible(&part)? {
                continue;
            }
            let verdict = of_margins(&self.margins(&part)?);
            note(self.point(&self.likeliest(&part)?)?, &mut found);
            if verdict != Verdict::Indeterminate {
                decided.push(verdict);
                continue;
            }
            let middle = |[lo, hi]: [Rational; 2]| add(lo, hi)?.checked_div(two);
            let at = part.iter().map(|side| middle(*side));
            note(self.point(&at.collect::<Result<Vec<_>>>()?)?, &mut found);
            let mut widest: Option<(Rational, usize)> = None;
            for (i, [lo, hi]) in part.iter().enumerate() {
                let side = hi.checked_sub(*lo)?;
                let size = side.checked_mul(weights[i])?;
                if side > finest && !size.is_zero() && widest.is_none_or(|(most, _)| size > most) {
                    widest = Some((size, i));
                }
            }
            let Some((_, i)) = widest else {
                found.open += 1;
                continue;
            };
            let cut = middle(part[i])?;
            let (mut low, mut high) = (part.clone(), part);
            low[i][1] = cut;
            high[i][0] = cut;
            left.extend([low, high]);
        }
        if found.open == 0 {
            found.verdict = together(decided);
        }
        Ok(found)
    }
}

/// The range of the table in a box of melting or freezing points and fusion heats, with the allowance.
fn over(
    table: &Table,
    (low, high): (Rational, Rational),
    (least, most): (Rational, Rational),
) -> Result<RationalInterval> {
    let half = Rational::new(1, 2)?;
    let center = |a: Rational, b: Rational| -> Result<(Rational, Rational)> {
        Ok((
            add(a, b)?.checked_mul(half)?,
            b.checked_sub(a)?.checked_mul(half)?,
        ))
    };
    table.over(center(low, high)?, center(least, most)?)
}

impl Study {
    /// Every duty of `record` at once, for the same material.
    pub fn joint(&self, record: &Resolved) -> Result<Joint> {
        let space = Space::new(self, record, &[])?;
        space.supported(record)?;
        let all = space.search()?;
        let whole = space.margins(&space.whole()?)?;
        let center = space.point(&vec![Rational::ZERO; space.errors.len()])?;
        let mut each = Vec::new();
        for (i, duty) in record.duties.iter().enumerate() {
            let alone = Space {
                questions: vec![duty.question],
                errors: space.errors.clone(),
                ..space
            };
            // At one state, the range is the margin and the allowance on both sides.
            let (lo, hi) = (center.margins[i].lo(), center.margins[i].hi());
            let two = Rational::integer(2);
            let middle = add(lo, hi)?.checked_div(two)?;
            each.push(Single {
                duty: duty.id.clone(),
                center: middle,
                standing: match duty.question {
                    Question::Contact(_) => Standing::of_contact(middle),
                    Question::Recharge { .. } => Standing::of_recharge(middle),
                },
                allowance: hi.checked_sub(lo)?.checked_div(two)?,
                range: whole[i],
                found: alone.search()?,
            });
        }
        let settled_by = if all.verdict == Verdict::Indeterminate {
            self.settling(record)?
        } else {
            Vec::new()
        };
        Ok(Joint {
            all,
            each,
            settled_by,
        })
    }

    /// The smallest sets of inputs that decide the question when their center values are confirmed.
    fn settling(&self, record: &Resolved) -> Result<Vec<Vec<Unsure>>> {
        let unsure: Vec<Unsure> = Unsure::ALL
            .into_iter()
            .filter(|name| name.of(record).is_some_and(|input| !input.error.is_zero()))
            .collect();
        for size in 1..=unsure.len() {
            let mut sets = Vec::new();
            for bits in 0..(1_u32 << unsure.len()) {
                if bits.count_ones() as usize != size {
                    continue;
                }
                let set: Vec<Unsure> = unsure
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| bits >> i & 1 == 1)
                    .map(|(_, name)| *name)
                    .collect();
                match Space::new(self, record, &set)?.search() {
                    Ok(found) if found.verdict != Verdict::Indeterminate => sets.push(set),
                    Ok(_) => {}
                    // A shared error no longer cancels, so the ranges leave the table. This set promises nothing.
                    Err(refusal) if refusal.code == RefusalCode::NetworkDomain => {}
                    Err(refusal) => return Err(refusal),
                }
            }
            if !sets.is_empty() {
                return Ok(sets);
            }
        }
        Ok(Vec::new())
    }
}

/// The units of a margin.
#[must_use]
pub const fn units(question: &Question) -> &'static str {
    match question {
        Question::Contact(Dwell::Minute | Dwell::HalfHour | Dwell::Night) => {
            "rival minus reference, kJ/m2"
        }
        Question::Recharge { .. } => "recharged fraction minus target",
    }
}
