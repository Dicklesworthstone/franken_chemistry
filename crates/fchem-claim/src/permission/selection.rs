//! Selection policy and episode-level dependence types (BD-451.02; plan §6.4, §7.2 A9, §10.4;
//! **ADR-072**, **ED-20**).
//!
//! K top picks from one candidate frame share pool, fit, generation, and lot errors and are never K
//! independent draws. Every selection-scoped [`super::PredictiveGuarantee`] names its
//! [`SelectionEpisodeId`], candidate-frame generation law, pool size `M`, ranking or batch policy,
//! selected [`SelectedEstimand`], downstream [`RevealedSelectionInfo`], and [`ReplicationLevel`].
//! Equality on [`SelectionPolicy`] compares every field so any change in pool size `M`, stopping
//! policy, or estimand produces a distinct policy.

use crate::refusal::{Refusal, RefusalCode, Result};
use std::collections::BTreeSet;
use std::fmt;

const EPISODE_DOMAIN: &str = "org.franken-chemistry.selection-episode.v1";

/// Content-addressed 32-byte identifier of a selection episode (the sampling unit for independent
/// replication under ED-20; §6.4 DESIGN).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SelectionEpisodeId([u8; 32]);

impl SelectionEpisodeId {
    /// Construct from 32 canonical bytes.
    #[must_use]
    pub const fn from_full_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Deterministically derive a fresh episode ID from `(seed, episode_index)` via domain-separated BLAKE3.
    #[must_use]
    pub fn from_seed_and_index(seed: u64, episode_index: u64) -> Self {
        let mut buf = [0u8; 16];
        buf[0..8].copy_from_slice(&seed.to_le_bytes());
        buf[8..16].copy_from_slice(&episode_index.to_le_bytes());
        let h = fs_blake3::hash_domain(EPISODE_DOMAIN, &buf);
        Self(*h.as_bytes())
    }

    /// Derive an episode ID from a canonical label string.
    #[must_use]
    pub fn from_label(label: &str) -> Self {
        let h = fs_blake3::hash_domain(EPISODE_DOMAIN, label.as_bytes());
        Self(*h.as_bytes())
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Canonical `b3:<64-lower-hex>` digest string for §56.0 logging.
    #[must_use]
    pub fn digest_b3(&self) -> String {
        format!("b3:{}", hex32(&self.0))
    }

    #[must_use]
    pub fn hex(&self) -> String {
        hex32(&self.0)
    }
}

impl fmt::Display for SelectionEpisodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "fchem:selection-episode:{}", hex32(&self.0))
    }
}

/// The four selected rank/batch estimands named in §6.4 (`BD-451.02`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SelectedEstimand {
    RandomSelectedItem,
    TopRankedItem,
    AllItemsInBatch,
    BatchDecisionSuccess,
}

impl SelectedEstimand {
    pub const ALL: [Self; 4] = [
        Self::RandomSelectedItem,
        Self::TopRankedItem,
        Self::AllItemsInBatch,
        Self::BatchDecisionSuccess,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RandomSelectedItem => "RandomSelectedItem",
            Self::TopRankedItem => "TopRankedItem",
            Self::AllItemsInBatch => "AllItemsInBatch",
            Self::BatchDecisionSuccess => "BatchDecisionSuccess",
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "RandomSelectedItem" => Ok(Self::RandomSelectedItem),
            "TopRankedItem" => Ok(Self::TopRankedItem),
            "AllItemsInBatch" => Ok(Self::AllItemsInBatch),
            "BatchDecisionSuccess" => Ok(Self::BatchDecisionSuccess),
            other => Err(Refusal::malformed(&format!(
                "unknown SelectedEstimand `{other}`"
            ))),
        }
    }
}

/// Independent replication level of a selection policy (ED-20; §6.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReplicationLevel {
    /// Each unit is drawn from an independent selection episode.
    IndependentEpisode,
    /// Multiple picks drawn inside one correlated episode with declared intra-class correlation
    /// `icc` stored canonically as IEEE-754 bits (`icc in [0.0, 1.0]`, `-0.0` normalized to `+0.0`).
    WithinEpisode { icc_bits: u64 },
}

impl ReplicationLevel {
    /// Construct a `WithinEpisode` level with validated `icc in [0.0, 1.0]`.
    pub fn within_episode(icc: f64) -> Result<Self> {
        if !icc.is_finite() || !(0.0..=1.0).contains(&icc) {
            return Err(Refusal::malformed(&format!(
                "intra-class correlation icc={icc} must lie in [0.0, 1.0]"
            )));
        }
        let norm = if icc == 0.0 { 0.0 } else { icc };
        Ok(Self::WithinEpisode {
            icc_bits: norm.to_bits(),
        })
    }

    #[must_use]
    pub fn icc(self) -> f64 {
        match self {
            Self::IndependentEpisode => 0.0,
            Self::WithinEpisode { icc_bits } => f64::from_bits(icc_bits),
        }
    }
}

/// The three selection-policy variants of §6.4 (`BD-451.02`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SelectionPolicyKind {
    /// Candidate drawn uniformly / randomly from the admitted frame without optimization.
    RandomFromFrame,
    /// Candidate fixed and pre-named before inspecting model scores.
    PreNamed { candidate_tag: String },
    /// Candidate selected by optimizing or ranking a pool under a named policy / stopping rule.
    OptimizerSelected { policy: String },
}

impl SelectionPolicyKind {
    #[must_use]
    pub const fn tag_name(&self) -> &'static str {
        match self {
            Self::RandomFromFrame => "RandomFromFrame",
            Self::PreNamed { .. } => "PreNamed",
            Self::OptimizerSelected { .. } => "OptimizerSelected",
        }
    }

    #[must_use]
    pub const fn is_optimizer_selected(&self) -> bool {
        matches!(self, Self::OptimizerSelected { .. })
    }
}

/// Complete §6.4 / ED-20 selection policy attached to every query and listed on every
/// [`super::PredictiveGuarantee`].
///
/// Field-wise equality compares EVERY field (`kind`, `episode_id`, `frame_law`, `pool_size_m`,
/// `estimand`, `revealed_info`, `replication_level`), so changing pool size `M`, stopping policy,
/// episode scope, or estimand always produces an unequal policy.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SelectionPolicy {
    pub kind: SelectionPolicyKind,
    pub episode_id: SelectionEpisodeId,
    pub frame_law: String,
    pub pool_size_m: u64,
    pub estimand: SelectedEstimand,
    pub revealed_info: String,
    pub replication_level: ReplicationLevel,
}

impl SelectionPolicy {
    /// Construct and validate a [`SelectionPolicy`].
    pub fn new(
        kind: SelectionPolicyKind,
        episode_id: SelectionEpisodeId,
        frame_law: impl Into<String>,
        pool_size_m: u64,
        estimand: SelectedEstimand,
        revealed_info: impl Into<String>,
        replication_level: ReplicationLevel,
    ) -> Result<Self> {
        let frame_law = frame_law.into();
        let revealed_info = revealed_info.into();
        if pool_size_m == 0 {
            return Err(Refusal::malformed("SelectionPolicy pool_size_m must be >= 1"));
        }
        if frame_law.trim().is_empty() || frame_law.contains('\t') || frame_law.contains('\n') {
            return Err(Refusal::malformed(
                "SelectionPolicy frame_law must be non-blank single-line text",
            ));
        }
        if revealed_info.trim().is_empty()
            || revealed_info.contains('\t')
            || revealed_info.contains('\n')
        {
            return Err(Refusal::malformed(
                "SelectionPolicy revealed_info must be non-blank single-line text",
            ));
        }
        match &kind {
            SelectionPolicyKind::RandomFromFrame => {}
            SelectionPolicyKind::PreNamed { candidate_tag } => {
                if candidate_tag.trim().is_empty()
                    || candidate_tag.contains('\t')
                    || candidate_tag.contains('\n')
                {
                    return Err(Refusal::malformed(
                        "PreNamed candidate_tag must be non-blank single-line text",
                    ));
                }
            }
            SelectionPolicyKind::OptimizerSelected { policy } => {
                if policy.trim().is_empty() || policy.contains('\t') || policy.contains('\n') {
                    return Err(Refusal::malformed(
                        "OptimizerSelected policy must be non-blank single-line text",
                    ));
                }
            }
        }
        Ok(Self {
            kind,
            episode_id,
            frame_law,
            pool_size_m,
            estimand,
            revealed_info,
            replication_level,
        })
    }

    /// Whether `other` is the same frozen policy run in any episode: every field but the episode id is equal (§27.3).
    #[must_use]
    pub fn same_frozen_policy(&self, other: &Self) -> bool {
        let Self {
            kind,
            episode_id: _,
            frame_law,
            pool_size_m,
            estimand,
            revealed_info,
            replication_level,
        } = self;
        *kind == other.kind
            && *frame_law == other.frame_law
            && *pool_size_m == other.pool_size_m
            && *estimand == other.estimand
            && *revealed_info == other.revealed_info
            && *replication_level == other.replication_level
    }

    /// Canonical `fchem.selection-policy.v1` serialization (lossless round-trip; BD-451.02).
    #[must_use]
    pub fn encode(&self) -> String {
        let mut out = String::from("fchem.selection-policy.v1\n");
        match &self.kind {
            SelectionPolicyKind::RandomFromFrame => out.push_str("kind\tRandomFromFrame\n"),
            SelectionPolicyKind::PreNamed { candidate_tag } => {
                out.push_str(&format!("kind\tPreNamed\t{candidate_tag}\n"));
            }
            SelectionPolicyKind::OptimizerSelected { policy } => {
                out.push_str(&format!("kind\tOptimizerSelected\t{policy}\n"));
            }
        }
        out.push_str(&format!("episode_id\t{}\n", self.episode_id.hex()));
        out.push_str(&format!("frame_law\t{}\n", self.frame_law));
        out.push_str(&format!("pool_size_m\t{}\n", self.pool_size_m));
        out.push_str(&format!("estimand\t{}\n", self.estimand.as_str()));
        out.push_str(&format!("revealed_info\t{}\n", self.revealed_info));
        match self.replication_level {
            ReplicationLevel::IndependentEpisode => {
                out.push_str("replication\tIndependentEpisode\n");
            }
            ReplicationLevel::WithinEpisode { icc_bits } => {
                out.push_str(&format!("replication\tWithinEpisode\t{icc_bits:016x}\n"));
            }
        }
        out
    }

    /// Decode canonical `fchem.selection-policy.v1` text back into a validated [`SelectionPolicy`]. Any other text,
    /// such as a repeated or reordered row, is refused.
    pub fn decode(raw: &str) -> Result<Self> {
        let mut lines = raw.lines();
        if lines.next() != Some("fchem.selection-policy.v1") {
            return Err(Refusal::malformed("missing fchem.selection-policy.v1 header"));
        }
        let mut kind = None;
        let mut episode_id = None;
        let mut frame_law = None;
        let mut pool_size_m = None;
        let mut estimand = None;
        let mut revealed_info = None;
        let mut replication_level = None;

        for line in lines {
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            match parts.as_slice() {
                ["kind", "RandomFromFrame"] => kind = Some(SelectionPolicyKind::RandomFromFrame),
                ["kind", "PreNamed", tag] => {
                    kind = Some(SelectionPolicyKind::PreNamed {
                        candidate_tag: (*tag).to_owned(),
                    })
                }
                ["kind", "OptimizerSelected", pol] => {
                    kind = Some(SelectionPolicyKind::OptimizerSelected {
                        policy: (*pol).to_owned(),
                    })
                }
                ["episode_id", hex] => {
                    episode_id = Some(SelectionEpisodeId::from_full_bytes(unhex32(hex)?));
                }
                ["frame_law", s] => frame_law = Some((*s).to_owned()),
                ["pool_size_m", s] => {
                    pool_size_m = Some(
                        s.parse::<u64>()
                            .map_err(|_| Refusal::malformed("invalid pool_size_m"))?,
                    );
                }
                ["estimand", s] => estimand = Some(SelectedEstimand::parse(s)?),
                ["revealed_info", s] => revealed_info = Some((*s).to_owned()),
                ["replication", "IndependentEpisode"] => {
                    replication_level = Some(ReplicationLevel::IndependentEpisode);
                }
                ["replication", "WithinEpisode", bits_hex] => {
                    let bits = u64::from_str_radix(bits_hex, 16)
                        .map_err(|_| Refusal::malformed("invalid icc_bits"))?;
                    let val = f64::from_bits(bits);
                    replication_level = Some(ReplicationLevel::within_episode(val)?);
                }
                _ => {
                    return Err(Refusal::malformed(&format!(
                        "malformed SelectionPolicy line `{line}`"
                    )));
                }
            }
        }

        let policy = Self::new(
            kind.ok_or_else(|| Refusal::malformed("missing kind"))?,
            episode_id.ok_or_else(|| Refusal::malformed("missing episode_id"))?,
            frame_law.ok_or_else(|| Refusal::malformed("missing frame_law"))?,
            pool_size_m.ok_or_else(|| Refusal::malformed("missing pool_size_m"))?,
            estimand.ok_or_else(|| Refusal::malformed("missing estimand"))?,
            revealed_info.ok_or_else(|| Refusal::malformed("missing revealed_info"))?,
            replication_level.ok_or_else(|| Refusal::malformed("missing replication"))?,
        )?;
        if policy.encode() != raw {
            return Err(Refusal::malformed(
                "SelectionPolicy text is not canonical: a row is repeated, reordered or respelled",
            ));
        }
        Ok(policy)
    }

    /// Canonical BLAKE3 digest `b3:<64-hex>` of this selection policy for §56.0 `inputs`.
    #[must_use]
    pub fn digest_b3(&self) -> String {
        let h = fs_blake3::hash_bytes(self.encode().as_bytes());
        format!("b3:{}", hex32(h.as_bytes()))
    }
}

/// Effective sample size `n_eff = k / (1 + (k - 1) * rho)` for `k` picks drawn inside one correlated
/// selection episode with intra-class correlation `rho in [0, 1]` (ED-20; BD-451.08).
///
/// At `k = 20`:
/// - `rho = 0.9` -> `20 / 18.1 = 1.10497...` (`1.10`);
/// - `rho = 1.0` -> `1.00`;
/// - `rho = 0.0` -> `20.00`.
#[must_use]
pub fn effective_sample_size(k: u32, icc: f64) -> f64 {
    if k == 0 {
        return 0.0;
    }
    let rho = icc.clamp(0.0, 1.0);
    f64::from(k) / (1.0 + f64::from(k - 1) * rho)
}

/// One batch of picks drawn within a single [`SelectionEpisodeId`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EpisodeBatch {
    pub episode_id: SelectionEpisodeId,
    pub picks: u32,
    pub icc: f64,
}

impl EpisodeBatch {
    pub fn new(episode_id: SelectionEpisodeId, picks: u32, icc: f64) -> Result<Self> {
        if picks == 0 {
            return Err(Refusal::malformed("EpisodeBatch picks must be >= 1"));
        }
        if !icc.is_finite() || !(0.0..=1.0).contains(&icc) {
            return Err(Refusal::malformed("EpisodeBatch icc must lie in [0.0, 1.0]"));
        }
        Ok(Self {
            episode_id,
            picks,
            icc,
        })
    }

    #[must_use]
    pub fn n_eff(&self) -> f64 {
        effective_sample_size(self.picks, self.icc)
    }
}

/// Episode-level dependence design (`DependenceDesign` for selection episodes; §6.4, §10.4, A9, ED-20).
///
/// Counts independent sampling units by distinct [`SelectionEpisodeId`], never by raw pick count:
/// 20 top picks from one episode contribute **1** independent unit; 20 distinct episodes contribute **20**.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EpisodeDependenceDesign {
    batches: Vec<EpisodeBatch>,
}

impl EpisodeDependenceDesign {
    #[must_use]
    pub fn new(batches: Vec<EpisodeBatch>) -> Self {
        Self { batches }
    }

    pub fn push(&mut self, batch: EpisodeBatch) {
        self.batches.push(batch);
    }

    #[must_use]
    pub fn batches(&self) -> &[EpisodeBatch] {
        &self.batches
    }

    /// Total raw picks across all batches (never used as independent-cluster count).
    #[must_use]
    pub fn total_picks(&self) -> u32 {
        self.batches.iter().map(|b| b.picks).sum()
    }

    /// Number of independent selection episodes (distinct [`SelectionEpisodeId`]s; ED-20).
    #[must_use]
    pub fn independent_episodes(&self) -> usize {
        let uniq: BTreeSet<SelectionEpisodeId> =
            self.batches.iter().map(|b| b.episode_id).collect();
        uniq.len()
    }

    /// Effective sample size summed across distinct episodes, combining duplicate entries of the
    /// same episode ID into one correlated cluster before computing `n_eff`.
    #[must_use]
    pub fn total_n_eff(&self) -> f64 {
        let mut by_ep: std::collections::BTreeMap<SelectionEpisodeId, (u32, f64)> =
            std::collections::BTreeMap::new();
        for b in &self.batches {
            let entry = by_ep.entry(b.episode_id).or_insert((0, 0.0));
            entry.0 = entry.0.saturating_add(b.picks);
            if b.icc > entry.1 {
                entry.1 = b.icc;
            }
        }
        by_ep
            .values()
            .map(|&(k, rho)| effective_sample_size(k, rho))
            .sum()
    }

    /// Enforce A9 / ED-20 minimum independent episodes; refuses `FCHEM-CLM-INSUFFICIENT-CLUSTERS`
    /// when correlated picks within fewer episodes attempt to claim `required` independent units.
    pub fn require_independent_episodes(&self, required: usize) -> Result<usize> {
        let indep = self.independent_episodes();
        if indep < required {
            return Err(Refusal::new(
                RefusalCode::InsufficientClusters,
                format!(
                    "selection dependence design supplies {indep} independent episode(s) ({} raw picks, n_eff={:.2}), \
                     below the required {required} independent episodes (A9; ED-20)",
                    self.total_picks(),
                    self.total_n_eff()
                ),
                "Collect prospective confirmation across distinct independent selection episodes rather than correlated picks from one episode.",
            ));
        }
        Ok(indep)
    }
}

pub(crate) fn hex32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(64);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

pub(crate) fn unhex32(s: &str) -> Result<[u8; 32]> {
    let bytes = s.as_bytes();
    if bytes.len() != 64 {
        return Err(Refusal::malformed("expected 64 lowercase hex chars"));
    }
    let hex_val = |b: u8| -> Result<u8> {
        match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            _ => Err(Refusal::malformed("non-hex byte in 32-byte digest")),
        }
    };
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = (hex_val(bytes[2 * i])? << 4) | hex_val(bytes[2 * i + 1])?;
    }
    Ok(out)
}
