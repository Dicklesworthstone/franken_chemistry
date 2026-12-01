//! `SlotClaim`: the rung handoff contract (§6.3; §12.2; INV-RUNG-02; DR-X1-5; BD-048.04).
//!
//! A `SlotClaim` is one `ChemClaim<SlotValue>` for one `SlotId`, with subject `(CandidateDesign,
//! Option<StateCheckpointRef>)`: the design is fchem-formulation's (BD-041), the checkpoint fchem-specimen's (BD-045).
//! [`SlotClaim::new`] checks a [`SlotFill`] against the slot's registered [`SlotSpec`] and refuses, in this order:
//!
//! 1. `FCHEM-ID-STATE-REQUIRED` when the slot is state-sensitive and the subject's checkpoint, or the claim's, is
//!    `None` (DR-X1-5; INV-RUNG-02);
//! 2. `FCHEM-RUNG-SLOT-SEMANTICS` when the offered semantics differ from the slot's, or the value's quantity kind does
//!    (equal units never make two quantities interchangeable, INV-RUNG-50; no §12.3 conversion is registered at M0);
//! 3. the codec's malformed refusal when the claim's own subject is not the slot subject.
//!
//! The cache key of a state-sensitive slot includes the checkpoint; a formulation-level key (the checkpoint ignored)
//! is allowed only for a slot registered state-independent (INV-RUNG-02; DR-X3-06). A `SlotClaim` grants nothing:
//! admission and grants are BD-450's, and a slot's admission verdicts bound any verdict that reads it.

use super::registry::{ProviderRef, SlotSpec};
use super::semantics::{SlotId, SlotSemantics, parse_quantity_kind, quantity_kind_name};
use crate::claim::ChemClaim;
use crate::codec::{Bits, get_bits};
use crate::evidence_bridge::ClaimValue;
use crate::form::{ClaimSubject, SubjectRef};
use crate::refs::{self, AnchorRef, CalibrationSplitRef, CandidateDesignRef, RankValidityRef};
use crate::refusal::{Refusal, RefusalCode, Result};
use fchem_elements::codec::{DOMAIN_PREFIX, Decoder, Encoder, Id, IdKind};
use fchem_formulation::CandidateDesign;
use fchem_specimen::StateCheckpointRef;
use fs_qty::QtyAny;
use fs_qty::semantic::{QuantityKind, SemanticQty, SemanticType, ValueForm};

/// A slot value: one fs-qty quantity with its semantic kind, as a static (point) value. Its dimensions are the kind's
/// (fs-qty checks them), so the value is never a bare number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotValue(SemanticQty);

impl SlotValue {
    /// Refuses (codec code) a value whose dimensions are not `kind`'s, or that `kind` does not admit (a negative
    /// absolute temperature, a fraction outside [0, 1]).
    pub fn new(quantity: QtyAny, kind: QuantityKind) -> Result<Self> {
        SemanticQty::new(quantity, SemanticType::new(kind, ValueForm::Static))
            .map(Self)
            .map_err(|e| {
                Refusal::malformed(&format!(
                    "not a {} slot value: {e}",
                    quantity_kind_name(kind)
                ))
            })
    }

    pub fn kind(&self) -> QuantityKind {
        self.0.semantic_type().kind()
    }

    /// The value in coherent SI units.
    pub fn value(&self) -> f64 {
        self.0.value()
    }

    pub fn quantity(&self) -> SemanticQty {
        self.0
    }
}

/// Encoded as the kind's registry spelling, then the value's exact bits; the dimensions follow from the kind.
impl ClaimValue for SlotValue {
    fn encode_value(&self, encoder: &mut Encoder) {
        encoder.str_field(quantity_kind_name(self.kind()));
        encoder.field(&Bits(self.value()));
    }
    fn decode_value(decoder: &mut Decoder<'_>) -> Result<Self> {
        let name: String = decoder.field()?;
        let kind = parse_quantity_kind(&name)
            .ok_or_else(|| Refusal::malformed(&format!("{name:?} is not a quantity kind")))?;
        let value = get_bits(decoder)?;
        Self::new(QtyAny::new(value, kind.expected_dims()), kind)
    }
}

/// `(CandidateDesign, Option<StateCheckpointRef>)` (§6.3; DR-X1-5).
pub type SlotSubject = (CandidateDesign, Option<StateCheckpointRef>);

/// The claim-level subject a slot subject binds: the design and checkpoint by their full 32-byte identities.
pub fn claim_subject(subject: &SlotSubject) -> ClaimSubject {
    ClaimSubject {
        subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes(
            *subject.0.id().as_bytes(),
        )),
        checkpoint: subject
            .1
            .as_ref()
            .map(|c| refs::StateCheckpointRef::from_full_bytes(*c.id().as_bytes())),
    }
}

/// The split ids a calibrated provider was fitted and validated on (§6.3): never the same split.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CalibrationReceipt {
    calibration_set: CalibrationSplitRef,
    validation_set: CalibrationSplitRef,
}

impl CalibrationReceipt {
    /// `None` when the calibration set is the validation set.
    pub fn new(
        calibration_set: CalibrationSplitRef,
        validation_set: CalibrationSplitRef,
    ) -> Option<Self> {
        (calibration_set != validation_set).then_some(Self {
            calibration_set,
            validation_set,
        })
    }

    pub fn calibration_set(&self) -> CalibrationSplitRef {
        self.calibration_set
    }

    pub fn validation_set(&self) -> CalibrationSplitRef {
        self.validation_set
    }
}

/// What a provider offers for a slot; [`SlotClaim::new`] checks it against the slot's `SlotSpec`.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotFill {
    pub subject: SlotSubject,
    pub claim: ChemClaim<SlotValue>,
    pub anchor: Option<AnchorRef>,
    pub provider: ProviderRef,
    /// The semantics of the provider's number (INV-RUNG-50).
    pub offered: SlotSemantics,
    /// The held-out rank-validity record (family, QoI, n_pairs, τ with CI), by reference.
    pub rank_validity: Option<RankValidityRef>,
    pub calibration: Option<CalibrationReceipt>,
}

#[doc(hidden)]
#[derive(Debug)]
pub enum SlotClaimKind {}

impl IdKind for SlotClaimKind {
    const KIND: &'static str = "slot-claim";
}

/// `fchem:slot-claim:<hex64>`.
pub type SlotClaimId = Id<SlotClaimKind>;

/// A checked slot fill (§6.3). Built only by [`SlotClaim::new`].
#[derive(Clone, Debug, PartialEq)]
pub struct SlotClaim {
    slot: SlotId,
    subject: SlotSubject,
    claim: ChemClaim<SlotValue>,
    anchor: Option<AnchorRef>,
    provider: ProviderRef,
    semantics: SlotSemantics,
    rank_validity: Option<RankValidityRef>,
    calibration: Option<CalibrationReceipt>,
}

pub(crate) fn state_required(spec: &SlotSpec, what: &str) -> Refusal {
    Refusal::new(
        RefusalCode::StateRequired,
        format!(
            "slot {} is state-sensitive, but {what} carries no StateCheckpointRef",
            spec.slot()
        ),
        "Evaluate the provider at a realized state checkpoint of the specimen (fchem-specimen \
         StateCheckpointRef::root / advance) and give that checkpoint in the SlotClaim subject; a state-sensitive \
         slot is never filled at formulation level (INV-RUNG-02, DR-X1-5).",
    )
}

fn slot_semantics(reason: String) -> Refusal {
    Refusal::new(
        RefusalCode::SlotSemantics,
        reason,
        "Fill the slot only with a provider whose SlotSemantics and quantity kind equal the slot's, or through a \
         registered §12.3 ConversionLaw with its discrepancy; equal units never make two quantities interchangeable \
         (INV-RUNG-50).",
    )
}

impl SlotClaim {
    /// Check `fill` against `spec` (the module docs list the refusals in order).
    pub fn new(spec: &SlotSpec, fill: SlotFill) -> Result<Self> {
        if spec.state_sensitive() {
            if fill.subject.1.is_none() {
                return Err(state_required(spec, "the subject"));
            }
            if fill.claim.subject().checkpoint.is_none() {
                return Err(state_required(spec, "the claim's own subject"));
            }
        }
        if &fill.offered != spec.semantics() {
            return Err(slot_semantics(format!(
                "slot {} is {}, but the provider offers {}",
                spec.slot(),
                spec.semantics(),
                fill.offered
            )));
        }
        let kind = fill.claim.evidence().value.kind();
        if kind != spec.kind() {
            return Err(slot_semantics(format!(
                "slot {} takes a {} value, but the provider's value is a {}",
                spec.slot(),
                quantity_kind_name(spec.kind()),
                quantity_kind_name(kind)
            )));
        }
        let bound = claim_subject(&fill.subject);
        if fill.claim.subject() != &bound {
            return Err(Refusal::malformed(&format!(
                "the claim's subject is not the slot subject (design {} at {})",
                fill.subject.0.id().display(),
                fill.subject
                    .1
                    .as_ref()
                    .map_or_else(|| "no checkpoint".to_owned(), StateCheckpointRef::display)
            )));
        }
        Ok(Self {
            slot: spec.slot().clone(),
            subject: fill.subject,
            claim: fill.claim,
            anchor: fill.anchor,
            provider: fill.provider,
            semantics: fill.offered,
            rank_validity: fill.rank_validity,
            calibration: fill.calibration,
        })
    }

    pub fn slot(&self) -> &SlotId {
        &self.slot
    }

    pub fn subject(&self) -> &SlotSubject {
        &self.subject
    }

    pub fn claim(&self) -> &ChemClaim<SlotValue> {
        &self.claim
    }

    pub fn value(&self) -> &SlotValue {
        &self.claim.evidence().value
    }

    pub fn anchor(&self) -> Option<AnchorRef> {
        self.anchor
    }

    pub fn provider(&self) -> &ProviderRef {
        &self.provider
    }

    pub fn semantics(&self) -> &SlotSemantics {
        &self.semantics
    }

    pub fn rank_validity(&self) -> Option<RankValidityRef> {
        self.rank_validity
    }

    pub fn calibration(&self) -> Option<CalibrationReceipt> {
        self.calibration
    }

    /// BLAKE3 over the canonical fields under `org.franken-chemistry.slot-claim.v1`: slot, subject (design and
    /// checkpoint ids), claim id, anchor, provider, semantics, rank validity and calibration splits.
    pub fn id(&self) -> SlotClaimId {
        let mut e = Encoder::new();
        e.field(&self.slot);
        let bound = claim_subject(&self.subject);
        e.field(&bound);
        e.field(&self.claim.id());
        e.field(&self.anchor);
        encode_provider(&mut e, &self.provider);
        e.field(&self.semantics);
        e.field(&self.rank_validity);
        e.field(&self.calibration.map(|c| c.calibration_set));
        e.field(&self.calibration.map(|c| c.validation_set));
        let tag = format!("{DOMAIN_PREFIX}slot-claim.v1");
        Id::from_full_bytes(*fs_blake3::hash_domain(&tag, &e.finish()).as_bytes())
    }
}

fn encode_provider(e: &mut Encoder, provider: &ProviderRef) {
    e.str_field(provider.rung());
    e.str_field(provider.output());
    e.str_field(provider.method_card());
    e.str_field(provider.version());
}

/// The cache key of one provider's value for one slot and subject (INV-RUNG-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SlotCacheKey([u8; 32]);

impl SlotCacheKey {
    /// BLAKE3 under `org.franken-chemistry.slot-cache-key.v1` over the slot, the provider, the design id and, for a
    /// state-sensitive slot, the checkpoint id. A state-sensitive slot refuses a subject without a checkpoint
    /// (`FCHEM-ID-STATE-REQUIRED`); a state-independent slot keys at formulation level and ignores the checkpoint
    /// (DR-X3-06).
    pub fn new(spec: &SlotSpec, provider: &ProviderRef, subject: &SlotSubject) -> Result<Self> {
        let mut e = Encoder::new();
        e.field(spec.slot());
        encode_provider(&mut e, provider);
        e.field(&subject.0.id());
        if spec.state_sensitive() {
            let checkpoint = subject
                .1
                .as_ref()
                .ok_or_else(|| state_required(spec, "the cache key's subject"))?;
            e.field(&1u8);
            e.field(&checkpoint.id());
        } else {
            e.field(&0u8);
        }
        let tag = format!("{DOMAIN_PREFIX}slot-cache-key.v1");
        Ok(Self(*fs_blake3::hash_domain(&tag, &e.finish()).as_bytes()))
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// `b3:<hex64>`.
    pub fn to_b3(&self) -> String {
        format!("b3:{}", fs_blake3::ContentHash(self.0).to_hex())
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    //! Slot claims over real designs and checkpoints, shared by the unit tests and the properties.

    use super::*;
    use crate::claim::{ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel};
    use crate::form::ClaimForm;
    use crate::origin::ModelSource;
    use crate::refs::{RunReceiptRef, RungId};
    use crate::slot::SlotRegistry;
    use fchem_formulation::{FormulationId, ProcessRouteId};
    use fchem_specimen::{Reservoirs, SpecimenRef};
    use fs_evidence::{Color, Evidence, ProvenanceHash};

    pub(crate) const WLF_T_REF: &str =
        "fs-material::visco::TemperatureShift::reference_temperature";
    pub(crate) const PCM_FRACTION: &str = "fs-material::phase::PcmComposite::pcm_mass_fraction";

    pub(crate) fn spec(slot: &str) -> SlotSpec {
        let registry = SlotRegistry::load_default().expect("the checked-in registry loads");
        registry
            .get(&SlotId::parse(slot).expect("slot id"))
            .expect("registered slot")
            .clone()
    }

    pub(crate) fn design(seed: [u8; 32]) -> CandidateDesign {
        let mut route = seed;
        route[0] ^= 0xff;
        CandidateDesign::new(
            FormulationId::from_full_bytes(seed),
            ProcessRouteId::from_full_bytes(route),
        )
    }

    /// The root checkpoint of a measured specimen of lot `lot`.
    pub(crate) fn checkpoint(seed: [u8; 32], lot: u64) -> StateCheckpointRef {
        let specimen = SpecimenRef::measured(
            fchem_specimen::CandidateDesign {
                formulation: Id::from_full_bytes(seed),
                route: Id::from_full_bytes(seed),
            },
            1,
            &format!("lot-{lot}"),
            fs_blake3::ContentHash(seed),
            "plate-2mm",
        )
        .expect("specimen");
        StateCheckpointRef::root(
            &specimen,
            "end-of-cure",
            "slot-fixture.v1",
            Reservoirs::new(),
        )
        .expect("root checkpoint")
    }

    pub(crate) fn provider() -> ProviderRef {
        ProviderRef::new("fchem-rung-fixture", "FixtureOutput", "mc-fixture", "0.1.0")
            .expect("provider")
    }

    /// A computed claim about `subject` holding `value`.
    pub(crate) fn claim(
        subject: &SlotSubject,
        value: SlotValue,
        seed: u64,
    ) -> ChemClaim<SlotValue> {
        let f = Evidence::exact(value.value(), ProvenanceHash(seed));
        let evidence = Evidence {
            value,
            qoi: f.qoi,
            numerical: f.numerical,
            statistical: f.statistical,
            model: f.model,
            sensitivity: f.sensitivity,
            provenance: f.provenance,
            adjoint_ref: f.adjoint_ref,
        };
        let parts = ClaimParts {
            key: ClaimKey::new("slot.fixture").expect("key"),
            subject: claim_subject(subject),
            evidence,
            form: ClaimForm::Absolute,
            quantity: crate::claim::QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        };
        let declared = EstimatedDeclaration::new(Color::Estimated {
            estimator: "fixture-rung.v1".into(),
            dispersion: 0.5,
        })
        .expect("declaration");
        ChemClaim::computed(
            parts,
            ModelSource::Rung(RungId::from_full_bytes([7; 32])),
            RunReceiptRef::from_full_bytes([8; 32]),
            declared,
        )
    }

    pub(crate) fn kelvin(value: f64) -> SlotValue {
        SlotValue::new(
            QtyAny::new(value, QuantityKind::AbsoluteTemperature.expected_dims()),
            QuantityKind::AbsoluteTemperature,
        )
        .expect("temperature")
    }

    /// An honest fill of `spec` for `subject`.
    pub(crate) fn fill(spec: &SlotSpec, subject: SlotSubject, value: SlotValue) -> SlotFill {
        let claim = claim(&subject, value, 1);
        SlotFill {
            subject,
            claim,
            anchor: None,
            provider: provider(),
            offered: spec.semantics().clone(),
            rank_validity: None,
            calibration: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;
    use crate::slot::semantics::{
        Contribution, DeformationMode, Measure, MechanicalMeasure, ResponseLimit, VolumeBasis,
    };

    fn subject(lot: u64) -> SlotSubject {
        (design([3; 32]), Some(checkpoint([4; 32], lot)))
    }

    /// Green proves an honest fill of a state-sensitive slot at a checkpoint becomes a `SlotClaim` whose id is
    /// stable, and that a state-independent slot takes a subject without a checkpoint. Green does NOT prove the
    /// provider is admitted (BD-450) or that the value is right.
    #[test]
    fn honest_fills_pass() {
        let wlf = spec(WLF_T_REF);
        let claim = SlotClaim::new(&wlf, fill(&wlf, subject(1), kelvin(298.15))).expect("honest");
        assert_eq!(claim.slot().as_str(), WLF_T_REF);
        assert_eq!(claim.value().value(), 298.15);
        assert_eq!(claim.id(), claim.clone().id());
        assert_eq!(claim.id().kind(), "slot-claim");
        let other = SlotClaim::new(&wlf, fill(&wlf, subject(2), kelvin(298.15))).expect("honest");
        assert_ne!(
            claim.id(),
            other.id(),
            "the checkpoint is part of the identity"
        );
        assert!(
            matches!(
                claim
                    .claim()
                    .declared()
                    .map(crate::claim::EstimatedDeclaration::colour),
                Some(fs_evidence::Color::Estimated { .. })
            ),
            "a slot claim's colour is its sealed Estimated declaration (NL-06; CGR-03)"
        );

        let pcm = spec(PCM_FRACTION);
        let fraction = SlotValue::new(
            QtyAny::dimensionless(0.4),
            QuantityKind::Composition(fs_qty::semantic::CompositionBasis::MassFraction),
        )
        .expect("fraction");
        SlotClaim::new(&pcm, fill(&pcm, (design([3; 32]), None), fraction))
            .expect("a state-independent slot needs no checkpoint");
    }

    /// Planted: a state-sensitive slot offered a subject with no checkpoint, or a claim whose own subject has none,
    /// refuses `FCHEM-ID-STATE-REQUIRED` (and the rung-area alias names the same refusal).
    #[test]
    fn state_sensitive_slot_refuses_a_missing_checkpoint() {
        let wlf = spec(WLF_T_REF);
        let refused = SlotClaim::new(&wlf, fill(&wlf, (design([3; 32]), None), kelvin(300.0)))
            .expect_err("planted: no checkpoint");
        assert_eq!(refused.code, RefusalCode::StateRequired);
        assert_eq!(refused.code.as_str(), "FCHEM-ID-STATE-REQUIRED");
        assert_eq!(
            RefusalCode::parse("FCHEM-RUNG-STATE-REQUIRED"),
            Some(refused.code)
        );

        let mut planted = fill(&wlf, subject(1), kelvin(300.0));
        planted.claim = claim(&(design([3; 32]), None), kelvin(300.0), 1);
        let refused = SlotClaim::new(&wlf, planted).expect_err("planted: claim without checkpoint");
        assert_eq!(refused.code, RefusalCode::StateRequired);
    }

    /// Planted: unequal semantics, and an equal-unit value of another kind (a temperature difference, also in K,
    /// offered for an absolute temperature), refuse `FCHEM-RUNG-SLOT-SEMANTICS`; a claim about another design is
    /// malformed. Green does NOT prove any §12.3 conversion (none is registered at M0; BD-350).
    #[test]
    fn unequal_semantics_kind_or_subject_refuse() {
        let wlf = spec(WLF_T_REF);
        let mut planted = fill(&wlf, subject(1), kelvin(300.0));
        planted.offered = SlotSemantics::Mechanical(MechanicalMeasure {
            measure: Measure::Shear,
            mode: DeformationMode::Shear,
            volume_basis: VolumeBasis::Reference,
            prestate: None,
            limit: ResponseLimit::Equilibrium,
            contribution: Contribution::Permanent,
        });
        let refused = SlotClaim::new(&wlf, planted).expect_err("planted: semantics");
        assert_eq!(refused.code, RefusalCode::SlotSemantics);
        assert_eq!(refused.code.as_str(), "FCHEM-RUNG-SLOT-SEMANTICS");

        let difference = SlotValue::new(
            QtyAny::new(300.0, QuantityKind::TemperatureDifference.expected_dims()),
            QuantityKind::TemperatureDifference,
        )
        .expect("difference");
        assert_eq!(
            QuantityKind::TemperatureDifference.expected_dims(),
            QuantityKind::AbsoluteTemperature.expected_dims(),
            "the planted value has equal units"
        );
        let refused =
            SlotClaim::new(&wlf, fill(&wlf, subject(1), difference)).expect_err("planted: kind");
        assert_eq!(refused.code, RefusalCode::SlotSemantics);

        let mut planted = fill(&wlf, subject(1), kelvin(300.0));
        planted.claim = claim(
            &(design([9; 32]), Some(checkpoint([4; 32], 1))),
            kelvin(300.0),
            1,
        );
        let refused = SlotClaim::new(&wlf, planted).expect_err("planted: subject");
        assert_eq!(refused.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    }

    /// Green proves the cache key of a state-sensitive slot refuses a subject without a checkpoint and moves with
    /// the checkpoint, while a state-independent slot's key ignores it. The 1,000-pair property is in
    /// `slot::properties`.
    #[test]
    fn cache_key_binds_the_checkpoint_only_where_state_matters() {
        let (wlf, pcm, p) = (spec(WLF_T_REF), spec(PCM_FRACTION), provider());
        let refused = SlotCacheKey::new(&wlf, &p, &(design([3; 32]), None)).unwrap_err();
        assert_eq!(refused.code, RefusalCode::StateRequired);
        let a = SlotCacheKey::new(&wlf, &p, &subject(1)).unwrap();
        let b = SlotCacheKey::new(&wlf, &p, &subject(2)).unwrap();
        assert_ne!(a, b);
        assert!(a.to_b3().starts_with("b3:") && a.to_b3().len() == 67);
        let c = SlotCacheKey::new(&pcm, &p, &subject(1)).unwrap();
        let d = SlotCacheKey::new(&pcm, &p, &(design([3; 32]), None)).unwrap();
        assert_eq!(c, d, "a state-independent slot keys at formulation level");
    }

    /// Green proves a slot value round-trips through a claim's canonical encoding and refuses wrong dimensions or
    /// a value its kind does not admit; a calibration receipt refuses one split used twice.
    #[test]
    fn slot_value_and_calibration_receipt() {
        let claim = claim(&subject(1), kelvin(310.5), 4);
        let back: ChemClaim<SlotValue> = ChemClaim::decode(&claim.encode()).expect("round trip");
        assert_eq!(back, claim);
        assert_eq!(
            back.evidence().value.kind(),
            QuantityKind::AbsoluteTemperature
        );
        assert!(
            SlotValue::new(
                QtyAny::dimensionless(1.0),
                QuantityKind::AbsoluteTemperature
            )
            .is_err()
        );
        assert!(
            SlotValue::new(
                QtyAny::new(-1.0, QuantityKind::AbsoluteTemperature.expected_dims()),
                QuantityKind::AbsoluteTemperature
            )
            .is_err()
        );
        let (x, y) = (
            CalibrationSplitRef::from_full_bytes([1; 32]),
            CalibrationSplitRef::from_full_bytes([2; 32]),
        );
        assert!(CalibrationReceipt::new(x, x).is_none());
        let receipt = CalibrationReceipt::new(x, y).expect("distinct splits");
        assert_eq!(
            (receipt.calibration_set(), receipt.validation_set()),
            (x, y)
        );
    }
}
