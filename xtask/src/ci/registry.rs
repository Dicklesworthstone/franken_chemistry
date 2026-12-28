//! The registered checks of `cargo xtask ci` (BD-027.02; plan §46.1, §47.5, §47.6; INV-WEDGE-01).
//!
//! [`REGISTRY`] lists every §47.5 check with its lane, how it runs, the bead that owns it, its timeout and its arms:
//! the planted and honest tests that show it can fail and can pass (CGR-06, BD-027.05). A check that exists runs as a
//! subcommand of this xtask binary on the candidate tree (its honest run), as a `cargo test` battery, in process (the
//! no-GitHub-Actions check), or as the journeys step (BD-068.01). A check the plan lists that does not exist yet is
//! registered as [`Kind::Missing`] with its owning bead: a named failure on every run, never a skip.
//!
//! [`self_check`] fails when a check the plan lists ([`EXPECTED`]) is not registered in its lane, when a name is
//! registered twice, or when an existing check has no planted or no honest arm. [`check_arm_sources`] reads each arm's
//! test file and fails when a registered arm is missing, is not a `#[test]`, or is `#[ignore]`d (CGR-06).
//!
//! Defaults where the plan is silent [U]: checks created after BD-027 join this registry in their own beads (BD-027.02
//! [U]); a check that cannot run fails the run (fail closed); the per-merge lane runs every check on the candidate's
//! working tree through the rch shim. What green does NOT prove: that the arms here are every arm a check has (they
//! are the registered ones), or that a check can see what its own NOT-checked list excludes.

use std::collections::BTreeSet;
use std::path::Path;

use super::lanes::Lane;

/// Which direction an arm test covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dirs {
    /// It plants a defect and asserts the check fails on it.
    Planted,
    /// It asserts the check passes an honest control.
    Honest,
    /// One test asserts both (a planted defect fails and its honest twin passes).
    Both,
}

impl Dirs {
    /// Whether it covers the planted direction.
    #[must_use]
    pub const fn planted(self) -> bool {
        matches!(self, Dirs::Planted | Dirs::Both)
    }

    /// Whether it covers the honest direction.
    #[must_use]
    pub const fn honest(self) -> bool {
        matches!(self, Dirs::Honest | Dirs::Both)
    }
}

/// One arm: a libtest test in a package's integration-test target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Arm {
    /// The workspace package containing this integration test.
    pub package: &'static str,
    /// The `[[test]]` target (`tests/<target>.rs`), or a bridge's test module (`src/<module>.rs`).
    pub target: &'static str,
    /// The test function.
    pub test: &'static str,
    /// What it covers.
    pub dirs: Dirs,
}

/// How a registered check runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `<xtask> <args…>` on the candidate tree.
    Xtask(&'static [&'static str]),
    /// `cargo test -j 1 --locked --no-fail-fast -p <package> --test <t>…` through the rch shim; the battery's tests are its arms.
    Battery {
        /// The package.
        package: &'static str,
        /// Its test targets.
        tests: &'static [&'static str],
    },
    /// `cargo test -j 1 --locked --no-fail-fast --manifest-path <manifest> --lib <module>::` through the rch shim, for
    /// a crate with its own workspace (the web/wasm bridge). libtest names its tests `<module>::<test>`, and so do its
    /// arms; the arm sources are `<manifest dir>/src/<module>.rs`.
    Bridge {
        /// The crate's Cargo.toml, relative to the workspace root.
        manifest: &'static str,
        /// Its package name.
        package: &'static str,
        /// The test module inside its library.
        module: &'static str,
    },
    /// The plan lists it; it does not exist yet (a named failure).
    Missing {
        /// The bead that builds it.
        owner: &'static str,
    },
    /// No file under `.github/workflows/` (BD-027.04, BD-027.06), in process.
    NoGithubActions,
    /// The rendered candidate and its four altered copies (FW-68.01).
    WebGates,
    /// Every `EveryMerge` journey through `xtask journey run` (BD-068.01).
    Journeys,
}

/// A registered check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// Its name in the CI log.
    pub name: &'static str,
    /// The lane it runs in.
    pub lane: Lane,
    /// How it runs.
    pub kind: Kind,
    /// The bead that owns the check.
    pub bead: &'static str,
    /// The ids it enforces (§47.5).
    pub ids: &'static str,
    /// Its wall limit, seconds.
    pub timeout_s: u64,
    /// Its arms.
    pub arms: &'static [Arm],
}

const fn x(target: &'static str, test: &'static str, dirs: Dirs) -> Arm {
    arm("xtask", target, test, dirs)
}

const fn rt(target: &'static str, test: &'static str, dirs: Dirs) -> Arm {
    arm("fchem-runtime", target, test, dirs)
}

const fn arm(package: &'static str, target: &'static str, test: &'static str, dirs: Dirs) -> Arm {
    Arm {
        package,
        target,
        test,
        dirs,
    }
}

use Dirs::{Both, Honest, Planted};

const fn xtask(
    name: &'static str,
    args: &'static [&'static str],
    bead: &'static str,
    ids: &'static str,
    timeout_s: u64,
    arms: &'static [Arm],
) -> Entry {
    Entry {
        name,
        lane: Lane::Merge,
        kind: Kind::Xtask(args),
        bead,
        ids,
        timeout_s,
        arms,
    }
}

const fn missing(name: &'static str, lane: Lane, owner: &'static str, ids: &'static str) -> Entry {
    Entry {
        name,
        lane,
        kind: Kind::Missing { owner },
        bead: owner,
        ids,
        timeout_s: 1,
        arms: &[],
    }
}

/// Every registered check, in run order within each lane.
pub const REGISTRY: &[Entry] = &[
    xtask(
        "check-beads-hygiene",
        &["check-beads-hygiene"],
        "BD-074.07",
        "CGR-06; CGR-08",
        120,
        &[
            x(
                "beads_hygiene",
                "planted_stale_wetlab_dangling_and_closed_open_blocker_fail",
                Planted,
            ),
            x(
                "beads_hygiene",
                "honest_clean_beads_graph_and_live_workspace_pass",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-formal-pins",
        &["check-formal-pins"],
        "FW-71.05",
        "NL-07; INV-SUB-12; CGR-06",
        120,
        &[
            x(
                "formal_pins",
                "planted_rust_drift_pin_fails",
                Planted,
            ),
            x(
                "formal_pins",
                "honest_workspace_formal_pins_pass",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-probe-sync",
        &["check-probe-sync"],
        "BD-027.30",
        "G-SUB-03; G-SUB-07; CGR-06",
        120,
        &[
            x(
                "probe_sync",
                "planted_missing_overlay_and_rchignore_exclusion_fail",
                Planted,
            ),
            x(
                "probe_sync",
                "honest_workspace_and_overlay_mirror_pass",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-schedule",
        &["check-schedule"],
        "BD-017",
        "G-SUB-05; INV-SUB-15",
        300,
        &[
            x(
                "g_sub_05_schedule",
                "g_sub_05_arm1_off_row_crate_planted_fails_and_honest_skeleton_passes",
                Both,
            ),
            x(
                "g_sub_05_schedule",
                "g_sub_05_arm2_unopened_edge_planted_fails_and_downward_open_edge_passes",
                Both,
            ),
            x(
                "g_sub_05_schedule",
                "g_sub_05_arm3_probe_and_harness_deps_fail_and_clean_passes",
                Both,
            ),
            x(
                "g_sub_05_schedule",
                "g_sub_05_arm4_third_live_probe_fails_and_two_live_probes_pass",
                Both,
            ),
            x(
                "g_sub_05_schedule",
                "g_sub_05_arm5_alias_names_adr_001_002_fail_and_canonical_names_pass",
                Both,
            ),
        ],
    ),
    xtask(
        "check-scope",
        &["check-scope"],
        "BD-021",
        "G-SUB-07; KILL-SUB-04",
        300,
        &[x(
            "g_sub_07_loc",
            "g_sub_07_arm4_scope_smuggled_module_family_fails_and_in_charter_passes",
            Both,
        )],
    ),
    xtask(
        "loc",
        &["loc", "--no-git-churn", "--merge-base"],
        "BD-021",
        "G-SUB-07",
        300,
        &[
            x(
                "g_sub_07_loc",
                "g_sub_07_arm1_ceiling_feature_overrun_fails_and_net_negative_refactor_passes",
                Both,
            ),
            x(
                "g_sub_07_loc",
                "g_sub_07_arm2_pd_252_debt_due_date_passes_on_due_date_and_fails_day_after",
                Both,
            ),
        ],
    ),
    xtask(
        "check-contracts",
        &["check-contracts"],
        "BD-022",
        "INV-SUB-13; CGR-07",
        300,
        &[
            x(
                "g_contracts_layers",
                "inv_sub_13_arm1_missing_heading_fails_and_filled_template_passes",
                Both,
            ),
            x(
                "g_contracts_layers",
                "inv_sub_13_arm2_renamed_determinism_heading_fails_and_exact_strings_pass",
                Both,
            ),
            x(
                "g_contracts_layers",
                "cgr_07_arm3_real_git_shrink_unmoved_fails_and_moved_cut_passes",
                Both,
            ),
        ],
    ),
    xtask(
        "check-layers",
        &["check-layers"],
        "BD-022",
        "§44.2; INV-WEDGE-01",
        300,
        &[x(
            "g_contracts_layers",
            "inv_wedge_01_arm4_layers_upward_gym_and_journeys_fail_while_downward_passes",
            Both,
        )],
    ),
    xtask(
        "journey-schema-lint",
        &["journey", "--check-schema", "--lint"],
        "BD-018",
        "INV-WEDGE-01; INV-SUB-05",
        300,
        &[
            x(
                "g_inv_wedge_01_journeys",
                "bd_018_03_check_schema_rejects_all_six_defects_with_file_field_rule",
                Planted,
            ),
            x(
                "g_inv_wedge_01_journeys",
                "bd_018_03_check_schema_accepts_real_tree_and_honest_metadata",
                Honest,
            ),
            x(
                "g_inv_wedge_01_journeys",
                "bd_018_05_pd_455_arm1_constant_branch_planted_fails_and_foam_morphology_passes",
                Both,
            ),
            x(
                "g_inv_wedge_01_journeys",
                "bd_018_05_pd_455_arm2_cfg_softtouch_fails_and_scientific_names_pass",
                Both,
            ),
        ],
    ),
    xtask(
        "check-chem-claims",
        &["check-chem-claims"],
        "BD-059",
        "CGR-01; CGR-02",
        300,
        &[
            x(
                "cgr_01",
                "cgr_01_planted_pd52_changed_implementation_fails",
                Planted,
            ),
            x(
                "cgr_01",
                "cgr_01_honest_pd52_changed_implementation_row_ungated_passes",
                Honest,
            ),
            x(
                "cgr_01",
                "cgr_01_planted_pd450_graph_row_with_balance_certificate_fails",
                Planted,
            ),
            x(
                "cgr_01",
                "cgr_01_honest_pd450_graph_balance_gibson_ashby_passes",
                Honest,
            ),
            x(
                "cgr_02",
                "cgr_02_planted_pd53_holdout_below_a_quarter_fails",
                Planted,
            ),
            x(
                "cgr_02",
                "cgr_02_honest_pd53_holdout_at_a_quarter_passes",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-slots",
        &["check-slots"],
        "BD-048; BD-350",
        "G-RUNG-09",
        300,
        &[
            x("check_slots", "planted_orphan_output_type_fails", Planted),
            x("check_slots", "planted_unresolved_consumer_fails", Planted),
            x(
                "check_slots",
                "planted_unmarked_boundary_type_fails",
                Planted,
            ),
            x(
                "check_slots",
                "bd_350_01_planted_slot_spec_without_semantics_fails",
                Planted,
            ),
            x("check_slots", "honest_toy_workspace_passes", Honest),
            x(
                "check_slots",
                "bd_350_01_honest_all_slots_carry_semantics_passes",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-corpus-licenses",
        &["check-corpus-licenses"],
        "BD-054; BD-550",
        "NL-04; NL-05; G-DATA-06; G-DATA-93; KILL-DATA-90",
        600,
        &[
            x(
                "g_data_06",
                "planted_arms_are_rejected_100_percent",
                Planted,
            ),
            x(
                "check_corpus_licenses",
                "honest_baseline_passes_every_live_check_and_never_passes_9_and_10",
                Honest,
            ),
            x(
                "g_data_93_hooks",
                "checks_9_and_10_planted_breaches_fire_kill_data_90_with_verbatim_51_1_response",
                Planted,
            ),
            x(
                "g_data_93_hooks",
                "pass1_hardening_duplicate_subject_transitive_freeze_and_lineage",
                Planted,
            ),
            x(
                "g_data_93_hooks",
                "real_workspace_runs_checks_9_and_10_live_and_passes",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-non-deletion",
        &["check-non-deletion"],
        "BD-060",
        "CGR-07",
        300,
        &[
            x(
                "cgr_07",
                "cgr_07_planted_pd58_deleted_gate_id_fails",
                Planted,
            ),
            x(
                "cgr_07",
                "cgr_07_honest_superseded_row_and_corrected_gate_pass",
                Honest,
            ),
            // The lane itself, over the six checks that read the past from the merge base.
            x(
                "ci_history",
                "a_committed_break_of_each_history_rule_fails_the_lane",
                Planted,
            ),
            x(
                "ci_history",
                "a_lane_without_a_real_merge_base_fails_every_history_check",
                Planted,
            ),
            x(
                "ci_history",
                "a_commit_that_only_adds_passes_the_lane",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-tolerances",
        &["check-tolerances"],
        "BD-060",
        "CGR-05",
        300,
        &[
            x(
                "cgr_05",
                "cgr_05_planted_pd56_loosened_bound_without_history_row_fails",
                Planted,
            ),
            x(
                "cgr_05",
                "cgr_05_honest_pd56_loosening_with_history_row_and_margin_passes",
                Honest,
            ),
            x(
                "cgr_05",
                "cgr_05_planted_pd452_bound_below_enclosure_fails",
                Planted,
            ),
            x(
                "cgr_05",
                "cgr_05_honest_pd452_bound_a_decade_above_enclosure_passes",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-closures",
        &["check-closures"],
        "BD-060",
        "CGR-08",
        300,
        &[
            x(
                "cgr_08",
                "cgr_08_planted_pd59_generic_close_reason_fails",
                Planted,
            ),
            x(
                "cgr_08",
                "cgr_08_planted_pd59_shared_close_reason_fails_both_beads",
                Planted,
            ),
            x(
                "cgr_08",
                "cgr_08_honest_cited_closures_pass_and_counts_attribute_the_ci_catch",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-oracles",
        &["check-oracles"],
        "BD-061",
        "CGO-01",
        300,
        &[
            x(
                "cgo_01",
                "cgo_01_planted_pd60_runtime_library_used_as_its_own_paths_oracle_is_flagged",
                Planted,
            ),
            x(
                "cgo_01",
                "cgo_01_honest_noted_dev_only_franken_oracles_pass",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-det-lints",
        &["check-det-lints"],
        "BD-062",
        "CG5-03",
        300,
        &[
            x(
                "cg5_03",
                "cg5_03_planted_pd41_powi_in_cross_isa_path_fails",
                Planted,
            ),
            x(
                "cg5_03",
                "cg5_03_planted_platform_ln_in_cross_isa_path_fails",
                Planted,
            ),
            x(
                "cg5_03",
                "cg5_03_planted_det_ok_outside_oracle_fails",
                Planted,
            ),
            x(
                "cg5_03",
                "cg5_03_honest_fs_math_det_only_with_oracle_escapes_passes",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-cargo-env",
        &["check-cargo-env"],
        "BD-030",
        "RULE 1.1; §46.3",
        120,
        &[
            x("cargo_env", "a_config_without_the_env_entry_fails", Planted),
            x("cargo_env", "a_config_with_a_value_above_8_fails", Planted),
            x("cargo_env", "the_committed_config_passes", Honest),
        ],
    ),
    xtask(
        "check-color",
        &["check-color"],
        "BD-023",
        "CGR-03; CGR-04; ADR-004",
        1200,
        &[
            x(
                "cgr_03",
                "cgr_03_planted_pd54_validated_literal_in_rung_crate_fails",
                Planted,
            ),
            x(
                "cgr_03",
                "cgr_03_planted_public_admitted_colour_field_fails",
                Planted,
            ),
            x(
                "cgr_03",
                "cgr_03_planted_public_raw_colour_field_fails",
                Planted,
            ),
            x(
                "cgr_03",
                "cgr_03_honest_tests_admit_handle_and_declaration_pass",
                Honest,
            ),
            x(
                "cgr_04",
                "cgr_04_planted_pd55_rung_api_returning_authority_type_fails",
                Planted,
            ),
            x(
                "cgr_04",
                "cgr_04_honest_rung_returning_plain_numbers_passes",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-substrate",
        &["check-substrate"],
        "BD-019",
        "G-SUB-02; G-SUB-04; INV-SUB-03/04/07/08/09/14",
        900,
        &[
            x("g_sub_04", "every_plant_fails_with_its_rule_named", Planted),
            x("g_sub_04", "honest_fixtures_pass_both_checks", Honest),
            x(
                "g_sub_02",
                "planted_caret_0_6_requirement_holds_a_second_id_and_fails_the_singleton_and_the_identity",
                Planted,
            ),
            x(
                "g_sub_02",
                "planted_git_vs_path_fs_split_fails_and_one_source_per_name_passes",
                Both,
            ),
        ],
    ),
    xtask(
        "check-runtime-identity",
        &["check-runtime-identity"],
        "BD-019",
        "G-SUB-02; G-SUB-106",
        600,
        &[
            x(
                "runtime_identity",
                "each_workspace_rule_both_ways_including_unapproved_version_and_source",
                Both,
            ),
            x(
                "runtime_identity",
                "static_cross_workspace_arm_both_ways",
                Both,
            ),
        ],
    ),
    xtask(
        "check-ratchet",
        &["check-ratchet"],
        "BD-025",
        "INV-SUB-06",
        600,
        &[
            x(
                "enum_ratchet_arms",
                "growth_arm_planted_fails_honest_passes_and_removal_restores",
                Both,
            ),
            x(
                "enum_ratchet_arms",
                "ceiling_arm_planted_fails_honest_passes",
                Both,
            ),
        ],
    ),
    xtask(
        "check-maturity",
        &["check-maturity"],
        "BD-024",
        "DR-X2-10; ADR-014; ADR-017",
        300,
        &[
            x(
                "maturity_arms",
                "level_arm_rank_strings_fail_l1_to_l5_pass",
                Both,
            ),
            x(
                "maturity_arms",
                "notation_arm_m_phase_as_month_fails_month_and_week_pass",
                Both,
            ),
        ],
    ),
    Entry {
        name: "no-github-actions",
        lane: Lane::Merge,
        kind: Kind::NoGithubActions,
        bead: "BD-027",
        ids: "§47.6 rule 1; G-SUB-103",
        timeout_s: 60,
        arms: &[
            x(
                "ci_gate",
                "no_github_actions_arm_a_workflow_file_fails",
                Planted,
            ),
            x(
                "ci_gate",
                "no_github_actions_arm_no_workflow_passes",
                Honest,
            ),
            x(
                "g_sub_103_dsr",
                "g_sub_103_qualify_and_aggregate_planted_and_honest_arms",
                Both,
            ),
            x(
                "g_sub_103_dsr",
                "g_sub_103_integrate_cas_checkouts_actions_and_trust_root_arms",
                Both,
            ),
        ],
    },
    Entry {
        name: "web-gates",
        lane: Lane::Merge,
        kind: Kind::WebGates,
        bead: "BD-001",
        ids: "FW-68.01",
        timeout_s: 210,
        arms: &[x(
            "ci_gate",
            "web_gates_require_all_four_rejections_and_the_clean_candidate",
            Both,
        )],
    },
    // Run the user-facing integration targets too. A successful journey does not exercise
    // a malformed CLI invocation, a foreign weighing record or reordered exposures.
    Entry {
        name: "formula-balance",
        lane: Lane::Merge,
        kind: Kind::Battery {
            package: "fchem-formula",
            tests: &["formula_cli"],
        },
        bead: "BD-034",
        ids: "§13.2; reaction balance and refusal",
        timeout_s: 1800,
        arms: &[
            arm(
                "fchem-formula",
                "formula_cli",
                "balance_cli_solves_primitive_coefficients_with_the_manual_verifiers_certificate",
                Honest,
            ),
            arm(
                "fchem-formula",
                "formula_cli",
                "balance_cli_refuses_ambiguity_unused_species_duplicate_compositions_and_wrong_sides",
                Planted,
            ),
        ],
    },
    Entry {
        name: "weighed-recipe",
        lane: Lane::Merge,
        kind: Kind::Battery {
            package: "fchem-formulation",
            tests: &["recipe_cli", "weighed_feed"],
        },
        bead: "BD-554",
        ids: "§31.8; shared calibration and article accounting",
        timeout_s: 1800,
        arms: &[
            arm(
                "fchem-formulation",
                "recipe_cli",
                "weighed_command_reconciles_a_whole_article_and_its_retained_components",
                Both,
            ),
            arm(
                "fchem-formulation",
                "weighed_feed",
                "shared_calibration_returns_sharp_bounds_and_feasible_joint_points",
                Honest,
            ),
            arm(
                "fchem-formulation",
                "weighed_feed",
                "mismatched_records_and_nonphysical_supports_refuse",
                Planted,
            ),
        ],
    },
    Entry {
        name: "exposure-history",
        lane: Lane::Merge,
        kind: Kind::Battery {
            package: "fchem-specimen",
            tests: &["exposure_history"],
        },
        bead: "BD-045",
        ids: "ExposureHistoryId; ordered specimen exposure",
        timeout_s: 1800,
        arms: &[
            arm(
                "fchem-specimen",
                "exposure_history",
                "exposure_metamorphic_reorder_changes_the_cache_key",
                Honest,
            ),
            arm(
                "fchem-specimen",
                "exposure_history",
                "exposure_unit_segment_refusals",
                Planted,
            ),
        ],
    },
    // FW-64.01 and .02: the native twin of web/src/alkane-census.test.ts, plus substituted and
    // stereoisomer censuses, so the counts run in CI.
    Entry {
        name: "alkane-census",
        lane: Lane::Merge,
        kind: Kind::Battery {
            package: "fchem-molgraph",
            tests: &["alkane_census", "substituted_census"],
        },
        bead: "BD-182",
        ids: "FW-64.01, FW-64.02; MoleculeId against OEIS A000602, A000598 and A000628",
        timeout_s: 1800,
        arms: &[
            arm(
                "fchem-molgraph",
                "alkane_census",
                "all_acyclic_saturated_carbon_skeletons_through_c12_agree_with_a000602",
                Honest,
            ),
            arm(
                "fchem-molgraph",
                "alkane_census",
                "census_rejects_erased_branches_and_literal_input_identity",
                Planted,
            ),
            arm(
                "fchem-molgraph",
                "substituted_census",
                "polya_counts_reproduce_the_three_oeis_sequences",
                Honest,
            ),
            arm(
                "fchem-molgraph",
                "substituted_census",
                "every_alkyl_group_gives_one_alcohol_and_one_chloride_per_a000598",
                Honest,
            ),
            arm(
                "fchem-molgraph",
                "substituted_census",
                "every_alkane_stereoisomer_through_c12_is_one_identity_per_a000628",
                Honest,
            ),
            arm(
                "fchem-molgraph",
                "substituted_census",
                "censuses_reject_dropped_stereo_marks_and_dropped_substituents",
                Planted,
            ),
        ],
    },
    // FW-63: one table through the library, the CLI examples and the bridge's own functions. The bridge has its own
    // workspace, so the root workspace's batteries cannot reach it.
    Entry {
        name: "bridge-edges",
        lane: Lane::Merge,
        kind: Kind::Bridge {
            manifest: "web/wasm/Cargo.toml",
            package: "fchem-web",
            module: "edges",
        },
        bead: "BD-001",
        ids: "FW-63.01-.03; crates/fchem-elements/tests/data/edges.toml",
        timeout_s: 1800,
        arms: &[
            arm("fchem-web", "edges", "edges::composition_and_mass", Honest),
            arm("fchem-web", "edges", "edges::smiles_identity", Honest),
            arm("fchem-web", "edges", "edges::declared_sides", Honest),
            arm("fchem-web", "edges", "edges::shared_calibration", Honest),
            arm(
                "fchem-web",
                "edges",
                "edges::planted_rows_with_wrong_expectations_fail",
                Planted,
            ),
        ],
    },
    Entry {
        name: "journeys",
        lane: Lane::Merge,
        kind: Kind::Journeys,
        bead: "BD-068",
        ids: "§37.0; D-002; INV-WEDGE-03",
        timeout_s: 3000,
        arms: &[
            x(
                "ci_registry",
                "merge_runs_the_user_workflow_integration_targets",
                Honest,
            ),
            x(
                "ci_registry",
                "a_battery_cannot_claim_unscheduled_arms",
                Planted,
            ),
            x(
                "journey_e2e",
                "illustrative_quantities_and_withholding_survive_the_json_boundary",
                Both,
            ),
            x(
                "journey_e2e",
                "coating_partial_and_revoked_receipts_do_not_publish_the_affected_quantities",
                Both,
            ),
            x("ci_journeys", "red_receipts_are_red", Planted),
            x(
                "ci_journeys",
                "one_coating_receipt_cannot_stand_in_for_all_four_profiles",
                Planted,
            ),
            x(
                "ci_journeys",
                "journeys_whose_receipts_are_not_red_pass_the_step",
                Honest,
            ),
            x(
                "ci_journeys",
                "a_refusal_without_its_event_and_with_integrity_fail_is_red",
                Planted,
            ),
            x(
                "ci_journeys",
                "absent_and_allowed_refusals_are_not_red",
                Honest,
            ),
            x(
                "ci_journeys",
                "a_derived_refusal_with_its_event_and_integrity_pass_is_not_red",
                Honest,
            ),
        ],
    },
    xtask(
        "check-stack-lock",
        &["check-stack-lock"],
        "BD-020",
        "G-SUB-03; G-SUB-10; G-SUB-105",
        180,
        &[
            x(
                "g_sub_03_stack_lock",
                "g_sub_03_planted_rev_mismatch_confinement_and_revless_fail",
                Planted,
            ),
            x(
                "g_sub_03_stack_lock",
                "g_sub_03_honest_transitive_chains_and_live_repo_pass",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-licenses",
        &["check-licenses"],
        "BD-026",
        "G-SUB-10; G-SUB-11; trusted boundary; clean-room lint",
        180,
        &[
            x(
                "g_sub_10_licenses",
                "g_sub_10_planted_gpl_dev_dep_null_file_override_and_clean_room_fail",
                Planted,
            ),
            x(
                "g_sub_10_licenses",
                "g_sub_10_honest_closure_fd19_rider_and_live_repo_pass",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-journey-coverage",
        &["check-journey-coverage"],
        "BD-068.02",
        "G-SUB-06; KILL-WEDGE-10",
        180,
        &[
            x(
                "g_sub_06_journey_coverage",
                "g_sub_06_planted_14d_linked_only_and_noop_freeze_fail_with_rule7",
                Planted,
            ),
            x(
                "g_sub_06_journey_coverage",
                "g_sub_06_honest_exercised_and_13d_and_exempt_pass",
                Honest,
            ),
            x(
                "g_sub_06_journey_coverage",
                "bd_068_02_every_growth_of_the_public_surface_is_a_finding",
                Both,
            ),
            x(
                "g_sub_06_journey_coverage",
                "bd_068_03_planted_a_crate_no_journey_names_freezes",
                Planted,
            ),
            x(
                "g_sub_06_journey_coverage",
                "bd_068_03_planted_a_crate_that_is_only_linked_freezes",
                Planted,
            ),
            x(
                "g_sub_06_journey_coverage",
                "bd_068_03_planted_a_crate_whose_only_call_is_a_no_op_freezes",
                Planted,
            ),
            x(
                "g_sub_06_journey_coverage",
                "bd_068_03_honest_a_crate_whose_output_a_stage_consumed_passes",
                Honest,
            ),
            x(
                "g_sub_06_journey_coverage",
                "bd_068_04_property_1000_seeded_receipt_histories",
                Honest,
            ),
        ],
    ),
    xtask(
        "plan-check",
        &["plan", "check", "--rendered", "--require-scope"],
        "BD-600",
        "G-VV-100; G-VV-101; G-VV-102",
        180,
        &[
            x(
                "plan_compiler",
                "bd_600_06_and_11_g_vv_102_compiler_8_checks_3_50_5_rules_and_pd456",
                Both,
            ),
            x(
                "plan_compiler",
                "bd_600_07_and_11_g_vv_100_evaluator_and_200_seeded_metamorphic",
                Both,
            ),
            x(
                "plan_compiler",
                "bd_600_08_and_09_render_determinism_200_seeded_roundtrip_regen_and_cli",
                Both,
            ),
            x(
                "g_vv_101_consequences",
                "bd_610_01_02_03_08_09_scope_rule7_fixture_pd15_and_pd458",
                Both,
            ),
            x(
                "g_vv_101_consequences",
                "bd_610_06_07_10_pu_series_single_law_and_month3_cli_e2e",
                Both,
            ),
            x(
                "g_vv_101_consequences",
                "bd_610_06_pu_series_removal_honest_and_planted_adjacency_arms",
                Both,
            ),
            x(
                "g_vv_101_consequences",
                "bd_610_07_single_law_failure_honest_and_planted_overreach_arms",
                Both,
            ),
            x(
                "g_vv_101_consequences",
                "bd_610_08_rule7_63_arm_recomputed_figures_and_1000_seeded_upward_shift",
                Both,
            ),
            x(
                "g_vv_101_consequences",
                "bd_610_09_pd15_counterexample_and_pd458_cli_status_map_arms",
                Both,
            ),
        ],
    ),
    xtask(
        "plan-schedule",
        &["plan", "schedule"],
        "BD-601",
        "G-PORT-102; §54.16; ADR-116",
        180,
        &[
            x(
                "g_port_102_schedule",
                "bd_601_01_and_02_capacity_loader_64_permutations_and_edge_classification",
                Both,
            ),
            x(
                "g_port_102_schedule",
                "bd_601_04_ab_fixture_preemption_and_256_seeded_rcpsp_properties",
                Both,
            ),
            x(
                "g_port_102_schedule",
                "bd_601_03_to_13_scenarios_reconciliation_five_g_port_102_arms_and_cli_e2e",
                Both,
            ),
            x(
                "g_port_102_schedule",
                "bd_075_12_empty_phases_and_dropped_work_earn_no_date_and_no_speedup",
                Both,
            ),
            x(
                "g_port_102_schedule",
                "bd_075_12_a_live_claim_needs_its_own_grant",
                Both,
            ),
            x(
                "g_port_102_schedule",
                "bd_075_11_the_schedule_command_checks_a_grant_ledger",
                Both,
            ),
        ],
    ),
    xtask(
        "bundle-check",
        &["bundle-check"],
        "BD-553",
        "G-DATA-94; §0.6; ADR-098",
        180,
        &[
            x(
                "g_data_94_bundle",
                "g_data_94_planted_head_ref_and_silent_head_substitution_fail",
                Planted,
            ),
            x(
                "g_data_94_bundle",
                "g_data_94_honest_committed_bundle_passes_and_digests_are_stable",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-leads",
        &["check-leads"],
        "BD-561",
        "G-DATA-95; §34.8; §30.9",
        180,
        &[
            x(
                "g_data_95_leads",
                "g_data_95_planted_counting_dependence_and_domain_defects_fail",
                Planted,
            ),
            x(
                "g_data_95_leads",
                "g_data_95_honest_workspace_passes_and_emits_56_0_log",
                Honest,
            ),
            x(
                "g_data_95_leads",
                "property_max_allowed_clusters_deduplicates_root_works_256_seeded_cases",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-status-fields",
        &["check-status-fields"],
        "BD-050",
        "FW-56.03; INV-CLM-01",
        300,
        &[
            x(
                "fw_56_03_status_fields",
                "fw_56_03_planted_assigned_statuses_fail_and_a_computed_one_passes",
                Planted,
            ),
            x(
                "fw_56_03_status_fields",
                "fw_56_03_planted_the_workspace_without_its_allowlist_fails",
                Planted,
            ),
            x(
                "fw_56_03_status_fields",
                "fw_56_03_honest_workspace_passes_and_appends_56_0_row",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-test-liveness",
        &["check-test-liveness"],
        "BD-001",
        "FW-60.04",
        300,
        &[
            x(
                "fw_60_04_test_liveness",
                "fw_60_04_planted_dead_tests_and_placeholders_fail_and_honest_ones_pass",
                Planted,
            ),
            x(
                "fw_60_04_test_liveness",
                "fw_60_04_planted_the_workspace_without_its_allowlist_fails",
                Planted,
            ),
            x(
                "fw_60_04_test_liveness",
                "fw_60_04_honest_workspace_passes_and_appends_56_0_row",
                Honest,
            ),
        ],
    ),
    xtask(
        "check-gates",
        &["check-gates"],
        "BD-063",
        "D-013; §48.14; G-RUNG-01",
        180,
        &[
            x(
                "bd_063_gate_records",
                "bd_063_planted_defects_are_rejected",
                Planted,
            ),
            x(
                "bd_063_gate_records",
                "bd_063_honest_workspace_and_full_synthetic_m0_bundle",
                Honest,
            ),
            x(
                "bd_063_gate_records",
                "bd_063_property_256_seeded_evidence_and_bundle_rules",
                Honest,
            ),
            x(
                "bd_063_gate_records",
                "bd_063_08_wedge_1_manifest_freeze_tally_and_planted_refusals",
                Both,
            ),
            x(
                "bd_063_gate_records",
                "bd_063_07_g_vv_100_real_plan_spec_dual_and_single_isa_and_check_chem_claims",
                Both,
            ),
        ],
    ),
    xtask(
        "check-durability-horizon",
        &[
            "check-durability-horizon",
            "--roster",
            "docs/delivery/BD-139.04/on_time_roster.toml",
        ],
        "BD-139.03; BD-139.04",
        "§9.6; OPEN-OWN-08; FCHEM-DUR-OUT-OF-HORIZON",
        180,
        &[
            x(
                "bd_139_03_dur4_horizon",
                "bd_139_03_boundary_h36_and_full_56_0_logging",
                Both,
            ),
            x(
                "bd_139_03_dur4_horizon",
                "bd_139_04_late_roster_planted_and_on_time_roster_honest_arms_with_any_h",
                Both,
            ),
        ],
    ),
    Entry {
        name: "envelope-battery",
        lane: Lane::Nightly,
        kind: Kind::Battery {
            package: "fchem-runtime",
            tests: &["g_sub_08_in_process"],
        },
        bead: "BD-030",
        ids: "G-SUB-08 (in-process half)",
        timeout_s: 1800,
        arms: &[
            rt(
                "g_sub_08_in_process",
                "g_sub_08_planted_a_9_thread_pool_is_refused",
                Planted,
            ),
            rt(
                "g_sub_08_in_process",
                "g_sub_08_honest_an_8_thread_pool_runs",
                Honest,
            ),
            rt(
                "g_sub_08_in_process",
                "g_sub_08_planted_a_retry_storm_past_3600_s_is_stopped_and_charged",
                Planted,
            ),
            rt(
                "g_sub_08_in_process",
                "g_sub_08_honest_retries_inside_the_envelope_complete",
                Honest,
            ),
            rt(
                "g_sub_08_in_process",
                "g_sub_08_planted_a_resumed_chain_past_the_remaining_envelope_is_refused",
                Planted,
            ),
            rt(
                "g_sub_08_in_process",
                "g_sub_08_honest_a_resume_within_the_envelope_runs",
                Honest,
            ),
        ],
    },
    Entry {
        name: "lab-battery",
        lane: Lane::Nightly,
        kind: Kind::Battery {
            package: "fchem-runtime",
            tests: &["lab_cg4_01", "lab_replay"],
        },
        bead: "BD-029",
        ids: "CG4-01; lab replay",
        timeout_s: 1800,
        arms: &[
            rt(
                "lab_cg4_01",
                "cg4_01_planted_pd34_task_outliving_its_region_fails",
                Planted,
            ),
            rt(
                "lab_cg4_01",
                "cg4_01_planted_pd34_fails_under_the_injection_runner",
                Planted,
            ),
            rt(
                "lab_cg4_01",
                "cg4_01_honest_m0_tree_passes_the_12_fed_oracles",
                Honest,
            ),
            rt(
                "lab_cg4_01",
                "cg4_01_honest_m0_tree_passes_under_injection_at_every_await_point",
                Honest,
            ),
        ],
    },
    Entry {
        name: "accounting-battery",
        lane: Lane::Nightly,
        kind: Kind::Battery {
            package: "fchem-runtime",
            tests: &["g_sub_101", "g_sub_102"],
        },
        bead: "BD-602",
        ids: "G-SUB-101; G-SUB-102",
        timeout_s: 1800,
        arms: &[
            rt(
                "g_sub_101",
                "g_sub_101_planted_accounting_mutants_are_killed",
                Planted,
            ),
            rt(
                "g_sub_101",
                "g_sub_101_honest_union_and_sum_match_the_tick_oracle",
                Honest,
            ),
            rt(
                "g_sub_101",
                "g_sub_101_planted_nine_runnable_threads_on_an_8_core_grant_are_refused",
                Planted,
            ),
            rt(
                "g_sub_101",
                "g_sub_101_honest_32_partitions_on_8_threads_and_nested_reservations_pass",
                Honest,
            ),
            rt(
                "g_sub_102",
                "g_sub_102_planted_executing_a_campaign_is_refused_unapproved",
                Planted,
            ),
            rt(
                "g_sub_102",
                "g_sub_102_honest_the_dry_run_report_runs",
                Honest,
            ),
        ],
    },
    missing(
        "cancel-storm-and-worker-batteries",
        Lane::Nightly,
        "BD-183",
        "G-SUB-09; G-WK-05 (BD-081); G-WK-06 (BD-110)",
    ),
    missing(
        "boundary-battery",
        Lane::Nightly,
        "BD-606",
        "G-SUB-100 (hard boundary; Unavailable until a host qualifies)",
    ),
    missing(
        "durability-battery",
        Lane::Nightly,
        "BD-084",
        "G-SUB-104; G-GYM-100 (BD-607)",
    ),
    Entry {
        name: "upstream-audit",
        lane: Lane::Weekly,
        kind: Kind::Xtask(&["upstream-audit"]),
        bead: "BD-605",
        ids: "G-SUB-105: read-only candidate diff at the pin",
        timeout_s: 900,
        arms: &[x(
            "g_sub_105_integrity",
            "g_sub_105_arm_b_readonly_audit_opens_bead_on_v0_change_and_keeps_locks_immutable",
            Both,
        )],
    },
    Entry {
        name: "check-stack-lock-integrity",
        lane: Lane::Weekly,
        kind: Kind::Xtask(&["check-stack-lock", "--integrity"]),
        bead: "BD-605",
        ids: "G-SUB-105: immutable inputs at the pin; shared rev",
        timeout_s: 300,
        arms: &[
            x(
                "g_sub_105_integrity",
                "g_sub_105_arm_a_integrity_one_byte_edit_fails_and_untouched_passes",
                Both,
            ),
            x(
                "g_sub_105_integrity",
                "g_sub_105_arm_c_shared_rev_worker_admission_and_probe_locks",
                Both,
            ),
        ],
    },
];

/// Required checks by lane (§47.5; BD-027.02 step 1; BD-027.03). Keep independent of REGISTRY
/// so dropping a check cannot also drop the requirement to run its witnesses (FW-68.01).
pub const EXPECTED: &[(Lane, &str)] = &[
    (Lane::Merge, "check-substrate"),
    (Lane::Merge, "check-runtime-identity"),
    (Lane::Merge, "check-stack-lock"),
    (Lane::Merge, "check-probe-sync"),
    (Lane::Merge, "check-formal-pins"),
    (Lane::Merge, "check-beads-hygiene"),
    (Lane::Merge, "loc"),
    (Lane::Merge, "check-scope"),
    (Lane::Merge, "check-contracts"),
    (Lane::Merge, "check-layers"),
    (Lane::Merge, "check-color"),
    (Lane::Merge, "check-maturity"),
    (Lane::Merge, "check-ratchet"),
    (Lane::Merge, "check-licenses"),
    (Lane::Merge, "check-schedule"),
    (Lane::Merge, "check-journey-coverage"),
    (Lane::Merge, "journey-schema-lint"),
    (Lane::Merge, "check-corpus-licenses"),
    (Lane::Merge, "check-leads"),
    (Lane::Merge, "check-gates"),
    (Lane::Merge, "check-status-fields"),
    (Lane::Merge, "check-test-liveness"),
    (Lane::Merge, "check-chem-claims"),
    (Lane::Merge, "check-slots"),
    (Lane::Merge, "check-non-deletion"),
    (Lane::Merge, "check-tolerances"),
    (Lane::Merge, "check-closures"),
    (Lane::Merge, "check-oracles"),
    (Lane::Merge, "check-det-lints"),
    (Lane::Merge, "check-cargo-env"),
    (Lane::Merge, "bundle-check"),
    (Lane::Merge, "check-durability-horizon"),
    (Lane::Merge, "plan-check"),
    (Lane::Merge, "plan-schedule"),
    (Lane::Merge, "no-github-actions"),
    (Lane::Merge, "web-gates"),
    (Lane::Merge, "formula-balance"),
    (Lane::Merge, "weighed-recipe"),
    (Lane::Merge, "exposure-history"),
    (Lane::Merge, "alkane-census"),
    (Lane::Merge, "bridge-edges"),
    (Lane::Merge, "journeys"),
    (Lane::Nightly, "envelope-battery"),
    (Lane::Nightly, "lab-battery"),
    (Lane::Nightly, "accounting-battery"),
    (Lane::Nightly, "cancel-storm-and-worker-batteries"),
    (Lane::Nightly, "boundary-battery"),
    (Lane::Nightly, "durability-battery"),
    (Lane::Weekly, "upstream-audit"),
    (Lane::Weekly, "check-stack-lock-integrity"),
];

/// The entries of `lane`, in registry order.
#[must_use]
pub fn lane_entries(registry: &[Entry], lane: Lane) -> Vec<Entry> {
    registry
        .iter()
        .copied()
        .filter(|e| e.lane == lane)
        .collect()
}

/// The registry self-check: every expected check registered in its lane, no name twice, every existing check with a
/// planted and an honest arm. Returns the findings (empty when it passes).
#[must_use]
pub fn self_check(registry: &[Entry], expected: &[(Lane, &str)]) -> Vec<String> {
    let mut findings = Vec::new();
    for (lane, name) in expected {
        if !registry.iter().any(|e| e.lane == *lane && e.name == *name) {
            findings.push(format!(
                "registry: `{name}` is not registered in the {lane} lane (§47.5; BD-027.02)"
            ));
        }
    }
    let mut seen = BTreeSet::new();
    for e in registry {
        if !seen.insert(e.name) {
            findings.push(format!("registry: `{}` is registered twice", e.name));
        }
        if matches!(e.kind, Kind::Missing { .. }) {
            continue;
        }
        // Batteries do not get a second arm run. An omitted target cannot supply evidence,
        // even if a different binary happens to print a passing test with the same name.
        if let Kind::Battery { package, tests } = e.kind {
            for a in e.arms {
                if a.package != package || !tests.contains(&a.target) {
                    findings.push(format!(
                        "registry: `{}` does not run {}::{} for arm {}",
                        e.name, a.package, a.target, a.test
                    ));
                }
            }
        }
        if let Kind::Bridge {
            package, module, ..
        } = e.kind
        {
            for a in e.arms {
                let named = a
                    .test
                    .strip_prefix(module)
                    .and_then(|t| t.strip_prefix("::"));
                if a.package != package || a.target != module || named.is_none_or(str::is_empty) {
                    findings.push(format!(
                        "registry: `{}` does not run {}::{} for arm {}",
                        e.name, a.package, a.target, a.test
                    ));
                }
            }
        }
        if !e.arms.iter().any(|a| a.dirs.planted()) {
            findings.push(format!(
                "registry: `{}` has no planted arm (CGR-06)",
                e.name
            ));
        }
        if !e.arms.iter().any(|a| a.dirs.honest()) {
            findings.push(format!("registry: `{}` has no honest arm (CGR-06)", e.name));
        }
    }
    findings
}

/// The source file of an arm, under the workspace root.
#[must_use]
pub fn arm_file(root: &Path, arm: &Arm) -> std::path::PathBuf {
    for e in REGISTRY {
        if let Kind::Bridge {
            manifest, package, ..
        } = e.kind
            && package == arm.package
        {
            let dir = Path::new(manifest).parent().unwrap_or(Path::new(""));
            return root
                .join(dir)
                .join("src")
                .join(format!("{}.rs", arm.target));
        }
    }
    let base = if arm.package == "xtask" {
        root.join("xtask")
    } else {
        root.join("crates").join(arm.package)
    };
    base.join("tests").join(format!("{}.rs", arm.target))
}

/// Whether `source` declares `fn <test>` directly under a `#[test]` attribute, and whether it is `#[ignore]`d.
/// `None` when no such test exists.
#[must_use]
pub fn scan_test(source: &str, test: &str) -> Option<bool> {
    let lines: Vec<&str> = source.lines().collect();
    let want = format!("fn {test}(");
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if !(t.starts_with(&want) || t.starts_with(&format!("pub {want}"))) {
            continue;
        }
        let mut attrs = Vec::new();
        let mut j = i;
        while j > 0 {
            j -= 1;
            let a = lines[j].trim();
            if a.starts_with("#[") || a.starts_with("///") || a.starts_with("//") {
                attrs.push(a);
            } else {
                break;
            }
        }
        if !attrs.contains(&"#[test]") {
            return None;
        }
        return Some(attrs.iter().any(|a| a.starts_with("#[ignore")));
    }
    None
}

/// Every registered arm's test exists as a `#[test]` and is not `#[ignore]`d (CGR-06). Returns the findings.
#[must_use]
pub fn check_arm_sources(root: &Path, registry: &[Entry]) -> Vec<String> {
    let mut findings = Vec::new();
    for e in registry {
        for arm in e.arms {
            let path = arm_file(root, arm);
            match std::fs::read_to_string(&path) {
                Err(err) => findings.push(format!(
                    "{}: arm file {} unreadable: {err}",
                    e.name,
                    path.display()
                )),
                // A bridge arm is named `<module>::<test>`, as libtest reports it; the source declares `fn <test>`.
                Ok(src) => {
                    match scan_test(&src, arm.test.rsplit("::").next().unwrap_or(arm.test)) {
                        None => findings.push(format!(
                            "{}: arm `{}::{}` is not a #[test] in {}",
                            e.name,
                            arm.target,
                            arm.test,
                            path.display()
                        )),
                        Some(true) => findings.push(format!(
                            "{}: arm `{}::{}` is #[ignore]d (CGR-06)",
                            e.name, arm.target, arm.test
                        )),
                        Some(false) => {}
                    }
                }
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_passes_its_self_check_and_a_dropped_check_fails_it() {
        assert_eq!(self_check(REGISTRY, EXPECTED), Vec::<String>::new());
        let fewer: Vec<Entry> = REGISTRY
            .iter()
            .copied()
            .filter(|e| e.name != "check-color")
            .collect();
        let f = self_check(&fewer, EXPECTED);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].contains("check-color"), "{f:?}");
    }

    #[test]
    fn scan_test_reads_attributes() {
        let src = "#[test]\nfn a() {}\n\n#[test]\n#[ignore]\nfn b() {}\n\nfn c() {}\n";
        assert_eq!(scan_test(src, "a"), Some(false));
        assert_eq!(scan_test(src, "b"), Some(true));
        assert_eq!(scan_test(src, "c"), None);
        assert_eq!(scan_test(src, "d"), None);
    }
}
