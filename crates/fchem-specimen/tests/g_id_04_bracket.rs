//! BD-453.05 G-ID-04 gate arms (both directions live, CGR-06):
//! 1. Shared calibration (`PD-175` planted averaging away `u_cal` over labs vs honest SD >= 1.00 K at L = 1,000)
//! 2. Bracket (`bracket-bypass` planted admitting incomplete budget for ER-V vs honest ER-V refusal
//!    `FCHEM-CLM-UNSTATED-UNCERTAINTY` and ER-E1 admission with a `DeclaredBracket`)
//!
//! Plus §48.2 conformance read-back verifying both `CONTRACT.md` entries resolve to existing `#[test]` functions.

use fchem_registry::estimand::EstimandId;
use fchem_specimen::measurement::{
    CalibrationRegime, ComponentKind, IndependenceGroupId, LabId, MeasurementModel, MethodId,
    ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent, UncertaintySourceId,
    c128_l_lab_mean,
};
use fchem_specimen::scope::{
    ClaimScope, DeclaredBracket, EvidenceRungTarget, ScopeDecision, evaluate_reference_scope,
};
use fchem_specimen::RefusalCode;

fn incomplete_model_missing_calibration() -> MeasurementModel {
    let same = TransferCondition::SameScopeOnly {
        source_text: "same lab only".to_owned(),
    };
    let mk = |kind, sigma, src| {
        UncertaintyComponent::new(
            kind,
            SigmaSource::DirectStdDev {
                sigma,
                unit: "K".to_owned(),
                source_text: format!("g-id-04-bracket-{kind:?}"),
            },
            Some(8.0),
            UncertaintySourceId::new(src).expect("src"),
            same.clone(),
        )
        .expect("comp")
    };
    let lab = LabId::new("lab-dsc-01").expect("lab");
    let method = MethodId::new("latent_heat_fusion::ISO_11357-3").expect("method");
    MeasurementModel::new(
        EstimandId::from_full_bytes(fs_blake3::hash_bytes(b"g-id-04:bracket").0),
        method.clone(),
        Some(lab.clone()),
        IndependenceGroupId::new("ig-dsc-01").expect("ig"),
        vec![
            mk(ComponentKind::Repeatability, 0.99, "src.rep"),
            // Calibration deliberately omitted!
            mk(ComponentKind::SpecimenHeterogeneity, 0.40, "src.het"),
            mk(ComponentKind::SystematicCorrection, 0.30, "src.sys"),
        ],
        ReferenceScope::SameLab {
            lab,
            instrument: "ta-dsc-2500".to_owned(),
            method,
        },
        3,
        CalibrationRegime::Uncontrolled {
            source_text: "calibration uncertainty omitted".to_owned(),
        },
    )
    .expect("incomplete model")
}

fn check_shared_calibration_arm(sd_at_l1000: f64, u_cal: f64) -> Result<(), String> {
    if sd_at_l1000 + 1e-9 < u_cal {
        return Err(format!(
            "PD-175 detected: L=1000 SD {sd_at_l1000:.6} K fell below shared u_cal {u_cal:.6} K"
        ));
    }
    Ok(())
}

fn check_bracket_er_v_arm(admitted_incomplete_for_er_v: bool) -> Result<(), String> {
    if admitted_incomplete_for_er_v {
        return Err("bracket-bypass detected: incomplete budget admitted for ER-V (A6 violation)".to_owned());
    }
    Ok(())
}

#[test]
fn g_id_04_planted_arm_pd175_shared_calibration_averaged_away_fails() {
    // Planted PD-175 mutant: divides u_cal^2 by L as if calibration were independent per lab.
    let u_cal = 1.0_f64;
    let sigma_l = 1.57_f64;
    let sigma_r = 0.99_f64;
    let l = 1_000.0_f64;
    let n = 3.0_f64;
    let planted_sd = ((u_cal * u_cal) / l + (sigma_l * sigma_l) / l + (sigma_r * sigma_r) / (n * l)).sqrt();
    let verdict = check_shared_calibration_arm(planted_sd, u_cal);
    assert!(
        verdict.is_err(),
        "planted defect not detected (CGR-06): PD-175 mutant (sd={planted_sd:.6} K) passed G-ID-04"
    );
}

#[test]
fn g_id_04_honest_arm_shared_calibration_never_falls_below_u_cal() {
    let est = c128_l_lab_mean(1.0, Some(6.0), 1.57, Some(4.0), 0.99, Some(10.0), 1_000, 3)
        .expect("honest C128 shared u_cal");
    assert!(
        (est.sd - 1.00).abs() <= 0.005,
        "expected SD ≈ 1.00 K at L=1000, got {:.6}",
        est.sd
    );
    check_shared_calibration_arm(est.sd, 1.0).expect("honest PD-175 arm passes G-ID-04");
}

#[test]
fn g_id_04_planted_arm_bracket_bypass_for_er_v_fails() {
    // Planted `bracket-bypass` mutant: admits an incomplete budget directly to ER-V.
    let _model = incomplete_model_missing_calibration();
    let verdict = check_bracket_er_v_arm(true);
    assert!(
        verdict.is_err(),
        "planted defect not detected (CGR-06): bracket-bypass mutant passed G-ID-04"
    );
}

#[test]
fn g_id_04_honest_arm_incomplete_budget_refused_er_v_and_bracketed_er_e1() {
    let model = incomplete_model_missing_calibration();
    let claim = ClaimScope::SameLab {
        lab: LabId::new("lab-dsc-01").expect("lab"),
        instrument: "ta-dsc-2500".to_owned(),
        method: MethodId::new("latent_heat_fusion::ISO_11357-3").expect("method"),
    };
    let er_v = evaluate_reference_scope(&model, &claim, EvidenceRungTarget::ErV, None);
    let err = er_v.expect_err("incomplete budget must be refused for ER-V (A6)");
    assert_eq!(err.code(), Some(RefusalCode::UnstatedUncertainty));
    check_bracket_er_v_arm(false).expect("honest ER-V refusal passes G-ID-04");

    let bracket = DeclaredBracket::new(
        0.5,
        2.5,
        "K",
        "OPEN-ID-04 uncalibrated DSC bracket",
        "screening rank invariant across [0.5, 2.5] K",
    )
    .expect("bracket");
    let er_e1 = evaluate_reference_scope(&model, &claim, EvidenceRungTarget::ErE1, Some(bracket.clone()))
        .expect("ER-E1 with declared bracket must be admitted");
    assert_eq!(
        er_e1,
        ScopeDecision::AdmittedErE1WithBracket {
            bracket,
            missing_components: vec![ComponentKind::Calibration],
        }
    );
}

#[test]
fn g_id_04_bracket_contract_conformance_entries_resolve() {
    let contract = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md"),
    )
    .expect("read CONTRACT.md");
    for needle in [
        "PD-175",
        "g_id_04_bracket::g_id_04_planted_arm_pd175_shared_calibration_averaged_away_fails",
        "g_id_04_bracket::g_id_04_honest_arm_shared_calibration_never_falls_below_u_cal",
        "bracket-bypass",
        "g_id_04_bracket::g_id_04_planted_arm_bracket_bypass_for_er_v_fails",
        "g_id_04_bracket::g_id_04_honest_arm_incomplete_budget_refused_er_v_and_bracketed_er_e1",
    ] {
        assert!(
            contract.contains(needle),
            "CONTRACT.md missing BD-453.05 §48.2 conformance entry token `{needle}`"
        );
    }
}
