//! `BD-119.08` CGR-06 two-direction arm: integrator order on the harmonic oscillator.
//!
//! - Honest `pd10-oscillator`: engine `VelocityVerlet` gives energy-error ratio `4.0` under `dt`
//!   halving (strictly inside `CG1-05`'s `[3.6, 4.4]` band).
//! - Planted `pd23-no-half-kick`: test-only integrator with the closing half-kick left out of the
//!   reported state (so energy is read from the half-step velocity), giving ratio `~2.0–2.33`
//!   strictly outside `[3.6, 4.4]`. Asserts "outside `[3.6, 4.4]`" (never hard-coded `~2`).
//! - 1,000-case seeded property using `BD-119.04`'s generator (`omega*dt <= 0.5`).

#![forbid(unsafe_code)]

use std::time::Instant;

use w7_md_pilot::b3;
use w7_md_pilot::log::{ProbeLogLine, SplitMix64, maybe_emit_log_line};
use w7_md_pilot::verlet::harmonic_dt_halving_ratio;

const CG1_05_LO: f64 = 3.6;
const CG1_05_HI: f64 = 4.4;

/// Planted test-only `PD-23` first-order integrator: omits the closing half-kick from the reported
/// state so energy is evaluated using the half-step velocity `p_half` (first-order error `O(dt)`).
fn run_pd23_no_closing_half_kick(omega: f64, q0: f64, p0: f64, dt: f64, steps: usize) -> f64 {
    let mut q = q0;
    let mut p = p0;
    let e0 = 0.5 * (p * p + (omega * q) * (omega * q));
    let mut max_rel = 0.0_f64;
    for _ in 0..steps {
        let f = -(omega * omega) * q;
        let p_half = p + 0.5 * dt * f;
        let q_new = q + dt * p_half;
        let f_new = -(omega * omega) * q_new;
        let p_new = p_half + 0.5 * dt * f_new;
        // PD-23 defect: closing half-kick omitted from reported velocity -> read energy from p_half.
        let e_reported = 0.5 * (p_half * p_half + (omega * q_new) * (omega * q_new));
        let rel = (e_reported - e0).abs() / e0;
        if rel > max_rel {
            max_rel = rel;
        }
        q = q_new;
        p = p_new;
    }
    max_rel
}

fn pd23_dt_halving_ratio(omega: f64, q0: f64, p0: f64, dt: f64, t_total: f64) -> f64 {
    let steps_coarse = ((t_total / dt).round() as usize).max(20);
    let steps_fine = steps_coarse * 2;
    let e_coarse = run_pd23_no_closing_half_kick(omega, q0, p0, dt, steps_coarse);
    let e_fine = run_pd23_no_closing_half_kick(omega, q0, p0, 0.5 * dt, steps_fine);
    e_coarse / e_fine
}

fn in_cg1_05_band(ratio: f64) -> bool {
    (CG1_05_LO..=CG1_05_HI).contains(&ratio)
}

/// BD-119.08: Honest `pd10-oscillator` passes inside `[3.6, 4.4]` at ratio `4.0`; planted
/// `pd23-no-half-kick` falls outside `[3.6, 4.4]` and fails; 1,000-case seeded property holds
/// for both directions across `omega*dt <= 0.5`.
#[test]
fn bd_119_08_pd10_honest_passes_and_pd23_planted_fails_1000_seeded() {
    let started = Instant::now();

    // 1. Canonical PD-10 honest control (omega=1, q0=1, p0=0, dt=0.1, T=200).
    let honest_ratio = harmonic_dt_halving_ratio(1.0, 1.0, 0.0, 0.1, 200.0);
    assert!(
        in_cg1_05_band(honest_ratio) && (honest_ratio - 4.0).abs() < 0.01,
        "fixture=pd10-oscillator omega*dt=0.10 band=[{CG1_05_LO}, {CG1_05_HI}] measured={honest_ratio:.6}"
    );

    // 2. Planted PD-23 (closing half-kick omitted from reported state) MUST fall outside [3.6, 4.4].
    let planted_ratio = pd23_dt_halving_ratio(1.0, 1.0, 0.0, 0.1, 200.0);
    if in_cg1_05_band(planted_ratio) {
        panic!(
            "planted defect not detected (CGR-06): fixture=pd23-no-half-kick omega*dt=0.10 band=[{CG1_05_LO}, {CG1_05_HI}] measured={planted_ratio:.6}"
        );
    }

    let honest_line = ProbeLogLine::new("BD-119.08", "pd10-oscillator/honest-pd10", started)
        .input("case", b3::digest(b"pd10-oscillator:omega=1,q0=1,p0=0,dt=0.1,T=200"))
        .outcome("PASS")
        .extra_str("variant", "pd10-oscillator")
        .extra_raw("measured_ratio", format!("{honest_ratio:.6}"))
        .render();
    let planted_line = ProbeLogLine::new("BD-119.08", "pd10-oscillator/planted-pd23-no-half-kick", started)
        .input("case", b3::digest(b"pd23-no-half-kick:omega=1,q0=1,p0=0,dt=0.1,T=200"))
        .outcome("FAIL")
        .extra_str("variant", "pd23-no-half-kick")
        .extra_raw("measured_ratio", format!("{planted_ratio:.6}"))
        .render();
    maybe_emit_log_line(&honest_line);
    maybe_emit_log_line(&planted_line);

    // 3. 1,000-case seeded property (§56.0 rule 3) using BD-119.04's generator (`omega*dt <= 0.5`).
    const SEED: u64 = 0xBD11_9008_1000_0023;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64::new(SEED);
    let mut min_honest = f64::INFINITY;
    let mut max_honest = f64::NEG_INFINITY;
    let mut min_planted = f64::INFINITY;
    let mut max_planted = f64::NEG_INFINITY;

    for case in 0..CASES {
        let omega = rng.range_f64(0.25, 4.0);
        let amp = rng.range_f64(0.5, 3.0);
        let phase = rng.range_f64(0.0, 2.0 * std::f64::consts::PI);
        let wdt = rng.range_f64(0.05, 0.50);
        let dt = wdt / omega;
        let q0 = amp * phase.cos();
        let p0 = -amp * omega * phase.sin();
        let t_total = 200.0 / omega;

        let rh = harmonic_dt_halving_ratio(omega, q0, p0, dt, t_total);
        if !in_cg1_05_band(rh) {
            panic!(
                "seed={SEED:#x} case={case} variant=pd10-oscillator omega*dt={wdt:.4} band=[{CG1_05_LO}, {CG1_05_HI}] measured={rh:.6}"
            );
        }
        let rp = pd23_dt_halving_ratio(omega, q0, p0, dt, t_total);
        if in_cg1_05_band(rp) {
            panic!(
                "planted defect not detected (CGR-06): seed={SEED:#x} case={case} variant=pd23-no-half-kick omega*dt={wdt:.4} band=[{CG1_05_LO}, {CG1_05_HI}] measured={rp:.6}"
            );
        }
        min_honest = min_honest.min(rh);
        max_honest = max_honest.max(rh);
        min_planted = min_planted.min(rp);
        max_planted = max_planted.max(rp);
    }

    let prop_line = ProbeLogLine::new("BD-119.08", "pd10-oscillator/property-1000", started)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra_raw("honest_ratio_min", format!("{min_honest:.4}"))
        .extra_raw("honest_ratio_max", format!("{max_honest:.4}"))
        .extra_raw("planted_ratio_min", format!("{min_planted:.4}"))
        .extra_raw("planted_ratio_max", format!("{max_planted:.4}"))
        .extra_str(
            "generator",
            "SplitMix64 BD-119.04 harmonic generator: omega in [0.25,4.0], amp in [0.5,3.0], phase in [0,2pi), omega*dt in [0.05,0.50], T=200/omega",
        )
        .extra_raw("case_count", CASES.to_string())
        .extra_str("seed_hex", &format!("{SEED:#x}"))
        .render();
    maybe_emit_log_line(&prop_line);
}
