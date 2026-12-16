//! BD-450.04: one test per constructor and per GR condition (§6.4), GR-0's typed refusals, GR-3's independence from
//! `RankGrant`, GR-4 granting nothing at M0, and both use refusals. One §56.0 line per case (`grant/<rule>/<case>`).
//!
//! Green does NOT prove: that any record's pairs were measured (no ledger, BD-063), that a family registration or a
//! provider scope is the registry's (BD-117, the method-card registry), or anything about a live K-VER, K-OBS or
//! K-PROMO handle (deny-all or fixture-only at M0; BD-075, BD-136). A grant says which uses the evidence licenses
//! under policy v1, never that the evidence is right.

use super::super::fixture::{self, ClaimSpec, NETWORK_SCOPE, SR0_SCOPE};
use super::super::test_log::{GrantLine, b3_of};
use super::super::{
    ArmContract, ContrastContract, ContrastPair, ContrastRecord, EndpointRequirement, GrantBasis,
    GrantContext, GrantRequest, GrantSet, MagnitudeContract, MeasuredAnchor, OperationGrant,
    UsePermission, UseRequest, grant,
};
use super::anchor_ref;
use crate::claim::compose::ContrastLink;
use crate::claim::{ChemClaim, MaturityLevel, QuantityKind};
use crate::form::{ClaimForm, EditClassId, RefusalCause};
use crate::refs::{ProtocolRef, TargetFrameRef};
use crate::refusal::RefusalCode;
use fs_evidence::{
    BoundInterval, Evidence, NoUsefulBoundCause, NumericalKind, ProvenanceHash, ValidityDomain,
};
use std::collections::BTreeMap;
use std::time::Instant;

const QOI: &str = "crosslink_density_effective.sr1b-network";

fn v1() -> GrantContext {
    GrantContext::v1()
}

fn kinds(set: &GrantSet) -> Vec<&'static str> {
    set.kinds().iter().map(|k| k.as_str()).collect()
}

fn line(
    stage: &str,
    claim_text: &str,
    set: Option<&GrantSet>,
    refusal: Option<RefusalCode>,
    ok: bool,
) -> String {
    let mut l = GrantLine::new("BD-450.04", stage, Instant::now())
        .input("claim", b3_of(claim_text))
        .refusal(refusal.map(|c| c.as_str()))
        .outcome(ok);
    if let Some(set) = set {
        l = l.granted(set);
    }
    l.render()
}

fn protocol() -> ProtocolRef {
    ProtocolRef::from_full_bytes([0x21; 32])
}

/// A contrast fixture: the measured anchor, the claim anchored on it, the record and the contract.
struct ContrastFixture {
    anchor_claim: ChemClaim<f64>,
    anchor: MeasuredAnchor,
    claim: ChemClaim<f64>,
    record: ContrastRecord,
    contract: ContrastContract,
}

fn contrast_fixture(correct: u32, total: u32) -> ContrastFixture {
    let anchor_claim = ClaimSpec {
        key: QOI,
        seed: 40,
        ..ClaimSpec::network()
    }
    .measured(Some(0.2));
    let anchor = MeasuredAnchor::of(&anchor_claim, protocol(), fixture::family());
    let class = EditClassId::ComponentFraction;
    let claim = ClaimSpec {
        form: ClaimForm::AnchoredContrast {
            anchor: anchor.anchor(),
            delta: Evidence::enclosed(3.0, 2.0, 4.0, ProvenanceHash(4)),
            band: BoundInterval::try_new(2.0, 4.0).unwrap(),
            edit_class: class,
        },
        seed: 41,
        ..ClaimSpec::network()
    }
    .computed();
    let pairs = (0..total)
        .map(|i| ContrastPair {
            predicted_delta: 2.0 + f64::from(i % 3),
            observed_delta: if i < correct {
                2.25 + f64::from(i % 3)
            } else {
                -1.0
            },
        })
        .collect();
    let record = ContrastRecord::new(
        ContrastLink {
            protocol: protocol(),
            rung: fixture::rung(),
            family: fixture::family(),
        },
        class,
        anchor.anchor(),
        ValidityDomain::unconstrained().with("w", 0.0, 0.5),
        pairs,
    )
    .unwrap();
    let contract = ContrastContract {
        ordinal: fixture::contract(),
        magnitude: MagnitudeContract::new(0.5, fixture::contract()).unwrap(),
    };
    ContrastFixture {
        anchor_claim,
        anchor,
        claim,
        record,
        contract,
    }
}

#[test]
fn gr1_prior_use_and_its_missing_condition() {
    let mut lines = Vec::new();
    let honest = ClaimSpec::network().computed();
    let request = GrantRequest {
        scope: NETWORK_SCOPE,
        ..GrantRequest::default()
    };
    let set = grant(&honest, &request, &v1()).unwrap();
    assert_eq!(kinds(&set), ["SeedPrior"]);
    assert_eq!(set.entries()[0].basis(), GrantBasis::Gr1);
    assert!(
        set.entries()[0].guarantee().is_none(),
        "OPEN-CLM-70: the PredictiveGuaranteeRef slot is empty"
    );
    assert_eq!(set.policy_fingerprint(), super::super::V1_FINGERPRINT);
    lines.push(line(
        "grant/GR-1/honest",
        &format!("{honest:?}"),
        Some(&set),
        None,
        true,
    ));
    // Missing condition: provider below L2.
    let l1 = ClaimSpec {
        level: MaturityLevel::L1,
        ..ClaimSpec::network()
    }
    .computed();
    let set = grant(&l1, &request, &v1()).unwrap();
    assert!(set.is_empty());
    let refused = set
        .authorize(
            l1.id(),
            &UseRequest::SeedPrior,
            &EndpointRequirement::accepting(&UsePermission::KINDS),
        )
        .unwrap_err();
    assert_eq!(refused.code, RefusalCode::NoImplication);
    assert!(refused.reason.contains("L2"), "{}", refused.reason);
    lines.push(line(
        "grant/GR-1/provider-below-l2",
        &format!("{l1:?}"),
        Some(&set),
        Some(refused.code),
        true,
    ));
    crate::test_support::emit("bd450_04_gr1.jsonl", &lines);
}

#[test]
fn gr2_rank_grant_and_each_missing_condition() {
    let mut lines = Vec::new();
    let claim = ClaimSpec::network().computed();
    let registration = fixture::registration(QOI);
    let passing = fixture::rank_record(QOI, 24, 1, 0.0);
    let honest = GrantRequest {
        scope: NETWORK_SCOPE,
        family: Some(&registration),
        rank_record: Some(&passing),
        ..GrantRequest::default()
    };
    let set = grant(&claim, &honest, &v1()).unwrap();
    assert_eq!(kinds(&set), ["SeedPrior", "Rank"]);
    let rank = set.of_kind(UsePermission::Rank).next().unwrap();
    assert_eq!(rank.basis(), GrantBasis::Gr2);
    let OperationGrant::RankGrant(rank) = rank.grant() else {
        panic!("RankGrant")
    };
    assert_eq!((rank.family(), rank.separation()), (fixture::family(), 1.0));
    lines.push(line(
        "grant/GR-2/honest",
        &format!("{passing:?}"),
        Some(&set),
        None,
        true,
    ));
    let other_family = super::super::FamilyRegistration {
        family: crate::refs::FamilyRef::from_full_bytes([0x77; 32]),
        ..fixture::registration(QOI)
    };
    let other_qoi = fixture::registration("glass_transition.sr1b-network");
    let failing = fixture::rank_record(QOI, 24, 5, 0.0);
    let too_few = fixture::rank_record(QOI, 19, 0, 0.0);
    let cases: Vec<(&str, GrantRequest<'_>)> = vec![
        (
            "no-record",
            GrantRequest {
                rank_record: None,
                ..honest
            },
        ),
        (
            "no-registration",
            GrantRequest {
                family: None,
                ..honest
            },
        ),
        (
            "family-mismatch",
            GrantRequest {
                family: Some(&other_family),
                ..honest
            },
        ),
        (
            "qoi-mismatch",
            GrantRequest {
                family: Some(&other_qoi),
                ..honest
            },
        ),
        (
            "contract-fails",
            GrantRequest {
                rank_record: Some(&failing),
                ..honest
            },
        ),
        (
            "too-few-pairs",
            GrantRequest {
                rank_record: Some(&too_few),
                ..honest
            },
        ),
    ];
    for (name, request) in cases {
        let set = grant(&claim, &request, &v1()).unwrap();
        assert!(!set.holds(UsePermission::Rank), "{name}");
        let refused = set
            .authorize(
                claim.id(),
                &UseRequest::Rank {
                    family: fixture::family(),
                    separation: 3.0,
                },
                &EndpointRequirement::accepting(&[UsePermission::Rank]),
            )
            .unwrap_err();
        assert_eq!(refused.code, RefusalCode::NoImplication, "{name}");
        lines.push(line(
            &format!("grant/GR-2/{name}"),
            name,
            Some(&set),
            Some(refused.code),
            true,
        ));
    }
    // A scope whose policy row has no Rank refuses PERMISSION-EXCEEDED even with a passing record (INV-CLM-71).
    let set = grant(
        &claim,
        &GrantRequest {
            scope: "sr2.cellular",
            ..honest
        },
        &v1(),
    )
    .unwrap();
    assert!(!set.holds(UsePermission::Rank));
    let refused = set
        .authorize(
            claim.id(),
            &UseRequest::Rank {
                family: fixture::family(),
                separation: 3.0,
            },
            &EndpointRequirement::accepting(&[UsePermission::Rank]),
        )
        .unwrap_err();
    assert_eq!(refused.code, RefusalCode::PermissionExceeded);
    assert!(
        refused.reason.contains("sr2-cellular-solid"),
        "{}",
        refused.reason
    );
    lines.push(line(
        "grant/GR-2/outside-policy-row",
        "sr2.cellular",
        Some(&set),
        Some(refused.code),
        true,
    ));
    crate::test_support::emit("bd450_04_gr2.jsonl", &lines);
}

#[test]
fn gr3_anchor_without_a_contrast_record_yields_no_contrast_grant_and_none_needs_a_rank_grant() {
    let mut lines = Vec::new();
    let f = contrast_fixture(24, 24);
    let honest = GrantRequest {
        scope: "sr2.cellular",
        anchor: Some(&f.anchor),
        contrast_record: Some(&f.record),
        contrast_contract: Some(&f.contract),
        ..GrantRequest::default()
    };
    // Honest: a passed contrast record gives a ContrastGrant with no RankGrant and no rank record at all.
    let set = grant(&f.claim, &honest, &v1()).unwrap();
    assert_eq!(kinds(&set), ["SeedPrior", "AnchoredDelta"]);
    assert!(!set.holds(UsePermission::Rank), "GR-3 needs no RankGrant");
    let at: BTreeMap<String, f64> = [("w".to_owned(), 0.25)].into();
    let use_ok = set.authorize(
        f.claim.id(),
        &UseRequest::AnchoredDelta {
            edit_class: EditClassId::ComponentFraction,
            anchor: f.anchor.anchor(),
            at: &at,
        },
        &EndpointRequirement::accepting(&[UsePermission::AnchoredDelta]),
    );
    assert_eq!(use_ok.unwrap().basis(), GrantBasis::Gr3);
    lines.push(line(
        "grant/GR-3/honest",
        &format!("{:?}", f.record),
        Some(&set),
        None,
        true,
    ));
    // The anchor alone, with no contrast record: no ContrastGrant.
    let set = grant(
        &f.claim,
        &GrantRequest {
            contrast_record: None,
            ..honest
        },
        &v1(),
    )
    .unwrap();
    assert!(!set.holds(UsePermission::AnchoredDelta));
    lines.push(line(
        "grant/GR-3/anchor-without-record",
        "no record",
        Some(&set),
        Some(RefusalCode::NoImplication),
        true,
    ));
    // Each missing condition.
    let run_anchor = MeasuredAnchor::of(
        &ClaimSpec::network().computed(),
        protocol(),
        fixture::family(),
    );
    let failing_ordinal = contrast_fixture(18, 24);
    let other_protocol = MeasuredAnchor::of(
        &f.anchor_claim,
        ProtocolRef::from_full_bytes([0x22; 32]),
        fixture::family(),
    );
    let cases: Vec<(&str, GrantRequest<'_>)> = vec![
        (
            "no-anchor",
            GrantRequest {
                anchor: None,
                ..honest
            },
        ),
        (
            "run-derived-anchor",
            GrantRequest {
                anchor: Some(&run_anchor),
                ..honest
            },
        ),
        (
            "other-protocol",
            GrantRequest {
                anchor: Some(&other_protocol),
                ..honest
            },
        ),
        (
            "no-contract",
            GrantRequest {
                contrast_contract: None,
                ..honest
            },
        ),
        (
            "ordinal-arm-fails",
            GrantRequest {
                contrast_record: Some(&failing_ordinal.record),
                ..honest
            },
        ),
    ];
    for (name, request) in cases {
        let set = grant(&f.claim, &request, &v1()).unwrap();
        assert!(!set.holds(UsePermission::AnchoredDelta), "{name}");
        lines.push(line(
            &format!("grant/GR-3/{name}"),
            name,
            Some(&set),
            Some(RefusalCode::NoImplication),
            true,
        ));
    }
    // The magnitude arm alone failing: deltas far off but every sign right.
    let mut far = contrast_fixture(24, 24);
    let pairs = far
        .record
        .pairs()
        .iter()
        .map(|p| ContrastPair {
            predicted_delta: p.predicted_delta,
            observed_delta: p.predicted_delta + 5.0,
        })
        .collect();
    far.record = ContrastRecord::new(
        ContrastLink {
            protocol: protocol(),
            rung: fixture::rung(),
            family: fixture::family(),
        },
        EditClassId::ComponentFraction,
        far.anchor.anchor(),
        ValidityDomain::unconstrained(),
        pairs,
    )
    .unwrap();
    let set = grant(
        &f.claim,
        &GrantRequest {
            contrast_record: Some(&far.record),
            ..honest
        },
        &v1(),
    )
    .unwrap();
    assert!(
        !set.holds(UsePermission::AnchoredDelta),
        "the magnitude arm is a validity condition"
    );
    let refused = set
        .authorize(
            f.claim.id(),
            &UseRequest::AnchoredDelta {
                edit_class: EditClassId::ComponentFraction,
                anchor: f.anchor.anchor(),
                at: &at,
            },
            &EndpointRequirement::accepting(&[UsePermission::AnchoredDelta]),
        )
        .unwrap_err();
    assert!(refused.reason.contains("magnitude"), "{}", refused.reason);
    lines.push(line(
        "grant/GR-3/magnitude-arm-fails",
        "far",
        Some(&set),
        Some(refused.code),
        true,
    ));
    crate::test_support::emit("bd450_04_gr3.jsonl", &lines);
}

#[test]
fn gr4_grants_nothing_at_m0_and_gr5_gr6_read_the_measurement() {
    let mut lines = Vec::new();
    // GR-4: no K-OBS or K-PROMO admission can be offered (the input type is uninhabited, D-005), so a definitional
    // claim in a scope whose row allows AbsoluteThreshold still gets no ThresholdGrant without K-VER, and a threshold
    // request refuses NO-IMPLICATION naming the deny-all.
    let molar = ClaimSpec {
        key: "molar_mass.butanediol",
        quantity: QuantityKind::Definitional,
        numerical: NumericalKind::Enclosure,
        value: 90.12,
        seed: 52,
        ..ClaimSpec::network()
    }
    .computed();
    let set = grant(
        &molar,
        &GrantRequest {
            scope: SR0_SCOPE,
            ..GrantRequest::default()
        },
        &v1(),
    )
    .unwrap();
    assert!(!set.holds(UsePermission::AbsoluteThreshold));
    let key = fixture::key("molar_mass.butanediol");
    let threshold = UseRequest::Threshold {
        endpoint: &key,
        threshold: 90.0,
        population: TargetFrameRef::from_full_bytes([0x13; 32]),
    };
    let refused = set
        .authorize(
            molar.id(),
            &threshold,
            &EndpointRequirement::accepting(&UsePermission::KINDS),
        )
        .unwrap_err();
    assert_eq!(refused.code, RefusalCode::NoImplication);
    assert!(
        refused.reason.contains("deny-all at M0"),
        "{}",
        refused.reason
    );
    lines.push(line(
        "grant/GR-4/nothing-at-m0",
        &format!("{molar:?}"),
        Some(&set),
        Some(refused.code),
        true,
    ));
    // With every GR-2 and GR-3 record present, a contrast claim still holds no ThresholdGrant: neither a rank nor a
    // contrast record implies one (and its row has no AbsoluteThreshold).
    let f = contrast_fixture(24, 24);
    let registration = fixture::registration(QOI);
    let record = fixture::rank_record(QOI, 24, 0, 0.0);
    let request = GrantRequest {
        scope: "sr2.cellular",
        family: Some(&registration),
        rank_record: Some(&record),
        anchor: Some(&f.anchor),
        contrast_record: Some(&f.record),
        contrast_contract: Some(&f.contract),
        ..GrantRequest::default()
    };
    let set = grant(&f.claim, &request, &v1()).unwrap();
    assert!(
        set.holds(UsePermission::AnchoredDelta) && !set.holds(UsePermission::AbsoluteThreshold)
    );
    lines.push(line(
        "grant/GR-4/no-threshold-from-records",
        "every record",
        Some(&set),
        None,
        true,
    ));
    // GR-5: measured with stated uncertainty → ContrastGrant for anchor use only.
    let stated = ClaimSpec::network().measured(Some(0.3));
    let set = grant(&stated, &GrantRequest::default(), &v1()).unwrap();
    assert_eq!(kinds(&set), ["AnchoredDelta"]);
    let anchor = anchor_ref(stated.id());
    let accept = EndpointRequirement::accepting(&UsePermission::KINDS);
    assert_eq!(
        set.authorize(stated.id(), &UseRequest::AnchorUse { anchor }, &accept)
            .unwrap()
            .basis(),
        GrantBasis::Gr5
    );
    let at = BTreeMap::new();
    let edit = UseRequest::AnchoredDelta {
        edit_class: EditClassId::ComponentFraction,
        anchor,
        at: &at,
    };
    assert_eq!(
        set.authorize(stated.id(), &edit, &accept).unwrap_err().code,
        RefusalCode::PermissionExceeded
    );
    assert_eq!(
        set.authorize(stated.id(), &UseRequest::SeedPrior, &accept)
            .unwrap()
            .basis(),
        GrantBasis::Ir1
    );
    lines.push(line(
        "grant/GR-5/stated",
        &format!("{stated:?}"),
        Some(&set),
        None,
        true,
    ));
    // GR-6: unstated uncertainty → PriorUse only.
    let unstated = ClaimSpec::network().measured(None);
    let set = grant(&unstated, &GrantRequest::default(), &v1()).unwrap();
    assert_eq!(kinds(&set), ["SeedPrior"]);
    assert_eq!(set.entries()[0].basis(), GrantBasis::Gr6);
    lines.push(line(
        "grant/GR-6/unstated",
        &format!("{unstated:?}"),
        Some(&set),
        None,
        true,
    ));
    crate::test_support::emit("bd450_04_gr4_gr6.jsonl", &lines);
}

#[test]
fn gr7_threshold_from_the_kver_fixture_and_each_missing_condition() {
    let mut lines = Vec::new();
    let molar = ClaimSpec {
        key: "molar_mass.butanediol",
        quantity: QuantityKind::Definitional,
        numerical: NumericalKind::Enclosure,
        value: 90.12,
        seed: 50,
        ..ClaimSpec::network()
    }
    .computed();
    let kver = fixture::kver(&molar, 90.114_86, 90.127_04, 1);
    let request = GrantRequest {
        scope: SR0_SCOPE,
        kver: Some(&kver),
        ..GrantRequest::default()
    };
    let set = grant(&molar, &request, &v1()).unwrap();
    assert_eq!(kinds(&set), ["SeedPrior", "AbsoluteThreshold"]);
    let entry = set
        .of_kind(UsePermission::AbsoluteThreshold)
        .next()
        .unwrap();
    assert_eq!(entry.basis(), GrantBasis::Gr7);
    let key = fixture::key("molar_mass.butanediol");
    let auth = set
        .authorize(
            molar.id(),
            &UseRequest::Threshold {
                endpoint: &key,
                threshold: 90.0,
                population: TargetFrameRef::from_full_bytes([0x13; 32]),
            },
            &EndpointRequirement::accepting(&[UsePermission::AbsoluteThreshold]),
        )
        .unwrap();
    assert_eq!(auth.decision().unwrap().side(), super::super::Side::Above);
    lines.push(line(
        "grant/GR-7/honest",
        &format!("{kver:?}"),
        Some(&set),
        None,
        true,
    ));
    // Missing conditions: another claim's admission; an empirical quantity; outside the policy row.
    let other = fixture::kver(&ClaimSpec::network().computed(), 1.0, 2.0, 1);
    let empirical = ClaimSpec {
        numerical: NumericalKind::Enclosure,
        seed: 51,
        ..ClaimSpec::network()
    }
    .computed();
    let empirical_kver = fixture::kver(&empirical, 411.0, 413.0, 1);
    for (name, claim, request) in [
        (
            "other-claim",
            &molar,
            GrantRequest {
                kver: Some(&other),
                ..request
            },
        ),
        (
            "empirical",
            &empirical,
            GrantRequest {
                kver: Some(&empirical_kver),
                ..request
            },
        ),
    ] {
        let set = grant(claim, &request, &v1()).unwrap();
        assert!(!set.holds(UsePermission::AbsoluteThreshold), "{name}");
        lines.push(line(
            &format!("grant/GR-7/{name}"),
            name,
            Some(&set),
            Some(RefusalCode::NoImplication),
            true,
        ));
    }
    let set = grant(
        &molar,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            ..request
        },
        &v1(),
    )
    .unwrap();
    assert!(
        !set.holds(UsePermission::AbsoluteThreshold),
        "sr1b.network's row has no AbsoluteThreshold"
    );
    let refused = set
        .authorize(
            molar.id(),
            &UseRequest::Threshold {
                endpoint: &key,
                threshold: 90.0,
                population: TargetFrameRef::from_full_bytes([0x13; 32]),
            },
            &EndpointRequirement::accepting(&[UsePermission::AbsoluteThreshold]),
        )
        .unwrap_err();
    assert_eq!(refused.code, RefusalCode::PermissionExceeded);
    lines.push(line(
        "grant/GR-7/outside-policy-row",
        "sr1b.network",
        Some(&set),
        Some(refused.code),
        true,
    ));
    crate::test_support::emit("bd450_04_gr7.jsonl", &lines);
}

/// FW-68.04: an endpoint narrowed to one population (`EndpointRequirement::with_population`, which nothing called
/// before) is decided there and refused for the same grant and request when narrowed elsewhere. Without this test
/// the endpoint's population was always `None`, so the narrowing clause in `authorize` never ran.
#[test]
fn fw_68_04_an_endpoint_narrowed_to_a_population_refuses_threshold_uses_outside_it() {
    let molar = ClaimSpec {
        key: "molar_mass.butanediol",
        quantity: QuantityKind::Definitional,
        numerical: NumericalKind::Enclosure,
        value: 90.12,
        seed: 50,
        ..ClaimSpec::network()
    }
    .computed();
    let kver = fixture::kver(&molar, 90.114_86, 90.127_04, 1);
    let request = GrantRequest {
        scope: SR0_SCOPE,
        kver: Some(&kver),
        ..GrantRequest::default()
    };
    let set = grant(&molar, &request, &v1()).unwrap();
    let key = fixture::key("molar_mass.butanediol");
    let granted = TargetFrameRef::from_full_bytes([0x13; 32]);
    let elsewhere = TargetFrameRef::from_full_bytes([0x14; 32]);
    let threshold = UseRequest::Threshold {
        endpoint: &key,
        threshold: 90.0,
        population: granted,
    };
    let accepting = || EndpointRequirement::accepting(&[UsePermission::AbsoluteThreshold]);

    let here = set
        .authorize(molar.id(), &threshold, &accepting().with_population(granted))
        .unwrap();
    assert_eq!(here.decision().unwrap().side(), super::super::Side::Above);

    let refused = set
        .authorize(molar.id(), &threshold, &accepting().with_population(elsewhere))
        .unwrap_err();
    assert_eq!(refused.code, RefusalCode::PermissionExceeded);

    // Control: the identical request with no narrowing is decided, so the refusal comes from the endpoint's
    // population alone. An authorizer that ignored that population would pass this line and fail the one above.
    assert!(set.authorize(molar.id(), &threshold, &accepting()).is_ok());
}

#[test]
fn gr0_no_useful_bound_out_of_domain_and_noclaim_each_refuse_with_no_grant() {
    let mut lines = Vec::new();
    let request = GrantRequest {
        scope: NETWORK_SCOPE,
        ..GrantRequest::default()
    };
    let cases = [
        (
            "no-useful-bound",
            ClaimSpec {
                form: ClaimForm::NoUsefulBound {
                    cause: RefusalCause::Upstream(NoUsefulBoundCause::DomainExit),
                },
                ..ClaimSpec::network()
            },
            RefusalCode::NoUsefulBound,
        ),
        (
            "out-of-domain",
            ClaimSpec {
                in_domain: false,
                ..ClaimSpec::network()
            },
            RefusalCode::OutOfRegime,
        ),
        (
            "noclaim",
            ClaimSpec {
                numerical: NumericalKind::NoClaim,
                ..ClaimSpec::network()
            },
            RefusalCode::UnstatedUncertainty,
        ),
    ];
    for (name, spec, code) in cases {
        let claim = spec.computed();
        let refused = grant(&claim, &request, &v1()).unwrap_err();
        assert_eq!(refused.code, code, "{name}");
        lines.push(line(
            &format!("grant/GR-0/{name}"),
            &format!("{claim:?}"),
            None,
            Some(code),
            true,
        ));
    }
    crate::test_support::emit("bd450_04_gr0.jsonl", &lines);
}

#[test]
fn no_implication_and_permission_exceeded_are_each_raised() {
    let mut lines = Vec::new();
    let claim = ClaimSpec::network().computed();
    let registration = fixture::registration(QOI);
    let record = fixture::rank_record(QOI, 24, 0, 0.0);
    let request = GrantRequest {
        scope: NETWORK_SCOPE,
        family: Some(&registration),
        rank_record: Some(&record),
        ..GrantRequest::default()
    };
    // A policy allowing every kind for the scope, so an unheld kind meets the implication rule's own refusal.
    let all_kinds = GrantContext::unpinned(fixture::ALL_KINDS_POLICY);
    let set = grant(&claim, &request, &all_kinds).unwrap();
    let all = EndpointRequirement::accepting(&UsePermission::KINDS);
    let rank = |separation| UseRequest::Rank {
        family: fixture::family(),
        separation,
    };
    // In scope.
    assert_eq!(
        set.authorize(claim.id(), &rank(2.0), &all).unwrap().basis(),
        GrantBasis::Gr2
    );
    // A kind no held grant supports: a RankGrant never implies a contrast.
    let at = BTreeMap::new();
    let contrast = UseRequest::AnchoredDelta {
        edit_class: EditClassId::ComponentFraction,
        anchor: crate::refs::AnchorRef::from_full_bytes([3; 32]),
        at: &at,
    };
    let refused = set.authorize(claim.id(), &contrast, &all).unwrap_err();
    assert_eq!(refused.code, RefusalCode::NoImplication);
    lines.push(line(
        "grant/use/no-implication",
        "rank only",
        Some(&set),
        Some(refused.code),
        true,
    ));
    // A held kind outside its scope: below the scored separation, another family, the endpoint's floor.
    for (name, request, endpoint) in [
        ("below-separation", rank(0.5), all.clone()),
        (
            "other-family",
            UseRequest::Rank {
                family: crate::refs::FamilyRef::from_full_bytes([0x66; 32]),
                separation: 3.0,
            },
            all.clone(),
        ),
        (
            "endpoint-floor",
            rank(2.0),
            all.clone().with_min_separation(2.5),
        ),
        (
            "endpoint-excludes-kind",
            rank(2.0),
            EndpointRequirement::accepting(&[UsePermission::SeedPrior]),
        ),
    ] {
        let refused = set.authorize(claim.id(), &request, &endpoint).unwrap_err();
        assert_eq!(refused.code, RefusalCode::PermissionExceeded, "{name}");
        lines.push(line(
            &format!("grant/use/permission-exceeded/{name}"),
            name,
            Some(&set),
            Some(refused.code),
            true,
        ));
    }
    // A set offered for another claim.
    let other = ClaimSpec {
        seed: 9,
        ..ClaimSpec::network()
    }
    .computed();
    assert_eq!(
        set.authorize(other.id(), &rank(2.0), &all)
            .unwrap_err()
            .code,
        RefusalCode::PermissionExceeded
    );
    assert_eq!(
        other.clone().with_grants(set.clone()).unwrap_err().code,
        RefusalCode::PermissionExceeded
    );
    let attached = claim.clone().with_grants(set.clone()).unwrap();
    assert_eq!(attached.grants(), Some(&set));
    assert_eq!(
        attached.id(),
        claim.id(),
        "grants are not part of the claim's identity"
    );
    // A scope with no row, and a policy that did not load: every grant refuses PERMISSION-EXCEEDED.
    let refused = grant(
        &claim,
        &GrantRequest {
            scope: "sr9.unknown",
            ..request
        },
        &v1(),
    )
    .unwrap_err();
    assert_eq!(refused.code, RefusalCode::PermissionExceeded);
    lines.push(line(
        "grant/use/no-policy-row",
        "sr9.unknown",
        None,
        Some(refused.code),
        true,
    ));
    let missing = GrantContext::from_path(
        &std::env::temp_dir()
            .join("fchem-claim-no-policy")
            .join("p.toml"),
    );
    for spec in [
        ClaimSpec::network(),
        ClaimSpec {
            seed: 3,
            ..ClaimSpec::network()
        },
    ] {
        let refused = grant(&spec.computed(), &request, &missing).unwrap_err();
        assert_eq!(refused.code, RefusalCode::PermissionExceeded);
        assert!(
            refused.reason.contains("did not load"),
            "{}",
            refused.reason
        );
    }
    lines.push(line(
        "grant/use/policy-missing",
        "missing",
        None,
        Some(RefusalCode::PermissionExceeded),
        true,
    ));
    crate::test_support::emit("bd450_04_uses.jsonl", &lines);
}

#[test]
fn every_entry_grant_builds_cites_a_gr_rule_and_arm_contracts_refuse_a_coin() {
    // Constructors reachable only through grant(): every entry of every set below is a GR rule's (the type-level
    // half is the compile_fail doctests in `permission/mod.rs`).
    let f = contrast_fixture(24, 24);
    let registration = fixture::registration(QOI);
    let record = fixture::rank_record(QOI, 24, 0, 0.0);
    let sets = [
        grant(
            &ClaimSpec::network().computed(),
            &GrantRequest {
                scope: NETWORK_SCOPE,
                family: Some(&registration),
                rank_record: Some(&record),
                ..GrantRequest::default()
            },
            &v1(),
        )
        .unwrap(),
        grant(
            &f.claim,
            &GrantRequest {
                scope: "sr2.cellular",
                anchor: Some(&f.anchor),
                contrast_record: Some(&f.record),
                contrast_contract: Some(&f.contract),
                ..GrantRequest::default()
            },
            &v1(),
        )
        .unwrap(),
        grant(&f.anchor_claim, &GrantRequest::default(), &v1()).unwrap(),
    ];
    for set in &sets {
        for entry in set.entries() {
            assert!(
                entry.basis().as_str().starts_with("GR-"),
                "{:?}",
                entry.basis()
            );
        }
    }
    for (p0, alpha, n) in [
        (0.5, 0.05, 20),
        (0.75, 0.2, 20),
        (0.75, 0.05, 19),
        (1.0, 0.05, 20),
        (f64::NAN, 0.05, 20),
    ] {
        assert_eq!(
            ArmContract::new(p0, alpha, n).unwrap_err().code,
            RefusalCode::PermissionExceeded
        );
    }
}
