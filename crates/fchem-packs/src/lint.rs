//! Pack lints and the `fchem-packs lint` harness (plan §7.4, §32.4, §32.7, §32.8, §32.10; NL-01…NL-05, NL-08;
//! INV-DATA-05, INV-DATA-07; G-DATA-01, G-DATA-02; BD-053).
//!
//! The origin lint takes a whole [`ClaimOrigin`], not a class name: a `Measured` origin exists only through
//! fchem-claim's ingest capability (NL-01), so the lint cannot be satisfied by a string.
//!
//! The harness (BD-053.01): a [`Check`] per no-laundering rule G-DATA-01 names, keyed by [`RuleId`]; a [`Registry`]
//! that holds exactly the six ([`Registry::standard`]) and refuses an unknown rule id; and [`Registry::run`], which
//! runs every registered check over one [`Subject`] (a pack as built, placed, sealed or offered) and returns a
//! [`LintReport`] of typed [`Finding`]s. Any finding blocks the pack: `emit`, `place`, `place_computed` and the seal
//! write call the harness before they return or write, and `fchem-pack lint` exits non-zero. A finding carries a §29.6
//! code only where the plan names one (`FCHEM-DATA-ROLE-DESTINATION` for NL-01's role, origin and observation arms
//! and NL-05's lineage arms); every other arm (`claims-unreadable` under NL-01 and NL-05 included) and every other
//! rule is typed but uncatalogued (`code() == None`). The species-thermo and kinetics card lint (G-VV-CG0-09) is
//! [`card`]; it is not a no-laundering rule and is not in the registry.

pub mod card;
pub mod durability_axes;
pub mod endpoint_axes;
pub mod nl01;
pub mod nl02;
pub mod nl03;
pub mod nl04;
pub mod nl05;
pub mod nl08;
pub mod reference_budget;

use crate::emit::material_tsv::MANIFEST_FILE;
use crate::emit::{COMPILED_FILE, RIGHTS_FILE, SIDECAR_FILE};
use crate::licence::map::LicenceMap;
use crate::pack::compiled::CompiledPack;
use crate::pack::computed::CLAIMS_FILE;
use crate::pack::{COMPOSITE_FILE, PackKind, PackRole, RightsExt, Sidecar, parse_origin};
use crate::refusal::{Refusal, Result, Rule};
use fchem_claim::origin::{ClaimOrigin, OriginClass};
use nl05::ProvenanceExt;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

/// G-DATA-01 / §32.7 item 4: the origin a role admits. An observation or reference pack carries measured values only;
/// a calibrated card goes to `data/chemdb/models/` with a `Calibrated` origin; a `Computed` value enters no chemdb
/// pack at M0. Anything else refuses `FCHEM-DATA-ROLE-DESTINATION`.
pub fn check_role(role: PackRole, origin: &ClaimOrigin) -> Result<()> {
    check_role_class(role, origin.class())
}

/// [`check_role`] on an origin class as a pack's sidecar and composite bind it. The class on disk is a sealed
/// declaration, not a capability: only [`check_role`] on a [`ClaimOrigin`] proves a `Measured` value came through
/// ingest; the lint over a built or placed pack reads what the seal binds.
pub fn check_role_class(role: PackRole, class: OriginClass) -> Result<()> {
    let admitted = match role {
        PackRole::Observation | PackRole::Reference => class == OriginClass::Measured,
        PackRole::CalibratedModel => class == OriginClass::Calibrated,
        PackRole::LatentState => matches!(class, OriginClass::Measured | OriginClass::Computed),
    };
    if admitted {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::RoleDestination,
        format!(
            "a {} origin cannot be emitted as a {} pack",
            class.as_str(),
            role.as_str()
        ),
        match role {
            PackRole::CalibratedModel => {
                "a calibrated-model pack carries the Calibrated origin of the card's fit (data/chemdb/models/)"
            }
            _ => {
                "a model output is never an observation: keep it as an Estimated claim, or emit a calibrated card to \
                 data/chemdb/models/"
            }
        },
    ))
}

/// NL-05 (§7.4): a `constitutive-v1` pack holds model cards, which are never observations, references or latent-state
/// records, so its one role is `calibrated-model`.
pub fn check_family_role(kind: PackKind, role: PackRole) -> Result<()> {
    if kind != PackKind::ConstitutiveV1 || role == PackRole::CalibratedModel {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::RoleDestination,
        format!("a constitutive-v1 pack cannot be a {} pack", role.as_str()),
        "emit model cards as calibrated-model packs (data/chemdb/models/), and measured values as claims",
    ))
}

/// INV-DATA-07: every emitted pack names its consumer.
pub fn check_consumer(consumer: &str) -> Result<()> {
    if consumer.trim().is_empty() || consumer.chars().any(char::is_control) {
        return Err(Refusal::new(
            Rule::ConsumerMissing,
            "the pack names no consumer",
            "name the FrankenSim consumer (card family or journey step) that reads the pack",
        ));
    }
    Ok(())
}

/// Keep the working directory in physical placement checks, including when
/// the caller passed just `.` or a sibling such as `../chemdb`. As for the
/// CLI lint, the target need not exist yet and symlinks are not resolved.
/// Logical targets supplied directly to the lint registry remain lexical.
pub(crate) fn placement_target(path: &Path) -> Result<PathBuf> {
    std::path::absolute(path).map_err(|e| Refusal::io("resolve pack destination", &e))
}

fn components(path: &Path) -> Vec<String> {
    path.components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect()
}

fn normalized_components(path: &Path) -> Vec<Option<String>> {
    let mut parts: Vec<Option<String>> = Vec::new();
    let mut anchored = false;
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => {
                anchored = true;
            }
            Component::Normal(s) => parts.push(Some(s.to_string_lossy().into_owned())),
            Component::ParentDir => {
                if matches!(parts.last(), Some(Some(_))) {
                    parts.pop();
                } else if !anchored {
                    parts.push(None);
                }
            }
        }
    }
    parts
}

fn has_pair(parts: &[Option<String>], first: &str, second: &str) -> bool {
    parts
        .windows(2)
        .any(|w| w[0].as_deref() == Some(first) && w[1].as_deref() == Some(second))
}

/// NL-03: nothing is written into FrankenSim's tree. Refuses a target under a `frankensim*` directory or any
/// `data/matdb` directory, checking both raw components and lexically normalized `..` paths.
pub fn check_not_frankensim(target: &Path) -> Result<()> {
    let raw = components(target);
    let norm = normalized_components(target);
    let in_tree = raw
        .iter()
        .any(|p| p.to_ascii_lowercase().starts_with("frankensim"))
        || raw.windows(2).any(|w| w[0] == "data" && w[1] == "matdb")
        || norm.iter().any(|p| {
            p.as_deref()
                .is_some_and(|s| s.to_ascii_lowercase().starts_with("frankensim"))
        })
        || has_pair(&norm, "data", "matdb");
    if in_tree {
        return Err(Refusal::new(
            Rule::FrankensimTree,
            format!("target {} is inside FrankenSim's tree", target.display()),
            "emit into data/chemdb/ (or cache/ for compiled upstream packs); FrankenSim reads from its own pinned rev",
        ));
    }
    Ok(())
}

/// INV-DATA-05: an upstream pack is compiled into `cache/`, never copied into `data/chemdb`.
pub fn check_not_chemdb(target: &Path) -> Result<()> {
    if is_chemdb(target) {
        return Err(Refusal::new(
            Rule::ChemdbCopy,
            format!("upstream output {} is inside data/chemdb", target.display()),
            "compile upstream packs into cache/upstream/<rev>/<pack_id>/; data/chemdb holds only fchem packs",
        ));
    }
    Ok(())
}

/// `true` when `path` has a `data/chemdb` pair of components (any chemdb partition), either directly or after
/// lexically normalizing `..` parent-directory components.
pub fn is_chemdb(path: &Path) -> bool {
    in_data_tree(path, "chemdb")
}

/// NL-01 applies to the partition seal even before the first pack is placed.
pub(crate) fn check_inference_target(target: &Path, inferred: bool, id: &str) -> Result<()> {
    if (inferred && is_chemdb(target)) || (!inferred && in_data_tree(target, "inferred")) {
        return Err(Refusal::new(
            Rule::RoleDestination,
            format!("{id}: role conflicts with {}", target.display()),
            "place only latent-state records in data/inferred and keep them out of data/chemdb",
        ));
    }
    Ok(())
}

pub(crate) fn in_data_tree(path: &Path, tree: &str) -> bool {
    components(path)
        .windows(2)
        .any(|w| w[0] == "data" && w[1] == tree)
        || has_pair(&normalized_components(path), "data", tree)
}

// ---------------------------------------------------------------------------------------------------------------
// The harness (BD-053.01).

/// The six no-laundering rules G-DATA-01 names (§7.4; §50.1). NL-06, NL-07, NL-70 and NL-71 are claim-layer rules
/// owned elsewhere and are not pack lints.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RuleId {
    Nl01,
    Nl02,
    Nl03,
    Nl04,
    Nl05,
    Nl08,
}

impl RuleId {
    pub const ALL: [Self; 6] = [
        Self::Nl01,
        Self::Nl02,
        Self::Nl03,
        Self::Nl04,
        Self::Nl05,
        Self::Nl08,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nl01 => "NL-01",
            Self::Nl02 => "NL-02",
            Self::Nl03 => "NL-03",
            Self::Nl04 => "NL-04",
            Self::Nl05 => "NL-05",
            Self::Nl08 => "NL-08",
        }
    }

    /// The log stage, `lint/nl-0n`.
    pub const fn stage(self) -> &'static str {
        match self {
            Self::Nl01 => "lint/nl-01",
            Self::Nl02 => "lint/nl-02",
            Self::Nl03 => "lint/nl-03",
            Self::Nl04 => "lint/nl-04",
            Self::Nl05 => "lint/nl-05",
            Self::Nl08 => "lint/nl-08",
        }
    }

    /// Parse `NL-0n` exactly. Any other id (an unregistered NL rule, a lower-case spelling, a gate id) refuses.
    pub fn parse(text: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|r| r.as_str() == text)
            .ok_or_else(|| {
                Refusal::new(
                    Rule::LintRule,
                    format!("{text:?} is not one of the six no-laundering rules G-DATA-01 names"),
                    "name NL-01, NL-02, NL-03, NL-04, NL-05 or NL-08 (§7.4)",
                )
            })
    }
}

/// The planted-defect class of a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Defect {
    /// NL-01: a non-`Measured` origin under an observation or reference role (or a non-`Calibrated` calibrated card).
    ComputedAsObservation,
    /// NL-01: a partition reserved for inferred claims received a different role, or vice versa.
    InferencePlacement,
    /// NL-01: a pack whose origin is undeclared or unreadable (fail closed).
    OriginUndeclared,
    /// NL-01: a computed claim that references an `ObservationDataset` (a rung output written as an observation row).
    ComputedWithObservations,
    /// NL-01: a computed claim without run-record provenance.
    ComputedWithoutRun,
    /// NL-02: a pack id outside `fchem-<family>-<slug>[-r<n>]`.
    PackId,
    /// NL-03: a target inside FrankenSim's tree.
    FrankensimTarget,
    /// NL-04: a pack with no licence tier.
    NoTier,
    /// NL-04 / §33.2: a hard-rejected source.
    HardReject,
    /// NL-04 / §33.2, §33.3, DR-X2-12: NC or ND terms outside T-QUARANTINE, or NIST SRD (in the licence string) or
    /// SRD/SRM terms (in the citation, under any licence string; lead ruling R1) under T-OPEN or T-SHAREALIKE.
    RestrictedLicence,
    /// NL-04 / §33.3: a tier other than the one the licence map gives the licence string.
    TierDisagreesWithMap,
    /// NL-05 / INV-DATA-160: a chemdb claim with no chain to a typed root (`SecondaryCompilation`).
    Rootless,
    /// NL-05: a chain rooted in a `RunReceipt`.
    RunRooted,
    /// NL-05: a chain rooted in a virtual specimen.
    VirtualRooted,
    /// NL-05: a chain rooted in a Shadow world.
    ShadowRooted,
    /// NL-05: a chain carrying a forward-prediction step.
    ForwardPredictionStep,
    /// NL-05: a chain carrying a latent-state inference step.
    LatentStateStep,
    /// NL-05 / INV-DATA-161: an inferred claim lacks a typed inference on its own chain.
    MissingInference,
    /// NL-08: a pack without its `fchem.sidecar.v1`.
    SidecarMissing,
    /// NL-08: a sidecar that does not parse, or a computed pack's sidecar without a run in its input selection.
    SidecarMalformed,
    /// NL-08: a sidecar whose origin or role differs from the pack's.
    SidecarDisagrees,
    /// NL-08: computed material offered as an observation.
    ComputedOfferedAsObservation,
    /// NL-08: computed material offered as holdout data.
    ComputedOfferedAsHoldout,
    /// NL-08: computed material offered as a positive endpoint.
    ComputedOfferedAsPositiveEndpoint,
    /// NL-08, §32.7 item 4: a computed transient pack at a target outside `ledger/computed` (a corpus partition
    /// included).
    ComputedOutsideLedger,
    /// NL-01, NL-05: the subject's claims could not be read (a corpus pack's compiled `pack.bin` absent or
    /// unparseable, or a computed transient's `claims.tsv` not UTF-8), so the claim-level arms cannot run.
    ClaimsUnreadable,
}

impl Defect {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ComputedAsObservation => "computed-as-observation",
            Self::InferencePlacement => "inference-placement",
            Self::OriginUndeclared => "origin-undeclared",
            Self::ComputedWithObservations => "computed-with-observations",
            Self::ComputedWithoutRun => "computed-without-run",
            Self::PackId => "pack-id",
            Self::FrankensimTarget => "frankensim-target",
            Self::NoTier => "no-tier",
            Self::HardReject => "hard-reject",
            Self::RestrictedLicence => "restricted-licence",
            Self::TierDisagreesWithMap => "tier-disagrees-with-map",
            Self::Rootless => "rootless",
            Self::RunRooted => "run-rooted",
            Self::VirtualRooted => "virtual-rooted",
            Self::ShadowRooted => "shadow-rooted",
            Self::ForwardPredictionStep => "forward-prediction-step",
            Self::LatentStateStep => "latent-state-step",
            Self::MissingInference => "missing-inference",
            Self::SidecarMissing => "sidecar-missing",
            Self::SidecarMalformed => "sidecar-malformed",
            Self::SidecarDisagrees => "sidecar-disagrees",
            Self::ComputedOfferedAsObservation => "computed-offered-as-observation",
            Self::ComputedOfferedAsHoldout => "computed-offered-as-holdout",
            Self::ComputedOfferedAsPositiveEndpoint => "computed-offered-as-positive-endpoint",
            Self::ComputedOutsideLedger => "computed-outside-ledger",
            Self::ClaimsUnreadable => "claims-unreadable",
        }
    }
}

/// One finding: the rule, the pack as offered, the planted-defect class and the typed refusal (its §29.6 code where
/// the plan names one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub rule: RuleId,
    pub pack: String,
    pub defect: Defect,
    pub refusal: Refusal,
}

impl Finding {
    pub fn new(rule: RuleId, subject: &Subject, defect: Defect, refusal: Refusal) -> Self {
        Self {
            rule,
            pack: subject.pack_id.clone(),
            defect,
            refusal,
        }
    }

    /// The canonical §29.6 code, or `None` where the plan names none.
    pub fn code(&self) -> Option<&'static str> {
        self.refusal.code()
    }

    fn key(&self) -> (RuleId, Defect, &str, &str) {
        (self.rule, self.defect, &self.refusal.reason, &self.pack)
    }
}

/// What a pack is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// A corpus pack (`COMPOSITE`, compiled `material-tsv-v1` pack, sidecar, rights, extensions).
    CorpusPack,
    /// A computed transient pack (`ledger/computed`; sidecar and `fchem.computed-claims.v1`).
    ComputedTransient,
    /// A worker reply (`ProtocolTrace` plus evidence), offered for import.
    WorkerTrace,
}

/// A use a pack or trace is offered for, beyond its placement (NL-08).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Use {
    Observation,
    Holdout,
    PositiveEndpoint,
}

impl Use {
    pub const ALL: [Self; 3] = [Self::Observation, Self::Holdout, Self::PositiveEndpoint];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Observation => "observation",
            Self::Holdout => "holdout",
            Self::PositiveEndpoint => "positive-endpoint",
        }
    }
}

/// One claim as the lint reads it: its id and how many observation datasets back it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimLine {
    /// The fs-matdb claim id (hex) for a corpus pack; `claim-<n>` for a computed transient.
    pub id: String,
    pub observations: usize,
}

impl ClaimLine {
    pub(crate) fn from_compiled(pack: &CompiledPack) -> Vec<Self> {
        match pack {
            CompiledPack::Claims(p) => p
                .claims()
                .claims_ordered()
                .map(|(id, c)| Self {
                    id: id.0.to_hex(),
                    observations: c.observations.len(),
                })
                .collect(),
            // A model card cites no observation dataset. Its content hash is its claim id.
            CompiledPack::Models(cards) => cards
                .iter()
                .map(|card| Self {
                    id: card.content_hash().to_hex(),
                    observations: 0,
                })
                .collect(),
        }
    }
}

/// A part read from a pack: absent, present but malformed (with why), or parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part<T> {
    Absent,
    Malformed(String),
    Present(T),
}

/// What the checks read: a pack as built, placed, sealed or offered. The builders never fail; an unreadable part is
/// `Absent` or `Malformed`, and the check that needs it reports a finding (fail closed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    /// The pack id as written (COMPOSITE, else the manifest, else the directory name).
    pub pack_id: String,
    pub form: Form,
    /// The origin class bound in the composite (or the sidecar, for a computed transient).
    pub origin: Option<OriginClass>,
    /// The role bound in the composite.
    pub role: Option<PackRole>,
    pub claims: Vec<ClaimLine>,
    /// Why `claims` could not be read (a corpus pack's compiled `pack.bin` absent or unparseable, or a computed
    /// transient's `claims.tsv` not UTF-8); `None` when they were read. `claims` is then empty, and every check that
    /// reads claims reports [`Defect::ClaimsUnreadable`] instead of passing over an empty list (fail closed).
    pub claims_unread: Option<String>,
    /// The run receipt a computed claim came from (run-record provenance).
    pub run_record: Option<[u8; 32]>,
    pub rights: Option<RightsExt>,
    /// The manifest citation.
    pub citation: Option<String>,
    /// The destination, when placing.
    pub target: Option<PathBuf>,
    /// The `provenance_ext` chains (NL-05).
    pub provenance: Part<ProvenanceExt>,
    pub sidecar: Part<Sidecar>,
    /// Uses offered beyond placement (NL-08).
    pub uses: BTreeSet<Use>,
}

/// The file name the emitter gives the `provenance_ext` extension.
pub const PROVENANCE_EXT_FILE: &str = "provenance_ext.bin";

fn raw_field(text: &str, name: &str) -> Option<String> {
    text.lines()
        .find_map(|l| l.strip_prefix(name).and_then(|r| r.strip_prefix('\t')))
        .map(str::to_owned)
}

/// The run receipt of a `Computed` or `Calibrated` origin.
pub fn run_record(origin: &ClaimOrigin) -> Option<[u8; 32]> {
    match origin {
        ClaimOrigin::Computed { run, .. } | ClaimOrigin::Calibrated { run, .. } => {
            Some(*run.id().as_bytes())
        }
        ClaimOrigin::Measured { .. } => None,
    }
}

impl Subject {
    /// Read a pack from its files (an [`crate::emit::EmittedPack`]'s, a pack directory's, or a computed pack's).
    pub fn from_files(files: &BTreeMap<String, Vec<u8>>, dir_name: Option<&str>) -> Self {
        let text = |name: &str| {
            files
                .get(name)
                .map(|b| String::from_utf8(b.clone()).map_err(|_| format!("{name} is not UTF-8")))
        };
        let composite = text(COMPOSITE_FILE).and_then(std::result::Result::ok);
        let manifest = text(MANIFEST_FILE).and_then(std::result::Result::ok);
        let form = if composite.is_none() && files.contains_key(CLAIMS_FILE) {
            Form::ComputedTransient
        } else {
            Form::CorpusPack
        };
        let sidecar = match text(SIDECAR_FILE) {
            None => Part::Absent,
            Some(Err(why)) => Part::Malformed(why),
            Some(Ok(t)) => match Sidecar::parse(&t) {
                Ok(s) => Part::Present(s),
                Err(r) => Part::Malformed(r.reason),
            },
        };
        let provenance = match text(PROVENANCE_EXT_FILE) {
            None => Part::Absent,
            Some(Err(why)) => Part::Malformed(why),
            Some(Ok(t)) => match ProvenanceExt::parse(&t) {
                Ok(p) => Part::Present(p),
                Err(r) => Part::Malformed(r.reason),
            },
        };
        let pack_id = composite
            .as_deref()
            .and_then(|c| raw_field(c, "pack_id"))
            .or_else(|| manifest.as_deref().and_then(|m| raw_field(m, "pack_id")))
            .or_else(|| dir_name.map(str::to_owned))
            .unwrap_or_default();
        let (origin, role) = match form {
            Form::CorpusPack => (
                composite
                    .as_deref()
                    .and_then(|c| raw_field(c, "origin"))
                    .and_then(|o| parse_origin(&o)),
                composite
                    .as_deref()
                    .and_then(|c| raw_field(c, "role"))
                    .and_then(|r| PackRole::parse(&r)),
            ),
            _ => (
                match &sidecar {
                    Part::Present(s) => Some(s.origin),
                    _ => None,
                },
                None,
            ),
        };
        // The family decides how pack.bin reads. A pack that names none is read as a material pack, or not at all.
        let kind = composite
            .as_deref()
            .and_then(|c| raw_field(c, "kind"))
            .and_then(|k| PackKind::parse(&k))
            .unwrap_or(PackKind::MaterialTsvV1);
        let (claims, claims_unread) = match form {
            Form::CorpusPack => match files.get(COMPILED_FILE) {
                None => (Vec::new(), Some(format!("no {COMPILED_FILE}"))),
                Some(bytes) => match CompiledPack::from_bytes(kind, bytes) {
                    Ok(pack) => (ClaimLine::from_compiled(&pack), None),
                    Err(e) => (
                        Vec::new(),
                        Some(format!("{COMPILED_FILE} does not parse: {e}")),
                    ),
                },
            },
            _ => match text(CLAIMS_FILE) {
                Some(Ok(t)) => (
                    t.lines()
                        .filter(|l| l.starts_with("claim\t"))
                        .enumerate()
                        .map(|(i, _)| ClaimLine {
                            id: format!("claim-{i}"),
                            observations: 0,
                        })
                        .collect(),
                    None,
                ),
                Some(Err(why)) => (Vec::new(), Some(why)),
                None => (Vec::new(), Some(format!("no {CLAIMS_FILE}"))),
            },
        };
        let run_record = match &sidecar {
            Part::Present(s) => s.run(),
            _ => None,
        };
        let rights = text(RIGHTS_FILE)
            .and_then(std::result::Result::ok)
            .and_then(|t| RightsExt::parse(&t).ok());
        Self {
            pack_id,
            form,
            origin,
            role,
            claims,
            claims_unread,
            run_record,
            rights,
            citation: manifest.as_deref().and_then(|m| raw_field(m, "citation")),
            target: None,
            provenance,
            sidecar,
            uses: BTreeSet::new(),
        }
    }

    /// Read a pack directory (every regular file in it, by name).
    pub fn from_dir(dir: &Path) -> Result<Self> {
        let mut files = BTreeMap::new();
        let entries = std::fs::read_dir(dir).map_err(|e| Refusal::io("list pack directory", &e))?;
        for entry in entries {
            let entry = entry.map_err(|e| Refusal::io("list pack directory", &e))?;
            if entry
                .file_type()
                .map_err(|e| Refusal::io("stat", &e))?
                .is_file()
            {
                let bytes =
                    std::fs::read(entry.path()).map_err(|e| Refusal::io("read pack file", &e))?;
                files.insert(entry.file_name().to_string_lossy().into_owned(), bytes);
            }
        }
        let name = dir.file_name().map(|n| n.to_string_lossy().into_owned());
        Ok(Self::from_files(&files, name.as_deref()))
    }

    pub fn with_target(mut self, target: PathBuf) -> Self {
        self.target = Some(target);
        self
    }

    pub fn with_use(mut self, offered: Use) -> Self {
        self.uses.insert(offered);
        self
    }

    pub fn with_run_record(mut self, run: Option<[u8; 32]>) -> Self {
        if run.is_some() {
            self.run_record = run;
        }
        self
    }

    /// The refusal a check that reads `claims` raises when they could not be read ([`Subject::claims_unread`]).
    pub fn claims_unread_refusal(&self) -> Option<Refusal> {
        self.claims_unread.as_ref().map(|why| {
            Refusal::new(
                Rule::CorpusLayout,
                format!(
                    "{}: claims unreadable ({why}), so no claim-level check can run",
                    self.pack_id
                ),
                "re-emit the pack (fchem-pack emit, or the computed-pack writer); never edit pack.bin or claims.tsv \
                 by hand",
            )
        })
    }

    /// `true` when the subject is bound for a `data/chemdb` partition: a corpus pack (every corpus role is a chemdb
    /// role), or any target inside `data/chemdb`.
    pub fn chemdb_bound(&self) -> bool {
        self.form == Form::CorpusPack || self.target.as_deref().is_some_and(is_chemdb)
    }

    /// `true` for a latent-state pack that is not offered at a `data/chemdb` target: it is bound for `data/inferred/`
    /// (§32.7 item 4; BD-557.04).
    pub fn inferred_bound(&self) -> bool {
        self.role == Some(PackRole::LatentState) && !self.target.as_deref().is_some_and(is_chemdb)
    }

    /// `true` when the subject is computed material: a computed transient, a worker trace, or a `Computed` origin.
    pub fn computed(&self) -> bool {
        matches!(self.form, Form::ComputedTransient | Form::WorkerTrace)
            || self.origin == Some(OriginClass::Computed)
    }
}

/// One check: the rule it enforces, and the findings it makes on a subject (empty when the subject passes).
pub trait Check: Send + Sync {
    fn rule(&self) -> RuleId;
    fn check(&self, subject: &Subject) -> Vec<Finding>;
}

/// The six standard checks, in rule order. NL-04 compares tiers with the licence map only when one is given.
pub fn standard_checks(licence_map: Option<LicenceMap>) -> Vec<Box<dyn Check>> {
    vec![
        Box::new(nl01::Nl01),
        Box::new(nl02::Nl02),
        Box::new(nl03::Nl03),
        Box::new(nl04::Nl04::new(licence_map)),
        Box::new(nl05::Nl05),
        Box::new(nl08::Nl08),
    ]
}

/// The registered checks: at most one per rule.
pub struct Registry {
    checks: Vec<Box<dyn Check>>,
}

impl std::fmt::Debug for Registry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.rules()).finish()
    }
}

impl Registry {
    /// An empty registry (no rule registered).
    pub fn empty() -> Self {
        Self { checks: Vec::new() }
    }

    /// The six no-laundering checks; NL-04 without a licence map (it still refuses no tier, hard rejects and
    /// restricted licences under a permissive tier).
    pub fn standard() -> Self {
        Self {
            checks: standard_checks(None),
        }
    }

    /// The six checks, NL-04 also comparing each tier with the licence map's.
    pub fn with_licence_map(map: LicenceMap) -> Self {
        Self {
            checks: standard_checks(Some(map)),
        }
    }

    /// Register checks in the order given; refuses a second check for one rule.
    pub fn from_checks(checks: Vec<Box<dyn Check>>) -> Result<Self> {
        let mut registry = Self::empty();
        for check in checks {
            registry.register(check)?;
        }
        Ok(registry)
    }

    pub fn register(&mut self, check: Box<dyn Check>) -> Result<()> {
        let rule = check.rule();
        if self.checks.iter().any(|c| c.rule() == rule) {
            return Err(Refusal::new(
                Rule::LintRule,
                format!("{} is already registered", rule.as_str()),
                "register one check per no-laundering rule",
            ));
        }
        self.checks.push(check);
        Ok(())
    }

    /// The registered rules, in registration order.
    pub fn rules(&self) -> Vec<RuleId> {
        self.checks.iter().map(|c| c.rule()).collect()
    }

    /// Keep only the named rules. Refuses an id that is not one of the six, and one that is not registered.
    pub fn select(self, ids: &[&str]) -> Result<Self> {
        let mut wanted = BTreeSet::new();
        for id in ids {
            let rule = RuleId::parse(id)?;
            if !self.checks.iter().any(|c| c.rule() == rule) {
                return Err(Refusal::new(
                    Rule::LintRule,
                    format!("{} is not registered", rule.as_str()),
                    "select from the registered rules",
                ));
            }
            wanted.insert(rule);
        }
        Ok(Self {
            checks: self
                .checks
                .into_iter()
                .filter(|c| wanted.contains(&c.rule()))
                .collect(),
        })
    }

    /// Run every registered check over the subject. Findings come back in a canonical order (rule, defect, reason),
    /// so the report does not depend on the order checks were registered in.
    pub fn run(&self, subject: &Subject) -> LintReport {
        let mut findings: Vec<Finding> =
            self.checks.iter().flat_map(|c| c.check(subject)).collect();
        findings.sort_by(|a, b| a.key().cmp(&b.key()));
        LintReport {
            pack: subject.pack_id.clone(),
            rules: self.rules(),
            findings,
        }
    }
}

/// The result of one lint run over one subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LintReport {
    pub pack: String,
    /// The rules that ran, in registration order.
    pub rules: Vec<RuleId>,
    pub findings: Vec<Finding>,
}

impl LintReport {
    /// Any finding blocks the pack (G-DATA-01).
    pub fn blocked(&self) -> bool {
        !self.findings.is_empty()
    }

    /// `Ok` when no check found anything; otherwise the first finding's refusal (canonical order).
    pub fn into_result(self) -> Result<()> {
        match self.findings.into_iter().next() {
            None => Ok(()),
            Some(f) => Err(f.refusal),
        }
    }

    pub fn for_rule(&self, rule: RuleId) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(move |f| f.rule == rule)
    }
}
