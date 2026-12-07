//! BD-604.04: fs-ivl enclosure soundness against an independent double-double reference (§45.5 qualification domain;
//! §48.2 INV-VV-03; §50.3 G-VV-103; §56.0 rule 3). Replay is tested separately (`tests/replay_scope.rs`, BD-604.05).
//!
//! Operations: fs-ivl's `+`, `-`, `×`, `÷` (the arithmetic every enclosure here rests on) and this crate's
//! `relative_molecular_mass`, `molar_mass` (g/mol and kg/mol) and `convert`. Classes: overflow, underflow,
//! cancellation, discontinuities, singularities, domain boundaries; 1,000 seeded inputs per operation and class (the
//! class's seed range is in `inputs`; `FCHEM_TEST_SEED` replays). Every input asserts the fs-ivl enclosure contains the
//! reference (the exact image's endpoints); a divisor containing zero must leave each unbounded side infinite. A
//! failing case prints its seed, the input, the enclosure and the reference.
//!
//! The reference is in this file and shares nothing with the path it checks: a scaled double-double `(hi + lo)·2^e`
//! built from TwoSum and Dekker's TwoProduct (no fused multiply-add, no fs-math), and an independent parse of
//! `data/ciaaw-2024.tsv` (not `AtomicWeightTable`, not `Rational`). For one fs-ivl operation on two doubles it is exact
//! (sums and products always; quotients whenever the quotient is a double); comparisons with an endpoint are exact.
//! Chained references (molar mass) carry about 2^-100 relative error, far inside the half-ulp every fs-ivl operation
//! leaves outside the true value.
//!
//! What the classes mean per operation: for fs-ivl, true f64 overflow (`[MAX, ∞]` encloses a finite truth above
//! `MAX`), subnormal underflow, near-total cancellation, signed zeros and divisors touching zero, divisors straddling
//! zero, and the extreme finite doubles. Through this crate's operations f64 overflow and underflow are unreachable
//! (counts are 1..=2^53, weights ≥ 1, rationals are `i128`), so those classes push to the reachable extremes and past
//! them, where the operation must refuse `FCHEM-NUM-OVERFLOW` rather than answer; cancellation is absorption (a light
//! term under a heavy term's ulp); discontinuities are binade crossings and the 2^53 count edge; singularities are
//! zero counts, zero-width and zero-straddling intervals.
//!
//! What green does NOT prove: that the enclosures are sound for every input (this is a differential check over a
//! sampled domain, not a proof: §45.5 provenance stays `VerifiedInterval` on fs-ivl's own argument, never
//! `ExhaustiveDomain`), anything about fs-ivl's elementary functions (they rest on fs-math's empirical ULP budgets,
//! which are `EmpiricalBenchmark` provenance and are not used by this crate), infinite operands (extended-real
//! semantics are fs-ivl's own tests), or replay (BD-604.05).

mod support;

use fchem_elements::enclosure::{interval_enclosure, rational_enclosure};
use fchem_elements::molar_mass::{
    ElementCounts, MAX_EXACT_COUNT, MassEnclosure, MolarMassUnit, convert, molar_mass,
    relative_molecular_mass,
};
use fchem_elements::table::AtomicWeightTable;
use fchem_elements::{Element, Rational, RationalInterval, RefusalCode};
use fs_ivl::interval::Interval;
use std::cmp::Ordering;
use std::time::Instant;
use support::Rng;
use support::dd::{self, Dd};
use support::log56::{Line, b3, seed};

const BEAD: &str = "BD-604.04";
const CASES: u64 = 1_000;
const CLASSES: [&str; 6] = [
    "overflow",
    "underflow",
    "cancellation",
    "discontinuities",
    "singularities",
    "domain-boundaries",
];

fn contains(enc: Interval, v: Dd) -> bool {
    v.place(enc.lo()) != Ordering::Greater && v.place(enc.hi()) != Ordering::Less
}

// ---------------------------------------------------------------------------------------------------------------
// fs-ivl's four operations.

#[derive(Clone, Copy, Debug)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    const ALL: [Op; 4] = [Op::Add, Op::Sub, Op::Mul, Op::Div];

    fn name(self) -> &'static str {
        match self {
            Op::Add => "fs-ivl-add",
            Op::Sub => "fs-ivl-sub",
            Op::Mul => "fs-ivl-mul",
            Op::Div => "fs-ivl-div",
        }
    }

    fn apply(self, x: Interval, y: Interval) -> Interval {
        match self {
            Op::Add => x + y,
            Op::Sub => x - y,
            Op::Mul => x * y,
            Op::Div => x / y,
        }
    }
}

fn sign(rng: &mut Rng) -> f64 {
    if rng.below(2) == 0 { 1.0 } else { -1.0 }
}

/// A random double with unbiased exponent in `lo..=hi` (below -1022 it rounds into the subnormals).
fn mag(rng: &mut Rng, lo: i32, hi: i32) -> f64 {
    let e = lo + rng.below((hi - lo + 1) as u64) as i32;
    let m = 1.0 + (rng.next_u64() >> 12) as f64 * dd::pow2(-52);
    dd::scale(m, e)
}

/// `x` moved `k` ulps (signed), staying finite.
fn ulps(x: f64, k: i64) -> f64 {
    let mut v = x;
    for _ in 0..k.unsigned_abs() {
        let next = if k > 0 { v.next_up() } else { v.next_down() };
        if next.is_finite() {
            v = next;
        }
    }
    v
}

fn iv(a: f64, b: f64) -> Interval {
    Interval::new(a.min(b), a.max(b))
}

/// A short interval around `x` (0..=3 ulps wide).
fn around(rng: &mut Rng, x: f64) -> Interval {
    iv(x, ulps(x, rng.below(4) as i64))
}

fn special(rng: &mut Rng) -> f64 {
    let set = [
        f64::MAX,
        -f64::MAX,
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        5e-324,
        -5e-324,
        0.0,
        -0.0,
        1.0,
        -1.0,
        f64::MIN_POSITIVE.next_down(),
        f64::MAX.next_down(),
    ];
    let x = set[rng.below(set.len() as u64) as usize];
    if rng.below(3) == 0 {
        ulps(x, rng.below(5) as i64 - 2)
    } else {
        x
    }
}

/// One generated input pair for `op` in `class`.
fn ivl_input(op: Op, class: &str, rng: &mut Rng) -> (Interval, Interval) {
    match class {
        "overflow" => {
            let x = sign(rng) * mag(rng, 1000, 1023);
            match op {
                Op::Add => (around(rng, x), {
                    let v = x.signum() * mag(rng, 1015, 1023);
                    around(rng, v)
                }),
                Op::Sub => (around(rng, x), {
                    let v = -x.signum() * mag(rng, 1015, 1023);
                    around(rng, v)
                }),
                Op::Mul => (around(rng, x), {
                    let v = sign(rng) * mag(rng, -10, 40);
                    around(rng, v)
                }),
                Op::Div => (around(rng, x), {
                    let v = sign(rng) * mag(rng, -60, 2);
                    around(rng, v)
                }),
            }
        }
        "underflow" => {
            let tiny = |rng: &mut Rng| {
                if rng.below(2) == 0 {
                    sign(rng) * f64::from_bits(1 + rng.below((1 << 52) - 1))
                } else {
                    sign(rng) * mag(rng, -1040, -1000)
                }
            };
            let x = tiny(rng);
            match op {
                Op::Add | Op::Sub => (around(rng, x), {
                    let v = tiny(rng);
                    around(rng, v)
                }),
                Op::Mul => (around(rng, x), {
                    let v = sign(rng) * mag(rng, -60, 0);
                    around(rng, v)
                }),
                Op::Div => (around(rng, x), {
                    let v = sign(rng) * mag(rng, 1, 60);
                    around(rng, v)
                }),
            }
        }
        "cancellation" => {
            let x = sign(rng) * mag(rng, -300, 300);
            let near = ulps(x, rng.below(9) as i64 - 4);
            match op {
                Op::Add => (around(rng, x), around(rng, -near)),
                Op::Sub => (around(rng, x), around(rng, near)),
                // Mixed-sign intervals: the extreme products and quotients come from opposite-signed pairs.
                Op::Mul => (iv(-x.abs(), near.abs()), iv(-near.abs(), x.abs())),
                Op::Div => (iv(-x.abs(), near.abs()), around(rng, near)),
            }
        }
        "discontinuities" => {
            // Binade edges and signed zeros; a divisor with an endpoint at ±0.
            let edge = |rng: &mut Rng| {
                let e = rng.below(2000) as i32 - 1000;
                ulps(
                    sign(rng) * dd::pow2(e.clamp(-1022, 1023)),
                    rng.below(3) as i64 - 1,
                )
            };
            match op {
                Op::Div => {
                    let d = mag(rng, -50, 50);
                    let zero = if rng.below(2) == 0 { 0.0 } else { -0.0 };
                    let y = if rng.below(2) == 0 {
                        iv(zero, d)
                    } else {
                        iv(-d, zero)
                    };
                    (
                        {
                            let v = edge(rng);
                            around(rng, v)
                        },
                        y,
                    )
                }
                _ => {
                    let z = if rng.below(2) == 0 { 0.0 } else { -0.0 };
                    let x = if rng.below(4) == 0 {
                        iv(z, edge(rng))
                    } else {
                        {
                            let v = edge(rng);
                            around(rng, v)
                        }
                    };
                    (x, {
                        let v = edge(rng);
                        around(rng, v)
                    })
                }
            }
        }
        "singularities" => match op {
            // A divisor straddling zero: the quotient is unbounded on both sides.
            Op::Div => {
                let x = if rng.below(5) == 0 {
                    Interval::point(0.0)
                } else {
                    {
                        let v = sign(rng) * mag(rng, -100, 100);
                        around(rng, v)
                    }
                };
                (x, iv(-mag(rng, -100, 100), mag(rng, -100, 100)))
            }
            // Zero against the extremes; exact zero results.
            Op::Mul => (Interval::point(0.0), {
                let v = sign(rng) * mag(rng, 900, 1023);
                around(rng, v)
            }),
            Op::Add => {
                let x = sign(rng) * mag(rng, -1000, 1000);
                (Interval::point(x), Interval::point(-x))
            }
            Op::Sub => {
                let x = sign(rng) * mag(rng, -1000, 1000);
                (Interval::point(x), Interval::point(x))
            }
        },
        _ => {
            let (a, b, c, d) = (special(rng), special(rng), special(rng), special(rng));
            let y = iv(c, d);
            // A zero-containing divisor is the discontinuity and singularity classes' case; here keep it off zero
            // half of the time so the boundary quotients are reached.
            let y = if matches!(op, Op::Div) && y.contains_zero() && rng.below(2) == 0 {
                iv(f64::MIN_POSITIVE, special(rng).abs().max(f64::MIN_POSITIVE))
            } else {
                y
            };
            (iv(a, b), y)
        }
    }
}

/// The exact image's endpoint candidates and its unbounded sides; `Err` with the counterexample.
fn check_ivl(op: Op, x: Interval, y: Interval, enc: Interval) -> Result<(), String> {
    let dx = [Dd::from_f64(x.lo()), Dd::from_f64(x.hi())];
    let dy = [Dd::from_f64(y.lo()), Dd::from_f64(y.hi())];
    let (mut cands, mut above, mut below) = (Vec::new(), false, false);
    match op {
        Op::Add => cands.extend([dx[0].add(dy[0]), dx[1].add(dy[1])]),
        Op::Sub => cands.extend([dx[0].sub(dy[1]), dx[1].sub(dy[0])]),
        Op::Mul => {
            for a in dx {
                for b in dy {
                    cands.push(a.mul(b));
                }
            }
        }
        Op::Div => {
            let (a, b, c, d) = (x.lo(), x.hi(), y.lo(), y.hi());
            let straddles = c <= 0.0 && d >= 0.0;
            if straddles && c == 0.0 && d == 0.0 {
                // x / {0} is undefined: the only sound answer is no useful enclosure.
                return if enc == Interval::WHOLE {
                    Ok(())
                } else {
                    Err(format!("x / [0, 0] gave {enc:?}, not WHOLE"))
                };
            }
            if straddles {
                above = (b > 0.0 && d > 0.0) || (a < 0.0 && c < 0.0);
                below = (b > 0.0 && c < 0.0) || (a < 0.0 && d > 0.0);
            }
            for n in dx {
                for (yv, dv) in [(c, dy[0]), (d, dy[1])] {
                    if yv != 0.0 {
                        cands.push(n.div(dv));
                    }
                }
            }
        }
    }
    for v in &cands {
        if !contains(enc, *v) {
            return Err(format!("reference {v:?} outside {enc:?}"));
        }
    }
    if above && enc.hi() != f64::INFINITY {
        return Err(format!("unbounded above but {enc:?}"));
    }
    if below && enc.lo() != f64::NEG_INFINITY {
        return Err(format!("unbounded below but {enc:?}"));
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// This crate's operations, against an independent parse of the pack.

struct RefWeight {
    element: Element,
    lo: Dd,
    hi: Dd,
}

struct RefPack {
    /// Lightest first.
    weights: Vec<RefWeight>,
    m_u: (Dd, Dd),
}

/// `digits·10^-scale` of a plain decimal.
fn decimal(text: &str) -> (i128, u32) {
    let (int, frac) = text.split_once('.').unwrap_or((text, ""));
    let digits: i128 = format!("{int}{frac}").parse().expect("decimal digits");
    (digits, frac.len() as u32)
}

fn ratio(digits: i128, scale: u32) -> Dd {
    assert!(
        digits.unsigned_abs() < 1 << 53 && scale <= 22,
        "{digits}e-{scale}"
    );
    let ten_pow = (0..scale).fold(1.0_f64, |p, _| p * 10.0);
    Dd::from_f64(digits as f64).div(Dd::from_f64(ten_pow))
}

fn ref_pack() -> RefPack {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/data/ciaaw-2024.tsv"))
        .expect("pack");
    let mut weights = Vec::new();
    let (mut m_u, mut k) = (None, None);
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f.first() {
            Some(&"weight") => {
                let printed = f[3].trim();
                let (lo, hi) = if let Some(inner) = printed.strip_prefix('[') {
                    let (a, b) = inner.trim_end_matches(']').split_once(',').expect("[a, b]");
                    let ((da, sa), (db, sb)) = (decimal(a.trim()), decimal(b.trim()));
                    (ratio(da, sa), ratio(db, sb))
                } else {
                    let (v, u) = printed.trim_end_matches(')').split_once('(').expect("v(u)");
                    let (dv, s) = decimal(v);
                    let du: i128 = u.parse().expect("u digits");
                    (ratio(dv - du, s), ratio(dv + du, s))
                };
                weights.push(RefWeight {
                    element: Element::parse(f[2]).expect("symbol"),
                    lo,
                    hi,
                });
            }
            Some(&"constant") if f[1] == "M_u" => m_u = Some((decimal(f[3]), decimal(f[4]))),
            Some(&"meta") if f[1] == "m_u_coverage_k" => k = Some(f[2].parse::<i128>().expect("k")),
            _ => {}
        }
    }
    let (((v, s), (u, su)), k) = (m_u.expect("M_u row"), k.expect("coverage k"));
    assert_eq!(s, su, "M_u value and uncertainty at one scale");
    weights.sort_by(|a, b| order(a.lo, b.lo));
    RefPack {
        weights,
        m_u: (ratio(v - k * u, s), ratio(v + k * u, s)),
    }
}

/// Order two positive references (by exponent, then by the leading component).
fn order(a: Dd, b: Dd) -> Ordering {
    a.e.cmp(&b.e).then(a.hi.partial_cmp(&b.hi).unwrap())
}

#[derive(Clone, Copy, Debug)]
enum ElemOp {
    Mr,
    MolarMass,
    Convert,
}

impl ElemOp {
    const ALL: [ElemOp; 3] = [ElemOp::Mr, ElemOp::MolarMass, ElemOp::Convert];

    fn name(self) -> &'static str {
        match self {
            ElemOp::Mr => "relative_molecular_mass",
            ElemOp::MolarMass => "molar_mass",
            ElemOp::Convert => "convert",
        }
    }
}

/// One input to an element operation, with the refusal the operation documents for it (if any).
#[derive(Debug)]
enum ElemInput {
    Counts {
        counts: Vec<(usize, i128)>,
        unit: MolarMassUnit,
        refuse: Option<RefusalCode>,
    },
    Convert {
        lo: (i128, i128),
        hi: (i128, i128),
        from: MolarMassUnit,
        to: MolarMassUnit,
    },
}

const TWO_53: i128 = 1 << 53;
const _: () = assert!(MAX_EXACT_COUNT == TWO_53);

/// Uniform-ish in `lo..=hi` for ranges wider than 2^64.
fn wide(rng: &mut Rng, lo: i128, hi: i128) -> i128 {
    let r = (u128::from(rng.next_u64()) << 64) | u128::from(rng.next_u64());
    lo + (r % (hi - lo + 1) as u128) as i128
}

fn unit(rng: &mut Rng) -> MolarMassUnit {
    if rng.below(2) == 0 {
        MolarMassUnit::GramPerMole
    } else {
        MolarMassUnit::KilogramPerMole
    }
}

fn counts_input(class: &str, rng: &mut Rng, n: usize, case: u64) -> ElemInput {
    let heavy = |rng: &mut Rng| n - 1 - rng.below(10) as usize;
    let light = |rng: &mut Rng| rng.below(10) as usize;
    let any = |rng: &mut Rng| rng.below(n as u64) as usize;
    let mut refuse = None;
    let counts: Vec<(usize, i128)> = match class {
        "overflow" => {
            let k = 1 + rng.below(3) as usize;
            let mut c: Vec<(usize, i128)> = (0..k)
                .map(|_| (heavy(rng), TWO_53 - rng.range(0, 1 << 20)))
                .collect();
            if rng.below(20) == 0 {
                c[0].1 = TWO_53 + rng.range(1, 1000);
                refuse = Some(RefusalCode::Overflow);
            }
            c
        }
        "underflow" => vec![(light(rng), rng.range(1, 3))],
        "cancellation" => {
            let mut c = vec![(heavy(rng), rng.range(1 << 50, TWO_53))];
            for _ in 0..1 + rng.below(3) {
                c.push((light(rng), rng.range(1, 3)));
            }
            c
        }
        "discontinuities" => (0..1 + rng.below(4))
            .map(|_| {
                let p = 1_i128 << rng.below(53);
                (any(rng), (p + rng.range(-1, 1)).clamp(1, TWO_53))
            })
            .collect(),
        "singularities" => {
            let mut c: Vec<(usize, i128)> = (0..2 + rng.below(6)).map(|_| (any(rng), 0)).collect();
            match rng.below(10) {
                0 => refuse = Some(RefusalCode::CompositionUnclosed),
                1 => {
                    c.push((any(rng), -rng.range(1, 1000)));
                    c.push((any(rng), rng.range(1, 1000)));
                    refuse = Some(RefusalCode::CompositionUnclosed);
                }
                _ => c.push((any(rng), rng.range(1, 1 << 20))),
            }
            c
        }
        _ => {
            // Every element at a boundary count, cycling through the pack; then random subsets.
            let e = (case as usize) % n;
            let count = [1, TWO_53, rng.range(1, 1 << 30)][rng.below(3) as usize];
            let mut c = vec![(e, count)];
            for _ in 0..rng.below(6) {
                c.push((any(rng), rng.range(1, 1 << 20)));
            }
            c
        }
    };
    // A map keeps one count per element; a negative count must survive deduplication to be refused.
    let mut merged: Vec<(usize, i128)> = Vec::new();
    for (e, c) in counts {
        if let Some(slot) = merged.iter_mut().find(|(m, _)| *m == e) {
            slot.1 = if slot.1 < 0 || c < 0 {
                slot.1.min(c)
            } else {
                slot.1.max(c)
            };
        } else {
            merged.push((e, c));
        }
    }
    if refuse == Some(RefusalCode::CompositionUnclosed) && merged.iter().all(|(_, c)| *c >= 0) {
        // The all-zero case (or a negative merged away): every count zero.
        for slot in &mut merged {
            slot.1 = 0;
        }
    }
    ElemInput::Counts {
        counts: merged,
        unit: unit(rng),
        refuse,
    }
}

fn convert_input(class: &str, rng: &mut Rng) -> ElemInput {
    let small = |rng: &mut Rng| (rng.range(1, TWO_53 - 1), rng.range(1, TWO_53 - 1));
    // Always a real conversion: `convert(v, u, u)` returns `v` itself (checked bitwise in the planted test), whose
    // enclosure is BD-032's rational rounding with no margin, not an fs-ivl step.
    let from = unit(rng);
    let to = if from == MolarMassUnit::GramPerMole {
        MolarMassUnit::KilogramPerMole
    } else {
        MolarMassUnit::GramPerMole
    };
    // Order by cross-multiplication (no float), for values below 2^53.
    let pair = |a: (i128, i128), b: (i128, i128)| {
        if a.0 * b.1 <= b.0 * a.1 {
            (a, b)
        } else {
            (b, a)
        }
    };
    let (lo, hi) = match class {
        // Past the i128 range of the exact path (kg/mol to g/mol refuses) and just inside it.
        "overflow" => {
            let n = wide(rng, 1 << 110, 1 << 126);
            ((n, 1), (n + rng.range(0, 1 << 20), 1))
        }
        // The smallest magnitudes the exact path reaches: `from_exact` needs a dyadic `f64` neighbour whose
        // denominator fits `i128` (about 2^-74), and refuses `FCHEM-NUM-OVERFLOW` below it (a quarter of the cases).
        "underflow" => {
            let d = if rng.below(4) == 0 {
                wide(rng, 1 << 74, 1 << 126)
            } else {
                wide(rng, 1 << 50, 1 << 74)
            };
            ((1, d), (rng.range(1, 3), d))
        }
        // An interval straddling zero.
        "cancellation" => {
            let (a, b) = (small(rng), small(rng));
            ((-a.0, a.1), b)
        }
        // Endpoints at and beside a power of two, 2^-40..2^39.
        "discontinuities" => {
            let e = rng.below(80) as i32 - 40;
            let den = 1_i128 << (52 - e);
            (
                ((1 << 52) + rng.range(-2, 0), den),
                ((1 << 52) + rng.range(0, 2), den),
            )
        }
        // Zero-width intervals and zero.
        "singularities" => {
            let a = if rng.below(4) == 0 {
                (0, 1)
            } else {
                small(rng)
            };
            (a, a)
        }
        _ => {
            let big = TWO_53 - rng.range(1, 4);
            let a = [(big, 1), (1, big), (big, big - 1), small(rng)][rng.below(4) as usize];
            let b = [(big, 1), (1, 1), small(rng)][rng.below(3) as usize];
            pair(a, b)
        }
    };
    ElemInput::Convert { lo, hi, from, to }
}

fn factor(u: MolarMassUnit) -> f64 {
    match u {
        MolarMassUnit::GramPerMole => 1.0,
        MolarMassUnit::KilogramPerMole => 1000.0,
    }
}

/// Run one element-operation input: `Ok(true)` contained, `Ok(false)` refused as documented, `Err` counterexample.
fn check_elem(
    op: ElemOp,
    input: &ElemInput,
    table: &AtomicWeightTable,
    pack: &RefPack,
) -> Result<bool, String> {
    match input {
        ElemInput::Counts {
            counts,
            unit,
            refuse,
        } => {
            let map: ElementCounts = counts
                .iter()
                .map(|(i, c)| (pack.weights[*i].element, *c))
                .collect();
            let got = match op {
                ElemOp::Mr => relative_molecular_mass(table, &map),
                _ => molar_mass(table, &map, *unit),
            };
            let enc = match (got, refuse) {
                (Err(r), Some(code)) if r.code == *code => return Ok(false),
                (Err(r), None) if r.code == RefusalCode::Overflow => return Ok(false),
                (Err(r), _) => {
                    return Err(format!(
                        "refused {} ({r:?}), expected {refuse:?}",
                        r.code.as_str()
                    ));
                }
                (Ok(e), Some(code)) => {
                    return Err(format!("answered {e:?} where {code:?} is documented"));
                }
                (Ok(e), None) => e,
            };
            let (mut lo, mut hi) = (dd::ZERO, dd::ZERO);
            for (i, c) in counts {
                let cd = Dd::from_f64(*c as f64);
                lo = lo.add(cd.mul(pack.weights[*i].lo));
                hi = hi.add(cd.mul(pack.weights[*i].hi));
            }
            if matches!(op, ElemOp::MolarMass) {
                let f = Dd::from_f64(factor(*unit));
                lo = lo.mul(pack.m_u.0).div(f);
                hi = hi.mul(pack.m_u.1).div(f);
            }
            check_mass(&enc, lo, hi)
        }
        ElemInput::Convert { lo, hi, from, to } => {
            let exact = RationalInterval::new(
                Rational::new(lo.0, lo.1).map_err(|e| format!("{e:?}"))?,
                Rational::new(hi.0, hi.1).map_err(|e| format!("{e:?}"))?,
            )
            .map_err(|e| format!("{e:?}"))?;
            let value = match MassEnclosure::from_exact(exact) {
                Ok(v) => v,
                Err(r) if r.code == RefusalCode::Overflow => return Ok(false),
                Err(r) => return Err(format!("from_exact refused {r:?}")),
            };
            let enc = match convert(value, *from, *to) {
                Ok(e) => e,
                Err(r) if r.code == RefusalCode::Overflow => return Ok(false),
                Err(r) => return Err(format!("convert refused {r:?}")),
            };
            let scale = Dd::from_f64(factor(*from)).div(Dd::from_f64(factor(*to)));
            let r = |(n, d): (i128, i128)| Dd::from_i128(n).div(Dd::from_i128(d)).mul(scale);
            check_mass(&enc, r(*lo), r(*hi))
        }
    }
}

fn check_mass(enc: &MassEnclosure, lo: Dd, hi: Dd) -> Result<bool, String> {
    let e = enc.enclosure();
    if contains(e, lo) && contains(e, hi) {
        Ok(true)
    } else {
        Err(format!("reference [{lo:?}, {hi:?}] outside {e:?}"))
    }
}

// ---------------------------------------------------------------------------------------------------------------

struct Tally {
    contained: u64,
    refused: u64,
    failures: Vec<String>,
    digest_input: String,
}

fn run_class(
    op_index: u64,
    class_index: u64,
    mut case: impl FnMut(&mut Rng, u64) -> (String, Result<bool, String>),
) -> (u64, Tally) {
    let base = support::master_seed(0x0604_0004_50de_0000) ^ (op_index << 40) ^ (class_index << 32);
    let mut t = Tally {
        contained: 0,
        refused: 0,
        failures: Vec::new(),
        digest_input: String::new(),
    };
    for i in 0..CASES {
        let s = base.wrapping_add(i);
        let mut rng = Rng::new(s);
        let (input, verdict) = case(&mut rng, i);
        t.digest_input.push_str(&input);
        t.digest_input.push('\n');
        match verdict {
            Ok(true) => t.contained += 1,
            Ok(false) => t.refused += 1,
            Err(why) => t.failures.push(format!("seed {s}: input {input}: {why}")),
        }
    }
    (base, t)
}

fn line(op: &str, class: &str, base: u64, t: &Tally, started: Instant) -> String {
    Line::check(BEAD, format!("soundness/{op}/{class}"), started)
        .input("seed", seed(base))
        .input("cases", b3(t.digest_input.as_bytes()))
        .outcome(if t.failures.is_empty() {
            "PASS"
        } else {
            "FAIL"
        })
        .extra(
            "seed_range",
            support::json_str(&format!("{base}..={}", base.wrapping_add(CASES - 1))),
        )
        .extra("cases_run", CASES.to_string())
        .extra("contained", t.contained.to_string())
        .extra("refused", t.refused.to_string())
        .render()
}

#[test]
fn fs_ivl_operations_enclose_the_double_double_reference_in_every_domain_class() {
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for (oi, op) in Op::ALL.into_iter().enumerate() {
        for (ci, class) in CLASSES.into_iter().enumerate() {
            let started = Instant::now();
            let (base, t) = run_class(oi as u64, ci as u64, |rng, _| {
                let (x, y) = ivl_input(op, class, rng);
                let enc = op.apply(x, y);
                (
                    format!("{x:?} {y:?} -> {enc:?}"),
                    check_ivl(op, x, y, enc).map(|()| true),
                )
            });
            lines.push(line(op.name(), class, base, &t, started));
            failures.extend(
                t.failures
                    .iter()
                    .take(5)
                    .map(|f| format!("{} {class}: {f}", op.name())),
            );
        }
    }
    support::emit("bd-604.04-soundness-fs-ivl.jsonl", &lines);
    assert!(
        failures.is_empty(),
        "counterexamples:\n{}",
        failures.join("\n")
    );
}

#[test]
fn element_operations_enclose_the_double_double_reference_in_every_domain_class() {
    let table = AtomicWeightTable::pinned().unwrap();
    let pack = ref_pack();
    assert_eq!(
        pack.weights.len(),
        table.weights().count(),
        "the independent parse reads every weight"
    );
    let n = pack.weights.len();
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for (oi, op) in ElemOp::ALL.into_iter().enumerate() {
        for (ci, class) in CLASSES.into_iter().enumerate() {
            let started = Instant::now();
            let (base, t) = run_class(10 + oi as u64, ci as u64, |rng, i| {
                let input = match op {
                    ElemOp::Convert => convert_input(class, rng),
                    _ => counts_input(class, rng, n, i),
                };
                let verdict = check_elem(op, &input, table, &pack);
                (format!("{input:?}"), verdict)
            });
            lines.push(line(op.name(), class, base, &t, started));
            // A class cannot pass on refusals alone.
            assert!(
                t.contained >= CASES / 4,
                "{} {class}: only {} of {CASES} inputs reached an enclosure",
                op.name(),
                t.contained
            );
            failures.extend(
                t.failures
                    .iter()
                    .take(5)
                    .map(|f| format!("{} {class}: {f}", op.name())),
            );
        }
    }
    support::emit("bd-604.04-soundness-elements.jsonl", &lines);
    assert!(
        failures.is_empty(),
        "counterexamples:\n{}",
        failures.join("\n")
    );
}

/// Planted: an interval computed with round-to-nearest endpoints and no outward step is not an enclosure, and the
/// same checker finds it; the reference itself is exact on single operations (a sum and product of two doubles).
#[test]
fn the_checker_catches_a_rounded_but_not_outward_enclosure() {
    let started = Instant::now();
    let (base, t) = run_class(99, 2, |rng, _| {
        let (x, y) = ivl_input(Op::Add, "cancellation", rng);
        let x = Interval::point(x.lo() * 3.0);
        let y = Interval::point(y.hi() / 7.0);
        let planted = Interval::point(x.lo() + y.lo());
        (
            format!("{x:?} {y:?}"),
            check_ivl(Op::Add, x, y, planted).map(|()| true),
        )
    });
    support::emit(
        "bd-604.04-planted.jsonl",
        &[
            Line::check(BEAD, "soundness/planted/round-to-nearest", started)
                .input("seed", seed(base))
                .input("cases", b3(t.digest_input.as_bytes()))
                .outcome(if t.failures.is_empty() {
                    "FAIL"
                } else {
                    "PASS"
                })
                .extra("caught", t.failures.len().to_string())
                .render(),
        ],
    );
    assert!(
        t.failures.len() as u64 > CASES / 4,
        "the planted enclosure escaped: caught {} of {CASES}",
        t.failures.len()
    );
    // The reference is exact where it should be: 1 + 2^-60 and (1 + 2^-30)^2 keep their low parts.
    let s = Dd::from_f64(1.0).add(Dd::from_f64(dd::pow2(-60)));
    assert_eq!(s.place(1.0), Ordering::Less);
    assert_eq!(s.place(1.0_f64.next_up()), Ordering::Greater);
    let p = Dd::from_f64(1.0 + dd::pow2(-30)).mul(Dd::from_f64(1.0 + dd::pow2(-30)));
    assert_eq!(p.place(1.0 + dd::pow2(-29)), Ordering::Less);
    // And comparisons at the extremes: [MAX, ∞] contains MAX·2.
    let over = Dd::from_f64(f64::MAX).mul(Dd::from_f64(2.0));
    assert!(contains(Interval::new(f64::MAX, f64::INFINITY), over));
    assert!(!contains(Interval::point(f64::MAX), over));
    let under = Dd::from_f64(5e-324).mul(Dd::from_f64(0.25));
    assert!(contains(Interval::new(0.0, 5e-324), under));
    assert!(!contains(Interval::point(0.0), under));
    // `convert` to its own unit is the identity on its argument (so the classes above always convert).
    let v = MassEnclosure::from_exact(
        RationalInterval::new(Rational::new(1, 3).unwrap(), Rational::new(2, 3).unwrap()).unwrap(),
    )
    .unwrap();
    for u in [MolarMassUnit::GramPerMole, MolarMassUnit::KilogramPerMole] {
        let same = convert(v, u, u).unwrap();
        assert_eq!(same.exact(), v.exact());
        assert_eq!(same.enclosure(), v.enclosure());
    }
}

#[test]
fn rational_and_interval_enclosures_contain_double_double_reference_across_i128_range() {
    let base = support::master_seed(0x0604_0004_e4c1_0000);
    let mut rng = Rng::new(base);
    assert_eq!(rational_enclosure(Rational::ZERO), Interval::point(0.0));
    let exact_cases = [
        Rational::ZERO,
        Rational::new(1, 3).unwrap(),
        Rational::new(-1, 3).unwrap(),
        Rational::new(i128::MAX, 1).unwrap(),
        Rational::new(-i128::MAX, 1).unwrap(),
        Rational::new(1, i128::MAX).unwrap(),
        Rational::new(-1, i128::MAX).unwrap(),
        Rational::new(i128::MAX, i128::MAX - 1).unwrap(),
        Rational::new(-(i128::MAX - 7), i128::MAX).unwrap(),
    ];
    for r in exact_cases {
        let enc = rational_enclosure(r);
        let truth = Dd::from_i128(r.numerator()).div(Dd::from_i128(r.denominator()));
        assert!(
            contains(enc, truth),
            "rational_enclosure({r}) = {enc:?} missed double-double truth {truth:?}"
        );
    }
    for i in 0..CASES {
        let pick = |rng: &mut Rng, mode: u64| -> Rational {
            let s = if rng.below(2) == 0 { 1_i128 } else { -1_i128 };
            match mode {
                0 => Rational::new(s * wide(rng, 1 << 90, i128::MAX - 1), wide(rng, 1, 1 << 30))
                    .unwrap(),
                1 => Rational::new(s * wide(rng, 1, 1 << 30), wide(rng, 1 << 90, i128::MAX - 1))
                    .unwrap(),
                2 => {
                    let e = rng.below(105);
                    let n = (1_i128 << e) + rng.range(-3, 3);
                    let d = (1_i128 << rng.below(105)) + rng.range(0, 3);
                    Rational::new(s * n, d.max(1)).unwrap()
                }
                _ => Rational::new(s * wide(rng, 1, 1 << 100), wide(rng, 1, 1 << 100)).unwrap(),
            }
        };
        let a = pick(&mut rng, i % 4);
        let b = pick(&mut rng, (i + 1) % 4);
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        let enc_a = rational_enclosure(a);
        let truth_a = Dd::from_i128(a.numerator()).div(Dd::from_i128(a.denominator()));
        assert!(
            contains(enc_a, truth_a),
            "case {i}: rational_enclosure({a}) = {enc_a:?} missed {truth_a:?}"
        );
        let iv = interval_enclosure(RationalInterval::new(lo, hi).unwrap());
        let truth_lo = Dd::from_i128(lo.numerator()).div(Dd::from_i128(lo.denominator()));
        let truth_hi = Dd::from_i128(hi.numerator()).div(Dd::from_i128(hi.denominator()));
        assert!(
            contains(iv, truth_lo) && contains(iv, truth_hi),
            "case {i}: interval_enclosure([{lo}, {hi}]) = {iv:?} missed endpoints"
        );
    }
}
