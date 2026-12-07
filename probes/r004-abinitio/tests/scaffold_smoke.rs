#![forbid(unsafe_code)]
//! `FW-54.01` scaffold smoke tests: exact 2019 SI vs CODATA 2022 self-consistency
//! and offline oracle fixture metadata validator (including planted ORCA & missing metadata negatives).

use r004_abinitio::oracle::{
    OracleConventionVector, OracleFixtureHeader, validate_oracle_header,
};
use r004_abinitio::units::{
    AMU_TO_KG, ANGSTROM_TO_BOHR, BOHR_TO_ANGSTROM, BOHR_TO_M, C_LIGHT, CAL_TH_TO_J, E_CHARGE,
    ELECTRON_MASS_KG, FINE_STRUCTURE_ALPHA, H_PLANCK, HARTREE_TO_CM_INV, HARTREE_TO_EV,
    HARTREE_TO_J, HARTREE_TO_K, HARTREE_TO_KCAL_MOL, HARTREE_TO_KJ_MOL, HBAR, KB, NA, R_GAS,
};
use r004_abinitio::{AngularConvention, EpistemicColor, PROVENANCE_TAG};

#[test]
fn si_2019_and_codata_2022_constants_are_self_consistent() {
    // Exact 2019 SI molar gas constant matches fs-thermochem to < 1e-15 relative.
    let r_rel = (R_GAS - NA * KB).abs() / R_GAS;
    assert!(r_rel < 1e-15, "R != NA * KB: rel={r_rel:e}");
    let r_fs_rel =
        (R_GAS - fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K).abs() / R_GAS;
    assert!(
        r_fs_rel < 1e-15,
        "R_GAS disagrees with fs-thermochem: rel={r_fs_rel:e}"
    );

    // Derived energy conversions consistent to < 1e-13 relative.
    let kj_rel = (HARTREE_TO_KJ_MOL - HARTREE_TO_J * NA / 1000.0).abs() / HARTREE_TO_KJ_MOL;
    assert!(kj_rel < 1e-13, "HARTREE_TO_KJ_MOL rel={kj_rel:e}");
    let kcal_rel =
        (HARTREE_TO_KCAL_MOL - HARTREE_TO_KJ_MOL / CAL_TH_TO_J).abs() / HARTREE_TO_KCAL_MOL;
    assert!(kcal_rel < 1e-13, "HARTREE_TO_KCAL_MOL rel={kcal_rel:e}");
    let ev_rel = (HARTREE_TO_EV - HARTREE_TO_J / E_CHARGE).abs() / HARTREE_TO_EV;
    assert!(ev_rel < 1e-13, "HARTREE_TO_EV rel={ev_rel:e}");
    let k_rel = (HARTREE_TO_K - HARTREE_TO_J / KB).abs() / HARTREE_TO_K;
    assert!(k_rel < 1e-13, "HARTREE_TO_K rel={k_rel:e}");
    let cm_rel = (HARTREE_TO_CM_INV - HARTREE_TO_J / (100.0 * H_PLANCK * C_LIGHT)).abs()
        / HARTREE_TO_CM_INV;
    assert!(cm_rel < 1e-13, "HARTREE_TO_CM_INV rel={cm_rel:e}");

    // Textbook sanity magnitudes
    assert!((HARTREE_TO_KJ_MOL - 2_625.499_639_479_826).abs() < 1e-6);
    assert!((HARTREE_TO_KCAL_MOL - 627.509_474_063_1).abs() < 1e-6);
    assert!((HARTREE_TO_EV - 27.211_386_245_981).abs() < 1e-6);
    assert!((BOHR_TO_ANGSTROM * 1e-10 - BOHR_TO_M).abs() < 1e-24);
    assert!((BOHR_TO_ANGSTROM * ANGSTROM_TO_BOHR - 1.0).abs() < 1e-15);

    // Independent CODATA 2022 physical cross-relations:
    //   a_0 = hbar / (alpha * m_e * c)
    //   E_h = alpha^2 * m_e * c^2
    let a0_from_alpha = HBAR / (FINE_STRUCTURE_ALPHA * ELECTRON_MASS_KG * C_LIGHT);
    assert!(
        (a0_from_alpha - BOHR_TO_M).abs() / BOHR_TO_M < 1e-9,
        "a0 CODATA relation drift: {a0_from_alpha:e} vs {BOHR_TO_M:e}"
    );
    let eh_from_alpha = FINE_STRUCTURE_ALPHA * FINE_STRUCTURE_ALPHA * ELECTRON_MASS_KG * C_LIGHT * C_LIGHT;
    assert!(
        (eh_from_alpha - HARTREE_TO_J).abs() / HARTREE_TO_J < 1e-9,
        "Eh CODATA relation drift: {eh_from_alpha:e} vs {HARTREE_TO_J:e}"
    );
    const { assert!(AMU_TO_KG > 1.6605e-27 && AMU_TO_KG < 1.6606e-27) };
    assert_eq!(PROVENANCE_TAG, "off-graph-probe:r004-abinitio");
    assert_eq!(EpistemicColor::Estimated, EpistemicColor::Estimated);
}

#[test]
fn oracle_validator_accepts_pyscf_psi4_and_rejects_orca_and_missing_meta() {
    let valid_b3 = format!("b3:{}", "a".repeat(64));
    let good_pyscf = OracleFixtureHeader {
        tool: "pyscf".to_owned(),
        tool_version: "2.7.0".to_owned(),
        basis: "sto-3g".to_owned(),
        method: "rhf".to_owned(),
        geometry_bohr: vec![
            ("H".to_owned(), [0.0, 0.0, 0.0]),
            ("H".to_owned(), [0.0, 0.0, 1.4]),
        ],
        convention_vector: Some(OracleConventionVector {
            cart_or_sph: AngularConvention::Cart,
            grid_level: None,
            scf_conv_tol_eh: 1e-12,
        }),
        input_blake3: valid_b3.clone(),
        epistemic_role: "offline_dev_oracle_only".to_owned(),
    };
    validate_oracle_header(&good_pyscf).expect("PySCF fixture must pass");

    let mut good_psi4 = good_pyscf.clone();
    good_psi4.tool = "psi4".to_owned();
    good_psi4.tool_version = "1.9.1".to_owned();
    good_psi4.convention_vector.as_mut().unwrap().cart_or_sph = AngularConvention::Sph;
    validate_oracle_header(&good_psi4).expect("Psi4 fixture must pass");

    // Planted negative 1: ORCA banned even as offline oracle -> FCHEM-RUNG-LICENCE
    for banned in ["orca", "ORCA", "xtb", "dftb+", "gaussian"] {
        let mut bad = good_pyscf.clone();
        bad.tool = banned.to_owned();
        let Err(err) = validate_oracle_header(&bad) else {
            panic!("banned tool '{banned}' must fail");
        };
        assert_eq!(err.code, "FCHEM-RUNG-LICENCE", "tool={banned}");
    }

    // Planted negative 2: missing convention_vector -> FCHEM-RUNG-ORACLE-META
    let mut no_conv = good_pyscf.clone();
    no_conv.convention_vector = None;
    let err = validate_oracle_header(&no_conv).expect_err("missing convention_vector must fail");
    assert_eq!(err.code, "FCHEM-RUNG-ORACLE-META");

    // Planted negative 3: malformed input_blake3 -> FCHEM-RUNG-ORACLE-META
    let mut bad_hash = good_pyscf;
    bad_hash.input_blake3 = "sha256:deadbeef".to_owned();
    let err = validate_oracle_header(&bad_hash).expect_err("non-b3 hash must fail");
    assert_eq!(err.code, "FCHEM-RUNG-ORACLE-META");
}

#[test]
fn fchem_and_frankensim_deps_link_cleanly() {
    let _ = fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K;
    let _ = fs_gas::chemistry::IsochoricKineticsMethod::Sdirk2;
    let _ = AngularConvention::parse("sph").expect("sph");
    let _ = AngularConvention::parse("cart").expect("cart");
    assert!(AngularConvention::parse("mixed").is_none());
}
