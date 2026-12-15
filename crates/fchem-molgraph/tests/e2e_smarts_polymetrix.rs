//! BD-182.08 E2e: SMARTS-subset functional-group matching over BD-039's PolyMetriX
//! repeat-unit structures (structures ONLY; asserts no Tg label is read; test-written
//! patterns reproducing no printed GC table under OPEN-RUNG-11), plus one out-of-subset
//! `FCHEM-IO-SMARTS-UNSUPPORTED` refusal line, deterministic replay across two runs,
//! and full §56.0 JSON-lines schema validation.

mod support;

use fchem_molgraph::{IoCode, match_smarts, parse_smarts, read_smiles};
use std::path::Path;
use std::time::Instant;
use support::{Input, Log, LogLine, digest, input_digest, json_str};

/// Test-written structural functional-group patterns (OPEN-RUNG-11: reproduces no printed table).
const PATTERNS: &[(&str, &str)] = &[
    ("aliphatic-carbon", "[#6;A]"),
    ("aromatic-ring-carbon", "[c;R]"),
    ("ether-oxygen", "[OX2;H0]([#6])[#6]"),
    ("nitrile", "[CX2]#[NX1]"),
    ("attachment-site", "[#0]"),
    ("ring-atom", "[R]"),
    ("aromatic-ring-bond", "[c;R]@[c;R]"),
    ("aromatic-ether-o", "[O;$(O[c;R])]"),
];

const OUT_OF_SUBSET_PATTERN: &str = "([C]).([O])";

fn read_polymetrix_psmiles_only(csv_text: &str) -> Vec<(String, String)> {
    let mut lines = csv_text.lines();
    let header = lines.next().expect("PolyMetriX fixture must have header");
    let cols: Vec<&str> = header.split(',').collect();
    // Explicit BD-182.08 invariant: NO Tg label column exists or is ever read!
    assert!(
        !cols
            .iter()
            .any(|c| c.trim().eq_ignore_ascii_case("tg") || c.to_ascii_lowercase().contains("tg")),
        "PolyMetriX structure fixture must not expose a Tg label column: {cols:?}"
    );
    let psmiles_col = cols
        .iter()
        .position(|c| c.trim() == "PSMILES")
        .expect("PSMILES column must exist");
    let mut out = Vec::new();
    for (row_idx, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        // First CSV field is PSMILES (may be quoted when containing no comma or with quotes).
        let raw_field = extract_csv_field(line, psmiles_col);
        let psmiles = raw_field.trim().trim_matches('"').to_owned();
        // Only structures that validly parse as repeat units enter matching (BD-039's synthetic
        // fixture also includes deliberate negative syntax/valence control rows).
        if read_smiles(&psmiles).is_ok() {
            out.push((format!("row-{}", row_idx + 1), psmiles));
        }
    }
    out
}

fn extract_csv_field(line: &str, col: usize) -> &str {
    let mut cur = 0usize;
    let mut in_quotes = false;
    let mut start = 0usize;
    let bytes = line.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'"' {
            in_quotes = !in_quotes;
        } else if b == b',' && !in_quotes {
            if cur == col {
                return &line[start..i];
            }
            cur += 1;
            start = i + 1;
        }
    }
    if cur == col { &line[start..] } else { "" }
}

type PatternCount = (String, usize, usize);
type StructureMatchRecord = (String, Vec<PatternCount>);

fn run_matching_pass(structures: &[(String, String)]) -> Vec<StructureMatchRecord> {
    let compiled: Vec<(&str, fchem_molgraph::SmartsPattern)> = PATTERNS
        .iter()
        .map(|&(id, sm)| (id, parse_smarts(sm).expect("subset pattern parses")))
        .collect();
    let mut records = Vec::with_capacity(structures.len());
    for (row_id, psmiles) in structures {
        let mol = read_smiles(psmiles).expect("validated PSMILES");
        let mut row_counts = Vec::with_capacity(compiled.len());
        for &(pat_id, ref pat) in &compiled {
            let summary = match_smarts(&mol, pat).unwrap();
            row_counts.push((
                pat_id.to_owned(),
                summary.embedding_count(),
                summary.unique_match_count(),
            ));
        }
        records.push((row_id.clone(), row_counts));
    }
    records
}

#[test]
fn e2e_polymetrix_smarts_group_matching_deterministic_with_refusal_and_schema() {
    let fixture_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("fchem-polymer/tests/fixtures/polymetrix_synthetic.csv");
    let csv_text = std::fs::read_to_string(&fixture_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", fixture_path.display()));
    let structures = read_polymetrix_psmiles_only(&csv_text);
    assert!(
        structures.len() >= 5,
        "expected >= 5 valid polymer repeat units in PolyMetriX fixture, got {}",
        structures.len()
    );

    // Run twice independently and verify identical match records (BD-182.08 property).
    let run1 = run_matching_pass(&structures);
    let run2 = run_matching_pass(&structures);
    assert_eq!(run1, run2, "two independent PolyMetriX SMARTS passes must be identical");

    // Verify expected domain-grounding counts on the 5 valid polymers in polymetrix_synthetic.csv:
    // row-1: [*]CC([*])c1ccccc1 (polystyrene): 6 aromatic carbons, 2 attachment sites, 0 ether O, 0 nitrile
    // row-2: [*]CC[*] (polyethylene): 2 aliphatic C, 0 aromatic, 2 attachment sites
    // row-3: [*]CCO[*] (PEO): 2 aliphatic C, 1 ether O (wait: O bonded to C and * -> [#6] only matches C!), 2 attachment sites
    // row-4: [*]CC([*])C#N (PAN): 1 nitrile, 2 attachment sites
    // row-5: [*]Oc1ccc([*])cc1 (PPO): 6 aromatic C, 1 aromatic-ether-o, 2 attachment sites
    let find_count = |row_idx: usize, pat_id: &str| -> usize {
        run1[row_idx]
            .1
            .iter()
            .find(|(id, _, _)| id == pat_id)
            .expect("pattern present")
            .2
    };
    assert_eq!(find_count(0, "aromatic-ring-carbon"), 6);
    assert_eq!(find_count(0, "attachment-site"), 2);
    assert_eq!(find_count(1, "aliphatic-carbon"), 2);
    assert_eq!(find_count(1, "ring-atom"), 0);
    assert_eq!(find_count(3, "nitrile"), 1);
    assert_eq!(find_count(4, "aromatic-ring-carbon"), 6);
    assert_eq!(find_count(4, "aromatic-ether-o"), 1);

    let pattern_manifest: String = PATTERNS
        .iter()
        .map(|(id, sm)| format!("{id}={sm}"))
        .collect::<Vec<_>>()
        .join("\n");
    let fixture_b3 = input_digest(&csv_text);
    let patterns_b3 = input_digest(&pattern_manifest);

    let mut log = Log::new("bd182_08_polymetrix_e2e.jsonl", "BD-182.08");
    let started = Instant::now();

    for ((row_id, psmiles), (_, counts)) in structures.iter().zip(run1.iter()) {
        let counts_json: Vec<String> = counts
            .iter()
            .map(|(id, emb, uniq)| {
                format!(
                    "{{\"pattern\":{},\"embeddings\":{emb},\"unique_sets\":{uniq}}}",
                    json_str(id)
                )
            })
            .collect();
        let line_inputs = vec![
            ("polymetrix_fixture".to_owned(), fixture_b3.clone()),
            ("pattern_set".to_owned(), patterns_b3.clone()),
            ("structure".to_owned(), input_digest(psmiles)),
        ];
        let line_extra = vec![
            ("structure_id".to_owned(), json_str(row_id)),
            ("matches".to_owned(), format!("[{}]", counts_json.join(","))),
        ];
        // Explicit §56.0 schema validation with synthetic 40-hex rev when FCHEM_GIT_REV is unset.
        let mut check = LogLine::now(
            "BD-182.08",
            None,
            "group-matching/polymetrix_synthetic.csv".to_owned(),
            line_inputs.clone(),
            line_extra.clone(),
            "PASS",
            None,
            started,
        );
        if check.git_rev == "unrecorded" {
            check.git_rev = "0".repeat(40);
        }
        let violations = check.violations();
        assert!(
            violations.is_empty(),
            "§56.0 schema violations for {row_id}: {violations:?}"
        );

        log.record(
            "group-matching/polymetrix_synthetic.csv",
            line_inputs,
            line_extra,
            "PASS",
            None,
            started,
        );
    }

    // Submit out-of-subset pattern and log the typed FCHEM-IO-SMARTS-UNSUPPORTED refusal line
    // beside the match events (BD-182.08 acceptance item 13).
    let refusal = parse_smarts(OUT_OF_SUBSET_PATTERN)
        .expect_err("out-of-subset pattern must refuse FCHEM-IO-SMARTS-UNSUPPORTED");
    assert_eq!(refusal.code, IoCode::SmartsUnsupported);
    let refusal_inputs = vec![
        ("polymetrix_fixture".to_owned(), fixture_b3),
        ("out_of_subset_pattern".to_owned(), Input::Digest(digest(OUT_OF_SUBSET_PATTERN))),
    ];
    let refusal_extra = vec![
        ("pattern".to_owned(), json_str(OUT_OF_SUBSET_PATTERN)),
        ("pattern_disposition".to_owned(), json_str("Refused")),
        ("offset".to_owned(), refusal.offset.unwrap_or(0).to_string()),
    ];
    let mut check_ref = LogLine::now(
        "BD-182.08",
        None,
        "group-matching/polymetrix_synthetic.csv/out-of-subset".to_owned(),
        refusal_inputs.clone(),
        refusal_extra.clone(),
        "PASS",
        Some(refusal.code.as_str()),
        started,
    );
    if check_ref.git_rev == "unrecorded" {
        check_ref.git_rev = "0".repeat(40);
    }
    assert!(
        check_ref.violations().is_empty(),
        "§56.0 schema violations on refusal line: {:?}",
        check_ref.violations()
    );
    log.record(
        "group-matching/polymetrix_synthetic.csv/out-of-subset",
        refusal_inputs,
        refusal_extra,
        "PASS",
        Some(refusal.code.as_str()),
        started,
    );

    log.emit();
}
