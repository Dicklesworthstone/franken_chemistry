//! FW-58.03: the main molar-mass path against `fchem-xcheck`, exactly.
//!
//! Main path: `fchem_formula::Formula::parse` → `neutral_element_counts` → `fchem_elements::molar_mass::molar_mass`
//! (the pinned CIAAW pack, `M_u` from the pack, exact `i128` rationals and an fs-ivl `f64` enclosure). Second path:
//! `fchem_xcheck::enclosure`, written clean-room with its own reader, its own transcription of the same CIAAW table
//! and its own rationals. The two share no code; this file is the only place they meet.
//!
//! Corpus: the site's demo formulas, every formula-shaped quoted string in the workspace's Rust, the site's
//! TypeScript and the data fixtures beside them (TOML, JSON, JSON lines), and 100,000 generated formulas (1 to 8 elements, counts 1 to 200, parentheses, `·` adducts, and a
//! few elements without a standard weight). Both readers are fed only the grammar they share: parentheses, counts
//! and the middle dot (fchem-formula also reads `[`, xcheck also reads `.`).
//!
//! A disagreement is any of: one side answers and the other refuses; the exact endpoints differ; fs-ivl's `f64`
//! enclosure fails to contain the exact interval. Each one is printed with both derivations.
//!
//! Null calibration: a copy of xcheck's table with carbon's low end moved by one unit in its last digit must
//! disagree on every carbon-bearing formula, and an unplanted copy must agree everywhere.
//!
//! No-claim: agreement shows the two implementations compute the same enclosure on this corpus. Both rest on
//! CIAAW 2024 and CODATA 2022 as printed; a transcription error common to both would agree (FW-58.01 compares the
//! transcriptions themselves). Exact refusal codes are not compared, only answer versus refusal.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

use fchem_elements::molar_mass::{MolarMassUnit, molar_mass};
use fchem_elements::table::AtomicWeightTable;
use fchem_elements::{Rational, RationalInterval};
use fchem_formula::Formula;
use fchem_xcheck::{CIAAW_TSV, NO_STANDARD_WEIGHT, Rational as XRational, Table, molar_mass_constant, parse_formula};

type Pair = (i128, i128);
const SEED: u64 = 0x5803_0000_0001;
const GENERATED: usize = 100_000;
const DEMOS: [&str; 10] = [
    "C9H6N2O2",
    "H2O",
    "C6H12O6",
    "C2H6O2",
    "CuSO4·5H2O",
    "C15H10N2O2",
    "C4H10O2",
    "CO2",
    "CH4N2O",
    "C3H8O3",
];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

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
    let counts = formula.neutral_element_counts().map_err(|e| format!("counts: {e:?}"))?;
    let table = AtomicWeightTable::pinned().map_err(|e| format!("table: {e:?}"))?;
    let m = molar_mass(table, &counts, MolarMassUnit::GramPerMole).map_err(|e| format!("molar mass: {e:?}"))?;
    let exact = m.exact();
    let outer = RationalInterval::new(
        Rational::from_f64_exact(m.enclosure().lo()).map_err(|e| format!("f64 lo: {e:?}"))?,
        Rational::from_f64_exact(m.enclosure().hi()).map_err(|e| format!("f64 hi: {e:?}"))?,
    )
    .map_err(|e| format!("f64 interval: {e:?}"))?;
    if !(outer.contains(exact.lo()) && outer.contains(exact.hi())) {
        // `compare` reports this as a disagreement whatever xcheck says.
        return Err(format!("fs-ivl enclosure {outer} misses the exact {exact}"));
    }
    let pair = |r: Rational| reduced((r.numerator(), r.denominator()));
    Ok((pair(exact.lo()), pair(exact.hi())))
}

/// xcheck's enclosure, or the same arithmetic over a substitute table (the null-calibration arm).
fn xcheck_side(text: &str, table: Option<&Table>) -> Result<(Pair, Pair), String> {
    let Some(table) = table else {
        let (lo, hi) = fchem_xcheck::enclosure(text).map_err(|e| format!("{e:?}"))?;
        return Ok((reduced(lo.to_pair()), reduced(hi.to_pair())));
    };
    let counts = parse_formula(text).map_err(|e| format!("{e:?}"))?;
    let mu = molar_mass_constant().map_err(|e| format!("{e:?}"))?;
    let (mut lo, mut hi) = (XRational::ZERO, XRational::ZERO);
    for (symbol, n) in counts.iter() {
        let w = table.get(symbol).ok_or_else(|| format!("unknown {symbol}"))?;
        let n = XRational::from_int(i128::from(n)).map_err(|e| format!("{e:?}"))?;
        lo = lo.checked_add(n.checked_mul(w.low).map_err(|e| format!("{e:?}"))?).map_err(|e| format!("{e:?}"))?;
        hi = hi.checked_add(n.checked_mul(w.high).map_err(|e| format!("{e:?}"))?).map_err(|e| format!("{e:?}"))?;
    }
    let lo = mu.lo.checked_mul(lo).map_err(|e| format!("{e:?}"))?;
    let hi = mu.hi.checked_mul(hi).map_err(|e| format!("{e:?}"))?;
    Ok((reduced(lo.to_pair()), reduced(hi.to_pair())))
}

#[derive(Default, Debug)]
struct Tally {
    both_answer: usize,
    both_refuse: usize,
    disagreements: Vec<String>,
}

fn compare(corpus: &[String], table: Option<&Table>) -> Tally {
    let mut t = Tally::default();
    for text in corpus {
        match (main_side(text), xcheck_side(text, table)) {
            (Ok(a), Ok(b)) if a == b => t.both_answer += 1,
            (Err(e), Err(_)) if !e.starts_with("fs-ivl") => t.both_refuse += 1,
            (a, b) => t.disagreements.push(format!("{text:?}: main {a:?} | xcheck {b:?}")),
        }
    }
    t
}

/// Every quoted string in the workspace's Rust, the site's TypeScript and their data fixtures that looks like a formula.
fn literals() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.join("crates"), root.join("web/src")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if p.is_dir() {
                if !matches!(name, "target" | "node_modules" | ".rch-tmp") {
                    stack.push(p);
                }
            } else if [".rs", ".ts", ".toml", ".json", ".jsonl"].iter().any(|x| name.ends_with(x)) {
                files.push(p);
            }
        }
    }
    let mut out = BTreeSet::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        for (i, s) in text.split('"').enumerate() {
            let shaped = i % 2 == 1
                && (2..=40).contains(&s.len())
                && s.starts_with(|c: char| c.is_ascii_uppercase())
                && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '(' | ')' | '·'))
                && (s.chars().any(|c| c.is_ascii_digit()) || s.chars().filter(char::is_ascii_uppercase).count() >= 2);
            if shaped {
                out.insert(s.to_owned());
            }
        }
    }
    out.into_iter().collect()
}

fn generated(n: usize, seed: u64) -> Vec<String> {
    let weighted: Vec<&str> = fchem_xcheck::table().expect("xcheck table").elements().iter().map(|w| w.symbol.as_str()).collect();
    let mut rng = Rng(seed);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let k = 1 + rng.below(8) as usize;
        let mut symbols: Vec<&str> = Vec::new();
        while symbols.len() < k {
            let s = if rng.below(100) < 2 {
                NO_STANDARD_WEIGHT[rng.below(NO_STANDARD_WEIGHT.len() as u64) as usize]
            } else {
                weighted[rng.below(weighted.len() as u64) as usize]
            };
            if !symbols.contains(&s) {
                symbols.push(s);
            }
        }
        let mut items: Vec<String> = symbols
            .iter()
            .map(|s| {
                let c = 1 + rng.below(200);
                if c == 1 && rng.below(2) == 0 { (*s).to_owned() } else { format!("{s}{c}") }
            })
            .collect();
        // A parenthesised run, sometimes nested once more, with a multiplier of 1 to 9.
        if items.len() >= 2 && rng.below(10) < 3 {
            let a = rng.below(items.len() as u64 - 1) as usize;
            let b = a + 1 + rng.below((items.len() - a - 1) as u64) as usize;
            let mut group = items[a..=b].concat();
            if rng.below(10) == 0 {
                group = format!("({group}){}", 1 + rng.below(9));
            }
            let m = 1 + rng.below(9);
            let wrapped = if m == 1 && rng.below(2) == 0 { format!("({group})") } else { format!("({group}){m}") };
            let mut next = items[..a].to_vec();
            next.push(wrapped);
            next.extend_from_slice(&items[b + 1..]);
            items = next;
        }
        // An adduct: the last item moves after a middle dot with a multiplier of 1 to 12.
        let text = if items.len() >= 2 && rng.below(10) < 2 {
            let last = items.pop().expect("two items");
            let m = 1 + rng.below(12);
            format!("{}·{}{last}", items.concat(), if m == 1 { String::new() } else { m.to_string() })
        } else {
            items.concat()
        };
        out.push(text);
    }
    out
}

#[test]
fn fw_58_03_both_implementations_agree_exactly() {
    let started = Instant::now();
    let demos: Vec<String> = DEMOS.iter().map(|s| (*s).to_owned()).collect();
    let lits = literals();
    let made = generated(GENERATED, SEED);
    let (d, l, g) = (compare(&demos, None), compare(&lits, None), compare(&made, None));
    for line in d.disagreements.iter().chain(&l.disagreements).chain(&g.disagreements).take(60) {
        println!("FW58_03_DISAGREE {line}");
    }
    println!(
        "FW58_03_SUMMARY {{\"seed\":{SEED},\"demos\":{},\"literals\":{},\"generated\":{},\"both_answer\":{},\"both_refuse\":{},\"disagreements\":{},\"elapsed_ms\":{}}}",
        demos.len(),
        lits.len(),
        made.len(),
        d.both_answer + l.both_answer + g.both_answer,
        d.both_refuse + l.both_refuse + g.both_refuse,
        d.disagreements.len() + l.disagreements.len() + g.disagreements.len(),
        started.elapsed().as_millis()
    );
    assert_eq!(d.both_answer, DEMOS.len(), "every demo formula has an enclosure on both sides");
    assert!(lits.len() > 50, "the literal scan found the workspace's formulas: {}", lits.len());
    assert!(g.both_answer > GENERATED * 9 / 10, "most generated formulas have answers on both sides: {g:?}");
    assert!(g.both_refuse > 0, "the elements without a standard weight are refused on both sides");
    assert!(d.disagreements.is_empty() && l.disagreements.is_empty() && g.disagreements.is_empty(), "see FW58_03_DISAGREE lines");
}

#[test]
fn fw_58_03_null_calibration_a_one_digit_change_is_caught_and_no_change_is_not() {
    // 50,000 so the carbon floor below has room: 5,000 held only 241 carbon formulas with an answer.
    let made = generated(50_000, SEED ^ 1);
    let honest = Table::parse(CIAAW_TSV).expect("unplanted copy parses");
    let unplanted = compare(&made, Some(&honest));
    assert!(unplanted.disagreements.is_empty(), "{:?}", &unplanted.disagreements[..unplanted.disagreements.len().min(5)]);

    let row = "C\t6\tinterval\t12.0096\t12.0116\t";
    assert_eq!(CIAAW_TSV.matches(row).count(), 1, "carbon's row");
    let planted = Table::parse(&CIAAW_TSV.replace(row, "C\t6\tinterval\t12.0097\t12.0116\t")).expect("planted copy parses");
    let caught = compare(&made, Some(&planted));
    let carbon_answered = made
        .iter()
        .filter(|f| parse_formula(f).is_ok_and(|c| c.get("C") > 0) && main_side(f).is_ok())
        .count();
    assert!(carbon_answered > 1_000, "the sample has carbon formulas: {carbon_answered}");
    assert_eq!(caught.disagreements.len(), carbon_answered, "every carbon formula with an answer disagrees, and no other");
}
