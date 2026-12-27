//! The quarantine firewall (plan §33.2, §32.4; NL-05; AGENTS.md: quarantined and restricted bytes never enter git).
//!
//! A T-QUARANTINE pack's bytes go only under `<workspace>/quarantine/<pack_id>/`, a gitignored directory, beside a
//! receipt: the locator, the BLAKE3 of its `COMPOSITE`, the digest of every file, and the ids of receipts derived from
//! it. Only the receipt text may be cited elsewhere. [`check_tracked`] reads a `git ls-files` listing (the caller runs
//! git; this crate never does) and names every tracked path under `quarantine/`, `cache/` or `evidence/`.

use crate::emit::{EmittedPack, write_new_dir};
use crate::licence::LicenseTier;
use crate::pack::{COMPOSITE_FILE, b3, hex};
use crate::refusal::{Refusal, Result, Rule};
use std::path::{Path, PathBuf};

pub const QUARANTINE_DIR: &str = "quarantine";
pub const RECEIPT_FILE: &str = "RECEIPT";
const RECEIPT_SCHEMA: &str = "fchem.quarantine-receipt.v1";
/// Directories whose contents never enter git.
pub const UNTRACKED_DIRS: [&str; 3] = ["cache", "evidence", "quarantine"];

/// The quarantine store rooted at `<workspace>/quarantine`.
#[derive(Clone, Debug)]
pub struct QuarantineStore {
    root: PathBuf,
}

/// What may be cited about a quarantined pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuarantineReceipt {
    pub pack_id: String,
    /// Relative to the workspace root.
    pub locator: String,
    pub composite_digest: [u8; 32],
    pub files: Vec<(String, [u8; 32])>,
    pub derived: Vec<String>,
}

impl QuarantineReceipt {
    pub fn encode(&self) -> String {
        let mut out = format!(
            "{RECEIPT_SCHEMA}\npack_id\t{}\nlocator\t{}\ncomposite\tb3:{}\n",
            self.pack_id,
            self.locator,
            hex(&self.composite_digest)
        );
        for (name, digest) in &self.files {
            out.push_str(&format!("file\t{name}\tb3:{}\n", hex(digest)));
        }
        for d in &self.derived {
            out.push_str(&format!("derived\t{d}\n"));
        }
        out
    }
}

impl QuarantineStore {
    /// The store for a workspace. The directory must be named `quarantine`.
    pub fn new(workspace: &Path) -> Self {
        Self {
            root: workspace.join(QUARANTINE_DIR),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Admit a T-QUARANTINE pack: write its bytes under `quarantine/<pack_id>/` and its receipt beside them. Any
    /// other tier is refused: the store is not a hiding place for redistributable data.
    pub fn admit(&self, pack: &EmittedPack, derived: &[String]) -> Result<QuarantineReceipt> {
        if pack.tier != LicenseTier::QuarantinedNoRedistribute {
            return Err(Refusal::new(
                Rule::QuarantinePlacement,
                format!("{} is {}, not T-QUARANTINE", pack.pack_id, pack.tier),
                "place it in its tier's partition with emit::place",
            ));
        }
        let composite = pack.files.get(COMPOSITE_FILE).ok_or_else(|| {
            Refusal::new(
                Rule::CorpusLayout,
                "the pack has no COMPOSITE",
                "emit it with emit::emit",
            )
        })?;
        let receipt = QuarantineReceipt {
            pack_id: pack.pack_id.to_string(),
            locator: format!("{QUARANTINE_DIR}/{}", pack.pack_id),
            composite_digest: b3(composite),
            files: pack.files.iter().map(|(n, b)| (n.clone(), b3(b))).collect(),
            derived: derived.to_vec(),
        };
        let mut files = pack.files.clone();
        files.insert(RECEIPT_FILE.to_owned(), receipt.encode().into_bytes());
        write_new_dir(&self.root.join(pack.pack_id.as_str()), &files)?;
        Ok(receipt)
    }
}

/// Refuse a T-QUARANTINE destination outside `quarantine/`, or any other tier inside it.
/// Rejects empty, absolute, or parent-traversing (`..`) paths so a path cannot escape or enter
/// `quarantine/` through normalization.
pub fn check_destination(tier: LicenseTier, relative: &Path) -> Result<()> {
    use std::path::Component;

    let mut normal_components = Vec::new();
    for component in relative.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => normal_components.push(part),
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Refusal::new(
                    Rule::QuarantinePlacement,
                    format!(
                        "{tier} destination {} must be a normalized workspace-relative path",
                        relative.display()
                    ),
                    "Supply a workspace-relative path without leading `/` or `..`; T-QUARANTINE bytes go only under quarantine/ (gitignored) and other tiers never do",
                ));
            }
        }
    }
    if normal_components.is_empty() {
        return Err(Refusal::new(
            Rule::QuarantinePlacement,
            format!("{tier} destination {} is empty", relative.display()),
            "T-QUARANTINE bytes go only under quarantine/ (gitignored); other tiers never do",
        ));
    }
    let in_quarantine = normal_components[0].to_string_lossy() == QUARANTINE_DIR;
    let quarantined = tier == LicenseTier::QuarantinedNoRedistribute;
    if quarantined != in_quarantine {
        return Err(Refusal::new(
            Rule::QuarantinePlacement,
            format!("{tier} destination {}", relative.display()),
            "T-QUARANTINE bytes go only under quarantine/ (gitignored); other tiers never do",
        ));
    }
    Ok(())
}

/// Tracked paths under `cache/`, `evidence/` or `quarantine/` in a `git ls-files` listing (one path per line).
pub fn check_tracked(listing: &str) -> Vec<String> {
    listing
        .lines()
        .filter(|line| {
            let trimmed = line
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .unwrap_or(line);
            let mut rest = trimmed;
            while let Some(stripped) = rest.strip_prefix("./") {
                rest = stripped;
            }
            let top = rest.split('/').next().unwrap_or("");
            rest.contains('/') && UNTRACKED_DIRS.contains(&top)
        })
        .map(str::to_owned)
        .collect()
}

/// The `.gitignore` lines that keep the untracked directories out of git, missing from `text`.
pub fn missing_ignores(text: &str) -> Vec<&'static str> {
    const NEEDED: [&str; 3] = ["/cache/", "/evidence/", "/quarantine/"];
    NEEDED
        .into_iter()
        .filter(|needed| !text.lines().any(|l| l.trim() == *needed))
        .collect()
}
