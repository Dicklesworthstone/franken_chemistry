//! BD-039.04: the PubChem NIH-origin reader smoke fixture (plan §33.2, §32.4; parent BD-039).
//!
//! `tests/fixtures/pubchem_nih_smoke.tsv` holds the CID and the PubChem-computed SMILES (and no other field) of 20
//! compounds an operator retrieved once; the raw response stays outside git and its digests are in the tier sidecar
//! `pubchem_nih_smoke.tier.toml`. Each record's committed outcome (`pubchem_nih_smoke.expected.tsv`: `Parsed` with its
//! `MoleculeId`, or the refusal code) is what the reader returned when the fixture was committed, so a reader change
//! shows as a failure here. At commit all 20 parse: none of PubChem's own SMILES gives a refusal (ferrocene, the
//! likely one, is written ionically and meets the allowed-valence table's Fe+2 row). The lines log under the stage `pubchem-nih-smoke`, never under G-WEDGE-00 row 4's stages:
//! the row-4 count (BD-039.05) is the 7,367 PolyMetriX records only. The git checks on the raw path (ignored; nothing
//! under `cache/raw/` tracked) are local-only, in `planning/tools/check_pubchem_raw_ignored.py`: rch workers have no
//! `.git` and tests never call git.
//!
//! Green does NOT prove that the reader handles PubChem SMILES in general (20 records), that each committed outcome
//! is chemically right (they record behaviour; the refusals are reviewed on the bead), or any licence term beyond
//! the sidecar's statement of the §33.2 tier.

mod support;

use fchem_molgraph::{AromaticForm, IoCode, MoleculeId, read_smiles, write_smiles};
use std::collections::BTreeMap;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::time::Instant;
use support::{Input, Log, input_digest, json_str};

const STAGE: &str = "pubchem-nih-smoke";
const BEAD: &str = "BD-039.04";
/// The stages G-WEDGE-00 row 4 logs under (fchem-polymer's BD-039.02 and BD-039.05); a smoke line never uses one.
const ROW4_STAGES: [&str; 4] = [
    "g-wedge-00-row4-parse",
    "g-wedge-00-row4-summary",
    "g-wedge-00-row4-compare",
    "g-wedge-00-row4-spot-check",
];
/// The default kept fields (round-D1 log, Q-8): the CID and the SMILES PubChem computes.
const DEFAULT_KEPT: [&str; 2] = ["CID", "SMILES"];

fn fixture_file(name: &str) -> Option<String> {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
    .ok()
}

fn fixture() -> String {
    fixture_file("pubchem_nih_smoke.tsv").expect("tests/fixtures/pubchem_nih_smoke.tsv")
}

fn sidecar() -> Option<String> {
    fixture_file("pubchem_nih_smoke.tier.toml")
}

fn expected_text() -> String {
    fixture_file("pubchem_nih_smoke.expected.tsv")
        .expect("tests/fixtures/pubchem_nih_smoke.expected.tsv")
}

// ---------------------------------------------------------------------------------------------------------------
// The tier sidecar.

/// `text` up to a `#` that is outside a string.
fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    for (at, c) in line.char_indices() {
        match c {
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..at],
            _ => {}
        }
    }
    line
}

/// The sidecar's top-level `key = value` pairs, values unparsed (it has no tables).
fn sidecar_fields(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| strip_comment(line).split_once('='))
        .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        .collect()
}

fn string_value(raw: &str) -> Option<String> {
    raw.strip_prefix('"')?.strip_suffix('"').map(str::to_owned)
}

fn array_items(raw: &str) -> Option<Vec<String>> {
    let inner = raw.strip_prefix('[')?.strip_suffix(']')?;
    Some(
        inner
            .split(',')
            .map(|item| item.trim().trim_matches('"').to_owned())
            .filter(|item| !item.is_empty())
            .collect(),
    )
}

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// What the tests need from the sidecar.
#[derive(Debug)]
struct Tier {
    fields_kept: Vec<String>,
    cids: Vec<u64>,
}

/// The sidecar is present, names source PubChem, tier `T-OPEN` with its §33.2 basis, depositor fields excluded, the
/// kept fields, the CIDs, the retrieval date and a workspace-relative raw path with its digests, and holds no
/// absolute local path.
fn check_sidecar(text: Option<&str>) -> Result<Tier, String> {
    let text = text.ok_or("tier sidecar tests/fixtures/pubchem_nih_smoke.tier.toml is missing")?;
    for forbidden in ["/Users/", "/Volumes/", "/home/", "C:\\"] {
        if text.contains(forbidden) {
            return Err(format!(
                "the sidecar holds an absolute local path ({forbidden})"
            ));
        }
    }
    let fields = sidecar_fields(text);
    let string = |key: &str| {
        fields
            .get(key)
            .and_then(|raw| string_value(raw))
            .ok_or(format!("the sidecar has no string field {key}"))
    };
    let expect = |key: &str, want: &str| {
        let found = string(key)?;
        if found == want {
            Ok(())
        } else {
            Err(format!("sidecar {key} is {found:?}, not {want:?}"))
        }
    };
    expect("source", "PubChem")?;
    expect("tier", "T-OPEN")?;
    expect("depositor_fields", "excluded")?;
    if !string("tier_basis")?.contains("§33.2") {
        return Err("sidecar tier_basis does not cite §33.2".to_owned());
    }
    let retrieved = string("retrieved")?;
    let stamp = retrieved.as_bytes();
    if stamp.len() != 20 || stamp[10] != b'T' || stamp[19] != b'Z' {
        return Err(format!(
            "sidecar retrieved {retrieved:?} is not an RFC 3339 UTC time"
        ));
    }
    let raw_path = string("raw_path")?;
    if !raw_path.starts_with("cache/raw/") {
        return Err(format!(
            "sidecar raw_path {raw_path:?} is not under cache/raw/"
        ));
    }
    if !is_lower_hex(&string("raw_md5")?, 32) || !is_lower_hex(&string("raw_blake3")?, 64) {
        return Err("sidecar raw_md5 or raw_blake3 is not a lowercase hex digest".to_owned());
    }
    let fields_kept = fields
        .get("fields_kept")
        .and_then(|raw| array_items(raw))
        .filter(|kept| !kept.is_empty())
        .ok_or("the sidecar has no fields_kept list")?;
    let cids = fields
        .get("cids")
        .and_then(|raw| array_items(raw))
        .ok_or("the sidecar has no cids list")?
        .iter()
        .map(|cid| {
            cid.parse::<u64>()
                .map_err(|_| format!("sidecar CID {cid:?} is not a number"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Tier { fields_kept, cids })
}

// ---------------------------------------------------------------------------------------------------------------
// The fixture and its field check.

#[derive(Clone, Debug)]
struct Record {
    cid: u64,
    smiles: String,
    line: String,
}

/// The fixture's header is exactly the sidecar's kept list, every row has exactly those fields, the CID is a number
/// and the SMILES is not empty. Any other column (a depositor field, the title) fails.
fn check_fields(fixture: &str, kept: &[String]) -> Result<Vec<Record>, String> {
    if fixture.contains('\r') {
        return Err("the fixture has a carriage return".to_owned());
    }
    let mut lines = fixture.lines();
    let header: Vec<&str> = lines
        .next()
        .ok_or("the fixture is empty")?
        .split('\t')
        .collect();
    if header != kept {
        return Err(format!(
            "fixture header {header:?} is not the sidecar's fields_kept {kept:?}"
        ));
    }
    let column = |name: &str| {
        header
            .iter()
            .position(|h| *h == name)
            .ok_or(format!("the kept fields have no {name} column"))
    };
    let (cid_at, smiles_at) = (column("CID")?, column("SMILES")?);
    let mut records = Vec::new();
    for (row, line) in lines.enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != header.len() {
            return Err(format!(
                "fixture row {row} has {} fields; the header has {}",
                fields.len(),
                header.len()
            ));
        }
        let cid = fields[cid_at].parse::<u64>().map_err(|_| {
            format!(
                "fixture row {row}: CID {:?} is not a number",
                fields[cid_at]
            )
        })?;
        if fields[smiles_at].is_empty() {
            return Err(format!("fixture row {row} (CID {cid}) has no SMILES"));
        }
        records.push(Record {
            cid,
            smiles: fields[smiles_at].to_owned(),
            line: line.to_owned(),
        });
    }
    Ok(records)
}

// ---------------------------------------------------------------------------------------------------------------
// Outcomes.

#[derive(Clone, Debug)]
enum Outcome {
    Parsed(MoleculeId),
    Refused { code: String, reason: String },
    Panicked(String),
}

impl Outcome {
    fn verdict(&self) -> &'static str {
        match self {
            Outcome::Parsed(_) => "Parsed",
            Outcome::Refused { .. } => "Refused",
            Outcome::Panicked(_) => "Panicked",
        }
    }

    fn same(&self, other: &Outcome) -> bool {
        match (self, other) {
            (Outcome::Parsed(a), Outcome::Parsed(b)) => a == b,
            (Outcome::Refused { code: a, .. }, Outcome::Refused { code: b, .. }) => a == b,
            _ => false,
        }
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outcome::Parsed(id) => write!(f, "Parsed {id}"),
            Outcome::Refused { code, .. } => write!(f, "Refused {code}"),
            Outcome::Panicked(message) => write!(f, "Panicked {message}"),
        }
    }
}

/// The reader's outcome on one SMILES: `read_smiles` then `MoleculeId`, a panic caught and reported.
fn read_outcome(smiles: &str) -> Outcome {
    match catch_unwind(AssertUnwindSafe(|| {
        read_smiles(smiles).and_then(|m| m.id())
    })) {
        Ok(Ok(id)) => Outcome::Parsed(id),
        Ok(Err(refusal)) => Outcome::Refused {
            code: refusal.code.as_str().to_owned(),
            reason: refusal.to_string(),
        },
        Err(payload) => Outcome::Panicked(
            payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_default(),
        ),
    }
}

/// The committed outcomes: `CID<TAB>Parsed<TAB><MoleculeId>` or `CID<TAB>Refused<TAB><code>`.
fn expected_outcomes(text: &str) -> Result<BTreeMap<u64, Outcome>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("CID\toutcome\tvalue") {
        return Err("the expected-outcome file's header is not CID, outcome, value".to_owned());
    }
    let mut out = BTreeMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let [cid, outcome, value] = fields.as_slice() else {
            return Err(format!(
                "expected-outcome row {line:?} does not have three fields"
            ));
        };
        let cid = cid
            .parse::<u64>()
            .map_err(|_| format!("expected-outcome CID {cid:?} is not a number"))?;
        let outcome = match *outcome {
            "Parsed" => Outcome::Parsed(
                value
                    .parse::<MoleculeId>()
                    .map_err(|e| format!("CID {cid}: {value:?} is not a MoleculeId: {e}"))?,
            ),
            "Refused" if IoCode::ALL.iter().any(|code| code.as_str() == *value) => {
                Outcome::Refused {
                    code: (*value).to_owned(),
                    reason: String::new(),
                }
            }
            other => {
                return Err(format!(
                    "CID {cid}: {other} {value} is neither Parsed with an id nor Refused with a registered code"
                ));
            }
        };
        if out.insert(cid, outcome).is_some() {
            return Err(format!("CID {cid} has two expected outcomes"));
        }
    }
    Ok(out)
}

/// Every record whose outcome differs from its committed one, by CID with its SMILES, plus committed outcomes with no
/// record. A panic is always a mismatch.
fn mismatches(
    records: &[Record],
    actual: &[Outcome],
    expected: &BTreeMap<u64, Outcome>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (record, outcome) in records.iter().zip(actual) {
        match expected.get(&record.cid) {
            None => out.push(format!(
                "CID {} {}: no committed outcome; the reader gives {outcome}",
                record.cid, record.smiles
            )),
            Some(want) if !want.same(outcome) => out.push(format!(
                "CID {} {}: expected {want}, the reader gives {outcome}",
                record.cid, record.smiles
            )),
            Some(_) => {}
        }
    }
    for cid in expected.keys() {
        if !records.iter().any(|r| r.cid == *cid) {
            out.push(format!(
                "CID {cid} has a committed outcome and no fixture record"
            ));
        }
    }
    out
}

fn honest_records() -> (Tier, Vec<Record>) {
    let tier = check_sidecar(sidecar().as_deref()).unwrap_or_else(|e| panic!("{e}"));
    let records = check_fields(&fixture(), &tier.fields_kept).unwrap_or_else(|e| panic!("{e}"));
    (tier, records)
}

// ---------------------------------------------------------------------------------------------------------------
// Tests.

#[test]
fn pubchem_records_parse_or_refuse_as_committed() {
    assert!(
        !ROW4_STAGES.contains(&STAGE),
        "the smoke stage must stay outside row 4"
    );
    let (_, records) = honest_records();
    let fixture = fixture();
    let expected = expected_outcomes(&expected_text()).unwrap_or_else(|e| panic!("{e}"));
    let mut log = Log::new("bd039_04_pubchem_nih_smoke.jsonl", BEAD);
    let mut actual = Vec::new();
    let mut by_verdict: BTreeMap<String, usize> = BTreeMap::new();
    for record in &records {
        let started = Instant::now();
        let outcome = read_outcome(&record.smiles);
        let want = expected.get(&record.cid);
        let pass = want.is_some_and(|w| w.same(&outcome));
        let mut extra = vec![
            ("cid".to_owned(), record.cid.to_string()),
            ("verdict".to_owned(), json_str(outcome.verdict())),
            (
                "expected".to_owned(),
                json_str(&want.map_or("none".to_owned(), ToString::to_string)),
            ),
        ];
        let refusal = match &outcome {
            Outcome::Parsed(id) => {
                extra.push(("molecule_id".to_owned(), json_str(&id.to_string())));
                None
            }
            Outcome::Refused { code, reason } => {
                extra.push(("reason".to_owned(), json_str(reason)));
                Some(code.as_str())
            }
            Outcome::Panicked(message) => {
                extra.push(("panic".to_owned(), json_str(message)));
                None
            }
        };
        let inputs: Vec<(String, Input)> = vec![
            ("fixture".to_owned(), input_digest(&fixture)),
            ("record".to_owned(), input_digest(&record.line)),
        ];
        log.record(
            STAGE,
            inputs,
            extra,
            if pass { "PASS" } else { "FAIL" },
            refusal,
            started,
        );
        let key = match &outcome {
            Outcome::Refused { code, .. } => format!("Refused {code}"),
            other => other.verdict().to_owned(),
        };
        *by_verdict.entry(key).or_default() += 1;
        actual.push(outcome);
    }
    log.emit();
    println!("SMOKE {} records: {by_verdict:?}", records.len());
    let found = mismatches(&records, &actual, &expected);
    assert!(
        found.is_empty(),
        "PubChem smoke records outside their committed outcomes (a reader change to review):\n{}",
        found.join("\n")
    );
}

#[test]
fn planted_outcome_drift_is_caught_and_names_the_cid() {
    let (_, records) = honest_records();
    let actual: Vec<Outcome> = records.iter().map(|r| read_outcome(&r.smiles)).collect();
    let honest = expected_outcomes(&expected_text()).unwrap();
    assert!(mismatches(&records, &actual, &honest).is_empty());
    let started = Instant::now();
    let mut log = Log::new("bd039_04_planted_drift.jsonl", BEAD);
    // Planted 1: the first record's committed outcome is swapped for the other verdict.
    let first = &records[0];
    let mut drifted = honest.clone();
    let swapped = match &honest[&first.cid] {
        Outcome::Parsed(_) => Outcome::Refused {
            code: IoCode::SmilesSyntax.as_str().to_owned(),
            reason: String::new(),
        },
        _ => match read_outcome("C") {
            Outcome::Parsed(id) => Outcome::Parsed(id),
            other => panic!("methane must parse: {other}"),
        },
    };
    drifted.insert(first.cid, swapped);
    let found = mismatches(&records, &actual, &drifted);
    let caught = found.len() == 1
        && found[0].contains(&first.cid.to_string())
        && found[0].contains(&first.smiles);
    log.fixture(
        &format!("{STAGE}/planted-drift"),
        &found.join("\n"),
        caught,
        None,
        started,
    );
    assert!(caught, "{found:?}");
    // Planted 2: a record with no committed outcome.
    let mut missing = honest.clone();
    missing.remove(&records[1].cid);
    let found = mismatches(&records, &actual, &missing);
    let caught = found.len() == 1 && found[0].contains("no committed outcome");
    log.fixture(
        &format!("{STAGE}/planted-missing"),
        &found.join("\n"),
        caught,
        None,
        started,
    );
    assert!(caught, "{found:?}");
    log.emit();
}

#[test]
fn the_fixture_holds_only_the_kept_fields() {
    let started = Instant::now();
    let (tier, records) = honest_records();
    let mut log = Log::new("bd039_04_fields.jsonl", BEAD);
    assert_eq!(
        tier.fields_kept, DEFAULT_KEPT,
        "the kept fields are CID and SMILES (Q-8)"
    );
    assert_eq!(records.len(), 20);
    let cids: Vec<u64> = records.iter().map(|r| r.cid).collect();
    assert_eq!(
        cids, tier.cids,
        "the fixture's CIDs are the sidecar's, in order"
    );
    log.fixture(&format!("{STAGE}/fields"), &fixture(), true, None, started);
    // Planted: the title column the operator retrieved, and a depositor field on one row.
    let with_title = fixture().replacen("CID\tSMILES", "CID\tTitle\tSMILES", 1);
    let title = check_fields(&with_title, &tier.fields_kept);
    let mut lines: Vec<String> = fixture().lines().map(str::to_owned).collect();
    lines[3].push_str("\tdepositor-supplied");
    let depositor = check_fields(&(lines.join("\n") + "\n"), &tier.fields_kept);
    let caught = title.as_ref().is_err_and(|e| e.contains("header"))
        && depositor
            .as_ref()
            .is_err_and(|e| e.contains("row 2 has 3 fields"));
    log.fixture(
        &format!("{STAGE}/fields-planted"),
        &with_title,
        caught,
        None,
        started,
    );
    log.emit();
    assert!(caught, "{title:?} {depositor:?}");
}

#[test]
fn the_tier_sidecar_names_t_open_its_basis_and_depositor_fields_excluded() {
    let started = Instant::now();
    let text = sidecar().expect("tests/fixtures/pubchem_nih_smoke.tier.toml");
    let mut log = Log::new("bd039_04_tier.jsonl", BEAD);
    check_sidecar(Some(&text)).unwrap_or_else(|e| panic!("{e}"));
    log.fixture(&format!("{STAGE}/tier"), &text, true, None, started);
    // Planted: the sidecar missing, another tier, the depositor line gone, an absolute path.
    let planted: [(&str, Option<String>, &str); 4] = [
        ("missing", None, "missing"),
        (
            "quarantine",
            Some(text.replacen("tier = \"T-OPEN\"", "tier = \"T-QUARANTINE\"", 1)),
            "tier",
        ),
        (
            "depositor",
            Some(
                text.lines()
                    .filter(|l| !l.starts_with("depositor_fields"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            "depositor_fields",
        ),
        (
            "absolute-path",
            Some(text.replacen("raw_path = \"", "raw_path = \"/home/operator/", 1)),
            "absolute",
        ),
    ];
    for (name, variant, word) in planted {
        let result = check_sidecar(variant.as_deref());
        let caught = result.as_ref().is_err_and(|e| e.contains(word));
        log.fixture(
            &format!("{STAGE}/tier-planted-{name}"),
            variant.as_deref().unwrap_or(""),
            caught,
            None,
            started,
        );
        assert!(caught, "planted {name}: {result:?}");
    }
    log.emit();
}

#[test]
fn parsed_records_keep_their_molecule_id_through_the_plain_writer() {
    let started = Instant::now();
    let (_, records) = honest_records();
    let mut log = Log::new("bd039_04_round_trip.jsonl", BEAD);
    let mut failures = Vec::new();
    let mut checked = 0;
    for record in &records {
        let Ok(molecule) = read_smiles(&record.smiles) else {
            continue;
        };
        let Ok(id) = molecule.id() else { continue };
        checked += 1;
        let result = write_smiles(&molecule, AromaticForm::Perceived)
            .map_err(|e| format!("writer: {e}"))
            .and_then(|out| {
                let back =
                    read_smiles(&out.text).map_err(|r| format!("{:?} refused: {r}", out.text))?;
                let back_id = back.id().map_err(|r| r.to_string())?;
                if back_id == id {
                    Ok(())
                } else {
                    Err(format!("{:?}: id {id} became {back_id}", out.text))
                }
            });
        if let Err(e) = result {
            failures.push(format!("CID {} {}: {e}", record.cid, record.smiles));
        }
    }
    log.fixture(
        &format!("{STAGE}/round-trip"),
        &fixture(),
        failures.is_empty() && checked > 0,
        None,
        started,
    );
    log.emit();
    println!(
        "SMOKE round trip: {checked} parsed records checked, {} failures",
        failures.len()
    );
    assert!(checked > 0, "no parsed record to round-trip");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
