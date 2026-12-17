//! FW-64.03: the main molar-mass path against `fchem-xcheck` over a whole finite domain, not a sample.
//!
//! Domain: every formula with one or two distinct elements among the 84 with a CIAAW standard atomic weight, each
//! count 1 to 64. That is 84 × 64 + C(84, 2) × 64² = 5,376 + 14,278,656 = 14,284,032 formulas. Each pair is written
//! once, in the second table's order, with a count of 1 left implicit (`H2O` style, `CO`, `NaCl`).
//!
//! Both checkers must give the same exact rational endpoints, and fs-ivl's `f64` enclosure on the main path must
//! contain them. The two comparison paths are those of `xcheck_differential.rs` (FW-58.03), unchanged.
//!
//! Planted control: the FW-58.03 test copy of the second table, with carbon's low end moved one unit in its last
//! digit, must make every carbon-bearing formula in the domain disagree, and no other.
//!
//! No-claim: agreement here says nothing about formulas with three or more elements, counts above 64, charges,
//! isotopes or parentheses beyond FW-58.03's sample. A transcription error common to both tables would agree.

#![forbid(unsafe_code)]

use std::time::Instant;

use fchem_elements::molar_mass::{MolarMassUnit, molar_mass};
use fchem_elements::table::AtomicWeightTable;
use fchem_elements::{Rational, RationalInterval};
use fchem_formula::Formula;
use fchem_xcheck::{CIAAW_TSV, Rational as XRational, Table, molar_mass_constant, parse_formula};

type Pair = (i128, i128);
const MAX_COUNT: u32 = 64;
const ELEMENTS: usize = 84;
const DOMAIN: usize = ELEMENTS * 64 + ELEMENTS * (ELEMENTS - 1) / 2 * 64 * 64;

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

fn reduced((n, d): Pair) -> Pair {
    let g = gcd(n, d).max(1);
    let s = if d < 0 { -1 } else { 1 };
    (s * n / g, s * d / g)
}

/// The main path's exact enclosure, after checking fs-ivl's `f64` enclosure contains it.
fn main_side(text: &str) -> Result<(Pair, Pair), String> {
    let formula = Formula::parse(text).map_err(|e| format!("parse: {e:?}"))?;
    let counts = formula
        .neutral_element_counts()
        .map_err(|e| format!("counts: {e:?}"))?;
    let table = AtomicWeightTable::pinned().map_err(|e| format!("table: {e:?}"))?;
    let m = molar_mass(table, &counts, MolarMassUnit::GramPerMole)
        .map_err(|e| format!("molar mass: {e:?}"))?;
    let exact = m.exact();
    let outer = RationalInterval::new(
        Rational::from_f64_exact(m.enclosure().lo()).map_err(|e| format!("f64 lo: {e:?}"))?,
        Rational::from_f64_exact(m.enclosure().hi()).map_err(|e| format!("f64 hi: {e:?}"))?,
    )
    .map_err(|e| format!("f64 interval: {e:?}"))?;
    if !(outer.contains(exact.lo()) && outer.contains(exact.hi())) {
        return Err(format!("fs-ivl enclosure {outer} misses the exact {exact}"));
    }
    let pair = |r: Rational| reduced((r.numerator(), r.denominator()));
    Ok((pair(exact.lo()), pair(exact.hi())))
}

/// xcheck's enclosure, or the same arithmetic over a substitute table (the planted arm).
fn xcheck_side(text: &str, table: Option<&Table>) -> Result<(Pair, Pair), String> {
    let Some(table) = table else {
        let (lo, hi) = fchem_xcheck::enclosure(text).map_err(|e| format!("{e:?}"))?;
        return Ok((reduced(lo.to_pair()), reduced(hi.to_pair())));
    };
    let counts = parse_formula(text).map_err(|e| format!("{e:?}"))?;
    let mu = molar_mass_constant().map_err(|e| format!("{e:?}"))?;
    let (mut lo, mut hi) = (XRational::ZERO, XRational::ZERO);
    for (symbol, n) in counts.iter() {
        let w = table
            .get(symbol)
            .ok_or_else(|| format!("unknown {symbol}"))?;
        let n = XRational::from_int(i128::from(n)).map_err(|e| format!("{e:?}"))?;
        lo = lo
            .checked_add(n.checked_mul(w.low).map_err(|e| format!("{e:?}"))?)
            .map_err(|e| format!("{e:?}"))?;
        hi = hi
            .checked_add(n.checked_mul(w.high).map_err(|e| format!("{e:?}"))?)
            .map_err(|e| format!("{e:?}"))?;
    }
    let lo = mu.lo.checked_mul(lo).map_err(|e| format!("{e:?}"))?;
    let hi = mu.hi.checked_mul(hi).map_err(|e| format!("{e:?}"))?;
    Ok((reduced(lo.to_pair()), reduced(hi.to_pair())))
}

fn term(symbol: &str, count: u32) -> String {
    if count == 1 {
        symbol.to_owned()
    } else {
        format!("{symbol}{count}")
    }
}

#[derive(Default)]
struct Tally {
    formulas: usize,
    both_answer: usize,
    both_refuse: usize,
    carbon_disagreements: usize,
    disagreements: Vec<String>,
    disagreement_count: usize,
}

impl Tally {
    fn add(&mut self, other: Tally) {
        self.formulas += other.formulas;
        self.both_answer += other.both_answer;
        self.both_refuse += other.both_refuse;
        self.carbon_disagreements += other.carbon_disagreements;
        self.disagreement_count += other.disagreement_count;
        self.disagreements
            .extend(other.disagreements.into_iter().take(20));
    }

    fn check(&mut self, text: &str, has_carbon: bool, table: Option<&Table>) {
        self.formulas += 1;
        match (main_side(text), xcheck_side(text, table)) {
            (Ok(a), Ok(b)) if a == b => self.both_answer += 1,
            (Err(e), Err(_)) if !e.starts_with("fs-ivl") => self.both_refuse += 1,
            (a, b) => {
                self.disagreement_count += 1;
                self.carbon_disagreements += usize::from(has_carbon);
                if self.disagreements.len() < 20 {
                    self.disagreements
                        .push(format!("{text:?}: main {a:?} | xcheck {b:?}"));
                }
            }
        }
    }
}

/// Every formula in the domain whose elements pass `keep`, split over at most 8 threads.
fn sweep(table: Option<&Table>, keep: &(dyn Fn(&str, Option<&str>) -> bool + Sync)) -> Tally {
    let symbols: Vec<&str> = fchem_xcheck::table()
        .expect("xcheck table")
        .elements()
        .iter()
        .map(|w| w.symbol.as_str())
        .collect();
    assert_eq!(
        symbols.len(),
        ELEMENTS,
        "the second table has 84 standard weights"
    );
    let mut tasks: Vec<(usize, Option<usize>)> = (0..ELEMENTS).map(|i| (i, None)).collect();
    tasks.extend((0..ELEMENTS).flat_map(|i| (i + 1..ELEMENTS).map(move |j| (i, Some(j)))));
    let threads = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(8);
    let symbols = &symbols;
    let tasks = &tasks;
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|t| {
                scope.spawn(move || {
                    let mut tally = Tally::default();
                    for &(i, j) in tasks.iter().skip(t).step_by(threads) {
                        let (a, b) = (symbols[i], j.map(|j| symbols[j]));
                        if !keep(a, b) {
                            continue;
                        }
                        let has_carbon = a == "C" || b == Some("C");
                        for ca in 1..=MAX_COUNT {
                            let head = term(a, ca);
                            match b {
                                None => tally.check(&head, has_carbon, table),
                                Some(b) => {
                                    for cb in 1..=MAX_COUNT {
                                        tally.check(
                                            &format!("{head}{}", term(b, cb)),
                                            has_carbon,
                                            table,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    tally
                })
            })
            .collect();
        let mut total = Tally::default();
        for w in workers {
            total.add(w.join().expect("sweep thread"));
        }
        total
    })
}

#[test]
fn fw_64_03_every_one_and_two_element_formula_to_count_64_agrees_exactly() {
    let started = Instant::now();
    let total = sweep(None, &|_, _| true);
    for line in &total.disagreements {
        println!("FW64_03_DISAGREE {line}");
    }
    println!(
        "FW64_03_SUMMARY {{\"domain\":\"1 or 2 distinct elements of the 84 with standard weights, counts 1-64\",\"expected\":{DOMAIN},\"formulas\":{},\"both_answer\":{},\"both_refuse\":{},\"disagreements\":{},\"elapsed_ms\":{}}}",
        total.formulas,
        total.both_answer,
        total.both_refuse,
        total.disagreement_count,
        started.elapsed().as_millis()
    );
    assert_eq!(DOMAIN, 14_284_032);
    assert_eq!(
        total.formulas, DOMAIN,
        "the sweep covered the stated domain"
    );
    assert_eq!(total.disagreement_count, 0, "see FW64_03_DISAGREE lines");
    assert_eq!(
        total.both_answer, DOMAIN,
        "every formula in the domain has an enclosure on both sides"
    );
}

#[test]
fn fw_64_03_a_one_digit_change_in_carbon_is_caught_on_the_domain() {
    let honest = Table::parse(CIAAW_TSV).expect("unplanted copy parses");
    let row = "C\t6\tinterval\t12.0096\t12.0116\t";
    assert_eq!(CIAAW_TSV.matches(row).count(), 1, "carbon's row");
    let planted = Table::parse(&CIAAW_TSV.replace(row, "C\t6\tinterval\t12.0097\t12.0116\t"))
        .expect("planted parses");
    // Every formula with carbon or hydrogen: 340,032 carbon-bearing ones, and hydrogen ones that must still agree.
    let keep =
        |a: &str, b: Option<&str>| [a, b.unwrap_or("")].iter().any(|s| matches!(*s, "C" | "H"));
    let carbon = 64 + (ELEMENTS - 1) * 64 * 64;

    let unplanted = sweep(Some(&honest), &keep);
    assert_eq!(
        unplanted.disagreement_count, 0,
        "{:?}",
        unplanted.disagreements
    );
    let caught = sweep(Some(&planted), &keep);
    println!(
        "FW64_03_PLANTED {{\"formulas\":{},\"carbon_bearing\":{carbon},\"disagreements\":{},\"carbon_disagreements\":{},\"unplanted_disagreements\":{}}}",
        caught.formulas,
        caught.disagreement_count,
        caught.carbon_disagreements,
        unplanted.disagreement_count
    );
    assert_eq!(caught.formulas, unplanted.formulas);
    assert!(
        caught.formulas > carbon,
        "the control also holds formulas without carbon"
    );
    assert_eq!(
        caught.carbon_disagreements, carbon,
        "every carbon formula disagrees"
    );
    assert_eq!(
        caught.disagreement_count, carbon,
        "and no formula without carbon does"
    );
}
