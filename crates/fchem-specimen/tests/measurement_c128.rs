//! BD-453.02 tests for C128 formulas, `sigma_R` decomposition, and shared `u_cal` floor (PD-175; §8.4).
//!
//! Covers:
//! - FAA DOT/FAA/TC-15/28 decomposition figures: `sigma_L = 8.28 K` from `(8.38, 1.31)` K and `1.57 K` from
//!   `(1.86, 0.99)` K; single-new, single-lab-mean, and L-lab-mean C128 formulas;
//! - Shared `u_cal = 1 K` (`sigma_L = 1.57 K`, `sigma_r = 0.99 K`, `n = 3`) fixture: SD `1.95, 1.25, 1.07, 1.00 K`
//!   at `L = 1, 5, 20, 1000` vs `1.67, 0.75, 0.37, 0.05 K` under the independent model;
//! - Rejection of a between-method offset range (`20 K`) offered as a standard deviation `sigma`;
//! - Refusal of `sigma_R < sigma_r` (`1.0 K` with `1.31 K`) with `FCHEM-ID-REFERENCE-SCOPE` (no `BetweenLab`
//!   component built, never `sigma_L = 0`);
//! - Seeded PRNG property tests (`256` cases each, §56.0 rule 3): PD-175 shared `u_cal` lower bound as `L` grows,
//!   and no re-adding of `sigma_R` to `sigma_r^2`;
//! - §56.0 JSON-lines event emission (`bead = "BD-453.02"`, `journey = null`, `crate = "fchem-specimen"`).

mod support;

use std::time::Instant;

use fchem_registry::estimand::EstimandId;
use fchem_specimen::measurement::{
    CalibrationRegime, ComponentKind, DispersionInput, IndependenceGroupId, LabId,
    MeasurementModel, MethodId, ReferenceScope, SigmaSource, TransferCondition,
    UncertaintyComponent, UncertaintySourceId, accept_as_sigma, c128_l_lab_mean,
    c128_single_lab_mean, c128_single_new, decompose_reproducibility,
};
use fchem_specimen::{Error, RefusalCode};
use support::{Rng, case_seed, master_seed};

const DEFAULT_PD175_SEED: u64 = 0xBD45_3002_0175_2026;
const DEFAULT_NOREADD_SEED: u64 = 0xBD45_3002_0200_2026;
const PROPERTY_CASE_COUNT: u64 = 256;

fn approx_eq(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: actual={actual:.6} expected={expected:.6} tol={tol}"
    );
}

#[test]
fn bd_453_02_c128_decomposition_and_shared_u_cal_plan_figures() {
    // 1. FAA ASTM D7028-07 uncontrolled ILS: sigma_R = 8.38 K, sigma_r = 1.31 K -> sigma_L ≈ 8.28 K.
    let faa_uncontrolled = decompose_reproducibility(8.38, 1.31, Some(6.0)).expect("valid decomp");
    approx_eq(faa_uncontrolled.sigma_between_lab, 8.28, 0.005, "FAA uncontrolled sigma_L");
    assert_eq!(faa_uncontrolled.dof, Some(6.0));

    // 2. FAA follow-on neat polycarbonate: sigma_R = 1.86 K, sigma_r = 0.99 K -> sigma_L ≈ 1.57 K.
    let faa_pc = decompose_reproducibility(1.86, 0.99, Some(4.0)).expect("valid decomp");
    approx_eq(faa_pc.sigma_between_lab, 1.57, 0.005, "FAA neat PC sigma_L");

    // 3. Single-new, single-lab mean, and L-lab mean forms.
    let single_new = c128_single_new(faa_pc.sigma_between_lab, Some(4.0), 0.99, Some(10.0))
        .expect("single new");
    approx_eq(single_new.sd, 1.86, 1e-12, "single-new reproduces sigma_R exactly");
    assert!(single_new.dof.is_some());

    let single_lab_mean =
        c128_single_lab_mean(1.57, Some(4.0), 0.99, Some(10.0), 3).expect("single lab mean");
    approx_eq(
        single_lab_mean.variance,
        1.57 * 1.57 + (0.99 * 0.99) / 3.0,
        1e-12,
        "single-lab mean variance",
    );

    // 4. Shared u_cal fixture (§8.4 C128): u_cal = 1 K, sigma_L = 1.57 K, sigma_r = 0.99 K, n = 3.
    let expected_shared = [(1u32, 1.95), (5, 1.25), (20, 1.07), (1_000, 1.00)];
    let expected_indep = [(1u32, 1.67), (5, 0.75), (20, 0.37), (1_000, 0.05)];
    for ((l, exp_s), (_, exp_i)) in expected_shared.into_iter().zip(expected_indep) {
        let with_shared =
            c128_l_lab_mean(1.0, Some(6.0), 1.57, Some(4.0), 0.99, Some(10.0), l, 3)
                .expect("shared u_cal L-lab mean");
        let without_shared =
            c128_l_lab_mean(0.0, None, 1.57, Some(4.0), 0.99, Some(10.0), l, 3)
                .expect("independent L-lab mean");
        approx_eq(with_shared.sd, exp_s, 0.005, &format!("shared u_cal SD at L={l}"));
        approx_eq(without_shared.sd, exp_i, 0.005, &format!("independent SD at L={l}"));
        assert!(with_shared.sd >= 1.0, "L={l}: SD {} fell below u_cal=1.0", with_shared.sd);
        assert!(with_shared.dof.is_some());
    }
}

#[test]
fn bd_453_02_refuses_between_method_offset_range_and_sigma_r_lt_repeatability() {
    // Between-method offset range (20 K) is NOT a sigma (§8.4).
    let offset = DispersionInput::BetweenMethodOffsetRange {
        range: 20.0,
        unit: "K".to_owned(),
        source_text: "sigma_ref up to 20 K between-method offset range".to_owned(),
    };
    let err = accept_as_sigma(&offset).expect_err("between-method offset range must not pass as sigma");
    assert!(matches!(err, Error::OutOfDomain { field: "sigma", .. }));

    // sigma_R < sigma_r (1.0 K with 1.31 K) refuses FCHEM-ID-REFERENCE-SCOPE, never returns sigma_L = 0.
    let decomp_err = decompose_reproducibility(1.0, 1.31, Some(5.0))
        .expect_err("sigma_R < sigma_r must refuse FCHEM-ID-REFERENCE-SCOPE");
    assert_eq!(decomp_err.code(), Some(RefusalCode::ReferenceScope));
    assert_eq!(decomp_err.code().unwrap().as_str(), "FCHEM-ID-REFERENCE-SCOPE");
    let msg = decomp_err.to_string();
    assert!(msg.contains("1") && msg.contains("1.31"), "refusal must log both inputs: {msg}");
}

#[test]
fn bd_453_02_property_pd175_shared_u_cal_floor_and_no_sigma_r_readd() {
    let t0 = Instant::now();
    let seed_pd175 = master_seed(DEFAULT_PD175_SEED);
    let seed_noreadd = master_seed(DEFAULT_NOREADD_SEED);

    // Property 1 (PD-175): L-lab mean SD never falls below shared u_cal as L grows.
    let l_seq = [1u32, 5, 20, 100, 1_000, 100_000];
    for case_idx in 0..PROPERTY_CASE_COUNT {
        let cseed = case_seed(seed_pd175, case_idx);
        let mut rng = Rng::new(cseed);
        let u_cal = ((rng.below(500) as f64) + 1.0) * 0.01;
        let sigma_l = (rng.below(1_000) as f64) * 0.01;
        let sigma_r = (rng.below(500) as f64) * 0.01;
        let n = (rng.below(20) as u32) + 1;

        let mut prev_sd = f64::INFINITY;
        for l in l_seq {
            let est = c128_l_lab_mean(u_cal, Some(8.0), sigma_l, Some(6.0), sigma_r, Some(12.0), l, n)
                .expect("valid C128 inputs");
            assert!(
                est.sd + 1e-12 >= u_cal,
                "PD-175 VIOLATION seed={seed_pd175} case={case_idx} cseed={cseed} \
                 u_cal={u_cal} sigma_l={sigma_l} sigma_r={sigma_r} n={n} L={l} sd={}",
                est.sd
            );
            assert!(
                est.sd <= prev_sd + 1e-12,
                "non-monotone SD in L: seed={seed_pd175} case={case_idx} L={l} sd={} prev={prev_sd}",
                est.sd
            );
            prev_sd = est.sd;
        }
    }

    // Property 2 (No re-add): for random sigma_R >= sigma_r > 0, compiling a MeasurementModel containing
    // Repeatability(sigma_r) + BetweenLab(DecomposedFromReproducibility(sigma_R, sigma_r)) gives variance
    // equal to sigma_R^2 (for n=1, L=1), NEVER sigma_R^2 + sigma_r^2.
    for case_idx in 0..PROPERTY_CASE_COUNT {
        let cseed = case_seed(seed_noreadd, case_idx);
        let mut rng = Rng::new(cseed);
        let sigma_r = ((rng.below(500) as f64) + 1.0) * 0.01;
        let extra = (rng.below(800) as f64) * 0.01;
        let sigma_r_total = sigma_r + extra;

        let decomp = decompose_reproducibility(sigma_r_total, sigma_r, Some(5.0)).expect("decomp");
        let model = MeasurementModel::new(
            EstimandId::from_full_bytes(fs_blake3::hash_bytes(&cseed.to_le_bytes()).0),
            MethodId::new("dma::ASTM_D7028-07").expect("method"),
            Some(LabId::new("lab-1").expect("lab")),
            IndependenceGroupId::new("ils-1").expect("ig"),
            vec![
                UncertaintyComponent::new(
                    ComponentKind::Repeatability,
                    SigmaSource::DirectStdDev {
                        sigma: sigma_r,
                        unit: "K".to_owned(),
                        source_text: "seeded repeatability".to_owned(),
                    },
                    Some(10.0),
                    UncertaintySourceId::new("src.rep").expect("src"),
                    TransferCondition::SameScopeOnly {
                        source_text: "same lab".to_owned(),
                    },
                )
                .expect("rep comp"),
                UncertaintyComponent::new(
                    ComponentKind::BetweenLab,
                    SigmaSource::DecomposedFromReproducibility {
                        sigma_r_total,
                        sigma_repeatability: sigma_r,
                        sigma_between_lab: decomp.sigma_between_lab,
                        unit: "K".to_owned(),
                        source_text: "seeded decomposed sigma_L".to_owned(),
                    },
                    Some(5.0),
                    UncertaintySourceId::new("src.between").expect("src"),
                    TransferCondition::RegisteredTransfer {
                        applicability: "ILS family".to_owned(),
                        source_text: "ILS".to_owned(),
                    },
                )
                .expect("between comp"),
            ],
            ReferenceScope::CrossLab {
                lab_population: "ILS".to_owned(),
            },
            1,
            CalibrationRegime::Controlled {
                source_text: "controlled".to_owned(),
            },
        )
        .expect("model");

        let compiled = model.compile_c128_l_lab_mean(1).expect("compile L=1, n=1");
        let expected_var = sigma_r_total * sigma_r_total;
        let double_counted_var = expected_var + sigma_r * sigma_r;
        assert!(
            (compiled.variance - expected_var).abs() <= 1e-10 * (1.0 + expected_var),
            "NO-READD VIOLATION seed={seed_noreadd} case={case_idx} sigma_R={sigma_r_total} sigma_r={sigma_r} \
             compiled_var={} expected_var={expected_var} double_counted_var={double_counted_var}",
            compiled.variance
        );
        assert!(
            (compiled.variance - double_counted_var).abs() > 0.5 * sigma_r * sigma_r,
            "seed={seed_noreadd} case={case_idx}: compiled variance matched double-counted sigma_R^2 + sigma_r^2"
        );
    }

    let elapsed_ms = t0.elapsed().as_millis() as u64;
    let line = format!(
        "{{\"ts\":\"2026-12-20T02:00:00Z\",\"run\":\"bd-453-02-c128\",\
         \"bead\":\"BD-453.02\",\"journey\":null,\"stage\":\"measurement-model/c128-pd175-no-readd\",\
         \"crate\":\"fchem-specimen\",\"git_rev\":\"51ae946101886eb39008aee1fd6ae2a7cb1530b3\",\
         \"inputs\":{{\"seed\":\"seed:{seed_pd175}\",\"seed_noreadd\":\"b3:{}\",\"case_count\":\"b3:{}\"}},\
         \"outcome\":\"PASS\",\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\
         \"budget\":{{\"wall_s\":{:.3},\"rss_mib\":32,\"cores\":1}},\"elapsed_ms\":{}}}",
        fs_blake3::hash_bytes(format!("seed:{seed_noreadd}").as_bytes()).to_hex(),
        fs_blake3::hash_bytes(PROPERTY_CASE_COUNT.to_string().as_bytes()).to_hex(),
        (elapsed_ms as f64) / 1000.0,
        elapsed_ms,
    );
    assert!(line.contains("\"bead\":\"BD-453.02\""));
    assert!(line.contains("\"crate\":\"fchem-specimen\""));
    if let Ok(path) = std::env::var("FCHEM_BD_453_02_LOG") {
        std::fs::write(path, format!("{line}\n")).expect("write BD-453.02 log");
    }
}
