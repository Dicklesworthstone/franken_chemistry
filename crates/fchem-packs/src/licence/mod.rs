//! Licence tiers (plan §33.2), the T-FACTS curation cap, hard rejects, and the licence map (§33.3).
//!
//! At M0 a tier is a placement profile computed from `data/chemreg/licence-map.toml`; it grants no purpose (§33.2;
//! OPEN-DATA-07). No function here returns a purpose, a grant or a permission: BD-550 re-bases tiers on
//! `RightsRecord`s.

pub mod map;

use crate::refusal::{Refusal, Result, Rule};
use std::collections::BTreeMap;

/// The four tiers (§33.2). The type is fchem-registry's interim enum (BD-043 hashes its tag into opaque-grade
/// identities, so it cannot move without a registry edit); this crate, the §33.2 owner at M0, adds placement, the
/// map, the cap and the lints around it. One type, so a registry tier and a packs tier can never disagree.
pub use fchem_registry::LicenseTier;

/// Where a tier's packs live (§33.2 "Lives in"), relative to the workspace root.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Placement {
    Chemdb,
    ChemdbShareAlike,
    Quarantine,
}

impl Placement {
    pub const fn relative_dir(self) -> &'static str {
        match self {
            Self::Chemdb => "data/chemdb",
            Self::ChemdbShareAlike => "data/chemdb/sharealike",
            Self::Quarantine => "quarantine",
        }
    }
}

/// The §33.2 placement rule. Placement only: it grants no purpose.
pub const fn placement(tier: LicenseTier) -> Placement {
    match tier {
        LicenseTier::OpenRedistributable | LicenseTier::AttributedFactsBounded => Placement::Chemdb,
        LicenseTier::ShareAlikeIsolated => Placement::ChemdbShareAlike,
        LicenseTier::QuarantinedNoRedistribute => Placement::Quarantine,
    }
}

/// Parse a §33.2 display code exactly (no case or whitespace folding).
pub fn parse_tier(code: &str) -> Option<LicenseTier> {
    LicenseTier::from_display_name(code)
}

/// The T-FACTS curation cap: claims per source document (§33.2; a policy cap whose legal sufficiency is OPEN-DATA-07).
pub const FACTS_CAP: usize = 32;

/// Per-source-document claim counter for T-FACTS material, across packs. A count that would pass the cap is refused
/// and leaves the ledger unchanged. The cap is a curation cap, not an authorization: passing it grants nothing.
#[derive(Clone, Debug, Default)]
pub struct FactsCap {
    per_source: BTreeMap<String, usize>,
}

impl FactsCap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Admit `claims` more claims from `source_document`; returns the new total for that document.
    pub fn admit(&mut self, source_document: &str, claims: usize) -> Result<usize> {
        if source_document.trim().is_empty() {
            return Err(Refusal::new(
                Rule::FactsCap,
                "a T-FACTS claim names no source document",
                "cite the source document the facts come from",
            ));
        }
        let total = self
            .per_source
            .get(source_document)
            .copied()
            .unwrap_or(0)
            .saturating_add(claims);
        if total > FACTS_CAP {
            return Err(Refusal::new(
                Rule::FactsCap,
                format!(
                    "{total} claims from one source document under T-FACTS (cap {FACTS_CAP}): {source_document}"
                ),
                "curate at most 32 claims per source document, or obtain a licence that places the source in T-OPEN",
            ));
        }
        self.per_source.insert(source_document.to_owned(), total);
        Ok(total)
    }

    pub fn total(&self, source_document: &str) -> usize {
        self.per_source.get(source_document).copied().unwrap_or(0)
    }
}

/// A hard-rejected source (§33.2): never ingested under any tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HardReject {
    PoLyInfo,
    MatWeb,
    Campus,
    UlProspector,
}

impl HardReject {
    pub const ALL: [Self; 4] = [
        Self::PoLyInfo,
        Self::MatWeb,
        Self::Campus,
        Self::UlProspector,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::PoLyInfo => "PoLyInfo",
            Self::MatWeb => "MatWeb",
            Self::Campus => "CAMPUS",
            Self::UlProspector => "UL Prospector",
        }
    }

    /// Detect a hard-rejected source named anywhere in `text` (a citation, licence or source name). Matching is on
    /// lower-cased alphanumeric words, so `PoLyInfo (NIMS)`, `matweb.com` and `UL-Prospector` all match; it fails
    /// closed, so an unrelated word `campus` also refuses (repair: name the source without the word).
    pub fn detect(text: &str) -> Option<Self> {
        let words: Vec<String> = text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect();
        let has = |w: &str| words.iter().any(|x| x == w);
        let adjacent = |a: &str, b: &str| words.windows(2).any(|p| p[0] == a && p[1] == b);
        if has("polyinfo") {
            Some(Self::PoLyInfo)
        } else if has("matweb") {
            Some(Self::MatWeb)
        } else if has("campus") || has("campusplastics") {
            Some(Self::Campus)
        } else if has("ulprospector") || adjacent("ul", "prospector") {
            Some(Self::UlProspector)
        } else {
            None
        }
    }
}

/// Refuse a source text that names a hard-rejected source.
pub fn check_source(text: &str) -> Result<()> {
    match HardReject::detect(text) {
        Some(reject) => Err(Refusal::new(
            Rule::HardReject,
            format!(
                "{} is a hard-rejected source (§33.2): {text}",
                reject.name()
            ),
            "drop the source; acquire the property from a source on the §33.2 allow-list",
        )),
        None => Ok(()),
    }
}

/// Refuse a pack set that puts T-SHAREALIKE beside T-OPEN (§33.2: never co-packed).
pub fn check_co_pack(tiers: impl IntoIterator<Item = LicenseTier>) -> Result<()> {
    let (mut open, mut share) = (false, false);
    for tier in tiers {
        open |= tier == LicenseTier::OpenRedistributable;
        share |= tier == LicenseTier::ShareAlikeIsolated;
    }
    if open && share {
        return Err(Refusal::new(
            Rule::CoPack,
            "T-SHAREALIKE material co-packed with T-OPEN",
            "move the share-alike material to its own pack under data/chemdb/sharealike/ with its own seal",
        ));
    }
    Ok(())
}
