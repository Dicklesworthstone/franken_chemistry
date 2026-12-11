//! Semantic `Estimand`, `ProtocolTransfer`, canonical estimand digests, and comparability checks
//! (`BD-454.01`–`BD-454.05`; plan §8.1, §8.7; **ADR-073**, **INV-ID-04**, **G-ID-70**).
//!
//! A key and a protocol hash fix bytes, not meaning (EP-26). Every property key in use names an
//! [`Estimand`] while implementation identity stays separate, and [`comparable`] answers `Same`,
//! `TransferRequired(mapping)` or `Incomparable(reason)` before any pooling, scoring or anchoring.
//!
//! **Operator by reference (`BD-454.01`).** `MeasurementModel` belongs to `fchem-specimen`
//! (`BD-453`, §8.4), which sits above `fchem-registry` (§44.2 rows 7–8). This crate holds
//! `operator` only as [`MeasurementOperatorRef`] and compares operators by reference without
//! reading or dereferencing any `MeasurementModel`.
//!
//! **ProtocolCard digest hand-off (`BD-454.02`).** [`estimand_digest`] exports the canonical
//! 32-byte [`EstimandId`] for `ProtocolCard`s (L4, `fchem-protocol`) to carry without depending on
//! `fchem-protocol`; digest carriage on cards is verified at `BD-142`.

pub mod comparable;

use crate::record::keys::{MethodFamily, is_snake_case};
use crate::refusal::{Error, Refusal, RefusalCode, Result};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id, IdKind};
use fs_evidence::ValidityDomain;
use fs_qty::QuantitySpec;
use fs_qty::semantic::{
    AngleDomain, AttenuationConvention, CompositionBasis, FrequencyConvention, HardnessScale,
    MoistureBasis, QuantityKind, StrainBasis, StrainComponent,
};
use std::collections::BTreeMap;

pub use comparable::{
    CardSelector, Comparability, EligibleCard, IncomparableReason, JointSupportQuery,
    SelectedCard, SupportRecord, TransferRegistry, check_comparable_for_use, check_joint_support,
    comparable, compare_selected_cards, select_card,
};

/// Identity kind of an [`Estimand`] (`fchem:estimand:<hex64>`).
#[derive(Debug)]
pub enum EstimandKind {}
impl IdKind for EstimandKind {
    const KIND: &'static str = "estimand";
}
/// Full 32-byte content-addressed identity of an [`Estimand`].
pub type EstimandId = Id<EstimandKind>;

/// Identity kind of a [`ProtocolTransfer`] (`fchem:protocol-transfer:<hex64>`).
#[derive(Debug)]
pub enum ProtocolTransferKind {}
impl IdKind for ProtocolTransferKind {
    const KIND: &'static str = "protocol-transfer";
}
/// Full 32-byte content-addressed identity of a [`ProtocolTransfer`].
pub type ProtocolTransferId = Id<ProtocolTransferKind>;

/// Identity kind of an estimand-bound property key (`fchem:estimand-key:<hex64>`).
#[derive(Debug)]
pub enum EstimandKeyKind {}
impl IdKind for EstimandKeyKind {
    const KIND: &'static str = "estimand-key";
}
/// Full 32-byte identity of a registry key bound to its [`Estimand`] digest (`BD-454.02`).
pub type EstimandKeyId = Id<EstimandKeyKind>;

fn check_token(field: &str, text: &str) -> Result<()> {
    if text.is_empty() || text.len() > 128 {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!("{field} `{text}` must be 1..=128 ASCII bytes"),
            format!("Provide a non-empty canonical `{field}` identifier."),
        )
        .into());
    }
    if !text
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':' | b'/'))
    {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!("{field} `{text}` contains disallowed characters"),
            format!("Use ASCII [A-Za-z0-9._:/-] for `{field}`."),
        )
        .into());
    }
    Ok(())
}

/// Normalize `-0.0` to `+0.0` so zero has one canonical IEEE-754 bit pattern.
#[inline]
fn canon_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

/// Wrapper for exact `f64` IEEE-754 bit framing inside `fchem_elements::codec`.
#[derive(Clone, Copy, Debug)]
struct Bits(f64);

impl Field for Bits {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0.to_bits().to_le_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(f64::from_bits(u64::from_le_bytes(decoder.raw::<8>()?))))
    }
}

/// Nested pre-encoded framed bytes inside `Encoder`/`Decoder`.
struct Nested(Vec<u8>);

impl Field for Nested {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(decoder.rest().to_vec()))
    }
}

/// Exhaustive canonical spelling of every `fs_qty::semantic::QuantityKind` (42 variants).
pub const QUANTITY_KINDS: [QuantityKind; 42] = [
    QuantityKind::AbsoluteTemperature,
    QuantityKind::TemperatureDifference,
    QuantityKind::Angle(AngleDomain::Mechanical),
    QuantityKind::Angle(AngleDomain::Electrical),
    QuantityKind::AngularVelocity(AngleDomain::Mechanical),
    QuantityKind::AngularVelocity(AngleDomain::Electrical),
    QuantityKind::Torque,
    QuantityKind::Energy,
    QuantityKind::Pressure,
    QuantityKind::Stress,
    QuantityKind::Strain {
        basis: StrainBasis::Tensor,
        component: StrainComponent::Normal,
    },
    QuantityKind::Strain {
        basis: StrainBasis::Tensor,
        component: StrainComponent::Shear,
    },
    QuantityKind::Strain {
        basis: StrainBasis::Engineering,
        component: StrainComponent::Normal,
    },
    QuantityKind::Strain {
        basis: StrainBasis::Engineering,
        component: StrainComponent::Shear,
    },
    QuantityKind::Composition(CompositionBasis::MassFraction),
    QuantityKind::Composition(CompositionBasis::MoleFraction),
    QuantityKind::Composition(CompositionBasis::VolumeFraction),
    QuantityKind::Mass,
    QuantityKind::Amount,
    QuantityKind::MolarMass,
    QuantityKind::MassConcentration,
    QuantityKind::AmountConcentration,
    QuantityKind::Entropy,
    QuantityKind::HeatCapacity,
    QuantityKind::AcousticPressure,
    QuantityKind::AcousticPower,
    QuantityKind::Frequency(FrequencyConvention::Cyclic),
    QuantityKind::Frequency(FrequencyConvention::Angular),
    QuantityKind::Moisture(MoistureBasis::DryMass),
    QuantityKind::Moisture(MoistureBasis::WetMass),
    QuantityKind::Moisture(MoistureBasis::RelativeHumidity),
    QuantityKind::Hardness(HardnessScale::RockwellC),
    QuantityKind::Hardness(HardnessScale::Vickers),
    QuantityKind::Hardness(HardnessScale::Brinell),
    QuantityKind::Hardness(HardnessScale::ShoreA),
    QuantityKind::Hardness(HardnessScale::ShoreD),
    QuantityKind::IndentationHardness,
    QuantityKind::Attenuation(AttenuationConvention::AmplitudeNepersPerMetre),
    QuantityKind::Attenuation(AttenuationConvention::PowerNepersPerMetre),
    QuantityKind::Attenuation(AttenuationConvention::DecibelsPerMetre),
    QuantityKind::ThermalConductivity,
    QuantityKind::OpticalExtinctionCoefficient,
];

/// Canonical registry spelling of a `fs_qty::semantic::QuantityKind` (exhaustive match, no wildcard).
pub fn quantity_kind_name(kind: QuantityKind) -> &'static str {
    match kind {
        QuantityKind::AbsoluteTemperature => "absolute-temperature",
        QuantityKind::TemperatureDifference => "temperature-difference",
        QuantityKind::Angle(AngleDomain::Mechanical) => "angle-mechanical",
        QuantityKind::Angle(AngleDomain::Electrical) => "angle-electrical",
        QuantityKind::AngularVelocity(AngleDomain::Mechanical) => "angular-velocity-mechanical",
        QuantityKind::AngularVelocity(AngleDomain::Electrical) => "angular-velocity-electrical",
        QuantityKind::Torque => "torque",
        QuantityKind::Energy => "energy",
        QuantityKind::Pressure => "pressure",
        QuantityKind::Stress => "stress",
        QuantityKind::Strain { basis, component } => match (basis, component) {
            (StrainBasis::Tensor, StrainComponent::Normal) => "strain-tensor-normal",
            (StrainBasis::Tensor, StrainComponent::Shear) => "strain-tensor-shear",
            (StrainBasis::Engineering, StrainComponent::Normal) => "strain-engineering-normal",
            (StrainBasis::Engineering, StrainComponent::Shear) => "strain-engineering-shear",
        },
        QuantityKind::Composition(CompositionBasis::MassFraction) => "composition-mass-fraction",
        QuantityKind::Composition(CompositionBasis::MoleFraction) => "composition-mole-fraction",
        QuantityKind::Composition(CompositionBasis::VolumeFraction) => {
            "composition-volume-fraction"
        }
        QuantityKind::Mass => "mass",
        QuantityKind::Amount => "amount",
        QuantityKind::MolarMass => "molar-mass",
        QuantityKind::MassConcentration => "mass-concentration",
        QuantityKind::AmountConcentration => "amount-concentration",
        QuantityKind::Entropy => "entropy",
        QuantityKind::HeatCapacity => "heat-capacity",
        QuantityKind::AcousticPressure => "acoustic-pressure",
        QuantityKind::AcousticPower => "acoustic-power",
        QuantityKind::Frequency(FrequencyConvention::Cyclic) => "cyclic-frequency",
        QuantityKind::Frequency(FrequencyConvention::Angular) => "angular-frequency",
        QuantityKind::Moisture(MoistureBasis::DryMass) => "moisture-dry-mass",
        QuantityKind::Moisture(MoistureBasis::WetMass) => "moisture-wet-mass",
        QuantityKind::Moisture(MoistureBasis::RelativeHumidity) => "relative-humidity",
        QuantityKind::Hardness(HardnessScale::RockwellC) => "hardness-rockwell-c",
        QuantityKind::Hardness(HardnessScale::Vickers) => "hardness-vickers",
        QuantityKind::Hardness(HardnessScale::Brinell) => "hardness-brinell",
        QuantityKind::Hardness(HardnessScale::ShoreA) => "hardness-shore-a",
        QuantityKind::Hardness(HardnessScale::ShoreD) => "hardness-shore-d",
        QuantityKind::IndentationHardness => "indentation-hardness",
        QuantityKind::Attenuation(AttenuationConvention::AmplitudeNepersPerMetre) => {
            "attenuation-amplitude-np-per-m"
        }
        QuantityKind::Attenuation(AttenuationConvention::PowerNepersPerMetre) => {
            "attenuation-power-np-per-m"
        }
        QuantityKind::Attenuation(AttenuationConvention::DecibelsPerMetre) => {
            "attenuation-db-per-m"
        }
        QuantityKind::ThermalConductivity => "thermal-conductivity",
        QuantityKind::OpticalExtinctionCoefficient => "optical-extinction-coefficient",
    }
}

/// Parse a canonical `QuantityKind` spelling, refusing unknown spellings (`None`).
pub fn parse_quantity_kind(name: &str) -> Option<QuantityKind> {
    QUANTITY_KINDS
        .into_iter()
        .find(|k| quantity_kind_name(*k) == name)
}

/// Closed population/observation scale of an [`Estimand`] (§8.1; `BD-454.01`).
/// Unlisted spellings are refused fail-closed, never mapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PopulationScale {
    Specimen,
    Lot,
    FormulationFamily,
    LatentProperty,
    NextObservation,
}

impl PopulationScale {
    pub const ALL: [Self; 5] = [
        Self::Specimen,
        Self::Lot,
        Self::FormulationFamily,
        Self::LatentProperty,
        Self::NextObservation,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Specimen => "specimen",
            Self::Lot => "lot",
            Self::FormulationFamily => "formulation_family",
            Self::LatentProperty => "latent_property",
            Self::NextObservation => "next_observation",
        }
    }

    /// Parse one of the five §8.1 `PopulationScale` spellings; unlisted cases refuse fail-closed.
    pub fn parse(text: &str) -> Result<Self> {
        Self::ALL.into_iter().find(|v| v.as_str() == text).ok_or_else(|| {
            Refusal::new(
                RefusalCode::MissingAxis,
                format!("unlisted PopulationScale `{text}` refused (closed §8.1 vocabulary)"),
                "Use one of: specimen, lot, formulation_family, latent_property, next_observation.",
            )
            .into()
        })
    }
}

impl Field for PopulationScale {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(self.as_str());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let text: String = decoder.field()?;
        Self::parse(&text).map_err(|_| codec::malformed("unlisted PopulationScale"))
    }
}

/// Closed §8.6 state checkpoint class carried in [`InterventionSpec`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CheckpointClass {
    AsPrepared,
    Conditioned,
    Aged,
    PostExposure,
    Recovered,
}

impl CheckpointClass {
    pub const ALL: [Self; 5] = [
        Self::AsPrepared,
        Self::Conditioned,
        Self::Aged,
        Self::PostExposure,
        Self::Recovered,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AsPrepared => "as_prepared",
            Self::Conditioned => "conditioned",
            Self::Aged => "aged",
            Self::PostExposure => "post_exposure",
            Self::Recovered => "recovered",
        }
    }

    pub fn parse(text: &str) -> Result<Self> {
        Self::ALL.into_iter().find(|v| v.as_str() == text).ok_or_else(|| {
            Refusal::new(
                RefusalCode::MissingAxis,
                format!("unlisted CheckpointClass `{text}` refused (closed §8.6 vocabulary)"),
                "Use one of: as_prepared, conditioned, aged, post_exposure, recovered.",
            )
            .into()
        })
    }
}

impl Field for CheckpointClass {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(self.as_str());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let text: String = decoder.field()?;
        Self::parse(&text).map_err(|_| codec::malformed("unlisted CheckpointClass"))
    }
}

/// Conditioning, exposure route, and §8.6 state checkpoint class of an [`Estimand`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InterventionSpec {
    pub conditioning: String,
    pub exposure_route: String,
    pub checkpoint_class: CheckpointClass,
}

impl InterventionSpec {
    pub fn new(
        conditioning: impl Into<String>,
        exposure_route: impl Into<String>,
        checkpoint_class: CheckpointClass,
    ) -> Result<Self> {
        let spec = Self {
            conditioning: conditioning.into(),
            exposure_route: exposure_route.into(),
            checkpoint_class,
        };
        spec.validate()?;
        Ok(spec)
    }

    /// Validate all fields (including for struct-literal instances).
    pub fn validate(&self) -> Result<()> {
        check_token("conditioning", &self.conditioning)?;
        check_token("exposure_route", &self.exposure_route)?;
        Ok(())
    }
}

impl Field for InterventionSpec {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.conditioning);
        encoder.str_field(&self.exposure_route);
        encoder.field(&self.checkpoint_class);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let conditioning: String = decoder.field()?;
        let exposure_route: String = decoder.field()?;
        let checkpoint_class: CheckpointClass = decoder.field()?;
        Self::new(conditioning, exposure_route, checkpoint_class)
            .map_err(|_| codec::malformed("invalid InterventionSpec"))
    }
}

/// Calibration state of a measurement channel/axis (§8.1; G-ID-70 arm 3).
/// Identical extraction code running on an `Uncalibrated` axis inherits NO metrological equivalence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CalibrationStatus {
    Calibrated,
    Uncalibrated,
}

impl CalibrationStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Calibrated => "calibrated",
            Self::Uncalibrated => "uncalibrated",
        }
    }

    pub fn parse(text: &str) -> Result<Self> {
        match text {
            "calibrated" => Ok(Self::Calibrated),
            "uncalibrated" => Ok(Self::Uncalibrated),
            _ => Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("unlisted CalibrationStatus `{text}` refused"),
                "Use `calibrated` or `uncalibrated`.",
            )
            .into()),
        }
    }
}

impl Field for CalibrationStatus {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(self.as_str());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let text: String = decoder.field()?;
        Self::parse(&text).map_err(|_| codec::malformed("invalid CalibrationStatus"))
    }
}

/// Reference to a measurement operator (`BD-454.01`; §8.1, §8.4).
///
/// Held strictly by reference: `fchem-registry` never reads or dereferences `fchem-specimen`'s
/// `MeasurementModel` (`BD-453`), keeping crate layering (§44.2 rows 7–8) strictly acyclic.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeasurementOperatorRef {
    pub operator_id: String,
    pub method_family: MethodFamily,
    pub convention: String,
    pub implementation_id: String,
    pub calibration: CalibrationStatus,
}

impl MeasurementOperatorRef {
    pub fn new(
        operator_id: impl Into<String>,
        method_family: MethodFamily,
        convention: impl Into<String>,
        implementation_id: impl Into<String>,
        calibration: CalibrationStatus,
    ) -> Result<Self> {
        let op = Self {
            operator_id: operator_id.into(),
            method_family,
            convention: convention.into(),
            implementation_id: implementation_id.into(),
            calibration,
        };
        op.validate()?;
        Ok(op)
    }

    /// Validate all token fields (including for struct-literal instances).
    pub fn validate(&self) -> Result<()> {
        check_token("operator_id", &self.operator_id)?;
        check_token("convention", &self.convention)?;
        check_token("implementation_id", &self.implementation_id)?;
        Ok(())
    }
}

impl Field for MeasurementOperatorRef {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.operator_id);
        encoder.str_field(self.method_family.as_str());
        encoder.str_field(&self.convention);
        encoder.str_field(&self.implementation_id);
        encoder.field(&self.calibration);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let operator_id: String = decoder.field()?;
        let method_text: String = decoder.field()?;
        let method_family = MethodFamily::parse(&method_text)
            .ok_or_else(|| codec::malformed("invalid MethodFamily"))?;
        let convention: String = decoder.field()?;
        let implementation_id: String = decoder.field()?;
        let calibration: CalibrationStatus = decoder.field()?;
        Self::new(
            operator_id,
            method_family,
            convention,
            implementation_id,
            calibration,
        )
        .map_err(|_| codec::malformed("invalid MeasurementOperatorRef"))
    }
}

/// One axis entry inside [`TargetCondition`]: finite stated interval `[lo, hi]` (`-0.0` normalized
/// to `+0.0`) or explicitly unknown (`*_known [0,0]`, INV-ID-03).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConditionAxis {
    Stated { lo_bits: u64, hi_bits: u64 },
    Unknown,
}

impl Ord for ConditionAxis {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (*self, *other) {
            (Self::Unknown, Self::Unknown) => std::cmp::Ordering::Equal,
            (Self::Unknown, Self::Stated { .. }) => std::cmp::Ordering::Less,
            (Self::Stated { .. }, Self::Unknown) => std::cmp::Ordering::Greater,
            (
                Self::Stated {
                    lo_bits: a_lo,
                    hi_bits: a_hi,
                },
                Self::Stated {
                    lo_bits: b_lo,
                    hi_bits: b_hi,
                },
            ) => f64::from_bits(a_lo)
                .total_cmp(&f64::from_bits(b_lo))
                .then_with(|| f64::from_bits(a_hi).total_cmp(&f64::from_bits(b_hi))),
        }
    }
}

impl PartialOrd for ConditionAxis {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl ConditionAxis {
    pub fn point(value: f64) -> Result<Self> {
        Self::interval(value, value)
    }

    pub fn interval(lo: f64, hi: f64) -> Result<Self> {
        if !lo.is_finite() || !hi.is_finite() || lo > hi {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("condition interval [{lo}, {hi}] must be finite with lo <= hi"),
                "Supply finite ordered bounds or ConditionAxis::Unknown.",
            )
            .into());
        }
        Ok(Self::Stated {
            lo_bits: canon_zero(lo).to_bits(),
            hi_bits: canon_zero(hi).to_bits(),
        })
    }

    /// Validate finite ordered bounds and canonical `+0.0` (refusing raw `NaN`, `Inf`, `lo > hi`,
    /// or `-0.0` constructed directly via `ConditionAxis::Stated { .. }`).
    pub fn validate(self) -> Result<()> {
        match self {
            Self::Unknown => Ok(()),
            Self::Stated { lo_bits, hi_bits } => {
                let lo = f64::from_bits(lo_bits);
                let hi = f64::from_bits(hi_bits);
                if !lo.is_finite() || !hi.is_finite() || lo > hi {
                    return Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        format!("ConditionAxis bounds [{lo}, {hi}] must be finite with lo <= hi"),
                        "Supply finite ordered bounds via ConditionAxis::point or ConditionAxis::interval.",
                    )
                    .into());
                }
                if (lo == 0.0 && lo.is_sign_negative()) || (hi == 0.0 && hi.is_sign_negative()) {
                    return Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        "ConditionAxis contains non-canonical -0.0 bits",
                        "Construct ConditionAxis via ConditionAxis::point or ConditionAxis::interval.",
                    )
                    .into());
                }
                Ok(())
            }
        }
    }

    pub fn bounds(self) -> Option<(f64, f64)> {
        match self {
            Self::Stated { lo_bits, hi_bits } => {
                Some((f64::from_bits(lo_bits), f64::from_bits(hi_bits)))
            }
            Self::Unknown => None,
        }
    }
}

impl Field for ConditionAxis {
    fn encode_payload(&self, encoder: &mut Encoder) {
        match *self {
            Self::Stated { lo_bits, hi_bits } => {
                encoder.field(&1u8);
                encoder.field(&lo_bits);
                encoder.field(&hi_bits);
            }
            Self::Unknown => {
                encoder.field(&0u8);
            }
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        match tag {
            0 => Ok(Self::Unknown),
            1 => {
                let lo_bits: u64 = decoder.field()?;
                let hi_bits: u64 = decoder.field()?;
                let lo = f64::from_bits(lo_bits);
                let hi = f64::from_bits(hi_bits);
                if !lo.is_finite() || !hi.is_finite() || lo > hi {
                    return Err(codec::malformed("invalid ConditionAxis bounds"));
                }
                if (lo == 0.0 && lo.is_sign_negative()) || (hi == 0.0 && hi.is_sign_negative()) {
                    return Err(codec::malformed("non-canonical -0.0 in ConditionAxis"));
                }
                Ok(Self::Stated { lo_bits, hi_bits })
            }
            _ => Err(codec::malformed("invalid ConditionAxis tag")),
        }
    }
}

/// Declared target condition axes (heating rate, frequency, T, RH, etc.) in canonical `BTreeMap`
/// key order so estimand identity is independent of source/insertion order (`BD-454.01`, `.02`).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TargetCondition {
    axes: BTreeMap<String, ConditionAxis>,
}

impl TargetCondition {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_axes(
        axes: impl IntoIterator<Item = (impl Into<String>, ConditionAxis)>,
    ) -> Result<Self> {
        let mut map = BTreeMap::new();
        for (axis, state) in axes {
            let axis = axis.into();
            if !is_snake_case(&axis) {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!("target condition axis `{axis}` is not snake_case"),
                    "Declare target condition axes in snake_case (§8.1).",
                )
                .into());
            }
            state.validate()?;
            if map.insert(axis.clone(), state).is_some() {
                return Err(Error::rejected(format!(
                    "duplicate target condition axis `{axis}`"
                )));
            }
        }
        Ok(Self { axes: map })
    }

    pub fn with_axis(mut self, axis: impl Into<String>, state: ConditionAxis) -> Result<Self> {
        let axis = axis.into();
        if !is_snake_case(&axis) {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("target condition axis `{axis}` is not snake_case"),
                "Declare target condition axes in snake_case (§8.1).",
            )
            .into());
        }
        state.validate()?;
        self.axes.insert(axis, state);
        Ok(self)
    }

    pub fn validate(&self) -> Result<()> {
        for (axis, state) in &self.axes {
            if !is_snake_case(axis) {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!("target condition axis `{axis}` is not snake_case"),
                    "Declare target condition axes in snake_case (§8.1).",
                )
                .into());
            }
            state.validate()?;
        }
        Ok(())
    }

    pub fn axes(&self) -> &BTreeMap<String, ConditionAxis> {
        &self.axes
    }
}

impl Field for TargetCondition {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&(self.axes.len() as u64).to_le_bytes());
        for (axis, state) in &self.axes {
            encoder.str_field(axis);
            encoder.field(state);
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let count = decoder.count(16)?;
        let mut axes = BTreeMap::new();
        let mut prev: Option<String> = None;
        for _ in 0..count {
            let axis: String = decoder.field()?;
            if !is_snake_case(&axis) {
                return Err(codec::malformed("non-snake_case TargetCondition axis"));
            }
            if prev.as_ref().is_some_and(|p| *p >= axis) {
                return Err(codec::malformed("TargetCondition axes not strictly sorted"));
            }
            let state: ConditionAxis = decoder.field()?;
            axes.insert(axis.clone(), state);
            prev = Some(axis);
        }
        Ok(Self { axes })
    }
}

/// Semantic estimand named by every property key, card and `ProtocolCard` (§8.1 verbatim; `BD-454.01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estimand {
    pub quantity: QuantityKind,
    pub scale: PopulationScale,
    pub history: InterventionSpec,
    pub operator: MeasurementOperatorRef,
    pub condition: TargetCondition,
}

impl Estimand {
    pub fn new(
        quantity: QuantityKind,
        scale: PopulationScale,
        history: InterventionSpec,
        operator: MeasurementOperatorRef,
        condition: TargetCondition,
    ) -> Self {
        Self {
            quantity,
            scale,
            history,
            operator,
            condition,
        }
    }

    /// Validate all fields (including for struct-literal `Estimand` instances).
    pub fn validate(&self) -> Result<()> {
        self.history.validate()?;
        self.operator.validate()?;
        self.condition.validate()?;
        Ok(())
    }

    /// Canonical 32-byte BLAKE3 digest of this estimand (`BD-454.02`).
    pub fn digest(&self) -> EstimandId {
        estimand_digest(self)
    }

    /// Canonical `b3:<hex64>` rendering of the estimand digest for §56.0 logs.
    pub fn digest_b3(&self) -> String {
        format!("b3:{}", fs_blake3::ContentHash(*self.digest().as_bytes()).to_hex())
    }
}

impl Canonical for Estimand {
    type Kind = EstimandKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.str_field(quantity_kind_name(self.quantity));
        encoder.field(&self.scale);
        encoder.field(&self.history);
        encoder.field(&self.operator);
        encoder.field(&self.condition);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let qname: String = decoder.field()?;
        let quantity = parse_quantity_kind(&qname)
            .ok_or_else(|| codec::malformed("unknown QuantityKind in Estimand"))?;
        let scale: PopulationScale = decoder.field()?;
        let history: InterventionSpec = decoder.field()?;
        let operator: MeasurementOperatorRef = decoder.field()?;
        let condition: TargetCondition = decoder.field()?;
        Ok(Self {
            quantity,
            scale,
            history,
            operator,
            condition,
        })
    }
}

/// Exported canonical 32-byte estimand digest (`BD-454.02`) for `fchem-registry` keys and L4
/// `ProtocolCard`s to carry (verified on `ProtocolCard`s at `BD-142`; requires no `fchem-protocol`
/// dependency).
pub fn estimand_digest(estimand: &Estimand) -> EstimandId {
    Id::of(estimand)
}

/// Derive the semantic [`Estimand`] of a `seed-v1` Tg row from its physical source identity,
/// `MethodFamily`, and declared unknown-context axes (without depending on the indexed key
/// spelling `source_key`, `compiled_key`, or `target_key`; `BD-454.06`, §30.6).
pub fn estimand_for_seed_v1_row(
    pack_id: &str,
    claim_id: &str,
    method: MethodFamily,
    unknown_axes: &[&str],
) -> Result<Estimand> {
    check_token("pack_id", pack_id)?;
    check_token("claim_id", claim_id)?;
    let mut axes: BTreeMap<String, ConditionAxis> = BTreeMap::new();
    for &ax in unknown_axes {
        let base = ax.strip_suffix("_known").unwrap_or(ax);
        if !is_snake_case(base) {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("seed-v1 unknown axis `{ax}` is not snake_case"),
                "Supply canonical snake_case axis names.",
            )
            .into());
        }
        axes.insert(base.to_owned(), ConditionAxis::Unknown);
    }
    if axes.is_empty() {
        axes.insert("test_method".to_owned(), ConditionAxis::Unknown);
    }
    // Historical seed-v1 rows lack stated calibration/convention (all carry `*_known [0,0]`).
    let calibration = CalibrationStatus::Uncalibrated;
    let operator = MeasurementOperatorRef::new(
        format!("op:seed_v1:{pack_id}:{claim_id}"),
        method,
        format!("seed_v1_{}_unknown_convention", method.as_str()),
        "impl:seed-v1-upstream",
        calibration,
    )?;
    let condition = TargetCondition::from_axes(axes)?;
    Ok(Estimand::new(
        QuantityKind::AbsoluteTemperature,
        PopulationScale::Specimen,
        InterventionSpec::new("seed_v1_historical", "as_received", CheckpointClass::AsPrepared)?,
        operator,
        condition,
    ))
}

/// Derive the semantic [`Estimand`] represented by a validated [`crate::Rekey`] record (`BD-454.06`).
/// Depends ONLY on the physical row identity, `method_family`, and `*_known [0,0]` axes — never on
/// `source_key`, `compiled_key`, `target_key`, or `source_label` — so lossless `seed-v1` re-keying
/// preserves every estimand by construction.
pub fn estimand_of_rekey(rekey: &crate::record::rekey::Rekey) -> Result<Estimand> {
    let unknown_axes: Vec<&str> = rekey
        .added_axes()
        .iter()
        .filter(|a| a.is_unknown_context())
        .map(|a| a.name())
        .collect();
    estimand_for_seed_v1_row(
        rekey.pack().pack_id(),
        rekey.claim_id(),
        rekey.method_family(),
        &unknown_axes,
    )
}

/// Named uncertainty source identifier carried by [`ProtocolTransfer::uncertainty`] into
/// `fchem-claim::budget`'s joint uncertainty graph (`BD-452.01`, `BD-454.01`; §6.7, §8.1).
/// Shares exact syntax with `fchem-claim::UncertaintySourceId`: 1..=128 ASCII bytes starting with
/// `[A-Za-z0-9]` followed by `[A-Za-z0-9._:/-]`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UncertaintySourceId(String);

impl UncertaintySourceId {
    pub fn parse(text: &str) -> Result<Self> {
        check_token("uncertainty_source_id", text)?;
        if !text.as_bytes()[0].is_ascii_alphanumeric() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!(
                    "uncertainty_source_id `{text}` must start with an ASCII letter or digit (matching fchem-claim::UncertaintySourceId)"
                ),
                "Start UncertaintySourceId with [A-Za-z0-9].",
            )
            .into());
        }
        Ok(Self(text.to_owned()))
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
        Self::parse(&text).map_err(|_| codec::malformed("invalid UncertaintySourceId"))
    }
}

/// Reference to a registered transfer model carrying its content digest (`BD-454.01`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransferModelRef {
    pub model_id: String,
    pub revision: String,
    pub content_hash: [u8; 32],
}

impl TransferModelRef {
    pub fn new(
        model_id: impl Into<String>,
        revision: impl Into<String>,
        content_hash: [u8; 32],
    ) -> Result<Self> {
        let model = Self {
            model_id: model_id.into(),
            revision: revision.into(),
            content_hash,
        };
        model.validate()?;
        Ok(model)
    }

    /// Validate token fields (including for struct-literal instances).
    pub fn validate(&self) -> Result<()> {
        check_token("transfer_model_id", &self.model_id)?;
        check_token("transfer_model_revision", &self.revision)?;
        Ok(())
    }
}

impl Field for TransferModelRef {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.model_id);
        encoder.str_field(&self.revision);
        encoder.raw(&self.content_hash);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let model_id: String = decoder.field()?;
        let revision: String = decoder.field()?;
        let hash = decoder.raw::<32>()?;
        Self::new(model_id, revision, hash)
            .map_err(|_| codec::malformed("invalid TransferModelRef"))
    }
}

/// Endpoint of a [`ProtocolTransfer`]: either a semantic [`EstimandId`] or an implementation-pinned
/// `(estimand, implementation_id)` pair (e.g. an instrument software revision; §8.1, G-ID-70).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EstimandOrImpl {
    Estimand(EstimandId),
    Implementation {
        estimand: EstimandId,
        implementation_id: String,
    },
}

impl EstimandOrImpl {
    pub fn implementation(
        estimand: EstimandId,
        implementation_id: impl Into<String>,
    ) -> Result<Self> {
        let implementation_id = implementation_id.into();
        check_token("implementation_id", &implementation_id)?;
        Ok(Self::Implementation {
            estimand,
            implementation_id,
        })
    }

    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Estimand(_) => Ok(()),
            Self::Implementation {
                implementation_id, ..
            } => check_token("implementation_id", implementation_id),
        }
    }

    pub fn matches(&self, estimand: &Estimand) -> bool {
        match self {
            Self::Estimand(id) => *id == estimand.digest(),
            Self::Implementation {
                estimand: id,
                implementation_id,
            } => *id == estimand.digest() && estimand.operator.implementation_id == *implementation_id,
        }
    }
}

impl Field for EstimandOrImpl {
    fn encode_payload(&self, encoder: &mut Encoder) {
        match self {
            Self::Estimand(id) => {
                encoder.field(&0u8);
                encoder.field(id);
            }
            Self::Implementation {
                estimand,
                implementation_id,
            } => {
                encoder.field(&1u8);
                encoder.field(estimand);
                encoder.str_field(implementation_id);
            }
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        match tag {
            0 => Ok(Self::Estimand(decoder.field()?)),
            1 => {
                let estimand: EstimandId = decoder.field()?;
                let implementation_id: String = decoder.field()?;
                Self::implementation(estimand, implementation_id)
                    .map_err(|_| codec::malformed("invalid EstimandOrImpl"))
            }
            _ => Err(codec::malformed("invalid EstimandOrImpl tag")),
        }
    }
}

fn encode_validity_domain(encoder: &mut Encoder, domain: &ValidityDomain) {
    let mut inner = Encoder::new();
    inner.raw(&(domain.bounds().len() as u64).to_le_bytes());
    for (axis, (lo, hi)) in domain.bounds() {
        inner.str_field(axis);
        inner.field(&Bits(canon_zero(*lo)));
        inner.field(&Bits(canon_zero(*hi)));
        let quantity = domain
            .axis_quantities()
            .get(axis)
            .map(|q| Nested(q.canonical_bytes().to_vec()));
        inner.field(&quantity);
    }
    encoder.field(&Nested(inner.finish()));
}

fn decode_validity_domain(decoder: &mut Decoder<'_>) -> fchem_elements::Result<ValidityDomain> {
    let Nested(bytes) = decoder.field()?;
    let mut inner = Decoder::new(&bytes);
    let count = inner.count(32)?;
    let mut domain = ValidityDomain::unconstrained();
    let mut prev: Option<String> = None;
    for _ in 0..count {
        let axis: String = inner.field()?;
        if prev.as_ref().is_some_and(|p| *p >= axis) {
            return Err(codec::malformed("ValidityDomain axes not strictly sorted"));
        }
        let lo = inner.field::<Bits>()?.0;
        let hi = inner.field::<Bits>()?.0;
        if !lo.is_finite() || !hi.is_finite() || lo > hi {
            return Err(codec::malformed("ValidityDomain bounds must be finite and ordered"));
        }
        if (lo == 0.0 && lo.is_sign_negative()) || (hi == 0.0 && hi.is_sign_negative()) {
            return Err(codec::malformed("non-canonical -0.0 in ValidityDomain"));
        }
        let quantity = match inner.field::<Option<Nested>>()? {
            None => None,
            Some(Nested(q)) => Some(
                QuantitySpec::from_canonical_bytes(&q)
                    .map_err(|_| codec::malformed("invalid ValidityDomain QuantitySpec"))?,
            ),
        };
        let axis_dom = match quantity {
            Some(q) => ValidityDomain::unconstrained().with_quantity(axis.clone(), q, lo, hi),
            None => ValidityDomain::unconstrained().with(axis.clone(), lo, hi),
        };
        domain = domain.intersect(&axis_dom);
        prev = Some(axis);
    }
    inner.finish()?;
    Ok(domain)
}

/// Explicit, uncertain transfer model bridging two estimands or protocol implementations
/// (§8.1 verbatim; `BD-454.01`, **INV-ID-04**, **G-ID-70**).
#[derive(Clone, Debug, PartialEq)]
pub struct ProtocolTransfer {
    pub from: EstimandOrImpl,
    pub to: EstimandOrImpl,
    pub mapping: TransferModelRef,
    pub uncertainty: UncertaintySourceId,
    pub domain: ValidityDomain,
    pub version: u32,
}

impl ProtocolTransfer {
    pub fn new(
        from: EstimandOrImpl,
        to: EstimandOrImpl,
        mapping: TransferModelRef,
        uncertainty: UncertaintySourceId,
        domain: ValidityDomain,
        version: u32,
    ) -> Result<Self> {
        let transfer = Self {
            from,
            to,
            mapping,
            uncertainty,
            domain,
            version,
        };
        transfer.validate()?;
        Ok(transfer)
    }

    /// Validate all structural, token, and domain invariants (including for struct-literal instances).
    pub fn validate(&self) -> Result<()> {
        if self.version == 0 {
            return Err(Error::rejected("ProtocolTransfer.version must be >= 1"));
        }
        self.from.validate()?;
        self.to.validate()?;
        self.mapping.validate()?;
        if self.from == self.to {
            return Err(Error::rejected(
                "ProtocolTransfer endpoints `from` and `to` must differ",
            ));
        }
        if self.domain.is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "ProtocolTransfer ValidityDomain is empty (contradictory or physically invalid bounds)",
                "Supply a non-empty, physically valid ValidityDomain.",
            )
            .into());
        }
        for (axis, (lo, hi)) in self.domain.bounds() {
            if !lo.is_finite() || !hi.is_finite() || lo > hi {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!(
                        "ProtocolTransfer domain axis `{axis}` has invalid bounds [{lo}, {hi}]"
                    ),
                    "Supply finite ordered ValidityDomain bounds.",
                )
                .into());
            }
        }
        Ok(())
    }

    /// Canonical 32-byte content-addressed identity of this `ProtocolTransfer`.
    pub fn id(&self) -> ProtocolTransferId {
        Id::of(self)
    }

    /// True iff `self.domain` is valid/non-empty and every axis it bounds is stated, finite,
    /// ordered, and contained on `cond` (fail-closed on `NaN`, non-finite, or empty domains).
    pub fn domain_covers(&self, cond: &TargetCondition) -> bool {
        if self.domain.is_empty() {
            return false;
        }
        for (axis, (dlo, dhi)) in self.domain.bounds() {
            if !dlo.is_finite() || !dhi.is_finite() || dlo > dhi {
                return false;
            }
            let Some(ConditionAxis::Stated { lo_bits, hi_bits }) = cond.axes().get(axis) else {
                return false;
            };
            let lo = f64::from_bits(*lo_bits);
            let hi = f64::from_bits(*hi_bits);
            if !(lo.is_finite() && hi.is_finite() && lo <= hi && lo >= *dlo && hi <= *dhi) {
                return false;
            }
        }
        true
    }
}

impl Canonical for ProtocolTransfer {
    type Kind = ProtocolTransferKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.from);
        encoder.field(&self.to);
        encoder.field(&self.mapping);
        encoder.field(&self.uncertainty);
        encode_validity_domain(encoder, &self.domain);
        encoder.field(&self.version);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let from: EstimandOrImpl = decoder.field()?;
        let to: EstimandOrImpl = decoder.field()?;
        let mapping: TransferModelRef = decoder.field()?;
        let uncertainty: UncertaintySourceId = decoder.field()?;
        let domain = decode_validity_domain(decoder)?;
        let version: u32 = decoder.field()?;
        Self::new(from, to, mapping, uncertainty, domain, version)
            .map_err(|_| codec::malformed("invalid ProtocolTransfer"))
    }
}
