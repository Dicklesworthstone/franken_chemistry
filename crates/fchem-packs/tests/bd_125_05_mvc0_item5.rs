//! `BD-125.05`: MVC-0 item 5 (crosslinked PU series, OPEN-DATA-11) derived strictly from
//! `BD-073`'s `G-DATA-17.toml` and `G-DATA-17_BRANCH_INPUT.toml` (never reading `BD-123`).
//!
//! Because `G-DATA-17` and `G-DATA-17_BRANCH_INPUT` report `series_meeting_target = 0` (out of 7
//! candidates; best candidate has 5 members against the 8-member DSC+DMA target), item 5 records
//! honest absence with the `OPEN-DATA-11` default `"no network value claim"` and zero fabricated
//! rows in `MvcManifest`.

mod support;

use fchem_packs::manifest::MvcManifest;
use std::time::Instant;
use support::{Line, b3, emit, json_str, workspace};

fn extract_str<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(key) {
            let rest = rest.trim_start();
            if let Some(val) = rest.strip_prefix('=') {
                let val = val.trim();
                if let Some(inner) = val.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                    return Some(inner);
                }
            }
        }
    }
    None
}

fn verify_item5_record(
    record_text: &str,
    g17_text: &str,
    g17_b3: &str,
    branch_text: &str,
    branch_b3: &str,
    report_b3: &str,
    manifest: &MvcManifest,
) -> Result<(), String> {
    if extract_str(record_text, "schema") != Some("fchem.mvc0-item5-record.v1") {
        return Err("unexpected schema".to_owned());
    }
    if extract_str(record_text, "bead") != Some("BD-125.05") {
        return Err("unexpected bead".to_owned());
    }
    if !record_text.contains("bd_123_branch_record_read = false") {
        return Err("BD-125.05 must never read BD-123's branch record".to_owned());
    }
    if record_text.contains("BD-123_") || record_text.contains("docs/delivery/BD-123") {
        return Err("BD-125.05 must not cite BD-123 branch artefacts".to_owned());
    }
    // Check cited BD-073 source digests match the committed tree.
    for (label, expected) in [
        ("G-DATA-17.toml", g17_b3),
        ("G-DATA-17_BRANCH_INPUT.toml", branch_b3),
        ("BD-014_CROSSLINKED_PU_SERIES.md", report_b3),
    ] {
        if !record_text.contains(expected) {
            return Err(format!("missing or mismatched BLAKE3 for {label}: expected {expected}"));
        }
    }
    let g17_zero = g17_text.contains("series_meeting_target = 0");
    let branch_zero = branch_text.contains("series_meeting_target = 0");
    if !(g17_zero && branch_zero) {
        return Err("BD-073 inputs disagree on PU series_meeting_target = 0".to_owned());
    }
    if !record_text.contains("present = false")
        || extract_str(record_text, "status") != Some("absent")
    {
        return Err(
            "when G-DATA-17 reports series_meeting_target = 0, item 5 must record present = false and status = \"absent\""
                .to_owned(),
        );
    }
    if extract_str(record_text, "open_data_11_default") != Some("no network value claim") {
        return Err("missing OPEN-DATA-11 default \"no network value claim\"".to_owned());
    }
    let counted_n = manifest.counted().count();
    let incomplete_n = manifest.incomplete().count();
    if counted_n != 0 || incomplete_n != 0 {
        return Err(format!(
            "absent item 5 manifest must contain 0 rows, found {counted_n} counted / {incomplete_n} incomplete"
        ));
    }
    Ok(())
}

#[test]
fn bd_125_05_mvc0_item5_absence_matches_bd073_and_rejects_planted_defects() {
    let started = Instant::now();
    let ws = workspace();

    let rec_bytes =
        std::fs::read(ws.join("data/mvc0-manifest/item5_absence.toml")).expect("item5_absence.toml");
    let rec_text = std::str::from_utf8(&rec_bytes).expect("utf-8 record");
    let man_bytes =
        std::fs::read(ws.join("data/mvc0-manifest/item5.manifest.tsv")).expect("item5.manifest.tsv");
    let man_text = std::str::from_utf8(&man_bytes).expect("utf-8 manifest");
    let manifest = MvcManifest::decode(man_text).expect("decode empty MvcManifest");
    assert_eq!(manifest.encode(), man_text, "manifest must be in canonical form");

    let g17_bytes = std::fs::read(ws.join("docs/delivery/G-DATA-17.toml")).expect("G-DATA-17.toml");
    let g17_text = std::str::from_utf8(&g17_bytes).expect("utf-8");
    let g17_b3 = b3(&g17_bytes);

    let branch_bytes = std::fs::read(ws.join("docs/delivery/G-DATA-17_BRANCH_INPUT.toml"))
        .expect("G-DATA-17_BRANCH_INPUT.toml");
    let branch_text = std::str::from_utf8(&branch_bytes).expect("utf-8");
    let branch_b3 = b3(&branch_bytes);

    let report_bytes = std::fs::read(ws.join("docs/delivery/BD-014_CROSSLINKED_PU_SERIES.md"))
        .expect("BD-014 report");
    let report_b3 = b3(&report_bytes);

    // 1. Honest committed record MUST pass.
    verify_item5_record(
        rec_text,
        g17_text,
        &g17_b3,
        branch_text,
        &branch_b3,
        &report_b3,
        &manifest,
    )
    .expect("honest BD-125.05 absence record must pass");

    // 2. Planted defect: falsely claiming item 5 present despite series_meeting_target = 0 MUST fail.
    let fake_present = rec_text.replace("present = false", "present = true");
    assert!(
        verify_item5_record(
            &fake_present,
            g17_text,
            &g17_b3,
            branch_text,
            &branch_b3,
            &report_b3,
            &manifest,
        )
        .is_err(),
        "planted defect not detected (CGR-06): present=true with 0 target series passed"
    );

    // 3. Planted defect: citing BD-123 branch record MUST fail.
    let reads_bd123 = rec_text.replace(
        "bd_123_branch_record_read = false",
        "bd_123_branch_record_read = true",
    );
    assert!(
        verify_item5_record(
            &reads_bd123,
            g17_text,
            &g17_b3,
            branch_text,
            &branch_b3,
            &report_b3,
            &manifest,
        )
        .is_err(),
        "planted defect not detected (CGR-06): reading BD-123 passed"
    );

    // 4. Planted defect: tampering G-DATA-17 digest MUST fail.
    let tampered_g17 = rec_text.replace(&g17_b3, "b3:0000000000000000000000000000000000000000000000000000000000000000");
    assert!(
        verify_item5_record(
            &tampered_g17,
            g17_text,
            &g17_b3,
            branch_text,
            &branch_b3,
            &report_b3,
            &manifest,
        )
        .is_err(),
        "planted defect not detected (CGR-06): mismatched G-DATA-17 digest passed"
    );

    let line = Line::check("BD-125.05", "mvc0-item5", started)
        .input("g_data_17", g17_b3)
        .input("branch_input", branch_b3)
        .input("pu_report", report_b3)
        .input("item5_record", b3(&rec_bytes))
        .input("item5_manifest", b3(&man_bytes))
        .extra("item5_status", json_str("absent"))
        .extra("open_data_11_default", json_str("no network value claim"))
        .render();
    emit("bd125_05.jsonl", &[line]);
}
