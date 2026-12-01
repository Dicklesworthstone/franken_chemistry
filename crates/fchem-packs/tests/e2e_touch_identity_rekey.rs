//! BD-055.06: J0-touch (J-A-01) stage `identity`: the five re-keyed `seed-v1` Tg rows resolve under the corpus seal.
//!
//! Drives the bead-owned fixture `data/journeys/j-a-01-touch/fixtures/rekey.toml`. The four seed-v1 Tg packs are read
//! into `NormalizedPack::new` under OPEN-DATA-10 (`parity-unverified`; G-DATA-05 red). Upstream packs never enter
//! `data/chemdb` (INV-DATA-05), so the seal the rows resolve under is the `data/chemreg` store seal over the five
//! committed `rekey.v1` records, pinned in the fixture; each record binds its pack's compiled content hash, so a row
//! resolves only from the pack bytes its record was made from. Each row resolves through its sealed record and inverts
//! back to its `properties.tsv` bytes and claim id; one `Evaluated` line per row. Planted: the Duran `density` row has
//! no record and does not resolve, and a record set with one tampered record does not open under the pinned seal; both
//! are logged `Absent` with `refusal` null (§29.6 has no code for an unsealed row: catalogue gap, reported). A rerun
//! gives the same lines apart from `ts`, `run` and `elapsed_ms`.
//!
//! Green does NOT prove: FrankenSim parity of the compiled packs (OPEN-DATA-10), that `data/chemreg/SEAL` is committed
//! (BD-056 owns it; the seal here is pinned in the fixture), the BD-053 harness over the view (not run: a view is
//! not a pack), or the journey's later stages (BD-067).

mod rekey_oracle;
mod support;

use fchem_packs::Rule;
use fchem_packs::import::rekey::{RekeyedClaim, SealedRekeys, SourcePack};
use fchem_packs::import::{Parity, SEED_TG_PACKS};
use fchem_registry::record::rekey::load_dir;
use fchem_registry::{KeyRegistry, Rekey, StoreSeal};
use rekey_oracle::{ROWS, pack_file, records_dir, scan_row, seed_packs};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Line, b3, json_str, workspace};

const BEAD: &str = "BD-055.06";

type Table = BTreeMap<String, String>;

/// The fixture subset: top-level `key = "string"` lines, then `[[name]]` tables of the same; comments ignored.
fn parse(text: &str) -> (Table, BTreeMap<String, Vec<Table>>) {
    let mut top = Table::new();
    let mut tables: BTreeMap<String, Vec<Table>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(h) = line.strip_prefix("[[").and_then(|l| l.strip_suffix("]]")) {
            tables.entry(h.to_owned()).or_default().push(Table::new());
            current = Some(h.to_owned());
            continue;
        }
        let (key, value) = line
            .split_once(" = ")
            .unwrap_or_else(|| panic!("fixture line {line:?}"));
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value)
            .to_owned();
        let table = match &current {
            None => &mut top,
            Some(h) => tables.get_mut(h).and_then(|t| t.last_mut()).expect("table"),
        };
        assert!(
            table.insert(key.to_owned(), value).is_none(),
            "duplicate key {key}"
        );
    }
    (top, tables)
}

fn seal_from_hex(hex: &str) -> StoreSeal {
    let hex = hex.strip_prefix("b3:").expect("b3: prefix");
    let records = load_dir(&records_dir()).expect("records");
    // A StoreSeal is only made by sealing a store; compare through hex.
    let sealed = SealedRekeys::seal(records, &KeyRegistry::tg()).expect("seals");
    assert_eq!(
        sealed.store_seal().to_hex(),
        hex,
        "data/chemreg/rekey seals to b3:{}, the fixture pins b3:{hex}",
        sealed.store_seal().to_hex()
    );
    sealed.store_seal()
}

/// Strip the three fields a rerun may change.
fn stable(line: &str) -> String {
    let mut out = String::new();
    for field in line
        .trim_start_matches('{')
        .trim_end_matches('}')
        .split(",\"")
    {
        if field.starts_with("\"ts\":")
            || field.starts_with("ts\":")
            || field.starts_with("run\":")
            || field.starts_with("elapsed_ms\":")
        {
            continue;
        }
        out.push_str(field);
        out.push('|');
    }
    out
}

fn resolve_all(
    sealed: &SealedRekeys,
    packs: &[SourcePack],
    fixture: &str,
    rows: &[Table],
    started: Instant,
) -> Vec<String> {
    let seal_input = format!("b3:{}", sealed.store_seal().to_hex());
    let mut lines = Vec::new();
    for row in rows {
        let pack = packs
            .iter()
            .find(|p| p.reference().pack_id() == row["pack_id"])
            .unwrap_or_else(|| panic!("pack {} not read", row["pack_id"]));
        assert_eq!(pack.parity(), Parity::Unverified, "OPEN-DATA-10");
        let claim: RekeyedClaim = sealed.resolve(pack, &row["claim_id"]).unwrap_or_else(|e| {
            panic!(
                "pack {} claim {} does not resolve under {seal_input}: {e}",
                row["pack_id"], row["claim_id"]
            )
        });
        let (pre, back) = sealed
            .rekeyer()
            .inverse_row(&claim.image(), std::slice::from_ref(pack))
            .expect("inverts");
        let source = pack_file(&row["pack_id"], "properties.tsv");
        let want = scan_row(&source, &row["claim_id"]);
        if back.lines() != &want[..] || pre.claim_id != row["claim_id"] {
            panic!(
                "pack {} claim {}: inverse {:?} / {:?} differs from properties.tsv {:?}",
                row["pack_id"],
                row["claim_id"],
                pre.claim_id,
                back.lines()
                    .iter()
                    .map(|(n, l)| (n, String::from_utf8_lossy(l)))
                    .collect::<Vec<_>>(),
                want.iter()
                    .map(|(n, l)| (n, String::from_utf8_lossy(l)))
                    .collect::<Vec<_>>()
            );
        }
        assert_eq!(
            back.scalar_line().0.to_string(),
            row["line"],
            "{}/{}: line",
            row["pack_id"],
            row["claim_id"]
        );
        assert_eq!(claim.source_key(), row["source_key"]);
        assert_eq!(claim.record().file_name(), row["record"]);
        assert!(!claim.anchor_eligible());
        let record_bytes = std::fs::read(records_dir().join(&row["record"])).expect("record");
        lines.push(
            Line::journey(BEAD, "J-A-01", "identity", "Evaluated", started)
                .input("corpus_seal", seal_input.clone())
                .input("fixture", b3(fixture.as_bytes()))
                .input("manifest", b3(&pack_file(&row["pack_id"], "manifest.tsv")))
                .input("source", b3(&source))
                .input("record", b3(&record_bytes))
                .extra("row", row["row"].clone())
                .extra("pack_id", json_str(&row["pack_id"]))
                .extra("claim_id", json_str(&row["claim_id"]))
                .extra("target_key", json_str(claim.target_key()))
                .extra("method_family", json_str(claim.method_family().as_str()))
                .extra("parity", json_str("parity-unverified"))
                .extra("inverse", json_str("byte-identical"))
                .render(),
        );
    }
    lines
}

#[test]
fn the_five_rekeyed_rows_resolve_under_the_corpus_seal() {
    let started = Instant::now();
    let journey = workspace().join("data/journeys/j-a-01-touch");
    let fixture =
        std::fs::read_to_string(journey.join("fixtures/rekey.toml")).expect("bead-owned fixture");
    let (top, tables) = parse(&fixture);
    assert_eq!(top["schema_version"], "fchem.journey-rekey-fixture.v1");
    assert_eq!(top["journey_id"], "J-A-01");
    assert_eq!(top["stage"], "identity");
    assert_eq!(top["owner_crate"], "fchem-packs");
    let rows = &tables["row"];
    let planted = &tables["planted"];
    assert_eq!(rows.len(), 5, "the five §30.6 rows");
    // The fixture agrees with the §30.6 oracle row for row.
    for (row, oracle) in rows.iter().zip(&ROWS) {
        assert_eq!(row["row"], oracle.row.to_string());
        assert_eq!(row["pack_id"], oracle.pack_id);
        assert_eq!(row["claim_id"], oracle.claim_id);
        assert_eq!(row["source_key"], oracle.source_key);
        assert_eq!(row["line"], oracle.line.to_string());
    }
    let keys = KeyRegistry::tg();
    let seal = seal_from_hex(&top["store_seal"]);
    let packs = seed_packs();
    assert_eq!(packs.len(), SEED_TG_PACKS.len());
    let records = load_dir(&records_dir()).expect("records");
    let sealed =
        SealedRekeys::open(records.clone(), &keys, &seal).expect("opens under the pinned seal");
    let mut lines = resolve_all(&sealed, &packs, &fixture, rows, started);
    // Reproducible: a rerun from fresh reads gives the same lines apart from ts, run and elapsed_ms.
    let rerun = resolve_all(
        &SealedRekeys::open(load_dir(&records_dir()).expect("records"), &keys, &seal)
            .expect("opens"),
        &seed_packs(),
        &fixture,
        rows,
        started,
    );
    assert_eq!(
        lines.iter().map(|l| stable(l)).collect::<Vec<_>>(),
        rerun.iter().map(|l| stable(l)).collect::<Vec<_>>(),
        "rerun differs"
    );
    let seal_input = format!("b3:{}", seal.to_hex());
    for case in planted {
        let refusal = match case["case"].as_str() {
            "no-record" => {
                let pack = packs
                    .iter()
                    .find(|p| p.reference().pack_id() == case["pack_id"])
                    .expect("pack");
                assert!(pack.row(&case["claim_id"]).is_some(), "the row exists");
                sealed
                    .resolve(pack, &case["claim_id"])
                    .expect_err("a row with no sealed record resolved")
            }
            "tampered-record" => {
                let mut tampered: Vec<Rekey> = records.clone();
                let i = tampered
                    .iter()
                    .position(|r| {
                        r.claim_id() == case["claim_id"] && r.pack().pack_id() == case["pack_id"]
                    })
                    .expect("record");
                let mut fields = tampered[i].to_fields();
                fields.source_label = Some(case["source_label"].clone());
                tampered[i] = Rekey::new(fields).expect("shape");
                SealedRekeys::open(tampered, &keys, &seal)
                    .expect_err("a tampered record set opened under the pinned seal")
            }
            other => panic!("unknown planted case {other}"),
        };
        assert_eq!(
            refusal.rule,
            Rule::OutsideSeal,
            "{}: {refusal}",
            case["case"]
        );
        lines.push(
            Line::journey(BEAD, "J-A-01", "identity", "Absent", started)
                .input("corpus_seal", seal_input.clone())
                .input("fixture", b3(fixture.as_bytes()))
                .extra("planted", json_str(&case["case"]))
                .extra("pack_id", json_str(&case["pack_id"]))
                .extra("claim_id", json_str(&case["claim_id"]))
                .extra("uncatalogued_rule", json_str(refusal.rule.name()))
                .render(),
        );
    }
    assert_eq!(planted.len(), 2);
    support::emit("bd055_06_e2e.jsonl", &lines);
}
