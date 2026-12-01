//! BD-039.03: G-WEDGE-00 row 4's Determinism and Typed refusal arms on the committed synthetic fixture.
//!
//! Row 4 names no planted defect; these are this bead's own controls (CGR-06). Each planted variant is test code
//! carrying one defect, and the check it targets must catch it: the run comparison (lines with `ts`, `run`,
//! `elapsed_ms`, `budget.wall_s` and `budget.rss_mib` removed must be byte-identical) and the typed-count check (one
//! line per record, each typed with a registered `FCHEM-IO-*` code, each equal to the reader's own verdict
//! recomputed). The honest harness passes both. None of these tests is `#[ignore]`d.
//!
//! Green does NOT prove the real file parses deterministically (BD-039.05 runs it) or that no other kind of defect
//! exists; it proves each check can fail on the defect it targets.

mod support;

#[path = "support/md5.rs"]
mod md5;
#[path = "support/polymetrix.rs"]
mod polymetrix;

use fchem_molgraph::read_smiles;
use fchem_polymer::RepeatUnit;
use polymetrix::{
    CountDefect, LineCtx, Verdict, compare_runs, comparison_form, conformance_read_back,
    contract_text, emit, fixture, hex, parse_record, read_psmiles_column, record_line, run_harness,
    run_id, schema_violations, typed_count,
};
use std::time::Instant;
use support::{Rng, digest, git_rev, json_str, master_seed};

const BEAD: &str = "BD-039.03";
const DETERMINISM_ROW: &str = "G-WEDGE-00 row 4 Determinism";
const TYPED_ROW: &str = "G-WEDGE-00 row 4 Typed refusal";

fn fixture_bytes() -> Vec<u8> {
    std::fs::read(fixture("polymetrix_synthetic.csv")).expect("the synthetic fixture")
}

fn records() -> Vec<Vec<u8>> {
    read_psmiles_column(&fixture_bytes()).unwrap().records
}

fn ctx(run: &str) -> LineCtx {
    LineCtx {
        bead: BEAD,
        run: run_id(run),
        file_blake3: digest(&fixture_bytes()),
    }
}

/// One §56.0 line per arm and run: `PASS` when the arm behaved as it must (a planted defect caught, an honest
/// control passing), with the defect caught and where.
fn arm_line(
    arm: &str,
    kind: &str,
    pass: bool,
    caught: &str,
    inputs: &str,
    started: Instant,
) -> String {
    let wall = started.elapsed().as_secs_f64();
    let rss = polymetrix::rss_mib();
    format!(
        "{{\"ts\":{},\"run\":{},\"bead\":\"{BEAD}\",\"journey\":null,\"stage\":{},\"crate\":\"fchem-polymer\",\"git_rev\":{},\"inputs\":{{{inputs}}},\"outcome\":{},\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":{wall:.6},\"rss_mib\":{:.1},\"cores\":1}},\"elapsed_ms\":{},\"arm\":{},\"defect_caught\":{},\"rss_measured\":{}}}",
        json_str(&polymetrix::now_ts()),
        json_str(&run_id("-controls")),
        json_str(&format!("polymetrix-controls/{arm}")),
        json_str(&git_rev()),
        json_str(if pass { "PASS" } else { "FAIL" }),
        rss.unwrap_or(16_384.0),
        started.elapsed().as_millis(),
        json_str(kind),
        json_str(caught),
        rss.is_some(),
    )
}

fn fixture_input() -> String {
    format!("\"fixture\":\"b3:{}\"", digest(&fixture_bytes()))
}

fn record_arm(name: &str, arm: &str, kind: &str, pass: bool, caught: &str, started: Instant) {
    let line = arm_line(arm, kind, pass, caught, &fixture_input(), started);
    assert!(schema_violations(&line).is_empty(), "{line}");
    emit(name, &[line]);
}

// ---------------------------------------------------------------------------------------------------------------
// Planted variants (test code only).

/// Planted 1: record-scoped values assigned in the traversal order rather than the file order. The variant visits
/// the records in `order` and numbers each line by its visiting position.
fn variant_traversal_order(ctx: &LineCtx, records: &[Vec<u8>], order: &[usize]) -> Vec<String> {
    order
        .iter()
        .enumerate()
        .map(|(position, &record)| {
            let started = Instant::now();
            let verdict = parse_record(&records[record]);
            record_line(ctx, position, &records[record], &verdict, started)
        })
        .collect()
}

/// Planted 2: a record that fails to parse is dropped and gets no line.
fn variant_untyped_skip(ctx: &LineCtx, records: &[Vec<u8>]) -> Vec<String> {
    let mut lines = Vec::new();
    for bytes in records {
        let started = Instant::now();
        let verdict = parse_record(bytes);
        if matches!(verdict, Verdict::Parsed { .. }) {
            let index = lines.len();
            lines.push(record_line(ctx, index, bytes, &verdict, started));
        }
    }
    lines
}

/// Planted 3: on `FCHEM-IO-SMILES-VALENCE`, lower a bracket atom's H count and re-read until the string parses,
/// then log the repaired verdict against the original record.
fn variant_repaired(ctx: &LineCtx, records: &[Vec<u8>]) -> (Vec<String>, usize) {
    let mut repaired = 0;
    let lines = records
        .iter()
        .enumerate()
        .map(|(index, bytes)| {
            let started = Instant::now();
            let mut verdict = parse_record(bytes);
            if verdict.code() == Some("FCHEM-IO-SMILES-VALENCE") {
                let text = String::from_utf8_lossy(bytes).into_owned();
                'repair: for (at, _) in text.match_indices('H') {
                    let Some(digit) = text[at + 1..].chars().next().and_then(|c| c.to_digit(10))
                    else {
                        continue;
                    };
                    for count in (0..digit).rev() {
                        let altered = format!("{}H{count}{}", &text[..at], &text[at + 2..]);
                        if let Ok(molecule) = read_smiles(&altered) {
                            let id = molecule.id().unwrap().to_string();
                            if let Ok(unit) = RepeatUnit::from_psmiles(molecule) {
                                verdict = Verdict::Parsed {
                                    molecule_id: id,
                                    unit_key: hex(&unit.key()),
                                };
                                repaired += 1;
                                break 'repair;
                            }
                        }
                    }
                }
            }
            record_line(ctx, index, bytes, &verdict, started)
        })
        .collect();
    (lines, repaired)
}

// ---------------------------------------------------------------------------------------------------------------
// Determinism arm.

#[test]
fn planted_nondeterministic_order_fails_the_run_comparison() {
    let started = Instant::now();
    let records = records();
    let context = ctx("-controls-order");
    // Two forced, distinct traversal orders over distinguishable records: forward and reversed.
    let forward: Vec<usize> = (0..records.len()).collect();
    let reversed: Vec<usize> = forward.iter().rev().copied().collect();
    assert_ne!(records[0], records[records.len() - 1]);
    let a = variant_traversal_order(&context, &records, &forward);
    let b = variant_traversal_order(&context, &records, &reversed);
    let verdict = compare_runs(&a, &b);
    let caught = verdict
        .as_ref()
        .err()
        .map(|d| (d.first_index, d.detail.clone()));
    let pass = matches!(&caught, Some((0, detail)) if detail.contains("record index 0"));
    let what = match &caught {
        Some((index, _)) => {
            format!("run comparison rejected the runs; first differing record index {index}")
        }
        None => "planted defect not detected: nondeterministic-order".to_owned(),
    };
    record_arm(
        "bd039_03_planted_order.jsonl",
        "planted/nondeterministic-order",
        "planted",
        pass,
        &what,
        started,
    );
    assert!(
        pass,
        "planted defect not detected: nondeterministic-order ({verdict:?})"
    );
}

#[test]
fn honest_two_runs_pass_the_run_comparison() {
    let started = Instant::now();
    let records = records();
    let first = run_harness(&ctx("-controls-run1"), &records);
    let second = run_harness(&ctx("-controls-run2"), &records);
    // The raw lines differ in their volatile fields (`run` at least); the comparison forms do not.
    assert_ne!(first.lines, second.lines);
    let verdict = compare_runs(&first.lines, &second.lines);
    let what = match &verdict {
        Ok(digest) => format!("runs identical; comparison digest b3:{digest}"),
        Err(defect) => defect.detail.clone(),
    };
    record_arm(
        "bd039_03_honest_order.jsonl",
        "honest/two-runs",
        "honest",
        verdict.is_ok(),
        &what,
        started,
    );
    verdict.unwrap();
}

// ---------------------------------------------------------------------------------------------------------------
// Typed refusal arm.

#[test]
fn planted_untyped_skip_fails_the_typed_count() {
    let started = Instant::now();
    let records = records();
    let lines = variant_untyped_skip(&ctx("-controls-skip"), &records);
    let verdict = typed_count(&records, &lines);
    let pass = matches!(
        verdict,
        Err(CountDefect::Count {
            records: 11,
            lines: 5
        })
    );
    let what = match &verdict {
        Err(defect) => defect.to_string(),
        Ok(_) => "planted defect not detected: untyped-skip".to_owned(),
    };
    record_arm(
        "bd039_03_planted_skip.jsonl",
        "planted/untyped-skip",
        "planted",
        pass,
        &what,
        started,
    );
    assert!(
        pass,
        "planted defect not detected: untyped-skip ({verdict:?})"
    );
}

#[test]
fn planted_repaired_record_fails_the_typed_count() {
    let started = Instant::now();
    let records = records();
    let (lines, repaired) = variant_repaired(&ctx("-controls-repair"), &records);
    assert_eq!(
        repaired, 1,
        "the variant must repair the fixture's valence record"
    );
    let verdict = typed_count(&records, &lines);
    let pass = matches!(&verdict, Err(CountDefect::Line { position: 6, detail })
        if detail.contains("says Parsed") && detail.contains("FCHEM-IO-SMILES-VALENCE"));
    let what = match &verdict {
        Err(defect) => defect.to_string(),
        Ok(_) => "planted defect not detected: repaired-record".to_owned(),
    };
    record_arm(
        "bd039_03_planted_repair.jsonl",
        "planted/repaired-record",
        "planted",
        pass,
        &what,
        started,
    );
    assert!(
        pass,
        "planted defect not detected: repaired-record ({verdict:?})"
    );
}

#[test]
fn honest_harness_passes_the_typed_count() {
    let started = Instant::now();
    let records = records();
    let run = run_harness(&ctx("-controls-typed"), &records);
    let verdict = typed_count(&records, &run.lines);
    let what = match &verdict {
        Ok((parsed, refused)) => format!(
            "{parsed} parsed + {refused} refused = {} records",
            records.len()
        ),
        Err(defect) => defect.to_string(),
    };
    record_arm(
        "bd039_03_honest_typed.jsonl",
        "honest/typed-count",
        "honest",
        verdict.is_ok(),
        &what,
        started,
    );
    assert_eq!(verdict, Ok((5, 6)));
}

// ---------------------------------------------------------------------------------------------------------------
// Properties.

/// SMILES-ish bytes three times in four, any byte otherwise.
const ALPHABET: &[u8] = b"CNOSPFIBrlcnosp[]()=#$:/\\@+-.%*0123456789H";

fn arbitrary_byte(rng: &mut Rng) -> u8 {
    if rng.below(4) == 0 {
        rng.next_u64() as u8
    } else {
        ALPHABET[rng.below(ALPHABET.len())]
    }
}

/// Even cases: a fresh string of up to 64 bytes. Odd cases: a fixture record with one to three bytes replaced,
/// inserted or deleted, so the property also reaches perception, stereo and the repeat-unit path.
fn arbitrary_bytes(rng: &mut Rng, case: usize, seeds: &[Vec<u8>]) -> Vec<u8> {
    if case.is_multiple_of(2) {
        let len = rng.below(65);
        return (0..len).map(|_| arbitrary_byte(rng)).collect();
    }
    let mut bytes = seeds[rng.below(seeds.len())].clone();
    for _ in 0..=rng.below(3) {
        let at = rng.below(bytes.len() + 1);
        match rng.below(3) {
            0 if at < bytes.len() => bytes[at] = arbitrary_byte(rng),
            1 if at < bytes.len() => {
                bytes.remove(at);
            }
            _ => bytes.insert(at, arbitrary_byte(rng)),
        }
    }
    bytes
}

#[test]
fn arbitrary_bytes_never_panic_the_per_record_path() {
    const CASES: usize = 100_000;
    let started = Instant::now();
    let seed = master_seed(0x0b39_03a5);
    let mut rng = Rng::new(seed);
    let seeds = records();
    let mut panics = Vec::new();
    let (mut parsed, mut refused) = (0usize, 0usize);
    for case in 0..CASES {
        let bytes = arbitrary_bytes(&mut rng, case, &seeds);
        match parse_record(&bytes) {
            Verdict::Parsed { .. } => parsed += 1,
            verdict @ Verdict::Refused { .. } => {
                assert!(
                    verdict.typed(),
                    "seed {seed} case {case} bytes {bytes:?}: untyped {verdict:?}"
                );
                refused += 1;
            }
            Verdict::Panicked { message } => {
                panics.push(format!(
                    "seed {seed} case {case} bytes {bytes:?}: {message}"
                ));
            }
        }
    }
    let line = format!(
        "{{\"ts\":{},\"run\":{},\"bead\":\"{BEAD}\",\"journey\":null,\"stage\":\"polymetrix-controls/no-panic-arbitrary-bytes\",\"crate\":\"fchem-polymer\",\"git_rev\":{},\"inputs\":{{\"seed\":{seed},\"fixture\":\"b3:{}\"}},\"outcome\":{},\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":{:.6},\"rss_mib\":{:.1},\"cores\":1}},\"elapsed_ms\":{},\"cases\":{CASES},\"parsed\":{parsed},\"refused\":{refused},\"panicked\":{}}}",
        json_str(&polymetrix::now_ts()),
        json_str(&run_id("-controls")),
        json_str(&git_rev()),
        digest(&fixture_bytes()),
        json_str(if panics.is_empty() { "PASS" } else { "FAIL" }),
        started.elapsed().as_secs_f64(),
        polymetrix::rss_mib().unwrap_or(16_384.0),
        started.elapsed().as_millis(),
        panics.len(),
    );
    assert!(schema_violations(&line).is_empty(), "{line}");
    emit("bd039_03_no_panic.jsonl", &[line]);
    assert!(
        panics.is_empty(),
        "{} panics:\n{}",
        panics.len(),
        panics.join("\n")
    );
}

#[test]
fn a_duplicated_record_gives_identical_lines_with_consecutive_indices() {
    let records = records();
    for (index, record) in records.iter().enumerate() {
        let mut doubled = records.clone();
        doubled.insert(index + 1, record.clone());
        let run = run_harness(&ctx("-controls-dup"), &doubled);
        let strip = |line: &String| {
            let form = comparison_form(line).unwrap();
            form.replace(&format!("\"record_index\":{index},"), "\"record_index\":_,")
                .replace(
                    &format!("\"record_index\":{},", index + 1),
                    "\"record_index\":_,",
                )
        };
        assert_eq!(
            strip(&run.lines[index]),
            strip(&run.lines[index + 1]),
            "record {index}"
        );
        assert!(run.lines[index].contains(&format!("\"record_index\":{index},")));
        assert!(run.lines[index + 1].contains(&format!("\"record_index\":{},", index + 1)));
        assert_eq!(
            typed_count(&doubled, &run.lines).map(|(p, r)| p + r),
            Ok(doubled.len())
        );
    }
}

#[test]
fn controls_conformance_entries_read_back() {
    let contract = contract_text();
    conformance_read_back(&contract, DETERMINISM_ROW, &["nondeterministic"]).unwrap();
    conformance_read_back(&contract, TYPED_ROW, &["untyped skip", "repaired record"]).unwrap();
    for (row, words) in [
        (DETERMINISM_ROW, &["nondeterministic"][..]),
        (TYPED_ROW, &["untyped skip"][..]),
    ] {
        let without: String = contract
            .lines()
            .filter(|l| !l.starts_with(&format!("| {row} |")))
            .map(|l| format!("{l}\n"))
            .collect();
        assert!(
            conformance_read_back(&without, row, words)
                .unwrap_err()
                .contains(row)
        );
    }
    let renamed = contract.replace(
        "polymetrix_controls::planted_repaired_record_fails_the_typed_count",
        "polymetrix_controls::no_such_test",
    );
    assert_ne!(renamed, contract);
    assert!(
        conformance_read_back(&renamed, TYPED_ROW, &["untyped skip"])
            .unwrap_err()
            .contains("no_such_test")
    );
}
