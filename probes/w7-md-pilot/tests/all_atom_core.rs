//! `BD-188.01`, `BD-188.02`, `BD-188.03`, and `BD-188.05` core all-atom verification suite:
//! - `BD-188.01`: bonded terms (harmonic bond/angle, Fourier + RB torsions), exclusions, 1-4
//!   scale factors read verbatim from decimal source strings (`"0.8333333333"` / `"0.5"`),
//!   retyped-factor rejection (`"0.8333"`, `PD-169`), and `BD-119` UA-chain bit-for-bit regression.
//! - `BD-188.02`: `erfc`-damped real-space Coulomb matching X-B2-1 form, explicit electrostatics
//!   declaration (rejecting undeclared `None`), and probe-config TOML round-trip for `BD-189`.
//! - `BD-188.03`: dev-only OpenFF Sage all-atom fixture (`dev_only = true`, `INV-RUNG-15`,
//!   `OPEN-OWN-13(a)`) and `FCHEM-RUNG-LICENCE` refusal on any non-dev / shipped path.
//! - `BD-188.05`: C2 (fixed worker partition bitwise replay) and C1 (`1, 2, 4, 8`-thread bitwise
//!   invariance) modes for `BET-18`, plus planted `PD-42` thread-order-dependent reduction catch.

#![forbid(unsafe_code)]

use std::f64::consts::{FRAC_PI_2, FRAC_PI_3};
use std::path::PathBuf;
use std::time::Instant;

use w7_md_pilot::all_atom_ff::{
    AllAtomForceField, EthanolBuildSpec, LicenceReceipt, SAGE_COULOMB_14_SOURCE, SAGE_LJ_14_SOURCE,
    admit_all_atom_ff,
};
use w7_md_pilot::b3;
use w7_md_pilot::bonded::{
    AllAtomForceProvider, AllAtomSystem, AllAtomTermMask, AllAtomTopology, BondTerm, BondedError,
    BoundaryCondition, ExclusionTable, FourierTorsionTerm, SourceScaleFactor,
    evaluate_all_atom_forces, fourier_torsion_energy_forces,
};
use w7_md_pilot::decomposition::{
    C1_ALGORITHM_NAME, DecomposedAllAtomProvider, DecompositionError, DecompositionMode,
    compare_trajectories_bitwise, run_trajectory_with_mode,
};
use w7_md_pilot::electrostatics::{
    AllAtomProbeConfig, AllAtomProbeConfigSpec, COULOMB_KCAL_A_PER_E2, ElectrostaticsError,
    ElectrostaticsScheme, MAX_EWALD_K_MAX, erfc_as7126, erfc_exact,
    erfc_real_pair_energy_and_f_over_r,
};
use w7_md_pilot::verlet::{ForceProvider, VelocityVerlet};
use w7_md_pilot::lj::{
    BondedTermMask, evaluate_forces, harmonic_angle_from_disps, harmonic_bond_from_disp,
    lj_pair_energy_and_f_over_r, rb_torsion_from_disps,
};
use w7_md_pilot::log::{ProbeLogLine, json_str, maybe_emit_bd188_log_line};
use w7_md_pilot::params::{
    ExecutionPath, HarmonicAngleParams, HarmonicBondParams, ParamError, REFUSAL_RUNG_LICENCE,
    TraPpeUaParams, VERIFICATION_ONLY_LABEL,
};
use w7_md_pilot::system::{AlkaneSystem, AlkaneTopology, SystemSpec, TailConvention};

fn sage_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("ff")
        .join("openff_sage_dev.toml")
}

fn trappe_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("trappe_ua.toml")
}

/// `BD-188.01`: 1-4 source strings (with retyped `0.8333` catch), hand-checked bonded geometries
/// (harmonic bond/angle, Fourier + RB torsions), exclusions + 1-4 LJ scaling, and `BD-119`
/// UA-chain bit-for-bit regression.
#[test]
fn bd_188_01_bonded_terms_exclusions_14_source_strings_and_ua_regression() {
    let started = Instant::now();
    let ff = AllAtomForceField::load_from_file(&sage_fixture_path())
        .expect("load dev-only OpenFF Sage fixture");

    // 1. Source-string 1-4 factors read verbatim and never retyped (§17.1; PD-169).
    assert_eq!(ff.scale_14.coulomb_14.source_decimal, SAGE_COULOMB_14_SOURCE);
    assert_eq!(ff.scale_14.lj_14.source_decimal, SAGE_LJ_14_SOURCE);
    ff.scale_14
        .coulomb_14
        .verify_against_source(SAGE_COULOMB_14_SOURCE)
        .expect("verbatim Sage 0.8333333333 must pass source-string check");
    ff.scale_14
        .lj_14
        .verify_against_source(SAGE_LJ_14_SOURCE)
        .expect("verbatim Sage 0.5 must pass source-string check");

    // Planted retyped factor (Sage 0.8333333333 stored as 0.8333 -> 4.0e-5 relative shift).
    let retyped = SourceScaleFactor::from_source_string("coulomb_14", "0.8333")
        .expect("retyped decimal parses");
    match retyped.verify_against_source(SAGE_COULOMB_14_SOURCE) {
        Ok(()) => panic!(
            "planted defect not detected (CGR-06): retyped term=coulomb_14 factor_read={} escaped verification",
            retyped.source_decimal
        ),
        Err(BondedError::RetypedScaleFactor {
            term,
            expected_source,
            observed_source,
            relative_shift,
        }) => {
            assert_eq!(term, "coulomb_14");
            assert_eq!(expected_source, SAGE_COULOMB_14_SOURCE);
            assert_eq!(observed_source, "0.8333");
            assert!(
                (relative_shift - 4.0e-5).abs() < 2.0e-6,
                "expected ~4.0e-5 relative shift for 0.8333 vs 0.8333333333, got {relative_shift:.3e}"
            );
        }
        Err(other) => panic!("expected RetypedScaleFactor, got {other}"),
    }

    // 2. Hand-checked equilibrium bond & angle give exact zero energy and zero force.
    let bond_p = HarmonicBondParams {
        r0_angstrom: 1.526,
        k_b_k_per_a2: 620.0,
    };
    let (u_b0, fb_i, fb_j) = harmonic_bond_from_disp([1.526, 0.0, 0.0], bond_p);
    assert_eq!(u_b0, 0.0, "equilibrium bond must give zero energy");
    assert_eq!(fb_i, [0.0; 3], "equilibrium bond must give zero force on i");
    assert_eq!(fb_j, [0.0; 3], "equilibrium bond must give zero force on j");

    let angle_p = HarmonicAngleParams {
        theta0_deg: 109.5,
        k_theta_k_per_rad2: 100.0,
    };
    let th0 = angle_p.theta0_rad();
    let (u_a0, fa_i, fa_j, fa_k) =
        harmonic_angle_from_disps([1.5, 0.0, 0.0], [1.4 * th0.cos(), 1.4 * th0.sin(), 0.0], angle_p);
    assert!(u_a0.abs() < 1e-24, "equilibrium angle energy {u_a0:.3e} != 0");
    for f in [fa_i, fa_j, fa_k] {
        for c in f {
            assert!(c.abs() < 1e-12, "equilibrium angle force {c:.3e} != 0");
        }
    }

    // 3. Hand-checked Fourier torsion at cis (0), staggered (pi/3), and orthogonal (pi/2).
    let ft_n3 = FourierTorsionTerm {
        i: 0,
        j: 1,
        k: 2,
        l: 3,
        k_barrier: 0.25,
        periodicity: 3,
        phase_rad: 0.0,
    };
    // Cis phi = 0: r_i=(0,1,0), r_j=(0,0,0), r_k=(0,0,1), r_l=(0,1,1) -> U = 2 * k = 0.50, F = 0.
    let (u_cis, fc0, fc1, fc2, fc3) = fourier_torsion_energy_forces(
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        BoundaryCondition::Isolated,
        ft_n3,
    );
    assert!((u_cis - 0.50).abs() < 1e-14, "cis Fourier U={u_cis}");
    for f in [fc0, fc1, fc2, fc3] {
        assert!(f.iter().all(|&x| x.abs() < 1e-14), "cis Fourier force={f:?}");
    }
    // Staggered phi = pi/3: cos(3 * pi/3) = cos(pi) = -1 -> U = 0.0.
    let (u_stag, _, _, _, _) = fourier_torsion_energy_forces(
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [-FRAC_PI_3.sin(), FRAC_PI_3.cos(), 1.0],
        BoundaryCondition::Isolated,
        ft_n3,
    );
    assert!(u_stag.abs() < 1e-14, "staggered n=3 Fourier U={u_stag}");
    // Orthogonal phi = pi/2 with n=1, phase=0 -> U = k * (1 + cos(pi/2)) = k.
    let ft_n1 = FourierTorsionTerm {
        k_barrier: 0.40,
        periodicity: 1,
        phase_rad: 0.0,
        ..ft_n3
    };
    let (u_orth, _, _, _, _) = fourier_torsion_energy_forces(
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [FRAC_PI_2.sin(), FRAC_PI_2.cos(), 1.0],
        BoundaryCondition::Isolated,
        ft_n1,
    );
    assert!((u_orth - 0.40).abs() < 1e-14, "orthogonal n=1 Fourier U={u_orth}");

    // 4. Hand-checked Ryckaert-Bellemans torsion at trans (phi=pi -> x=+1), cis (phi=0 -> x=-1),
    //    and orthogonal (phi=pi/2 -> x=0).
    let rb_p = *ff.rb_torsions.get("C-C-C-C").expect("C-C-C-C RB params");
    let c = rb_p.c_k;
    let (u_rb_trans, _, _, _, _) =
        rb_torsion_from_disps([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], rb_p);
    let expect_trans = c[0] + c[1] + c[2] + c[3] + c[4] + c[5];
    assert!(
        (u_rb_trans - expect_trans).abs() < 1e-12,
        "RB trans U={u_rb_trans} expected={expect_trans}"
    );
    let (u_rb_cis, _, _, _, _) =
        rb_torsion_from_disps([0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], rb_p);
    let expect_cis = c[0] - c[1] + c[2] - c[3] + c[4] - c[5];
    assert!(
        (u_rb_cis - expect_cis).abs() < 1e-12,
        "RB cis U={u_rb_cis} expected={expect_cis}"
    );
    let (u_rb_orth, _, _, _, _) =
        rb_torsion_from_disps([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], rb_p);
    assert!(
        (u_rb_orth - c[0]).abs() < 1e-12,
        "RB orthogonal U={u_rb_orth} expected={}",
        c[0]
    );

    // 5. Exclusions (zero nonbonded) and 1-4 LJ scaling by exact source-string factor ("0.5").
    let c_atom = ff.atom_types.get("c_sp3_me").unwrap().clone();
    let atom_types_4 = vec![c_atom.clone(); 4];
    let chain_bonds = vec![
        BondTerm { i: 0, j: 1, params: bond_p },
        BondTerm { i: 1, j: 2, params: bond_p },
        BondTerm { i: 2, j: 3, params: bond_p },
    ];
    let excl = ExclusionTable::from_bonds(4, &chain_bonds);
    assert!(excl.excluded.contains(&(0, 1)) && excl.excluded.contains(&(0, 2)));
    assert!(excl.pairs_14.contains(&(0, 3)) && !excl.excluded.contains(&(0, 3)));
    let topo4 = AllAtomTopology::try_new(
        atom_types_4,
        chain_bonds,
        Vec::new(),
        Vec::new(),
        Vec::new(),
        excl,
        ff.scale_14.clone(),
    )
    .expect("4-atom chain topology");
    let sys4 = AllAtomSystem::try_new(
        topo4,
        10.0,
        TailConvention::Truncated,
        Some(ElectrostaticsScheme::DirectIsolated {
            coulomb_constant: COULOMB_KCAL_A_PER_E2,
        }),
    )
    .expect("4-atom chain system");
    let pos4 = [
        [0.0, 0.0, 0.0],
        [1.526, 0.0, 0.0],
        [2.20, 1.35, 0.0],
        [3.70, 1.35, 0.40],
    ];
    let mask_lj_only = AllAtomTermMask {
        lj_nonbonded: true,
        lj_14: true,
        ..AllAtomTermMask::NONE
    };
    let eval_lj = evaluate_all_atom_forces(&sys4, &pos4, BoundaryCondition::Isolated, mask_lj_only);
    assert_eq!(
        eval_lj.u_lj_pair, 0.0,
        "all non-1-4 pairs in 4-atom chain are 1-2/1-3 excluded -> u_lj_pair must be 0.0"
    );
    let d03 = [pos4[0][0] - pos4[3][0], pos4[0][1] - pos4[3][1], pos4[0][2] - pos4[3][2]];
    let r2_03 = d03[0] * d03[0] + d03[1] * d03[1] + d03[2] * d03[2];
    let (u_raw_03, f_raw_03) = lj_pair_energy_and_f_over_r(
        r2_03,
        c_atom.sigma_angstrom,
        c_atom.epsilon,
        10.0,
        TailConvention::Truncated,
    );
    let expected_u14 = ff.scale_14.lj_14.value * u_raw_03;
    assert_eq!(
        eval_lj.u_lj_14.to_bits(),
        expected_u14.to_bits(),
        "1-4 LJ energy must equal exact source-string scale_14 * raw LJ"
    );
    assert_eq!(eval_lj.forces[1], [0.0; 3], "excluded interior atom 1 must feel zero LJ force");
    assert_eq!(eval_lj.forces[2], [0.0; 3], "excluded interior atom 2 must feel zero LJ force");
    for a in 0..3 {
        let exp_f0 = ff.scale_14.lj_14.value * f_raw_03 * d03[a];
        assert!(
            (eval_lj.forces[0][a] - exp_f0).abs() < 1e-14,
            "1-4 LJ force axis {a}: got {} expected {exp_f0}",
            eval_lj.forces[0][a]
        );
    }

    // 6. UA-chain bit-for-bit regression (`BD-188.01` vs `BD-119`):
    let trappe = TraPpeUaParams::load_from_file(&trappe_fixture_path()).expect("load trappe_ua");
    let ua_pos = vec![
        [10.0, 10.0, 10.0],
        [11.65, 10.0, 10.0],
        [12.35, 11.42, 10.0],
        [13.85, 11.75, 10.82],
    ];
    let ua_sys = AlkaneSystem::try_new(
        SystemSpec {
            box_dims: [30.0, 30.0, 30.0],
            cutoff: 12.0,
            tail_convention: Some(TailConvention::Truncated),
            path: ExecutionPath::TestVerification,
        },
        ua_pos,
        vec![[0.0; 3]; 4],
        AlkaneTopology::linear_alkanes(1, 4),
        trappe,
    )
    .expect("BD-119 UA butane system");
    let ua_eval = evaluate_forces(&ua_sys, None, BondedTermMask::ALL);
    let (lifted_sys, lifted_state) =
        AllAtomSystem::from_alkane_system(&ua_sys).expect("lift UA system to AllAtomSystem");
    let lifted_eval = evaluate_all_atom_forces(
        &lifted_sys,
        &lifted_state.positions,
        lifted_state.boundary,
        AllAtomTermMask::ALL,
    );
    assert_eq!(ua_eval.u_bond.to_bits(), lifted_eval.u_bond.to_bits(), "UA u_bond bit mismatch");
    assert_eq!(ua_eval.u_angle.to_bits(), lifted_eval.u_angle.to_bits(), "UA u_angle bit mismatch");
    assert_eq!(
        ua_eval.u_torsion.to_bits(),
        lifted_eval.u_rb_torsion.to_bits(),
        "UA u_torsion bit mismatch"
    );
    assert_eq!(ua_eval.u_lj_pair.to_bits(), lifted_eval.u_lj_pair.to_bits(), "UA u_lj bit mismatch");
    for (i, (fa, fb)) in ua_eval.forces.iter().zip(lifted_eval.forces.iter()).enumerate() {
        for axis in 0..3 {
            assert_eq!(
                fa[axis].to_bits(),
                fb[axis].to_bits(),
                "UA force[{i}][{axis}] bit mismatch: BD-119={} vs BD-188={}",
                fa[axis],
                fb[axis]
            );
        }
    }

    let line = ProbeLogLine::new("BD-188.01", "bonded-terms-exclusions-14-and-ua-regression", started)
        .input("ff_fixture", ff.ff_ref.source_blake3.clone())
        .input("trappe_fixture", ua_sys.params.source_blake3.clone())
        .input("topology", lifted_sys.topology.digest.clone())
        .extra_str("coulomb_14_source", &ff.scale_14.coulomb_14.source_decimal)
        .extra_str("lj_14_source", &ff.scale_14.lj_14.source_decimal)
        .extra_str("retyped_0_8333_caught", "true")
        .extra_str("ua_regression_bitwise", "true")
        .render();
    maybe_emit_bd188_log_line(&line);
}

/// `BD-188.02`: X-B2-1 `erfc` pair match, undeclared electrostatics scheme rejection, and
/// probe-configuration TOML round-trip for `BD-189`.
#[test]
fn bd_188_02_erfc_xb21_match_undeclared_rejection_and_config_roundtrip() {
    let started = Instant::now();

    // 1. Verify full-precision erfc_exact against NIST DLMF 15-digit reference values.
    let dlmf_refs = [
        (0.0_f64, 1.0_f64),
        (0.5, 0.479_500_122_186_953_5),
        (1.0, 0.157_299_207_050_285_13),
        (1.5, 0.033_894_853_524_689_27),
        (2.0, 0.004_677_734_981_047_266),
        (3.0, 0.000_022_090_496_998_585_44),
        (5.0, 1.537_459_794_428_035e-12),
    ];
    for (x, expected) in dlmf_refs {
        let got = erfc_exact(x);
        let rel = (got - expected).abs() / expected;
        assert!(
            rel < 1e-13,
            "erfc_exact({x})={got:.16e} expected={expected:.16e} rel={rel:.3e}"
        );
    }

    // 2. X-B2-1 hand-checked separation (probes/w7-md-pilot/timing/SPEC.md: alpha=0.53, rc=5.88, q=±0.05).
    let r = 2.0_f64;
    let r2 = r * r;
    let qi_qj = 0.05 * (-0.05);
    let alpha = 0.53;
    let rc = 5.88;
    let (u_exact, f_over_r_exact) =
        erfc_real_pair_energy_and_f_over_r(r2, qi_qj, alpha, rc, false, 1.0);
    let ar = alpha * r;
    let erfc_xb21 = erfc_as7126(ar);
    let u_xb21 = qi_qj * erfc_xb21 / r;
    let f_over_r_xb21 = qi_qj
        * (erfc_xb21 / r + std::f64::consts::FRAC_2_SQRT_PI * alpha * (-ar * ar).exp())
        / r2;
    assert!(
        (u_exact - u_xb21).abs() < 1e-9,
        "pair (r={r}, qi_qj={qi_qj}): u_exact={u_exact:.12e} vs u_xb21={u_xb21:.12e}"
    );
    assert!(
        (f_over_r_exact - f_over_r_xb21).abs() < 1e-9,
        "pair (r={r}, qi_qj={qi_qj}): f_over_r_exact={f_over_r_exact:.12e} vs f_over_r_xb21={f_over_r_xb21:.12e}"
    );

    // 3. Undeclared electrostatics scheme is rejected both in API and in TOML parser.
    let err_none = AllAtomProbeConfig::try_new(AllAtomProbeConfigSpec {
        force_field_id: "openff-2.1.0-sage-dev-subset".to_owned(),
        precision: "f64".to_owned(),
        electrostatics: None,
        c1_algorithm: C1_ALGORITHM_NAME.to_owned(),
        timestep_akma: 0.005,
        bond_constraints: "none".to_owned(),
        drift_bound: 1.0e-3,
        drift_estimator: "max_rel_energy_dev".to_owned(),
    })
    .unwrap_err();
    assert_eq!(err_none, ElectrostaticsError::UndeclaredScheme);

    let toml_no_elec = "[probe]\nforce_field_id = \"openff-2.1.0-sage-dev-subset\"\nprecision = \"f64\"\nc1_algorithm = \"x\"\ntimestep_akma = 0.005\nbond_constraints = \"none\"\ndrift_bound = 0.001\ndrift_estimator = \"max\"\n";
    assert_eq!(
        AllAtomProbeConfig::from_toml(toml_no_elec).unwrap_err(),
        ElectrostaticsError::UndeclaredScheme
    );

    // 4. Declared schemes (Ewald reciprocal AND DampedCutoff) round-trip unchanged for BD-189.
    let cfg_ewald = AllAtomProbeConfig::try_new(AllAtomProbeConfigSpec {
        force_field_id: "openff-2.1.0-sage-dev-subset".to_owned(),
        precision: "f64".to_owned(),
        electrostatics: Some(ElectrostaticsScheme::Ewald {
            alpha: 0.35,
            real_cutoff: 7.0,
            k_max: 6,
            coulomb_constant: COULOMB_KCAL_A_PER_E2,
        }),
        c1_algorithm: C1_ALGORITHM_NAME.to_owned(),
        timestep_akma: 0.005,
        bond_constraints: "none".to_owned(),
        drift_bound: 1.0e-3,
        drift_estimator: "max_rel_energy_dev".to_owned(),
    })
    .expect("valid Ewald config");
    let toml_ewald = cfg_ewald.to_toml();
    let rt_ewald = AllAtomProbeConfig::from_toml(&toml_ewald).expect("round-trip Ewald config");
    assert_eq!(cfg_ewald, rt_ewald, "Ewald config must round-trip unchanged");

    let cfg_cutoff = AllAtomProbeConfig::try_new(AllAtomProbeConfigSpec {
        force_field_id: "openff-2.1.0-sage-dev-subset".to_owned(),
        precision: "f64".to_owned(),
        electrostatics: Some(ElectrostaticsScheme::DampedCutoff {
            alpha: 0.53,
            real_cutoff: 5.88,
            shifted_potential: true,
            coulomb_constant: 1.0,
        }),
        c1_algorithm: C1_ALGORITHM_NAME.to_owned(),
        timestep_akma: 0.005,
        bond_constraints: "none".to_owned(),
        drift_bound: 1.0e-3,
        drift_estimator: "max_rel_energy_dev".to_owned(),
    })
    .expect("valid DampedCutoff config");
    let rt_cutoff =
        AllAtomProbeConfig::from_toml(&cfg_cutoff.to_toml()).expect("round-trip DampedCutoff");
    assert_eq!(cfg_cutoff, rt_cutoff, "DampedCutoff config must round-trip unchanged");

    let line = ProbeLogLine::new(
        "BD-188.02",
        "electrostatics-erfc-ewald-and-config-roundtrip",
        started,
    )
    .input("ewald_config", cfg_ewald.blake3_digest())
    .input("cutoff_config", cfg_cutoff.blake3_digest())
    .extra_str("declared_scheme", cfg_ewald.electrostatics.scheme_name())
    .extra_raw("xb21_u_diff", format!("{:.3e}", (u_exact - u_xb21).abs()))
    .extra_str("undeclared_rejected", "true")
    .extra_str("config_roundtrip", "exact")
    .render();
    maybe_emit_bd188_log_line(&line);
}

/// `BD-188.03`: OpenFF Sage dev-only all-atom fixture admission (honest probe path) and
/// `FCHEM-RUNG-LICENCE` refusal on planted shipped/non-dev paths (`INV-RUNG-15`; `OPEN-OWN-13(a)`).
#[test]
fn bd_188_03_openff_sage_dev_only_and_licence_refusal() {
    let started = Instant::now();
    let ff = AllAtomForceField::load_from_file(&sage_fixture_path())
        .expect("load OpenFF Sage dev fixture");

    assert!(ff.ff_ref.dev_only, "OpenFF Sage probe fixture must be flagged dev_only=true");
    assert_eq!(ff.ff_ref.family, "OpenFF-Sage");
    assert_eq!(ff.ff_ref.receipt_label, VERIFICATION_ONLY_LABEL);

    // Honest control: dev-only fixture under TestVerification yields verification-only receipt.
    let receipt = admit_all_atom_ff(&ff.ff_ref, ExecutionPath::TestVerification)
        .expect("honest dev-only OpenFF Sage fixture must admit on probe test path");
    assert_eq!(receipt.receipt_text, VERIFICATION_ONLY_LABEL);
    assert!(receipt.dev_only);
    assert!(receipt.colour.is_none());
    assert!(receipt.grants.is_empty());
    assert!(!receipt.feeds_slot);

    let honest_line = ProbeLogLine::new("BD-188.03", "licence-inv-rung-15/honest-dev-probe", started)
        .input("ff_fixture", ff.ff_ref.source_blake3.clone())
        .outcome("PASS")
        .extra_str("force_field_id", &ff.ff_ref.id)
        .extra_raw("dev_only", "true")
        .extra_str("receipt_label", &receipt.receipt_text)
        .render();
    maybe_emit_bd188_log_line(&honest_line);

    // Planted defect 1: dev-only parameters on shipped production path MUST refuse FCHEM-RUNG-LICENCE.
    let shipped_res = admit_all_atom_ff(&ff.ff_ref, ExecutionPath::ShippedProduction);
    let refusal_code = match shipped_res {
        Ok(r) => panic!(
            "planted defect not detected (CGR-06): path=shipped-production parameter_set={} admitted with receipt={:?}",
            ff.ff_ref.id, r
        ),
        Err(ParamError::LicenceRefusal { code, .. }) => {
            assert_eq!(code, REFUSAL_RUNG_LICENCE);
            code
        }
        Err(other) => panic!("expected FCHEM-RUNG-LICENCE refusal, got {other}"),
    };

    // Planted defect 2: unlicensed parameter set even on probe path MUST refuse FCHEM-RUNG-LICENCE.
    let mut unlicensed_ref = ff.ff_ref.clone();
    unlicensed_ref.dev_only = false;
    unlicensed_ref.licence = LicenceReceipt::Unlicensed;
    if let Ok(r) = admit_all_atom_ff(&unlicensed_ref, ExecutionPath::TestVerification) {
        panic!(
            "planted defect not detected (CGR-06): unlicensed parameter_set={} admitted: {r:?}",
            unlicensed_ref.id
        );
    }

    let planted_line =
        ProbeLogLine::new("BD-188.03", "licence-inv-rung-15/planted-shipped-path", started)
            .input("ff_fixture", ff.ff_ref.source_blake3.clone())
            .outcome("PASS")
            .refusal(refusal_code)
            .extra_str("force_field_id", &ff.ff_ref.id)
            .extra_raw("dev_only", "true")
            .extra_str("path", "shipped-production")
            .extra_str("planted_outcome", "FAIL_REFUSED")
            .render();
    maybe_emit_bd188_log_line(&planted_line);
}

/// `BD-188.05`: C2 (fixed worker partition bitwise replay), C1 (`1, 2, 4, 8`-thread identical
/// energies/forces/trajectories under declared algorithm), and planted `PD-42` thread-order
/// reduction divergence catch (`BET-18`; `CG5-04`/`CG5-05`).
#[test]
fn bd_188_05_c2_fixed_partition_c1_thread_invariance_and_pd42_plant() {
    let started = Instant::now();
    let ff = AllAtomForceField::load_from_file(&sage_fixture_path()).expect("load Sage fixture");

    // 2 neutral ethanol molecules (18 atoms) in 14.0 A periodic box with Ewald electrostatics.
    const SEED: u64 = 0xBD18_8005_0000_0018;
    let bc = BoundaryCondition::Periodic([14.0, 14.0, 14.0]);
    let scheme = ElectrostaticsScheme::Ewald {
        alpha: 0.35,
        real_cutoff: 6.5,
        k_max: 5,
        coulomb_constant: COULOMB_KCAL_A_PER_E2,
    };
    let (sys, state) = ff
        .build_ethanol_system(EthanolBuildSpec {
            n_molecules: 2,
            boundary: bc,
            lj_cutoff: 6.5,
            tail_convention: TailConvention::TruncatedShifted,
            electrostatics: Some(scheme),
            temp_k: 150.0,
            seed: SEED,
        })
        .expect("build 2-ethanol periodic box");
    let dt = 0.005;
    let steps = 8;

    // Verify RULE 1.1 cap (> 8 threads rejected).
    assert_eq!(
        DecompositionMode::C1OrderInvariant { threads: 9 }.validate(),
        Err(DecompositionError::InvalidThreadCount {
            requested: 9,
            max: 8
        })
    );

    // 1. C2 mode (fixed worker partition at 4 threads): two runs replay bitwise.
    let c2_run1 = run_trajectory_with_mode(
        &sys,
        &state.positions,
        &state.velocities,
        bc,
        dt,
        steps,
        DecompositionMode::C2FixedPartition { threads: 4 },
    )
    .expect("C2 run 1");
    let c2_run2 = run_trajectory_with_mode(
        &sys,
        &state.positions,
        &state.velocities,
        bc,
        dt,
        steps,
        DecompositionMode::C2FixedPartition { threads: 4 },
    )
    .expect("C2 run 2");
    if let Err(diff) = compare_trajectories_bitwise(&c2_run1, &c2_run2) {
        panic!("C2 fixed-worker (threads=4) replay failed: {diff}");
    }

    // 2. C1 mode: identical energies, forces, and trajectories across 1, 2, 4, and 8 threads.
    let mut c1_digests = Vec::new();
    let c1_t1 = run_trajectory_with_mode(
        &sys,
        &state.positions,
        &state.velocities,
        bc,
        dt,
        steps,
        DecompositionMode::C1OrderInvariant { threads: 1 },
    )
    .expect("C1 threads=1");
    c1_digests.push((1usize, c1_t1.blake3_digest.clone()));
    for threads in [2usize, 4, 8] {
        let traj = run_trajectory_with_mode(
            &sys,
            &state.positions,
            &state.velocities,
            bc,
            dt,
            steps,
            DecompositionMode::C1OrderInvariant { threads },
        )
        .expect("C1 multi-thread run");
        if let Err(diff) = compare_trajectories_bitwise(&c1_t1, &traj) {
            panic!("C1 thread-count invariance failed at threads={threads}: {diff}");
        }
        c1_digests.push((threads, traj.blake3_digest.clone()));
    }

    // 3. Planted PD-42 defect: thread-order-dependent reduction under C1 MUST diverge across
    //    thread counts (1 vs 2/4/8) and be caught.
    let planted_t1 = run_trajectory_with_mode(
        &sys,
        &state.positions,
        &state.velocities,
        bc,
        dt,
        steps,
        DecompositionMode::C1PlantedThreadOrderDependent { threads: 1 },
    )
    .expect("planted PD-42 threads=1");
    let mut planted_caught_at = None;
    let mut planted_first_diff = String::new();
    for threads in [2usize, 4, 8] {
        let planted_tn = run_trajectory_with_mode(
            &sys,
            &state.positions,
            &state.velocities,
            bc,
            dt,
            steps,
            DecompositionMode::C1PlantedThreadOrderDependent { threads },
        )
        .expect("planted PD-42 multi-thread");
        if let Err(diff) = compare_trajectories_bitwise(&planted_t1, &planted_tn) {
            planted_caught_at = Some(threads);
            planted_first_diff = diff;
            break;
        }
    }
    let Some(caught_threads) = planted_caught_at else {
        panic!(
            "planted defect not detected (CGR-06): PD-42 thread-order-dependent reduction produced identical bits across 1, 2, 4, 8 threads"
        );
    };

    let c2_line = ProbeLogLine::new("BD-188.05", "decomposition/c2-fixed-partition-4t", started)
        .input("ff_fixture", ff.ff_ref.source_blake3.clone())
        .input("topology", sys.topology.digest.clone())
        .input("seed", format!("seed:{SEED}"))
        .cores(4)
        .extra_str("mode", "C2FixedPartition")
        .extra_str("digest_4t", &c2_run1.blake3_digest)
        .extra_str("bitwise_replay", "true")
        .render();
    let c1_line = ProbeLogLine::new("BD-188.05", "decomposition/c1-order-invariant-1-2-4-8t", started)
        .input("ff_fixture", ff.ff_ref.source_blake3.clone())
        .input("topology", sys.topology.digest.clone())
        .input("seed", format!("seed:{SEED}"))
        .cores(8)
        .extra_str("mode", "C1OrderInvariant")
        .extra_str("c1_algorithm", C1_ALGORITHM_NAME)
        .extra_str("digest_1t", &c1_digests[0].1)
        .extra_str("digest_2t", &c1_digests[1].1)
        .extra_str("digest_4t", &c1_digests[2].1)
        .extra_str("digest_8t", &c1_digests[3].1)
        .render();
    let pd42_line =
        ProbeLogLine::new("BD-188.05", "decomposition/planted-pd42-thread-order", started)
            .input("ff_fixture", ff.ff_ref.source_blake3.clone())
            .input("topology", sys.topology.digest.clone())
            .input("seed", format!("seed:{SEED}"))
            .input("diff_digest", b3::digest(planted_first_diff.as_bytes()))
            .outcome("FAIL")
            .cores(8)
            .extra_str("mode", "C1PlantedThreadOrderDependent")
            .extra_raw("diverged_at_threads", caught_threads.to_string())
            .extra_raw("first_diff", json_str(&planted_first_diff))
            .render();
    maybe_emit_bd188_log_line(&c2_line);
    maybe_emit_bd188_log_line(&c1_line);
    maybe_emit_bd188_log_line(&pd42_line);
}

/// Fresh-eyes hardening & `CellVerletList` scaling regression test:
/// - `CellVerletList`-backed `AllAtomForceProvider` & `DecomposedAllAtomProvider` match brute-force
///   all-pairs evaluation to machine precision under full periodic Ewald + 1-4 scaling + exclusions.
/// - `DecomposedAllAtomProvider::with_neighbour_list` preserves bit-for-bit `C1OrderInvariant`
///   thread-count invariance across `1, 2, 4, 8` threads through multi-step `VelocityVerlet`.
/// - Hardened edge cases: escaped-backslash TOML strings, `r2 <= 0.0` / `NaN` guards, `k_max` cap,
///   content-complete `AllAtomTopology::digest`, and strict `SourceScaleFactor` canonical decimals.
#[test]
fn all_atom_neighbour_list_parity_c1_invariance_and_hardened_edge_cases() {
    let ff = AllAtomForceField::load_from_file(&sage_fixture_path()).expect("load Sage fixture");

    // 1. Strict SourceScaleFactor decimal parsing rejects +/- signs and -0.0.
    assert!(SourceScaleFactor::from_source_string("coulomb_14", "-0.0").is_err());
    assert!(SourceScaleFactor::from_source_string("coulomb_14", "+0.5").is_err());
    assert!(SourceScaleFactor::from_source_string("coulomb_14", ".").is_err());

    // 2. r2 <= 0.0 and NaN guards never emit NaN/inf.
    assert!(erfc_exact(f64::NAN).is_nan());
    assert_eq!(
        erfc_real_pair_energy_and_f_over_r(0.0, 1.0, 0.35, 7.0, false, COULOMB_KCAL_A_PER_E2),
        (0.0, 0.0)
    );
    assert_eq!(
        lj_pair_energy_and_f_over_r(0.0, 3.5, 0.1, 7.0, TailConvention::Truncated),
        (0.0, 0.0)
    );
    assert!(
        ElectrostaticsScheme::Ewald {
            alpha: 0.35,
            real_cutoff: 7.0,
            k_max: MAX_EWALD_K_MAX + 1,
            coulomb_constant: COULOMB_KCAL_A_PER_E2,
        }
        .validate()
        .is_err()
    );

    // 3. Single-pass TOML unquote preserves trailing escaped backslashes and rejects dangling `\`.
    let cfg_bs = AllAtomProbeConfig::try_new(AllAtomProbeConfigSpec {
        force_field_id: "sage\\dev\\".to_owned(),
        precision: "f64".to_owned(),
        electrostatics: Some(ElectrostaticsScheme::DirectIsolated {
            coulomb_constant: COULOMB_KCAL_A_PER_E2,
        }),
        c1_algorithm: C1_ALGORITHM_NAME.to_owned(),
        timestep_akma: 0.002,
        bond_constraints: "none".to_owned(),
        drift_bound: 1.0e-3,
        drift_estimator: "max_rel".to_owned(),
    })
    .expect("config with backslashes");
    let rt_bs = AllAtomProbeConfig::from_toml(&cfg_bs.to_toml())
        .expect("round-trip trailing escaped backslash");
    assert_eq!(rt_bs.force_field_id, "sage\\dev\\");
    let bad_toml = cfg_bs.to_toml().replace("sage\\\\dev\\\\", "sage\\");
    assert!(AllAtomProbeConfig::from_toml(&bad_toml).is_err());

    // 4. Content-complete AllAtomTopology digest distinguishes distinct charges with identical counts.
    let c_atom = ff.atom_types.get("c_sp3_me").unwrap().clone();
    let mut c_alt = c_atom.clone();
    c_alt.charge_e += 0.25;
    let topo_a = AllAtomTopology::try_new(
        vec![c_atom.clone(), c_atom.clone()],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        ExclusionTable::empty(),
        ff.scale_14.clone(),
    )
    .unwrap();
    let topo_b = AllAtomTopology::try_new(
        vec![c_atom, c_alt],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        ExclusionTable::empty(),
        ff.scale_14.clone(),
    )
    .unwrap();
    assert_ne!(
        topo_a.digest, topo_b.digest,
        "distinct atom charges must yield distinct topology digests"
    );
    // Out-of-bounds exclusion pair rejected.
    assert!(
        AllAtomTopology::try_new(
            topo_a.atom_types.clone(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            ExclusionTable::from_sets([(0, 9)], std::iter::empty()),
            ff.scale_14.clone(),
        )
        .is_err()
    );

    // 5. CellVerletList-backed periodic Ewald evaluation matches brute-force all-pairs AND
    //    remains bit-for-bit invariant across 1, 2, 4, 8 threads under C1OrderInvariant.
    let bc = BoundaryCondition::Periodic([22.0, 22.0, 22.0]);
    let scheme = ElectrostaticsScheme::Ewald {
        alpha: 0.40,
        real_cutoff: 7.0,
        k_max: 5,
        coulomb_constant: COULOMB_KCAL_A_PER_E2,
    };
    let (sys, state) = ff
        .build_ethanol_system(EthanolBuildSpec {
            n_molecules: 8,
            boundary: bc,
            lj_cutoff: 7.0,
            tail_convention: TailConvention::TruncatedShifted,
            electrostatics: Some(scheme),
            temp_k: 200.0,
            seed: 0x0000_0000_00CA_FE08,
        })
        .expect("build 8-ethanol (72-atom) periodic box");

    // Fail-closed rejection of neighbour list on isolated boundary.
    assert!(
        AllAtomForceProvider::with_neighbour_list(&sys, BoundaryCondition::Isolated, 1.5, 4)
            .is_err()
    );

    let mut brute_provider = AllAtomForceProvider::new(&sys, bc);
    let mut nlist_provider =
        AllAtomForceProvider::with_neighbour_list(&sys, bc, 1.5, 4).expect("build nlist provider");
    let mut f_brute = vec![[0.0; 3]; state.positions.len()];
    let mut f_nlist = vec![[0.0; 3]; state.positions.len()];
    let u_brute = brute_provider.compute_forces(&state.positions, &mut f_brute);
    let u_nlist = nlist_provider.compute_forces(&state.positions, &mut f_nlist);
    assert!(
        nlist_provider.neighbour_epoch() == 1,
        "first compute_forces must build neighbour list epoch=1"
    );
    assert!(
        (u_brute - u_nlist).abs() < 1e-11 * u_brute.abs().max(1.0),
        "nlist energy {u_nlist:.15e} vs brute {u_brute:.15e}"
    );
    for (i, (fb, fnl)) in f_brute.iter().zip(f_nlist.iter()).enumerate() {
        for axis in 0..3 {
            assert!(
                (fb[axis] - fnl[axis]).abs() < 1e-11,
                "nlist force[{i}][{axis}] mismatch: brute={} vs nlist={}",
                fb[axis],
                fnl[axis]
            );
        }
    }

    // Multi-step VelocityVerlet C1 invariance across 1, 2, 4, 8 threads WITH CellVerletList!
    let masses = sys.topology.masses();
    let run_c1_nlist = |threads: usize| -> (f64, Vec<[f64; 3]>, Vec<[f64; 3]>) {
        let mut prov = DecomposedAllAtomProvider::with_neighbour_list(
            &sys,
            bc,
            DecompositionMode::C1OrderInvariant { threads },
            1.5,
        )
        .expect("build decomposed nlist provider");
        let mut pos = state.positions.clone();
        let mut vel = state.velocities.clone();
        let mut vv = VelocityVerlet::initialize(0.002, &pos, &mut prov);
        for _ in 0..6 {
            vv.step(&mut pos, &mut vel, &masses, &mut prov);
        }
        (vv.total_energy(&vel, &masses), pos, vel)
    };
    let (e_t1, pos_t1, vel_t1) = run_c1_nlist(1);
    for threads in [2usize, 4, 8] {
        let (e_tn, pos_tn, vel_tn) = run_c1_nlist(threads);
        assert_eq!(
            e_t1.to_bits(),
            e_tn.to_bits(),
            "C1+CellVerletList energy diverged at threads={threads}"
        );
        for (idx, (a, b)) in pos_t1.iter().zip(pos_tn.iter()).enumerate() {
            for axis in 0..3 {
                assert_eq!(
                    a[axis].to_bits(),
                    b[axis].to_bits(),
                    "C1+CellVerletList pos[{idx}][{axis}] diverged at threads={threads}"
                );
            }
        }
        for (idx, (a, b)) in vel_t1.iter().zip(vel_tn.iter()).enumerate() {
            for axis in 0..3 {
                assert_eq!(
                    a[axis].to_bits(),
                    b[axis].to_bits(),
                    "C1+CellVerletList vel[{idx}][{axis}] diverged at threads={threads}"
                );
            }
        }
    }

    // SM-1 B6: Invalid periodic box dims and `rc + skin >= 0.5 * min(box_dims)` return
    // `Err(NeighbourError::InvalidGeometry(_))` (never panic!).
    for bad_box in [
        [0.0, 20.0, 20.0],
        [-10.0, 20.0, 20.0],
        [f64::NAN, 20.0, 20.0],
        [10.0, 10.0, 10.0], // rc=5.0 + skin=1.5 = 6.5 >= 5.0 = 0.5 * 10.0
    ] {
        let bad_bc = BoundaryCondition::Periodic(bad_box);
        assert!(
            AllAtomForceProvider::with_neighbour_list(&sys, bad_bc, 1.5, 1).is_err(),
            "AllAtomForceProvider::with_neighbour_list must reject bad_box={bad_box:?}"
        );
        assert!(
            DecomposedAllAtomProvider::with_neighbour_list(
                &sys,
                bad_bc,
                DecompositionMode::C1OrderInvariant { threads: 2 },
                1.5,
            )
            .is_err(),
            "DecomposedAllAtomProvider::with_neighbour_list must reject bad_box={bad_box:?}"
        );
    }

    // SM-1 N2: Direct ExclusionTable struct literals with non-canonical `(b, a)` or overlapping
    // `excluded ∩ pairs_14` are rejected by `AllAtomTopology::try_new`.
    let mut bad_excl_order = sys.topology.exclusions.clone();
    bad_excl_order.excluded.insert((2, 1));
    assert!(
        AllAtomTopology::try_new(
            sys.topology.atom_types.clone(),
            sys.topology.bonds.clone(),
            sys.topology.angles.clone(),
            sys.topology.fourier_torsions.clone(),
            sys.topology.rb_torsions.clone(),
            bad_excl_order,
            sys.topology.scale_14.clone(),
        )
        .is_err(),
        "non-canonical exclusion pair (2, 1) must be rejected"
    );
    let mut overlap_excl = sys.topology.exclusions.clone();
    if let Some(&pair) = overlap_excl.excluded.iter().next() {
        overlap_excl.pairs_14.insert(pair);
        assert!(
            AllAtomTopology::try_new(
                sys.topology.atom_types.clone(),
                sys.topology.bonds.clone(),
                sys.topology.angles.clone(),
                sys.topology.fourier_torsions.clone(),
                sys.topology.rb_torsions.clone(),
                overlap_excl,
                sys.topology.scale_14.clone(),
            )
            .is_err(),
            "overlapping excluded and pairs_14 must be rejected"
        );
    }
}
