//! Integration tests for `BD-119.01` (TraPPE-UA dev-only fixtures & `FCHEM-RUNG-LICENCE` refusal)
//! and `BD-119.02` (united-atom n-alkane system, LJ tail convention PD-05 closed forms, no Coulomb,
//! minimal harmonic bonds/angles & Ryckaert–Bellemans torsions with missing-term plants, and
//! 1,000-case seeded `ΣF = 0` & translation invariance property).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::time::Instant;

use w7_md_pilot::b3;
use w7_md_pilot::lj::{
    BondedTermMask, analytic_lj_tail, evaluate_forces, harmonic_angle_energy_forces,
    harmonic_bond_energy_forces, rb_torsion_energy_forces,
};
use w7_md_pilot::log::{ProbeLogLine, SplitMix64, maybe_emit_log_line};
use w7_md_pilot::neighbour::CellVerletList;
use w7_md_pilot::params::{
    ExecutionPath, ParamError, ParameterProvenance, REFUSAL_RUNG_LICENCE, TraPpeUaParams,
    UaSiteParams, VERIFICATION_ONLY_LABEL, admit_parameters,
};
use w7_md_pilot::system::{
    AlkaneSystem, AlkaneTopology, SystemError, SystemSpec, TailConvention, wrap_coord,
};

fn trappe_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("trappe_ua.toml")
}

fn load_trappe() -> TraPpeUaParams {
    TraPpeUaParams::load_from_file(&trappe_fixture_path())
        .expect("TraPPE-UA dev-only fixture must load")
}

/// BD-119.01: TraPPE-UA dev-only fixture flag & citation, verification-only receipts, and
/// `FCHEM-RUNG-LICENCE` refusal on every non-dev / shipped path (`INV-RUNG-15`).
#[test]
fn bd_119_01_trappe_dev_fixture_and_licence_refusal() {
    let started = Instant::now();
    let params = load_trappe();

    // 1. Fixture loads with dev_only = true and full Martin & Siepmann (1998) citation.
    match &params.provenance {
        ParameterProvenance::DevFixture { dev_only, citation } => {
            assert!(*dev_only, "TraPPE fixture must be flagged dev_only=true");
            assert!(
                citation.contains("Martin") && citation.contains("Siepmann") && citation.contains("1998"),
                "TraPPE fixture must carry Martin & Siepmann 1998 citation, got `{citation}`"
            );
        }
        other => panic!("expected DevFixture provenance, got {other:?}"),
    }
    assert_eq!(params.receipt_label, VERIFICATION_ONLY_LABEL);

    // 2. TestVerification path yields a "verification only" receipt with no colour, no grants,
    //    no slot fed, and ineligible for G-RUNG-15.
    let receipt = admit_parameters(
        &params,
        ExecutionPath::TestVerification,
        Some(TailConvention::AnalyticTail.as_str()),
    )
    .expect("dev fixture must admit on TestVerification path");
    assert_eq!(receipt.receipt_text, "verification only");
    assert_eq!(receipt.colour, None);
    assert!(receipt.grants.is_empty());
    assert!(!receipt.feeds_slot);
    assert!(!receipt.eligible_for_g_rung_15);

    let ok_line = ProbeLogLine::new("BD-119.01", "trappe-dev-fixture", started)
        .input("fixture", params.source_blake3.clone())
        .extra_str("parameter_set", &params.name)
        .extra_str("provenance", params.provenance.tag_name())
        .extra_str("receipt", &receipt.receipt_text)
        .render();
    assert!(ok_line.contains("\"journey\":null"));
    assert!(ok_line.contains("\"colour\":null"));
    assert!(ok_line.contains("\"grants\":[]"));
    maybe_emit_log_line(&ok_line);

    // 3. ShippedProduction path MUST refuse FCHEM-RUNG-LICENCE, naming parameter set, provenance, path.
    let err_shipped = admit_parameters(&params, ExecutionPath::ShippedProduction, None)
        .expect_err("TraPPE dev fixture on ShippedProduction must refuse FCHEM-RUNG-LICENCE");
    assert_eq!(err_shipped.refusal_code(), Some(REFUSAL_RUNG_LICENCE));
    let msg = err_shipped.to_string();
    assert!(
        msg.contains(&params.name) && msg.contains("DevFixture") && msg.contains("shipped-production"),
        "refusal must print parameter set, provenance tag, and path: {msg}"
    );

    // 4. Unlicensed and FchemPacksAdmission parameter sets also refuse FCHEM-RUNG-LICENCE
    //    (off-graph probe has no admitted-pack path at all; BD-119.01 step 4 default).
    let mut unlicensed = params.clone();
    unlicensed.provenance = ParameterProvenance::Unlicensed;
    assert_eq!(
        admit_parameters(&unlicensed, ExecutionPath::TestVerification, None)
            .expect_err("Unlicensed must refuse")
            .refusal_code(),
        Some(REFUSAL_RUNG_LICENCE)
    );
    let mut claimed_pack = params.clone();
    claimed_pack.provenance = ParameterProvenance::FchemPacksAdmission {
        pack_id: "pack-fake".to_owned(),
        licence_admission: None,
    };
    assert_eq!(
        admit_parameters(&claimed_pack, ExecutionPath::ShippedProduction, None)
            .expect_err("off-graph probe must refuse pack path")
            .refusal_code(),
        Some(REFUSAL_RUNG_LICENCE)
    );

    let ref_line = ProbeLogLine::new("BD-119.01", "shipped-path-no-licence", started)
        .input("fixture", params.source_blake3.clone())
        .outcome("PASS")
        .refusal(REFUSAL_RUNG_LICENCE)
        .extra_str("parameter_set", &params.name)
        .extra_str("provenance", params.provenance.tag_name())
        .extra_str("path", &ExecutionPath::ShippedProduction.to_string())
        .render();
    assert!(ref_line.contains(REFUSAL_RUNG_LICENCE));
    maybe_emit_log_line(&ref_line);
}

/// BD-119.02: Charged-site parameter set is rejected at load (no Coulomb; never silently dropped)
/// and undeclared LJ tail convention fails before run start.
#[test]
fn bd_119_02_rejects_charged_sites_and_undeclared_tail_convention() {
    let raw = std::fs::read_to_string(trappe_fixture_path()).expect("read trappe_ua.toml");
    let charged_raw = raw.replacen("charge_e = 0.0", "charge_e = 0.25", 1);
    let err = TraPpeUaParams::parse_toml(&charged_raw)
        .expect_err("charged-site parameter set must be rejected at load");
    assert!(
        matches!(err, ParamError::ChargedSiteUnsupported { .. }),
        "expected ChargedSiteUnsupported, got {err:?}"
    );

    // Undeclared tail convention (`None`) refuses before start.
    let params = load_trappe();
    let topo = AlkaneTopology::linear_alkanes(1, 4);
    let err_tail = AlkaneSystem::try_new(
        SystemSpec {
            box_dims: [30.0, 30.0, 30.0],
            cutoff: 10.0,
            tail_convention: None,
            path: ExecutionPath::TestVerification,
        },
        vec![[0.0, 0.0, 0.0], [1.54, 0.0, 0.0], [2.5, 1.2, 0.0], [4.0, 1.2, 0.5]],
        vec![[0.0; 3]; 4],
        topo,
        params,
    )
    .expect_err("undeclared tail convention must fail");
    assert_eq!(err_tail, SystemError::UndeclaredTailConvention);
}

/// BD-119.02: Closed-form LJ tail energy and pressure match PD-05 (`rho* = 0.8`, `r_c = 2.5 sigma`:
/// `U_tail / N = -0.428346 eps`, `P_tail = -0.684417 eps/sigma^3`), and TailConvention controls
/// remain independent of bonded terms.
#[test]
fn bd_119_02_lj_tail_convention_matches_pd05_closed_forms() {
    let started = Instant::now();
    let mut reduced = load_trappe();
    reduced.ch3 = UaSiteParams {
        mass_amu: 1.0,
        sigma_angstrom: 1.0,
        epsilon_k: 1.0,
        charge_e: 0.0,
    };
    reduced.ch2 = reduced.ch3;

    // 100 monatomic LJ spheres at rho* = 0.8 => V = 125.0, L = 5.0 (WAIT: 0.5 * L = 2.5 == rc;
    // use N = 512 => V = 640.0, L = 8.6177 > 2 * 2.5 = 5.0 to satisfy minimum-image!).
    let n = 512usize;
    let rho = 0.8_f64;
    let vol = (n as f64) / rho;
    let box_l = vol.cbrt();
    let rc = 2.5_f64;

    let (u_tail, p_tail) = analytic_lj_tail(n, 0, &reduced, vol, rc);
    let u_tail_per_n = u_tail / (n as f64);
    let want_u_per_n = (8.0 / 3.0) * std::f64::consts::PI * rho * ((1.0 / 3.0) * rc.powi(-9) - rc.powi(-3));
    let want_p_tail = (16.0 / 3.0) * std::f64::consts::PI * rho * rho * ((2.0 / 3.0) * rc.powi(-9) - rc.powi(-3));

    assert!(
        (u_tail_per_n - want_u_per_n).abs() < 1e-12,
        "PD-05 U_tail/N mismatch: got {u_tail_per_n:.12}, want {want_u_per_n:.12}"
    );
    assert!(
        (u_tail_per_n - (-0.4283)).abs() < 1e-4,
        "PD-05 U_tail/N must reproduce -0.4283 eps: got {u_tail_per_n:.6}"
    );
    assert!(
        (p_tail - want_p_tail).abs() < 1e-12,
        "PD-05 P_tail mismatch: got {p_tail:.12}, want {want_p_tail:.12}"
    );
    assert!(
        (p_tail - (-0.684_417)).abs() < 1e-5,
        "PD-05 P_tail expected -0.684417: got {p_tail:.6}"
    );

    // Evaluate a real 512-site periodic box under all 3 declared tail conventions.
    let mut positions = Vec::with_capacity(n);
    let side = 8usize;
    let spacing = box_l / (side as f64);
    for ix in 0..side {
        for iy in 0..side {
            for iz in 0..side {
                positions.push([
                    (ix as f64 + 0.5) * spacing,
                    (iy as f64 + 0.5) * spacing,
                    (iz as f64 + 0.5) * spacing,
                ]);
            }
        }
    }
    let topo = AlkaneTopology::linear_alkanes(n, 1);

    let make_sys = |tail: TailConvention| {
        AlkaneSystem::try_new(
            SystemSpec {
                box_dims: [box_l, box_l, box_l],
                cutoff: rc,
                tail_convention: Some(tail),
                path: ExecutionPath::TestVerification,
            },
            positions.clone(),
            vec![[0.0; 3]; n],
            topo.clone(),
            reduced.clone(),
        )
        .expect("build reduced LJ box")
    };
    let e_trunc = evaluate_forces(&make_sys(TailConvention::Truncated), None, BondedTermMask::ALL);
    let e_shift = evaluate_forces(&make_sys(TailConvention::TruncatedShifted), None, BondedTermMask::ALL);
    let e_tail = evaluate_forces(&make_sys(TailConvention::AnalyticTail), None, BondedTermMask::ALL);

    assert_eq!(e_trunc.u_lj_tail, 0.0);
    assert_eq!(e_shift.u_lj_tail, 0.0);
    assert!((e_tail.u_lj_tail / (n as f64) - want_u_per_n).abs() < 1e-12);
    assert!((e_tail.p_tail - want_p_tail).abs() < 1e-12);
    // Forces are identical across all three tail conventions; only energy/pressure shift.
    for i in 0..n {
        for a in 0..3 {
            assert!((e_trunc.forces[i][a] - e_tail.forces[i][a]).abs() < 1e-12);
            assert!((e_trunc.forces[i][a] - e_shift.forces[i][a]).abs() < 1e-12);
        }
    }
    assert!(e_tail.net_force_norm() < 1e-10);
    // Tail energy shift equals analytic U_tail independently of bonded terms (all 0 here).
    assert!((e_tail.total_potential() - e_trunc.total_potential() - u_tail).abs() < 1e-10);
    assert!((e_tail.pressure(0.0, vol) - e_trunc.pressure(0.0, vol) - p_tail).abs() < 1e-10);

    let line = ProbeLogLine::new("BD-119.02", "lj-tail-box-pd05", started)
        .input("fixture", reduced.source_blake3)
        .input("topology", topo.digest)
        .extra_str("tail_convention", TailConvention::AnalyticTail.as_str())
        .extra_raw("u_tail_per_n", format!("{u_tail_per_n:.6}"))
        .extra_raw("p_tail", format!("{p_tail:.6}"))
        .render();
    maybe_emit_log_line(&line);
}

/// BD-119.02: Individual energy & force fixtures for displaced harmonic bond, bent harmonic angle,
/// and nonstationary Ryckaert–Bellemans dihedral (verified against closed forms AND central finite
/// differences), plus 4-site butane chain with one missing-term plant per bonded term.
#[test]
fn bd_119_02_bonded_terms_exact_and_missing_term_plants() {
    let started = Instant::now();
    let params = load_trappe();
    let box_dims = [50.0, 50.0, 50.0];
    let h = 1.0e-6;

    // 1. Displaced harmonic bond: r = 1.64 A (r0 = 1.54 A, dr = 0.10 A).
    let b_r0 = [10.0, 10.0, 10.0];
    let b_r1 = [11.64, 10.0, 10.0];
    let (u_b, f_b0, f_b1) = harmonic_bond_energy_forces(b_r0, b_r1, box_dims, params.bond);
    let want_u_b = 0.5 * params.bond.k_b_k_per_a2 * 0.10_f64 * 0.10_f64;
    let want_fx0 = params.bond.k_b_k_per_a2 * 0.10_f64; // pulls site 0 toward +x
    assert!((u_b - want_u_b).abs() < 1e-9, "bond U={u_b} vs {want_u_b}");
    assert!((f_b0[0] - want_fx0).abs() < 1e-9, "bond F0={f_b0:?} vs {want_fx0}");
    assert!((f_b1[0] + want_fx0).abs() < 1e-9, "bond F1={f_b1:?}");

    // 2. Bent harmonic angle: theta = 100 deg (theta0 = 114 deg).
    let theta_rad = 100.0_f64.to_radians();
    let a_r0 = [1.54, 0.0, 0.0];
    let a_r1 = [0.0, 0.0, 0.0];
    let a_r2 = [1.54 * theta_rad.cos(), 1.54 * theta_rad.sin(), 0.0];
    let (u_a, f_a0, f_a1, f_a2) =
        harmonic_angle_energy_forces(a_r0, a_r1, a_r2, box_dims, params.angle);
    let dtheta = theta_rad - params.angle.theta0_rad();
    let want_u_a = 0.5 * params.angle.k_theta_k_per_rad2 * dtheta * dtheta;
    assert!((u_a - want_u_a).abs() < 1e-9, "angle U={u_a} vs {want_u_a}");
    let angle_pts = [a_r0, a_r1, a_r2];
    let angle_fs = [f_a0, f_a1, f_a2];
    for atom in 0..3 {
        for axis in 0..3 {
            let mut p_plus = angle_pts;
            let mut p_minus = angle_pts;
            p_plus[atom][axis] += h;
            p_minus[atom][axis] -= h;
            let (up, _, _, _) =
                harmonic_angle_energy_forces(p_plus[0], p_plus[1], p_plus[2], box_dims, params.angle);
            let (um, _, _, _) =
                harmonic_angle_energy_forces(p_minus[0], p_minus[1], p_minus[2], box_dims, params.angle);
            let fd = -(up - um) / (2.0 * h);
            assert!(
                (angle_fs[atom][axis] - fd).abs() < 1e-5,
                "angle force mismatch atom={atom} axis={axis}: analytic={} vs fd={fd}",
                angle_fs[atom][axis]
            );
        }
    }
    for axis in 0..3 {
        assert!((f_a0[axis] + f_a1[axis] + f_a2[axis]).abs() < 1e-10);
    }

    // 3. Nonstationary Ryckaert-Bellemans dihedral: phi_IUPAC = 95 deg (between gauche & eclipsed).
    let phi = 95.0_f64.to_radians();
    let d_pts = [
        [0.0, 1.4, 0.0],
        [0.0, 0.0, 0.0],
        [1.54, 0.0, 0.0],
        [1.54 + 0.3, 1.4 * phi.cos(), 1.4 * phi.sin()],
    ];
    let (u_d, f_d0, f_d1, f_d2, f_d3) = rb_torsion_energy_forces(
        d_pts[0],
        d_pts[1],
        d_pts[2],
        d_pts[3],
        box_dims,
        params.torsion_rb,
    );
    let x = -phi.cos(); // cos(psi) = -cos(phi_IUPAC)
    let c = params.torsion_rb.c_k;
    let want_u_d = c[0] + c[1] * x + c[2] * x * x + c[3] * x * x * x;
    assert!((u_d - want_u_d).abs() < 1e-9, "RB U={u_d} vs {want_u_d}");
    let d_fs = [f_d0, f_d1, f_d2, f_d3];
    for atom in 0..4 {
        for axis in 0..3 {
            let mut p_plus = d_pts;
            let mut p_minus = d_pts;
            p_plus[atom][axis] += h;
            p_minus[atom][axis] -= h;
            let (up, _, _, _, _) = rb_torsion_energy_forces(
                p_plus[0],
                p_plus[1],
                p_plus[2],
                p_plus[3],
                box_dims,
                params.torsion_rb,
            );
            let (um, _, _, _, _) = rb_torsion_energy_forces(
                p_minus[0],
                p_minus[1],
                p_minus[2],
                p_minus[3],
                box_dims,
                params.torsion_rb,
            );
            let fd = -(up - um) / (2.0 * h);
            assert!(
                (d_fs[atom][axis] - fd).abs() < 1e-5,
                "RB force mismatch atom={atom} axis={axis}: analytic={} vs fd={fd}",
                d_fs[atom][axis]
            );
        }
    }
    for axis in 0..3 {
        assert!((f_d0[axis] + f_d1[axis] + f_d2[axis] + f_d3[axis]).abs() < 1e-10);
    }

    // 4. Four-site UA butane chain with displaced bonds, bent angles, and nonstationary torsion:
    //    dropping ANY ONE term MUST change the expected force and fail the fixture (missing-term plants).
    let chain_pos = vec![
        [10.0, 11.45, 10.0],
        [10.0, 10.0, 10.0],
        [11.62, 10.0, 10.0],
        [12.10, 11.15, 11.05],
    ];
    let topo = AlkaneTopology::linear_alkanes(1, 4);
    let sys = AlkaneSystem::try_new(
        SystemSpec {
            box_dims: [40.0, 40.0, 40.0],
            cutoff: 12.0,
            tail_convention: Some(TailConvention::AnalyticTail),
            path: ExecutionPath::TestVerification,
        },
        chain_pos,
        vec![[0.0; 3]; 4],
        topo.clone(),
        params.clone(),
    )
    .expect("build 4-site UA butane chain");

    let honest = evaluate_forces(&sys, None, BondedTermMask::ALL);
    assert!(honest.u_bond > 0.0 && honest.u_angle > 0.0 && honest.u_torsion > 0.0);
    assert!(honest.net_force_norm() < 1e-9);

    let plants = [
        (
            "drop-bond",
            BondedTermMask {
                bonds: false,
                angles: true,
                torsions: true,
            },
        ),
        (
            "drop-angle",
            BondedTermMask {
                bonds: true,
                angles: false,
                torsions: true,
            },
        ),
        (
            "drop-torsion",
            BondedTermMask {
                bonds: true,
                angles: true,
                torsions: false,
            },
        ),
    ];
    for (name, mask) in plants {
        let planted = evaluate_forces(&sys, None, mask);
        let max_df = honest
            .forces
            .iter()
            .zip(planted.forces.iter())
            .flat_map(|(a, b)| (0..3).map(move |k| (a[k] - b[k]).abs()))
            .fold(0.0_f64, f64::max);
        assert!(
            max_df > 1.0,
            "missing-term plant `{name}` (topology={}) failed to change forces: expected={:?} actual={:?} U_honest={} U_planted={}",
            topo.digest,
            honest.forces,
            planted.forces,
            honest.total_potential(),
            planted.total_potential()
        );
    }

    let line = ProbeLogLine::new("BD-119.02", "ua-butane-bonded-terms-and-plants", started)
        .input("fixture", params.source_blake3)
        .input("topology", topo.digest)
        .extra_str("tail_convention", TailConvention::AnalyticTail.as_str())
        .extra_raw("u_bond", format!("{:.6}", honest.u_bond))
        .extra_raw("u_angle", format!("{:.6}", honest.u_angle))
        .extra_raw("u_torsion", format!("{:.6}", honest.u_torsion))
        .render();
    maybe_emit_log_line(&line);
}

/// BD-119.02: 2,000-site n-decane liquid box (`200 x C10`) builds cleanly with `ΣF = 0`, AND
/// 1,000-case seeded property (`§56.0` rule 3) verifies `ΣF = 0` and exact translation invariance
/// across random periodic boxes with bonded chains and declared tail conventions.
#[test]
fn bd_119_02_2000_site_liquid_and_1000_seeded_force_translation_property() {
    let started = Instant::now();
    let params = load_trappe();

    // 1. 2,000-site n-decane box (B5 gate-box scale: 200 chains x 10 UA sites).
    let box_2k = AlkaneSystem::build_alkane_liquid(
        200,
        10,
        SystemSpec {
            box_dims: [45.0, 45.0, 45.0],
            cutoff: 12.0,
            tail_convention: Some(TailConvention::AnalyticTail),
            path: ExecutionPath::TestVerification,
        },
        params.clone(),
        0xBD11_9002_2000_0001,
    )
    .expect("2,000-site UA n-decane liquid builds");
    assert_eq!(box_2k.positions.len(), 2_000);
    assert_eq!(box_2k.topology.bonds.len(), 1_800);
    assert_eq!(box_2k.topology.angles.len(), 1_600);
    assert_eq!(box_2k.topology.dihedrals.len(), 1_400);
    assert_eq!(box_2k.receipt.receipt_text, "verification only");
    let mut list_2k = CellVerletList::new(box_2k.cutoff, 1.0).expect("2k neighbour list");
    list_2k
        .rebuild(
            &box_2k.positions,
            box_2k.box_dims,
            &box_2k.topology.exclusions,
            8,
        )
        .expect("8-thread cell-linked rebuild on 2,000-site n-decane box");
    let eval_2k = evaluate_forces(&box_2k, Some(&list_2k.pairs), BondedTermMask::ALL);
    let max_f_2k = eval_2k
        .forces
        .iter()
        .map(|f| (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt())
        .fold(1.0_f64, f64::max);
    assert!(
        eval_2k.net_force_norm() <= 1e-10 * max_f_2k,
        "2,000-site n-decane box violated Newton 3rd law: |ΣF|={:.3e}",
        eval_2k.net_force_norm()
    );

    // 2. 1,000-case seeded property (§56.0 rule 3):
    //    Generator: draws 3 chains x 4 UA sites (12 sites) in periodic box L in [22.0, 30.0] A,
    //    random non-overlapping chain placements with bond/angle/dihedral perturbations, cycles
    //    over all 3 declared TailConventions, and draws a random 3D translation in [-L, L]^3.
    const SEED: u64 = 0xBD11_9002_1000_0001;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64::new(SEED);
    let tails = [
        TailConvention::Truncated,
        TailConvention::TruncatedShifted,
        TailConvention::AnalyticTail,
    ];
    let topo = AlkaneTopology::linear_alkanes(3, 4);

    for case in 0..CASES {
        let box_l = rng.range_f64(22.0, 30.0);
        let cutoff = 8.0;
        let tail = tails[case % tails.len()];
        let mut positions = Vec::with_capacity(12);
        // Place 3 well-separated 4-site chains on distinct y-stripes with random 3D bond/dihedral geometry.
        for c in 0..3 {
            let ox = rng.range_f64(0.0, box_l);
            let oy = ((c as f64) + 0.5) * (box_l / 3.0) + rng.range_f64(-0.4, 0.4);
            let oz = rng.range_f64(0.0, box_l);
            let p0 = [wrap_coord(ox, box_l), wrap_coord(oy, box_l), wrap_coord(oz, box_l)];
            let p1 = [
                wrap_coord(ox + rng.range_f64(1.42, 1.66), box_l),
                wrap_coord(oy + rng.range_f64(-0.25, 0.25), box_l),
                wrap_coord(oz + rng.range_f64(-0.25, 0.25), box_l),
            ];
            let p2 = [
                wrap_coord(p1[0] + rng.range_f64(0.6, 1.3), box_l),
                wrap_coord(p1[1] + rng.range_f64(0.8, 1.3), box_l),
                wrap_coord(p1[2] + rng.range_f64(-0.4, 0.4), box_l),
            ];
            let p3 = [
                wrap_coord(p2[0] + rng.range_f64(0.6, 1.3), box_l),
                wrap_coord(p2[1] + rng.range_f64(-0.5, 0.5), box_l),
                wrap_coord(p2[2] + rng.range_f64(0.8, 1.3), box_l),
            ];
            positions.extend_from_slice(&[p0, p1, p2, p3]);
        }

        let mut sys = AlkaneSystem::try_new(
            SystemSpec {
                box_dims: [box_l, box_l, box_l],
                cutoff,
                tail_convention: Some(tail),
                path: ExecutionPath::TestVerification,
            },
            positions,
            vec![[0.0; 3]; 12],
            topo.clone(),
            params.clone(),
        )
        .expect("random UA system valid");

        let before = evaluate_forces(&sys, None, BondedTermMask::ALL);
        let sigma_f = before.net_force_norm();
        let force_scale = before
            .forces
            .iter()
            .map(|f| (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt())
            .fold(1.0_f64, f64::max);
        assert!(
            sigma_f <= 1e-10 * force_scale,
            "seed={SEED:#x} case={case}: Newton 3rd law violated: |ΣF|={sigma_f:.3e}, scale={force_scale:.3e}, net={:?}",
            before.net_force()
        );

        let shift = [
            rng.range_f64(-box_l, box_l),
            rng.range_f64(-box_l, box_l),
            rng.range_f64(-box_l, box_l),
        ];
        sys.translate_all(shift);
        let after = evaluate_forces(&sys, None, BondedTermMask::ALL);
        let de = (after.total_potential() - before.total_potential()).abs();
        let e_scale = before.total_potential().abs().max(1.0);
        assert!(
            de <= 1e-9 * e_scale,
            "seed={SEED:#x} case={case}: translation invariance violated: |ΔE|={de:.3e} (E0={}, E1={}), |ΣF|={sigma_f:.3e}",
            before.total_potential(),
            after.total_potential()
        );
    }

    let line = ProbeLogLine::new("BD-119.02", "property-newton3-and-translation-1000", started)
        .input("fixture", params.source_blake3)
        .input("topology", topo.digest)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra_str("tail_convention", "all-three-cycled")
        .extra_str(
            "generator",
            "SplitMix64 3x4 UA alkane periodic boxes L in [22,30] + 3D translation",
        )
        .extra_raw("case_count", CASES.to_string())
        .extra_str("seed_hex", &format!("{SEED:#x}"))
        .render();
    maybe_emit_log_line(&line);
}
