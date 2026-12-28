//! FW-58.02 property tests on a small seeded LCG (no external crates).
//!
//! 1. Random formulas built from the table (nesting, counts, hydrate dots, multipliers) read back to the count
//!    vector the generator computed independently, and `Counts::to_formula` round-trips.
//! 2. The enclosure is strictly monotone: raising a count, or adding an element, raises both ends.
//! 3. Any charge sign planted into a valid formula refuses as a charge.

use std::collections::BTreeMap;

use fchem_xcheck::{Counts, XcheckError, enclosure, enclosure_of_counts, parse_formula, table};

/// Knuth's MMIX LCG. The wrapping is the generator's definition, not checker arithmetic.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn index(&mut self, n: usize) -> usize {
        usize::try_from(self.below(n as u64)).unwrap()
    }

    fn coin(&mut self) -> bool {
        self.below(2) == 0
    }
}

enum Node {
    Atom {
        sym: String,
        n: u64,
        explicit_one: bool,
    },
    Group {
        body: Vec<Node>,
        square: bool,
        n: u64,
        explicit_one: bool,
    },
}

fn gen_seq(rng: &mut Lcg, symbols: &[String], depth: u32) -> Vec<Node> {
    let len = 1 + rng.below(4);
    (0..len)
        .map(|_| {
            let n = 1 + rng.below(12);
            let explicit_one = rng.coin();
            if depth < 3 && rng.below(4) == 0 {
                Node::Group {
                    body: gen_seq(rng, symbols, depth + 1),
                    square: rng.coin(),
                    n,
                    explicit_one,
                }
            } else {
                Node::Atom {
                    sym: symbols[rng.index(symbols.len())].clone(),
                    n,
                    explicit_one,
                }
            }
        })
        .collect()
}

fn push_count(out: &mut String, n: u64, explicit_one: bool) {
    if n != 1 || explicit_one {
        out.push_str(&n.to_string());
    }
}

fn render(nodes: &[Node], out: &mut String) {
    for node in nodes {
        match node {
            Node::Atom {
                sym,
                n,
                explicit_one,
            } => {
                out.push_str(sym);
                push_count(out, *n, *explicit_one);
            }
            Node::Group {
                body,
                square,
                n,
                explicit_one,
            } => {
                out.push(if *square { '[' } else { '(' });
                render(body, out);
                out.push(if *square { ']' } else { ')' });
                push_count(out, *n, *explicit_one);
            }
        }
    }
}

fn eval(nodes: &[Node], mult: u64, acc: &mut BTreeMap<String, u64>) {
    for node in nodes {
        match node {
            Node::Atom { sym, n, .. } => *acc.entry(sym.clone()).or_insert(0) += n * mult,
            Node::Group { body, n, .. } => eval(body, n * mult, acc),
        }
    }
}

/// A random formula string and the count vector it denotes, computed from the tree, not by the reader.
fn gen_formula(rng: &mut Lcg, symbols: &[String]) -> (String, BTreeMap<String, u64>) {
    let parts = 1 + rng.below(3);
    let (mut text, mut acc) = (String::new(), BTreeMap::new());
    for p in 0..parts {
        let mut mult = 1;
        if p > 0 {
            text.push(if rng.coin() { '.' } else { '\u{00B7}' });
            if rng.coin() {
                mult = 1 + rng.below(9);
                text.push_str(&mult.to_string());
            }
        }
        let body = gen_seq(rng, symbols, 0);
        render(&body, &mut text);
        eval(&body, mult, &mut acc);
    }
    (text, acc)
}

fn symbols() -> Vec<String> {
    table()
        .unwrap()
        .elements()
        .iter()
        .map(|e| e.symbol.clone())
        .collect()
}

fn counts_of(map: &BTreeMap<String, u64>) -> Counts {
    Counts::new(map.iter().map(|(s, n)| (s.as_str(), *n))).unwrap()
}

#[test]
fn random_formulas_round_trip_through_the_reader() {
    let syms = symbols();
    let mut rng = Lcg(0x5EED_F058_0002);
    for case in 0..2000 {
        let (text, expected) = gen_formula(&mut rng, &syms);
        let got =
            parse_formula(&text).unwrap_or_else(|e| panic!("case {case}: {text:?} refused: {e}"));
        assert_eq!(got, counts_of(&expected), "case {case}: {text:?}");
        let flat = got.to_formula();
        assert_eq!(
            parse_formula(&flat).unwrap(),
            got,
            "case {case}: flat {flat:?}"
        );
        assert_eq!(
            enclosure(&text).unwrap(),
            enclosure(&flat).unwrap(),
            "case {case}"
        );
    }
}

#[test]
fn enclosure_is_strictly_monotone_in_counts() {
    let syms = symbols();
    let mut rng = Lcg(0xFEED_0058_0002);
    for case in 0..500 {
        let mut map: BTreeMap<String, u64> = BTreeMap::new();
        for _ in 0..1 + rng.below(5) {
            *map.entry(syms[rng.index(syms.len())].clone()).or_insert(0) +=
                1 + rng.below(1_000_000);
        }
        let (lo, hi) = enclosure_of_counts(&counts_of(&map)).unwrap();
        assert!(lo.is_positive() && lo < hi, "case {case}");

        let keys: Vec<String> = map.keys().cloned().collect();
        let bumped_key = keys[rng.index(keys.len())].clone();
        let mut bumped = map.clone();
        *bumped.get_mut(&bumped_key).unwrap() += 1 + rng.below(1000);
        let (lo2, hi2) = enclosure_of_counts(&counts_of(&bumped)).unwrap();
        assert!(lo2 > lo && hi2 > hi, "case {case}: raising {bumped_key}");

        let absent: Vec<&String> = syms.iter().filter(|s| !map.contains_key(*s)).collect();
        let mut grown = map.clone();
        grown.insert(absent[rng.index(absent.len())].clone(), 1 + rng.below(10));
        let (lo3, hi3) = enclosure_of_counts(&counts_of(&grown)).unwrap();
        assert!(lo3 > lo && hi3 > hi, "case {case}: adding an element");
    }
}

#[test]
fn planted_charges_always_refuse_as_charges() {
    let syms = symbols();
    let mut rng = Lcg(0xC4A2_6E58_0002);
    let signs = ['+', '-', '^', '\u{207A}', '\u{207B}', '\u{2212}'];
    for case in 0..500 {
        let (text, _) = gen_formula(&mut rng, &syms);
        let cuts: Vec<usize> = (0..=text.len())
            .filter(|i| text.is_char_boundary(*i))
            .collect();
        let at = cuts[rng.index(cuts.len())];
        let sign = signs[rng.index(signs.len())];
        let planted = format!("{}{sign}{}", &text[..at], &text[at..]);
        assert_eq!(
            parse_formula(&planted),
            Err(XcheckError::Charge { pos: at, ch: sign }),
            "case {case}: {planted:?}"
        );
    }
}
