//! BD-604.05: replay, run separately from soundness (`tests/enclosure_soundness.rs`, BD-604.04): §45.5, §53.1
//! (OPEN-SUB-102).
//!
//! For each `fchem-elements` operation row in `CONTRACT.md`, 256 seeded inputs are evaluated and the output bytes
//! (canonical text, exact rational text, `f64` bits, encodings) digested; the operation runs twice, then with the inputs
//! split over 1, 2, 4 and 8 threads (RULE 1.1's ≤ 8-core envelope), and every run must give the same digest. One §56.0
//! line per operation and host (`stage` `replay/<op>`): the digest, the host class (`std::env::consts`), the row's
//! declared scope and the scope that holds on the single-ISA branch. The log's digests are what a second run on another
//! rch worker of the same ISA compares (CG5-02 owns golden replay across runs, BD-062).
//!
//! What green does NOT prove: replay across hosts or ISAs (one process on one host is shown here; the row's
//! `cross-isa` fails closed to `same-isa` until OPEN-SUB-102, and portability records only the ISA this ran on), or
//! numerical soundness (a wrong answer repeats as faithfully as a right one: BD-604.04).

mod support;

use fchem_elements::codec::bound::{BoundClaim, BoundStep, DomainId, require_sound_bound};
use fchem_elements::codec::properties::{
    BoundProvenance, NumericalSemantics, OperationProperties, ReplayScope,
};
use fchem_elements::codec::{Id, decode, encode};
use fchem_elements::enclosure::{interval_enclosure, rational_enclosure};
use fchem_elements::molar_mass::{
    ElementCounts, MassEnclosure, MolarMassUnit, convert, f64_at_or_above, f64_at_or_below,
    molar_mass, outward, relative_molecular_mass,
};
use fchem_elements::table::{AtomicWeightTable, PACK_TEXT};
use fchem_elements::{Element, Rational, RationalInterval};
use std::fmt::Write as _;
use std::time::Instant;
use support::Rng;
use support::log56::{Line, b3, seed};

const BEAD: &str = "BD-604.05";
const INPUTS: u64 = 256;
const THREADS: [usize; 4] = [1, 2, 4, 8];

type OpFn = fn(u64) -> Vec<u8>;

fn rational(rng: &mut Rng) -> Rational {
    Rational::new(rng.range(-1 << 40, 1 << 40), rng.range(1, 1 << 30)).unwrap()
}

fn counts(rng: &mut Rng) -> ElementCounts {
    let table = AtomicWeightTable::pinned().unwrap();
    let weighted: Vec<Element> = table.weights().map(|w| w.element).collect();
    (0..1 + rng.below(5))
        .map(|_| {
            (
                weighted[rng.below(weighted.len() as u64) as usize],
                rng.range(1, 1 << 40),
            )
        })
        .collect()
}

fn enclosure_bytes(out: &mut String, e: &MassEnclosure) {
    let _ = write!(
        out,
        "{}|{:016x}|{:016x};",
        e.exact(),
        e.enclosure().lo().to_bits(),
        e.enclosure().hi().to_bits()
    );
}

fn op_element(s: u64) -> Vec<u8> {
    let z = 1 + (s % 118) as u8;
    let e = Element::from_atomic_number(z).unwrap();
    format!(
        "{z}:{}:{e}:{}",
        e.symbol(),
        Element::parse(e.symbol()).unwrap().atomic_number()
    )
    .into_bytes()
}

fn op_rational(s: u64) -> Vec<u8> {
    let mut rng = Rng::new(s);
    let (a, b) = (rational(&mut rng), rational(&mut rng));
    let x = f64::from_bits(rng.next_u64() >> 2);
    let mut out = format!(
        "{}|{}|{}|",
        a.checked_add(b).unwrap(),
        a.checked_mul(b).unwrap(),
        a.checked_sub(b).unwrap()
    );
    if !b.is_zero() {
        let _ = write!(out, "{}|", a.checked_div(b).unwrap());
    }
    let parsed: Rational = a.to_string().parse().unwrap();
    let _ = write!(
        out,
        "{parsed}|{:?}|",
        Rational::from_f64_exact(x).map(|r| r.to_string()).ok()
    );
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let _ = write!(out, "{}", RationalInterval::new(lo, hi).unwrap());
    out.into_bytes()
}

fn op_table(s: u64) -> Vec<u8> {
    let parsed;
    let table = if s.is_multiple_of(2) {
        AtomicWeightTable::pinned().unwrap()
    } else {
        parsed = AtomicWeightTable::parse(PACK_TEXT).unwrap();
        &parsed
    };
    let z = 1 + (s % 118) as u8;
    let e = Element::from_atomic_number(z).unwrap();
    let mut out = table.digest().as_bytes().to_vec();
    let w = table
        .standard_atomic_weight(e)
        .map(|w| w.interval.to_string())
        .ok();
    let iso = table.isotopes(e).map(|(m, _)| m.to_vec());
    out.extend(format!("{w:?}|{iso:?}|{}", table.edition()).into_bytes());
    out
}

fn op_molar_mass(s: u64) -> Vec<u8> {
    let mut rng = Rng::new(s);
    let table = AtomicWeightTable::pinned().unwrap();
    let c = counts(&mut rng);
    let mut out = String::new();
    let mr = relative_molecular_mass(table, &c).unwrap();
    enclosure_bytes(&mut out, &mr);
    for unit in [MolarMassUnit::GramPerMole, MolarMassUnit::KilogramPerMole] {
        let m = molar_mass(table, &c, unit).unwrap();
        enclosure_bytes(&mut out, &m);
        let back = convert(m, unit, MolarMassUnit::GramPerMole).unwrap();
        enclosure_bytes(&mut out, &back);
    }
    out.into_bytes()
}

fn op_outward(s: u64) -> Vec<u8> {
    let mut rng = Rng::new(s);
    let (a, b) = (rational(&mut rng), rational(&mut rng));
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let i = outward(RationalInterval::new(lo, hi).unwrap()).unwrap();
    format!(
        "{:016x}|{:016x}|{:016x}|{:016x}",
        i.lo().to_bits(),
        i.hi().to_bits(),
        f64_at_or_below(a).unwrap().to_bits(),
        f64_at_or_above(a).unwrap().to_bits()
    )
    .into_bytes()
}

fn op_enclosure(s: u64) -> Vec<u8> {
    let mut rng = Rng::new(s);
    let (a, b) = if s.is_multiple_of(8) {
        let wide = |r: &mut Rng| {
            let sign = if r.below(2) == 0 { 1_i128 } else { -1_i128 };
            let n = sign * (1_i128 << (50 + r.below(75)));
            let d = (1_i128 << (1 + r.below(120))) + r.range(0, 1 << 20);
            Rational::new(n, d).unwrap()
        };
        (wide(&mut rng), wide(&mut rng))
    } else if s.is_multiple_of(13) {
        (Rational::ZERO, rational(&mut rng))
    } else {
        (rational(&mut rng), rational(&mut rng))
    };
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let r = rational_enclosure(a);
    let iv = interval_enclosure(RationalInterval::new(lo, hi).unwrap());
    format!(
        "{:016x}|{:016x}|{:016x}|{:016x}",
        r.lo().to_bits(),
        r.hi().to_bits(),
        iv.lo().to_bits(),
        iv.hi().to_bits()
    )
    .into_bytes()
}

fn props(rng: &mut Rng) -> OperationProperties {
    let sem = [
        "ExactValue",
        "CertifiedEnclosure",
        "BoundedApproximation",
        "EmpiricalEstimate",
    ];
    let prov = ["n/a", "VerifiedInterval", "EmpiricalBenchmark", "Proof"];
    let replay = ["cross-isa", "same-isa", "one-host", "none"];
    let est = [
        "none",
        "mean; convergence: batch means; uncertainty: 95 % interval",
    ];
    let port = [
        "x86_64 Linux (rch)",
        "shown: rch worker ISA",
        "x86_64, aarch64",
    ];
    loop {
        let pick = |rng: &mut Rng, v: &[&'static str]| v[rng.below(v.len() as u64) as usize];
        let cells = [
            pick(rng, &sem),
            pick(rng, &prov),
            pick(rng, &replay),
            pick(rng, &est),
            pick(rng, &port),
        ];
        if let Ok(p) =
            OperationProperties::from_cells(cells[0], cells[1], cells[2], cells[3], cells[4])
        {
            return p;
        }
    }
}

fn op_codec(s: u64) -> Vec<u8> {
    let mut rng = Rng::new(s);
    let p = props(&mut rng);
    let bytes = encode(&p);
    assert_eq!(decode::<OperationProperties>(&bytes).unwrap(), p);
    bytes
}

fn op_id(s: u64) -> Vec<u8> {
    let mut rng = Rng::new(s);
    let p = props(&mut rng);
    let id: Id<_> = Id::of(&p);
    format!("{}|{}|{}", id.display(), id.pack_safe(), id.short()).into_bytes()
}

fn op_properties(s: u64) -> Vec<u8> {
    let mut rng = Rng::new(s);
    let (a, b) = (props(&mut rng), props(&mut rng));
    let path = [
        fchem_elements::codec::properties::ArithmeticPath::Exact,
        fchem_elements::codec::properties::ArithmeticPath::FsIvl,
        fchem_elements::codec::properties::ArithmeticPath::RoundedFloat,
    ][rng.below(3) as usize];
    let c = OperationProperties::compose(&[&a, &b], path, a.estimand().clone());
    format!(
        "{}|{}|{:?}",
        a.to_json(),
        b.to_json(),
        c.map(|c| c.to_json())
    )
    .into_bytes()
}

fn op_bound(s: u64) -> Vec<u8> {
    let mut rng = Rng::new(s);
    let d = "domain";
    let claim = BoundClaim {
        operation: "op".to_owned(),
        semantics: NumericalSemantics::ALL[rng.below(4) as usize],
        chain: (0..rng.below(5))
            .map(|_| BoundStep {
                provenance: BoundProvenance::ALL[rng.below(5) as usize],
                domain: DomainId::new(d),
            })
            .collect(),
        domain: DomainId::new(d),
    };
    let verdict = require_sound_bound(&claim).map_err(|r| r.code.as_str());
    let scope = ReplayScope::ALL[rng.below(4) as usize].on_single_isa_branch();
    format!("{verdict:?}|{}", scope.token()).into_bytes()
}

/// The operations, each named by the `CONTRACT.md` row it replays (its first listed operation).
const OPS: [(&str, &str, OpFn); 10] = [
    ("element", "`Element::parse`", op_element),
    ("rational", "`Rational`", op_rational),
    ("table", "`AtomicWeightTable::pinned`", op_table),
    ("molar-mass", "`relative_molecular_mass`", op_molar_mass),
    ("outward", "`outward`", op_outward),
    (
        "enclosure",
        "`enclosure::rational_enclosure`",
        op_enclosure,
    ),
    ("codec", "`codec::encode`", op_codec),
    ("id", "`Id::of`", op_id),
    (
        "properties",
        "`codec::properties::OperationProperties::new`",
        op_properties,
    ),
    ("bound", "`codec::bound::require_sound_bound`", op_bound),
];

fn run(f: OpFn, seeds: &[u64], threads: usize) -> String {
    let chunk = seeds.len().div_ceil(threads);
    let parts: Vec<Vec<u8>> = std::thread::scope(|scope| {
        let handles: Vec<_> = seeds
            .chunks(chunk)
            .map(|part| {
                scope.spawn(move || {
                    let mut bytes = Vec::new();
                    for s in part {
                        let out = f(*s);
                        bytes.extend((out.len() as u64).to_le_bytes());
                        bytes.extend(out);
                    }
                    bytes
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    b3(&parts.concat())
}

/// The declared replay scope of the row whose Operation cell starts with `prefix`.
fn declared(contract: &str, prefix: &str) -> ReplayScope {
    let line = contract
        .lines()
        .find(|l| l.starts_with(&format!("| {prefix}")))
        .unwrap_or_else(|| panic!("no Determinism class row for {prefix}"));
    let cells: Vec<&str> = line.trim_matches('|').split(" | ").map(str::trim).collect();
    OperationProperties::from_cells(cells[1], cells[2], cells[3], cells[4], cells[5])
        .unwrap_or_else(|e| panic!("row {prefix}: {e}"))
        .replay()
}

#[test]
fn every_operation_repeats_its_bytes_across_runs_and_thread_counts_on_this_host() {
    let contract =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/CONTRACT.md")).unwrap();
    let host_class = format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS);
    let base = support::master_seed(0x0604_0005_4e91_a700);
    let seeds: Vec<u64> = (0..INPUTS).map(|i| base.wrapping_add(i)).collect();
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for (name, row, f) in OPS {
        let t = Instant::now();
        let scope = declared(&contract, row);
        let first = run(f, &seeds, 1);
        let mut digests = vec![first.clone(), run(f, &seeds, 1)];
        digests.extend(THREADS.iter().map(|&n| run(f, &seeds, n)));
        let same = digests.iter().all(|d| *d == first);
        if !same {
            failures.push(format!(
                "replay/{name} on {host_class}: expected {first} every run, observed {digests:?}"
            ));
        }
        lines.push(
            Line::check(BEAD, format!("replay/{name}"), t)
                .input("seed", seed(base))
                .input("host_class", b3(host_class.as_bytes()))
                .outcome(if same { "PASS" } else { "FAIL" })
                .extra("digest", support::json_str(&first))
                .extra("host", support::json_str(&host_class))
                .extra("threads", "[1,2,4,8]".to_owned())
                .extra("declared_scope", support::json_str(scope.token()))
                .extra(
                    "branch_scope",
                    support::json_str(scope.on_single_isa_branch().token()),
                )
                .extra(
                    "shown",
                    support::json_str("one-host: two runs and four thread counts in one process"),
                )
                .render(),
        );
    }
    support::emit("bd-604.05-replay.jsonl", &lines);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Planted: an operation whose bytes depend on the thread it ran on is caught by the same comparison.
#[test]
fn a_thread_dependent_operation_is_caught() {
    fn leaky(s: u64) -> Vec<u8> {
        format!("{s}:{:?}", std::thread::current().id()).into_bytes()
    }
    let seeds: Vec<u64> = (0..INPUTS).collect();
    let digests: Vec<String> = THREADS.iter().map(|&n| run(leaky, &seeds, n)).collect();
    assert!(
        digests.windows(2).any(|w| w[0] != w[1]),
        "the planted thread leak escaped: {digests:?}"
    );
}
