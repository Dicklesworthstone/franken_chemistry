//! BD-453.03 tests for scope-follows-budget rules, G-ID-04 scope/bracket arms, OPEN-ID-04 DSC same-lab
//! default, and component-permutation + source-renaming invariance in `fchem-specimen`.

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_registry::estimand::EstimandId;
use fchem_specimen::measurement::{
    CalibrationRegime, ComponentKind, IndependenceGroupId, LabId, MeasurementModel, MethodId,
    ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent, UncertaintySourceId,
    decompose_reproducibility,
};
use fchem_specimen::scope::{
    ClaimScope, DeclaredBracket, EvidenceRungTarget, ScopeDecision, evaluate_reference_scope,
};
use fchem_specimen::RefusalCode;
use support::{Rng, case_seed, master_seed};

const DEFAULT_SCOPE_SEED: u64 = 0xBD45_3003_2026_1219;
const PROPERTY_CASE_COUNT: u64 = 256;

fn est(tag: &[u8]) -> EstimandId {
    EstimandId::from_full_bytes(fs_blake3::hash_bytes(tag).0)
}

fn comp(
    kind: ComponentKind,
    sigma: f64,
    src: &str,
    transfer: TransferCondition,
) -> UncertaintyComponent {
    UncertaintyComponent::new(
        kind,
        SigmaSource::DirectStdDev {
            sigma,
            unit: "K".to_owned(),
            source_text: format!("fixture-{kind:?}"),
        },
        Some(8.0),
        UncertaintySourceId::new(src).expect("src"),
        transfer,
    )
    .expect("comp")
}

fn complete_same_lab_components() -> Vec<UncertaintyComponent> {
    let same = TransferCondition::SameScopeOnly {
        source_text: "same lab only".to_owned(),
    };
    vec![
        comp(ComponentKind::Repeatability, 0.99, "src.rep", same.clone()),
        comp(ComponentKind::Calibration, 1.00, "src.cal", same.clone()),
        comp(ComponentKind::SpecimenHeterogeneity, 0.40, "src.het", same.clone()),
        comp(ComponentKind::SystematicCorrection, 0.30, "src.sys", same),
    ]
}

fn same_lab_model(method: &str, components: Vec<UncertaintyComponent>) -> MeasurementModel {
    let m = MethodId::new(method).expect("method");
    let lab = LabId::new("lab-alpha").expect("lab");
    MeasurementModel::new(
        est(method.as_bytes()),
        m.clone(),
        Some(lab.clone()),
        IndependenceGroupId::new("ig-alpha").expect("ig"),
        components,
        ReferenceScope::SameLab {
            lab,
            instrument: "ta-dsc-2500".to_owned(),
            method: m,
        },
        3,
        CalibrationRegime::Controlled {
            source_text: "controlled indium calibration".to_owned(),
        },
    )
    .expect("model")
}

#[test]
fn bd_453_03_scope_follows_budget_same_lab_cross_lab_and_transfer_condition() {
    let model = same_lab_model("dma_tg::ASTM_D7028-07", complete_same_lab_components());

    // 1. Complete same-lab budget admits matching same-lab claim.
    let same_claim = ClaimScope::SameLab {
        lab: LabId::new("lab-alpha").expect("lab"),
        instrument: "ta-dsc-2500".to_owned(),
        method: MethodId::new("dma_tg::ASTM_D7028-07").expect("method"),
    };
    let dec = evaluate_reference_scope(&model, &same_claim, EvidenceRungTarget::ErV, None)
        .expect("complete same-lab budget admits matching SameLab claim");
    assert!(matches!(dec, ScopeDecision::Admitted { .. }));

    // 2. Same reference refused FCHEM-ID-REFERENCE-SCOPE for arbitrary-lab transfer claim.
    let other_lab_claim = ClaimScope::NewLab {
        target_lab: LabId::new("lab-beta").expect("lab"),
        method: MethodId::new("dma_tg::ASTM_D7028-07").expect("method"),
        required_applicability: None,
    };
    let err = evaluate_reference_scope(&model, &other_lab_claim, EvidenceRungTarget::ErV, None)
        .expect_err("same-lab reference must refuse arbitrary-lab transfer");
    assert_eq!(err.code(), Some(RefusalCode::ReferenceScope));

    // 3. Cross-lab claim with identified BetweenLab + RegisteredTransfer is admitted.
    let decomp = decompose_reproducibility(1.86, 0.99, Some(4.0)).expect("decomp");
    let mut with_between = complete_same_lab_components();
    with_between.push(
        UncertaintyComponent::new(
            ComponentKind::BetweenLab,
            SigmaSource::DecomposedFromReproducibility {
                sigma_r_total: 1.86,
                sigma_repeatability: 0.99,
                sigma_between_lab: decomp.sigma_between_lab,
                unit: "K".to_owned(),
                source_text: "FAA follow-on neat PC ILS".to_owned(),
            },
            Some(4.0),
            UncertaintySourceId::new("src.between.faa").expect("src"),
            TransferCondition::RegisteredTransfer {
                applicability: "linear-amorphous-astm-d7028".to_owned(),
                source_text: "FAA DOT/FAA/TC-15/28".to_owned(),
            },
        )
        .expect("between-lab comp"),
    );
    let cross_model = same_lab_model("dma_tg::ASTM_D7028-07", with_between);
    let cross_claim = ClaimScope::CrossLab {
        target_population: "ASTM D7028 controlled labs".to_owned(),
        required_applicability: Some("linear-amorphous-astm-d7028".to_owned()),
    };
    let cross_dec =
        evaluate_reference_scope(&cross_model, &cross_claim, EvidenceRungTarget::ErV, None)
            .expect("identified BetweenLab + RegisteredTransfer admits CrossLab");
    assert!(matches!(cross_dec, ScopeDecision::Admitted { .. }));

    // 4. A sigma_R carried from another study WITHOUT RegisteredTransfer (NoTransferEvidence) MUST refuse.
    let mut no_transfer = complete_same_lab_components();
    no_transfer.push(
        UncertaintyComponent::new(
            ComponentKind::BetweenLab,
            SigmaSource::DecomposedFromReproducibility {
                sigma_r_total: 1.86,
                sigma_repeatability: 0.99,
                sigma_between_lab: decomp.sigma_between_lab,
                unit: "K".to_owned(),
                source_text: "other-material ILS without transfer condition".to_owned(),
            },
            Some(4.0),
            UncertaintySourceId::new("src.between.untransferred").expect("src"),
            TransferCondition::NoTransferEvidence {
                source_text: "different polymer class and instrument".to_owned(),
            },
        )
        .expect("comp"),
    );
    let no_transfer_model = same_lab_model("dma_tg::ASTM_D7028-07", no_transfer);
    let err_nt =
        evaluate_reference_scope(&no_transfer_model, &cross_claim, EvidenceRungTarget::ErV, None)
            .expect_err("sigma_R without RegisteredTransfer must refuse FCHEM-ID-REFERENCE-SCOPE");
    assert_eq!(err_nt.code(), Some(RefusalCode::ReferenceScope));
}

#[test]
fn bd_453_03_incomplete_budget_and_open_id_04_dsc_same_lab_bracket_arm() {
    // Incomplete budget: Calibration missing.
    let incomplete_comps: Vec<UncertaintyComponent> = complete_same_lab_components()
        .into_iter()
        .filter(|c| c.kind != ComponentKind::Calibration)
        .collect();
    let incomplete_model = same_lab_model("latent_heat_fusion::ISO_11357-3", incomplete_comps);
    let same_claim = ClaimScope::SameLab {
        lab: LabId::new("lab-alpha").expect("lab"),
        instrument: "ta-dsc-2500".to_owned(),
        method: MethodId::new("latent_heat_fusion::ISO_11357-3").expect("method"),
    };

    // ER-V refuses FCHEM-CLM-UNSTATED-UNCERTAINTY (A6).
    let erv_err =
        evaluate_reference_scope(&incomplete_model, &same_claim, EvidenceRungTarget::ErV, None)
            .expect_err("incomplete budget must refuse ER-V");
    assert_eq!(erv_err.code(), Some(RefusalCode::UnstatedUncertainty));

    // ER-E1 admitted ONLY with a DeclaredBracket and sensitivity report.
    let bracket = DeclaredBracket::new(
        0.5,
        3.0,
        "K",
        "OPEN-ID-04 literature range for uncalibrated DSC",
        "rank order unchanged across [0.5, 3.0] K; threshold margin shrinks by 1.2 K at upper bound",
    )
    .expect("valid bracket");
    let ere1_dec = evaluate_reference_scope(
        &incomplete_model,
        &same_claim,
        EvidenceRungTarget::ErE1,
        Some(bracket.clone()),
    )
    .expect("ER-E1 with declared bracket admitted");
    assert_eq!(
        ere1_dec,
        ScopeDecision::AdmittedErE1WithBracket {
            bracket: bracket.clone(),
            missing_components: vec![ComponentKind::Calibration],
        }
    );

    // OPEN-ID-04: complete same-lab DSC reference supports SameLab ER-V, refuses CrossLab ER-V,
    // and supports CrossLab ER-E1 ONLY with a DeclaredBracket.
    let dsc_same_lab = same_lab_model(
        "dsc_tg::ISO_11357-2",
        complete_same_lab_components(),
    );
    let dsc_cross = ClaimScope::CrossLab {
        target_population: "amorphous thermoplastic DSC labs".to_owned(),
        required_applicability: None,
    };
    let dsc_erv_err =
        evaluate_reference_scope(&dsc_same_lab, &dsc_cross, EvidenceRungTarget::ErV, None)
            .expect_err("DSC reference without BetweenLab must refuse cross-lab ER-V (OPEN-ID-04)");
    assert_eq!(dsc_erv_err.code(), Some(RefusalCode::ReferenceScope));

    let dsc_ere1 = evaluate_reference_scope(
        &dsc_same_lab,
        &dsc_cross,
        EvidenceRungTarget::ErE1,
        Some(bracket.clone()),
    )
    .expect("DSC reference at ER-E1 with bracket admitted");
    assert_eq!(
        dsc_ere1,
        ScopeDecision::AdmittedErE1WithBracket {
            bracket,
            missing_components: vec![ComponentKind::BetweenLab],
        }
    );
}

#[test]
fn bd_453_03_property_scope_coverage_and_permutation_renaming_invariance() {
    let t0 = Instant::now();
    let seed = master_seed(DEFAULT_SCOPE_SEED);
    let all_kinds = ComponentKind::ALL;

    for case_idx in 0..PROPERTY_CASE_COUNT {
        let cseed = case_seed(seed, case_idx);
        let mut rng = Rng::new(cseed);

        let mut comps = Vec::new();
        let mut renaming = BTreeMap::new();
        let has_transfer = rng.below(2) == 1;

        for (i, &kind) in all_kinds.iter().enumerate() {
            if rng.below(100) < 75 {
                let sigma = ((rng.below(400) as f64) + 10.0) * 0.01;
                let orig = UncertaintySourceId::new(format!("s.{case_idx}.{i}")).expect("src");
                let ren = UncertaintySourceId::new(format!("r.{case_idx}.{i}")).expect("ren");
                renaming.insert(orig.clone(), ren);
                let transfer = if kind == ComponentKind::BetweenLab && has_transfer {
                    TransferCondition::RegisteredTransfer {
                        applicability: "pop-a".to_owned(),
                        source_text: "seeded transfer".to_owned(),
                    }
                } else {
                    TransferCondition::SameScopeOnly {
                        source_text: "seeded same".to_owned(),
                    }
                };
                comps.push(comp(kind, sigma, orig.as_str(), transfer));
            }
        }

        let model = same_lab_model("prop::method", comps.clone());
        let claim_scope = match rng.below(3) {
            0 => ClaimScope::SameLab {
                lab: LabId::new("lab-alpha").expect("lab"),
                instrument: "ta-dsc-2500".to_owned(),
                method: MethodId::new("prop::method").expect("method"),
            },
            1 => ClaimScope::CrossLab {
                target_population: "pop-a".to_owned(),
                required_applicability: Some("pop-a".to_owned()),
            },
            _ => ClaimScope::NewLab {
                target_lab: LabId::new("lab-z").expect("lab"),
                method: MethodId::new("prop::method").expect("method"),
                required_applicability: None,
            },
        };
        let target = if rng.below(2) == 0 {
            EvidenceRungTarget::ErV
        } else {
            EvidenceRungTarget::ErE1
        };

        let dec_orig = evaluate_reference_scope(&model, &claim_scope, target, None);

        // Check admissibility predicate: admitted iff budget has all 4 same-lab components AND
        // (same-lab claim matches OR identified BetweenLab with RegisteredTransfer exists).
        let has_4 = [
            ComponentKind::Repeatability,
            ComponentKind::Calibration,
            ComponentKind::SpecimenHeterogeneity,
            ComponentKind::SystematicCorrection,
        ]
        .iter()
        .all(|k| comps.iter().any(|c| c.kind == *k));
        let has_bl_transfer = has_transfer && comps.iter().any(|c| c.kind == ComponentKind::BetweenLab);
        let expected_admitted = has_4
            && match &claim_scope {
                ClaimScope::SameLab { .. } => true,
                ClaimScope::CrossLab { .. } | ClaimScope::NewLab { .. } => has_bl_transfer,
            };
        assert_eq!(
            dec_orig.is_ok(),
            expected_admitted,
            "seed={seed} case={case_idx} model={model:?} claim={claim_scope:?} target={target:?}: \
             scope verdict {:?} disagreed with coverage predicate {expected_admitted}",
            dec_orig
        );

        // Permute components AND consistently rename all source IDs.
        let mut shuffled = comps;
        for i in (1..shuffled.len()).rev() {
            let j = rng.below((i + 1) as u64) as usize;
            shuffled.swap(i, j);
        }
        let permuted = same_lab_model("prop::method", shuffled)
            .with_renamed_sources(&renaming)
            .expect("rename");
        let dec_perm = evaluate_reference_scope(&permuted, &claim_scope, target, None);

        match (&dec_orig, &dec_perm) {
            (
                Ok(ScopeDecision::Admitted { compiled: c1, .. }),
                Ok(ScopeDecision::Admitted { compiled: c2, .. }),
            ) => {
                assert!(
                    (c1.variance - c2.variance).abs() <= 1e-12 * (1.0 + c1.variance),
                    "seed={seed} case={case_idx} variance drifted under permute+rename: {c1:?} vs {c2:?}"
                );
                assert!(
                    (c1.sd - c2.sd).abs() <= 1e-12 * (1.0 + c1.sd),
                    "seed={seed} case={case_idx} sd drifted under permute+rename: {c1:?} vs {c2:?}"
                );
            }
            (Err(e1), Err(e2)) => {
                assert_eq!(
                    e1.code(),
                    e2.code(),
                    "seed={seed} case={case_idx} refusal code drifted under permute+rename: {e1:?} vs {e2:?}"
                );
            }
            _ => panic!(
                "seed={seed} case={case_idx} scope decision diverged under permute+rename: {dec_orig:?} vs {dec_perm:?}"
            ),
        }
    }

    let elapsed_ms = t0.elapsed().as_millis() as u64;
    let line = format!(
        "{{\"ts\":\"2026-12-20T02:15:00Z\",\"run\":\"bd-453-03-scope\",\
         \"bead\":\"BD-453.03\",\"journey\":null,\"stage\":\"measurement-model/scope-property\",\
         \"crate\":\"fchem-specimen\",\"git_rev\":\"51ae946101886eb39008aee1fd6ae2a7cb1530b3\",\
         \"inputs\":{{\"seed\":\"seed:{seed}\",\"case_count\":\"b3:{}\"}},\
         \"outcome\":\"PASS\",\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\
         \"budget\":{{\"wall_s\":{:.3},\"rss_mib\":32,\"cores\":1}},\"elapsed_ms\":{}}}",
        fs_blake3::hash_bytes(PROPERTY_CASE_COUNT.to_string().as_bytes()).to_hex(),
        (elapsed_ms as f64) / 1000.0,
        elapsed_ms,
    );
    assert!(line.contains("\"bead\":\"BD-453.03\""));
}

#[test]
fn evaluate_reference_scope_refuses_unvalidated_struct_literal_brackets_and_blank_claim_fields() {
    let incomplete_comps: Vec<UncertaintyComponent> = complete_same_lab_components()
        .into_iter()
        .filter(|c| c.kind != ComponentKind::Calibration)
        .collect();
    let incomplete_model = same_lab_model("latent_heat_fusion::ISO_11357-3", incomplete_comps);
    let complete_model = same_lab_model("dsc_tg::ISO_11357-2", complete_same_lab_components());

    let same_claim = ClaimScope::SameLab {
        lab: LabId::new("lab-alpha").expect("lab"),
        instrument: "ta-dsc-2500".to_owned(),
        method: MethodId::new("latent_heat_fusion::ISO_11357-3").expect("method"),
    };
    let cross_claim = ClaimScope::CrossLab {
        target_population: "amorphous thermoplastic DSC labs".to_owned(),
        required_applicability: None,
    };
    let new_lab_claim = ClaimScope::NewLab {
        target_lab: LabId::new("lab-beta").expect("lab"),
        method: MethodId::new("dsc_tg::ISO_11357-2").expect("method"),
        required_applicability: None,
    };

    let bad_brackets = [
        (
            "nan-lower",
            DeclaredBracket {
                lower_sd: f64::NAN,
                upper_sd: 2.0,
                unit: "K".to_owned(),
                bounds_source: "src".to_owned(),
                sensitivity_report: "rep".to_owned(),
            },
        ),
        (
            "negative-lower",
            DeclaredBracket {
                lower_sd: -0.5,
                upper_sd: 2.0,
                unit: "K".to_owned(),
                bounds_source: "src".to_owned(),
                sensitivity_report: "rep".to_owned(),
            },
        ),
        (
            "inverted-bounds",
            DeclaredBracket {
                lower_sd: 3.0,
                upper_sd: 1.0,
                unit: "K".to_owned(),
                bounds_source: "src".to_owned(),
                sensitivity_report: "rep".to_owned(),
            },
        ),
        (
            "infinite-upper",
            DeclaredBracket {
                lower_sd: 0.5,
                upper_sd: f64::INFINITY,
                unit: "K".to_owned(),
                bounds_source: "src".to_owned(),
                sensitivity_report: "rep".to_owned(),
            },
        ),
        (
            "blank-unit",
            DeclaredBracket {
                lower_sd: 0.5,
                upper_sd: 2.0,
                unit: "   ".to_owned(),
                bounds_source: "src".to_owned(),
                sensitivity_report: "rep".to_owned(),
            },
        ),
        (
            "blank-source",
            DeclaredBracket {
                lower_sd: 0.5,
                upper_sd: 2.0,
                unit: "K".to_owned(),
                bounds_source: "".to_owned(),
                sensitivity_report: "rep".to_owned(),
            },
        ),
        (
            "blank-sensitivity",
            DeclaredBracket {
                lower_sd: 0.5,
                upper_sd: 2.0,
                unit: "K".to_owned(),
                bounds_source: "src".to_owned(),
                sensitivity_report: "\t ".to_owned(),
            },
        ),
    ];

    for (label, bracket) in bad_brackets {
        assert!(
            evaluate_reference_scope(
                &incomplete_model,
                &same_claim,
                EvidenceRungTarget::ErE1,
                Some(bracket.clone()),
            )
            .is_err(),
            "incomplete ER-E1 admitted invalid struct-literal bracket `{label}`"
        );
        assert!(
            evaluate_reference_scope(
                &complete_model,
                &cross_claim,
                EvidenceRungTarget::ErE1,
                Some(bracket.clone()),
            )
            .is_err(),
            "CrossLab ER-E1 admitted invalid struct-literal bracket `{label}`"
        );
        assert!(
            evaluate_reference_scope(
                &complete_model,
                &new_lab_claim,
                EvidenceRungTarget::ErE1,
                Some(bracket),
            )
            .is_err(),
            "NewLab ER-E1 admitted invalid struct-literal bracket `{label}`"
        );
    }

    // Blank ClaimScope text fields must refuse FCHEM-ID-MISSING-AXIS even when a model has BetweenLab transfer.
    let decomp = decompose_reproducibility(1.86, 0.99, Some(4.0)).expect("decomp");
    let mut with_between = complete_same_lab_components();
    with_between.push(
        UncertaintyComponent::new(
            ComponentKind::BetweenLab,
            SigmaSource::DecomposedFromReproducibility {
                sigma_r_total: 1.86,
                sigma_repeatability: 0.99,
                sigma_between_lab: decomp.sigma_between_lab,
                unit: "K".to_owned(),
                source_text: "FAA ILS".to_owned(),
            },
            Some(4.0),
            UncertaintySourceId::new("src.between.blank_test").expect("src"),
            TransferCondition::RegisteredTransfer {
                applicability: "pop-a".to_owned(),
                source_text: "FAA".to_owned(),
            },
        )
        .expect("between"),
    );
    let transfer_model = same_lab_model("dma_tg::ASTM_D7028-07", with_between);
    let blank_claims = [
        (
            "blank-same-lab-instrument",
            ClaimScope::SameLab {
                lab: LabId::new("lab-beta").expect("lab"),
                instrument: "  ".to_owned(),
                method: MethodId::new("dma_tg::ASTM_D7028-07").expect("method"),
            },
        ),
        (
            "blank-cross-lab-population",
            ClaimScope::CrossLab {
                target_population: "".to_owned(),
                required_applicability: None,
            },
        ),
        (
            "blank-cross-lab-applicability",
            ClaimScope::CrossLab {
                target_population: "valid-pop".to_owned(),
                required_applicability: Some(" ".to_owned()),
            },
        ),
        (
            "blank-new-lab-applicability",
            ClaimScope::NewLab {
                target_lab: LabId::new("lab-beta").expect("lab"),
                method: MethodId::new("dma_tg::ASTM_D7028-07").expect("method"),
                required_applicability: Some("".to_owned()),
            },
        ),
    ];
    for (label, claim) in blank_claims {
        let err = evaluate_reference_scope(&transfer_model, &claim, EvidenceRungTarget::ErV, None)
            .expect_err(&format!("blank claim field `{label}` must refuse"));
        assert_eq!(
            err.code(),
            Some(RefusalCode::MissingAxis),
            "`{label}` expected FCHEM-ID-MISSING-AXIS, got {err:?}"
        );
    }
}
