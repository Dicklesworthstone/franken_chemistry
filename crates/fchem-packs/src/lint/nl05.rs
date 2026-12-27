//! NL-05 (§7.4, §32.7 item 4, §32.8, §36.8; INV-DATA-94, INV-DATA-160; G-DATA-02 A-9; L4 and L17 of §7.5): the
//! lineage walk. `data/chemdb` holds measured, measured-derived or reference data only; every record's chain reaches a
//! typed root.
//!
//! The walk keys on the typed root and the typed step kinds, never on a provenance label (the renamed-string planted
//! form, §32.10): labels are carried for people and never read here.
//!
//! - Refused with `FCHEM-DATA-ROLE-DESTINATION` (§29.6 DATA row; §32.8 NL-05 row): a chain rooted in a `RunReceipt`
//!   (any computed or virtual output), a virtual specimen or a Shadow world; a chain carrying a forward-prediction or
//!   latent-state step; a claim with no chain to a typed root (`SecondaryCompilation`, INV-DATA-160).
//! - Refused as `claims-unreadable` (`Rule::CorpusLayout`, uncatalogued): claims that cannot be read (a corrupt or
//!   absent `pack.bin`), since coverage cannot be shown over an empty list.
//! - Each claim bound for `data/inferred/` ([`Subject::inferred_bound`]) needs a covering chain with a typed
//!   `LatentStateInference` step (§32.7 item 4). Supporting acquisition chains need no such step. All roots and
//!   forward-prediction steps are judged as above, and a `data/chemdb` target also bars any latent-state step.
//! - Admitted: a lab-acquisition root whose chain holds acquisition, correction or extraction steps and any run or fit
//!   receipt: "a run, fit or extraction receipt on the chain is not itself a refusal" (§32.8; INV-DATA-94).
//!
//! **M0 types (BD-053.04 step 5 default).** No typed root type existed for the walk, so this module declares the
//! minimal ones: [`RootKind`] is `LabAcquisition` plus the three refused kinds, and [`StepKind`] the step and receipt
//! kinds the walk distinguishes. BD-557 (M1) replaces them with the three `ChainRoot` kinds (`LabAcquisition`,
//! `ReportedEvent`, `EvaluatedReference`, in this crate) and fchem-specimen's `ProvenanceStep` with its six
//! `TransformRole`s. Until then a chain whose root is not a lab acquisition is not admitted to `data/chemdb` (fail
//! closed; no OPEN item, per the bead).
//!
//! Chains travel with the pack as its `provenance_ext` (§32.11), schema `fchem.provenance-ext.v1`:
//!
//! ```text
//! fchem.provenance-ext.v1
//! chain   *                                    (every claim of the pack) or claim:<hex64> (one fs-matdb claim id,
//!                                              or a constitutive pack's model-card content hash)
//! root    lab-acquisition  b3:<hex64>  <label> (or: root none - <label> for a rootless value)
//! step    fit-receipt      b3:<hex64>  <label>
//! ```

use super::{Check, Defect, Finding, Part, RuleId, Subject};
use crate::pack::{hex, parse_hex32};
use crate::refusal::{Refusal, Result, Rule};

/// The M0 typed root kinds (BD-557 replaces this with `ChainRoot`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RootKind {
    /// A lab acquisition: raw payload from an instrument on a real specimen (§35).
    LabAcquisition,
    /// A run receipt: any computed or virtual output.
    RunReceipt,
    /// A virtual specimen (§24.1).
    VirtualSpecimen,
    /// A Shadow world (Shadow Lab, §25).
    ShadowWorld,
}

impl RootKind {
    pub const ALL: [Self; 4] = [
        Self::LabAcquisition,
        Self::RunReceipt,
        Self::VirtualSpecimen,
        Self::ShadowWorld,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LabAcquisition => "lab-acquisition",
            Self::RunReceipt => "run-receipt",
            Self::VirtualSpecimen => "virtual-specimen",
            Self::ShadowWorld => "shadow-world",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == text)
    }
}

/// The M0 step and receipt kinds (BD-557 replaces this with `ProvenanceStep` and its `TransformRole`s).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StepKind {
    Acquisition,
    InstrumentCorrection,
    ObservableExtraction,
    /// A run receipt on the chain (software that processed a measurement).
    RunReceipt,
    /// A fit receipt on the chain (a `FitReceipt`-backed extraction).
    FitReceipt,
    /// A forward prediction (any rung output, §36.8): never in `data/chemdb`.
    ForwardPrediction,
    /// A latent-state inference (§36.8): `data/inferred/` only, never `data/chemdb`.
    LatentStateInference,
}

impl StepKind {
    pub const ALL: [Self; 7] = [
        Self::Acquisition,
        Self::InstrumentCorrection,
        Self::ObservableExtraction,
        Self::RunReceipt,
        Self::FitReceipt,
        Self::ForwardPrediction,
        Self::LatentStateInference,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Acquisition => "acquisition",
            Self::InstrumentCorrection => "instrument-correction",
            Self::ObservableExtraction => "observable-extraction",
            Self::RunReceipt => "run-receipt",
            Self::FitReceipt => "fit-receipt",
            Self::ForwardPrediction => "forward-prediction",
            Self::LatentStateInference => "latent-state-inference",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == text)
    }

    /// The two step kinds that bar `data/chemdb` whatever the root.
    pub const fn bars_chemdb(self) -> bool {
        matches!(self, Self::ForwardPrediction | Self::LatentStateInference)
    }
}

/// A typed root: its kind and the content hash of its record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChainRoot {
    pub kind: RootKind,
    pub record: [u8; 32],
}

/// One step: its kind, the content hash of its record, and a label the walk never reads.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProvenanceStep {
    pub kind: StepKind,
    pub record: [u8; 32],
    pub label: String,
}

/// Which claims of a pack a chain is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClaimSelector {
    /// Every claim of the pack (M0: one origin and one source per pack).
    Every,
    /// One fs-matdb claim id.
    Claim([u8; 32]),
}

/// A provenance chain: its claims, its root (`None` for a rootless value), the root's label, and its steps in order.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProvenanceChain {
    pub claims: ClaimSelector,
    pub root: Option<ChainRoot>,
    pub root_label: String,
    pub steps: Vec<ProvenanceStep>,
}

fn role_destination(why: String) -> Refusal {
    Refusal::new(
        Rule::RoleDestination,
        why,
        "data/chemdb admits only chains from a lab-acquisition root through acquisition, correction and extraction \
         steps (run and fit receipts allowed); keep computed, virtual, Shadow, predicted and inferred values in \
         ledger/computed or data/inferred",
    )
}

/// Walk one chain. `Ok` admits it to `data/chemdb`; `Err` names the defect class and the
/// `FCHEM-DATA-ROLE-DESTINATION` refusal. The root is checked before the steps; labels are never read.
pub fn walk(chain: &ProvenanceChain) -> std::result::Result<(), (Defect, Refusal)> {
    walk_with(chain, StepKind::bars_chemdb)
}

/// Walk one chain of a latent-state pack bound for `data/inferred/`: as [`walk`], but latent-state steps are what the
/// partition holds.
pub fn walk_inferred(chain: &ProvenanceChain) -> std::result::Result<(), (Defect, Refusal)> {
    walk_with(chain, |kind| kind == StepKind::ForwardPrediction)
}

fn walk_with(
    chain: &ProvenanceChain,
    bars: impl Fn(StepKind) -> bool,
) -> std::result::Result<(), (Defect, Refusal)> {
    let defect = match chain.root.map(|r| r.kind) {
        None => Some(Defect::Rootless),
        Some(RootKind::LabAcquisition) => None,
        Some(RootKind::RunReceipt) => Some(Defect::RunRooted),
        Some(RootKind::VirtualSpecimen) => Some(Defect::VirtualRooted),
        Some(RootKind::ShadowWorld) => Some(Defect::ShadowRooted),
    };
    if let Some(defect) = defect {
        let kind = chain.root.map_or("no", |r| r.kind.as_str());
        return Err((
            defect,
            role_destination(format!(
                "a chain with {kind} root cannot enter data/chemdb (NL-05, INV-DATA-160)"
            )),
        ));
    }
    if let Some((i, step)) = chain.steps.iter().enumerate().find(|(_, s)| bars(s.kind)) {
        let defect = match step.kind {
            StepKind::ForwardPrediction => Defect::ForwardPredictionStep,
            _ => Defect::LatentStateStep,
        };
        return Err((
            defect,
            role_destination(format!(
                "step {i} of a lab-rooted chain is a {} step (NL-05, §36.8)",
                step.kind.as_str()
            )),
        ));
    }
    Ok(())
}

/// The `fchem.provenance-ext.v1` extension: the chains of a pack's claims.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProvenanceExt {
    pub chains: Vec<ProvenanceChain>,
}

impl ProvenanceExt {
    pub const SCHEMA: &'static str = "fchem.provenance-ext.v1";

    pub fn encode(&self) -> String {
        let mut out = format!("{}\n", Self::SCHEMA);
        for chain in &self.chains {
            match chain.claims {
                ClaimSelector::Every => out.push_str("chain\t*\n"),
                ClaimSelector::Claim(id) => out.push_str(&format!("chain\tclaim:{}\n", hex(&id))),
            }
            match chain.root {
                None => out.push_str(&format!("root\tnone\t-\t{}\n", chain.root_label)),
                Some(r) => out.push_str(&format!(
                    "root\t{}\tb3:{}\t{}\n",
                    r.kind.as_str(),
                    hex(&r.record),
                    chain.root_label
                )),
            }
            for step in &chain.steps {
                out.push_str(&format!(
                    "step\t{}\tb3:{}\t{}\n",
                    step.kind.as_str(),
                    hex(&step.record),
                    step.label
                ));
            }
        }
        out
    }

    /// Parse canonical text. Refuses an unknown root or step kind, a malformed digest or selector, a label with a
    /// control character, a chain without its root line, and any text whose re-encoding differs.
    pub fn parse(text: &str) -> Result<Self> {
        let bad = |why: String| {
            role_destination(format!(
                "provenance_ext is malformed ({why}), so no chain reaches a typed root"
            ))
        };
        let mut lines = text.lines();
        if lines.next() != Some(Self::SCHEMA) {
            return Err(bad("wrong schema line".into()));
        }
        let digest = |cell: &str| {
            cell.strip_prefix("b3:")
                .and_then(parse_hex32)
                .ok_or_else(|| bad(format!("digest {cell:?}")))
        };
        let label = |cell: &str| {
            if cell.chars().any(char::is_control) {
                Err(bad(format!("label {cell:?} holds a control character")))
            } else {
                Ok(cell.to_owned())
            }
        };
        let mut chains: Vec<ProvenanceChain> = Vec::new();
        let mut expect_root = false;
        for line in lines {
            let cells: Vec<&str> = line.split('\t').collect();
            match cells.as_slice() {
                ["chain", selector] => {
                    if expect_root {
                        return Err(bad("a chain without its root line".into()));
                    }
                    let claims = match *selector {
                        "*" => ClaimSelector::Every,
                        s => ClaimSelector::Claim(
                            s.strip_prefix("claim:")
                                .and_then(parse_hex32)
                                .ok_or_else(|| bad(format!("selector {s:?}")))?,
                        ),
                    };
                    chains.push(ProvenanceChain {
                        claims,
                        root: None,
                        root_label: String::new(),
                        steps: Vec::new(),
                    });
                    expect_root = true;
                }
                ["root", kind, record, text_label] if expect_root => {
                    let chain = chains.last_mut().ok_or_else(|| bad("root".into()))?;
                    chain.root = match (*kind, *record) {
                        ("none", "-") => None,
                        (k, r) => Some(ChainRoot {
                            kind: RootKind::parse(k)
                                .ok_or_else(|| bad(format!("root kind {k:?}")))?,
                            record: digest(r)?,
                        }),
                    };
                    chain.root_label = label(text_label)?;
                    expect_root = false;
                }
                ["step", kind, record, text_label] if !expect_root && !chains.is_empty() => {
                    let step = ProvenanceStep {
                        kind: StepKind::parse(kind)
                            .ok_or_else(|| bad(format!("step kind {kind:?}")))?,
                        record: digest(record)?,
                        label: label(text_label)?,
                    };
                    if let Some(chain) = chains.last_mut() {
                        chain.steps.push(step);
                    }
                }
                _ => return Err(bad(format!("line {line:?}"))),
            }
        }
        if expect_root {
            return Err(bad("a chain without its root line".into()));
        }
        let ext = Self { chains };
        if ext.encode() != text {
            return Err(bad("not in canonical form".into()));
        }
        Ok(ext)
    }
}

/// The NL-05 check: every chemdb-bound pack's claims are each covered by a chain, and every chain walks to an
/// admitted root.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nl05;

impl Check for Nl05 {
    fn rule(&self) -> RuleId {
        RuleId::Nl05
    }

    fn check(&self, s: &Subject) -> Vec<Finding> {
        if !s.chemdb_bound() {
            return Vec::new();
        }
        let finding = |defect, refusal| Finding::new(RuleId::Nl05, s, defect, refusal);
        let mut out = Vec::new();
        // Coverage needs the claims: unreadable claims are a finding, never an empty list a `*` chain covers.
        if let Some(refusal) = s.claims_unread_refusal() {
            out.push(finding(Defect::ClaimsUnreadable, refusal));
        }
        let ext = match &s.provenance {
            Part::Present(ext) => ext,
            Part::Absent => {
                out.push(finding(
                    Defect::Rootless,
                    role_destination(format!(
                        "{}: no provenance_ext, so no claim's chain reaches a typed root (INV-DATA-160)",
                        s.pack_id
                    )),
                ));
                return out;
            }
            Part::Malformed(why) => {
                out.push(finding(
                    Defect::Rootless,
                    role_destination(format!("{}: {why}", s.pack_id)),
                ));
                return out;
            }
        };
        let claims = s.claims_unread.is_none().then_some(s.claims.as_slice());
        out.extend(
            chain_findings(&s.pack_id, &ext.chains, claims, s.inferred_bound())
                .into_iter()
                .map(|(defect, refusal)| finding(defect, refusal)),
        );
        out
    }
}

/// Recheck the same provenance on the already verified bytes during a corpus
/// scan. The on-disk role must not confer inference status by itself.
pub(crate) fn chain_findings(
    pack_id: &str,
    chains: &[ProvenanceChain],
    claims: Option<&[super::ClaimLine]>,
    inferred: bool,
) -> Vec<(Defect, Refusal)> {
    let mut out = Vec::new();
    let walk = if inferred { walk_inferred } else { walk };
    // Presence means a chain covers this selector. Its flag records
    // whether at least one such chain contains an inference.
    let mut every = None;
    let mut individual = std::collections::BTreeMap::new();
    for chain in chains {
        let flag = match chain.claims {
            ClaimSelector::Every => every.get_or_insert(false),
            ClaimSelector::Claim(id) => individual.entry(hex(&id)).or_insert(false),
        };
        *flag |= inferred
            && chain
                .steps
                .iter()
                .any(|s| s.kind == StepKind::LatentStateInference);
        if let Err((defect, mut refusal)) = walk(chain) {
            refusal.reason = format!("{pack_id}: {}", refusal.reason);
            out.push((defect, refusal));
        }
    }
    let Some(claims) = claims else {
        return out;
    };
    for claim in claims {
        let own = individual.get(&claim.id);
        if every.is_none() && own.is_none() {
            out.push((
                Defect::Rootless,
                role_destination(format!(
                    "{}: claim {} has no chain (INV-DATA-160)",
                    pack_id, claim.id
                )),
            ));
        } else if inferred && every != Some(true) && own != Some(&true) {
            out.push((
                Defect::MissingInference,
                role_destination(format!(
                    "{}: claim {} has no latent-state-inference step on a covering chain (INV-DATA-161)",
                    pack_id, claim.id
                )),
            ));
        }
    }
    if chains.is_empty() && claims.is_empty() {
        out.push((
            Defect::Rootless,
            role_destination(format!("{pack_id}: provenance_ext holds no chain")),
        ));
    } else if inferred && claims.is_empty() && every != Some(true) {
        out.push((
            Defect::MissingInference,
            role_destination(format!(
                "{pack_id}: no latent-state-inference step covering the inferred pack (INV-DATA-161)"
            )),
        ));
    }
    out
}
