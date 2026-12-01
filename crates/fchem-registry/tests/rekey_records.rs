//! BD-055.03: the five `rekey.v1` records for the §30.6 `seed-v1` Tg rows in `data/chemreg/rekey/`, with their
//! canonical axes and zero anchors.
//!
//! Green proves: the directory holds exactly five records, one per §30.6 row (matched on pack and claim id), each
//! named by its content address and valid against the key registry; every target is the legacy
//! `glass_transition_temperature`; `method_family` is unstated, dma, dsc, dsc, calorimetry; the added axes are exactly
//! §30.6's (row 1 `test_method_known [0,0]`; row 2 `dma_convention_known [0,0]` and no promotion to
//! `tg_dma_storage_onset`, OPEN-ID-05; rows 3–4 `heating_rate_known [0,0]`, `dsc_convention_known [0,0]` and the
//! original key as source label; row 5 those two plus `value_qualifier_approximate [1,1]` with caveat
//! `source_rounded`); `anchor_eligible = false` for all five; rows 1 and 2 carry both spellings
//! `glass_transition_temperature` and `glass-transition-temperature`; and a record with either spelling missing is
//! rejected. Planted: row 2 promoted to `tg_dma_storage_onset` fails the §30.6 record check (and nothing else), an
//! anchor on any of the five is rejected as an anchor on the legacy key, and a misnamed record file is rejected by
//! the loader. The expectations are typed here from §30.6, not read from the records.
//! Green does NOT prove: that each record's compiled content hash matches the pack as read (BD-055.04 and BD-055.06
//! check that in `fchem-packs`), nor that the rows 3–5 compiled spellings agree with their manifests (same).

mod support;

use fchem_registry::record::rekey::load_dir;
use fchem_registry::{Error, KeyRegistry, LEGACY_TG, LEGACY_TG_COMPILED, MethodFamily, Rekey};
use std::path::Path;
use std::time::Instant;
use support::{LogLine, b3, json_str};

const BEAD: &str = "BD-055.03";
const REV: &str = "dca8bbb841e4f1303660983800cd6b8f6343fa16";

type Axis = (&'static str, u8, u8, Option<&'static str>);

/// §30.6 typed from the plan: row, pack, claim id, source key, compiled key, family, added axes, source label.
#[allow(clippy::type_complexity)]
const PLAN_30_6: [(
    u8,
    &str,
    &str,
    &str,
    &str,
    MethodFamily,
    &[Axis],
    Option<&str>,
); 5] = [
    (
        1,
        "glass-borosilicate-duran-ntrs-19860021558",
        "glass-transition-temperature",
        "glass_transition_temperature",
        "glass-transition-temperature",
        MethodFamily::Unstated,
        &[("test_method_known", 0, 0, None)],
        None,
    ),
    (
        2,
        "henkel-loctite-ea9466-seven-day-film-2025",
        "glass-transition",
        "glass_transition_temperature",
        "glass-transition-temperature",
        MethodFamily::Dma,
        &[("dma_convention_known", 0, 0, None)],
        None,
    ),
    (
        3,
        "rosin-glass-transition-woodhouse-euphonics-9-6",
        "violin-rosin-glass-transition",
        "violin_rosin_glass_transition_temperature",
        "violin_rosin_glass_transition_temperature",
        MethodFamily::Dsc,
        &[
            ("dsc_convention_known", 0, 0, None),
            ("heating_rate_known", 0, 0, None),
        ],
        Some("violin_rosin_glass_transition_temperature"),
    ),
    (
        4,
        "rosin-glass-transition-woodhouse-euphonics-9-6",
        "bass-rosin-glass-transition",
        "double_bass_rosin_glass_transition_temperature",
        "double_bass_rosin_glass_transition_temperature",
        MethodFamily::Dsc,
        &[
            ("dsc_convention_known", 0, 0, None),
            ("heating_rate_known", 0, 0, None),
        ],
        Some("double_bass_rosin_glass_transition_temperature"),
    ),
    (
        5,
        "rosin-violin-glass-transition-woodhouse-galluzzo-2025",
        "glass-transition-temperature",
        "glass_transition_temperature_about",
        "glass_transition_temperature_about",
        MethodFamily::Calorimetry,
        &[
            ("dsc_convention_known", 0, 0, None),
            ("heating_rate_known", 0, 0, None),
            ("value_qualifier_approximate", 1, 1, Some("source_rounded")),
        ],
        Some("glass_transition_temperature_about"),
    ),
];

fn records_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/chemreg/rekey")
}

/// Every way `records` departs from §30.6 as typed in `PLAN_30_6` (empty when they are exactly its five records).
fn plan_disagreements(records: &[Rekey]) -> Vec<String> {
    let mut out = Vec::new();
    if records.len() != PLAN_30_6.len() {
        out.push(format!("{} records, not five", records.len()));
    }
    for (row, pack_id, claim_id, source, compiled, family, axes, label) in PLAN_30_6 {
        let matching: Vec<&Rekey> = records
            .iter()
            .filter(|r| r.pack().pack_id() == pack_id && r.claim_id() == claim_id)
            .collect();
        let [record] = matching[..] else {
            out.push(format!("row {row}: {} records", matching.len()));
            continue;
        };
        if record.target_key() != LEGACY_TG {
            out.push(format!("row {row}: target {}", record.target_key()));
        }
        if (record.source_key(), record.compiled_key()) != (source, compiled) {
            out.push(format!("row {row}: spellings"));
        }
        if record.method_family() != family {
            out.push(format!("row {row}: method_family"));
        }
        let got: Vec<(&str, u8, u8, Option<&str>)> = record
            .added_axes()
            .iter()
            .map(|a| (a.name(), a.bounds().0, a.bounds().1, a.caveat()))
            .collect();
        if got != axes {
            out.push(format!("row {row}: added axes"));
        }
        if record.source_label() != label {
            out.push(format!("row {row}: source label"));
        }
        if record.anchor_eligible() {
            out.push(format!("row {row}: anchor_eligible"));
        }
    }
    out
}

#[test]
fn rekey_records_unit_five_records_canonical_axes_both_spellings_zero_anchors() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let dir = records_dir();
    let records = load_dir(&dir).expect("data/chemreg/rekey loads");
    assert_eq!(records.len(), 5, "one record per §30.6 row");
    let mut lines = Vec::new();
    for (row, pack_id, claim_id, source, compiled, family, axes, label) in PLAN_30_6 {
        let matching: Vec<&Rekey> = records
            .iter()
            .filter(|r| r.pack().pack_id() == pack_id && r.claim_id() == claim_id)
            .collect();
        let [record] = matching[..] else {
            panic!(
                "row {row}: {} records for {pack_id}/{claim_id}",
                matching.len()
            );
        };
        let entry = record
            .validate(&keys)
            .unwrap_or_else(|e| panic!("row {row}: {e}"));
        assert_eq!(entry.name(), LEGACY_TG, "row {row}: target");
        assert_eq!(record.target_key(), LEGACY_TG, "row {row}: target");
        assert_ne!(
            record.target_key(),
            "tg_dma_storage_onset",
            "row {row}: OPEN-ID-05"
        );
        assert_eq!(record.pack().frankensim_rev(), REV, "row {row}: rev");
        assert_ne!(
            record.pack().compiled_content_hash(),
            &[0u8; 32],
            "row {row}: hash"
        );
        assert_eq!(record.source_key(), source, "row {row}: source spelling");
        assert_eq!(
            record.compiled_key(),
            compiled,
            "row {row}: compiled spelling"
        );
        assert_eq!(record.method_family(), family, "row {row}: method_family");
        let got: Vec<(&str, u8, u8, Option<&str>)> = record
            .added_axes()
            .iter()
            .map(|a| (a.name(), a.bounds().0, a.bounds().1, a.caveat()))
            .collect();
        assert_eq!(got, axes, "row {row}: added axes");
        assert_eq!(record.source_label(), label, "row {row}: source label");
        assert!(!record.anchor_eligible(), "row {row}: zero anchors");
        if row <= 2 {
            assert_eq!(
                (record.source_key(), record.compiled_key()),
                (LEGACY_TG, LEGACY_TG_COMPILED),
                "row {row}: both spellings (§30.4 rule 6)"
            );
        }
        // A record with either spelling missing is rejected.
        let text = record.to_text();
        for field in ["source_key", "compiled_key"] {
            let value = if field == "source_key" {
                source
            } else {
                compiled
            };
            let blanked = text.replace(&format!("{field}\t{value}\n"), &format!("{field}\t\n"));
            assert_ne!(blanked, text, "row {row}: {field} line present");
            assert!(
                Rekey::parse_text(&blanked).is_err(),
                "row {row}: a record without its {field} was accepted"
            );
            let dropped = text.replace(&format!("{field}\t{value}\n"), "");
            assert!(
                Rekey::parse_text(&dropped).is_err(),
                "row {row}: a record without the {field} line was accepted"
            );
        }
        let file = std::fs::read(dir.join(record.file_name())).expect("record file");
        lines.push(
            LogLine::check(BEAD, "rekey/records", started)
                .input("record", b3(&file))
                .input(
                    "pack",
                    format!(
                        "b3:{}",
                        fs_blake3::ContentHash(*record.pack().compiled_content_hash()).to_hex()
                    ),
                )
                .extra("row", row.to_string())
                .extra("pack_id", json_str(pack_id))
                .extra("claim_id", json_str(claim_id))
                .extra("address", json_str(&record.id().display()))
                .extra("method_family", json_str(family.as_str()))
                .extra("anchor_eligible", "false".to_owned())
                .render(),
        );
    }
    support::emit("bd055_03_records.jsonl", &lines);
}

#[test]
fn rekey_records_unit_planted_promotion_anchor_and_misnamed_file_are_caught() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let records = load_dir(&records_dir()).expect("loads");
    let row_2 = records
        .iter()
        .find(|r| r.claim_id() == "glass-transition")
        .expect("row 2");
    // Honest control for the §30.6 check: the committed records pass it.
    assert_eq!(plan_disagreements(&records), Vec::<String>::new());
    // Planted: row 2 promoted to tg_dma_storage_onset validates structurally (a DMA key for a DMA row), so the §30.6
    // record check is what catches it; the promotion also changes the address.
    let mut promoted = row_2.to_fields();
    promoted.target_key = "tg_dma_storage_onset".to_owned();
    let promoted = Rekey::new(promoted).expect("shape");
    assert!(promoted.validate(&keys).is_ok());
    assert_ne!(promoted.id(), row_2.id());
    let planted: Vec<Rekey> = records
        .iter()
        .map(|r| {
            if r.id() == row_2.id() {
                promoted.clone()
            } else {
                r.clone()
            }
        })
        .collect();
    assert_eq!(
        plan_disagreements(&planted),
        ["row 2: target tg_dma_storage_onset"],
        "the promoted row 2 passed the §30.6 record check"
    );
    // Planted: anchor_eligible = true on any of the five is rejected by validation (legacy key; INV-ID-06).
    for record in &records {
        let mut anchored = record.to_fields();
        anchored.anchor_eligible = true;
        match Rekey::new(anchored).expect("shape").validate(&keys) {
            Err(Error::Rejected { reason }) => assert!(
                reason.contains("anchor_eligible on the legacy key"),
                "{}: {reason}",
                record.claim_id()
            ),
            other => panic!("{}: an anchor was admitted: {other:?}", record.claim_id()),
        }
    }
    // A file whose name is not its record's address is rejected by the loader.
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "bd055-03-misnamed-{}-{}",
        std::process::id(),
        started.elapsed().as_nanos()
    ));
    std::fs::create_dir_all(&scratch).expect("scratch");
    let wrong = format!("{}.tsv", records[1].id().pack_safe());
    std::fs::write(scratch.join(&wrong), records[0].to_text()).expect("write");
    match load_dir(&scratch) {
        Err(Error::Rejected { reason }) => assert!(
            reason.contains(&wrong) && reason.contains("holds the record whose address is"),
            "{reason}"
        ),
        other => panic!("a misnamed record file loaded: {other:?}"),
    }
    let render = LogLine::check(BEAD, "rekey/records/planted", started)
        .input("record", b3(row_2.to_text().as_bytes()))
        .extra(
            "caught",
            "[\"promotion\",\"anchor\",\"misnamed-file\"]".to_owned(),
        )
        .render();
    support::emit("bd055_03_planted.jsonl", &[render]);
}
