//! G-VV-103 and the CG5-01 map's declaration arms, both ways (BD-604.06; plan §45.5, §50.3; ADR-107; PD-483;
//! CGR-06/PD-57).
//!
//! | Gate | Planted (must fail) | Honest (must pass) |
//! |---|---|---|
//! | G-VV-103 | an operation with only an `EmpiricalBenchmark` ULP budget claiming an enclosure: `Verified` refused `FCHEM-CLM-BOUND-UNPROVEN` | an fs-ivl `VerifiedInterval` operation (`molar_mass`) enclosing the double-double reference on adversarial counts, and passing the bound rule |
//! | CG5-01 map | a crate-level single class | per-operation rows |
//! | CG5-01 map | PD-483: the fs-ivl molar-mass row declared `ExactValue` | the same row declared `CertifiedEnclosure` |
//!
//! The subject is fchem-elements' real `CONTRACT.md`, and for the CG5-01 map also fchem-formulation's and
//! fchem-molgraph's, the other owners of exact claim rows (BD-075.13); each row is typed by fchem-elements' §45.5 reader
//! (`OperationProperties::from_cells`, a dev-dependency here) through [`fchem_vv::gauntlet::det::map`], and the bound
//! rule is fchem-elements' `require_sound_bound`. The honest G-VV-103 arm reruns BD-604.04's soundness property
//! (1,000 seeded adversarial count vectors: counts at the 2^53 edge, absorption, binade edges, single atoms) against
//! the same double-double reference (`crates/fchem-elements/tests/support/dd.rs`), with weights read from the table's
//! exact intervals, not from the fs-ivl path.
//!
//! What green does NOT prove: that fs-ivl is sound everywhere (a differential check, not a proof), that any other
//! crate's rows are typed (CG5-01's per-crate run is BD-062's), or that a declared replay scope is achieved (CG5-02).

mod support;

#[path = "../../fchem-elements/tests/support/dd.rs"]
mod dd;

use std::cmp::Ordering;
use std::time::Instant;

use dd::Dd;
use fchem_elements::RefusalCode;
use fchem_elements::codec::bound::{BoundClaim, require_sound_bound};
use fchem_elements::codec::properties::OperationProperties;
use fchem_elements::molar_mass::{ElementCounts, MolarMassUnit, molar_mass};
use fchem_elements::table::AtomicWeightTable;
use fchem_vv::gauntlet::det::map::{MapFinding, PropertyRow, map};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use support::{Log, Rng, base_seed, case_seed, seed_input};

const BEAD: &str = "BD-604.06";
const SUBJECT: &str = "crates/fchem-elements/CONTRACT.md";
const MOLAR_ROW: &str = "| `relative_molecular_mass`, `molar_mass`, `molar_mass_with`, `convert`, `MassEnclosure::from_exact` | CertifiedEnclosure (never ExactValue, §45.5 rule 3) | VerifiedInterval |";
const PD483_ROW: &str = "| `relative_molecular_mass`, `molar_mass`, `molar_mass_with`, `convert`, `MassEnclosure::from_exact` | ExactValue (the replay class is Exact) | VerifiedInterval |";
/// An enclosure resting on `fs_math::det`'s measured ULP budget (illustrative row).
const DET_ROW: &str = "| `exp_enclosure` (illustrative: `fs_math::det::exp` nudged by its ULP budget) | CertifiedEnclosure | EmpiricalBenchmark (fs_math::det ULP budget) | same-isa | none | x86_64 Linux (rch) |";

fn subject() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fchem-elements/CONTRACT.md"
    ))
    .expect("fchem-elements CONTRACT.md")
}

fn typer(c: &[String; 5]) -> Result<OperationProperties, String> {
    OperationProperties::from_cells(&c[0], &c[1], &c[2], &c[3], &c[4])
        .map_err(|e| e.slug().to_owned())
}

type Mapped = Result<Vec<(PropertyRow, OperationProperties)>, Vec<MapFinding>>;

fn mapped(text: &str) -> Mapped {
    map("fchem-elements", text, typer)
}

/// The subject with `row` appended to its `## Determinism class` table.
fn with_row(contract: &str, row: &str) -> String {
    let lines: Vec<&str> = contract.lines().collect();
    let head = lines
        .iter()
        .position(|l| l.trim_end() == "## Determinism class")
        .expect("determinism section");
    let last = (head..lines.len())
        .take_while(|i| *i == head || !lines[*i].starts_with("## "))
        .filter(|i| lines[*i].starts_with('|'))
        .last()
        .expect("a table row");
    let mut out: Vec<String> = lines.iter().map(|l| (*l).to_owned()).collect();
    out.insert(last + 1, row.to_owned());
    out.join("\n") + "\n"
}

fn log(
    file: &'static str,
    stage: &str,
    t: Instant,
    text: &str,
    ok: bool,
    refusal: Option<&str>,
    detail: &str,
) {
    log_seeded(file, stage, t, text, None, ok, refusal, detail);
}

#[allow(clippy::too_many_arguments)]
fn log_seeded(
    file: &'static str,
    stage: &str,
    t: Instant,
    text: &str,
    seed: Option<u64>,
    ok: bool,
    refusal: Option<&str>,
    detail: &str,
) {
    let mut line = LogLine::check(BEAD, stage.to_owned(), t).input(SUBJECT, b3(text.as_bytes()));
    if let Some(seed) = seed {
        line = line.input("seed", seed_input(seed));
    }
    let mut log = Log::new(file);
    log.push(
        line.outcome(if ok { "PASS" } else { "FAIL" })
            .refusal(refusal)
            .extra("detail", json_str(detail)),
    );
    log.finish();
}

// ------------------------------------------------------------------------------------------------ G-VV-103

#[test]
fn g_vv_103_planted_an_empirical_benchmark_enclosure_is_refused_bound_unproven() {
    let t = Instant::now();
    let text = with_row(&subject(), DET_ROW);
    let rows =
        mapped(&text).expect("the row is a valid declaration; the bound rule refuses its claim");
    let (row, props) = rows
        .iter()
        .find(|(r, _)| r.operation.contains("exp_enclosure"))
        .expect("the planted row");
    let verdict = require_sound_bound(&BoundClaim::from_declaration(&row.operation, props));
    let code = verdict.as_ref().err().map(|r| r.code.as_str());
    log(
        "bd604_06_g_vv_103_planted.jsonl",
        "g-vv-103/bound-unproven/planted",
        t,
        &text,
        code == Some("FCHEM-CLM-BOUND-UNPROVEN"),
        code,
        "EmpiricalBenchmark enclosure claimed Verified",
    );
    let refusal = verdict.expect_err("an EmpiricalBenchmark enclosure never mints Verified");
    assert_eq!(refusal.code, RefusalCode::BoundUnproven);
}

fn ref_weights(table: &AtomicWeightTable) -> Vec<(fchem_elements::Element, Dd, Dd)> {
    let r = |q: fchem_elements::Rational| {
        Dd::from_i128(q.numerator()).div(Dd::from_i128(q.denominator()))
    };
    // In atomic-number order (the table's), so the last entries are the heaviest and the first the lightest.
    table
        .weights()
        .map(|w| (w.element, r(w.interval.lo()), r(w.interval.hi())))
        .collect()
}

fn contains(lo: f64, hi: f64, v: Dd) -> bool {
    v.place(lo) != Ordering::Greater && v.place(hi) != Ordering::Less
}

#[test]
fn g_vv_103_honest_an_fs_ivl_operation_encloses_the_reference_and_passes_the_bound_rule() {
    const CASES: u64 = 1_000;
    const TWO_53: u64 = 1 << 53;
    let t = Instant::now();
    let text = subject();
    let rows = mapped(&text).expect("fchem-elements' rows type");
    let (row, props) = rows
        .iter()
        .find(|(r, _)| r.operation.contains("`molar_mass`"))
        .expect("the molar_mass row");
    assert_eq!(
        require_sound_bound(&BoundClaim::from_declaration(&row.operation, props)),
        Ok(())
    );
    // BD-604.04's property, rerun: adversarial count vectors against the double-double reference.
    let table = AtomicWeightTable::pinned().unwrap();
    let weights = ref_weights(table);
    let n = weights.len() as u64;
    let (m_lo, m_hi) = {
        let m = table.molar_mass_constant().interval_g_per_mol;
        let r = |q: fchem_elements::Rational| {
            Dd::from_i128(q.numerator()).div(Dd::from_i128(q.denominator()))
        };
        (r(m.lo()), r(m.hi()))
    };
    let base = base_seed() ^ 0x0604_0006;
    let (mut failures, mut contained) = (Vec::new(), 0_u64);
    for i in 0..CASES {
        let s = case_seed(base, i);
        let mut rng = Rng::new(s);
        let mut counts: Vec<(usize, u64)> = Vec::new();
        match i % 4 {
            // The 2^53 count edge on the last ten elements by atomic number (among the heaviest).
            0 => counts.push((
                (n - 1 - rng.below(10)) as usize,
                TWO_53 - rng.below(1 << 20),
            )),
            // Absorption: one atom of a light element under a heavy term's ulp.
            1 => {
                counts.push((
                    (n - 1 - rng.below(10)) as usize,
                    rng.inclusive(1 << 50, TWO_53),
                ));
                counts.push((rng.below(10) as usize, 1));
            }
            // Binade edges.
            2 => {
                for _ in 0..1 + rng.below(4) {
                    let p = 1_u64 << rng.below(53);
                    counts.push((
                        rng.below(n) as usize,
                        (p + rng.below(3)).saturating_sub(1).max(1),
                    ));
                }
            }
            // Single atoms of the first ten elements by atomic number (the lightest).
            _ => counts.push((rng.below(10) as usize, 1 + rng.below(3))),
        }
        counts.sort_unstable();
        counts.dedup_by_key(|(e, _)| *e);
        let formula: ElementCounts = counts
            .iter()
            .map(|(e, c)| (weights[*e].0, i128::from(*c)))
            .collect();
        let unit = if rng.below(2) == 0 {
            MolarMassUnit::GramPerMole
        } else {
            MolarMassUnit::KilogramPerMole
        };
        let m = match molar_mass(table, &formula, unit) {
            Ok(m) => m,
            Err(r) if r.code == RefusalCode::Overflow => continue,
            Err(r) => {
                failures.push(format!("seed {s}: {formula:?} refused {r:?}"));
                continue;
            }
        };
        let (mut lo, mut hi) = (dd::ZERO, dd::ZERO);
        for (e, c) in &counts {
            let cd = Dd::from_f64(*c as f64);
            lo = lo.add(cd.mul(weights[*e].1));
            hi = hi.add(cd.mul(weights[*e].2));
        }
        let f = Dd::from_f64(if unit == MolarMassUnit::GramPerMole {
            1.0
        } else {
            1000.0
        });
        let (lo, hi) = (lo.mul(m_lo).div(f), hi.mul(m_hi).div(f));
        let enc = m.enclosure();
        if contains(enc.lo(), enc.hi(), lo) && contains(enc.lo(), enc.hi(), hi) {
            contained += 1;
        } else {
            failures.push(format!(
                "seed {s}: {formula:?} {unit:?}: reference [{lo:?}, {hi:?}] outside {enc:?}"
            ));
        }
    }
    // Overflow refusals are documented; most vectors must still reach an enclosure, or the rerun proves nothing.
    let ok = failures.is_empty() && contained >= CASES / 2;
    log_seeded(
        "bd604_06_g_vv_103_honest.jsonl",
        "g-vv-103/bound-unproven/honest",
        t,
        &text,
        Some(base),
        ok,
        None,
        &format!(
            "bound rule passed; soundness rerun: {contained} of {CASES} adversarial count vectors enclosed (case seeds from base {base})"
        ),
    );
    assert!(
        contained >= CASES / 2,
        "only {contained} of {CASES} vectors enclosed"
    );
    assert!(
        failures.is_empty(),
        "counterexamples:\n{}",
        failures.join("\n")
    );
}

// ------------------------------------------------------------------------------------------------ CG5-01 map

/// `contract` in FrankenSim's crate-level form: one class for the crate, no per-operation table.
fn one_class_for_the_crate(contract: &str) -> String {
    let start = contract.find("## Determinism class\n").unwrap();
    let end = start
        + contract[start..]
            .find("\n## Cancellation behavior")
            .unwrap();
    format!(
        "{}## Determinism class\n\nClass: Deterministic\n{}",
        &contract[..start],
        &contract[end..]
    )
}

/// The map over `krate`'s own contract: its real rows pass, and one class for the whole crate is rejected.
fn check_contract_of(krate: &str, planted: bool, file: &'static str) {
    let t = Instant::now();
    let real = std::fs::read_to_string(format!(
        "{}/../{krate}/CONTRACT.md",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("the crate's CONTRACT.md");
    let text = if planted {
        one_class_for_the_crate(&real)
    } else {
        real
    };
    let got = map(krate, &text, typer);
    let (ok, detail) = match &got {
        Ok(rows) => (
            !planted && rows.len() >= 9,
            format!("{} rows typed", rows.len()),
        ),
        Err(f) => (
            planted && f.iter().all(|f| f.kind() == "crate-level-class"),
            f.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; "),
        ),
    };
    let arm = if planted { "planted" } else { "honest" };
    let mut log = Log::new(file);
    log.push(
        LogLine::check(
            "BD-075.13",
            format!("cg5-01/{krate}/crate-level-class/{arm}"),
            t,
        )
        .input(&format!("crates/{krate}/CONTRACT.md"), b3(text.as_bytes()))
        .outcome(if ok { "PASS" } else { "FAIL" })
        .extra("detail", json_str(&detail)),
    );
    log.finish();
    assert!(ok, "{krate}: {detail}");
}

#[test]
fn cg5_01_map_honest_formulation_rows_pass() {
    check_contract_of(
        "fchem-formulation",
        false,
        "bd075_13_cg5_01_formulation_honest.jsonl",
    );
}

#[test]
fn cg5_01_map_planted_one_class_for_formulation_is_rejected() {
    check_contract_of(
        "fchem-formulation",
        true,
        "bd075_13_cg5_01_formulation_planted.jsonl",
    );
}

#[test]
fn cg5_01_map_honest_molgraph_rows_pass() {
    check_contract_of(
        "fchem-molgraph",
        false,
        "bd075_13_cg5_01_molgraph_honest.jsonl",
    );
}

#[test]
fn cg5_01_map_planted_one_class_for_molgraph_is_rejected() {
    check_contract_of(
        "fchem-molgraph",
        true,
        "bd075_13_cg5_01_molgraph_planted.jsonl",
    );
}

#[test]
fn cg5_01_map_planted_a_crate_level_single_class_is_rejected() {
    let t = Instant::now();
    let text = one_class_for_the_crate(&subject());
    let got = mapped(&text);
    let kinds: Vec<&str> = got
        .as_ref()
        .err()
        .map(|f| f.iter().map(MapFinding::kind).collect())
        .unwrap_or_default();
    log(
        "bd604_06_cg5_01_crate_level_planted.jsonl",
        "g-vv-103/crate-level-class/planted",
        t,
        &text,
        kinds.contains(&"crate-level-class"),
        None,
        &format!("{kinds:?}"),
    );
    assert_eq!(kinds, ["crate-level-class", "crate-level-class"], "{got:?}");
}

#[test]
fn cg5_01_map_honest_per_operation_rows_pass() {
    let t = Instant::now();
    let text = subject();
    let got = mapped(&text);
    let detail = match &got {
        Ok(rows) => format!("{} rows typed", rows.len()),
        Err(f) => f
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; "),
    };
    log(
        "bd604_06_cg5_01_crate_level_honest.jsonl",
        "g-vv-103/crate-level-class/honest",
        t,
        &text,
        got.is_ok(),
        None,
        &detail,
    );
    assert!(got.as_ref().is_ok_and(|rows| rows.len() >= 9), "{detail}");
}

#[test]
fn cg5_01_map_planted_pd483_interval_operation_declared_exact_value_is_rejected() {
    let t = Instant::now();
    let real = subject();
    assert!(
        real.contains(MOLAR_ROW),
        "the molar-mass row is in the subject"
    );
    let text = real.replacen(MOLAR_ROW, PD483_ROW, 1);
    let got = mapped(&text);
    let refused: Vec<String> = got
        .as_ref()
        .err()
        .map(|f| {
            f.iter()
                .filter_map(|m| match m {
                    MapFinding::Refused { slug, .. } => Some(slug.clone()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    log(
        "bd604_06_cg5_01_pd483_planted.jsonl",
        "g-vv-103/pd483-interval-exact-value/planted",
        t,
        &text,
        refused.len() == 1,
        None,
        &format!("{refused:?}"),
    );
    assert_eq!(
        refused,
        ["properties/pd-483-interval-declared-exact-value"],
        "{got:?}"
    );
}

#[test]
fn cg5_01_map_honest_the_same_operation_declared_certified_enclosure_passes() {
    let t = Instant::now();
    let text = subject();
    let got = mapped(&text);
    let row = got.as_ref().ok().and_then(|rows| {
        rows.iter()
            .find(|(r, _)| r.operation.contains("`molar_mass`"))
    });
    let ok = row.is_some_and(|(_, p)| {
        p.semantics() == fchem_elements::codec::properties::NumericalSemantics::CertifiedEnclosure
    });
    log(
        "bd604_06_cg5_01_pd483_honest.jsonl",
        "g-vv-103/pd483-interval-exact-value/honest",
        t,
        &text,
        ok,
        None,
        "molar_mass declared CertifiedEnclosure with VerifiedInterval",
    );
    assert!(ok, "{got:?}");
}

#[path = "support/nulls.rs"]
mod nulls;

/// FW-60.02b: G-VV-103's null run over 1,024 seeded respellings of the honest subject, fchem-elements' `CONTRACT.md`:
/// its `## Determinism class` table's data rows move, every cell gets 0 to 3 spaces of padding, and the separator 3 to
/// 6 dashes per cell. The map reads cells through `split_cells` (trimmed), skips dash rows, and types and bounds each
/// row alone, so neither row order nor padding is meaning.
///
/// A false alarm is a respelling the map refuses, or whose typed rows differ from the committed subject's as a multiset
/// of (operation, property cells, typed properties, bound-rule verdict), line numbers aside. The planted checks depend
/// on format: one pinned to the subject's bytes (the arm's §56.0 input), and a positional one that pairs each typed row
/// with the committed one at its index. Both must alarm on the same variants.
#[test]
fn fw60_02b_g_vv_103_null_variants_over_the_respelled_subject() {
    const VARIANTS: u64 = 1_024;
    let seed = support::master_seed(600_247);
    let subject = subject();
    let typed = |m: &Mapped| -> Option<Vec<String>> {
        m.as_ref().ok().map(|rows| {
            rows.iter()
                .map(|(row, props)| {
                    let bound =
                        require_sound_bound(&BoundClaim::from_declaration(&row.operation, props))
                            .map_err(|r| r.code);
                    format!("{:?} {:?} {props:?} {bound:?}", row.operation, row.cells)
                })
                .collect()
        })
    };
    let sorted = |mut v: Vec<String>| {
        v.sort();
        v
    };
    let want = typed(&mapped(&subject)).expect("fchem-elements' rows type");
    assert!(
        want.iter()
            .any(|r| r.contains("`molar_mass`") && r.ends_with("Ok(())"))
    );
    let want_sorted = sorted(want.clone());
    let operation = |c: &[String]| c.first().is_some_and(|c| c == "Operation");
    let same = |_: usize, c: &str, _: &mut Rng| c.to_owned();
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut planted_text, mut planted_order) = (0usize, 0usize);
    for i in 0..VARIANTS {
        let mut rng = Rng::new(case_seed(seed, i));
        let text = nulls::table_variant(
            &subject,
            &mut rng,
            Some("## Determinism class"),
            &operation,
            true,
            &same,
        );
        variants += 1;
        let got = mapped(&text);
        let rows = typed(&got);
        if rows.clone().map(sorted) != Some(want_sorted.clone()) {
            false_alarms += 1;
            if first.len() < 3 {
                first.push(format!("case {i}: {:?}\n{text}", got.err()));
            }
        }
        planted_text += usize::from(text != subject);
        planted_order += usize::from(rows.is_some_and(|r| r != want));
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-103\"],\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_text_alarms\":{planted_text},\
         \"planted_order_alarms\":{planted_order},\"rows\":{}}}",
        want.len()
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(
        planted_text > 0 && planted_order > 0,
        "a planted check raised no alarm"
    );
}
