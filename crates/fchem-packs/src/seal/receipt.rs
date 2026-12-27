//! The `check-corpus-licenses` receipt guard on the seal write (plan §33.6; G-DATA-06; BD-056.04).
//!
//! §33.6: `xtask check-corpus-licenses` runs before every `fchem-pack seal`, and a failing check writes no seal. The
//! xtask writes a receipt (`fchem.corpus-licences-receipt.v1`: verdict, corpus digest, findings, not-live slots) bound
//! to the corpus inputs it checked. [`verify`] accepts a receipt only when its verdict is `PASS` and its corpus digest
//! equals [`corpus_digest`] of the workspace about to be sealed, so a receipt from a failing run, a malformed one, or
//! one from a run over other bytes refuses ([`Rule::LicenceReceipt`]) before anything is written.
//!
//! [`corpus_digest`] mirrors the xtask's (`xtask/src/check_corpus_licenses/corpus.rs`, `corpus_digest` over the
//! loader's `seal_files`): plain BLAKE3 over `(u64 LE path length, path, BLAKE3 of the bytes)` in path order, for
//! `data/chemreg/licence-map.toml` and `data/chemreg/source-register.toml` when present, and every file of every pack
//! directory of the three `data/chemdb` partitions (`<partition>/<pack>/<file>`; partition `SEAL` files, stray files
//! and nested directories are not inputs, and the xtask fails on a stray file or nested directory anyway). The two
//! implementations share no code (the xtask is std-only), so `tests/sealed_corpus.rs` binds them on a real receipt.
//!
//! What green does NOT prove: that the licence check's not-live slots ((9), (10), the CI record) hold; a receipt
//! records them and the seal record carries them as not live. Nor does it authenticate who ran the check.

use super::Partition;
use crate::pack::{b3, hex, parse_hex32};
use crate::refusal::{Refusal, Result, Rule};
use std::collections::BTreeMap;
use std::path::Path;

/// The receipt's schema line (`xtask/src/check_corpus_licenses/ci.rs`).
pub const RECEIPT_SCHEMA: &str = "fchem.corpus-licences-receipt.v1";
/// The two registry inputs the licence check binds.
pub const LICENCE_MAP: &str = "data/chemreg/licence-map.toml";
pub const SOURCE_REGISTER: &str = "data/chemreg/source-register.toml";

/// A parsed receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub verdict: String,
    pub corpus: [u8; 32],
    pub findings: u64,
    /// Not-live check slots, as the receipt lists them (`-` for none).
    pub not_live: Vec<String>,
}

fn refused(why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::LicenceReceipt,
        why,
        "run `cargo xtask check-corpus-licenses --receipt <path>` on the tree about to be sealed and pass that receipt; \
         a failing check writes no seal (§33.6)",
    )
}

impl Receipt {
    /// Parse a receipt. Refuses a wrong schema line, an unknown or repeated field, and a missing field.
    pub fn parse(text: &str) -> Result<Self> {
        let mut lines = text.lines();
        if lines.next() != Some(RECEIPT_SCHEMA) {
            return Err(refused(format!("not a `{RECEIPT_SCHEMA}` receipt")));
        }
        let mut fields: BTreeMap<&str, &str> = BTreeMap::new();
        for line in lines {
            let (key, value) = line
                .split_once('\t')
                .ok_or_else(|| refused(format!("malformed receipt line {line:?}")))?;
            if !matches!(key, "verdict" | "corpus" | "findings" | "not_live") {
                return Err(refused(format!("unknown receipt field {key:?}")));
            }
            if value.trim().is_empty() || value.contains('\t') {
                return Err(refused(format!("malformed receipt field {key:?}")));
            }
            if fields.insert(key, value).is_some() {
                return Err(refused(format!("receipt field {key:?} repeated")));
            }
        }
        let get = |key: &str| {
            fields
                .get(key)
                .copied()
                .ok_or_else(|| refused(format!("the receipt names no {key}")))
        };
        let corpus = get("corpus")?;
        let not_live = get("not_live")?;
        // The v1 writer lists only the optional hooks and CI record, in report order.
        if !matches!(
            not_live,
            "-" | "9"
                | "10"
                | "ci-record"
                | "9,10"
                | "9,ci-record"
                | "10,ci-record"
                | "9,10,ci-record"
        ) {
            return Err(refused(format!("invalid not_live slots {not_live:?}")));
        }
        if get("verdict")? == "PASS" && get("findings")? != "0" {
            return Err(refused("a PASS receipt must report zero findings"));
        }
        Ok(Self {
            verdict: get("verdict")?.to_owned(),
            corpus: corpus
                .strip_prefix("b3:")
                .and_then(parse_hex32)
                .ok_or_else(|| refused(format!("corpus digest {corpus:?} is not b3:<hex64>")))?,
            findings: get("findings")?
                .parse()
                .map_err(|_| refused("findings is not a count"))?,
            not_live: if not_live == "-" {
                Vec::new()
            } else {
                not_live.split(',').map(str::to_owned).collect()
            },
        })
    }
}

fn read_inputs(workspace: &Path, files: &mut BTreeMap<String, [u8; 32]>) -> Result<()> {
    for path in [LICENCE_MAP, SOURCE_REGISTER] {
        match std::fs::read(workspace.join(path)) {
            Ok(bytes) => {
                files.insert(path.to_owned(), b3(&bytes));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(Refusal::io(&format!("read {path}"), &e)),
        }
    }
    for partition in [
        Partition::Root,
        Partition::Models,
        Partition::ShareAlike,
        Partition::Inferred,
    ] {
        let dir = workspace.join(partition.relative_dir());
        if !dir.is_dir() {
            continue;
        }
        let mut entries = Vec::new();
        for e in std::fs::read_dir(&dir).map_err(|e| Refusal::io("list partition", &e))? {
            let e = e.map_err(|e| Refusal::io("list partition", &e))?;
            let is_dir = e
                .file_type()
                .map_err(|e| Refusal::io("stat partition entry", &e))?
                .is_dir();
            entries.push((
                e.file_name().to_string_lossy().into_owned(),
                e.path(),
                is_dir,
            ));
        }
        entries.sort();
        for (name, path, is_dir) in entries {
            if !is_dir || partition.nested().contains(&name.as_str()) {
                continue;
            }
            for f in std::fs::read_dir(&path).map_err(|e| Refusal::io("list pack", &e))? {
                let f = f.map_err(|e| Refusal::io("list pack", &e))?;
                if f.file_type()
                    .map_err(|e| Refusal::io("stat pack file", &e))?
                    .is_dir()
                {
                    continue;
                }
                let bytes =
                    std::fs::read(f.path()).map_err(|e| Refusal::io("read pack file", &e))?;
                files.insert(
                    format!(
                        "{}/{name}/{}",
                        partition.relative_dir(),
                        f.file_name().to_string_lossy()
                    ),
                    b3(&bytes),
                );
            }
        }
    }
    Ok(())
}

/// The corpus digest the licence check binds its receipt to, recomputed from `workspace`.
pub fn corpus_digest(workspace: &Path) -> Result<[u8; 32]> {
    let mut files = BTreeMap::new();
    read_inputs(workspace, &mut files)?;
    let mut payload = Vec::new();
    for (path, digest) in &files {
        payload.extend_from_slice(&(path.len() as u64).to_le_bytes());
        payload.extend_from_slice(path.as_bytes());
        payload.extend_from_slice(digest);
    }
    Ok(b3(&payload))
}

/// Accept `text` only when it is a PASS receipt bound to the corpus inputs at `workspace`.
pub fn verify(text: &str, workspace: &Path) -> Result<Receipt> {
    let receipt = Receipt::parse(text)?;
    if receipt.verdict != "PASS" {
        return Err(refused(format!(
            "the check-corpus-licenses receipt's verdict is {} ({} findings), not PASS",
            receipt.verdict, receipt.findings
        )));
    }
    let now = corpus_digest(workspace)?;
    if receipt.corpus != now {
        return Err(refused(format!(
            "the receipt is bound to corpus b3:{}, the inputs about to be sealed are b3:{}",
            hex(&receipt.corpus),
            hex(&now)
        )));
    }
    Ok(receipt)
}
