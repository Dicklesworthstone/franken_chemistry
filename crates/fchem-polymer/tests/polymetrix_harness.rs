//! BD-039.02: the per-record PSMILES parse harness on the committed synthetic fixture
//! (`tests/fixtures/polymetrix_synthetic.csv`, hand-written in the pinned file's CSV format; no PolyMetriX bytes).
//!
//! Each record: `fchem-molgraph`'s reader once, its `MoleculeId`, then `RepeatUnit::from_psmiles`; one §56.0 line
//! per record with `record_index` and `input_blake3`; a typed verdict or a caught panic; nothing repaired or skipped.
//!
//! Green does NOT prove anything about the real file (BD-039.05 runs it), and a parsed record is identity only: no
//! property, colour or grant, and no Tg column is read (INV-RUNG-07; R007). `PolymerSpecId` is not minted: it hashes
//! an MWD artefact, which the dataset does not supply, and §13.4/§13.5 forbid inventing one; the line carries the
//! typed repeat-unit key and the `MoleculeId` instead.

mod support;

#[path = "support/md5.rs"]
mod md5;
#[path = "support/polymetrix.rs"]
mod polymetrix;

use fchem_molgraph::{BondOrder, read_smiles};
use fchem_polymer::{RepeatUnit, SiteType};
use polymetrix::{
    Json, LineCtx, PSMILES_COLUMN, RunError, Verdict, comparison_form, emit, fixture, parse_record,
    read_psmiles_column, record_line, run_harness, run_id, schema_violations, tally, typed_count,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Rng, digest, master_seed};

const FIXTURE: &str = "polymetrix_synthetic.csv";

/// The expected verdict of each fixture record: `None` for parsed, else the code and the crate that refuses.
const EXPECTED: [Option<(&str, &str)>; 11] = [
    None,
    None,
    None,
    None,
    None,
    Some(("FCHEM-IO-SMILES-SYNTAX", "fchem-molgraph")),
    Some(("FCHEM-IO-SMILES-VALENCE", "fchem-molgraph")),
    Some(("FCHEM-IO-SMILES-STEREO-AMBIG", "fchem-molgraph")),
    Some(("FCHEM-IO-GRAPH-SIZE-CAP", "fchem-molgraph")),
    Some(("FCHEM-IO-BIGSMILES-DESC", "fchem-polymer")),
    Some(("FCHEM-IO-BIGSMILES-DESC", "fchem-polymer")),
];

fn fixture_bytes() -> Vec<u8> {
    std::fs::read(fixture(FIXTURE)).expect("the synthetic fixture")
}

fn ctx(run: &str) -> LineCtx {
    LineCtx {
        bead: "BD-039.02",
        run: run_id(run),
        file_blake3: digest(&fixture_bytes()),
    }
}

fn records() -> Vec<Vec<u8>> {
    read_psmiles_column(&fixture_bytes())
        .expect("fixture reads")
        .records
}

#[test]
fn synthetic_fixture_records_get_their_expected_verdicts() {
    let records = records();
    assert_eq!(records.len(), EXPECTED.len());
    let run = run_harness(&ctx("-bd039-02"), &records);
    let mut failures = Vec::new();
    for (index, ((verdict, line), expected)) in run
        .verdicts
        .iter()
        .zip(&run.lines)
        .zip(EXPECTED)
        .enumerate()
    {
        let observed = match verdict {
            Verdict::Parsed { .. } => None,
            Verdict::Refused {
                code: Some(code),
                crate_name,
                ..
            } => Some((code.as_str(), *crate_name)),
            other => Some((other.name(), "untyped or panicked")),
        };
        let violations = schema_violations(line);
        if observed != expected || !violations.is_empty() {
            failures.push(format!(
                "record {index} input {:?}: expected {expected:?}, observed {observed:?}; schema {violations:?}\n  line {line}",
                String::from_utf8_lossy(&records[index])
            ));
        }
    }
    emit("bd039_02_synthetic.jsonl", &run.lines);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_valid_record_parses_to_the_expected_repeat_unit_with_two_sites() {
    // Record 0, polystyrene's repeat unit `[*]CC([*])c1ccccc1` (illustrative, hand-written).
    let records = records();
    assert_eq!(records[0], b"[*]CC([*])c1ccccc1");
    let Verdict::Parsed {
        molecule_id,
        unit_key,
    } = parse_record(&records[0])
    else {
        panic!("record 0 did not parse");
    };
    let molecule = read_smiles("[*]CC([*])c1ccccc1").unwrap();
    assert_eq!(molecule_id, molecule.id().unwrap().to_string());
    let unit = RepeatUnit::from_psmiles(molecule).unwrap();
    assert_eq!(unit_key, polymetrix::hex(&unit.key()));
    let graph = unit.molecule().graph();
    assert_eq!(
        graph.heavy_atom_count(),
        8,
        "C8: two backbone and six ring carbons"
    );
    assert_eq!(graph.attachment_sites(), [0, 3]);
    assert_eq!(
        unit.sites().values().copied().collect::<Vec<_>>(),
        [SiteType::Lt, SiteType::Gt]
    );
    for site in graph.attachment_sites() {
        let neighbors = graph.neighbors(site);
        assert_eq!(neighbors.len(), 1);
        assert_eq!(graph.bonds()[neighbors[0].1].order, BondOrder::Single);
    }
    assert_eq!(
        unit.molecule().rings().ring_sizes(),
        [6],
        "one benzene ring"
    );
}

#[test]
fn a_file_without_one_identifiable_psmiles_column_refuses_the_run() {
    let cases: [(&str, &[u8], usize); 4] = [
        ("no column", b"SMILES,name\n[*]CC[*],pe\n", 0),
        ("two columns", b"PSMILES,PSMILES\n[*]CC[*],[*]CC[*]\n", 2),
        ("case differs", b"psmiles,name\n[*]CC[*],pe\n", 0),
        (
            "only the uncanonicalised column",
            b"PSMILES_not_canonicalize\n*CC*\n",
            0,
        ),
    ];
    for (name, bytes, matches) in cases {
        assert_eq!(
            read_psmiles_column(bytes),
            Err(RunError::NoPsmilesColumn { matches }),
            "{name}"
        );
    }
    let ok = read_psmiles_column(format!("{PSMILES_COLUMN},x\n[*]CC[*],1\n").as_bytes()).unwrap();
    assert_eq!(ok.records, [b"[*]CC[*]".to_vec()]);
}

#[test]
fn the_csv_reader_keeps_only_the_psmiles_field_and_refuses_malformed_rows() {
    // CRLF records, a quoted field holding a comma, a doubled quote and a newline, and PSMILES in column 1.
    let bytes = b"name,PSMILES,note\r\n\"a, \"\"b\"\"\nc\",[*]CC[*],x\r\nq,\"[*]CC([*])C#N\",y\r\n";
    let column = read_psmiles_column(bytes).unwrap();
    assert_eq!(column.column, 1);
    assert_eq!(column.header_fields, 3);
    assert_eq!(
        column.records,
        [b"[*]CC[*]".to_vec(), b"[*]CC([*])C#N".to_vec()]
    );
    // A ragged row, an unterminated quote and a bare quote refuse the run; nothing is skipped.
    assert!(matches!(
        read_psmiles_column(b"PSMILES,x\n[*]CC[*]\n"),
        Err(RunError::Ragged {
            record: 0,
            fields: 1,
            header: 2
        })
    ));
    assert!(matches!(
        read_psmiles_column(b"PSMILES,x\n\"[*]CC[*],1\n"),
        Err(RunError::Csv { .. })
    ));
    assert!(matches!(
        read_psmiles_column(b"PSMILES,x\n[*]C\"C[*],1\n"),
        Err(RunError::Csv { .. })
    ));
}

#[test]
fn parsed_plus_refused_equals_the_records_read() {
    let records = records();
    let run = run_harness(&ctx("-bd039-02-count"), &records);
    let t = tally(&run.verdicts);
    assert_eq!(t.parsed + t.refused, records.len());
    assert_eq!((t.parsed, t.refused, t.untyped), (5, 6, 0));
    assert!(t.panicked.is_empty());
    assert_eq!(typed_count(&records, &run.lines), Ok((5, 6)));
}

#[test]
fn one_record_parsed_twice_gives_identical_outcomes_ids_and_codes() {
    let records = records();
    let context = ctx("-bd039-02-twice");
    for (index, bytes) in records.iter().enumerate() {
        let (first, second) = (parse_record(bytes), parse_record(bytes));
        assert_eq!(first, second, "record {index}");
        let a = record_line(&context, index, bytes, &first, Instant::now());
        let b = record_line(&context, index, bytes, &second, Instant::now());
        assert_eq!(comparison_form(&a), comparison_form(&b), "record {index}");
    }
}

/// Verdict, code and ids of each line, keyed by its input BLAKE3.
fn by_input(lines: &[String]) -> BTreeMap<String, String> {
    lines
        .iter()
        .map(|line| {
            let value = Json::parse(line).unwrap();
            let key = value
                .get("input_blake3")
                .and_then(Json::as_str)
                .unwrap()
                .to_owned();
            let field = |name: &str| value.get(name).map_or("absent".to_owned(), Json::render);
            let summary = [
                "verdict",
                "refusal",
                "molecule_id",
                "repeat_unit_key",
                "crate",
                "outcome",
            ]
            .map(field)
            .join("|");
            (key, summary)
        })
        .collect()
}

#[test]
fn reordering_records_reorders_lines_and_changes_no_outcome() {
    let records = records();
    let base = run_harness(&ctx("-bd039-02-order"), &records);
    let seed = master_seed(0x0b39_0002);
    let mut rng = Rng::new(seed);
    for round in 0..8 {
        let perm = rng.permutation(records.len());
        let mut shuffled = vec![Vec::new(); records.len()];
        for (old, &new) in perm.iter().enumerate() {
            shuffled[new] = records[old].clone();
        }
        let run = run_harness(&ctx("-bd039-02-order"), &shuffled);
        assert_eq!(
            by_input(&run.lines),
            by_input(&base.lines),
            "seed {seed} round {round}"
        );
        // The lines follow the new order: line k is shuffled record k.
        for (k, line) in run.lines.iter().enumerate() {
            let value = Json::parse(line).unwrap();
            assert_eq!(
                value.get("record_index").and_then(Json::as_u64),
                Some(k as u64)
            );
            assert_eq!(
                value.get("input_blake3").and_then(Json::as_str),
                Some(format!("b3:{}", digest(&shuffled[k])).as_str()),
                "seed {seed} round {round} line {k}"
            );
        }
    }
}
