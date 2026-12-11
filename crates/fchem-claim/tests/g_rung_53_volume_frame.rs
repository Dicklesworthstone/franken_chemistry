//! BD-350.05: Volume-basis (densities, energy densities, stress), flux-frame transformation through
//! partial specific volumes, 1,000-case `ref -> cur -> ref` metamorphic round-trip to `1e-12`,
//! 1,000-case `P:Ḟ = J·σ:D` power-conjugacy property to `1e-12`, and G-RUNG-53 `GF-56` volume-basis arm.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::refusal::RefusalCode;
use fchem_claim::slot::{
    CONVERSIONS_TEXT, FluxFrame, FluxFrameConversionInput, Mat3, StressConversionInput,
    StressConversionOffer, StressMeasure, VolumeBasisScalarInput, VolumeDirection,
    VolumeQuantityKind, VolumeRatioDecl, check_stress_power_conjugacy, convert_flux_frame,
    convert_stress_volume_basis, convert_volume_basis_scalar,
};
use std::time::Instant;
use support::{CheckLine, Rng, b3, json_str, master_seed, maybe_emit_bd350_log_line};

/// G-RUNG-53 GF-56 volume basis (Honest arm):
/// - Reference ↔ current density (`ρ = ρ₀/J`), concentration (`cᵢ = Cᵢ/J`), and energy density
///   (`ψ = Ψ/J`) preserve total mass and free energy;
/// - Two-species flux frame change through partial specific volumes (`Volume <-> Mass <-> Molar <-> Polymer`)
///   matches the analytical binary identity `j_1^M = j_1^V / (ρ v̄_2)` and preserves total mass flux.
#[test]
fn gf_56_volume_basis_honest_densities_energy_and_frame_change() {
    let started = Instant::now();
    let j = 3.027_930_171_992_235_f64;
    let vr = VolumeRatioDecl {
        j,
        source: "gf-50-swelling-ratio".to_owned(),
    };

    // Mass density & energy density preserve total mass and energy.
    let rho0 = 1180.0_f64; // kg/m^3 dry PU
    let psi0 = 4.25e5_f64; // J/m^3 dry reference
    let rho_cur = convert_volume_basis_scalar(&VolumeBasisScalarInput {
        quantity_kind: VolumeQuantityKind::MassDensity,
        direction: VolumeDirection::ReferenceToCurrent,
        value: rho0,
        volume_ratio: Some(vr.clone()),
    })
    .unwrap()
    .converted_value;
    let psi_cur = convert_volume_basis_scalar(&VolumeBasisScalarInput {
        quantity_kind: VolumeQuantityKind::EnergyDensity,
        direction: VolumeDirection::ReferenceToCurrent,
        value: psi0,
        volume_ratio: Some(vr),
    })
    .unwrap()
    .converted_value;
    assert!((rho_cur * j - rho0).abs() <= 1e-12 * rho0, "mass not preserved");
    assert!((psi_cur * j - psi0).abs() <= 1e-12 * psi0, "energy not preserved");

    // Two-species flux frame change through partial specific volumes:
    // Species 0: solvent (c_0 = 200 kg/m^3, v_bar_0 = 1.15e-3 m^3/kg -> phi_0 = 0.23)
    // Species 1: polymer (c_1 = 924 kg/m^3, v_bar_1 = 0.77 / 924 m^3/kg -> phi_1 = 0.77, sum = 1.0)
    let c0 = 200.0_f64;
    let c1 = 924.0_f64;
    let rho = c0 + c1;
    let vbar0 = 1.15e-3_f64;
    let vbar1 = (1.0 - c0 * vbar0) / c1;
    let j0_vol = 2.5e-6_f64; // kg/(m^2 s)
    let j1_vol = -j0_vol * (vbar0 / vbar1); // volume-frame closure: vbar0*j0 + vbar1*j1 == 0

    let vol_to_mass = convert_flux_frame(&FluxFrameConversionInput {
        from_frame: FluxFrame::Volume,
        to_frame: FluxFrame::Mass,
        mass_concentrations_kg_m3: vec![c0, c1],
        fluxes_from_kg_m2_s: vec![j0_vol, j1_vol],
        partial_specific_volumes_m3_kg: Some(vec![vbar0, vbar1]),
        partial_volumes_source: Some("pycnometry-binary-pu-solvent".to_owned()),
        molar_masses_kg_mol: Some(vec![0.074, 2.0]),
        polymer_species_index: Some(1),
    })
    .expect("Volume -> Mass");
    // Analytical binary identity: j_0^M = j_0^V / (rho * vbar_1) and j_0^M + j_1^M == 0.
    let expected_j0_mass = j0_vol / (rho * vbar1);
    assert!(
        (vol_to_mass.fluxes_to_kg_m2_s[0] - expected_j0_mass).abs() <= 1e-12 * expected_j0_mass.abs(),
        "j0_mass={} expected={expected_j0_mass}",
        vol_to_mass.fluxes_to_kg_m2_s[0]
    );
    assert!(
        (vol_to_mass.fluxes_to_kg_m2_s[0] + vol_to_mass.fluxes_to_kg_m2_s[1]).abs() <= 1e-15
    );

    // Round-trip Mass -> Polymer -> Molar -> Volume restores j^V to 1e-12!
    let mass_to_poly = convert_flux_frame(&FluxFrameConversionInput {
        from_frame: FluxFrame::Mass,
        to_frame: FluxFrame::Polymer,
        mass_concentrations_kg_m3: vec![c0, c1],
        fluxes_from_kg_m2_s: vol_to_mass.fluxes_to_kg_m2_s.clone(),
        partial_specific_volumes_m3_kg: Some(vec![vbar0, vbar1]),
        partial_volumes_source: Some("pycnometry-binary-pu-solvent".to_owned()),
        molar_masses_kg_mol: Some(vec![0.074, 2.0]),
        polymer_species_index: Some(1),
    })
    .expect("Mass -> Polymer");
    assert!(mass_to_poly.fluxes_to_kg_m2_s[1].abs() <= 1e-15, "polymer flux is 0 in polymer frame");

    let poly_to_molar = convert_flux_frame(&FluxFrameConversionInput {
        from_frame: FluxFrame::Polymer,
        to_frame: FluxFrame::Molar,
        mass_concentrations_kg_m3: vec![c0, c1],
        fluxes_from_kg_m2_s: mass_to_poly.fluxes_to_kg_m2_s,
        partial_specific_volumes_m3_kg: Some(vec![vbar0, vbar1]),
        partial_volumes_source: Some("pycnometry-binary-pu-solvent".to_owned()),
        molar_masses_kg_mol: Some(vec![0.074, 2.0]),
        polymer_species_index: Some(1),
    })
    .expect("Polymer -> Molar");

    let back_to_vol = convert_flux_frame(&FluxFrameConversionInput {
        from_frame: FluxFrame::Molar,
        to_frame: FluxFrame::Volume,
        mass_concentrations_kg_m3: vec![c0, c1],
        fluxes_from_kg_m2_s: poly_to_molar.fluxes_to_kg_m2_s,
        partial_specific_volumes_m3_kg: Some(vec![vbar0, vbar1]),
        partial_volumes_source: Some("pycnometry-binary-pu-solvent".to_owned()),
        molar_masses_kg_mol: Some(vec![0.074, 2.0]),
        polymer_species_index: Some(1),
    })
    .expect("Molar -> Volume");
    assert!((back_to_vol.fluxes_to_kg_m2_s[0] - j0_vol).abs() <= 1e-12 * j0_vol.abs());
    assert!((back_to_vol.fluxes_to_kg_m2_s[1] - j1_vol).abs() <= 1e-12 * j1_vol.abs());

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.05",
            stage: "gf-56-volume".to_owned(),
            inputs: vec![("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes()))],
            outcome: "PASS",
            refusal: None,
            extra: vec![
                ("arm".to_owned(), json_str("gf-56-volume-basis-honest")),
                ("j".to_owned(), format!("{j:.12}")),
            ],
            started,
        }
        .render(),
    );
}

/// G-RUNG-53 GF-56 volume basis (Refusal checks):
/// - density conversion with unknown `J` refuses `FCHEM-ID-MISSING-AXIS`;
/// - stress conversion with unknown `F` refuses `FCHEM-ID-MISSING-AXIS`;
/// - stress conversion offered a scalar `J` rescaling refuses `FCHEM-RUNG-SLOT-SEMANTICS`;
/// - flux frame change with unknown partial specific volumes refuses `FCHEM-ID-MISSING-AXIS`.
#[test]
fn gf_56_volume_basis_unknown_j_scalar_stress_and_unknown_partial_vol_refuse() {
    let started = Instant::now();
    let unknown_j = convert_volume_basis_scalar(&VolumeBasisScalarInput {
        quantity_kind: VolumeQuantityKind::MassDensity,
        direction: VolumeDirection::ReferenceToCurrent,
        value: 1180.0,
        volume_ratio: None,
    })
    .expect_err("unknown J must refuse");
    assert_eq!(unknown_j.code, RefusalCode::MissingAxis);

    let unknown_f = convert_stress_volume_basis(&StressConversionInput {
        from_measure: StressMeasure::FirstPiolaKirchhoff,
        to_measure: StressMeasure::Cauchy,
        stress: Mat3::IDENTITY,
        offer: StressConversionOffer::UnknownF,
    })
    .expect_err("unknown F must refuse");
    assert_eq!(unknown_f.code, RefusalCode::MissingAxis);

    let scalar_j_stress = convert_stress_volume_basis(&StressConversionInput {
        from_measure: StressMeasure::FirstPiolaKirchhoff,
        to_measure: StressMeasure::Cauchy,
        stress: Mat3::IDENTITY,
        offer: StressConversionOffer::ScalarJRescaling { j: 3.0 },
    })
    .expect_err("scalar J stress rescaling must refuse");
    assert_eq!(scalar_j_stress.code, RefusalCode::SlotSemantics);

    let unknown_vbar = convert_flux_frame(&FluxFrameConversionInput {
        from_frame: FluxFrame::Volume,
        to_frame: FluxFrame::Mass,
        mass_concentrations_kg_m3: vec![200.0, 900.0],
        fluxes_from_kg_m2_s: vec![1e-6, -1e-6],
        partial_specific_volumes_m3_kg: None,
        partial_volumes_source: None,
        molar_masses_kg_mol: None,
        polymer_species_index: None,
    })
    .expect_err("unknown partial volumes must refuse");
    assert_eq!(unknown_vbar.code, RefusalCode::MissingAxis);

    // Same-frame no-op flux conversion must refuse FCHEM-RUNG-SLOT-SEMANTICS.
    let same_frame = convert_flux_frame(&FluxFrameConversionInput {
        from_frame: FluxFrame::Mass,
        to_frame: FluxFrame::Mass,
        mass_concentrations_kg_m3: vec![200.0, 900.0],
        fluxes_from_kg_m2_s: vec![1e-6, -1e-6],
        partial_specific_volumes_m3_kg: Some(vec![1.0 / 1100.0, 1.0 / 1100.0]),
        partial_volumes_source: Some("test-vbar".to_owned()),
        molar_masses_kg_mol: None,
        polymer_species_index: None,
    })
    .expect_err("same-frame flux conversion must refuse");
    assert_eq!(same_frame.code, RefusalCode::SlotSemantics);

    // Overflowing Cauchy stress from extreme F / P must fail closed (never pass NaN asymmetry).
    let overflow_stress = convert_stress_volume_basis(&StressConversionInput {
        from_measure: StressMeasure::FirstPiolaKirchhoff,
        to_measure: StressMeasure::Cauchy,
        stress: Mat3::diag(1.0e250, 1.0e250, 1.0e250),
        offer: StressConversionOffer::DeformationGradient {
            f: Mat3::diag(1.0e-100, 1.0e-100, 1.0e-100),
            source: "extreme-det-check".to_owned(),
        },
    })
    .expect_err("overflowing Cauchy stress must fail closed");
    assert_eq!(overflow_stress.code, RefusalCode::OutOfDomain);

    // Loose volume additivity residual (5e-7 > 1e-11) must refuse fail-closed.
    let loose_vol_sum = convert_flux_frame(&FluxFrameConversionInput {
        from_frame: FluxFrame::Volume,
        to_frame: FluxFrame::Mass,
        mass_concentrations_kg_m3: vec![200.0, 900.0],
        fluxes_from_kg_m2_s: vec![1.0, -2.0 / 9.0],
        partial_specific_volumes_m3_kg: Some(vec![1.0e-3, (1.0 + 5e-7 - 0.2) / 900.0]),
        partial_volumes_source: Some("loose-vbar".to_owned()),
        molar_masses_kg_mol: None,
        polymer_species_index: None,
    })
    .expect_err("loose vol_sum residual must refuse");
    assert_eq!(loose_vol_sum.code, RefusalCode::OutOfDomain);

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.05",
            stage: "gf-56-volume".to_owned(),
            inputs: vec![("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes()))],
            outcome: "PASS",
            refusal: Some(RefusalCode::SlotSemantics.as_str()),
            extra: vec![("arm".to_owned(), json_str("gf-56-volume-basis-refusals"))],
            started,
        }
        .render(),
    );
}

/// BD-350.05 Metamorphic (1,000 seeded states): `reference -> current -> reference` volume-basis
/// conversion returns the input to `1e-12` relative with mass and energy preserved.
#[test]
fn bd_350_05_metamorphic_1000_volume_round_trip_1e12() {
    let started = Instant::now();
    let seed = master_seed(0xBD35_0005_2026_1211);
    let mut rng = Rng::new(seed);
    let cases = 1_000usize;
    let mut max_rel = 0.0_f64;

    for case in 0..cases {
        let u_j = (rng.next_u64() as f64) / (u64::MAX as f64);
        let u_v = (rng.next_u64() as f64) / (u64::MAX as f64);
        let j = 0.25 + 15.0 * u_j;
        let qk = match case % 3 {
            0 => VolumeQuantityKind::MassDensity,
            1 => VolumeQuantityKind::SpeciesConcentration,
            _ => VolumeQuantityKind::EnergyDensity,
        };
        let ref_val = if qk == VolumeQuantityKind::EnergyDensity {
            (2.0 * u_v - 1.0) * 1.0e6
        } else {
            10_f64.powf(1.0 + 4.0 * u_v)
        };
        let vr = VolumeRatioDecl {
            j,
            source: "metamorphic-swelling".to_owned(),
        };
        let cur = convert_volume_basis_scalar(&VolumeBasisScalarInput {
            quantity_kind: qk,
            direction: VolumeDirection::ReferenceToCurrent,
            value: ref_val,
            volume_ratio: Some(vr.clone()),
        })
        .unwrap()
        .converted_value;
        // Conservation check: cur * J == ref_val
        let cons_rel = (cur * j - ref_val).abs() / ref_val.abs().max(1.0);
        assert!(
            cons_rel <= 1e-12,
            "seed={seed} case={case} J={j} ref={ref_val} cur={cur} cons_rel={cons_rel:.3e} > 1e-12"
        );
        let back = convert_volume_basis_scalar(&VolumeBasisScalarInput {
            quantity_kind: qk,
            direction: VolumeDirection::CurrentToReference,
            value: cur,
            volume_ratio: Some(vr),
        })
        .unwrap()
        .converted_value;
        let rel = (back - ref_val).abs() / ref_val.abs().max(1.0);
        max_rel = max_rel.max(rel);
        assert!(
            rel <= 1e-12,
            "seed={seed} case={case} J={j} ref={ref_val} back={back} rel={rel:.3e} > 1e-12"
        );
    }

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.05",
            stage: "gf-56-volume".to_owned(),
            inputs: vec![("seed".to_owned(), format!("seed:{seed}"))],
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

fn rand_unit(rng: &mut Rng) -> f64 {
    2.0 * ((rng.next_u64() as f64) / (u64::MAX as f64)) - 1.0
}

/// BD-350.05 Property (1,000 seeded finite-strain states): `P:Ḟ = J·σ:D` holds to `1e-12` relative
/// for random orientation-preserving `F` (`det F > 0`), balanced first Piola `P = F·S`, and `Ḟ`,
/// and `P -> σ -> P` round-trips to `1e-12`.
#[test]
fn bd_350_05_property_1000_stress_power_conjugacy_1e12() {
    let started = Instant::now();
    let seed = master_seed(0xBD35_0005_9090_1211);
    let mut rng = Rng::new(seed);
    let cases = 1_000usize;
    let mut max_rel = 0.0_f64;

    for case in 0..cases {
        // Construct well-conditioned orientation-preserving F = Q * U (det F > 0).
        let axis = [rand_unit(&mut rng), rand_unit(&mut rng), rand_unit(&mut rng)];
        let angle = rand_unit(&mut rng) * std::f64::consts::PI;
        let q = Mat3::rotation_about_unit_axis(axis, angle).unwrap_or(Mat3::IDENTITY);
        let u = Mat3([
            [1.0 + 0.6 * (rand_unit(&mut rng) + 1.0), 0.35 * rand_unit(&mut rng), 0.35 * rand_unit(&mut rng)],
            [0.0, 1.0 + 0.6 * (rand_unit(&mut rng) + 1.0), 0.35 * rand_unit(&mut rng)],
            [0.0, 0.0, 1.0 + 0.6 * (rand_unit(&mut rng) + 1.0)],
        ]);
        let f = q.mat_mul(u);
        assert!(f.det() > 0.5);

        // Symmetric 2nd Piola-Kirchhoff stress S -> balanced 1st PK stress P = F * S.
        let s00 = rand_unit(&mut rng) * 1.0e6;
        let s11 = rand_unit(&mut rng) * 1.0e6;
        let s22 = rand_unit(&mut rng) * 1.0e6;
        let s01 = rand_unit(&mut rng) * 5.0e5;
        let s02 = rand_unit(&mut rng) * 5.0e5;
        let s12 = rand_unit(&mut rng) * 5.0e5;
        let s = Mat3([[s00, s01, s02], [s01, s11, s12], [s02, s12, s22]]);
        let p = f.mat_mul(s);

        let f_dot = Mat3([
            [rand_unit(&mut rng), rand_unit(&mut rng), rand_unit(&mut rng)],
            [rand_unit(&mut rng), rand_unit(&mut rng), rand_unit(&mut rng)],
            [rand_unit(&mut rng), rand_unit(&mut rng), rand_unit(&mut rng)],
        ]);

        let sigma = convert_stress_volume_basis(&StressConversionInput {
            from_measure: StressMeasure::FirstPiolaKirchhoff,
            to_measure: StressMeasure::Cauchy,
            stress: p,
            offer: StressConversionOffer::DeformationGradient {
                f,
                source: "prop-kinematics".to_owned(),
            },
        })
        .unwrap()
        .converted_stress;

        let check = check_stress_power_conjugacy(f, f_dot, p, sigma).unwrap();
        max_rel = max_rel.max(check.relative_error);
        assert!(
            check.relative_error <= 1e-12,
            "seed={seed} case={case} det(F)={} ref_power={} cur_power={} rel={:.3e} > 1e-12",
            f.det(),
            check.reference_power,
            check.current_power,
            check.relative_error
        );

        // Round-trip Cauchy -> First Piola recovers P to 1e-12.
        let p_back = convert_stress_volume_basis(&StressConversionInput {
            from_measure: StressMeasure::Cauchy,
            to_measure: StressMeasure::FirstPiolaKirchhoff,
            stress: sigma,
            offer: StressConversionOffer::DeformationGradient {
                f,
                source: "prop-kinematics".to_owned(),
            },
        })
        .unwrap()
        .converted_stress;
        let mut diff_sq = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                let d = p_back.0[i][j] - p.0[i][j];
                diff_sq += d * d;
            }
        }
        let rt_rel = diff_sq.sqrt() / p.frobenius_norm().max(1.0);
        assert!(rt_rel <= 1e-12, "seed={seed} case={case} stress round-trip rel={rt_rel:.3e}");
    }

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.05",
            stage: "gf-56-volume".to_owned(),
            inputs: vec![("seed".to_owned(), format!("seed:{seed}"))],
            outcome: "PASS",
            refusal: None,
            extra: vec![
                ("cases".to_owned(), cases.to_string()),
                ("max_power_rel_err".to_owned(), format!("{max_rel:.3e}")),
            ],
            started,
        }
        .render(),
    );
}
