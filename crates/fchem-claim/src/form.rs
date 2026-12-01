//! Form: is a number a value, an ordering, a difference from an anchor, a mechanism preference or a refusal (§6.1,
//! §6.3)? Uncalibrated outputs are useful as forms, not as new colours.
//!
//! `Ordinal` is built only by [`OrdinalForm::new`], which enforces INV-CLM-05: `flip_prob` is `Some` only with a
//! calibration receipt for the form's edit class, else `FCHEM-CLM-FLIP-UNCALIBRATED`. No production producer of a
//! [`FlipCalibrationReceipt`] exists at M0, so every production `flip_prob: Some` refuses. A receipt cannot be minted
//! outside this crate (E0451, private field):
//!
//! ```compile_fail,E0451
//! use fchem_claim::form::{EditClassId, FlipCalibrationReceipt};
//! use fchem_claim::refs::CalibrationReceiptRef;
//! let forged = FlipCalibrationReceipt {
//!     receipt: CalibrationReceiptRef::from_full_bytes([1; 32]),
//!     edit_class: EditClassId::RecipeStage,
//! };
//! ```
//!
//! and an `Ordinal` cannot be assembled around the constructor (E0451):
//!
//! ```compile_fail,E0451
//! use fchem_claim::form::{EditClassId, OrdinalForm};
//! let forged = OrdinalForm { pairs: Vec::new(), flip_prob: None, edit_class: EditClassId::RecipeStage, receipt: None };
//! ```
//!
//! `EditClassId` follows OPEN-GYM-05's default: B4's representation edit types are the whole vocabulary
//! (`planning/brenner/analyses/B4_representation_and_durability.md`, the "Search edits ..." paragraph: component slot
//! choices, fractions, recipe stages, route setpoints, assembly details and protocol choices), any other id does not
//! construct, and no `Ordinal` or `AnchoredContrast` survives a composition across edit classes (§6.7, BD-047.05). The
//! M2 vocabulary review closes OPEN-GYM-05 by ADR; no class is added here before it.

use crate::codec::{self, Bits, ClaimCodec, DecodeCtx, Nested, bad_tag, tag};
use crate::evidence_bridge::{decode_evidence, encode_evidence};
use crate::refs::{
    AnchorRef, CalibrationReceiptRef, CandidateDesignRef, MechanismId, PropertyKeyRef, SpecimenRef,
    StateCheckpointRef,
};
use crate::refusal::{Refusal, RefusalCode, Result};
use fchem_elements::codec::{Decoder, Encoder, Field};
use fs_evidence::{BoundInterval, Evidence, NoUsefulBoundCause};

/// A contrast's edit class (OPEN-GYM-05 default: exactly B4's representation edit types).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EditClassId {
    ComponentSlotChoice,
    ComponentFraction,
    RecipeStage,
    RouteSetpoint,
    AssemblyDetail,
    ProtocolChoice,
}

impl EditClassId {
    pub const ALL: [EditClassId; 6] = [
        Self::ComponentSlotChoice,
        Self::ComponentFraction,
        Self::RecipeStage,
        Self::RouteSetpoint,
        Self::AssemblyDetail,
        Self::ProtocolChoice,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ComponentSlotChoice => "component-slot-choice",
            Self::ComponentFraction => "component-fraction",
            Self::RecipeStage => "recipe-stage",
            Self::RouteSetpoint => "route-setpoint",
            Self::AssemblyDetail => "assembly-detail",
            Self::ProtocolChoice => "protocol-choice",
        }
    }

    /// The class named `text`, or `None`: an id outside the vocabulary does not construct (no FCHEM code exists for
    /// it, and none is invented; D1 Q-047-1).
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.as_str() == text)
    }

    const fn tag(self) -> u8 {
        self as u8
    }

    fn from_tag(tag: u8) -> Result<Self> {
        Self::ALL
            .get(usize::from(tag))
            .copied()
            .ok_or_else(|| bad_tag("edit class", tag))
    }
}

/// The subject of a claim (§6.3): a candidate design or a physical specimen, optionally at a state checkpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SubjectRef {
    Design(CandidateDesignRef),
    Specimen(SpecimenRef),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClaimSubject {
    pub subject: SubjectRef,
    pub checkpoint: Option<StateCheckpointRef>,
}

impl Field for ClaimSubject {
    fn encode_payload(&self, encoder: &mut Encoder) {
        match self.subject {
            SubjectRef::Design(d) => {
                encoder.field(&0u8);
                encoder.field(&d);
            }
            SubjectRef::Specimen(s) => {
                encoder.field(&1u8);
                encoder.field(&s);
            }
        }
        encoder.field(&self.checkpoint);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let subject = match decoder.field::<u8>()? {
            0 => SubjectRef::Design(decoder.field()?),
            1 => SubjectRef::Specimen(decoder.field()?),
            _ => return Err(fchem_elements::codec::malformed("claim subject tag")),
        };
        Ok(Self {
            subject,
            checkpoint: decoder.field()?,
        })
    }
}

/// A probability in `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Prob(f64);

impl Prob {
    pub fn new(p: f64) -> Option<Self> {
        (0.0..=1.0).contains(&p).then_some(Self(p))
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

/// A calibration receipt for flip probabilities, bound to one edit class (INV-CLM-05). Private fields; no production
/// producer exists at M0 (BD-047.02 step 3), so only this crate's tests hold one, as a fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlipCalibrationReceipt {
    receipt: CalibrationReceiptRef,
    edit_class: EditClassId,
}

impl FlipCalibrationReceipt {
    pub fn receipt(&self) -> CalibrationReceiptRef {
        self.receipt
    }

    pub fn edit_class(&self) -> EditClassId {
        self.edit_class
    }

    /// A test-only fixture receipt; never compiled into a production build.
    #[cfg(test)]
    pub(crate) fn fixture(receipt: CalibrationReceiptRef, edit_class: EditClassId) -> Self {
        Self {
            receipt,
            edit_class,
        }
    }
}

/// An ordering over subject pairs, with flip probabilities only under a calibration receipt for its edit class.
#[derive(Clone, Debug, PartialEq)]
pub struct OrdinalForm {
    pairs: Vec<(ClaimSubject, ClaimSubject)>,
    flip_prob: Option<Vec<Prob>>,
    edit_class: EditClassId,
    receipt: Option<CalibrationReceiptRef>,
}

impl OrdinalForm {
    /// INV-CLM-05 at construction: `flip_prob: None` always constructs; `Some` constructs only with a receipt bound
    /// to `edit_class` and one probability per pair, and otherwise refuses `FCHEM-CLM-FLIP-UNCALIBRATED`.
    pub fn new(
        pairs: Vec<(ClaimSubject, ClaimSubject)>,
        flip_prob: Option<Vec<Prob>>,
        edit_class: EditClassId,
        receipt: Option<&FlipCalibrationReceipt>,
    ) -> Result<Self> {
        let receipt = match (&flip_prob, receipt) {
            (None, _) => None,
            (Some(_), None) => {
                return Err(flip_uncalibrated(format!(
                    "flip probabilities offered for edit class {} without a calibration receipt",
                    edit_class.as_str()
                )));
            }
            (Some(_), Some(r)) if r.edit_class != edit_class => {
                return Err(flip_uncalibrated(format!(
                    "the calibration receipt covers edit class {}, not {}",
                    r.edit_class.as_str(),
                    edit_class.as_str()
                )));
            }
            (Some(p), Some(_)) if p.len() != pairs.len() => {
                return Err(flip_uncalibrated(format!(
                    "{} flip probabilities for {} pairs; a receipt calibrates one probability per pair",
                    p.len(),
                    pairs.len()
                )));
            }
            (Some(_), Some(r)) => Some(r.receipt),
        };
        Ok(Self {
            pairs,
            flip_prob,
            edit_class,
            receipt,
        })
    }

    pub fn pairs(&self) -> &[(ClaimSubject, ClaimSubject)] {
        &self.pairs
    }

    pub fn flip_prob(&self) -> Option<&[Prob]> {
        self.flip_prob.as_deref()
    }

    pub fn edit_class(&self) -> EditClassId {
        self.edit_class
    }

    pub fn receipt(&self) -> Option<CalibrationReceiptRef> {
        self.receipt
    }
}

fn flip_uncalibrated(reason: String) -> Refusal {
    Refusal::new(
        RefusalCode::FlipUncalibrated,
        format!("{reason} (INV-CLM-05)"),
        "Offer the ordering without flip probabilities, or calibrate flip probabilities for this edit class on a \
         held-out record and attach that receipt (§4.3 item 9).",
    )
}

/// An `FCHEM-<AREA>-<CODE>` refusal code named as a `NoUsefulBound` cause.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FchemCode(String);

impl FchemCode {
    /// `None` unless `text` is `FCHEM-`, an upper-case area, `-`, and an upper-case code of letters, digits and
    /// single hyphens.
    pub fn parse(text: &str) -> Option<Self> {
        let rest = text.strip_prefix("FCHEM-")?;
        let (area, code) = rest.split_once('-')?;
        let area_ok = !area.is_empty() && area.bytes().all(|b| b.is_ascii_uppercase());
        let code_ok = !code.is_empty()
            && !code.starts_with('-')
            && !code.ends_with('-')
            && !code.contains("--")
            && code
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-');
        (area_ok && code_ok).then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why no useful bound exists: an upstream fs-evidence cause, or an FCHEM refusal code (§6.3).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RefusalCause {
    Upstream(NoUsefulBoundCause),
    Code(FchemCode),
}

const UPSTREAM_CAUSES: [NoUsefulBoundCause; 4] = [
    NoUsefulBoundCause::HorizonTooLong,
    NoUsefulBoundCause::LipschitzBlowup,
    NoUsefulBoundCause::DomainExit,
    NoUsefulBoundCause::BudgetExhausted,
];

/// The form of a claim (§6.3).
#[derive(Clone, Debug, PartialEq)]
pub enum ClaimForm {
    /// Seeds search or calibration; decides nothing.
    Prior,
    Ordinal(OrdinalForm),
    AnchoredContrast {
        anchor: AnchorRef,
        delta: Evidence<f64>,
        band: BoundInterval,
        edit_class: EditClassId,
    },
    /// A value in the key's units.
    Absolute,
    MechanismDiscrimination {
        hypotheses: Vec<MechanismId>,
        llr: Evidence<f64>,
        markers: Vec<PropertyKeyRef>,
    },
    /// A refusal; it absorbs under composition (INV-CLM-07).
    NoUsefulBound {
        cause: RefusalCause,
    },
}

impl ClaimForm {
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Prior => "Prior",
            Self::Ordinal(_) => "Ordinal",
            Self::AnchoredContrast { .. } => "AnchoredContrast",
            Self::Absolute => "Absolute",
            Self::MechanismDiscrimination { .. } => "MechanismDiscrimination",
            Self::NoUsefulBound { .. } => "NoUsefulBound",
        }
    }

    pub fn edit_class(&self) -> Option<EditClassId> {
        match self {
            Self::Ordinal(o) => Some(o.edit_class),
            Self::AnchoredContrast { edit_class, .. } => Some(*edit_class),
            _ => None,
        }
    }

    pub fn is_no_useful_bound(&self) -> bool {
        matches!(self, Self::NoUsefulBound { .. })
    }

    /// Canonical bytes (domain `org.franken-chemistry.claim-form.v1`).
    pub fn encode(&self) -> Vec<u8> {
        codec::encode(self)
    }

    /// Decode a form. An `Ordinal` carrying flip probabilities refuses `FCHEM-CLM-FLIP-UNCALIBRATED`: a receipt
    /// reference read from bytes cannot be re-verified until a calibration-receipt store exists (none at M0).
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        codec::decode(bytes, DecodeCtx::default())
    }
}

impl ClaimCodec for ClaimForm {
    const KIND: &'static str = "claim-form";
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        match self {
            Self::Prior => encoder.field(&0u8),
            Self::Ordinal(o) => {
                encoder.field(&1u8);
                let mut pairs = Encoder::new();
                pairs.raw(&(o.pairs.len() as u64).to_le_bytes());
                for (a, b) in &o.pairs {
                    pairs.field(a);
                    pairs.field(b);
                }
                encoder.field(&Nested(pairs.finish()));
                let probs: Option<Vec<Bits>> = o
                    .flip_prob
                    .as_ref()
                    .map(|p| p.iter().map(|x| Bits(x.0)).collect());
                encoder.field(&probs);
                encoder.field(&o.edit_class.tag());
                encoder.field(&o.receipt);
            }
            Self::AnchoredContrast {
                anchor,
                delta,
                band,
                edit_class,
            } => {
                encoder.field(&2u8);
                encoder.field(anchor);
                encode_evidence(encoder, delta);
                encoder.field(&Bits(band.lower()));
                encoder.field(&Bits(band.upper()));
                encoder.field(&edit_class.tag());
            }
            Self::Absolute => encoder.field(&3u8),
            Self::MechanismDiscrimination {
                hypotheses,
                llr,
                markers,
            } => {
                encoder.field(&4u8);
                encoder.field(hypotheses);
                encode_evidence(encoder, llr);
                encoder.field(markers);
            }
            Self::NoUsefulBound { cause } => {
                encoder.field(&5u8);
                match cause {
                    RefusalCause::Upstream(c) => {
                        encoder.field(&0u8);
                        let index: u8 = match c {
                            NoUsefulBoundCause::HorizonTooLong => 0,
                            NoUsefulBoundCause::LipschitzBlowup => 1,
                            NoUsefulBoundCause::DomainExit => 2,
                            NoUsefulBoundCause::BudgetExhausted => 3,
                        };
                        encoder.field(&index);
                    }
                    RefusalCause::Code(code) => {
                        encoder.field(&1u8);
                        encoder.str_field(code.as_str());
                    }
                }
            }
        }
    }

    fn decode_fields(decoder: &mut Decoder<'_>, _ctx: DecodeCtx<'_>) -> Result<Self> {
        Ok(match tag(decoder)? {
            0 => Self::Prior,
            1 => {
                let Nested(bytes) = decoder.field()?;
                let mut inner = Decoder::new(&bytes);
                let count = inner.count(16)?;
                let mut pairs = Vec::with_capacity(count);
                for _ in 0..count {
                    pairs.push((inner.field()?, inner.field()?));
                }
                inner.finish()?;
                let probs: Option<Vec<Bits>> = decoder.field()?;
                let edit_class = EditClassId::from_tag(tag(decoder)?)?;
                let receipt: Option<CalibrationReceiptRef> = decoder.field()?;
                if probs.is_some() || receipt.is_some() {
                    return Err(flip_uncalibrated(format!(
                        "flip probabilities for edit class {} read from bytes; their receipt cannot be re-verified \
                         until a calibration-receipt store exists",
                        edit_class.as_str()
                    )));
                }
                Self::Ordinal(OrdinalForm::new(pairs, None, edit_class, None)?)
            }
            2 => {
                let anchor = decoder.field()?;
                let delta = decode_evidence(decoder)?;
                let lower = decoder.field::<Bits>()?.0;
                let upper = decoder.field::<Bits>()?.0;
                let band = BoundInterval::try_new(lower, upper)
                    .map_err(|e| Refusal::malformed(&format!("contrast band: {e:?}")))?;
                let edit_class = EditClassId::from_tag(tag(decoder)?)?;
                Self::AnchoredContrast {
                    anchor,
                    delta,
                    band,
                    edit_class,
                }
            }
            3 => Self::Absolute,
            4 => Self::MechanismDiscrimination {
                hypotheses: decoder.field()?,
                llr: decode_evidence(decoder)?,
                markers: decoder.field()?,
            },
            5 => {
                let cause = match tag(decoder)? {
                    0 => {
                        let index = tag(decoder)?;
                        RefusalCause::Upstream(
                            *UPSTREAM_CAUSES
                                .get(usize::from(index))
                                .ok_or_else(|| bad_tag("upstream no-useful-bound cause", index))?,
                        )
                    }
                    1 => {
                        let text: String = decoder.field()?;
                        RefusalCause::Code(FchemCode::parse(&text).ok_or_else(|| {
                            Refusal::malformed(&format!(
                                "{text:?} is not an FCHEM-<AREA>-<CODE> code"
                            ))
                        })?)
                    }
                    other => return Err(bad_tag("refusal cause", other)),
                };
                Self::NoUsefulBound { cause }
            }
            other => return Err(bad_tag("claim form", other)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_evidence::ProvenanceHash;

    fn subject(b: u8) -> ClaimSubject {
        ClaimSubject {
            subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([b; 32])),
            checkpoint: None,
        }
    }

    fn receipt(class: EditClassId) -> FlipCalibrationReceipt {
        FlipCalibrationReceipt::fixture(CalibrationReceiptRef::from_full_bytes([9; 32]), class)
    }

    fn every_variant() -> Vec<ClaimForm> {
        let delta = Evidence::enclosed(-2.0, -2.5, -1.5, ProvenanceHash(4));
        vec![
            ClaimForm::Prior,
            ClaimForm::Ordinal(
                OrdinalForm::new(
                    vec![(subject(1), subject(2))],
                    None,
                    EditClassId::RecipeStage,
                    None,
                )
                .unwrap(),
            ),
            ClaimForm::AnchoredContrast {
                anchor: AnchorRef::from_full_bytes([3; 32]),
                delta: delta.clone(),
                band: BoundInterval::try_new(-2.5, -1.5).unwrap(),
                edit_class: EditClassId::ComponentFraction,
            },
            ClaimForm::Absolute,
            ClaimForm::MechanismDiscrimination {
                hypotheses: vec![
                    MechanismId::from_full_bytes([5; 32]),
                    MechanismId::from_full_bytes([6; 32]),
                ],
                llr: delta,
                markers: vec![PropertyKeyRef::from_full_bytes([7; 32])],
            },
            ClaimForm::NoUsefulBound {
                cause: RefusalCause::Upstream(NoUsefulBoundCause::HorizonTooLong),
            },
            ClaimForm::NoUsefulBound {
                cause: RefusalCause::Code(FchemCode::parse("FCHEM-DUR-OUT-OF-HORIZON").unwrap()),
            },
        ]
    }

    #[test]
    fn every_form_variant_round_trips_and_no_useful_bound_names_its_cause() {
        for form in every_variant() {
            let bytes = form.encode();
            let back = ClaimForm::decode(&bytes).unwrap();
            assert_eq!(back, form);
            assert_eq!(back.encode(), bytes);
        }
        for cause in UPSTREAM_CAUSES {
            let form = ClaimForm::NoUsefulBound {
                cause: RefusalCause::Upstream(cause),
            };
            assert_eq!(ClaimForm::decode(&form.encode()).unwrap(), form);
        }
        // An FCHEM-* cause must be a well-formed code; a free-text cause does not construct.
        assert!(FchemCode::parse("FCHEM-CLM-NO-USEFUL-BOUND").is_some());
        for bad in [
            "horizon too long",
            "FCHEM-",
            "FCHEM-clm-RAW",
            "FCHEM-CLM-",
            "FCHEM-CLM--X",
            "XCHEM-CLM-A",
        ] {
            assert!(FchemCode::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn ordinal_constructor_inv_clm_05_both_arms() {
        let pairs = vec![(subject(1), subject(2)), (subject(3), subject(4))];
        let probs = vec![Prob::new(0.1).unwrap(), Prob::new(0.2).unwrap()];
        // Honest: no flip probability constructs; Some with a receipt for this class constructs.
        let plain = OrdinalForm::new(pairs.clone(), None, EditClassId::RecipeStage, None).unwrap();
        assert!(plain.flip_prob().is_none() && plain.receipt().is_none());
        let r = receipt(EditClassId::RecipeStage);
        let calibrated = OrdinalForm::new(
            pairs.clone(),
            Some(probs.clone()),
            EditClassId::RecipeStage,
            Some(&r),
        )
        .unwrap();
        assert_eq!(calibrated.receipt(), Some(r.receipt()));
        // Planted: Some without a receipt, with a receipt for another class, or one probability short, refuses.
        let none = OrdinalForm::new(
            pairs.clone(),
            Some(probs.clone()),
            EditClassId::RecipeStage,
            None,
        );
        let other = receipt(EditClassId::RouteSetpoint);
        let mismatched = OrdinalForm::new(
            pairs.clone(),
            Some(probs.clone()),
            EditClassId::RecipeStage,
            Some(&other),
        );
        let short = OrdinalForm::new(
            pairs,
            Some(probs[..1].to_vec()),
            EditClassId::RecipeStage,
            Some(&r),
        );
        for refused in [none, mismatched, short] {
            let refusal = refused.unwrap_err();
            assert_eq!(
                refusal.code.as_str(),
                "FCHEM-CLM-FLIP-UNCALIBRATED",
                "{refusal}"
            );
            assert!(!refusal.next_actions.is_empty());
        }
        // A calibrated ordinal read back from bytes refuses: its receipt is not re-verifiable at M0.
        let refusal = ClaimForm::decode(&ClaimForm::Ordinal(calibrated).encode()).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::FlipUncalibrated);
    }

    #[test]
    fn edit_class_vocabulary_is_closed() {
        for class in EditClassId::ALL {
            assert_eq!(EditClassId::parse(class.as_str()), Some(class));
        }
        for outside in [
            "molecular-edit",
            "",
            "Recipe-Stage",
            "recipe_stage",
            "density",
            "any",
        ] {
            assert_eq!(EditClassId::parse(outside), None, "{outside}");
        }
        assert!(
            Prob::new(1.5).is_none() && Prob::new(f64::NAN).is_none() && Prob::new(-0.0).is_some()
        );
    }
}
