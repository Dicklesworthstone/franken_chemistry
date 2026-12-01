//! Shared test support: a seeded generator, a grammar-valid formula generator with independently computed expected
//! counts, and §56.0 JSON-lines logging (field names provisional until BD-018 fixes the schema).
#![allow(dead_code)]

use fchem_elements::Element;
use fchem_formula::Atom;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// SplitMix64. A failing case prints its seed so it replays exactly (`FCHEM_TEST_SEED`).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }

    pub fn range(&mut self, lo: i128, hi: i128) -> i128 {
        lo + i128::from(self.below((hi - lo + 1) as u64))
    }

    pub fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            let other = self.below(index as u64 + 1) as usize;
            items.swap(index, other);
        }
    }
}

pub fn master_seed(default: u64) -> u64 {
    std::env::var("FCHEM_TEST_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

// ---------------------------------------------------------------------------------------------------------------
// Formula generator. Expected counts come from the generator's own structure, never from the parser.

#[derive(Clone, Debug)]
pub enum Group {
    Atom {
        element: Element,
        isotope: Option<u16>,
        /// `None` writes no count; `Some(1)` writes an explicit `1`.
        count: Option<i128>,
    },
    Nested {
        /// `(` or `[`.
        open: char,
        inner: Vec<Group>,
        count: Option<i128>,
    },
}

#[derive(Clone, Debug)]
pub struct Part {
    pub groups: Vec<Group>,
    pub charge: i128,
    /// Write `+1` rather than `+` for a unit charge.
    pub explicit_unit_charge: bool,
}

#[derive(Clone, Debug)]
pub struct GenFormula {
    /// The first part has no multiplier; later parts carry `Some(n)` (explicit) or `None` (implicit 1).
    pub parts: Vec<(Option<i128>, Part)>,
}

/// Which §13.2 constructs a formula uses (for coverage accounting).
#[derive(Clone, Copy, Debug, Default)]
pub struct Constructs {
    pub hydrate: bool,
    pub paren: bool,
    pub bracket: bool,
    pub isotope: bool,
    pub count: bool,
    pub charge: bool,
}

pub struct GenOptions {
    pub isotopes: bool,
    pub charges: bool,
    pub hydrates: bool,
    pub max_depth: usize,
}

impl Default for GenOptions {
    fn default() -> Self {
        Self {
            isotopes: true,
            charges: true,
            hydrates: true,
            max_depth: 3,
        }
    }
}

fn gen_count(rng: &mut Rng) -> Option<i128> {
    match rng.below(10) {
        0..=3 => None,
        4 => Some(1),
        5 => Some(rng.range(100, 1_000_000)),
        _ => Some(rng.range(2, 12)),
    }
}

fn gen_group(rng: &mut Rng, options: &GenOptions, depth: usize) -> Group {
    if depth < options.max_depth && rng.chance(25) {
        let inner = (0..rng.range(1, 3))
            .map(|_| gen_group(rng, options, depth + 1))
            .collect();
        return Group::Nested {
            open: if rng.chance(50) { '(' } else { '[' },
            inner,
            count: gen_count(rng),
        };
    }
    let element = Element::from_atomic_number(rng.range(1, 118) as u8).unwrap();
    let isotope = (options.isotopes && rng.chance(15)).then(|| rng.range(1, 300) as u16);
    Group::Atom {
        element,
        isotope,
        count: gen_count(rng),
    }
}

fn gen_part(rng: &mut Rng, options: &GenOptions) -> Part {
    Part {
        groups: (0..rng.range(1, 4))
            .map(|_| gen_group(rng, options, 0))
            .collect(),
        charge: if options.charges && rng.chance(30) {
            let magnitude = rng.range(1, 4);
            if rng.chance(50) {
                magnitude
            } else {
                -magnitude
            }
        } else {
            0
        },
        explicit_unit_charge: rng.chance(30),
    }
}

impl GenFormula {
    pub fn generate(rng: &mut Rng, options: &GenOptions) -> Self {
        let mut parts = vec![(None, gen_part(rng, options))];
        if options.hydrates {
            for _ in 0..rng.below(3) {
                let multiplier = match rng.below(3) {
                    0 => None,
                    _ => Some(rng.range(1, 9)),
                };
                parts.push((multiplier, gen_part(rng, options)));
            }
        }
        Self { parts }
    }

    /// The written formula, in generation order.
    pub fn render(&self) -> String {
        self.render_with(&mut None)
    }

    /// The same formula with the groups at every level in a random order: one composition, another spelling.
    pub fn render_shuffled(&self, rng: &mut Rng) -> String {
        self.render_with(&mut Some(rng))
    }

    fn render_with(&self, rng: &mut Option<&mut Rng>) -> String {
        let mut out = String::new();
        for (index, (multiplier, part)) in self.parts.iter().enumerate() {
            if index > 0 {
                out.push('·');
                if let Some(m) = multiplier {
                    let _ = write!(out, "{m}");
                }
            }
            render_groups(&part.groups, rng, &mut out);
            if part.charge != 0 {
                out.push(if part.charge > 0 { '+' } else { '-' });
                let magnitude = part.charge.unsigned_abs();
                if magnitude != 1 || part.explicit_unit_charge {
                    let _ = write!(out, "{magnitude}");
                }
            }
        }
        out
    }

    /// Expected atom counts and net charge, computed from the structure.
    pub fn expected(&self) -> (BTreeMap<Atom, i128>, i128) {
        let mut atoms = BTreeMap::new();
        let mut charge = 0i128;
        for (multiplier, part) in &self.parts {
            let m = multiplier.unwrap_or(1);
            add_groups(&part.groups, m, &mut atoms);
            charge += m * part.charge;
        }
        (atoms, charge)
    }

    pub fn constructs(&self) -> Constructs {
        let mut c = Constructs {
            hydrate: self.parts.len() > 1,
            ..Constructs::default()
        };
        for (multiplier, part) in &self.parts {
            c.count |= multiplier.is_some();
            c.charge |= part.charge != 0;
            visit(&part.groups, &mut c);
        }
        c
    }
}

fn render_groups(groups: &[Group], rng: &mut Option<&mut Rng>, out: &mut String) {
    let mut order: Vec<usize> = (0..groups.len()).collect();
    if let Some(rng) = rng.as_deref_mut() {
        rng.shuffle(&mut order);
    }
    for index in order {
        match &groups[index] {
            Group::Atom {
                element,
                isotope,
                count,
            } => {
                if let Some(mass) = isotope {
                    let _ = write!(out, "[{mass}]");
                }
                out.push_str(element.symbol());
                if let Some(n) = count {
                    let _ = write!(out, "{n}");
                }
            }
            Group::Nested { open, inner, count } => {
                out.push(*open);
                render_groups(inner, rng, out);
                out.push(if *open == '(' { ')' } else { ']' });
                if let Some(n) = count {
                    let _ = write!(out, "{n}");
                }
            }
        }
    }
}

fn add_groups(groups: &[Group], multiplier: i128, atoms: &mut BTreeMap<Atom, i128>) {
    for group in groups {
        match group {
            Group::Atom {
                element,
                isotope,
                count,
            } => {
                *atoms
                    .entry(Atom {
                        element: *element,
                        isotope: *isotope,
                    })
                    .or_insert(0) += multiplier * count.unwrap_or(1);
            }
            Group::Nested { inner, count, .. } => {
                add_groups(inner, multiplier * count.unwrap_or(1), atoms);
            }
        }
    }
}

fn visit(groups: &[Group], c: &mut Constructs) {
    for group in groups {
        match group {
            Group::Atom { isotope, count, .. } => {
                c.isotope |= isotope.is_some();
                c.count |= count.is_some();
            }
            Group::Nested { open, inner, count } => {
                if *open == '(' {
                    c.paren = true;
                } else {
                    c.bracket = true;
                }
                c.count |= count.is_some();
                visit(inner, c);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// §56.0 logging.

pub fn json_str(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `{"blake3":<hash of bytes>,"text":<text>}`: the inputs field names what the case read and its hash.
pub fn input_of(text: &str) -> String {
    format!(
        "{{\"blake3\":{},\"text\":{}}}",
        json_str(&fs_blake3::hash_bytes(text.as_bytes()).to_hex()),
        json_str(text)
    )
}

pub struct LogLine<'a> {
    pub bead: &'a str,
    pub journey: Option<&'a str>,
    pub stage: &'a str,
    pub inputs: String,
    pub outcome: String,
    pub refusal: Option<&'a str>,
    pub started: Instant,
}

impl LogLine<'_> {
    pub fn render(&self) -> String {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let run = std::env::var("FCHEM_RUN_ID").unwrap_or_else(|_| "local".to_owned());
        // The test binary cannot run git under rch; the caller exports the revision it tested.
        let git_rev = std::env::var("FCHEM_GIT_REV").unwrap_or_else(|_| "unrecorded".to_owned());
        format!(
            "{{\"ts\":{ts},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-formula\",\"git_rev\":{},\"inputs\":{},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\"elapsed_ms\":{}}}",
            json_str(&run),
            json_str(self.bead),
            self.journey.map_or("null".to_owned(), json_str),
            json_str(self.stage),
            json_str(&git_rev),
            self.inputs,
            self.outcome,
            self.refusal.map_or("null".to_owned(), json_str),
            self.started.elapsed().as_millis(),
        )
    }
}

/// Print each line and write them to `<CARGO_TARGET_TMPDIR>/<file>`; returns the log's BLAKE3 hex digest.
pub fn emit(file: &str, lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        println!("{line}");
        text.push_str(line);
        text.push('\n');
    }
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
    let mut handle = std::fs::File::create(&path).expect("create log file");
    handle.write_all(text.as_bytes()).expect("write log file");
    let digest = fs_blake3::hash_bytes(text.as_bytes()).to_hex();
    println!("log {} blake3 {digest}", path.display());
    digest
}
