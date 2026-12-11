//! BD-350.04: Mechanical §12.3 conversion rows (`E = 2G(1+ν)`, `E = 9KG/(3K+G)`, `E*(ω) = 9K*G*/(3K*+G*)`,
//! plateau → permanent equilibrium part with `0` below gel / melt), 1,000-case seeded `1e-12` consistency
//! property, and G-RUNG-53 `GF-56` mechanical arms with `PD-156`.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::claim::ChemClaim;
use fchem_claim::refusal::RefusalCode;
use fchem_claim::slot::{
    Band, CONVERSIONS_TEXT, ComplexBulkResponse, ComplexModulus, ComplexShearToYoungInput,
    Contribution, DeformationMode, ElasticBulkClosure, ElasticShearToYoungInput, GelState,
    MaterialClass, Measure, MechanicalMeasure, PlateauToEquilibriumInput, Positive, ProviderRef,
    ResponseLimit, SlotClaim, SlotConversionTable, SlotFill, SlotId, SlotRegistry, SlotSemantics,
    SlotSpec, SlotSubject, SlotValue, VolumeBasis, convert_complex_shear_to_young,
    convert_plateau_to_equilibrium, convert_shear_to_young_elastic,
};
use fs_qty::QtyAny;
use fs_qty::semantic::QuantityKind;
use std::time::Instant;
use support::{
    CheckLine, Rng, b3, json_str, make_slot_claim, make_slot_subject, master_seed,
    maybe_emit_bd350_log_line,
};

const PIN: &str = "frankensim@dca8bbb841e4f1303660983800cd6b8f6343fa16";

fn slot_spec(param: &str, semantics: &SlotSemantics) -> SlotSpec {
    let text = format!(
        "schema = \"fchem.slots.v1\"\n\n\
         [[law]]\nid = \"fs-material::visco::GeneralizedMaxwell\"\nversion = \"{PIN}\"\n\
         unit_semantics = \"Pa\"\nsource = \"frankensim\"\n\n\
         [[slot]]\nslot = \"fs-material::visco::GeneralizedMaxwell::{param}\"\n\
         consumer = \"fs-material::visco::GeneralizedMaxwell\"\n\
         consumer_version = \"{PIN}\"\nconsumer_unit_semantics = \"Pa\"\n\
         kind = \"stress\"\nsemantics = \"{}\"\n\
         mandatory_axes = []\ncheaper_nulls = []\nmonotone_maps = []\n",
        semantics.to_text()
    );
    SlotRegistry::load_str(&text)
        .expect("registry")
        .get(&SlotId::parse(&format!("fs-material::visco::GeneralizedMaxwell::{param}")).unwrap())
        .expect("spec")
        .clone()
}

fn subject(byte: u8) -> SlotSubject {
    make_slot_subject(
        [byte; 32],
        [byte.wrapping_add(1); 32],
        &format!("mech-{byte}"),
        true,
    )
}

fn stress_claim(subj: &SlotSubject, pa: f64) -> ChemClaim<SlotValue> {
    let val = SlotValue::new(
        QtyAny::new(pa, QuantityKind::Stress.expected_dims()),
        QuantityKind::Stress,
    )
    .unwrap();
    make_slot_claim(subj, "e_inf", val, true, "sr1b:gf56", 10.0)
}

/// G-RUNG-53 GF-56 shear → Young (Honest arm): `E = 3G` only in the declared incompressible limit;
/// compressible card gives `E = 9KG/(3K + G)` for its declared `K`; complex `E*(ω) = 9K*G*/(3K* + G*)`
/// yields frequency-dependent complex `ν*(ω)` across several `ω`; constant real `ν` is flagged.
#[test]
fn gf_56_shear_to_young_honest_incompressible_compressible_and_complex() {
    let started = Instant::now();
    let g = 1.0e6_f64;

    // 1. Incompressible limit: E = 3G exactly.
    let incomp = convert_shear_to_young_elastic(&ElasticShearToYoungInput {
        shear_modulus_pa: g,
        material_class: MaterialClass::IsotropicSolid,
        bulk_closure: Some(ElasticBulkClosure::IncompressibleLimit {
            source: "elastomer-incompressible-limit".to_owned(),
        }),
    })
    .expect("incompressible");
    assert!(incomp.incompressible_limit);
    assert!((incomp.young_modulus_pa - 3.0 * g).abs() <= 1e-12 * 3.0 * g);

    // 2. Compressible card with declared K: E = 9KG/(3K + G) != 3G!
    let k = 2.0e6_f64; // compressible (nu = (6-2)/(2*7) = 2/7 ~ 0.285714)
    let comp = convert_shear_to_young_elastic(&ElasticShearToYoungInput {
        shear_modulus_pa: g,
        material_class: MaterialClass::IsotropicSolid,
        bulk_closure: Some(ElasticBulkClosure::BulkModulus {
            k_pa: k,
            source: "pvt-bulk-card".to_owned(),
        }),
    })
    .expect("compressible K");
    let expected_e = (9.0 * k * g) / (3.0 * k + g);
    assert!(!comp.incompressible_limit);
    assert!(
        (comp.young_modulus_pa - expected_e).abs() <= 1e-12 * expected_e,
        "computed={} expected={expected_e}",
        comp.young_modulus_pa
    );
    assert!(
        (comp.young_modulus_pa - 3.0 * g).abs() > 0.1 * g,
        "compressible card must not silently use E = 3G"
    );
    let comp_nu = convert_shear_to_young_elastic(&ElasticShearToYoungInput {
        shear_modulus_pa: g,
        material_class: MaterialClass::IsotropicSolid,
        bulk_closure: Some(ElasticBulkClosure::PoissonRatio {
            nu: comp.effective_nu,
            source: "consistent-nu".to_owned(),
        }),
    })
    .expect("consistent nu");
    assert!(
        (comp_nu.young_modulus_pa - comp.young_modulus_pa).abs() <= 1e-12 * expected_e
    );

    // 3. Linear viscoelastic E*(ω) = 9 K*(ω) G*(ω) / (3 K*(ω) + G*(ω)) at several ω.
    let mut nu_imags = Vec::new();
    for &(omega, gp, gpp, kp, kpp) in &[
        (0.1, 1.0e6, 2.0e5, 2.5e9, 1.0e7),
        (10.0, 5.0e6, 1.8e6, 2.8e9, 4.0e7),
        (1000.0, 4.0e7, 1.5e7, 3.2e9, 8.0e7),
    ] {
        let out = convert_complex_shear_to_young(&ComplexShearToYoungInput {
            omega_rad_s: omega,
            g_star: ComplexModulus {
                storage_pa: gp,
                loss_pa: gpp,
            },
            material_class: MaterialClass::IsotropicSolid,
            bulk_response: Some(ComplexBulkResponse::MeasuredOrAuthoredBulk {
                k_star: ComplexModulus {
                    storage_pa: kp,
                    loss_pa: kpp,
                },
                source: "ultrasonic-bulk-spectrum".to_owned(),
            }),
        })
        .expect("complex E*");
        assert!(!out.constant_real_nu_flagged);
        // Cross-check exact complex algebra: (3K* + G*) E* == 9 K* G*
        let a_r = 3.0 * kp + gp;
        let a_i = 3.0 * kpp + gpp;
        let lhs_r = a_r * out.e_star.storage_pa - a_i * out.e_star.loss_pa;
        let lhs_i = a_r * out.e_star.loss_pa + a_i * out.e_star.storage_pa;
        let rhs_r = 9.0 * (kp * gp - kpp * gpp);
        let rhs_i = 9.0 * (kp * gpp + kpp * gp);
        let scale = rhs_r.hypot(rhs_i).max(1.0);
        assert!(
            (lhs_r - rhs_r).hypot(lhs_i - rhs_i) <= 1e-12 * scale,
            "omega={omega}: complex identity failed"
        );
        nu_imags.push(out.nu_star.1);
    }
    assert!(
        nu_imags.iter().any(|&im| im.abs() > 1e-9),
        "viscoelastic nu*(omega) must be complex and frequency-dependent: {nu_imags:?}"
    );

    // 3b. Extreme-magnitude Smith-scaled complex division (no overflow panic at 1e153..1e200).
    let huge_complex = convert_complex_shear_to_young(&ComplexShearToYoungInput {
        omega_rad_s: 1.0,
        g_star: ComplexModulus {
            storage_pa: 1.0e153,
            loss_pa: 0.0,
        },
        material_class: MaterialClass::IsotropicSolid,
        bulk_response: Some(ComplexBulkResponse::MeasuredOrAuthoredBulk {
            k_star: ComplexModulus {
                storage_pa: 3.0e153,
                loss_pa: 0.0,
            },
            source: "extreme-magnitude-smith-scaling-check".to_owned(),
        }),
    })
    .expect("extreme finite moduli must not panic or overflow");
    assert!(
        (huge_complex.e_star.storage_pa - 2.7e153).abs() <= 1e-12 * 2.7e153,
        "huge E*={} expected 2.7e153",
        huge_complex.e_star.storage_pa
    );
    assert!(
        (huge_complex.nu_star.0 - 0.35).abs() <= 1e-12,
        "huge nu*={} expected 0.35",
        huge_complex.nu_star.0
    );
    let huge_elastic = convert_shear_to_young_elastic(&ElasticShearToYoungInput {
        shear_modulus_pa: 1.0e200,
        material_class: MaterialClass::IsotropicSolid,
        bulk_closure: Some(ElasticBulkClosure::BulkModulus {
            k_pa: 3.0e200,
            source: "extreme-magnitude-bulk-check".to_owned(),
        }),
    })
    .expect("extreme elastic K,G must not overflow");
    assert!((huge_elastic.young_modulus_pa - 2.7e200).abs() <= 1e-12 * 2.7e200);

    // Constant real nu assumption MUST be flagged.
    let flagged = convert_complex_shear_to_young(&ComplexShearToYoungInput {
        omega_rad_s: 10.0,
        g_star: ComplexModulus {
            storage_pa: 5.0e6,
            loss_pa: 1.0e6,
        },
        material_class: MaterialClass::IsotropicSolid,
        bulk_response: Some(ComplexBulkResponse::ConstantRealNuAssumption {
            nu: 0.45,
            source: "declared-constant-nu-assumption".to_owned(),
        }),
    })
    .expect("flagged constant nu");
    assert!(flagged.constant_real_nu_flagged);
    assert!((flagged.e_star.storage_pa - 2.9 * 5.0e6).abs() < 1e-6);

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.04",
            stage: "gf-56-mechanical".to_owned(),
            inputs: vec![("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes()))],
            outcome: "PASS",
            refusal: None,
            extra: vec![
                ("arm".to_owned(), json_str("gf-56-shear-to-young-honest")),
                ("row".to_owned(), json_str("shear-to-young-elastic")),
            ],
            started,
        }
        .render(),
    );
}

/// G-RUNG-53 GF-56 shear → Young (Negative/Refusal checks): missing `ν`/`K` refuses
/// `FCHEM-ID-MISSING-AXIS`; anisotropic and cellular cards refuse `FCHEM-RUNG-SLOT-SEMANTICS`;
/// complex `G*(ω) → E*(ω)` without bulk response or `ν` assumption refuses `FCHEM-ID-MISSING-AXIS`.
#[test]
fn gf_56_shear_to_young_missing_axis_and_anisotropic_refuse() {
    let started = Instant::now();
    let missing_axis = convert_shear_to_young_elastic(&ElasticShearToYoungInput {
        shear_modulus_pa: 1.0e6,
        material_class: MaterialClass::IsotropicSolid,
        bulk_closure: None,
    })
    .expect_err("missing nu/K must refuse");
    assert_eq!(missing_axis.code, RefusalCode::MissingAxis);
    assert_eq!(missing_axis.code.as_str(), "FCHEM-ID-MISSING-AXIS");

    for bad_class in [MaterialClass::Anisotropic, MaterialClass::Cellular] {
        let refused = convert_shear_to_young_elastic(&ElasticShearToYoungInput {
            shear_modulus_pa: 1.0e6,
            material_class: bad_class,
            bulk_closure: Some(ElasticBulkClosure::PoissonRatio {
                nu: 0.35,
                source: "card".to_owned(),
            }),
        })
        .expect_err("anisotropic/cellular must refuse");
        assert_eq!(refused.code, RefusalCode::SlotSemantics);
    }

    let missing_complex_bulk = convert_complex_shear_to_young(&ComplexShearToYoungInput {
        omega_rad_s: 1.0,
        g_star: ComplexModulus {
            storage_pa: 1.0e6,
            loss_pa: 1.0e5,
        },
        material_class: MaterialClass::IsotropicSolid,
        bulk_response: None,
    })
    .expect_err("missing bulk response and nu assumption must refuse");
    assert_eq!(missing_complex_bulk.code, RefusalCode::MissingAxis);

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.04",
            stage: "gf-56-mechanical".to_owned(),
            inputs: vec![("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes()))],
            outcome: "PASS",
            refusal: Some(RefusalCode::MissingAxis.as_str()),
            extra: vec![(
                "arm".to_owned(),
                json_str("gf-56-shear-to-young-refusals"),
            )],
            started,
        }
        .render(),
    );
}

/// BD-350.04 Property (1,000 seeded compressible isotropic cards): `E = 2G(1 + ν)` and
/// `E = 9KG/(3K + G)` agree to `1e-12` relative whenever `K = 2G(1 + ν) / (3(1 - 2ν))`.
#[test]
fn bd_350_04_property_1000_random_compressible_cards_nu_and_k_agree_1e12() {
    let started = Instant::now();
    let seed = master_seed(0xBD35_0004_2026_1211);
    let mut rng = Rng::new(seed);
    let cases = 1_000usize;
    for case in 0..cases {
        let u_g = (rng.next_u64() as f64) / (u64::MAX as f64);
        let u_nu = (rng.next_u64() as f64) / (u64::MAX as f64);
        let g = 10_f64.powf(3.0 + 7.0 * u_g); // 1e3 .. 1e10 Pa
        let nu = -0.95 + 1.44 * u_nu; // (-0.95, 0.49)
        let k = (2.0 * g * (1.0 + nu)) / (3.0 * (1.0 - 2.0 * nu));
        let e_nu = convert_shear_to_young_elastic(&ElasticShearToYoungInput {
            shear_modulus_pa: g,
            material_class: MaterialClass::IsotropicSolid,
            bulk_closure: Some(ElasticBulkClosure::PoissonRatio {
                nu,
                source: "prop-nu".to_owned(),
            }),
        })
        .unwrap()
        .young_modulus_pa;
        let e_k = convert_shear_to_young_elastic(&ElasticShearToYoungInput {
            shear_modulus_pa: g,
            material_class: MaterialClass::IsotropicSolid,
            bulk_closure: Some(ElasticBulkClosure::BulkModulus {
                k_pa: k,
                source: "prop-k".to_owned(),
            }),
        })
        .unwrap()
        .young_modulus_pa;
        let rel = (e_nu - e_k).abs() / e_nu.abs().max(1.0);
        assert!(
            rel <= 1e-12,
            "seed={seed} case={case} G={g} nu={nu} K={k} E_nu={e_nu} E_k={e_k} rel={rel:.3e} > 1e-12"
        );
    }

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.04",
            stage: "gf-56-mechanical".to_owned(),
            inputs: vec![("seed".to_owned(), format!("seed:{seed}"))],
            outcome: "PASS",
            refusal: None,
            extra: vec![("cases".to_owned(), cases.to_string())],
            started,
        }
        .render(),
    );
}

/// G-RUNG-53 GF-56 plateau / melt (Planted arm — `PD-156`):
/// (a) SR1b's `G_N` plateau bracket written directly to `GeneralizedMaxwell::e_inf` without conversion
///     refuses `FCHEM-RUNG-SLOT-SEMANTICS` at admission;
/// (b) a melt's entanglement plateau written as a nonzero `e_inf` fails the equilibrium-part rule!
#[test]
fn gf_56_plateau_melt_planted_pd156_fails() {
    let started = Instant::now();
    let table = SlotConversionTable::load_default().unwrap();
    let e_inf_sem = SlotSemantics::Mechanical(MechanicalMeasure {
        measure: Measure::Young,
        mode: DeformationMode::Tension,
        volume_basis: VolumeBasis::Reference,
        prestate: None,
        limit: ResponseLimit::Equilibrium,
        contribution: Contribution::Permanent,
    });
    let plateau_sem = SlotSemantics::Mechanical(MechanicalMeasure {
        measure: Measure::Shear,
        mode: DeformationMode::Shear,
        volume_basis: VolumeBasis::Reference,
        prestate: None,
        limit: ResponseLimit::Plateau {
            omega: Band::new(0.1, 10.0).unwrap(),
            temperature_k: Positive::new(296.0).unwrap(),
        },
        contribution: Contribution::Total,
    });
    let spec_e_inf = slot_spec("e_inf", &e_inf_sem);
    let subj = subject(7);
    let fill = SlotFill {
        subject: subj.clone(),
        claim: stress_claim(&subj, 5.0e5),
        anchor: None,
        provider: ProviderRef::new("fchem-rung-network", "PlateauBracket", "mc-sr1b", "1").unwrap(),
        offered: plateau_sem,
        rank_validity: None,
        calibration: None,
    };
    let refused = SlotClaim::admit_or_refuse(&spec_e_inf, fill, &table, None)
        .expect_err("PD-156 plant: G_N written directly to e_inf without conversion must fail!");
    assert_eq!(refused.code, RefusalCode::SlotSemantics);

    // Planted melt defect: claiming a melt's nonzero entanglement plateau (5e5 Pa) as nonzero e_inf.
    let melt_plateau_pa = 5.0e5;
    let honest_melt = convert_plateau_to_equilibrium(&PlateauToEquilibriumInput {
        gel_state: GelState::UncrosslinkedMelt {
            plateau_g_n_pa: melt_plateau_pa,
        },
    })
    .unwrap();
    let planted_melt_e_inf = 3.0 * melt_plateau_pa; // PD-156 defect!
    assert_ne!(
        planted_melt_e_inf, honest_melt.equilibrium_permanent_g_pa,
        "PD-156 plant must disagree with honest melt e_inf == 0"
    );
    assert_eq!(honest_melt.equilibrium_permanent_g_pa, 0.0);

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.04",
            stage: "gf-56-mechanical".to_owned(),
            inputs: vec![("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes()))],
            outcome: "PASS",
            refusal: Some(RefusalCode::SlotSemantics.as_str()),
            extra: vec![
                ("arm".to_owned(), json_str("gf-56-plateau-melt-planted-pd156")),
                ("row".to_owned(), json_str("plateau-to-equilibrium")),
            ],
            started,
        }
        .render(),
    );
}

/// G-RUNG-53 GF-56 plateau / melt (Honest control):
/// - Uncrosslinked melt and below-gel (`p <= p_c`) yield `equilibrium_permanent_g_pa == 0.0` (so `e_inf = 0`);
/// - Above gel (`p > p_c`) carries ONLY `permanent_network + trapped_entanglement`, routing temporary
///   entanglements strictly into relaxing Prony branches.
#[test]
fn gf_56_plateau_melt_honest_melt_zero_and_above_gel_permanent_only() {
    let started = Instant::now();
    // 1. Uncrosslinked melt: e_inf == 0 exactly.
    let melt = convert_plateau_to_equilibrium(&PlateauToEquilibriumInput {
        gel_state: GelState::UncrosslinkedMelt {
            plateau_g_n_pa: 4.5e5,
        },
    })
    .expect("honest melt");
    assert_eq!(melt.equilibrium_permanent_g_pa, 0.0);
    assert_eq!(melt.relaxing_prony_g_pa, 4.5e5);
    let melt_e_inf = convert_shear_to_young_elastic(&ElasticShearToYoungInput {
        shear_modulus_pa: melt.equilibrium_permanent_g_pa,
        material_class: MaterialClass::IsotropicSolid,
        bulk_closure: Some(ElasticBulkClosure::IncompressibleLimit {
            source: "melt-e-inf".to_owned(),
        }),
    })
    .unwrap();
    assert_eq!(melt_e_inf.young_modulus_pa, 0.0);

    // 2. Below gel: equilibrium part == 0 exactly.
    let pre_gel = convert_plateau_to_equilibrium(&PlateauToEquilibriumInput {
        gel_state: GelState::BelowGel {
            conversion_p: 0.55,
            gel_point_p_c: 0.6388,
            plateau_g_n_pa: 2.0e5,
        },
    })
    .expect("honest below-gel");
    assert_eq!(pre_gel.equilibrium_permanent_g_pa, 0.0);
    assert_eq!(pre_gel.relaxing_prony_g_pa, 2.0e5);

    // 3. Above gel: permanent + trapped only; temporary goes to Prony branches.
    let above_gel = convert_plateau_to_equilibrium(&PlateauToEquilibriumInput {
        gel_state: GelState::AboveGel {
            conversion_p: 0.92,
            gel_point_p_c: 0.6388,
            permanent_network_pa: 1.8e5,
            trapped_entanglement_pa: 0.4e5,
            temporary_entanglement_pa: 1.2e5,
            trapping_model: "Langley-Te-section-15.2".to_owned(),
        },
    })
    .expect("honest above-gel");
    assert!((above_gel.equilibrium_permanent_g_pa - 2.2e5).abs() < 1e-9);
    assert!((above_gel.relaxing_prony_g_pa - 1.2e5).abs() < 1e-9);

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.04",
            stage: "gf-56-mechanical".to_owned(),
            inputs: vec![("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes()))],
            outcome: "PASS",
            refusal: None,
            extra: vec![
                ("arm".to_owned(), json_str("gf-56-plateau-melt-honest")),
                ("row".to_owned(), json_str("plateau-to-equilibrium")),
            ],
            started,
        }
        .render(),
    );
}
