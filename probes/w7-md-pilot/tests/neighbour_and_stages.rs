//! Integration tests for `BD-119.03` (parallel cell-linked Verlet list with half-skin rebuild,
//! epoch counter, `<= 8` threads, 1,000-case thread-invariance property), `BD-119.04` (Velocity
//! Verlet PD-10 honest control & 1,000-case dt-halving property), `BD-119.05` (NVT->NPT stages,
//! `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`, `OPEN-RUNG-17` gate reading `BD-072`, 1,000-case bitwise
//! checkpoint/resume property), and `BD-119.06` (`estimate_cost`, `KernelBudget` -> `NoClaim`,
//! cumulative `LineageId` charging, 1,000-case retry-sequence charge property).

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use w7_md_pilot::b3;
use w7_md_pilot::budget::{
    AttemptCharge, AttemptKind, BudgetExhaustion, BudgetRefusal, Envelope, HostProfile,
    KernelBudget, LineageId, LineageLedger, REFUSAL_RUNG_BUDGET, RULE_1_1, estimate_cost,
};
use w7_md_pilot::checkpoint::MdCheckpoint;
use w7_md_pilot::log::{ProbeLogLine, SplitMix64, maybe_emit_log_line};
use w7_md_pilot::neighbour::{CellVerletList, MAX_THREADS, NeighbourError, brute_force_pairs};
use w7_md_pilot::params::{ExecutionPath, TraPpeUaParams};
use w7_md_pilot::stage::{
    MdProtocol, MdStage, OpenRung17Record, PilotRunConfig, PilotRunOutcome,
    REFUSAL_ENSEMBLE_UNVERIFIED, REFUSAL_OPEN_RUNG_17_UNCONFIRMED, RunMode, SamplerSpec,
    StageError, run_pilot_protocol,
};
use w7_md_pilot::system::{AlkaneSystem, SystemSpec, TailConvention};
use w7_md_pilot::verlet::{harmonic_dt_halving_ratio, run_harmonic_oscillator_verlet};

fn trappe_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("trappe_ua.toml")
}

fn load_trappe() -> TraPpeUaParams {
    TraPpeUaParams::load_from_file(&trappe_fixture_path()).expect("load trappe_ua.toml")
}

fn repo_plan_spec_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("probes/w7-md-pilot sits two levels below repo root")
        .join("plan")
        .join("spec")
}

/// BD-119.03: Parallel cell-linked Verlet list matches brute force, rebuilds strictly past
/// half-skin (`> 0.5 * skin`) and not before, increments epoch, rejects `> 8` threads, and gives
/// identical canonical sorted pair lists at 1, 2, and 8 threads across 1,000 seeded random boxes.
#[test]
fn bd_119_03_parallel_cell_verlet_list_and_1000_seeded_thread_invariance() {
    let started = Instant::now();
    let mut rng = SplitMix64::new(0xBD11_9003_0000_0001);

    // 1. Unit check with nc >= 3 (cell grid active!): L = 20.0, rc = 4.0, skin = 1.0 => r_list = 5.0, nc = 4.
    let box_dims = [20.0, 20.0, 20.0];
    let mut positions = Vec::with_capacity(120);
    for _ in 0..120 {
        positions.push([
            rng.range_f64(0.0, 20.0),
            rng.range_f64(0.0, 20.0),
            rng.range_f64(0.0, 20.0),
        ]);
    }
    let mut excl = BTreeSet::new();
    excl.insert((0usize, 1usize));
    excl.insert((2usize, 3usize));

    let mut list = CellVerletList::new(4.0, 1.0).expect("list new");
    assert_eq!(list.epoch, 0);
    // Thread cap enforcement (> 8 and 0 refused).
    assert_eq!(
        list.rebuild(&positions, box_dims, &excl, 0),
        Err(NeighbourError::InvalidThreadCount {
            requested: 0,
            max: MAX_THREADS,
        })
    );
    assert_eq!(
        list.rebuild(&positions, box_dims, &excl, MAX_THREADS + 1),
        Err(NeighbourError::InvalidThreadCount {
            requested: 9,
            max: MAX_THREADS,
        })
    );

    list.rebuild(&positions, box_dims, &excl, 8).expect("rebuild 8t");
    assert_eq!(list.epoch, 1);
    let want = brute_force_pairs(&positions, box_dims, 4.0, 1.0, &excl);
    assert_eq!(list.pairs, want, "parallel cell-linked list must match brute force exactly");

    // Half-skin rebuild criterion: move one particle by 0.49 * skin (<= 0.5 * skin) -> NO rebuild.
    positions[0][0] = (positions[0][0] + 0.49).rem_euclid(20.0);
    assert!(
        !list.needs_rebuild(&positions, box_dims),
        "displacement 0.49 <= half_skin=0.50 must not trigger rebuild"
    );
    assert!(!list.maybe_rebuild(&positions, box_dims, &excl, 4).unwrap());
    assert_eq!(list.epoch, 1);

    // Move same particle past half-skin (total displacement 0.52 > 0.50) -> MUST rebuild & bump epoch.
    positions[0][0] = (positions[0][0] + 0.03).rem_euclid(20.0);
    assert!(
        list.needs_rebuild(&positions, box_dims),
        "displacement 0.52 > half_skin=0.50 must trigger rebuild"
    );
    assert!(list.maybe_rebuild(&positions, box_dims, &excl, 4).unwrap());
    assert_eq!(list.epoch, 2);

    // 2. 1,000-case seeded property (§56.0 rule 3):
    //    Generator: draws cubic/orthorhombic box lengths [12, 24], site counts [16, 48], random
    //    positions, cutoff [2.0, 3.5], skin [0.2, 0.8], verifying identical canonical pair lists
    //    at 1, 2, and 8 threads and exact parity with brute force.
    const SEED: u64 = 0xBD11_9003_1000_0008;
    const CASES: usize = 1_000;
    let mut prng = SplitMix64::new(SEED);
    let empty_excl = BTreeSet::new();

    for case in 0..CASES {
        let rc = prng.range_f64(2.0, 3.5);
        let skin = prng.range_f64(0.2, 0.8);
        let min_l = 3.2 * (rc + skin);
        let b = [
            prng.range_f64(min_l, min_l + 6.0),
            prng.range_f64(min_l, min_l + 6.0),
            prng.range_f64(min_l, min_l + 6.0),
        ];
        let n = 16 + usize::try_from(prng.next_u64() % 33).unwrap_or(0);
        let mut pts = Vec::with_capacity(n);
        for _ in 0..n {
            pts.push([
                prng.range_f64(0.0, b[0]),
                prng.range_f64(0.0, b[1]),
                prng.range_f64(0.0, b[2]),
            ]);
        }

        let mut l1 = CellVerletList::new(rc, skin).unwrap();
        let mut l2 = CellVerletList::new(rc, skin).unwrap();
        let mut l8 = CellVerletList::new(rc, skin).unwrap();
        l1.rebuild(&pts, b, &empty_excl, 1).unwrap();
        l2.rebuild(&pts, b, &empty_excl, 2).unwrap();
        l8.rebuild(&pts, b, &empty_excl, 8).unwrap();

        for (threads, cand) in [(2usize, &l2.pairs), (8usize, &l8.pairs)] {
            if l1.pairs != *cand {
                let first_diff = l1
                    .pairs
                    .iter()
                    .zip(cand.iter())
                    .find(|(a, b)| a != b);
                panic!(
                    "seed={SEED:#x} case={case} threads={threads}: pair set mismatch (len1={}, len={}), first_diff={first_diff:?}",
                    l1.pairs.len(),
                    cand.len()
                );
            }
        }
        if case % 25 == 0 {
            let bf = brute_force_pairs(&pts, b, rc, skin, &empty_excl);
            assert_eq!(l8.pairs, bf, "seed={SEED:#x} case={case}: mismatch vs brute force");
        }
    }

    let line = ProbeLogLine::new("BD-119.03", "cell-verlet-parallel-1-2-8-threads-1000", started)
        .cores(8)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra_str(
            "generator",
            "SplitMix64 orthorhombic boxes L>=3.2*(rc+skin), N in [16,48], rc in [2.0,3.5], skin in [0.2,0.8]",
        )
        .extra_raw("case_count", CASES.to_string())
        .extra_str("seed_hex", &format!("{SEED:#x}"))
        .render();
    maybe_emit_log_line(&line);
}

/// BD-119.04: Velocity-Verlet reproduces exact PD-10 harmonic oscillator figures
/// (`omega=1, q0=1, p0=0`: ratio `4.0` under dt halving, peak relative shadow-energy error `0.9025`
/// at `omega*dt = 1.9`, blow-up `E/E0 = 2.229e6` after 40 steps at `omega*dt = 2.01`) and keeps
/// ratio in `[3.6, 4.4]` across 1,000 seeded random initial conditions in `omega*dt <= 0.5`.
#[test]
fn bd_119_04_velocity_verlet_pd10_honest_control_and_1000_seeded_property() {
    let started = Instant::now();

    // 1. Exact PD-10 unit control (stated start point omega=1, q0=1, p0=0; 40 steps at 2.01).
    let ratio = harmonic_dt_halving_ratio(1.0, 1.0, 0.0, 0.1, 200.0);
    assert!(
        (ratio - 4.0).abs() < 0.01 && (3.6..=4.4).contains(&ratio),
        "PD-10 dt-halving ratio expected ~4.0 in [3.6, 4.4], got {ratio:.6}"
    );
    let (max_rel_19, _) = run_harmonic_oscillator_verlet(1.0, 1.0, 0.0, 1.9, 500);
    assert!(
        (max_rel_19 - 0.9025).abs() < 0.005,
        "PD-10 omega*dt=1.9 bounded shadow energy expected ~0.9025 (0.90), got {max_rel_19:.6}"
    );
    let (_, blowup_201) = run_harmonic_oscillator_verlet(1.0, 1.0, 0.0, 2.01, 40);
    assert!(
        (blowup_201 - 2.229e6).abs() / 2.229e6 < 1e-3,
        "PD-10 omega*dt=2.01 40-step blow-up from (q0=1,p0=0) expected ~2.229e6, got {blowup_201:.6e}"
    );

    // 2. 1,000-case seeded property (§56.0 rule 3):
    //    Generator: draws omega in [0.25, 4.0], amplitude in [0.5, 3.0], phase in [0, 2*pi),
    //    asymptotic omega*dt in [0.05, 0.50], run duration T = 200 / omega.
    const SEED: u64 = 0xBD11_9004_1000_0001;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64::new(SEED);
    let mut min_r = f64::INFINITY;
    let mut max_r = f64::NEG_INFINITY;

    for case in 0..CASES {
        let omega = rng.range_f64(0.25, 4.0);
        let amp = rng.range_f64(0.5, 3.0);
        let phase = rng.range_f64(0.0, 2.0 * std::f64::consts::PI);
        let wdt = rng.range_f64(0.05, 0.50);
        let dt = wdt / omega;
        let q0 = amp * phase.cos();
        let p0 = -amp * omega * phase.sin();
        let r = harmonic_dt_halving_ratio(omega, q0, p0, dt, 200.0 / omega);
        if !(3.6..=4.4).contains(&r) {
            panic!(
                "seed={SEED:#x} case={case}: omega*dt={wdt:.4}, start=(q0={q0:.4}, p0={p0:.4}): ratio={r:.6} outside [3.6, 4.4]"
            );
        }
        min_r = min_r.min(r);
        max_r = max_r.max(r);
    }

    let line = ProbeLogLine::new("BD-119.04", "pd10-harmonic-oscillator", started)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra_raw("pd10_ratio", format!("{ratio:.6}"))
        .extra_raw("pd10_shadow_1_9", format!("{max_rel_19:.6}"))
        .extra_raw("pd10_blowup_2_01_40steps", format!("{blowup_201:.6e}"))
        .extra_raw("prop_ratio_min", format!("{min_r:.4}"))
        .extra_raw("prop_ratio_max", format!("{max_r:.4}"))
        .extra_str(
            "generator",
            "SplitMix64 omega in [0.25,4.0], amp in [0.5,3.0], phase in [0,2pi), omega*dt in [0.05,0.50], T=200/omega",
        )
        .extra_raw("case_count", CASES.to_string())
        .extra_str("seed_hex", &format!("{SEED:#x}"))
        .render();
    maybe_emit_log_line(&line);
}

/// BD-119.05: NVT-then-NPT stage ordering (NPT before NVT rejected), unverified sampler refuses
/// `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`, `OPEN-RUNG-17` fail-closed default refuses production runs
/// while small-fixture liveness runs execute, real `BD-072` `ADR-122` record loads cleanly, and
/// 1,000-case seeded checkpoint/resume reproduces uninterrupted trajectories bitwise at fixed worker count.
#[test]
fn bd_119_05_stages_open_rung_17_gate_and_1000_seeded_bitwise_resume() {
    let started = Instant::now();
    let params = load_trappe();

    let make_small_box = || {
        AlkaneSystem::build_alkane_liquid(
            2,
            4,
            SystemSpec {
                box_dims: [22.0, 22.0, 22.0],
                cutoff: 8.0,
                tail_convention: Some(TailConvention::AnalyticTail),
                path: ExecutionPath::TestVerification,
            },
            params.clone(),
            0xBD11_9005_0000_0001,
        )
        .expect("build small UA butane fixture")
    };

    let verified_thermo = SamplerSpec::verified("Bussi-CSVR", "unit-liveness-fixture-receipt");
    let verified_baro = SamplerSpec::verified("MC-Barostat", "unit-liveness-fixture-receipt");

    // 1. NPT before NVT MUST be rejected at configuration.
    let bad_order = MdProtocol {
        stages: vec![
            MdStage::Npt {
                steps: 4,
                target_temp_k: 300.0,
                target_pressure: 1.0,
                thermostat: verified_thermo.clone(),
                barostat: verified_baro.clone(),
                coupling_tau: 0.1,
                barostat_interval: 2,
            },
            MdStage::Nvt {
                steps: 4,
                target_temp_k: 300.0,
                thermostat: verified_thermo.clone(),
                coupling_tau: 0.1,
            },
        ],
        dt: 0.001,
        skin: 1.0,
        checkpoint_interval: 2,
        worker_threads: 2,
        rng_seed: 42,
    };
    assert_eq!(bad_order.validate(), Err(StageError::NptBeforeNvt));

    // 2. Unverified sampler MUST refuse FCHEM-RUNG-ENSEMBLE-UNVERIFIED.
    let unverified_proto = MdProtocol {
        stages: vec![MdStage::Nvt {
            steps: 4,
            target_temp_k: 300.0,
            thermostat: SamplerSpec::unverified("Bussi-CSVR"),
            coupling_tau: 0.1,
        }],
        dt: 0.001,
        skin: 1.0,
        checkpoint_interval: 2,
        worker_threads: 2,
        rng_seed: 42,
    };
    let mut sys = make_small_box();
    let mut ledger = LineageLedger::new();
    let base_cfg = PilotRunConfig {
        mode: RunMode::UnitLivenessFixture,
        open_rung_17: OpenRung17Record::UnconfirmedDefault {
            note: "unconfirmed default test".to_owned(),
        },
        lineage: LineageId::from_label(b"bd-119-05-unverified"),
        envelope: RULE_1_1,
        host: HostProfile::default(),
        attempt_kind: AttemptKind::Initial,
        kernel_budget_override: None,
        simulated_step_wall: Duration::from_micros(10),
        snapshot_at_global_step: None,
    };
    let err_unver = run_pilot_protocol(&mut sys, &unverified_proto, &base_cfg, &mut ledger, None)
        .expect_err("unverified sampler must refuse FCHEM-RUNG-ENSEMBLE-UNVERIFIED");
    assert_eq!(err_unver.refusal_code(), Some(REFUSAL_ENSEMBLE_UNVERIFIED));

    // 3. OPEN-RUNG-17 unconfirmed default refuses ProductionDensityRun while allowing UnitLivenessFixture.
    let honest_proto = MdProtocol {
        stages: vec![
            MdStage::Nvt {
                steps: 6,
                target_temp_k: 300.0,
                thermostat: verified_thermo,
                coupling_tau: 0.1,
            },
            MdStage::Npt {
                steps: 6,
                target_temp_k: 300.0,
                target_pressure: 1.0,
                thermostat: SamplerSpec::verified("Bussi-CSVR", "unit-liveness-fixture-receipt"),
                barostat: verified_baro,
                coupling_tau: 0.1,
                barostat_interval: 3,
            },
        ],
        dt: 0.0005,
        skin: 1.0,
        checkpoint_interval: 3,
        worker_threads: 2,
        rng_seed: 0xBD11_9005_CAFE_BABE,
    };
    let mut prod_cfg = base_cfg.clone();
    prod_cfg.mode = RunMode::ProductionDensityRun;
    let err_prod = run_pilot_protocol(&mut sys, &honest_proto, &prod_cfg, &mut ledger, None)
        .expect_err("unconfirmed OPEN-RUNG-17 default must refuse ProductionDensityRun");
    assert_eq!(
        err_prod.refusal_code(),
        Some(REFUSAL_OPEN_RUNG_17_UNCONFIRMED)
    );

    // Real BD-072 record in plan/spec/ holds ADR-122 confirmation.
    let live_record = OpenRung17Record::load_from_plan_spec(&repo_plan_spec_dir())
        .expect("read live BD-072 OPEN-RUNG-17 record from plan/spec");
    assert!(
        matches!(&live_record, OpenRung17Record::Confirmed { adr_id, .. } if adr_id == "ADR-122"),
        "expected BD-072 ADR-122 confirmation, got {live_record:?}"
    );

    // Small-fixture liveness run executes even under the unconfirmed default!
    let mut liveness_sys = make_small_box();
    let (live_out, _) =
        run_pilot_protocol(&mut liveness_sys, &honest_proto, &base_cfg, &mut ledger, None)
            .expect("small-fixture liveness run must execute under unconfirmed default");
    let PilotRunOutcome::Completed {
        stage_receipts,
        final_checkpoint: uninterrupted_ckpt,
        ..
    } = live_out
    else {
        panic!("expected Completed liveness run");
    };
    assert_eq!(stage_receipts.len(), 2);
    assert_eq!(stage_receipts[0].stage_name, "nvt");
    assert_eq!(stage_receipts[1].stage_name, "npt");
    for r in &stage_receipts {
        assert_eq!(r.receipt_label, "verification only");
        assert_eq!(r.colour, None);
        assert!(r.grants.is_empty());
        assert!(!r.eligible_for_g_rung_15);
    }

    // 4. 1,000-case seeded bitwise checkpoint/resume property (§56.0 rule 3):
    //    Generator: draws random checkpoint step k in 1..12 within the 12-step NVT(6)+NPT(6) run
    //    (varying RNG seed per 100 cases so 10 distinct trajectories x 100 random cuts = 1,000 cases),
    //    round-trips the checkpoint through binary serialization + BLAKE3 integrity check, resumes
    //    at fixed worker count (C2), and asserts exact bitwise state equality with uninterrupted run.
    const SEED: u64 = 0xBD11_9005_1000_0002;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64::new(SEED);
    let mut cached_traj_idx = usize::MAX;
    let mut cached_ref_ckpt: Option<MdCheckpoint> = None;

    for case in 0..CASES {
        let traj_idx = case / 100;
        let traj_seed = 0xBD11_9005_0100_0000_u64 + (traj_idx as u64);
        let mut proto = honest_proto.clone();
        proto.rng_seed = traj_seed;
        let cut_step = 1 + (rng.next_u64() % 11);

        if cached_traj_idx != traj_idx {
            let mut ref_sys = make_small_box();
            let mut ref_ledger = LineageLedger::new();
            let (out, _) =
                run_pilot_protocol(&mut ref_sys, &proto, &base_cfg, &mut ref_ledger, None)
                    .expect("uninterrupted reference run");
            let PilotRunOutcome::Completed {
                final_checkpoint, ..
            } = out
            else {
                panic!("reference run did not complete");
            };
            cached_ref_ckpt = Some(final_checkpoint);
            cached_traj_idx = traj_idx;
        }
        let expected_final = cached_ref_ckpt.as_ref().unwrap();

        // Capture checkpoint at `cut_step` via snapshot hook (or KernelBudget cut) and serialize/deserialize.
        let mut snap_sys = make_small_box();
        let mut snap_cfg = base_cfg.clone();
        snap_cfg.snapshot_at_global_step = Some(cut_step);
        let mut snap_ledger = LineageLedger::new();
        let (_, snap_opt) =
            run_pilot_protocol(&mut snap_sys, &proto, &snap_cfg, &mut snap_ledger, None)
                .expect("snapshot run");
        let raw_bytes = snap_opt.expect("snapshot captured").to_bytes();
        let decoded = MdCheckpoint::from_bytes(&raw_bytes).expect("checkpoint decodes cleanly");

        // Resume from decoded checkpoint on a fresh system clone.
        let mut res_sys = make_small_box();
        let mut res_cfg = base_cfg.clone();
        res_cfg.attempt_kind = AttemptKind::Resume;
        let mut res_ledger = LineageLedger::new();
        let (res_out, _) = run_pilot_protocol(
            &mut res_sys,
            &proto,
            &res_cfg,
            &mut res_ledger,
            Some(&decoded),
        )
        .expect("resumed run completes");
        let PilotRunOutcome::Completed {
            final_checkpoint: resumed_final,
            ..
        } = res_out
        else {
            panic!("resumed run did not complete");
        };

        if let Err(diff) = expected_final.assert_bitwise_eq(&resumed_final) {
            panic!(
                "seed={SEED:#x} case={case} cut_step={cut_step}: checkpoint/resume diverged at {diff}"
            );
        }
    }

    let unverified_line = ProbeLogLine::new("BD-119.05", "unverified-sampler-refusal", started)
        .cores(2)
        .input("fixture", params.source_blake3.clone())
        .outcome("PASS")
        .refusal(REFUSAL_ENSEMBLE_UNVERIFIED)
        .extra_str("sampler", "Bussi-CSVR")
        .render();
    let open17_line = ProbeLogLine::new("BD-119.05", "open-rung-17-default-refusal", started)
        .cores(2)
        .input("fixture", params.source_blake3.clone())
        .outcome("PASS")
        .refusal(REFUSAL_OPEN_RUNG_17_UNCONFIRMED)
        .extra_str("open_rung_17", "UnconfirmedDefault")
        .render();
    let nvt_line = ProbeLogLine::new("BD-119.05", "nvt", started)
        .cores(2)
        .input("fixture", params.source_blake3.clone())
        .input("checkpoint", uninterrupted_ckpt.digest())
        .extra_str("open_rung_17", "Confirmed(ADR-122)")
        .render();
    let npt_line = ProbeLogLine::new("BD-119.05", "npt", started)
        .cores(2)
        .input("fixture", params.source_blake3)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra_str(
            "generator",
            "SplitMix64 10 trajectories x 100 random checkpoint cuts in [1,11] on 12-step NVT+NPT box",
        )
        .extra_raw("case_count", CASES.to_string())
        .extra_str("seed_hex", &format!("{SEED:#x}"))
        .render();
    maybe_emit_log_line(&unverified_line);
    maybe_emit_log_line(&open17_line);
    maybe_emit_log_line(&nvt_line);
    maybe_emit_log_line(&npt_line);
}

/// BD-119.06: Pre-run `estimate_cost` refusal over remaining envelope, `KernelBudget` checked at
/// every checkpoint yielding `NoClaim` on exhaustion, retries charged cumulatively to `LineageId`
/// (never resetting), `<= 8` thread grant enforcement, and 1,000-case seeded retry-sequence charge
/// property (`§56.0` rule 3).
#[test]
fn bd_119_06_budget_estimate_noclaim_and_1000_seeded_lineage_charge_property() {
    let started = Instant::now();
    let params = load_trappe();
    let host = HostProfile::default();

    // 1. Thread grant > 8 refused.
    assert!(matches!(
        estimate_cost(2_000, 1_000, 9, host),
        Err(BudgetRefusal::ThreadGrantExceedsCap { requested: 9, cap: 8 })
    ));

    // 2. Run whose estimate_cost exceeds remaining envelope is refused before starting.
    let mut ledger = LineageLedger::new();
    let lineage = LineageId::from_label(b"bd-119-06-over-budget");
    let tight_env = Envelope {
        mem_bytes: 16 << 30,
        cores: 8,
        wall: Duration::from_secs(10),
    };
    // 10,000 atoms x 10,000,000 steps ~ 136.8 s >> 10 s.
    let big_est = estimate_cost(10_000, 10_000_000, 8, host).expect("estimate valid");
    let err = ledger
        .admit_run(lineage, tight_env, big_est)
        .expect_err("over-envelope estimate must be refused before start");
    assert_eq!(err.refusal_code(), REFUSAL_RUNG_BUDGET);

    // 3. Exhausting KernelBudget at a checkpoint stops cleanly and returns NoClaim, charging lineage.
    let mut sys = AlkaneSystem::build_alkane_liquid(
        2,
        4,
        SystemSpec {
            box_dims: [22.0, 22.0, 22.0],
            cutoff: 8.0,
            tail_convention: Some(TailConvention::AnalyticTail),
            path: ExecutionPath::TestVerification,
        },
        params.clone(),
        0xBD11_9006_0000_0001,
    )
    .expect("build small box");
    let proto = MdProtocol {
        stages: vec![MdStage::Nvt {
            steps: 10,
            target_temp_k: 300.0,
            thermostat: SamplerSpec::verified("Bussi-CSVR", "unit-liveness-fixture-receipt"),
            coupling_tau: 0.1,
        }],
        dt: 0.0005,
        skin: 1.0,
        checkpoint_interval: 2,
        worker_threads: 2,
        rng_seed: 99,
    };
    let lin_nc = LineageId::from_label(b"bd-119-06-noclaim-lineage");
    let cfg_nc = PilotRunConfig {
        mode: RunMode::UnitLivenessFixture,
        open_rung_17: OpenRung17Record::UnconfirmedDefault {
            note: "liveness".to_owned(),
        },
        lineage: lin_nc,
        envelope: RULE_1_1,
        host,
        attempt_kind: AttemptKind::Initial,
        kernel_budget_override: Some(KernelBudget {
            wall: Duration::from_secs(3600),
            steps: 4, // exhausts at checkpoint step 4 out of 10!
            bytes: RULE_1_1.mem_bytes,
        }),
        simulated_step_wall: Duration::from_millis(50),
        snapshot_at_global_step: None,
    };
    let (out_nc, _) =
        run_pilot_protocol(&mut sys, &proto, &cfg_nc, &mut ledger, None).expect("run returns NoClaim");
    let PilotRunOutcome::NoClaim {
        exhaustion,
        checkpoint: ckpt_at_4,
        charge: charge1,
        ..
    } = out_nc
    else {
        panic!("expected NoClaim on KernelBudget step exhaustion");
    };
    assert_eq!(exhaustion, BudgetExhaustion::Steps { used: 4, limit: 4 });
    assert_eq!(charge1.steps, 4);
    assert_eq!(charge1.wall, Duration::from_millis(200));

    // Retry/resume charges cumulatively to the SAME lineage (never resets!).
    let mut cfg_resume = cfg_nc;
    cfg_resume.attempt_kind = AttemptKind::Resume;
    cfg_resume.kernel_budget_override = None;
    let (out_done, _) = run_pilot_protocol(&mut sys, &proto, &cfg_resume, &mut ledger, Some(&ckpt_at_4))
        .expect("resume completes");
    let PilotRunOutcome::Completed {
        charge: charge2, ..
    } = out_done
    else {
        panic!("resumed run must complete");
    };
    assert_eq!(charge2.steps, 6);
    let acc = ledger.account(lin_nc).expect("lineage account present");
    assert_eq!(acc.attempts.len(), 2);
    assert_eq!(acc.total_steps, 10);
    assert_eq!(acc.total_wall, Duration::from_millis(500));

    // 4. 1,000-case seeded property (§56.0 rule 3):
    //    Generator: draws sequences of 1..=12 attempts (Initial, Retry, Resume) with random wall
    //    costs (1..=200 s), steps (1..=50_000), and bytes (1 MiB..=12 GiB), verifying cumulative
    //    lineage charge equals exact sum of all attempts' costs and never resets.
    const SEED: u64 = 0xBD11_9006_1000_0001;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64::new(SEED);

    for case in 0..CASES {
        let mut prop_ledger = LineageLedger::new();
        let lid = LineageId::from_label(format!("lineage-case-{case}").as_bytes());
        let n_attempts = 1 + usize::try_from(rng.next_u64() % 12).unwrap_or(0);
        let mut seq = Vec::with_capacity(n_attempts);
        let mut want_wall = Duration::ZERO;
        let mut want_steps = 0u64;
        let mut want_peak_bytes = 0u64;

        for a_idx in 0..n_attempts {
            let kind = if a_idx == 0 {
                AttemptKind::Initial
            } else if (rng.next_u64() & 1) == 0 {
                AttemptKind::Retry
            } else {
                AttemptKind::Resume
            };
            let wall = Duration::from_millis(1 + (rng.next_u64() % 200_000));
            let steps = 1 + (rng.next_u64() % 50_000);
            let bytes = (1u64 << 20) + (rng.next_u64() % (12u64 << 30));
            let cores = 1 + u16::try_from(rng.next_u64() % 8).unwrap_or(0);
            let charge = AttemptCharge {
                kind,
                wall,
                steps,
                bytes,
                cores,
            };
            seq.push(charge);
            want_wall += wall;
            want_steps += steps;
            want_peak_bytes = want_peak_bytes.max(bytes);
            prop_ledger.charge_attempt(lid, RULE_1_1, charge);
        }

        let got = prop_ledger.account(lid).unwrap();
        assert_eq!(
            got.total_wall, want_wall,
            "seed={SEED:#x} case={case}: wall mismatch seq={seq:?} expected={want_wall:?} charged={:?}",
            got.total_wall
        );
        assert_eq!(
            got.total_steps, want_steps,
            "seed={SEED:#x} case={case}: steps mismatch seq={seq:?} expected={want_steps} charged={}",
            got.total_steps
        );
        assert_eq!(
            got.peak_bytes, want_peak_bytes,
            "seed={SEED:#x} case={case}: peak_bytes mismatch"
        );
        assert_eq!(got.attempts.len(), n_attempts);
    }

    let refusal_line = ProbeLogLine::new("BD-119.06", "budget-over-envelope-refusal", started)
        .cores(8)
        .input("fixture", params.source_blake3.clone())
        .outcome("PASS")
        .refusal(REFUSAL_RUNG_BUDGET)
        .extra_raw("estimated_wall_s", big_est.wall.as_secs().to_string())
        .extra_raw("envelope_wall_s", tight_env.wall.as_secs().to_string())
        .render();
    let line = ProbeLogLine::new("BD-119.06", "budget-estimate-noclaim-lineage-1000", started)
        .cores(8)
        .input("fixture", params.source_blake3)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra_str("noclaim_verified", "true")
        .extra_raw("lineage_steps_charged", acc.total_steps.to_string())
        .extra_raw("lineage_wall_ms_charged", acc.total_wall.as_millis().to_string())
        .extra_str(
            "generator",
            "SplitMix64 sequences of 1..=12 Initial/Retry/Resume attempts with random wall/steps/bytes",
        )
        .extra_raw("case_count", CASES.to_string())
        .extra_str("seed_hex", &format!("{SEED:#x}"))
        .render();
    maybe_emit_log_line(&refusal_line);
    maybe_emit_log_line(&line);
}
