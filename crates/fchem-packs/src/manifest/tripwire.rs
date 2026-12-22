//! Month-4 tripwire (`G-DATA-18`: `PM-3`, `PM-6`), `KILL-DATA-03` / `KILL-WEDGE-09` single-event
//! disposition rules (§54.0 rules 3 and 7), and `RISK-06` proxy-transfer signal
//! (BD-124.01, BD-124.02, BD-124.04; plan §33, §34.1, §34.3, §34.7, §40.3, §40.5, §50.1, §51.1,
//! §52.2, R1P-095, NL-01, NL-05).
//!
//! Nothing here computes a property value or mints an epistemic colour: every output carries the
//! `Estimated` ceiling statement (§52.1 F3; RISK-07).

use crate::licence::{LicenseTier, parse_tier};
use crate::manifest::{TargetClass, UncertaintyStatus, parse_target, target_cells};
use crate::pack::{PackId, b3};
use crate::refusal::{Refusal, Result, Rule};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Month-4 PM-3 threshold: minimum admitted rights-cleared PCM coupon benchmarks (DSC + contact or effusivity).
pub const PCM_BENCHMARK_THRESHOLD: usize = 5;
/// Month-4 PM-6 threshold: minimum matched formulation-level evidence items.
pub const MATCHED_PAIR_THRESHOLD: usize = 1;
/// Verbatim Estimated-ceiling statement carried on every BD-124 output (RISK-07; §52.1 F3).
pub const ESTIMATED_CEILING_STATEMENT: &str =
    "Estimated ceiling in force: no model output claims Validated authority without independent anchored measurements (§6.0, §52.2 RISK-07).";

const MANIFEST_SCHEMA: &str = "fchem.tripwire-manifest.v1";

/// Origin of a candidate manifest item (NL-01, NL-05: only `Measured` enters the measured corpus).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemOrigin {
    Measured,
    SyntheticOracle,
    Computed,
}

impl ItemOrigin {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Measured => "Measured",
            Self::SyntheticOracle => "SyntheticOracle",
            Self::Computed => "Computed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Measured" => Some(Self::Measured),
            "SyntheticOracle" => Some(Self::SyntheticOracle),
            "Computed" => Some(Self::Computed),
            _ => None,
        }
    }
}

/// Two-key curation admission state (BD-121 / G-DATA-14).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CurationStatus {
    AdmittedTwoKey { resolution_id: String },
    Unadmitted,
}

/// Month-2 measurement-model audit state (§34.1, §34.7, G-DATA-99; fail-closed on `Unaudited`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuditStatus {
    Audited {
        target_class: TargetClass,
        dependence_group: String,
    },
    Unaudited,
}

/// One candidate PCM coupon benchmark entry in a month-4 tripwire manifest (`BD-124.01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PcmBenchmarkItem {
    pub item_id: String,
    pub pack_id: PackId,
    /// BD-555 physical measurement event identity: reprints sharing an event count ONCE.
    pub measurement_event_id: String,
    pub tier: LicenseTier,
    pub origin: ItemOrigin,
    pub curation: CurationStatus,
    pub audit: AuditStatus,
    pub has_dsc: bool,
    pub has_contact_or_effusivity: bool,
}

/// One candidate formulation-level entry in a month-4 tripwire manifest (`BD-124.01`, `R1P-095`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulationItem {
    pub item_id: String,
    pub formulation_id: String,
    pub pack_id: PackId,
    pub measurement_event_id: String,
    pub polymer_family: String,
    pub protocol_key: String,
    pub tier: LicenseTier,
    pub origin: ItemOrigin,
    pub curation: CurationStatus,
    pub audit: AuditStatus,
    pub uncertainty: UncertaintyStatus,
}

/// Month-4 tripwire input manifest (`fchem.tripwire-manifest.v1`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct TripwireManifest {
    pub manifest_name: String,
    pub pcm_benchmarks: Vec<PcmBenchmarkItem>,
    pub formulations: Vec<FormulationItem>,
}

fn bad_manifest(why: String) -> Refusal {
    Refusal::new(
        Rule::EmitGrammar,
        format!("tripwire manifest: {why}"),
        "supply a canonical fchem.tripwire-manifest.v1 file with non-blank tab-free fields",
    )
}

impl TripwireManifest {
    pub fn new(manifest_name: impl Into<String>) -> Self {
        Self {
            manifest_name: manifest_name.into(),
            pcm_benchmarks: Vec::new(),
            formulations: Vec::new(),
        }
    }

    /// Canonical TSV encoding (deterministic order by `item_id`).
    #[must_use]
    pub fn encode(&self) -> String {
        let mut out = format!("{MANIFEST_SCHEMA}\nname\t{}\n", self.manifest_name);
        let mut pcms = self.pcm_benchmarks.clone();
        pcms.sort_by(|a, b| a.item_id.cmp(&b.item_id));
        for p in &pcms {
            let cur = match &p.curation {
                CurationStatus::AdmittedTwoKey { resolution_id } => format!("admitted:{resolution_id}"),
                CurationStatus::Unadmitted => "unadmitted".to_owned(),
            };
            let (aud_tag, aud_a, aud_b, aud_grp) = match &p.audit {
                AuditStatus::Unaudited => ("unaudited", "-".to_owned(), "-".to_owned(), "-".to_owned()),
                AuditStatus::Audited {
                    target_class,
                    dependence_group,
                } => {
                    let (t, a, b) = target_cells(target_class);
                    (t, a, b, dependence_group.clone())
                }
            };
            out.push_str(&format!(
                "pcm\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                p.item_id,
                p.pack_id,
                p.measurement_event_id,
                p.tier,
                p.origin.as_str(),
                cur,
                aud_tag,
                aud_a,
                aud_b,
                aud_grp,
                p.has_dsc,
                p.has_contact_or_effusivity
            ));
        }
        let mut forms = self.formulations.clone();
        forms.sort_by(|a, b| a.item_id.cmp(&b.item_id));
        for f in &forms {
            let cur = match &f.curation {
                CurationStatus::AdmittedTwoKey { resolution_id } => format!("admitted:{resolution_id}"),
                CurationStatus::Unadmitted => "unadmitted".to_owned(),
            };
            let (aud_tag, aud_a, aud_b, aud_grp) = match &f.audit {
                AuditStatus::Unaudited => ("unaudited", "-".to_owned(), "-".to_owned(), "-".to_owned()),
                AuditStatus::Audited {
                    target_class,
                    dependence_group,
                } => {
                    let (t, a, b) = target_cells(target_class);
                    (t, a, b, dependence_group.clone())
                }
            };
            let unc = match f.uncertainty {
                UncertaintyStatus::Stated => "stated",
                UncertaintyStatus::Unstated => "unstated",
            };
            out.push_str(&format!(
                "formulation\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                f.item_id,
                f.formulation_id,
                f.pack_id,
                f.measurement_event_id,
                f.polymer_family,
                f.protocol_key,
                f.tier,
                f.origin.as_str(),
                cur,
                aud_tag,
                aud_a,
                aud_b,
                aud_grp,
                unc
            ));
        }
        out
    }

    pub fn decode(raw: &str) -> Result<Self> {
        let mut lines = raw.lines();
        if lines.next() != Some(MANIFEST_SCHEMA) {
            return Err(bad_manifest("missing fchem.tripwire-manifest.v1 header".into()));
        }
        let name_line = lines
            .next()
            .ok_or_else(|| bad_manifest("missing manifest name line".into()))?;
        let name = name_line
            .strip_prefix("name\t")
            .ok_or_else(|| bad_manifest("malformed manifest name line".into()))?;
        let mut out = Self::new(name);
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let c: Vec<&str> = line.split('\t').collect();
            match c.first().copied() {
                Some("pcm") if c.len() == 13 => {
                    let cur = if let Some(rid) = c[6].strip_prefix("admitted:") {
                        CurationStatus::AdmittedTwoKey {
                            resolution_id: rid.to_owned(),
                        }
                    } else if c[6] == "unadmitted" {
                        CurationStatus::Unadmitted
                    } else {
                        return Err(bad_manifest(format!("invalid curation `{}`", c[6])));
                    };
                    let audit = if c[7] == "unaudited" {
                        AuditStatus::Unaudited
                    } else {
                        AuditStatus::Audited {
                            target_class: parse_target(c[7], c[8], c[9])?,
                            dependence_group: c[10].to_owned(),
                        }
                    };
                    out.pcm_benchmarks.push(PcmBenchmarkItem {
                        item_id: c[1].to_owned(),
                        pack_id: PackId::parse(c[2])?,
                        measurement_event_id: c[3].to_owned(),
                        tier: parse_tier(c[4])
                            .ok_or_else(|| bad_manifest(format!("invalid tier `{}`", c[4])))?,
                        origin: ItemOrigin::parse(c[5])
                            .ok_or_else(|| bad_manifest(format!("invalid origin `{}`", c[5])))?,
                        curation: cur,
                        audit,
                        has_dsc: c[11]
                            .parse::<bool>()
                            .map_err(|_| bad_manifest("invalid has_dsc bool".into()))?,
                        has_contact_or_effusivity: c[12]
                            .parse::<bool>()
                            .map_err(|_| bad_manifest("invalid has_contact_or_effusivity bool".into()))?,
                    });
                }
                Some("formulation") if c.len() == 15 => {
                    let cur = if let Some(rid) = c[9].strip_prefix("admitted:") {
                        CurationStatus::AdmittedTwoKey {
                            resolution_id: rid.to_owned(),
                        }
                    } else if c[9] == "unadmitted" {
                        CurationStatus::Unadmitted
                    } else {
                        return Err(bad_manifest(format!("invalid curation `{}`", c[9])));
                    };
                    let audit = if c[10] == "unaudited" {
                        AuditStatus::Unaudited
                    } else {
                        AuditStatus::Audited {
                            target_class: parse_target(c[10], c[11], c[12])?,
                            dependence_group: c[13].to_owned(),
                        }
                    };
                    let unc = match c[14] {
                        "stated" => UncertaintyStatus::Stated,
                        "unstated" => UncertaintyStatus::Unstated,
                        other => return Err(bad_manifest(format!("invalid uncertainty `{other}`"))),
                    };
                    out.formulations.push(FormulationItem {
                        item_id: c[1].to_owned(),
                        formulation_id: c[2].to_owned(),
                        pack_id: PackId::parse(c[3])?,
                        measurement_event_id: c[4].to_owned(),
                        polymer_family: c[5].to_owned(),
                        protocol_key: c[6].to_owned(),
                        tier: parse_tier(c[7])
                            .ok_or_else(|| bad_manifest(format!("invalid tier `{}`", c[7])))?,
                        origin: ItemOrigin::parse(c[8])
                            .ok_or_else(|| bad_manifest(format!("invalid origin `{}`", c[8])))?,
                        curation: cur,
                        audit,
                        uncertainty: unc,
                    });
                }
                _ => return Err(bad_manifest(format!("unrecognized row `{line}`"))),
            }
        }
        Ok(out)
    }

    /// Canonical BLAKE3 digest `b3:<64-hex>` of the manifest.
    #[must_use]
    pub fn digest_b3(&self) -> String {
        format!("b3:{}", b3_hex(&b3(self.encode().as_bytes())))
    }

    /// Scan the live workspace `data/chemdb/` partition into a fail-closed month-4 `TripwireManifest`
    /// (`BD-124.04`). Every pack without a committed month-2 audit record (`audit_m2.tsv`) or
    /// two-key resolution record (`two_key.tsv`) is recorded fail-closed (`Unaudited` / `Unadmitted`)
    /// per §34.1 and §34.7.
    pub fn scan_workspace_chemdb(workspace_root: &Path) -> Result<Self> {
        let chemdb = workspace_root.join("data/chemdb");
        if !chemdb.is_dir() {
            return Err(Refusal::new(
                Rule::CorpusLayout,
                format!("{} is not a directory", chemdb.display()),
                "point --root at a workspace containing data/chemdb/",
            ));
        }
        let mut pack_dirs: Vec<_> = std::fs::read_dir(&chemdb)
            .map_err(|e| Refusal::io("read data/chemdb", &e))?
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.is_dir() && p.join("properties.tsv").is_file() && p.join("manifest.tsv").is_file())
            .collect();
        pack_dirs.sort();

        let mut manifest = Self::new("month4-mvc0-data-chemdb");
        for dir in pack_dirs {
            let dirname = dir
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown");
            let pack_id = PackId::parse(dirname)?;
            let props = std::fs::read_to_string(dir.join("properties.tsv"))
                .map_err(|e| Refusal::io("read properties.tsv", &e))?;
            let rights_txt = std::fs::read_to_string(dir.join("rights_ext.tsv"))
                .unwrap_or_default();
            let sidecar_txt = std::fs::read_to_string(dir.join("sidecar.tsv"))
                .unwrap_or_default();

            let tier = rights_txt
                .lines()
                .find_map(|l| l.strip_prefix("tier\t"))
                .and_then(parse_tier)
                .unwrap_or(LicenseTier::QuarantinedNoRedistribute);
            let origin = if sidecar_txt.lines().any(|l| l == "origin\tMeasured") {
                ItemOrigin::Measured
            } else {
                ItemOrigin::Computed
            };
            // Fail-closed: unless a committed two-key curation & month-2 audit file sit inside the pack,
            // items stay Unadmitted / Unaudited (§34.1, §34.7, BD-124.01).
            let curation = if dir.join("two_key.tsv").is_file() {
                CurationStatus::AdmittedTwoKey {
                    resolution_id: format!("two-key:{dirname}"),
                }
            } else {
                CurationStatus::Unadmitted
            };
            let audit = if dir.join("audit_m2.tsv").is_file() {
                AuditStatus::Audited {
                    target_class: TargetClass::IndependentEndpoint,
                    dependence_group: format!("grp:{dirname}"),
                }
            } else {
                AuditStatus::Unaudited
            };

            if pack_id.family() == "pcm" {
                let has_dsc = props.contains("DSC") || props.contains("_dsc");
                let has_contact_or_eff = props.contains("effusivity")
                    || props.contains("contact_cooling")
                    || props.contains("HotDisk")
                    || props.contains("KD2_Pro");
                manifest.pcm_benchmarks.push(PcmBenchmarkItem {
                    item_id: format!("pcm:{dirname}"),
                    pack_id: pack_id.clone(),
                    measurement_event_id: format!("event:{dirname}"),
                    tier,
                    origin,
                    curation: curation.clone(),
                    audit: audit.clone(),
                    has_dsc,
                    has_contact_or_effusivity: has_contact_or_eff,
                });
            }

            // Parse observation -> (formulation, protocol) and scalar/uncertainty rows for formulation items.
            let mut obs_map: BTreeMap<String, (String, String)> = BTreeMap::new();
            let mut claim_obs: BTreeMap<String, (String, String)> = BTreeMap::new();
            let mut claim_unc: BTreeMap<String, UncertaintyStatus> = BTreeMap::new();
            for line in props.lines() {
                let c: Vec<&str> = line.split('\t').collect();
                match c.first().copied() {
                    Some("observation") if c.len() >= 4 => {
                        obs_map.insert(c[1].to_owned(), (c[2].to_owned(), c[3].to_owned()));
                    }
                    Some("scalar") if c.len() >= 4 => {
                        claim_obs.insert(c[1].to_owned(), (c[2].to_owned(), c[3].to_owned()));
                    }
                    Some("uncertainty") if c.len() >= 3 => {
                        let st = if c[2] == "unstated" {
                            UncertaintyStatus::Unstated
                        } else {
                            UncertaintyStatus::Stated
                        };
                        claim_unc.insert(c[1].to_owned(), st);
                    }
                    _ => {}
                }
            }
            for (claim_id, (obs_id, prop_key)) in claim_obs {
                if let Some((formulation_id, proto)) = obs_map.get(&obs_id) {
                    let unc = claim_unc
                        .get(&claim_id)
                        .copied()
                        .unwrap_or(UncertaintyStatus::Unstated);
                    manifest.formulations.push(FormulationItem {
                        item_id: format!("{dirname}:{claim_id}"),
                        formulation_id: formulation_id.clone(),
                        pack_id: pack_id.clone(),
                        measurement_event_id: format!("event:{dirname}:{obs_id}:{prop_key}"),
                        polymer_family: pack_id.family().to_owned(),
                        protocol_key: format!("{proto}::{prop_key}"),
                        tier,
                        origin,
                        curation: curation.clone(),
                        audit: audit.clone(),
                        uncertainty: unc,
                    });
                }
            }
        }
        Ok(manifest)
    }
}

/// Why an individual item was excluded from G-DATA-18 totals (`BD-124.01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExcludedItem {
    pub item_id: String,
    pub kind: &'static str,
    pub reason: String,
}

/// Result of counting a [`TripwireManifest`] under G-DATA-18 (`BD-124.01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TripwireCounts {
    pub manifest_name: String,
    pub manifest_digest_b3: String,
    /// Count (a): unique admitted, audited, rights-cleared, measured PCM coupon benchmarks (DSC + contact/effusivity).
    pub admitted_pcm_benchmarks: usize,
    /// Distinct counted PCM physical measurement event IDs.
    pub counted_pcm_events: Vec<String>,
    /// Count (b): matched formulation-level evidence items (two admitted measured formulations in one
    /// polymer family under one protocol key with stated measurement uncertainty; R1P-095).
    pub matched_formulation_pairs: usize,
    /// Detailed per-item exclusion log for diagnostics and failing-case output.
    pub excluded: Vec<ExcludedItem>,
}

fn is_rights_cleared(tier: LicenseTier) -> bool {
    !matches!(tier, LicenseTier::QuarantinedNoRedistribute)
}

fn is_audited_primary(audit: &AuditStatus) -> bool {
    matches!(
        audit,
        AuditStatus::Audited {
            target_class: TargetClass::IndependentEndpoint
                | TargetClass::IndirectUnderModel { .. },
            ..
        }
    )
}

/// Count admitted PCM coupon benchmarks (a) and matched formulation-level pairs (b) fail-closed
/// (`BD-124.01`; §33, §34.1, §34.7, §50.1 G-DATA-18, R1P-095, NL-01, NL-05).
#[must_use]
pub fn count_tripwire(manifest: &TripwireManifest) -> TripwireCounts {
    let mut counted_pcm_events = BTreeSet::new();
    let mut excluded = Vec::new();

    // (a) Admitted PCM coupon benchmarks.
    for item in &manifest.pcm_benchmarks {
        if item.origin != ItemOrigin::Measured {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "pcm",
                reason: format!("origin={} excluded (NL-01/NL-05 measured only)", item.origin.as_str()),
            });
            continue;
        }
        if !is_rights_cleared(item.tier) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "pcm",
                reason: format!("tier={} quarantined/unlicensed (§33)", item.tier),
            });
            continue;
        }
        if !matches!(item.curation, CurationStatus::AdmittedTwoKey { .. }) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "pcm",
                reason: "not admitted through two-key curation (BD-121)".to_owned(),
            });
            continue;
        }
        if !is_audited_primary(&item.audit) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "pcm",
                reason: "missing month-2 primary measurement-model audit (§34.1/§34.7 fail-closed)".to_owned(),
            });
            continue;
        }
        if !(item.has_dsc && item.has_contact_or_effusivity) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "pcm",
                reason: format!(
                    "missing required thermal axes: has_dsc={} has_contact_or_effusivity={} (KILL-WEDGE-09)",
                    item.has_dsc, item.has_contact_or_effusivity
                ),
            });
            continue;
        }
        if !counted_pcm_events.insert(item.measurement_event_id.clone()) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "pcm",
                reason: format!(
                    "duplicate reprint of measurement_event_id={} (BD-555 deduplication)",
                    item.measurement_event_id
                ),
            });
        }
    }

    // (b) Matched formulation-level evidence items (R1P-095):
    // two admitted measured formulations in one polymer family measured under one protocol key with
    // stated measurement uncertainty (deduplicated by formulation_id & measurement_event_id).
    // Map (polymer_family, protocol_key) -> set of (formulation_id, measurement_event_id).
    let mut groups: BTreeMap<(String, String), BTreeMap<String, String>> = BTreeMap::new();
    let mut seen_events: BTreeSet<(String, String, String)> = BTreeSet::new();

    for item in &manifest.formulations {
        if item.origin != ItemOrigin::Measured {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "formulation",
                reason: format!("origin={} excluded (NL-01)", item.origin.as_str()),
            });
            continue;
        }
        if !is_rights_cleared(item.tier) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "formulation",
                reason: format!("tier={} quarantined/unlicensed (§33)", item.tier),
            });
            continue;
        }
        if !matches!(item.curation, CurationStatus::AdmittedTwoKey { .. }) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "formulation",
                reason: "not admitted through two-key curation (BD-121)".to_owned(),
            });
            continue;
        }
        if !is_audited_primary(&item.audit) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "formulation",
                reason: "missing month-2 measurement-model audit (§34.1/§34.7 fail-closed)".to_owned(),
            });
            continue;
        }
        if item.uncertainty != UncertaintyStatus::Stated {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "formulation",
                reason: "measurement uncertainty unstated (R1P-095 requires stated uncertainty)".to_owned(),
            });
            continue;
        }
        let ev_key = (
            item.polymer_family.clone(),
            item.protocol_key.clone(),
            item.measurement_event_id.clone(),
        );
        if !seen_events.insert(ev_key) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "formulation",
                reason: format!(
                    "duplicate measurement_event_id={} in ({}, {})",
                    item.measurement_event_id, item.polymer_family, item.protocol_key
                ),
            });
            continue;
        }
        groups
            .entry((item.polymer_family.clone(), item.protocol_key.clone()))
            .or_default()
            .entry(item.formulation_id.clone())
            .or_insert_with(|| item.measurement_event_id.clone());
    }

    let mut matched_pairs = 0usize;
    for forms in groups.values() {
        let k = forms.len();
        if k >= 2 {
            matched_pairs += k * (k - 1) / 2;
        }
    }

    TripwireCounts {
        manifest_name: manifest.manifest_name.clone(),
        manifest_digest_b3: manifest.digest_b3(),
        admitted_pcm_benchmarks: counted_pcm_events.len(),
        counted_pcm_events: counted_pcm_events.into_iter().collect(),
        matched_formulation_pairs: matched_pairs,
        excluded,
    }
}

/// §54.0 rule 7 closed list for Test Disposition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TestDisposition {
    CriterionMet,
    CriterionNotMet,
    Pending,
    Unavailable,
    OperationallyBlocked,
    NotApplicable,
    Superseded,
}

impl TestDisposition {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CriterionMet => "CriterionMet",
            Self::CriterionNotMet => "CriterionNotMet",
            Self::Pending => "Pending",
            Self::Unavailable => "Unavailable",
            Self::OperationallyBlocked => "OperationallyBlocked",
            Self::NotApplicable => "NotApplicable",
            Self::Superseded => "Superseded",
        }
    }
}

/// §54.0 rule 7 closed list for Scientific Conclusion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScientificConclusion {
    Confirmed,
    Inconclusive,
    Disproven,
}

impl ScientificConclusion {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Confirmed => "Confirmed",
            Self::Inconclusive => "Inconclusive",
            Self::Disproven => "Disproven",
        }
    }
}

/// §54.0 rule 7 closed list for Portfolio Action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortfolioAction {
    Continue,
    Shelve,
    Stop,
    Pivot,
}

impl PortfolioAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Continue => "Continue",
            Self::Shelve => "Shelve",
            Self::Stop => "Stop",
            Self::Pivot => "Pivot",
        }
    }
}

/// Why a month-4 count did not run (§54.0 rule 3 unmeasured kill disposition).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnmeasuredReason {
    /// No MVC-0 manifest available to count.
    NoManifest,
    /// The count could not run operationally.
    CountBlocked,
}

/// Whether a kill fired on a measured miss or unmeasured deadline (§54.0 rule 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KillFireKind {
    NotFired,
    MeasuredMiss,
    UnmeasuredKilled,
}

impl KillFireKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotFired => "NOT-FIRED",
            Self::MeasuredMiss => "MEASURED-MISS",
            Self::UnmeasuredKilled => "UNMEASURED-KILLED",
        }
    }
}

/// §54.0 rule 7 three-field status record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule7Status {
    pub test_disposition: TestDisposition,
    pub scientific_conclusion: ScientificConclusion,
    pub portfolio_action: PortfolioAction,
}

/// One kill-criterion record linked to the month-4 event (`KILL-DATA-03` or `KILL-WEDGE-09`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillRecord {
    pub kill_id: &'static str,
    pub fire_kind: KillFireKind,
    pub status: Rule7Status,
    pub fallback_text: String,
    pub re_entry_criterion: String,
}

/// Complete month-4 tripwire evaluation (`BD-124.02`, `G-DATA-18`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TripwireEvaluation {
    pub counts: Option<TripwireCounts>,
    pub g_data_18: Rule7Status,
    pub pm3_fired: bool,
    pub pm6_fired: bool,
    pub kill_data_03: KillRecord,
    pub kill_wedge_09: KillRecord,
    pub risk_06_proxy_transfer_warning: bool,
    pub estimated_ceiling: &'static str,
}

/// Map measured counts (or `None` when no count ran by month 4) to G-DATA-18, `KILL-DATA-03` +
/// `KILL-WEDGE-09` (one linked event), and `RISK-06` (`BD-124.02`; §54.0 rules 3 & 7).
#[must_use]
pub fn evaluate_tripwire(
    counts: Option<TripwireCounts>,
    unmeasured_reason: UnmeasuredReason,
) -> TripwireEvaluation {
    let re_entry = format!(
        "admitted rights-cleared PCM-composite benchmarks (DSC + contact or effusivity) reaching >= {PCM_BENCHMARK_THRESHOLD}"
    );
    let kd03_fallback = "KILL-DATA-03: the thermal-contact public journey runs on synthetic oracles only; lab ask sent to owner under OPEN-OWN-06 (default: accept Estimated ceiling, wet-lab spend zero).".to_owned();
    let kw09_fallback = "KILL-WEDGE-09: F-E2 unscored; G-WEDGE-01 thermal half stated as synthetic oracles and seed-v1 anchors; the thermal-contact journey capped at tooling correctness (scoped to that journey; other rows untouched).".to_owned();

    match counts {
        Some(c) => {
            let pm3_fired = c.admitted_pcm_benchmarks < PCM_BENCHMARK_THRESHOLD;
            let pm6_fired = c.matched_formulation_pairs < MATCHED_PAIR_THRESHOLD;
            let g_disp = if !pm3_fired && !pm6_fired {
                TestDisposition::CriterionMet
            } else {
                TestDisposition::CriterionNotMet
            };
            let g_action = if !pm3_fired && !pm6_fired {
                PortfolioAction::Continue
            } else {
                PortfolioAction::Shelve
            };
            let (fire_kind, kill_status) = if pm3_fired {
                (
                    KillFireKind::MeasuredMiss,
                    Rule7Status {
                        test_disposition: TestDisposition::CriterionNotMet,
                        scientific_conclusion: ScientificConclusion::Inconclusive,
                        portfolio_action: PortfolioAction::Shelve,
                    },
                )
            } else {
                (
                    KillFireKind::NotFired,
                    Rule7Status {
                        test_disposition: TestDisposition::CriterionMet,
                        scientific_conclusion: ScientificConclusion::Inconclusive,
                        portfolio_action: PortfolioAction::Continue,
                    },
                )
            };
            TripwireEvaluation {
                counts: Some(c),
                g_data_18: Rule7Status {
                    test_disposition: g_disp,
                    scientific_conclusion: ScientificConclusion::Inconclusive,
                    portfolio_action: g_action,
                },
                pm3_fired,
                pm6_fired,
                kill_data_03: KillRecord {
                    kill_id: "KILL-DATA-03",
                    fire_kind,
                    status: kill_status,
                    fallback_text: kd03_fallback,
                    re_entry_criterion: re_entry.clone(),
                },
                kill_wedge_09: KillRecord {
                    kill_id: "KILL-WEDGE-09",
                    fire_kind,
                    status: kill_status,
                    fallback_text: kw09_fallback,
                    re_entry_criterion: re_entry,
                },
                risk_06_proxy_transfer_warning: pm6_fired,
                estimated_ceiling: ESTIMATED_CEILING_STATEMENT,
            }
        }
        None => {
            let kill_disp = match unmeasured_reason {
                UnmeasuredReason::NoManifest => TestDisposition::Unavailable,
                UnmeasuredReason::CountBlocked => TestDisposition::OperationallyBlocked,
            };
            let kill_status = Rule7Status {
                test_disposition: kill_disp,
                scientific_conclusion: ScientificConclusion::Inconclusive,
                portfolio_action: PortfolioAction::Shelve,
            };
            TripwireEvaluation {
                counts: None,
                g_data_18: Rule7Status {
                    test_disposition: TestDisposition::Pending,
                    scientific_conclusion: ScientificConclusion::Inconclusive,
                    portfolio_action: PortfolioAction::Shelve,
                },
                pm3_fired: true,
                pm6_fired: true,
                kill_data_03: KillRecord {
                    kill_id: "KILL-DATA-03",
                    fire_kind: KillFireKind::UnmeasuredKilled,
                    status: kill_status,
                    fallback_text: kd03_fallback,
                    re_entry_criterion: re_entry.clone(),
                },
                kill_wedge_09: KillRecord {
                    kill_id: "KILL-WEDGE-09",
                    fire_kind: KillFireKind::UnmeasuredKilled,
                    status: kill_status,
                    fallback_text: kw09_fallback,
                    re_entry_criterion: re_entry,
                },
                risk_06_proxy_transfer_warning: true,
                estimated_ceiling: ESTIMATED_CEILING_STATEMENT,
            }
        }
    }
}

/// Validate §54.0 rule 3 & rule 7 invariants on a [`TripwireEvaluation`] (`BD-124.02`).
///
/// Rejects:
/// - `KILL-DATA-03` and `KILL-WEDGE-09` carrying unequal status or fire-kind values (must be one event);
/// - any fired kill carrying `Continue` or an empty fallback text;
/// - any kill carrying `Disproven`;
/// - `UnmeasuredKilled` carrying `Pending`, `NotApplicable`, `Superseded`, `CriterionMet`, or `CriterionNotMet`;
/// - an unrun count (`counts == None`) carrying `CriterionMet`.
pub fn validate_tripwire_evaluation(eval: &TripwireEvaluation) -> Result<()> {
    let refuse = |why: &str| {
        Err(Refusal::new(
            Rule::EmitGrammar,
            format!("tripwire evaluation rule-7 violation: {why}"),
            "produce the evaluation through evaluate_tripwire() obeying §54.0 rules 3 and 7",
        ))
    };
    if eval.counts.is_none() && eval.g_data_18.test_disposition == TestDisposition::CriterionMet {
        return refuse("unrun count cannot record G-DATA-18 CriterionMet (G-VV-100)");
    }
    if eval.kill_data_03.fire_kind != eval.kill_wedge_09.fire_kind
        || eval.kill_data_03.status != eval.kill_wedge_09.status
    {
        return refuse("KILL-DATA-03 and KILL-WEDGE-09 must carry identical fire_kind and status (one event)");
    }
    for k in [&eval.kill_data_03, &eval.kill_wedge_09] {
        if k.status.scientific_conclusion == ScientificConclusion::Disproven {
            return refuse("kill record must never record ScientificConclusion::Disproven (§54.0 rule 7)");
        }
        match k.fire_kind {
            KillFireKind::NotFired => {
                if k.status.portfolio_action != PortfolioAction::Continue
                    || k.status.test_disposition != TestDisposition::CriterionMet
                {
                    return refuse("unfired kill must carry CriterionMet and Continue");
                }
            }
            KillFireKind::MeasuredMiss => {
                if k.status.portfolio_action == PortfolioAction::Continue {
                    return refuse("fired MEASURED-MISS kill must not carry PortfolioAction::Continue");
                }
                if k.fallback_text.trim().is_empty() {
                    return refuse("fired MEASURED-MISS kill must state its fallback text");
                }
                if k.status.test_disposition != TestDisposition::CriterionNotMet {
                    return refuse("MEASURED-MISS kill must carry CriterionNotMet");
                }
            }
            KillFireKind::UnmeasuredKilled => {
                if k.status.portfolio_action == PortfolioAction::Continue {
                    return refuse("fired UNMEASURED-KILLED kill must not carry PortfolioAction::Continue");
                }
                if k.fallback_text.trim().is_empty() {
                    return refuse("fired UNMEASURED-KILLED kill must state its fallback text");
                }
                if !matches!(
                    k.status.test_disposition,
                    TestDisposition::Unavailable | TestDisposition::OperationallyBlocked
                ) {
                    return refuse(
                        "UNMEASURED-KILLED must carry Unavailable or OperationallyBlocked (never Pending/NotApplicable/Superseded)",
                    );
                }
            }
        }
    }
    Ok(())
}

fn b3_hex(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(64);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}
