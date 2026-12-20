//! Deterministic transitive-closure dependence-block freezing and grouped-split enforcement
//! (plan §10.4, §10.6; INV-DATA-01, INV-DATA-02, OPEN-DATA-03; BD-158.03).
//!
//! Family, method, and frozen-model IDs live in [`StratumScope`], NEVER as [`DependenceRelation`] edges,
//! unless an explicit [`DependenceRelationKind::SharedDrawOrFit`] relation connects two units.
//! Splitting any frozen dependence block across calibration/evaluation refuses `FCHEM-DATA-SPLIT-CUTS-GROUP`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

const MANIFEST_DOMAIN: &str = "org.franken-chemistry.vv.dependence-clusters.v1";

/// Typed refusal from dependence-block freezing or grouped-split validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterRefusal {
    /// Canonical §29.6 code (`FCHEM-DATA-SPLIT-CUTS-GROUP` when a split cuts a block), else `None`.
    pub code: Option<&'static str>,
    pub reason: String,
    pub repair: String,
}

impl ClusterRefusal {
    fn split_cuts_group(reason: impl Into<String>) -> Self {
        Self {
            code: Some("FCHEM-DATA-SPLIT-CUTS-GROUP"),
            reason: reason.into(),
            repair: "use grouped splits that keep every dependence block intact on one side (INV-DATA-02)".to_owned(),
        }
    }

    fn invalid(reason: impl Into<String>, repair: impl Into<String>) -> Self {
        Self {
            code: None,
            reason: reason.into(),
            repair: repair.into(),
        }
    }
}

impl fmt::Display for ClusterRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} (repair: {})",
            self.code.unwrap_or("cluster-refusal"),
            self.reason,
            self.repair
        )
    }
}

impl std::error::Error for ClusterRefusal {}

/// Stratification scope (family, method, frozen model) — NEVER a transitive dependence edge (§10.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StratumScope {
    pub family_id: String,
    pub method_id: String,
    pub frozen_model_id: Option<String>,
}

/// Declared dependence provenance fields for one unit (§10.4).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DependenceProvenance {
    pub primary_reference_lineage: Option<String>,
    pub lab_or_independence_group: Option<String>,
    pub lot_or_batch: Option<String>,
    pub specimen_id: Option<String>,
    pub shared_draw_or_fit: Option<String>,
}

impl DependenceProvenance {
    /// True iff primary-reference lineage provenance is declared and non-blank.
    pub fn has_lineage(&self) -> bool {
        self.primary_reference_lineage
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
    }

    /// Namespaced provenance keys (each field is its own namespace; equal strings across fields never merge).
    fn tokens(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (tag, val) in [
            ("lineage", &self.primary_reference_lineage),
            ("lab", &self.lab_or_independence_group),
            ("lot", &self.lot_or_batch),
            ("specimen", &self.specimen_id),
            ("draw_fit", &self.shared_draw_or_fit),
        ] {
            if let Some(s) = val
                && !s.trim().is_empty()
            {
                out.push(format!("{tag}:{s}"));
            }
        }
        out
    }
}

/// One evaluation unit with its [`StratumScope`] and optional [`DependenceProvenance`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitProvenance {
    pub unit_id: String,
    pub stratum: StratumScope,
    pub dependence: Option<DependenceProvenance>,
}

/// Kind of explicit dependence relation between two units (§10.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DependenceRelationKind {
    PrimaryReferenceLineage,
    LabOrIndependenceGroup,
    LotOrBatch,
    RepeatedSpecimen,
    SharedDrawOrFit,
}

impl DependenceRelationKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PrimaryReferenceLineage => "primary-reference-lineage",
            Self::LabOrIndependenceGroup => "lab-or-independence-group",
            Self::LotOrBatch => "lot-or-batch",
            Self::RepeatedSpecimen => "repeated-specimen",
            Self::SharedDrawOrFit => "shared-draw-or-fit",
        }
    }
}

/// Explicit declared dependence relation between two units.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DependenceRelation {
    pub left_unit: String,
    pub right_unit: String,
    pub kind: DependenceRelationKind,
    pub shared_key: String,
}

/// Deterministic frozen dependence-cluster map computed by transitive closure (§10.4; BD-158.03).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrozenClusterMap {
    pub n_rows: usize,
    pub n_clusters: usize,
    pub cluster_manifest_hash: [u8; 32],
    pub promotion_eligible: bool,
    pub missing_provenance_units: Vec<String>,
    pub unit_to_cluster: BTreeMap<String, String>,
    pub clusters: BTreeMap<String, Vec<String>>,
}

impl FrozenClusterMap {
    /// Enforce INV-DATA-02: refuse `FCHEM-DATA-SPLIT-CUTS-GROUP` if any dependence block has members
    /// on both sides of a split.
    pub fn validate_grouped_split(
        &self,
        train_units: &[&str],
        eval_units: &[&str],
    ) -> Result<(), ClusterRefusal> {
        let mut train_clusters = BTreeMap::new();
        for &u in train_units {
            let cid = self.unit_to_cluster.get(u).ok_or_else(|| {
                ClusterRefusal::invalid(
                    format!("unknown train unit `{u}`"),
                    "freeze dependence blocks over all split units first",
                )
            })?;
            train_clusters.insert(cid.as_str(), u);
        }
        for &u in eval_units {
            let cid = self.unit_to_cluster.get(u).ok_or_else(|| {
                ClusterRefusal::invalid(
                    format!("unknown eval unit `{u}`"),
                    "freeze dependence blocks over all split units first",
                )
            })?;
            if let Some(&train_u) = train_clusters.get(cid.as_str()) {
                return Err(ClusterRefusal::split_cuts_group(format!(
                    "split cuts dependence block `{cid}`: train unit `{train_u}` and eval unit `{u}` belong to the same frozen cluster"
                )));
            }
        }
        Ok(())
    }

    /// Refuse promotion eligibility whenever any unit lacked dependence provenance (§10.4).
    pub fn check_promotion_eligible(&self) -> Result<(), ClusterRefusal> {
        if self.promotion_eligible {
            return Ok(());
        }
        Err(ClusterRefusal::invalid(
            format!(
                "promotion blocked: {} unit(s) lack primary-reference dependence provenance: [{}]",
                self.missing_provenance_units.len(),
                self.missing_provenance_units.join(", ")
            ),
            "record primary-reference lineage and dependence provenance before ER-E1/ER-V promotion",
        ))
    }
}

/// Freeze dependence blocks deterministically by transitive closure over declared provenance and edges.
///
/// Bitwise reproducible across unit permutations and duplicate rows inside a dependence block (`cross-isa`).
pub fn freeze_dependence_blocks(
    units: &[UnitProvenance],
    edges: &[DependenceRelation],
) -> Result<FrozenClusterMap, ClusterRefusal> {
    if units.is_empty() {
        return Err(ClusterRefusal::invalid(
            "cannot freeze dependence blocks over an empty unit set",
            "supply at least one evaluation unit",
        ));
    }

    // Deduplicate identical unit_ids canonically; verify conflicting provenance on same unit_id fails closed.
    let mut by_id: BTreeMap<String, &UnitProvenance> = BTreeMap::new();
    for u in units {
        if u.unit_id.trim().is_empty() {
            return Err(ClusterRefusal::invalid("blank unit_id", "supply non-blank canonical unit_id"));
        }
        if let Some(prev) = by_id.insert(u.unit_id.clone(), u)
            && (prev.dependence != u.dependence || prev.stratum != u.stratum)
        {
            return Err(ClusterRefusal::invalid(
                format!("conflicting provenance declarations for unit `{}`", u.unit_id),
                "reconcile duplicate unit_id declarations",
            ));
        }
    }

    let unit_ids: Vec<String> = by_id.keys().cloned().collect();
    let idx_of: BTreeMap<&str, usize> = unit_ids
        .iter()
        .enumerate()
        .map(|(i, id)| (id.as_str(), i))
        .collect();
    let mut parent: Vec<usize> = (0..unit_ids.len()).collect();

    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    fn union(parent: &mut [usize], a: usize, b: usize) {
        let ra = find(parent, a);
        let rb = find(parent, b);
        if ra != rb {
            if ra < rb {
                parent[rb] = ra;
            } else {
                parent[ra] = rb;
            }
        }
    }

    // 1. Implicit edges from shared namespaced dependence provenance fields (NEVER StratumScope!).
    let mut token_owner: BTreeMap<String, usize> = BTreeMap::new();
    let mut missing_provenance = Vec::new();
    for (idx, uid) in unit_ids.iter().enumerate() {
        let u = by_id[uid];
        match &u.dependence {
            Some(dep) if dep.has_lineage() => {
                for tok in dep.tokens() {
                    if let Some(&first_idx) = token_owner.get(&tok) {
                        union(&mut parent, first_idx, idx);
                    } else {
                        token_owner.insert(tok, idx);
                    }
                }
            }
            Some(dep) => {
                missing_provenance.push(uid.clone());
                for tok in dep.tokens() {
                    if let Some(&first_idx) = token_owner.get(&tok) {
                        union(&mut parent, first_idx, idx);
                    } else {
                        token_owner.insert(tok, idx);
                    }
                }
            }
            None => {
                missing_provenance.push(uid.clone());
            }
        }
    }

    // 2. Explicit declared dependence edges.
    let mut extra_edge_tokens: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
    for e in edges {
        let &a = idx_of.get(e.left_unit.as_str()).ok_or_else(|| {
            ClusterRefusal::invalid(
                format!("edge references unknown left_unit `{}`", e.left_unit),
                "register all units before adding edges",
            )
        })?;
        let &b = idx_of.get(e.right_unit.as_str()).ok_or_else(|| {
            ClusterRefusal::invalid(
                format!("edge references unknown right_unit `{}`", e.right_unit),
                "register all units before adding edges",
            )
        })?;
        union(&mut parent, a, b);
        let tok = format!("edge:{}:{}", e.kind.as_str(), e.shared_key);
        extra_edge_tokens.entry(a).or_default().insert(tok.clone());
        extra_edge_tokens.entry(b).or_default().insert(tok);
    }

    // 3. Collect connected components with canonical block signatures so manifest hash is
    //    invariant under unit permutation AND under duplicating rows inside one dependence block.
    let mut comp_members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..unit_ids.len() {
        let r = find(&mut parent, i);
        comp_members.entry(r).or_default().push(i);
    }

    let mut block_records: Vec<(String, Vec<String>)> = Vec::new();
    for members in comp_members.values() {
        let mut sig_tokens: BTreeSet<String> = BTreeSet::new();
        let mut member_ids: Vec<String> = Vec::new();
        for &m in members {
            let uid = &unit_ids[m];
            member_ids.push(uid.clone());
            if let Some(dep) = &by_id[uid].dependence {
                for tok in dep.tokens() {
                    sig_tokens.insert(tok);
                }
            }
            if let Some(etoks) = extra_edge_tokens.get(&m) {
                for tok in etoks {
                    sig_tokens.insert(tok.clone());
                }
            }
        }
        member_ids.sort();
        // If a component has no declared dependence provenance at all, fall back to its canonical first unit id.
        let sig_str = if sig_tokens.is_empty() {
            format!("unprovenanced:{}", member_ids[0])
        } else {
            sig_tokens.into_iter().collect::<Vec<_>>().join("|")
        };
        let block_hash = fs_blake3::hash_domain(MANIFEST_DOMAIN, sig_str.as_bytes()).to_hex();
        let cluster_id = format!("cluster:{}", &block_hash[..16]);
        block_records.push((cluster_id, member_ids));
    }
    block_records.sort_by(|a, b| a.0.cmp(&b.0));

    let mut clusters = BTreeMap::new();
    let mut unit_to_cluster = BTreeMap::new();
    let mut manifest_buf = String::new();
    for (cid, members) in block_records {
        manifest_buf.push_str(&cid);
        manifest_buf.push('\n');
        for m in &members {
            unit_to_cluster.insert(m.clone(), cid.clone());
        }
        clusters.insert(cid, members);
    }
    let cluster_manifest_hash = *fs_blake3::hash_domain(MANIFEST_DOMAIN, manifest_buf.as_bytes()).as_bytes();
    let n_clusters = clusters.len();

    Ok(FrozenClusterMap {
        n_rows: units.len(),
        n_clusters,
        cluster_manifest_hash,
        promotion_eligible: missing_provenance.is_empty(),
        missing_provenance_units: missing_provenance,
        unit_to_cluster,
        clusters,
    })
}
