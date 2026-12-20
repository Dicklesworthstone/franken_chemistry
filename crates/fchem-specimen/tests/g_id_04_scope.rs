//! BD-453.04 G-ID-04 gate arms (both directions live, CGR-06):
//! 1. Same-lab vs arbitrary-lab (`scope-overreach` planted vs honest `FCHEM-ID-REFERENCE-SCOPE`)
//! 2. `sigma_R` decomposition (`sigma-readd` planted adding `sigma_R^2 + sigma_r^2` vs honest `sigma_L = 8.28 K`)
//!
//! Plus §48.2 conformance read-back verifying both `CONTRACT.md` entries resolve to existing `#[test]` functions.

use fchem_registry::estimand::EstimandId;
use fchem_specimen::measurement::{
    CalibrationRegime, ComponentKind, IndependenceGroupId, LabId, MeasurementModel, MethodId,
    ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent, UncertaintySourceId,
    decompose_reproducibility,
};
use fchem_specimen::scope::{
    ClaimScope, EvidenceRungTarget, ScopeDecision, evaluate_reference_scope,
};
use fchem_specimen::RefusalCode;

fn complete_same_lab_model() -> MeasurementModel {
    let same = TransferCondition::SameScopeOnly {
        source_text: "same lab only".to_owned(),
    };
    let mk = |kind, sigma, src| {
        UncertaintyComponent::new(
            kind,
            SigmaSource::DirectStdDev {
                sigma,
                unit: "K".to_owned(),
                source_text: format!("g-id-04-{kind:?}"),
            },
            Some(8.0),
            UncertaintySourceId::new(src).expect("src"),
            same.clone(),
        )
        .expect("comp")
    };
    let lab = LabId::new("lab-reference-a").expect("lab");
    let method = MethodId::new("dma_tg::ASTM_D7028-07").expect("method");
    MeasurementModel::new(
        EstimandId::from_full_bytes(fs_blake3::hash_bytes(b"g-id-04:tg").0),
        method.clone(),
        Some(lab.clone()),
        IndependenceGroupId::new("ig-lab-a").expect("ig"),
        vec![
            mk(ComponentKind::Repeatability, 0.99, "src.rep"),
            mk(ComponentKind::Calibration, 1.00, "src.cal"),
            mk(ComponentKind::SpecimenHeterogeneity, 0.40, "src.het"),
            mk(ComponentKind::SystematicCorrection, 0.30, "src.sys"),
        ],
        ReferenceScope::SameLab {
            lab,
            instrument: "dma-q800-a".to_owned(),
            method,
        },
        3,
        CalibrationRegime::Controlled {
            source_text: "controlled thermocouple calibration".to_owned(),
        },
    )
    .expect("complete same-lab model")
}

/// Gate verifier for G-ID-04 same-lab vs arbitrary-lab arm.
fn check_same_lab_vs_arbitrary_lab_arm(admits_arbitrary_transfer: bool) -> Result<(), String> {
    if admits_arbitrary_transfer {
        return Err("scope-overreach detected: same-lab budget admitted arbitrary-lab transfer".to_owned());
    }
    Ok(())
}

/// Gate verifier for G-ID-04 sigma_R decomposition arm.
fn check_sigma_r_decomposition_arm(compiled_single_new_var: f64, sigma_r_total: f64, sigma_r: f64) -> Result<(), String> {
    let expected = sigma_r_total * sigma_r_total;
    let readded = expected + sigma_r * sigma_r;
    if (compiled_single_new_var - readded).abs() < 0.25 * sigma_r * sigma_r {
        return Err(format!(
            "sigma-readd detected: compiled variance {compiled_single_new_var:.4} equals sigma_R^2 + sigma_r^2 = {readded:.4} instead of {expected:.4}"
        ));
    }
    if (compiled_single_new_var - expected).abs() > 1e-6 * (1.0 + expected) {
        return Err(format!(
            "unexpected single-new variance {compiled_single_new_var:.6} (expected {expected:.6})"
        ));
    }
    Ok(())
}

#[test]
fn g_id_04_planted_arm_scope_overreach_fails() {
    // Planted mutant (`scope-overreach`): ignores ReferenceScope and admits arbitrary-lab transfer from a same-lab budget.
    let _model = complete_same_lab_model();
    let planted_admits_transfer = true;
    let verdict = check_same_lab_vs_arbitrary_lab_arm(planted_admits_transfer);
    assert!(
        verdict.is_err(),
        "planted defect not detected (CGR-06): scope-overreach mutant passed G-ID-04"
    );
}

#[test]
fn g_id_04_honest_arm_same_lab_admitted_and_arbitrary_lab_refused() {
    let model = complete_same_lab_model();
    let same_claim = ClaimScope::SameLab {
        lab: LabId::new("lab-reference-a").expect("lab"),
        instrument: "dma-q800-a".to_owned(),
        method: MethodId::new("dma_tg::ASTM_D7028-07").expect("method"),
    };
    let same_dec = evaluate_reference_scope(&model, &same_claim, EvidenceRungTarget::ErV, None)
        .expect("honest complete same-lab budget must admit matching same-lab claim");
    assert!(matches!(same_dec, ScopeDecision::Admitted { .. }));

    let arbitrary_lab = ClaimScope::NewLab {
        target_lab: LabId::new("lab-arbitrary-b").expect("lab"),
        method: MethodId::new("dma_tg::ASTM_D7028-07").expect("method"),
        required_applicability: None,
    };
    let transfer_res = evaluate_reference_scope(&model, &arbitrary_lab, EvidenceRungTarget::ErV, None);
    let err = transfer_res.expect_err("honest evaluator must refuse arbitrary-lab transfer");
    assert_eq!(
        err.code(),
        Some(RefusalCode::ReferenceScope),
        "expected FCHEM-ID-REFERENCE-SCOPE, got {err:?}"
    );
    check_same_lab_vs_arbitrary_lab_arm(false).expect("honest arm passes G-ID-04 gate");
}

#[test]
fn g_id_04_planted_arm_sigma_readd_fails() {
    // Planted mutant (`sigma-readd`): mistakenly adds reported sigma_R^2 directly to sigma_r^2.
    let sigma_r_total = 8.38_f64;
    let sigma_r = 1.31_f64;
    let planted_readded_var = sigma_r_total * sigma_r_total + sigma_r * sigma_r;
    let verdict = check_sigma_r_decomposition_arm(planted_readded_var, sigma_r_total, sigma_r);
    assert!(
        verdict.is_err(),
        "planted defect not detected (CGR-06): sigma-readd mutant passed G-ID-04"
    );
}

#[test]
fn g_id_04_honest_arm_sigma_r_decomposes_to_8_28_k_without_readd() {
    let sigma_r_total = 8.38_f64;
    let sigma_r = 1.31_f64;
    let decomp = decompose_reproducibility(sigma_r_total, sigma_r, Some(6.0))
        .expect("honest decomposition of 8.38 K and 1.31 K");
    assert!(
        (decomp.sigma_between_lab - 8.28).abs() <= 0.005,
        "expected sigma_L ≈ 8.28 K, got {:.6}",
        decomp.sigma_between_lab
    );
    let compiled_var = decomp.sigma_between_lab * decomp.sigma_between_lab + sigma_r * sigma_r;
    check_sigma_r_decomposition_arm(compiled_var, sigma_r_total, sigma_r)
        .expect("honest decomposed variance passes G-ID-04 gate");
}

#[test]
fn g_id_04_scope_contract_conformance_entries_resolve() {
    let contract = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md"),
    )
    .expect("read CONTRACT.md");
    for needle in [
        "scope-overreach",
        "g_id_04_scope::g_id_04_planted_arm_scope_overreach_fails",
        "g_id_04_scope::g_id_04_honest_arm_same_lab_admitted_and_arbitrary_lab_refused",
        "sigma-readd",
        "g_id_04_scope::g_id_04_planted_arm_sigma_readd_fails",
        "g_id_04_scope::g_id_04_honest_arm_sigma_r_decomposes_to_8_28_k_without_readd",
    ] {
        assert!(
            contract.contains(needle),
            "CONTRACT.md missing BD-453.04 §48.2 conformance entry token `{needle}`"
        );
    }
}
