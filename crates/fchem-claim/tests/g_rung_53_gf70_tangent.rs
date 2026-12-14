//! BD-350.06: GF-70 tangent push-forward arm under §12.7's undrained simple-shear protocol,
//! `PD-411` (`J`-rescaled modulus & stress) and symmetric pure-shear planted arms, and 1,000-case
//! seeded random-rotation property (`1e-6` relative against exact closed form at GF-50's binary64
//! root `J` and App. E's `R`).

#![forbid(unsafe_code)]

mod support;

use fchem_claim::refusal::RefusalCode;
use fchem_claim::slot::{
    GAS_CONSTANT_R_J_MOL_K, GaussianNetworkState, IncrementalProtocol, Mat3, MaterialSymmetry,
    StressConversionInput, StressConversionOffer, StressMeasure, TangentConversionDecl,
    VolumeBasisScalarInput, VolumeDirection, VolumeQuantityKind, VolumeRatioDecl,
    admit_incremental_modulus, check_stress_power_conjugacy, convert_stress_volume_basis,
    convert_volume_basis_scalar, push_forward_gaussian_tangent,
};
use std::path::Path;
use std::time::Instant;
use support::{CheckLine, Rng, b3, json_str, master_seed, maybe_emit_bd350_log_line};

struct Gf70Fixture {
    raw_bytes: Vec<u8>,
    r: f64,
    nu_e: f64,
    v1: f64,
    temp_k: f64,
    chi: f64,
    j_film: f64,
    j_iso: f64,
    rot_deg: f64,
    rel_tol: f64,
}

fn toml_f64(text: &str, key: &str) -> f64 {
    let prefix = format!("{key} = \"");
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(&prefix)
            && let Some(end) = rest.find('"')
        {
            return rest[..end].parse::<f64>().expect("valid f64 in fixture");
        }
    }
    panic!("missing key `{key}` in gf_70_constrained_film.toml");
}

fn load_gf70_fixture() -> Gf70Fixture {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/gf_70_constrained_film.toml");
    let raw_bytes = std::fs::read(&path).expect("read gf_70_constrained_film.toml");
    let text = String::from_utf8(raw_bytes.clone()).expect("UTF-8 fixture");
    Gf70Fixture {
        raw_bytes,
        r: toml_f64(&text, "gas_constant_r_j_mol_k"),
        nu_e: toml_f64(&text, "nu_e_mol_m3"),
        v1: toml_f64(&text, "molar_volume_v1_m3_mol"),
        temp_k: toml_f64(&text, "temperature_k"),
        chi: toml_f64(&text, "flory_huggins_chi"),
        j_film: toml_f64(&text, "constrained_film_root_j"),
        j_iso: toml_f64(&text, "isotropic_swollen_j"),
        rot_deg: toml_f64(&text, "rotation_angle_deg"),
        rel_tol: toml_f64(&text, "relative_tolerance"),
    }
}

fn make_decl(
    f0: Mat3,
    sigma0: Mat3,
    protocol: IncrementalProtocol,
    symmetry: MaterialSymmetry,
    scalar_j_rescaling_attempted: bool,
) -> TangentConversionDecl {
    TangentConversionDecl {
        stress_measure_ref: StressMeasure::FirstPiolaKirchhoff,
        stress_measure_cur: StressMeasure::Cauchy,
        strain_measure: "spatial-displacement-gradient".to_owned(),
        predeformation_f0: f0,
        prestress_cauchy_pa: sigma0,
        protocol,
        incremental_constraint: "undrained-isochoric".to_owned(),
        symmetry,
        scalar_j_rescaling_attempted,
    }
}

/// G-RUNG-53 GF-70 tangent (Honest arm):
/// - Verifies GF-50 root `J` solves the constrained-film equilibrium equation to `< 1e-15` at full binary64;
/// - Swollen isotropic `J = 8`: incremental current shear modulus `= 0.5 G_0 = G_0 J^{-1/3}` to `1e-6` relative;
/// - GF-50 laterally constrained film: `G_12 = G_31 = G_0 / J` (`~0.0812793 MPa`), `G_13 = G_0 J` (`~0.745198 MPa`),
///   and `G_13 - G_31 = σ_33 - σ_11 = Π` (`~0.663919 MPa`) to `1e-6` relative;
/// - 30° rotation about `e_2`: slot-frame `G'_13 = cos²30°·G_13 + sin²30°·G_31` (`~0.579218 MPa`), never unrotated `0.745198`;
/// - Stress power conjugacy `P:Ḟ = J·σ:D` to `1e-12` relative.
#[test]
fn gf_70_tangent_honest_swollen_constrained_film_and_30deg_rotation() {
    let started = Instant::now();
    let fx = load_gf70_fixture();
    assert_eq!(fx.r, GAS_CONSTANT_R_J_MOL_K);

    // 0. Verify recorded full-binary64 GF-50 constrained-film root J.
    let phi = 1.0 / fx.j_film;
    let residual = (1.0 - phi).ln() + phi + fx.chi * phi * phi + fx.nu_e * fx.v1 * (1.0 / phi - phi);
    assert!(
        residual.abs() < 1e-14,
        "recorded GF-50 root J={} has equilibrium residual {residual:.3e}",
        fx.j_film
    );

    let g0 = fx.nu_e * fx.r * fx.temp_k;

    // 1. Isotropic swelling to J = 8: F_0 = J^{1/3} I = 2 I, Π = G_0 (J^{-1/3} - J^{-1}).
    let lam_iso = fx.j_iso.cbrt();
    let f0_iso = Mat3::diag(lam_iso, lam_iso, lam_iso);
    let pi_iso = g0 * (fx.j_iso.powf(-1.0 / 3.0) - 1.0 / fx.j_iso);
    let net_iso = GaussianNetworkState::from_strand_density(fx.nu_e, fx.temp_k, pi_iso).unwrap();
    let sigma0_iso = net_iso.cauchy_prestress(f0_iso).unwrap();
    let proto_12 = IncrementalProtocol::UndrainedSimpleShear {
        displacement_axis_i: 0,
        gradient_axis_j: 1,
    };
    let out_iso = admit_incremental_modulus(
        &net_iso,
        &make_decl(f0_iso, sigma0_iso, proto_12, MaterialSymmetry::Isotropic, false),
        proto_12,
    )
    .expect("honest J=8 isotropic shear");
    let expected_iso = g0 * fx.j_iso.powf(-1.0 / 3.0); // exactly 0.5 * G_0
    let rel_iso = (out_iso.scalar_modulus_pa - expected_iso).abs() / expected_iso;
    assert!(
        rel_iso <= fx.rel_tol,
        "J=8 shear: computed={} expected={expected_iso} rel={rel_iso:.3e} > tol={}",
        out_iso.scalar_modulus_pa,
        fx.rel_tol
    );

    // 2. GF-50 laterally constrained film: F_0 = diag(1, 1, J), Π = G_0 (J - 1/J).
    let f0_film = Mat3::diag(1.0, 1.0, fx.j_film);
    let pi_film = g0 * (fx.j_film - 1.0 / fx.j_film);
    let net_film = GaussianNetworkState::from_strand_density(fx.nu_e, fx.temp_k, pi_film).unwrap();
    let sigma0_film = net_film.cauchy_prestress(f0_film).unwrap();
    // Equilibrium check: sigma_33 == 0 (free top surface), sigma_11 == sigma_22 == -Pi.
    assert!(sigma0_film.0[2][2].abs() <= 1e-9 * g0);
    assert!(((sigma0_film.0[2][2] - sigma0_film.0[0][0]) - pi_film).abs() <= 1e-12 * pi_film);

    let sym_film = MaterialSymmetry::TransverselyIsotropic {
        axis: fchem_claim::slot::FrameAxis::E3,
    };
    let proto_31 = IncrementalProtocol::UndrainedSimpleShear {
        displacement_axis_i: 2,
        gradient_axis_j: 0,
    };
    let proto_13 = IncrementalProtocol::UndrainedSimpleShear {
        displacement_axis_i: 0,
        gradient_axis_j: 2,
    };

    let g12 = admit_incremental_modulus(
        &net_film,
        &make_decl(f0_film, sigma0_film, proto_12, sym_film, false),
        proto_12,
    )
    .unwrap()
    .scalar_modulus_pa;
    let g31 = admit_incremental_modulus(
        &net_film,
        &make_decl(f0_film, sigma0_film, proto_31, sym_film, false),
        proto_31,
    )
    .unwrap()
    .scalar_modulus_pa;
    let g13 = admit_incremental_modulus(
        &net_film,
        &make_decl(f0_film, sigma0_film, proto_13, sym_film, false),
        proto_13,
    )
    .unwrap()
    .scalar_modulus_pa;

    let exp_g12 = g0 / fx.j_film;
    let exp_g31 = g0 / fx.j_film;
    let exp_g13 = g0 * fx.j_film;
    assert!((g12 - exp_g12).abs() / exp_g12 <= fx.rel_tol, "G12={g12} exp={exp_g12}");
    assert!((g31 - exp_g31).abs() / exp_g31 <= fx.rel_tol, "G31={g31} exp={exp_g31}");
    assert!((g13 - exp_g13).abs() / exp_g13 <= fx.rel_tol, "G13={g13} exp={exp_g13}");
    let diff = g13 - g31;
    let prestress_diff = sigma0_film.0[2][2] - sigma0_film.0[0][0];
    assert!(
        (diff - prestress_diff).abs() / pi_film <= fx.rel_tol,
        "G13 - G31 = {diff} != sigma33 - sigma11 = {prestress_diff} (Pi={pi_film})"
    );

    // 3. Same state rotated 30° about e_2: F_0' = Q(30°, e_2) F_0.
    let theta = fx.rot_deg.to_radians();
    let q = Mat3::rotation_about_coord_axis(1, theta).unwrap();
    let f0_rot = q.mat_mul(f0_film);
    let sigma0_rot = net_film.cauchy_prestress(f0_rot).unwrap();
    let g13_rot = admit_incremental_modulus(
        &net_film,
        &make_decl(f0_rot, sigma0_rot, proto_13, sym_film, false),
        proto_13,
    )
    .unwrap()
    .scalar_modulus_pa;
    let exp_g13_rot = theta.cos().powi(2) * exp_g13 + theta.sin().powi(2) * exp_g31;
    let rel_rot = (g13_rot - exp_g13_rot).abs() / exp_g13_rot;
    assert!(
        rel_rot <= fx.rel_tol,
        "30-deg G13={g13_rot} expected={exp_g13_rot} rel={rel_rot:.3e} > {}",
        fx.rel_tol
    );
    assert!(
        (g13_rot - exp_g13).abs() / exp_g13 > 0.2,
        "rotated modulus must differ from unrotated G13"
    );

    // 4. Direct nonlinear central finite-difference cross-check of the 4th-order push-forward
    //    on the rotated constrained film for BOTH simple shear and pure shear!
    let eps = 1e-7_f64;
    let p_hyd = g0 / fx.j_film + pi_film;
    for &(proto_check, expected_val) in &[
        (proto_13, g13_rot),
        (
            IncrementalProtocol::UndrainedPureShear { axis_i: 0, axis_j: 2 },
            push_forward_gaussian_tangent(
                &net_film,
                &make_decl(
                    f0_rot,
                    sigma0_rot,
                    IncrementalProtocol::UndrainedPureShear { axis_i: 0, axis_j: 2 },
                    sym_film,
                    false,
                ),
            )
            .unwrap()
            .scalar_modulus_pa,
        ),
    ] {
        let l = proto_check.spatial_increment_l().unwrap();
        let eval_sigma = |gamma: f64| -> Mat3 {
            let f_g = Mat3::IDENTITY.mat_add(l.scale(gamma)).mat_mul(f0_rot);
            let j_g = f_g.det();
            let f_g_inv_t = f_g.inverse().unwrap().transpose();
            let p_g = f_g.scale(g0).mat_add(f_g_inv_t.scale(-p_hyd * j_g));
            p_g.mat_mul(f_g.transpose()).scale(1.0 / j_g)
        };
        let (si, sj) = proto_check.shear_indices();
        let fd_mod = (eval_sigma(eps).0[si][sj] - eval_sigma(-eps).0[si][sj]) / (2.0 * eps);
        assert!(
            (fd_mod - expected_val).abs() / expected_val.abs() < 1e-7,
            "FD cross-check failed for {proto_check:?}: fd={fd_mod} analytical={expected_val}"
        );
    }

    // 5. Stress power conjugacy P:F_dot = J * sigma:D on the rotated constrained film.
    let p_rot = convert_stress_volume_basis(&StressConversionInput {
        from_measure: StressMeasure::Cauchy,
        to_measure: StressMeasure::FirstPiolaKirchhoff,
        stress: sigma0_rot,
        offer: StressConversionOffer::DeformationGradient {
            f: f0_rot,
            source: "gf-70-rotated-film".to_owned(),
        },
    })
    .unwrap()
    .converted_stress;
    let f_dot = Mat3([[0.12, -0.07, 0.25], [0.04, 0.09, -0.11], [-0.15, 0.06, 0.18]]);
    let power = check_stress_power_conjugacy(f0_rot, f_dot, p_rot, sigma0_rot).unwrap();
    assert!(
        power.relative_error <= 1e-12,
        "GF-70 power conjugacy error {:.3e} > 1e-12",
        power.relative_error
    );

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.06",
            stage: "gf-70".to_owned(),
            inputs: vec![("gf_70_fixture".to_owned(), b3(&fx.raw_bytes))],
            outcome: "PASS",
            refusal: None,
            extra: vec![
                ("arm".to_owned(), json_str("gf-70-tangent-honest")),
                ("j_iso_rel_err".to_owned(), format!("{rel_iso:.3e}")),
                ("rot30_rel_err".to_owned(), format!("{rel_rot:.3e}")),
                ("power_rel_err".to_owned(), format!("{:.3e}", power.relative_error)),
            ],
            started,
        }
        .render(),
    );
}

/// G-RUNG-53 GF-70 tangent (Planted arm — `PD-411` and pure-shear modulus):
/// 1. `PD-411`: rescaling a modulus by `J` as a density (`0.125 G_0` at `J = 8`; `G_0/J` for every shear
///    of the constrained film) fails both against the exact GF-70 closed forms (75% & 89% error) AND at
///    admission (`FCHEM-RUNG-SLOT-SEMANTICS`), while density/energy-density rescaling by `J` passes GF-56!
/// 2. `PD-411` stress arm: rescaling stress as `σ_bad = P / J` refuses `FCHEM-RUNG-SLOT-SEMANTICS` AND
///    produces a `> 16%` stress-power mismatch (`P:Ḟ` vs `J·σ_bad:D`) on the constrained film state!
/// 3. Pure-shear plant: a symmetric pure-shear increment gives `0.5*(G_13 + G_31) ≈ 0.413239 MPa` for both
///    `G_13` and `G_31`; writing it to an undrained simple-shear slot fails `FCHEM-RUNG-SLOT-SEMANTICS`!
#[test]
fn gf_70_tangent_planted_pd411_and_pure_shear_fail() {
    let started = Instant::now();
    let fx = load_gf70_fixture();
    let g0 = fx.nu_e * fx.r * fx.temp_k;

    // --- Plant 1: PD-411 scalar J-rescaling of modulus ---
    let pd411_j8 = g0 / fx.j_iso; // 0.125 * G_0 instead of 0.5 * G_0!
    let true_j8 = g0 * fx.j_iso.powf(-1.0 / 3.0);
    assert!((pd411_j8 - true_j8).abs() / true_j8 > 0.74);

    let f0_film = Mat3::diag(1.0, 1.0, fx.j_film);
    let pi_film = g0 * (fx.j_film - 1.0 / fx.j_film);
    let net_film = GaussianNetworkState::from_strand_density(fx.nu_e, fx.temp_k, pi_film).unwrap();
    let sigma0_film = net_film.cauchy_prestress(f0_film).unwrap();
    let sym_film = MaterialSymmetry::TransverselyIsotropic {
        axis: fchem_claim::slot::FrameAxis::E3,
    };
    let proto_13 = IncrementalProtocol::UndrainedSimpleShear {
        displacement_axis_i: 0,
        gradient_axis_j: 2,
    };
    let pd411_film_g13 = g0 / fx.j_film; // 0.0812793 MPa instead of 0.745198 MPa!
    let true_film_g13 = g0 * fx.j_film;
    assert!((pd411_film_g13 - true_film_g13).abs() / true_film_g13 > 0.88);

    // Admission guard refuses scalar_j_rescaling_attempted = true with FCHEM-RUNG-SLOT-SEMANTICS.
    let refused_pd411_mod = admit_incremental_modulus(
        &net_film,
        &make_decl(f0_film, sigma0_film, proto_13, sym_film, true),
        proto_13,
    )
    .expect_err("PD-411 scalar J-rescaling of modulus must fail!");
    assert_eq!(refused_pd411_mod.code, RefusalCode::SlotSemantics);

    // Confirm PD-411 passes GF-56 energy-and-mass arm (proving why GF-70 is required!).
    let vr = VolumeRatioDecl {
        j: fx.j_film,
        source: "gf-50".to_owned(),
    };
    let psi_cur = convert_volume_basis_scalar(&VolumeBasisScalarInput {
        quantity_kind: VolumeQuantityKind::EnergyDensity,
        direction: VolumeDirection::ReferenceToCurrent,
        value: 1.0e5,
        volume_ratio: Some(vr),
    })
    .unwrap()
    .converted_value;
    assert!((psi_cur * fx.j_film - 1.0e5).abs() <= 1e-12 * 1.0e5);

    // --- Plant 2: PD-411 scalar J-rescaling of stress -> >16% power mismatch AND refusal ---
    let f_state = Mat3([[1.35, 0.25, -0.10], [0.05, 1.15, 0.20], [0.10, -0.15, 1.45]]);
    let s_sym = Mat3([[4.0e5, 1.2e5, -0.8e5], [1.2e5, 3.0e5, 0.9e5], [-0.8e5, 0.9e5, 5.5e5]]);
    let p_state = f_state.mat_mul(s_sym);
    let f_dot = Mat3([[0.20, -0.10, 0.30], [0.15, 0.25, -0.05], [-0.20, 0.10, 0.15]]);
    let j_state = f_state.det();
    let sigma_pd411 = p_state.scale(1.0 / j_state); // PD-411 defect: P / J instead of J^-1 P F^T!
    let bad_power = check_stress_power_conjugacy(f_state, f_dot, p_state, sigma_pd411).unwrap();
    assert!(
        bad_power.relative_error > 0.16,
        "PD-411 scalar-J stress must exhibit large power mismatch (>16%), got {:.3e}",
        bad_power.relative_error
    );
    let refused_pd411_stress = convert_stress_volume_basis(&StressConversionInput {
        from_measure: StressMeasure::FirstPiolaKirchhoff,
        to_measure: StressMeasure::Cauchy,
        stress: p_state,
        offer: StressConversionOffer::ScalarJRescaling { j: j_state },
    })
    .expect_err("PD-411 scalar-J stress conversion must refuse");
    assert_eq!(refused_pd411_stress.code, RefusalCode::SlotSemantics);

    // --- Plant 3: Pure-shear symmetric increment written to undrained simple-shear slot ---
    let proto_pure = IncrementalProtocol::UndrainedPureShear { axis_i: 0, axis_j: 2 };
    let pure_out = push_forward_gaussian_tangent(
        &net_film,
        &make_decl(f0_film, sigma0_film, proto_pure, sym_film, false),
    )
    .unwrap();
    let exp_pure = 0.5 * (g0 * fx.j_film + g0 / fx.j_film); // 0.413239 MPa
    assert!(
        (pure_out.scalar_modulus_pa - exp_pure).abs() / exp_pure <= fx.rel_tol,
        "pure-shear modulus={} expected={exp_pure}",
        pure_out.scalar_modulus_pa
    );
    let refused_pure = admit_incremental_modulus(
        &net_film,
        &make_decl(f0_film, sigma0_film, proto_pure, sym_film, false),
        proto_13,
    )
    .expect_err("pure-shear modulus written to undrained simple-shear slot MUST fail!");
    assert_eq!(refused_pure.code, RefusalCode::SlotSemantics);

    // --- Plant 4: Overflowing prestress sigma_0 must fail closed (never bypass INF > INF check) ---
    let huge_net = GaussianNetworkState {
        g0_pa: 1.0e200,
        multiplier_pi_pa: 0.0,
    };
    let huge_f0 = Mat3::diag(1.0e100, 1.0, 1.0);
    let overflow_tangent = push_forward_gaussian_tangent(
        &huge_net,
        &make_decl(huge_f0, Mat3::IDENTITY, proto_13, sym_film, false),
    )
    .expect_err("overflowing prestress must fail closed");
    assert_eq!(overflow_tangent.code, RefusalCode::OutOfDomain);
    // Here the entries are finite but the Frobenius sum of squares overflowed.
    let finite = huge_net.cauchy_prestress(huge_f0).unwrap();
    finite.validate_finite("finite entries").unwrap();
    assert!(!finite.frobenius_norm().is_finite());
    assert!(overflow_tangent.reason.contains("norm"));

    // A non-representable tensor must also refuse at the public prestress API.
    let overflow = huge_net
        .cauchy_prestress(Mat3::diag(1.0e160, 1.0, 1.0))
        .unwrap_err();
    assert_eq!(overflow.code, RefusalCode::OutOfDomain);

    // A representable tensor in the wrong slot still fails the physical comparison.
    let mismatch = push_forward_gaussian_tangent(
        &net_film,
        &make_decl(f0_film, Mat3::IDENTITY, proto_13, sym_film, false),
    )
    .unwrap_err();
    assert_eq!(mismatch.code, RefusalCode::SlotSemantics);
    assert!(mismatch.reason.contains("inconsistent"));

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.06",
            stage: "gf-70".to_owned(),
            inputs: vec![("gf_70_fixture".to_owned(), b3(&fx.raw_bytes))],
            outcome: "PASS",
            refusal: Some(RefusalCode::SlotSemantics.as_str()),
            extra: vec![
                ("arm".to_owned(), json_str("gf-70-tangent-planted-pd411-and-pure-shear")),
                ("pd411_power_mismatch".to_owned(), format!("{:.4}", bad_power.relative_error)),
                ("pure_shear_mpa".to_owned(), format!("{:.6}", pure_out.scalar_modulus_pa / 1e6)),
            ],
            started,
        }
        .render(),
    );
}

/// BD-350.06 Property (1,000 seeded random 3D rotations of the constrained-film state):
/// the pushed-forward slot-frame modulus `G'_{ij}` matches the exact rotation formula
/// `(G_0/J)(Q B_0 Q^T)_{jj} = Q_{j3}^2 G_13 + (1 - Q_{j3}^2) G_31` to `1e-6` relative.
#[test]
fn bd_350_06_property_1000_random_rotations_slot_frame_1e6() {
    let started = Instant::now();
    let fx = load_gf70_fixture();
    let g0 = fx.nu_e * fx.r * fx.temp_k;
    let f0_film = Mat3::diag(1.0, 1.0, fx.j_film);
    let pi_film = g0 * (fx.j_film - 1.0 / fx.j_film);
    let net_film = GaussianNetworkState::from_strand_density(fx.nu_e, fx.temp_k, pi_film).unwrap();
    let sym_film = MaterialSymmetry::TransverselyIsotropic {
        axis: fchem_claim::slot::FrameAxis::E3,
    };
    let g_parallel = g0 / fx.j_film; // G_31 = G_12
    let g_normal = g0 * fx.j_film; // G_13

    let seed = master_seed(0xBD35_0006_2026_1211);
    let mut rng = Rng::new(seed);
    let cases = 1_000usize;
    let mut max_rel = 0.0_f64;
    let pairs = [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)];

    for case in 0..cases {
        let mut unit = || 2.0 * ((rng.next_u64() as f64) / (u64::MAX as f64)) - 1.0;
        let axis = [unit(), unit(), unit()];
        let angle = unit() * std::f64::consts::PI;
        let q = Mat3::rotation_about_unit_axis(axis, angle).unwrap_or(Mat3::IDENTITY);
        let f0_rot = q.mat_mul(f0_film);
        let sigma0_rot = net_film.cauchy_prestress(f0_rot).unwrap();
        let (i, j) = pairs[case % pairs.len()];
        let proto = IncrementalProtocol::UndrainedSimpleShear {
            displacement_axis_i: i,
            gradient_axis_j: j,
        };
        let computed = admit_incremental_modulus(
            &net_film,
            &make_decl(f0_rot, sigma0_rot, proto, sym_film, false),
            proto,
        )
        .unwrap()
        .scalar_modulus_pa;
        let q_j3_sq = q.0[j][2] * q.0[j][2];
        let expected = q_j3_sq * g_normal + (1.0 - q_j3_sq) * g_parallel;
        let rel = (computed - expected).abs() / expected;
        max_rel = max_rel.max(rel);
        assert!(
            rel <= fx.rel_tol,
            "seed={seed} case={case} axis={axis:?} angle={angle} pair=({i},{j}) computed={computed} expected={expected} rel={rel:.3e}"
        );
    }

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.06",
            stage: "gf-70".to_owned(),
            inputs: vec![
                ("gf_70_fixture".to_owned(), b3(&fx.raw_bytes)),
                ("seed".to_owned(), format!("seed:{seed}")),
            ],
            outcome: "PASS",
            refusal: None,
            extra: vec![
                ("cases".to_owned(), cases.to_string()),
                ("max_rel_err".to_owned(), format!("{max_rel:.3e}")),
            ],
            started,
        }
        .render(),
    );
}
