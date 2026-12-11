//! `BD-188.06`: Rigid-motion metamorphic invariance (`CG3-03`) and Ewald `alpha`-splitting
//! invariance (`CG2-03`).
//!
//! Uses the parameterized batteries in `w7_md_pilot::metamorphic` (shared with `BD-188.09`'s
//! planted `PD-28` run):
//! - Hand-built 3-atom rotation unit test;
//! - Isolated `SE(3)` invariance (`64` seeded configs, `|ΔE| < 1e-12`, equivariant forces, `ΣF = 0`);
//! - Periodic boundary lattice symmetries (`64` seeded configs, translations + 24 proper cubic
//!   rotations `SO(3) ∩ O_h` only);
//! - Ewald `alpha`-splitting invariance (`CG2-03` `< 1e-8` target, declared & marked chosen).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::time::Instant;

use w7_md_pilot::all_atom_ff::{AllAtomForceField, EthanolBuildSpec};
use w7_md_pilot::b3;
use w7_md_pilot::bonded::{
    AllAtomForceProvider, AllAtomSystem, AllAtomTermMask, AllAtomTopology, AngleTerm, BondTerm,
    BoundaryCondition, ExclusionTable, evaluate_all_atom_forces,
};
use w7_md_pilot::electrostatics::{COULOMB_KCAL_A_PER_E2, ElectrostaticsScheme};
use w7_md_pilot::log::{ProbeLogLine, maybe_emit_bd188_log_line};
use w7_md_pilot::metamorphic::{
    EWALD_SPLITTING_REL_TOL, EwaldSplittingSpec, apply_se3,
    check_ewald_alpha_splitting_invariance, mat_vec, rotation_matrix_axis_angle,
    run_isolated_rigid_motion_battery, run_periodic_lattice_battery,
};
use w7_md_pilot::system::TailConvention;

/// Chosen seeded configuration count (`BD-188.06` default `[U]`, §56.0 rule 3).
const METAMORPHIC_CASES: usize = 64;

/// Committed seeds for isolated and periodic rigid-motion batteries (`§56.0 rule 3`).
const SEED_ISOLATED: u64 = 0xBD18_8006_0000_0064;
const SEED_PERIODIC: u64 = 0xBD18_8006_1000_0064;

fn sage_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("ff")
        .join("openff_sage_dev.toml")
}

/// Hand-built 3-atom rotation unit test (`BD-188.06`): rotating and translating a C-C-O triad
/// leaves total energy invariant and rotates forces identically.
#[test]
fn bd_188_06_hand_built_three_atom_rotation_invariance() {
    let ff = AllAtomForceField::load_from_file(&sage_fixture_path()).expect("load Sage fixture");
    let c1 = ff.atom_types.get("c_sp3_me").unwrap().clone();
    let c2 = ff.atom_types.get("c_sp3_ch2o").unwrap().clone();
    let o = ff.atom_types.get("o_oh").unwrap().clone();
    let b_cc = *ff.bonds.get("C-C").unwrap();
    let b_co = *ff.bonds.get("C-O").unwrap();
    let a_cco = *ff.angles.get("C-C-O").unwrap();

    let bonds = vec![
        BondTerm { i: 0, j: 1, params: b_cc },
        BondTerm { i: 1, j: 2, params: b_co },
    ];
    let excl = ExclusionTable::from_bonds(3, &bonds);
    let topo = AllAtomTopology::try_new(
        vec![c1, c2, o],
        bonds,
        vec![AngleTerm { i: 0, j: 1, k: 2, params: a_cco }],
        Vec::new(),
        Vec::new(),
        excl,
        ff.scale_14.clone(),
    )
    .unwrap();
    let sys = AllAtomSystem::try_new(
        topo,
        12.0,
        TailConvention::Truncated,
        Some(ElectrostaticsScheme::DirectIsolated {
            coulomb_constant: COULOMB_KCAL_A_PER_E2,
        }),
    )
    .unwrap();

    let r0 = [[0.0, 0.0, 0.0], [1.61, 0.0, 0.0], [2.15, 1.38, 0.12]];
    let rot = rotation_matrix_axis_angle([1.0, 2.0, -0.5], 1.234_567_89);
    let trans = [4.2, -3.7, 8.1];
    let r1 = [
        apply_se3(&rot, trans, r0[0]),
        apply_se3(&rot, trans, r0[1]),
        apply_se3(&rot, trans, r0[2]),
    ];

    let e0 = evaluate_all_atom_forces(&sys, &r0, BoundaryCondition::Isolated, AllAtomTermMask::ALL);
    let e1 = evaluate_all_atom_forces(&sys, &r1, BoundaryCondition::Isolated, AllAtomTermMask::ALL);
    let de = (e1.total_potential() - e0.total_potential()).abs();
    assert!(
        de < 1e-12,
        "3-atom rigid rotation changed energy by {de:.3e}: e0={} e1={}",
        e0.total_potential(),
        e1.total_potential()
    );
    for i in 0..3 {
        let rf = mat_vec(&rot, e0.forces[i]);
        for a in 0..3 {
            assert!(
                (e1.forces[i][a] - rf[a]).abs() < 1e-11,
                "3-atom force[{i}][{a}] not equivariant: got={} expected={}",
                e1.forces[i][a],
                rf[a]
            );
        }
    }
}

/// `BD-188.06`: 64-config isolated `SE(3)` invariance, 64-config periodic lattice symmetry
/// invariance, and Ewald `alpha`-splitting invariance (`< 1e-8`).
#[test]
fn bd_188_06_rigid_motion_se3_pbc_and_ewald_splitting_invariance() {
    let ff = AllAtomForceField::load_from_file(&sage_fixture_path()).expect("load Sage fixture");

    // 1. Isolated SE(3) rigid-motion battery (64 configs on 2-ethanol all-atom cluster).
    let t_iso = Instant::now();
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
            seed: SEED_ISOLATED,
        })
        .expect("build isolated ethanol cluster");
    let mut iso_provider = AllAtomForceProvider::new(&iso_sys, BoundaryCondition::Isolated);
    let iso_rep = run_isolated_rigid_motion_battery(
        &mut iso_provider,
        &iso_state.positions,
        METAMORPHIC_CASES,
        SEED_ISOLATED,
    )
    .unwrap_or_else(|err| {
        panic!(
            "isolated rigid-motion failed: seed={:#x} case={} criterion={} motion={} dev={:.3e} tol={:.3e}",
            err.seed, err.case_index, err.criterion, err.motion_desc, err.deviation, err.tolerance
        )
    });
    let iso_line = ProbeLogLine::new("BD-188.06", "metamorphic/isolated-se3-64", t_iso)
        .input("ff_fixture", ff.ff_ref.source_blake3.clone())
        .input("topology", iso_sys.topology.digest.clone())
        .input("seed", format!("seed:{SEED_ISOLATED}"))
        .input("cases", b3::digest(format!("cases={METAMORPHIC_CASES}").as_bytes()))
        .extra_str("generator", "SplitMix64 64 isolated ethanol configs x Shoemake SO(3) + translation")
        .extra_raw("case_count", METAMORPHIC_CASES.to_string())
        .extra_raw("max_energy_dev", format!("{:.6e}", iso_rep.max_energy_dev))
        .extra_raw("max_force_dev", format!("{:.6e}", iso_rep.max_force_dev))
        .extra_raw("max_sigma_f_norm", format!("{:.6e}", iso_rep.max_sigma_f_norm))
        .render();
    maybe_emit_bd188_log_line(&iso_line);

    // 2. Periodic PBC battery (64 configs: translations + 24 proper cubic rotations only).
    let t_pbc = Instant::now();
    let box_l = 15.0;
    let pbc = BoundaryCondition::Periodic([box_l, box_l, box_l]);
    let (pbc_sys, pbc_state) = ff
        .build_ethanol_system(EthanolBuildSpec {
            n_molecules: 2,
            boundary: pbc,
            lj_cutoff: 6.5,
            tail_convention: TailConvention::TruncatedShifted,
            electrostatics: Some(ElectrostaticsScheme::Ewald {
                alpha: 0.35,
                real_cutoff: 6.5,
                k_max: 5,
                coulomb_constant: COULOMB_KCAL_A_PER_E2,
            }),
            temp_k: 0.0,
            seed: SEED_PERIODIC,
        })
        .expect("build periodic ethanol box");
    let mut pbc_provider = AllAtomForceProvider::new(&pbc_sys, pbc);
    let pbc_rep = run_periodic_lattice_battery(
        &mut pbc_provider,
        &pbc_state.positions,
        box_l,
        METAMORPHIC_CASES,
        SEED_PERIODIC,
    )
    .unwrap_or_else(|err| {
        panic!(
            "periodic lattice symmetry failed: seed={:#x} case={} criterion={} motion={} dev={:.3e} tol={:.3e}",
            err.seed, err.case_index, err.criterion, err.motion_desc, err.deviation, err.tolerance
        )
    });
    let pbc_line = ProbeLogLine::new("BD-188.06", "metamorphic/periodic-cubic-64", t_pbc)
        .input("ff_fixture", ff.ff_ref.source_blake3.clone())
        .input("topology", pbc_sys.topology.digest.clone())
        .input("seed", format!("seed:{SEED_PERIODIC}"))
        .input("cases", b3::digest(format!("cases={METAMORPHIC_CASES}").as_bytes()))
        .extra_str("generator", "SplitMix64 64 PBC ethanol configs x cubic SO(3)∩O_h + periodic translation")
        .extra_raw("case_count", METAMORPHIC_CASES.to_string())
        .extra_raw("max_energy_dev", format!("{:.6e}", pbc_rep.max_energy_dev))
        .extra_raw("max_force_dev", format!("{:.6e}", pbc_rep.max_force_dev))
        .extra_raw("max_sigma_f_norm", format!("{:.6e}", pbc_rep.max_sigma_f_norm))
        .render();
    maybe_emit_bd188_log_line(&pbc_line);

    // 3. Ewald alpha-splitting invariance (CG2-03 target < 1e-8, declared & marked chosen).
    // With L = 15.0 A, real_cutoff = 7.4 A, alpha in [0.62, 0.74] A^-1, k_max = 17:
    //   erfc(alpha * r_c) <= erfc(4.588) = 8.7e-11 and exp(-k_max_phys^2 / (4 alpha^2)) <= 8.9e-11.
    let t_split = Instant::now();
    let alphas = [0.62_f64, 0.66, 0.70, 0.74];
    let split_rep = check_ewald_alpha_splitting_invariance(
        &pbc_sys,
        &pbc_state.positions,
        EwaldSplittingSpec {
            box_dims: [box_l, box_l, box_l],
            alphas: &alphas,
            real_cutoff: 7.4,
            k_max: 17,
            coulomb_constant: COULOMB_KCAL_A_PER_E2,
            rel_tol: EWALD_SPLITTING_REL_TOL,
        },
    )
    .expect("Ewald alpha-splitting invariance must hold within CG2-03 1e-8");

    let split_line = ProbeLogLine::new("BD-188.06", "metamorphic/ewald-alpha-splitting", t_split)
        .input("ff_fixture", ff.ff_ref.source_blake3)
        .input("topology", pbc_sys.topology.digest)
        .input("seed", format!("seed:{SEED_PERIODIC}"))
        .extra_str("alphas", "0.62,0.66,0.70,0.74")
        .extra_raw("k_max", "17")
        .extra_raw("tol_chosen", format!("{EWALD_SPLITTING_REL_TOL:.1e}"))
        .extra_raw("max_abs_spread", format!("{:.6e}", split_rep.max_abs_spread))
        .extra_raw("max_rel_spread", format!("{:.6e}", split_rep.max_rel_spread))
        .render();
    maybe_emit_bd188_log_line(&split_line);
}
