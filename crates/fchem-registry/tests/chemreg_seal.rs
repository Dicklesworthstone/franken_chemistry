//! BD-056.04: the `data/chemreg` seal (`record::chemreg`, §32.4, §32.8).
//!
//! Green proves: the committed `data/chemreg/SEAL` agrees with the registry on disk, and its store seal is the one the
//! J-A-01 identity fixture pins; the seal is independent of the order files are listed in; a byte changed in any
//! registry file, a changed key-registry entry, or a new file each moves the seal and leaves the old `SEAL`
//! disagreeing. Planted, each refuses the scan or the check: a hidden entry, a symlink, a file in `rekey/` that is not
//! a content-addressed record, a record stored under another name, a missing registry, a missing `SEAL`.
//!
//! Green does NOT prove: that a record is scientifically right, or who wrote the bytes (an integrity digest, not a
//! signature).

mod support;

use fchem_registry::record::chemreg::{
    ChemregSeal, SEAL_FILE, chemreg_digest, key_registry_digest,
};
use fchem_registry::record::keys::TG_KEYS;
use fchem_registry::{KeyEntry, KeyRegistry, LEGACY_TG, LEGACY_TG_COMPILED};
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::{LogLine, b3, emit, json_str};

const BEAD: &str = "BD-056.04";
/// A planted layout: its stage name and the change it makes to a registry copy.
type Plant<'a> = (&'static str, &'a dyn Fn(&Path));
/// The store seal `data/journeys/j-a-01-touch/fixtures/identity.toml` pins for the five `rekey.v1` records.
const PINNED_STORE_SEAL: &str = "411365ac9bd422810e3ead7ecb7f377d60c2f228c74e558838b3eb9cd43ff341";

fn registry_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/chemreg")
}

fn scratch(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("chemreg-{name}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch");
    dir
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for e in std::fs::read_dir(from).expect("list") {
        let e = e.expect("entry");
        let target = to.join(e.file_name());
        if e.file_type().expect("type").is_dir() {
            copy_tree(&e.path(), &target);
        } else {
            std::fs::copy(e.path(), &target).expect("copy");
        }
    }
}

fn copy() -> PathBuf {
    let dir = scratch("copy").join("chemreg");
    copy_tree(&registry_dir(), &dir);
    dir
}

#[test]
fn committed_chemreg_seal_agrees_with_the_registry() {
    let started = Instant::now();
    let seal = ChemregSeal::scan(&registry_dir())
        .unwrap_or_else(|e| panic!("stage seal/chemreg/scan: {e}"));
    seal.check_seal_file().unwrap_or_else(|e| {
        panic!("stage seal/chemreg/check: expected the committed SEAL to agree, observed {e}")
    });
    assert_eq!(seal.records, 5, "the five rekey.v1 records");
    assert_eq!(
        seal.store.to_hex(),
        PINNED_STORE_SEAL,
        "the identity fixture's pinned store seal"
    );
    // Order-free: the digest over the file list in reverse order is the same.
    let mut reversed = seal.files.clone();
    reversed.reverse();
    assert_eq!(
        chemreg_digest(&seal.store, &seal.key_registry, &reversed),
        seal.digest
    );
    let bytes = std::fs::read(registry_dir().join(SEAL_FILE)).expect("SEAL");
    let line = LogLine::check(BEAD, "seal/chemreg/committed", started)
        .input("seal", b3(&bytes))
        .extra("seal_digest", json_str(&seal.seal_b3()))
        .extra("records", seal.records.to_string())
        .extra("files", seal.files.len().to_string())
        .render();
    emit("bd056_04_chemreg.jsonl", &[line]);
}

#[test]
fn chemreg_changes_move_the_seal_and_planted_layouts_refuse() {
    let started = Instant::now();
    let base = copy();
    let honest = ChemregSeal::scan(&base).expect("copy scans");
    assert_eq!(
        honest.digest,
        ChemregSeal::scan(&registry_dir()).expect("scan").digest
    );
    honest.write_seal_file().expect("seal the copy");
    let mut lines = Vec::new();
    let mut moved = |stage: &str, dir: &Path| {
        let after = ChemregSeal::scan(dir).unwrap_or_else(|e| panic!("stage {stage}: {e}"));
        assert_ne!(
            after.digest, honest.digest,
            "stage {stage}: the seal did not move"
        );
        assert!(
            after.check_seal_file().is_err(),
            "stage {stage}: the old SEAL agreed"
        );
        lines.push(
            LogLine::check(BEAD, format!("seal/chemreg/{stage}"), started)
                .input("seal", b3(after.seal_text().as_bytes()))
                .render(),
        );
    };
    // A byte in a registry file (not a record).
    let dir = copy();
    std::fs::copy(base.join(SEAL_FILE), dir.join(SEAL_FILE)).expect("old SEAL");
    let path = dir.join("asks.toml");
    let mut bytes = std::fs::read(&path).expect("asks.toml");
    bytes.push(b'\n');
    std::fs::write(&path, bytes).expect("edit");
    moved("registry-file-byte", &dir);
    // A new file.
    let dir = copy();
    std::fs::copy(base.join(SEAL_FILE), dir.join(SEAL_FILE)).expect("old SEAL");
    std::fs::write(dir.join("census.toml"), b"x = 1\n").expect("new file");
    moved("new-file", &dir);
    // A changed key-registry entry: the files are unchanged, the seal moves.
    let entries: Vec<KeyEntry> = TG_KEYS
        .iter()
        .map(|(name, method, convention, axes, anchor)| {
            let axes: Vec<&str> = if *name == "tg_tma" {
                axes[..axes.len() - 1].to_vec()
            } else {
                axes.to_vec()
            };
            KeyEntry::new(name, *method, convention, &axes, *anchor)
        })
        .collect();
    let keys = KeyRegistry::build(entries, &[(LEGACY_TG, LEGACY_TG_COMPILED)]).expect("registry");
    assert_ne!(key_registry_digest(&keys), honest.key_registry);
    let rekeyed = ChemregSeal::scan_with(&base, &keys).expect("scan with another key registry");
    assert_ne!(
        rekeyed.digest, honest.digest,
        "a key-registry change moves the seal"
    );
    assert!(rekeyed.check_seal_file().is_err());
    lines.push(
        LogLine::check(BEAD, "seal/chemreg/key-registry-change", started)
            .input("seal", b3(rekeyed.seal_text().as_bytes()))
            .render(),
    );
    // Planted layouts: each refuses the scan.
    let record = std::fs::read_dir(base.join("rekey"))
        .expect("rekey")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .next()
        .expect("a record");
    let planted: [Plant; 4] = [
        ("hidden-entry", &|d: &Path| {
            std::fs::write(d.join(".hidden"), b"x").expect("plant")
        }),
        ("symlink", &|d: &Path| {
            std::os::unix::fs::symlink(d.join("asks.toml"), d.join("link.toml")).expect("plant")
        }),
        ("stray-file-in-rekey", &|d: &Path| {
            std::fs::write(d.join("rekey/notes.txt"), b"x").expect("plant")
        }),
        ("record-under-another-name", &|d: &Path| {
            let from = d.join("rekey").join(&record);
            let to = d
                .join("rekey")
                .join(format!("fchem.rekey.{}.tsv", "0".repeat(64)));
            std::fs::rename(from, to).expect("plant")
        }),
    ];
    for (stage, plant) in planted {
        let dir = copy();
        plant(&dir);
        let refusal = ChemregSeal::scan(&dir).expect_err(stage);
        // The log names the copy relative to its root: no scratch or worker path enters a committed log.
        let refused = refusal
            .to_string()
            .replace(dir.to_str().expect("utf-8 scratch path"), "<registry copy>");
        lines.push(
            LogLine::check(BEAD, format!("seal/chemreg/planted/{stage}"), started)
                .input("planted", b3(stage.as_bytes()))
                .extra("refused", json_str(&refused))
                .render(),
        );
    }
    let missing = scratch("missing").join("chemreg");
    assert!(
        ChemregSeal::scan(&missing).is_err(),
        "a missing registry refuses"
    );
    let unsealed = copy();
    let _ = std::fs::metadata(unsealed.join(SEAL_FILE)).map(|_| {
        // The copy carries the committed SEAL; a registry without one refuses the check.
        std::fs::rename(unsealed.join(SEAL_FILE), unsealed.join("SEAL.moved"))
            .expect("move SEAL aside")
    });
    let scan = ChemregSeal::scan(&unsealed);
    assert!(
        scan.as_ref().map_or(true, |s| s.check_seal_file().is_err()),
        "a registry without its SEAL passed the check"
    );
    emit("bd056_04_chemreg_planted.jsonl", &lines);
}
