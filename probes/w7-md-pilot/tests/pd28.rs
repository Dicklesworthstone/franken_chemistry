//! `BD-119.07` CGR-06 two-direction arm: planted `PD-28` pair force violating Newton's third law
//! fails the `ΣF = 0` check, honest engine forces give equal-and-opposite pairs and `ΣF = 0`,
//! 1,000-case seeded property holds, and the probe-local CGR-06 meta-test verifies that BOTH
//! `BD-119.07` (`pd28.rs`) and `BD-119.08` (`integrator_order.rs`) arms exist and are NOT `#[ignore]`d.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::time::Instant;

use w7_md_pilot::b3;
use w7_md_pilot::lj::{BondedTermMask, evaluate_forces, lj_pair_energy_and_f_over_r};
use w7_md_pilot::log::{ProbeLogLine, SplitMix64, maybe_emit_log_line};
use w7_md_pilot::params::{ExecutionPath, TraPpeUaParams};
use w7_md_pilot::system::{
    AlkaneSystem, AlkaneTopology, SiteKind, SystemSpec, TailConvention, min_image_vec,
};

fn trappe_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("trappe_ua.toml")
}

/// Planted test-only `PD-28` pair force evaluator violating Newton's third law (`F_ij != -F_ji`).
///
/// Injects a directional asymmetry `delta_f` on site `i` without the equal-and-opposite reaction
/// on site `j` for every interacting pair within cutoff `r_c`.
fn evaluate_pd28_asymmetric_forces(sys: &AlkaneSystem) -> Vec<[f64; 3]> {
    let mut forces = evaluate_forces(sys, None, BondedTermMask::ALL).forces;
    let n = sys.positions.len();
    let rc = sys.cutoff;
    let rc2 = rc * rc;
    for i in 0..n {
        for j in (i + 1)..n {
            if sys.topology.is_excluded(i, j) {
                continue;
            }
            let d = min_image_vec(sys.positions[i], sys.positions[j], sys.box_dims);
            let r2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            if r2 < rc2 {
                let si = match sys.topology.site_kinds[i] {
                    SiteKind::Ch3 => sys.params.ch3,
                    SiteKind::Ch2 => sys.params.ch2,
                };
                let sj = match sys.topology.site_kinds[j] {
                    SiteKind::Ch3 => sys.params.ch3,
                    SiteKind::Ch2 => sys.params.ch2,
                };
                let (sigma, eps) = TraPpeUaParams::lorentz_berthelot(si, sj);
                let (_, f_over_r) =
                    lj_pair_energy_and_f_over_r(r2, sigma, eps, rc, sys.tail_convention);
                // PD-28 defect: add asymmetric 1% bias to i only (violating F_ji = -F_ij),
                // plus a fixed directional bias 1e-3 so even zero-crossing distances fail ΣF = 0.
                let asym = 0.01 * f_over_r.abs() * r2.sqrt() + 1e-3;
                forces[i][0] += asym;
            }
        }
    }
    forces
}

fn net_force_norm(forces: &[[f64; 3]]) -> f64 {
    let mut s = [0.0; 3];
    for f in forces {
        s[0] += f[0];
        s[1] += f[1];
        s[2] += f[2];
    }
    (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt()
}

fn check_newton3_sum_zero(forces: &[[f64; 3]]) -> Result<f64, f64> {
    let norm = net_force_norm(forces);
    let max_f = forces
        .iter()
        .map(|f| (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt())
        .fold(1.0_f64, f64::max);
    if norm <= 1e-10 * max_f {
        Ok(norm)
    } else {
        Err(norm)
    }
}

/// BD-119.07: Honest `newton3` passes (`ΣF = 0` + equal-and-opposite pair forces); planted
/// `pd28-asymmetric` fails `ΣF = 0`; 1,000-case seeded property confirms both directions hold
/// on every configuration.
#[test]
fn bd_119_07_pd28_planted_fails_and_honest_newton3_passes_1000_seeded() {
    let started = Instant::now();
    let params = TraPpeUaParams::load_from_file(&trappe_fixture_path()).expect("load trappe_ua.toml");

    // Single-pair explicit equal-and-opposite check on honest engine.
    let pair_sys = AlkaneSystem::try_new(
        SystemSpec {
            box_dims: [25.0, 25.0, 25.0],
            cutoff: 10.0,
            tail_convention: Some(TailConvention::AnalyticTail),
            path: ExecutionPath::TestVerification,
        },
        vec![[5.0, 5.0, 5.0], [9.2, 5.8, 5.3]],
        vec![[0.0; 3]; 2],
        AlkaneTopology::linear_alkanes(2, 1),
        params.clone(),
    )
    .expect("two-site pair system");
    let honest_pair = evaluate_forces(&pair_sys, None, BondedTermMask::ALL);
    for a in 0..3 {
        assert!(
            (honest_pair.forces[0][a] + honest_pair.forces[1][a]).abs() < 1e-12,
            "pair force not equal and opposite on axis {a}: F0={:?} F1={:?}",
            honest_pair.forces[0],
            honest_pair.forces[1]
        );
    }
    let honest_norm = check_newton3_sum_zero(&honest_pair.forces)
        .expect("honest newton3 pair force must pass ΣF = 0");

    // Planted PD-28 check on same pair system.
    let planted_forces = evaluate_pd28_asymmetric_forces(&pair_sys);
    let planted_norm = match check_newton3_sum_zero(&planted_forces) {
        Ok(norm) => {
            panic!("planted defect not detected (CGR-06): pd28-asymmetric passed with |ΣF|={norm:.3e}");
        }
        Err(norm) => norm,
    };

    // Emit §56.0 non-journey JSON lines for both fixture directions (PD-28 pair set).
    let planted_line = ProbeLogLine::new("BD-119.07", "pd28-pair-set/planted-pd28-asymmetric", started)
        .input("fixture", params.source_blake3.clone())
        .outcome("FAIL")
        .extra_str("variant", "pd28-asymmetric")
        .extra_raw("sigma_f_norm", format!("{planted_norm:.6e}"))
        .render();
    let honest_line = ProbeLogLine::new("BD-119.07", "pd28-pair-set/honest-newton3", started)
        .input("fixture", params.source_blake3.clone())
        .outcome("PASS")
        .extra_str("variant", "newton3")
        .extra_raw("sigma_f_norm", format!("{honest_norm:.6e}"))
        .render();
    maybe_emit_log_line(&planted_line);
    maybe_emit_log_line(&honest_line);

    // 1,000-case seeded property (§56.0 rule 3):
    // Generator: draws 6-site random periodic boxes (L in [18, 26], rc = 8.5) with guaranteed
    // interacting pairs within rc; verifies honest newton3 passes and planted pd28-asymmetric
    // fails every case.
    const SEED: u64 = 0xBD11_9007_1000_0028;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64::new(SEED);
    let topo = AlkaneTopology::linear_alkanes(6, 1);

    for case in 0..CASES {
        let box_l = rng.range_f64(18.0, 26.0);
        let rc = 8.5;
        let anchor = [
            rng.range_f64(0.0, box_l),
            rng.range_f64(0.0, box_l),
            rng.range_f64(0.0, box_l),
        ];
        // Site 1 placed within [4.0, 6.5] A of site 0 so at least one non-overlapping interacting pair exists.
        let mut pts = vec![
            anchor,
            [
                (anchor[0] + rng.range_f64(4.0, 6.5)).rem_euclid(box_l),
                (anchor[1] + rng.range_f64(-0.5, 0.5)).rem_euclid(box_l),
                (anchor[2] + rng.range_f64(-0.5, 0.5)).rem_euclid(box_l),
            ],
        ];
        for _ in 2..6 {
            pts.push([
                rng.range_f64(0.0, box_l),
                rng.range_f64(0.0, box_l),
                rng.range_f64(0.0, box_l),
            ]);
        }
        let sys = AlkaneSystem::try_new(
            SystemSpec {
                box_dims: [box_l, box_l, box_l],
                cutoff: rc,
                tail_convention: Some(TailConvention::AnalyticTail),
                path: ExecutionPath::TestVerification,
            },
            pts,
            vec![[0.0; 3]; 6],
            topo.clone(),
            params.clone(),
        )
        .unwrap();

        let honest_eval = evaluate_forces(&sys, None, BondedTermMask::ALL);
        if let Err(norm) = check_newton3_sum_zero(&honest_eval.forces) {
            panic!("seed={SEED:#x} case={case} variant=newton3: ΣF={norm:.3e} exceeded tolerance");
        }
        let planted_eval = evaluate_pd28_asymmetric_forces(&sys);
        if let Ok(norm) = check_newton3_sum_zero(&planted_eval) {
            panic!(
                "planted defect not detected (CGR-06): seed={SEED:#x} case={case} variant=pd28-asymmetric passed with |ΣF|={norm:.3e}"
            );
        }
    }

    let prop_line = ProbeLogLine::new("BD-119.07", "pd28-pair-set/property-1000", started)
        .input("fixture", params.source_blake3)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra_str(
            "generator",
            "SplitMix64 6-site periodic boxes L in [18,26], rc=8.5, guaranteed interacting pair",
        )
        .extra_raw("case_count", CASES.to_string())
        .extra_str("seed_hex", &format!("{SEED:#x}"))
        .render();
    maybe_emit_log_line(&prop_line);
}

/// Probe-local CGR-06 meta-test shared by `BD-119.07` and `BD-119.08`:
/// verifies that both CGR-06 two-direction arm files (`tests/pd28.rs` and `tests/integrator_order.rs`)
/// exist, contain their required arm functions, and contain ZERO `#[ignore]` attributes.
#[test]
fn cgr_06_probe_local_arms_registered_and_unignored() {
    let tests_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let required = [
        (
            "pd28.rs",
            "fn bd_119_07_pd28_planted_fails_and_honest_newton3_passes_1000_seeded(",
            "pd28-asymmetric",
            "newton3",
        ),
        (
            "integrator_order.rs",
            "fn bd_119_08_pd10_honest_passes_and_pd23_planted_fails_1000_seeded(",
            "pd23-no-half-kick",
            "pd10-oscillator",
        ),
    ];

    for (file, fn_sig, planted_tag, honest_tag) in required {
        let path = tests_dir.join(file);
        let src = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("CGR-06 meta-test: missing arm file {}: {e}", path.display()));
        assert!(
            src.contains(fn_sig),
            "CGR-06 meta-test: `{file}` missing required arm test `{fn_sig}`"
        );
        assert!(
            src.contains(planted_tag) && src.contains(honest_tag),
            "CGR-06 meta-test: `{file}` must contain both planted (`{planted_tag}`) and honest (`{honest_tag}`) directions"
        );
        // Check actual Rust attribute lines (ignoring doc/comment mentions of `#[ignore]`).
        let has_ignore_attr = src.lines().any(|line| {
            let t = line.trim();
            !t.starts_with("//") && t.starts_with("#[ignore")
        });
        assert!(
            !has_ignore_attr,
            "CGR-06 meta-test: `{file}` contains an #[ignore] attribute on a live arm test"
        );
    }
}
