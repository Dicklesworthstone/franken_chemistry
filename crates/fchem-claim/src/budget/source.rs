//! Joint uncertainty source types (`BD-452.01`; §6.3, §6.7; **ADR-073**).
//!
//! Decision record: **ADR-073** (App. J; G-CLM-73; INV-CLM-73) establishes that uncertainty is a
//! joint graph of named sources (`SourceContribution`; `fchem-claim::budget`): shared sources
//! cancel only where shown shared, unknown dependence takes the conservative bound, and nothing is
//! counted twice. The sibling arms of ADR-073 are owned by:
//! - **BD-453**: target-scoped `MeasurementModel` with typed components (`σ_r`, `σ_L`, `u_cal`)
//!   and `ReferenceScope` (`SameLab` / `CrossLab`) in `fchem-specimen` (`G-ID-04`);
//! - **BD-454**: `Estimand` and registered `ProtocolTransfer` comparability in `fchem-registry`
//!   (`G-ID-70`).

use super::units::SensitivityRef;
use crate::codec::{ClaimCodec, DecodeCtx, bad_tag, tag};
use crate::refusal::{Refusal, RefusalCode, Result};
use fchem_elements::codec::{Decoder, Encoder, Field};
use fs_evidence::{Evidence, NumericalKind};

/// Canonical identifier of a named uncertainty source in the joint graph (§6.3, §6.7).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UncertaintySourceId(String);

impl UncertaintySourceId {
    /// Construct from 1..=128 ASCII bytes in `[a-zA-Z0-9._:/-]`, starting with alphanumeric.
    pub fn new(text: &str) -> Result<Self> {
        let bytes = text.as_bytes();
        let ok = !bytes.is_empty()
            && bytes.len() <= 128
            && bytes[0].is_ascii_alphanumeric()
            && bytes.iter().all(|b| {
                b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'/' | b'-')
            });
        if ok {
            Ok(Self(text.to_owned()))
        } else {
            Err(Refusal::malformed(&format!(
                "invalid UncertaintySourceId {text:?}"
            )))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Field for UncertaintySourceId {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.0);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let text: String = decoder.field()?;
        Self::new(&text).map_err(|_| fchem_elements::codec::malformed("invalid UncertaintySourceId"))
    }
}

/// Provenance scope of a named uncertainty source in the joint graph (§6.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SourceScope {
    Anchor,
    Calibration,
    IngredientLot,
    SharedFit,
    NumericalApproximation,
    ModelDiscrepancy,
    MeasurementNoise,
}

impl SourceScope {
    pub const ALL: [Self; 7] = [
        Self::Anchor,
        Self::Calibration,
        Self::IngredientLot,
        Self::SharedFit,
        Self::NumericalApproximation,
        Self::ModelDiscrepancy,
        Self::MeasurementNoise,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Anchor => "anchor",
            Self::Calibration => "calibration",
            Self::IngredientLot => "ingredient-lot",
            Self::SharedFit => "shared-fit",
            Self::NumericalApproximation => "numerical-approximation",
            Self::ModelDiscrepancy => "model-discrepancy",
            Self::MeasurementNoise => "measurement-noise",
        }
    }
}

/// The four distinct uncertainty kinds kept strictly apart by `fchem-claim::budget` (§6.3, §6.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UncertaintyKind {
    DeterministicEnclosure,
    StandardUncertainty,
    PredictiveSpread,
    DiscrepancySet,
}

impl UncertaintyKind {
    pub const ALL: [Self; 4] = [
        Self::DeterministicEnclosure,
        Self::StandardUncertainty,
        Self::PredictiveSpread,
        Self::DiscrepancySet,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DeterministicEnclosure => "DeterministicEnclosure",
            Self::StandardUncertainty => "StandardUncertainty",
            Self::PredictiveSpread => "PredictiveSpread",
            Self::DiscrepancySet => "DiscrepancySet",
        }
    }

    pub const fn tag(self) -> u8 {
        self as u8
    }

    pub fn from_tag(t: u8) -> Result<Self> {
        Self::ALL
            .get(usize::from(t))
            .copied()
            .ok_or_else(|| bad_tag("uncertainty kind", t))
    }

    /// Canonical binary encoding for standalone serialization round-trip checks (`BD-452.01`).
    pub fn encode(self) -> Vec<u8> {
        crate::codec::encode(&self)
    }

    /// Decode a canonical [`UncertaintyKind`] byte sequence.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        crate::codec::decode(bytes, DecodeCtx::default())
    }
}

impl ClaimCodec for UncertaintyKind {
    const KIND: &'static str = "uncertainty-kind";
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.tag());
    }

    fn decode_fields(decoder: &mut Decoder<'_>, _ctx: DecodeCtx<'_>) -> Result<Self> {
        Self::from_tag(tag(decoder)?)
    }
}

impl Field for UncertaintyKind {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.tag());
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let t: u8 = decoder.field()?;
        Self::from_tag(t).map_err(|_| fchem_elements::codec::malformed("invalid UncertaintyKind"))
    }
}

/// One named entry in `ChemClaim.sources` and in a joint uncertainty budget (§6.3, `BD-452.01`).
#[derive(Clone, Debug, PartialEq)]
pub struct SourceContribution {
    pub source: UncertaintySourceId,
    pub sensitivity: SensitivityRef,
    pub kind: UncertaintyKind,
}

impl SourceContribution {
    pub fn new(
        source: UncertaintySourceId,
        sensitivity: SensitivityRef,
        kind: UncertaintyKind,
    ) -> Self {
        Self {
            source,
            sensitivity,
            kind,
        }
    }

    /// Canonical binary encoding (`org.franken-chemistry.source-contribution.v1`).
    pub fn encode(&self) -> Vec<u8> {
        crate::codec::encode(self)
    }

    /// Decode canonical bytes into a [`SourceContribution`].
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        crate::codec::decode(bytes, DecodeCtx::default())
    }
}

impl ClaimCodec for SourceContribution {
    const KIND: &'static str = "source-contribution";
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.source);
        encoder.field(&self.sensitivity);
        encoder.field(&self.kind);
    }

    fn decode_fields(decoder: &mut Decoder<'_>, _ctx: DecodeCtx<'_>) -> Result<Self> {
        Ok(Self {
            source: decoder.field()?,
            sensitivity: decoder.field()?,
            kind: decoder.field()?,
        })
    }
}

impl Field for SourceContribution {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.source);
        encoder.field(&self.sensitivity);
        encoder.field(&self.kind);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self {
            source: decoder.field()?,
            sensitivity: decoder.field()?,
            kind: decoder.field()?,
        })
    }
}

/// Returns `true` iff a claim carries finite stated uncertainty that MUST name at least one
/// [`SourceContribution`] (`BD-452.01`).
pub fn claim_carries_uncertainty<T>(
    evidence: &Evidence<T>,
    declared_dispersion: Option<f64>,
) -> bool {
    let finite_pos_dispersion = declared_dispersion.is_some_and(|d| d.is_finite() && d > 0.0);
    let non_zero_interval = matches!(
        evidence.numerical.kind,
        NumericalKind::Enclosure | NumericalKind::Estimate
    ) && evidence.numerical.lo.is_finite()
        && evidence.numerical.hi.is_finite()
        && (evidence.numerical.hi - evidence.numerical.lo) > 0.0;
    finite_pos_dispersion || non_zero_interval
}

/// Reject a claim that carries uncertainty with an empty `sources` list (`BD-452.01`, `INV-CLM-73`).
pub fn validate_claim_sources<T>(
    evidence: &Evidence<T>,
    declared_dispersion: Option<f64>,
    sources: &[SourceContribution],
) -> Result<()> {
    if claim_carries_uncertainty(evidence, declared_dispersion) && sources.is_empty() {
        return Err(Refusal::new(
            RefusalCode::UnstatedUncertainty,
            "claim carries finite uncertainty with no named SourceContributions (INV-CLM-73; BD-452.01)",
            "List every named UncertaintySourceId and SensitivityRef in ChemClaim.sources.",
        ));
    }
    Ok(())
}
