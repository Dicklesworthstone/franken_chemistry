#![forbid(unsafe_code)]
//! FW-71.10: Submodular EIG mechanism selector tests (`GOAL-45`, `INV-CLM-12` / `EP-21`) verifying
//! exact brute-force match on small mechanism banks, uniform `(1 - 1/e)` vs non-uniform CELF
//! `0.5 * (1 - 1/e)` certificates, and typed `NoKnownIdentifyingAction` irreducible-ambiguity
//! refusal when all assays have identical likelihoods (FW-71.09).

use fchem_claim::evidence_bridge::oed_eig::{
    CandidateExperiment, EigSelectionVerdict, MechanismBank, OptimalityCertificate,
    SubmodularEigSelector,
};

#[test]
fn submodular_eig_matches_bruteforce_and_distinguishes_uniform_vs_nonuniform_certificates() {
    // 3 competing curing/stickiness mechanisms with uniform prior [1/3, 1/3, 1/3]:
    // - exp_a (cost 1): cleanly separates M1 from {M2, M3}
    // - exp_b (cost 1): cleanly separates M2 from {M1, M3}
    // - exp_c (cost 1): noisy weak assay
    let mechs = vec![
        "M1_phase_segregation".into(),
        "M2_plasticizer_bloom".into(),
        "M3_incomplete_cure".into(),
    ];
    let priors = vec![1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0];

    let exp_a = CandidateExperiment::new(
        "assay_ftir_surface",
        1.0,
        vec![vec![0.95, 0.05], vec![0.05, 0.95], vec![0.05, 0.95]],
    )
    .unwrap();
    let exp_b = CandidateExperiment::new(
        "assay_dsc_reheat",
        1.0,
        vec![vec![0.05, 0.95], vec![0.95, 0.05], vec![0.05, 0.95]],
    )
    .unwrap();
    let exp_c = CandidateExperiment::new(
        "assay_noisy_gloss",
        1.0,
        vec![vec![0.55, 0.45], vec![0.50, 0.50], vec![0.45, 0.55]],
    )
    .unwrap();

    let bank = MechanismBank::new(mechs.clone(), priors.clone(), vec![exp_a, exp_b, exp_c]).unwrap();

    // Brute-force best 2-experiment subset under budget = 2.0
    let mut best_bf = 0.0_f64;
    for i in 0..3 {
        for j in (i + 1)..3 {
            best_bf = best_bf.max(bank.eig_nats(&[i, j]));
        }
    }

    let EigSelectionVerdict::Selected(plan) =
        SubmodularEigSelector::select(&bank, 2.0, 1e-4).unwrap()
    else {
        panic!("expected identifying experiment plan");
    };
    assert_eq!(plan.experiment_ids().len(), 2);
    assert!(plan.experiment_ids().contains(&"assay_ftir_surface".to_owned()));
    assert!(plan.experiment_ids().contains(&"assay_dsc_reheat".to_owned()));
    assert!(
        (plan.expected_information_gain_nats() - best_bf).abs() < 1e-12,
        "lazy greedy must match exact brute-force optimum on small bank"
    );
    assert!(matches!(
        plan.certificate(),
        OptimalityCertificate::NemhauserWolseyFisher { factor } if (factor - (1.0 - (-1.0_f64).exp())).abs() < 1e-9
    ));

    // Non-uniform cost test: cheap low-EIG assay (cost 1) vs expensive high-EIG decisive assay (cost 5)
    // Under budget = 5.0, CELF must compare cost-ratio greedy vs best feasible singleton AND emit
    // `LeskovecCelfHalf` (`0.5 * (1 - 1/e)`), NEVER falsely claiming `(1 - 1/e)`.
    let cheap = CandidateExperiment::new(
        "cheap_probe",
        1.0,
        vec![vec![0.70, 0.30], vec![0.50, 0.50], vec![0.50, 0.50]],
    )
    .unwrap();
    let decisive = CandidateExperiment::new(
        "decisive_nmr",
        5.0,
        vec![
            vec![0.98, 0.01, 0.01],
            vec![0.01, 0.98, 0.01],
            vec![0.01, 0.01, 0.98],
        ],
    )
    .unwrap();
    let nu_bank = MechanismBank::new(mechs, priors, vec![cheap, decisive]).unwrap();
    let EigSelectionVerdict::Selected(nu_plan) =
        SubmodularEigSelector::select(&nu_bank, 5.0, 1e-4).unwrap()
    else {
        panic!("expected decisive singleton plan");
    };
    assert_eq!(nu_plan.experiment_ids(), &["decisive_nmr"]);
    assert!(matches!(
        nu_plan.certificate(),
        OptimalityCertificate::LeskovecCelfHalf { factor } if (factor - 0.5 * (1.0 - (-1.0_f64).exp())).abs() < 1e-9
    ));
}

#[test]
fn planted_identical_likelihood_mechanisms_emit_irreducible_ambiguity_ep21() {
    // Planted EP-21: two mechanisms with identical likelihood distributions across every available assay
    let mechs = vec!["M_k1k2_a".into(), "M_k1k2_b".into()];
    let priors = vec![0.5, 0.5];
    let uninformative_1 = CandidateExperiment::new(
        "readout_product_only_1",
        1.0,
        vec![vec![0.7, 0.3], vec![0.7, 0.3]],
    )
    .unwrap();
    let uninformative_2 = CandidateExperiment::new(
        "readout_product_only_2",
        2.0,
        vec![vec![0.2, 0.5, 0.3], vec![0.2, 0.5, 0.3]],
    )
    .unwrap();
    let bank = MechanismBank::new(mechs.clone(), priors, vec![uninformative_1, uninformative_2])
        .unwrap();
    match SubmodularEigSelector::select(&bank, 5.0, 1e-4).unwrap() {
        EigSelectionVerdict::NoKnownIdentifyingAction(amb) => {
            assert_eq!(amb.confusion_set(), &mechs[..]);
            assert!(amb.max_single_eig_nats() < 1e-12);
            assert!(!amb.missing_intervention().is_empty());
        }
        EigSelectionVerdict::Selected(p) => {
            panic!("identical-likelihood mechanisms must refuse EP-21, not select {p:?}");
        }
    }
}
