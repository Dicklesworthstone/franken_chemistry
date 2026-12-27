//! The property-key registry: §8.2's method-keyed Tg family and the legacy key, with their mandatory axes (BD-055.01;
//! plan §8, §8.1, §8.2, §8.7, §30.4 rules 1–6).
//!
//! A method that changes the quantity is in the key; one that only changes uncertainty is a mandatory axis (§8; R1 rule
//! 2; INV-ID-01). Glass-transition temperature is therefore seven keys: six method-named keys (DSC midpoint and onset,
//! DMA tan δ peak, E″/G″ peak and E′/G′ onset, TMA) and the legacy `glass_transition_temperature` (method unstated,
//! kept so the `seed-v1` re-key is lossless, never an anchor: INV-ID-06). Under OPEN-ID-03's default these are local
//! method-named keys. Keys are `snake_case` with no `fchem_` prefix (§8.1; §30.4 rule 1); state is a card axis and
//! never part of a key (INV-ID-02).
//!
//! [`KeyRegistry::check_query`] is the mandatory-axis check. A query must carry every axis its key declares, either as
//! a stated value or explicitly unknown (`<axis>_known [0,0]`; INV-ID-03). There is no default heating rate
//! (OPEN-ID-01): on every key that declares `heating_rate`, an omitted or explicitly unknown rate refuses
//! `FCHEM-ID-MISSING-AXIS` naming `heating_rate`. Historical records keep unknown context as `*_known [0,0]`
//! ([`KeyQuery::from_validity`]); it is never read as zero and never dropped.
//!
//! The legacy key is a reused `seed-v1` key, so its entry records both spellings, `glass_transition_temperature` and
//! the manifest-v2+ compiled name `glass-transition-temperature`, through the record store's
//! [`RecordStore::record_upstream_key`] (§30.4 rule 6; BD-043.01), and a lookup by either resolves to the one entry.
//!
//! Out of scope here: pooling across method keys (`FCHEM-ID-POOLED-METHOD`, INV-ID-04) is checked in G-CLM-04 L5
//! (BD-050) and generalized by `Estimand`/`ProtocolTransfer` comparability (BD-454, M1); GR-3's refusal to let the
//! legacy key anchor lives in `grant()` (BD-450). Being the anchor key grants nothing: admission is `fchem-admit`'s.

use super::{RecordStore, UpstreamKeyKind};
use crate::estimand::{
    CalibrationStatus, CheckpointClass, ConditionAxis, Estimand, EstimandId, EstimandKeyId,
    InterventionSpec, MeasurementOperatorRef, PopulationScale, TargetCondition, estimand_digest,
};
use crate::refusal::{Error, Refusal, RefusalCode, Result};
use fchem_elements::codec::{Encoder, Id};
use fs_qty::semantic::QuantityKind;
use std::collections::BTreeMap;

/// The mandatory axis OPEN-ID-01 gives no default.
pub const HEATING_RATE: &str = "heating_rate";
/// The suffix of an "is this context known" axis; `<axis>_known [0,0]` is the corpus convention for unknown context.
pub const KNOWN_SUFFIX: &str = "_known";
/// The legacy key (method unstated; never an anchor; INV-ID-06).
pub const LEGACY_TG: &str = "glass_transition_temperature";
/// The legacy key's compiled name under manifest v2+ (§30.4 rule 6; §30.6 rows 1–2).
pub const LEGACY_TG_COMPILED: &str = "glass-transition-temperature";

const DSC_AXES: &[&str] = &[
    "heating_rate",
    "cooling_rate",
    "thermal_history",
    "specimen_mass",
];
const DMA_AXES: &[&str] = &[
    "frequency",
    "heating_rate",
    "strain_amplitude",
    "deformation_mode",
    "specimen_geometry",
];
const TMA_AXES: &[&str] = &["heating_rate", "load", "specimen_geometry"];

/// The §8.2 table: key, method family, convention, mandatory axes, anchor role.
pub const TG_KEYS: [(&str, MethodFamily, &str, &[&str], AnchorRole); 7] = [
    (
        "tg_dsc_midpoint",
        MethodFamily::Dsc,
        "DSC half-step",
        DSC_AXES,
        AnchorRole::AnchorKey,
    ),
    (
        "tg_dsc_onset",
        MethodFamily::Dsc,
        "DSC extrapolated onset",
        DSC_AXES,
        AnchorRole::MethodKey,
    ),
    (
        "tg_dma_tan_delta_peak",
        MethodFamily::Dma,
        "DMA tan δ peak",
        DMA_AXES,
        AnchorRole::MethodKey,
    ),
    (
        "tg_dma_loss_modulus_peak",
        MethodFamily::Dma,
        "DMA E″/G″ peak",
        DMA_AXES,
        AnchorRole::MethodKey,
    ),
    (
        "tg_dma_storage_onset",
        MethodFamily::Dma,
        "DMA E′/G′ onset",
        DMA_AXES,
        AnchorRole::MethodKey,
    ),
    (
        "tg_tma",
        MethodFamily::Tma,
        "TMA",
        TMA_AXES,
        AnchorRole::MethodKey,
    ),
    (
        LEGACY_TG,
        MethodFamily::Unstated,
        "legacy, method unstated (`test_method_known [0,0]`)",
        &[],
        AnchorRole::Never,
    ),
];

/// The method family of a key or of a re-keyed row (§30.6: DSC, DMA, TMA, calorimetry, unstated).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MethodFamily {
    Dsc,
    Dma,
    Tma,
    Calorimetry,
    Unstated,
}

impl MethodFamily {
    /// The five §30.6 values.
    pub const ALL: [Self; 5] = [
        Self::Dsc,
        Self::Dma,
        Self::Tma,
        Self::Calorimetry,
        Self::Unstated,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dsc => "dsc",
            Self::Dma => "dma",
            Self::Tma => "tma",
            Self::Calorimetry => "calorimetry",
            Self::Unstated => "unstated",
        }
    }

    /// One of the five spellings exactly; anything else is `None`.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.as_str() == text)
    }
}

/// What a key may be for, as §8.2 states it. Nothing here grants anything (admission is `fchem-admit`'s).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnchorRole {
    /// The anchor key for linear amorphous bulk homopolymers only (§8.2); PU systems are outside anchor scope (C117).
    AnchorKey,
    /// A method-named key that §8.2 does not name as the anchor key.
    MethodKey,
    /// The legacy key: never an anchor (INV-ID-06).
    Never,
}

/// Domain tag of an estimand-bound registry key identity (`BD-454.02`).
pub const ESTIMAND_KEY_DOMAIN: &str = "org.franken-chemistry.estimand-key.v1";

/// One registered property key, optionally carrying its semantic [`Estimand`] (`BD-454.02`; §8.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyEntry {
    name: String,
    method: MethodFamily,
    convention: String,
    mandatory_axes: Vec<String>,
    anchor: AnchorRole,
    estimand: Option<Estimand>,
}

impl KeyEntry {
    pub fn new(
        name: &str,
        method: MethodFamily,
        convention: &str,
        mandatory_axes: &[&str],
        anchor: AnchorRole,
    ) -> Self {
        Self {
            name: name.to_owned(),
            method,
            convention: convention.to_owned(),
            mandatory_axes: mandatory_axes.iter().map(|a| (*a).to_owned()).collect(),
            anchor,
            estimand: None,
        }
    }

    /// Bind a semantic [`Estimand`] to this key entry (`BD-454.02`; §8.1).
    pub fn with_estimand(mut self, estimand: Estimand) -> Self {
        self.estimand = Some(estimand);
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn method(&self) -> MethodFamily {
        self.method
    }

    pub fn convention(&self) -> &str {
        &self.convention
    }

    /// The declared mandatory axes, in §8.2 order.
    pub fn mandatory_axes(&self) -> &[String] {
        &self.mandatory_axes
    }

    pub fn anchor(&self) -> AnchorRole {
        self.anchor
    }

    /// The semantic [`Estimand`] bound to this key, if declared (`BD-454.02`).
    pub fn estimand(&self) -> Option<&Estimand> {
        self.estimand.as_ref()
    }

    /// The canonical 32-byte estimand digest bound to this key (`BD-454.02`).
    pub fn estimand_digest(&self) -> Option<EstimandId> {
        self.estimand.as_ref().map(estimand_digest)
    }

    /// Content-addressed 32-byte key identity hashing key metadata AND its estimand digest
    /// (`BD-454.02`; §8.1): any change to the estimand mints a distinct `EstimandKeyId`.
    pub fn key_id(&self) -> EstimandKeyId {
        let mut encoder = Encoder::new();
        encoder.str_field(&self.name);
        encoder.str_field(self.method.as_str());
        encoder.str_field(&self.convention);
        encoder.raw(&(self.mandatory_axes.len() as u64).to_le_bytes());
        for axis in &self.mandatory_axes {
            encoder.str_field(axis);
        }
        encoder.str_field(match self.anchor {
            AnchorRole::AnchorKey => "anchor-key",
            AnchorRole::MethodKey => "method-key",
            AnchorRole::Never => "never",
        });
        let digest = self.estimand_digest();
        encoder.field(&digest);
        let hash = fs_blake3::hash_domain(ESTIMAND_KEY_DOMAIN, &encoder.finish());
        EstimandKeyId::from_full_bytes(*hash.as_bytes())
    }

    /// Whether OPEN-ID-01 applies: the key declares `heating_rate`.
    pub fn requires_heating_rate(&self) -> bool {
        self.mandatory_axes.iter().any(|a| a == HEATING_RATE)
    }
}

fn default_tg_estimand(name: &str, method: MethodFamily, axes: &[&str]) -> Estimand {
    let (conv_slug, impl_id, calibration) = match name {
        "tg_dsc_midpoint" => (
            "dsc_half_step",
            "impl:dsc-iso11357-v1",
            CalibrationStatus::Calibrated,
        ),
        "tg_dsc_onset" => (
            "dsc_extrapolated_onset",
            "impl:dsc-iso11357-v1",
            CalibrationStatus::Calibrated,
        ),
        "tg_dma_tan_delta_peak" => (
            "dma_tan_delta_peak",
            "impl:dma-astm-e1640-v1",
            CalibrationStatus::Calibrated,
        ),
        "tg_dma_loss_modulus_peak" => (
            "dma_loss_modulus_peak",
            "impl:dma-astm-e1640-v1",
            CalibrationStatus::Calibrated,
        ),
        "tg_dma_storage_onset" => (
            "dma_storage_onset",
            "impl:dma-astm-e1640-v1",
            CalibrationStatus::Calibrated,
        ),
        "tg_tma" => (
            "tma_inflection",
            "impl:tma-astm-e1545-v1",
            CalibrationStatus::Calibrated,
        ),
        _ => (
            "legacy_unstated",
            "impl:legacy-unstated",
            CalibrationStatus::Uncalibrated,
        ),
    };
    let history = InterventionSpec::new(
        "standard_thermal_history",
        "as_received",
        CheckpointClass::Conditioned,
    )
    .expect("canonical §8.2 intervention");
    let operator = MeasurementOperatorRef::new(
        format!("op:{name}"),
        method,
        conv_slug,
        impl_id,
        calibration,
    )
    .expect("canonical §8.2 operator ref");
    let condition =
        TargetCondition::from_axes(axes.iter().map(|&axis| (axis, ConditionAxis::Unknown)))
            .expect("canonical §8.2 axes");
    Estimand::new(
        QuantityKind::AbsoluteTemperature,
        PopulationScale::Specimen,
        history,
        operator,
        condition,
    )
}

/// `snake_case` (§8.1; §30.4 rule 1): `[a-z][a-z0-9]*(_[a-z0-9]+)*`, at most 128 bytes.
pub fn is_snake_case(text: &str) -> bool {
    let bytes = text.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 128
        && bytes[0].is_ascii_lowercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
        && !text.ends_with('_')
        && !text.contains("__")
}

/// The registry of property keys, with both spellings of every reused upstream key.
#[derive(Clone, Debug)]
pub struct KeyRegistry {
    entries: BTreeMap<String, KeyEntry>,
    upstream: RecordStore,
    reused: BTreeMap<String, Id<UpstreamKeyKind>>,
}

impl KeyRegistry {
    /// The §8.2 Tg family, with canonical semantic [`Estimand`]s bound to every key (`BD-454.02`)
    /// and the legacy key recorded under both of its spellings.
    pub fn tg() -> Self {
        let entries = TG_KEYS
            .iter()
            .map(|(name, method, convention, axes, anchor)| {
                KeyEntry::new(name, *method, convention, axes, *anchor)
                    .with_estimand(default_tg_estimand(name, *method, axes))
            })
            .collect();
        Self::build(entries, &[(LEGACY_TG, LEGACY_TG_COMPILED)])
            .expect("the §8.2 table satisfies the naming rules (tests/tg_keys.rs)")
    }

    /// Build a registry from `entries` and the `(source, compiled)` spellings of the upstream keys it reuses. Rejects a
    /// key or axis that is not `snake_case`, a key with the `fchem_` prefix, a duplicate key or axis, and a reused
    /// spelling whose source names no entry; a spelling already bound elsewhere, or a compiled spelling that is
    /// another registered key's name (a lookup by it would silently reach that key), refuses
    /// `FCHEM-ID-SOURCE-AMBIGUOUS`.
    pub fn build(entries: Vec<KeyEntry>, reused: &[(&str, &str)]) -> Result<Self> {
        let mut map = BTreeMap::new();
        for entry in entries {
            if !is_snake_case(&entry.name) {
                return Err(Error::rejected(format!(
                    "key {:?} is not snake_case (§8.1; §30.4 rule 1)",
                    entry.name
                )));
            }
            if entry.name.starts_with("fchem_") {
                return Err(Error::rejected(format!(
                    "key {:?} carries the fchem_ prefix; new keys carry none so they can graduate (§8.1)",
                    entry.name
                )));
            }
            let mut seen = std::collections::BTreeSet::new();
            for axis in &entry.mandatory_axes {
                if !is_snake_case(axis) || axis.ends_with(KNOWN_SUFFIX) {
                    return Err(Error::rejected(format!(
                        "key {:?}: mandatory axis {axis:?} is not a snake_case axis name",
                        entry.name
                    )));
                }
                if !seen.insert(axis.as_str()) {
                    return Err(Error::rejected(format!(
                        "key {:?}: mandatory axis {axis:?} is declared twice",
                        entry.name
                    )));
                }
            }
            if let Some(est) = &entry.estimand {
                est.validate()?;
                if est.operator.method_family != entry.method {
                    return Err(Error::rejected(format!(
                        "key {:?} declares method `{}` but attached Estimand has operator method `{}`",
                        entry.name,
                        entry.method.as_str(),
                        est.operator.method_family.as_str()
                    )));
                }
            }
            let name = entry.name.clone();
            if map.insert(name.clone(), entry).is_some() {
                return Err(Error::rejected(format!("key {name:?} is registered twice")));
            }
        }
        let mut upstream = RecordStore::new();
        let mut reused_ids = BTreeMap::new();
        for (source, compiled) in reused {
            if !map.contains_key(*source) {
                return Err(Error::rejected(format!(
                    "reused upstream key {source:?} names no registered key"
                )));
            }
            if compiled != source && map.contains_key(*compiled) {
                return Err(Refusal::new(
                    RefusalCode::SourceAmbiguous,
                    format!(
                        "the compiled spelling {compiled:?} of reused key {source:?} is itself a registered key; a \
                         lookup by it would reach that key, not {source:?}"
                    ),
                    "Name the manifest version whose compiled name applies, or record the key under one spelling pair.",
                )
                .into());
            }
            let id = upstream.record_upstream_key(source, compiled)?;
            reused_ids.insert((*source).to_owned(), id);
        }
        Ok(Self {
            entries: map,
            upstream,
            reused: reused_ids,
        })
    }

    /// Every entry, in name order.
    pub fn entries(&self) -> impl Iterator<Item = &KeyEntry> {
        self.entries.values()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry registered under exactly this key name (never an upstream spelling).
    pub fn entry(&self, name: &str) -> Option<&KeyEntry> {
        self.entries.get(name)
    }

    /// The entry a spelling names: a registered key name, or either recorded spelling of a reused upstream key.
    pub fn get(&self, spelling: &str) -> Option<&KeyEntry> {
        if let Some(entry) = self.entries.get(spelling) {
            return Some(entry);
        }
        let (_, key) = self.upstream.resolve_upstream_key(spelling).ok()??;
        self.entries.get(key.source())
    }

    /// The `(source, compiled)` spellings recorded for a reused upstream key, by its registered name.
    pub fn spellings(&self, name: &str) -> Option<(String, String)> {
        let id = self.reused.get(name)?;
        let key: super::UpstreamKey = self.upstream.get(id).ok()??;
        Some((key.source().to_owned(), key.compiled().to_owned()))
    }

    /// The mandatory-axis check (INV-ID-01, INV-ID-03, OPEN-ID-01). Returns the key's entry, or refuses
    /// `FCHEM-ID-MISSING-AXIS` naming the first mandatory axis, in declared order, that the query omits, states with no
    /// finite value, or (for `heating_rate`) leaves explicitly unknown or non-positive. A query on an unregistered key is
    /// rejected (no §29.6 code).
    pub fn check_query(&self, query: &KeyQuery) -> Result<&KeyEntry> {
        let entry = self.get(&query.key).ok_or_else(|| {
            Error::rejected(format!(
                "no registered key {:?}; query a §8.2 key by name",
                query.key
            ))
        })?;
        for axis in &entry.mandatory_axes {
            let state = query.axes.get(axis);
            let fault = match state {
                None => Some("omits it"),
                Some(AxisState::Unknown) if axis == HEATING_RATE => Some(
                    "carries it as heating_rate_known [0,0]; there is no default heating rate (OPEN-ID-01)",
                ),
                Some(AxisState::Unknown) => None,
                Some(AxisState::Stated { lo, hi }) => {
                    if !(lo.is_finite() && hi.is_finite() && lo <= hi) {
                        Some("states no finite value or interval")
                    } else if axis == HEATING_RATE && *lo <= 0.0 {
                        Some("states a heating rate that is not positive")
                    } else {
                        None
                    }
                }
            };
            if let Some(fault) = fault {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!(
                        "a query for `{}` needs mandatory axis `{axis}`, and it {fault}",
                        entry.name
                    ),
                    format!(
                        "Supply `{axis}` as measured; where the source does not state it the record carries \
                         `{axis}_known [0,0]`, which {}",
                        if axis == HEATING_RATE {
                            "this key's query cannot use: no default heating rate exists (OPEN-ID-01)"
                        } else {
                            "satisfies the check"
                        }
                    ),
                )
                .into());
            }
        }
        Ok(entry)
    }
}

/// The state of one axis in a query.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AxisState {
    /// A stated value (`lo == hi`) or interval, in the axis's SI unit.
    Stated { lo: f64, hi: f64 },
    /// Explicitly unknown: the record carries `<axis>_known [0,0]` (INV-ID-03).
    Unknown,
}

impl AxisState {
    /// A stated point value.
    pub fn value(value: f64) -> Self {
        Self::Stated {
            lo: value,
            hi: value,
        }
    }
}

/// A key and the axes a query supplies.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyQuery {
    key: String,
    axes: BTreeMap<String, AxisState>,
}

impl KeyQuery {
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            axes: BTreeMap::new(),
        }
    }

    pub fn with(mut self, axis: &str, state: AxisState) -> Self {
        self.axes.insert(axis.to_owned(), state);
        self
    }

    pub fn stated(self, axis: &str, value: f64) -> Self {
        self.with(axis, AxisState::value(value))
    }

    pub fn unknown(self, axis: &str) -> Self {
        self.with(axis, AxisState::Unknown)
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn axes(&self) -> &BTreeMap<String, AxisState> {
        &self.axes
    }

    /// Read a historical record's context from its validity bounds (axis → `[lo, hi]`). `<axis>_known [0,0]` reads as
    /// [`AxisState::Unknown`] for `<axis>`, never as a zero value and never as absent; it wins over a value bound on
    /// the same axis (a record that says both is not trusted to know it). Any other `*_known` bound states no value and
    /// is not read as one. Every other axis reads as [`AxisState::Stated`].
    pub fn from_validity(key: &str, bounds: &BTreeMap<String, (f64, f64)>) -> Self {
        let mut axes = BTreeMap::new();
        for (axis, (lo, hi)) in bounds {
            if axis.ends_with(KNOWN_SUFFIX) {
                continue;
            }
            axes.insert(axis.clone(), AxisState::Stated { lo: *lo, hi: *hi });
        }
        for (axis, (lo, hi)) in bounds {
            if let Some(base) = axis.strip_suffix(KNOWN_SUFFIX)
                && *lo == 0.0
                && *hi == 0.0
            {
                axes.insert(base.to_owned(), AxisState::Unknown);
            }
        }
        Self {
            key: key.to_owned(),
            axes,
        }
    }

    /// The validity bounds this query's axes write: a stated axis as itself, an unknown one as `<axis>_known [0,0]`.
    pub fn to_validity(&self) -> BTreeMap<String, (f64, f64)> {
        self.axes
            .iter()
            .map(|(axis, state)| match state {
                AxisState::Stated { lo, hi } => (axis.clone(), (*lo, *hi)),
                AxisState::Unknown => (format!("{axis}{KNOWN_SUFFIX}"), (0.0, 0.0)),
            })
            .collect()
    }
}
