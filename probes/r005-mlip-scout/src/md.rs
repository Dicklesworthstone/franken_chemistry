//! Deterministic symplectic Velocity-Verlet NVE molecular dynamics in Angstrom / fs / eV / amu
//! (`FW-55.02` conservative energy-conservation gate & `FW-55.03` foundation).

use crate::potential::{ANG_TO_BOHR, ClaimClass, ConservativePotential, HARTREE_TO_EV, PROVENANCE_TAG, PotentialError};

/// `1 eV / (amu * Angstrom^2)` converted to `Angstrom / fs^2` acceleration per `(eV / Ang) / amu`.
/// Exact CODATA: `e_C / (u_kg * 1e-20) * 1e-30 = e_C / (u_kg * 1e10)`.
const EV_PER_AMU_ANG_TO_ANG_PER_FS2: f64 = 0.009_648_533_212_331;

/// `0.5 * amu * (Angstrom / fs)^2` -> `eV`: `0.5 / EV_PER_AMU_ANG_TO_ANG_PER_FS2`.
const HALF_AMU_ANG2_PER_FS2_TO_EV: f64 = 0.5 / EV_PER_AMU_ANG_TO_ANG_PER_FS2;

/// Boltzmann constant in `eV / K` (exact SI 2019).
const KB_EV_PER_K: f64 = 8.617_333_262_145_179e-5;

/// Standard atomic masses (amu) for `aimnet2-rxn` supported elements (`H, C, N, O`).
pub fn atomic_mass_amu(z: u8) -> Result<f64, PotentialError> {
    match z {
        1 => Ok(1.007_94),
        6 => Ok(12.0107),
        7 => Ok(14.0067),
        8 => Ok(15.9994),
        _ => Err(PotentialError::new(
            "FCHEM-RUNG-MLIP-OOD",
            format!("no built-in MD atomic mass for Z={z}"),
            "Supply explicit masses or restrict to {H, C, N, O}.",
        )),
    }
}

/// Deterministic SplitMix64 PRNG for reproducible Maxwell–Boltzmann initial velocities.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_open01(&mut self) -> f64 {
        let u = (self.next_u64() >> 11) as f64;
        (u + 0.5) / ((1u64 << 53) as f64)
    }

    fn next_normal(&mut self) -> f64 {
        let u1 = self.next_open01();
        let u2 = self.next_open01();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

/// Configuration for a deterministic NVE Velocity-Verlet trajectory.
#[derive(Clone, Copy, Debug)]
pub struct NveMdConfig {
    /// Timestep in femtoseconds (e.g. `0.25` fs for O-H stretches).
    pub dt_fs: f64,
    /// Number of Velocity-Verlet steps (e.g. `200`).
    pub n_steps: usize,
    /// Target initial instantaneous kinetic temperature in Kelvin (COM momentum removed).
    pub init_temp_k: f64,
    /// Deterministic PRNG seed for initial velocities.
    pub seed: u64,
}

/// One step sample emitted during NVE integration.
#[derive(Clone, Copy, Debug)]
pub struct NveStepSample {
    pub step: usize,
    pub time_fs: f64,
    pub e_pot_ev: f64,
    pub e_kin_ev: f64,
    pub e_tot_ev: f64,
    pub temp_k: f64,
    pub com_drift_ang: f64,
}

/// Summary of an NVE Velocity-Verlet trajectory.
#[derive(Clone, Debug)]
pub struct NveMdResult {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub n_steps: usize,
    pub dt_fs: f64,
    pub e_tot_initial_ev: f64,
    pub max_abs_delta_e_ev: f64,
    pub rms_delta_e_ev: f64,
    pub drift_slope_ev_per_fs: f64,
    pub max_com_drift_ang: f64,
    pub final_coords_ang: Vec<[f64; 3]>,
    pub samples: Vec<NveStepSample>,
}

fn eval_pot_ang<P: ConservativePotential>(
    pot: &P,
    z: &[u8],
    r_ang: &[[f64; 3]],
) -> Result<(f64, Vec<[f64; 3]>), PotentialError> {
    let r_bohr: Vec<[f64; 3]> = r_ang
        .iter()
        .map(|r| [r[0] * ANG_TO_BOHR, r[1] * ANG_TO_BOHR, r[2] * ANG_TO_BOHR])
        .collect();
    let (e_ha, f_au) = pot.eval(z, &r_bohr)?;
    let ha_per_bohr_to_ev_per_ang = HARTREE_TO_EV * ANG_TO_BOHR;
    let f_ev_ang: Vec<[f64; 3]> = f_au
        .into_iter()
        .map(|f| {
            [
                f[0] * ha_per_bohr_to_ev_per_ang,
                f[1] * ha_per_bohr_to_ev_per_ang,
                f[2] * ha_per_bohr_to_ev_per_ang,
            ]
        })
        .collect();
    Ok((e_ha * HARTREE_TO_EV, f_ev_ang))
}

fn center_of_mass(r: &[[f64; 3]], masses: &[f64], m_tot: f64) -> [f64; 3] {
    let mut c = [0.0_f64; 3];
    for (ri, &m) in r.iter().zip(masses.iter()) {
        c[0] += m * ri[0];
        c[1] += m * ri[1];
        c[2] += m * ri[2];
    }
    [c[0] / m_tot, c[1] / m_tot, c[2] / m_tot]
}

fn kinetic_energy_ev(v: &[[f64; 3]], masses: &[f64]) -> f64 {
    let mut ke = 0.0_f64;
    for (vi, &m) in v.iter().zip(masses.iter()) {
        let v2 = vi[0] * vi[0] + vi[1] * vi[1] + vi[2] * vi[2];
        ke += HALF_AMU_ANG2_PER_FS2_TO_EV * m * v2;
    }
    ke
}

/// Run symplectic Velocity-Verlet NVE MD over any [`ConservativePotential`].
pub fn run_nve_md_angstrom<P: ConservativePotential>(
    pot: &P,
    z: &[u8],
    init_coords_ang: &[[f64; 3]],
    cfg: NveMdConfig,
) -> Result<NveMdResult, PotentialError> {
    if !cfg.dt_fs.is_finite() || cfg.dt_fs <= 0.0 {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("dt_fs={} must be finite > 0", cfg.dt_fs),
            "Choose a positive timestep (e.g. 0.25 fs).",
        ));
    }
    if !cfg.init_temp_k.is_finite() || cfg.init_temp_k < 0.0 {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("init_temp_k={} must be finite >= 0", cfg.init_temp_k),
            "Choose a non-negative initial temperature in Kelvin.",
        ));
    }
    if z.is_empty() || z.len() != init_coords_ang.len() {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "invalid geometry lengths for NVE MD",
            "Provide non-empty matching atomic numbers and coordinates.",
        ));
    }

    let n = z.len();
    let mut masses = Vec::with_capacity(n);
    let mut m_tot = 0.0_f64;
    for &zi in z {
        let m = atomic_mass_amu(zi)?;
        masses.push(m);
        m_tot += m;
    }

    let mut r = init_coords_ang.to_vec();
    let com0 = center_of_mass(&r, &masses, m_tot);

    let mut rng = SplitMix64(cfg.seed);
    let mut v = vec![[0.0_f64; 3]; n];
    let dof = if n > 1 { (3 * n - 3) as f64 } else { 3.0 };
    if cfg.init_temp_k > 0.0 && n > 1 {
        let mut p_com = [0.0_f64; 3];
        for i in 0..n {
            let sigma_v = (KB_EV_PER_K * cfg.init_temp_k * EV_PER_AMU_ANG_TO_ANG_PER_FS2 / masses[i])
                .sqrt();
            v[i] = [
                sigma_v * rng.next_normal(),
                sigma_v * rng.next_normal(),
                sigma_v * rng.next_normal(),
            ];
            for d in 0..3 {
                p_com[d] += masses[i] * v[i][d];
            }
        }
        for vi in &mut v {
            for d in 0..3 {
                vi[d] -= p_com[d] / m_tot;
            }
        }
        let ke_cur = kinetic_energy_ev(&v, &masses);
        let ke_target = 0.5 * dof * KB_EV_PER_K * cfg.init_temp_k;
        if ke_cur > 0.0 {
            let scale = (ke_target / ke_cur).sqrt();
            for vi in &mut v {
                vi[0] *= scale;
                vi[1] *= scale;
                vi[2] *= scale;
            }
        }
    }

    let (mut e_pot, mut f) = eval_pot_ang(pot, z, &r)?;
    if !e_pot.is_finite() || f.iter().any(|fi| !fi[0].is_finite() || !fi[1].is_finite() || !fi[2].is_finite()) {
        return Err(PotentialError::new(
            "FCHEM-NUM-NONFINITE",
            "non-finite initial potential energy or force in NVE MD",
            "Inspect initial geometry and potential domain.",
        ));
    }
    let e_kin0 = kinetic_energy_ev(&v, &masses);
    let e_tot0 = e_pot + e_kin0;
    let mut samples = Vec::with_capacity(cfg.n_steps + 1);
    samples.push(NveStepSample {
        step: 0,
        time_fs: 0.0,
        e_pot_ev: e_pot,
        e_kin_ev: e_kin0,
        e_tot_ev: e_tot0,
        temp_k: (2.0 * e_kin0) / (dof * KB_EV_PER_K),
        com_drift_ang: 0.0,
    });

    let half_dt = 0.5 * cfg.dt_fs;
    let mut max_abs_de = 0.0_f64;
    let mut sum_sq_de = 0.0_f64;
    let mut max_com_drift = 0.0_f64;

    for step in 1..=cfg.n_steps {
        for i in 0..n {
            let inv_m = EV_PER_AMU_ANG_TO_ANG_PER_FS2 / masses[i];
            for d in 0..3 {
                let vh = v[i][d] + half_dt * f[i][d] * inv_m;
                v[i][d] = vh;
                r[i][d] += cfg.dt_fs * vh;
            }
        }
        let (ep_new, f_new) = eval_pot_ang(pot, z, &r)?;
        if !ep_new.is_finite() || f_new.iter().any(|fi| !fi[0].is_finite() || !fi[1].is_finite() || !fi[2].is_finite()) {
            return Err(PotentialError::new(
                "FCHEM-NUM-NONFINITE",
                format!("non-finite potential energy or force at NVE step {step}"),
                "Reduce timestep dt_fs or inspect trajectory.",
            ));
        }
        for i in 0..n {
            let inv_m = EV_PER_AMU_ANG_TO_ANG_PER_FS2 / masses[i];
            for d in 0..3 {
                v[i][d] += half_dt * f_new[i][d] * inv_m;
            }
        }
        e_pot = ep_new;
        f = f_new;
        let e_kin = kinetic_energy_ev(&v, &masses);
        let e_tot = e_pot + e_kin;
        let de = e_tot - e_tot0;
        max_abs_de = max_abs_de.max(de.abs());
        sum_sq_de += de * de;
        let com = center_of_mass(&r, &masses, m_tot);
        let com_d = ((com[0] - com0[0]).powi(2)
            + (com[1] - com0[1]).powi(2)
            + (com[2] - com0[2]).powi(2))
        .sqrt();
        max_com_drift = max_com_drift.max(com_d);
        samples.push(NveStepSample {
            step,
            time_fs: (step as f64) * cfg.dt_fs,
            e_pot_ev: e_pot,
            e_kin_ev: e_kin,
            e_tot_ev: e_tot,
            temp_k: (2.0 * e_kin) / (dof * KB_EV_PER_K),
            com_drift_ang: com_d,
        });
    }

    // Ordinary least-squares drift slope dE_tot/dt (eV/fs).
    let m_cnt = samples.len() as f64;
    let t_mean = samples.iter().map(|s| s.time_fs).sum::<f64>() / m_cnt;
    let e_mean = samples.iter().map(|s| s.e_tot_ev - e_tot0).sum::<f64>() / m_cnt;
    let mut num = 0.0_f64;
    let mut den = 0.0_f64;
    for s in &samples {
        let dt = s.time_fs - t_mean;
        num += dt * ((s.e_tot_ev - e_tot0) - e_mean);
        den += dt * dt;
    }
    let drift_slope = if den > 0.0 { num / den } else { 0.0 };
    let rms_de = if cfg.n_steps > 0 {
        (sum_sq_de / (cfg.n_steps as f64)).sqrt()
    } else {
        0.0
    };

    Ok(NveMdResult {
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        n_steps: cfg.n_steps,
        dt_fs: cfg.dt_fs,
        e_tot_initial_ev: e_tot0,
        max_abs_delta_e_ev: max_abs_de,
        rms_delta_e_ev: rms_de,
        drift_slope_ev_per_fs: drift_slope,
        max_com_drift_ang: max_com_drift,
        final_coords_ang: r,
        samples,
    })
}
