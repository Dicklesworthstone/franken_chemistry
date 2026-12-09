//! `upstream.lock` and the import without a fork (plan §32.5, §32.10; INV-DATA-05; NL-03; ADR-012, ADR-019;
//! OPEN-DATA-06, OPEN-DATA-10; BD-056.01, BD-056.02).
//!
//! [`Lockfile`] (`fchem.upstream-lock.v2`, finalized by BD-181 / ADR-127) lists the FrankenSim revision, the
//! pinned FrankenSim `xtask` binary BLAKE3, the six §32.5 sibling clones (each with its §41.5 `deps_clone_blake3`,
//! 40-hex commit, and selection reason), and per consumed pack `(pack_id, compiled content hash)`, parity, and source
//! file BLAKE3 digests. It records which import arm produced the hashes:
//!
//! - `xtask_binary b3:<hex>`: the pinned FrankenSim `xtask` binary (BD-181 / ADR-127). Individual packs may be
//!   `parity-pinned` (once M1 BD-127 proves compile parity and [`Lockfile::pinned`] drives [`super::compile_upstream`])
//!   or `parity-unverified` (M0 direct-read Tg subset via [`super::read_seed_pack`] while G-DATA-05 stays red).
//! - `xtask_binary unbuilt BD-181`: the pre-BD-181 OPEN-DATA-10 fallback when no pinned binary exists; every pack must
//!   be `parity-unverified` and [`Lockfile::pinned`] refuses with [`Rule::UpstreamBinary`].
//!
//! [`import_default`] re-reads every locked pack and refuses ([`Rule::UpstreamHash`]) a pack whose compiled content
//! hash or any source digest differs from the lock, a pack outside the default's four, and a lock at another
//! FrankenSim revision than the one this crate is pinned to. [`guarded`] runs an import between two
//! [`tree_digest`]s of FrankenSim's `data/matdb/` and refuses ([`Rule::FrankensimTree`], NL-03) when they differ.
//! [`check_no_upstream_copy`] walks `data/chemdb` and refuses ([`Rule::ChemdbCopy`], INV-DATA-05) a directory named
//! for a locked pack or any file whose bytes are a locked source file or an imported compiled pack. [`diff`] lists
//! what a revision bump changed (the G-SUB-03 pattern: re-import every pack and diff content hashes).
//!
//! Nothing here writes into FrankenSim's tree or into `data/chemdb`; upstream packs are named only by
//! [`UpstreamPackRef`].

use super::rekey::UpstreamPackRef;
use super::{FRANKENSIM_REV, LockedPack, Parity, SEED_DIR, SEED_TG_PACKS, UpstreamLock};
use crate::emit::material_tsv::{MANIFEST_FILE, SOURCE_FILE};
use crate::pack::{b3, frame, hex, parse_hex32};
use crate::refusal::{Refusal, Result, Rule};
use fchem_registry::Rekey;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The lock file at the workspace root.
pub const LOCK_FILE: &str = "upstream.lock";
/// The lock's schema line.
pub const LOCK_SCHEMA_V2: &str = "fchem.upstream-lock.v2";
/// The bead that owns the pinned binary and the final lock format.
pub const BINARY_OWNER: &str = "BD-181";
/// The FrankenSim directory NL-03 protects.
pub const MATDB_DIR: &str = "data/matdb";
const TREE_DOMAIN: &str = "org.franken-chemistry.packs.upstream-tree.v1";

/// The fallback header for freshly generated locks when no committed `upstream.lock` header exists.
pub const DEFAULT_NOTES: [&str; 6] = [
    "# upstream.lock (BD-056.01, finalized by BD-181.05; plan §32.5, §32.10, §41.5; ADR-012, ADR-019, ADR-127).",
    "# M0 seed-v1 Tg packs are read directly through NormalizedPack::new, parity-unverified; G-DATA-05 stays red",
    "# until M1 BD-127; nothing is staged upstream (OPEN-OWN-03, OPEN-DATA-06, NL-03).",
    "# clone lines: (name, §41.5 deps_clone_blake3, 40-hex rev, selection reason); pack/source lines: BLAKE3 digests.",
    "# Consumed by reference only (UpstreamPackRef); nothing is copied into data/chemdb (INV-DATA-05).",
    "# Written by `fchem-pack upstream-lock --write`; `fchem-pack upstream-lock` re-imports and refuses any mismatch.",
];

/// Which import arm the lock records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XtaskPin {
    /// No pinned binary exists (OPEN-DATA-10 default; BD-181).
    Unbuilt,
    /// The BLAKE3 of the pinned xtask binary.
    Pinned([u8; 32]),
}

/// One source file a locked pack was read from, with its BLAKE3.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockedSource {
    pub file: String,
    pub blake3: [u8; 32],
}

/// One consumed upstream pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsumedPack {
    pub pack_id: String,
    /// fs-matdb's content hash of the compiled pack.
    pub content_hash: [u8; 32],
    pub parity: Parity,
    pub sources: Vec<LockedSource>,
}

/// One §32.5 sibling clone recorded in `upstream.lock` (BD-181.05; §41.5 `deps_clone_blake3`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockedClone {
    pub name: String,
    /// §41.5 `deps_clone_blake3` tracked-file digest (`fchem-deps-clone-v1`).
    pub blake3: [u8; 32],
    /// 40-character lowercase hex git commit SHA.
    pub rev: String,
    /// Human-readable reason the §32.5 revision was chosen (single line, no tabs).
    pub reason: String,
}

/// `upstream.lock`, v2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lockfile {
    /// Leading `#` lines, kept verbatim.
    pub notes: Vec<String>,
    pub frankensim_rev: String,
    pub xtask: XtaskPin,
    /// Optional §32.5 sibling clones beside `.deps/frankensim` (BD-181.05).
    pub clones: Vec<LockedClone>,
    pub packs: Vec<ConsumedPack>,
}

fn bad(why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::UpstreamHash,
        format!("upstream.lock: {}", why.into()),
        "regenerate upstream.lock with `fchem-pack upstream-lock` at the pinned revision; never edit it by hand",
    )
}

fn is_rev(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// An xtask identifier (1–128 bytes of `[A-Za-z0-9._-]`), as FrankenSim pack ids are.
fn is_upstream_id(text: &str) -> bool {
    (1..=128).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

fn parity_of(text: &str) -> Option<Parity> {
    [Parity::Pinned, Parity::Unverified]
        .into_iter()
        .find(|p| p.as_str() == text)
}

impl Lockfile {
    /// The canonical text.
    pub fn encode(&self) -> String {
        let mut out = String::new();
        for note in &self.notes {
            out.push_str(note);
            out.push('\n');
        }
        out.push_str(&format!(
            "{LOCK_SCHEMA_V2}\nfrankensim_rev\t{}\n",
            self.frankensim_rev
        ));
        match self.xtask {
            XtaskPin::Unbuilt => out.push_str(&format!("xtask_binary\tunbuilt\t{BINARY_OWNER}\n")),
            XtaskPin::Pinned(h) => out.push_str(&format!("xtask_binary\tb3:{}\n", hex(&h))),
        }
        for c in &self.clones {
            out.push_str(&format!(
                "clone\t{}\tb3:{}\t{}\t{}\n",
                c.name,
                hex(&c.blake3),
                c.rev,
                c.reason
            ));
        }
        for p in &self.packs {
            out.push_str(&format!(
                "pack\t{}\tb3:{}\t{}\n",
                p.pack_id,
                hex(&p.content_hash),
                p.parity.as_str()
            ));
            for s in &p.sources {
                out.push_str(&format!(
                    "source\t{}\t{}\tb3:{}\n",
                    p.pack_id,
                    s.file,
                    hex(&s.blake3)
                ));
            }
        }
        out
    }

    /// Parse the canonical text. Refuses anything [`Lockfile::encode`] would not write back byte for byte, packs out
    /// of order or repeated, a parity the xtask state does not allow, an `fchem-` pack (no fchem pack is consumed from
    /// upstream: OPEN-DATA-06), and an unbuilt-binary pack without its source digests.
    pub fn parse(text: &str) -> Result<Self> {
        let mut lines = text.lines().peekable();
        let mut notes = Vec::new();
        while let Some(line) = lines.peek() {
            if !line.starts_with('#') {
                break;
            }
            notes.push((*line).to_owned());
            lines.next();
        }
        if lines.next() != Some(LOCK_SCHEMA_V2) {
            return Err(bad(format!("the schema line is not {LOCK_SCHEMA_V2}")));
        }
        let rev = lines
            .next()
            .and_then(|l| l.strip_prefix("frankensim_rev\t"))
            .filter(|r| is_rev(r))
            .ok_or_else(|| bad("frankensim_rev is not 40 lowercase hex digits"))?;
        let xtask = match lines.next().map(|l| l.split('\t').collect::<Vec<_>>()) {
            Some(c) if c == ["xtask_binary", "unbuilt", BINARY_OWNER] => XtaskPin::Unbuilt,
            Some(c) if c.len() == 2 && c[0] == "xtask_binary" => {
                XtaskPin::Pinned(c[1].strip_prefix("b3:").and_then(parse_hex32).ok_or_else(
                    || bad("xtask_binary is neither b3:<hex64> nor `unbuilt BD-181`"),
                )?)
            }
            _ => return Err(bad("no xtask_binary line")),
        };
        let mut clones: Vec<LockedClone> = Vec::new();
        let mut packs: Vec<ConsumedPack> = Vec::new();
        for line in lines {
            let c: Vec<&str> = line.split('\t').collect();
            match c[..] {
                ["clone", name, hash, clone_rev, reason] => {
                    if !packs.is_empty() {
                        return Err(bad(format!(
                            "clone {name} must appear before pack lines in canonical form"
                        )));
                    }
                    if !is_upstream_id(name) {
                        return Err(bad(format!("clone name {name:?} is not a valid identifier")));
                    }
                    if clones.last().is_some_and(|prev| prev.name.as_str() >= name) {
                        return Err(bad(format!("clone {name} is out of order or repeated")));
                    }
                    let blake3 = hash
                        .strip_prefix("b3:")
                        .and_then(parse_hex32)
                        .ok_or_else(|| bad(format!("clone {name}: digest {hash:?}")))?;
                    if !is_rev(clone_rev) {
                        return Err(bad(format!(
                            "clone {name}: rev {clone_rev:?} is not 40 lowercase hex digits"
                        )));
                    }
                    if reason.trim().is_empty() || reason.contains(['\n', '\r']) {
                        return Err(bad(format!("clone {name}: missing or multiline reason")));
                    }
                    clones.push(LockedClone {
                        name: name.to_owned(),
                        blake3,
                        rev: clone_rev.to_owned(),
                        reason: reason.to_owned(),
                    });
                }
                ["pack", id, hash, parity] => {
                    if !is_upstream_id(id) {
                        return Err(bad(format!("pack id {id:?} is not an xtask identifier")));
                    }
                    if id.starts_with("fchem-") {
                        return Err(bad(format!(
                            "{id} is an fchem pack; fchem packs are never consumed from upstream (OPEN-DATA-06)"
                        )));
                    }
                    if packs.last().is_some_and(|p| p.pack_id.as_str() >= id) {
                        return Err(bad(format!("pack {id} is out of order or repeated")));
                    }
                    let content_hash = hash
                        .strip_prefix("b3:")
                        .and_then(parse_hex32)
                        .ok_or_else(|| bad(format!("{id}: content hash {hash:?}")))?;
                    let parity =
                        parity_of(parity).ok_or_else(|| bad(format!("{id}: parity {parity:?}")))?;
                    packs.push(ConsumedPack {
                        pack_id: id.to_owned(),
                        content_hash,
                        parity,
                        sources: Vec::new(),
                    });
                }
                ["source", id, file, digest] => {
                    let pack = packs
                        .last_mut()
                        .filter(|p| p.pack_id == id)
                        .ok_or_else(|| {
                            bad(format!("source line for {id} does not follow its pack"))
                        })?;
                    if pack.sources.last().is_some_and(|s| s.file.as_str() >= file) {
                        return Err(bad(format!(
                            "{id}: source {file} is out of order or repeated"
                        )));
                    }
                    let blake3 = digest
                        .strip_prefix("b3:")
                        .and_then(parse_hex32)
                        .ok_or_else(|| bad(format!("{id}/{file}: digest {digest:?}")))?;
                    pack.sources.push(LockedSource {
                        file: file.to_owned(),
                        blake3,
                    });
                }
                _ => return Err(bad(format!("malformed line {line:?}"))),
            }
        }
        for p in &packs {
            if xtask == XtaskPin::Unbuilt && p.parity != Parity::Unverified {
                return Err(bad(format!(
                    "{} is {} but the xtask binary is unbuilt",
                    p.pack_id,
                    p.parity.as_str(),
                )));
            }
            if p.parity == Parity::Unverified && p.sources.is_empty() {
                return Err(bad(format!(
                    "{} is read directly but names no source digest",
                    p.pack_id
                )));
            }
        }
        let lock = Self {
            notes,
            frankensim_rev: rev.to_owned(),
            xtask,
            clones,
            packs,
        };
        if lock.encode() != text {
            return Err(bad("not in canonical form"));
        }
        Ok(lock)
    }

    /// Read and parse a lock file.
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).map_err(|e| Refusal::io("read upstream.lock", &e))?;
        Self::parse(&text)
    }

    pub fn pack(&self, pack_id: &str) -> Option<&ConsumedPack> {
        self.packs.iter().find(|p| p.pack_id == pack_id)
    }

    /// The v1 lock the pinned compile takes. Refuses an unbuilt-binary lock: nothing may run an unpinned xtask.
    pub fn pinned(&self) -> Result<UpstreamLock> {
        match self.xtask {
            XtaskPin::Pinned(binary) => Ok(UpstreamLock {
                frankensim_rev: self.frankensim_rev.clone(),
                xtask_binary: binary,
                packs: self
                    .packs
                    .iter()
                    .map(|p| LockedPack {
                        pack_id: p.pack_id.clone(),
                        content_hash: p.content_hash,
                    })
                    .collect(),
            }),
            XtaskPin::Unbuilt => Err(Refusal::new(
                Rule::UpstreamBinary,
                "upstream.lock records no pinned xtask binary (OPEN-DATA-10 default)",
                "build the pinned xtask in .deps/frankensim and record its BLAKE3 (BD-181); until then import under the default",
            )),
        }
    }

    /// Return a canonically validated copy carrying the given `xtask` binary pin and §32.5 sibling clones.
    pub fn with_pin(mut self, xtask: XtaskPin, mut clones: Vec<LockedClone>) -> Result<Self> {
        clones.sort_by(|a, b| a.name.cmp(&b.name));
        self.xtask = xtask;
        self.clones = clones;
        Self::parse(&self.encode())
    }

    /// The `UpstreamPackRef` of every consumed pack: how a record or card names it (never a copy; INV-DATA-05).
    pub fn refs(&self) -> Vec<UpstreamPackRef> {
        self.packs
            .iter()
            .map(|p| UpstreamPackRef::new(&self.frankensim_rev, &p.pack_id, p.content_hash))
            .collect()
    }
}

/// The lock for the M0 corpus under the OPEN-DATA-10 default: the four seed-v1 Tg packs read directly from the pinned
/// checkout at `frankensim`, `parity-unverified`, with the BLAKE3 of the two files each was read from.
pub fn default_lock(frankensim: &Path, notes: Vec<String>) -> Result<Lockfile> {
    let mut packs = Vec::new();
    for (id, ..) in SEED_TG_PACKS {
        let p = super::read_seed_pack(frankensim, id)?;
        packs.push(ConsumedPack {
            pack_id: id.to_owned(),
            content_hash: *p.material.pack.content_hash().as_bytes(),
            parity: p.parity,
            sources: vec![
                LockedSource {
                    file: MANIFEST_FILE.to_owned(),
                    blake3: p.manifest_b3,
                },
                LockedSource {
                    file: SOURCE_FILE.to_owned(),
                    blake3: p.source_b3,
                },
            ],
        });
    }
    packs.sort_by(|a, b| a.pack_id.cmp(&b.pack_id));
    let lock = Lockfile {
        notes,
        frankensim_rev: FRANKENSIM_REV.to_owned(),
        xtask: XtaskPin::Unbuilt,
        clones: Vec::new(),
        packs,
    };
    // The notes are the caller's: refuse any that would not survive a parse.
    Lockfile::parse(&lock.encode())
}

/// One locked pack as an import read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportRecord {
    pub pack_id: String,
    pub parity: Parity,
    /// The lock's content hash.
    pub locked: [u8; 32],
    /// The content hash this import computed.
    pub imported: [u8; 32],
    /// Plain BLAKE3 of the compiled pack bytes (`NormalizedPack::to_bytes`).
    pub compiled_b3: [u8; 32],
    /// The source files read and their BLAKE3.
    pub sources: Vec<LockedSource>,
}

/// Import every `parity-unverified` locked pack via the direct M0 seed-v1 Tg reader, refusing any disagreement with
/// the lock and refusing any `parity-pinned` pack (which must import through [`import_pinned`]).
pub fn import_default(lock: &Lockfile, frankensim: &Path) -> Result<Vec<ImportRecord>> {
    if let Some(pinned_pack) = lock.packs.iter().find(|p| p.parity != Parity::Unverified) {
        return Err(Refusal::new(
            Rule::UpstreamBinary,
            format!(
                "upstream.lock marks {} {}; its pack imports through the pinned compile",
                pinned_pack.pack_id,
                pinned_pack.parity.as_str()
            ),
            "run `fchem-pack import-upstream` with the pinned binary (BD-181 / BD-127)",
        ));
    }
    if lock.frankensim_rev != FRANKENSIM_REV {
        return Err(bad(format!(
            "frankensim_rev {} is not the revision this crate is pinned to ({FRANKENSIM_REV}); a rev bump re-imports \
             every pack and re-locks",
            lock.frankensim_rev
        )));
    }
    if lock.packs.is_empty() {
        return Err(bad("lists no pack"));
    }
    let mut out = Vec::new();
    for locked in &lock.packs {
        let p = super::read_seed_pack(frankensim, &locked.pack_id)?;
        let read = [(MANIFEST_FILE, p.manifest_b3), (SOURCE_FILE, p.source_b3)];
        let listed: Vec<(&str, [u8; 32])> = locked
            .sources
            .iter()
            .map(|s| (s.file.as_str(), s.blake3))
            .collect();
        if listed != read {
            return Err(bad(format!(
                "{}: the lock's source digests [{}] differ from the files read [{}]",
                locked.pack_id,
                listed
                    .iter()
                    .map(|(f, h)| format!("{f} b3:{}", hex(h)))
                    .collect::<Vec<_>>()
                    .join(", "),
                read.iter()
                    .map(|(f, h)| format!("{f} b3:{}", hex(h)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        let imported = *p.material.pack.content_hash().as_bytes();
        if imported != locked.content_hash {
            return Err(bad(format!(
                "{}: compiled content hash b3:{} differs from the lock's b3:{}",
                locked.pack_id,
                hex(&imported),
                hex(&locked.content_hash)
            )));
        }
        out.push(ImportRecord {
            pack_id: locked.pack_id.clone(),
            parity: p.parity,
            locked: locked.content_hash,
            imported,
            compiled_b3: b3(&p.material.pack.to_bytes()),
            sources: locked.sources.clone(),
        });
    }
    Ok(out)
}

/// Import every locked pack through the pinned compile (BD-181's binary): `binary`, the seed manifests under
/// `frankensim` and `cache_root` must be absolute; output goes only to `<cache_root>/upstream/<rev>/<pack_id>/`.
pub fn import_pinned(
    lock: &Lockfile,
    binary: &Path,
    frankensim: &Path,
    cache_root: &Path,
) -> Result<Vec<ImportRecord>> {
    let v1 = lock.pinned()?;
    let mut out = Vec::new();
    for locked in &lock.packs {
        let manifest = frankensim
            .join(SEED_DIR)
            .join(&locked.pack_id)
            .join(MANIFEST_FILE);
        let pack = super::compile_upstream(&v1, binary, &manifest, cache_root, &locked.pack_id)?;
        out.push(ImportRecord {
            pack_id: locked.pack_id.clone(),
            parity: Parity::Pinned,
            locked: locked.content_hash,
            imported: *pack.content_hash().as_bytes(),
            compiled_b3: b3(&pack.to_bytes()),
            sources: locked.sources.clone(),
        });
    }
    Ok(out)
}

/// A digest over every entry under a directory: (relative path, kind, BLAKE3 of the bytes or of a symlink's target),
/// sorted by path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeDigest {
    pub files: usize,
    pub digest: [u8; 32],
}

fn tree_entries(
    root: &Path,
    rel: &Path,
    out: &mut Vec<(String, &'static str, [u8; 32])>,
) -> Result<()> {
    let dir = root.join(rel);
    let listing = std::fs::read_dir(&dir).map_err(|e| Refusal::io("list FrankenSim tree", &e))?;
    let mut names = Vec::new();
    for entry in listing {
        names.push(
            entry
                .map_err(|e| Refusal::io("list FrankenSim tree", &e))?
                .file_name(),
        );
    }
    names.sort();
    for name in names {
        let child = rel.join(&name);
        let path = root.join(&child);
        let meta = std::fs::symlink_metadata(&path)
            .map_err(|e| Refusal::io("stat FrankenSim tree", &e))?;
        let label = child.to_string_lossy().replace('\\', "/");
        if meta.file_type().is_symlink() {
            let target = std::fs::read_link(&path).map_err(|e| Refusal::io("read symlink", &e))?;
            out.push((label, "symlink", b3(target.to_string_lossy().as_bytes())));
        } else if meta.is_dir() {
            out.push((label, "dir", [0; 32]));
            tree_entries(root, &child, out)?;
        } else {
            let bytes =
                std::fs::read(&path).map_err(|e| Refusal::io("read FrankenSim tree", &e))?;
            out.push((label, "file", b3(&bytes)));
        }
    }
    Ok(())
}

/// The digest of the tree under `dir`. A missing `dir` refuses: an absent tree cannot show it was left unchanged.
pub fn tree_digest(dir: &Path) -> Result<TreeDigest> {
    let mut entries = Vec::new();
    tree_entries(dir, Path::new(""), &mut entries)?;
    let mut payload = Vec::new();
    frame(&mut payload, &(entries.len() as u64).to_le_bytes());
    for (path, kind, digest) in &entries {
        frame(&mut payload, path.as_bytes());
        frame(&mut payload, kind.as_bytes());
        frame(&mut payload, digest);
    }
    Ok(TreeDigest {
        files: entries.iter().filter(|e| e.1 == "file").count(),
        digest: fs_blake3::hash_domain(TREE_DOMAIN, &payload).0,
    })
}

/// Run `import` between two digests of `tree` (FrankenSim's `data/matdb/`), refusing NL-03 when the import changed it.
/// Returns the import's value and the (unchanged) digest.
pub fn guarded<T>(tree: &Path, import: impl FnOnce() -> Result<T>) -> Result<(T, TreeDigest)> {
    let before = tree_digest(tree)?;
    let value = import()?;
    let after = tree_digest(tree)?;
    if after != before {
        return Err(Refusal::new(
            Rule::FrankensimTree,
            format!(
                "the import changed {}: {} files b3:{} before, {} files b3:{} after",
                tree.display(),
                before.files,
                hex(&before.digest),
                after.files,
                hex(&after.digest)
            ),
            "FrankenSim is read-only (ADR-019, NL-03): restore the clone's tracked files and re-hash (check-stack-lock); \
             imports write only under cache/upstream/<rev>/",
        ));
    }
    Ok((value, before))
}

/// INV-DATA-05: no FrankenSim pack is copied into `data/chemdb` (any partition). Walks every entry under `chemdb` and
/// refuses a directory named for a locked pack, and any file whose BLAKE3 is a locked source file's or an imported
/// compiled pack's. Returns the number of files checked; a missing `chemdb` is an empty one (only `NotFound`).
pub fn check_no_upstream_copy(
    chemdb: &Path,
    lock: &Lockfile,
    imported: &[ImportRecord],
) -> Result<usize> {
    match std::fs::symlink_metadata(chemdb) {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(Refusal::io("stat data/chemdb", &e)),
    }
    let ids: BTreeSet<&str> = lock.packs.iter().map(|p| p.pack_id.as_str()).collect();
    let mut forbidden: Vec<([u8; 32], String)> = Vec::new();
    for p in &lock.packs {
        for s in &p.sources {
            forbidden.push((s.blake3, format!("{}/{}", p.pack_id, s.file)));
        }
    }
    for r in imported {
        forbidden.push((r.compiled_b3, format!("{} compiled pack", r.pack_id)));
    }
    let copy = |what: String| {
        Refusal::new(
            Rule::ChemdbCopy,
            what,
            "remove the copy; reference the upstream pack by UpstreamPackRef (pinned rev + compiled hash), never copy it",
        )
    };
    let mut entries = Vec::new();
    tree_entries(chemdb, Path::new(""), &mut entries)?;
    let mut files = 0;
    for (path, kind, digest) in &entries {
        let name = path.rsplit('/').next().unwrap_or(path);
        if ids.contains(name) {
            return Err(copy(format!(
                "data/chemdb/{path} is named for the upstream pack {name}"
            )));
        }
        if *kind == "file" {
            files += 1;
            if let Some((_, what)) = forbidden.iter().find(|(h, _)| h == digest) {
                return Err(copy(format!(
                    "data/chemdb/{path} holds the bytes of {what} (b3:{})",
                    hex(digest)
                )));
            }
        }
    }
    Ok(files)
}

/// What a revision bump changed between two locks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockChange {
    Rev {
        old: String,
        new: String,
    },
    Binary {
        old: XtaskPin,
        new: XtaskPin,
    },
    ClonesChanged,
    Added(String),
    Removed(String),
    Rehashed {
        pack_id: String,
        old: [u8; 32],
        new: [u8; 32],
    },
    Reparity {
        pack_id: String,
        old: Parity,
        new: Parity,
    },
    Resourced {
        pack_id: String,
    },
}

/// Every change from `old` to `new` (G-SUB-03 pattern). Empty when the locks agree on everything but their notes.
pub fn diff(old: &Lockfile, new: &Lockfile) -> Vec<LockChange> {
    let mut out = Vec::new();
    if old.frankensim_rev != new.frankensim_rev {
        out.push(LockChange::Rev {
            old: old.frankensim_rev.clone(),
            new: new.frankensim_rev.clone(),
        });
    }
    if old.xtask != new.xtask {
        out.push(LockChange::Binary {
            old: old.xtask,
            new: new.xtask,
        });
    }
    if old.clones != new.clones {
        out.push(LockChange::ClonesChanged);
    }
    for p in &old.packs {
        match new.pack(&p.pack_id) {
            None => out.push(LockChange::Removed(p.pack_id.clone())),
            Some(q) => {
                if p.content_hash != q.content_hash {
                    out.push(LockChange::Rehashed {
                        pack_id: p.pack_id.clone(),
                        old: p.content_hash,
                        new: q.content_hash,
                    });
                }
                if p.parity != q.parity {
                    out.push(LockChange::Reparity {
                        pack_id: p.pack_id.clone(),
                        old: p.parity,
                        new: q.parity,
                    });
                }
                if p.sources != q.sources {
                    out.push(LockChange::Resourced {
                        pack_id: p.pack_id.clone(),
                    });
                }
            }
        }
    }
    for q in &new.packs {
        if old.pack(&q.pack_id).is_none() {
            out.push(LockChange::Added(q.pack_id.clone()));
        }
    }
    out
}

/// Every `rekey.v1` record names its pack by a locked `UpstreamPackRef`: same revision, a locked pack id, the locked
/// compiled content hash. Refuses ([`Rule::UpstreamHash`]) the first record that does not.
pub fn check_record_refs(lock: &Lockfile, records: &[Rekey]) -> Result<()> {
    let locked = lock.refs();
    for r in records {
        let pack = UpstreamPackRef::from_record(r.pack());
        if !locked.contains(&pack) {
            return Err(bad(format!(
                "record {} names {}@{} b3:{}, which upstream.lock does not lock",
                r.file_name(),
                pack.pack_id(),
                pack.frankensim_rev(),
                hex(pack.compiled_content_hash())
            )));
        }
    }
    Ok(())
}

/// The FrankenSim tree NL-03 protects under a checkout root.
pub fn matdb_tree(frankensim: &Path) -> PathBuf {
    frankensim.join(MATDB_DIR)
}
