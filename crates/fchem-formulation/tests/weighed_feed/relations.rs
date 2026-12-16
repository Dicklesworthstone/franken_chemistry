//! FW-60.05: metamorphic relations for the weighing command check that runs live on the site (`fc_weighed`).
//!
//! The statement decided: some scale `s` and offset `o` inside the calibration box admit, for every slot, a reading
//! inside its indicated interval with `s·r + o` equal to the programmed mass. Five relations over seeded problems
//! (2 to 6 slots, a gram mass-fraction recipe whose programmed masses equal the drawn ones):
//!
//! - R1 units: masses, readings and offset bounds times `c > 0` (`c` in 2, 3/7, 13/5, 1000, 1/1000) keep the
//!   refusal, the verdict, the feasible scale interval and the conflict's slots.
//! - R2 names: renaming the slots, which reorders them, keeps the refusal, the verdict and the feasible scale.
//! - R3 adding a slot never turns Incompatible into Compatible, and never widens the feasible scale.
//! - R4 narrowing one reading never turns Incompatible into Compatible, and never widens the feasible scale.
//! - R5 widening the calibration box never turns Compatible into Incompatible, and never narrows the feasible scale.
//!
//! Every verdict the honest decider returns is also confirmed by `WeighedFeed::check_command`. Each relation has a
//! planted decider that breaks it and must be caught: a fixed one-gram offset tolerance (R1), dropping the slot whose
//! name sorts last (R2), examining only the four slots whose names sort first (R3; a misreading of the conflict's
//! at-most-four constraints), point readings at interval midpoints (R4), and the calibration's lowest scale only (R5).
//! The planted arms are rare events per case (an exact-fraction simulation of this generator caught R3's and R4's
//! about once in 120 to 600 cases), hence 5,000 cases.
//! A relation whose premise held in fewer than 1 case in 20 fails, so a generator drift cannot leave it vacuous.
//! A recipe the ingredient catalogue cannot express (every remaining slot volatile, which only a planted decider that
//! drops slots produces) says nothing about the weighing check; such cases are skipped and counted with the refusals,
//! never as a catch.
//!
//! Green does NOT prove: that the verdict is right (the vertex oracle in command.rs checks that), behaviour beyond
//! six slots, or a renaming invariance of which conflict is reported when several exist (R2 compares verdicts only).

use super::support::{Input, Log, Rng, input_of, master_seed};
use super::{
    BalanceCalibration, BasisDecl, FormulationSpec, Rational, RationalInterval, RecipeDecl, WeighedFeed,
    WeighingRecord,
};
use fchem_formulation::basis::weighed::CommandVerdict;
use std::collections::BTreeSet;
use std::time::Instant;

const NAMES: [&str; 6] = ["catalyst", "solvent", "water", "triol", "polyester_diol", "hdi_trimer"];
const CASES: usize = 5_000;
const FACTORS: [(i128, i128); 5] = [(2, 1), (3, 7), (13, 5), (1000, 1), (1, 1000)];

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}
fn add(a: Rational, b: Rational) -> Rational {
    a.checked_add(b).unwrap()
}
fn sub(a: Rational, b: Rational) -> Rational {
    a.checked_sub(b).unwrap()
}
fn mul(a: Rational, b: Rational) -> Rational {
    a.checked_mul(b).unwrap()
}
fn div(a: Rational, b: Rational) -> Rational {
    a.checked_div(b).unwrap()
}
fn iv(lo: Rational, hi: Rational) -> RationalInterval {
    RationalInterval::new(lo, hi).unwrap()
}
fn within(inner: RationalInterval, outer: RationalInterval) -> bool {
    outer.lo() <= inner.lo() && inner.hi() <= outer.hi()
}

/// One weighing problem: per slot its name, programmed grams and indicated net reading; the calibration box.
#[derive(Clone, Debug)]
struct Problem {
    slots: Vec<(String, Rational, RationalInterval)>,
    scale: RationalInterval,
    offset: RationalInterval,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    /// The catalogue cannot express the recipe (every slot volatile); not a weighing answer, so relations skip it.
    Unbuildable,
    Refused,
    Failed(String),
    Compatible(RationalInterval),
    Incompatible(BTreeSet<String>),
}

impl Outcome {
    fn kind(&self) -> &'static str {
        match self {
            Self::Unbuildable => "unbuildable",
            Self::Refused => "refused",
            Self::Failed(_) => "failed",
            Self::Compatible(_) => "compatible",
            Self::Incompatible(_) => "incompatible",
        }
    }
}

/// The ingredient catalogue the recipes draw their slot definitions from.
struct Ctx {
    catalogue: FormulationSpec,
}

impl Ctx {
    fn new() -> Self {
        let fixture = include_str!("../data/recipes/illustrative-2k-pu-a.toml");
        Self {
            catalogue: RecipeDecl::from_toml(fixture).unwrap().compile().unwrap().spec,
        }
    }

    /// A mass-fraction recipe over the problem's slots with the programmed total equal to the masses' sum, so the
    /// bound feed's programmed grams are exactly the drawn masses.
    fn bind(&self, p: &Problem) -> Result<WeighedFeed, Outcome> {
        let total = p.slots.iter().fold(Rational::ZERO, |s, (_, m, _)| add(s, *m));
        let defs = p
            .slots
            .iter()
            .map(|(n, _, _)| (n.clone(), self.catalogue.slots()[n.as_str()].clone()))
            .collect();
        let amounts = p.slots.iter().map(|(n, m, _)| (n.clone(), div(*m, total))).collect();
        let spec = FormulationSpec::from_amounts(defs, amounts, BasisDecl::MassFraction)
            .map_err(|_| Outcome::Unbuildable)?;
        let record = WeighingRecord {
            formulation: spec.id(),
            source: "FW-60.05 generated weighing".into(),
            calibration: BalanceCalibration {
                source: "FW-60.05 generated calibration".into(),
                scale: p.scale,
                offset_g: p.offset,
            },
            programmed_total_g: total,
            indicated_g: p.slots.iter().map(|(n, _, reading)| (n.clone(), *reading)).collect(),
        };
        let feed = WeighedFeed::bind(&spec, record).map_err(|_| Outcome::Refused)?;
        assert_eq!(
            feed.masses().map(|m| m.programmed_g).collect::<Vec<_>>(),
            {
                let mut sorted: Vec<_> = p.slots.iter().map(|(n, m, _)| (n.clone(), *m)).collect();
                sorted.sort();
                sorted.into_iter().map(|(_, m)| m).collect::<Vec<_>>()
            },
            "the bound feed must carry the drawn masses"
        );
        Ok(feed)
    }
}

type Decide = fn(&Ctx, &Problem) -> Outcome;

fn honest(ctx: &Ctx, p: &Problem) -> Outcome {
    let feed = match ctx.bind(p) {
        Ok(feed) => feed,
        Err(outcome) => return outcome,
    };
    let verdict = match feed.match_command() {
        Ok(v) => v,
        Err(e) => return Outcome::Failed(format!("{e:?}")),
    };
    assert_eq!(feed.check_command(&verdict), Ok(()), "the separate checker rejected {verdict:?} for {p:?}");
    match &verdict {
        CommandVerdict::Compatible(found) => Outcome::Compatible(found.feasible_scale),
        CommandVerdict::Incompatible(conflict) => {
            Outcome::Incompatible(conflict.slots().into_iter().map(str::to_owned).collect())
        }
    }
}

/// Planted (R1): a fixed tolerance of one gram on the offset, whatever the problem's units.
fn fixed_gram_tolerance(ctx: &Ctx, p: &Problem) -> Outcome {
    let (lo, hi) = (p.offset.lo().max(r(-1, 1)), p.offset.hi().min(r(1, 1)));
    if lo > hi {
        return Outcome::Incompatible(BTreeSet::new());
    }
    honest(ctx, &Problem { offset: iv(lo, hi), ..p.clone() })
}

/// Planted (R2): ignores the slot whose name sorts last. It is monotone under adding a slot, so R3 needs its own.
fn drops_last_name(ctx: &Ctx, p: &Problem) -> Outcome {
    let last = p.slots.iter().map(|(n, _, _)| n.clone()).max().unwrap();
    let kept = p.slots.iter().filter(|(n, _, _)| *n != last).cloned().collect();
    honest(ctx, &Problem { slots: kept, ..p.clone() })
}

/// Planted (R3): examines only the four slots whose names sort first.
fn first_four_names(ctx: &Ctx, p: &Problem) -> Outcome {
    let mut slots = p.slots.clone();
    slots.sort_by(|a, b| a.0.cmp(&b.0));
    slots.truncate(4);
    honest(ctx, &Problem { slots, ..p.clone() })
}

/// Planted (R4): treats each indicated interval as its midpoint.
fn midpoint_readings(ctx: &Ctx, p: &Problem) -> Outcome {
    let slots = p
        .slots
        .iter()
        .map(|(n, m, x)| (n.clone(), *m, RationalInterval::point(div(add(x.lo(), x.hi()), r(2, 1)))))
        .collect();
    honest(ctx, &Problem { slots, ..p.clone() })
}

/// Planted (R5): uses the calibration's lowest scale only.
fn lowest_scale_only(ctx: &Ctx, p: &Problem) -> Outcome {
    honest(ctx, &Problem { scale: RationalInterval::point(p.scale.lo()), ..p.clone() })
}

/// A problem with a calibration `(s*, o*)` inside the box. Half the time every reading contains the reading `s*`
/// and `o*` need, so the command is compatible; otherwise one slot's reading is moved 1 to 3 g away from it.
fn draw(rng: &mut Rng, max_slots: usize) -> Problem {
    let n = 2 + rng.below(max_slots - 1);
    let order = rng.permutation(NAMES.len());
    let s_lo = r(2 + rng.below(4) as i128, 4);
    let s_hi = add(s_lo, r(rng.below(3) as i128, 4));
    let o_lo = r(rng.below(3) as i128 - 1, 4);
    let o_hi = add(o_lo, r(rng.below(3) as i128, 2));
    let at = |lo: Rational, hi: Rational, k: usize| add(lo, mul(sub(hi, lo), r(k as i128, 2)));
    let s_star = at(s_lo, s_hi, rng.below(3));
    let o_star = at(o_lo, o_hi, rng.below(3));
    let moved = if rng.below(2) == 0 { None } else { Some(rng.below(n)) };
    let mut slots = Vec::with_capacity(n);
    for (i, &k) in order.iter().take(n).enumerate() {
        let m = r(6 + rng.below(15) as i128, 2);
        let need = div(sub(m, o_star), s_star);
        let mut lo = sub(need, r(rng.below(3) as i128, 4));
        let mut hi = add(need, r(rng.below(3) as i128, 4));
        if moved == Some(i) {
            let shift = r(2 + rng.below(5) as i128, 2);
            if rng.below(2) == 0 && sub(lo, shift) >= r(1, 2) {
                (lo, hi) = (sub(lo, shift), sub(hi, shift));
            } else {
                (lo, hi) = (add(lo, shift), add(hi, shift));
            }
        }
        slots.push((NAMES[k].to_owned(), m, iv(lo, hi)));
    }
    Problem { slots, scale: iv(s_lo, s_hi), offset: iv(o_lo, o_hi) }
}

#[derive(Debug, Default)]
struct Report {
    premises: usize,
    refused: usize,
    violations: usize,
    first: Option<String>,
}

impl Report {
    fn violate(&mut self, what: String) {
        self.violations += 1;
        self.first.get_or_insert(what);
    }
}

fn r1_units(ctx: &Ctx, decide: Decide, seed: u64) -> Report {
    let mut rng = Rng::new(seed);
    let mut out = Report::default();
    for case in 0..CASES {
        let p = draw(&mut rng, 6);
        let (cn, cd) = FACTORS[rng.below(FACTORS.len())];
        let c = r(cn, cd);
        let scaled = Problem {
            slots: p.slots.iter().map(|(n, m, x)| (n.clone(), mul(*m, c), iv(mul(x.lo(), c), mul(x.hi(), c)))).collect(),
            offset: iv(mul(p.offset.lo(), c), mul(p.offset.hi(), c)),
            ..p.clone()
        };
        let (a, b) = (decide(ctx, &p), decide(ctx, &scaled));
        if skip(&a, &b) {
            out.refused += 1;
            continue;
        }
        out.premises += 1;
        out.refused += usize::from(a == Outcome::Refused);
        if a != b {
            out.violate(format!("case {case} c={cn}/{cd}: {a:?} became {b:?} for {p:?}"));
        }
    }
    out
}

fn r2_names(ctx: &Ctx, decide: Decide, seed: u64) -> Report {
    let mut rng = Rng::new(seed);
    let mut out = Report::default();
    for case in 0..CASES {
        let p = draw(&mut rng, 6);
        let fresh = rng.permutation(NAMES.len());
        let renamed = Problem {
            slots: p.slots.iter().zip(&fresh).map(|((_, m, x), &k)| (NAMES[k].to_owned(), *m, *x)).collect(),
            ..p.clone()
        };
        let (a, b) = (decide(ctx, &p), decide(ctx, &renamed));
        if skip(&a, &b) {
            out.refused += 1;
            continue;
        }
        out.premises += 1;
        out.refused += usize::from(a == Outcome::Refused);
        let same = match (&a, &b) {
            (Outcome::Compatible(x), Outcome::Compatible(y)) => x == y,
            _ => a.kind() == b.kind(),
        };
        if !same {
            out.violate(format!("case {case}: {a:?} became {b:?} under renaming {renamed:?} of {p:?}"));
        }
    }
    out
}

/// Either side unbuildable: the case says nothing about the weighing check.
fn skip(a: &Outcome, b: &Outcome) -> bool {
    *a == Outcome::Unbuildable || *b == Outcome::Unbuildable
}

/// Shared by R3 to R5: `tighter` is the problem with more constraints, `looser` the one with fewer.
fn monotone(out: &mut Report, case: usize, looser: &Outcome, tighter: &Outcome, what: &str) {
    match (looser, tighter) {
        (Outcome::Unbuildable | Outcome::Refused | Outcome::Failed(_), _)
        | (_, Outcome::Unbuildable | Outcome::Refused | Outcome::Failed(_)) => out.refused += 1,
        (Outcome::Incompatible(_), t) => {
            out.premises += 1;
            if t.kind() != "incompatible" {
                out.violate(format!("case {case} {what}: incompatible became {t:?}"));
            }
        }
        (Outcome::Compatible(wide), Outcome::Compatible(narrow)) if !within(*narrow, *wide) => {
            out.violate(format!("case {case} {what}: feasible scale {narrow:?} is not inside {wide:?}"));
        }
        _ => {}
    }
}

fn r3_add_slot(ctx: &Ctx, decide: Decide, seed: u64) -> Report {
    let mut rng = Rng::new(seed);
    let mut out = Report::default();
    for case in 0..CASES {
        let p = draw(&mut rng, 5);
        let used: BTreeSet<_> = p.slots.iter().map(|(n, _, _)| n.as_str()).collect();
        let free: Vec<_> = NAMES.iter().filter(|n| !used.contains(*n)).collect();
        let name = free[rng.below(free.len())];
        let lo = r(2 + rng.below(15) as i128, 2);
        let mut extended = p.clone();
        extended.slots.push(((*name).to_owned(), r(6 + rng.below(15) as i128, 2), iv(lo, add(lo, r(rng.below(4) as i128, 2)))));
        monotone(&mut out, case, &decide(ctx, &p), &decide(ctx, &extended), "added a slot");
    }
    out
}

fn r4_narrow(ctx: &Ctx, decide: Decide, seed: u64) -> Report {
    let mut rng = Rng::new(seed);
    let mut out = Report::default();
    for case in 0..CASES {
        let p = draw(&mut rng, 6);
        let i = rng.below(p.slots.len());
        let x = p.slots[i].2;
        let width = sub(x.hi(), x.lo());
        let (a, b) = (rng.below(5) as i128, rng.below(5) as i128);
        let (a, b) = (a.min(b), a.max(b));
        let mut narrowed = p.clone();
        narrowed.slots[i].2 = iv(add(x.lo(), mul(width, r(a, 4))), add(x.lo(), mul(width, r(b, 4))));
        monotone(&mut out, case, &decide(ctx, &p), &decide(ctx, &narrowed), "narrowed a reading");
    }
    out
}

fn r5_widen(ctx: &Ctx, decide: Decide, seed: u64) -> Report {
    let mut rng = Rng::new(seed);
    let mut out = Report::default();
    for case in 0..CASES {
        let p = draw(&mut rng, 6);
        let mut wide = p.clone();
        let kind = rng.below(5);
        if kind == 0 || kind == 4 {
            wide.scale = iv(mul(p.scale.lo(), r(1, 2)), p.scale.hi());
        }
        if kind == 1 || kind == 4 {
            wide.scale = iv(wide.scale.lo(), add(p.scale.hi(), r(1, 2)));
        }
        if kind == 2 {
            wide.offset = iv(sub(p.offset.lo(), r(1, 4)), p.offset.hi());
        }
        if kind == 3 || kind == 4 {
            wide.offset = iv(wide.offset.lo(), add(p.offset.hi(), r(1, 2)));
        }
        let (narrow, broad) = (decide(ctx, &p), decide(ctx, &wide));
        match (&narrow, &broad) {
            (Outcome::Unbuildable | Outcome::Refused | Outcome::Failed(_), _)
            | (_, Outcome::Unbuildable | Outcome::Refused | Outcome::Failed(_)) => out.refused += 1,
            (Outcome::Compatible(inner), b) => {
                out.premises += 1;
                match b {
                    Outcome::Compatible(outer) if within(*inner, *outer) => {}
                    _ => out.violate(format!("case {case} widened the box ({kind}): {narrow:?} became {broad:?} for {p:?}")),
                }
            }
            _ => {}
        }
    }
    out
}

type Relation = fn(&Ctx, Decide, u64) -> Report;

const RELATIONS: [(&str, Relation, Decide, &str); 5] = [
    ("r1-units", r1_units, fixed_gram_tolerance, "fixed one-gram offset tolerance"),
    ("r2-names", r2_names, drops_last_name, "drops the slot whose name sorts last"),
    ("r3-add-slot", r3_add_slot, first_four_names, "examines the first four names only"),
    ("r4-narrow-reading", r4_narrow, midpoint_readings, "midpoint readings"),
    ("r5-widen-calibration", r5_widen, lowest_scale_only, "lowest scale only"),
];

fn log(stage: &str, seed: u64, report: &Report, outcome: &str, started: Instant) {
    let mut log = Log::new(&format!("fw_60_05_{stage}.jsonl"), "BD-001");
    log.record(
        &format!("FW-60.05/{stage}"),
        vec![
            ("generator".into(), input_of(include_str!("relations.rs"))),
            ("seed".into(), Input::Seed(seed)),
        ],
        vec![
            ("cases".into(), CASES.to_string()),
            ("premises".into(), report.premises.to_string()),
            ("refused".into(), report.refused.to_string()),
            ("violations".into(), report.violations.to_string()),
        ],
        outcome,
        None,
        started,
    );
    log.emit();
}

#[test]
fn fw_60_05_weighing_relations_hold_for_the_engine() {
    let ctx = Ctx::new();
    let seed = master_seed(60_05);
    let mut failures = Vec::new();
    for (i, (name, relation, _, _)) in RELATIONS.iter().enumerate() {
        let started = Instant::now();
        let report = relation(&ctx, honest, seed.wrapping_add(i as u64));
        let vacuous = report.premises * 20 < CASES;
        let pass = report.violations == 0 && !vacuous;
        println!(
            "FW60_05 {name} seed={} cases={CASES} premises={} refused={} violations={}",
            seed.wrapping_add(i as u64),
            report.premises,
            report.refused,
            report.violations
        );
        log(name, seed.wrapping_add(i as u64), &report, if pass { "PASS" } else { "FAIL" }, started);
        if vacuous {
            failures.push(format!("{name}: premise held in only {} of {CASES} cases", report.premises));
        }
        if let Some(first) = report.first {
            failures.push(format!("{name}: {} violations, first: {first}", report.violations));
        }
    }
    assert!(failures.is_empty(), "seed={seed}\n{}", failures.join("\n"));
}

#[test]
fn fw_60_05_planted_deciders_break_their_relations() {
    let ctx = Ctx::new();
    let seed = master_seed(60_05);
    let mut missed = Vec::new();
    for (i, (name, relation, planted, what)) in RELATIONS.iter().enumerate() {
        let report = relation(&ctx, *planted, seed.wrapping_add(i as u64));
        println!("FW60_05 planted {name} ({what}): violations={} of premises={}", report.violations, report.premises);
        if report.violations == 0 {
            missed.push(format!("{name}: the planted decider ({what}) was not caught"));
        }
    }
    assert!(missed.is_empty(), "seed={seed}\n{}", missed.join("\n"));
}
