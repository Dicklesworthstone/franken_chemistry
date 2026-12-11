//! `BD-188.04`: Per-term central finite-difference verification and Newton's third law (`ΣF = 0`)
//! across 64 seeded random configurations per force term (`§17.1`, `§21.2`, `§56.0 rule 3`).
//!
//! Every stochastic-fixture parameter below is explicitly declared before the test runs and
//! marked as **chosen** (no OPEN item fixes them; §21.2 rule):
//! - `CONFIGS_PER_TERM = 64` (chosen; BD-188.04 default `[U]`)
//! - `FD_STEP_H = 1.0e-6` Å (chosen central-difference step)
//! - `FD_ABS_TOL = 1.0e-6`, `FD_REL_TOL = 1.0e-6` (chosen central-FD agreement tolerances)
//! - `NEWTON3_REL_TOL = 1.0e-11` (chosen `ΣF = 0` floating-point rounding bound)
//! - `SEED = 0xBD18_8004_0000_0064` (committed SplitMix64 generator seed)

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::time::Instant;

use w7_md_pilot::all_atom_ff::{AllAtomForceField, SAGE_COULOMB_14_SOURCE};
use w7_md_pilot::b3;
use w7_md_pilot::bonded::{
    AllAtomSystem, AllAtomTermMask, AllAtomTopology, AngleTerm, AtomType, BondTerm,
    BoundaryCondition, ExclusionTable, FourierTorsionTerm, RbTorsionTerm, evaluate_all_atom_forces,
};
use w7_md_pilot::electrostatics::{COULOMB_KCAL_A_PER_E2, ElectrostaticsScheme};
use w7_md_pilot::log::{ProbeLogLine, SplitMix64, maybe_emit_bd188_log_line};
use w7_md_pilot::system::TailConvention;

/// Chosen per-term configuration count (`BD-188.04` default `[U]`, §21.2).
const CONFIGS_PER_TERM: usize = 64;

/// Chosen central finite-difference step `h` in Angstrom (§21.2).
const FD_STEP_H: f64 = 1.0e-6;

/// Chosen finite-difference absolute and relative agreement tolerances (§21.2).
const FD_ABS_TOL: f64 = 1.0e-6;
const FD_REL_TOL: f64 = 1.0e-6;

/// Chosen Newton's-third-law `ΣF = 0` relative rounding tolerance (§21.2).
const NEWTON3_REL_TOL: f64 = 1.0e-11;

/// Committed deterministic PRNG seed (`§56.0 rule 3`).
const SEED: u64 = 0xBD18_8004_0000_0064;

fn sage_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("ff")
        .join("openff_sage_dev.toml")
}

/// Verify analytic forces against central finite differences `-(U(r+h) - U(r-h)) / (2h)` and
/// Newton's third law `ΣF = 0` on a single configuration. Returns `(worst_fd_err, sigma_f_norm)`.
fn verify_config_fd_and_newton3(
    term_name: &str,
    seed: u64,
    case_idx: usize,
    sys: &AllAtomSystem,
    positions: &[[f64; 3]],
    bc: BoundaryCondition,
    mask: AllAtomTermMask,
) -> (f64, f64) {
    let eval = evaluate_all_atom_forces(sys, positions, bc, mask);
    let n = positions.len();
    let max_f = eval
        .forces
        .iter()
        .map(|f| (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt())
        .fold(1.0_f64, f64::max);

    let sigma_f = eval.net_force_norm();
    assert!(
        sigma_f <= NEWTON3_REL_TOL * max_f,
        "BD-188.04 Newton3 failed: seed={seed:#x} term={term_name} case={case_idx} |ΣF|={sigma_f:.3e} > tol={:.3e} positions={positions:?} forces={:?}",
        NEWTON3_REL_TOL * max_f,
        eval.forces
    );

    let mut pos_work = positions.to_vec();
    let mut worst_fd_err = 0.0_f64;
    for i in 0..n {
        for axis in 0..3 {
            let orig = pos_work[i][axis];
            pos_work[i][axis] = orig + FD_STEP_H;
            let u_plus = evaluate_all_atom_forces(sys, &pos_work, bc, mask).total_potential();
            pos_work[i][axis] = orig - FD_STEP_H;
            let u_minus = evaluate_all_atom_forces(sys, &pos_work, bc, mask).total_potential();
            pos_work[i][axis] = orig;

            let f_fd = -(u_plus - u_minus) / (2.0 * FD_STEP_H);
            let f_an = eval.forces[i][axis];
            let err = (f_an - f_fd).abs();
            let tol = FD_ABS_TOL + FD_REL_TOL * f_an.abs().max(f_fd.abs());
            if err > worst_fd_err {
                worst_fd_err = err;
            }
            assert!(
                err <= tol,
                "BD-188.04 FD mismatch: seed={seed:#x} term={term_name} case={case_idx} atom={i} axis={axis} analytic={f_an:.12e} fd={f_fd:.12e} err={err:.3e} tol={tol:.3e} positions={positions:?}"
            );
        }
    }
    (worst_fd_err, sigma_f)
}

fn emit_term_log(
    started: Instant,
    ff_digest: &str,
    term_name: &str,
    worst_fd: f64,
    worst_n3: f64,
) {
    let line = ProbeLogLine::new("BD-188.04", format!("force-fd/{term_name}"), started)
        .input("ff_fixture", ff_digest.to_owned())
        .input("seed", format!("seed:{SEED}"))
        .input(
            "cases",
            b3::digest(format!("cases={CONFIGS_PER_TERM};h={FD_STEP_H:.1e}").as_bytes()),
        )
        .extra_str("term", term_name)
        .extra_str("generator", "SplitMix64 64 random configurations per term (chosen)")
        .extra_raw("case_count", CONFIGS_PER_TERM.to_string())
        .extra_raw("fd_step_h_chosen", format!("{FD_STEP_H:.1e}"))
        .extra_raw("fd_rel_tol_chosen", format!("{FD_REL_TOL:.1e}"))
        .extra_raw("worst_fd_err", format!("{worst_fd:.6e}"))
        .extra_raw("worst_sigma_f_norm", format!("{worst_n3:.6e}"))
        .render();
    maybe_emit_bd188_log_line(&line);
}

/// Draw a well-conditioned 4-atom dihedral configuration avoiding collinear degeneracy.
fn random_noncollinear_quad(rng: &mut SplitMix64) -> Vec<[f64; 3]> {
    let p0 = [
        rng.range_f64(-1.0, 1.0),
        rng.range_f64(-1.0, 1.0),
        rng.range_f64(-1.0, 1.0),
    ];
    let p1 = [
        p0[0] + rng.range_f64(1.2, 1.8),
        p0[1] + rng.range_f64(-0.4, 0.4),
        p0[2] + rng.range_f64(-0.4, 0.4),
    ];
    let p2 = [
        p1[0] + rng.range_f64(0.3, 1.1),
        p1[1] + rng.range_f64(0.9, 1.5),
        p1[2] + rng.range_f64(-0.4, 0.4),
    ];
    let phi = rng.range_f64(-std::f64::consts::PI, std::f64::consts::PI);
    let p3 = [
        p2[0] + 1.2 * phi.cos() + rng.range_f64(0.2, 0.6),
        p2[1] + rng.range_f64(-0.5, 0.5),
        p2[2] + 1.2 * phi.sin() + rng.range_f64(-0.2, 0.2),
    ];
    vec![p0, p1, p2, p3]
}

/// `BD-188.04`: All 8 force terms checked against central finite differences and Newton's third
/// law across 64 seeded random configurations each (`512` configurations total).
#[test]
fn bd_188_04_all_force_terms_central_fd_and_newton3_64_seeded_configs() {
    let ff = AllAtomForceField::load_from_file(&sage_fixture_path()).expect("load Sage fixture");
    let ff_digest = ff.ff_ref.source_blake3.clone();
    let mut rng = SplitMix64::new(SEED);

    let c1 = ff.atom_types.get("c_sp3_me").unwrap().clone();
    let c2 = ff.atom_types.get("c_sp3_ch2o").unwrap().clone();
    let o_oh = ff.atom_types.get("o_oh").unwrap().clone();
    let h_o = ff.atom_types.get("h_o").unwrap().clone();
    let b_cc = *ff.bonds.get("C-C").unwrap();
    let a_cco = *ff.angles.get("C-C-O").unwrap();
    let rb_cccc = *ff.rb_torsions.get("C-C-C-C").unwrap();

    // 1. Harmonic bond (64 configs)
    {
        let t0 = Instant::now();
        let topo = AllAtomTopology::try_new(
            vec![c1.clone(), c2.clone()],
            vec![BondTerm { i: 0, j: 1, params: b_cc }],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            ExclusionTable::from_sets([(0, 1)], std::iter::empty()),
            ff.scale_14.clone(),
        )
        .unwrap();
        let sys = AllAtomSystem::try_new(
            topo,
            10.0,
            TailConvention::Truncated,
            Some(ElectrostaticsScheme::DirectIsolated {
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
        )
        .unwrap();
        let mask = AllAtomTermMask { bonds: true, ..AllAtomTermMask::NONE };
        let (mut w_fd, mut w_n3) = (0.0_f64, 0.0_f64);
        for case in 0..CONFIGS_PER_TERM {
            let r = rng.range_f64(1.15, 2.05);
            let dir = random_unit_vec(&mut rng);
            let p0 = [rng.range_f64(-2.0, 2.0), rng.range_f64(-2.0, 2.0), rng.range_f64(-2.0, 2.0)];
            let p1 = [p0[0] + r * dir[0], p0[1] + r * dir[1], p0[2] + r * dir[2]];
            let (fd, n3) = verify_config_fd_and_newton3(
                "harmonic_bond",
                SEED,
                case,
                &sys,
                &[p0, p1],
                BoundaryCondition::Isolated,
                mask,
            );
            w_fd = w_fd.max(fd);
            w_n3 = w_n3.max(n3);
        }
        emit_term_log(t0, &ff_digest, "harmonic_bond", w_fd, w_n3);
    }

    // 2. Harmonic angle (64 configs)
    {
        let t0 = Instant::now();
        let topo = AllAtomTopology::try_new(
            vec![c1.clone(), c2.clone(), o_oh.clone()],
            Vec::new(),
            vec![AngleTerm { i: 0, j: 1, k: 2, params: a_cco }],
            Vec::new(),
            Vec::new(),
            ExclusionTable::empty(),
            ff.scale_14.clone(),
        )
        .unwrap();
        let sys = AllAtomSystem::try_new(
            topo,
            10.0,
            TailConvention::Truncated,
            Some(ElectrostaticsScheme::DirectIsolated {
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
        )
        .unwrap();
        let mask = AllAtomTermMask { angles: true, ..AllAtomTermMask::NONE };
        let (mut w_fd, mut w_n3) = (0.0_f64, 0.0_f64);
        for case in 0..CONFIGS_PER_TERM {
            let p1 = [rng.range_f64(-1.0, 1.0), rng.range_f64(-1.0, 1.0), rng.range_f64(-1.0, 1.0)];
            let r1 = rng.range_f64(1.2, 1.8);
            let r2 = rng.range_f64(1.2, 1.8);
            let theta = rng.range_f64(0.65, 2.60); // well away from 0 / pi collinear singularity
            let p0 = [p1[0] + r1, p1[1] + rng.range_f64(-0.2, 0.2), p1[2] + rng.range_f64(-0.2, 0.2)];
            let p2 = [
                p1[0] + r2 * theta.cos(),
                p1[1] + r2 * theta.sin(),
                p1[2] + rng.range_f64(-0.3, 0.3),
            ];
            let (fd, n3) = verify_config_fd_and_newton3(
                "harmonic_angle",
                SEED,
                case,
                &sys,
                &[p0, p1, p2],
                BoundaryCondition::Isolated,
                mask,
            );
            w_fd = w_fd.max(fd);
            w_n3 = w_n3.max(n3);
        }
        emit_term_log(t0, &ff_digest, "harmonic_angle", w_fd, w_n3);
    }

    // 3. Fourier proper torsion (64 configs, combining n=1, n=2 with non-zero phase, and n=3)
    {
        let t0 = Instant::now();
        let topo = AllAtomTopology::try_new(
            vec![c1.clone(), c2.clone(), o_oh.clone(), h_o.clone()],
            Vec::new(),
            Vec::new(),
            vec![
                FourierTorsionTerm {
                    i: 0,
                    j: 1,
                    k: 2,
                    l: 3,
                    k_barrier: 0.35,
                    periodicity: 1,
                    phase_rad: 0.0,
                },
                FourierTorsionTerm {
                    i: 0,
                    j: 1,
                    k: 2,
                    l: 3,
                    k_barrier: 0.42,
                    periodicity: 2,
                    phase_rad: 0.75,
                },
                FourierTorsionTerm {
                    i: 0,
                    j: 1,
                    k: 2,
                    l: 3,
                    k_barrier: 0.21,
                    periodicity: 3,
                    phase_rad: std::f64::consts::PI,
                },
            ],
            Vec::new(),
            ExclusionTable::empty(),
            ff.scale_14.clone(),
        )
        .unwrap();
        let sys = AllAtomSystem::try_new(
            topo,
            10.0,
            TailConvention::Truncated,
            Some(ElectrostaticsScheme::DirectIsolated {
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
        )
        .unwrap();
        let mask = AllAtomTermMask {
            fourier_torsions: true,
            ..AllAtomTermMask::NONE
        };
        let (mut w_fd, mut w_n3) = (0.0_f64, 0.0_f64);
        for case in 0..CONFIGS_PER_TERM {
            let pts = random_noncollinear_quad(&mut rng);
            let (fd, n3) = verify_config_fd_and_newton3(
                "fourier_torsion",
                SEED,
                case,
                &sys,
                &pts,
                BoundaryCondition::Isolated,
                mask,
            );
            w_fd = w_fd.max(fd);
            w_n3 = w_n3.max(n3);
        }
        emit_term_log(t0, &ff_digest, "fourier_torsion", w_fd, w_n3);
    }

    // 4. Ryckaert-Bellemans torsion (64 configs)
    {
        let t0 = Instant::now();
        let topo = AllAtomTopology::try_new(
            vec![c1.clone(); 4],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![RbTorsionTerm {
                i: 0,
                j: 1,
                k: 2,
                l: 3,
                params: rb_cccc,
            }],
            ExclusionTable::empty(),
            ff.scale_14.clone(),
        )
        .unwrap();
        let sys = AllAtomSystem::try_new(
            topo,
            10.0,
            TailConvention::Truncated,
            Some(ElectrostaticsScheme::DirectIsolated {
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
        )
        .unwrap();
        let mask = AllAtomTermMask {
            rb_torsions: true,
            ..AllAtomTermMask::NONE
        };
        let (mut w_fd, mut w_n3) = (0.0_f64, 0.0_f64);
        for case in 0..CONFIGS_PER_TERM {
            let pts = random_noncollinear_quad(&mut rng);
            let (fd, n3) = verify_config_fd_and_newton3(
                "rb_torsion",
                SEED,
                case,
                &sys,
                &pts,
                BoundaryCondition::Isolated,
                mask,
            );
            w_fd = w_fd.max(fd);
            w_n3 = w_n3.max(n3);
        }
        emit_term_log(t0, &ff_digest, "rb_torsion", w_fd, w_n3);
    }

    // 5. erfc-damped real-space Coulomb pair (64 configs)
    {
        let t0 = Instant::now();
        let topo = AllAtomTopology::try_new(
            vec![o_oh.clone(), h_o.clone()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            ExclusionTable::empty(),
            ff.scale_14.clone(),
        )
        .unwrap();
        let sys = AllAtomSystem::try_new(
            topo,
            9.0,
            TailConvention::Truncated,
            Some(ElectrostaticsScheme::Ewald {
                alpha: 0.35,
                real_cutoff: 9.0,
                k_max: 4,
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
        )
        .unwrap();
        let mask = AllAtomTermMask {
            coulomb_real: true,
            ..AllAtomTermMask::NONE
        };
        let bc = BoundaryCondition::Periodic([20.0, 20.0, 20.0]);
        let (mut w_fd, mut w_n3) = (0.0_f64, 0.0_f64);
        for case in 0..CONFIGS_PER_TERM {
            let r = rng.range_f64(2.2, 7.5);
            let dir = random_unit_vec(&mut rng);
            let p0 = [rng.range_f64(2.0, 18.0), rng.range_f64(2.0, 18.0), rng.range_f64(2.0, 18.0)];
            let p1 = [
                (p0[0] + r * dir[0]).rem_euclid(20.0),
                (p0[1] + r * dir[1]).rem_euclid(20.0),
                (p0[2] + r * dir[2]).rem_euclid(20.0),
            ];
            let (fd, n3) = verify_config_fd_and_newton3(
                "erfc_real_pair",
                SEED,
                case,
                &sys,
                &[p0, p1],
                bc,
                mask,
            );
            w_fd = w_fd.max(fd);
            w_n3 = w_n3.max(n3);
        }
        emit_term_log(t0, &ff_digest, "erfc_real_pair", w_fd, w_n3);
    }

    // 6. Reciprocal-space Ewald term (64 configs on 6-atom neutral charged cluster)
    {
        let t0 = Instant::now();
        let q_pos = AtomType {
            name: "q_pos".to_owned(),
            element: "Na".to_owned(),
            mass_amu: 22.99,
            sigma_angstrom: 2.5,
            epsilon: 0.1,
            charge_e: 0.45,
        };
        let q_neg = AtomType {
            name: "q_neg".to_owned(),
            element: "Cl".to_owned(),
            mass_amu: 35.45,
            sigma_angstrom: 3.5,
            epsilon: 0.1,
            charge_e: -0.45,
        };
        let topo = AllAtomTopology::try_new(
            vec![
                q_pos.clone(),
                q_neg.clone(),
                q_pos.clone(),
                q_neg.clone(),
                q_pos,
                q_neg,
            ],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            ExclusionTable::empty(),
            ff.scale_14.clone(),
        )
        .unwrap();
        let sys = AllAtomSystem::try_new(
            topo,
            6.5,
            TailConvention::Truncated,
            Some(ElectrostaticsScheme::Ewald {
                alpha: 0.35,
                real_cutoff: 6.5,
                k_max: 4,
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
        )
        .unwrap();
        let mask = AllAtomTermMask {
            coulomb_recip: true,
            ..AllAtomTermMask::NONE
        };
        let bc = BoundaryCondition::Periodic([15.0, 15.0, 15.0]);
        let (mut w_fd, mut w_n3) = (0.0_f64, 0.0_f64);
        for case in 0..CONFIGS_PER_TERM {
            let mut pts = Vec::with_capacity(6);
            for _ in 0..6 {
                pts.push([
                    rng.range_f64(0.5, 14.5),
                    rng.range_f64(0.5, 14.5),
                    rng.range_f64(0.5, 14.5),
                ]);
            }
            let (fd, n3) = verify_config_fd_and_newton3(
                "ewald_reciprocal",
                SEED,
                case,
                &sys,
                &pts,
                bc,
                mask,
            );
            w_fd = w_fd.max(fd);
            w_n3 = w_n3.max(n3);
        }
        emit_term_log(t0, &ff_digest, "ewald_reciprocal", w_fd, w_n3);
    }

    // 7. 1-4 scaled pair (LJ scaled by Sage "0.5" + Coulomb scaled by Sage "0.8333333333", 64 configs)
    {
        let t0 = Instant::now();
        let topo = AllAtomTopology::try_new(
            vec![c1.clone(), o_oh.clone()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            ExclusionTable::from_sets(std::iter::empty(), [(0, 1)]),
            ff.scale_14.clone(),
        )
        .unwrap();
        let sys = AllAtomSystem::try_new(
            topo,
            10.0,
            TailConvention::Truncated,
            Some(ElectrostaticsScheme::DirectIsolated {
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
        )
        .unwrap();
        let mask = AllAtomTermMask {
            lj_14: true,
            coulomb_14: true,
            ..AllAtomTermMask::NONE
        };
        // Explicit check that 1-4 Coulomb energy uses verbatim Sage 0.8333333333 factor.
        let r_check = 3.2;
        let eval_check = evaluate_all_atom_forces(
            &sys,
            &[[0.0, 0.0, 0.0], [r_check, 0.0, 0.0]],
            BoundaryCondition::Isolated,
            AllAtomTermMask {
                coulomb_14: true,
                ..AllAtomTermMask::NONE
            },
        );
        let sage_s14: f64 = SAGE_COULOMB_14_SOURCE.parse().unwrap();
        let exp_c14 = sage_s14 * COULOMB_KCAL_A_PER_E2 * c1.charge_e * o_oh.charge_e / r_check;
        assert!(
            (eval_check.u_coul_14 - exp_c14).abs() < 1e-13,
            "1-4 Coulomb must match verbatim Sage 0.8333333333: got {} expected {exp_c14}",
            eval_check.u_coul_14
        );

        let (mut w_fd, mut w_n3) = (0.0_f64, 0.0_f64);
        for case in 0..CONFIGS_PER_TERM {
            let r = rng.range_f64(2.8, 6.5);
            let dir = random_unit_vec(&mut rng);
            let p0 = [rng.range_f64(-2.0, 2.0), rng.range_f64(-2.0, 2.0), rng.range_f64(-2.0, 2.0)];
            let p1 = [p0[0] + r * dir[0], p0[1] + r * dir[1], p0[2] + r * dir[2]];
            let (fd, n3) = verify_config_fd_and_newton3(
                "scaled_14_pair",
                SEED,
                case,
                &sys,
                &[p0, p1],
                BoundaryCondition::Isolated,
                mask,
            );
            w_fd = w_fd.max(fd);
            w_n3 = w_n3.max(n3);
        }
        emit_term_log(t0, &ff_digest, "scaled_14_pair", w_fd, w_n3);
    }

    // 8. LJ 12-6 nonbonded pair (64 configs, truncated-and-shifted)
    {
        let t0 = Instant::now();
        let topo = AllAtomTopology::try_new(
            vec![c1, o_oh],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            ExclusionTable::empty(),
            ff.scale_14.clone(),
        )
        .unwrap();
        let sys = AllAtomSystem::try_new(
            topo,
            9.0,
            TailConvention::TruncatedShifted,
            Some(ElectrostaticsScheme::DirectIsolated {
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
        )
        .unwrap();
        let mask = AllAtomTermMask {
            lj_nonbonded: true,
            ..AllAtomTermMask::NONE
        };
        let bc = BoundaryCondition::Periodic([20.0, 20.0, 20.0]);
        let (mut w_fd, mut w_n3) = (0.0_f64, 0.0_f64);
        for case in 0..CONFIGS_PER_TERM {
            let r = rng.range_f64(3.1, 7.8);
            let dir = random_unit_vec(&mut rng);
            let p0 = [rng.range_f64(2.0, 18.0), rng.range_f64(2.0, 18.0), rng.range_f64(2.0, 18.0)];
            let p1 = [
                (p0[0] + r * dir[0]).rem_euclid(20.0),
                (p0[1] + r * dir[1]).rem_euclid(20.0),
                (p0[2] + r * dir[2]).rem_euclid(20.0),
            ];
            let (fd, n3) = verify_config_fd_and_newton3(
                "lj_nonbonded",
                SEED,
                case,
                &sys,
                &[p0, p1],
                bc,
                mask,
            );
            w_fd = w_fd.max(fd);
            w_n3 = w_n3.max(n3);
        }
        emit_term_log(t0, &ff_digest, "lj_nonbonded", w_fd, w_n3);
    }
}

fn random_unit_vec(rng: &mut SplitMix64) -> [f64; 3] {
    let z = rng.range_f64(-1.0, 1.0);
    let phi = rng.range_f64(0.0, std::f64::consts::TAU);
    let r_xy = (1.0 - z * z).max(0.0).sqrt();
    [r_xy * phi.cos(), r_xy * phi.sin(), z]
}
