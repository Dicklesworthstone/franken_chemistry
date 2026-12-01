//! BD-039.05: G-WEDGE-00 row 4's structure parse over the pinned PolyMetriX file, two full runs in one process at
//! one revision, compared, summarised.
//!
//! Hard criteria (a miss fails the test): the pin verifies before each run (an `Evaluated` pin line per run);
//! exactly 7,367 records; parsed + refused = 7,367 with every refusal a registered `FCHEM-IO-*` code, each line equal
//! to the reader's own verdict recomputed (the typed-count check, BD-039.03); zero panics; the two runs' per-record
//! lines byte-identical without `ts`, `run`, `elapsed_ms` and the measured budget values (the run comparison); the
//! spot check; the parse floor: each run parses at least the `[value] parsed` count of
//! `docs/delivery/G-WEDGE-00-row4.parse.toml`, read at test time. The 100 % parse is a TARGET: a miss is recorded
//! in the summary (`target` `missed` with the shortfall), never failed (§37.5 "target miss recorded"). The floor
//! does not change that: §37.5 records a miss, it does not let a parser regression hide, so a lower count is written
//! into the gate record deliberately before the test accepts it.
//!
//! Without `FCHEM_POLYMETRIX_15210035` the test writes one `Unavailable` line ("pinned file not configured") and
//! passes; that line is not evidence. Run it with the variable forwarded, e.g.
//! `FCHEM_POLYMETRIX_15210035=cache/raw/polymetrix-15210035/LAMALAB_CURATED_Tg_structured_polymerclass.csv
//! RCH_ENV_ALLOWLIST=FCHEM_GIT_REV,FCHEM_POLYMETRIX_15210035 cargo test -j 1 -p fchem-polymer --test polymetrix_full
//! -- --nocapture`.
//!
//! Green does NOT prove anything about Tg (no label column is read; R007), confers no property, colour or grant
//! (INV-RUNG-07), and writes nothing into `data/chemdb/` (NL-01, NL-05): the logs go to the target directory and
//! standard output only.

mod support;

#[path = "support/md5.rs"]
mod md5;
#[path = "support/polymetrix.rs"]
mod polymetrix;

use fchem_molgraph::{AromaticForm, BondOrder, read_smiles, write_smiles};
use fchem_polymer::{RepeatUnit, SiteType};
use polymetrix::{
    GATE_RECORD, LineCtx, PLAN_RECORDS, RunError, STAGE_COMPARE, STAGE_SPOT, STAGE_SUMMARY, Tally,
    Verdict, check_parse_floor, compare_runs, emit, gate_record_text, log_digest, pin_from_record,
    pin_line, pin_refused_line, pin_unconfigured_line, pinned_path, read_psmiles_column,
    recorded_parsed, run_digest, run_harness, run_id, run_pinned, schema_violations, tally,
    typed_count,
};
use std::fmt::Write as _;
use std::time::Instant;
use support::{digest, git_rev, json_str};

const BEAD: &str = "BD-039.05";

/// A non-record line of this bead (summary, comparison, spot check).
fn check_line(
    stage: &str,
    run: &str,
    inputs: &str,
    pass: bool,
    extra: &str,
    started: Instant,
) -> String {
    let rss = polymetrix::rss_mib();
    format!(
        "{{\"ts\":{},\"run\":{},\"bead\":\"{BEAD}\",\"journey\":null,\"stage\":{},\"crate\":\"fchem-polymer\",\"git_rev\":{},\"inputs\":{{{inputs}}},\"outcome\":{},\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":{:.6},\"rss_mib\":{:.1},\"cores\":1}},\"elapsed_ms\":{}{extra},\"rss_measured\":{}}}",
        json_str(&polymetrix::now_ts()),
        json_str(run),
        json_str(stage),
        json_str(&git_rev()),
        json_str(if pass { "PASS" } else { "FAIL" }),
        started.elapsed().as_secs_f64(),
        rss.unwrap_or(16_384.0),
        started.elapsed().as_millis(),
        rss.is_some(),
    )
}

struct RunRecord {
    run: String,
    tally: Tally,
    typed: Result<(usize, usize), String>,
    run_digest: String,
    log_blake3: String,
    lines: Vec<String>,
    wall_s: f64,
}

fn json_map(map: &std::collections::BTreeMap<String, usize>) -> String {
    let body: Vec<String> = map
        .iter()
        .map(|(k, v)| format!("{}:{v}", json_str(k)))
        .collect();
    format!("{{{}}}", body.join(","))
}

fn json_examples(map: &std::collections::BTreeMap<String, Vec<usize>>) -> String {
    let body: Vec<String> = map
        .iter()
        .map(|(k, v)| {
            let items: Vec<String> = v.iter().map(usize::to_string).collect();
            format!("{}:[{}]", json_str(k), items.join(","))
        })
        .collect();
    format!("{{{}}}", body.join(","))
}

/// Heavy atoms counted from the text alone: bracket atoms other than `[*]` and hydrogen, and organic-subset symbols.
fn heavy_atoms_in_text(text: &str) -> usize {
    let bytes = text.as_bytes();
    let (mut count, mut i) = (0, 0);
    while i < bytes.len() {
        match bytes[i] {
            b'[' => {
                let close = text[i..].find(']').map_or(bytes.len(), |c| i + c);
                let inner = text[i + 1..close].trim_start_matches(|c: char| c.is_ascii_digit());
                let hydrogen = inner.starts_with('H')
                    && !inner[1..].starts_with(|c: char| c.is_ascii_lowercase());
                if !inner.starts_with('*') && !hydrogen {
                    count += 1;
                }
                i = close + 1;
            }
            b'C' if bytes.get(i + 1) == Some(&b'l') => {
                count += 1;
                i += 2;
            }
            b'B' if bytes.get(i + 1) == Some(&b'r') => {
                count += 1;
                i += 2;
            }
            b'B' | b'C' | b'N' | b'O' | b'P' | b'S' | b'F' | b'I' | b'b' | b'c' | b'n' | b'o'
            | b'p' | b's' => {
                count += 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    count
}

/// The spot check's record: the first whose PSMILES has exactly two `[*]` sites, each joined by an implicit
/// single bond (no bond symbol beside it). Records whose sites carry `=`, `#` or directional marks are outside it.
fn spot_check_index(records: &[Vec<u8>]) -> Option<usize> {
    records.iter().position(|bytes| {
        let text = String::from_utf8_lossy(bytes);
        let sites: Vec<usize> = text.match_indices("[*]").map(|(at, _)| at).collect();
        sites.len() == 2
            && text.matches('*').count() == 2
            && sites.iter().all(|&at| {
                let before = text[..at].chars().last();
                let after = text[at + 3..].chars().next();
                !before.is_some_and(|c| "-=#$:/\\".contains(c))
                    && !after.is_some_and(|c| "-=#$:/\\".contains(c))
            })
    })
}

/// The spot check (BD-039.05 step 6): the record parses to a repeat unit with two `*` sites typed `<` and `>`,
/// each single-bonded to one atom, with as many heavy atoms as the text names, and its plain SMILES re-reads to
/// the same `MoleculeId`.
fn spot_check(bytes: &[u8], verdict: &Verdict) -> Result<String, String> {
    let text = String::from_utf8_lossy(bytes).into_owned();
    let Verdict::Parsed {
        molecule_id,
        unit_key,
    } = verdict
    else {
        return Err(format!("the record did not parse: {verdict:?}"));
    };
    let molecule = read_smiles(&text).map_err(|r| r.to_string())?;
    let unit = RepeatUnit::from_psmiles(molecule.clone()).map_err(|r| r.to_string())?;
    if &polymetrix::hex(&unit.key()) != unit_key {
        return Err("the line's repeat-unit key is not the unit's".to_owned());
    }
    let graph = unit.molecule().graph();
    let sites = graph.attachment_sites();
    let types: Vec<SiteType> = unit.sites().values().copied().collect();
    if sites.len() != 2 || types != [SiteType::Lt, SiteType::Gt] {
        return Err(format!("sites {sites:?} typed {types:?}"));
    }
    for &site in &sites {
        let neighbors = graph.neighbors(site);
        if neighbors.len() != 1 || graph.bonds()[neighbors[0].1].order != BondOrder::Single {
            return Err(format!("site {site} is not one single bond to one atom"));
        }
    }
    let expected_heavy = heavy_atoms_in_text(&text);
    if graph.heavy_atom_count() != expected_heavy {
        return Err(format!(
            "{} heavy atoms read, {expected_heavy} in the text",
            graph.heavy_atom_count()
        ));
    }
    let written = write_smiles(&molecule, AromaticForm::Perceived).map_err(|e| format!("{e:?}"))?;
    let reread = read_smiles(&written.text).map_err(|r| r.to_string())?;
    let reread_id = reread.id().map_err(|r| r.to_string())?.to_string();
    if &reread_id != molecule_id {
        return Err("the plain SMILES does not re-read to the same MoleculeId".to_owned());
    }
    Ok(format!(
        "two sites typed < and >, each single-bonded; {expected_heavy} heavy atoms; MoleculeId kept through the plain writer"
    ))
}

#[test]
fn polymetrix_full_set_two_runs() {
    let Some((path, label)) = pinned_path() else {
        let line = pin_unconfigured_line(BEAD, &run_id("-full"), Instant::now());
        assert!(schema_violations(&line).is_empty(), "{line}");
        emit("bd039_05_not_configured.jsonl", &[line]);
        return;
    };
    let pin = pin_from_record();
    // The parse floor, read before any run so a missing or malformed gate record fails at once.
    let floor = gate_record_text()
        .and_then(|text| recorded_parsed(&text))
        .unwrap_or_else(|e| panic!("the parse floor: {e}"));
    let mut checks: Vec<String> = Vec::new();
    let mut runs: Vec<RunRecord> = Vec::new();
    let mut file_blake3 = String::new();
    let mut spot_records: Vec<Vec<u8>> = Vec::new();
    for run_no in 1..=2 {
        let run = run_id(&format!("-full-run{run_no}"));
        let started = Instant::now();
        let pinned = match run_pinned(&path, &label, &pin, |p: &polymetrix::Pinned| p.clone()) {
            Ok(pinned) => pinned,
            Err(error) => {
                let line = pin_refused_line(BEAD, &run, "FAIL", &error, started);
                emit("bd039_05_pin_refused.jsonl", &[line]);
                panic!("{error}");
            }
        };
        checks.push(pin_line(
            BEAD,
            &run,
            "PASS",
            "Evaluated",
            &pin,
            Some(&pinned.blake3),
            Some((&pinned.md5, pinned.bytes.len() as u64)),
            &label,
            "the pinned file matches its md5 and size; records read after this line",
            started,
        ));
        let column = read_psmiles_column(&pinned.bytes).unwrap_or_else(|e| panic!("{e}"));
        if column.records.len() != PLAN_RECORDS {
            panic!(
                "{}",
                RunError::Count {
                    found: column.records.len(),
                    expected: PLAN_RECORDS
                }
            );
        }
        let ctx = LineCtx {
            bead: BEAD,
            run: run.clone(),
            file_blake3: pinned.blake3.clone(),
        };
        let harness = run_harness(&ctx, &column.records);
        let wall_s = started.elapsed().as_secs_f64();
        let t = tally(&harness.verdicts);
        let typed = typed_count(&column.records, &harness.lines).map_err(|d| d.to_string());
        let run_digest = run_digest(&harness.lines).expect("own lines parse");
        let log_blake3 = log_digest(&harness.lines);
        let bad_lines: Vec<String> = harness
            .lines
            .iter()
            .filter(|l| !schema_violations(l).is_empty())
            .take(3)
            .cloned()
            .collect();
        assert!(bad_lines.is_empty(), "schema violations: {bad_lines:?}");
        let shortfall = PLAN_RECORDS - t.parsed;
        let floor_ok = check_parse_floor(t.parsed, floor).is_ok();
        let hard_ok = typed.is_ok() && t.panicked.is_empty() && t.untyped == 0 && floor_ok;
        let mut extra = format!(
            ",\"records\":{},\"parsed\":{},\"refused\":{},\"refused_by_code\":{},\"examples_by_code\":{},\"panicked\":{},\"untyped\":{},\"target\":{},\"shortfall\":{shortfall},\"parse_floor\":{floor},\"parse_floor_met\":{floor_ok},\"parse_rate\":\"{}/{}\",\"run_digest\":\"b3:{run_digest}\",\"log_blake3\":\"b3:{log_blake3}\",\"run_wall_s\":{wall_s:.3},\"typed_count\":{}",
            t.records,
            t.parsed,
            t.refused,
            json_map(&t.by_code),
            json_examples(&t.examples),
            t.panicked.len(),
            t.untyped,
            json_str(if shortfall == 0 { "met" } else { "missed" }),
            t.parsed,
            PLAN_RECORDS,
            json_str(&match &typed {
                Ok((p, r)) => format!("PASS: {p} parsed + {r} refused = {}", p + r),
                Err(e) => format!("FAIL: {e}"),
            }),
        );
        let _ = write!(extra, ",\"panicked_indexes\":{:?}", t.panicked);
        checks.push(check_line(
            STAGE_SUMMARY,
            &run,
            &format!("\"file\":\"b3:{}\"", pinned.blake3),
            hard_ok,
            &extra,
            started,
        ));
        file_blake3 = pinned.blake3.clone();
        if run_no == 1 {
            spot_records = column.records;
        }
        runs.push(RunRecord {
            run,
            tally: t,
            typed,
            run_digest,
            log_blake3,
            lines: harness.lines,
            wall_s,
        });
    }

    // The run comparison.
    let started = Instant::now();
    let comparison = compare_runs(&runs[0].lines, &runs[1].lines);
    let (first_index, verdict_text) = match &comparison {
        Ok(_) => (
            "null".to_owned(),
            "byte-identical comparison forms".to_owned(),
        ),
        Err(defect) => (defect.first_index.to_string(), defect.detail.clone()),
    };
    checks.push(check_line(
        STAGE_COMPARE,
        &run_id("-full-compare"),
        &format!(
            "\"file\":\"b3:{file_blake3}\",\"run1\":\"b3:{}\",\"run2\":\"b3:{}\"",
            runs[0].run_digest, runs[1].run_digest
        ),
        comparison.is_ok(),
        &format!(
            ",\"run1\":{},\"run2\":{},\"run1_log_blake3\":\"b3:{}\",\"run2_log_blake3\":\"b3:{}\",\"first_differing_index\":{first_index},\"detail\":{}",
            json_str(&runs[0].run),
            json_str(&runs[1].run),
            runs[0].log_blake3,
            runs[1].log_blake3,
            json_str(&verdict_text)
        ),
        started,
    ));

    // The spot check, on a record taken from the pinned file at run time by index.
    let started = Instant::now();
    let spot = spot_check_index(&spot_records)
        .ok_or("no record with two single-bonded [*] sites".to_owned());
    let spot_result = spot.clone().and_then(|index| {
        let verdict = polymetrix::parse_record(&spot_records[index]);
        spot_check(&spot_records[index], &verdict)
    });
    let spot_inputs = match &spot {
        Ok(index) => format!(
            "\"file\":\"b3:{file_blake3}\",\"record\":\"b3:{}\"",
            digest(&spot_records[*index])
        ),
        Err(_) => format!("\"file\":\"b3:{file_blake3}\""),
    };
    checks.push(check_line(
        STAGE_SPOT,
        &run_id("-full-spot"),
        &spot_inputs,
        spot_result.is_ok(),
        &format!(
            ",\"record_index\":{},\"detail\":{}",
            spot.as_ref().map_or("null".to_owned(), usize::to_string),
            json_str(&match &spot_result {
                Ok(d) => d.clone(),
                Err(e) => e.clone(),
            })
        ),
        started,
    ));

    for line in &checks {
        assert!(schema_violations(line).is_empty(), "{line}");
    }
    emit("bd039_05_run1.jsonl", &runs[0].lines);
    emit("bd039_05_run2.jsonl", &runs[1].lines);
    emit("bd039_05_summary.jsonl", &checks);
    for record in &runs {
        let t = &record.tally;
        println!(
            "SUMMARY {}: records {} parsed {} refused {} panicked {} untyped {} wall {:.1} s run_digest {} log_blake3 {}",
            record.run,
            t.records,
            t.parsed,
            t.refused,
            t.panicked.len(),
            t.untyped,
            record.wall_s,
            record.run_digest,
            record.log_blake3
        );
        for (code, count) in &t.by_code {
            println!(
                "SUMMARY   {code}: {count} (examples {:?})",
                t.examples[code]
            );
        }
    }

    // Hard criteria; a TARGET miss is recorded above and not failed.
    for record in &runs {
        assert!(
            record.tally.panicked.is_empty(),
            "{}: panics at {:?}",
            record.run,
            record.tally.panicked
        );
        assert_eq!(record.tally.untyped, 0, "{}: untyped refusals", record.run);
        if let Err(e) = &record.typed {
            panic!("{}: typed-count check failed: {e}", record.run);
        }
        assert_eq!(record.tally.parsed + record.tally.refused, PLAN_RECORDS);
        if let Err(e) = check_parse_floor(record.tally.parsed, floor) {
            panic!("{}: {e}", record.run);
        }
    }
    if let Err(defect) = &comparison {
        panic!(
            "the runs differ (first differing record index {}): {} (digests {} / {})",
            defect.first_index, defect.detail, runs[0].run_digest, runs[1].run_digest
        );
    }
    if let Err(e) = &spot_result {
        panic!("spot check failed at record {spot:?}: {e}");
    }
}

#[test]
fn parse_floor_compares_against_the_recorded_count() {
    // Runs without the data file: the comparison on synthetic counts, the reader of the gate record on synthetic
    // records, and the committed record readable as a count no larger than the set.
    for (parsed, recorded) in [(99, 100), (0, 1), (7_366, 7_367)] {
        let refused = check_parse_floor(parsed, recorded).unwrap_err();
        assert!(
            refused.contains(&format!("{parsed} records parsed, below the {recorded}"))
                && refused.contains(GATE_RECORD)
                && refused.contains("recorded in that file deliberately"),
            "{refused}"
        );
    }
    for (parsed, recorded) in [(100, 100), (101, 100), (0, 0), (7_367, 1)] {
        assert_eq!(
            check_parse_floor(parsed, recorded),
            Ok(()),
            "{parsed} vs {recorded}"
        );
    }

    let record = |value_table: &str| {
        format!(
            "gate = \"G-WEDGE-00\"\nrow = 4\n\n[input]\nsize_bytes = 5_296_460\n\n{value_table}\n\
             [value.refused_by_code]  # count and examples\n\"FCHEM-IO-SMILES-VALENCE\" = {{ count = 2 }}\n\n\
             [[artefact]]\nlines = 9_999\n"
        )
    };
    let ok = record("[value]\nrecords = 10\nparsed = 1_234  # a comment\nrefused = 5\n");
    assert_eq!(recorded_parsed(&ok), Ok(1_234));
    let cases = [
        ("no [value] parsed", record("[value]\nrecords = 10\n")),
        (
            "parsed outside [value]",
            record("[value]\nrecords = 10\n").replace("[input]\n", "[input]\nparsed = 7\n"),
        ),
        ("not a count", record("[value]\nparsed = \"many\"\n")),
        ("negative", record("[value]\nparsed = -3\n")),
        ("twice", record("[value]\nparsed = 3\nparsed = 4\n")),
    ];
    for (name, text) in cases {
        assert!(recorded_parsed(&text).is_err(), "{name}: {text}");
    }

    let committed = recorded_parsed(&gate_record_text().unwrap()).unwrap();
    assert!(
        committed <= PLAN_RECORDS,
        "the record's parsed count {committed} exceeds the set"
    );
}
