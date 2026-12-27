//! BD-052.03: T-QUARANTINE bytes stay under `quarantine/`, with a receipt; planted placements in chemdb and tracked
//! quarantine paths are caught.
//!
//! Green does NOT prove: that the live repository holds no quarantined bytes (that is the `git ls-files quarantine/
//! evidence/ cache/` count run beside the suite and cited in the bead comment), or that the receipts are complete for
//! packs that do not exist yet (no T-QUARANTINE pack is held at M0).

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::place;
use fchem_packs::licence::LicenseTier;
use fchem_packs::quarantine::{
    QuarantineStore, RECEIPT_FILE, check_destination, check_tracked, missing_ignores,
};
use fchem_packs::seal::{Partition, SealedCorpus};
use std::path::Path;
use std::time::Instant;
use support::{Line, b3, b3_of, emit, scratch, simple_pack, tree, workspace};

const ID: &str = "fchem-srd-quarantined-fixture";

#[test]
fn quarantined_bytes_never_leave_quarantine() {
    let started = Instant::now();
    let ws = scratch("quarantine-admit");
    let pack = simple_pack(ID, "1000", LicenseTier::QuarantinedNoRedistribute);
    let receipt = QuarantineStore::new(&ws)
        .admit(&pack, &["receipt:derived-1".to_owned()])
        .expect("admit");
    // Every byte written is under quarantine/<id>/, and nothing else exists in the workspace.
    let written = tree(&ws);
    assert!(!written.is_empty());
    for path in written.keys() {
        assert!(
            path.starts_with(&format!("quarantine/{ID}/")),
            "{path} escaped quarantine/"
        );
    }
    // The pack's files are byte-identical copies, plus the receipt.
    for (name, bytes) in &pack.files {
        assert_eq!(
            written.get(&format!("quarantine/{ID}/{name}")),
            Some(bytes),
            "{name}"
        );
    }
    let receipt_text = receipt.encode();
    assert_eq!(
        written.get(&format!("quarantine/{ID}/{RECEIPT_FILE}")),
        Some(&receipt_text.clone().into_bytes())
    );
    // The receipt carries locator, digests and derived ids only: no pack byte appears in it.
    assert_eq!(receipt.locator, format!("quarantine/{ID}"));
    assert_eq!(receipt.files.len(), pack.files.len());
    assert_eq!(receipt.derived, vec!["receipt:derived-1".to_owned()]);
    let source = &pack.files["properties.tsv"];
    assert!(
        !receipt_text.contains(
            std::str::from_utf8(source)
                .expect("utf-8")
                .lines()
                .nth(1)
                .expect("row")
        )
    );
    // place() refuses a quarantined pack in any pack partition.
    let chemdb = ws.join("data/chemdb");
    let refusal = place(&pack, &chemdb).expect_err("quarantined pack into chemdb");
    assert_eq!(refusal.rule, Rule::QuarantinePlacement);
    assert!(!chemdb.join(ID).exists());
    // The store refuses a redistributable pack.
    let open = simple_pack(
        "fchem-open-fixture",
        "1000",
        LicenseTier::OpenRedistributable,
    );
    assert_eq!(
        QuarantineStore::new(&ws)
            .admit(&open, &[])
            .expect_err("open")
            .rule,
        Rule::QuarantinePlacement
    );
    let line = Line::check("BD-052.03", "quarantine/admit", started)
        .input("composite", b3_of(&receipt.composite_digest))
        .input("receipt", b3(receipt_text.as_bytes()))
        .render();
    emit("bd052_03_admit.jsonl", &[line]);
}

#[test]
fn planted_quarantined_pack_in_chemdb_is_refused() {
    let started = Instant::now();
    let ws = scratch("quarantine-planted");
    let chemdb = ws.join("data/chemdb");
    // Plant a T-QUARANTINE pack directory by writing its files directly (bypassing place()).
    let pack = simple_pack(ID, "1000", LicenseTier::QuarantinedNoRedistribute);
    std::fs::create_dir_all(chemdb.join(ID)).expect("mkdir");
    for (name, bytes) in &pack.files {
        std::fs::write(chemdb.join(ID).join(name), bytes).expect("write");
    }
    let refusal =
        SealedCorpus::scan(&chemdb, Partition::Root).expect_err("a quarantined pack in chemdb");
    assert_eq!(refusal.rule, Rule::QuarantinePlacement, "{refusal}");
    // Destination rule both ways.
    check_destination(
        LicenseTier::QuarantinedNoRedistribute,
        Path::new("quarantine/x"),
    )
    .expect("honest");
    for (tier, dest) in [
        (LicenseTier::QuarantinedNoRedistribute, "data/chemdb/x"),
        (LicenseTier::OpenRedistributable, "quarantine/x"),
    ] {
        assert_eq!(
            check_destination(tier, Path::new(dest))
                .expect_err(dest)
                .rule,
            Rule::QuarantinePlacement
        );
    }
    let line = Line::check("BD-052.03", "quarantine/planted-chemdb", started)
        .input("composite", b3(&pack.files["COMPOSITE"]))
        .refused(&refusal)
        .render();
    emit("bd052_03_planted_chemdb.jsonl", &[line]);
}

#[test]
fn staged_quarantine_file_is_caught() {
    let started = Instant::now();
    let planted = "README.md\nquarantine/fchem-srd-x/pack.bin\ncrates/fchem-runtime/evidence/ok.jsonl\ncache/upstream/r/p/pack.fsmatpk\nevidence/raw.csv\ndata/chemreg/licence-map.toml\n";
    assert_eq!(
        check_tracked(planted),
        vec![
            "quarantine/fchem-srd-x/pack.bin",
            "cache/upstream/r/p/pack.fsmatpk",
            "evidence/raw.csv"
        ]
    );
    assert!(
        check_tracked("README.md\ncrates/fchem-runtime/evidence/ok.jsonl\nquarantine.md\n")
            .is_empty()
    );
    // The committed .gitignore keeps all three out of git.
    let gitignore = std::fs::read_to_string(workspace().join(".gitignore")).expect(".gitignore");
    assert_eq!(missing_ignores(&gitignore), Vec::<&str>::new());
    assert_eq!(
        missing_ignores("/cache/\n/evidence/\n"),
        vec!["/quarantine/"]
    );
    let line = Line::check("BD-052.03", "quarantine/tracked-listing", started)
        .input("listing", b3(planted.as_bytes()))
        .input("gitignore", b3(gitignore.as_bytes()))
        .render();
    emit("bd052_03_tracked.jsonl", &[line]);
}

/// fc-bd-001-trkmo: destination checks cannot be bypassed via `..`, `./`, or absolute paths,
/// and `check_tracked` catches git C-quoted and `./`-prefixed paths under untracked dirs.
#[test]
fn destination_traversal_and_git_quoted_tracked_paths_are_refused() {
    for (tier, dest) in [
        (
            LicenseTier::QuarantinedNoRedistribute,
            "quarantine/../data/chemdb/evil",
        ),
        (LicenseTier::OpenRedistributable, "./quarantine/x"),
        (LicenseTier::OpenRedistributable, "data/../quarantine/x"),
        (LicenseTier::OpenRedistributable, "/quarantine/x"),
        (LicenseTier::QuarantinedNoRedistribute, "/quarantine/x"),
        (LicenseTier::QuarantinedNoRedistribute, ""),
        (LicenseTier::QuarantinedNoRedistribute, "."),
    ] {
        assert_eq!(
            check_destination(tier, Path::new(dest))
                .expect_err(dest)
                .rule,
            Rule::QuarantinePlacement,
            "{tier:?} {dest:?}"
        );
    }

    // Positive controls: normalized workspace-relative paths for both tiers still succeed.
    check_destination(
        LicenseTier::QuarantinedNoRedistribute,
        Path::new("./quarantine/fchem-srd-x"),
    )
    .expect("CurDir-prefixed quarantine destination");
    check_destination(
        LicenseTier::OpenRedistributable,
        Path::new("./data/chemdb/fchem-open-x"),
    )
    .expect("CurDir-prefixed chemdb destination");

    // Git C-quoted non-ASCII/special paths and ./-prefixed paths under untracked dirs are caught.
    let quoted_listing = concat!(
        "README.md\n",
        "\"quarantine/caf\\303\\251/pack.bin\"\n",
        "\"evidence/raw\\t1.csv\"\n",
        "./cache/upstream/r/p/pack.fsmatpk\n",
        "\"quarantine.md\"\n",
        "\"crates/fchem-runtime/evidence/caf\\303\\251.jsonl\"\n",
    );
    assert_eq!(
        check_tracked(quoted_listing),
        vec![
            "\"quarantine/caf\\303\\251/pack.bin\"",
            "\"evidence/raw\\t1.csv\"",
            "./cache/upstream/r/p/pack.fsmatpk",
        ]
    );
}
