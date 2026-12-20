//! Target-scoped [`MeasurementModel`], [`UncertaintyComponent`], [`ComponentKind`], [`ReferenceScope`], and
//! [`AnchorObservationRef`] (plan §8.4, §8.7 INV-ID-05; BD-453.01; R3X review, EP-11).
//!
//! Every [`ObservationRef`] used as an anchor or a reference carries a mandatory [`MeasurementModel`] whose typed,
//! separately sourced components decide which claims it can support (INV-ID-05). An anchor or reference observation
//! cannot be constructed without a `MeasurementModel` (private fields):
//!
//! ```compile_fail
//! use fchem_specimen::observation::measurement::{AnchorObservationRef, AnchorRole};
//! fn cannot_forge_without_model(obs: fchem_specimen::ObservationRef) -> AnchorObservationRef {
//!     AnchorObservationRef { observation: obs, role: AnchorRole::Anchor }
//! }
//! ```
//!
//! Computed values never enter the measured corpus (NL-01, NL-05): a [`MeasurementModel`] describes physical
//! measurements only and attaches only to a validated [`ObservationRef`].

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::codec::{self, Decoder, Encoder, Field};
use fchem_registry::estimand::EstimandId;
use fs_blake3::ContentHash;

use crate::observation::ObservationRef;
use crate::refusal::{Error, Refusal, RefusalCode, Result};
use crate::{blank, undecodable};

const MODEL_CONTENT_DOMAIN: &str = "org.franken-chemistry.measurement-model-content.v1";
const MODEL_STRUCTURAL_DOMAIN: &str = "org.franken-chemistry.measurement-model-structural.v1";

macro_rules! validated_id {
    ($(#[$doc:meta])* $name:ident, $field_name:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Construct a validated non-blank trimmed identifier.
            pub fn new(text: impl Into<String>) -> Result<Self> {
                let s = text.into();
                if blank(&s) || s.trim().len() != s.len() {
                    return Err(Refusal::missing(
                        $field_name,
                        concat!("Supply a non-blank, trimmed ", $field_name, "."),
                    )
                    .into());
                }
                Ok(Self(s))
            }

            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl Field for $name {
            fn encode_payload(&self, encoder: &mut Encoder) {
                encoder.raw(self.0.as_bytes());
            }

            fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
                let s = std::str::from_utf8(decoder.rest())
                    .map_err(|_| codec::malformed(concat!($field_name, " is not valid UTF-8")))?;
                Self::new(s).map_err(undecodable)
            }
        }
    };
}

validated_id!(
    /// Property-key + method-revision identifier (§8.4).
    MethodId,
    "method id"
);
validated_id!(
    /// Laboratory identifier (§8.4).
    LabId,
    "lab id"
);
validated_id!(
    /// Independence group identifier (fs-vvreg identity where it fits; §8.4).
    IndependenceGroupId,
    "independence group id"
);
validated_id!(
    /// Joint uncertainty source node identifier (§6.7, §8.4; mirrors `fchem-claim::UncertaintySourceId`).
    UncertaintySourceId,
    "uncertainty source id"
);

fn encode_f64_bits(encoder: &mut Encoder, value: f64) {
    let canonical = if value == 0.0 { 0.0f64 } else { value };
    encoder.field(&canonical.to_bits());
}

fn decode_f64_bits(decoder: &mut Decoder<'_>) -> fchem_elements::Result<f64> {
    let bits: u64 = decoder.field()?;
    let val = f64::from_bits(bits);
    if !val.is_finite() {
        return Err(codec::malformed("non-finite f64 in measurement model"));
    }
    Ok(val)
}

fn require_non_blank(text: &str, field: &str) -> Result<()> {
    if blank(text) {
        return Err(
            Refusal::missing(field, &format!("Supply a non-blank `{field}` text.")).into(),
        );
    }
    Ok(())
}

fn require_non_negative_finite(val: f64, field: &'static str) -> Result<()> {
    if !val.is_finite() || val < 0.0 {
        return Err(Error::OutOfDomain {
            field,
            value: val.to_string(),
        });
    }
    Ok(())
}

/// The six typed variance components of §8.4 (never a single conflated `sigma_R`-or-`sigma_L` field).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ComponentKind {
    Repeatability,
    BetweenLab,
    Calibration,
    SpecimenHeterogeneity,
    SystematicCorrection,
    SharedEffect,
}

impl ComponentKind {
    pub const ALL: [Self; 6] = [
        Self::Repeatability,
        Self::BetweenLab,
        Self::Calibration,
        Self::SpecimenHeterogeneity,
        Self::SystematicCorrection,
        Self::SharedEffect,
    ];

    const fn tag(self) -> u8 {
        match self {
            Self::Repeatability => 1,
            Self::BetweenLab => 2,
            Self::Calibration => 3,
            Self::SpecimenHeterogeneity => 4,
            Self::SystematicCorrection => 5,
            Self::SharedEffect => 6,
        }
    }

    fn from_tag(tag: u8) -> fchem_elements::Result<Self> {
        Self::ALL
            .into_iter()
            .find(|k| k.tag() == tag)
            .ok_or_else(|| codec::malformed(&format!("unknown ComponentKind tag {tag}")))
    }
}

/// Quantitative dispersion source for an [`UncertaintyComponent`], preserving the original source text (§8.4).
#[derive(Clone, Debug, PartialEq)]
pub enum SigmaSource {
    /// Direct standard deviation (`sigma_r`, `sigma_L`, `u_cal`, etc.).
    DirectStdDev {
        sigma: f64,
        unit: String,
        source_text: String,
    },
    /// Between-lab component decomposed from a reported reproducibility (`sigma_L = sqrt(sigma_R^2 - sigma_r^2)`).
    DecomposedFromReproducibility {
        sigma_r_total: f64,
        sigma_repeatability: f64,
        sigma_between_lab: f64,
        unit: String,
        source_text: String,
    },
    /// Bounded half-width (e.g. instrument resolution or datasheet tolerance).
    BoundedHalfWidth {
        half_width: f64,
        unit: String,
        source_text: String,
    },
    /// Explicitly declared unstated dispersion with its original source note.
    Unstated { source_text: String },
}

impl SigmaSource {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::DirectStdDev {
                sigma,
                unit,
                source_text,
            } => {
                require_non_negative_finite(*sigma, "sigma")?;
                require_non_blank(unit, "unit")?;
                require_non_blank(source_text, "source_text")
            }
            Self::DecomposedFromReproducibility {
                sigma_r_total,
                sigma_repeatability,
                sigma_between_lab,
                unit,
                source_text,
            } => {
                require_non_negative_finite(*sigma_r_total, "sigma_r_total")?;
                require_non_negative_finite(*sigma_repeatability, "sigma_repeatability")?;
                require_non_negative_finite(*sigma_between_lab, "sigma_between_lab")?;
                if *sigma_r_total < *sigma_repeatability {
                    return Err(Error::OutOfDomain {
                        field: "sigma_r_total",
                        value: format!("{sigma_r_total} < sigma_repeatability {sigma_repeatability}"),
                    });
                }
                require_non_blank(unit, "unit")?;
                require_non_blank(source_text, "source_text")
            }
            Self::BoundedHalfWidth {
                half_width,
                unit,
                source_text,
            } => {
                require_non_negative_finite(*half_width, "half_width")?;
                require_non_blank(unit, "unit")?;
                require_non_blank(source_text, "source_text")
            }
            Self::Unstated { source_text } => require_non_blank(source_text, "source_text"),
        }
    }

    fn encode(&self, encoder: &mut Encoder) {
        match self {
            Self::DirectStdDev {
                sigma,
                unit,
                source_text,
            } => {
                encoder.field(&1u8);
                encode_f64_bits(encoder, *sigma);
                encoder.str_field(unit);
                encoder.str_field(source_text);
            }
            Self::DecomposedFromReproducibility {
                sigma_r_total,
                sigma_repeatability,
                sigma_between_lab,
                unit,
                source_text,
            } => {
                encoder.field(&2u8);
                encode_f64_bits(encoder, *sigma_r_total);
                encode_f64_bits(encoder, *sigma_repeatability);
                encode_f64_bits(encoder, *sigma_between_lab);
                encoder.str_field(unit);
                encoder.str_field(source_text);
            }
            Self::BoundedHalfWidth {
                half_width,
                unit,
                source_text,
            } => {
                encoder.field(&3u8);
                encode_f64_bits(encoder, *half_width);
                encoder.str_field(unit);
                encoder.str_field(source_text);
            }
            Self::Unstated { source_text } => {
                encoder.field(&4u8);
                encoder.str_field(source_text);
            }
        }
    }

    fn decode(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        let val = match tag {
            1 => Self::DirectStdDev {
                sigma: decode_f64_bits(decoder)?,
                unit: decoder.field()?,
                source_text: decoder.field()?,
            },
            2 => Self::DecomposedFromReproducibility {
                sigma_r_total: decode_f64_bits(decoder)?,
                sigma_repeatability: decode_f64_bits(decoder)?,
                sigma_between_lab: decode_f64_bits(decoder)?,
                unit: decoder.field()?,
                source_text: decoder.field()?,
            },
            3 => Self::BoundedHalfWidth {
                half_width: decode_f64_bits(decoder)?,
                unit: decoder.field()?,
                source_text: decoder.field()?,
            },
            4 => Self::Unstated {
                source_text: decoder.field()?,
            },
            other => {
                return Err(codec::malformed(&format!("unknown SigmaSource tag {other}")));
            }
        };
        val.validate().map_err(undecodable)?;
        Ok(val)
    }
}

/// When an uncertainty component transfers to a new material, instrument, or method (§8.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TransferCondition {
    SameScopeOnly { source_text: String },
    RegisteredTransfer { applicability: String, source_text: String },
    NoTransferEvidence { source_text: String },
}

impl TransferCondition {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::SameScopeOnly { source_text } | Self::NoTransferEvidence { source_text } => {
                require_non_blank(source_text, "source_text")
            }
            Self::RegisteredTransfer {
                applicability,
                source_text,
            } => {
                require_non_blank(applicability, "applicability")?;
                require_non_blank(source_text, "source_text")
            }
        }
    }

    fn encode(&self, encoder: &mut Encoder) {
        match self {
            Self::SameScopeOnly { source_text } => {
                encoder.field(&1u8);
                encoder.str_field(source_text);
            }
            Self::RegisteredTransfer {
                applicability,
                source_text,
            } => {
                encoder.field(&2u8);
                encoder.str_field(applicability);
                encoder.str_field(source_text);
            }
            Self::NoTransferEvidence { source_text } => {
                encoder.field(&3u8);
                encoder.str_field(source_text);
            }
        }
    }

    fn decode(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        let val = match tag {
            1 => Self::SameScopeOnly {
                source_text: decoder.field()?,
            },
            2 => Self::RegisteredTransfer {
                applicability: decoder.field()?,
                source_text: decoder.field()?,
            },
            3 => Self::NoTransferEvidence {
                source_text: decoder.field()?,
            },
            other => {
                return Err(codec::malformed(&format!(
                    "unknown TransferCondition tag {other}"
                )));
            }
        };
        val.validate().map_err(undecodable)?;
        Ok(val)
    }
}

/// Controlled vs uncontrolled calibration regime (C127; §8.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CalibrationRegime {
    Controlled { source_text: String },
    Uncontrolled { source_text: String },
    Unknown { source_text: String },
}

impl CalibrationRegime {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Controlled { source_text }
            | Self::Uncontrolled { source_text }
            | Self::Unknown { source_text } => require_non_blank(source_text, "source_text"),
        }
    }

    fn encode(&self, encoder: &mut Encoder) {
        match self {
            Self::Controlled { source_text } => {
                encoder.field(&1u8);
                encoder.str_field(source_text);
            }
            Self::Uncontrolled { source_text } => {
                encoder.field(&2u8);
                encoder.str_field(source_text);
            }
            Self::Unknown { source_text } => {
                encoder.field(&3u8);
                encoder.str_field(source_text);
            }
        }
    }

    fn decode(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        let val = match tag {
            1 => Self::Controlled {
                source_text: decoder.field()?,
            },
            2 => Self::Uncontrolled {
                source_text: decoder.field()?,
            },
            3 => Self::Unknown {
                source_text: decoder.field()?,
            },
            other => {
                return Err(codec::malformed(&format!(
                    "unknown CalibrationRegime tag {other}"
                )));
            }
        };
        val.validate().map_err(undecodable)?;
        Ok(val)
    }
}

/// Scope of reference uncertainty claims supported by a [`MeasurementModel`] (§8.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReferenceScope {
    SameLab {
        lab: LabId,
        instrument: String,
        method: MethodId,
    },
    CrossLab {
        lab_population: String,
    },
}

impl ReferenceScope {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::SameLab { instrument, .. } => require_non_blank(instrument, "instrument"),
            Self::CrossLab { lab_population } => {
                require_non_blank(lab_population, "lab_population")
            }
        }
    }

    pub fn canonical_encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        self.encode(&mut e);
        e.finish()
    }

    pub fn canonical_decode(bytes: &[u8]) -> Result<Self> {
        let mut d = Decoder::new(bytes);
        let v = Self::decode(&mut d)?;
        d.finish()?;
        Ok(v)
    }

    fn encode(&self, encoder: &mut Encoder) {
        match self {
            Self::SameLab {
                lab,
                instrument,
                method,
            } => {
                encoder.field(&1u8);
                encoder.field(lab);
                encoder.str_field(instrument);
                encoder.field(method);
            }
            Self::CrossLab { lab_population } => {
                encoder.field(&2u8);
                encoder.str_field(lab_population);
            }
        }
    }

    fn decode(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        let val = match tag {
            1 => Self::SameLab {
                lab: decoder.field()?,
                instrument: decoder.field()?,
                method: decoder.field()?,
            },
            2 => Self::CrossLab {
                lab_population: decoder.field()?,
            },
            other => {
                return Err(codec::malformed(&format!(
                    "unknown ReferenceScope tag {other}"
                )));
            }
        };
        val.validate().map_err(undecodable)?;
        Ok(val)
    }
}

/// One typed uncertainty component of a [`MeasurementModel`] (§8.4 verbatim field order).
#[derive(Clone, Debug, PartialEq)]
pub struct UncertaintyComponent {
    pub kind: ComponentKind,
    pub value: SigmaSource,
    pub dof: Option<f64>,
    pub source: UncertaintySourceId,
    pub transfer: TransferCondition,
}

impl UncertaintyComponent {
    /// Construct and validate one uncertainty component.
    pub fn new(
        kind: ComponentKind,
        value: SigmaSource,
        dof: Option<f64>,
        source: UncertaintySourceId,
        transfer: TransferCondition,
    ) -> Result<Self> {
        let c = Self {
            kind,
            value,
            dof,
            source,
            transfer,
        };
        c.validate()?;
        Ok(c)
    }

    pub fn validate(&self) -> Result<()> {
        self.value.validate()?;
        if let Some(d) = self.dof
            && (!d.is_finite() || d <= 0.0)
        {
            return Err(Error::OutOfDomain {
                field: "dof",
                value: d.to_string(),
            });
        }
        self.transfer.validate()
    }

    pub fn canonical_encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        self.encode(&mut e);
        e.finish()
    }

    pub fn canonical_decode(bytes: &[u8]) -> Result<Self> {
        let mut d = Decoder::new(bytes);
        let c = Self::decode(&mut d)?;
        d.finish()?;
        Ok(c)
    }

    /// Encode fields in exact §8.4 order: `kind`, `value`, `dof`, `source`, `transfer`.
    fn encode(&self, encoder: &mut Encoder) {
        self.encode_with_source(encoder, Some(&self.source));
    }

    fn encode_with_source(&self, encoder: &mut Encoder, source: Option<&UncertaintySourceId>) {
        encoder.field(&self.kind.tag());
        self.value.encode(encoder);
        match self.dof {
            None => encoder.field(&0u8),
            Some(d) => {
                encoder.field(&1u8);
                encode_f64_bits(encoder, d);
            }
        }
        if let Some(src) = source {
            encoder.field(src);
        }
        self.transfer.encode(encoder);
    }

    fn decode(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let kind = ComponentKind::from_tag(decoder.field()?)?;
        let value = SigmaSource::decode(decoder)?;
        let dof_tag: u8 = decoder.field()?;
        let dof = match dof_tag {
            0 => None,
            1 => Some(decode_f64_bits(decoder)?),
            other => {
                return Err(codec::malformed(&format!("invalid Option<f64> tag {other}")));
            }
        };
        let source: UncertaintySourceId = decoder.field()?;
        let transfer = TransferCondition::decode(decoder)?;
        Self::new(kind, value, dof, source, transfer).map_err(undecodable)
    }

    fn canonical_bytes_without_source(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        self.encode_with_source(&mut e, None);
        e.finish()
    }
}

/// Target-scoped measurement model on every anchor or reference [`ObservationRef`] (§8.4 verbatim field order).
#[derive(Clone, Debug, PartialEq)]
pub struct MeasurementModel {
    pub estimand: EstimandId,
    pub method: MethodId,
    pub lab: Option<LabId>,
    pub independence_group: IndependenceGroupId,
    pub components: Vec<UncertaintyComponent>,
    pub scope: ReferenceScope,
    pub n_replicates: u32,
    pub calibration_regime: CalibrationRegime,
}

impl MeasurementModel {
    /// Construct and validate a [`MeasurementModel`], refusing duplicate [`UncertaintySourceId`] entries
    /// with `FCHEM-CLM-SOURCE-DOUBLE-COUNT` (BD-452 / BD-453.01).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        estimand: EstimandId,
        method: MethodId,
        lab: Option<LabId>,
        independence_group: IndependenceGroupId,
        components: Vec<UncertaintyComponent>,
        scope: ReferenceScope,
        n_replicates: u32,
        calibration_regime: CalibrationRegime,
    ) -> Result<Self> {
        let model = Self {
            estimand,
            method,
            lab,
            independence_group,
            components,
            scope,
            n_replicates,
            calibration_regime,
        };
        model.validate()?;
        Ok(model)
    }

    pub fn validate(&self) -> Result<()> {
        if self.n_replicates == 0 {
            return Err(Error::OutOfDomain {
                field: "n_replicates",
                value: "0".to_owned(),
            });
        }
        self.scope.validate()?;
        self.calibration_regime.validate()?;
        let mut seen_sources = BTreeSet::new();
        for comp in &self.components {
            comp.validate()?;
            if !seen_sources.insert(comp.source.as_str()) {
                return Err(Refusal::new(
                    RefusalCode::SourceDoubleCount,
                    format!(
                        "uncertainty source `{}` appears more than once in MeasurementModel (BD-452 double-count rule)",
                        comp.source.as_str()
                    ),
                    "List each UncertaintySourceId once per MeasurementModel; keep distinct components under distinct source ids.",
                )
                .into());
            }
        }
        Ok(())
    }

    /// Encode in exact §8.4 field order:
    /// `estimand`, `method`, `lab`, `independence_group`, `components`, `scope`, `n_replicates`, `calibration_regime`.
    pub fn canonical_encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        self.encode(&mut e);
        e.finish()
    }

    pub fn canonical_decode(bytes: &[u8]) -> Result<Self> {
        let mut d = Decoder::new(bytes);
        let m = Self::decode(&mut d)?;
        d.finish()?;
        Ok(m)
    }

    /// Content hash invariant to permuting `components` (retains source IDs).
    #[must_use]
    pub fn canonical_content_hash(&self) -> ContentHash {
        let mut comp_bytes: Vec<Vec<u8>> = self
            .components
            .iter()
            .map(UncertaintyComponent::canonical_encode)
            .collect();
        comp_bytes.sort();
        let mut e = Encoder::new();
        self.encode_header(&mut e);
        e.field(&(comp_bytes.len() as u64));
        for bytes in &comp_bytes {
            e.field(&(bytes.len() as u64));
            e.raw(bytes);
        }
        self.encode_footer(&mut e);
        fs_blake3::hash_domain(MODEL_CONTENT_DOMAIN, &e.finish())
    }

    /// Identity-relevant structural hash invariant to BOTH permuting `components` AND consistent bijective
    /// renaming of `UncertaintySourceId`s across components.
    #[must_use]
    pub fn structural_identity_hash(&self) -> ContentHash {
        let mut stripped: Vec<Vec<u8>> = self
            .components
            .iter()
            .map(UncertaintyComponent::canonical_bytes_without_source)
            .collect();
        stripped.sort();
        // Distinct source count is already enforced == components.len(), so every source is uniquely bound.
        let mut e = Encoder::new();
        self.encode_header(&mut e);
        e.field(&(stripped.len() as u64));
        for bytes in &stripped {
            e.field(&(bytes.len() as u64));
            e.raw(bytes);
        }
        self.encode_footer(&mut e);
        fs_blake3::hash_domain(MODEL_STRUCTURAL_DOMAIN, &e.finish())
    }

    /// Consistently rename every component's `UncertaintySourceId` using `renaming`; returns `Err` if any
    /// source is unmapped or if the mapping collides two distinct sources.
    pub fn with_renamed_sources(
        &self,
        renaming: &BTreeMap<UncertaintySourceId, UncertaintySourceId>,
    ) -> Result<Self> {
        let mut renamed = Vec::with_capacity(self.components.len());
        for comp in &self.components {
            let Some(new_src) = renaming.get(&comp.source) else {
                return Err(Refusal::missing(
                    "source renaming",
                    "Provide a bijective mapping for every UncertaintySourceId in the model.",
                )
                .into());
            };
            renamed.push(UncertaintyComponent::new(
                comp.kind,
                comp.value.clone(),
                comp.dof,
                new_src.clone(),
                comp.transfer.clone(),
            )?);
        }
        Self::new(
            self.estimand,
            self.method.clone(),
            self.lab.clone(),
            self.independence_group.clone(),
            renamed,
            self.scope.clone(),
            self.n_replicates,
            self.calibration_regime.clone(),
        )
    }

    fn encode_header(&self, encoder: &mut Encoder) {
        encoder.field(&self.estimand);
        encoder.field(&self.method);
        match &self.lab {
            None => encoder.field(&0u8),
            Some(lab) => {
                encoder.field(&1u8);
                encoder.field(lab);
            }
        }
        encoder.field(&self.independence_group);
    }

    fn encode_footer(&self, encoder: &mut Encoder) {
        self.scope.encode(encoder);
        encoder.field(&self.n_replicates);
        self.calibration_regime.encode(encoder);
    }

    fn encode(&self, encoder: &mut Encoder) {
        self.encode_header(encoder);
        encoder.field(&(self.components.len() as u64));
        for comp in &self.components {
            comp.encode(encoder);
        }
        self.encode_footer(encoder);
    }

    fn decode(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let estimand: EstimandId = decoder.field()?;
        let method: MethodId = decoder.field()?;
        let lab_tag: u8 = decoder.field()?;
        let lab = match lab_tag {
            0 => None,
            1 => Some(decoder.field()?),
            other => {
                return Err(codec::malformed(&format!("invalid Option<LabId> tag {other}")));
            }
        };
        let independence_group: IndependenceGroupId = decoder.field()?;
        let count: u64 = decoder.field()?;
        let count_usize = usize::try_from(count)
            .map_err(|_| codec::malformed("component count overflow"))?;
        let mut components = Vec::with_capacity(count_usize.min(64));
        for _ in 0..count_usize {
            components.push(UncertaintyComponent::decode(decoder)?);
        }
        let scope = ReferenceScope::decode(decoder)?;
        let n_replicates: u32 = decoder.field()?;
        let calibration_regime = CalibrationRegime::decode(decoder)?;
        Self::new(
            estimand,
            method,
            lab,
            independence_group,
            components,
            scope,
            n_replicates,
            calibration_regime,
        )
        .map_err(undecodable)
    }
}

/// Role of an [`AnchorObservationRef`] (INV-ID-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AnchorRole {
    Anchor,
    Reference,
}

impl AnchorRole {
    const fn tag(self) -> u8 {
        match self {
            Self::Anchor => 1,
            Self::Reference => 2,
        }
    }

    fn from_tag(tag: u8) -> fchem_elements::Result<Self> {
        match tag {
            1 => Ok(Self::Anchor),
            2 => Ok(Self::Reference),
            other => Err(codec::malformed(&format!("unknown AnchorRole tag {other}"))),
        }
    }
}

/// An [`ObservationRef`] marked as an anchor or a reference, carrying a mandatory validated [`MeasurementModel`]
/// (INV-ID-05; §8.4). Cannot be constructed without a [`MeasurementModel`].
#[derive(Clone, Debug, PartialEq)]
pub struct AnchorObservationRef {
    observation: ObservationRef,
    role: AnchorRole,
    model: MeasurementModel,
}

impl AnchorObservationRef {
    /// Bind a validated [`MeasurementModel`] to an [`ObservationRef`] for anchor or reference use (INV-ID-05).
    pub fn new(
        observation: ObservationRef,
        role: AnchorRole,
        model: MeasurementModel,
    ) -> Result<Self> {
        model.validate()?;
        Ok(Self {
            observation,
            role,
            model,
        })
    }

    #[must_use]
    pub fn observation(&self) -> &ObservationRef {
        &self.observation
    }

    #[must_use]
    pub const fn role(&self) -> AnchorRole {
        self.role
    }

    #[must_use]
    pub fn measurement_model(&self) -> &MeasurementModel {
        &self.model
    }

    pub fn canonical_encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.canonical(&self.observation);
        e.field(&self.role.tag());
        self.model.encode(&mut e);
        e.finish()
    }

    pub fn canonical_decode(bytes: &[u8]) -> Result<Self> {
        let mut d = Decoder::new(bytes);
        let observation = d.canonical::<ObservationRef>()?;
        let role = AnchorRole::from_tag(d.field()?)?;
        let model = MeasurementModel::decode(&mut d)?;
        d.finish()?;
        Self::new(observation, role, model)
    }
}

// =============================================================================
// BD-453.02: C128 balanced random-effects formulas, sigma_R decomposition,
// shared u_cal floor (PD-175), and between-method offset range rejection (§8.4).
// =============================================================================

/// Result of decomposing a reported reproducibility `sigma_R` against repeatability `sigma_r` (§8.4 C128).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecomposedReproducibility {
    pub sigma_r_total: f64,
    pub sigma_repeatability: f64,
    pub sigma_between_lab: f64,
    pub dof: Option<f64>,
}

/// An estimated variance and standard deviation carrying effective degrees of freedom (§8.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VarianceEstimate {
    pub variance: f64,
    pub sd: f64,
    pub dof: Option<f64>,
}

/// Reading-type classification for an offered dispersion input (§8.4 DESIGN: "sigma_ref up to 20 K" is a
/// between-method offset range, never a standard deviation `sigma`).
#[derive(Clone, Debug, PartialEq)]
pub enum DispersionInput {
    StandardDeviation {
        sigma: f64,
        unit: String,
        source_text: String,
    },
    BetweenMethodOffsetRange {
        range: f64,
        unit: String,
        source_text: String,
    },
}

/// Validate a [`DispersionInput`] as a standard deviation; refuses a between-method offset range (§8.4).
pub fn accept_as_sigma(input: &DispersionInput) -> Result<SigmaSource> {
    match input {
        DispersionInput::StandardDeviation {
            sigma,
            unit,
            source_text,
        } => {
            let src = SigmaSource::DirectStdDev {
                sigma: *sigma,
                unit: unit.clone(),
                source_text: source_text.clone(),
            };
            src.validate()?;
            Ok(src)
        }
        DispersionInput::BetweenMethodOffsetRange {
            range,
            unit,
            source_text,
        } => Err(Error::OutOfDomain {
            field: "sigma",
            value: format!(
                "between-method offset range ({range} {unit}; {source_text}) is not a standard deviation sigma (§8.4)"
            ),
        }),
    }
}

/// Decompose a reported reproducibility `sigma_R` into `sigma_L = sqrt(sigma_R^2 - sigma_r^2)` (§8.4 C128).
///
/// A `sigma_R < sigma_r` input is refused with `FCHEM-ID-REFERENCE-SCOPE` (never produces `sigma_L = 0` or a
/// `BetweenLab` component; BD-453.02).
pub fn decompose_reproducibility(
    sigma_r_total: f64,
    sigma_repeatability: f64,
    dof: Option<f64>,
) -> Result<DecomposedReproducibility> {
    require_non_negative_finite(sigma_r_total, "sigma_r_total")?;
    require_non_negative_finite(sigma_repeatability, "sigma_repeatability")?;
    if let Some(d) = dof
        && (!d.is_finite() || d <= 0.0)
    {
        return Err(Error::OutOfDomain {
            field: "dof",
            value: d.to_string(),
        });
    }
    if sigma_r_total < sigma_repeatability {
        return Err(Refusal::new(
            RefusalCode::ReferenceScope,
            format!(
                "cannot decompose reproducibility sigma_R={sigma_r_total} < repeatability sigma_r={sigma_repeatability}: \
                 between-lab variance is undefined (no BetweenLab component built; never coerced to 0)"
            ),
            "Supply an interlaboratory study with sigma_R >= sigma_r or keep the reference at SameLab scope.",
        )
        .into());
    }
    let var_l = (sigma_r_total * sigma_r_total - sigma_repeatability * sigma_repeatability).max(0.0);
    Ok(DecomposedReproducibility {
        sigma_r_total,
        sigma_repeatability,
        sigma_between_lab: var_l.sqrt(),
        dof,
    })
}

/// Combine variance contributions `[(var_i, dof_i)]` with Welch–Satterthwaite effective degrees of freedom
/// in canonical sorted order so permuting components is bit-for-bit identical (zero ULP drift).
fn welch_satterthwaite(terms: &[(f64, Option<f64>)]) -> VarianceEstimate {
    let mut ordered: Vec<(f64, Option<f64>)> = terms.to_vec();
    ordered.sort_by_key(|(v, d)| (v.to_bits(), d.map(f64::to_bits)));
    let total_var: f64 = ordered.iter().map(|(v, _)| *v).sum();
    let total_sd = total_var.max(0.0).sqrt();
    let mut denom = 0.0;
    let mut all_dofs = true;
    for &(v, dof) in &ordered {
        if v <= 0.0 {
            continue;
        }
        match dof {
            Some(d) if d.is_finite() && d > 0.0 => denom += (v * v) / d,
            _ => {
                all_dofs = false;
                break;
            }
        }
    }
    let eff_dof = if all_dofs && denom > 0.0 {
        Some((total_var * total_var) / denom)
    } else {
        None
    };
    VarianceEstimate {
        variance: total_var,
        sd: total_sd,
        dof: eff_dof,
    }
}

/// C128 variance against one new single-lab measurement: `sigma_L^2 + sigma_r^2` (§8.4).
pub fn c128_single_new(
    sigma_l: f64,
    dof_l: Option<f64>,
    sigma_r: f64,
    dof_r: Option<f64>,
) -> Result<VarianceEstimate> {
    require_non_negative_finite(sigma_l, "sigma_l")?;
    require_non_negative_finite(sigma_r, "sigma_r")?;
    Ok(welch_satterthwaite(&[
        (sigma_l * sigma_l, dof_l),
        (sigma_r * sigma_r, dof_r),
    ]))
}

/// C128 variance against a single-lab mean of `n` replicates: `sigma_L^2 + sigma_r^2 / n` (§8.4).
pub fn c128_single_lab_mean(
    sigma_l: f64,
    dof_l: Option<f64>,
    sigma_r: f64,
    dof_r: Option<f64>,
    n_replicates: u32,
) -> Result<VarianceEstimate> {
    require_non_negative_finite(sigma_l, "sigma_l")?;
    require_non_negative_finite(sigma_r, "sigma_r")?;
    if n_replicates == 0 {
        return Err(Error::OutOfDomain {
            field: "n_replicates",
            value: "0".to_owned(),
        });
    }
    let n = f64::from(n_replicates);
    Ok(welch_satterthwaite(&[
        (sigma_l * sigma_l, dof_l),
        ((sigma_r * sigma_r) / n, dof_r),
    ]))
}

/// C128 variance against a mean over `l_labs` labs with `n` replicates each, plus a shared calibration
/// component `u_cal` that never averages away: `u_cal^2 + sigma_L^2 / L + sigma_r^2 / (n * L)` (§8.4; PD-175).
#[allow(clippy::too_many_arguments)]
pub fn c128_l_lab_mean(
    u_cal: f64,
    dof_cal: Option<f64>,
    sigma_l: f64,
    dof_l: Option<f64>,
    sigma_r: f64,
    dof_r: Option<f64>,
    l_labs: u32,
    n_replicates: u32,
) -> Result<VarianceEstimate> {
    require_non_negative_finite(u_cal, "u_cal")?;
    require_non_negative_finite(sigma_l, "sigma_l")?;
    require_non_negative_finite(sigma_r, "sigma_r")?;
    if l_labs == 0 {
        return Err(Error::OutOfDomain {
            field: "l_labs",
            value: "0".to_owned(),
        });
    }
    if n_replicates == 0 {
        return Err(Error::OutOfDomain {
            field: "n_replicates",
            value: "0".to_owned(),
        });
    }
    let l = f64::from(l_labs);
    let n = f64::from(n_replicates);
    Ok(welch_satterthwaite(&[
        (u_cal * u_cal, dof_cal),
        ((sigma_l * sigma_l) / l, dof_l),
        ((sigma_r * sigma_r) / (n * l), dof_r),
    ]))
}

impl SigmaSource {
    /// Effective standard deviation contributed by this component, using the decomposed `sigma_between_lab`
    /// for [`SigmaSource::DecomposedFromReproducibility`] so `sigma_R` is NEVER re-added to `sigma_r^2`.
    #[must_use]
    pub fn effective_sigma(&self) -> Option<f64> {
        match self {
            Self::DirectStdDev { sigma, .. } => Some(*sigma),
            Self::DecomposedFromReproducibility {
                sigma_between_lab, ..
            } => Some(*sigma_between_lab),
            Self::BoundedHalfWidth { half_width, .. } => Some(*half_width),
            Self::Unstated { .. } => None,
        }
    }
}

impl MeasurementModel {
    /// Compile the C128 variance across `l_labs` labs (each with `self.n_replicates` replicates) from this
    /// model's typed components. Shared calibration/shared-effect terms never average away with `L`, and any
    /// decomposed `BetweenLab` component uses `sigma_between_lab` so `sigma_R` is never added to `sigma_r^2`.
    pub fn compile_c128_l_lab_mean(&self, l_labs: u32) -> Result<VarianceEstimate> {
        self.validate()?;
        if l_labs == 0 {
            return Err(Error::OutOfDomain {
                field: "l_labs",
                value: "0".to_owned(),
            });
        }
        let l = f64::from(l_labs);
        let n = f64::from(self.n_replicates);
        let mut terms = Vec::with_capacity(self.components.len());
        for comp in &self.components {
            let Some(sigma) = comp.value.effective_sigma() else {
                return Err(Refusal::missing(
                    "component sigma",
                    "Every component in a compiled C128 variance must carry a stated dispersion.",
                )
                .into());
            };
            let var = match comp.kind {
                ComponentKind::Repeatability => (sigma * sigma) / (n * l),
                ComponentKind::BetweenLab => (sigma * sigma) / l,
                ComponentKind::SpecimenHeterogeneity => (sigma * sigma) / (n * l),
                ComponentKind::Calibration
                | ComponentKind::SystematicCorrection
                | ComponentKind::SharedEffect => sigma * sigma,
            };
            terms.push((var, comp.dof));
        }
        Ok(welch_satterthwaite(&terms))
    }
}
