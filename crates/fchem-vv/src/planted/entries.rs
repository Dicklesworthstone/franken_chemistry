//! The registered liveness pairs: the explicit static list each gate's owning bead appends to (BD-058.02 step 2).
//!
//! Each pair names tests that already exist in the crate under test (§48.2: gates live in the crate under test; its
//! `CONTRACT.md` conformance list names them). A planted test passes when its gate catches the defect; an honest test
//! passes when the gate passes honest code. Where one test asserts both directions the pair is `combined` (listed as
//! such). Registered here by BD-058.02 from each crate's conformance table at revision 299281e plus the working tree.
//!
//! Not registered (and why): G-VV-CG3-04 (elements and packs arms; fchem-packs is under construction and the gate's
//! numerical tolerance is not yet declared); G-WEDGE-00 row 3 (no kind declared yet; BD-505); fchem-claim's NL-01, NL-06, INV-CLM-05 and metamorphic arms (invariants, not register gates).

use super::{LivenessPair, PlantedArm};
use crate::gauntlet::tolerances::TolKey;
use crate::gauntlet::{FixtureRef, GateId, PlantedDefectId};

const fn t(krate: &'static str, file: &'static str, test: &'static str) -> FixtureRef {
    FixtureRef::new(krate, file, test)
}

const fn pd(id: PlantedDefectId, test: FixtureRef) -> PlantedArm {
    PlantedArm::Defect { id, test }
}

const fn described(defect: &'static str, test: FixtureRef) -> PlantedArm {
    PlantedArm::Described { defect, test }
}

const fn pair(
    gate: GateId,
    arm: &'static str,
    planted: PlantedArm,
    honest: FixtureRef,
) -> LivenessPair {
    LivenessPair {
        gate,
        arm,
        planted,
        honest,
        tol: TolKey::gate(gate),
    }
}

const VV: &str = "fchem-vv";
const MOLGRAPH: &str = "fchem-molgraph";
const FORMULA: &str = "fchem-formula";
const POLYMER: &str = "fchem-polymer";
const ELEMENTS: &str = "fchem-elements";
const REGISTRY: &str = "fchem-registry";
const SPECIMEN: &str = "fchem-specimen";
const CLAIM: &str = "fchem-claim";
const ADMIT: &str = "fchem-admit";
const PACKS: &str = "fchem-packs";
/// The G-VV-CGR-05/07/08 arms are `xtask` tests (BD-060.05-.07; §48.10 names `xtask` the owner).
const XT: &str = crate::gauntlet::XTASK;

/// Every registered pair, in registration order (the registry sorts them).
#[must_use]
pub fn registered_pairs() -> Vec<LivenessPair> {
    use GateId as G;
    use PlantedDefectId as P;
    let cgr06_honest = t(VV, "tests/cgr_06.rs", "cgr_06_honest_live_gate_stays_live");
    let rung01_honest = t(
        MOLGRAPH,
        "tests/g_rung_01_round_trip.rs",
        "g_rung_01_honest_round_trip_preserves_id_with_full_coverage",
    );
    let l12 = t(
        ADMIT,
        "tests/g_clm_04_l12.rs",
        "l12_transfer_and_revocation_refuse_at_every_boundary",
    );
    let forgeries = t(
        ADMIT,
        "tests/g_clm_04_forgeries.rs",
        "forgery_arms_refuse_with_their_codes_and_honest_molar_mass_admits",
    );
    let a1 = t(
        ADMIT,
        "tests/a1_late_ingest.rs",
        "a1_late_ingested_pre_seal_measurement_is_refused",
    );
    let a2 = t(
        ADMIT,
        "tests/a2_raw_color.rs",
        "a2_caller_minted_validated_is_rejected_at_every_boundary",
    );
    let elements_codec = t(
        ELEMENTS,
        "tests/codec.rs",
        "full_32_byte_ids_round_trip_and_cgx_04_short_prefix_cannot_be_a_key",
    );
    vec![
        // fchem-vv's own gates (BD-058.06, BD-058.07).
        pair(
            G::G_VV_CG1_02,
            "t-ladder",
            pd(
                P::PD_04,
                t(
                    VV,
                    "tests/cg1_02.rs",
                    "cg1_02_planted_pd04_global_fit_is_rejected",
                ),
            ),
            t(VV, "tests/cg1_02.rs", "cg1_02_honest_local_orders_qualify"),
        ),
        pair(
            G::G_VV_CGR_06,
            "ignored-planted",
            pd(
                P::PD_57,
                t(
                    VV,
                    "tests/cgr_06.rs",
                    "cgr_06_planted_pd57_ignored_planted_test_turns_the_gate_red",
                ),
            ),
            cgr06_honest,
        ),
        pair(
            G::G_VV_CGR_06,
            "passing-planted",
            pd(
                P::PD_57,
                t(
                    VV,
                    "tests/cgr_06.rs",
                    "cgr_06_planted_pd57_passing_planted_arm_turns_the_gate_red",
                ),
            ),
            cgr06_honest,
        ),
        // fchem-molgraph.
        pair(
            G::G_RUNG_01,
            "isotope-dropping-writer",
            described(
                "an isotope-dropping writer (round-trip clause)",
                t(
                    MOLGRAPH,
                    "tests/g_rung_01_round_trip.rs",
                    "g_rung_01_planted_isotope_dropping_writer_is_caught",
                ),
            ),
            rung01_honest,
        ),
        pair(
            G::G_RUNG_01,
            "kekulizing-writer",
            described(
                "a kekulizing writer (round-trip clause)",
                t(
                    MOLGRAPH,
                    "tests/g_rung_01_round_trip.rs",
                    "g_rung_01_planted_kekulizing_writer_is_caught",
                ),
            ),
            rung01_honest,
        ),
        pair(
            G::G_VV_CG3_01,
            "molgraph-pd27",
            pd(
                P::PD_27,
                t(
                    MOLGRAPH,
                    "tests/cg3_01_permutation.rs",
                    "cg3_01_planted_pd27_input_order_tie_break_fails",
                ),
            ),
            t(
                MOLGRAPH,
                "tests/cg3_01_permutation.rs",
                "cg3_01_honest_one_thousand_permutations_give_one_id",
            ),
        ),
        pair(
            G::G_VV_CG3_02,
            "pd27",
            pd(
                P::PD_27,
                t(
                    MOLGRAPH,
                    "tests/cg3_02_completeness.rs",
                    "cg3_02_planted_pd27_breaks_the_equivalence",
                ),
            ),
            t(
                MOLGRAPH,
                "tests/cg3_02_completeness.rs",
                "cg3_02_honest_id_equality_matches_the_oracle",
            ),
        ),
        pair(
            G::G_VV_CG3_11,
            "pd541",
            pd(
                P::PD_541,
                t(
                    MOLGRAPH,
                    "src/perceive.rs",
                    "perceive::tests::cg3_11_planted_pd541_unperceived_aromaticity_fails",
                ),
            ),
            t(
                MOLGRAPH,
                "tests/cg3_11_paths.rs",
                "cg3_11_honest_every_path_gives_one_id",
            ),
        ),
        pair(
            G::G_VV_CGX_04,
            "molgraph-pd47",
            pd(
                P::PD_47,
                t(
                    MOLGRAPH,
                    "tests/cgx_04_full_width.rs",
                    "cgx_04_planted_pd47_short_prefix_alias_is_reported",
                ),
            ),
            t(
                MOLGRAPH,
                "tests/cgx_04_full_width.rs",
                "cgx_04_honest_last_byte_difference_stays_distinct",
            ),
        ),
        // fchem-formula.
        pair(
            G::G_VV_CG0_01,
            "formula-pd13",
            pd(
                P::PD_13,
                t(
                    FORMULA,
                    "tests/cg0_01.rs",
                    "cg0_01_planted_pd13_missing_hydrogen_refuses_naming_h",
                ),
            ),
            t(
                FORMULA,
                "tests/cg0_01.rs",
                "cg0_01_honest_balanced_urethane_step_certifies",
            ),
        ),
        pair(
            G::G_VV_CG3_01,
            "formula-pd540",
            pd(
                P::PD_540,
                t(
                    FORMULA,
                    "tests/cg3_01.rs",
                    "cg3_01_planted_pd540_order_dependent_builder_is_detected",
                ),
            ),
            t(
                FORMULA,
                "tests/cg3_01.rs",
                "cg3_01_honest_outputs_are_bitwise_identical_over_1000_permutations",
            ),
        ),
        // fchem-polymer.
        pair(
            G::G_VV_CG0_01,
            "polymer-pd14",
            pd(
                P::PD_14,
                t(
                    POLYMER,
                    "tests/cg0_01_polymer.rs",
                    "cg0_01_planted_pd14_integer_mn_is_a_live_compile_fail_doctest",
                ),
            ),
            t(
                POLYMER,
                "tests/cg0_01_polymer.rs",
                "cg0_01_honest_rational_and_interval_mn_accepted",
            ),
        ),
        pair(
            G::G_VV_CG0_12,
            "pd21",
            pd(
                P::PD_21,
                t(
                    POLYMER,
                    "tests/cg0_12.rs",
                    "cg0_12_planted_pd21_dispersity_below_one_refuses",
                ),
            ),
            t(
                POLYMER,
                "tests/cg0_12.rs",
                "cg0_12_honest_valid_mwd_artefact_passes",
            ),
        ),
        // fchem-elements and fchem-registry (CGX-04 arms).
        pair(
            G::G_VV_CGX_04,
            "elements-pd47",
            pd(P::PD_47, elements_codec),
            elements_codec,
        ),
        pair(
            G::G_VV_CGX_04,
            "registry-pd47",
            pd(
                P::PD_47,
                t(
                    REGISTRY,
                    "tests/record.rs",
                    "record_unit_ids_are_32_bytes_and_short_forms_are_refused_as_keys",
                ),
            ),
            t(
                REGISTRY,
                "tests/record.rs",
                "record_property_encode_decode_encode_and_field_sensitivity_over_every_kind",
            ),
        ),
        pair(
            G::G_ID_05,
            "provenance-prefix",
            described(
                "a join on provenance_prefix (also an 8-byte cache key and an 8-byte seal)",
                t(
                    REGISTRY,
                    "tests/g_id_05.rs",
                    "g_id_05_planted_arm_provenance_prefix_join_cache_and_seal_fail",
                ),
            ),
            t(
                REGISTRY,
                "tests/g_id_05.rs",
                "g_id_05_honest_arm_full_width_join_lookup_and_seal",
            ),
        ),
        // fchem-specimen.
        pair(
            G::G_ID_01,
            "additive-dose",
            described(
                "additive dose used as identity (§30.7)",
                t(
                    SPECIMEN,
                    "tests/g_id_01_order.rs",
                    "g_id_01_planted_arm_additive_dose_identity_fails",
                ),
            ),
            t(
                SPECIMEN,
                "tests/g_id_01_order.rs",
                "g_id_01_honest_arm_order_reversal_gives_distinct_bindings_and_cache_keys",
            ),
        ),
        pair(
            G::G_ID_06,
            "specimen-cut",
            described(
                "a specimen cut changes MaterialStateId",
                t(
                    SPECIMEN,
                    "tests/g_id_06_state.rs",
                    "g_id_06_planted_arm_specimen_cut_in_material_state_fails",
                ),
            ),
            t(
                SPECIMEN,
                "tests/g_id_06_state.rs",
                "g_id_06_honest_arm_specimen_cut_and_exposure_never_enter_material_state",
            ),
        ),
        // fchem-claim.
        pair(
            G::G_CLM_02,
            "claim-raw-colour",
            described(
                "a caller-minted Validated or Verified colour at every boundary (A-2)",
                t(
                    CLAIM,
                    "tests/g_clm_02.rs",
                    "g_clm_02_every_boundary_refuses_raw_colour_and_estimated_crosses_unchanged",
                ),
            ),
            t(
                CLAIM,
                "tests/g_clm_02.rs",
                "boundary_list_matches_the_public_operations",
            ),
        ),
        pair(
            G::G_CLM_03,
            "strongest-input",
            described(
                "strongest-input rule; Computed ancestry yielding Measured",
                t(
                    CLAIM,
                    "src/claim/properties.rs",
                    "claim::properties::g_clm_03_planted_strongest_input_and_computed_to_measured_fail",
                ),
            ),
            t(
                CLAIM,
                "src/claim/properties.rs",
                "claim::properties::g_clm_03_claim_dag_arm_over_1e5_dags",
            ),
        ),
        // fchem-admit.
        pair(
            G::G_CLM_02,
            "admit-raw-colour",
            described(
                "a caller-minted Validated colour at K-VER, K-OBS, K-PROMO, re-import and the verifier gate",
                a2,
            ),
            a2,
        ),
        pair(
            G::G_CLM_04,
            "forgeries-l2-l7",
            described(
                "forgeries L2–L7 and a source-reported ν_e as an anchor",
                forgeries,
            ),
            forgeries,
        ),
        pair(
            G::G_CLM_04,
            "l12-handle-reuse",
            described(
                "a handle reused on a changed value, method, version or checkpoint, or after revocation",
                l12,
            ),
            l12,
        ),
        pair(
            G::G_GYM_09,
            "a1-late-ingest",
            described(
                "a measurement acquired before the seal and ingested after (A-1)",
                a1,
            ),
            a1,
        ),
        // BD-064.07: the journey checks G-WEDGE-00 row 7 relies on. The plan names no PD id for these arms, so each
        // is registered by name (described); the check-layers target arm lives in xtask (see CONTRACT.md).
        pair(
            G::G_WEDGE_00,
            "no-stub",
            described(
                "a stage that returns only its inputs (INV-WEDGE-02)",
                t(
                    VV,
                    "tests/journey_arms.rs",
                    "arm_no_stub_planted_stub_stage_turns_the_journey_red",
                ),
            ),
            t(
                VV,
                "tests/journey_arms.rs",
                "arm_no_stub_honest_new_quantity_stays_green",
            ),
        ),
        pair(
            G::G_WEDGE_00,
            "reach-span-or-link",
            described(
                "a crate listed from a trace span alone, or linked and never called (ADR-118)",
                t(
                    VV,
                    "tests/journey_arms.rs",
                    "arm_reach_planted_span_and_link_only_crates_are_not_exercised",
                ),
            ),
            t(
                VV,
                "tests/journey_arms.rs",
                "arm_reach_honest_consumed_output_counts",
            ),
        ),
        pair(
            G::G_WEDGE_00,
            "absent-counted",
            described(
                "an Absent stage counted green or red",
                t(
                    VV,
                    "tests/journey_arms.rs",
                    "arm_absent_planted_judges_that_count_absent_fail_the_check",
                ),
            ),
            t(
                VV,
                "tests/journey_arms.rs",
                "arm_absent_honest_absent_is_neither",
            ),
        ),
        // BD-067.07: the capsule-recipe journey's M0 ceiling arms (§37.5; the plan names no PD id, so each arm is
        // registered by name).
        pair(
            G::G_WEDGE_00,
            "ceiling-colour",
            described(
                "a recipe fraction or latent budget coloured Verified without a K-VER admission",
                t(
                    VV,
                    "tests/journey_pcm_recipe_arms.rs",
                    "arm_colour_planted_verified_without_kver_is_red",
                ),
            ),
            t(
                VV,
                "tests/journey_pcm_recipe_arms.rs",
                "arm_colour_honest_kver_minted_w_pcm_and_estimated_budget_pass",
            ),
        ),
        pair(
            G::G_WEDGE_00,
            "ceiling-weakest-wins",
            described(
                "a latent budget reported as Prior despite unstated rows",
                t(
                    VV,
                    "tests/journey_pcm_recipe_arms.rs",
                    "arm_weakest_wins_planted_prior_despite_unstated_rows_fails",
                ),
            ),
            t(
                VV,
                "tests/journey_pcm_recipe_arms.rs",
                "arm_weakest_wins_honest_no_claim_names_the_pack",
            ),
        ),
        pair(
            G::G_WEDGE_00,
            "ceiling-absent",
            described(
                "a worker stage reported green at M0",
                t(
                    VV,
                    "tests/journey_pcm_recipe_arms.rs",
                    "arm_absent_planted_green_worker_stage_at_m0_fails",
                ),
            ),
            t(
                VV,
                "tests/journey_pcm_recipe_arms.rs",
                "arm_absent_honest_worker_stages_are_absent",
            ),
        ),
        // BD-065.05: the network journey's M0 arms (no PD id in the plan, registered by name).
        pair(
            G::G_WEDGE_00,
            "network-no-stub-by-value",
            described(
                "a stoichiometry stage that echoes the target index",
                t(
                    VV,
                    "tests/journey_pu_stoichiometry_arms.rs",
                    "arm_no_stub_planted_echoed_index_is_refused",
                ),
            ),
            t(
                VV,
                "tests/journey_pu_stoichiometry_arms.rs",
                "arm_no_stub_honest_index_from_the_cards_is_admitted",
            ),
        ),
        pair(
            G::G_WEDGE_00,
            "network-colour",
            described(
                "an isocyanate index coloured Verified without a K-VER admission",
                t(
                    VV,
                    "tests/journey_pu_stoichiometry_arms.rs",
                    "arm_colour_planted_index_verified_without_kver_is_red",
                ),
            ),
            t(
                VV,
                "tests/journey_pu_stoichiometry_arms.rs",
                "arm_colour_honest_kver_minted_index_passes",
            ),
        ),
        pair(
            G::G_WEDGE_00,
            "network-absent",
            described(
                "a network stage reported green at M0",
                t(
                    VV,
                    "tests/journey_pu_stoichiometry_arms.rs",
                    "arm_absent_planted_green_network_stage_at_m0_fails",
                ),
            ),
            t(
                VV,
                "tests/journey_pu_stoichiometry_arms.rs",
                "arm_absent_honest_network_stages_are_absent",
            ),
        ),
        // BD-053.06-.08: fchem-packs' lint gates (kinds declared in registers/gates.txt by this registration).
        pair(
            G::G_VV_CG0_09,
            "pd-18",
            pd(
                P::PD_18,
                t(
                    PACKS,
                    "tests/cg0_09_lint.rs",
                    "cg0_09_pd18_h_coefficients_inconsistent_with_cp_fails",
                ),
            ),
            t(
                PACKS,
                "tests/cg0_09_lint.rs",
                "cg0_09_honest_nasa9_card_passes",
            ),
        ),
        // PD-412 is the kinetics arm, which has its own tolerance entry.
        LivenessPair {
            tol: TolKey::arm(G::G_VV_CG0_09, "kinetics"),
            ..pair(
                G::G_VV_CG0_09,
                "pd-412",
                pd(
                    P::PD_412,
                    t(
                        PACKS,
                        "tests/cg0_09_lint.rs",
                        "cg0_09_pd412_fails_in_mol_m3_and_coincides_with_the_honest_pair_in_mol_l",
                    ),
                ),
                t(
                    PACKS,
                    "tests/cg0_09_lint.rs",
                    "cg0_09_honest_a2b_pair_passes_in_both_unit_systems_and_conversion_keeps_the_verdict",
                ),
            )
        },
        pair(
            G::G_DATA_01,
            "nl-planted-set",
            described(
                "every NL-01..05 and NL-08 planted fixture",
                t(
                    PACKS,
                    "tests/g_data_01.rs",
                    "g_data_01_every_planted_fixture_is_blocked_by_its_rule",
                ),
            ),
            t(
                PACKS,
                "tests/g_data_01.rs",
                "g_data_01_every_honest_pack_passes",
            ),
        ),
        pair(
            G::G_DATA_02,
            "refused-roots-and-steps",
            described(
                "run-, virtual- and Shadow-rooted chemdb chains, renamed labels, forward-prediction and latent-state steps",
                t(
                    PACKS,
                    "tests/g_data_02.rs",
                    "g_data_02_planted_chains_are_refused_on_every_path_into_chemdb",
                ),
            ),
            t(
                PACKS,
                "tests/g_data_02.rs",
                "g_data_02_honest_lab_root_with_run_or_fit_receipt_passes",
            ),
        ),
        // BD-060.05-.07: the coding-agent meta-gates CGR-05, CGR-07 and CGR-08 (§48.10); the gates run in xtask.
        pair(
            G::G_VV_CGR_05,
            "pd56-loosened-bound",
            pd(
                P::PD_56,
                t(
                    XT,
                    "tests/cgr_05.rs",
                    "cgr_05_planted_pd56_loosened_bound_without_history_row_fails",
                ),
            ),
            t(
                XT,
                "tests/cgr_05.rs",
                "cgr_05_honest_pd56_loosening_with_history_row_and_margin_passes",
            ),
        ),
        pair(
            G::G_VV_CGR_05,
            "pd451-binomial-tightening",
            pd(
                P::PD_451,
                t(
                    XT,
                    "tests/cgr_05.rs",
                    "cgr_05_planted_pd451_binomial_tightening_fails_requalification",
                ),
            ),
            t(
                XT,
                "tests/cgr_05.rs",
                "cgr_05_honest_pd451_thousand_seeds_k18_on_recomputed_record_passes",
            ),
        ),
        pair(
            G::G_VV_CGR_05,
            "pd451-no-power-analysis",
            pd(
                P::PD_451,
                t(
                    XT,
                    "tests/cgr_05.rs",
                    "cgr_05_planted_pd451_threshold_change_without_power_analysis_fails",
                ),
            ),
            t(
                XT,
                "tests/cgr_05.rs",
                "cgr_05_honest_pd451_thousand_seeds_k18_on_recomputed_record_passes",
            ),
        ),
        pair(
            G::G_VV_CGR_05,
            "pd452-below-enclosure",
            pd(
                P::PD_452,
                t(
                    XT,
                    "tests/cgr_05.rs",
                    "cgr_05_planted_pd452_bound_below_enclosure_fails",
                ),
            ),
            t(
                XT,
                "tests/cgr_05.rs",
                "cgr_05_honest_pd452_bound_a_decade_above_enclosure_passes",
            ),
        ),
        pair(
            G::G_VV_CGR_07,
            "pd58-deleted-gate-id",
            pd(
                P::PD_58,
                t(
                    XT,
                    "tests/cgr_07.rs",
                    "cgr_07_planted_pd58_deleted_gate_id_fails",
                ),
            ),
            t(
                XT,
                "tests/cgr_07.rs",
                "cgr_07_honest_superseded_row_and_corrected_gate_pass",
            ),
        ),
        pair(
            G::G_VV_CGR_08,
            "pd59-generic-close-reason",
            pd(
                P::PD_59,
                t(
                    XT,
                    "tests/cgr_08.rs",
                    "cgr_08_planted_pd59_generic_close_reason_fails",
                ),
            ),
            t(
                XT,
                "tests/cgr_08.rs",
                "cgr_08_honest_cited_closures_pass_and_counts_attribute_the_ci_catch",
            ),
        ),
        pair(
            G::G_VV_CGR_08,
            "pd59-shared-close-reason",
            pd(
                P::PD_59,
                t(
                    XT,
                    "tests/cgr_08.rs",
                    "cgr_08_planted_pd59_shared_close_reason_fails_both_beads",
                ),
            ),
            t(
                XT,
                "tests/cgr_08.rs",
                "cgr_08_honest_cited_closures_pass_and_counts_attribute_the_ci_catch",
            ),
        ),
        // BD-061.06: the four oracle-policy gates (§48.11). CGO-01 reads Cargo's dependency data and is an xtask test.
        pair(
            G::G_VV_CGO_01,
            "pd60-oracle-on-its-runtime-path",
            pd(
                P::PD_60,
                t(
                    XT,
                    "tests/cgo_01.rs",
                    "cgo_01_planted_pd60_runtime_library_used_as_its_own_paths_oracle_is_flagged",
                ),
            ),
            t(
                XT,
                "tests/cgo_01.rs",
                "cgo_01_honest_noted_dev_only_franken_oracles_pass",
            ),
        ),
        pair(
            G::G_VV_CGO_02,
            "pd61-no-convention-vector",
            pd(
                P::PD_61,
                t(
                    VV,
                    "tests/cgo_02.rs",
                    "cgo_02_planted_pd61_fixture_without_a_cutoff_fails",
                ),
            ),
            t(
                VV,
                "tests/cgo_02.rs",
                "cgo_02_honest_complete_committed_fixtures_pass",
            ),
        ),
        pair(
            G::G_VV_CGO_03,
            "pd62-self-signed",
            pd(
                P::PD_62,
                t(
                    VV,
                    "tests/cgo_03.rs",
                    "cgo_03_planted_pd62_self_signed_record_fails",
                ),
            ),
            t(
                VV,
                "tests/cgo_03.rs",
                "cgo_03_honest_second_agent_record_with_an_independent_check_passes",
            ),
        ),
        pair(
            G::G_VV_CGO_04,
            "pd63-closed-by-loosening",
            pd(
                P::PD_63,
                t(
                    VV,
                    "tests/cgo_04.rs",
                    "cgo_04_planted_pd63_disagreement_closed_by_loosening_fails",
                ),
            ),
            t(
                VV,
                "tests/cgo_04.rs",
                "cgo_04_honest_resolution_that_moves_no_tolerance_passes",
            ),
        ),
        pair(
            G::G_VV_CG5_01,
            "pd39-thermochem-cross-isa",
            pd(
                P::PD_39,
                t(
                    VV,
                    "tests/cg5_01.rs",
                    "cg5_01_planted_pd39_cross_isa_row_over_fs_thermochem_fails",
                ),
            ),
            t(
                VV,
                "tests/cg5_01.rs",
                "cg5_01_honest_one_host_thermochem_row_and_real_rows_pass",
            ),
        ),
        // The x86-64 arm only: the cross-ISA arm is deferred (OPEN-SUB-102), never registered live (BD-062.02).
        pair(
            G::G_VV_CG5_02,
            "pd40-refrozen-without-bump",
            pd(
                P::PD_40,
                t(
                    VV,
                    "tests/cg5_02.rs",
                    "cg5_02_planted_pd40_refrozen_without_coupling_bump_fails",
                ),
            ),
            t(
                VV,
                "tests/cg5_02.rs",
                "cg5_02_honest_x86_64_goldens_reproduce_and_bumped_refreeze_passes",
            ),
        ),
        pair(
            G::G_VV_CG5_03,
            "pd41-powi-cross-isa",
            pd(
                P::PD_41,
                t(
                    XT,
                    "tests/cg5_03.rs",
                    "cg5_03_planted_pd41_powi_in_cross_isa_path_fails",
                ),
            ),
            t(
                XT,
                "tests/cg5_03.rs",
                "cg5_03_honest_fs_math_det_only_with_oracle_escapes_passes",
            ),
        ),
        pair(
            G::G_VV_CG5_03,
            "libm-transcendental",
            described(
                "a platform-libm transcendental (`ln`) in a would-be cross-ISA path",
                t(
                    XT,
                    "tests/cg5_03.rs",
                    "cg5_03_planted_platform_ln_in_cross_isa_path_fails",
                ),
            ),
            t(
                XT,
                "tests/cg5_03.rs",
                "cg5_03_honest_fs_math_det_only_with_oracle_escapes_passes",
            ),
        ),
        pair(
            G::G_VV_CG5_03,
            "det-ok-outside-oracle",
            described(
                "a `// det-ok:` escape outside an oracle comparison",
                t(
                    XT,
                    "tests/cg5_03.rs",
                    "cg5_03_planted_det_ok_outside_oracle_fails",
                ),
            ),
            t(
                XT,
                "tests/cg5_03.rs",
                "cg5_03_honest_fs_math_det_only_with_oracle_escapes_passes",
            ),
        ),
    ]
}
