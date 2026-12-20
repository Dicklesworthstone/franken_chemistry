//! Typed refusals (plan §29.6 DATA row where a code exists).
//!
//! Every refusal names the rule it enforces and a repair. Rules the §29.6 catalogue gives a code to carry it
//! (`Rule::code`); the others are typed but uncatalogued (`code() == None`): the catalogue has no DATA code for a hard
//! reject, the T-FACTS cap, a co-pack, an NL-02 pack id, a missing consumer, an NL-03 target, an upstream hash or
//! binary mismatch, or a card outside the seal. They are reported as a catalogue gap, never given an invented code.

use std::fmt;

/// The rule a refusal enforces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rule {
    /// §32.7 item 4, §36.8, NL-01/NL-05: a record whose origin or role bars the destination (G-DATA-01).
    RoleDestination,
    /// §32.11: a mandatory semantic extension absent or with a mismatched digest.
    ExtensionMissing,
    /// §32.7 item 1: a request outside the pack family's limits or outside this reader's M0 subset.
    EmitFamilyLimit,
    /// §32.7 items 1–2: TSV that violates FrankenSim's grammar at the chosen manifest version.
    EmitGrammar,
    /// §45.2: a non-finite number.
    NonFinite,
    /// §45.2: an exact or floating result outside its representation.
    Overflow,
    /// §33.2: PoLyInfo, MatWeb, CAMPUS or UL Prospector (uncatalogued).
    HardReject,
    /// §33.2: more than 32 claims from one source document under T-FACTS (uncatalogued).
    FactsCap,
    /// §33.2: T-SHAREALIKE packed with T-OPEN (uncatalogued).
    CoPack,
    /// §33.2, §32.4: a T-QUARANTINE pack placed outside `quarantine/` (uncatalogued).
    QuarantinePlacement,
    /// NL-02, §32.8: a pack id outside `fchem-<family>-<slug>[-r<n>]` (uncatalogued).
    PackId,
    /// §32.8 append-only: a supersede revision without its `supersedes` link, or an overwrite (uncatalogued).
    AppendOnly,
    /// INV-DATA-07: an emitted pack without a consumer (uncatalogued).
    ConsumerMissing,
    /// NL-03: a target inside the FrankenSim tree (uncatalogued).
    FrankensimTree,
    /// INV-DATA-05: an upstream pack copied into `data/chemdb` (uncatalogued).
    ChemdbCopy,
    /// §32.5: a compiled content hash or pinned source digest that disagrees with the lock (uncatalogued).
    UpstreamHash,
    /// §32.5: a pinned xtask binary whose BLAKE3 disagrees with `upstream.lock` (uncatalogued).
    UpstreamBinary,
    /// §33.3: a malformed licence map (uncatalogued).
    LicenceMap,
    /// §32.8, §38.8: a card that resolves to no sealed pack (uncatalogued).
    OutsideSeal,
    /// §32.4, §32.8: an entry in a sealed partition that is not a pack, or a malformed pack directory (uncatalogued).
    CorpusLayout,
    /// A filesystem or process error while reading or writing (uncatalogued).
    Io,
    /// §8.5, §30.6, INV-ID-07, KILL-ID-01: a re-key record set or application that is not lossless (an invalid record,
    /// a record matching no row or two rows, key-spelling drift, a non-injective map, an anchor, a merged kill status)
    /// (uncatalogued).
    Rekey,
    /// BD-053.01: a lint rule id outside the six no-laundering rules G-DATA-01 names (uncatalogued).
    LintRule,
    /// NL-01, §7.4: a computed claim without run-record provenance (uncatalogued).
    RunProvenance,
    /// NL-04, §33.2: a pack with no tier, or a tier the licence allow-list does not give its licence string: NC or ND
    /// terms outside T-QUARANTINE, NIST SRD under T-OPEN, or a tier other than the licence map's (uncatalogued).
    LicenceAllowList,
    /// NL-08, §32.7: a pack without its `fchem.sidecar.v1`, or a sidecar that is malformed or disagrees with the pack
    /// (uncatalogued).
    Sidecar,
    /// NL-08, §7.4: a computed transient pack or a worker trace offered as an observation, holdout data or a positive
    /// endpoint, or placed outside `ledger/computed` (uncatalogued).
    ComputedUse,
    /// G-VV-CG0-09, §48.3: a species-thermo or kinetics card that fails the card lint (uncatalogued).
    CardLint,
    /// §33.6, BD-056.04: a seal write whose `check-corpus-licenses` receipt is not PASS, is malformed, or is bound to
    /// other corpus inputs than the ones about to be sealed (uncatalogued).
    LicenceReceipt,
    /// BD-056.05: a seal record whose digests disagree with the committed seals and the files they bind
    /// (uncatalogued).
    SealRecord,
    /// §33.7, §29.6, INV-DATA-93 (BD-550): a use whose purpose no active grant or unexpired provisional grant covers,
    /// a frozen source (KILL-DATA-90), or a malformed/unsigned rights record.
    RightsPurpose,
    /// §30.9: incomplete or inconsistent event, source or transcription.
    MeasurementRecord,
    /// G-DATA-03: incomplete frame or a late or altered sample (internal audit only).
    AuditSample,
    /// INV-DATA-10: missing, altered or late audit at the ER-E1 boundary.
    LineageAuditMissing,
    /// §33.5, INV-DATA-91: a proposed calibration/confirmation split cuts a shared group.
    SplitCutsGroup,
    /// §8.3, §8.4, §30.5, §36.6, G-ID-03/G-DATA-13/G-ID-04 lint (BD-126): a card missing mandatory axes or declared
    /// §8.4 uncertainty-component fields at lint time.
    AxesMissing,
    /// §7.2 A6, §8.7, G-ID-04 ER-V use (BD-126.03/.06): ER-V use of a reference card refused for missing §8.4
    /// declared uncertainty-component fields.
    UnstatedUncertainty,
    /// §7.7 INV-CLM-13, §32.10 INV-DATA-161 (BD-557.03): an anchor use offered a chain carrying
    /// `LatentStateInference` (or lacking a measured physical anchor).
    MissingAnchor,
}

impl Rule {
    /// The canonical §29.6 code, where the catalogue has one.
    pub const fn code(self) -> Option<&'static str> {
        match self {
            Self::RoleDestination => Some("FCHEM-DATA-ROLE-DESTINATION"),
            Self::ExtensionMissing => Some("FCHEM-DATA-EXTENSION-MISSING"),
            Self::EmitFamilyLimit => Some("FCHEM-DATA-EMIT-FAMILY-LIMIT"),
            Self::EmitGrammar => Some("FCHEM-DATA-EMIT-GRAMMAR"),
            Self::NonFinite => Some("FCHEM-NUM-NONFINITE"),
            Self::Overflow => Some("FCHEM-NUM-OVERFLOW"),
            Self::RightsPurpose => Some("FCHEM-DATA-RIGHTS-PURPOSE"),
            Self::SplitCutsGroup => Some("FCHEM-DATA-SPLIT-CUTS-GROUP"),
            Self::LineageAuditMissing => Some("FCHEM-DATA-LINEAGE-AUDIT-MISSING"),
            Self::AxesMissing => Some("FCHEM-DATA-AXES-MISSING"),
            Self::UnstatedUncertainty => Some("FCHEM-CLM-UNSTATED-UNCERTAINTY"),
            Self::MissingAnchor => Some("FCHEM-CLM-MISSING-ANCHOR"),
            _ => None,
        }
    }

    /// The plan rule, as a short name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::RoleDestination => "NL-01/§32.7 role-destination",
            Self::ExtensionMissing => "§32.11 extension",
            Self::EmitFamilyLimit => "§32.7 family limit",
            Self::EmitGrammar => "§32.7 grammar",
            Self::NonFinite => "§45.2 non-finite",
            Self::Overflow => "§45.2 overflow",
            Self::HardReject => "§33.2 hard reject",
            Self::FactsCap => "§33.2 T-FACTS cap",
            Self::CoPack => "§33.2 co-pack",
            Self::QuarantinePlacement => "§33.2 quarantine placement",
            Self::PackId => "NL-02 pack id",
            Self::AppendOnly => "§32.8 append-only",
            Self::ConsumerMissing => "INV-DATA-07 consumer",
            Self::FrankensimTree => "NL-03 FrankenSim tree",
            Self::ChemdbCopy => "INV-DATA-05 chemdb copy",
            Self::UpstreamHash => "§32.5 upstream hash",
            Self::UpstreamBinary => "§32.5 pinned binary",
            Self::LicenceMap => "§33.3 licence map",
            Self::OutsideSeal => "§32.8 outside the seal",
            Self::CorpusLayout => "§32.4 corpus layout",
            Self::Io => "io",
            Self::Rekey => "§8.5/§30.6 re-key",
            Self::LintRule => "BD-053.01 lint rule",
            Self::RunProvenance => "NL-01 run-record provenance",
            Self::LicenceAllowList => "NL-04 licence allow-list",
            Self::Sidecar => "NL-08 sidecar",
            Self::ComputedUse => "NL-08 computed use",
            Self::CardLint => "G-VV-CG0-09 card lint",
            Self::LicenceReceipt => "§33.6 licence receipt",
            Self::SealRecord => "BD-056.05 seal record",
            Self::RightsPurpose => "§33.7 rights purpose",
            Self::MeasurementRecord => "§30.9 measurement identity",
            Self::AuditSample => "G-DATA-03 sample registration",
            Self::LineageAuditMissing => "INV-DATA-10 lineage audit",
            Self::SplitCutsGroup => "§33.5 dependence split",
            Self::AxesMissing => "§36.6/§8.3 mandatory card axes",
            Self::UnstatedUncertainty => "§7.2 A6/§8.4 unstated reference uncertainty",
            Self::MissingAnchor => "INV-CLM-13 missing measured anchor",
        }
    }
}

/// A typed refusal: the rule, what happened, and what would repair it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub rule: Rule,
    pub reason: String,
    pub repair: String,
}

impl Refusal {
    pub fn new(rule: Rule, reason: impl Into<String>, repair: impl Into<String>) -> Self {
        Self {
            rule,
            reason: reason.into(),
            repair: repair.into(),
        }
    }

    /// The canonical code, if the catalogue has one.
    pub fn code(&self) -> Option<&'static str> {
        self.rule.code()
    }

    pub(crate) fn io(what: &str, error: &std::io::Error) -> Self {
        Self::new(
            Rule::Io,
            format!("{what}: {error}"),
            "check the path exists and is readable or writable",
        )
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}]: {} (repair: {})",
            self.rule.code().unwrap_or("uncatalogued"),
            self.rule.name(),
            self.reason,
            self.repair
        )
    }
}

impl std::error::Error for Refusal {}

pub type Result<T> = std::result::Result<T, Refusal>;
