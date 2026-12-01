//! Origin: did a number come from a model run, a fitted model, or an instrument on a real specimen (§6.1, §6.3)?
//!
//! `Measured` is constructible only through the ingest capability (NL-01): its variant carries an [`IngestWitness`]
//! whose field is private, and the only door to a witness is [`IngestCapability::measured`]. No public path builds an
//! `IngestCapability`; the ingest path (BD-151) is its future holder. A computed value therefore cannot be written as a
//! measurement, whatever its quality of fit.
//!
//! A caller can build `Computed` and `Calibrated` origins:
//!
//! ```
//! use fchem_claim::origin::{ClaimOrigin, ModelSource};
//! use fchem_claim::refs::{RunReceiptRef, RungId};
//! let origin = ClaimOrigin::Computed {
//!     by: ModelSource::Rung(RungId::from_full_bytes([1; 32])),
//!     run: RunReceiptRef::from_full_bytes([2; 32]),
//! };
//! assert!(!origin.is_measured());
//! ```
//!
//! A caller cannot build `Measured` by naming the variant, because the witness field cannot be filled
//! (E0451: the witness's field is private):
//!
//! ```compile_fail,E0451
//! use fchem_claim::origin::{ClaimOrigin, IngestWitness};
//! use fchem_claim::refs::ObservationRef;
//! let forged = ClaimOrigin::Measured {
//!     observation: ObservationRef::from_full_bytes([3; 32]),
//!     witness: IngestWitness { sealed: () },
//! };
//! ```
//!
//! nor by minting the ingest capability that issues witnesses (E0451 again):
//!
//! ```compile_fail,E0451
//! use fchem_claim::origin::IngestCapability;
//! use fchem_claim::refs::ObservationRef;
//! let capability = IngestCapability { sealed: () };
//! let forged = capability.measured(ObservationRef::from_full_bytes([3; 32]));
//! ```
//!
//! and leaving the witness out is a missing field (E0063):
//!
//! ```compile_fail,E0063
//! use fchem_claim::origin::ClaimOrigin;
//! use fchem_claim::refs::ObservationRef;
//! let forged = ClaimOrigin::Measured { observation: ObservationRef::from_full_bytes([3; 32]) };
//! ```

use crate::codec::{self, ClaimCodec, DecodeCtx, bad_tag, tag};
use crate::refs::{
    CalibrationSplitRef, ModelCardRef, ObservationRef, RunReceiptRef, RungId, StudyId,
};
use crate::refusal::{Refusal, Result};
use fchem_elements::codec::{Decoder, Encoder};

/// The version of a fitter (§36).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FitterVersion(pub u32);

/// What produced a model value (§6.3). A forward prediction from a fitted card names that card, whose own origin
/// names its fitter; none names a scale rung it did not run (§36.8).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ModelSource {
    Rung(RungId),
    Fitter {
        study: StudyId,
        version: FitterVersion,
    },
    FittedCard(ModelCardRef),
}

/// Proof that a `Measured` origin came through the ingest capability. Its field is private, so only this crate can
/// build one, and only [`IngestCapability::measured`] does.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IngestWitness {
    sealed: (),
}

/// The ingest capability (§6.3, NL-01). Not constructible outside this crate; BD-151's ingest path is its holder.
#[derive(Debug)]
pub struct IngestCapability {
    sealed: (),
}

impl IngestCapability {
    /// The one door to a `Measured` origin.
    pub fn measured(&self, observation: ObservationRef) -> ClaimOrigin {
        let () = self.sealed;
        ClaimOrigin::Measured {
            observation,
            witness: IngestWitness { sealed: () },
        }
    }

    /// Decode an origin, accepting `Measured` because this caller holds the capability.
    pub fn decode_origin(&self, bytes: &[u8]) -> Result<ClaimOrigin> {
        codec::decode(bytes, DecodeCtx { ingest: Some(self) })
    }

    /// Crate-internal issue for this crate's own tests: there is no production issuer until BD-151.
    #[cfg(test)]
    pub(crate) fn issue_for_crate_tests() -> Self {
        Self { sealed: () }
    }

    /// Fixture issue for `fchem-admit`'s K-OBS refusal tests (BD-050): compiled only with the `admission-fixtures`
    /// feature, which only `fchem-admit`'s dev-dependency enables. There is still no production issuer (BD-151).
    #[cfg(feature = "admission-fixtures")]
    #[doc(hidden)]
    pub fn issue_for_admission_fixtures() -> Self {
        Self { sealed: () }
    }
}

/// Where a number came from. Origin is immutable (§6 table).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ClaimOrigin {
    /// Any model output, including virtual runs.
    Computed { by: ModelSource, run: RunReceiptRef },
    /// A model calibrated on a named split.
    Calibrated {
        by: ModelSource,
        run: RunReceiptRef,
        calibration_set: CalibrationSplitRef,
    },
    /// An instrument on a real specimen; built only through [`IngestCapability::measured`].
    Measured {
        observation: ObservationRef,
        witness: IngestWitness,
    },
}

/// The origin's class, without its references.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OriginClass {
    Computed,
    Calibrated,
    Measured,
}

impl OriginClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Computed => "Computed",
            Self::Calibrated => "Calibrated",
            Self::Measured => "Measured",
        }
    }
}

impl ClaimOrigin {
    pub fn class(&self) -> OriginClass {
        match self {
            Self::Computed { .. } => OriginClass::Computed,
            Self::Calibrated { .. } => OriginClass::Calibrated,
            Self::Measured { .. } => OriginClass::Measured,
        }
    }

    pub fn is_measured(&self) -> bool {
        matches!(self, Self::Measured { .. })
    }

    /// Canonical bytes (§30.1 framing, domain `org.franken-chemistry.claim-origin.v1`).
    pub fn encode(&self) -> Vec<u8> {
        codec::encode(self)
    }

    /// Decode an origin. A `Measured` origin is refused here: bytes are not an instrument, and only the ingest
    /// capability ([`IngestCapability::decode_origin`]) turns them into one (NL-01).
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        codec::decode(bytes, DecodeCtx::default())
    }
}

fn encode_source(encoder: &mut Encoder, source: &ModelSource) {
    match source {
        ModelSource::Rung(rung) => {
            encoder.field(&0u8);
            encoder.field(rung);
        }
        ModelSource::Fitter { study, version } => {
            encoder.field(&1u8);
            encoder.field(study);
            encoder.field(&version.0);
        }
        ModelSource::FittedCard(card) => {
            encoder.field(&2u8);
            encoder.field(card);
        }
    }
}

fn decode_source(decoder: &mut Decoder<'_>) -> Result<ModelSource> {
    Ok(match tag(decoder)? {
        0 => ModelSource::Rung(decoder.field()?),
        1 => ModelSource::Fitter {
            study: decoder.field()?,
            version: FitterVersion(decoder.field()?),
        },
        2 => ModelSource::FittedCard(decoder.field()?),
        other => return Err(bad_tag("model source", other)),
    })
}

impl ClaimCodec for ClaimOrigin {
    const KIND: &'static str = "claim-origin";
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        match self {
            Self::Computed { by, run } => {
                encoder.field(&0u8);
                encode_source(encoder, by);
                encoder.field(run);
            }
            Self::Calibrated {
                by,
                run,
                calibration_set,
            } => {
                encoder.field(&1u8);
                encode_source(encoder, by);
                encoder.field(run);
                encoder.field(calibration_set);
            }
            Self::Measured { observation, .. } => {
                encoder.field(&2u8);
                encoder.field(observation);
            }
        }
    }

    fn decode_fields(decoder: &mut Decoder<'_>, ctx: DecodeCtx<'_>) -> Result<Self> {
        Ok(match tag(decoder)? {
            0 => Self::Computed {
                by: decode_source(decoder)?,
                run: decoder.field()?,
            },
            1 => Self::Calibrated {
                by: decode_source(decoder)?,
                run: decoder.field()?,
                calibration_set: decoder.field()?,
            },
            2 => {
                let observation = decoder.field()?;
                match ctx.ingest {
                    Some(capability) => capability.measured(observation),
                    None => {
                        return Err(Refusal::malformed(
                            "a Measured origin read from bytes without the ingest capability: bytes are not an \
                             instrument (NL-01); re-ingest the observation through the ingest path (BD-151)",
                        ));
                    }
                }
            }
            other => return Err(bad_tag("claim origin", other)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(b: u8) -> [u8; 32] {
        [b; 32]
    }

    fn every_variant() -> Vec<ClaimOrigin> {
        let capability = IngestCapability::issue_for_crate_tests();
        let sources = [
            ModelSource::Rung(RungId::from_full_bytes(r(1))),
            ModelSource::Fitter {
                study: StudyId::from_full_bytes(r(2)),
                version: FitterVersion(7),
            },
            ModelSource::FittedCard(ModelCardRef::from_full_bytes(r(3))),
        ];
        let mut out = Vec::new();
        for by in sources {
            out.push(ClaimOrigin::Computed {
                by: by.clone(),
                run: RunReceiptRef::from_full_bytes(r(4)),
            });
            out.push(ClaimOrigin::Calibrated {
                by,
                run: RunReceiptRef::from_full_bytes(r(5)),
                calibration_set: CalibrationSplitRef::from_full_bytes(r(6)),
            });
        }
        out.push(capability.measured(ObservationRef::from_full_bytes(r(8))));
        out
    }

    #[test]
    fn every_origin_and_model_source_variant_round_trips_byte_identically() {
        let capability = IngestCapability::issue_for_crate_tests();
        for origin in every_variant() {
            let bytes = origin.encode();
            let back = capability.decode_origin(&bytes).unwrap();
            assert_eq!(back, origin);
            assert_eq!(back.encode(), bytes, "{origin:?}");
        }
    }

    #[test]
    fn measured_bytes_refuse_without_the_ingest_capability() {
        // Planted: a Measured origin offered as plain bytes (a computed value re-labelled as an observation). Green
        // here does NOT prove BD-151's ingest path binds the observation to its value; that path does not exist yet.
        let measured = IngestCapability::issue_for_crate_tests()
            .measured(ObservationRef::from_full_bytes(r(9)));
        let refusal = ClaimOrigin::decode(&measured.encode()).unwrap_err();
        assert_eq!(refusal.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
        assert!(refusal.reason.contains("NL-01"), "{refusal}");
        for origin in every_variant().into_iter().filter(|o| !o.is_measured()) {
            assert_eq!(ClaimOrigin::decode(&origin.encode()).unwrap(), origin);
        }
    }
}

#[cfg(test)]
mod property {
    use super::*;
    use crate::test_support::{self, LogLine, Rng};
    use std::time::Instant;

    const CASES: u64 = 4_096;

    fn random_source(rng: &mut Rng) -> ModelSource {
        match rng.below(3) {
            0 => ModelSource::Rung(RungId::from_full_bytes(rng.bytes32())),
            1 => ModelSource::Fitter {
                study: StudyId::from_full_bytes(rng.bytes32()),
                version: FitterVersion(rng.next_u64() as u32),
            },
            _ => ModelSource::FittedCard(ModelCardRef::from_full_bytes(rng.bytes32())),
        }
    }

    fn random_origin(rng: &mut Rng, capability: &IngestCapability) -> ClaimOrigin {
        match rng.below(3) {
            0 => ClaimOrigin::Computed {
                by: random_source(rng),
                run: RunReceiptRef::from_full_bytes(rng.bytes32()),
            },
            1 => ClaimOrigin::Calibrated {
                by: random_source(rng),
                run: RunReceiptRef::from_full_bytes(rng.bytes32()),
                calibration_set: CalibrationSplitRef::from_full_bytes(rng.bytes32()),
            },
            _ => capability.measured(ObservationRef::from_full_bytes(rng.bytes32())),
        }
    }

    /// BD-047.01 property. Green proves: for 4,096 seeded random origins (every `ClaimOrigin` and `ModelSource`
    /// variant), encode, decode through the ingest capability, encode is byte-identical, and plain `decode` refuses
    /// exactly the `Measured` ones. Green does NOT prove any id refers to a real run, split or observation.
    #[test]
    fn random_origins_round_trip_byte_identically() {
        let master = test_support::master_seed(0x0047_0001_0000_0001);
        let started = Instant::now();
        let capability = IngestCapability::issue_for_crate_tests();
        let mut counts = [0u64; 3];
        for i in 0..CASES {
            let seed = test_support::case_seed(master, i);
            let origin = random_origin(&mut Rng::new(seed), &capability);
            counts[origin.class() as usize] += 1;
            let bytes = origin.encode();
            let back = capability
                .decode_origin(&bytes)
                .unwrap_or_else(|e| panic!("seed {seed}: {origin:?}: {e}"));
            assert_eq!(back.encode(), bytes, "seed {seed}: {origin:?}");
            assert_eq!(
                ClaimOrigin::decode(&bytes).is_err(),
                origin.is_measured(),
                "seed {seed}: {origin:?}"
            );
        }
        assert!(counts.iter().all(|c| *c > 1_000), "{counts:?}");
        let line = LogLine {
            bead: "BD-047.01",
            journey: None,
            stage: "origin/random-round-trip",
            inputs: test_support::inputs_of(&format!("seed={master};cases={CASES}")),
            outcome: format!(
                "{{\"cases\":{CASES},\"pass\":{CASES},\"computed\":{},\"calibrated\":{},\"measured\":{}}}",
                counts[0], counts[1], counts[2]
            ),
            refusal: None,
            colour: None,
            started,
        }
        .render();
        test_support::emit("bd-047-01-origin.jsonl", &[line]);
    }
}
