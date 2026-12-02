//! Upstream packs (plan §32.5, §32.10; INV-DATA-05; NL-03; OPEN-DATA-10).
//!
//! Two arms:
//!
//! - **Pinned compile** ([`compile_upstream`]): run FrankenSim's pinned `xtask matdb-pack` (BD-181 builds it in
//!   `.deps/frankensim`) with absolute `--manifest`/`--out` paths into `cache/upstream/<rev>/<pack_id>/`, after
//!   checking the binary's BLAKE3 against `upstream.lock`, and refuse a compiled content hash that disagrees with the
//!   lock. The lock format here is provisional (`fchem.upstream-lock.v1`): BD-181 owns `upstream.lock`, and neither it
//!   nor the pinned binary exists yet.
//! - **OPEN-DATA-10 default** ([`read_seed_pack`]): read a seed-v1 pack's `manifest.tsv` and `properties.tsv` from
//!   the pinned FrankenSim checkout, after checking their BLAKE3 against the pins below, through this crate's
//!   `material-tsv-v1` reader into `NormalizedPack::new`. Such a pack is [`Parity::Unverified`]: nothing shows the
//!   reader agrees with FrankenSim's compiler, so G-DATA-05 stays red.
//!
//! [`rekey`] re-keys the five `seed-v1` Tg rows on read through their `data/chemreg` `rekey.v1` records (BD-055.04).
//! [`lock`] is `upstream.lock` v2 and the import without a fork (BD-056.01, BD-056.02); [`census`] the corpus census
//! and per-endpoint refusal baseline at the pinned rev (BD-056.03).

pub mod census;
pub mod lock;
pub mod rekey;

use crate::emit::material_tsv::{self, MANIFEST_FILE, MaterialPack, SOURCE_FILE, TsvFiles};
use crate::lint;
use crate::pack::{b3, hex, parse_hex32};
use crate::refusal::{Refusal, Result, Rule};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The FrankenSim revision every FrankenSim crate here is pinned to.
pub const FRANKENSIM_REV: &str = "dca8bbb841e4f1303660983800cd6b8f6343fa16";
/// The seed-v1 pack directory inside a FrankenSim checkout.
pub const SEED_DIR: &str = "data/matdb/seed-v1";

/// The four OPEN-DATA-10 seed packs and the BLAKE3 of their `manifest.tsv` and `properties.tsv` at
/// [`FRANKENSIM_REV`] (computed with b3sum on the pinned checkout, 2026-11-30).
pub const SEED_TG_PACKS: [(&str, &str, &str); 4] = [
    (
        "glass-borosilicate-duran-ntrs-19860021558",
        "e3c5f9cd96122c71130dd58f27e73dfec63447dc9dded15598b65b26f4269189",
        "1f8de5118fe9972470ebe1726ee73345cd3bb24aee17be5ed3ad195965ceebbe",
    ),
    (
        "henkel-loctite-ea9466-seven-day-film-2025",
        "b60f64228f2755c17c13588c556b710d9cf208e98524e8dd63a6653ad7e8b343",
        "266160df018121deacde192d95b14fd4cfdaed170acdfdc64366b4e3c77a70ef",
    ),
    (
        "rosin-glass-transition-woodhouse-euphonics-9-6",
        "3c1535de7747245f0ee412ea383c0c1b3c6d4cef2360fd5693ac945b8c2bb249",
        "2e9b74ab1e9e2edd2fdefe7a4afa178b4e57dc483e5f678e5d5034ca5dc3eb53",
    ),
    (
        "rosin-violin-glass-transition-woodhouse-galluzzo-2025",
        "9dc9d60a02038897741d0c4bdbe10f99ded5e6db6b41ad3b206ff218fe126bf2",
        "51771a6741c6d6a43b3e1d85df3850dc1addbd814837b50b4ca635a55c83ae48",
    ),
];

/// Whether a pack's reading is shown to agree with FrankenSim's own compiler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parity {
    /// Compiled by the pinned xtask and matched against the lock.
    Pinned,
    /// Read by this crate's reader (OPEN-DATA-10 default): G-DATA-05 is red.
    Unverified,
}

impl Parity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pinned => "parity-pinned",
            Self::Unverified => "parity-unverified",
        }
    }
}

/// G-DATA-05 on a set of imported packs: green only when every pack is [`Parity::Pinned`].
pub fn g_data_05_green(parities: &[Parity]) -> bool {
    !parities.is_empty() && parities.iter().all(|p| *p == Parity::Pinned)
}

/// A seed pack read under the default.
#[derive(Clone, Debug)]
pub struct ImportedPack {
    pub pack_id: String,
    pub material: MaterialPack,
    pub parity: Parity,
    pub manifest_b3: [u8; 32],
    pub source_b3: [u8; 32],
}

fn hash_refusal(why: String) -> Refusal {
    Refusal::new(
        Rule::UpstreamHash,
        why,
        "re-pin to the FrankenSim revision the lock names; never edit an upstream pack",
    )
}

/// Find the pinned FrankenSim checkout: `explicit` (from `FCHEM_FRANKENSIM_ROOT`), else `<workspace>/.deps/frankensim`,
/// else the cargo git checkout `<cargo_home>/git/checkouts/frankensim-*/dca8bbb`. `None` when none holds `SEED_DIR`.
pub fn locate_frankensim(
    workspace: &Path,
    explicit: Option<PathBuf>,
    cargo_home: Option<PathBuf>,
) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = explicit.into_iter().collect();
    candidates.push(workspace.join(".deps/frankensim"));
    if let Some(home) = cargo_home {
        let checkouts = home.join("git/checkouts");
        if let Ok(entries) = std::fs::read_dir(&checkouts) {
            let mut dirs: Vec<PathBuf> = entries
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().starts_with("frankensim-"))
                .map(|e| e.path().join(&FRANKENSIM_REV[..7]))
                .collect();
            dirs.sort();
            candidates.extend(dirs);
        }
    }
    candidates.into_iter().find(|c| c.join(SEED_DIR).is_dir())
}

/// Read one seed-v1 pack under the OPEN-DATA-10 default. Refuses a pack not in [`SEED_TG_PACKS`] and any file whose
/// BLAKE3 differs from its pin.
pub fn read_seed_pack(frankensim: &Path, pack_id: &str) -> Result<ImportedPack> {
    read_seed_files(frankensim, pack_id).map(|(pack, _)| pack)
}

/// [`read_seed_pack`], also returning the pinned `manifest.tsv` and `properties.tsv` bytes it read (the re-key keeps
/// them untouched for its inverse; BD-055.04).
pub fn read_seed_files(frankensim: &Path, pack_id: &str) -> Result<(ImportedPack, TsvFiles)> {
    let (_, manifest_pin, source_pin) = SEED_TG_PACKS
        .iter()
        .find(|(id, ..)| *id == pack_id)
        .ok_or_else(|| {
            Refusal::new(
                Rule::EmitFamilyLimit,
                format!("{pack_id} is not one of the four OPEN-DATA-10 seed packs"),
                "read only the pinned seed-v1 Tg packs under the default; others wait for BD-181's pinned compile",
            )
        })?;
    let dir = frankensim.join(SEED_DIR).join(pack_id);
    let manifest = std::fs::read(dir.join(MANIFEST_FILE))
        .map_err(|e| Refusal::io("read seed manifest", &e))?;
    let source =
        std::fs::read(dir.join(SOURCE_FILE)).map_err(|e| Refusal::io("read seed source", &e))?;
    let (manifest_b3, source_b3) = (b3(&manifest), b3(&source));
    for (name, got, pin) in [
        (MANIFEST_FILE, manifest_b3, manifest_pin),
        (SOURCE_FILE, source_b3, source_pin),
    ] {
        if hex(&got) != *pin {
            return Err(hash_refusal(format!(
                "{pack_id}/{name} is b3:{}, pinned b3:{pin}",
                hex(&got)
            )));
        }
    }
    let mut files = BTreeMap::new();
    files.insert(MANIFEST_FILE.to_owned(), manifest);
    files.insert(SOURCE_FILE.to_owned(), source);
    let files = TsvFiles { files };
    let material = material_tsv::read(&files)?;
    Ok((
        ImportedPack {
            pack_id: pack_id.to_owned(),
            material,
            parity: Parity::Unverified,
            manifest_b3,
            source_b3,
        },
        files,
    ))
}

/// One locked upstream pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockedPack {
    pub pack_id: String,
    /// fs-matdb's content hash of the compiled pack.
    pub content_hash: [u8; 32],
}

/// The provisional `upstream.lock` (BD-181 owns the final format).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpstreamLock {
    pub frankensim_rev: String,
    pub xtask_binary: [u8; 32],
    pub packs: Vec<LockedPack>,
}

const LOCK_SCHEMA: &str = "fchem.upstream-lock.v1";

impl UpstreamLock {
    pub fn encode(&self) -> String {
        let mut out = format!(
            "{LOCK_SCHEMA}\nfrankensim_rev\t{}\nxtask_binary\tb3:{}\n",
            self.frankensim_rev,
            hex(&self.xtask_binary)
        );
        for p in &self.packs {
            out.push_str(&format!(
                "pack\t{}\tb3:{}\n",
                p.pack_id,
                hex(&p.content_hash)
            ));
        }
        out
    }

    pub fn parse(text: &str) -> Result<Self> {
        let bad = |why: &str| {
            Refusal::new(
                Rule::UpstreamHash,
                format!("upstream.lock: {why}"),
                "regenerate upstream.lock (BD-181)",
            )
        };
        let mut lines = text.lines();
        if lines.next() != Some(LOCK_SCHEMA) {
            return Err(bad("wrong schema line"));
        }
        let rev = lines
            .next()
            .and_then(|l| l.strip_prefix("frankensim_rev\t"))
            .filter(|r| r.len() == 40 && r.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
            .ok_or_else(|| bad("frankensim_rev"))?;
        let xtask = lines
            .next()
            .and_then(|l| l.strip_prefix("xtask_binary\tb3:"))
            .and_then(parse_hex32)
            .ok_or_else(|| bad("xtask_binary"))?;
        let mut packs = Vec::new();
        for line in lines {
            let c: Vec<&str> = line.split('\t').collect();
            let ["pack", id, hash] = c[..] else {
                return Err(bad("malformed pack line"));
            };
            let content_hash = hash
                .strip_prefix("b3:")
                .and_then(parse_hex32)
                .ok_or_else(|| bad("pack hash"))?;
            packs.push(LockedPack {
                pack_id: id.to_owned(),
                content_hash,
            });
        }
        let lock = Self {
            frankensim_rev: rev.to_owned(),
            xtask_binary: xtask,
            packs,
        };
        if lock.encode() != text {
            return Err(bad("not in canonical form"));
        }
        Ok(lock)
    }

    pub fn pack(&self, pack_id: &str) -> Option<&LockedPack> {
        self.packs.iter().find(|p| p.pack_id == pack_id)
    }
}

/// Refuse a pinned binary whose BLAKE3 differs from the lock. Runs before any execution.
pub fn verify_binary(lock: &UpstreamLock, binary: &Path) -> Result<()> {
    let bytes = std::fs::read(binary).map_err(|e| Refusal::io("read pinned xtask binary", &e))?;
    let got = b3(&bytes);
    if got != lock.xtask_binary {
        return Err(Refusal::new(
            Rule::UpstreamBinary,
            format!(
                "{} is b3:{}, upstream.lock pins b3:{}",
                binary.display(),
                hex(&got),
                hex(&lock.xtask_binary)
            ),
            "rebuild the pinned xtask in .deps/frankensim at the locked rev (BD-181); never run an unpinned binary",
        ));
    }
    Ok(())
}

/// Refuse compiled bytes whose fs-matdb content hash differs from the lock (or that do not decode).
pub fn verify_compiled(locked: &LockedPack, bytes: &[u8]) -> Result<fs_matdb::NormalizedPack> {
    let pack = fs_matdb::NormalizedPack::from_bytes(bytes).map_err(|e| {
        hash_refusal(format!(
            "{}: compiled bytes do not decode: {e}",
            locked.pack_id
        ))
    })?;
    let got = *pack.content_hash().as_bytes();
    if got != locked.content_hash {
        return Err(hash_refusal(format!(
            "{}: compiled content hash b3:{} differs from the lock's b3:{}",
            locked.pack_id,
            hex(&got),
            hex(&locked.content_hash)
        )));
    }
    Ok(pack)
}

/// The cache path of one compiled upstream pack: `<cache_root>/upstream/<rev>/<pack_id>/pack.fsmatpk`.
pub fn cache_path(cache_root: &Path, rev: &str, pack_id: &str) -> PathBuf {
    cache_root
        .join("upstream")
        .join(rev)
        .join(pack_id)
        .join("pack.fsmatpk")
}

/// Compile one upstream pack with the pinned binary. `manifest` and `cache_root` must be absolute.
pub fn compile_upstream(
    lock: &UpstreamLock,
    binary: &Path,
    manifest: &Path,
    cache_root: &Path,
    pack_id: &str,
) -> Result<fs_matdb::NormalizedPack> {
    let locked = lock
        .pack(pack_id)
        .ok_or_else(|| hash_refusal(format!("{pack_id} is not in upstream.lock")))?;
    for (what, p) in [
        ("binary", binary),
        ("manifest", manifest),
        ("cache root", cache_root),
    ] {
        if !p.is_absolute() {
            return Err(Refusal::new(
                Rule::Io,
                format!("{what} path {} is relative", p.display()),
                "pass absolute --manifest and --out paths (§32.5)",
            ));
        }
    }
    let out = cache_path(cache_root, &lock.frankensim_rev, pack_id);
    lint::check_not_chemdb(&out)?;
    lint::check_not_frankensim(&out)?;
    verify_binary(lock, binary)?;
    let parent = out.parent().unwrap_or(cache_root);
    std::fs::create_dir_all(parent).map_err(|e| Refusal::io("create cache directory", &e))?;
    let status = std::process::Command::new(binary)
        .arg("matdb-pack")
        .arg("--manifest")
        .arg(manifest)
        .arg("--out")
        .arg(&out)
        .status()
        .map_err(|e| Refusal::io("run pinned xtask", &e))?;
    if !status.success() {
        return Err(Refusal::new(
            Rule::Io,
            format!("pinned xtask exited with {status} for {pack_id}"),
            "read the xtask diagnostics; the source pack or the pin is wrong",
        ));
    }
    let bytes = std::fs::read(&out).map_err(|e| Refusal::io("read compiled pack", &e))?;
    verify_compiled(locked, &bytes)
}
