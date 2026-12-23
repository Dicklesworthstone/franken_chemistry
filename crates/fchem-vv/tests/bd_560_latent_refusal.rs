//! BD-560.05: At M1, `FittedParameter` and `LatentStateInference` targets offered as observations
//! refuse `FCHEM-GYM-SCORING-TARGET` (ED-10; no M1 path scores them until BD-456's §10.2
//! `ScoringTarget` lands in M2), anchor chains carrying a `LatentStateInference` step refuse
//! `FCHEM-CLM-MISSING-ANCHOR` (INV-CLM-13; G-CLM-04), and a 256-case seeded property confirms no
//! `FittedParameter` or `LatentStateInference` target ever yields a score at M1.

use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_specimen::{
    AnalyticalRecordId, AssumptionId, ProvenanceStep, StepInput, StepReceipt, TransformRole,
};
use fchem_vv::gauntlet::target_audit::{
    AuditNode, AuditNodeRole, CODE_MISSING_ANCHOR, CODE_SCORING_TARGET, CODE_SYNTHETIC_PROVENANCE, TargetAudit,
    TargetClass, TargetRoot, admit_anchor_chain, score_target,
};
use fchem_vv::harness::log::{LogLine, b3};
use fs_blake3::hash_bytes;
use std::time::Instant;

const SEED_BD_560_05: u64 = 0xBD56_0005_2026_1220;

struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % n
    }
}

fn id32(seed: u8, tag: u8) -> [u8; 32] {
    let mut b = [0u8; 32];
    b[0] = seed;
    b[1] = tag;
    b
}

fn minimal_nodes() -> Vec<AuditNode> {
    vec![
        AuditNode {
            id: "target".to_owned(),
            role: AuditNodeRole::TargetObservable {
                label: "prony-or-nu-e".to_owned(),
            },
        },
        AuditNode {
            id: "provider".to_owned(),
            role: AuditNodeRole::EvaluatedProvider {
                label: "sr1b-network".to_owned(),
            },
        },
    ]
}

fn make_target(id: &str, seed: u8, class: TargetClass, latent_step: bool) -> TargetAudit {
    let grp = DependenceGroupId::from_full_bytes(id32(seed, 9));
    let ev = PhysicalMeasurementEventId::from_full_bytes(id32(seed, 1));
    let (root, events) = match &class {
        TargetClass::SecondaryCompilation => (
            TargetRoot::SecondarySource {
                label: "handbook".to_owned(),
            },
            vec![],
        ),
        _ => (
            TargetRoot::Authenticated(ChainRoot::ReportedEvent {
                event: ev,
                occurrence: ExtractionOccurrenceId::from_full_bytes(id32(seed, 2)),
            }),
            vec![ev],
        ),
    };
    TargetAudit::new(
        id,
        class,
        root,
        Some(grp),
        events,
        latent_step,
        minimal_nodes(),
        vec![],
        None,
    )
    .unwrap()
}

#[test]
fn bd_560_05_unit_fitted_parameter_latent_target_and_anchor_chain_refusals() {
    let started = Instant::now();

    // 1. FittedParameter (e.g. Prony spectrum) offered as an observation refuses FCHEM-GYM-SCORING-TARGET.
    let prony = make_target("prony-spectrum-10mode", 1, TargetClass::FittedParameter, false);
    let err_p = score_target(&prony, None)
        .expect_err("FittedParameter offered as observation at M1 must refuse");
    assert_eq!(
        err_p.code,
        Some(CODE_SCORING_TARGET),
        "target={} class=FittedParameter expected {CODE_SCORING_TARGET}, got {err_p:?}",
        prony.target_id
    );

    // 2. LatentStateInference step (even on an IndirectUnderModel or IndependentEndpoint label)
    // offered as an observation at M1 refuses FCHEM-GYM-SCORING-TARGET.
    let latent_nu = make_target(
        "deconvolved-nu-e",
        2,
        TargetClass::IndirectUnderModel {
            equation: "E' = 3 nu_e R T".to_owned(),
            assumptions: vec!["deconvolved-latent".to_owned()],
        },
        true,
    );
    let err_l = score_target(&latent_nu, None)
        .expect_err("LatentStateInference target offered as observation at M1 must refuse");
    assert_eq!(
        err_l.code,
        Some(CODE_SCORING_TARGET),
        "target={} latent_step=true expected {CODE_SCORING_TARGET}, got {err_l:?}",
        latent_nu.target_id
    );

    // 3. Anchor chain carrying a TransformRole::LatentStateInference step refuses INV-CLM-13 regardless of origin.
    let acq = ProvenanceStep::new(
        TransformRole::Acquisition,
        vec![],
        None,
        StepReceipt::IngestReceipt(hash_bytes(b"bd560-acq-receipt")),
        vec![],
        hash_bytes(b"bd560-acq-out"),
    )
    .expect("Acquisition step");
    let latent_step = ProvenanceStep::new(
        TransformRole::LatentStateInference,
        vec![StepInput::AnalyticalRecord(AnalyticalRecordId::from_full_bytes(id32(10, 3)))],
        None,
        StepReceipt::RunReceipt(hash_bytes(b"bd560-latent-receipt")),
        vec![AssumptionId::from_full_bytes(id32(10, 5))],
        hash_bytes(b"bd560-latent-out"),
    )
    .expect("LatentStateInference step");

    assert!(admit_anchor_chain(std::slice::from_ref(&acq)).is_ok());
    let err_anchor = admit_anchor_chain(&[acq.clone(), latent_step])
        .expect_err("anchor chain with LatentStateInference step must refuse");
    assert_eq!(err_anchor.code, Some(CODE_MISSING_ANCHOR));

    // 4. A8 allows only the three observational roles: no steps, a fit or a forward prediction refuses as well.
    let err_empty = admit_anchor_chain(&[]).expect_err("an anchor chain without steps must refuse");
    assert_eq!(err_empty.code, Some(CODE_MISSING_ANCHOR));
    let step = |role, receipt| {
        ProvenanceStep::new(
            role,
            vec![StepInput::EarlierStep(acq.id)],
            None,
            receipt,
            vec![],
            hash_bytes(b"bd560-step-out"),
        )
        .expect("step")
    };
    let receipt = hash_bytes(b"bd560-step-receipt");
    let corrected = step(TransformRole::InstrumentCorrection, StepReceipt::ExtractionReceipt(receipt));
    assert!(admit_anchor_chain(&[acq.clone(), corrected]).is_ok());
    for (role, receipt) in [
        (TransformRole::ConstitutiveFit, StepReceipt::FitReceipt(receipt)),
        (TransformRole::ForwardPrediction, StepReceipt::RunReceipt(receipt)),
    ] {
        let err = admit_anchor_chain(&[acq.clone(), step(role, receipt)])
            .expect_err("a fit or a forward prediction is no anchor step");
        assert_eq!(err.code, Some(CODE_SYNTHETIC_PROVENANCE), "{role:?}");
    }

    let mut line = LogLine::check("BD-560.05", "m1-latent-refusal-unit", started);
    line.inputs
        .push(("prony".into(), b3(prony.encode().as_bytes())));
    line.refusal = err_p.code.map(str::to_owned);
    assert!(line.render().is_ok());
}

#[test]
fn bd_560_05_property_no_fitted_or_latent_target_ever_scores_at_m1_256_cases() {
    const CASES: usize = 256;
    let started = Instant::now();
    let mut rng = Rng(SEED_BD_560_05);

    for case in 0..CASES {
        let class = match rng.below(4) {
            0 => TargetClass::IndependentEndpoint,
            1 => TargetClass::IndirectUnderModel {
                equation: "eq".to_owned(),
                assumptions: vec!["assumption".to_owned()],
            },
            2 => TargetClass::FittedParameter,
            _ => TargetClass::SecondaryCompilation,
        };
        let latent = rng.below(2) == 1;
        let audit = make_target(
            &format!("mix-{case}"),
            (case as u8).wrapping_add(1),
            class.clone(),
            latent,
        );
        let res = score_target(&audit, None);
        if matches!(class, TargetClass::FittedParameter) || latent {
            let err = res.expect_err(&format!(
                "seed={SEED_BD_560_05:#x} case={case} target={} (class={:?}, latent={latent}) scored at M1!",
                audit.target_id, class
            ));
            assert_eq!(
                err.code,
                Some(CODE_SCORING_TARGET),
                "seed={SEED_BD_560_05:#x} case={case} wrong refusal code {err:?}"
            );
        } else if matches!(class, TargetClass::SecondaryCompilation) {
            assert!(
                res.is_err(),
                "seed={SEED_BD_560_05:#x} case={case} SecondaryCompilation must not score"
            );
        } else {
            assert!(
                res.is_ok(),
                "seed={SEED_BD_560_05:#x} case={case} honest target unexpectedly refused: {res:?}"
            );
        }
    }

    let mut line = LogLine::check("BD-560.05", "m1-latent-refusal-property-256", started);
    line.inputs
        .push(("seed".into(), format!("seed:{SEED_BD_560_05}")));
    line.refusal = Some(CODE_SCORING_TARGET.to_owned());
    assert!(line.render().is_ok());
}
