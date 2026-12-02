//! The `data/chemreg` seal (plan §32.4, §32.8; BD-056.04).
//!
//! `data/chemreg` is the structure registry: content-addressed `fchem.structure.v1` records (at M0 the five
//! `rekey.v1` records under `rekey/`; molecules, repeat units, formulations, routes and ingredient cards join as their
//! beads land) and the registry files that govern them (licence map, source register, survey log, upstream asks, phase
//! vocabulary, the M0 corpus census). §32.4 gives it its own seal, owned by this crate and kept apart from the
//! `data/chemdb` `CorpusSeal` (`fchem-packs`).
//!
//! [`ChemregSeal`] is BLAKE3 (domain [`CHEMREG_SEAL_DOMAIN`]) over three things, in order:
//! - the [`RecordStore`] seal of every record: kind, full 32-byte id and BLAKE3 of the canonical encoding;
//! - the digest of the §8.2 key registry the records are validated against ([`key_registry_digest`]), so a change to
//!   a key's method, convention, mandatory axes or anchor role moves the seal even when no record file changes;
//! - every file under the registry except the root `SEAL`, as (relative path, BLAKE3 of its bytes), sorted by path.
//!   Record files are in this list too, so a byte change that still parses to the same record moves the seal.
//!
//! Records are read by their own readers before anything is sealed: a record file that does not parse, is not stored
//! under its content address ([`rekey::load_dir`]) or fails validation against the key registry refuses the scan. The
//! seal never covers a record its reader refuses.
//!
//! Fail closed: a missing registry directory, a symlink, an entry that is neither a file nor a directory, an
//! unreadable entry, a name that is not UTF-8, or a hidden entry refuses. The only names skipped are the macOS
//! metadata files the repository ignores everywhere (`.DS_Store`, `._*`), which are never committed. A missing or
//! stale `SEAL` file refuses [`ChemregSeal::check_seal_file`].
//!
//! What green does NOT prove: who wrote the bytes (the seal is an integrity digest, not a signature), or that a record
//! is scientifically right. Nothing here emits a number about a material, so nothing here carries a colour.

use super::keys::KeyRegistry;
use super::{RecordStore, StoreSeal, rekey};
use crate::refusal::{Error, Result};
use fchem_elements::codec::Encoder;
use fs_blake3::{hash_bytes, hash_domain};
use std::path::{Path, PathBuf};

/// The seal file at the registry root.
pub const SEAL_FILE: &str = "SEAL";
/// The seal file's schema line.
pub const SEAL_SCHEMA: &str = "fchem.chemreg-seal.v1";
/// Domain tag of the registry seal (§30.1 form).
pub const CHEMREG_SEAL_DOMAIN: &str = "org.franken-chemistry.chemreg-seal.v1";
/// Domain tag of the key-registry digest.
pub const KEY_REGISTRY_DOMAIN: &str = "org.franken-chemistry.key-registry.v1";
/// The registry directory relative to a workspace root.
pub const CHEMREG_DIR: &str = "data/chemreg";
/// Record directories and the record kind each holds. Every file in one is read by that kind's reader.
pub const RECORD_DIRS: [(&str, &str); 1] = [("rekey", "rekey")];

/// One sealed file: its path relative to the registry root (`/`-separated), the BLAKE3 of its bytes, and the record
/// kind when it is a record file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedFile {
    pub path: String,
    pub blake3: [u8; 32],
    pub record: Option<&'static str>,
}

/// A scanned, verified `data/chemreg` and its seal.
#[derive(Clone, Debug)]
pub struct ChemregSeal {
    pub root: PathBuf,
    pub files: Vec<SealedFile>,
    pub records: usize,
    pub store: StoreSeal,
    pub key_registry: [u8; 32],
    pub digest: [u8; 32],
}

fn hex(bytes: &[u8; 32]) -> String {
    fs_blake3::ContentHash(*bytes).to_hex()
}

fn refuse(why: String) -> Error {
    Error::rejected(format!("data/chemreg seal: {why}"))
}

/// The digest of a key registry: every entry in registry order as (name, method family, convention, mandatory axes in
/// declared order, anchor role).
pub fn key_registry_digest(keys: &KeyRegistry) -> [u8; 32] {
    let mut encoder = Encoder::new();
    encoder.field(&(keys.len() as u64));
    for entry in keys.entries() {
        encoder.str_field(entry.name());
        encoder.str_field(entry.method().as_str());
        encoder.str_field(entry.convention());
        encoder.field(&(entry.mandatory_axes().len() as u64));
        for axis in entry.mandatory_axes() {
            encoder.str_field(axis);
        }
        encoder.str_field(match entry.anchor() {
            super::keys::AnchorRole::AnchorKey => "anchor-key",
            super::keys::AnchorRole::MethodKey => "method-key",
            super::keys::AnchorRole::Never => "never",
        });
    }
    hash_domain(KEY_REGISTRY_DOMAIN, &encoder.finish()).0
}

/// The registry seal over the store seal, the key-registry digest and the sorted file list. Order-free over `files`.
pub fn chemreg_digest(
    store: &StoreSeal,
    key_registry: &[u8; 32],
    files: &[SealedFile],
) -> [u8; 32] {
    let mut sorted: Vec<&SealedFile> = files.iter().collect();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    let mut encoder = Encoder::new();
    encoder.raw(store.as_bytes());
    encoder.raw(key_registry);
    encoder.field(&(sorted.len() as u64));
    for file in sorted {
        encoder.str_field(&file.path);
        encoder.raw(&file.blake3);
        encoder.str_field(file.record.unwrap_or("-"));
    }
    hash_domain(CHEMREG_SEAL_DOMAIN, &encoder.finish()).0
}

/// macOS metadata the repository's `.gitignore` excludes everywhere; never committed, so never sealed.
fn ignored(name: &str) -> bool {
    name == ".DS_Store" || name.starts_with("._")
}

fn walk(root: &Path, rel: &str, out: &mut Vec<(String, PathBuf)>) -> Result<()> {
    let dir = if rel.is_empty() {
        root.to_path_buf()
    } else {
        root.join(rel)
    };
    let listing = std::fs::read_dir(&dir)
        .map_err(|e| refuse(format!("cannot list {}: {e}", dir.display())))?;
    let mut entries = Vec::new();
    for entry in listing {
        let entry = entry.map_err(|e| refuse(format!("cannot list {}: {e}", dir.display())))?;
        let name = entry.file_name().into_string().map_err(|n| {
            refuse(format!(
                "{} holds a name that is not UTF-8: {n:?}",
                dir.display()
            ))
        })?;
        entries.push((name, entry.path()));
    }
    entries.sort();
    for (name, path) in entries {
        if ignored(&name) {
            continue;
        }
        if rel.is_empty() && name == SEAL_FILE {
            continue;
        }
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if name.starts_with('.') {
            return Err(refuse(format!(
                "{child} is a hidden entry; the registry seals only what it can read"
            )));
        }
        let meta = std::fs::symlink_metadata(&path)
            .map_err(|e| refuse(format!("cannot stat {child}: {e}")))?;
        if meta.file_type().is_symlink() {
            return Err(refuse(format!(
                "{child} is a symlink; a sealed registry holds its own bytes"
            )));
        }
        if meta.is_dir() {
            walk(root, &child, out)?;
        } else if meta.is_file() {
            out.push((child, path));
        } else {
            return Err(refuse(format!("{child} is neither a file nor a directory")));
        }
    }
    Ok(())
}

impl ChemregSeal {
    /// Scan and verify the registry at `root` (`<workspace>/data/chemreg`), validating records against `keys`.
    pub fn scan_with(root: &Path, keys: &KeyRegistry) -> Result<Self> {
        let meta =
            std::fs::metadata(root).map_err(|e| refuse(format!("{}: {e}", root.display())))?;
        if !meta.is_dir() {
            return Err(refuse(format!("{} is not a directory", root.display())));
        }
        let mut found = Vec::new();
        walk(root, "", &mut found)?;
        let mut store = RecordStore::new();
        let mut record_files: Vec<(String, &'static str)> = Vec::new();
        for (dir, kind) in RECORD_DIRS {
            let path = root.join(dir);
            match std::fs::symlink_metadata(&path) {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(refuse(format!("cannot stat {dir}: {e}"))),
            }
            for record in rekey::load_dir(&path)? {
                record.validate(keys)?;
                store.insert(&record)?;
                record_files.push((format!("{dir}/{}", record.file_name()), kind));
            }
        }
        let mut files = Vec::with_capacity(found.len());
        for (rel, path) in found {
            let bytes =
                std::fs::read(&path).map_err(|e| refuse(format!("cannot read {rel}: {e}")))?;
            let record = record_files
                .iter()
                .find(|(p, _)| *p == rel)
                .map(|(_, kind)| *kind);
            let in_record_dir = RECORD_DIRS
                .iter()
                .any(|(dir, _)| rel.starts_with(&format!("{dir}/")));
            if in_record_dir && record.is_none() {
                return Err(refuse(format!(
                    "{rel} sits in a record directory but no record reader admitted it"
                )));
            }
            files.push(SealedFile {
                path: rel,
                blake3: hash_bytes(&bytes).0,
                record,
            });
        }
        let store_seal = store.seal();
        let key_registry = key_registry_digest(keys);
        let digest = chemreg_digest(&store_seal, &key_registry, &files);
        Ok(Self {
            root: root.to_path_buf(),
            records: store.len(),
            files,
            store: store_seal,
            key_registry,
            digest,
        })
    }

    /// [`ChemregSeal::scan_with`] against the §8.2 key registry ([`KeyRegistry::tg`]).
    pub fn scan(root: &Path) -> Result<Self> {
        Self::scan_with(root, &KeyRegistry::tg())
    }

    /// The `SEAL` file text.
    pub fn seal_text(&self) -> String {
        let mut out = format!(
            "{SEAL_SCHEMA}\nroot\t{CHEMREG_DIR}\nrecords\t{}\nstore_seal\tb3:{}\nkey_registry\tb3:{}\nfiles\t{}\n",
            self.records,
            self.store.to_hex(),
            hex(&self.key_registry),
            self.files.len()
        );
        for file in &self.files {
            out.push_str(&format!("file\t{}\tb3:{}", file.path, hex(&file.blake3)));
            if let Some(kind) = file.record {
                out.push_str(&format!("\t{kind}"));
            }
            out.push('\n');
        }
        out.push_str(&format!("seal\tb3:{}\n", hex(&self.digest)));
        out
    }

    /// `b3:<hex>` of the seal.
    pub fn seal_b3(&self) -> String {
        format!("b3:{}", hex(&self.digest))
    }

    /// Compare the registry's `SEAL` file with the scan. A missing `SEAL` refuses: the registry is never empty (it
    /// holds the licence map), so there is no empty case to accept.
    pub fn check_seal_file(&self) -> Result<()> {
        let path = self.root.join(SEAL_FILE);
        match std::fs::read_to_string(&path) {
            Ok(text) if text == self.seal_text() => Ok(()),
            Ok(_) => Err(refuse(format!(
                "{} disagrees with the registry on disk; reseal with `fchem-pack seal --write` after the licence check",
                path.display()
            ))),
            Err(e) => Err(refuse(format!("{} cannot be read: {e}", path.display()))),
        }
    }

    /// Write the `SEAL` file.
    pub fn write_seal_file(&self) -> Result<PathBuf> {
        let path = self.root.join(SEAL_FILE);
        std::fs::write(&path, self.seal_text())
            .map_err(|e| refuse(format!("cannot write {}: {e}", path.display())))?;
        Ok(path)
    }
}
