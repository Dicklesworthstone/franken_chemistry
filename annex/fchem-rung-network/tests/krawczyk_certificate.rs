#![forbid(unsafe_code)]
//! BD-116.14 & BD-116.15: Krawczyk–Moore certified interval root enclosures, exact-Q
//! proof-carrying polynomial identity witnesses, gel-bifurcation boundary behavior, and
//! planted non-enclosing / non-contracting box refusals (`FCHEM-CLM-BOUND-UNPROVEN`).

use fchem_elements::{Rational as R, RationalInterval as RI};
use fchem_formulation::QuantityInput;
use fchem_rung_network::{
    BOUND_UNPROVEN_CODE, MacoskoMillerSystem, NetworkInput, NetworkSpecies, RewriteWitnessError,
    RootCertification, krawczyk_step, solve_at, verify_survival_identity_q,
};
use fs_ivl::Interval;

fn q(value: &str) -> R {
    value.parse().unwrap()
}

fn species(name: &str, f: u32, moles: R, mass: R) -> NetworkSpecies {
    NetworkSpecies::new(name, f, moles, mass).unwrap()
}

fn net_input(a: Vec<NetworkSpecies>, b: Vec<NetworkSpecies>, lo: R, hi: R) -> NetworkInput {
    NetworkInput::new(
        a,
        b,
        QuantityInput::illustrative(RI::new(lo, hi).unwrap(), "krawczyk verification fixture")
            .unwrap(),
    )
    .unwrap()
}

/// Exact closed-form analytical test:
/// A3 (f_A = 3, 2 mol groups = 6 eq) + B2 (f_B = 2, 3 mol groups = 6 eq), balanced stoichiometry.
/// For p = 4/5 = 0.8 (r = 0.64 * 2 * 1 = 1.28 > 1):
///   q_A* = (1 - p^2) / p^2 = 9/16 = 0.5625
///   q_B* = 1 - p * (1 - q_A*^2) = 29/64 = 0.453125
#[test]
fn krawczyk_certifies_exact_closed_form_a3_b2_root_with_strict_uniqueness() {
    let p = q("4/5");
    let net = net_input(
        vec![species("a3", 3, R::integer(2), R::integer(200))],
        vec![species("b2", 2, R::integer(3), R::integer(300))],
        p,
        p,
    );
    let point = solve_at(&net, p).expect("gelled A3+B2 solves cleanly");
    assert!(point.gelled());
    match point.receipt().certification {
        RootCertification::KrawczykUnique {
            contraction_norm_upper,
        } => {
            assert!(
                (0.0..1.0).contains(&contraction_norm_upper),
                "contraction norm must be strictly < 1, got {contraction_norm_upper}"
            );
        }
        other => panic!("expected KrawczykUnique away from gel point, got {other:?}"),
    }
    assert!(
        point.receipt().steps >= 1 && point.receipt().steps <= 7,
        "quadratic Krawczyk convergence should finish in <= 7 steps, got {}",
        point.receipt().steps
    );
    assert!(
        point.finite_a().contains(0.5625),
        "exact q_A* = 9/16 = 0.5625 must lie inside {:?}",
        point.finite_a()
    );
    assert!(
        point.finite_b().contains(0.453125),
        "exact q_B* = 29/64 = 0.453125 must lie inside {:?}",
        point.finite_b()
    );
    assert!(
        point.finite_a().width() < 1e-13 && point.finite_b().width() < 1e-13,
        "Krawczyk enclosure should be near machine precision: a={:?}, b={:?}",
        point.finite_a(),
        point.finite_b()
    );

    // Direct MacoskoMillerSystem check: rewrite_verified must be true.
    let sys = MacoskoMillerSystem::new(net.side_a(), net.side_b(), p, p).unwrap();
    let cert = sys.solve_certified().expect("direct Krawczyk certifies");
    assert!(cert.rewrite_verified);
    assert!(cert.enclosure[0].contains(0.5625));
    assert!(cert.enclosure[1].contains(0.453125));
}

/// Exact gel-bifurcation boundary test:
/// A5 (f_A = 5, 2 mol = 10 eq) + B2 (f_B = 2, 5 mol = 10 eq):
///   (f_A - 1)(f_B - 1) = 4 => exact rational gel point p_c = 1/2!
#[test]
fn gel_bifurcation_boundary_refuses_singular_krawczyk_and_falls_back_soundly() {
    let p_c = q("1/2");
    let p_near = q("50000000001/100000000000"); // 0.5 + 1e-10 (just above gel!)
    let net = net_input(
        vec![species("a5", 5, R::integer(2), R::integer(200))],
        vec![species("b2", 2, R::integer(5), R::integer(500))],
        p_c,
        q("9/10"),
    );

    // 1. Exactly at p_c = 1/2: ungelled ExactBoundary (q = 1).
    let at_gel = solve_at(&net, p_c).expect("exact gel point solves");
    assert!(!at_gel.gelled());
    assert_eq!(
        at_gel.receipt().certification,
        RootCertification::ExactBoundary
    );

    // 2. Direct Krawczyk at the singular bifurcation (p_c = 1/2, det J(1, 1) = 0) MUST refuse!
    let sys_at_gel = MacoskoMillerSystem::new(net.side_a(), net.side_b(), p_c, p_c).unwrap();
    let box_around_one = [
        Interval::new(1.0 - 1e-8, 1.0 + 1e-8),
        Interval::new(1.0 - 1e-8, 1.0 + 1e-8),
    ];
    let err = sys_at_gel
        .certify_box(box_around_one, false)
        .expect_err("singular Jacobian at exact gel bifurcation MUST NOT certify");
    assert_eq!(err.code, BOUND_UNPROVEN_CODE);

    // 3. Ultra-close above gel (p_c + 1e-10): `solve_at` remains sound (Krawczyk or certified
    //    sign-change bisection fallback, never panicking and never emitting an unverified float).
    let near_gel = solve_at(&net, p_near).expect("near-gel point encloses soundly");
    assert!(near_gel.gelled());
    assert!(near_gel.finite_a().lo() >= 0.0 && near_gel.finite_a().hi() <= 1.0);
    assert!(near_gel.receipt().survival_root_width <= 1.01e-11);
}

/// Between well above gel and the singular point itself, the Jacobian is nearly singular and the Krawczyk box certifies
/// but is wide. The solution must stay as tight as the bracket, whichever method supplies it.
#[test]
fn the_root_stays_tight_at_every_distance_above_gel() {
    let net = net_input(
        vec![species("a5", 5, R::integer(2), R::integer(200))],
        vec![species("b2", 2, R::integer(5), R::integer(500))],
        q("1/2"),
        q("9/10"),
    );
    let (mut unique, mut bracket) = (0, 0);
    for exponent in 2..=10_u8 {
        for m in 1..=9_u8 {
            let excess = R::new(m.into(), 10_i128.pow(exponent.into())).unwrap();
            let p = q("1/2").checked_add(excess).unwrap();
            let point = solve_at(&net, p).unwrap();
            let receipt = point.receipt();
            assert!(
                receipt.survival_root_width <= 1.01e-11,
                "{m}e-{exponent}: {receipt:?}"
            );
            // A(q) = q^4 and B(q) = q, so q_B = 1 - p(1 - q_A^4) and q_A = 1 - p(1 - q_B).
            let p = 0.5 + f64::from(m) / 10_f64.powi(exponent.into());
            let survival = 1.0 - point.finite_a().midpoint();
            let defect = p * p * (4.0 - survival * (6.0 - survival * (4.0 - survival))) - 1.0;
            assert!(
                defect.abs() < 1e-9,
                "{m}e-{exponent}: survival {survival}, defect {defect}"
            );
            match receipt.certification {
                RootCertification::KrawczykUnique { .. } => unique += 1,
                RootCertification::SignBracketFallback => bracket += 1,
                RootCertification::ExactBoundary => panic!("{m}e-{exponent} is above gel"),
            }
        }
    }
    assert!(
        unique > 0 && bracket > 0,
        "both methods are exercised: {unique} and {bracket}"
    );
}

/// Planted non-enclosing root box, trivial-(1,1) box, and oversized non-contracting box MUST ALL
/// refuse with `FCHEM-CLM-BOUND-UNPROVEN` (`BD-116.15`).
#[test]
fn planted_non_enclosing_trivial_and_non_contracting_boxes_refuse() {
    let p = q("4/5");
    let net = net_input(
        vec![species("a3", 3, R::integer(2), R::integer(200))],
        vec![species("b2", 2, R::integer(3), R::integer(300))],
        p,
        p,
    );
    let sys = MacoskoMillerSystem::new(net.side_a(), net.side_b(), p, p).unwrap();

    // Planted (1): Box around a non-root (0.20..0.21)^2 while true root is (0.5625, 0.453125).
    let non_root_box = [Interval::new(0.20, 0.21), Interval::new(0.20, 0.21)];
    let err1 = sys
        .certify_box(non_root_box, true)
        .expect_err("non-enclosing box MUST refuse");
    assert_eq!(err1.code, BOUND_UNPROVEN_CODE);

    // Planted (2): Box reaching the trivial (1, 1) fixed point MUST refuse when nontrivial required.
    let trivial_box = [Interval::new(0.99, 1.0), Interval::new(0.99, 1.0)];
    let err2 = sys
        .certify_box(trivial_box, true)
        .expect_err("trivial q=1 boundary box MUST refuse");
    assert_eq!(err2.code, BOUND_UNPROVEN_CODE);

    // Planted (3): Oversized box [0.0, 0.99]^2 where ||I - Y J(X)||_inf >= 1 MUST refuse!
    let huge_box = [Interval::new(0.0, 0.99), Interval::new(0.0, 0.99)];
    let err3 = sys
        .certify_box(huge_box, true)
        .expect_err("oversized non-contracting box MUST refuse");
    assert_eq!(err3.code, BOUND_UNPROVEN_CODE);
}

/// Proof-carrying exact-Q polynomial identity witness (`A4-6`):
/// - Honest `(A(q), S(q))` passes exact-Q coefficient subtraction.
/// - Planted 1-in-10^6 coefficient perturbation fails with `CoefficientMismatch`.
/// - Planted degree exceeding budget fails with `DegreeBudgetExceeded`.
#[test]
fn proof_carrying_exact_q_rewrite_witness_accepts_honest_and_rejects_planted() {
    // Distribution: a_1 = 1/10, a_2 = 2/10, a_3 = 5/10, a_4 = 2/10 (sum = 1).
    // A(q) = 1/10 + (2/10)q + (5/10)q^2 + (2/10)q^3
    // S(q) = (1 - A(q)) / (1 - q) = 9/10 + (7/10)q + (2/10)q^2
    let a = [q("1/10"), q("2/10"), q("5/10"), q("2/10")];
    let s = [q("9/10"), q("7/10"), q("2/10")];
    let witness =
        verify_survival_identity_q(&a, &s).expect("honest identity verifies over exact Q");
    assert_eq!(witness.degree, 4);
    assert_eq!(witness.verified_terms, 4);

    // Planted bad rewrite: perturb a_2 by 1/1_000_000.
    let mut bad_a = a;
    bad_a[2] = bad_a[2].checked_add(q("1/1000000")).unwrap();
    assert_eq!(
        verify_survival_identity_q(&bad_a, &s),
        Err(RewriteWitnessError::CoefficientMismatch { power: 2 })
    );

    // Planted over-budget degree (> MAX_REWRITE_DEGREE + 1 = 65).
    let huge_a = vec![R::ZERO; 70];
    let huge_s = vec![R::ZERO; 69];
    assert!(matches!(
        verify_survival_identity_q(&huge_a, &huge_s),
        Err(RewriteWitnessError::DegreeBudgetExceeded { .. })
    ));
}

/// General 3x3 stack-allocated Krawczyk operator (`N = 3 <= 4`):
/// Coupled 3-species nonlinear system:
///   F_0(x) = x_0 - 0.25 - 0.20 * x_1^2 = 0
///   F_1(x) = x_1 - 0.30 - 0.15 * x_2^2 = 0
///   F_2(x) = x_2 - 0.20 - 0.25 * x_0^2 = 0
#[test]
fn general_3x3_stack_allocated_krawczyk_certifies_and_rejects_non_root() {
    let eval_f = |x: [Interval; 3]| -> [Interval; 3] {
        [
            x[0] - Interval::point(0.25) - Interval::point(0.20) * x[1] * x[1],
            x[1] - Interval::point(0.30) - Interval::point(0.15) * x[2] * x[2],
            x[2] - Interval::point(0.20) - Interval::point(0.25) * x[0] * x[0],
        ]
    };
    let eval_j = |x: [Interval; 3]| -> [[Interval; 3]; 3] {
        let z = Interval::point(0.0);
        let one = Interval::point(1.0);
        [
            [one, Interval::point(-0.40) * x[1], z],
            [z, one, Interval::point(-0.30) * x[2]],
            [Interval::point(-0.50) * x[0], z, one],
        ]
    };

    // Rough box containing the contraction fixed point around (0.27, 0.31, 0.22):
    let good_box = [
        Interval::new(0.20, 0.35),
        Interval::new(0.25, 0.40),
        Interval::new(0.15, 0.30),
    ];
    let (k_box, norm) = krawczyk_step(good_box, &eval_f, &eval_j).expect("3x3 Krawczyk certifies");
    assert!(norm < 0.2, "expected strong contraction, got {norm}");
    for i in 0..3 {
        assert!(k_box[i].lo() > good_box[i].lo() && k_box[i].hi() < good_box[i].hi());
    }

    // Planted shifted box away from the root MUST refuse!
    let bad_box = [
        Interval::new(0.70, 0.75),
        Interval::new(0.70, 0.75),
        Interval::new(0.70, 0.75),
    ];
    let err = krawczyk_step(bad_box, &eval_f, &eval_j).expect_err("non-root 3x3 box MUST refuse");
    assert_eq!(err.code, BOUND_UNPROVEN_CODE);
}
