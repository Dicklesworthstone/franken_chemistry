//! BD-350.07 & BD-350.09:
//! - Dilute self `D*` → Fick `D` (explicit dilute bound, `+∞` discrepancy);
//! - Finite-loading self `D*` → Fick `D` refusal (`PD-151`, `FCHEM-RUNG-DIFFUSION-KIND`) across 1,000
//!   seeded random finite-loading claims, plus spinodal `Γ <= 0` guard (`FCHEM-RUNG-SPINODAL-UNREGULARIZED`);
//! - Source-flux refusals: scalar `w_sol` point flux (`FCHEM-RUNG-SOURCE-UNRESOLVED`) and unbooked change
//!   across all six §12.3 reservoirs including `counterface` (`FCHEM-DUR-TRANSITION-UNDECLARED`);
//! - `BD-350.09` close-out gate-record schema & stale-binding validator (`G-RUNG-53` + `G-RUNG-09`
//!   in BD-063 form, `INV-WEDGE-04`-safe verified `execution_input_digest` binding).

#![forbid(unsafe_code)]

mod support;

use fchem_claim::claim::ChemClaim;
use fchem_claim::refusal::RefusalCode;
use fchem_claim::slot::{
    AxisId, BookedReaction, BookedTransfer, CONVERSIONS_TEXT, ConcentrationBasis,
    ConversionDiscrepancy, ConversionInvocation, DiffusionKind, DiffusionSpec,
    DiluteDiffusionInput, FiniteLoadingDiffusionInput, FluxFrame, ProviderRef, ReservoirAmounts,
    SlotClaim, SlotConversionTable, SlotFill, SlotId, SlotRegistry, SlotSemantics, SlotSpec,
    SlotSubject, SlotValue, SourceOffer, SourceReservoir, SpeciesAmountBalance,
    convert_inventory_to_source_flux, convert_self_to_fick_dilute,
    convert_self_to_fick_finite_loading,
};
use fs_qty::QtyAny;
use fs_qty::semantic::QuantityKind;
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::{
    CheckLine, Rng, b3, json_str, make_slot_claim, make_slot_subject, master_seed,
    maybe_emit_bd350_log_line,
};

const PIN: &str = "frankensim@dca8bbb841e4f1303660983800cd6b8f6343fa16";

fn diff_semantics(kind: DiffusionKind, frame: FluxFrame, basis: ConcentrationBasis) -> SlotSemantics {
    SlotSemantics::Diffusion(
        DiffusionSpec::new(
            kind,
            frame,
            basis,
            vec![
                AxisId::new("T").unwrap(),
                AxisId::new("c").unwrap(),
                AxisId::new("state").unwrap(),
            ],
        )
        .unwrap(),
    )
}

fn diff_slot_spec(sem: &SlotSemantics) -> SlotSpec {
    // Use Energy as a placeholder positive fs-qty scalar kind (equal units across both sides of the fill).
    let text = format!(
        "schema = \"fchem.slots.v1\"\n\n\
         [[law]]\nid = \"fs-material::visco::TemperatureShift\"\nversion = \"{PIN}\"\n\
         unit_semantics = \"m^2/s\"\nsource = \"test\"\n\n\
         [[slot]]\nslot = \"fs-material::visco::TemperatureShift::diffusivity\"\n\
         consumer = \"fs-material::visco::TemperatureShift\"\n\
         consumer_version = \"{PIN}\"\nconsumer_unit_semantics = \"m^2/s\"\n\
         kind = \"energy\"\nsemantics = \"{}\"\n\
         mandatory_axes = []\ncheaper_nulls = []\nmonotone_maps = []\n",
        sem.to_text()
    );
    SlotRegistry::load_str(&text)
        .unwrap()
        .get(&SlotId::parse("fs-material::visco::TemperatureShift::diffusivity").unwrap())
        .unwrap()
        .clone()
}

fn diff_subject(byte: u8) -> SlotSubject {
    make_slot_subject(
        [byte; 32],
        [byte.wrapping_add(3); 32],
        &format!("diff-{byte}"),
        true,
    )
}

fn diff_claim(subj: &SlotSubject, val: f64) -> ChemClaim<SlotValue> {
    let sv = SlotValue::new(
        QtyAny::new(val, QuantityKind::Energy.expected_dims()),
        QuantityKind::Energy,
    )
    .unwrap();
    make_slot_claim(subj, "diff_test", sv, true, "sr3-w3:msd", 1e-15)
}

/// G-RUNG-53 diffusion kind (Planted arm — `PD-151`) + source-flux refusals:
/// - `PD-151`: MSD self-D offered to a Fick mutual slot at finite loading with no `Γ` provider refuses
///   `FCHEM-RUNG-DIFFUSION-KIND` at admission (and direct fill without conversion refuses `FCHEM-RUNG-SLOT-SEMANTICS`);
/// - Spinodal `Γ <= 0` without square-gradient regularization refuses `FCHEM-RUNG-SPINODAL-UNREGULARIZED` (never clipped);
/// - Point migration flux from scalar `w_sol` refuses `FCHEM-RUNG-SOURCE-UNRESOLVED`;
/// - Species amount changing in any of the six §12.3 reservoirs without a booked reaction or transfer — explicitly
///   including an unbooked move into `counterface` — refuses `FCHEM-DUR-TRANSITION-UNDECLARED`.
#[test]
fn g_rung_53_diffusion_kind_planted_pd151_fails() {
    let started = Instant::now();
    let table = SlotConversionTable::load_default().unwrap();
    let self_sem = diff_semantics(
        DiffusionKind::SelfTracer,
        FluxFrame::Volume,
        ConcentrationBasis::VolumeFraction,
    );
    let fick_sem = diff_semantics(
        DiffusionKind::FickMutual,
        FluxFrame::Volume,
        ConcentrationBasis::VolumeFraction,
    );
    let spec = diff_slot_spec(&fick_sem);
    let subj = diff_subject(1);
    let d_self = 2.5e-13_f64;

    // 1. PD-151 direct fill (MSD self-D written directly to Fick slot without conversion) -> FCHEM-RUNG-SLOT-SEMANTICS.
    let fill_direct = SlotFill {
        subject: subj.clone(),
        claim: diff_claim(&subj, d_self),
        anchor: None,
        provider: ProviderRef::new("fchem-rung-md", "MsdSelfDiff", "mc-w3", "1").unwrap(),
        offered: self_sem.clone(),
        rank_validity: None,
        calibration: None,
    };
    let direct_err = SlotClaim::admit_or_refuse(&spec, fill_direct, &table, None)
        .expect_err("PD-151 direct write must refuse");
    assert_eq!(direct_err.code, RefusalCode::SlotSemantics);

    // 2. PD-151 finite-loading conversion attempt without admitted Gamma -> FCHEM-RUNG-DIFFUSION-KIND.
    let fill_finite = SlotFill {
        subject: subj.clone(),
        claim: diff_claim(&subj, d_self),
        anchor: None,
        provider: ProviderRef::new("fchem-rung-md", "MsdSelfDiff", "mc-w3", "1").unwrap(),
        offered: self_sem.clone(),
        rank_validity: None,
        calibration: None,
    };
    let finite_err = SlotClaim::admit_or_refuse(
        &spec,
        fill_finite,
        &table,
        Some(ConversionInvocation::SelfToFickFiniteLoading(
            FiniteLoadingDiffusionInput {
                d_self_m2_s: d_self,
                loading_phi: 0.15,
                gamma_provider: None,
                unregularized_gamma_hint: None,
                spinodal_regularization: None,
            },
        )),
    )
    .expect_err("PD-151 finite loading without Gamma must refuse");
    assert_eq!(finite_err.code, RefusalCode::DiffusionKind);

    // 3. Spinodal Gamma <= 0 without square-gradient regularization refuses FCHEM-RUNG-SPINODAL-UNREGULARIZED.
    let spinodal_err = convert_self_to_fick_finite_loading(&FiniteLoadingDiffusionInput {
        d_self_m2_s: d_self,
        loading_phi: 0.50,
        gamma_provider: None,
        unregularized_gamma_hint: Some(-0.10),
        spinodal_regularization: None,
    })
    .expect_err("spinodal Gamma <= 0 without regularization must refuse");
    assert_eq!(spinodal_err.code, RefusalCode::SpinodalUnregularized);

    // 4. Point flux from scalar w_sol refuses FCHEM-RUNG-SOURCE-UNRESOLVED.
    let scalar_sol_err = convert_inventory_to_source_flux(&SourceOffer::ScalarSolFractionPointFlux {
        w_sol: 0.04,
        claimed_point_flux_kg_m2_s: 1.5e-8,
    })
    .expect_err("point flux from scalar w_sol must refuse");
    assert_eq!(scalar_sol_err.code, RefusalCode::SourceUnresolved);

    // 5. Unbooked species change into EVERY reservoir (explicitly including `counterface`) refuses
    //    FCHEM-DUR-TRANSITION-UNDECLARED.
    for &target_res in SourceReservoir::ALL {
        let mut final_mol = ReservoirAmounts {
            bulk: 1.0,
            ..ReservoirAmounts::ZERO
        };
        match target_res {
            SourceReservoir::Bulk => final_mol.bulk = 0.95,
            SourceReservoir::Surface => {
                final_mol.bulk = 0.95;
                final_mol.surface = 0.05;
            }
            SourceReservoir::Wipe => {
                final_mol.bulk = 0.95;
                final_mol.wipe = 0.05;
            }
            SourceReservoir::Counterface => {
                final_mol.bulk = 0.95;
                final_mol.counterface = 0.05;
            }
            SourceReservoir::Vapour => {
                final_mol.bulk = 0.95;
                final_mol.vapour = 0.05;
            }
            SourceReservoir::External => {
                final_mol.bulk = 0.95;
                final_mol.external = 0.05;
            }
        }
        let unbooked = convert_inventory_to_source_flux(&SourceOffer::SpeciesResolvedInventory {
            species: vec![SpeciesAmountBalance {
                species_id: "oligomer-di-ester".to_owned(),
                initial_mol: ReservoirAmounts {
                    bulk: 1.0,
                    ..ReservoirAmounts::ZERO
                },
                final_mol,
                booked_reactions: Vec::new(),
                booked_transfers: Vec::new(),
                flux_range_kg_m2_s: (1e-9, 5e-9),
            }],
            tolerance_mol: 1e-12,
        })
        .expect_err("unbooked species change must refuse");
        assert_eq!(
            unbooked.code,
            RefusalCode::TransitionUndeclared,
            "reservoir {} failed to raise FCHEM-DUR-TRANSITION-UNDECLARED",
            target_res.as_str()
        );
    }

    // 6. Overflow/NaN in reservoir balance MUST fail closed (FCHEM-DUR-TRANSITION-UNDECLARED),
    //    and duplicate species_id MUST refuse FCHEM-RUNG-SOURCE-UNRESOLVED.
    let overflow_balance = convert_inventory_to_source_flux(&SourceOffer::SpeciesResolvedInventory {
        species: vec![SpeciesAmountBalance {
            species_id: "overflow-migrant".to_owned(),
            initial_mol: ReservoirAmounts {
                bulk: 1.0,
                ..ReservoirAmounts::ZERO
            },
            final_mol: ReservoirAmounts {
                bulk: 1.0,
                ..ReservoirAmounts::ZERO
            },
            booked_reactions: vec![
                BookedReaction {
                    reaction_id: "rxn-a".to_owned(),
                    reservoir: SourceReservoir::Bulk,
                    stoich_extent_delta_mol: 1.0e308,
                },
                BookedReaction {
                    reaction_id: "rxn-b".to_owned(),
                    reservoir: SourceReservoir::Bulk,
                    stoich_extent_delta_mol: 1.0e308,
                },
            ],
            booked_transfers: vec![
                BookedTransfer {
                    transition_id: "tr-a".to_owned(),
                    from: SourceReservoir::Bulk,
                    to: SourceReservoir::Surface,
                    amount_mol: 1.0e308,
                },
                BookedTransfer {
                    transition_id: "tr-b".to_owned(),
                    from: SourceReservoir::Bulk,
                    to: SourceReservoir::Surface,
                    amount_mol: 1.0e308,
                },
            ],
            flux_range_kg_m2_s: (1e-9, 5e-9),
        }],
        tolerance_mol: 1e-12,
    })
    .expect_err("INF - INF NaN reservoir residual must fail closed");
    assert_eq!(overflow_balance.code, RefusalCode::TransitionUndeclared);

    let dup_species = convert_inventory_to_source_flux(&SourceOffer::SpeciesResolvedInventory {
        species: vec![
            SpeciesAmountBalance {
                species_id: "dup-species".to_owned(),
                initial_mol: ReservoirAmounts::ZERO,
                final_mol: ReservoirAmounts::ZERO,
                booked_reactions: Vec::new(),
                booked_transfers: Vec::new(),
                flux_range_kg_m2_s: (1e-9, 2e-9),
            },
            SpeciesAmountBalance {
                species_id: "dup-species".to_owned(),
                initial_mol: ReservoirAmounts::ZERO,
                final_mol: ReservoirAmounts::ZERO,
                booked_reactions: Vec::new(),
                booked_transfers: Vec::new(),
                flux_range_kg_m2_s: (1e-9, 2e-9),
            },
        ],
        tolerance_mol: 1e-12,
    })
    .expect_err("duplicate species_id must refuse");
    assert_eq!(dup_species.code, RefusalCode::SourceUnresolved);

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.07",
            stage: "diffusion-source".to_owned(),
            inputs: vec![("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes()))],
            outcome: "PASS",
            refusal: Some(RefusalCode::DiffusionKind.as_str()),
            extra: vec![("arm".to_owned(), json_str("diffusion-kind-planted-pd151"))],
            started,
        }
        .render(),
    );
}

/// G-RUNG-53 diffusion kind (Honest arm):
/// - Dilute self `D*` → Fick `D` inside explicit `phi_dilute_max` passes with discrepancy `+∞`;
/// - Above `phi_dilute_max` refuses `FCHEM-RUNG-DIFFUSION-KIND` at admission (no `Γ` provider);
/// - Closed 6-reservoir species-resolved inventory (with booked `bulk -> counterface` transfer and
///   booked reaction extent) passes and sums per-species extremal flux ranges.
#[test]
fn g_rung_53_diffusion_kind_honest_dilute_and_finite_refusal() {
    let started = Instant::now();
    let table = SlotConversionTable::load_default().unwrap();
    let self_sem = diff_semantics(
        DiffusionKind::SelfTracer,
        FluxFrame::Volume,
        ConcentrationBasis::VolumeFraction,
    );
    let fick_sem = diff_semantics(
        DiffusionKind::FickMutual,
        FluxFrame::Volume,
        ConcentrationBasis::VolumeFraction,
    );
    let spec = diff_slot_spec(&fick_sem);
    let subj = diff_subject(2);
    let d_self = 1.0e-13_f64;

    // 1. Inside explicit dilute bound: succeeds with discrepancy +∞!
    let fill_dilute = SlotFill {
        subject: subj.clone(),
        claim: diff_claim(&subj, d_self),
        anchor: None,
        provider: ProviderRef::new("fchem-rung-md", "MsdSelfDiff", "mc-w3", "1").unwrap(),
        offered: self_sem,
        rank_validity: None,
        calibration: None,
    };
    let admitted = SlotClaim::admit_with_conversion(
        &spec,
        fill_dilute,
        &table,
        Some(ConversionInvocation::SelfToFickDilute(DiluteDiffusionInput {
            d_self_m2_s: d_self,
            loading_phi: 0.004,
            dilute_bound_phi_max: 0.01,
            fitted_discrepancy: None,
        })),
    )
    .expect("dilute D* -> D_Fick inside bound passes");
    assert_eq!(admitted.value().value(), d_self);
    let conv = admitted.conversion().unwrap();
    assert_eq!(conv.discrepancy(), &ConversionDiscrepancy::UnfittedInfinite);
    assert!(
        admitted
            .claim()
            .declared()
            .unwrap()
            .dispersion()
            .is_infinite(),
        "unfitted dilute conversion must carry +inf dispersion"
    );

    // 2. Outside explicit dilute bound: refuses FCHEM-RUNG-DIFFUSION-KIND.
    let outside = convert_self_to_fick_dilute(&DiluteDiffusionInput {
        d_self_m2_s: d_self,
        loading_phi: 0.05,
        dilute_bound_phi_max: 0.01,
        fitted_discrepancy: None,
    })
    .expect_err("above dilute bound must refuse");
    assert_eq!(outside.code, RefusalCode::DiffusionKind);

    // 3. Honest species-resolved inventory closing all 6 reservoirs (including booked counterface transfer + reaction).
    let closed_inv = convert_inventory_to_source_flux(&SourceOffer::SpeciesResolvedInventory {
        species: vec![
            SpeciesAmountBalance {
                species_id: "plasticizer-a".to_owned(),
                initial_mol: ReservoirAmounts {
                    bulk: 1.0,
                    ..ReservoirAmounts::ZERO
                },
                final_mol: ReservoirAmounts {
                    bulk: 0.80,
                    surface: 0.05,
                    wipe: 0.05,
                    counterface: 0.10,
                    vapour: 0.0,
                    external: 0.0,
                },
                booked_reactions: Vec::new(),
                booked_transfers: vec![
                    BookedTransfer {
                        transition_id: "tr-bulk-surface".to_owned(),
                        from: SourceReservoir::Bulk,
                        to: SourceReservoir::Surface,
                        amount_mol: 0.05,
                    },
                    BookedTransfer {
                        transition_id: "tr-bulk-wipe".to_owned(),
                        from: SourceReservoir::Bulk,
                        to: SourceReservoir::Wipe,
                        amount_mol: 0.05,
                    },
                    BookedTransfer {
                        transition_id: "tr-bulk-counterface".to_owned(),
                        from: SourceReservoir::Bulk,
                        to: SourceReservoir::Counterface,
                        amount_mol: 0.10,
                    },
                ],
                flux_range_kg_m2_s: (2.0e-9, 6.0e-9),
            },
            SpeciesAmountBalance {
                species_id: "hydrolysis-acid".to_owned(),
                initial_mol: ReservoirAmounts::ZERO,
                final_mol: ReservoirAmounts {
                    bulk: 0.20,
                    ..ReservoirAmounts::ZERO
                },
                booked_reactions: vec![BookedReaction {
                    reaction_id: "rxn-ester-hydrolysis".to_owned(),
                    reservoir: SourceReservoir::Bulk,
                    stoich_extent_delta_mol: 0.20,
                }],
                booked_transfers: Vec::new(),
                flux_range_kg_m2_s: (1.0e-9, 3.0e-9),
            },
        ],
        tolerance_mol: 1e-12,
    })
    .expect("closed 6-reservoir species-resolved inventory passes");
    assert_eq!(closed_inv.species_count, 2);
    assert!((closed_inv.total_flux_range_kg_m2_s.0 - 3.0e-9).abs() < 1e-18);
    assert!((closed_inv.total_flux_range_kg_m2_s.1 - 9.0e-9).abs() < 1e-18);

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.07",
            stage: "diffusion-source".to_owned(),
            inputs: vec![("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes()))],
            outcome: "PASS",
            refusal: None,
            extra: vec![("arm".to_owned(), json_str("diffusion-kind-honest"))],
            started,
        }
        .render(),
    );
}

/// BD-350.07 Property (1,000 seeded finite-loading self-D claims across frames & bases):
/// while no `Γ` provider is admitted (M1), EVERY request with `loading_phi > dilute_bound` refuses
/// `FCHEM-RUNG-DIFFUSION-KIND` at admission!
#[test]
fn bd_350_07_property_1000_random_finite_loading_always_refuse() {
    let started = Instant::now();
    let table = SlotConversionTable::load_default().unwrap();
    let seed = master_seed(0xBD35_0007_2026_1211);
    let mut rng = Rng::new(seed);
    let subj = diff_subject(9);
    let cases = 1_000usize;

    for case in 0..cases {
        let frame = FluxFrame::ALL[rng.below(FluxFrame::ALL.len() as u64) as usize];
        let basis = ConcentrationBasis::ALL[rng.below(ConcentrationBasis::ALL.len() as u64) as usize];
        let self_sem = diff_semantics(DiffusionKind::SelfTracer, frame, basis);
        let fick_sem = diff_semantics(DiffusionKind::FickMutual, frame, basis);
        let spec = diff_slot_spec(&fick_sem);

        let u_bound = (rng.next_u64() as f64) / (u64::MAX as f64);
        let u_over = (rng.next_u64() as f64) / (u64::MAX as f64);
        let dilute_bound = 0.001 + 0.049 * u_bound; // [0.001, 0.05]
        let loading_phi = dilute_bound + 0.001 + (0.94 - dilute_bound) * u_over; // strictly > dilute_bound
        let d_self = 10_f64.powf(-15.0 + 6.0 * ((rng.next_u64() as f64) / (u64::MAX as f64)));

        let inv = if case.is_multiple_of(2) {
            ConversionInvocation::SelfToFickDilute(DiluteDiffusionInput {
                d_self_m2_s: d_self,
                loading_phi,
                dilute_bound_phi_max: dilute_bound,
                fitted_discrepancy: None,
            })
        } else {
            ConversionInvocation::SelfToFickFiniteLoading(FiniteLoadingDiffusionInput {
                d_self_m2_s: d_self,
                loading_phi,
                gamma_provider: None,
                unregularized_gamma_hint: None,
                spinodal_regularization: None,
            })
        };
        let fill = SlotFill {
            subject: subj.clone(),
            claim: diff_claim(&subj, d_self),
            anchor: None,
            provider: ProviderRef::new("fchem-rung-md", "MsdSelfDiff", "mc-w3", "1").unwrap(),
            offered: self_sem,
            rank_validity: None,
            calibration: None,
        };
        match SlotClaim::admit_or_refuse(&spec, fill, &table, Some(inv)) {
            Err(r) if r.code == RefusalCode::DiffusionKind => {}
            other => panic!(
                "seed={seed} case={case} loading_phi={loading_phi} dilute_bound={dilute_bound} \
                 frame={} basis={} expected FCHEM-RUNG-DIFFUSION-KIND, got {other:?}",
                frame.as_str(),
                basis.as_str()
            ),
        }
    }

    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.07",
            stage: "diffusion-source".to_owned(),
            inputs: vec![
                ("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes())),
                ("seed".to_owned(), format!("seed:{seed}")),
            ],
            outcome: "PASS",
            refusal: Some(RefusalCode::DiffusionKind.as_str()),
            extra: vec![("cases_refused".to_owned(), cases.to_string())],
            started,
        }
        .render(),
    );
}

// ---------------------------------------------------------------------------------------------------------------
// BD-350.09: Candidate-bound G-RUNG-53 & G-RUNG-09 gate-record validator (BD-063 form; INV-WEDGE-04).

const BD_350_ARMS: &[(&str, &str, &str)] = &[
    (
        "G-RUNG-53 G-RUNG-09 extension",
        "../../xtask/tests/check_slots.rs::bd_350_01_planted_slot_spec_without_semantics_fails",
        "../../xtask/tests/check_slots.rs::bd_350_01_honest_all_slots_carry_semantics_passes",
    ),
    (
        "G-RUNG-53 GF-56 shear to Young",
        "tests/g_rung_53_mechanical.rs::gf_56_shear_to_young_missing_axis_and_anisotropic_refuse",
        "tests/g_rung_53_mechanical.rs::gf_56_shear_to_young_honest_incompressible_compressible_and_complex",
    ),
    (
        "G-RUNG-53 GF-56 plateau / melt",
        "tests/g_rung_53_mechanical.rs::gf_56_plateau_melt_planted_pd156_fails",
        "tests/g_rung_53_mechanical.rs::gf_56_plateau_melt_honest_melt_zero_and_above_gel_permanent_only",
    ),
    (
        "G-RUNG-53 GF-56 volume basis",
        "tests/g_rung_53_volume_frame.rs::gf_56_volume_basis_unknown_j_scalar_stress_and_unknown_partial_vol_refuse",
        "tests/g_rung_53_volume_frame.rs::gf_56_volume_basis_honest_densities_energy_and_frame_change",
    ),
    (
        "G-RUNG-53 GF-70 tangent",
        "tests/g_rung_53_gf70_tangent.rs::gf_70_tangent_planted_pd411_and_pure_shear_fail",
        "tests/g_rung_53_gf70_tangent.rs::gf_70_tangent_honest_swollen_constrained_film_and_30deg_rotation",
    ),
    (
        "G-RUNG-53 diffusion kind",
        "tests/g_rung_53_diffusion_source.rs::g_rung_53_diffusion_kind_planted_pd151_fails",
        "tests/g_rung_53_diffusion_source.rs::g_rung_53_diffusion_kind_honest_dilute_and_finite_refusal",
    ),
];

/// Compute the deterministic BLAKE3 execution-input digest covering every `fchem-claim` slot/conversion
/// source, test arm, fixture, `CONTRACT.md`, and `xtask` `G-RUNG-09` source/test file read by BD-350.
fn compute_g_rung_53_execution_input_digest(repo_root: &Path) -> String {
    const INPUT_FILES: &[&str] = &[
        "crates/fchem-claim/CONTRACT.md",
        "crates/fchem-claim/Cargo.toml",
        "crates/fchem-claim/data/slot_conversions.toml",
        "crates/fchem-claim/data/slots.toml",
        "crates/fchem-claim/src/refusal.rs",
        "crates/fchem-claim/src/slot/claim.rs",
        "crates/fchem-claim/src/slot/conversion_table.rs",
        "crates/fchem-claim/src/slot/conversions/diffusion_source.rs",
        "crates/fchem-claim/src/slot/conversions/mechanical.rs",
        "crates/fchem-claim/src/slot/conversions/mod.rs",
        "crates/fchem-claim/src/slot/conversions/tangent.rs",
        "crates/fchem-claim/src/slot/conversions/volume_frame.rs",
        "crates/fchem-claim/src/slot/data.rs",
        "crates/fchem-claim/src/slot/mod.rs",
        "crates/fchem-claim/src/slot/registry.rs",
        "crates/fchem-claim/src/slot/semantics.rs",
        "crates/fchem-claim/tests/e2e_j0_network_slot.rs",
        "crates/fchem-claim/tests/fixtures/gf_70_constrained_film.toml",
        "crates/fchem-claim/tests/fixtures/j-b-01-network/network_plateau_slot_claim.toml",
        "crates/fchem-claim/tests/g_rung_53_diffusion_source.rs",
        "crates/fchem-claim/tests/g_rung_53_gf70_tangent.rs",
        "crates/fchem-claim/tests/g_rung_53_mechanical.rs",
        "crates/fchem-claim/tests/g_rung_53_table_and_admission.rs",
        "crates/fchem-claim/tests/g_rung_53_volume_frame.rs",
        "crates/fchem-claim/tests/support/mod.rs",
        "xtask/src/check_slots.rs",
        "xtask/tests/check_slots.rs",
    ];
    let mut payload = Vec::new();
    for rel in INPUT_FILES {
        let bytes = std::fs::read(repo_root.join(rel))
            .unwrap_or_else(|e| panic!("cannot hash G-RUNG-53 input `{rel}`: {e}"));
        let digest = b3(&bytes);
        payload.extend_from_slice(rel.as_bytes());
        payload.push(b'\t');
        payload.extend_from_slice(digest.as_bytes());
        payload.push(b'\n');
    }
    b3(&payload)
}

#[derive(Debug, PartialEq, Eq)]
enum GateRecordStatus {
    Pass,
    PendingStale(String),
    Incomplete(String),
}

fn extract_json_field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\": \"");
    let start = json.find(&needle)? + needle.len();
    let rest = &json[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn is_valid_calendar_date(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let Ok(year) = s[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = s[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = s[8..10].parse::<u32>() else {
        return false;
    };
    if !(2020..=2100).contains(&year) || !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if leap { 29 } else { 28 },
        _ => return false,
    };
    day <= max_day
}

fn validate_bd350_gate_records(
    md_g53: &str,
    md_g09: &str,
    json_text: &str,
    expected_digest: &str,
    strict_commit: Option<&str>,
) -> GateRecordStatus {
    if extract_json_field(json_text, "schema") != Some("fchem.gate-arm-record.v1") {
        return GateRecordStatus::Incomplete("missing schema fchem.gate-arm-record.v1".to_owned());
    }
    if extract_json_field(json_text, "bead") != Some("BD-350") {
        return GateRecordStatus::Incomplete("missing or wrong bead field (expected BD-350)".to_owned());
    }
    if extract_json_field(json_text, "crate") != Some("fchem-claim") {
        return GateRecordStatus::Incomplete("missing or wrong crate field (expected fchem-claim)".to_owned());
    }
    if extract_json_field(json_text, "outcome") != Some("PASS") {
        return GateRecordStatus::Incomplete("gate_evidence.json outcome is not PASS".to_owned());
    }
    let Some(date) = extract_json_field(json_text, "date") else {
        return GateRecordStatus::Incomplete("missing date field".to_owned());
    };
    if !is_valid_calendar_date(date) {
        return GateRecordStatus::Incomplete(format!("invalid calendar date `{date}`"));
    }
    let Some(bound_commit) = extract_json_field(json_text, "commit") else {
        return GateRecordStatus::Incomplete("missing commit field".to_owned());
    };
    if bound_commit.len() != 40
        || !bound_commit
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return GateRecordStatus::Incomplete(format!("invalid 40-hex commit `{bound_commit}`"));
    }
    if !md_g53.contains(bound_commit) || !md_g09.contains(bound_commit) {
        return GateRecordStatus::PendingStale(format!(
            "markdown gate record(s) do not bind json commit `{bound_commit}` (PENDING)"
        ));
    }
    if let Some(exp) = strict_commit
        && bound_commit != exp
    {
        return GateRecordStatus::PendingStale(format!(
            "record bound to `{bound_commit}`, candidate is `{exp}` (PENDING)"
        ));
    }
    let Some(bound_digest) = extract_json_field(json_text, "execution_input_digest") else {
        return GateRecordStatus::Incomplete("missing execution_input_digest".to_owned());
    };
    if bound_digest != expected_digest
        || !md_g53.contains(expected_digest)
        || !md_g09.contains(expected_digest)
    {
        return GateRecordStatus::PendingStale(format!(
            "execution_input_digest mismatch: record=`{bound_digest}` live=`{expected_digest}` (PENDING)"
        ));
    }
    for (row, planted, honest) in BD_350_ARMS {
        let pf = planted.split("::").nth(1).unwrap();
        let hf = honest.split("::").nth(1).unwrap();
        if !json_text.contains(pf) || !json_text.contains(hf) {
            return GateRecordStatus::Incomplete(format!(
                "missing planted/honest test for `{row}` in gate_evidence.json"
            ));
        }
        let target_md = if *row == "G-RUNG-53 G-RUNG-09 extension" {
            md_g09
        } else {
            md_g53
        };
        if !target_md.contains(pf) || !target_md.contains(hf) {
            return GateRecordStatus::Incomplete(format!(
                "missing planted/honest test for `{row}` in markdown gate record"
            ));
        }
    }
    for req in [
        "GF-56",
        "GF-70",
        "PD-156",
        "PD-151",
        "PD-411",
        "FCHEM-RUNG-SLOT-SEMANTICS",
        "ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)",
    ] {
        if !md_g53.contains(req) {
            return GateRecordStatus::Incomplete(format!("G-RUNG-53.md missing `{req}`"));
        }
    }
    if !md_g09.contains("G-RUNG-09/missing-semantics")
        || !md_g09.contains("ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)")
    {
        return GateRecordStatus::Incomplete(
            "G-RUNG-09.md missing required extension or BD-142 ledger clause".to_owned(),
        );
    }
    let expected_arms = BD_350_ARMS.len();
    if json_text.matches("\"planted_outcome\": \"FAIL\"").count() != expected_arms {
        return GateRecordStatus::Incomplete(format!(
            "expected {expected_arms} planted_outcome=FAIL entries"
        ));
    }
    if json_text.matches("\"honest_outcome\": \"PASS\"").count() != expected_arms {
        return GateRecordStatus::Incomplete(format!(
            "expected {expected_arms} honest_outcome=PASS entries"
        ));
    }
    GateRecordStatus::Pass
}

/// BD-350.09: Confirm all 6 §48.2 conformance entries in `crates/fchem-claim/CONTRACT.md` exist with
/// live `#[test]` functions, and validate the candidate-bound `G-RUNG-53` and `G-RUNG-09` BD-063
/// gate records under `INV-WEDGE-04` (verified `execution_input_digest`), proving stale-revision copies
/// and corrupted records fail closed (`PendingStale` / `Incomplete`).
#[test]
fn bd_350_09_gate_record_schema_and_stale_binding_check() {
    let started = Instant::now();
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root: PathBuf = crate_root
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf();
    let live_digest = compute_g_rung_53_execution_input_digest(&repo_root);

    // 1. Confirm all six §48.2 conformance rows in CONTRACT.md name existing unignored #[test] functions.
    let contract_text = std::fs::read_to_string(crate_root.join("CONTRACT.md")).expect("CONTRACT.md");
    for (row, planted, honest) in BD_350_ARMS {
        assert!(
            contract_text.contains(&format!("| {row} |")),
            "CONTRACT.md missing §48.2 conformance row `{row}`"
        );
        for spec_name in [planted, honest] {
            let (file, func) = spec_name.split_once("::").unwrap();
            assert!(
                contract_text.contains(spec_name),
                "CONTRACT.md row `{row}` missing test `{spec_name}`"
            );
            let src = std::fs::read_to_string(crate_root.join(file))
                .unwrap_or_else(|e| panic!("arm `{row}` file `{file}` unreadable: {e}"));
            let lines: Vec<&str> = src.lines().map(str::trim).collect();
            let fn_idx = lines
                .iter()
                .position(|line| line.starts_with(&format!("fn {func}(")))
                .unwrap_or_else(|| panic!("arm `{row}` test `{spec_name}` does not exist!"));
            let mut has_test = false;
            let mut has_ignore = false;
            let mut k = fn_idx;
            while k > 0 {
                k -= 1;
                let prev = lines[k];
                if prev.starts_with("#[") {
                    if prev == "#[test]" {
                        has_test = true;
                    }
                    if prev.starts_with("#[ignore") {
                        has_ignore = true;
                    }
                } else if prev.is_empty() || prev.starts_with("//") {
                    continue;
                } else {
                    break;
                }
            }
            assert!(has_test, "arm `{row}` test `{spec_name}` missing #[test] attribute");
            assert!(!has_ignore, "arm `{row}` test `{spec_name}` must not be #[ignore]");
        }
    }

    let md_g53_path = repo_root.join("docs/delivery/gates/G-RUNG-53.md");
    let md_g09_path = repo_root.join("docs/delivery/gates/G-RUNG-09.md");
    let json_path = repo_root.join("docs/delivery/BD-350/gate_evidence.json");
    let require_record = std::env::var("FCHEM_BD350_REQUIRE_RECORD").as_deref() == Ok("1");

    let present_count = [md_g53_path.exists(), md_g09_path.exists(), json_path.exists()]
        .into_iter()
        .filter(|b| *b)
        .count();
    assert!(
        present_count == 0 || present_count == 3,
        "partial BD-350 gate record on disk (G-RUNG-53={}, G-RUNG-09={}, json={})",
        md_g53_path.exists(),
        md_g09_path.exists(),
        json_path.exists()
    );
    if present_count == 0 {
        assert!(
            !require_record,
            "FCHEM_BD350_REQUIRE_RECORD=1 set but BD-350 gate records are missing (live_digest={live_digest})"
        );
        return;
    }

    let md_g53 = std::fs::read_to_string(&md_g53_path).unwrap();
    let md_g09 = std::fs::read_to_string(&md_g09_path).unwrap();
    let json_text = std::fs::read_to_string(&json_path).unwrap();

    // Live check binds via verified execution_input_digest + valid matching 40-hex commit (INV-WEDGE-04).
    let status = validate_bd350_gate_records(&md_g53, &md_g09, &json_text, &live_digest, None);
    assert_eq!(
        status,
        GateRecordStatus::Pass,
        "BD-350 gate record validation failed: {status:?} (live_digest={live_digest})"
    );

    // Verify all on-disk *_blake3 digests in gate_evidence.json match disk, and that e2e_log & log
    // JSONL lines are bound to the same candidate commit (never stale from an earlier commit).
    let bound_commit = extract_json_field(&json_text, "commit").unwrap();
    for (path_key, hash_key) in [
        ("conversion_table", "conversion_table_blake3"),
        ("gf_70_fixture", "gf_70_fixture_blake3"),
        ("e2e_log", "e2e_log_blake3"),
        ("log", "log_blake3"),
    ] {
        let rel = extract_json_field(&json_text, path_key)
            .unwrap_or_else(|| panic!("gate_evidence.json missing `{path_key}`"));
        let expected_b3 = extract_json_field(&json_text, hash_key)
            .unwrap_or_else(|| panic!("gate_evidence.json missing `{hash_key}`"));
        let actual_bytes = std::fs::read(repo_root.join(rel))
            .unwrap_or_else(|e| panic!("missing artefact `{rel}`: {e}"));
        let actual_b3 = b3(&actual_bytes);
        assert_eq!(
            actual_b3, expected_b3,
            "stale {hash_key} for `{rel}`: record={expected_b3} disk={actual_b3}"
        );
    }
    let mut search_from = 0usize;
    let mut arm_hashes_checked = 0usize;
    while let Some(pos) = json_text[search_from..].find("\"test\": \"") {
        let slice = &json_text[search_from + pos..];
        let test_path = extract_json_field(slice, "test").expect("arm test path");
        let expected_b3 = extract_json_field(slice, "test_file_blake3").expect("arm test_file_blake3");
        let actual_b3 = b3(&std::fs::read(repo_root.join(test_path))
            .unwrap_or_else(|e| panic!("missing test file `{test_path}`: {e}")));
        assert_eq!(
            actual_b3, expected_b3,
            "stale test_file_blake3 for `{test_path}`: record={expected_b3} disk={actual_b3}"
        );
        arm_hashes_checked += 1;
        search_from += pos + "\"test\": \"".len();
    }
    assert_eq!(arm_hashes_checked, BD_350_ARMS.len());

    let rev_needle = format!("\"git_rev\":\"{bound_commit}\"");
    for log_key in ["e2e_log", "log"] {
        let rel = extract_json_field(&json_text, log_key).unwrap();
        let text = std::fs::read_to_string(repo_root.join(rel)).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        assert!(!lines.is_empty(), "`{rel}` must not be empty");
        for (idx, line) in lines.iter().enumerate() {
            assert!(
                line.contains(&rev_needle),
                "stale JSONL line {}:{} does not carry bound commit {bound_commit}: {line}",
                rel,
                idx + 1
            );
        }
    }

    // Negative check 1: stale-commit copy MUST report PendingStale printing both revisions.
    let stale_rev = "0000000000000000000000000000000000000000";
    let stale_g53 = md_g53.replace(bound_commit, stale_rev);
    let stale_g09 = md_g09.replace(bound_commit, stale_rev);
    let stale_json = json_text.replace(bound_commit, stale_rev);
    let stale_status = validate_bd350_gate_records(
        &stale_g53,
        &stale_g09,
        &stale_json,
        &live_digest,
        Some(bound_commit),
    );
    match &stale_status {
        GateRecordStatus::PendingStale(msg) => {
            assert!(msg.contains(stale_rev) && msg.contains(bound_commit), "{msg}");
        }
        other => panic!("stale copy must report PendingStale with both revisions, got {other:?}"),
    }

    // Negative check 2: mismatched live execution_input_digest MUST report PendingStale.
    assert!(matches!(
        validate_bd350_gate_records(
            &md_g53,
            &md_g09,
            &json_text,
            "b3:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            None,
        ),
        GateRecordStatus::PendingStale(_)
    ));

    // Negative check 3: corrupted BD-063 fields MUST fail as Incomplete.
    for bad_json in [
        json_text.replace("\"outcome\": \"PASS\"", "\"outcome\": \"FAIL\""),
        json_text.replacen("\"planted_outcome\": \"FAIL\"", "\"planted_outcome\": \"PASS\"", 1),
        json_text.replacen("\"honest_outcome\": \"PASS\"", "\"honest_outcome\": \"FAIL\"", 1),
        json_text.replace("\"schema\": \"fchem.gate-arm-record.v1\"", "\"schema\": \"wrong\""),
        json_text.replace("\"date\": \"", "\"removed_date\": \""),
        json_text.replace(
            &format!(
                "\"date\": \"{}\"",
                extract_json_field(&json_text, "date").unwrap()
            ),
            "\"date\": \"2026-02-30\"",
        ),
    ] {
        assert!(
            matches!(
                validate_bd350_gate_records(&md_g53, &md_g09, &bad_json, &live_digest, None),
                GateRecordStatus::Incomplete(_)
            ),
            "corrupted BD-063 record must fail Incomplete"
        );
    }

    let e2e_rel = extract_json_field(&json_text, "e2e_log").unwrap();
    let e2e_b3 = b3(&std::fs::read(repo_root.join(e2e_rel)).unwrap());
    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.09",
            stage: "gate-record".to_owned(),
            inputs: vec![
                ("contract_md".to_owned(), b3(contract_text.as_bytes())),
                ("conversion_table".to_owned(), b3(CONVERSIONS_TEXT.as_bytes())),
                ("e2e_log".to_owned(), e2e_b3),
                ("execution_inputs".to_owned(), live_digest),
            ],
            outcome: "PASS",
            refusal: None,
            extra: vec![("arms_verified".to_owned(), BD_350_ARMS.len().to_string())],
            started,
        }
        .render(),
    );
    maybe_emit_bd350_log_line(
        &CheckLine {
            bead: "BD-350.09",
            stage: "gate-record-stale".to_owned(),
            inputs: vec![
                ("stale_g53_md".to_owned(), b3(stale_g53.as_bytes())),
                ("stale_json".to_owned(), b3(stale_json.as_bytes())),
            ],
            outcome: "PENDING",
            refusal: None,
            extra: vec![("stale_commit".to_owned(), json_str(stale_rev))],
            started,
        }
        .render(),
    );
}
