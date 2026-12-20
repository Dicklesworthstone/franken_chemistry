#![forbid(unsafe_code)]
//! FW-71.08: Zero-solver independent O(mn) Farkas & primal simplex verifier tests in `fchem-admit`,
//! including planted negative dual, perturbed y^T M != 0, y^T d == 0, and witness-scope refusals.

use fchem_admit::enclosure::farkas::{verify_farkas_certificate, verify_primal_simplex};
use fchem_admit::refusal::RefusalCode;
use fchem_elements::Rational;
use fchem_formulation::simplex::feasibility::{
    ConstraintId, DEFAULT_MAX_PIVOTS, FeasibilityVerdict, LinearConstraint, LinearRecipeFamily,
    solve_feasibility,
};

fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

#[test]
fn independent_farkas_verifier_accepts_honest_and_rejects_all_planted_forgeries() {
    // Honest feasible family
    let ok_fam = LinearRecipeFamily::new(
        "J-A/admit-feasible",
        vec!["a".into(), "b".into()],
        vec![LinearConstraint::new(ConstraintId::new("a_cap").unwrap(), vec![q(1, 1), q(0, 1)], q(6, 10)).unwrap()],
    )
    .unwrap();
    let (m_ok, d_ok) = ok_fam.canonical_matrix();
    let FeasibilityVerdict::Feasible(w) = solve_feasibility(&ok_fam, DEFAULT_MAX_PIVOTS).unwrap()
    else {
        panic!("expected feasible");
    };
    let rec = verify_primal_simplex(ok_fam.scope_label(), &m_ok, &d_ok, w.witness()).unwrap();
    assert_eq!(rec.scope_label(), "J-A/admit-feasible");

    // Honest infeasible family
    let bad_fam = LinearRecipeFamily::new(
        "J-A/admit-infeasible",
        vec!["a".into(), "b".into()],
        vec![
            LinearConstraint::new(ConstraintId::new("a_cap").unwrap(), vec![q(1, 1), q(0, 1)], q(1, 4)).unwrap(),
            LinearConstraint::new(ConstraintId::new("b_cap").unwrap(), vec![q(0, 1), q(1, 1)], q(1, 4)).unwrap(),
        ],
    )
    .unwrap();
    let (m_bad, d_bad) = bad_fam.canonical_matrix();
    let FeasibilityVerdict::Infeasible(cert) =
        solve_feasibility(&bad_fam, DEFAULT_MAX_PIVOTS).unwrap()
    else {
        panic!("expected infeasible");
    };
    let v_ok = verify_farkas_certificate(bad_fam.scope_label(), &m_bad, &d_bad, cert.dual_y())
        .expect("honest Farkas certificate must verify");
    assert_eq!(v_ok.dual_objective(), Some(cert.dual_objective()));

    // Planted 1: negate one positive dual entry y_j
    let mut neg_y = cert.dual_y().to_vec();
    neg_y[0] = neg_y[0].checked_neg().unwrap();
    let e1 = verify_farkas_certificate("J-A/admit-infeasible", &m_bad, &d_bad, &neg_y).unwrap_err();
    assert_eq!(e1.code, RefusalCode::VerifierDeny);

    // Planted 2: perturb y^T M by 1/10^9
    let mut pert_y = cert.dual_y().to_vec();
    pert_y[0] = pert_y[0].checked_add(q(1, 1_000_000_000)).unwrap();
    let e2 = verify_farkas_certificate("J-A/admit-infeasible", &m_bad, &d_bad, &pert_y).unwrap_err();
    assert_eq!(e2.code, RefusalCode::VerifierDeny);

    // Planted 3: set y^T d == 0 (all-zero dual vector)
    let zero_y = vec![Rational::ZERO; m_bad.len()];
    let e3 = verify_farkas_certificate("J-A/admit-infeasible", &m_bad, &d_bad, &zero_y).unwrap_err();
    assert_eq!(e3.code, RefusalCode::VerifierDeny);

    // Planted 4: blank scope or mismatched dimensions -> FCHEM-GYM-WITNESS-SCOPE
    let e4 = verify_farkas_certificate("", &m_bad, &d_bad, cert.dual_y()).unwrap_err();
    assert_eq!(e4.code, RefusalCode::WitnessScope);
    let e5 = verify_farkas_certificate("J-A/admit-infeasible", &m_bad, &d_bad, &[Rational::ONE]).unwrap_err();
    assert_eq!(e5.code, RefusalCode::WitnessScope);
}
