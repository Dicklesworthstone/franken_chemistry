//! Integration, property, and metamorphic test suite for `BD-402.01`, `BD-402.02`, `BD-402.03`,
//! and `BD-402.04` (`probes/w7-md-pilot/`; plan §17.1, §17.3, §48.5 `G-VV-CG2-61`, §56.0).
//!
//! Covers:
//! - `BD-402.01`: Bussi CSVR thermostat on harmonic oscillator (KE mean, KE variance, KE Gamma CDF,
//!   Gaussian configurational distribution at frozen `α = 0.01`, `Unverified` status, bitwise
//!   `MdCheckpoint` round-trip, deterministic seeded liveness).
//! - `BD-402.02`: Isotropic MC barostat with `N·ln(V'/V)` Jacobian and exact Hastings ratio on
//!   ideal gas (`⟨V⟩ = (N+1)k_BT/P`, `Var(V) = (N+1)(k_BT/P)^2`, `Gamma(N+1, k_BT/P)` at `α = 0.01`,
//!   fixed-pair detailed balance across `ln-V` / `linear-V` / `biased-ln-V`, bitwise checkpoint
//!   round-trip, deterministic seeded liveness, doubling-`P` halves-`⟨V⟩` metamorphic).
//! - `BD-402.03`: Frozen `α = 0.01`, Geyer IPS `n_eff` from measured autocorrelation, power-0.9
//!   variance-ratio planner (`ratio 0.8 -> n_eff = 537 ≈ 540`), raw-count rejection, underpowered
//!   reporting (`Underpowered`, never `Pass`), and 1,000-case seeded AR(1) property (`n = 10^6`,
//!   `φ ~ U[0, 0.8]`, `<= 10%` error per case, parallelized across `<= 8` threads per RULE 1.1).
//! - `BD-402.04`: Pilot receipt writer and schema check (all 15 §56.0 fields + `sampler`, `seed`,
//!   `statistic`, `n_eff`; `convention` and `seeds` recorded once per receipt; deterministic modulo
//!   `ts`/`run`/`elapsed_ms`/`budget`; negative missing-field diagnostics).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::time::Instant;

use w7_md_pilot::b3;
use w7_md_pilot::checkpoint::MdCheckpoint;
use w7_md_pilot::csvr::{
    BussiCsvrThermostat, ConventionVector, HarmonicEnsemblePotential, SamplerStatus,
    draw_standard_normal, run_harmonic_csvr,
};
use w7_md_pilot::ensemble_stats::{
    ALPHA, DEFAULT_POWER, StatOutcome, StatsError, TargetCdf, VarianceTestSide,
    estimate_autocorr_n_eff, reject_raw_sample_count, required_n_eff_for_variance_ratio,
    test_distribution_ks, test_mean, test_variance_ratio,
};
use w7_md_pilot::log::{ProbeLogLine, SplitMix64};
use w7_md_pilot::mc_barostat::{McBarostat, ProposalMode, run_ideal_gas_npt};
use w7_md_pilot::receipt::{
    PerSeedReceiptRow, PilotReceipt, strip_volatile_receipt_fields, validate_receipt_jsonl,
};

fn emit_bd402_log(line: &str) {
    // Always verify non-empty valid JSON object shape even when log emission is disabled.
    assert!(
        line.starts_with('{') && line.ends_with('}') && line.contains("\"journey\":null"),
        "malformed §56.0 probe log line: {line}"
    );
    if std::env::var("FCHEM_BD402_EMIT_LOGS").as_deref() == Ok("1") {
        println!("FCHEM_BD402_LOG:{line}");
    }
}

/// `BD-402.01`: Bussi CSVR thermostat on harmonic oscillator — KE mean `(N_f/2)k_BT`, KE variance
/// `(N_f/2)(k_BT)^2`, Gaussian configurational distribution at frozen `α = 0.01`, `Unverified`
/// status, bitwise checkpoint round-trip, and deterministic seeded liveness.
#[test]
fn bd_402_01_bussi_csvr_harmonic_oscillator_checkpoint_and_liveness() {
    let started = Instant::now();
    let conv = ConventionVector::pilot_harmonic_csvr();
    let conv_digest = conv.digest();

    // 1. 1D harmonic oscillator (N_f = 1, m = 1, omega = 1, k_BT = 1, tau = 0.5, dt = 0.05):
    //    Single oscillator couples directly to CSVR on timescale tau = 0.5 << pi/(2*omega),
    //    making both canonical kinetic energy K ~ Gamma(0.5, k_BT) and Gaussian configurational
    //    distribution q ~ N(0, k_BT / (m * omega^2)) rapidly ergodic.
    let pot_1d = HarmonicEnsemblePotential {
        mass: 1.0,
        omega: 1.0,
        active_dims: 1,
        freq_spread: 0.0,
    };
    let seed_1d: u64 = 0xbd40_2001_0000_001d;
    let mut thermo_1d =
        BussiCsvrThermostat::try_new(1, conv.target_k_bt, conv.thermostat_tau, conv.dt, seed_1d)
            .expect("1D CSVR");
    assert_eq!(
        thermo_1d.status,
        SamplerStatus::Unverified,
        "Bussi CSVR must stay Unverified until BD-402.09"
    );
    let traj_1d = run_harmonic_csvr(pot_1d, 1, &mut thermo_1d, 4_000, 180_000, 2, None);

    let ke_1d_mean = test_mean(&traj_1d.kinetic_energies, thermo_1d.expected_ke_mean(), 540)
        .expect("1D KE mean");
    let ke_1d_var = test_variance_ratio(
        &traj_1d.kinetic_energies,
        thermo_1d.expected_ke_variance(),
        0.8,
        DEFAULT_POWER,
        VarianceTestSide::OneSided,
        thermo_1d.expected_ke_excess_kurtosis(),
    )
    .expect("1D KE var");
    let ke_1d_ks = test_distribution_ks(
        &traj_1d.kinetic_energies,
        TargetCdf::Gamma {
            shape: 0.5,
            scale: conv.target_k_bt,
        },
        540,
    )
    .expect("1D KE Gamma(0.5, 1) KS");
    assert_eq!(
        ke_1d_mean.outcome,
        StatOutcome::Pass,
        "BD-402.01 1D KE mean failed: seed={seed_1d:#x} expected_mean={} measured_mean={} n_eff={} p={}",
        thermo_1d.expected_ke_mean(),
        ke_1d_mean.measured_mean,
        ke_1d_mean.n_eff,
        ke_1d_mean.p_value
    );
    assert_eq!(
        ke_1d_var.outcome,
        StatOutcome::Pass,
        "BD-402.01 1D KE variance failed: seed={seed_1d:#x} expected_var={} measured_var={} n_eff={} req={} p={}",
        thermo_1d.expected_ke_variance(),
        ke_1d_var.measured_variance,
        ke_1d_var.n_eff,
        ke_1d_var.required_n_eff,
        ke_1d_var.p_value
    );
    assert_eq!(
        ke_1d_ks.outcome,
        StatOutcome::Pass,
        "BD-402.01 1D KE Gamma KS failed: seed={seed_1d:#x} ks_d={} p={} n_eff={}",
        ke_1d_ks.ks_d,
        ke_1d_ks.p_value,
        ke_1d_ks.n_eff
    );

    let sigma_q = pot_1d.canonical_position_std(conv.target_k_bt);
    let q_mean = test_mean(&traj_1d.positions_x0, 0.0, 540).expect("1D q mean test");
    let q_var = test_variance_ratio(
        &traj_1d.positions_x0,
        sigma_q * sigma_q,
        0.8,
        DEFAULT_POWER,
        VarianceTestSide::TwoSided,
        0.0,
    )
    .expect("1D q variance test");
    let q_ks = test_distribution_ks(
        &traj_1d.positions_x0,
        TargetCdf::Normal {
            mean: 0.0,
            std_dev: sigma_q,
        },
        540,
    )
    .expect("1D q Gaussian KS test");
    assert_eq!(
        q_mean.outcome,
        StatOutcome::Pass,
        "BD-402.01 1D q mean failed: seed={seed_1d:#x} measured={} n_eff={} p={}",
        q_mean.measured_mean,
        q_mean.n_eff,
        q_mean.p_value
    );
    assert_eq!(
        q_var.outcome,
        StatOutcome::Pass,
        "BD-402.01 1D q variance failed: seed={seed_1d:#x} expected={} measured={} n_eff={} p={}",
        sigma_q * sigma_q,
        q_var.measured_variance,
        q_var.n_eff,
        q_var.p_value
    );
    assert_eq!(
        q_ks.outcome,
        StatOutcome::Pass,
        "BD-402.01 1D q Gaussian KS failed: seed={seed_1d:#x} ks_d={} p={} n_eff={}",
        q_ks.ks_d,
        q_ks.p_value,
        q_ks.n_eff
    );

    // 2. Multi-DOF harmonic ensemble (N_f = 10): exact total kinetic-energy mean (N_f/2)k_BT,
    //    variance (N_f/2)(k_BT)^2, and Gamma(N_f/2, k_BT) distribution at frozen alpha = 0.01.
    let n_osc = 10usize;
    let pot = HarmonicEnsemblePotential {
        mass: 1.0,
        omega: 1.0,
        active_dims: 1,
        freq_spread: 0.073,
    };
    let seed: u64 = 0xbd40_2001_0000_0001;
    let mut thermo = BussiCsvrThermostat::try_new(
        n_osc,
        conv.target_k_bt,
        conv.thermostat_tau,
        conv.dt,
        seed,
    )
    .expect("valid Bussi CSVR config");
    assert_eq!(
        thermo.status,
        SamplerStatus::Unverified,
        "Bussi CSVR must stay Unverified until BD-402.09"
    );

    let traj = run_harmonic_csvr(pot, n_osc, &mut thermo, 5_000, 120_000, 2, None);

    let exp_ke_mean = thermo.expected_ke_mean();
    let exp_ke_var = thermo.expected_ke_variance();
    let ke_kurt = thermo.expected_ke_excess_kurtosis();

    let ke_mean = test_mean(&traj.kinetic_energies, exp_ke_mean, 540).expect("KE mean test");
    assert_eq!(
        ke_mean.outcome,
        StatOutcome::Pass,
        "BD-402.01 KE mean failed: seed={seed:#x} expected_mean={exp_ke_mean} measured_mean={} expected_var={exp_ke_var} measured_var={} n_eff={} p={}",
        ke_mean.measured_mean,
        ke_mean.sample_variance,
        ke_mean.n_eff,
        ke_mean.p_value
    );

    let ke_var = test_variance_ratio(
        &traj.kinetic_energies,
        exp_ke_var,
        0.8,
        DEFAULT_POWER,
        VarianceTestSide::OneSided,
        ke_kurt,
    )
    .expect("KE variance test");
    assert_eq!(
        ke_var.outcome,
        StatOutcome::Pass,
        "BD-402.01 KE variance failed: seed={seed:#x} expected_mean={exp_ke_mean} measured_mean={} expected_var={exp_ke_var} measured_var={} n_eff={} required_n_eff={} p={}",
        ke_mean.measured_mean,
        ke_var.measured_variance,
        ke_var.n_eff,
        ke_var.required_n_eff,
        ke_var.p_value
    );

    let ke_ks = test_distribution_ks(
        &traj.kinetic_energies,
        TargetCdf::Gamma {
            shape: 0.5 * (n_osc as f64),
            scale: conv.target_k_bt,
        },
        540,
    )
    .expect("KE Gamma KS test");
    assert_eq!(
        ke_ks.outcome,
        StatOutcome::Pass,
        "BD-402.01 KE Gamma distribution failed: seed={seed:#x} ks_d={} p={} n_eff={}",
        ke_ks.ks_d,
        ke_ks.p_value,
        ke_ks.n_eff
    );

    // Checkpoint round-trip bit-for-bit test (BD-402.01).
    let ck_seed: u64 = 0xbd40_2001_cccc_0001;
    let mut t_full = BussiCsvrThermostat::try_new(n_osc, 1.0, 0.5, 0.05, ck_seed).expect("full");
    let full = run_harmonic_csvr(pot, n_osc, &mut t_full, 0, 2_000, 1, None);

    let mut t_part = BussiCsvrThermostat::try_new(n_osc, 1.0, 0.5, 0.05, ck_seed).expect("part");
    let first_half = run_harmonic_csvr(pot, n_osc, &mut t_part, 0, 1_000, 1, None);
    let raw_bytes = first_half.final_checkpoint.to_bytes();
    let decoded = MdCheckpoint::from_bytes(&raw_bytes).expect("checkpoint round-trip decode");
    assert_eq!(decoded, first_half.final_checkpoint);

    let mut t_resumed =
        BussiCsvrThermostat::try_new(n_osc, 1.0, 0.5, 0.05, 999_999).expect("resumed");
    let second_half = run_harmonic_csvr(pot, n_osc, &mut t_resumed, 0, 1_000, 1, Some(&decoded));
    assert_eq!(second_half.final_checkpoint, full.final_checkpoint);
    assert_eq!(
        second_half.kinetic_energies.len(),
        1_000,
        "resumed length matches second half"
    );
    for (idx, (&a, &b)) in second_half
        .kinetic_energies
        .iter()
        .zip(full.kinetic_energies[1_000..].iter())
        .enumerate()
    {
        assert_eq!(
            a.to_bits(),
            b.to_bits(),
            "checkpoint resume diverged at step {idx}: resumed={a} full={b}"
        );
    }

    // Deterministic seeded liveness: exact bit-for-bit reproducibility from fixed seed.
    let mut t_det_a = BussiCsvrThermostat::try_new(n_osc, 1.0, 0.5, 0.05, seed).expect("det a");
    let mut t_det_b = BussiCsvrThermostat::try_new(n_osc, 1.0, 0.5, 0.05, seed).expect("det b");
    let det_a = run_harmonic_csvr(pot, n_osc, &mut t_det_a, 500, 2_000, 1, None);
    let det_b = run_harmonic_csvr(pot, n_osc, &mut t_det_b, 500, 2_000, 1, None);
    assert_eq!(
        det_a.final_checkpoint.digest(),
        det_b.final_checkpoint.digest(),
        "seeded fixture liveness must reproduce bit-for-bit"
    );
    assert_eq!(
        det_a.kinetic_energies.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        det_b.kinetic_energies.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    );

    let line = ProbeLogLine::new("BD-402.01", "cg2-61/harmonic-oscillator-csvr", started)
        .input("convention", conv_digest)
        .input("seed", format!("seed:{seed}"))
        .input("checkpoint", full.final_checkpoint.digest())
        .extra_str("sampler", "Bussi-CSVR")
        .extra_str("sampler_status", thermo.status.as_str())
        .extra_raw("seed", seed.to_string())
        .extra_raw("statistic", format!("{:.12}", ke_var.variance_ratio))
        .extra_raw("n_eff", format!("{:.6}", ke_var.n_eff))
        .extra_raw("ke_mean", format!("{:.6}", ke_mean.measured_mean))
        .extra_raw("ke_var", format!("{:.6}", ke_var.measured_variance))
        .extra_raw("q_ks_p", format!("{:.6}", q_ks.p_value))
        .render();
    emit_bd402_log(&line);
}

/// `BD-402.02`: Monte Carlo isotropic barostat with exact `N·ln(V'/V)` Jacobian and Hastings ratio:
/// ideal-gas `⟨V⟩ = (N+1)k_BT/P` and `Var(V) = (N+1)(k_BT/P)^2` at `α = 0.01`, exact fixed-pair
/// detailed balance across all proposal modes, checkpoint round-trip, deterministic seeded liveness,
/// and doubling-`P` metamorphic check.
#[test]
fn bd_402_02_mc_barostat_ideal_gas_detailed_balance_checkpoint_and_pressure_metamorphic() {
    let started = Instant::now();
    let n_particles = 100usize;
    let k_bt = 1.0_f64;
    let pressure = 1.0_f64;
    let conv = ConventionVector::pilot_ideal_gas_barostat(pressure);
    let conv_digest = conv.digest();

    // 1. Default ln-V proposal on ideal gas (N = 100, k_BT = 1, P = 1 -> <V> = 101, Var = 101).
    let seed: u64 = 0xbd40_2002_0000_0001;
    let mut baro = McBarostat::try_new(
        k_bt,
        pressure,
        ProposalMode::LogVolume {
            max_delta_ln_v: 0.25,
        },
        1,
        seed,
    )
    .expect("valid MC barostat");
    assert_eq!(
        baro.status,
        SamplerStatus::Unverified,
        "MC barostat must stay Unverified until BD-402.09"
    );

    let traj = run_ideal_gas_npt(n_particles, &mut baro, 2_000, 120_000, 2, None);
    let exp_v_mean = baro.ideal_gas_expected_mean(n_particles);
    let exp_v_var = baro.ideal_gas_expected_variance(n_particles);
    let v_kurt = McBarostat::ideal_gas_excess_kurtosis(n_particles);
    assert!((exp_v_mean - 101.0).abs() < 1e-12);
    assert!((exp_v_var - 101.0).abs() < 1e-12);

    let v_mean = test_mean(&traj.volumes, exp_v_mean, 540).expect("V mean test");
    assert_eq!(
        v_mean.outcome,
        StatOutcome::Pass,
        "BD-402.02 ideal-gas <V> failed: N={n_particles} P={pressure} k_BT={k_bt} expected_mean={exp_v_mean} measured_mean={} expected_var={exp_v_var} measured_var={} n_eff={} seed={seed:#x}",
        v_mean.measured_mean,
        v_mean.sample_variance,
        v_mean.n_eff
    );
    let v_var = test_variance_ratio(
        &traj.volumes,
        exp_v_var,
        0.8,
        DEFAULT_POWER,
        VarianceTestSide::TwoSided,
        v_kurt,
    )
    .expect("V variance test");
    assert_eq!(
        v_var.outcome,
        StatOutcome::Pass,
        "BD-402.02 ideal-gas Var(V) failed: N={n_particles} P={pressure} k_BT={k_bt} expected_mean={exp_v_mean} measured_mean={} expected_var={exp_v_var} measured_var={} n_eff={} seed={seed:#x} p={}",
        v_mean.measured_mean,
        v_var.measured_variance,
        v_var.n_eff,
        v_var.p_value
    );
    let v_ks = test_distribution_ks(
        &traj.volumes,
        TargetCdf::Gamma {
            shape: (n_particles + 1) as f64,
            scale: k_bt / pressure,
        },
        540,
    )
    .expect("V Gamma KS test");
    assert_eq!(
        v_ks.outcome,
        StatOutcome::Pass,
        "BD-402.02 ideal-gas Gamma(N+1, k_BT/P) KS failed: N={n_particles} P={pressure} k_BT={k_bt} ks_d={} p={} n_eff={} seed={seed:#x}",
        v_ks.ks_d,
        v_ks.p_value,
        v_ks.n_eff
    );

    // 2. Strictly asymmetric proposal (BiasedLogNormal with bias = +0.08, sigma = 0.20) must ALSO
    //    reproduce exact <V> = 101 and Var(V) = 101 because it includes the exact Hastings ratio!
    let asym_seed: u64 = 0xbd40_2002_a500_0002;
    let mut baro_asym = McBarostat::try_new(
        k_bt,
        pressure,
        ProposalMode::BiasedLogNormal {
            bias: 0.08,
            sigma: 0.20,
        },
        1,
        asym_seed,
    )
    .expect("asymmetric barostat");
    let traj_asym = run_ideal_gas_npt(n_particles, &mut baro_asym, 3_000, 140_000, 2, None);
    let asym_mean = test_mean(&traj_asym.volumes, exp_v_mean, 540).expect("asym mean");
    let asym_var = test_variance_ratio(
        &traj_asym.volumes,
        exp_v_var,
        0.8,
        DEFAULT_POWER,
        VarianceTestSide::TwoSided,
        v_kurt,
    )
    .expect("asym var");
    assert_eq!(
        asym_mean.outcome,
        StatOutcome::Pass,
        "asymmetric proposal with exact Hastings ratio failed mean: measured={} n_eff={}",
        asym_mean.measured_mean,
        asym_mean.n_eff
    );
    assert_eq!(
        asym_var.outcome,
        StatOutcome::Pass,
        "asymmetric proposal with exact Hastings ratio failed var: measured={} n_eff={}",
        asym_var.measured_variance,
        asym_var.n_eff
    );

    // 3. Exact MC detailed balance on fixed state pairs (V1, U1) <-> (V2, U2) across all 3 proposals.
    let proposals = [
        ProposalMode::LogVolume {
            max_delta_ln_v: 0.5,
        },
        ProposalMode::LinearVolume { max_delta_v: 25.0 },
        ProposalMode::BiasedLogNormal {
            bias: 0.12,
            sigma: 0.30,
        },
    ];
    let state_pairs = [
        (95.0, -12.3, 108.0, -10.9),
        (102.0, 0.0, 96.5, 0.0),
        (110.0, 4.2, 100.0, 7.8),
        (88.0, -3.1, 105.0, -5.4),
    ];
    let mut max_db_rel_err = 0.0_f64;
    for prop in proposals {
        let b = McBarostat::try_new(k_bt, pressure, prop, 1, 7).expect("db baro");
        for &(v1, u1, v2, u2) in &state_pairs {
            let db = b
                .check_detailed_balance_pair(v1, u1, v2, u2, n_particles)
                .expect("pair within proposal support");
            max_db_rel_err = max_db_rel_err.max(db.relative_error);
            assert!(
                db.relative_error < 1e-12,
                "MC detailed balance violated for {:?} ({v1},{u1})<->({v2},{u2}): flux_ratio={} target_ratio={} rel_err={}",
                prop,
                db.flux_ratio,
                db.target_density_ratio,
                db.relative_error
            );
        }
    }

    // 4. Bitwise checkpoint round-trip.
    let ck_seed: u64 = 0xbd40_2002_cccc_0001;
    let mut b_full = McBarostat::try_new(
        k_bt,
        pressure,
        ProposalMode::LogVolume {
            max_delta_ln_v: 0.25,
        },
        1,
        ck_seed,
    )
    .expect("full");
    let full = run_ideal_gas_npt(n_particles, &mut b_full, 0, 2_000, 1, None);

    let mut b_part = McBarostat::try_new(
        k_bt,
        pressure,
        ProposalMode::LogVolume {
            max_delta_ln_v: 0.25,
        },
        1,
        ck_seed,
    )
    .expect("part");
    let first = run_ideal_gas_npt(n_particles, &mut b_part, 0, 1_000, 1, None);
    let decoded = MdCheckpoint::from_bytes(&first.final_checkpoint.to_bytes()).expect("ckpt");
    assert_eq!(decoded, first.final_checkpoint);

    let mut b_res = McBarostat::try_new(
        k_bt,
        pressure,
        ProposalMode::LogVolume {
            max_delta_ln_v: 0.25,
        },
        1,
        999_999,
    )
    .expect("res");
    let second = run_ideal_gas_npt(n_particles, &mut b_res, 0, 1_000, 1, Some(&decoded));
    assert_eq!(second.final_checkpoint, full.final_checkpoint);
    for (idx, (&a, &b)) in second
        .volumes
        .iter()
        .zip(full.volumes[1_000..].iter())
        .enumerate()
    {
        assert_eq!(
            a.to_bits(),
            b.to_bits(),
            "barostat checkpoint resume diverged at move {idx}: {a} vs {b}"
        );
    }

    // 5. Seeded liveness determinism.
    let mut b_det_a = McBarostat::try_new(
        k_bt,
        pressure,
        ProposalMode::LogVolume {
            max_delta_ln_v: 0.25,
        },
        1,
        seed,
    )
    .expect("det a");
    let mut b_det_b = McBarostat::try_new(
        k_bt,
        pressure,
        ProposalMode::LogVolume {
            max_delta_ln_v: 0.25,
        },
        1,
        seed,
    )
    .expect("det b");
    let det_a = run_ideal_gas_npt(n_particles, &mut b_det_a, 500, 2_000, 1, None);
    let det_b = run_ideal_gas_npt(n_particles, &mut b_det_b, 500, 2_000, 1, None);
    assert_eq!(
        det_a.volumes.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        det_b.volumes.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    );

    // 6. Pressure metamorphic: doubling P at fixed N and T halves <V> within α = 0.01 acceptance.
    let p2_seed: u64 = 0xbd40_2002_2222_0002;
    let mut baro_2p = McBarostat::try_new(
        k_bt,
        2.0 * pressure,
        ProposalMode::LogVolume {
            max_delta_ln_v: 0.25,
        },
        1,
        p2_seed,
    )
    .expect("2P barostat");
    let traj_2p = run_ideal_gas_npt(n_particles, &mut baro_2p, 2_000, 120_000, 2, None);
    let v2p_mean = test_mean(&traj_2p.volumes, 0.5 * exp_v_mean, 540).expect("2P mean");
    let v2p_var = test_variance_ratio(
        &traj_2p.volumes,
        0.25 * exp_v_var,
        0.8,
        DEFAULT_POWER,
        VarianceTestSide::TwoSided,
        v_kurt,
    )
    .expect("2P var");
    assert_eq!(
        v2p_mean.outcome,
        StatOutcome::Pass,
        "doubling P failed to halve <V>: measured={} expected={} n_eff={}",
        v2p_mean.measured_mean,
        0.5 * exp_v_mean,
        v2p_mean.n_eff
    );
    assert_eq!(v2p_var.outcome, StatOutcome::Pass);
    let ratio_2p = v2p_mean.measured_mean / v_mean.measured_mean;
    assert!(
        (ratio_2p - 0.5).abs() < 0.02,
        "doubling P volume ratio {ratio_2p} not near 0.5"
    );

    let line = ProbeLogLine::new("BD-402.02", "cg2-61/ideal-gas-mc-barostat", started)
        .input("convention", conv_digest)
        .input("seed", format!("seed:{seed}"))
        .input("checkpoint", full.final_checkpoint.digest())
        .extra_str("sampler", "MC-Barostat")
        .extra_str("sampler_status", baro.status.as_str())
        .extra_raw("seed", seed.to_string())
        .extra_raw("statistic", format!("{:.12}", v_var.variance_ratio))
        .extra_raw("n_eff", format!("{:.6}", v_var.n_eff))
        .extra_raw("v_mean", format!("{:.6}", v_mean.measured_mean))
        .extra_raw("v_var", format!("{:.6}", v_var.measured_variance))
        .extra_raw("max_db_rel_err", format!("{max_db_rel_err:.3e}"))
        .extra_raw("double_p_ratio", format!("{ratio_2p:.6}"))
        .render();
    emit_bd402_log(&line);
}

/// `BD-402.03`: Frozen `α = 0.01`, Geyer IPS `n_eff` from measured autocorrelation, power-0.9
/// variance-ratio planner (`ratio 0.8 -> n_eff ≈ 540`), raw-count rejection, underpowered
/// reporting, and 1,000-case seeded AR(1) property (`n = 10^6`, `φ ~ U[0, 0.8]`, `<= 10%` error).
#[test]
fn bd_402_03_frozen_alpha_power_plan_raw_count_refusal_and_1000_ar1_property() {
    let started = Instant::now();

    // 1. Frozen α = 0.01.
    assert_eq!(ALPHA.to_bits(), 0.01_f64.to_bits());

    // 2. Power-0.9 planning: variance ratio 0.8 -> n_eff ≈ 540 (exact one-sided chi2 gives 537).
    let n_eff_plan = required_n_eff_for_variance_ratio(0.8, 0.90, VarianceTestSide::OneSided)
        .expect("power plan ratio 0.8");
    assert!(
        (525..=555).contains(&n_eff_plan),
        "expected n_eff ≈ 540 for ratio 0.8 at α=0.01 power 0.90, got {n_eff_plan}"
    );
    let n_eff_two_sided = required_n_eff_for_variance_ratio(0.8, 0.90, VarianceTestSide::TwoSided)
        .expect("two-sided power plan");
    assert!(n_eff_two_sided > n_eff_plan);

    // 3. Raw sample count rejected explicitly.
    assert_eq!(
        reject_raw_sample_count(10_000),
        Err(StatsError::RawCountRejected { raw_count: 10_000 })
    );

    // 4. Synthetic AR(1) unit check (φ = 0.6 -> τ = (1+0.6)/(1-0.6) = 4.0) + underpowered check.
    let unit_seed: u64 = 0xbd40_2003_0000_0060;
    let mut rng_unit = SplitMix64::new(unit_seed);
    let phi_u = 0.6_f64;
    let sigma_u = (1.0 - phi_u * phi_u).sqrt();
    let mut ar_unit = Vec::with_capacity(200_000);
    let mut x = draw_standard_normal(&mut rng_unit);
    for _ in 0..200_000 {
        ar_unit.push(x);
        x = phi_u * x + sigma_u * draw_standard_normal(&mut rng_unit);
    }
    let est_u = estimate_autocorr_n_eff(&ar_unit).expect("AR(1) unit n_eff");
    let tau_u_true = (1.0 + phi_u) / (1.0 - phi_u);
    let rel_u = (est_u.tau_int - tau_u_true).abs() / tau_u_true;
    assert!(
        rel_u <= 0.05,
        "unit AR(1) φ={phi_u} seed={unit_seed:#x}: expected τ={tau_u_true}, got {} (rel={rel_u})",
        est_u.tau_int
    );
    // Short correlated slice of length 1,000 has n_eff ≈ 250 < 537 -> Underpowered, never Pass!
    let under = test_variance_ratio(
        &ar_unit[..1_000],
        1.0,
        0.8,
        DEFAULT_POWER,
        VarianceTestSide::OneSided,
        0.0,
    )
    .expect("underpowered check");
    assert_eq!(
        under.outcome,
        StatOutcome::Underpowered,
        "underpowered run must report Underpowered, never Pass: n_eff={} req={}",
        under.n_eff,
        under.required_n_eff
    );

    // 5. Property (§56.0 rule 3 & BD-402.03 sizing bullet):
    //    1,000 seeded AR(1) series, φ ~ U[0, 0.8], n = 10^6, closed form τ = (1+φ)/(1-φ),
    //    every case within 10% relative error. Parallelized across <= 8 threads (RULE 1.1).
    const PROP_SEED: u64 = 0xbd40_2003_1000_0001;
    const CASES: usize = 1_000;
    const SERIES_LEN: usize = 1_000_000;
    const TOL_REL: f64 = 0.10;

    // Derive all 1,000 deterministic (case_seed, phi) pairs upfront on the main thread.
    let mut master_rng = SplitMix64::new(PROP_SEED);
    let case_specs: Vec<(usize, u64, f64)> = (0..CASES)
        .map(|idx| {
            let cseed = master_rng.next_u64();
            let phi = master_rng.range_f64(0.0, 0.8);
            (idx, cseed, phi)
        })
        .collect();

    let n_threads = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(4)
        .min(8);

    let chunk_size = CASES.div_ceil(n_threads);
    let results: Vec<Result<(f64, f64), String>> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(n_threads);
        for chunk in case_specs.chunks(chunk_size) {
            handles.push(scope.spawn(move || -> Result<(f64, f64), String> {
                let mut buf = vec![0.0_f64; SERIES_LEN];
                let mut max_err = 0.0_f64;
                let mut min_n_eff = f64::INFINITY;
                for &(case_idx, cseed, phi) in chunk {
                    let mut rng = SplitMix64::new(cseed);
                    let sigma = (1.0 - phi * phi).sqrt();
                    let mut cur = draw_standard_normal(&mut rng);
                    for slot in &mut buf {
                        *slot = cur;
                        cur = phi * cur + sigma * draw_standard_normal(&mut rng);
                    }
                    let est = estimate_autocorr_n_eff(&buf).map_err(|e| {
                        format!("case={case_idx} seed={cseed:#x} phi={phi:.6}: {e}")
                    })?;
                    let tau_true = (1.0 + phi) / (1.0 - phi);
                    let rel_err = (est.tau_int - tau_true).abs() / tau_true;
                    if rel_err > TOL_REL {
                        return Err(format!(
                            "BD-402.03 AR(1) property miss: case={case_idx} seed={cseed:#x} phi={phi:.6} tau_true={tau_true:.6} tau_est={:.6} rel_err={:.4} > {TOL_REL}",
                            est.tau_int, rel_err
                        ));
                    }
                    if rel_err > max_err {
                        max_err = rel_err;
                    }
                    if est.n_eff < min_n_eff {
                        min_n_eff = est.n_eff;
                    }
                }
                Ok((max_err, min_n_eff))
            }));
        }
        handles
            .into_iter()
            .map(|h| h.join().expect("worker thread panicked"))
            .collect()
    });

    let mut max_rel_err = 0.0_f64;
    let mut min_n_eff = f64::INFINITY;
    for res in results {
        let (me, mn) = res.expect("all 1,000 AR(1) cases within 10%");
        max_rel_err = max_rel_err.max(me);
        min_n_eff = min_n_eff.min(mn);
    }

    let unit_mean = test_mean(&ar_unit, 0.0, 540).expect("unit AR(1) mean");
    let line = ProbeLogLine::new("BD-402.03", "cg2-61/ensemble-stats-ar1-1000", started)
        .cores(u16::try_from(n_threads).unwrap_or(8))
        .input("seed", format!("seed:{PROP_SEED}"))
        .input("cases", b3::digest(b"1000x1000000:phi-U[0,0.8]:tol-10pct"))
        .extra_raw("n", SERIES_LEN.to_string())
        .extra_raw("n_eff", format!("{min_n_eff:.6}"))
        .extra_raw("statistic", format!("{max_rel_err:.8}"))
        .extra_raw("p_value", format!("{:.8}", unit_mean.p_value))
        .extra_raw("case_count", CASES.to_string())
        .extra_raw("power_plan_08", n_eff_plan.to_string())
        .extra_str("seed_hex", &format!("{PROP_SEED:#x}"))
        .extra_str(
            "generator",
            "SplitMix64 1,000 unit-variance AR(1) series len=1,000,000 phi~U[0,0.8] Geyer IPS <=10%",
        )
        .render();
    emit_bd402_log(&line);
}

/// `BD-402.04`: Pilot receipt writer e2e (short multi-seed runs for both honest samplers), strict
/// schema check (with negative missing-field diagnostics), and deterministic receipt property
/// modulo `ts`, `run`, `elapsed_ms`, and `budget`.
#[test]
fn bd_402_04_pilot_receipt_e2e_schema_determinism_and_negative_checks() {
    let started = Instant::now();
    let conv = ConventionVector {
        units: "reduced-kbt-1".to_owned(),
        cutoff: 0.0,
        tail_convention: w7_md_pilot::system::TailConvention::TruncatedShifted,
        dt: 0.05,
        target_k_bt: 1.0,
        thermostat: "Bussi-CSVR".to_owned(),
        thermostat_tau: 0.5,
        barostat: "MC-Barostat".to_owned(),
        barostat_pressure: 1.0,
        barostat_proposal: "ln-V".to_owned(),
        barostat_move_width: 0.25,
        barostat_interval: 1,
        tolerances: "alpha=0.01(frozen);power=0.90(var_ratio=0.8->n_eff=537)".to_owned(),
    };

    let seeds: Vec<u64> = vec![
        0xbd40_2004_0000_0001,
        0xbd40_2004_0000_0002,
        0xbd40_2004_0000_0003,
        0xbd40_2004_0000_0004,
    ];

    let build_receipt = || -> PilotReceipt {
        let mut rows = Vec::new();
        let pot = HarmonicEnsemblePotential {
            mass: 1.0,
            omega: 1.0,
            active_dims: 1,
            freq_spread: 0.073,
        };
        let n_osc = 10usize;
        let n_particles = 100usize;

        for &s in &seeds {
            // Honest Bussi CSVR arm.
            let t0 = Instant::now();
            let mut thermo = BussiCsvrThermostat::try_new(
                n_osc,
                conv.target_k_bt,
                conv.thermostat_tau,
                conv.dt,
                s,
            )
            .expect("csvr");
            let traj = run_harmonic_csvr(pot, n_osc, &mut thermo, 2_000, 50_000, 2, None);
            let ke_var = test_variance_ratio(
                &traj.kinetic_energies,
                thermo.expected_ke_variance(),
                0.8,
                DEFAULT_POWER,
                VarianceTestSide::OneSided,
                thermo.expected_ke_excess_kurtosis(),
            )
            .expect("csvr var");
            rows.push(PerSeedReceiptRow {
                bead: "BD-402.04".to_owned(),
                stage: "cg2-61/harmonic-oscillator-csvr".to_owned(),
                sampler: "Bussi-CSVR".to_owned(),
                seed: s,
                outcome: ke_var.outcome.log_outcome().to_owned(),
                refusal: None,
                statistic: ke_var.variance_ratio,
                n_eff: ke_var.n_eff,
                n_raw: ke_var.n,
                tau_int: ke_var.tau_int,
                p_value: ke_var.p_value,
                extra_inputs: BTreeMap::new(),
                elapsed_ms: u64::try_from(t0.elapsed().as_millis()).unwrap_or(0),
            });

            // Honest MC Barostat arm.
            let t1 = Instant::now();
            let mut baro = McBarostat::try_new(
                conv.target_k_bt,
                conv.barostat_pressure,
                ProposalMode::LogVolume {
                    max_delta_ln_v: conv.barostat_move_width,
                },
                conv.barostat_interval,
                s ^ 0x5555_aaaa_5555_aaaa,
            )
            .expect("baro");
            let vtraj = run_ideal_gas_npt(n_particles, &mut baro, 1_500, 60_000, 2, None);
            let v_var = test_variance_ratio(
                &vtraj.volumes,
                baro.ideal_gas_expected_variance(n_particles),
                0.8,
                DEFAULT_POWER,
                VarianceTestSide::TwoSided,
                McBarostat::ideal_gas_excess_kurtosis(n_particles),
            )
            .expect("baro var");
            rows.push(PerSeedReceiptRow {
                bead: "BD-402.04".to_owned(),
                stage: "cg2-61/ideal-gas-mc-barostat".to_owned(),
                sampler: "MC-Barostat".to_owned(),
                seed: s,
                outcome: v_var.outcome.log_outcome().to_owned(),
                refusal: None,
                statistic: v_var.variance_ratio,
                n_eff: v_var.n_eff,
                n_raw: v_var.n,
                tau_int: v_var.tau_int,
                p_value: v_var.p_value,
                extra_inputs: BTreeMap::new(),
                elapsed_ms: u64::try_from(t1.elapsed().as_millis()).unwrap_or(0),
            });
        }

        PilotReceipt {
            receipt_bead: "BD-402.04".to_owned(),
            header_stage: "cg2-61/pilot-receipt-header".to_owned(),
            convention: conv.clone(),
            seeds: seeds.clone(),
            rows,
        }
    };

    let r1 = build_receipt();
    let jsonl_1 = r1.render_jsonl(started);
    let val_1 = validate_receipt_jsonl(&jsonl_1).expect("receipt 1 passes schema check");
    assert_eq!(val_1.per_seed_lines, 8);
    assert_eq!(val_1.total_lines, 9);
    assert_eq!(val_1.convention_count, 1);
    assert_eq!(val_1.seed_list_count, 1);

    // Property: two receipts from the same seeds at one revision are identical apart from
    // `ts`, `run`, `elapsed_ms`, and `budget`.
    let r2 = build_receipt();
    let jsonl_2 = r2.render_jsonl(Instant::now());
    let val_2 = validate_receipt_jsonl(&jsonl_2).expect("receipt 2 passes schema check");
    assert_eq!(val_2.per_seed_lines, 8);
    let canon_1 = strip_volatile_receipt_fields(&jsonl_1).expect("strip 1");
    let canon_2 = strip_volatile_receipt_fields(&jsonl_2).expect("strip 2");
    assert_eq!(
        canon_1, canon_2,
        "two receipts from the same seeds at one revision must match modulo ts/run/elapsed_ms/budget"
    );

    // Negative schema checks: missing any required field fails and names the line & field.
    let drop_field = |text: &str, needle: &str| -> String {
        text.lines()
            .enumerate()
            .map(|(i, l)| {
                if i == 1 {
                    l.replacen(needle, "\"_dropped\":0", 1)
                } else {
                    l.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let err_missing_sampler =
        validate_receipt_jsonl(&drop_field(&jsonl_1, "\"sampler\":\"Bussi-CSVR\""))
            .expect_err("missing sampler must fail");
    assert_eq!(err_missing_sampler.line_number, 2);
    assert_eq!(err_missing_sampler.field, "sampler");

    let err_missing_neff = validate_receipt_jsonl(&jsonl_1.replacen("\"n_eff\":", "\"x_eff\":", 1))
        .expect_err("missing n_eff must fail");
    assert_eq!(err_missing_neff.line_number, 1);
    assert_eq!(err_missing_neff.field, "n_eff");

    let err_non_null_journey = validate_receipt_jsonl(
        &jsonl_1.replacen("\"journey\":null", "\"journey\":\"J-A-01\"", 1),
    )
    .expect_err("non-null journey must fail");
    assert_eq!(err_non_null_journey.line_number, 1);
    assert_eq!(err_non_null_journey.field, "journey");

    let err_missing_conv = validate_receipt_jsonl(
        &jsonl_1.replacen("\"convention\":{\"units\"", "\"_conv\":{\"units\"", 1),
    )
    .expect_err("missing convention must fail");
    assert_eq!(err_missing_conv.field, "convention");

    let err_missing_seeds = validate_receipt_jsonl(&jsonl_1.replacen("\"seeds\":", "\"_s\":", 1))
        .expect_err("missing seeds must fail");
    assert_eq!(err_missing_seeds.field, "seeds");

    if std::env::var("FCHEM_BD402_EMIT_RECEIPT").as_deref() == Ok("1") {
        for raw in jsonl_1.lines() {
            println!("FCHEM_BD402_RECEIPT:{raw}");
        }
    }

    let summary_line = ProbeLogLine::new("BD-402.04", "cg2-61/pilot-receipt-e2e", started)
        .input("convention", conv.digest())
        .input("receipt", val_1.blake3_digest.clone())
        .extra_str("sampler", "Bussi-CSVR+MC-Barostat")
        .extra_raw("seed", seeds[0].to_string())
        .extra_raw("statistic", format!("{:.12}", val_1.per_seed_lines as f64))
        .extra_raw("n_eff", format!("{:.6}", r1.rows.iter().map(|r| r.n_eff).fold(f64::INFINITY, f64::min)))
        .extra_raw("receipt_lines", val_1.total_lines.to_string())
        .extra_str("receipt_digest", &val_1.blake3_digest)
        .extra_raw("determinism_match", "true")
        .extra_str("schema_check", "PASS")
        .render();
    emit_bd402_log(&summary_line);
}

/// Hardening regressions for `mc_barostat`, `ensemble_stats`, and `receipt` edge cases.
#[test]
fn bd_402_hardening_state_restore_symmetric_series_and_malformed_json() {
    // 1. McBarostat::attempt_system_move MUST restore box_dims and positions byte-for-byte
    //    when eval_energy returns NaN or +inf (never leaving mutated state behind).
    let mut baro = McBarostat::try_new(
        1.0,
        1.0,
        ProposalMode::LogVolume {
            max_delta_ln_v: 0.25,
        },
        1,
        42,
    )
    .expect("barostat");
    let orig_box = [10.0, 10.0, 10.0];
    let orig_pos = vec![[1.25, 2.5, 3.75], [6.0, 7.125, 8.5]];
    let mut b = orig_box;
    let mut p = orig_pos.clone();
    assert_eq!(
        baro.attempt_system_move(&mut b, &mut p, 0.0, 2.0, |_, _| f64::NAN),
        None
    );
    assert_eq!(b, orig_box, "box_dims must restore exactly on NaN energy");
    assert_eq!(p, orig_pos, "positions must restore exactly on NaN energy");

    assert_eq!(
        baro.attempt_system_move(&mut b, &mut p, 0.0, 2.0, |_, _| f64::INFINITY),
        None
    );
    assert_eq!(b, orig_box, "box_dims must restore exactly on +inf energy");
    assert_eq!(p, orig_pos, "positions must restore exactly on +inf energy");

    // 2. test_variance_ratio on a symmetric alternating series [+1, -1, ...] whose squared
    //    deviations are constant 1.0 falls back cleanly to est_x instead of spurious ZeroVariance.
    let alt: Vec<f64> = (0..1_000)
        .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
        .collect();
    let vr = test_variance_ratio(&alt, 1.0, 0.8, DEFAULT_POWER, VarianceTestSide::TwoSided, 0.0)
        .expect("alternating series has well-defined sample variance");
    assert_eq!(vr.outcome, StatOutcome::Pass);

    // 3. Receipt JSON parser rejects empty values and unterminated escapes cleanly without panicking.
    assert!(validate_receipt_jsonl("{\"a\":}").is_err());
    assert!(validate_receipt_jsonl("{\"a\":\"abc\\").is_err());
    assert!(validate_receipt_jsonl("{\"a\\").is_err());
}
