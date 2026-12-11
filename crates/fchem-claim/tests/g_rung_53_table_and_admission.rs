//! BD-350.02 & BD-350.03: §12.3 conversion table held as data (order-independent digest over 1,000
//! seeded permutations) and slot admission fill rule (equal semantics or registered conversion, else
//! `FCHEM-RUNG-SLOT-SEMANTICS`; 1,000-case seeded property over random equal-unit unequal-semantics pairs).

#![forbid(unsafe_code)]

mod support;

use fchem_claim::claim::{ChemClaim, EstimatedDeclaration};
use fchem_claim::refs::MobileSpeciesInventoryRef;
use fchem_claim::refusal::RefusalCode;
use fchem_claim::slot::{
    AxisId, Band, CONVERSIONS_TEXT, ConcentrationBasis, Contribution, ConversionDiscrepancy,
    ConversionInvocation, ConversionLawId, DeformationMode, DiffusionKind, DiffusionSpec,
    ElasticBulkClosure, ElasticShearToYoungInput, FluxFrame, FluxFrameConversionInput,
    FractionInterval, Label,
    MaterialClass, Measure, MechanicalMeasure, Positive, Prestate, ProviderRef,
    REQUIRED_SOURCE_RESERVOIRS, ResponseLimit, SlotClaim, SlotConversionTable, SlotFill, SlotId,
    SlotRegistry, SlotSemantics, SlotSpec, SlotSubject, SlotValue, SourceSpec, VolumeBasis,
};
use fs_evidence::Color;
use fs_qty::QtyAny;
use fs_qty::semantic::QuantityKind;
use std::time::Instant;
use support::{
    CheckLine, Rng, b3, json_str, make_slot_claim, make_slot_subject, master_seed,
    maybe_emit_bd350_log_line,
};

const PIN: &str = "frankensim@dca8bbb841e4f1303660983800cd6b8f6343fa16";

fn subject(byte: u8, with_checkpoint: bool) -> SlotSubject {
    make_slot_subject(
        [byte; 32],
        [byte.wrapping_add(1); 32],
        &format!("batch-{byte}"),
        with_checkpoint,
    )
}

fn provider() -> ProviderRef {
    ProviderRef::new("fchem-rung-sr1b", "ModulusBracket", "mc-sr1b", "1").expect("provider")
}

fn make_claim(subj: &SlotSubject, value: SlotValue, in_domain: bool) -> ChemClaim<SlotValue> {
    make_slot_claim(subj, "modulus_test", value, in_domain, "sr1b:test", 100.0)
}

fn single_slot_spec(param: &str, kind: &str, semantics: &SlotSemantics, state_sensitive: bool) -> SlotSpec {
    let state_lines = if state_sensitive {
        ""
    } else {
        "state_sensitive = false\nstate_independence = \"test fixture\"\n"
    };
    let text = format!(
        "schema = \"fchem.slots.v1\"\n\n\
         [[law]]\nid = \"fs-material::visco::GeneralizedMaxwell\"\nversion = \"{PIN}\"\n\
         unit_semantics = \"Pa\"\nsource = \"test\"\n\n\
         [[slot]]\nslot = \"fs-material::visco::GeneralizedMaxwell::{param}\"\n\
         consumer = \"fs-material::visco::GeneralizedMaxwell\"\n\
         consumer_version = \"{PIN}\"\nconsumer_unit_semantics = \"Pa\"\n\
         kind = \"{kind}\"\nsemantics = \"{}\"\n{state_lines}\
         mandatory_axes = []\ncheaper_nulls = []\nmonotone_maps = []\n",
        semantics.to_text()
    );
    let reg = SlotRegistry::load_str(&text).expect("valid fixture registry");
    reg.get(&SlotId::parse(&format!("fs-material::visco::GeneralizedMaxwell::{param}")).unwrap())
        .expect("slot")
        .clone()
}

/// BD-350.02: All 10 §12.3 rows load with assumptions, must_declare, discrepancy, refusal conditions,
/// and all six source reservoirs; 1,000 random row permutations yield the exact same table digest.
#[test]
fn bd_350_02_conversion_table_ten_rows_and_1000_random_permutations_digest_invariant() {
    let started = Instant::now();
    let table = SlotConversionTable::load_default().expect("checked-in conversion table");
    assert_eq!(table.len(), 10);
    let inv = table.get(ConversionLawId::InventoryToSourceFlux).unwrap();
    for r in REQUIRED_SOURCE_RESERVOIRS {
        assert!(inv.reservoirs().iter().any(|x| x == r), "missing {r}");
    }

    // Split canonical text into header + 10 `[[conversion]]` blocks and permute 1,000 times.
    let canonical = table.to_text();
    let parts: Vec<&str> = canonical.split("\n[[conversion]]\n").collect();
    assert_eq!(parts.len(), 11, "header + 10 conversion blocks");
    let header = parts[0];
    let blocks: Vec<String> = parts[1..]
        .iter()
        .map(|b| format!("\n[[conversion]]\n{b}"))
        .collect();

    let seed = master_seed(0xBD35_0002_2026_1211);
    let mut rng = Rng::new(seed);
    let cases = 1_000usize;
    for case in 0..cases {
        let mut order: Vec<usize> = (0..blocks.len()).collect();
        for i in (1..order.len()).rev() {
            let j = rng.below((i + 1) as u64) as usize;
            order.swap(i, j);
        }
        let mut permuted = String::from(header);
        for &idx in &order {
            permuted.push_str(&blocks[idx]);
        }
        let loaded = SlotConversionTable::load_str(&permuted).unwrap_or_else(|e| {
            panic!("seed={seed} case={case} order={order:?} failed to load: {e}")
        });
        assert_eq!(
            loaded.digest(),
            table.digest(),
            "seed={seed} case={case} order={order:?} digest mismatch: got={} expected={}",
            loaded.digest_b3(),
            table.digest_b3()
        );
    }

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.02",
            stage: "conversion-table".to_owned(),
            inputs: vec![
                ("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes())),
                ("seed".to_owned(), format!("seed:{seed}")),
            ],
            outcome: "PASS",
            refusal: None,
            extra: vec![
                ("row_count".to_owned(), table.len().to_string()),
                ("table_digest".to_owned(), json_str(&table.digest_b3())),
                ("permutation_cases".to_owned(), cases.to_string()),
            ],
            started,
        }
        .render(),
    );
}

/// BD-350.03: Equal semantics passes, registered conversion passes carrying discrepancy with NO
/// upgraded grant and NO positive colour, unregistered pair refuses `FCHEM-RUNG-SLOT-SEMANTICS`
/// as a `SlotRefusal` value, missing checkpoint refuses `FCHEM-ID-STATE-REQUIRED`, and out-of-domain
/// refuses `FCHEM-RUNG-OUT-OF-DOMAIN`.
#[test]
fn bd_350_03_admission_equal_converted_and_unregistered_refusal() {
    let started = Instant::now();
    let table = SlotConversionTable::load_default().unwrap();
    let shear_eq = SlotSemantics::Mechanical(MechanicalMeasure {
        measure: Measure::Shear,
        mode: DeformationMode::Shear,
        volume_basis: VolumeBasis::Reference,
        prestate: None,
        limit: ResponseLimit::Equilibrium,
        contribution: Contribution::Permanent,
    });
    let young_eq = SlotSemantics::Mechanical(MechanicalMeasure {
        measure: Measure::Young,
        mode: DeformationMode::Tension,
        volume_basis: VolumeBasis::Reference,
        prestate: None,
        limit: ResponseLimit::Equilibrium,
        contribution: Contribution::Permanent,
    });
    let spec_young = single_slot_spec("e_inf", "stress", &young_eq, true);
    let subj = subject(1, true);
    let stress_val = |v: f64| {
        SlotValue::new(
            QtyAny::new(v, QuantityKind::Stress.expected_dims()),
            QuantityKind::Stress,
        )
        .unwrap()
    };

    // 1. Equal semantics -> admitted directly.
    let fill_eq = SlotFill {
        subject: subj.clone(),
        claim: make_claim(&subj, stress_val(300_000.0), true),
        anchor: None,
        provider: provider(),
        offered: young_eq.clone(),
        rank_validity: None,
        calibration: None,
    };
    let admitted_eq =
        SlotClaim::admit_with_conversion(&spec_young, fill_eq, &table, None).expect("equal passes");
    assert!(admitted_eq.conversion().is_none());
    assert!(admitted_eq.claim().grants().is_none());

    // 2. Unequal semantics WITH registered conversion -> admitted with conversion metadata, NO grant, Estimated colour.
    let g_val = 100_000.0;
    let fill_conv = SlotFill {
        subject: subj.clone(),
        claim: make_claim(&subj, stress_val(g_val), true),
        anchor: None,
        provider: provider(),
        offered: shear_eq.clone(),
        rank_validity: None,
        calibration: None,
    };
    let inv = ConversionInvocation::ShearToYoungElastic(ElasticShearToYoungInput {
        shear_modulus_pa: g_val,
        material_class: MaterialClass::IsotropicSolid,
        bulk_closure: Some(ElasticBulkClosure::PoissonRatio {
            nu: 0.4,
            source: "ultrasonic-test".to_owned(),
        }),
    });
    let admitted_conv =
        SlotClaim::admit_with_conversion(&spec_young, fill_conv, &table, Some(inv))
            .expect("registered conversion passes");
    assert!((admitted_conv.value().value() - 280_000.0).abs() < 1e-9);
    let applied = admitted_conv.conversion().expect("conversion recorded");
    assert_eq!(applied.law_id(), ConversionLawId::ShearToYoungElastic);
    assert_eq!(applied.discrepancy(), &ConversionDiscrepancy::ZeroExactIdentity);
    assert!(
        admitted_conv.claim().grants().is_none(),
        "conversion must never upgrade or mint a grant (INV-CLM-03)"
    );
    assert!(
        matches!(
            admitted_conv
                .claim()
                .declared()
                .map(EstimatedDeclaration::colour),
            Some(Color::Estimated { .. })
        ),
        "conversion must keep Estimated colour only (CGR-03)"
    );

    // 3. Unequal semantics WITHOUT conversion -> refuses FCHEM-RUNG-SLOT-SEMANTICS as SlotRefusal.
    let fill_unreg = SlotFill {
        subject: subj.clone(),
        claim: make_claim(&subj, stress_val(g_val), true),
        anchor: None,
        provider: provider(),
        offered: shear_eq.clone(),
        rank_validity: None,
        calibration: None,
    };
    let refused_val = SlotClaim::admit_or_refuse(&spec_young, fill_unreg, &table, None)
        .expect_err("unconverted shear -> young must refuse");
    assert_eq!(refused_val.code, RefusalCode::SlotSemantics);

    // 4. Reverse Current -> Reference tangent modulus must refuse (forward push-forward only).
    let pre = Prestate {
        predeformation: Label::new("swollen-film").unwrap(),
        prestress: Label::new("biaxial-pi").unwrap(),
        constraint: Label::new("undrained-isochoric").unwrap(),
    };
    let ref_pre = SlotSemantics::Mechanical(MechanicalMeasure {
        measure: Measure::Shear,
        mode: DeformationMode::Shear,
        volume_basis: VolumeBasis::Reference,
        prestate: Some(pre.clone()),
        limit: ResponseLimit::Equilibrium,
        contribution: Contribution::Permanent,
    });
    let cur_pre = SlotSemantics::Mechanical(MechanicalMeasure {
        measure: Measure::Shear,
        mode: DeformationMode::Shear,
        volume_basis: VolumeBasis::Current,
        prestate: Some(pre),
        limit: ResponseLimit::Equilibrium,
        contribution: Contribution::Permanent,
    });
    assert!(
        table
            .lookup(&ref_pre, &cur_pre)
            .is_some_and(|l| l.id() == ConversionLawId::VolumeBasisTangentModulus)
    );
    assert!(
        table.lookup(&cur_pre, &ref_pre).is_none(),
        "reverse Current -> Reference tangent modulus must not match forward push-forward row"
    );

    // 5. FluxFrameChange admission enforces exact frame alignment and claim-value match.
    let diff_vol = SlotSemantics::Diffusion(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Volume,
            ConcentrationBasis::MassPerCurrentVolume,
            vec![
                AxisId::new("T").unwrap(),
                AxisId::new("c").unwrap(),
                AxisId::new("state").unwrap(),
            ],
        )
        .unwrap(),
    );
    let diff_mass = SlotSemantics::Diffusion(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Mass,
            ConcentrationBasis::MassPerCurrentVolume,
            vec![
                AxisId::new("T").unwrap(),
                AxisId::new("c").unwrap(),
                AxisId::new("state").unwrap(),
            ],
        )
        .unwrap(),
    );
    let spec_mass = single_slot_spec("j_mass", "diffusivity", &diff_mass, true);
    let flux_val = |v: f64| {
        SlotValue::new(
            QtyAny::new(v, QuantityKind::Diffusivity.expected_dims()),
            QuantityKind::Diffusivity,
        )
        .unwrap()
    };
    let forged_flux_fill = SlotFill {
        subject: subj.clone(),
        claim: make_claim(&subj, flux_val(1.0e-6), true),
        anchor: None,
        provider: provider(),
        offered: diff_vol.clone(),
        rank_validity: None,
        calibration: None,
    };
    let forged_frame = SlotClaim::admit_with_conversion(
        &spec_mass,
        forged_flux_fill,
        &table,
        Some(ConversionInvocation::FluxFrameChange {
            input: FluxFrameConversionInput {
                from_frame: FluxFrame::Mass,
                to_frame: FluxFrame::Mass,
                mass_concentrations_kg_m3: vec![200.0, 900.0],
                fluxes_from_kg_m2_s: vec![99.0, -99.0],
                partial_specific_volumes_m3_kg: Some(vec![1.0 / 1100.0, 1.0 / 1100.0]),
                partial_volumes_source: Some("forged".to_owned()),
                molar_masses_kg_mol: None,
                polymer_species_index: None,
            },
            species_index: 0,
        }),
    )
    .expect_err("forged FluxFrameChange frames/values must refuse");
    assert_eq!(forged_frame.code, RefusalCode::SlotSemantics);

    // 6. SlotRegistry::load_str accepts valid `offered_semantics` + `conversion` on [[admission]]
    //    and refuses incompatible ones (exact schema parity with `xtask check-slots`).
    let reg_with_conv = format!(
        "schema = \"fchem.slots.v1\"\n\
         \n[[law]]\nid = \"fs-material::visco::GeneralizedMaxwell\"\nversion = \"frankensim@dca8bbb841e4f1303660983800cd6b8f6343fa16\"\n\
         unit_semantics = \"stress\"\nsource = \"test\"\n\
         \n[[slot]]\nslot = \"fs-material::visco::GeneralizedMaxwell::e_inf\"\n\
         consumer = \"fs-material::visco::GeneralizedMaxwell\"\n\
         consumer_version = \"frankensim@dca8bbb841e4f1303660983800cd6b8f6343fa16\"\n\
         consumer_unit_semantics = \"stress\"\nkind = \"stress\"\n\
         semantics = \"{}\"\nstate_sensitive = true\n\
         mandatory_axes = []\ncheaper_nulls = []\nmonotone_maps = []\n\
         \n[[admission]]\nslot = \"fs-material::visco::GeneralizedMaxwell::e_inf\"\n\
         rung = \"fchem-rung-toy\"\noutput = \"ToyOutput\"\nmethod_card = \"mc-toy\"\n\
         version = \"1\"\nverdicts = [\"pending\"]\n\
         offered_semantics = \"{}\"\nconversion = \"shear-to-young-elastic\"\n",
        young_eq.to_text(),
        shear_eq.to_text(),
    );
    let loaded = SlotRegistry::load_str(&reg_with_conv).expect("SlotRegistry loads admission with conversion");
    let reloaded = SlotRegistry::load_str(loaded.to_text()).expect("canonical round-trip");
    assert_eq!(loaded.digest(), reloaded.digest());
    let bad_reg_with_conv = reg_with_conv.replace(
        "conversion = \"shear-to-young-elastic\"",
        "conversion = \"flux-frame-change\"",
    );
    assert_eq!(
        SlotRegistry::load_str(&bad_reg_with_conv).expect_err("wrong conversion must refuse").code,
        RefusalCode::SlotSemantics
    );
    assert_eq!(refused_val.slot, *spec_young.slot());
    assert!(!refused_val.deciding_measurement.is_empty());

    // 4. State-sensitive slot with None subject still refuses FCHEM-ID-STATE-REQUIRED.
    let no_cp = subject(2, false);
    let fill_no_cp = SlotFill {
        subject: no_cp.clone(),
        claim: make_claim(&no_cp, stress_val(300_000.0), true),
        anchor: None,
        provider: provider(),
        offered: young_eq.clone(),
        rank_validity: None,
        calibration: None,
    };
    let refused_state =
        SlotClaim::admit_with_conversion(&spec_young, fill_no_cp, &table, None).unwrap_err();
    assert_eq!(refused_state.code, RefusalCode::StateRequired);

    // 5. Out-of-domain input refuses FCHEM-RUNG-OUT-OF-DOMAIN (INV-RUNG-03).
    let fill_ood = SlotFill {
        subject: subj.clone(),
        claim: make_claim(&subj, stress_val(300_000.0), false),
        anchor: None,
        provider: provider(),
        offered: young_eq.clone(),
        rank_validity: None,
        calibration: None,
    };
    let refused_ood =
        SlotClaim::admit_with_conversion(&spec_young, fill_ood, &table, None).unwrap_err();
    assert_eq!(refused_ood.code, RefusalCode::OutOfDomain);

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.03",
            stage: "slot-fill".to_owned(),
            inputs: vec![("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes()))],
            outcome: "PASS",
            refusal: Some(refused_val.code.as_str()),
            extra: vec![
                ("offered".to_owned(), json_str(&shear_eq.to_text())),
                ("slot_semantics".to_owned(), json_str(&young_eq.to_text())),
            ],
            started,
        }
        .render(),
    );
}

fn random_semantics(rng: &mut Rng) -> SlotSemantics {
    match rng.below(4) {
        0 => {
            let measure = Measure::ALL[rng.below(Measure::ALL.len() as u64) as usize];
            let mode = DeformationMode::ALL[rng.below(DeformationMode::ALL.len() as u64) as usize];
            let volume_basis =
                VolumeBasis::ALL[rng.below(VolumeBasis::ALL.len() as u64) as usize];
            let prestate = if rng.chance(35) {
                Some(Prestate {
                    predeformation: Label::new(&format!("F0_{}", rng.below(4))).unwrap(),
                    prestress: Label::new(&format!("S0_{}", rng.below(4))).unwrap(),
                    constraint: Label::new(&format!("C_{}", rng.below(3))).unwrap(),
                })
            } else {
                None
            };
            let limit = match rng.below(5) {
                0 => ResponseLimit::Equilibrium,
                1 => ResponseLimit::Instantaneous,
                2 => ResponseLimit::Plateau {
                    omega: Band::new(0.1, 10.0).unwrap(),
                    temperature_k: Positive::new(296.0 + (rng.below(3) as f64)).unwrap(),
                },
                3 => ResponseLimit::AtFrequency {
                    omega: Positive::new(1.0 + (rng.below(4) as f64)).unwrap(),
                },
                _ => ResponseLimit::AtTime {
                    t_s: Positive::new(10.0 + (rng.below(4) as f64)).unwrap(),
                },
            };
            let contribution =
                Contribution::ALL[rng.below(Contribution::ALL.len() as u64) as usize];
            SlotSemantics::Mechanical(MechanicalMeasure {
                measure,
                mode,
                volume_basis,
                prestate,
                limit,
                contribution,
            })
        }
        1 => {
            let kind = DiffusionKind::ALL[rng.below(DiffusionKind::ALL.len() as u64) as usize];
            let frame = FluxFrame::ALL[rng.below(FluxFrame::ALL.len() as u64) as usize];
            let basis =
                ConcentrationBasis::ALL[rng.below(ConcentrationBasis::ALL.len() as u64) as usize];
            let mut axes = vec![
                AxisId::new("T").unwrap(),
                AxisId::new("c").unwrap(),
                AxisId::new("state").unwrap(),
            ];
            if rng.chance(30) {
                axes.push(AxisId::new("RH").unwrap());
            }
            SlotSemantics::Diffusion(DiffusionSpec::new(kind, frame, basis, axes).unwrap())
        }
        2 => {
            let b = (rng.below(8) + 1) as u8;
            let sol_total = if rng.chance(50) {
                Some(FractionInterval::new(0.01, 0.05 + 0.01 * (b as f64)).unwrap())
            } else {
                None
            };
            SlotSemantics::Source(SourceSpec {
                inventory: MobileSpeciesInventoryRef::from_full_bytes([b; 32]),
                chemical_sol_total: sol_total,
            })
        }
        _ => SlotSemantics::Scalar,
    }
}

/// BD-350.03 Property (1,000 seeded random pairs): over random pairs of unequal `SlotSemantics`
/// across all four §12.2 variants with equal `fs-qty` units (`QuantityKind::Stress`) excluding
/// pairs registered in `slot_conversions.toml`, admission ALWAYS refuses `FCHEM-RUNG-SLOT-SEMANTICS`.
#[test]
fn bd_350_03_property_1000_random_unequal_semantics_equal_units_always_refuse() {
    let started = Instant::now();
    let table = SlotConversionTable::load_default().unwrap();
    let seed = master_seed(0xBD35_0003_2026_1211);
    let mut rng = Rng::new(seed);
    let subj = subject(5, true);
    let val = SlotValue::new(
        QtyAny::new(100_000.0, QuantityKind::Stress.expected_dims()),
        QuantityKind::Stress,
    )
    .unwrap();
    let claim = make_claim(&subj, val, true);

    let target_cases = 1_000usize;
    let mut tested = 0usize;
    let mut attempts = 0usize;
    while tested < target_cases {
        attempts += 1;
        assert!(attempts < 50_000, "generator failed to find 1,000 unregistered pairs");
        let offered = random_semantics(&mut rng);
        let slot_sem = random_semantics(&mut rng);
        if offered == slot_sem || !table.lookup_all(&offered, &slot_sem).is_empty() {
            continue;
        }
        let spec = single_slot_spec("prop_slot", "stress", &slot_sem, true);
        let fill = SlotFill {
            subject: subj.clone(),
            claim: claim.clone(),
            anchor: None,
            provider: provider(),
            offered: offered.clone(),
            rank_validity: None,
            calibration: None,
        };
        let res = SlotClaim::admit_or_refuse(&spec, fill, &table, None);
        match res {
            Err(r) if r.code == RefusalCode::SlotSemantics => {}
            other => panic!(
                "seed={seed} case={tested} offered={offered} slot={slot_sem} expected FCHEM-RUNG-SLOT-SEMANTICS, got {other:?}"
            ),
        }
        tested += 1;
    }

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.03",
            stage: "slot-fill".to_owned(),
            inputs: vec![
                ("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes())),
                ("seed".to_owned(), format!("seed:{seed}")),
            ],
            outcome: "PASS",
            refusal: Some(RefusalCode::SlotSemantics.as_str()),
            extra: vec![("cases_refused".to_owned(), tested.to_string())],
            started,
        }
        .render(),
    );
}
