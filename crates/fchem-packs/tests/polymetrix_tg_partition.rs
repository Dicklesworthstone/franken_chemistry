#![forbid(unsafe_code)]
//! BD-122.11: the lineage audit, seal and denominator checks on a SYNTHETIC partition with the shape of the PolyMetriX
//! Tg file (Zenodo 10.5281/zenodo.15210035): 7,239 + 128 == 7,367 rows under its six compilation labels.
//!
//! Every Tg value, polymer id, polymer class, method and condition here is invented, and the CSV is never read. A pass
//! shows that the machinery handles this size and refuses the planted faults. It says nothing about the dataset, and
//! BD-122.07's real audit cannot cite it.

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Instant;

use fchem_claim::refs::measurement::codec;
use fchem_packs::identity::{
    AuditFrame, AuditMember, EventFields, PhysicalMeasurementEvent, Reading, SourceF64, SourceWork,
    Specimen, Transcription, WorkType, audit,
};
use fchem_packs::licence::LicenseTier;
use fchem_packs::manifest::{MvcManifest, MvcRow, TargetClass, TypedRoot, UncertaintyStatus};
use fchem_packs::pack::PackId;
use fchem_packs::rights::Date;
use fchem_packs::seal::{Partition, SealedCorpus};
use fchem_registry::structure::PolymerSpecId;

use support::{Line, b3, b3_of, emit};

const TOTAL_ROWS: usize = 7_367;
const PARSED_ROWS: usize = 7_239;
const REFUSED_ROWS: usize = 128;
const REFUSAL_CODE_BIGSMILES: &str = "FCHEM-IO-BIGSMILES-DESC";
const REFUSALS_SCHEMA: &str = "fchem.partition-refusals.v1";
const REFUSALS_HEADER: &str = "row_index\tpsmiles_b3\trefusal_code\treason";

/// Exact parsed compilation-label distribution observed in Zenodo 15210035
/// (`LAMALAB_CURATED_Tg_structured_polymerclass.csv`, md5 `833ca70192089b0613b3292394b91c57`,
/// 7,367 total rows = 7,239 parsed + 128 multi-bond attachment refusals [GREA 126, Xie 1, Schrodinger 1]).
/// Each label is a secondary compilation with no row-level primary DOI/lab column.
const COMPILATION_LABELS: [(&str, usize); 6] = [
    ("GREA", 7_044),
    ("Qiu", 152),
    ("Xie", 20),
    ("Schrodinger", 14),
    ("Nguyen", 7),
    ("Uchicago", 2),
];

/// Representative polymer-class regimes (22 classes in Zenodo 15210035).
const REGIMES: [&str; 6] = [
    "Polyimides",
    "Polyoxides",
    "Polyesters",
    "Polyacrylics",
    "Polyamides",
    "Other",
];

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Parse and verify the companion `refusals.tsv` denominator ledger.
fn parse_refusals_tsv(text: &str) -> Result<Vec<(usize, String, String, String)>, String> {
    let mut lines = text.lines();
    if lines.next() != Some(REFUSALS_SCHEMA) {
        return Err("refusals.tsv missing fchem.partition-refusals.v1 schema line".to_owned());
    }
    if lines.next() != Some(REFUSALS_HEADER) {
        return Err("refusals.tsv missing canonical header".to_owned());
    }
    let mut out = Vec::new();
    for (idx, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 4 || cols.iter().any(|c| c.trim().is_empty()) {
            return Err(format!("refusals.tsv line {}: malformed row", idx + 3));
        }
        let row_index: usize = cols[0]
            .parse()
            .map_err(|_| format!("refusals.tsv line {}: bad row_index", idx + 3))?;
        if !cols[1].starts_with("b3:") || cols[1].len() != 67 {
            return Err(format!("refusals.tsv line {}: bad psmiles_b3", idx + 3));
        }
        if !cols[2].starts_with("FCHEM-IO-") {
            return Err(format!("refusals.tsv line {}: untyped refusal code", idx + 3));
        }
        out.push((
            row_index,
            cols[1].to_owned(),
            cols[2].to_owned(),
            cols[3].to_owned(),
        ));
    }
    Ok(out)
}

/// Verify strict denominator closure (`manifest_rows + refusal_rows == expected_total`).
fn verify_denominator_integrity(
    manifest_text: &str,
    refusals_text: &str,
    expected_parsed: usize,
    expected_refused: usize,
    expected_total: usize,
) -> Result<(MvcManifest, usize), String> {
    let manifest =
        MvcManifest::decode(manifest_text).map_err(|e| format!("MvcManifest::decode: {e}"))?;
    let refusals = parse_refusals_tsv(refusals_text)?;
    let parsed = manifest.rows().len();
    let refused = refusals.len();
    if parsed != expected_parsed
        || refused != expected_refused
        || parsed + refused != expected_total
    {
        return Err(format!(
            "denominator mismatch: parsed={parsed} (expected {expected_parsed}), \
             refused={refused} (expected {expected_refused}), sum={} (expected {expected_total})",
            parsed + refused
        ));
    }
    Ok((manifest, refused))
}

struct BuiltPartition {
    root: PathBuf,
    chemdb: PathBuf,
    audit_dir: PathBuf,
    corpus: SealedCorpus,
}

/// Build a synthetic partition with `parsed_count` invented rows and `refused_count` invented refusals, under the
/// dataset's 6 secondary compilation labels with `unknown` upstream terms.
fn build_partition(
    tag: &str,
    parsed_count: usize,
    refused_count: usize,
    seed: u64,
    draw_size: usize,
) -> BuiltPartition {
    let root = support::scratch(tag);
    let chemdb = root.join("data/chemdb");
    let chemreg = root.join("data/chemreg");
    let audit_dir = root.join("audit");
    fs::create_dir_all(&chemreg).unwrap();
    fs::create_dir_all(&audit_dir).unwrap();

    fs::copy(
        support::workspace().join("data/chemreg/licence-map.toml"),
        chemreg.join("licence-map.toml"),
    )
    .unwrap();
    fchem_registry::ChemregSeal::scan(&chemreg)
        .unwrap()
        .write_seal_file()
        .unwrap();

    let pack_name = "fchem-tg-polymetrix-15210035";
    let pack = support::simple_pack(pack_name, "345", LicenseTier::OpenRedistributable);
    fchem_packs::emit::place(&pack, &chemdb).unwrap();
    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();
    let pack_id = PackId::parse(pack_name).unwrap();

    // Six honest secondary-compilation SourceWorks (zero fabricated primary DOIs) plus the
    // canonical Bicerano (B) and Van Krevelen (VK) reference-list anchors required by BD-122.02.
    let mut works: Vec<(String, SourceWork)> = Vec::new();
    let mut lineage = String::new();
    for (role, key) in [
        ("B", "handbook:bicerano-3e-ref-list"),
        ("VK", "handbook:van-krevelen-4e-ref-list"),
    ] {
        let hw = SourceWork::new(WorkType::Publication, key, vec![]).unwrap();
        lineage.push_str(&format!(
            "terms\t{}\tordinary\tcopyright-reference-index-only\t-\n",
            hw.id().display()
        ));
        lineage.push_str(&format!(
            "work\t{role}\t{}\n",
            hex_bytes(&codec::encode(&hw))
        ));
    }
    for (label, _) in COMPILATION_LABELS {
        let sw = SourceWork::new(
            WorkType::DatasetRelease,
            &format!("zenodo:15210035/meta.source={label}"),
            vec![],
        )
        .unwrap();
        // Honest unknown upstream terms + uncleared review (`-`) per SilverValley's lineage bound.
        lineage.push_str(&format!(
            "terms\t{}\tunknown\tCC-BY-4.0\t-\n",
            sw.id().display()
        ));
        lineage.push_str(&format!("work\tother\t{}\n", hex_bytes(&codec::encode(&sw))));
        works.push((label.to_owned(), sw));
    }

    // Build sorted claim rows (lexicographical order -> O(N) MvcManifest::push).
    let mut manifest = MvcManifest::new();
    let mut frame = format!("draw\t{seed}\t{draw_size}\n");
    for reg in REGIMES {
        frame.push_str(&format!("regime\t{reg}\n"));
    }

    // Assign each row to a compilation label matching Zenodo 15210035's distribution when
    // parsed_count == PARSED_ROWS, or round-robin for smaller synthetic tests.
    let mut source_slots: Vec<usize> = Vec::with_capacity(parsed_count);
    if parsed_count == PARSED_ROWS {
        for (src_idx, &(_, count)) in COMPILATION_LABELS.iter().enumerate() {
            for _ in 0..count {
                source_slots.push(src_idx);
            }
        }
    } else {
        for i in 0..parsed_count {
            source_slots.push(i % COMPILATION_LABELS.len());
        }
    }
    assert_eq!(source_slots.len(), parsed_count);

    let two_key_hex = "11".repeat(32);
    let pressure = Reading {
        value: SourceF64::new(101_325.0).unwrap(),
        unit: "Pa".to_owned(),
    };
    let mut conds = BTreeMap::new();
    conds.insert("pressure".to_owned(), pressure);

    for i in 0..parsed_count {
        let claim_id = format!("tg-{i:05}");
        let regime = REGIMES[i % REGIMES.len()];
        let (src_label, sw) = &works[source_slots[i]];
        let polymer_bytes = *fs_blake3::hash_bytes(
            format!("polymetrix-15210035/polymer-row-{i}").as_bytes(),
        )
        .as_bytes();
        let polymer = PolymerSpecId::from_full_bytes(polymer_bytes);

        let event = PhysicalMeasurementEvent::new(EventFields {
            specimen: Specimen::Label(format!("pmx-row-{i}")),
            property: "tg_compiled".to_owned(),
            method: "compiled_dsc".to_owned(),
            conditions: conds.clone(),
            history: None,
            replicate: 0,
            first_report: sw.id(),
        })
        .unwrap();

        let tx = Transcription {
            event: event.clone(),
            extraction: fchem_packs::identity::Extraction {
                publication: sw.id(),
                locator: format!("csv-row-{i}/{src_label}"),
                extractor: "bd122-10-curate".to_owned(),
                two_key_record: [0x11; 32],
                unit: "mK".to_owned(),
                digitization_radius: 100,
            },
            value: 300_000 + (i as i128 % 200_000),
            groups: fchem_packs::identity::Groupings {
                family: Some(regime.to_owned()),
                ..Default::default()
            },
        };
        let occ = tx.occurrence().unwrap();
        let event_disp = event.id().display();

        manifest
            .push(MvcRow {
                pack_id: pack_id.clone(),
                claim_id: claim_id.clone(),
                tier: LicenseTier::OpenRedistributable,
                typed_root: Some(TypedRoot::ReportedEvent {
                    event: event_disp.clone(),
                    occurrence: occ.display(),
                }),
                uncertainty: UncertaintyStatus::Unstated,
                event_id: Some(event_disp),
                target: TargetClass::SecondaryCompilation,
                seal_digest: corpus.digest,
            })
            .unwrap();

        frame.push_str(&format!(
            "member\t{pack_id}\t{claim_id}\t{}\t{regime}\n",
            polymer.display()
        ));

        lineage.push_str(&format!(
            "row\t{}\t{}\tcsv-row-{i}/{src_label}\tbd122-10-curate\t{two_key_hex}\tmK\t100\t{}\t{regime}\t-\t-\t-\t-\t-\t-\t-\t-\t-\n",
            hex_bytes(&codec::encode(&event)),
            sw.id().display(),
            tx.value
        ));
    }

    let mut refusals = format!("{REFUSALS_SCHEMA}\n{REFUSALS_HEADER}\n");
    for r in 0..refused_count {
        let psmiles_b3 = b3(format!("polymetrix-refused-psmiles-{r}").as_bytes());
        refusals.push_str(&format!(
            "{r}\t{psmiles_b3}\t{REFUSAL_CODE_BIGSMILES}\tattachment site bonded by = or #\n"
        ));
    }

    fs::write(audit_dir.join("manifest.tsv"), manifest.encode()).unwrap();
    fs::write(audit_dir.join("refusals.tsv"), refusals).unwrap();
    fs::write(audit_dir.join("frame.tsv"), frame).unwrap();
    fs::write(audit_dir.join("lineage.tsv"), lineage).unwrap();

    BuiltPartition {
        root,
        chemdb,
        audit_dir,
        corpus,
    }
}

#[test]
fn a_synthetic_partition_of_polymetrix_size_audits_to_a_measured_miss() {
    let start = Instant::now();
    let part = build_partition("pmx-tg-honest", PARSED_ROWS, REFUSED_ROWS, 20261219, 50);

    // 1. Verify exact 7,239 + 128 == 7,367 denominator accounting + MvcManifest::decode.
    let manifest_text = fs::read_to_string(part.audit_dir.join("manifest.tsv")).unwrap();
    let refusals_text = fs::read_to_string(part.audit_dir.join("refusals.tsv")).unwrap();
    let (manifest, refused_count) = verify_denominator_integrity(
        &manifest_text,
        &refusals_text,
        PARSED_ROWS,
        REFUSED_ROWS,
        TOTAL_ROWS,
    )
    .expect("7239 + 128 == 7367");
    assert_eq!(manifest.rows().len(), PARSED_ROWS);
    assert_eq!(refused_count, REFUSED_ROWS);
    assert!(
        manifest
            .rows()
            .iter()
            .all(|r| r.seal_digest == part.corpus.digest)
    );

    // 2. Verify deterministic blind draw reproducibility from fixed seed.
    let frame_text = fs::read_to_string(part.audit_dir.join("frame.tsv")).unwrap();
    let mut regimes = Vec::new();
    let mut members = Vec::new();
    for line in frame_text.lines() {
        match line.split('\t').collect::<Vec<_>>().as_slice() {
            ["regime", name] => regimes.push(*name),
            ["member", pack, claim, id, regime] => members.push(AuditMember {
                pack_id: PackId::parse(pack).unwrap(),
                claim_id: (*claim).into(),
                polymer: PolymerSpecId::from_display(id).unwrap(),
                regime: (*regime).into(),
            }),
            _ => {}
        }
    }
    let af1 = AuditFrame::new(&part.chemdb, &manifest, &regimes, &members).unwrap();
    let af2 = AuditFrame::new(&part.chemdb, &manifest, &regimes, &members).unwrap();
    let draw1 = af1.draw(20261219, 50).unwrap();
    let draw2 = af2.draw(20261219, 50).unwrap();
    assert_eq!(draw1.record, draw2.record, "fixed-seed blind draw must be deterministic");

    // 3. Verify `fchem-pack seal --root <partition>` (default verify mode) exits 0.
    let seal_out = Command::new(env!("CARGO_BIN_EXE_fchem-pack"))
        .args(["seal", "--root"])
        .arg(&part.root)
        .output()
        .unwrap();
    assert!(
        seal_out.status.success(),
        "fchem-pack seal verify failed: {}",
        String::from_utf8_lossy(&seal_out.stderr)
    );

    // 4. Run real `fchem-pack audit-lineage` CLI and confirm honest MEASURED-MISS + unresolved exposure.
    let audit_out = Command::new(env!("CARGO_BIN_EXE_fchem-pack"))
        .args(["audit-lineage", "--root"])
        .arg(&part.root)
        .args(["--date", "2026-12-19"])
        .arg(&part.audit_dir)
        .output()
        .unwrap();
    assert!(
        audit_out.status.success(),
        "fchem-pack audit-lineage failed: {}",
        String::from_utf8_lossy(&audit_out.stderr)
    );
    let audit_report = String::from_utf8(audit_out.stdout).unwrap();
    assert!(
        audit_report.contains("T-QUARANTINE")
            && audit_report.contains("CC-BY-compilation,unresolved"),
        "honest unknown upstream terms must hold dataset in T-QUARANTINE / unresolved: {audit_report}"
    );
    assert!(
        audit_report.contains("MEASURED-MISS\tCriterionNotMet\tInconclusive\tShelve"),
        "6 compilation labels < 14 clusters must record honest MEASURED-MISS: {audit_report}"
    );

    // Confirm persisted audit.tsv matches CLI stdout bit-for-bit AND audit::admit enforces the
    // quarantine firewall (refusing ER-E1 admission while upstream terms remain unresolved).
    let persisted = fs::read_to_string(part.audit_dir.join("audit.tsv")).unwrap();
    assert_eq!(persisted, audit_report);
    let date = Date::parse("2026-12-19").unwrap();
    let pin = Some(*fs_blake3::hash_bytes(audit_report.as_bytes()).as_bytes());
    let admit_err = audit::admit(&part.chemdb, &part.audit_dir, part.corpus.digest, pin, date)
        .expect_err("quarantined dataset with unknown upstream terms MUST be refused ER-E1 admission");
    assert!(
        admit_err.to_string().contains("quarantined"),
        "expected QuarantinePlacement refusal, got: {admit_err}"
    );

    // 5. Verify git-boundary check (`fchem-pack tracked`): rejects planted Zenodo leak,
    //    and live `git ls-files` (when .git exists) contains ZERO restricted/upstream payload bytes.
    let mut tracked_bad = Command::new(env!("CARGO_BIN_EXE_fchem-pack"))
        .arg("tracked")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    tracked_bad
        .stdin
        .take()
        .unwrap()
        .write_all(b"cache/raw/polymetrix-15210035/LAMALAB_CURATED_Tg_structured_polymerclass.csv\n")
        .unwrap();
    let bad_res = tracked_bad.wait_with_output().unwrap();
    assert!(
        !bad_res.status.success(),
        "fchem-pack tracked must refuse tracked cache/raw Zenodo bytes"
    );

    let ws = support::workspace();
    if ws.join(".git").exists() {
        let ls = Command::new("git")
            .args(["ls-files"])
            .current_dir(&ws)
            .output()
            .unwrap();
        assert!(ls.status.success());
        let listed = String::from_utf8_lossy(&ls.stdout);
        assert!(
            !listed.contains("LAMALAB_CURATED_Tg"),
            "raw Zenodo PolyMetriX CSV must never be tracked in git"
        );
        let mut tracked_live = Command::new(env!("CARGO_BIN_EXE_fchem-pack"))
            .arg("tracked")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        tracked_live
            .stdin
            .take()
            .unwrap()
            .write_all(&ls.stdout)
            .unwrap();
        let live_res = tracked_live.wait_with_output().unwrap();
        assert!(
            live_res.status.success(),
            "live git ls-files leaked out-of-git path: {}",
            String::from_utf8_lossy(&live_res.stdout)
        );
    }

    // 6. Emit §56.0 JSON-lines log validated by support::Line (checked against LOG_SCHEMA.md).
    let line = Line::check("BD-122.11", "polymetrix-tg-partition/synthetic", start)
        .input("seal", b3_of(&part.corpus.digest))
        .input("manifest", b3(manifest_text.as_bytes()))
        .input("refusals", b3(refusals_text.as_bytes()))
        .input("audit", b3(audit_report.as_bytes()))
        .extra("parsed_rows", PARSED_ROWS.to_string())
        .extra("refused_rows", REFUSED_ROWS.to_string())
        .extra("total_rows", TOTAL_ROWS.to_string())
        .render();
    emit("bd122_11_polymetrix_partition.jsonl", &[line]);
}

#[test]
fn planted_dropped_refusal_blank_lineage_and_tampered_seal_all_fail() {
    let start = Instant::now();
    // Use compact 30 + 6 = 36 fixture for rapid planted-fault injection arms.
    let part = build_partition("pmx-tg-planted", 30, 6, 99122, 10);
    let manifest_text = fs::read_to_string(part.audit_dir.join("manifest.tsv")).unwrap();
    let refusals_text = fs::read_to_string(part.audit_dir.join("refusals.tsv")).unwrap();

    // Planted 1a: Drop 1 refusal row from companion refusals.tsv -> denominator check FAILS.
    let mut dropped_ref_lines: Vec<&str> = refusals_text.lines().collect();
    dropped_ref_lines.pop();
    let dropped_ref = format!("{}\n", dropped_ref_lines.join("\n"));
    let err_ref = verify_denominator_integrity(&manifest_text, &dropped_ref, 30, 6, 36)
        .expect_err("dropping 1 refusal row MUST fail denominator integrity");
    assert!(err_ref.contains("denominator mismatch"), "{err_ref}");

    // Planted 1b: Drop 1 parsed row from manifest.tsv -> denominator check FAILS.
    let mut dropped_man_lines: Vec<&str> = manifest_text.lines().collect();
    dropped_man_lines.pop();
    let dropped_man = format!("{}\n", dropped_man_lines.join("\n"));
    let err_man = verify_denominator_integrity(&dropped_man, &refusals_text, 30, 6, 36)
        .expect_err("dropping 1 manifest row MUST fail denominator integrity");
    assert!(err_man.contains("denominator mismatch"), "{err_man}");

    // Planted 1c: Corrupt 1 manifest row -> MvcManifest::decode rejects cleanly.
    let malformed_man = manifest_text.replace("SecondaryCompilation", "InvalidTargetClass");
    assert!(
        MvcManifest::decode(&malformed_man).is_err(),
        "malformed manifest row must fail MvcManifest::decode"
    );

    // Planted 2: Blank out one lineage.tsv ancestry/terms field -> audit::run FAILS closed.
    let blank_dir = support::scratch("pmx-tg-planted-lineage");
    for f in ["manifest.tsv", "refusals.tsv", "frame.tsv", "lineage.tsv"] {
        fs::copy(part.audit_dir.join(f), blank_dir.join(f)).unwrap();
    }
    let lineage_text = fs::read_to_string(blank_dir.join("lineage.tsv")).unwrap();
    let bad_lineage = lineage_text.replacen("\tunknown\tCC-BY-4.0\t-", "\t\tCC-BY-4.0\t-", 1);
    assert_ne!(bad_lineage, lineage_text);
    fs::write(blank_dir.join("lineage.tsv"), bad_lineage).unwrap();
    let date = Date::parse("2026-12-19").unwrap();
    assert!(
        audit::run(&part.chemdb, &blank_dir, date).is_err(),
        "blanked lineage.tsv terms field must fail audit::run closed"
    );

    // Planted 3: Mutate 1 byte of the partition data/chemdb/SEAL -> SealedCorpus & fchem-pack seal FAIL.
    let seal_path = part.chemdb.join("SEAL");
    let mut seal_bytes = fs::read(&seal_path).unwrap();
    let last_hex = seal_bytes
        .iter()
        .rposition(|b| b.is_ascii_hexdigit())
        .expect("hex digest in SEAL");
    seal_bytes[last_hex] = if seal_bytes[last_hex] == b'0' {
        b'1'
    } else {
        b'0'
    };
    fs::write(&seal_path, &seal_bytes).unwrap();

    assert!(
        part.corpus.check_seal_file().is_err(),
        "1-byte tampered SEAL must fail SealedCorpus::check_seal_file"
    );
    let seal_cli = Command::new(env!("CARGO_BIN_EXE_fchem-pack"))
        .args(["seal", "--root"])
        .arg(&part.root)
        .output()
        .unwrap();
    assert!(
        !seal_cli.status.success(),
        "1-byte tampered SEAL must fail `fchem-pack seal` verify mode"
    );

    let line = Line::check("BD-122.11", "polymetrix-tg-partition/planted-arms", start)
        .input("seal_before_tamper", b3_of(&part.corpus.digest))
        .extra("planted_arms_caught", "5".to_owned())
        .render();
    emit("bd122_11_planted.jsonl", &[line]);
}
