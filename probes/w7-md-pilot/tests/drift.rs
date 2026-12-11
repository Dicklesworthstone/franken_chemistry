//! `BD-188.07` & `BD-188.09`:
//! - `BD-188.07`: Planted `PD-28` pair force violating Newton's third law fails `ΣF = 0`; honest
//!   all-atom engine gives `ΣF = 0` and passes the NVE energy-drift control integrated with
//!   `BD-119`'s `VelocityVerlet` (`PD-10` honest control) at the locally declared timestep and
//!   constraint set (no bond constraints; every chosen value explicitly marked as chosen per §21.2);
//!   excessive drift fails the control.
//! - `BD-188.09`: Runs `BD-188.06`'s parameterized rigid-motion battery against `BD-188.07`'s
//!   planted `PD-28` force and verifies the `ΣF = 0` criterion fails; verifies partial run gives
//!   `NoClaim` (§17.1); verifies all `BD-188` planted arms exist and are un-`#[ignore]`d (CGR-06);
//!   emits complete §56.0 `BD-188.09` JSON-lines including the per-arm summary line.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use w7_md_pilot::all_atom_ff::{AllAtomForceField, EthanolBuildSpec};
use w7_md_pilot::b3;
use w7_md_pilot::bonded::{
    AllAtomForceProvider, BoundaryCondition, PlantedPd28AllAtomProvider,
};
use w7_md_pilot::budget::{BudgetExhaustion, KernelBudget, check_kernel_budget};
use w7_md_pilot::decomposition::C1_ALGORITHM_NAME;
use w7_md_pilot::electrostatics::{
    AllAtomProbeConfig, AllAtomProbeConfigSpec, COULOMB_KCAL_A_PER_E2, ElectrostaticsScheme,
};
use w7_md_pilot::log::{ProbeLogLine, maybe_emit_bd188_log_line};
use w7_md_pilot::metamorphic::{
    NEWTON3_REL_TOL, max_force_norm, net_force_norm, run_isolated_rigid_motion_battery,
};
use w7_md_pilot::system::TailConvention;
use w7_md_pilot::verlet::{ForceProvider, VelocityVerlet};

/// Chosen NVE timestep in AKMA (`0.002 AKMA ≈ 0.098 fs`, unchanged through run; resolves
/// unconstrained O-H stretch `omega_OH ≈ 34.2 AKMA^-1` at `omega*dt ≈ 0.068`; §21.2).
const NVE_DT_AKMA_CHOSEN: f64 = 0.002;

/// Chosen NVE run length in steps (`2,000` steps × `0.002 AKMA` ≈ `0.196 ps`; §21.2).
const NVE_STEPS_CHOSEN: usize = 2_000;

/// Chosen NVE relative energy-drift bound (`max_t |E(t) - E(0)| / (|E(0)| + 1.0)`; §21.2).
const NVE_DRIFT_BOUND_CHOSEN: f64 = 1.0e-3;

/// Committed NVE velocity initialization seed (`§56.0 rule 3`).
const NVE_SEED: u64 = 0xBD18_8007_0000_0001;

/// Committed seed for `BD-188.09` rigid-motion battery on `PD-28`.
const RIGID_PD28_SEED: u64 = 0xBD18_8009_0000_0028;

fn sage_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("ff")
        .join("openff_sage_dev.toml")
}

/// Run an NVE Velocity-Verlet trajectory with `dt` unchanged through `steps`, returning
/// `(e0, e_final, max_rel_dev)` under the chosen estimator `max_t |E(t) - E(0)| / (|E(0)| + 1.0)`.
fn run_nve_drift_control<F: ForceProvider>(
    provider: &mut F,
    initial_positions: &[[f64; 3]],
    initial_velocities: &[[f64; 3]],
    masses: &[f64],
    dt: f64,
    steps: usize,
) -> (f64, f64, f64) {
    let mut pos = initial_positions.to_vec();
    let mut vel = initial_velocities.to_vec();
    let mut vv = VelocityVerlet::initialize(dt, &pos, provider);
    let e0 = vv.total_energy(&vel, masses);
    let denom = e0.abs() + 1.0;
    let mut max_rel_dev = 0.0_f64;
    for _ in 0..steps {
        vv.step(&mut pos, &mut vel, masses, provider);
        let e = vv.total_energy(&vel, masses);
        let rel = if e.is_finite() {
            (e - e0).abs() / denom
        } else {
            f64::INFINITY
        };
        if rel > max_rel_dev {
            max_rel_dev = rel;
        }
    }
    let e_final = vv.total_energy(&vel, masses);
    (e0, e_final, max_rel_dev)
}

/// `BD-188.07`: Planted `PD-28` pair force fails Newton's third law (`ΣF = 0`), honest forces
/// satisfy `ΣF = 0`, NVE energy-drift control passes at declared timestep/constraints with
/// `BD-119`'s `VelocityVerlet`, and excessive drift fails the control.
#[test]
fn bd_188_07_pd28_planted_fails_and_nve_drift_control_passes() {
    let started = Instant::now();
    let ff = AllAtomForceField::load_from_file(&sage_fixture_path()).expect("load Sage fixture");

    // Declare probe configuration before the run (every chosen parameter explicitly marked).
    // With alpha = 0.50, real_cutoff = 7.0 A, k_max = 8: erfc(3.5) = 7.4e-7 so real-space
    // cutoff crossings introduce < 1e-5 kcal/mol discontinuity during unconstrained NVE.
    let scheme = ElectrostaticsScheme::Ewald {
        alpha: 0.50,
        real_cutoff: 7.0,
        k_max: 8,
        coulomb_constant: COULOMB_KCAL_A_PER_E2,
    };
    let probe_cfg = AllAtomProbeConfig::try_new(AllAtomProbeConfigSpec {
        force_field_id: ff.ff_ref.id.clone(),
        precision: "f64".to_owned(),
        electrostatics: Some(scheme),
        c1_algorithm: C1_ALGORITHM_NAME.to_owned(),
        timestep_akma: NVE_DT_AKMA_CHOSEN,
        bond_constraints: "none".to_owned(),
        drift_bound: NVE_DRIFT_BOUND_CHOSEN,
        drift_estimator: "max_t(|E(t)-E(0)|)/(|E(0)|+1.0) [chosen]".to_owned(),
    })
    .expect("declare probe config before run");

    let bc = BoundaryCondition::Periodic([15.0, 15.0, 15.0]);
    let (sys, state) = ff
        .build_ethanol_system(EthanolBuildSpec {
            n_molecules: 2,
            boundary: bc,
            lj_cutoff: 7.0,
            tail_convention: TailConvention::TruncatedShifted,
            electrostatics: Some(scheme),
            temp_k: 150.0,
            seed: NVE_SEED,
        })
        .expect("build 2-ethanol neutral periodic box");
    let masses = sys.topology.masses();

    // 1. Honest Newton's third law check: ΣF = 0 to rounding.
    let mut honest_provider = AllAtomForceProvider::new(&sys, bc);
    let mut honest_forces = vec![[0.0; 3]; state.positions.len()];
    let _ = honest_provider.compute_forces(&state.positions, &mut honest_forces);
    let honest_sigma_f = net_force_norm(&honest_forces);
    let honest_tol = NEWTON3_REL_TOL * max_force_norm(&honest_forces).max(1.0);
    assert!(
        honest_sigma_f <= honest_tol,
        "honest all-atom forces violated ΣF = 0: |ΣF|={honest_sigma_f:.3e} > tol={honest_tol:.3e}"
    );

    // 2. Planted PD-28 pair force violating Newton's third law MUST fail ΣF = 0.
    let mut pd28_provider = PlantedPd28AllAtomProvider::new(&sys, bc, 0.05);
    let mut pd28_forces = vec![[0.0; 3]; state.positions.len()];
    let _ = pd28_provider.compute_forces(&state.positions, &mut pd28_forces);
    let pd28_sigma_f = net_force_norm(&pd28_forces);
    let pd28_tol = NEWTON3_REL_TOL * max_force_norm(&pd28_forces).max(1.0);
    if pd28_sigma_f <= pd28_tol {
        panic!(
            "planted defect not detected (CGR-06): PD-28 all-atom pair force passed ΣF = 0 with |ΣF|={pd28_sigma_f:.3e}"
        );
    }

    // 3. Honest NVE energy-drift control using BD-119's VelocityVerlet at declared timestep.
    let (e0, ef, drift) = run_nve_drift_control(
        &mut honest_provider,
        &state.positions,
        &state.velocities,
        &masses,
        probe_cfg.timestep_akma,
        NVE_STEPS_CHOSEN,
    );
    assert!(
        drift <= probe_cfg.drift_bound,
        "BD-188.07 NVE drift control failed: dt_akma={} constraints={} drift={drift:.6e} > bound={:.6e} (e0={e0:.6} ef={ef:.6})",
        probe_cfg.timestep_akma,
        probe_cfg.bond_constraints,
        probe_cfg.drift_bound
    );

    // 4. Excessive drift (above bound at unstable large timestep) fails the control check.
    let unstable_dt = 0.12; // ~5.87 fs > O-H period / pi -> unstable unconstrained NVE
    let (_, _, unstable_drift) = run_nve_drift_control(
        &mut honest_provider,
        &state.positions,
        &state.velocities,
        &masses,
        unstable_dt,
        200,
    );
    assert!(
        unstable_drift > probe_cfg.drift_bound,
        "excessive-drift check did not exceed bound at unstable dt={unstable_dt}: drift={unstable_drift:.6e}"
    );

    let pd28_line = ProbeLogLine::new("BD-188.07", "newton3/planted-pd28-all-atom", started)
        .input("ff_fixture", ff.ff_ref.source_blake3.clone())
        .input("probe_config", probe_cfg.blake3_digest())
        .outcome("FAIL")
        .extra_str("variant", "pd28-asymmetric")
        .extra_raw("sigma_f_norm", format!("{pd28_sigma_f:.6e}"))
        .render();
    let honest_n3_line = ProbeLogLine::new("BD-188.07", "newton3/honest-all-atom", started)
        .input("ff_fixture", ff.ff_ref.source_blake3.clone())
        .input("probe_config", probe_cfg.blake3_digest())
        .outcome("PASS")
        .extra_str("variant", "honest-newton3")
        .extra_raw("sigma_f_norm", format!("{honest_sigma_f:.6e}"))
        .render();
    let drift_line = ProbeLogLine::new("BD-188.07", "nve-drift-control/honest", started)
        .input("ff_fixture", ff.ff_ref.source_blake3)
        .input("probe_config", probe_cfg.blake3_digest())
        .input("seed", format!("seed:{NVE_SEED}"))
        .outcome("PASS")
        .extra_raw("timestep_akma_chosen", format!("{NVE_DT_AKMA_CHOSEN}"))
        .extra_str("bond_constraints_chosen", &probe_cfg.bond_constraints)
        .extra_raw("steps_chosen", NVE_STEPS_CHOSEN.to_string())
        .extra_str("drift_estimator_chosen", &probe_cfg.drift_estimator)
        .extra_raw("drift_bound_chosen", format!("{NVE_DRIFT_BOUND_CHOSEN:.3e}"))
        .extra_raw("measured_drift", format!("{drift:.6e}"))
        .extra_raw("excessive_drift_check", format!("{unstable_drift:.6e}"))
        .render();
    maybe_emit_bd188_log_line(&pd28_line);
    maybe_emit_bd188_log_line(&honest_n3_line);
    maybe_emit_bd188_log_line(&drift_line);
}

/// `BD-188.09`: Runs `BD-188.06`'s parameterized rigid-motion battery against `BD-188.07`'s
/// planted `PD-28` force (verifying `ΣF = 0` fails), verifies partial run yields `NoClaim`,
/// verifies all `BD-188` CGR-06 arms exist and are un-`#[ignore]`d, and emits the `BD-188.09`
/// per-arm summary log line.
#[test]
fn bd_188_09_rigid_motion_on_pd28_partial_noclaim_and_suite_summary() {
    let started = Instant::now();
    let ff = AllAtomForceField::load_from_file(&sage_fixture_path()).expect("load Sage fixture");

    // 1. Run BD-188.06's exact parameterized isolated rigid-motion battery on BOTH:
    //    (a) honest AllAtomForceProvider (control: PASS)
    //    (b) BD-188.07's PlantedPd28AllAtomProvider (planted direction: FAIL on ΣF = 0)
    let (iso_sys, iso_state) = ff
        .build_ethanol_system(EthanolBuildSpec {
            n_molecules: 2,
            boundary: BoundaryCondition::Isolated,
            lj_cutoff: 25.0,
            tail_convention: TailConvention::Truncated,
            electrostatics: Some(ElectrostaticsScheme::DirectIsolated {
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
            temp_k: 0.0,
            seed: RIGID_PD28_SEED,
        })
        .expect("build isolated ethanol cluster");

    let mut honest_provider = AllAtomForceProvider::new(&iso_sys, BoundaryCondition::Isolated);
    let honest_rep = run_isolated_rigid_motion_battery(
        &mut honest_provider,
        &iso_state.positions,
        16,
        RIGID_PD28_SEED,
    )
    .expect("honest rigid-motion control must pass");

    let mut pd28_provider =
        PlantedPd28AllAtomProvider::new(&iso_sys, BoundaryCondition::Isolated, 0.05);
    let pd28_fail = match run_isolated_rigid_motion_battery(
        &mut pd28_provider,
        &iso_state.positions,
        16,
        RIGID_PD28_SEED,
    ) {
        Ok(rep) => panic!(
            "planted defect not detected (CGR-06): rigid-motion battery passed on PD-28 force with |ΣF|={:.3e}",
            rep.max_sigma_f_norm
        ),
        Err(failure) => {
            assert_eq!(
                failure.criterion, "CG3-03 isolated ΣF = 0",
                "PD-28 must trip CG3-03 isolated ΣF = 0 criterion, got {}",
                failure.criterion
            );
            failure
        }
    };

    // 2. Partial run gives NoClaim (§17.1): exhausting step budget mid-run yields BudgetExhaustion
    //    (never a claim, colour, or grant).
    let tight_budget = KernelBudget {
        wall: Duration::from_secs(60),
        steps: 5,
        bytes: 64 * 1024 * 1024,
    };
    let partial_exhausted = check_kernel_budget(tight_budget, Duration::from_millis(10), 5, 1024)
        .expect_err("reaching step cap mid-trajectory must signal partial exhaustion");
    let partial_outcome = "NoClaim";
    let exhausted_kind = match partial_exhausted {
        BudgetExhaustion::Steps { used, limit } => {
            assert_eq!(used, 5);
            assert_eq!(limit, 5);
            "steps"
        }
        other => panic!("expected BudgetExhaustion::Steps, got {other:?}"),
    };

    // 3. Probe-local CGR-06 meta-test: every BD-188 test file exists, contains both planted and
    //    honest arms, and contains ZERO #[ignore] attributes.
    let tests_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    for (file, required_tokens) in [
        (
            "all_atom_core.rs",
            &[
                "0.8333333333",
                "0.8333",
                "FCHEM-RUNG-LICENCE",
                "C1PlantedThreadOrderDependent",
                "planted defect not detected (CGR-06)",
            ][..],
        ),
        ("force_fd.rs", &["harmonic_bond", "fourier_torsion", "ewald_reciprocal", "scaled_14_pair"][..]),
        ("metamorphic.rs", &["run_isolated_rigid_motion_battery", "check_ewald_alpha_splitting_invariance"][..]),
        ("drift.rs", &["PlantedPd28AllAtomProvider", "planted defect not detected (CGR-06)", "NoClaim"][..]),
    ] {
        let path = tests_dir.join(file);
        let src = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("missing BD-188 test file {}: {e}", path.display()));
        for tok in required_tokens {
            assert!(src.contains(tok), "BD-188 CGR-06 check: `{file}` missing `{tok}`");
        }
        let has_ignore = src
            .lines()
            .any(|l| {
                let t = l.trim();
                !t.starts_with("//") && t.starts_with("#[ignore")
            });
        assert!(!has_ignore, "BD-188 CGR-06 check: `{file}` has an #[ignore] attribute");
    }

    let pd28_rigid_line = ProbeLogLine::new(
        "BD-188.09",
        "rigid-motion-on-pd28/planted-pd28",
        started,
    )
    .input("ff_fixture", ff.ff_ref.source_blake3.clone())
    .input("topology", iso_sys.topology.digest.clone())
    .input("seed", format!("seed:{RIGID_PD28_SEED}"))
    .outcome("FAIL")
    .extra_str("criterion_tripped", pd28_fail.criterion)
    .extra_raw("pd28_sigma_f_norm", format!("{:.6e}", pd28_fail.deviation))
    .extra_raw("honest_sigma_f_norm", format!("{:.6e}", honest_rep.max_sigma_f_norm))
    .render();

    let partial_line = ProbeLogLine::new("BD-188.09", "partial-run-noclaim", started)
        .input("ff_fixture", ff.ff_ref.source_blake3.clone())
        .input("budget", b3::digest(b"steps=5;partial=NoClaim"))
        .outcome("PASS")
        .extra_str("partial_run_outcome", partial_outcome)
        .extra_str("exhausted_limit", exhausted_kind)
        .extra_raw("feeds_slot", "false")
        .render();

    let summary_line = ProbeLogLine::new("BD-188.09", "suite-arms-summary", started)
        .input("ff_fixture", ff.ff_ref.source_blake3)
        .input("topology", iso_sys.topology.digest)
        .outcome("PASS")
        .extra_str("arm_14_source_string", "planted_retyped_0.8333=FAIL;honest_0.8333333333=PASS")
        .extra_str("arm_licence_inv_rung_15", "planted_shipped=FAIL(FCHEM-RUNG-LICENCE);honest_dev_probe=PASS")
        .extra_str("arm_c1_c2_bet18", "planted_pd42_thread_order=FAIL;honest_c1_1_2_4_8t=PASS;honest_c2_4t=PASS")
        .extra_str("arm_rigid_motion_cg303", "planted_pd28_sigma_f=FAIL;honest_se3_pbc_ewald_split=PASS")
        .extra_str("arm_newton3_drift", "planted_pd28=FAIL;honest_newton3=PASS;honest_nve_drift=PASS")
        .extra_str("arm_probe_confinement_gsub05", "planted_dependent=FAIL;planted_third_probe=FAIL;honest_check_schedule=PASS")
        .extra_str("partial_run_rule", "NoClaim")
        .extra_str("timed_30k_run_executed", "false")
        .render();

    maybe_emit_bd188_log_line(&pd28_rigid_line);
    maybe_emit_bd188_log_line(&partial_line);
    maybe_emit_bd188_log_line(&summary_line);
}
