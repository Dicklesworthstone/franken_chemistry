//! Exposure segments: one commanded interval of an exposure history (§30.2 "ordered T/RH/medium/strain/recovery/
//! irradiance segments"; §24 adds cycling).
//!
//! Every quantity is the commanded (designed) value as an exact rational, so a segment's encoding is exact (§30.1).
//! `ambient_rh` is the environment's relative humidity as a fraction; it is never the specimen's moisture, which is a
//! state variable a checkpoint's reservoirs carry (§8.6 failure modes; X4 §2 C).

use crate::refusal::{Error, Refusal, Result};
use crate::{blank, undecodable};
use fchem_elements::Rational;
use fchem_elements::codec::{self, Decoder, Encoder, Field};
use std::fmt;

/// The lowest temperature of a segment, in kelvin. Lower values are degrees Celsius written as kelvin: 32 °C as 32 K.
const LOWEST_SEGMENT_K: i128 = 100;

/// What a segment does to the specimen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SegmentKind {
    /// A held exposure (temperature, humidity, medium, strain, irradiance).
    Exposure,
    /// A recovery interval after an exposure.
    Recovery,
    /// `cycles` repetitions of one commanded cycle; `duration_s` is the whole segment.
    Cycling { cycles: u32 },
}

impl SegmentKind {
    const fn tag(self) -> u8 {
        match self {
            Self::Exposure => 1,
            Self::Recovery => 2,
            Self::Cycling { .. } => 3,
        }
    }

    const fn cycles(self) -> u32 {
        match self {
            Self::Cycling { cycles } => cycles,
            Self::Exposure | Self::Recovery => 0,
        }
    }

    fn from_parts(tag: u8, cycles: u32) -> fchem_elements::Result<Self> {
        match (tag, cycles) {
            (1, 0) => Ok(Self::Exposure),
            (2, 0) => Ok(Self::Recovery),
            (3, c) => Ok(Self::Cycling { cycles: c }),
            _ => Err(codec::malformed(&format!(
                "segment kind byte {tag} with cycle count {cycles} is not a segment kind"
            ))),
        }
    }
}

/// The commanded values of one segment, checked by [`ExposureSegment::new`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentSpec {
    pub kind: SegmentKind,
    /// Duration in seconds; > 0.
    pub duration_s: Rational,
    /// Absolute temperature in kelvin; at least 100.
    pub temperature_k: Rational,
    /// Ambient relative humidity as a fraction in [0, 1]. Never the specimen's moisture.
    pub ambient_rh: Rational,
    /// The contact medium (`air`, `water`, `artificial-sebum`, ...); non-blank.
    pub medium: String,
    /// Imposed strain (1); >= 0.
    pub strain: Rational,
    /// Irradiance in W/m²; >= 0.
    pub irradiance_w_m2: Rational,
}

/// One checked segment. Fields are private, so every segment went through [`ExposureSegment::new`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ExposureSegment {
    kind: SegmentKind,
    duration_s: Rational,
    temperature_k: Rational,
    ambient_rh: Rational,
    medium: String,
    strain: Rational,
    irradiance_w_m2: Rational,
}

fn out_of_domain(field: &'static str, value: Rational) -> Error {
    Error::OutOfDomain {
        field,
        value: value.to_string(),
    }
}

impl ExposureSegment {
    /// Refuses a blank medium (`FCHEM-ID-MISSING-AXIS`) and any value outside its domain ([`Error::OutOfDomain`]).
    pub fn new(spec: SegmentSpec) -> Result<Self> {
        let zero = Rational::integer(0);
        let one = Rational::integer(1);
        if blank(&spec.medium) {
            return Err(Refusal::missing(
                "the segment medium",
                "Name the contact medium (air, water, artificial-sebum, ...).",
            )
            .into());
        }
        if spec.duration_s <= zero {
            return Err(out_of_domain("duration_s", spec.duration_s));
        }
        if spec.temperature_k < Rational::integer(LOWEST_SEGMENT_K) {
            return Err(out_of_domain("temperature_k", spec.temperature_k));
        }
        if spec.ambient_rh < zero || spec.ambient_rh > one {
            return Err(out_of_domain("ambient_rh", spec.ambient_rh));
        }
        if spec.strain < zero {
            return Err(out_of_domain("strain", spec.strain));
        }
        if spec.irradiance_w_m2 < zero {
            return Err(out_of_domain("irradiance_w_m2", spec.irradiance_w_m2));
        }
        if let SegmentKind::Cycling { cycles: 0 } = spec.kind {
            return Err(Error::OutOfDomain {
                field: "cycles",
                value: "0".to_owned(),
            });
        }
        Ok(Self {
            kind: spec.kind,
            duration_s: spec.duration_s,
            temperature_k: spec.temperature_k,
            ambient_rh: spec.ambient_rh,
            medium: spec.medium,
            strain: spec.strain,
            irradiance_w_m2: spec.irradiance_w_m2,
        })
    }

    pub const fn kind(&self) -> SegmentKind {
        self.kind
    }

    pub const fn duration_s(&self) -> Rational {
        self.duration_s
    }

    pub const fn temperature_k(&self) -> Rational {
        self.temperature_k
    }

    pub const fn ambient_rh(&self) -> Rational {
        self.ambient_rh
    }

    pub fn medium(&self) -> &str {
        &self.medium
    }

    pub const fn strain(&self) -> Rational {
        self.strain
    }

    pub const fn irradiance_w_m2(&self) -> Rational {
        self.irradiance_w_m2
    }

    /// The commanded values, for building a changed copy through [`ExposureSegment::new`].
    pub fn spec(&self) -> SegmentSpec {
        SegmentSpec {
            kind: self.kind,
            duration_s: self.duration_s,
            temperature_k: self.temperature_k,
            ambient_rh: self.ambient_rh,
            medium: self.medium.clone(),
            strain: self.strain,
            irradiance_w_m2: self.irradiance_w_m2,
        }
    }
}

impl fmt::Display for ExposureSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} {} s at {} K, RH {}, {}, strain {}, {} W/m2",
            self.kind,
            self.duration_s,
            self.temperature_k,
            self.ambient_rh,
            self.medium,
            self.strain,
            self.irradiance_w_m2
        )
    }
}

impl Field for ExposureSegment {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.kind.tag());
        encoder.field(&self.kind.cycles());
        encoder.field(&self.duration_s);
        encoder.field(&self.temperature_k);
        encoder.field(&self.ambient_rh);
        encoder.str_field(&self.medium);
        encoder.field(&self.strain);
        encoder.field(&self.irradiance_w_m2);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        let cycles: u32 = decoder.field()?;
        let spec = SegmentSpec {
            kind: SegmentKind::from_parts(tag, cycles)?,
            duration_s: decoder.field()?,
            temperature_k: decoder.field()?,
            ambient_rh: decoder.field()?,
            medium: decoder.field()?,
            strain: decoder.field()?,
            irradiance_w_m2: decoder.field()?,
        };
        Self::new(spec).map_err(undecodable)
    }
}
