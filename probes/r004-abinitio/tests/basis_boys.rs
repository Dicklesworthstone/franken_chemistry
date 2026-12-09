//! Integration & property tests for `FW-54.03`:
//! - Licence-clean MolSSI BSE (`BSD-3-Clause`) Gaussian basis-set registry (`STO-3G`, `3-21G`,
//!   `6-31G*`, `6-31+G*`, `def2-SVP` for `H..Ar`, `Z = 1..=18`).
//! - Exact pure-Rust Boys function `F_m(T)` across `m = 0..=20`, `T in [0, 1e5]`.

use core::f64::consts::PI;

use r004_abinitio::AngularConvention;
use r004_abinitio::basis::{
    BSE_LICENSE_SPDX, BasisName, build_molecular_basis, cart_powers, cart_to_sph_d,
    double_factorial_2l_minus_1, load_basis, parse_bse_json, primitive_norm_cart,
    shell_component_overlap_cart,
};
use r004_abinitio::boys::{
    BoysError, MAX_BOYS_M, boys_array, boys_scalar, t_asymptotic_bound, t_switch_for,
};

/// Independent high-order composite Gauss-Legendre reference for
/// `F_m(t) = integral_0^1 u^(2m) exp(-t u^2) du`.
///
/// For large `t`, truncates to the active support `[0, min(1, (sqrt(m) + 10.5) / sqrt(t))]`
/// (where the tail integrand is `< exp(-100) ~ 1e-44` times the peak) and integrates across
/// 8 subintervals with 64-point Gauss-Legendre (`fsci_integrate::gauss_legendre`).
fn boys_gauss_legendre_ref(m: usize, t: f64) -> f64 {
    if t == 0.0 {
        return 1.0 / (2 * m + 1) as f64;
    }
    let u_max = if t > 25.0 {
        (((m as f64).sqrt() + 10.5) / t.sqrt()).min(1.0)
    } else {
        1.0
    };
    let panels = 8usize;
    let h = u_max / (panels as f64);
    let pow_exp = (2 * m) as i32;
    let mut total = 0.0;
    for k in 0..panels {
        let a = (k as f64) * h;
        let b = if k + 1 == panels {
            u_max
        } else {
            ((k + 1) as f64) * h
        };
        total += fsci_integrate::gauss_legendre(|u| u.powi(pow_exp) * (-t * u * u).exp(), a, b, 64);
    }
    total
}

/// Intentionally unstable naive upward recursion used as an honest control demonstrating
/// catastrophic cancellation at small `t` (e.g. `t = 1e-3, m = 10`).
fn naive_upward_boys(m_max: usize, t: f64, out: &mut [f64]) {
    let exp_neg_t = (-t).exp();
    let erf_val = fsci_special::erf_scalar(t.sqrt());
    out[0] = 0.5 * (PI / t).sqrt() * erf_val;
    let inv_2t = 0.5 / t;
    for m in 1..=m_max {
        out[m] = ((2 * m - 1) as f64 * out[m - 1] - exp_neg_t) * inv_2t;
    }
}

#[test]
fn boys_500_point_accuracy_and_seam_continuity() {
    const M_MAX: usize = 20;
    // Build 500 deterministic grid points spanning [0, 1e-12, ..., 1e5],
    // with dense points across T_switch(0..=20) in [30, 35] and erf unit threshold 40.
    let mut ts = Vec::with_capacity(500);
    ts.push(0.0);
    let seam_points = [
        1e-12,
        1e-9,
        1e-6,
        1e-3,
        0.5,
        1.0,
        10.0,
        25.0,
        29.999,
        30.0 - 1e-12,
        30.0,
        30.0 + 1e-12,
        30.001,
        34.9,
        34.999,
        35.0 - 1e-12,
        35.0,
        35.0 + 1e-12,
        35.001,
        35.1,
        39.999,
        40.0,
        40.001,
        t_asymptotic_bound(0),
        t_asymptotic_bound(10),
        t_asymptotic_bound(20),
        744.0,
        746.0,
        1e5,
    ];
    ts.extend_from_slice(&seam_points);
    let n_log = 500 - ts.len();
    let log_lo = -12.0_f64;
    let log_hi = 5.0_f64;
    for i in 0..n_log {
        let frac = (i as f64) / ((n_log - 1) as f64);
        ts.push(10.0_f64.powf(log_lo + frac * (log_hi - log_lo)));
    }
    ts.sort_by(f64::total_cmp);
    assert_eq!(ts.len(), 500);

    let mut max_rel_err = 0.0_f64;
    let mut worst_m = 0usize;
    let mut worst_t = 0.0_f64;
    let mut max_branch_diff = 0.0_f64;
    let mut buf = [0.0_f64; M_MAX + 1];

    for &t in &ts {
        boys_array(M_MAX, t, &mut buf).expect("valid t >= 0");
        for (m, &got) in buf.iter().enumerate() {
            assert!(got.is_finite() && got > 0.0, "F_{m}({t})={got}");
            let upper = 1.0 / (2 * m + 1) as f64;
            if t == 0.0 {
                assert_eq!(got, upper);
            } else {
                assert!(got < upper, "F_{m}({t})={got} not < {upper}");
            }
            if m > 0 {
                assert!(
                    got < buf[m - 1],
                    "strict monotonicity failed at m={m}, t={t}: {} >= {}",
                    got,
                    buf[m - 1]
                );
            }
            let reference = boys_gauss_legendre_ref(m, t);
            let rel = (got - reference).abs() / reference;
            if rel > max_rel_err {
                max_rel_err = rel;
                worst_m = m;
                worst_t = t;
            }
            // Cross-check scalar path (which switches at smaller t_switch_for(m)) vs m_max=20 path.
            let scalar = boys_scalar(m, t).expect("scalar valid");
            let s_rel = (got - scalar).abs() / got;
            if s_rel > max_branch_diff {
                max_branch_diff = s_rel;
            }
        }
    }

    // Strict monotonicity in T (for strictly increasing distinct T).
    let mut prev = [0.0_f64; M_MAX + 1];
    let mut prev_t = -1.0_f64;
    for &t in &ts {
        if t <= prev_t {
            continue;
        }
        boys_array(M_MAX, t, &mut buf).expect("valid");
        if prev_t >= 0.0 {
            for m in 0..=M_MAX {
                assert!(
                    buf[m] <= prev[m],
                    "F_{m} increased from t={prev_t} ({}) to t={t} ({})",
                    prev[m],
                    buf[m]
                );
            }
        }
        prev = buf;
        prev_t = t;
    }

    // Verify dropping `- exp(-t)` at t=30, m=20 causes ~2.87% error (honest control).
    let exact_30_20 = boys_scalar(20, 30.0).expect("valid");
    let mut pure_asymp = 0.5 * (PI / 30.0_f64).sqrt();
    for m in 1..=20 {
        pure_asymp *= (2 * m - 1) as f64 / 60.0;
    }
    let asymp_err = (pure_asymp - exact_30_20).abs() / exact_30_20;
    assert!(
        asymp_err > 0.025 && asymp_err < 0.035,
        "expected ~2.87% pure-asymptotic error at t=30, m=20; got {:.4}%",
        asymp_err * 100.0
    );

    eprintln!(
        "[fw54/basis-boys] boys_500pt: max_rel_err={max_rel_err:.3e} (m={worst_m}, t={worst_t:.6e}), max_branch_diff={max_branch_diff:.3e}, t_switch(20)={}, dropped_exp_err_t30_m20={:.4}%",
        t_switch_for(M_MAX),
        asymp_err * 100.0
    );
    assert!(
        max_rel_err < 1e-14,
        "max_rel_err={max_rel_err:.3e} exceeded 1e-14 at m={worst_m}, t={worst_t}"
    );
    assert!(
        max_branch_diff < 1e-14,
        "max_branch_diff={max_branch_diff:.3e} exceeded 1e-14"
    );
}

#[test]
fn boys_differential_and_recurrence_identities() {
    let probe_ts: [f64; 9] = [1e-4, 1e-2, 0.25, 1.5, 8.0, 29.5, 35.5, 60.0, 250.0];
    let mut f_m2 = [0.0_f64; 22];
    let mut f_lo = [0.0_f64; 22];
    let mut f_hi = [0.0_f64; 22];
    let mut f_p2 = [0.0_f64; 22];
    let mut f_mid = [0.0_f64; 22];
    let mut max_fd_rel = 0.0_f64;

    for &t in &probe_ts {
        // 4th-order central finite difference: truncation O(h^4), roundoff O(eps/h) -> rel < 1e-11.
        let h = (5.0e-4 * (t / 10.0).max(1.0)).min(0.1 * t);
        boys_array(21, t - 2.0 * h, &mut f_m2).expect("m2");
        boys_array(21, t - h, &mut f_lo).expect("lo");
        boys_array(21, t, &mut f_mid).expect("mid");
        boys_array(21, t + h, &mut f_hi).expect("hi");
        boys_array(21, t + 2.0 * h, &mut f_p2).expect("p2");
        for m in 0..=20 {
            let fd = (f_m2[m] - 8.0 * f_lo[m] + 8.0 * f_hi[m] - f_p2[m]) / (12.0 * h);
            let exact = -f_mid[m + 1];
            let rel = (fd - exact).abs() / exact.abs();
            max_fd_rel = max_fd_rel.max(rel);
            assert!(
                rel < 1e-10,
                "dF_{m}/dT mismatch at t={t}: fd={fd:.15e}, exact={exact:.15e}, rel={rel:.3e}"
            );
        }
        // Recurrence identity: (2m - 1) F_{m-1}(t) - 2 t F_m(t) == exp(-t)
        let exp_neg_t = (-t).exp();
        for m in 1..=20 {
            let lhs = (2 * m - 1) as f64 * f_mid[m - 1] - 2.0 * t * f_mid[m];
            let scale = ((2 * m - 1) as f64 * f_mid[m - 1]).max(exp_neg_t);
            let rel = (lhs - exp_neg_t).abs() / scale;
            assert!(rel < 1e-14, "recurrence mismatch at m={m}, t={t}: rel={rel:.3e}");
        }
    }
    // High-order margin check at m_max = MAX_BOYS_M (64).
    let mut high = [0.0_f64; MAX_BOYS_M + 1];
    boys_array(MAX_BOYS_M, 12.5, &mut high).expect("high order below switch");
    boys_array(MAX_BOYS_M, 120.0, &mut high).expect("high order above switch");
    assert!(high.iter().all(|v| v.is_finite() && *v > 0.0));
    eprintln!("[fw54/basis-boys] boys_identities: max_fd_rel={max_fd_rel:.3e}");
}

#[test]
fn boys_planted_negatives_and_naive_upward_blowup() {
    let mut buf = [0.0_f64; 12];
    for bad_t in [-1e-12, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let err = boys_array(5, bad_t, &mut buf).expect_err("must reject invalid t");
        assert!(matches!(err, BoysError::InvalidArgument { .. }), "got {err:?}");
    }
    let err_order = boys_array(MAX_BOYS_M + 1, 1.0, &mut buf).expect_err("order too large");
    assert!(matches!(err_order, BoysError::OrderTooLarge { .. }));

    let mut tiny = [0.0_f64; 5];
    let err_buf = boys_array(5, 1.0, &mut tiny).expect_err("buffer too small");
    assert_eq!(err_buf, BoysError::BufferTooSmall { needed: 6, len: 5 });

    // Honest control: naive upward recursion at t = 1e-3, m = 10 MUST blow up catastrophically!
    let mut naive = [0.0_f64; 11];
    let mut exact = [0.0_f64; 11];
    naive_upward_boys(10, 1e-3, &mut naive);
    boys_array(10, 1e-3, &mut exact).expect("exact");
    let naive_rel_err = (naive[10] - exact[10]).abs() / exact[10];
    eprintln!(
        "[fw54/basis-boys] naive_upward(m=10, t=1e-3)={:.3e} vs exact={:.15e} (rel_err={:.3e})",
        naive[10], exact[10], naive_rel_err
    );
    assert!(
        naive_rel_err > 1e6,
        "expected naive upward recursion blowup > 1e6, got {naive_rel_err:.3e}"
    );
}

#[test]
fn basis_registry_all_five_sets_normalization_and_provenance() {
    // Explicit guard check: l == 0 -> (-1)!! == 1 without usize underflow.
    assert_eq!(double_factorial_2l_minus_1(0), 1);
    assert_eq!(double_factorial_2l_minus_1(1), 1);
    assert_eq!(double_factorial_2l_minus_1(2), 3);
    assert_eq!(double_factorial_2l_minus_1(3), 15);
    assert_eq!(double_factorial_2l_minus_1(4), 105);

    // Check primitive normalization for s-type unit Gaussian alpha = 0.5: (1/pi)^(3/4).
    let n_s = primitive_norm_cart(0.5, 0, 0, 0);
    assert!((n_s - (1.0 / PI).powf(0.75)).abs() < 1e-15);

    let expected_meta = [
        (BasisName::Sto3g, 66usize, 1usize, AngularConvention::Cart),
        (BasisName::Pople321g, 100, 1, AngularConvention::Cart),
        (BasisName::Pople631gStar, 116, 2, AngularConvention::Cart),
        (BasisName::Pople631PlusGStar, 148, 2, AngularConvention::Cart),
        (BasisName::Def2Svp, 115, 2, AngularConvention::Sph),
    ];

    let c_d = cart_to_sph_d();
    let mut total_shells_checked = 0usize;
    let mut total_components_checked = 0usize;
    let mut max_norm_err = 0.0_f64;
    let mut max_sph_ortho_err = 0.0_f64;
    let mut max_sp_renorm_delta = 0.0_f64;
    let mut sp_split_shells = 0usize;

    for (bname, want_shells, want_max_l, want_ang) in expected_meta {
        assert_eq!(BasisName::parse(bname.id()).expect("parse id"), bname);
        assert_eq!(
            BasisName::parse(bname.bse_name()).expect("parse bse_name"),
            bname
        );

        let bset = load_basis(bname).expect("embedded basis must load and pass BLAKE3 pin");
        assert_eq!(bset.license, BSE_LICENSE_SPDX);
        assert_eq!(bset.schema_version, "0.1");
        assert_eq!(bset.version, "1");
        assert_eq!(bset.blake3, bname.pinned_blake3());
        assert_eq!(bset.default_angular, want_ang);
        assert_eq!(bset.elements.len(), 18);
        assert_eq!(bset.total_shells(), want_shells);
        assert_eq!(bset.max_l(), want_max_l);

        for z in 1..=18u8 {
            let elem = bset.element(z).expect("H..Ar must all exist");
            assert_eq!(elem.atomic_number, z);
            assert!(!elem.shells.is_empty());
            assert!(
                !elem.references.is_empty(),
                "{} Z={z} missing BSE citations",
                bset.name
            );
            for sh in &elem.shells {
                total_shells_checked += 1;
                let powers = cart_powers(sh.angular_momentum);
                assert_eq!(powers.len(), sh.n_cart());
                if sh.from_shared_sp {
                    sp_split_shells += 1;
                    let max_delta = sh
                        .raw_coefficients
                        .iter()
                        .zip(sh.norm_coefficients.iter())
                        .map(|(r, n)| (r - n).abs())
                        .fold(0.0_f64, f64::max);
                    max_sp_renorm_delta = max_sp_renorm_delta.max(max_delta);
                }
                for &pow in &powers {
                    total_components_checked += 1;
                    let s_ii = shell_component_overlap_cart(sh, pow, pow);
                    let err = (s_ii - 1.0).abs();
                    max_norm_err = max_norm_err.max(err);
                    assert!(
                        err < 1e-14,
                        "{} Z={z} l={} pow={pow:?}: <chi|chi>={s_ii:.16}, err={err:.3e}",
                        bset.name,
                        sh.angular_momentum
                    );
                }
                if sh.angular_momentum == 2 {
                    let mut s_cart = [[0.0_f64; 6]; 6];
                    for (i, &pi) in powers.iter().enumerate() {
                        for (j, &pj) in powers.iter().enumerate() {
                            s_cart[i][j] = shell_component_overlap_cart(sh, pi, pj);
                        }
                    }
                    // Verify C * S_cart * C^T == I_5 for real spherical 5d solid harmonics.
                    for m1 in 0..5 {
                        for m2 in 0..5 {
                            let mut val = 0.0;
                            for i in 0..6 {
                                for j in 0..6 {
                                    val += c_d[m1][i] * s_cart[i][j] * c_d[m2][j];
                                }
                            }
                            let want = if m1 == m2 { 1.0 } else { 0.0 };
                            let err = (val - want).abs();
                            max_sph_ortho_err = max_sph_ortho_err.max(err);
                            assert!(
                                err < 1e-14,
                                "{} Z={z} 5d ortho ({m1},{m2})={val:.16} != {want}",
                                bset.name
                            );
                        }
                    }
                }
            }
        }
        eprintln!(
            "[fw54/basis-boys] basis={} default_angular={} shells={} max_l={} blake3={}",
            bset.name,
            bset.default_angular.as_str(),
            bset.total_shells(),
            bset.max_l(),
            bset.blake3
        );
    }

    assert_eq!(total_shells_checked, 545);
    assert!(sp_split_shells > 0, "expected split Pople SP shells");
    assert!(
        max_sp_renorm_delta > 0.0,
        "expected finite rounding re-normalization on BSE split SP shells"
    );

    // Explicit unnormalized Pople SP shell test: prove split S & P shells both re-normalize to 1.0.
    let unnorm_sp = r#"{
        "name": "synthetic-sp",
        "version": "1",
        "molssi_bse_schema": {"schema_version": "0.1"},
        "elements": {
            "6": {
                "electron_shells": [{
                    "function_type": "gto",
                    "region": "valence",
                    "angular_momentum": [0, 1],
                    "exponents": ["3.0", "0.75"],
                    "coefficients": [["2.0", "4.0"], ["-1.5", "5.0"]]
                }]
            }
        }
    }"#;
    let syn = parse_bse_json(unnorm_sp, AngularConvention::Cart, "b3:0".to_owned())
        .expect("synthetic SP");
    let syn_shells = &syn.element(6).expect("C").shells;
    assert_eq!(syn_shells.len(), 2);
    assert!(syn_shells[0].from_shared_sp && syn_shells[0].angular_momentum == 0);
    assert!(syn_shells[1].from_shared_sp && syn_shells[1].angular_momentum == 1);
    assert!((shell_component_overlap_cart(&syn_shells[0], [0, 0, 0], [0, 0, 0]) - 1.0).abs() < 1e-15);
    for pow in cart_powers(1) {
        assert!((shell_component_overlap_cart(&syn_shells[1], pow, pow) - 1.0).abs() < 1e-15);
    }

    // Verify 6-31+G* adds diffuse sp shell (2 split shells: s + p) to every heavy atom Li..Ar.
    let b_631gs = load_basis(BasisName::Pople631gStar).expect("6-31G*");
    let b_631pgs = load_basis(BasisName::Pople631PlusGStar).expect("6-31+G*");
    for z in 1..=2u8 {
        assert_eq!(
            b_631pgs.element(z).expect("el").shells.len(),
            b_631gs.element(z).expect("el").shells.len()
        );
    }
    for z in 3..=18u8 {
        let e_base = b_631gs.element(z).expect("base");
        let e_diff = b_631pgs.element(z).expect("diff");
        assert_eq!(
            e_diff.shells.len(),
            e_base.shells.len() + 2,
            "6-31+G* Z={z} should add diffuse s+p pair"
        );
        let min_base = e_base
            .shells
            .iter()
            .flat_map(|s| s.exponents.iter().copied())
            .fold(f64::INFINITY, f64::min);
        let min_diff = e_diff
            .shells
            .iter()
            .flat_map(|s| s.exponents.iter().copied())
            .fold(f64::INFINITY, f64::min);
        assert!(
            min_diff < min_base,
            "6-31+G* Z={z} min exponent {min_diff} must be strictly more diffuse than {min_base}"
        );
    }

    // Textbook molecular AO counts for H2O and F-.
    let h2o = [
        (8u8, [0.0, 0.0, 0.0]),
        (1u8, [0.0, 1.4304, 1.1072]),
        (1u8, [0.0, -1.4304, 1.1072]),
    ];
    assert_eq!(build_molecular_basis(BasisName::Sto3g, None, &h2o).unwrap().n_ao, 7);
    assert_eq!(build_molecular_basis(BasisName::Pople321g, None, &h2o).unwrap().n_ao, 13);
    assert_eq!(build_molecular_basis(BasisName::Pople631gStar, None, &h2o).unwrap().n_ao, 19);
    assert_eq!(build_molecular_basis(BasisName::Pople631PlusGStar, None, &h2o).unwrap().n_ao, 23);
    assert_eq!(build_molecular_basis(BasisName::Def2Svp, None, &h2o).unwrap().n_ao, 24);
    // Explicit override: def2-SVP with Cartesian 6d adds +1 on oxygen d shell -> 25 AOs.
    assert_eq!(
        build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Cart), &h2o)
            .unwrap()
            .n_ao,
        25
    );
    let f_anion = [(9u8, [0.0, 0.0, 0.0])];
    assert_eq!(build_molecular_basis(BasisName::Pople631gStar, None, &f_anion).unwrap().n_ao, 15);
    assert_eq!(build_molecular_basis(BasisName::Pople631PlusGStar, None, &f_anion).unwrap().n_ao, 19);

    eprintln!(
        "[fw54/basis-boys] normalized shells={total_shells_checked}, components={total_components_checked}, sp_split_shells={sp_split_shells}, max_sp_renorm_delta={max_sp_renorm_delta:.3e}, max_norm_err={max_norm_err:.3e}, max_sph_ortho_err={max_sph_ortho_err:.3e}"
    );
}

#[test]
fn basis_planted_negatives_refuse_fail_closed() {
    let bset = load_basis(BasisName::Def2Svp).expect("def2-SVP");

    for bad_z in [0u8, 19, 26, 79] {
        let err = bset.element(bad_z).expect_err("must refuse unsupported Z");
        assert_eq!(err.code, "FCHEM-RUNG-SOURCE-UNRESOLVED");
    }
    let err_au = bset.element_by_symbol("Au").expect_err("must refuse Au");
    assert_eq!(err_au.code, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    let err_xx = bset.element_by_symbol("Xx").expect_err("must refuse Xx");
    assert_eq!(err_xx.code, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    let err_basis = BasisName::parse("cc-pvqz").expect_err("must refuse unknown basis");
    assert_eq!(err_basis.code, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    let err_mol = build_molecular_basis(BasisName::Sto3g, None, &[(79, [0.0, 0.0, 0.0])])
        .expect_err("must refuse Au molecule");
    assert_eq!(err_mol.code, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    let err_nan = build_molecular_basis(BasisName::Sto3g, None, &[(1, [f64::NAN, 0.0, 0.0])])
        .expect_err("must refuse NaN coord");
    assert_eq!(err_nan.code, "FCHEM-RUNG-BASIS-CORRUPT");

    let bad_json = r#"{
        "name": "bad",
        "version": "1",
        "molssi_bse_schema": {"schema_version": "0.1"},
        "elements": {
            "1": {
                "electron_shells": [{
                    "function_type": "gto",
                    "angular_momentum": [0],
                    "exponents": ["-1.0"],
                    "coefficients": [["1.0"]]
                }]
            }
        }
    }"#;
    let err_neg_exp = parse_bse_json(bad_json, AngularConvention::Cart, "b3:0".to_owned())
        .expect_err("must refuse negative exponent");
    assert_eq!(err_neg_exp.code, "FCHEM-RUNG-BASIS-CORRUPT");

    // Pass-1 audit regressions: strict RFC 8259 JSON number + sorted per-atom shell ordering + huge T Boys.
    let bad_num_json = r#"{"name":"x","version":"1","extra":1..2,"molssi_bse_schema":{"schema_version":"0.1"},"elements":{}}"#;
    assert_eq!(
        parse_bse_json(bad_num_json, AngularConvention::Cart, "b3:0".to_owned())
            .unwrap_err()
            .code,
        "FCHEM-RUNG-BASIS-CORRUPT"
    );
    let p631p = load_basis(BasisName::Pople631PlusGStar).expect("6-31+G*");
    let f_ams: Vec<usize> = p631p
        .element(9)
        .expect("F")
        .shells
        .iter()
        .map(|s| s.angular_momentum)
        .collect();
    assert_eq!(f_ams, vec![0, 0, 0, 0, 1, 1, 1, 2], "PySCF canonical shell order");
    let huge_f0 = boys_scalar(0, 1e308).expect("finite f0 at 1e308 without subnormal loss");
    let exact_huge_f0 = 0.5 * PI.sqrt() / 1e154;
    assert!((huge_f0 - exact_huge_f0).abs() / exact_huge_f0 < 1e-15);
}
