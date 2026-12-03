//! Crate-internal test fixtures for the grant layer (BD-450.05 step 6, BD-450.10): the test-only permission policy,
//! claims, records, and the stand-ins for K-VER and K-PROMO admissions.
//!
//! `fchem-admit` issues K-VER and depends on this crate (§44.2), so GR-7 and IR-2 are exercised here against a
//! fixture [`kver`] admission and fixture [`prediction`]s; BD-075 checks them against live K-VER handles and BD-136
//! reruns the e2e on the live M1 plateau bracket. Nothing here is reachable outside `cfg(test)`.

use super::grant::{FamilyRegistration, KverAdmission, RankAgreementRecord, ScoredPair};
use super::implication::{AdmittedPrediction, Z_MARGINAL_95};
use super::types::ArmContract;
use crate::claim::{
    ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel, QuantityKind,
};
use crate::form::{ClaimForm, ClaimSubject, SubjectRef};
use crate::origin::{IngestCapability, ModelSource};
use crate::refs::{
    CandidateDesignRef, ConventionRef, FamilyRef, JointGuaranteeRef, ObservationRef, RunReceiptRef,
    RungId, TargetFrameRef,
};
use fs_evidence::{Color, Evidence, NumericalCertificate, NumericalKind, ProvenanceHash};

/// The test-only permission policy (BD-450.02 step 4; BD-450.10): status `test-only`, so the pinned loaders refuse it;
/// its fingerprint differs from v1's. Its rows copy v1's §15 network row and §48.12 model-free row.
pub(crate) const TEST_POLICY: &str =
    "# fchem-claim test-only permission policy (BD-450.10 fixture). Never production.
schema = \"fchem.permission-policy.v1\"
version = \"1\"
status = \"test-only\"
amendment_route = \"test fixture: never accepted outside cfg(test)\"

[[ceiling]]
id = \"sr1b-network\"
scope = \"sr1b.network\"
uses = [\"Rank\"]
quote = \"Rank (beside R∅ and Null-R)\"
citation = \"§15 table, row Ceiling (policy v1)\"

[[ceiling]]
id = \"sr0-model-free-enclosure\"
scope = \"sr0.model-free-enclosure\"
uses = [\"SeedPrior\", \"AbsoluteThreshold\"]
quote = \"`verified-enclosure` stays §49.3 rule 12's model-free allow-list\"
citation = \"§48.12\"
";

/// A test-only policy whose network row allows all four kinds, so a request for an unheld kind meets no policy
/// refusal and shows the implication rule's own `FCHEM-CLM-NO-IMPLICATION`.
pub(crate) const ALL_KINDS_POLICY: &str =
    "# fchem-claim test-only policy: every kind allowed for one scope.
schema = \"fchem.permission-policy.v1\"
version = \"1\"
status = \"test-only\"
amendment_route = \"test fixture: never accepted outside cfg(test)\"

[[ceiling]]
id = \"all-kinds\"
scope = \"sr1b.network\"
uses = [\"SeedPrior\", \"Rank\", \"AnchoredDelta\", \"AbsoluteThreshold\"]
quote = \"test fixture\"
citation = \"§6.4 (test fixture)\"
";

/// The J0-network network fixture's provider scope.
pub(crate) const NETWORK_SCOPE: &str = "sr1b.network";
/// The model-free SR0 scope (molar mass, exact simplex).
pub(crate) const SR0_SCOPE: &str = "sr0.model-free-enclosure";

pub(crate) fn rung() -> RungId {
    RungId::from_full_bytes([0x15; 32])
}

pub(crate) fn family() -> FamilyRef {
    FamilyRef::from_full_bytes([0x5f; 32])
}

pub(crate) fn key(text: &str) -> ClaimKey {
    ClaimKey::new(text).expect("fixture key")
}

pub(crate) fn declared(dispersion: f64) -> EstimatedDeclaration {
    EstimatedDeclaration::new(Color::Estimated {
        estimator: "fchem:fixture".into(),
        dispersion,
    })
    .expect("Estimated")
}

/// The knobs of a fixture computed claim.
#[derive(Clone, Debug)]
pub(crate) struct ClaimSpec {
    pub(crate) key: &'static str,
    pub(crate) form: ClaimForm,
    pub(crate) level: MaturityLevel,
    pub(crate) quantity: QuantityKind,
    pub(crate) numerical: NumericalKind,
    pub(crate) in_domain: bool,
    pub(crate) value: f64,
    pub(crate) seed: u8,
}

impl ClaimSpec {
    pub(crate) fn network() -> Self {
        Self {
            key: "crosslink_density_effective.sr1b-network",
            form: ClaimForm::Absolute,
            level: MaturityLevel::L2,
            quantity: QuantityKind::Empirical,
            numerical: NumericalKind::Estimate,
            in_domain: true,
            value: 412.0,
            seed: 1,
        }
    }

    fn parts(&self) -> ClaimParts<f64> {
        let mut evidence = Evidence::exact(self.value, ProvenanceHash(u64::from(self.seed)));
        evidence.numerical = match self.numerical {
            NumericalKind::Exact => NumericalCertificate::exact(self.value),
            NumericalKind::Enclosure => {
                NumericalCertificate::enclosure(self.value - 0.01, self.value + 0.01)
            }
            NumericalKind::Estimate => {
                NumericalCertificate::estimate(self.value - 1.0, self.value + 1.0)
            }
            NumericalKind::NoClaim => NumericalCertificate::no_claim(),
        };
        evidence.model.in_domain = self.in_domain;
        ClaimParts {
            key: key(self.key),
            subject: ClaimSubject {
                subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([self.seed; 32])),
                checkpoint: None,
            },
            evidence,
            form: self.form.clone(),
            quantity: self.quantity,
            provider_level: self.level,
        }
    }

    pub(crate) fn computed(&self) -> ChemClaim<f64> {
        ChemClaim::computed(
            self.parts(),
            ModelSource::Rung(rung()),
            RunReceiptRef::from_full_bytes([self.seed.wrapping_add(100); 32]),
            declared(0.5),
        )
    }

    /// A measured claim with stated (`Some(finite)`) or unstated uncertainty.
    pub(crate) fn measured(&self, dispersion: Option<f64>) -> ChemClaim<f64> {
        IngestCapability::issue_for_crate_tests().measured_claim(
            self.parts(),
            ObservationRef::from_full_bytes([self.seed.wrapping_add(200); 32]),
            dispersion.map(declared),
        )
    }
}

/// G-CLM-01's defaults (p₀ 0.75, α 0.05, ≥ 20 pairs).
pub(crate) fn contract() -> ArmContract {
    ArmContract::new(0.75, 0.05, 20).expect("contract at the floor")
}

pub(crate) fn registration(qoi: &str) -> FamilyRegistration {
    FamilyRegistration {
        family: family(),
        qoi: key(qoi),
        contract: contract(),
    }
}

/// A rank-agreement record: `pairs` pairs at predicted separations 2..2+pairs, `reversed` of them in the wrong order;
/// predictions are offset by `offset` (values on a dyadic grid, so an offset of 100 is exact).
pub(crate) fn rank_record(
    qoi: &str,
    pairs: u32,
    reversed: u32,
    offset: f64,
) -> RankAgreementRecord {
    let mut out = Vec::new();
    for i in 0..pairs {
        let truth_a = 300.0 + f64::from(i) * 4.0;
        let truth_b = truth_a + 2.0 + f64::from(i % 5) * 0.5;
        let (oa, ob) = if i < reversed {
            (truth_b, truth_a)
        } else {
            (truth_a, truth_b)
        };
        out.push(ScoredPair {
            predicted: (truth_a + offset, truth_b + offset),
            observed: (oa, ob),
        });
    }
    RankAgreementRecord::new(family(), key(qoi), 1.0, out).expect("finite record")
}

/// A fixture K-VER admission of `claim`'s enclosure `[lo, hi]`.
pub(crate) fn kver(claim: &ChemClaim<f64>, lo: f64, hi: f64, convention: u8) -> KverAdmission {
    KverAdmission {
        claim: claim.id(),
        lo,
        hi,
        convention: ConventionRef::from_full_bytes([convention; 32]),
        predicate: TargetFrameRef::from_full_bytes([0x13; 32]),
    }
}

/// A fixture K-PROMO-admitted predictive interval: `centre ± half_width_95` at 95 % marginal coverage, under joint
/// guarantee `guarantee`.
pub(crate) fn prediction(
    claim: crate::claim::ClaimId,
    centre: f64,
    half_width_95: f64,
    guarantee: u8,
) -> AdmittedPrediction {
    AdmittedPrediction {
        claim,
        centre,
        sigma: half_width_95 / Z_MARGINAL_95,
        guarantee: JointGuaranteeRef::from_full_bytes([guarantee; 32]),
    }
}

pub(crate) fn claim_id(byte: u8) -> crate::claim::ClaimId {
    crate::claim::ClaimId::from_full_bytes([byte; 32])
}
