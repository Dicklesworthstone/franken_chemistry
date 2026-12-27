//! Unit & seeded property tests for BD-459.01 (`EndpointValidation` type, canonical pipeline
//! digest, claim-digest binding, ADR-071) and BD-459.02 (GR-0 first + exact six-axis & endpoint-
//! node scope check in `grant()` and `compose_grants_with_endpoint`, PD-172, NL-70).
//!
//! Seeds (logged in `docs/delivery/BD-459/` §56.0 JSON-lines):
//! - `SEED_BD_459_01 = 0xBD45_9001_2026_1220`
//! - `SEED_BD_459_02 = 0xBD45_9002_2026_1220`

use super::compose::{GrantInput, GrantInputLink, GrantStep, compose_grants, compose_grants_with_endpoint};
use super::endpoint::{
    EndpointAdmissionCapability, EndpointId, EndpointInputState, EndpointQueryContext,
    EndpointThresholdSpec, EndpointValidation, FrozenPipelineSpec, LossSpec, PipelineComponent,
    PipelineComponentKind, PopulationScope, RiskContractDigest, ScopeMismatchAxis,
    check_endpoint_scope, parse_policy_fingerprint_b3,
};
use super::fixture::{ClaimSpec, NETWORK_SCOPE, key};
use super::grant::{GrantRequest, grant};
use super::guarantee::{GuaranteeScope, PredictiveGuarantee, SelectionQuery, grant_under_selection};
use super::policy::{GrantContext, V1_FINGERPRINT};
use super::selection::{
    ReplicationLevel, SelectedEstimand, SelectionEpisodeId, SelectionPolicy, SelectionPolicyKind,
};
use super::types::{ArmContract, GrantBasis, RiskTarget};
use super::UsePermission;
use crate::claim::{ChemClaim, ClaimId, EvidenceRung};
use crate::form::{ClaimForm, RefusalCause};
use crate::origin::IngestCapability;
use crate::refs::{CalibrationSplitRef, ObservationRef, ProtocolRef, ScoreRecordRef, TargetFrameRef};
use crate::refusal::RefusalCode;
use fs_evidence::{NoUsefulBoundCause, NumericalKind};

const SEED_BD_459_01: u64 = 0xBD45_9001_2026_1220;
const SEED_BD_459_02: u64 = 0xBD45_9002_2026_1220;

struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn bytes32(&mut self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for chunk in out.as_chunks_mut::<8>().0 {
            *chunk = self.next_u64().to_le_bytes();
        }
        out
    }
    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            items.swap(i, j);
        }
    }
}

fn sample_pipeline() -> FrozenPipelineSpec {
    FrozenPipelineSpec::new(vec![
        PipelineComponent::new(
            PipelineComponentKind::Provider,
            "sr1b-network",
            "1.0.0",
            [0x11; 32],
        )
        .unwrap(),
        PipelineComponent::new(
            PipelineComponentKind::Card,
            "fchem-pcm-card",
            "2.1.0",
            [0x22; 32],
        )
        .unwrap(),
        PipelineComponent::new(
            PipelineComponentKind::ParameterSet,
            "prony-params",
            "0.4.2",
            [0x33; 32],
        )
        .unwrap(),
        PipelineComponent::new(
            PipelineComponentKind::ModelVersion,
            "contact-cooling",
            "1.2.0",
            [0x44; 32],
        )
        .unwrap(),
    ])
    .unwrap()
}

fn sample_selection(tag: u8, pool_m: u64) -> SelectionPolicy {
    SelectionPolicy::new(
        SelectionPolicyKind::RandomFromFrame,
        SelectionEpisodeId::from_full_bytes([tag; 32]),
        "uniform-frame-v1",
        pool_m,
        SelectedEstimand::RandomSelectedItem,
        "none",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap()
}

fn sample_guarantee(frame: TargetFrameRef, policy: SelectionPolicy) -> PredictiveGuarantee {
    PredictiveGuarantee::register(
        frame,
        "iid-holdout-v1",
        "by-formulation-group",
        "|y_hat - y| <= 2.5 K",
        0.95,
        GuaranteeScope::Marginal,
        vec![policy],
        Vec::new(),
    )
    .unwrap()
}

struct FixtureBundle {
    pipeline: FrozenPipelineSpec,
    endpoint_claim: ChemClaim<f64>,
    component_claim: ChemClaim<f64>,
    endpoint_id: EndpointId,
    loss: LossSpec,
    population: PopulationScope,
    selection_policy: SelectionPolicy,
    protocol: ProtocolRef,
    risk_contract: RiskContractDigest,
    policy_fp: [u8; 32],
    validation: EndpointValidation,
}

fn make_bundle(seed_byte: u8) -> FixtureBundle {
    let pipeline = sample_pipeline();
    let endpoint_claim = ClaimSpec {
        seed: seed_byte,
        ..ClaimSpec::network()
    }
    .computed();
    let component_claim = ClaimSpec {
        seed: seed_byte.wrapping_add(1),
        ..ClaimSpec::network()
    }
    .computed();
    let frame = TargetFrameRef::from_full_bytes([seed_byte.wrapping_add(0x10); 32]);
    let endpoint_id = EndpointId::new("contact_cooling_delta_T_30s").unwrap();
    let loss = LossSpec::new("absolute-error", 2.5, "K").unwrap();
    let population = PopulationScope::new(
        frame,
        "pu-pcm-foam-295K-315K",
        vec!["open-cell".to_owned(), "pcm-30pct".to_owned()],
    )
    .unwrap();
    let selection_policy = sample_selection(seed_byte.wrapping_add(0x20), 20);
    let guarantee = sample_guarantee(frame, selection_policy.clone());
    let protocol = ProtocolRef::from_full_bytes([seed_byte.wrapping_add(0x30); 32]);
    let risk_contract = RiskContractDigest::from_bytes([seed_byte.wrapping_add(0x40); 32]);
    let policy_fp = parse_policy_fingerprint_b3(V1_FINGERPRINT).unwrap();
    let er_rung = EvidenceRung::E1 {
        blind_set: CalibrationSplitRef::from_full_bytes([seed_byte.wrapping_add(0x50); 32]),
        score: ScoreRecordRef::from_full_bytes([seed_byte.wrapping_add(0x60); 32]),
    };
    let arm = ArmContract::new(0.80, 0.05, 25).unwrap();
    let threshold_spec = EndpointThresholdSpec::new(
        key("contact_cooling_delta_t_30s"),
        Some(4.0),
        0.5,
        RiskTarget::Statistical(arm),
        (4.8, 6.2),
    )
    .unwrap();
    let cap = EndpointAdmissionCapability::for_crate_tests();
    let validation = cap.mint(
        pipeline.pipeline_digest(),
        endpoint_claim.id(),
        endpoint_id.clone(),
        loss.clone(),
        population.clone(),
        guarantee,
        protocol,
        risk_contract,
        policy_fp,
        er_rung,
        threshold_spec,
    );
    FixtureBundle {
        pipeline,
        endpoint_claim,
        component_claim,
        endpoint_id,
        loss,
        population,
        selection_policy,
        protocol,
        risk_contract,
        policy_fp,
        validation,
    }
}

#[test]
fn bd_459_01_tampering_any_field_after_admission_refuses_endpoint_scope() {
    let b = make_bundle(1);
    let bound_id = b.endpoint_claim.id();
    let ok_digest = b.validation.verify_binding(bound_id).expect("untampered receipt verifies");
    assert_eq!(ok_digest, b.validation.admission().claim_digest());

    // Transfer to another claim id fails with FCHEM-CLM-ENDPOINT-SCOPE.
    let other_claim = ClaimId::from_full_bytes([0xee; 32]);
    assert_eq!(
        b.validation.verify_binding(other_claim).unwrap_err().code,
        RefusalCode::EndpointScope
    );

    // Mutating EACH bound field after admission breaks claim-digest verification.
    let mut t1 = b.validation.clone();
    t1.tamper_pipeline_digest([0xaa; 32]);
    assert_eq!(t1.verify_binding(bound_id).unwrap_err().code, RefusalCode::EndpointScope);

    let mut t2 = b.validation.clone();
    t2.tamper_endpoint(EndpointId::new("other_endpoint").unwrap());
    assert_eq!(t2.verify_binding(bound_id).unwrap_err().code, RefusalCode::EndpointScope);

    let mut t3 = b.validation.clone();
    t3.tamper_loss(LossSpec::new("absolute-error", 5.0, "K").unwrap());
    assert_eq!(t3.verify_binding(bound_id).unwrap_err().code, RefusalCode::EndpointScope);

    let mut t4 = b.validation.clone();
    t4.tamper_population(
        PopulationScope::new(b.population.frame(), "broader-population", vec!["all".to_owned()])
            .unwrap(),
    );
    assert_eq!(t4.verify_binding(bound_id).unwrap_err().code, RefusalCode::EndpointScope);

    let mut t5 = b.validation.clone();
    let other_g = sample_guarantee(b.population.frame(), sample_selection(0x99, 50));
    t5.tamper_guarantee(other_g);
    assert_eq!(t5.verify_binding(bound_id).unwrap_err().code, RefusalCode::EndpointScope);

    let mut t6 = b.validation.clone();
    t6.tamper_protocol(ProtocolRef::from_full_bytes([0xbb; 32]));
    assert_eq!(t6.verify_binding(bound_id).unwrap_err().code, RefusalCode::EndpointScope);

    let mut t7 = b.validation.clone();
    t7.tamper_risk_contract(RiskContractDigest::from_bytes([0xcc; 32]));
    assert_eq!(t7.verify_binding(bound_id).unwrap_err().code, RefusalCode::EndpointScope);

    let mut t8 = b.validation.clone();
    t8.tamper_policy_fingerprint([0xdd; 32]);
    assert_eq!(t8.verify_binding(bound_id).unwrap_err().code, RefusalCode::EndpointScope);
}

#[test]
fn bd_459_01_pipeline_digest_sensitive_to_every_component_version() {
    let base = sample_pipeline();
    let base_digest = base.pipeline_digest();
    for idx in 0..base.components().len() {
        let mut comps = base.components().to_vec();
        let c = &comps[idx];
        comps[idx] = PipelineComponent::new(
            c.kind(),
            c.id(),
            format!("{}-bumped", c.version()),
            c.digest(),
        )
        .unwrap();
        let modified = FrozenPipelineSpec::new(comps).unwrap();
        assert_ne!(
            modified.pipeline_digest(),
            base_digest,
            "bumping component[{idx}] ({}) version MUST change pipeline_digest",
            base.components()[idx].id()
        );
    }
}

#[test]
fn bd_459_01_property_pipeline_digest_order_invariant_and_version_sensitive_256_cases() {
    let mut rng = SplitMix64::new(SEED_BD_459_01);
    let kinds = [
        PipelineComponentKind::Provider,
        PipelineComponentKind::Card,
        PipelineComponentKind::ParameterSet,
        PipelineComponentKind::ModelVersion,
    ];
    for case in 0..256u64 {
        let n = 2 + (rng.next_u64() as usize % 6);
        let mut comps = Vec::with_capacity(n);
        for i in 0..n {
            let kind = kinds[(rng.next_u64() as usize) % kinds.len()];
            let ver = format!("{}.{}.{}", rng.next_u64() % 5, rng.next_u64() % 10, rng.next_u64() % 20);
            comps.push(
                PipelineComponent::new(kind, format!("comp-{case}-{i}"), ver, rng.bytes32())
                    .unwrap(),
            );
        }
        let spec = FrozenPipelineSpec::new(comps.clone()).unwrap();
        let d_ref = spec.pipeline_digest();

        // Component listing permutation MUST give identical pipeline_digest.
        let mut shuffled = comps.clone();
        rng.shuffle(&mut shuffled);
        let d_shuf = FrozenPipelineSpec::new(shuffled).unwrap().pipeline_digest();
        assert_eq!(
            d_ref, d_shuf,
            "seed={SEED_BD_459_01} case={case}: component order changed pipeline_digest"
        );

        // Changing any component's version MUST change pipeline_digest.
        let pick = (rng.next_u64() as usize) % n;
        let mut bumped = comps;
        let orig = &bumped[pick];
        bumped[pick] = PipelineComponent::new(
            orig.kind(),
            orig.id(),
            format!("{}.patch", orig.version()),
            orig.digest(),
        )
        .unwrap();
        let d_bumped = FrozenPipelineSpec::new(bumped).unwrap().pipeline_digest();
        assert_ne!(
            d_ref, d_bumped,
            "seed={SEED_BD_459_01} case={case} idx={pick}: version bump did not change pipeline_digest"
        );
    }
}

#[test]
fn bd_459_02_unit_per_binding_field_mismatch_refuses_endpoint_scope() {
    let b = make_bundle(2);
    let ctx = GrantContext::v1();
    let base_query = EndpointQueryContext {
        pipeline_digest: b.pipeline.pipeline_digest(),
        endpoint: &b.endpoint_id,
        loss: &b.loss,
        population: &b.population,
        selection_policy: &b.selection_policy,
        protocol: b.protocol,
        risk_contract: b.risk_contract,
        is_endpoint_node: true,
        input_states: &[EndpointInputState::healthy()],
    };

    // Baseline exact match succeeds and grants GR-8 ThresholdGrant.
    let ok = grant(
        &b.endpoint_claim,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            endpoint_validation: Some(&b.validation),
            endpoint_query: Some(&base_query),
            ..GrantRequest::default()
        },
        &ctx,
    )
    .expect("exact match grants GR-8");
    assert!(ok.holds(UsePermission::AbsoluteThreshold));
    assert_eq!(ok.endpoint_rung(), Some(b.validation.endpoint_rung()));
    let gr8_entry = ok
        .of_kind(UsePermission::AbsoluteThreshold)
        .next()
        .expect("GR-8 threshold entry");
    assert_eq!(gr8_entry.basis(), GrantBasis::Gr8);
    assert_eq!(gr8_entry.guarantee(), Some(b.validation.guarantee().id()));

    // 1. Mutate pipeline_digest directly.
    let mut q_pipe = base_query;
    q_pipe.pipeline_digest = [0x99; 32];
    let r = grant(
        &b.endpoint_claim,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            endpoint_validation: Some(&b.validation),
            endpoint_query: Some(&q_pipe),
            ..GrantRequest::default()
        },
        &ctx,
    )
    .unwrap_err();
    assert_eq!(r.code, RefusalCode::EndpointScope);

    // 2. Bump one component version inside the pipeline.
    let mut bumped_comps = b.pipeline.components().to_vec();
    bumped_comps[1] = PipelineComponent::new(
        bumped_comps[1].kind(),
        bumped_comps[1].id(),
        "2.1.1",
        bumped_comps[1].digest(),
    )
    .unwrap();
    let mut q_ver = base_query;
    q_ver.pipeline_digest = FrozenPipelineSpec::new(bumped_comps).unwrap().pipeline_digest();
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&q_ver),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::EndpointScope
    );

    // 3. Different endpoint.
    let other_ep = EndpointId::new("peak_heat_flux_60s").unwrap();
    let mut q_ep = base_query;
    q_ep.endpoint = &other_ep;
    assert_eq!(
        check_endpoint_scope(&b.validation, b.endpoint_claim.id(), b.policy_fp, &q_ep)
            .unwrap_err()
            .axis,
        ScopeMismatchAxis::Endpoint
    );
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&q_ep),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::EndpointScope
    );

    // 4. Different loss.
    let other_loss = LossSpec::new("absolute-error", 3.0, "K").unwrap();
    let mut q_loss = base_query;
    q_loss.loss = &other_loss;
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&q_loss),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::EndpointScope
    );

    // 5. Broader population.
    let broader_pop = PopulationScope::new(
        b.population.frame(),
        "pu-pcm-foam-295K-315K",
        vec![
            "open-cell".to_owned(),
            "pcm-30pct".to_owned(),
            "closed-cell".to_owned(),
        ],
    )
    .unwrap();
    let mut q_pop = base_query;
    q_pop.population = &broader_pop;
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&q_pop),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::EndpointScope
    );

    // 6. Uncovered selection_policy -> FCHEM-CLM-ENDPOINT-SCOPE AND carries FCHEM-CLM-SELECTION-NOT-COVERED.
    let opt_sel = SelectionPolicy::new(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-k-bayesopt".to_owned(),
        },
        SelectionEpisodeId::from_full_bytes([0x77; 32]),
        "opt-frame",
        10_000,
        SelectedEstimand::TopRankedItem,
        "posterior-mean",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap();
    let mut q_sel = base_query;
    q_sel.selection_policy = &opt_sel;
    let mis = check_endpoint_scope(&b.validation, b.endpoint_claim.id(), b.policy_fp, &q_sel)
        .unwrap_err();
    assert_eq!(mis.axis, ScopeMismatchAxis::SelectionPolicy);
    assert_eq!(mis.refusal.code, RefusalCode::EndpointScope);
    assert_eq!(mis.companion_code, Some(RefusalCode::SelectionNotCovered));
    let r_sel = grant(
        &b.endpoint_claim,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            endpoint_validation: Some(&b.validation),
            endpoint_query: Some(&q_sel),
            ..GrantRequest::default()
        },
        &ctx,
    )
    .unwrap_err();
    assert_eq!(r_sel.code, RefusalCode::EndpointScope);
    assert!(
        r_sel.reason.contains("FCHEM-CLM-SELECTION-NOT-COVERED"),
        "selection mismatch must cite FCHEM-CLM-SELECTION-NOT-COVERED: {}",
        r_sel.reason
    );

    // 7. Different protocol.
    let mut q_prot = base_query;
    q_prot.protocol = ProtocolRef::from_full_bytes([0xfa; 32]);
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&q_prot),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::EndpointScope
    );

    // 8. Different risk contract.
    let mut q_risk = base_query;
    q_risk.risk_contract = RiskContractDigest::from_bytes([0xfb; 32]);
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&q_risk),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::EndpointScope
    );

    // 9. Different policy_fingerprint (receipt minted under another policy fingerprint).
    let wrong_fp_val = EndpointAdmissionCapability::for_crate_tests().mint(
        b.pipeline.pipeline_digest(),
        b.endpoint_claim.id(),
        b.endpoint_id.clone(),
        b.loss.clone(),
        b.population.clone(),
        b.validation.guarantee().clone(),
        b.protocol,
        b.risk_contract,
        [0xde; 32],
        b.validation.endpoint_rung().clone(),
        b.validation.threshold_spec().clone(),
    );
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&wrong_fp_val),
                endpoint_query: Some(&base_query),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::EndpointScope
    );
}

#[test]
fn bd_459_02_unit_gr0_fires_before_endpoint_validation_by_exact_code() {
    let b = make_bundle(3);
    let ctx = GrantContext::v1();
    let healthy_query = EndpointQueryContext {
        pipeline_digest: b.pipeline.pipeline_digest(),
        endpoint: &b.endpoint_id,
        loss: &b.loss,
        population: &b.population,
        selection_policy: &b.selection_policy,
        protocol: b.protocol,
        risk_contract: b.risk_contract,
        is_endpoint_node: true,
        input_states: &[EndpointInputState::healthy()],
    };

    // (a) Out-of-domain claim -> FCHEM-RUNG-OUT-OF-DOMAIN (GR-0 before GR-8).
    let ood_claim = ClaimSpec {
        in_domain: false,
        ..ClaimSpec::network()
    }
    .computed();
    let ood_val = EndpointAdmissionCapability::for_crate_tests().mint(
        b.pipeline.pipeline_digest(),
        ood_claim.id(),
        b.endpoint_id.clone(),
        b.loss.clone(),
        b.population.clone(),
        b.validation.guarantee().clone(),
        b.protocol,
        b.risk_contract,
        b.policy_fp,
        b.validation.endpoint_rung().clone(),
        b.validation.threshold_spec().clone(),
    );
    assert_eq!(
        grant(
            &ood_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&ood_val),
                endpoint_query: Some(&healthy_query),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::OutOfDomain
    );

    // (a2) Out-of-domain load-bearing pipeline input -> FCHEM-RUNG-OUT-OF-DOMAIN.
    let ood_inp = [EndpointInputState {
        in_domain: false,
        ..EndpointInputState::healthy()
    }];
    let mut q_ood_inp = healthy_query;
    q_ood_inp.input_states = &ood_inp;
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&q_ood_inp),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::OutOfDomain
    );

    // (b) Unstated uncertainty on measured claim OR load-bearing input -> FCHEM-CLM-UNSTATED-UNCERTAINTY.
    let unstated_measured = IngestCapability::issue_for_crate_tests().measured_claim(
        crate::claim::ClaimParts {
            key: key("contact_cooling_delta_t_30s"),
            subject: *b.endpoint_claim.subject(),
            evidence: b.endpoint_claim.evidence().clone(),
            form: ClaimForm::Absolute,
            quantity: crate::claim::QuantityKind::Empirical,
            provider_level: crate::claim::MaturityLevel::L2,
        },
        ObservationRef::from_full_bytes([0x41; 32]),
        None,
    );
    let unst_val = EndpointAdmissionCapability::for_crate_tests().mint(
        b.pipeline.pipeline_digest(),
        unstated_measured.id(),
        b.endpoint_id.clone(),
        b.loss.clone(),
        b.population.clone(),
        b.validation.guarantee().clone(),
        b.protocol,
        b.risk_contract,
        b.policy_fp,
        b.validation.endpoint_rung().clone(),
        b.validation.threshold_spec().clone(),
    );
    assert_eq!(
        grant(
            &unstated_measured,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&unst_val),
                endpoint_query: Some(&healthy_query),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::UnstatedUncertainty
    );

    let unst_inp = [EndpointInputState {
        uncertainty_stated: false,
        ..EndpointInputState::healthy()
    }];
    let mut q_unst = healthy_query;
    q_unst.input_states = &unst_inp;
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&q_unst),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::UnstatedUncertainty
    );

    // (c) NoUsefulBound claim -> FCHEM-CLM-NO-USEFUL-BOUND.
    let nub_claim = ClaimSpec {
        form: ClaimForm::NoUsefulBound {
            cause: RefusalCause::Upstream(NoUsefulBoundCause::DomainExit),
        },
        ..ClaimSpec::network()
    }
    .computed();
    let nub_val = EndpointAdmissionCapability::for_crate_tests().mint(
        b.pipeline.pipeline_digest(),
        nub_claim.id(),
        b.endpoint_id.clone(),
        b.loss.clone(),
        b.population.clone(),
        b.validation.guarantee().clone(),
        b.protocol,
        b.risk_contract,
        b.policy_fp,
        b.validation.endpoint_rung().clone(),
        b.validation.threshold_spec().clone(),
    );
    assert_eq!(
        grant(
            &nub_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&nub_val),
                endpoint_query: Some(&healthy_query),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::NoUsefulBound
    );

    // (d) NoClaim load-bearing input -> GR-0 FCHEM-CLM-UNSTATED-UNCERTAINTY.
    let nc_claim = ClaimSpec {
        numerical: NumericalKind::NoClaim,
        ..ClaimSpec::network()
    }
    .computed();
    let nc_val = EndpointAdmissionCapability::for_crate_tests().mint(
        b.pipeline.pipeline_digest(),
        nc_claim.id(),
        b.endpoint_id.clone(),
        b.loss.clone(),
        b.population.clone(),
        b.validation.guarantee().clone(),
        b.protocol,
        b.risk_contract,
        b.policy_fp,
        b.validation.endpoint_rung().clone(),
        b.validation.threshold_spec().clone(),
    );
    assert_eq!(
        grant(
            &nc_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&nc_val),
                endpoint_query: Some(&healthy_query),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::UnstatedUncertainty
    );
    let nc_inp = [EndpointInputState {
        no_claim: true,
        ..EndpointInputState::healthy()
    }];
    let mut q_nc_inp = healthy_query;
    q_nc_inp.input_states = &nc_inp;
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&q_nc_inp),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::UnstatedUncertainty
    );
}

#[test]
fn bd_459_02_unit_component_node_refuses_and_no_receipt_falls_back_to_nl07() {
    let b = make_bundle(4);
    let ctx = GrantContext::v1();

    // 1. Queried node is a component (is_endpoint_node = false) with EVERY axis matching -> refuses.
    let comp_query = EndpointQueryContext {
        pipeline_digest: b.pipeline.pipeline_digest(),
        endpoint: &b.endpoint_id,
        loss: &b.loss,
        population: &b.population,
        selection_policy: &b.selection_policy,
        protocol: b.protocol,
        risk_contract: b.risk_contract,
        is_endpoint_node: false,
        input_states: &[EndpointInputState::healthy()],
    };
    assert_eq!(
        grant(
            &b.endpoint_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&comp_query),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::EndpointScope
    );

    // 2. Offering the endpoint receipt on a component ClaimId -> refuses even with is_endpoint_node = true.
    let ep_query = EndpointQueryContext {
        is_endpoint_node: true,
        ..comp_query
    };
    assert_eq!(
        grant(
            &b.component_claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&b.validation),
                endpoint_query: Some(&ep_query),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err()
        .code,
        RefusalCode::EndpointScope
    );

    // 3. Composition without receipt yields NL-07 intersection; with receipt yields GR-8 ONLY on
    // the composite while leaving the component GrantSet completely untouched (NL-70).
    let comp_grants = grant(
        &b.component_claim,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            ..GrantRequest::default()
        },
        &ctx,
    )
    .expect("component grant");
    let comp_snapshot = comp_grants.clone();
    let link = GrantInputLink {
        input: GrantInput::Granted(&comp_grants),
        load_bearing: true,
    };
    let step_no_receipt = GrantStep {
        composite: b.endpoint_claim.id(),
        map: None,
        crosses_scale: false,
        others_fixed_or_bounded: true,
        law_accepts: &UsePermission::KINDS,
        endpoint_validation: None,
    };
    let composed_default = compose_grants(&[link], &step_no_receipt).expect("NL-07 default");
    assert_eq!(composed_default.kinds(), vec![UsePermission::SeedPrior]);
    assert!(composed_default.endpoint_rung().is_none());

    let step_with_receipt = GrantStep {
        endpoint_validation: Some(&b.validation),
        ..step_no_receipt
    };
    let composed_ep =
        compose_grants_with_endpoint(&[link], &step_with_receipt, &ep_query).expect("GR-8 compose");
    assert!(composed_ep.holds(UsePermission::AbsoluteThreshold));
    assert_eq!(composed_ep.endpoint_rung(), Some(b.validation.endpoint_rung()));
    // Component grants are bit-for-bit unchanged (NL-70: zero back-propagation).
    assert_eq!(comp_grants, comp_snapshot);
    assert!(!comp_grants.holds(UsePermission::AbsoluteThreshold));
    assert!(comp_grants.endpoint_rung().is_none());
}

#[test]
fn bd_459_02_property_scope_reuse_pd172_and_gr0_survival_256_cases() {
    let mut rng = SplitMix64::new(SEED_BD_459_02);
    let ctx = GrantContext::v1();
    let cap = EndpointAdmissionCapability::for_crate_tests();
    let policy_fp = parse_policy_fingerprint_b3(V1_FINGERPRINT).unwrap();

    for case in 0..256u64 {
        let seed_b = (case & 0xff) as u8;
        let comps = vec![
            PipelineComponent::new(
                PipelineComponentKind::Provider,
                format!("prov-{case}"),
                format!("1.{}.0", case % 11),
                rng.bytes32(),
            )
            .unwrap(),
            PipelineComponent::new(
                PipelineComponentKind::Card,
                format!("card-{case}"),
                format!("2.{}.0", case % 7),
                rng.bytes32(),
            )
            .unwrap(),
        ];
        let pipe = FrozenPipelineSpec::new(comps.clone()).unwrap();
        let claim = ClaimSpec {
            seed: seed_b,
            value: 300.0 + (case as f64) * 0.1,
            ..ClaimSpec::network()
        }
        .computed();
        let frame = TargetFrameRef::from_full_bytes(rng.bytes32());
        let ep_id = EndpointId::new(format!("ep-{case}")).unwrap();
        let loss = LossSpec::new("absolute-error", 1.0 + (case % 5) as f64 * 0.5, "K").unwrap();
        let pop = PopulationScope::new(frame, format!("pop-{case}"), vec!["stratum-a".to_owned()])
            .unwrap();
        let sel = sample_selection(seed_b, 20 + (case % 40));
        let guar = sample_guarantee(frame, sel.clone());
        let prot = ProtocolRef::from_full_bytes(rng.bytes32());
        let risk = RiskContractDigest::from_bytes(rng.bytes32());
        let er_rung = EvidenceRung::E1 {
            blind_set: CalibrationSplitRef::from_full_bytes(rng.bytes32()),
            score: ScoreRecordRef::from_full_bytes(rng.bytes32()),
        };
        let arm = ArmContract::new(0.75, 0.05, 20).unwrap();
        let tspec = EndpointThresholdSpec::new(
            key("contact_cooling_delta_t_30s"),
            Some(3.0),
            0.25,
            RiskTarget::Statistical(arm),
            (3.5, 4.5),
        )
        .unwrap();
        let val = cap.mint(
            pipe.pipeline_digest(),
            claim.id(),
            ep_id.clone(),
            loss.clone(),
            pop.clone(),
            guar,
            prot,
            risk,
            policy_fp,
            er_rung,
            tspec,
        );

        let base_q = EndpointQueryContext {
            pipeline_digest: pipe.pipeline_digest(),
            endpoint: &ep_id,
            loss: &loss,
            population: &pop,
            selection_policy: &sel,
            protocol: prot,
            risk_contract: risk,
            is_endpoint_node: true,
            input_states: &[EndpointInputState::healthy()],
        };

        // Exact match MUST pass.
        let ok = grant(
            &claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&val),
                endpoint_query: Some(&base_q),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_or_else(|e| panic!("seed={SEED_BD_459_02} case={case}: honest match failed: {e}"));
        assert!(ok.holds(UsePermission::AbsoluteThreshold));

        // Scope-reuse mutation (PD-172): rotate across all 7 reuse defect kinds.
        let defect = case % 7;
        let other_ep = EndpointId::new(format!("ep-{case}-other")).unwrap();
        let other_pop = PopulationScope::new(
            frame,
            format!("pop-{case}"),
            vec!["stratum-a".to_owned(), "stratum-broader".to_owned()],
        )
        .unwrap();
        let other_sel = sample_selection(seed_b.wrapping_add(1), 1000);
        let mut bumped = comps;
        bumped[0] = PipelineComponent::new(
            bumped[0].kind(),
            bumped[0].id(),
            format!("1.{}.1", case % 11),
            bumped[0].digest(),
        )
        .unwrap();
        let mut mutated_q = base_q;
        match defect {
            0 => mutated_q.is_endpoint_node = false,
            1 => mutated_q.endpoint = &other_ep,
            2 => mutated_q.pipeline_digest = FrozenPipelineSpec::new(bumped).unwrap().pipeline_digest(),
            3 => mutated_q.population = &other_pop,
            4 => mutated_q.selection_policy = &other_sel,
            5 => mutated_q.protocol = ProtocolRef::from_full_bytes(rng.bytes32()),
            _ => mutated_q.risk_contract = RiskContractDigest::from_bytes(rng.bytes32()),
        }
        let err = grant(
            &claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&val),
                endpoint_query: Some(&mutated_q),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err();
        assert_eq!(
            err.code,
            RefusalCode::EndpointScope,
            "seed={SEED_BD_459_02} case={case} defect={defect}: expected FCHEM-CLM-ENDPOINT-SCOPE, got {err}"
        );
        if defect == 4 {
            assert!(
                err.reason.contains("FCHEM-CLM-SELECTION-NOT-COVERED"),
                "seed={SEED_BD_459_02} case={case}: missing FCHEM-CLM-SELECTION-NOT-COVERED"
            );
        }

        // GR-0 survival over the exact same seeded receipt: out-of-domain OR Unstated MUST fire GR-0.
        let gr0_inp = if case % 2 == 0 {
            [EndpointInputState {
                in_domain: false,
                ..EndpointInputState::healthy()
            }]
        } else {
            [EndpointInputState {
                uncertainty_stated: false,
                ..EndpointInputState::healthy()
            }]
        };
        let expected_gr0 = if case % 2 == 0 {
            RefusalCode::OutOfDomain
        } else {
            RefusalCode::UnstatedUncertainty
        };
        let gr0_q = EndpointQueryContext {
            input_states: &gr0_inp,
            ..base_q
        };
        let gr0_err = grant(
            &claim,
            &GrantRequest {
                scope: NETWORK_SCOPE,
                endpoint_validation: Some(&val),
                endpoint_query: Some(&gr0_q),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_err();
        assert_eq!(
            gr0_err.code, expected_gr0,
            "seed={SEED_BD_459_02} case={case}: GR-0 failed to survive matching receipt: {gr0_err}"
        );
    }
}

/// fc-bd-451-gpa.12: the selection check keeps an endpoint grant bound to the guarantee its receipt was admitted under,
/// keeps the endpoint's evidence rung, and refuses a query for another selection policy.
#[test]
fn bd_459_02_selection_check_keeps_the_endpoint_guarantee_and_rung() {
    let b = make_bundle(7);
    let ctx = GrantContext::v1();
    let scope = EndpointQueryContext {
        pipeline_digest: b.pipeline.pipeline_digest(),
        endpoint: &b.endpoint_id,
        loss: &b.loss,
        population: &b.population,
        selection_policy: &b.selection_policy,
        protocol: b.protocol,
        risk_contract: b.risk_contract,
        is_endpoint_node: true,
        input_states: &[EndpointInputState::healthy()],
    };
    let request = GrantRequest {
        scope: NETWORK_SCOPE,
        endpoint_validation: Some(&b.validation),
        endpoint_query: Some(&scope),
        ..GrantRequest::default()
    };
    // Another guarantee that lists the bound policy and one more.
    let other_policy = sample_selection(0x7e, 9_999);
    let offered = PredictiveGuarantee::register(
        b.population.frame(),
        "another-holdout",
        "by-lot",
        "|y_hat - y| <= 9 K",
        0.5,
        GuaranteeScope::Marginal,
        vec![b.selection_policy.clone(), other_policy.clone()],
        Vec::new(),
    )
    .unwrap();
    assert_ne!(offered.id(), b.validation.guarantee().id());
    let ask = |policy: SelectionPolicy| {
        grant_under_selection(
            &b.endpoint_claim,
            &request,
            &ctx,
            &offered,
            &SelectionQuery {
                policy,
                confirmation: None,
                selection_bound_id: None,
                allow_exploratory_label: false,
                marginal_score: None,
            },
        )
    };
    let held = ask(b.selection_policy.clone()).expect("the bound policy is covered");
    let entry = held
        .grants()
        .of_kind(UsePermission::AbsoluteThreshold)
        .next()
        .expect("GR-8 threshold entry");
    assert_eq!(entry.guarantee(), Some(b.validation.guarantee().id()));
    assert_eq!(
        held.grants().endpoint_rung(),
        Some(b.validation.endpoint_rung())
    );

    let err = ask(other_policy).expect_err("the receipt was checked for another policy");
    assert_eq!(err.code, RefusalCode::SelectionNotCovered);
}

/// fc-bd-451-gpa.12: text that is not 64 lowercase hex digits refuses. Before the fix, 64 bytes of non-ASCII text
/// panicked, and signs and capitals were accepted.
#[test]
fn bd_459_02_policy_fingerprint_text_is_exact() {
    assert!(parse_policy_fingerprint_b3(V1_FINGERPRINT).is_ok());
    let zeros = "0".repeat(62);
    for planted in [
        format!("b3:a{}b", "\u{e9}".repeat(31)),
        format!("b3:+f{zeros}"),
        format!("b3:AB{zeros}"),
        format!("b3:{zeros}"),
        format!("{zeros}00"),
    ] {
        let err = parse_policy_fingerprint_b3(&planted).unwrap_err();
        assert_eq!(
            err.code,
            RefusalCode::Codec(fchem_elements::RefusalCode::CompositionUnclosed),
            "{planted}"
        );
    }
}

#[test]
fn bd_459_01_digests_bind_all_fields_without_delimiter_or_option_collisions() {
    let b = make_bundle(9);
    let bound_id = b.endpoint_claim.id();
    let cap = EndpointAdmissionCapability::for_crate_tests();

    // 1. FrozenPipelineSpec::pipeline_digest must not collide on tab/newline boundaries.
    let p1 = FrozenPipelineSpec::new(vec![
        PipelineComponent::new(PipelineComponentKind::Provider, "a\tb", "c", [0x11; 32]).unwrap(),
    ])
    .unwrap();
    let p2 = FrozenPipelineSpec::new(vec![
        PipelineComponent::new(PipelineComponentKind::Provider, "a", "b\tc", [0x11; 32]).unwrap(),
    ])
    .unwrap();
    assert_ne!(
        p1.pipeline_digest(),
        p2.pipeline_digest(),
        "tab-injected component id/version must not collide in pipeline_digest"
    );

    // 2. PopulationScope strata `["a,b"]` must not collide with `["a", "b"]` in claim_digest.
    let pop_joined =
        PopulationScope::new(b.population.frame(), "pop", vec!["a,b".to_owned()]).unwrap();
    let pop_split = PopulationScope::new(
        b.population.frame(),
        "pop",
        vec!["a".to_owned(), "b".to_owned()],
    )
    .unwrap();
    let mut t_strata = cap.mint(
        b.pipeline.pipeline_digest(),
        bound_id,
        b.endpoint_id.clone(),
        b.loss.clone(),
        pop_joined,
        b.validation.guarantee().clone(),
        b.protocol,
        b.risk_contract,
        b.policy_fp,
        b.validation.endpoint_rung().clone(),
        b.validation.threshold_spec().clone(),
    );
    t_strata.tamper_population(pop_split);
    assert_eq!(
        t_strata.verify_binding(bound_id).unwrap_err().code,
        RefusalCode::EndpointScope,
        "tampering strata [\"a,b\"] -> [\"a\", \"b\"] must fail verify_binding"
    );

    // 3. threshold None vs Some(0.0) must not collide in claim_digest.
    let spec_none = EndpointThresholdSpec::new(
        key("contact_cooling_delta_t_30s"),
        None,
        0.5,
        RiskTarget::ModelFree,
        (4.8, 6.2),
    )
    .unwrap();
    let spec_zero = EndpointThresholdSpec::new(
        key("contact_cooling_delta_t_30s"),
        Some(0.0),
        0.5,
        RiskTarget::ModelFree,
        (4.8, 6.2),
    )
    .unwrap();
    let mut t_thresh = cap.mint(
        b.pipeline.pipeline_digest(),
        bound_id,
        b.endpoint_id.clone(),
        b.loss.clone(),
        b.population.clone(),
        b.validation.guarantee().clone(),
        b.protocol,
        b.risk_contract,
        b.policy_fp,
        b.validation.endpoint_rung().clone(),
        spec_none,
    );
    t_thresh.tamper_threshold_spec(spec_zero);
    assert_eq!(
        t_thresh.verify_binding(bound_id).unwrap_err().code,
        RefusalCode::EndpointScope,
        "tampering threshold None -> Some(0.0) must fail verify_binding"
    );

    // 4. threshold_spec.risk_target must be bound into claim_digest.
    let mut t_risk = b.validation.clone();
    let other_arm = ArmContract::new(0.90, 0.01, 30).unwrap();
    let other_tspec = EndpointThresholdSpec::new(
        b.validation.threshold_spec().endpoint_key().clone(),
        b.validation.threshold_spec().threshold(),
        b.validation.threshold_spec().margin(),
        RiskTarget::Statistical(other_arm),
        b.validation.threshold_spec().enclosure(),
    )
    .unwrap();
    t_risk.tamper_threshold_spec(other_tspec);
    assert_eq!(
        t_risk.verify_binding(bound_id).unwrap_err().code,
        RefusalCode::EndpointScope,
        "tampering threshold_spec.risk_target must fail verify_binding"
    );

    // 5. endpoint_rung inner references (blind_set/score) must be bound into claim_digest.
    let mut t_rung = b.validation.clone();
    t_rung.tamper_endpoint_rung(EvidenceRung::E1 {
        blind_set: CalibrationSplitRef::from_full_bytes([0xee; 32]),
        score: ScoreRecordRef::from_full_bytes([0xff; 32]),
    });
    assert_eq!(
        t_rung.verify_binding(bound_id).unwrap_err().code,
        RefusalCode::EndpointScope,
        "tampering endpoint_rung E1 blind_set/score must fail verify_binding"
    );
}
