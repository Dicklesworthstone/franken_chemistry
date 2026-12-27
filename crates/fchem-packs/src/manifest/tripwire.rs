//! Month-4 tripwire (`G-DATA-18`: `PM-3`, `PM-6`), `KILL-DATA-03` / `KILL-WEDGE-09` single-event
//! disposition rules (§54.0 rules 3 and 7), and `RISK-06` proxy-transfer signal
//! (BD-124.01, BD-124.02, BD-124.04; plan §33, §34.1, §34.3, §34.7, §40.3, §40.5, §50.1, §51.1,
//! §52.2, R1P-095, NL-01, NL-05).
//!
//! Nothing here computes a property value or mints an epistemic colour: every output carries the
//! `Estimated` ceiling statement (§52.1 F3; RISK-07).

use crate::identity::curation::{Pair, TwoKeyExtraction};
use crate::identity::{SourceWorkId, Specimen};
use crate::licence::{LicenseTier, parse_tier};
use crate::manifest::{
    MvcManifest, TargetClass, TypedRoot, UncertaintyStatus, parse_target, target_cells,
};
use crate::pack::{PackId, PackKind, b3, hex};
use crate::refusal::{Refusal, Result, Rule};
use crate::rights::narrower_tier;
use crate::seal::{Partition, SealedCorpus};
use fchem_claim::origin::OriginClass;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Month-4 PM-3 threshold: minimum admitted rights-cleared PCM coupon benchmarks (DSC + contact or effusivity).
pub const PCM_BENCHMARK_THRESHOLD: usize = 5;
/// Month-4 PM-6 threshold: minimum matched formulation-level evidence items.
pub const MATCHED_PAIR_THRESHOLD: usize = 1;
/// Verbatim Estimated-ceiling statement carried on every BD-124 output (RISK-07; §52.1 F3).
pub const ESTIMATED_CEILING_STATEMENT: &str =
    "Estimated ceiling in force: no model output claims Validated authority without independent anchored measurements (§6.0, §52.2 RISK-07).";

/// The property keys of contact or effusivity data: the `contact` family of `registries/property_keys.toml`.
pub const CONTACT_KEYS: [&str; 3] = ["effusivity", "contact_temperature", "contact_heat_flux"];
/// Where a workspace keeps the records that admit a claim to MVC-0, outside the sealed packs: `*.manifest.tsv`
/// ([`MvcManifest`]) and `*.extractions.tsv` ([`TwoKeyExtraction`] rows, each two in a row being one two-key pair).
pub const RECORDS_DIR: &str = "data/mvc0-manifest";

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
    /// When DSC is present, this axis must belong to a specimen with DSC.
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

fn bad_record(why: String) -> Refusal {
    Refusal::new(
        Rule::EmitGrammar,
        format!("{RECORDS_DIR}: {why}"),
        "rewrite the MVC rows against the current SEAL, and give each two-key pair its two readings in a row",
    )
}

fn tripwire_field(value: &str, label: &str) -> Result<()> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err(bad_manifest(format!("invalid {label}")));
    }
    Ok(())
}

fn validate_evidence(
    item: &str,
    event: &str,
    curation: &CurationStatus,
    audit: &AuditStatus,
) -> Result<()> {
    tripwire_field(item, "item id")?;
    tripwire_field(event, "measurement event")?;
    if let CurationStatus::AdmittedTwoKey { resolution_id } = curation {
        super::field(resolution_id, "resolution id")?;
    }
    if let AuditStatus::Audited {
        target_class,
        dependence_group,
    } = audit
    {
        super::field(dependence_group, "dependence group")?;
        if let TargetClass::IndirectUnderModel {
            equation,
            assumptions,
        } = target_class
        {
            super::field(equation, "equation")?;
            super::field(assumptions, "assumptions")?;
        }
    }
    Ok(())
}

impl TripwireManifest {
    pub fn new(manifest_name: impl Into<String>) -> Self {
        Self {
            manifest_name: manifest_name.into(),
            pcm_benchmarks: Vec::new(),
            formulations: Vec::new(),
        }
    }

    fn validate(&self) -> Result<()> {
        tripwire_field(&self.manifest_name, "manifest name")?;
        // Each section is keyed and canonically ordered by item id.
        let mut ids = BTreeSet::new();
        for p in &self.pcm_benchmarks {
            if !ids.insert(&p.item_id) {
                return Err(bad_manifest("duplicate PCM benchmark item id".to_owned()));
            }
            if p.pack_id.family() != "pcm" {
                return Err(bad_manifest(format!(
                    "non-PCM benchmark pack {}",
                    p.pack_id
                )));
            }
            validate_evidence(&p.item_id, &p.measurement_event_id, &p.curation, &p.audit)?;
        }
        ids.clear();
        for f in &self.formulations {
            if !ids.insert(&f.item_id) {
                return Err(bad_manifest("duplicate formulation item id".to_owned()));
            }
            validate_evidence(&f.item_id, &f.measurement_event_id, &f.curation, &f.audit)?;
            tripwire_field(&f.formulation_id, "formulation id")?;
            tripwire_field(&f.protocol_key, "protocol key")?;
            if f.polymer_family != f.pack_id.family() {
                return Err(bad_manifest(format!("family disagrees with {}", f.pack_id)));
            }
        }
        Ok(())
    }

    /// Canonical v1 TSV for a valid manifest. Invalid in-memory fields produce
    /// no bytes. Use [`Self::try_encode`] for the typed refusal.
    #[must_use]
    pub fn encode(&self) -> String {
        self.try_encode().unwrap_or_default()
    }

    /// Canonical TSV in item-id order.
    ///
    /// # Errors
    /// A required field is missing, would change row boundaries, or contradicts its pack.
    pub fn try_encode(&self) -> Result<String> {
        self.validate()?;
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
        Ok(out)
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
                        if c[8..11] != ["-", "-", "-"] {
                            return Err(bad_manifest("unaudited PCM row carries metadata".into()));
                        }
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
                        if c[11..14] != ["-", "-", "-"] {
                            return Err(bad_manifest("unaudited formulation carries metadata".into()));
                        }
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
        out.validate()?;
        Ok(out)
    }

    /// Canonical BLAKE3 digest `b3:<64-hex>`, or no digest for invalid input.
    #[must_use]
    pub fn digest_b3(&self) -> String {
        self.try_digest_b3().unwrap_or_default()
    }

    fn try_digest_b3(&self) -> Result<String> {
        let raw = self.try_encode()?;
        Ok(format!("b3:{}", b3_hex(&b3(raw.as_bytes()))))
    }

    /// The month-4 manifest of a workspace's sealed `data/chemdb/` and the records in [`RECORDS_DIR`] (`BD-124.04`).
    /// A claim that those records do not admit is listed as `Unadmitted` and `Unaudited`, and never counts (§34.1,
    /// §34.7). Nothing in a pack directory can admit its own claims. A record that admits a claim its pack does not
    /// have refuses, so no evidence is lost to a misspelt claim id.
    pub fn scan_workspace_chemdb(workspace_root: &Path) -> Result<Self> {
        let chemdb = workspace_root.join("data/chemdb");
        if !chemdb.is_dir() {
            return Err(Refusal::new(
                Rule::CorpusLayout,
                format!("{} is not a directory", chemdb.display()),
                "point --root at a workspace containing data/chemdb/",
            ));
        }
        let corpus = SealedCorpus::scan(&chemdb, Partition::Root)?;
        corpus.check_seal_file()?;
        let mut records = admitted_claims(workspace_root, &corpus)?;

        let mut manifest = Self::new("month4-mvc0-data-chemdb");
        let mut pcm_events = Vec::new();
        let mut formulation_witnesses = Vec::new();
        let mut event_properties = BTreeMap::new();
        for (pack_id, pack) in &corpus.packs {
            if pack.composite.kind != PackKind::MaterialTsvV1 {
                continue;
            }
            let (declarations, props) = pack.material_source()?;
            let origin = match pack.composite.origin {
                OriginClass::Measured => ItemOrigin::Measured,
                _ => ItemOrigin::Computed,
            };

            let mut observations = BTreeMap::new();
            let mut scalars = Vec::new();
            let mut stated = BTreeSet::new();
            for line in props.lines() {
                match line.split('\t').collect::<Vec<_>>()[..] {
                    ["observation", id, specimen, method, ..] => {
                        observations.insert(id, (specimen, method));
                    }
                    ["scalar", claim, observation, property, ..] => {
                        scalars.push((claim, observation, property));
                    }
                    ["uncertainty", claim, kind, ..] if kind != "unstated" => {
                        stated.insert(claim);
                    }
                    _ => {}
                }
            }

            let mut claims = Vec::new();
            for (claim, observation, raw_property) in scalars {
                // Manifest v2/v3 can rename a source key. Classify and compare
                // events by the property the compiled claim actually measures.
                let property = declarations
                    .properties
                    .get(raw_property)
                    .map_or(raw_property, String::as_str);
                // A scalar can summarize several observations. It still names
                // one claim and one physical event, never one item per reference.
                let mut links = observation.split(',').map(|id| {
                    observations.get(id).copied().ok_or_else(|| {
                        bad_record(format!(
                            "{pack_id} {claim} refers to missing observation {id}"
                        ))
                    })
                });
                let Some(first) = links.next() else {
                    return Err(bad_record(format!("{pack_id} {claim} has no observations")));
                };
                let first = first?;
                let mut uniform = true;
                for link in links {
                    uniform &= link? == first;
                }
                let (specimen, method) = if uniform {
                    first
                } else if records.contains_key(&(pack_id.clone(), claim.to_owned())) {
                    return Err(bad_record(format!(
                        "the MVC row {pack_id} {claim} combines different specimens or methods"
                    )));
                } else {
                    // Keep the unadmitted row visible without assigning it to
                    // any individual specimen or method.
                    ("unresolved", "unresolved")
                };
                let record = records
                    .remove(&(pack_id.clone(), claim.to_owned()))
                    .unwrap_or_else(|| {
                        ClaimRecord::missing(format!("event:{pack_id}:{observation}:{property}"))
                    });
                // An admitted formulation needs stated uncertainty in both
                // the sealed observation and its MVC row. Pair agreement
                // already checks the declarations of the two curators.
                let has_uncertainty = stated.contains(claim)
                    && record.mvc_uncertainty != Some(UncertaintyStatus::Unstated);
                let contact = CONTACT_KEYS.contains(&property);
                // A contact observation can mention a DSC run in its method.
                // It still measures only one property (§30.9).
                let dsc = !contact && is_dsc(method, property);
                // The same measurement may be reprinted with different method
                // wording. It cannot supply two different properties (§30.9).
                if is_audited_primary(&record.audit) {
                    let axis = (pack_id.family() == "pcm" && (dsc || contact)).then_some(contact);
                    if let Some((previous, old_axis)) =
                        event_properties.insert(record.event.clone(), (property.to_owned(), axis))
                        && previous != property
                    {
                        let conflict = match (old_axis, axis) {
                            (Some(a), Some(b)) if a != b => "DSC and contact".to_owned(),
                            _ => format!("distinct properties {previous} and {property}"),
                        };
                        return Err(bad_record(format!(
                            "the MVC row {pack_id} {claim} uses one event for {conflict}"
                        )));
                    }
                }
                // A second measurement of the very same coupon cannot
                // establish a second formulation under a new pack label.
                // Only rows eligible for (b) can connect two formulations.
                if let Some((work, identity)) = &record.reported_specimen
                    && origin == ItemOrigin::Measured
                    && is_rights_cleared(pack.rights.tier)
                    && is_audited_primary(&record.audit)
                    && has_uncertainty
                {
                    let scope = matches!(identity, Specimen::Label(_)).then_some(*work);
                    formulation_witnesses.push((
                        manifest.formulations.len(),
                        (pack_id.family().to_owned(), scope, identity.clone()),
                    ));
                }
                claims.push((specimen, dsc, contact, record.clone()));
                manifest.formulations.push(FormulationItem {
                    item_id: format!("{pack_id}:{claim}"),
                    formulation_id: specimen.to_owned(),
                    pack_id: pack_id.clone(),
                    measurement_event_id: record.event,
                    polymer_family: pack_id.family().to_owned(),
                    // Only admitted rows have a two-key protocol. Reports can
                    // reword the raw method, but cannot create another protocol.
                    protocol_key: format!(
                        "{}::{property}",
                        record.reported_protocol.as_deref().unwrap_or(method)
                    ),
                    tier: pack.rights.tier,
                    origin,
                    curation: record.curation,
                    audit: record.audit,
                    uncertainty: if has_uncertainty {
                        UncertaintyStatus::Stated
                    } else {
                        UncertaintyStatus::Unstated
                    },
                });
            }

            if let Some((_, claim)) = records.keys().find(|(p, _)| p == pack_id) {
                return Err(bad_record(format!(
                    "the MVC row {pack_id} {claim} names a claim the pack does not have"
                )));
            }

            if pack_id.family() == "pcm" {
                // A benchmark rests on the pack's admitted claims alone. A pack that has none is listed with all of
                // its claims, unadmitted.
                let admits =
                    |(_, _, _, r): &(&str, bool, bool, ClaimRecord)| is_audited_primary(&r.audit);
                let admitted = claims.iter().any(admits);
                if admitted {
                    claims.retain(admits);
                    // One pack label cannot pool two identified coupons. Labels
                    // in a publication, unlike SpecimenIds, are local to that
                    // first report and may be renamed by another publication.
                    let mut reported = BTreeMap::new();
                    for (specimen, dsc, contact, record) in &claims {
                        if !(*dsc || *contact) {
                            continue;
                        }
                        if let Some((work, identity)) = &record.reported_specimen {
                            let scope = match identity {
                                Specimen::Identified(_) => None,
                                Specimen::Label(_) => Some(work),
                            };
                            if let Some(other) = reported.insert((*specimen, scope), identity)
                                && other != identity
                            {
                                return Err(bad_record(format!(
                                    "{pack_id}: conflicting specimen identities for coupon {specimen:?}"
                                )));
                            }
                        }
                    }
                }
                // A pack is at most one benchmark. Two incomplete coupons cannot supply each other's
                // thermal axes, or connect a complete coupon to an unrelated reprint.
                let mut axes = BTreeMap::new();
                for &(specimen, dsc, contact, _) in &claims {
                    let pair = axes.entry(specimen).or_insert((false, false));
                    pair.0 |= dsc;
                    pair.1 |= contact;
                }
                if axes.values().any(|&(dsc, contact)| dsc && contact) {
                    claims.retain(|&(specimen, dsc, contact, _)| {
                        (dsc || contact) && axes[specimen] == (true, true)
                    });
                } else if axes.values().any(|&(dsc, _)| dsc) {
                    // Report DSC with no matching contact. Individual formulation claims remain intact.
                    claims.retain(|&(_, dsc, _, _)| dsc);
                }
                let events: BTreeSet<&String> =
                    claims.iter().map(|(_, _, _, r)| &r.event).collect();
                let benchmark = events
                    .first()
                    .copied()
                    .cloned()
                    .unwrap_or_else(|| format!("event:{pack_id}"));
                let has_dsc = claims.iter().any(|(_, dsc, _, _)| *dsc);
                let has_contact_or_effusivity = claims.iter().any(|(_, _, contact, _)| *contact);
                if admitted
                    && origin == ItemOrigin::Measured
                    && is_rights_cleared(pack.rights.tier)
                    && has_dsc
                    && has_contact_or_effusivity
                {
                    let index = manifest.pcm_benchmarks.len();
                    pcm_events.extend(events.into_iter().map(|event| (index, event.clone())));
                }
                let first = claims.first().map_or_else(
                    || ClaimRecord::missing(benchmark.clone()),
                    |(_, _, _, r)| r.clone(),
                );
                manifest.pcm_benchmarks.push(PcmBenchmarkItem {
                    item_id: format!("pcm:{pack_id}"),
                    pack_id: pack_id.clone(),
                    measurement_event_id: benchmark,
                    tier: pack.rights.tier,
                    origin,
                    curation: first.curation,
                    audit: first.audit,
                    has_dsc,
                    has_contact_or_effusivity,
                });
            }
        }
        // Link only eligible benchmarks. A late pack can connect earlier
        // reprints, but two partial reports cannot supply each other's axes.
        for (index, event) in event_components(pcm_events) {
            manifest.pcm_benchmarks[index].measurement_event_id = event;
        }
        // Pick the least nominal label per connected group. A specimen
        // identifies aliases, never distinct formulations: two coupons may
        // have the same formulation. Keep event IDs and protocols intact.
        let labels = event_components(formulation_witnesses.iter().map(|(i, witness)| {
            let item = &manifest.formulations[*i];
            (witness, (witness.0.as_str(), item.formulation_id.clone()))
        }));
        for (i, witness) in &formulation_witnesses {
            manifest.formulations[*i]
                .formulation_id
                .clone_from(&labels[witness].1);
        }
        manifest.validate()?;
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

/// What the committed records say of one claim: its physical event, its two-key pair and its audited target class.
#[derive(Clone)]
struct ClaimRecord {
    event: String,
    reported_specimen: Option<(SourceWorkId, Specimen)>,
    reported_protocol: Option<String>,
    mvc_uncertainty: Option<UncertaintyStatus>,
    curation: CurationStatus,
    audit: AuditStatus,
}

impl ClaimRecord {
    /// A claim without records, under a name of its own for the event.
    fn missing(event: String) -> Self {
        Self {
            event,
            reported_specimen: None,
            reported_protocol: None,
            mvc_uncertainty: None,
            curation: CurationStatus::Unadmitted,
            audit: AuditStatus::Unaudited,
        }
    }
}

/// The shared part of two measurement events. Do not join different
/// temperatures, pressure units or histories because their table labels
/// happen to match. A specimen, replicate or citation is not a protocol.
fn reported_protocol(reading: &TwoKeyExtraction) -> String {
    let fields = reading.event.fields();
    let mut key = fchem_claim::refs::measurement::codec::Encoder::new();
    key.str_field("fchem.tripwire-protocol.v1");
    key.str_field(&fields.property);
    key.str_field(&fields.method);
    key.field(&fields.conditions);
    key.field(&fields.history);
    format!("b3:{}", hex(&b3(&key.finish())))
}

/// The claims the records in [`RECORDS_DIR`] admit. An MVC row admits its claim only if its reported occurrence is a
/// reading of a committed two-key pair on which both curators agree, with matching event, target class, and a pack
/// tier no wider than the reading's tier. The occurrence id hashes the pair, so neither can be swapped for another.
/// A missing directory admits nothing.
fn admitted_claims(
    workspace_root: &Path,
    corpus: &SealedCorpus,
) -> Result<BTreeMap<(PackId, String), ClaimRecord>> {
    let list = |e: std::io::Error| Refusal::io(&format!("list {RECORDS_DIR}"), &e);
    let mut files: Vec<PathBuf> = match std::fs::read_dir(workspace_root.join(RECORDS_DIR)) {
        Ok(entries) => entries
            .map(|e| e.map(|e| e.path()))
            .collect::<std::io::Result<_>>()
            .map_err(list)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(list(e)),
    };
    files.sort();

    let mut manifest = MvcManifest::new();
    let mut agreed = BTreeMap::new();
    for path in &files {
        let name = path.to_string_lossy();
        let read =
            || std::fs::read_to_string(path).map_err(|e| Refusal::io(&format!("read {name}"), &e));
        if name.ends_with(".manifest.tsv") {
            for row in MvcManifest::decode(&read()?)?.rows() {
                manifest.push(row.clone())?;
            }
        } else if name.ends_with(".extractions.tsv") {
            let readings = read()?
                .split_inclusive('\n')
                .map(TwoKeyExtraction::parse)
                .collect::<Result<Vec<_>>>()?;
            for two in readings.chunks(2) {
                let [a, b] = two else {
                    return Err(bad_record(format!(
                        "{name}: the last reading has no second reading"
                    )));
                };
                let pair = Pair::new(a, b)?;
                for occurrence in pair.agreed_occurrences()?.into_iter().flatten() {
                    agreed.insert(occurrence.display(), (pair.digest(), a.clone()));
                }
            }
        }
    }

    let mut admitted = BTreeMap::new();
    for row in manifest.rows() {
        let pack = corpus.resolve(row.pack_id.as_str())?;
        if row.seal_digest != corpus.digest || row.tier != pack.rights.tier {
            return Err(bad_record(format!(
                "the MVC row {} {} was written against another seal or licence tier",
                row.pack_id, row.claim_id
            )));
        }
        let Some(TypedRoot::ReportedEvent { event, occurrence }) = &row.typed_root else {
            continue;
        };
        if row.event_id.as_ref() != Some(event) {
            continue;
        }
        let Some((digest, reading)) = agreed.get(occurrence).filter(|(_, r)| {
            r.event.id().display() == *event
                && r.target == row.target
                && narrower_tier(row.tier, r.tier) == row.tier
        }) else {
            continue;
        };
        admitted.insert(
            (row.pack_id.clone(), row.claim_id.clone()),
            ClaimRecord {
                event: event.clone(),
                mvc_uncertainty: Some(row.uncertainty),
                reported_protocol: Some(reported_protocol(reading)),
                reported_specimen: Some((
                    reading.event.lineage(),
                    reading.event.fields().specimen.clone(),
                )),
                curation: CurationStatus::AdmittedTwoKey {
                    resolution_id: format!("b3:{}", hex(digest)),
                },
                audit: AuditStatus::Audited {
                    target_class: row.target.clone(),
                    // Every measurement one work first reported depends on that work.
                    dependence_group: reading.event.lineage().display(),
                },
            },
        );
    }
    Ok(admitted)
}

/// Whether a claim is a DSC measurement, by its property key or its observation's method.
fn is_dsc(method: &str, property: &str) -> bool {
    method
        .split(|c: char| !c.is_ascii_alphanumeric())
        .chain(property.split('_'))
        .any(|word| word.eq_ignore_ascii_case("dsc"))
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

/// Labels reporting the same event belong to one connected component,
/// even if the only link is a chain of reprints.
fn event_components<K: Ord, E: Ord + Clone>(
    items: impl IntoIterator<Item = (K, E)>,
) -> BTreeMap<K, E> {
    fn root(parent: &[usize], mut i: usize) -> usize {
        while parent[i] != i {
            i = parent[i];
        }
        i
    }
    let mut parent = Vec::new();
    let mut labels = BTreeMap::new();
    let mut events = BTreeMap::new();
    for (key, event) in items {
        let new = parent.len();
        let label = *labels.entry(key).or_insert(new);
        if label == new {
            parent.push(new);
        }
        let first = *events.entry(event).or_insert(label);
        let (a, b) = (root(&parent, label), root(&parent, first));
        parent[a.max(b)] = a.min(b);
    }
    // Iteration is sorted by event. Use the smallest physical event
    // identifier, independent of the pack names and scan order.
    let mut representatives = BTreeMap::new();
    for (event, i) in events {
        representatives.entry(root(&parent, i)).or_insert(event);
    }
    labels
        .into_iter()
        .map(|(key, i)| (key, representatives[&root(&parent, i)].clone()))
        .collect()
}

/// Count admitted PCM coupon benchmarks (a) and matched formulation-level pairs (b) fail-closed
/// (`BD-124.01`; §33, §34.1, §34.7, §50.1 G-DATA-18, R1P-095, NL-01, NL-05).
#[must_use]
pub fn count_tripwire(manifest: &TripwireManifest) -> TripwireCounts {
    // The fields are public, so in-process callers can bypass the TSV decoder.
    let manifest_digest_b3 = match manifest.try_digest_b3() {
        Ok(digest) => digest,
        Err(why) => {
            return TripwireCounts {
                manifest_name: manifest.manifest_name.clone(),
                manifest_digest_b3: String::new(),
                admitted_pcm_benchmarks: 0,
                counted_pcm_events: Vec::new(),
                matched_formulation_pairs: 0,
                excluded: vec![ExcludedItem {
                    item_id: manifest.manifest_name.clone(),
                    kind: "manifest",
                    reason: why.to_string(),
                }],
            };
        }
    };
    let mut counted_pcm_events = BTreeSet::new();
    let mut excluded = Vec::new();

    // (a) Admitted PCM coupon benchmarks.
    let mut benchmarks: Vec<_> = manifest.pcm_benchmarks.iter().collect();
    benchmarks.sort_by(|a, b| a.item_id.cmp(&b.item_id));
    for item in benchmarks {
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
    // stated measurement uncertainty.
    let mut admitted = Vec::new();
    let mut seen_events = BTreeSet::new();

    let mut formulations: Vec<_> = manifest.formulations.iter().collect();
    formulations.sort_by(|a, b| a.item_id.cmp(&b.item_id));
    for item in formulations {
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
        admitted.push(item);
        if !seen_events.insert((
            &item.polymer_family,
            &item.protocol_key,
            &item.measurement_event_id,
        )) {
            excluded.push(ExcludedItem {
                item_id: item.item_id.clone(),
                kind: "formulation",
                reason: format!(
                    "duplicate measurement_event_id={} in ({}, {})",
                    item.measurement_event_id, item.polymer_family, item.protocol_key
                ),
            });
        }
    }

    let distinct = event_components(admitted.iter().map(|item| {
        (
            (item.polymer_family.as_str(), item.formulation_id.as_str()),
            item.measurement_event_id.as_str(),
        )
    }));
    let mut groups: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();
    for item in &admitted {
        groups
            .entry((item.polymer_family.as_str(), item.protocol_key.as_str()))
            .or_default()
            .insert(distinct[&(item.polymer_family.as_str(), item.formulation_id.as_str())]);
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
        manifest_digest_b3,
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

impl TripwireCounts {
    // Check only the receipt's internal consistency. Proving the digest and
    // the matched formulations still requires replaying the source manifest.
    fn intact(&self) -> bool {
        let mut events = BTreeSet::new();
        crate::rights::types::is_b3(&self.manifest_digest_b3)
            && tripwire_field(&self.manifest_name, "manifest name").is_ok()
            && self.admitted_pcm_benchmarks == self.counted_pcm_events.len()
            && self.counted_pcm_events.iter().all(|event| {
                tripwire_field(event, "measurement event").is_ok() && events.insert(event)
            })
    }
}

struct TripwireDecision {
    pm3: bool,
    pm6: bool,
    gate: TestDisposition,
    kill: KillFireKind,
}

fn tripwire_decision(counts: Option<&TripwireCounts>) -> TripwireDecision {
    let Some(c) = counts else {
        return TripwireDecision {
            pm3: true,
            pm6: true,
            gate: TestDisposition::Pending,
            kill: KillFireKind::UnmeasuredKilled,
        };
    };
    let pm3 = c.admitted_pcm_benchmarks < PCM_BENCHMARK_THRESHOLD;
    let pm6 = c.matched_formulation_pairs < MATCHED_PAIR_THRESHOLD;
    TripwireDecision {
        pm3,
        pm6,
        gate: if pm3 || pm6 {
            TestDisposition::CriterionNotMet
        } else {
            TestDisposition::CriterionMet
        },
        kill: if pm3 {
            KillFireKind::MeasuredMiss
        } else {
            KillFireKind::NotFired
        },
    }
}

/// Map measured counts (or `None` when no count ran by month 4) to G-DATA-18, `KILL-DATA-03` +
/// `KILL-WEDGE-09` (one linked event), and `RISK-06` (`BD-124.02`; §54.0 rules 3 & 7).
#[must_use]
pub fn evaluate_tripwire(
    counts: Option<TripwireCounts>,
    unmeasured_reason: UnmeasuredReason,
) -> TripwireEvaluation {
    // A malformed count receipt blocked the count. It was never a measured miss.
    let (counts, unmeasured_reason) = match counts {
        Some(c) if !c.intact() => (None, UnmeasuredReason::CountBlocked),
        other => (other, unmeasured_reason),
    };
    let re_entry = format!(
        "admitted rights-cleared PCM-composite benchmarks (DSC + contact or effusivity) reaching >= {PCM_BENCHMARK_THRESHOLD}"
    );
    let kd03_fallback = "KILL-DATA-03: the thermal-contact public journey runs on synthetic oracles only; lab ask sent to owner under OPEN-OWN-06 (default: accept Estimated ceiling, wet-lab spend zero).".to_owned();
    let kw09_fallback = "KILL-WEDGE-09: F-E2 unscored; G-WEDGE-01 thermal half stated as synthetic oracles and seed-v1 anchors; the thermal-contact journey capped at tooling correctness (scoped to that journey; other rows untouched).".to_owned();

    let decision = tripwire_decision(counts.as_ref());
    let status = |test_disposition| Rule7Status {
        test_disposition,
        scientific_conclusion: ScientificConclusion::Inconclusive,
        portfolio_action: if test_disposition == TestDisposition::CriterionMet {
            PortfolioAction::Continue
        } else {
            PortfolioAction::Shelve
        },
    };
    let kill_status = status(match decision.kill {
        KillFireKind::NotFired => TestDisposition::CriterionMet,
        KillFireKind::MeasuredMiss => TestDisposition::CriterionNotMet,
        KillFireKind::UnmeasuredKilled => match unmeasured_reason {
            UnmeasuredReason::NoManifest => TestDisposition::Unavailable,
            UnmeasuredReason::CountBlocked => TestDisposition::OperationallyBlocked,
        },
    });
    TripwireEvaluation {
        counts,
        g_data_18: status(decision.gate),
        pm3_fired: decision.pm3,
        pm6_fired: decision.pm6,
        kill_data_03: KillRecord {
            kill_id: "KILL-DATA-03",
            fire_kind: decision.kill,
            status: kill_status,
            fallback_text: kd03_fallback,
            re_entry_criterion: re_entry.clone(),
        },
        kill_wedge_09: KillRecord {
            kill_id: "KILL-WEDGE-09",
            fire_kind: decision.kill,
            status: kill_status,
            fallback_text: kw09_fallback,
            re_entry_criterion: re_entry,
        },
        risk_06_proxy_transfer_warning: decision.pm6,
        estimated_ceiling: ESTIMATED_CEILING_STATEMENT,
    }
}

/// Validate §54.0 rule 3 & rule 7 invariants on a [`TripwireEvaluation`] (`BD-124.02`).
///
/// Rejects:
/// - a malformed count receipt or a gate, trigger, kill or warning inconsistent with the counts;
/// - `KILL-DATA-03` and `KILL-WEDGE-09` carrying unequal status or fire-kind values (must be one event);
/// - any fired kill carrying `Continue` or an empty fallback text;
/// - a scientific conclusion other than `Inconclusive` for the portfolio decision;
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
    if eval.counts.as_ref().is_some_and(|c| !c.intact()) {
        return refuse("count receipt has invalid digest, manifest name or PCM event list");
    }
    let expected = tripwire_decision(eval.counts.as_ref());
    if eval.pm3_fired != expected.pm3
        || eval.pm6_fired != expected.pm6
        || eval.risk_06_proxy_transfer_warning != expected.pm6
        || eval.g_data_18.test_disposition != expected.gate
        || eval.kill_data_03.fire_kind != expected.kill
    {
        return refuse(
            "G-DATA-18, PM-3, PM-6, linked kills and RISK-06 must follow the recorded counts",
        );
    }
    if eval.kill_data_03.kill_id != "KILL-DATA-03" || eval.kill_wedge_09.kill_id != "KILL-WEDGE-09"
    {
        return refuse("kill records must name the linked month-four criteria");
    }
    if eval.g_data_18.scientific_conclusion != ScientificConclusion::Inconclusive
        || (eval.g_data_18.portfolio_action == PortfolioAction::Continue)
            != (expected.gate == TestDisposition::CriterionMet)
    {
        return refuse("G-DATA-18 is a portfolio decision and cannot establish scientific truth");
    }
    if eval.kill_data_03.fire_kind != eval.kill_wedge_09.fire_kind
        || eval.kill_data_03.status != eval.kill_wedge_09.status
    {
        return refuse(
            "KILL-DATA-03 and KILL-WEDGE-09 must carry identical fire_kind and status (one event)",
        );
    }
    for k in [&eval.kill_data_03, &eval.kill_wedge_09] {
        if k.status.scientific_conclusion != ScientificConclusion::Inconclusive {
            return refuse("kill record must remain scientifically inconclusive (§54.0 rule 7)");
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
                    return refuse(
                        "fired MEASURED-MISS kill must not carry PortfolioAction::Continue",
                    );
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
                    return refuse(
                        "fired UNMEASURED-KILLED kill must not carry PortfolioAction::Continue",
                    );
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
