#![forbid(unsafe_code)]
//! FW-72.05 / FW-72.06: Tiny-TCB zero-solver TPD verifier tests in `fchem-admit`:
//! symmetric binary (stable, spinodal, metastable binodal), asymmetric polymer-solvent
//! (`N_p = 100, N_s = 1`), ternary mixture, and planted forged-witness rejection.

use fchem_admit::phase_tpd::{
    Composition, FloryHuggins, TpdWitnessVerdict, verify_tpd_instability,
};
use fchem_elements::{Rational, RationalInterval};

fn rat(s: &str) -> Rational {
    s.parse().expect("valid rational")
}

fn comp(vals: &[&str]) -> Composition {
    Composition::new(vals.iter().map(|s| rat(s)).collect()).expect("valid composition")
}

fn fh(segments: &[&str], chi: &[&str]) -> FloryHuggins {
    let segs: Vec<_> = segments.iter().map(|s| RationalInterval::point(rat(s))).collect();
    let chis: Vec<_> = chi.iter().map(|s| RationalInterval::point(rat(s))).collect();
    FloryHuggins::new(&segs, &chis).expect("valid Flory-Huggins model")
}

#[test]
fn symmetric_binary_metastable_binodal_spinodal_and_forged_witness_rejection() {
    // (a) Stable chi = 1.5 < chi_c = 2.0: forged witnesses across the simplex must be REJECTED.
    let stable_model = fh(&["1", "1"], &["3/2"]);
    let feed_half = comp(&["1/2", "1/2"]);
    for pct in [0_i128, 5, 18, 25, 49, 50, 51, 75, 82, 95, 100] {
        let x = Rational::new(pct, 100).unwrap();
        let trial = Composition::new(vec![x, Rational::ONE.checked_sub(x).unwrap()]).unwrap();
        match verify_tpd_instability(&stable_model, &feed_half, &trial).expect("verify") {
            TpdWitnessVerdict::NotProved { tpd } => assert!(tpd.hi() >= 0.0, "{pct}%: {tpd:?}"),
            TpdWitnessVerdict::CertifiedUnstable { tpd } => {
                panic!("forged witness at chi=1.5 pct={pct}% must be rejected, got {tpd:?}")
            }
        }
    }

    // (b) Spinodal chi = 2.5, phi = 0.5 -> CertifiedUnstable with tpd.hi < 0.
    let unstable_model = fh(&["1", "1"], &["5/2"]);
    match verify_tpd_instability(&unstable_model, &feed_half, &comp(&["8552/10000", "1448/10000"]))
        .expect("spinodal verify")
    {
        TpdWitnessVerdict::CertifiedUnstable { tpd } => assert!(tpd.hi() < 0.0, "{tpd:?}"),
        other => panic!("expected CertifiedUnstable at spinodal, got {other:?}"),
    }

    // (c) Metastable binodal point chi = 2.5, phi = 0.18 (locally convex: g''(0.18) > 0!) ->
    //     zero-solver TPD verifier certifies global instability at trial 0.8552!
    let meta_feed = comp(&["18/100", "82/100"]);
    match verify_tpd_instability(&unstable_model, &meta_feed, &comp(&["8552/10000", "1448/10000"]))
        .expect("metastable verify")
    {
        TpdWitnessVerdict::CertifiedUnstable { tpd } => {
            assert!(tpd.hi() < 0.0 && tpd.contains(-0.058_088_383_829_009_09), "{tpd:?}");
        }
        other => panic!("expected CertifiedUnstable at metastable binodal, got {other:?}"),
    }
}

#[test]
fn asymmetric_polymer_solvent_and_ternary_witnesses_and_scope_refusal() {
    // Asymmetric polymer-solvent N_p = 100, N_s = 1 (chi_c = 0.605); chi = 0.8 > 0.605 splits.
    let asym = fh(&["100", "1"], &["4/5"]);
    match verify_tpd_instability(&asym, &comp(&["45/100", "55/100"]), &comp(&["0", "1"]))
        .expect("asym verify")
    {
        TpdWitnessVerdict::CertifiedUnstable { tpd } => assert!(tpd.hi() < 0.0, "{tpd:?}"),
        other => panic!("expected CertifiedUnstable for N_p=100, chi=0.8, got {other:?}"),
    }

    // Symmetric ternary N=(1,1,1), equal chi = 3.0 > 4*ln(2) ~ 2.7726 -> equal feed (1/3,1/3,1/3) splits.
    let tern = fh(&["1", "1", "1"], &["3", "3", "3"]);
    match verify_tpd_instability(
        &tern,
        &comp(&["1/3", "1/3", "1/3"]),
        &comp(&["9/10", "1/20", "1/20"]),
    )
    .expect("ternary verify")
    {
        TpdWitnessVerdict::CertifiedUnstable { tpd } => assert!(tpd.hi() < 0.0, "{tpd:?}"),
        other => panic!("expected CertifiedUnstable for symmetric ternary chi=3, got {other:?}"),
    }

    // Dimension mismatch refuses cleanly with FCHEM-GYM-WITNESS-SCOPE.
    let err = verify_tpd_instability(&asym, &comp(&["1/3", "1/3", "1/3"]), &comp(&["0", "1"]))
        .expect_err("dimension mismatch must refuse");
    assert_eq!(err.code.as_str(), "FCHEM-GYM-WITNESS-SCOPE");
}
