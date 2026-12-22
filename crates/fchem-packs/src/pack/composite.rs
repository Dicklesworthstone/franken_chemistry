//! Composite scientific object verification, mandatory-extension detection, and explicit
//! downgraded views with `LossReport` (BD-556.01–.03, .05; plan §32.10, §32.11, INV-DATA-92,
//! INV-CLM-03, OPEN-DATA-91).

use crate::pack::compat::{CompatMatrix, MigrationMode};
use crate::pack::{
    COMPOSITE_FILE, COMPOSITE_SCHEMA, CompositeManifest, EXTENSIONS, PackId, b3, hex,
};
use crate::refusal::{Refusal, Result, Rule};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The four §32.11 semantic extensions of a composite scientific object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExtensionKind {
    Uncertainty,
    Protocol,
    Provenance,
    Rights,
}

impl ExtensionKind {
    pub const ALL: [Self; 4] = [Self::Uncertainty, Self::Protocol, Self::Provenance, Self::Rights];

    pub const fn part_name(self) -> &'static str {
        match self {
            Self::Uncertainty => "uncertainty_ext",
            Self::Protocol => "protocol_ext",
            Self::Provenance => "provenance_ext",
            Self::Rights => "rights_ext",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.part_name() == name)
    }

    pub const fn dropped_fields(self) -> &'static [&'static str] {
        match self {
            Self::Uncertainty => &["covariance_matrix", "parameter_covariances", "joint_correlation_blocks"],
            Self::Protocol => &["protocol_id", "extraction_convention", "instrument_axes"],
            Self::Provenance => &["chain_root", "transform_steps", "dependence_group_id"],
            Self::Rights => &["rights_tier", "licence_string", "licence_map_digest", "rights_resolution"],
        }
    }

    pub const fn withdrawn_permissions(self) -> &'static [&'static str] {
        match self {
            Self::Uncertainty => &["ContrastGrant", "JointUncertaintyConsumer"],
            Self::Protocol => &["AnchoredDelta", "ProtocolBoundThresholdGrant"],
            Self::Provenance => &["LineageAudit", "ER-E1"],
            Self::Rights => &["ChemdbPlacement", "RedistributeDerived", "RightsBackedUse"],
        }
    }

    pub const fn retained_summary(self) -> &'static str {
        match self {
            Self::Uncertainty => "marginal half-widths retained; ContrastGrant and every joint-uncertainty consumer withdrawn",
            Self::Protocol => "raw numeric values only; protocol-bound grants withdrawn",
            Self::Provenance => "untraced scalar values only; lineage and ER-E1 authority withdrawn",
            Self::Rights => "quarantined/unclassified view only; placement and redistribution permissions withdrawn",
        }
    }

    pub const fn supported_uses(self) -> &'static [PackUse] {
        match self {
            Self::Uncertainty => &[PackUse::JointUncertaintyContrast],
            Self::Protocol => &[PackUse::ProtocolConstrainedRead],
            Self::Provenance => &[PackUse::ProvenanceLineageAudit],
            Self::Rights => &[
                PackUse::RightsPurposeCheck,
                PackUse::JointUncertaintyContrast,
                PackUse::ProtocolConstrainedRead,
                PackUse::ProvenanceLineageAudit,
                PackUse::MarginalSummary,
            ],
        }
    }
}

/// Consumer uses guarded by mandatory semantic extensions (BD-556.02).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PackUse {
    JointUncertaintyContrast,
    ProtocolConstrainedRead,
    ProvenanceLineageAudit,
    RightsPurposeCheck,
    MarginalSummary,
}

impl PackUse {
    pub const ALL: [Self; 5] = [
        Self::JointUncertaintyContrast,
        Self::ProtocolConstrainedRead,
        Self::ProvenanceLineageAudit,
        Self::RightsPurposeCheck,
        Self::MarginalSummary,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::JointUncertaintyContrast => "joint-uncertainty-contrast",
            Self::ProtocolConstrainedRead => "protocol-constrained-read",
            Self::ProvenanceLineageAudit => "provenance-lineage-audit",
            Self::RightsPurposeCheck => "rights-purpose-check",
            Self::MarginalSummary => "marginal-summary",
        }
    }

    pub const fn required_extensions(self) -> &'static [ExtensionKind] {
        match self {
            Self::JointUncertaintyContrast => &[ExtensionKind::Rights, ExtensionKind::Uncertainty],
            Self::ProtocolConstrainedRead => &[ExtensionKind::Rights, ExtensionKind::Protocol],
            Self::ProvenanceLineageAudit => &[ExtensionKind::Rights, ExtensionKind::Provenance],
            Self::RightsPurposeCheck | Self::MarginalSummary => &[ExtensionKind::Rights],
        }
    }
}

/// Full verified composite view returned only when every required part and mandatory extension matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FullCompositeView {
    pub manifest: CompositeManifest,
    pub part_digests: BTreeMap<String, [u8; 32]>,
    pub composite_digest: [u8; 32],
}

/// One dropped extension entry inside a [`LossReport`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedExtension {
    pub extension: String,
    pub original_schema: String,
    pub dropped_fields: Vec<String>,
    pub withdrawn_permissions: Vec<String>,
    pub retained_summary: String,
}

/// Explicit loss report naming every dropped field and withdrawn permission (BD-556.03, .04).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LossReport {
    pub pack_id: PackId,
    pub original_composite_digest: [u8; 32],
    pub target_schema: Option<String>,
    pub dropped: Vec<DroppedExtension>,
    pub summary: String,
}

impl LossReport {
    /// Sorted unique list of every permission withdrawn by this downgrade.
    pub fn withdrawn_permissions(&self) -> Vec<String> {
        let mut set = BTreeSet::new();
        for d in &self.dropped {
            for p in &d.withdrawn_permissions {
                set.insert(p.clone());
            }
        }
        set.into_iter().collect()
    }
}

/// Explicit downgraded view carrying `"Downgraded"` and its [`LossReport`]; never carries original
/// authority or grants, and only withdraws permissions (`INV-CLM-03`, `INV-DATA-92`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DowngradedView {
    pub marker: &'static str,
    pub pack_id: PackId,
    pub original_composite_digest: [u8; 32],
    /// The parts the view still has whole.
    pub retained_parts: Vec<String>,
    /// The extensions it has lost, whole or in part.
    pub stripped_extensions: Vec<String>,
    pub loss_report: LossReport,
    pub withdrawn_permissions: Vec<String>,
}

impl DowngradedView {
    /// Withdraw permissions named in `loss_report` from `original_grants`.
    /// Monotonic withdrawal only: output is always a subset of `original_grants` (`INV-CLM-03`).
    pub fn restrict_permissions(&self, original_grants: &[&str]) -> Vec<String> {
        let withdrawn: BTreeSet<&str> = self
            .withdrawn_permissions
            .iter()
            .map(String::as_str)
            .collect();
        original_grants
            .iter()
            .copied()
            .filter(|g| !withdrawn.contains(g))
            .map(str::to_owned)
            .collect()
    }

    /// Any use whose required extension the view does not have whole refuses `FCHEM-DATA-EXTENSION-MISSING`,
    /// whether the downgrade lost it or the pack never had it.
    pub fn check_use(&self, requested_use: PackUse) -> Result<()> {
        for ext in requested_use.required_extensions() {
            if !self.retained_parts.iter().any(|p| p == ext.part_name()) {
                return Err(Refusal::new(
                    Rule::ExtensionMissing,
                    format!(
                        "{}: the Downgraded view has no whole extension {} required by use {}",
                        self.pack_id,
                        ext.part_name(),
                        requested_use.as_str()
                    ),
                    "read the full sealed composite with all mandatory extensions intact",
                ));
            }
        }
        Ok(())
    }

    /// Canonical text representation for `fchem-pack downgrade` CLI and `LOSS_REPORT` persistence.
    pub fn encode(&self) -> String {
        let mut out = format!(
            "fchem.downgraded-view.v1\nmarker\t{}\npack_id\t{}\noriginal_composite_digest\tb3:{}\n\
             target_schema\t{}\nretained_parts\t{}\nstripped_extensions\t{}\nwithdrawn_permissions\t{}\n",
            self.marker,
            self.pack_id,
            hex(&self.original_composite_digest),
            self.loss_report.target_schema.as_deref().unwrap_or("-"),
            self.retained_parts.join(","),
            if self.stripped_extensions.is_empty() {
                "-".to_owned()
            } else {
                self.stripped_extensions.join(",")
            },
            if self.withdrawn_permissions.is_empty() {
                "-".to_owned()
            } else {
                self.withdrawn_permissions.join(",")
            },
        );
        for d in &self.loss_report.dropped {
            out.push_str(&format!(
                "dropped\t{}\t{}\t{}\t{}\t{}\n",
                d.extension,
                d.original_schema,
                d.dropped_fields.join(","),
                d.withdrawn_permissions.join(","),
                d.retained_summary,
            ));
        }
        out.push_str(&format!("summary\t{}\n", self.loss_report.summary));
        out
    }
}

/// Read `COMPOSITE` from `dir` and verify every listed part's bytes and digest (BD-556.01/.02).
///
/// A mandatory extension that is absent or digest-mismatched refuses `FCHEM-DATA-EXTENSION-MISSING` for every use.
/// An optional one may be absent, and a pack need not list one at all, but then no use that needs it is served: a view
/// lacking an extension is never the original claim (INV-DATA-92).
pub fn verify_composite_for_use(dir: &Path, requested_use: PackUse) -> Result<FullCompositeView> {
    let composite_bytes = std::fs::read(dir.join(COMPOSITE_FILE)).map_err(|_| {
        Refusal::new(
            Rule::CorpusLayout,
            format!("{} has no {COMPOSITE_FILE}", dir.display()),
            "emit the pack with fchem-pack emit so COMPOSITE is present",
        )
    })?;
    let composite_text = String::from_utf8(composite_bytes).map_err(|_| {
        Refusal::new(
            Rule::CorpusLayout,
            format!("{}/{COMPOSITE_FILE} is not UTF-8", dir.display()),
            "regenerate COMPOSITE via fchem-pack emit",
        )
    })?;
    let manifest = CompositeManifest::parse(&composite_text)?;

    let mut digests = Vec::with_capacity(manifest.parts.len());
    let mut part_digests = BTreeMap::new();
    let mut present_extensions = BTreeSet::new();

    for part in &manifest.parts {
        let is_ext = EXTENSIONS.contains(&part.name.as_str());
        let path = dir.join(&part.file);
        match std::fs::read(&path) {
            Ok(bytes) => {
                let actual = b3(&bytes);
                if actual != part.digest {
                    if is_ext && part.mandatory {
                        return Err(Refusal::new(
                            Rule::ExtensionMissing,
                            format!(
                                "{}: mandatory extension {} digest mismatch for use {} (expected b3:{}, got b3:{})",
                                manifest.pack_id,
                                part.name,
                                requested_use.as_str(),
                                hex(&part.digest),
                                hex(&actual),
                            ),
                            "restore the sealed extension bytes or request an explicit fchem-pack downgrade view",
                        ));
                    }
                    if is_ext {
                        return Err(Refusal::new(
                            Rule::ExtensionMissing,
                            format!(
                                "{}: optional extension {} digest mismatch on disk (expected b3:{}, got b3:{})",
                                manifest.pack_id,
                                part.name,
                                hex(&part.digest),
                                hex(&actual),
                            ),
                            "re-emit the pack with matching part digests",
                        ));
                    }
                    return Err(Refusal::new(
                        Rule::CorpusLayout,
                        format!("{}: part {} digest mismatch", manifest.pack_id, part.name),
                        "re-emit the pack; edited parts require a new revision",
                    ));
                }
                digests.push(actual);
                part_digests.insert(part.name.clone(), actual);
                if is_ext {
                    present_extensions.insert(part.name.as_str());
                }
            }
            Err(_) if is_ext && !part.mandatory => {
                // An optional extension may be absent; the uses that need it refuse below (BD-556.02).
                digests.push(part.digest);
            }
            Err(_) if is_ext => {
                return Err(Refusal::new(
                    Rule::ExtensionMissing,
                    format!(
                        "{}: mandatory extension {} is absent for use {}",
                        manifest.pack_id,
                        part.name,
                        requested_use.as_str(),
                    ),
                    "restore the mandatory extension or request an explicit fchem-pack downgrade view",
                ));
            }
            Err(_) => {
                return Err(Refusal::new(
                    Rule::CorpusLayout,
                    format!("{}: required part {} is absent", manifest.pack_id, part.name),
                    "re-emit the pack with all required parts",
                ));
            }
        }
    }

    // Every extension the use needs is present and verified, whether or not the manifest lists it.
    for ext in requested_use.required_extensions() {
        let name = ext.part_name();
        if !present_extensions.contains(name) {
            let how = if manifest.part(name).is_some() {
                "is listed as optional and absent"
            } else {
                "is not a part of the pack"
            };
            return Err(Refusal::new(
                Rule::ExtensionMissing,
                format!(
                    "{}: use {} needs {name}, which {how}",
                    manifest.pack_id,
                    requested_use.as_str()
                ),
                "emit the pack with the extension, or ask only for uses its extensions support",
            ));
        }
    }

    let composite_digest = manifest.digest_with(&digests);
    Ok(FullCompositeView {
        manifest,
        part_digests,
        composite_digest,
    })
}

/// Produce an explicit [`DowngradedView`] and [`LossReport`]: without `strip_extensions`, at the older `target_schema`, or
/// both (BD-556.03). The target is a schema that `registries/pack-compat.toml` migrates the composite manifest or one of
/// the pack's parts to; any other refuses, and everything that migration loses is dropped here and reported. Never mutates
/// the source pack directory and never mints grants.
pub fn downgrade_pack_dir(
    dir: &Path,
    strip_extensions: &[&str],
    target_schema: Option<&str>,
) -> Result<DowngradedView> {
    let full = verify_composite_for_use(dir, PackUse::MarginalSummary)?;
    let mut stripped = BTreeSet::new();
    for &ext in strip_extensions {
        let Some(kind) = ExtensionKind::parse(ext) else {
            return Err(Refusal::new(
                Rule::ExtensionMissing,
                format!("unknown semantic extension {ext:?} in downgrade request"),
                "name one or more of uncertainty_ext, protocol_ext, provenance_ext, rights_ext",
            ));
        };
        stripped.insert(kind);
    }

    // Parts the target schema carries only in part, with what each loses.
    let mut reduced = BTreeMap::new();
    if let Some(target) = target_schema {
        let matrix = CompatMatrix::committed()?;
        let manifest_entry = matrix.find(COMPOSITE_SCHEMA, target);
        if let Some(entry) = manifest_entry {
            stripped.extend(entry.lost_extensions());
        }
        let mut found = manifest_entry.is_some();
        for part in &full.manifest.parts {
            let Some(entry) = matrix.find(&part.schema, target) else {
                continue;
            };
            found = true;
            if entry.mode == MigrationMode::Lossy {
                reduced.insert(
                    part.name.clone(),
                    DroppedExtension {
                        extension: part.name.clone(),
                        original_schema: part.schema.clone(),
                        dropped_fields: entry.dropped_fields.clone(),
                        withdrawn_permissions: entry.withdrawn_permissions.clone(),
                        retained_summary: entry.retained_summary.clone(),
                    },
                );
            }
        }
        if !found {
            return Err(Refusal::new(
                Rule::ExtensionMissing,
                format!(
                    "{}: no schema of the pack has a registered migration to {target:?}",
                    full.manifest.pack_id
                ),
                "name a target schema that registries/pack-compat.toml lists for the composite manifest or a part",
            ));
        }
    }

    // A stripped extension the pack never had is reported too, as "absent": its permissions are withdrawn all the same.
    let owned = |names: &[&str]| names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let mut dropped: Vec<DroppedExtension> = Vec::new();
    for kind in stripped {
        let name = kind.part_name();
        reduced.remove(name);
        let part = full
            .manifest
            .part(name)
            .filter(|_| full.part_digests.contains_key(name));
        dropped.push(DroppedExtension {
            extension: name.to_owned(),
            original_schema: part.map_or("absent", |p| p.schema.as_str()).to_owned(),
            dropped_fields: owned(kind.dropped_fields()),
            withdrawn_permissions: owned(kind.withdrawn_permissions()),
            retained_summary: kind.retained_summary().to_owned(),
        });
    }
    dropped.extend(reduced.into_values());

    let mut stripped_extensions: Vec<String> =
        dropped.iter().map(|d| d.extension.clone()).collect();
    stripped_extensions.sort();
    let retained_parts = full
        .part_digests
        .keys()
        .filter(|name| !stripped_extensions.contains(name))
        .cloned()
        .collect();

    let summary = if dropped.is_empty() {
        format!(
            "Downgraded view of {} (target_schema={}): no extensions dropped; original authority withheld",
            full.manifest.pack_id,
            target_schema.unwrap_or("same")
        )
    } else {
        dropped
            .iter()
            .map(|d| format!("{}: {}", d.extension, d.retained_summary))
            .collect::<Vec<_>>()
            .join("; ")
    };

    let loss_report = LossReport {
        pack_id: full.manifest.pack_id.clone(),
        original_composite_digest: full.composite_digest,
        target_schema: target_schema.map(str::to_owned),
        dropped,
        summary,
    };
    let withdrawn_permissions = loss_report.withdrawn_permissions();

    Ok(DowngradedView {
        marker: "Downgraded",
        pack_id: full.manifest.pack_id,
        original_composite_digest: full.composite_digest,
        retained_parts,
        stripped_extensions,
        loss_report,
        withdrawn_permissions,
    })
}
