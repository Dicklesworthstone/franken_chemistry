//! The corpus the checks read, and its std-only loader (BD-054.01; plan §32.4, §32.8, §33.6).
//!
//! A [`Corpus`] is plain data: the licence map, the source register, every pack directory found, the quarantine
//! store's receipts and digests, the tracked-file listing (with content digests when a digest set needs them), the
//! role-marked `data/` manifests, the partition `SEAL` texts, vendored-source licence records and the CI record.
//! Checks never touch the filesystem or git; [`load`] builds the view from a checkout and tests build it by hand, so
//! every arm runs on rch workers (which have no `.git`).
//!
//! Pack directories are read in the on-disk form `fchem-packs` writes (BD-052; `pack::CompositeManifest::encode`,
//! `RightsExt::encode`, `sidecar_text`, `emit::material_tsv::write`): `COMPOSITE`, `rights_ext.tsv`, `manifest.tsv`,
//! the declared source TSV, and an optional `provenance_ext` part. Only the fields the licence checks need are read.
//!
//! Git is asked only by [`git_tracked`] and [`git_index_overrides`] (`git ls-files -z`, `git diff -z --name-only
//! --relative`, `git show :./<path>`), which the CLI calls in a local checkout; a missing git or `.git` yields `None`
//! and the git-dependent arms fail closed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::licence::{LicenceMap, SourceRegister, Tier};
use crate::journey::b3;
use crate::registry_toml::{TomlValue, parse_toml};

pub const LICENCE_MAP: &str = "data/chemreg/licence-map.toml";
pub const SOURCE_REGISTER: &str = "data/chemreg/source-register.toml";
pub const CHEMDB: &str = "data/chemdb";
pub const QUARANTINE: &str = "quarantine";
pub const CI_RECORD: &str = "docs/delivery/CI.md";
pub const COMPOSITE_FILE: &str = "COMPOSITE";
pub const COMPOSITE_SCHEMA: &str = "fchem.composite-manifest.v1";
pub const RIGHTS_SCHEMA: &str = "fchem.rights-ext.v1";
pub const RECEIPT_FILE: &str = "RECEIPT";
pub const RECEIPT_SCHEMA: &str = "fchem.quarantine-receipt.v1";
pub const SEAL_FILE: &str = "SEAL";
/// The licence record a vendored source directory must carry (BD-054.08 [U] default).
pub const VENDOR_RECORD: &str = "LICENCE-RECORD.toml";
/// Path components that mark a vendored source tree (BD-054.08 [U] default).
pub const VENDOR_DIRS: [&str; 2] = ["vendor", "third_party"];

/// A sealed partition of `data/chemdb` (§32.4; `fchem-packs` `seal::Partition`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Partition {
    Root,
    Models,
    ShareAlike,
}

impl Partition {
    pub const ALL: [Self; 3] = [Self::Root, Self::Models, Self::ShareAlike];

    #[must_use]
    pub const fn dir(self) -> &'static str {
        match self {
            Self::Root => "data/chemdb",
            Self::Models => "data/chemdb/models",
            Self::ShareAlike => "data/chemdb/sharealike",
        }
    }
}

/// A committed input file: absent, unreadable or outside the reader's subset, or parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input<T> {
    Missing,
    Invalid(String),
    Ok { value: T, digest: [u8; 32] },
}

impl<T> Input<T> {
    #[must_use]
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Ok { value, .. } => Some(value),
            _ => None,
        }
    }

    #[must_use]
    pub fn digest(&self) -> Option<[u8; 32]> {
        match self {
            Self::Ok { digest, .. } => Some(*digest),
            _ => None,
        }
    }
}

/// The `manifest.tsv` fields the checks read (`frankensim.matdb-manifest.v1..v3`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackManifest {
    pub pack_id: String,
    /// The `redistribution permitted <terms>` record: carried for completeness, never read as a tier input
    /// (INV-DATA-08; §33.1).
    pub terms: String,
    pub citation: String,
    pub licence: String,
    /// `(source id, file)` per `source` record.
    pub sources: Vec<(String, String)>,
}

/// One file of a pack directory and its BLAKE3.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PackFile {
    pub name: String,
    pub digest: [u8; 32],
}

/// One pack directory, read without judging it (the checks judge).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    /// Relative path of the directory (`data/chemdb/fchem-x-y`).
    pub dir: String,
    /// The `data/chemdb` partition, or `None` for a pack found elsewhere in the tracked tree.
    pub partition: Option<Partition>,
    pub composite_id: Option<String>,
    pub role: Option<String>,
    /// Declared tier and verbatim licence from `rights_ext`.
    pub tier: Option<Tier>,
    pub rights_licence: Option<String>,
    pub manifest: Option<PackManifest>,
    /// `scalar` records in the declared source TSV (the pack's claims).
    pub claims: Option<usize>,
    /// `source\t<id>` lines of a `provenance_ext` part ([U] reading; BD-054.03 default: the pack's source list).
    pub provenance_sources: Vec<String>,
    /// The `provenance_ext` text, for locator and pack-id matches.
    pub provenance_text: String,
    pub files: Vec<PackFile>,
    /// What could not be read: each is a harness finding, so the pack fails closed.
    pub errors: Vec<String>,
    /// BLAKE3 of the `COMPOSITE` bytes (or of nothing when absent), the case input in logs.
    pub composite_digest: [u8; 32],
}

impl Pack {
    /// The directory name.
    #[must_use]
    pub fn dir_name(&self) -> &str {
        self.dir.rsplit('/').next().unwrap_or(&self.dir)
    }

    /// The id the pack is known by: the composite's, else the manifest's, else the directory name.
    #[must_use]
    pub fn id(&self) -> &str {
        self.composite_id
            .as_deref()
            .or_else(|| self.manifest.as_ref().map(|m| m.pack_id.as_str()))
            .unwrap_or_else(|| self.dir_name())
    }

    #[must_use]
    pub fn citation(&self) -> &str {
        self.manifest.as_ref().map_or("", |m| m.citation.as_str())
    }

    /// The licence the tier is computed from: the manifest's verbatim `license` line (the upstream string).
    #[must_use]
    pub fn licence(&self) -> Option<&str> {
        self.manifest.as_ref().map(|m| m.licence.as_str())
    }

    /// Read a pack from its files (name → bytes). `dir` is relative to the workspace root.
    #[must_use]
    pub fn from_files(
        dir: &str,
        partition: Option<Partition>,
        files: &BTreeMap<String, Vec<u8>>,
    ) -> Self {
        let mut pack = Self {
            dir: dir.to_owned(),
            partition,
            composite_id: None,
            role: None,
            tier: None,
            rights_licence: None,
            manifest: None,
            claims: None,
            provenance_sources: Vec::new(),
            provenance_text: String::new(),
            files: files
                .iter()
                .map(|(n, b)| PackFile {
                    name: n.clone(),
                    digest: b3::hash(b),
                })
                .collect(),
            errors: Vec::new(),
            composite_digest: b3::hash(files.get(COMPOSITE_FILE).map_or(&[][..], Vec::as_slice)),
        };
        let Some(composite) = files.get(COMPOSITE_FILE) else {
            pack.errors.push("no COMPOSITE".to_owned());
            return pack;
        };
        let parts = match parse_composite(composite) {
            Ok((id, role, parts)) => {
                pack.composite_id = Some(id);
                pack.role = Some(role);
                parts
            }
            Err(e) => {
                pack.errors.push(format!("COMPOSITE: {e}"));
                return pack;
            }
        };
        let mut listed = BTreeSet::from([COMPOSITE_FILE.to_owned()]);
        for (name, file, digest) in &parts {
            listed.insert(file.clone());
            match files.get(file) {
                None => pack.errors.push(format!("part {name} ({file}) is absent")),
                Some(bytes) if b3::hash(bytes) != *digest => {
                    pack.errors.push(format!(
                        "part {name} ({file}) does not match its COMPOSITE digest"
                    ));
                }
                Some(_) => {}
            }
        }
        for name in files.keys() {
            if !listed.contains(name) {
                pack.errors
                    .push(format!("{name} is not listed in COMPOSITE"));
            }
        }
        let part_bytes = |want: &str| {
            parts
                .iter()
                .find(|(n, _, _)| n == want)
                .and_then(|(_, f, _)| files.get(f))
        };
        match part_bytes("rights_ext").map(|b| parse_rights(b)) {
            Some(Ok((tier, licence))) => {
                pack.tier = Some(tier);
                pack.rights_licence = Some(licence);
            }
            Some(Err(e)) => pack.errors.push(format!("rights_ext: {e}")),
            None => pack
                .errors
                .push("no rights_ext part: the pack carries no tier".to_owned()),
        }
        match part_bytes("manifest").map(|b| parse_manifest(b)) {
            Some(Ok(m)) => {
                pack.claims = match m.sources.as_slice() {
                    [(_, file)] => match files.get(file) {
                        Some(bytes) => match std::str::from_utf8(bytes) {
                            Ok(text) => Some(
                                text.lines()
                                    .filter(|l| l.split('\t').next() == Some("scalar"))
                                    .count(),
                            ),
                            Err(_) => {
                                pack.errors.push(format!("source {file} is not UTF-8"));
                                None
                            }
                        },
                        None => {
                            pack.errors
                                .push(format!("declared source {file} is absent"));
                            None
                        }
                    },
                    other => {
                        pack.errors.push(format!(
                            "manifest declares {} sources; M0 packs carry one",
                            other.len()
                        ));
                        None
                    }
                };
                pack.manifest = Some(m);
            }
            Some(Err(e)) => pack.errors.push(format!("manifest.tsv: {e}")),
            None => pack.errors.push("no manifest part".to_owned()),
        }
        if let Some(bytes) = part_bytes("provenance_ext") {
            match std::str::from_utf8(bytes) {
                Ok(text) => {
                    pack.provenance_text = text.to_owned();
                    pack.provenance_sources = text
                        .lines()
                        .filter_map(|l| l.strip_prefix("source\t"))
                        .map(|s| s.trim().to_owned())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
                Err(_) => pack.errors.push("provenance_ext is not UTF-8".to_owned()),
            }
        }
        pack
    }
}

fn utf8(bytes: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(bytes).map_err(|_| "not UTF-8".to_owned())
}

fn parse_hex32(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

/// `b3:<64 lower hex>` → digest.
#[must_use]
pub fn parse_b3(text: &str) -> Option<[u8; 32]> {
    text.strip_prefix("b3:").and_then(parse_hex32)
}

type CompositeParts = Vec<(String, String, [u8; 32])>;

/// `COMPOSITE` → (pack id, role, parts as (name, file, digest)).
fn parse_composite(bytes: &[u8]) -> Result<(String, String, CompositeParts), String> {
    let mut lines = utf8(bytes)?.lines();
    if lines.next() != Some(COMPOSITE_SCHEMA) {
        return Err(format!("first line is not `{COMPOSITE_SCHEMA}`"));
    }
    let mut header = BTreeMap::new();
    let mut parts = Vec::new();
    // A role or named part must have one meaning, independent of row order.
    let mut names = BTreeSet::new();
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        match cells.as_slice() {
            ["part", name, file, _schema, flag, digest] => {
                if !names.insert(*name) {
                    return Err(format!("duplicate part `{name}`"));
                }
                if !matches!(*flag, "mandatory" | "optional") {
                    return Err(format!("part {name}: flag `{flag}`"));
                }
                if file.contains('/')
                    || file.contains('\\')
                    || file.starts_with('.')
                    || *file == COMPOSITE_FILE
                {
                    return Err(format!("part {name}: `{file}` is not a plain file name"));
                }
                let d =
                    parse_b3(digest).ok_or_else(|| format!("part {name}: digest `{digest}`"))?;
                parts.push(((*name).to_owned(), (*file).to_owned(), d));
            }
            [key, value] => {
                if header
                    .insert((*key).to_owned(), (*value).to_owned())
                    .is_some()
                {
                    return Err(format!("duplicate header `{key}`"));
                }
            }
            _ => return Err(format!("malformed line {line:?}")),
        }
    }
    let id = header.remove("pack_id").ok_or("no pack_id line")?;
    let role = header.remove("role").ok_or("no role line")?;
    Ok((id, role, parts))
}

/// The sidecar's schema line value and its fields in order (`fchem-packs` `Sidecar::encode`).
const SIDECAR_SCHEMA: &str = "fchem.sidecar.v1";
const SIDECAR_FIELDS: [&str; 5] = [
    "origin",
    "role",
    "wire_version",
    "consumer",
    "input_selection",
];

/// Bytes in canonical `fchem.sidecar.v1` form: the schema line, then `origin`, `role`, `wire_version` (decimal),
/// `consumer` and `input_selection`, each `key\tvalue` with a non-blank tab-free value, `\n`-terminated, nothing
/// else. Structural only (no origin or role vocabulary), so the check holds whatever `fchem-packs` adds.
fn canonical_sidecar(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let Some(body) = text.strip_suffix('\n') else {
        return false;
    };
    let mut lines = body.split('\n');
    if lines.next() != Some(SIDECAR_SCHEMA) {
        return false;
    }
    for key in SIDECAR_FIELDS {
        let value = lines
            .next()
            .and_then(|l| l.strip_prefix(key))
            .and_then(|r| r.strip_prefix('\t'));
        let ok = value.is_some_and(|v| {
            !v.trim().is_empty()
                && !v.contains(['\t', '\r'])
                && (key != "wire_version" || v.bytes().all(|b| b.is_ascii_digit()))
        });
        if !ok {
            return false;
        }
    }
    lines.next().is_none()
}

/// The last path component.
fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The digest of the generated `sidecar` part of one quarantine directory, when its `COMPOSITE` parses, names exactly
/// one `sidecar` part, and that part's file is present, matches its digest and is a canonical sidecar; else `None`
/// (every file stays a payload).
fn generated_sidecar(files: &[(String, Vec<u8>)]) -> Option<[u8; 32]> {
    let named = |name: &str| {
        let mut hits = files.iter().filter(|(p, _)| file_name(p) == name);
        match (hits.next(), hits.next()) {
            (Some((_, b)), None) => Some(b.as_slice()),
            _ => None,
        }
    };
    let (_, _, parts) = parse_composite(named(COMPOSITE_FILE)?).ok()?;
    let mut sidecars = parts.iter().filter(|(name, _, _)| name == "sidecar");
    let (_, file, digest) = match (sidecars.next(), sidecars.next()) {
        (Some(part), None) => part,
        _ => return None,
    };
    let bytes = named(file)?;
    (b3::hash(bytes) == *digest && canonical_sidecar(bytes)).then_some(*digest)
}

/// `rights_ext.tsv` → (declared tier, verbatim licence).
fn parse_rights(bytes: &[u8]) -> Result<(Tier, String), String> {
    let mut lines = utf8(bytes)?.lines();
    if lines.next() != Some(RIGHTS_SCHEMA) {
        return Err(format!("first line is not `{RIGHTS_SCHEMA}`"));
    }
    let mut fields = BTreeMap::new();
    for line in lines {
        let (k, v) = line
            .split_once('\t')
            .ok_or_else(|| format!("malformed line {line:?}"))?;
        if fields.insert(k.to_owned(), v.to_owned()).is_some() {
            return Err(format!("duplicate `{k}`"));
        }
    }
    let code = fields.get("tier").ok_or("no tier line")?;
    let tier =
        Tier::parse(code).ok_or_else(|| format!("tier `{code}` is not a §33.2 tier code"))?;
    let licence = fields.remove("licence").ok_or("no licence line")?;
    Ok((tier, licence))
}

/// `manifest.tsv` → the fields the checks read.
fn parse_manifest(bytes: &[u8]) -> Result<PackManifest, String> {
    let mut lines = utf8(bytes)?.lines();
    match lines.next() {
        Some(
            "frankensim.matdb-manifest.v1"
            | "frankensim.matdb-manifest.v2"
            | "frankensim.matdb-manifest.v3",
        ) => {}
        other => return Err(format!("manifest header {other:?} outside v1-v3")),
    }
    let mut m = PackManifest::default();
    let mut seen = BTreeSet::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let once = |seen: &mut BTreeSet<String>, k: &str| {
            if seen.insert(k.to_owned()) {
                Ok(())
            } else {
                Err(format!("duplicate `{k}` record"))
            }
        };
        match f.as_slice() {
            ["pack_id", v] => {
                once(&mut seen, "pack_id")?;
                m.pack_id = (*v).to_owned();
            }
            ["redistribution", _permitted, terms] => {
                once(&mut seen, "redistribution")?;
                m.terms = (*terms).to_owned();
            }
            ["citation", v] => {
                once(&mut seen, "citation")?;
                m.citation = (*v).to_owned();
            }
            ["license", v] => {
                once(&mut seen, "license")?;
                m.licence = (*v).to_owned();
            }
            ["source", id, file, _profile] => {
                m.sources.push(((*id).to_owned(), (*file).to_owned()))
            }
            ["property" | "axis", ..] => {}
            _ => return Err(format!("record {line:?} outside the M0 subset")),
        }
    }
    for k in ["pack_id", "citation", "license"] {
        if !seen.contains(k) {
            return Err(format!("no `{k}` record"));
        }
    }
    Ok(m)
}

/// A quarantine receipt (`fchem.quarantine-receipt.v1`, `fchem-packs` `quarantine::QuarantineReceipt`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub path: String,
    pub pack_id: String,
    pub locator: String,
    pub digests: Vec<[u8; 32]>,
    pub derived: Vec<String>,
}

/// Parse a receipt.
pub fn parse_receipt(path: &str, bytes: &[u8]) -> Result<Receipt, String> {
    let mut lines = utf8(bytes)?.lines();
    if lines.next() != Some(RECEIPT_SCHEMA) {
        return Err(format!("first line is not `{RECEIPT_SCHEMA}`"));
    }
    let mut r = Receipt {
        path: path.to_owned(),
        pack_id: String::new(),
        locator: String::new(),
        digests: Vec::new(),
        derived: Vec::new(),
    };
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            ["pack_id", v] => r.pack_id = (*v).to_owned(),
            ["locator", v] => r.locator = (*v).to_owned(),
            ["composite", d] | ["file", _, d] => {
                r.digests
                    .push(parse_b3(d).ok_or_else(|| format!("digest `{d}` is not b3:<hex64>"))?);
            }
            ["derived", v] => r.derived.push((*v).to_owned()),
            _ => return Err(format!("malformed line {line:?}")),
        }
    }
    if r.pack_id.trim().is_empty() || r.locator.trim().is_empty() {
        return Err("receipt names no pack_id or locator".to_owned());
    }
    Ok(r)
}

/// The quarantine store as the checks see it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quarantine {
    pub receipts: Vec<Receipt>,
    /// Payload digests (receipt-listed and of every non-receipt file under `quarantine/`) → where each came from.
    /// The digest of empty input is never a payload digest (an empty file carries no restricted bytes), nor is a
    /// directory's generated sidecar part (`add_dir`).
    pub digests: BTreeMap<[u8; 32], String>,
    pub errors: Vec<(String, String)>,
}

impl Quarantine {
    /// Add payload bytes found at `path` under the store.
    pub fn add_payload(&mut self, path: &str, bytes: &[u8]) {
        if !bytes.is_empty() {
            self.digests
                .entry(b3::hash(bytes))
                .or_insert_with(|| path.to_owned());
        }
    }

    /// Add a receipt file's bytes (parsed; its listed digests become payload digests).
    pub fn add_receipt(&mut self, path: &str, bytes: &[u8]) {
        self.add_receipt_except(path, bytes, None);
    }

    /// Add one directory of the store, `(path, bytes)` per file: its `RECEIPT` is parsed and every other file is a
    /// payload, except the generated `sidecar` part the directory's `COMPOSITE` names (lead ruling J1). T-QUARANTINE
    /// bytes are a quarantined pack's source-derived content; a `fchem.sidecar.v1` part carries only origin, role,
    /// wire version, consumer and input selection, byte-identical across packs of one kind, so it is excluded from
    /// this directory's payload digests (file and receipt-listed) as the empty-file digest already is. Fail-closed:
    /// with no `COMPOSITE`, an unparseable one, no single `sidecar` part, a part file absent or not matching its
    /// digest, or bytes not in canonical sidecar form, every file stays a payload.
    pub fn add_dir(&mut self, files: &[(String, Vec<u8>)]) {
        let generated = generated_sidecar(files);
        for (path, bytes) in files {
            if file_name(path) == RECEIPT_FILE {
                self.add_receipt_except(path, bytes, generated);
            } else if generated != Some(b3::hash(bytes)) {
                self.add_payload(path, bytes);
            }
        }
    }

    fn add_receipt_except(&mut self, path: &str, bytes: &[u8], generated: Option<[u8; 32]>) {
        match parse_receipt(path, bytes) {
            Ok(r) => {
                let empty = b3::hash(b"");
                for d in &r.digests {
                    if *d != empty && Some(*d) != generated {
                        self.digests
                            .entry(*d)
                            .or_insert_with(|| format!("{path} ({})", r.pack_id));
                    }
                }
                self.receipts.push(r);
            }
            Err(e) => self.errors.push((path.to_owned(), e)),
        }
    }

    /// Quarantined pack ids and locators (what a derived value would name).
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        self.receipts
            .iter()
            .flat_map(|r| [r.pack_id.clone(), r.locator.clone()])
            .filter(|s| !s.trim().is_empty())
            .collect()
    }
}

/// One tracked path, with the BLAKE3 of its working-tree bytes and of its staged bytes when they differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackedFile {
    pub path: String,
    /// Content digests (empty when the loader did not hash: no digest set needed them).
    pub digests: Vec<[u8; 32]>,
    /// `false` when hashing was needed and neither the working tree nor the index gave bytes.
    pub readable: bool,
    /// Restricted SPDX identifiers declared in the file (KILL-DATA-05's GPL/LGPL/AGPL/GFDL header arm).
    pub spdx: Vec<String>,
}

impl TrackedFile {
    /// A tracked file with known bytes (tests, and the loader when it hashes).
    #[must_use]
    pub fn from_bytes(path: &str, bytes: &[u8]) -> Self {
        Self {
            path: path.to_owned(),
            digests: vec![b3::hash(bytes)],
            readable: true,
            spdx: restricted_spdx(bytes),
        }
    }

    /// A tracked path whose bytes were not hashed.
    #[must_use]
    pub fn path_only(path: &str) -> Self {
        Self {
            path: path.to_owned(),
            digests: Vec::new(),
            readable: true,
            spdx: Vec::new(),
        }
    }
}

/// The SPDX header marker, assembled so this source file never carries a header line itself.
#[must_use]
pub fn spdx_marker() -> &'static str {
    concat!("SPDX-License-", "Identifier:")
}

/// SPDX licence ids whose code or text may not enter the repo (§33.4: GPL code behind a strict wall; GFDL spec text
/// never copied; G-DATA-06: zero GPL/LGPL code).
pub const RESTRICTED_SPDX_PREFIXES: [&str; 4] = ["GPL-", "LGPL-", "AGPL-", "GFDL-"];

/// Restricted SPDX ids declared in `bytes` (`<marker> <id>` with id starting with a restricted prefix). The SPDX
/// specification matches licence identifiers case-insensitively, so the prefix test is too (`gpl-2.0-only` is GPL).
#[must_use]
pub fn restricted_spdx(bytes: &[u8]) -> Vec<String> {
    let marker = spdx_marker().as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(pos) = bytes[at..].windows(marker.len()).position(|w| w == marker) {
        let start = at + pos + marker.len();
        let rest = &bytes[start..];
        let end = rest
            .iter()
            .position(|&b| b == b'\n' || b == b'\r')
            .unwrap_or(rest.len());
        let expr = String::from_utf8_lossy(&rest[..end]);
        for token in expr.split(|c: char| c.is_whitespace() || c == '(' || c == ')') {
            let upper = token.to_ascii_uppercase();
            if RESTRICTED_SPDX_PREFIXES
                .iter()
                .any(|p| upper.starts_with(p))
            {
                out.push(token.to_owned());
            }
        }
        at = start;
    }
    out
}

/// A `data/` TOML file whose root table declares `role = "oracle"` or `role = "evidence"` (checks 7 and 8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataManifest {
    pub path: String,
    pub role: String,
    pub table: Result<BTreeMap<String, TomlValue>, String>,
    pub digest: [u8; 32],
}

impl DataManifest {
    /// `Some` when the root table sets `role` to `oracle` or `evidence`: read from the parsed TOML (so a quoted `role`
    /// key, or a multi-line array before it, still marks the file), and, for text the parse refuses, from the root
    /// lines before any `[` header (so a marked file outside the reader's subset still reaches the harness).
    #[must_use]
    pub fn from_text(path: &str, text: &str) -> Option<Self> {
        let table = parse_toml(text).map_err(|e| e.to_string());
        let parsed = table
            .as_ref()
            .ok()
            .and_then(|t| t.get("role"))
            .and_then(TomlValue::as_str)
            .filter(|r| matches!(*r, "oracle" | "evidence"))
            .map(str::to_owned);
        let role = parsed.or_else(|| root_role(text))?;
        Some(Self {
            path: path.to_owned(),
            role,
            table,
            digest: b3::hash(text.as_bytes()),
        })
    }
}

/// The line-level root `role` reading, for text outside the reader's subset.
fn root_role(text: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            return None;
        }
        let Some(rest) = line.strip_prefix("role") else {
            continue;
        };
        let Some(value) = rest.trim_start().strip_prefix('=') else {
            continue;
        };
        let value = value
            .split('#')
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches('"')
            .trim_matches('\'');
        if matches!(value, "oracle" | "evidence") {
            return Some(value.to_owned());
        }
    }
    None
}

/// Everything the checks read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Corpus {
    pub licence_map: Input<LicenceMap>,
    pub register: Input<SourceRegister>,
    pub packs: Vec<Pack>,
    pub quarantine: Quarantine,
    /// `None`: no tracked-file listing (no git, no `--tracked-list`); git-dependent arms fail closed.
    pub tracked: Option<Vec<TrackedFile>>,
    /// Whether tracked contents were hashed (needed only when a quarantine or deny digest exists).
    pub hashed: bool,
    pub data_manifests: Vec<DataManifest>,
    /// Partition → its `SEAL` text, when present.
    pub seals: BTreeMap<Partition, String>,
    /// Vendored directory → its licence record text (`None`: no record tracked).
    pub vendored: BTreeMap<String, Option<String>>,
    pub ci_record: Option<String>,
    /// `(path, problem)`: unreadable directories and stray files in a partition.
    pub layout: Vec<(String, String)>,
    /// BLAKE3 over the corpus inputs a seal covers (see [`corpus_digest`]).
    pub digest: [u8; 32],
}

impl Corpus {
    /// An empty corpus with a missing map and register (tests start here).
    #[must_use]
    pub fn empty() -> Self {
        Self {
            licence_map: Input::Missing,
            register: Input::Missing,
            packs: Vec::new(),
            quarantine: Quarantine::default(),
            tracked: Some(Vec::new()),
            hashed: true,
            data_manifests: Vec::new(),
            seals: BTreeMap::new(),
            vendored: BTreeMap::new(),
            ci_record: None,
            layout: Vec::new(),
            digest: [0; 32],
        }
    }

    /// Set the map from its text.
    pub fn set_map_text(&mut self, text: &str) {
        self.licence_map = input_from(text, LicenceMap::parse);
    }

    /// Set the register from its text.
    pub fn set_register_text(&mut self, text: &str) {
        self.register = input_from(text, SourceRegister::parse);
    }

    /// Recompute the vendored-directory view from the tracked listing; `record` gives a record file's text.
    pub fn derive_vendored(&mut self, record: &dyn Fn(&str) -> Option<String>) {
        self.vendored = vendored_dirs(self.tracked.as_deref().unwrap_or(&[]))
            .into_iter()
            .map(|dir| {
                let rec = format!("{dir}/{VENDOR_RECORD}");
                let tracked = self
                    .tracked
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .any(|t| t.path == rec);
                let text = if tracked { record(&rec) } else { None };
                (dir, text)
            })
            .collect();
    }
}

fn input_from<T>(text: &str, parse: fn(&str) -> Result<T, String>) -> Input<T> {
    match parse(text) {
        Ok(value) => Input::Ok {
            value,
            digest: b3::hash(text.as_bytes()),
        },
        Err(e) => Input::Invalid(e),
    }
}

/// Vendored source directories named by tracked paths: `<..>/vendor/<name>` and `<..>/third_party/<name>`, and the
/// marker directory itself (`<..>/vendor`) when a file sits directly inside it, so that file's licence is recorded at
/// `<..>/vendor/LICENCE-RECORD.toml` (fail-closed; lead ruling J3). The record file alone names nothing.
#[must_use]
pub fn vendored_dirs(tracked: &[TrackedFile]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for t in tracked {
        let parts: Vec<&str> = t.path.split('/').collect();
        let Some(i) = parts.iter().position(|p| VENDOR_DIRS.contains(p)) else {
            continue;
        };
        // `vendor/<name>/<file..>`: the component after the marker is a directory only when something follows it.
        if i + 2 < parts.len() {
            out.insert(parts[..=i + 1].join("/"));
        } else if i + 2 == parts.len() && parts[i + 1] != VENDOR_RECORD {
            out.insert(parts[..=i].join("/"));
        }
    }
    out
}

/// BLAKE3 over `(path, BLAKE3(bytes))` of the licence map, the register and every pack file under `data/chemdb`
/// (SEAL files excluded: a seal is written after the check), framed and sorted by path. A receipt binds this value.
#[must_use]
pub fn corpus_digest(files: &BTreeMap<String, [u8; 32]>) -> [u8; 32] {
    let mut payload = Vec::new();
    for (path, digest) in files {
        payload.extend_from_slice(&(path.len() as u64).to_le_bytes());
        payload.extend_from_slice(path.as_bytes());
        payload.extend_from_slice(digest);
    }
    b3::hash(&payload)
}

/// The corpus digest of an in-memory corpus (tests): map, register and pack files.
#[must_use]
pub fn digest_of(c: &Corpus) -> [u8; 32] {
    let mut files = BTreeMap::new();
    if let Some(d) = c.licence_map.digest() {
        files.insert(LICENCE_MAP.to_owned(), d);
    }
    if let Some(d) = c.register.digest() {
        files.insert(SOURCE_REGISTER.to_owned(), d);
    }
    for p in c.packs.iter().filter(|p| p.partition.is_some()) {
        for f in &p.files {
            files.insert(format!("{}/{}", p.dir, f.name), f.digest);
        }
    }
    corpus_digest(&files)
}

/// How the loader learns the tracked files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackedSource {
    /// Ask `git ls-files -z` in the root (local checkout only).
    Git,
    /// A `git ls-files -z` style listing (NUL- or newline-separated), e.g. captured where git exists.
    Listing(String),
    /// No listing: git-dependent arms fail closed.
    Unavailable,
}

/// Split a `git ls-files -z` (or newline-separated) listing.
#[must_use]
pub fn split_listing(listing: &str) -> Vec<String> {
    let sep = if listing.contains('\0') { '\0' } else { '\n' };
    listing
        .split(sep)
        .map(|s| s.trim_end_matches('\r'))
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `git ls-files -z` in `root`; `None` when git or the repository is unavailable.
#[must_use]
pub fn git_tracked(root: &Path) -> Option<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Staged bytes of every path whose index content differs from the working tree (`git diff -z --name-only
/// --relative`, then `git show :./<path>`), keyed by paths relative to `root` as `git ls-files` lists them, also when
/// `root` is a subdirectory of the repository. Empty when git is unavailable.
#[must_use]
pub fn git_index_overrides(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let Ok(diff) = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["diff", "-z", "--name-only", "--relative"])
        .output()
    else {
        return out;
    };
    if !diff.status.success() {
        return out;
    }
    for path in split_listing(&String::from_utf8_lossy(&diff.stdout)) {
        if let Ok(show) = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .arg("show")
            .arg(format!(":./{path}"))
            .output()
            && show.status.success()
        {
            out.insert(path, show.stdout);
        }
    }
    out
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Every file under `dir` (recursive), sorted; symlinks are listed, not followed.
fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), String> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("list {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for e in entries {
        let ft = e
            .file_type()
            .map_err(|err| format!("stat {}: {err}", e.path().display()))?;
        if ft.is_dir() {
            walk(&e.path(), out)?;
        } else {
            out.push(e.path());
        }
    }
    Ok(())
}

fn read_pack_dir(
    root: &Path,
    dir: &Path,
    partition: Option<Partition>,
    layout: &mut Vec<(String, String)>,
) -> Pack {
    let mut files = BTreeMap::new();
    match std::fs::read_dir(dir) {
        Ok(entries) => {
            for e in entries.filter_map(Result::ok) {
                let name = e.file_name().to_string_lossy().into_owned();
                if e.file_type().is_ok_and(|t| t.is_dir()) {
                    layout.push((
                        rel(root, &e.path()),
                        "a pack directory holds a subdirectory".to_owned(),
                    ));
                    continue;
                }
                match std::fs::read(e.path()) {
                    Ok(bytes) => {
                        files.insert(name, bytes);
                    }
                    Err(err) => layout.push((rel(root, &e.path()), format!("unreadable: {err}"))),
                }
            }
        }
        Err(err) => layout.push((rel(root, dir), format!("unreadable pack directory: {err}"))),
    }
    Pack::from_files(&rel(root, dir), partition, &files)
}

/// Load the corpus from a checkout at `root`. `deny_digests` says whether KILL-DATA-05 holds content digests (so
/// tracked files must be hashed even with an empty quarantine store).
pub fn load(root: &Path, tracked: &TrackedSource, deny_digests: bool) -> Result<Corpus, String> {
    if !root.is_dir() {
        return Err(format!(
            "workspace root `{}` is not a directory",
            root.display()
        ));
    }
    let mut c = Corpus::empty();
    let mut seal_files: BTreeMap<String, [u8; 32]> = BTreeMap::new();
    for (path, slot) in [(LICENCE_MAP, 0), (SOURCE_REGISTER, 1)] {
        match std::fs::read(root.join(path)) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes).into_owned();
                if slot == 0 {
                    c.set_map_text(&text);
                } else {
                    c.set_register_text(&text);
                }
                seal_files.insert(path.to_owned(), b3::hash(&bytes));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                let invalid = format!("unreadable: {e}");
                if slot == 0 {
                    c.licence_map = Input::Invalid(invalid);
                } else {
                    c.register = Input::Invalid(invalid);
                }
            }
        }
    }
    for partition in Partition::ALL {
        let dir = root.join(partition.dir());
        if !dir.is_dir() {
            continue;
        }
        let mut names: Vec<_> = std::fs::read_dir(&dir)
            .map_err(|e| format!("list {}: {e}", dir.display()))?
            .filter_map(Result::ok)
            .collect();
        names.sort_by_key(std::fs::DirEntry::file_name);
        for e in names {
            let name = e.file_name().to_string_lossy().into_owned();
            let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
            if partition == Partition::Root
                && is_dir
                && matches!(name.as_str(), "models" | "sharealike")
            {
                continue;
            }
            if !is_dir {
                if name == SEAL_FILE {
                    if let Ok(text) = std::fs::read_to_string(e.path()) {
                        c.seals.insert(partition, text);
                    }
                } else {
                    c.layout.push((
                        rel(root, &e.path()),
                        format!("a stray file in {}", partition.dir()),
                    ));
                }
                continue;
            }
            let pack = read_pack_dir(root, &e.path(), Some(partition), &mut c.layout);
            for f in &pack.files {
                seal_files.insert(format!("{}/{}", pack.dir, f.name), f.digest);
            }
            c.packs.push(pack);
        }
    }
    let qdir = root.join(QUARANTINE);
    if qdir.is_dir() {
        let mut files = Vec::new();
        walk(&qdir, &mut files)?;
        // One directory at a time (read, then added), so its COMPOSITE can name its generated sidecar
        // (`Quarantine::add_dir`) and only one directory's bytes are held at once.
        let mut dirs: BTreeMap<std::path::PathBuf, Vec<std::path::PathBuf>> = BTreeMap::new();
        for f in files {
            dirs.entry(f.parent().map(Path::to_path_buf).unwrap_or_default())
                .or_default()
                .push(f);
        }
        for paths in dirs.values() {
            let mut dir = Vec::new();
            for f in paths {
                let path = rel(root, f);
                match std::fs::read(f) {
                    Ok(bytes) => dir.push((path, bytes)),
                    Err(e) => c.quarantine.errors.push((path, format!("unreadable: {e}"))),
                }
            }
            c.quarantine.add_dir(&dir);
        }
    }
    let ddir = root.join("data");
    if ddir.is_dir() {
        let mut files = Vec::new();
        walk(&ddir, &mut files)?;
        for f in files
            .iter()
            .filter(|f| f.extension().is_some_and(|x| x == "toml"))
        {
            if let Ok(text) = std::fs::read_to_string(f)
                && let Some(m) = DataManifest::from_text(&rel(root, f), &text)
            {
                c.data_manifests.push(m);
            }
        }
    }
    c.ci_record = std::fs::read_to_string(root.join(CI_RECORD)).ok();
    let listing = match tracked {
        TrackedSource::Git => git_tracked(root),
        TrackedSource::Listing(l) => Some(l.clone()),
        TrackedSource::Unavailable => None,
    };
    c.hashed = deny_digests || !c.quarantine.digests.is_empty();
    c.tracked = listing.map(|l| {
        // Staged bytes feed the SPDX arm on every git run, and the hash arms when hashing.
        let overrides = if *tracked == TrackedSource::Git {
            git_index_overrides(root)
        } else {
            BTreeMap::new()
        };
        split_listing(&l)
            .into_iter()
            .map(|path| {
                let bytes = std::fs::read(root.join(&path)).ok();
                let mut t = TrackedFile {
                    path: path.clone(),
                    digests: Vec::new(),
                    readable: bytes.is_some() || !c.hashed,
                    spdx: bytes.as_deref().map(restricted_spdx).unwrap_or_default(),
                };
                if c.hashed
                    && let Some(b) = &bytes
                {
                    t.digests.push(b3::hash(b));
                }
                if let Some(staged) = overrides.get(&path) {
                    let d = b3::hash(staged);
                    if c.hashed && !t.digests.contains(&d) {
                        t.digests.push(d);
                    }
                    t.readable = true;
                    t.spdx.extend(restricted_spdx(staged));
                }
                t
            })
            .collect()
    });
    // A tracked fchem pack outside data/chemdb (an emitter target elsewhere, NL-03) is read as a pack.
    let extra: Vec<String> = c
        .tracked
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .filter_map(|t| {
            t.path
                .strip_suffix(&format!("/{COMPOSITE_FILE}"))
                .map(str::to_owned)
        })
        .filter(|dir| !dir.starts_with(&format!("{CHEMDB}/")))
        .collect();
    for dir in extra {
        let is_fchem = std::fs::read(root.join(&dir).join(COMPOSITE_FILE))
            .is_ok_and(|b| b.starts_with(COMPOSITE_SCHEMA.as_bytes()));
        if is_fchem {
            let pack = read_pack_dir(root, &root.join(&dir), None, &mut c.layout);
            c.packs.push(pack);
        }
    }
    c.derive_vendored(&|p| std::fs::read_to_string(root.join(p)).ok());
    c.digest = corpus_digest(&seal_files);
    Ok(c)
}
