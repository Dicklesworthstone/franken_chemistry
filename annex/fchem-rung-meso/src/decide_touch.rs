//! Does a rival foam take up more heat on touch than the reference, and does a foam recharge overnight (FW-77.02)?
//!
//! These are the two questions of `docs/delivery/FW-73/decision.py`, answered from the table of
//! `docs/delivery/FW-77/touch_grid.py`. That program ran the Python slab model `docs/delivery/BD-554/slab.py` for the one
//! assumed scenario of FW-73.01. No Rust kernel here melts a layer during contact, so this module simulates nothing.
//! Between table points a value is bilinear, and the arithmetic is exact.
//!
//! The FW-73.01 grid has one row per kelvin and is up to 6.1 kJ/m² off between two rows, enough to settle a question the
//! wrong way. The table has a row at each kink that does not move with the fusion heat, and each range here is widened by
//! the largest error that was found when the table was checked against the solver at half its cell size and time step.
//! That allowance is measured, not proved.
//!
//! The verdict follows plan §22.3: only a strictly positive margin over the whole error range satisfies a requirement,
//! and an exact touch is `Indeterminate`. The error of the slab model is not known and not included.

pub mod apart;
pub mod joint;

use std::sync::OnceLock;

use fchem_elements::{Rational, RationalInterval, Refusal, Result};

use crate::domain;
use crate::frozen::Frozen;
use crate::handoff::{celsius, shown};

/// The table and its measured errors.
pub const GRID: Frozen = Frozen {
    path: "docs/delivery/FW-77/touch_grid.json",
    blake3: "7c72c746a616f0195f593a28522cc2af037e31d853907ead1a83af09b80e135d",
};
const GRID_TEXT: &str = include_str!("../../../docs/delivery/FW-77/touch_grid.json");
/// The assumed conditions behind the grid.
pub const SCENARIO: Frozen = Frozen {
    path: "docs/delivery/FW-73/scenario.toml",
    blake3: "e42d861f436ed9c579efc79512bcb620bbd10cb1165ff080dc3a3fcc76d04fa8",
};
const SCENARIO_TEXT: &str = include_str!("../../../docs/delivery/FW-73/scenario.toml");
/// The program that wrote the table.
pub const WRITER: &str = "docs/delivery/FW-77/touch_grid.py";
/// The slab model it ran.
pub const SOLVER: &str = "docs/delivery/BD-554/slab.py";

const RANGE: &str = "Check the units. Then use inputs and errors inside the study, or measure contact heat and recharge directly.";

/// A foam of the study's construction, by the melting point and fusion heat of its PCM. The errors are half-widths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Foam {
    pub melting_c: Rational,
    pub fusion_j_g: Rational,
    pub melting_error_k: Rational,
    pub fusion_error_j_g: Rational,
}

/// How long the skin stays on the foam.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dwell {
    Minute,
    HalfHour,
    Night,
}

impl Dwell {
    pub const ALL: [Self; 3] = [Self::Minute, Self::HalfHour, Self::Night];

    #[must_use]
    pub const fn seconds(self) -> &'static str {
        match self {
            Self::Minute => "60",
            Self::HalfHour => "1800",
            Self::Night => "28800",
        }
    }
}

/// An input that carries an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Melting,
    Fusion,
    Supercooling,
    ReferenceMelting,
    ReferenceFusion,
}

impl Input {
    pub const ALL: [Self; 5] = [
        Self::Melting,
        Self::Fusion,
        Self::Supercooling,
        Self::ReferenceMelting,
        Self::ReferenceFusion,
    ];

    /// The name `decision.py` uses. It ends in the unit.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Melting => "melting_K",
            Self::Fusion => "fusion_J_g",
            Self::Supercooling => "supercooling_K",
            Self::ReferenceMelting => "reference_melting_K",
            Self::ReferenceFusion => "reference_fusion_J_g",
        }
    }

    /// The step in which a smaller error is searched: 0.01 K or 0.1 J/g.
    fn step(self) -> Result<Rational> {
        match self {
            Self::Fusion | Self::ReferenceFusion => Rational::new(1, 10),
            _ => Rational::new(1, 100),
        }
    }
}

/// One error per [`Input`], in the order of [`Input::ALL`].
type Errors = [Rational; Input::ALL.len()];

/// Where the difference stands at one point. Equality meets a recharge target, as in `decision.py`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Rival,
    Reference,
    Tie,
    Meets,
    Below,
}

impl Standing {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rival => "rival",
            Self::Reference => "reference",
            Self::Tie => "tie",
            Self::Meets => "meets",
            Self::Below => "below",
        }
    }

    fn of_contact(difference: Rational) -> Self {
        if difference.is_zero() {
            Self::Tie
        } else if difference.is_negative() {
            Self::Reference
        } else {
            Self::Rival
        }
    }

    fn of_recharge(difference: Rational) -> Self {
        if difference.is_negative() {
            Self::Below
        } else {
            Self::Meets
        }
    }
}

/// The verdict on the requirement that the difference is above zero (plan §22.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Satisfied,
    Violated,
    Indeterminate,
}

impl Verdict {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Satisfied => "Satisfied",
            Self::Violated => "Violated",
            Self::Indeterminate => "Indeterminate",
        }
    }

    fn of(range: RationalInterval) -> Self {
        if range.lo() > Rational::ZERO {
            Self::Satisfied
        } else if range.hi() < Rational::ZERO {
            Self::Violated
        } else {
            Self::Indeterminate
        }
    }
}

/// What ends a walk along one input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The standing changes here.
    Boundary,
    /// The grid or the model ends here, with the standing unchanged.
    Edge,
    /// The two foams are equal at the center.
    Tie,
}

impl Stop {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Boundary => "boundary",
            Self::Edge => "edge",
            Self::Tie => "tie",
        }
    }
}

/// How far one input can move from its center value, with every other input at its center.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach {
    pub distance: Rational,
    pub stop: Stop,
}

/// Both directions for one input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit {
    pub input: Input,
    pub down: Reach,
    pub up: Reach,
}

/// One declared error of an undecided comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unknown {
    pub input: Input,
    pub error: Rational,
    /// Whether removing this error changes the range of the difference at all.
    pub matters: bool,
    /// The largest searched error that settles the verdict while the center values and the other errors stay. `None`:
    /// not even an exact value does.
    pub settles_at: Option<Rational>,
    /// The next searched error, which leaves it open.
    pub open_at: Rational,
}

/// The answer to one question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// Where the center values stand.
    pub standing: Standing,
    /// Heat of the rival minus heat of the reference in kJ/m², or recharged fraction minus target.
    pub difference: Rational,
    /// How far the error of the table alone may move the difference. `range` includes it.
    pub allowance: Rational,
    /// The difference over all errors together.
    pub range: RationalInterval,
    pub verdict: Verdict,
    pub limits: Vec<Limit>,
    /// Every nonzero error, when the verdict is `Indeterminate`.
    pub unknowns: Vec<Unknown>,
}

/// A table over melting point and fusion heat.
#[derive(Clone, Debug)]
struct Table {
    /// What `melting` holds: a recharge depends on the temperature at which the foam freezes.
    rows: &'static str,
    melting: Vec<Rational>,
    fusion: Vec<Rational>,
    /// One row per melting point.
    cells: Vec<Rational>,
    /// The largest error found when the table was checked against a finer run of the solver.
    allowance: Rational,
}

/// The two neighbours of `x` on an increasing axis that contains it, with their weights.
fn weights(axis: &[Rational], x: Rational) -> Result<[(usize, Rational); 2]> {
    let right = axis.partition_point(|knot| *knot < x).max(1);
    let (a, b) = (axis[right - 1], axis[right]);
    let share = x.checked_sub(a)?.checked_div(b.checked_sub(a)?)?;
    Ok([
        (right - 1, Rational::ONE.checked_sub(share)?),
        (right, share),
    ])
}

const FUSION: &str = "the fusion heat";

/// The ends of a range and every knot between them. The largest value can lie at a knot inside the range.
fn split(axis: &[Rational], low: Rational, high: Rational, what: &str) -> Result<Vec<Rational>> {
    let (first, last) = (axis[0], axis[axis.len() - 1]);
    if !(first <= low && low <= high && high <= last) {
        let unit = if what == FUSION { "J/g" } else { "°C" };
        // Rounding must not move a value onto the end of the range that it has left.
        let beside = |x: Rational| match shown(x) {
            text if x < first && text == shown(first) => format!("just under {text}"),
            text if x > last && text == shown(last) => format!("just over {text}"),
            text => text,
        };
        let given = if low == high {
            beside(low)
        } else {
            format!("{} to {}", beside(low), beside(high))
        };
        let fix = if what != FUSION && high >= Rational::integer(150) {
            let mid = low.checked_add(high)?.checked_div(Rational::integer(2))?;
            format!(
                "Give temperatures in °C, not kelvin: {} K is {} °C. {RANGE}",
                shown(mid),
                shown(celsius(mid)?)
            )
        } else {
            RANGE.to_owned()
        };
        return Err(domain(
            format!(
                "{what} with its error leaves the study's range, {first} to {last} {unit}: it is {given}"
            ),
            &fix,
        ));
    }
    let inside = axis.iter().copied().filter(|x| low < *x && *x < high);
    Ok(std::iter::once(low).chain(inside).chain([high]).collect())
}

impl Table {
    fn at(&self, melting: Rational, fusion: Rational) -> Result<Rational> {
        split(&self.melting, melting, melting, self.rows)?;
        split(&self.fusion, fusion, fusion, FUSION)?;
        let mut total = Rational::ZERO;
        for (row, a) in weights(&self.melting, melting)? {
            for (column, b) in weights(&self.fusion, fusion)? {
                let cell = self.cells[row * self.fusion.len() + column];
                total = total.checked_add(cell.checked_mul(a)?.checked_mul(b)?)?;
            }
        }
        Ok(total)
    }

    /// The least and greatest value in a box, with the allowance. A bilinear cell takes both at its corners.
    fn over(
        &self,
        (melting, melting_error): (Rational, Rational),
        (fusion, fusion_error): (Rational, Rational),
    ) -> Result<RationalInterval> {
        let ends = |x: Rational, by| Ok((x.checked_sub(by)?, x.checked_add(by)?));
        let (low, high) = ends(melting, melting_error)?;
        let across = split(&self.melting, low, high, self.rows)?;
        let (low, high) = ends(fusion, fusion_error)?;
        let along = split(&self.fusion, low, high, FUSION)?;
        let mut found: Option<(Rational, Rational)> = None;
        for t in &across {
            for h in &along {
                let v = self.at(*t, *h)?;
                found = Some(found.map_or((v, v), |(lo, hi)| (lo.min(v), hi.max(v))));
            }
        }
        // Both lists hold at least their two ends.
        let (lo, hi) = found.unwrap_or((Rational::ZERO, Rational::ZERO));
        RationalInterval::new(
            lo.checked_sub(self.allowance)?,
            hi.checked_add(self.allowance)?,
        )
    }
}

/// Walk one input both ways until the standing changes. The difference is linear between neighbouring `knots`.
fn limit(
    input: Input,
    knots: &[Rational],
    center: Rational,
    difference: impl Fn(Rational) -> Result<Rational>,
    standing: fn(Rational) -> Standing,
) -> Result<Limit> {
    let start = difference(center)?;
    let walk = |points: &mut dyn Iterator<Item = Rational>| -> Result<Reach> {
        let reach = |to: Rational, stop| {
            let distance = to.checked_sub(center)?;
            Ok(Reach {
                distance: if distance.is_negative() {
                    distance.checked_neg()?
                } else {
                    distance
                },
                stop,
            })
        };
        if standing(start) == Standing::Tie {
            return reach(center, Stop::Tie);
        }
        let (mut x, mut y) = (center, start);
        for next in points {
            let value = difference(next)?;
            if standing(value) != standing(start) {
                let share = y.checked_div(y.checked_sub(value)?)?;
                let root = x.checked_add(next.checked_sub(x)?.checked_mul(share)?)?;
                return reach(root, Stop::Boundary);
            }
            (x, y) = (next, value);
        }
        reach(x, Stop::Edge)
    };
    Ok(Limit {
        input,
        down: walk(&mut knots.iter().rev().copied().filter(|x| *x < center))?,
        up: walk(&mut knots.iter().copied().filter(|x| *x > center))?,
    })
}

/// Find how small one error must become to settle the verdict. The ranges are nested, so a bisection finds it.
fn unknown(
    input: Input,
    errors: &Errors,
    whole: RationalInterval,
    range: &impl Fn(&Errors) -> Result<RationalInterval>,
) -> Result<Unknown> {
    let error = errors[input as usize];
    let with = |width: Rational| {
        let mut changed = *errors;
        changed[input as usize] = width;
        range(&changed)
    };
    let step = input.step()?;
    let steps = |n: i128| Rational::integer(n).checked_mul(step);
    let exact = with(Rational::ZERO)?;
    let (settles_at, open_at) = if Verdict::of(exact) == Verdict::Indeterminate {
        (None, Rational::ZERO)
    } else {
        let count = error.checked_div(step)?;
        let whole_steps = count.numerator().div_euclid(count.denominator());
        let (mut settled, mut open) = (0, whole_steps + i128::from(count.denominator() != 1));
        while open - settled > 1 {
            let middle = i128::midpoint(settled, open);
            if Verdict::of(with(steps(middle)?)?) == Verdict::Indeterminate {
                open = middle;
            } else {
                settled = middle;
            }
        }
        (Some(steps(settled)?), steps(open)?.min(error))
    };
    Ok(Unknown {
        input,
        error,
        matters: exact != whole,
        settles_at,
        open_at,
    })
}

fn decide(
    standing: Standing,
    difference: Rational,
    allowance: Rational,
    errors: &Errors,
    range: impl Fn(&Errors) -> Result<RationalInterval>,
    limits: Vec<Limit>,
) -> Result<Decision> {
    let whole = range(errors)?;
    let verdict = Verdict::of(whole);
    let unknowns = Input::ALL
        .into_iter()
        .filter(|input| verdict == Verdict::Indeterminate && !errors[*input as usize].is_zero())
        .map(|input| unknown(input, errors, whole, &range))
        .collect::<Result<_>>()?;
    Ok(Decision {
        standing,
        difference,
        allowance,
        range: whole,
        verdict,
        limits,
        unknowns,
    })
}

fn nonnegative(errors: &Errors) -> Result<()> {
    if errors.iter().any(|error| error.is_negative()) {
        return Err(domain(
            "an error is negative",
            "Give each error as a half-width of zero or more.",
        ));
    }
    Ok(())
}

/// The numbers under a chain of keys, with any rows run together. The digest has fixed the bytes, so this reads that
/// one file and not JSON in general.
fn numbers(json: &str, keys: &[&str]) -> Result<Vec<Rational>> {
    let found = || -> Option<Vec<Rational>> {
        let start = keys.iter().try_fold(json, |rest, key| {
            Some(rest.split_once(&format!("\"{key}\":"))?.1)
        })?;
        let mut depth = 0_i32;
        let end = start.trim_start().find(|c| {
            depth += i32::from(c == '[') - i32::from(c == ']');
            depth == 0
        })?;
        start.trim_start()[..end]
            .split(['[', ']', ','])
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(|text| text.parse().ok())
            .collect()
    };
    found().ok_or_else(|| GRID.missing(&keys.join(".")))
}

/// The one number under a chain of keys, in the same file.
fn single(json: &str, keys: &[&str]) -> Result<Rational> {
    keys.iter()
        .try_fold(json, |rest, key| {
            Some(rest.split_once(&format!("\"{key}\":"))?.1)
        })
        .and_then(|rest| rest.split([',', '}']).next()?.trim().parse().ok())
        .filter(|value: &Rational| !value.is_negative())
        .ok_or_else(|| GRID.missing(&keys.join(".")))
}

/// The table named by the last of `keys`, with the allowance beside it.
fn table(json: &str, rows: &'static str, axes: [&[Rational]; 2], keys: &[&str]) -> Result<Table> {
    let cells = numbers(json, keys)?;
    let allowance = single(json, &[&keys[..keys.len() - 1], &["allowance"]].concat())?;
    let [melting, fusion] = axes.map(<[Rational]>::to_vec);
    let increasing = |axis: &[Rational]| axis.len() > 1 && axis.is_sorted_by(|a, b| a < b);
    if !increasing(&melting) || !increasing(&fusion) || cells.len() != melting.len() * fusion.len()
    {
        return Err(GRID.missing(&keys.join(".")));
    }
    Ok(Table {
        rows,
        melting,
        fusion,
        cells,
        allowance,
    })
}

/// The published study.
#[derive(Clone, Debug)]
pub struct Study {
    contact: [Table; Dwell::ALL.len()],
    recharge: Table,
    /// The reference foam, with no error.
    pub reference: Foam,
    /// The recharge targets the study used, as fractions.
    pub targets: Vec<Rational>,
    supercooling_max: Rational,
    /// Where a contact starts, with the layer warmed from the solid.
    pub room_c: Rational,
    /// Where a recharge starts, with the layer liquid.
    pub skin_c: Rational,
    /// The highest melting point at which the layer starts fully liquid at skin temperature.
    liquid_below_c: Rational,
}

impl Study {
    /// The study compiled into this library.
    pub fn published() -> Result<&'static Self> {
        static READ: OnceLock<Result<Study>> = OnceLock::new();
        READ.get_or_init(|| Self::read(GRID_TEXT, SCENARIO_TEXT))
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Read the grid and its scenario. Both must match the recorded digests, byte for byte.
    pub fn read(grid: &str, scenario: &str) -> Result<Self> {
        GRID.check(grid)?;
        SCENARIO.check(scenario)?;
        let root = SCENARIO.toml(scenario)?;
        let row = |part: &str, key: &str| SCENARIO.table(SCENARIO.table(&root, part)?, key);
        let value = |part: &str, key: &str| SCENARIO.number(row(part, key)?.get("value"), key);
        let fusion = numbers(grid, &["grid", "fusion_heat_J_g"])?;
        let melting = numbers(grid, &["grid", "melting_point_C"])?;
        let freezing = numbers(grid, &["grid", "recharge_melting_point_C"])?;
        let heat = |dwell: Dwell| {
            table(
                grid,
                "the melting point",
                [&melting, &fusion],
                &[
                    "contact",
                    dwell.seconds(),
                    "heat_kJ_m2_by_melting_point_and_fusion_heat",
                ],
            )
        };
        let [minute, half_hour, night] = Dwell::ALL.map(heat);
        let half_width = value("foam", "melting_width_K")?.checked_div(Rational::integer(2))?;
        let supercooling = SCENARIO.list(SCENARIO.table(&root, "grid")?, "supercooling_K")?;
        Ok(Self {
            contact: [minute?, half_hour?, night?],
            recharge: table(
                grid,
                "the freezing temperature",
                [&freezing, &fusion],
                &["recharge", "fraction"],
            )?,
            reference: Foam {
                melting_c: value("reference_candidate", "melting_point_C")?,
                fusion_j_g: value("reference_candidate", "fusion_heat_J_g")?,
                melting_error_k: Rational::ZERO,
                fusion_error_j_g: Rational::ZERO,
            },
            targets: SCENARIO
                .list(row("recharge", "thresholds")?, "value")?
                .iter()
                .map(|v| SCENARIO.number(Some(v), "thresholds"))
                .collect::<Result<_>>()?,
            supercooling_max: SCENARIO.number(supercooling.last(), "supercooling_K")?,
            room_c: value("recharge", "room_C")?,
            skin_c: value("contact", "temperature_C")?,
            liquid_below_c: value("contact", "temperature_C")?.checked_sub(half_width)?,
        })
    }

    /// Does `rival` take up more heat than `reference` during the dwell?
    pub fn contact(&self, rival: &Foam, reference: &Foam, dwell: Dwell) -> Result<Decision> {
        let heat = &self.contact[dwell as usize];
        let errors = [
            rival.melting_error_k,
            rival.fusion_error_j_g,
            Rational::ZERO,
            reference.melting_error_k,
            reference.fusion_error_j_g,
        ];
        nonnegative(&errors)?;
        let target = heat.at(reference.melting_c, reference.fusion_j_g)?;
        let lead = |melting, fusion| heat.at(melting, fusion)?.checked_sub(target);
        let range = |e: &Errors| {
            heat.over((rival.melting_c, e[0]), (rival.fusion_j_g, e[1]))?
                .checked_sub(heat.over((reference.melting_c, e[3]), (reference.fusion_j_g, e[4]))?)
        };
        let difference = lead(rival.melting_c, rival.fusion_j_g)?;
        let standing = Standing::of_contact;
        let limits = vec![
            limit(
                Input::Melting,
                &heat.melting,
                rival.melting_c,
                |x| lead(x, rival.fusion_j_g),
                standing,
            )?,
            limit(
                Input::Fusion,
                &heat.fusion,
                rival.fusion_j_g,
                |x| lead(rival.melting_c, x),
                standing,
            )?,
        ];
        // Each of the two heats may be off by the allowance.
        let allowance = heat.allowance.checked_add(heat.allowance)?;
        decide(
            standing(difference),
            difference,
            allowance,
            &errors,
            range,
            limits,
        )
    }

    /// Does the foam give back more than `target` of its fusion heat in eight hours? It starts fully liquid at skin
    /// temperature and freezes `supercooling` kelvin below its melting point. The second value is the error.
    pub fn recharge(
        &self,
        foam: &Foam,
        supercooling: (Rational, Rational),
        target: Rational,
    ) -> Result<Decision> {
        let (cold, cold_error) = supercooling;
        let errors = [
            foam.melting_error_k,
            foam.fusion_error_j_g,
            cold_error,
            Rational::ZERO,
            Rational::ZERO,
        ];
        nonnegative(&errors)?;
        if !self.targets.contains(&target) {
            return Err(domain(
                "the study has recharge targets of 0.8, 0.9 and 0.95 only",
                "Choose one of the three. No owner threshold is set (OPEN-OWN-11).",
            ));
        }
        if cold < cold_error || cold.checked_add(cold_error)? > self.supercooling_max {
            return Err(domain(
                format!(
                    "the supercooling with its error leaves the study's range, 0 to {} K",
                    self.supercooling_max
                ),
                RANGE,
            ));
        }
        if foam.melting_c.checked_add(foam.melting_error_k)? > self.liquid_below_c {
            let fix = if foam.melting_c >= Rational::integer(150) {
                format!(
                    "Give temperatures in °C, not kelvin: {} K is {} °C. {RANGE}",
                    shown(foam.melting_c),
                    shown(celsius(foam.melting_c)?)
                )
            } else {
                RANGE.to_owned()
            };
            return Err(domain(
                "the layer may not start fully liquid at skin temperature, as the study assumes",
                &fix,
            ));
        }
        // On steady cooling from a liquid start, only the freezing temperature counts. The two errors add.
        let grid = &self.recharge;
        let freezing = foam.melting_c.checked_sub(cold)?;
        let margin = |freezing, fusion| grid.at(freezing, fusion)?.checked_sub(target);
        let range = |e: &Errors| {
            grid.over((freezing, e[0].checked_add(e[2])?), (foam.fusion_j_g, e[1]))?
                .checked_sub(RationalInterval::point(target))
        };
        let difference = margin(freezing, foam.fusion_j_g)?;
        let standing = Standing::of_recharge;
        let (first, last) = (grid.melting[0], grid.melting[grid.melting.len() - 1]);
        let shifts = grid
            .melting
            .iter()
            .rev()
            .map(|x| foam.melting_c.checked_sub(*x))
            .collect::<Result<Vec<_>>>()?;
        let limits = vec![
            limit(
                Input::Melting,
                &split(
                    &grid.melting,
                    first,
                    last.min(self.liquid_below_c.checked_sub(cold)?),
                    "the freezing temperature",
                )?,
                freezing,
                |x| margin(x, foam.fusion_j_g),
                standing,
            )?,
            limit(
                Input::Fusion,
                &grid.fusion,
                foam.fusion_j_g,
                |x| margin(freezing, x),
                standing,
            )?,
            limit(
                Input::Supercooling,
                &split(
                    &shifts,
                    foam.melting_c.checked_sub(last)?.max(Rational::ZERO),
                    foam.melting_c
                        .checked_sub(first)?
                        .min(self.supercooling_max),
                    "the supercooling",
                )?,
                cold,
                |x| margin(foam.melting_c.checked_sub(x)?, foam.fusion_j_g),
                standing,
            )?,
        ];
        decide(
            standing(difference),
            difference,
            grid.allowance,
            &errors,
            range,
            limits,
        )
    }
}

/// Read a dwell in seconds.
impl std::str::FromStr for Dwell {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|dwell| dwell.seconds() == text)
            .ok_or_else(|| {
                domain(
                    format!("the study has no contact of {text:?} s"),
                    "Choose 60, 1800 or 28800 seconds.",
                )
            })
    }
}
