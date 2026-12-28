# M0 `xtask` Governance Checks (`docs/delivery/CHECKS.md`)

Authoritative catalog of every `cargo xtask` check at M0 (plan §47.5, §54.2, CGR-06; `BD-074.02`).
Each live subcommand entry states all five required fields: **Command & enforces**, **IDs**,
**Planted defect**, **Honest control**, and **Owning bead**.

Verified automatically by `xtask/tests/docs_checks.rs` (`BD-074.03`), which enumerates the live
`cargo xtask help` subcommand table (excluding the `help` utility itself) and fails if any live
subcommand is undocumented or omits any of the five required fields.

---

## Live `xtask` Subcommands

### `check-schedule`

- **Command & enforces:** `cargo xtask check-schedule` — enforces workspace crate membership, downward open-row dependency edges, probe/harness isolation, live probe cap (<= 2), retired alias bans, and the §54.0 rule 7 three-field `KILL-PORT-02` census report against `registries/schedule.toml`.
- **IDs:** `G-SUB-05`, `INV-SUB-15`, `KILL-PORT-01`, `KILL-PORT-02`, `ADR-016`, `ADR-118`
- **Planted defect:** off-row crate (`planted_off_row_crate.json`), edge to an unopened row (`planted_unopened_edge.json`), dependency on a probe or admission harness (`planted_probe_dep.json`, `planted_harness_dep.json`), third live probe (`schedule_third_live_probe.toml`), retired ADR-001/ADR-002 alias crate names, and a merged single `status` field on `KILL-PORT-02` (`xtask/tests/g_sub_05_schedule.rs`).
- **Honest control:** on-row M0 skeleton (`honest_skeleton.json`), downward open-row edge (`honest_downward_open_edge.json`), two live probes, canonical ADR-001/ADR-002 crate names, and clean three-field `CriterionMet`/`Inconclusive`/`Continue` kill report (`xtask/tests/g_sub_05_schedule.rs`).
- **Owning bead:** `BD-017` (three-field `KILL-PORT-02` census report completed in `BD-068.05`).

### `loc`

- **Command & enforces:** `cargo xtask loc` — measures non-test Rust LOC, compile/test cost metrics, churn, fixture byte budget, debt due dates, amendments, and the §54.0 rule 7 three-field `KILL-SUB-04` report against `registries/loc_budget.toml`.
- **IDs:** `G-SUB-07`, `KILL-SUB-04`, `PD-252`
- **Planted defect:** feature overrun past crate ceiling (`g_sub_07_arm1_ceiling_feature_overrun_fails_and_net_negative_refactor_passes`) and `PD-252` debt evaluated the day after its due date (`g_sub_07_arm2_pd_252_debt_due_date_passes_on_due_date_and_fails_day_after`, `xtask/tests/g_sub_07_loc.rs`).
- **Honest control:** net-negative refactor within ceiling and debt evaluated on or before its due date (`xtask/tests/g_sub_07_loc.rs`).
- **Owning bead:** `BD-021`.

### `check-scope`

- **Command & enforces:** `cargo xtask check-scope` — verifies each workspace crate's top-level module families remain inside its declared charter in `registries/loc_budget.toml`.
- **IDs:** `G-SUB-07`, `KILL-SUB-04`
- **Planted defect:** smuggled top-level module family outside a crate's declared charter (`g_sub_07_arm4_scope_smuggled_module_family_fails_and_in_charter_passes`, `xtask/tests/g_sub_07_loc.rs`).
- **Honest control:** crate whose top-level module families stay strictly inside its declared charter (`xtask/tests/g_sub_07_loc.rs`).
- **Owning bead:** `BD-021`.

### `check-contracts`

- **Command & enforces:** `cargo xtask check-contracts` — verifies every workspace crate's `CONTRACT.md` carries verbatim required headings, `INV-SUB-13` dependency targets, and `CGR-07` 80% per-section non-shrink floors unless recorded as moved.
- **IDs:** `INV-SUB-13`, `CGR-07`
- **Planted defect:** missing required heading (`inv_sub_13_arm1_missing_heading_fails_and_filled_template_passes`), renamed determinism heading (`inv_sub_13_arm2_renamed_determinism_heading_fails_and_exact_strings_pass`), and unmoved git section shrink below 80% (`cgr_07_arm3_real_git_shrink_unmoved_fails_and_moved_cut_passes`, `xtask/tests/g_contracts_layers.rs`).
- **Honest control:** complete `CONTRACT.md` with verbatim headings and a section cut accompanied by a recorded move (`xtask/tests/g_contracts_layers.rs`).
- **Owning bead:** `BD-022`.

### `check-durability-horizon`

- **Command & enforces:** `cargo xtask check-durability-horizon --roster PATH` — enforces the DUR4 cohort enrollment horizon (`on_test_month <= 36 - H`), refusing out-of-horizon entries with `FCHEM-DUR-OUT-OF-HORIZON` and excluding them from the denominator while emitting no durability claim.
- **IDs:** `§9.6`, `§29.6`, `OPEN-OWN-08`, `FCHEM-DUR-OUT-OF-HORIZON`
- **Planted defect:** roster entry enrolled past `month 36 - H` (e.g., `on_test_month = 13` for `H = 24`, or `on_test_month = 1` for `H = 36`) refused with `FCHEM-DUR-OUT-OF-HORIZON` and excluded from the denominator (`xtask/tests/bd_139_03_dur4_horizon.rs`).
- **Honest control:** roster entries enrolled on or before `month 36 - H` (including the exact boundary `12` for `H = 24` and `0` for `H = 36`) accepted into the denominator (`xtask/tests/bd_139_03_dur4_horizon.rs`).
- **Owning bead:** `BD-139.03`.

### `check-layers`

- **Command & enforces:** `cargo xtask check-layers` — enforces §44.2 downward layer dependency direction (`L0`–`L6`, `UTIL`, `CI`) and `INV-WEDGE-01` core-crate isolation from journey and gym targets.
- **IDs:** `§44.2`, `INV-WEDGE-01`
- **Planted defect:** upward layer edge or core crate referencing gym/journey targets (`inv_wedge_01_arm4_layers_upward_gym_and_journeys_fail_while_downward_passes`, `xtask/tests/g_contracts_layers.rs`).
- **Honest control:** strictly downward workspace dependency graph with zero core-to-journey references (`xtask/tests/g_contracts_layers.rs`).
- **Owning bead:** `BD-022`.

### `journey`

- **Command & enforces:** `cargo xtask journey (--check-schema | --lint)` or `cargo xtask journey run <ID>` — validates `data/journeys/` schema, enforces `INV-WEDGE-01` identifier and constant-and-branch lints, and executes one journey to emit a `JourneyReceipt` and §56.0 log.
- **IDs:** `INV-WEDGE-01`, `INV-SUB-05`, `PD-455`, `§37.0`, `D-002`, `INV-WEDGE-03`
- **Planted defect:** six invalid journey-schema fixtures (`bd_018_03_check_schema_rejects_all_six_defects_with_file_field_rule`), `PD-455` constant-and-branch and `cfg(softtouch)` wedge leaks (`bd_018_05_pd_455_arm1_*`, `bd_018_05_pd_455_arm2_*`, `xtask/tests/g_inv_wedge_01_journeys.rs`), and stub/wrong-layer targets (`xtask/tests/journey_target.rs`).
- **Honest control:** committed `data/journeys/` tree with scientific morphology names (`bd_018_03_check_schema_accepts_real_tree_and_honest_metadata`) and end-to-end fixture journey `J-Z-01` exercising `Evaluated`, `Refused`, and `Absent` stages (`xtask/tests/journey_e2e.rs`).
- **Owning bead:** `BD-018` (`--check-schema`, `--lint`) and `BD-064` (`journey run`).

### `check-journey-coverage`

- **Command & enforces:** `cargo xtask check-journey-coverage` — enforces the 14-day `crates_exercised` freeze and `KILL-WEDGE-10` public-API lock (with §54.0 rule 7 three-field status records) over journey receipts. An untouched frozen crate is reported and passes; `--fail-on-frozen` exits 1 while any non-exempt crate is frozen (`kill-wedge-10/crate-frozen`), for a milestone exit. A crate is dated by the commit that added it and a receipt by its run log, or by its commit when it has no log, so a shallow clone or a tree without `.git` is refused.
- **IDs:** `G-SUB-06`, `KILL-WEDGE-10`, `§37.1`, `§44.4`
- **Planted defect:** crate linked-only or exercising only a no-op for >= 14 days trips the freeze and emits a three-field `KILL-WEDGE-10` record (`g_sub_06_planted_14d_linked_only_and_noop_freeze_fail_with_rule7`, `xtask/tests/g_sub_06_journey_coverage.rs`); each way to add a public item to a frozen crate is a finding (`bd_068_02_every_growth_of_the_public_surface_is_a_finding`, same file).
- **Honest control:** actively exercised crate, crate inside its 13-day grace window, and explicitly exempt crate pass (`g_sub_06_honest_exercised_and_13d_and_exempt_pass`, `xtask/tests/g_sub_06_journey_coverage.rs`).
- **Owning bead:** `BD-068.02`.

### `check-chem-claims`

- **Command & enforces:** `cargo xtask check-chem-claims` — audits `fchem-claims.json` against the §49.3 rules decidable at M0 (changed-implementation gating, certificate sufficiency, and holdout-fraction floor), accepts the optional top-level `gate_evidence` map (`BD-063.01`), and provides `--freeze-wedge-manifest PATH [--frozen-on YYYY-MM-DD]` and `--wedge-manifest PATH [--enforce-kill-vv-01]` for the frozen M1 wedge acceptance manifest (`docs/delivery/wedge-1-manifest.json`, `BD-063.08`, `KILL-VV-01`).
- **IDs:** `G-VV-CGR-01`, `CGR-01`, `CGR-02`, `PD-52`, `PD-53`, `PD-450`
- **Planted defect:** `PD-52` changed implementation without re-gating (`cgr_01_planted_pd52_changed_implementation_fails`), `PD-450` graph row citing only a balance certificate (`cgr_01_planted_pd450_graph_row_with_balance_certificate_fails`, `xtask/tests/cgr_01.rs`), and `PD-53` holdout fraction below 0.25 (`cgr_02_planted_pd53_holdout_below_a_quarter_fails`, `xtask/tests/cgr_02.rs`).
- **Honest control:** properly gated/ungated `PD-52` row, `PD-450` graph-balance-Gibson-Ashby row (`xtask/tests/cgr_01.rs`), and holdout fraction at >= 0.25 (`xtask/tests/cgr_02.rs`).
- **Owning bead:** `BD-059`.

### `check-slots`

- **Command & enforces:** `cargo xtask check-slots` — verifies every rung output type maps to a declared `SlotSpec`, every boundary type is marked, and every consumer identifier resolves.
- **IDs:** `G-RUNG-09`
- **Planted defect:** orphan rung output type (`planted_orphan_output_type_fails`), unresolved consumer identifier (`planted_unresolved_consumer_fails`), and unmarked boundary type (`planted_unmarked_boundary_type_fails`, `xtask/tests/check_slots.rs`).
- **Honest control:** workspace fixture where every rung output type, boundary marker, and consumer identifier resolves (`honest_toy_workspace_passes`, `xtask/tests/check_slots.rs`).
- **Owning bead:** `BD-048`.

### `check-corpus-licenses`

- **Command & enforces:** `cargo xtask check-corpus-licenses` checks `data/chemdb/`, `quarantine/` and tracked files. With `data/chemreg/rights/` present it also checks retained packs and declared uses against rights records (9) and scans published outputs for restricted evidence (10).
- **IDs:** `G-DATA-06`, `G-DATA-93`, `NL-04`, `NL-05`, `KILL-DATA-90`
- **Planted defect:** `planted_arms_are_rejected_100_percent` rejects the corpus violations in `xtask/tests/g_data_06.rs`. A frozen pack trips check (9) even without a declared journey use (`frozen_populated_pack_blocks_without_declared_use_while_locator_only_source_passes`, `xtask/tests/g_data_93_hooks.rs`).
- **Honest control:** `real_workspace_runs_checks_9_and_10_live_and_passes` checks the populated workspace. Without a rights directory the baseline exercises checks (1)–(8) and reports (9)–(10) as inactive (`honest_baseline_passes_every_live_check_and_never_passes_9_and_10`, `xtask/tests/check_corpus_licenses.rs`).
- **Owning bead:** `BD-054` and `BD-550`.

### `check-log`

- **Command & enforces:** `cargo xtask check-log <file.jsonl>` (alias `log`) — validates §56.0 newline-delimited JSON e2e logs against all 15 fixed fields, BLAKE3 input digests, canonical refusal codes, and fail-closed `outcome` vocabulary in `docs/delivery/LOG_SCHEMA.md`.
- **IDs:** `§56.0`, `LOG_SCHEMA.md`
- **Planted defect:** log line missing a required field, carrying a 39-hex `git_rev`, using an unlisted `outcome`, using a retired/numeric refusal code, or emitting a non-null `refusal` on `Evaluated` fails (`xtask/tests/g_inv_wedge_01_journeys.rs`).
- **Honest control:** valid journey and non-journey JSON-lines records carrying all 15 §56.0 fields pass (`xtask/tests/g_inv_wedge_01_journeys.rs`).
- **Owning bead:** `BD-018.06`.

### `check-tolerances`

- **Command & enforces:** `cargo xtask check-tolerances --base <REV>` — enforces the tolerance ratchet over `fchem-gate-tolerances.toml` against a base git revision, blocking unrecorded loosenings and bounds tighter than `error_enclosure`.
- **IDs:** `G-VV-CGR-05`, `CGR-05`, `PD-56`, `PD-451`, `PD-452`
- **Planted defect:** `PD-56` loosened bound without a history row (`cgr_05_planted_pd56_loosened_bound_without_history_row_fails`), `PD-452` bound below `error_enclosure` (`cgr_05_planted_pd452_bound_below_enclosure_fails`, `xtask/tests/cgr_05.rs`), and `PD-451` statistical tolerance defects (`xtask/tests/cgr_05_rules.rs`).
- **Honest control:** loosening with a history row and margin (`cgr_05_honest_pd56_loosening_with_history_row_and_margin_passes`) and tightening kept a decade above `error_enclosure` (`cgr_05_honest_pd452_bound_a_decade_above_enclosure_passes`, `xtask/tests/cgr_05.rs`).
- **Owning bead:** `BD-060.01`.

### `check-non-deletion`

- **Command & enforces:** `cargo xtask check-non-deletion` — prevents deletion of register rows and gate IDs, and prevents `CONTRACT.md` sections from being cut below 80% unless recorded as moved.
- **IDs:** `G-VV-CGR-07`, `CGR-07`, `PD-58`
- **Planted defect:** `PD-58` deleted gate ID (`cgr_07_planted_pd58_deleted_gate_id_fails`, `xtask/tests/cgr_07.rs`) and unrecorded register row deletion (`xtask/tests/cgr_07_rules.rs`); the merge lane fails a committed deletion, because it hands this check and the five others that read the past the merge base (`a_committed_break_of_each_history_rule_fails_the_lane`, `xtask/tests/ci_history.rs`).
- **Honest control:** superseded row with `superseded_by` and corrected gate entry preserving its ID (`cgr_07_honest_superseded_row_and_corrected_gate_pass`, `xtask/tests/cgr_07.rs`).
- **Owning bead:** `BD-060.03`.

### `check-closures`

- **Command & enforces:** `cargo xtask check-closures` — audits closure evidence on closed beads and defect dispositions, rejecting generic or shared close reasons and reporting `KILL-VV-05` counts. Run `check-closures --check-reason "<text>" [--bug]` before `br close` for the same verdict on one proposed reason.
- **IDs:** `G-VV-CGR-08`, `CGR-08`, `PD-59`, `KILL-VV-05`
- **Planted defect:** `PD-59` generic close reason (`cgr_08_planted_pd59_generic_close_reason_fails`) and identical close reason shared across two beads (`cgr_08_planted_pd59_shared_close_reason_fails_both_beads`, `xtask/tests/cgr_08.rs`).
- **Honest control:** distinct evidence-cited bead closures with CI catch attribution (`cgr_08_honest_cited_closures_pass_and_counts_attribute_the_ci_catch`, `xtask/tests/cgr_08.rs`).
- **Owning bead:** `BD-060.04`.

### `check-oracles`

- **Command & enforces:** `cargo xtask check-oracles` — enforces dev-only oracle discipline: every external dev-dependency oracle has a provenance note and no runtime library acts as its own path's oracle.
- **IDs:** `G-VV-CGO-01`, `CGO-01`, `PD-60`
- **Planted defect:** `PD-60` runtime library invoked as its own path's oracle (`cgo_01_planted_pd60_runtime_library_used_as_its_own_paths_oracle_is_flagged`, `xtask/tests/cgo_01.rs`).
- **Honest control:** noted dev-only external Franken oracles isolated from runtime paths (`cgo_01_honest_noted_dev_only_franken_oracles_pass`, `xtask/tests/cgo_01.rs`).
- **Owning bead:** `BD-061`.

### `check-det-lints`

- **Command & enforces:** `cargo xtask check-det-lints` — enforces the `CG5-03` libm and `powi` determinism doctrine across `CrossIsaBitExact` and `DeterministicPerIsa` crates, confining `// det-ok:` annotations to oracle comparisons.
- **IDs:** `G-VV-CG5-03`, `CG5-03`, `PD-41`
- **Planted defect:** `PD-41` `powi` in a cross-ISA path (`cg5_03_planted_pd41_powi_in_cross_isa_path_fails`), platform `ln` call (`cg5_03_planted_platform_ln_in_cross_isa_path_fails`), and `// det-ok:` outside an oracle (`cg5_03_planted_det_ok_outside_oracle_fails`, `xtask/tests/cg5_03.rs`).
- **Honest control:** `fs_math::det`-only code with `// det-ok:` restricted to oracle comparisons (`cg5_03_honest_fs_math_det_only_with_oracle_escapes_passes`, `xtask/tests/cg5_03.rs`).
- **Owning bead:** `BD-062.04`.

### `check-cargo-env`

- **Command & enforces:** `cargo xtask check-cargo-env` — verifies `.cargo/config.toml` sets `[env] RAYON_NUM_THREADS` within RULE 1.1's 8-core per-run envelope.
- **IDs:** `RULE 1.1`, `§46.3`, `G-SUB-08`
- **Planted defect:** `.cargo/config.toml` missing `RAYON_NUM_THREADS` (`a_config_without_the_env_entry_fails`) or setting it above `8` (`a_config_with_a_value_above_8_fails`, `xtask/tests/cargo_env.rs`).
- **Honest control:** committed `.cargo/config.toml` setting `RAYON_NUM_THREADS = "8"` (`the_committed_config_passes`, `xtask/tests/cargo_env.rs`).
- **Owning bead:** `BD-030.05`.

### `check-substrate`

- **Command & enforces:** `cargo xtask check-substrate` — enforces `asupersync::Cx` construction confinement to `fchem-runtime`, forbidden package bans (`tokio`, etc.), source rules, and single-source-per-package invariants across every present workspace.
- **IDs:** `G-SUB-04`, `G-SUB-02`, `INV-SUB-03`, `INV-SUB-04`, `INV-SUB-07`, `INV-SUB-08`, `INV-SUB-09`, `INV-SUB-14`
- **Planted defect:** planted `Cx` escape, forbidden package, or `std::env::set_var` (`every_plant_fails_with_its_rule_named`, `xtask/tests/g_sub_04.rs`), dual `asupersync` via caret `0.6`, and git-vs-path source split (`xtask/tests/g_sub_02.rs`).
- **Honest control:** clean substrate fixtures with single-source dependencies (`honest_fixtures_pass_both_checks`, `xtask/tests/g_sub_04.rs`, `xtask/tests/g_sub_02.rs`).
- **Owning bead:** `BD-019`.

### `check-stack-lock`

- **Command & enforces:** `cargo xtask check-stack-lock [--integrity]` — enforces `franken-stack.lock` <-> `Cargo.lock` <-> `upstream.lock` <-> `.deps/` HEAD alignment, direct FD confinement, shared-rev alignment across workspaces/admission-smoke/active probes, and (`--integrity`) `.deps/` clean-tree + `deps_clone_blake3` + `normal_build_inputs_blake3` digests.
- **IDs:** `G-SUB-03`, `G-SUB-10`, `G-SUB-105`, `NONGOAL-05`
- **Planted defect:** rev mismatch, FD confinement escape, or revless git dependency (`g_sub_03_planted_rev_mismatch_confinement_and_revless_fail`, `xtask/tests/g_sub_03_stack_lock.rs`), 1-byte `.deps/` edit or untracked file (`g_sub_105_arm_a_*`), and worker/admission-smoke/active-probe shared-rev drift (`g_sub_105_arm_c_*`, `xtask/tests/g_sub_105_integrity.rs`).
- **Honest control:** aligned locks with valid transitive chains (`g_sub_03_honest_transitive_chains_and_live_repo_pass`, `xtask/tests/g_sub_03_stack_lock.rs`), untouched `.deps/` clone, and aligned workspaces + ADR-008 isolated MCP pin (`xtask/tests/g_sub_105_integrity.rs`).
- **Owning bead:** `BD-020` (pin and confinement) and `BD-605` (`--integrity` and shared-rev).

### `check-runtime-identity`

- **Command & enforces:** `cargo xtask check-runtime-identity` — enforces one approved `asupersync` package identity per present workspace and statically forbids passing `Cx` across workspace boundaries.
- **IDs:** `G-SUB-02`, `G-SUB-106`, `ADR-008`
- **Planted defect:** unapproved `asupersync` version/source or cross-workspace `Cx` reference (`each_workspace_rule_both_ways_including_unapproved_version_and_source`, `static_cross_workspace_arm_both_ways`, `xtask/tests/runtime_identity.rs`).
- **Honest control:** single approved `asupersync` identity per workspace with zero cross-workspace `Cx` edges (`xtask/tests/runtime_identity.rs`).
- **Owning bead:** `BD-019`.

### `check-color`

- **Command & enforces:** `cargo xtask check-color` — enforces epistemic colour authority: no positive `Color` literal outside `fchem-admit`, private handle-only `Admitted` fields, numerical APIs return no authority, and singleton `AdmissionVerifier`.
- **IDs:** `G-VV-CGR-03`, `G-VV-CGR-04`, `CGR-03`, `CGR-04`, `ADR-004`, `INV-CLM-02`, `PD-54`, `PD-55`
- **Planted defect:** `PD-54` `Validated` literal in a rung crate, public `Admitted` / raw colour field (`cgr_03_planted_*`, `xtask/tests/cgr_03.rs`), `PD-55` rung API returning an authority type (`cgr_04_planted_pd55_rung_api_returning_authority_type_fails`, `xtask/tests/cgr_04.rs`), and second verifier (`xtask/tests/check_color_verifier.rs`).
- **Honest control:** `fchem-admit`-owned constructors, private handle fields (`cgr_03_honest_tests_admit_handle_and_declaration_pass`), and rung APIs returning plain numeric values (`cgr_04_honest_rung_returning_plain_numbers_passes`).
- **Owning bead:** `BD-023`.

### `check-ratchet`

- **Command & enforces:** `cargo xtask check-ratchet` — enforces the closed-enum enumeration ratchet (`registries/fchem-enumeration-ratchet.json`): each tracked enum's variant count equals `current <= ceiling`, and ceiling increases cite an ADR.
- **IDs:** `INV-SUB-06`
- **Planted defect:** unrecorded variant growth past `current` or ceiling bump without an ADR (`growth_arm_planted_fails_honest_passes_and_removal_restores`, `ceiling_arm_planted_fails_honest_passes`, `xtask/tests/enum_ratchet_arms.rs`).
- **Honest control:** exact `current <= ceiling` match and ADR-cited ceiling change (`xtask/tests/enum_ratchet_arms.rs`).
- **Owning bead:** `BD-025`.

### `check-licenses`

- **Command & enforces:** `cargo xtask check-licenses` — audits code-dependency SPDX licences across normal, build, and workspace-member dev closures (including source overrides such as the FD-19 rider) and scans Rust sources for FFI (`#[link]`, `extern`) and undeclared/forbidden `Command::new` tools outside `tests/oracles/`.
- **IDs:** `G-SUB-10`, `G-SUB-11`, `trusted boundary`, `clean-room lint`
- **Planted defect:** GPL dev-dependency, unmapped `LicenseRef-`, edited or null `license_file`, plain-MIT override mismatch, FFI declarations (`extern"C"`, bare `extern {}`, `#[link]`), and undeclared/oracle `Command::new` outside `tests/oracles/` (`g_sub_10_planted_gpl_dev_dep_null_file_override_and_clean_room_fail`, `xtask/tests/g_sub_10_licenses.rs`).
- **Honest control:** allowed SPDX closure, FD-19 rider override with matching BLAKE3 hash, `extern "Rust"`, allowlisted tools, and oracle calls confined to `tests/oracles/` (`g_sub_10_honest_closure_fd19_rider_and_live_repo_pass`, `xtask/tests/g_sub_10_licenses.rs`).
- **Owning bead:** `BD-026`.

### `upstream-audit`

- **Command & enforces:** `cargo xtask upstream-audit` — weekly read-only candidate-upstream audit into scratch clones (never touching `.deps/` or any lock), V0 rustdoc-JSON public-item diffing, fail-closed five-class classification (`API`, `schema`, `numerical`, `licence`, `performance`), and qualification-candidate bead creation via `br create`.
- **IDs:** `G-SUB-105`, `§41.6 rule 3(b)`, `G-B1-2`
- **Planted defect:** upstream V0 public-item change triggers `br create` naming crate/item/classes/both 40-hex revs while keeping every lock byte-identical; failing `br create`, unreachable pinned rev, or `--out-report` targeting a lock fails closed (`g_sub_105_arm_b_*`, `g_sub_105_hardening_regressions`, `xtask/tests/g_sub_105_integrity.rs`).
- **Honest control:** unchanged upstream commit opens zero beads and leaves every lock byte-identical across 50 seeded cases (`g_sub_105_arm_b_*`, `xtask/tests/g_sub_105_integrity.rs`).
- **Owning bead:** `BD-605`.

### `check-maturity`

- **Command & enforces:** `cargo xtask check-maturity` — verifies `capability-maturity.json` uses verbatim `L1`–`L5` level labels (`DR-X2-10`) and forbids M-phase labels as calendar months in time fields (`ADR-014`, `ADR-017`).
- **IDs:** `DR-X2-10`, `ADR-014`, `ADR-017`
- **Planted defect:** rank strings replacing verbatim `L1`–`L5` levels (`level_arm_rank_strings_fail_l1_to_l5_pass`) and M-phase notation used as month (`notation_arm_m_phase_as_month_fails_month_and_week_pass`, `xtask/tests/maturity_arms.rs`).
- **Honest control:** verbatim `L1`–`L5` maturity levels and explicit month/week calendar fields (`xtask/tests/maturity_arms.rs`).
- **README words (BD-074.05):** `--rules level` also checks the root `README.md` for `L3-RANK` and `L4-COUPON`. The level arm tests both on separate copies and keeps the original as its control. In `web-gates`, `web/src/readme-status.ts` checks the seven items of §0.2, named implementation claims, and counts against `fchem-claims.json` and `G-WEDGE-00.md` (`web/src/readme-status.test.ts`).
- **Owning bead:** `BD-024`.

### `build-time`

- **Command & enforces:** `cargo xtask build-time` — measures incremental `cargo test --workspace --no-run --locked` wall time after one-line semantic edits (median of N runs per edit, max across edits, RAII revert) and classifies G-WEDGE-00 row 5 / `KILL-WEDGE-01` with three separate §54.0 rule 7 status fields (`<= 60 s` met, `60–90 s` miss, `> 90 s` kill, `Unavailable`/`Pending` never `PASS`).
- **IDs:** `G-WEDGE-00`, `KILL-WEDGE-01`, `KILL-B5-01`, `ADR-012`, `DR-X2-01`, `RULE 1.1`
- **Planted defect:** synthetic 91 s record fires `KILL-WEDGE-01` (`CriterionNotMet`/`Inconclusive`/`Stop` + verbatim amended §51.1 fallback), mutant classifier failing to fire at 91 s fails liveness, merged single `status` field rejected, and `Unavailable`/`Pending` coercing to `PASS` rejected (`xtask/tests/g_wedge_00_build_time.rs`).
- **Honest control:** controls at `59 s`, `60 s` (`CriterionMet`/`Continue`) and `61 s`, `90 s` (`CriterionNotMet`/`Continue`) classify without firing `KILL-WEDGE-01`, 1,000-case seeded permutation property holds, and two-crate fixture `--dry-run` edits and reverts byte-for-byte with `Pending` (`xtask/tests/g_wedge_00_build_time.rs`).
- **Owning bead:** `BD-069` (`BD-069.01`, `BD-069.02`; the measurement of the M0 exit is `BD-069.03`, recorded as row 5 of `gate_evidence."G-WEDGE-00"` in `fchem-claims.json`).

### `bundle-check`

- **Command & enforces:** `cargo xtask bundle-check [--bundle PATH] [--repo-root PATH] [--log PATH] [--json]` — validates `planning/evidence-bundle/v1/INDEX.toml` and every indexed entry, resolving each `Resolved` entry strictly against its recorded 40-hex `(commit, tree, blob, path)` git object IDs (or a BLAKE3-verified authorized `git bundle`), never `HEAD` or working tree; verifies `resolved_blake3`, `raw_output_blake3`, `FACT`/`DESIGN`/`HYPOTHESIS` dispositions, and non-quarantine rights declarations; reports `Unavailable` entries explicitly and checks deterministic digest stability on re-run.
- **IDs:** `G-DATA-94`, `§0.6`, `ADR-098`, `D05`, `CGR-06`
- **Planted defect:** locator naming literal `"HEAD"`, entry whose recorded `(commit, tree, blob)` disagrees with `HEAD` while `HEAD`'s content matches the expected digest (proving `bundle-check` never silently substitutes `HEAD`), and tampered raw-output digest (`g_data_94_planted_head_ref_and_silent_head_substitution_fail`, `xtask/tests/g_data_94_bundle.rs`).
- **Honest control:** committed `planning/evidence-bundle/v1/` resolves all `Resolved` entries at their recorded IDs, lists all `Unavailable` entries explicitly, and produces identical per-entry BLAKE3 digests across consecutive runs (`g_data_94_honest_committed_bundle_passes_and_digests_are_stable`, `xtask/tests/g_data_94_bundle.rs`).
- **Owning bead:** `BD-553` (`BD-553.01`–`BD-553.06`).

### `check-leads`

- **Command & enforces:** `cargo xtask check-leads [--workspace-root PATH] [--verify-sent] [--log PATH] [--json]` — verifies `data/chemreg/leads/` sealed §34.8 Part VII acquisition-lead eligibility reports (`palle-2023`, `serrano-2021`, `vevere-2025`): recomputes BLAKE3 `seal_digest`, checks all 12 mandatory §34.8 fields and two distinct curator attributions (§47.3), cross-checks cited `BD-550` `RightsRecord` IDs/purposes and `data/chemreg/source-register.toml` digest citations, enforces Palle `nu_e` (`IndirectUnderModel`) vs `E_prime`/`sol_fraction` (`IndependentEndpoint`), Serrano doctoral-thesis root `SourceWorkId`, and Vevere submodel stress-test scope, verifies zero counting before a sealed `PASS` verdict and 1-cluster-per-root-work dependence clustering in `census.toml`, checks `OPEN-OWN-06` gap routing in `open_own_06_gaps.toml` and `requests.toml` corresponding-author entries (with `--verify-sent` refusing `QUEUED` entries lacking an `ADR-*` `owner_disposition`, `BD-561.09`; it reads only the log, so it cannot tell whether an email was really sent or who signed the ADR), and writes §56.0 non-journey JSON lines.
- **IDs:** `G-DATA-95`, `§30.9`, `§34.7`, `§34.8`, `§50.1`, `BD-561`
- **Planted defect:** lead counted on its abstract / `FAIL` verdict (`lead-counted-before-pass`), Palle's four NCO/OH formulations counted as four independent sources (`formulations-counted-independent`), Serrano thesis+article double-counted (`shared-root-max-exceeds-one`), Palle `nu_e` promoted to `IndependentEndpoint`, Serrano root set to article DOI, Vevere cooling-duty `PASS`, tampered report body (`seal-mismatch`), empty §34.8 field, missing `OPEN-OWN-06` gap, and `SENT` request missing `sent_on` (`g_data_95_planted_counting_dependence_and_domain_defects_fail`, `xtask/tests/g_data_95_leads.rs`).
- **Honest control:** real workspace `data/chemreg/leads/` with all 3 sealed `.v1.toml` reports (`counted = 0`, Palle 4 films = 1 dependence group, all 12 `FAIL` gaps routed to `open_own_06_gaps.toml`, 3 `QUEUED` author requests, valid §56.0 JSON-lines log) plus 256-case seeded root-work cluster de-duplication property (`g_data_95_honest_workspace_passes_and_emits_56_0_log`, `property_max_allowed_clusters_deduplicates_root_works_256_seeded_cases`, `xtask/tests/g_data_95_leads.rs`).
- **Owning bead:** `BD-561` (`BD-561.01`–`.07`).

### `check-gates`

- **Command & enforces:** `cargo xtask check-gates [--workspace-root PATH] [--target-rev SHA40] [--branch single-isa|dual-isa] [--strict-m0] [--require-exact-commit] [--receipt-store PATH] [--dump-exec-inputs] [--log PATH] [--json]` — cross-checks `crates/fchem-vv/registers/g_vv_staging.toml` against BOTH `crates/fchem-vv/registers/gates.txt` and `plan/spec/gates.toml` for exact set equality over all 74 `G-VV-CG*` rows and exact §48.14 D-013 phase totals (`M0=29, M1=18, M2=17, M3=10`); strictly parses `fchem-claims.json` (rejecting duplicate keys) and validates top-level `gate_evidence` against §50.0 / §54.0 rule 7 (rejecting passing planted arms, desk checks claiming `PASS`, false-pass records whose honest arm fails or is pending, whole-gate `NotApplicable`, stale commits unless reused under `registries/gate_inputs.toml`'s §49.3 rule-2 `fchem-exec-input-v1` five-digest constructive trace without `--require-exact-commit`, and false-passing `G-RUNG-01` bundles); verifies `docs/delivery/wedge-1-manifest.json` (`BD-063.08`, `KILL-VV-01` exact integer ratio) whenever present; with `--strict-m0`, fails closed unless all 29 M0 gates and `G-RUNG-01` are `CriterionMet` at `--target-rev`, and refuses to run without one.
- **IDs:** `D-013`, `§13.5`, `§48.14`, `§49.1`, `§50.0`, `§50.2`, `G-RUNG-01`, `G-VV-100`, `KILL-VV-01`, `BD-063`
- **Planted defect:** missing/duplicate/mis-staged row in `g_vv_staging.toml`, planted defect arm reporting `PASS` (`planted-arm-passed`), desk check claiming `PASS` (`desk-check-claimed-pass`), false-pass when honest arm fails (`false-pass-outcome`), whole-gate `NotApplicable`, duplicate JSON keys, stale commit under `--strict-m0`, `G-VV-CG5-02` `NotApplicable` on `dual-isa` or missing `SINGLE_ISA_BRANCH.md`, `G-RUNG-01` false `PASS` / bad components, tampered/empty/absent-key `wedge-1-manifest.json`, and `G-VV-100` coercion or dead honest arm (`xtask/tests/bd_063_gate_records.rs`); a recorded M0 exit row whose artefact changed or whose status does not follow from its value, and a recorded row or kill criterion whose evidence file does not show the cited stage or test as passed (`bd_069_03_a_faulty_exit_row_is_a_finding`, `bd_068_11_a_faulty_exit_record_is_a_finding`, `xtask/tests/g_wedge_00_build_time.rs`).
- **Honest control:** The workspace test in `xtask/tests/bd_063_gate_records.rs` checks 74-row parity and frozen
  `wedge-1-manifest.json` integrity. Its single-ISA strict run calls the library with `target_rev: None`,
  which reads the records as history; the command itself refuses `--strict-m0` without a revision. The
  historical records show `29/29` M0 gates and `G-RUNG-01` at `CriterionMet`, with `0/7` wedge green
  and `KILL-VV-01` fired. For candidate eligibility, run
  `cargo xtask check-gates --workspace-root . --target-rev "$FCHEM_GIT_REV" --strict-m0 --json`
  against the verified candidate tree. A different revision leaves the affected records pending.
  A bundle that still claims a pass with pending components triggers `g-rung-01-false-pass`.
  The same tests check that empty claims give 29 pending and fail strict mode, while full synthetic
  evidence for a matching revision passes and round-trips through `check-chem-claims`. They exercise
  `G-VV-100` on the real `plan/spec/` for `BRANCH-SINGLE-ISA` and `BRANCH-DUAL-ISA`, render 48 §56.0
  non-journey log lines and test monotonicity over 256 seeded cases.
- **Owning bead:** `BD-063` (`BD-063.01`, `BD-063.05`, `BD-063.06`, `BD-063.07`, `BD-063.08`).

### `dsr-qualify`

- **Command & enforces:** `cargo xtask dsr-qualify <CANDIDATE_SHA1> [--repo PATH] [--base SHA1] [--site DIR] [--policy PATH] [--out-dir PATH] [--authority-id ID] [--check-only] [--json]` — enforces clean-checkout pre-dispatch refusal, forbids `.github/workflows/` paths (AR04) and in-tree policies, exports the candidate commit cleanly outside the repo with a fresh `OUT_DIR` (refusing poisoned caches, undeclared reads, and mutable-source tampering), gives the merge lane a read-only Git directory, copies of the pinned `.deps/` clones, the built site with the packages `web/bun.lock` pins, and a place for its log, records the clones' revisions and the site's digest in the receipt, computes the canonical BLAKE3 `execution_input_digest` excluding receipt-only paths, and writes `qualification.json` under the installed authority outside the candidate tree.
- **IDs:** `G-SUB-103`, `§47.6`, `ADR-103`, `AR04`, `R6X E08/E09`
- **Planted defect:** pre-existing dirty checkout, tracked `.github/workflows/` file, policy inside candidate tree, poisoned non-empty `OUT_DIR`, source mutated during build, undeclared read, and dropped mandatory control all fail qualification (`g_sub_103_qualify_and_aggregate_planted_and_honest_arms`, `xtask/tests/g_sub_103_dsr.rs`). An absent pinned clone, a candidate with another toolchain and an unapproved policy refuse, and a connection to another machine is an undeclared read (`bd_603_01_only_the_installed_policy_or_its_approved_successor_counts`, `bd_603_02_the_export_is_the_commit_and_nothing_else`, `bd_603_03_a_connection_to_another_machine_is_an_undeclared_read`).
- **Honest control:** clean candidate export with fresh `OUT_DIR` and clean DSR aggregate join produces a valid `qualification.json` outside the candidate tree (`g_sub_103_qualify_and_aggregate_planted_and_honest_arms`, `xtask/tests/g_sub_103_dsr.rs`). The command itself, with its real runner, gives a stand-in lane every input and no way to write to the candidate, and the commit that files the receipt is then promoted (`bd_603_04_the_command_gives_the_lane_its_inputs_and_the_receipt_commit_is_promoted`).
- **Owning bead:** `BD-603` (`BD-603.01`–`BD-603.06`).

### `integrate`

- **Command & enforces:** `cargo xtask integrate <CANDIDATE_SHA1> (--repo PATH | --bare-repo PATH) --receipt PATH [--mode protected-bare|direct-main-mirror] [--dsr-receipt PATH] [--policy PATH] [--expected-base SHA1] [--branch main] [--check] [--require-strong-principal] [--json]` — invokes only the installed verifier and git plumbing (zero candidate code built or run at integration privilege), verifies `qualification.json` and optional §47.6 DSR `receipt.json` join (recomputing `<head>|<dirt_sha>|<lock_sha>` clean snapshots, config/log SHA-256s, and non-dry-run status), recomputes `execution_input_digest`, and advances `refs/heads/<branch>` + `refs/fchem/qualified/<branch>` in one atomic `git update-ref --stdin` CAS transaction (or dry-verifies under `--check`). With `--repo` (ADR-124) the target is a clean checkout of `main`, and `master` moves in the same transaction; with `--bare-repo` it refuses non-bare targets and worktrees checking out `main`.
- **IDs:** `G-SUB-103`, `§47.6 rules 1–6`, `§49.3 rule 2`, `ADR-103`, `AR04`, `CGR-06`
- **Planted defect:** failed qualification, stale receipt (changed read input), concurrent base move, GitHub Actions run ID, tracked `.github/workflows/`, matching dirty snapshots, moved tree during DSR run, DSR dry-run exit 2, non-bare target, `main` checked out in clean/dirty/linked worktree, untrusted writer, unapproved strong promotion, and non-FF ancestry each refuse with zero ref modification (`g_sub_103_integrate_cas_checkouts_actions_and_trust_root_arms`, `xtask/tests/g_sub_103_dsr.rs`). With `--repo`: a dirty tree, linked worktree, detached HEAD, diverged `master`, stale base, ignored file in the candidate's way and held index lock each refuse with every ref and file unchanged, and a candidate's hook does not run (`bd_603_14_direct_main_mirror_cas_honest_and_planted_rejections`, `bd_603_11_*`). A receipt with one altered field, one inside the repository, and one whose kept output is missing or changed refuse too (`bd_603_04_a_receipt_with_one_altered_field_is_refused`).
- **Honest control:** qualified candidate and receipt-only commit (unchanged `execution_input_digest`) pass `--check` without writing, survive concurrent-base CAS retry cleanly, write no candidate marker at integration privilege, and atomically advance both `refs/heads/main` and `refs/fchem/qualified/main` (`g_sub_103_integrate_cas_checkouts_actions_and_trust_root_arms`, `g_sub_103_digest_property_1000_seeded_cases`, `xtask/tests/g_sub_103_dsr.rs`). A receipt the real `dsr quality` wrote joins, and altered copies of it do not (`bd_603_06_the_receipt_the_real_dsr_wrote_joins_and_its_altered_copies_do_not`).
- **Owning bead:** `BD-603` (`BD-603.05`, `BD-603.07`, `BD-603.08`).

### `plan`

- **Command & enforces:** `cargo xtask plan check [--spec DIR] [--manifest PATH] [--consequences EVENT] [--require-scope] [--rendered]`, `cargo xtask plan render [--spec DIR] [--out-dir DIR] [--m0-exit-form PATH] [--branch-manifest PATH] [--claims PATH] [--log PATH]`, and `cargo xtask plan schedule [--spec DIR] [--capacity PATH] [--grants PATH]` — std-only typed `plan/spec/` schema loader (18 normative kinds, outputs-never-inputs), single-vocabulary §54.0 rule 7 status validator, G-VV-102 plan compiler (8 checks + 3 §50.5 rules), G-VV-100 ADR-113 phase evaluator over host-coverage manifests, G-VV-101 ADR-114 six-field scope enforcement and evidence-dependency consequence propagation (`science` + dataset→record links only, rejecting PD-458), deterministic renderer for all 14 §56.7 item 6 registers and the M0 exit record form (§37.5 rows 1–9, §54.2 acceptance, 29 §48.14 M0 CG gates; unrecorded gates strictly `Pending`, never coerced to `CriterionMet`), `--rendered` byte-for-byte hand-edit detector, and G-PORT-102 resource-constrained three-scenario capacity scheduler over `registries/capacity.toml`.
- **IDs:** `G-VV-100`, `G-VV-101`, `G-VV-102`, `G-PORT-102`, `ADR-113`, `ADR-114`, `ADR-116`, `ADR-117`, `PD-15`, `PD-456`, `PD-458`, `INV-VV-02`, `§54.0 rule 7`, `§54.16`, `§56.7 item 6`
- **Planted defect:** unknown kind/field/missing-field/duplicate-id/malformed-value parse rejections, second outcome lattice & `UNMEASURED-KILLED` with `Pending`/`NotApplicable`/`Superseded`, AR05/AR14/AR17 contradictions, orphan obligations, conflicting resource units, duplicate gate definitions, PD-456's three summary/engineering drifts, §50.5 unmeasured-PASS/missing-owner/unrequalified-threshold plants, `Pending`/`NotApplicable` coerced to `PASS`, dead honest arm counted live, hand-edited generated registers, and §50.3 M0 exit-form coercions (desk_check / bad digest / passing planted arm claiming `CriterionMet`; `xtask/tests/plan_compiler.rs`), missing six-field scope tuples, PD-458 blanket `CriterionNotMet`→`Disproven` and planned-power-only status maps, phase-adjacency leak into PCM/coating rows (`xtask/tests/g_vv_101_consequences.rs`), plus malformed capacity records, runner-slot excess, worse-incumbent violation, graph-order-only feasibility claim, unpropagated lab delay, worker measured-miss mislabelling, overlapping 1-slot reviews, and unused owner wait windows (`xtask/tests/g_port_102_schedule.rs`).
- **Honest control:** all 18 record kinds round-trip cleanly, honest single-ISA vs dual-ISA manifests evaluate with §50-over-§54 and engineering-complete/no-empirical-grant separation, 200-case seeded evaluator metamorphic property, 200-case seeded `parse ∘ render == id` and regeneration properties, untouched rendered registers pass `--rendered`, live M0 exit record form renders deterministically with BD-016's `ordinary` branch and unrecorded/stale gates `Pending` while valid closing-rev measured records render `CriterionMet` (`xtask/tests/plan_compiler.rs`), six-field scoped records round-trip, rule-7 63-per-arm fixture (`0.20`→`Inconclusive`, `-0.10`→`EvidenceOfNoMaterialBenefit`), PD-15 `CounterexampleFound`, 256-case seeded evidence-closure property, PU-series & single-law scoped propagation plus three month-3 CLI scenarios (`xtask/tests/g_vv_101_consequences.rs`), plus 64-permutation capacity loader invariance, exact A/B fixture (10 -> 9 delaying `d`, stable-start policy), 256-case seeded RCPSP capacity/resource/science->resource properties, base-only feasibility with OPEN monotonicity, lead-time residual comparison, and all five G-PORT-102 honest arms (`xtask/tests/g_port_102_schedule.rs`).
- **Owning bead:** `BD-600` (`BD-600.01`–`.13`), `BD-601` (`BD-601.01`–`.14`), and `BD-610` (`BD-610.01`–`.10`).

### `ci`

- **Command & enforces:** `cargo xtask ci --lane merge|nightly|weekly` — runs every registered check in the selected lane, verifies its planted/honest arms, rejects any file under `.github/workflows/`, and executes every `EveryMerge` journey.
- **IDs:** `§47.6 rule 1`, `G-SUB-103`, `§37.0`, `D-002`, `INV-WEDGE-03`
- **Planted defect:** a failing check is named and exits non-zero, any file under `.github/workflows/` fails (`no_github_actions_arm_a_workflow_file_fails`, `xtask/tests/ci_gate.rs`), and red journey receipts block the merge (`red_receipts_are_red`, `xtask/tests/ci_journeys.rs`).
- **Honest control:** passing lane checks with no `.github/workflows/` files (`no_github_actions_arm_no_workflow_passes`, `xtask/tests/ci_gate.rs`) and green/allowed-refusal journey receipts (`xtask/tests/ci_journeys.rs`).
- **Owning bead:** `BD-027` (`ci` runner and registry) and `BD-068.01` (`EveryMerge` journeys in `ci`).

### `check-infra-preflight`

- **Command & enforces:** `cargo xtask check-infra-preflight [--json] [--strict-infra] [--min-local-gib 20] [--min-ssd-gib 100] [--min-rch-ratio 0.6]` — read-only operational preflight checking local workspace free GiB vs the 20 GiB `sbh` floor (via std-only POSIX `df -kP` + `sbh check`), `$BUILD_SSD` headroom, and `rch status --json` worker ratio; never deletes or modifies any workspace file (`RULE 1`).
- **IDs:** `RULE 1`, `RULE 1.1`, `§46.5`, `§56.0`
- **Planted defect:** synthetic `19.9 GiB` local disk reading fails `infra/local-disk-below-floor`, and low `$BUILD_SSD` / unmounted `$BUILD_SSD` / degraded `rch` worker ratio (`< 0.6`) fail under `--strict-infra` with exact remediation commands (`planted_low_disk_and_degraded_rch_fail_with_remediation`, `xtask/tests/infra_preflight.rs`).
- **Honest control:** `20.0 GiB` local disk, healthy `$BUILD_SSD`, and `>= 0.6` healthy `rch` workers pass cleanly with zero file mutations (`honest_boundaries_and_readonly_invariance_pass`, `xtask/tests/infra_preflight.rs`).
- **Owning bead:** `BD-027.33` and `BD-027.34`.

### `check-probe-sync`

- **Command & enforces:** `cargo xtask check-probe-sync [--workspace-root PATH] [--overlay PATH] [--require-deps] [--mirror-to PATH] [--log PATH] [--json]` — enumerates all 5 live probes (`r002-tierb`, `r003-thermochem`, `r004-abinitio`, `r005-mlip-scout`, `w7-md-pilot`), `annex/`, and `tests/admission-smoke/`, verifies every path dependency and `.cargo/config.toml` (`FRANKENSIM_DEPGRAPH_SALT`), asserts `.rchignore` never excludes `.deps/` or `constellation.lock`, cross-checks `registries/probe_sync_overlay.toml` against `franken-stack.lock` (`FD-01` `frankensim` rev) and live `.deps/frankensim/` overlay bytes/BLAKE3 digests (covering all 4 `rch`-omitted files including `fs-material/.../target/tests.rs`), and deterministically mirrors verified overlay files when `--mirror-to` is given.
- **IDs:** `G-SUB-03`, `G-SUB-07`, `CGR-06`, `§41.4`, `§56.0`
- **Planted defect:** `.rchignore` excluding `.deps` or `constellation.lock`, missing `.deps/frankensim/constellation.lock` or `fs-material/.../target/tests.rs` on a simulated remote `rch` worker copy, tampered overlay bytes, and `frankensim_rev` drift against `franken-stack.lock` all fail closed (`planted_missing_overlay_and_rchignore_exclusion_fail`, `xtask/tests/probe_sync.rs`).
- **Honest control:** real workspace passes `check-probe-sync` cleanly across all 7 workspaces and 4 pinned overlays, `--mirror-to` restores all 4 omitted overlay files bit-for-bit onto a simulated stripped worker tree so re-verification passes, and the emitted §56.0 JSON-lines log passes `check-log` (`honest_workspace_and_overlay_mirror_pass`, `xtask/tests/probe_sync.rs`).
- **Owning bead:** `BD-027.30` and `BD-027.32`.

### `check-formal-pins`

- **Command & enforces:** `cargo xtask check-formal-pins [--workspace-root PATH] [--pins PATH] [--log PATH] [--json]` — mechanically verifies every `[[pin]]` in `formal/rust_source_pins.toml`, checking exact live BLAKE3 digests of every Rust source file transcribed into `formal/FChem/*.lean` and verifying that every paired Lean module and `docs/rigor/` review doc exists on disk.
- **IDs:** `NL-07`, `INV-SUB-12`, `INV-CLM-03`, `CGR-06`, `§56.0`
- **Planted defect:** mutating 1 byte of `crates/fchem-elements/src/exact.rs` in a scratch workspace fails closed with `formal-pins/rust-source-drift` naming `formal/FChem/Interval.lean` (`planted_rust_drift_pin_fails`, `xtask/tests/formal_pins.rs`).
- **Honest control:** real workspace passes all 14 Rust-to-Lean source-hash pins and emits a valid §56.0 JSON-lines log (`honest_workspace_formal_pins_pass`, `xtask/tests/formal_pins.rs`).
- **Owning bead:** `FW-71.05` and `FW-71.06`.

### `check-beads-hygiene`

- **Command & enforces:** `cargo xtask check-beads-hygiene [--workspace-root PATH] [--jsonl PATH] [--stale-hours 48] [--strict-hygiene] [--log PATH] [--json]` — read-only queue hygiene check over `.beads/issues.jsonl` pairing with Two-Track `docs/delivery/import_beads.py verify` (Track A: strict `BD-NNN[.MM]` / `WP-NN` / `FW-NN[.MM]` plan-DAG hierarchy with 258 beads / 694 edges and zero `BD -> FW` or `BD -> Track-B` illegal blocks; Track B: documented `bug` / `track:research` / `kind:external-lab` / legacy `fc-bd-001-*` issues classified without orphan crashes). Always fails on dangling dependency IDs or closed issues citing open blockers, and reports advisory findings (failing under `--strict-hygiene`) for `in_progress` issues untouched `> 48 h` or un-deferred `kind:external-lab` / wet-lab tasks polluting `br ready`.
- **IDs:** `CGR-06`, `CGR-08`, `§56.0`, `BD-074`
- **Planted defect:** dangling dependency target, closed issue with open blocker, `> 48 h` stale `in_progress`, and un-deferred `kind:external-lab` ready bead all flagged with exact IDs and fail closed under `--strict-hygiene` (`planted_stale_wetlab_dangling_and_closed_open_blocker_fail`, `xtask/tests/beads_hygiene.rs`, plus 7 planted `import_beads.py verify` mutations in `planning/tools/test_import_beads_verify.py`).
- **Honest control:** clean Two-Track graph passes strict mode and live `.beads/issues.jsonl` passes structural verification (`0` dangling deps, `0` closed-with-open-blocker) with a valid §56.0 JSON-lines log (`honest_clean_beads_graph_and_live_workspace_pass`, `xtask/tests/beads_hygiene.rs`).
- **Owning bead:** `BD-074.07` and `BD-074.08`.

### `doctor`

- **Command & enforces:** `cargo xtask doctor [--workspace-root PATH] [--json] [--galaxy-brain] [--eval-date YYYY-MM-DD] [--log PATH]` — unified read-only diagnostic cockpit finishing in `< 10 s` with zero cargo builds/rustdoc and zero file mutations, checking infrastructure preflight, registries non-deletion cover, CGR-08 closures, 14-day journey freshness, formal Rust pins, WASM manifest sync, probe overlay sync, beads hygiene, and gate execution-input staleness, and emitting `fchem.doctor.v1` JSON with finite Cech 1-cocycle obstruction witnesses across the 8 repository views, Galaxy-Brain Levels 0–3, and `fchem.artifact-graph.v1` linkage.
- **IDs:** `CGR-08`, `G-SUB-07`, `KILL-SUB-04`, `§47.5`, `§56.0`
- **Planted defect:** 5 planted faults (14-day stale journey receipt, uncovered registry under `registries/`, CGR-08 generic close reason, stale WASM manifest digest, synthetic low-disk override) plus 3 cross-view Cech overlap corruptions (`web/wasm <-> crates`, `formal/rust_source_pins.toml <-> crates/fchem-elements`, `registries/non_deletion.toml <-> registries/`) each exit 1 with localized 1-cocycle witnesses and deterministic remediation commands (`five_planted_faults_and_three_cech_overlap_corruptions_localize_and_fail`, `xtask/tests/doctor.rs`).
- **Honest control:** coherent synthetic workspace exits 0 in `< 10 s` with `h1_zero == true`, `obstructions == []`, bit-identical pre/post directory hashes (0 writes), valid `fchem.doctor.v1` / `fchem.galaxy-brain.v1` / `fchem.artifact-graph.v1` JSON, and a `check-log`-verified §56.0 log line (`clean_fixture_passes_readonly_under_10s_with_zero_obstructions`, `xtask/tests/doctor.rs`).
- **Owning bead:** `FW-71.01` and `FW-71.02`.

### `ldfi-audit`

- **Command & enforces:** `cargo xtask ldfi-audit [--max-k 3] [--max-cuts 128] [--max-wall-ms 120000] [--json] [--log PATH]` — attacks one real gate, the qualification-receipt verifier (`xtask/src/dsr/receipt.rs`): it builds a receipt the verifier accepts, corrupts each of the 22 facts it must insist on, and fails if any corrupted receipt is accepted. No other gate is audited yet. The engine is a Lineage-Driven Fault Injection (LDFI) cut-set search plus top-down Hierarchical Delta Debugging (`HddShrinker`, bounded to `<= 256` steps) that systematically synthesizes minimal cut sets up to cardinality `k <= 3` and fails closed if any minimal cut leaves a target checker green or if the cut/wall budget truncates exploration (`fallback_static_pd_required: true`).
- **IDs:** `CGR-06`, `G-SUB-103`, `§56.0`
- **Planted defect:** a receipt verifier that ignores undeclared reads, one that ignores exit codes, one that accepts everything and one that refuses everything are each reported (`the_receipt_audit_attacks_the_real_verifier_and_names_what_a_weaker_one_misses`, `xtask/tests/ldfi_hdd.rs`); a broken journey freshness checker ignoring `JourneyTimestamp >= 14d` and a planted constant-false stub reproducing `qualify.rs:491` `undeclared_reads_detected = false` each trigger `ldfi/uncaught-minimal-cut` findings, while `--max-cuts 4` over 6 minimal cuts sets `truncated: true` and `fallback_static_pd_required: true` (`ldfi_discovers_qualify_491_constant_false_and_ignored_timestamp_loopholes_and_budget_cap`, `xtask/tests/ldfi_hdd.rs`).
- **Honest control:** exact minimal cut-set enumeration matches brute-force hitting sets across AND, OR, and 3-layer AND/OR trees, a hardened checker produces 0 loopholes, and `HddShrinker` reduces a 50-entry JSON failure fixture to its 1-entry minimal failing core in `<= 256` steps (`minimal_cut_enumeration_matches_bruteforce_on_and_or_and_3layer_trees`, `hdd_shrinker_reduces_50_entry_json_fixture_to_minimal_core`, `xtask/tests/ldfi_hdd.rs`).
- **Owning bead:** `FW-72.01` and `FW-72.02`.

### `check-status-fields`

- **Command & enforces:** `cargo xtask check-status-fields [--workspace-root PATH] [--allowlist PATH] [--log PATH]` — flags public status fields, mutable status setters, and input status keys that are assigned directly rather than derived from verified evidence (`registries/status_fields.toml`).
- **IDs:** `FW-56`, `CGR-06`, `§56.0`
- **Planted defect:** planted public `verified` field (`planted_pub_field`) and assigned `compatible` input key (`planted_key_read`) fail with `FindingKind::Field` / `FindingKind::KeyRead` (`fw_56_03_planted_assigned_statuses_fail_and_a_computed_one_passes`, `xtask/tests/fw_56_03_status_fields.rs`).
- **Honest control:** private computed getter fixture (`honest_private_getter`) and live workspace pass cleanly and append a §56.0 log row (`fw_56_03_honest_workspace_passes_and_appends_56_0_row`, `xtask/tests/fw_56_03_status_fields.rs`).
- **Owning bead:** `FW-56.03`.

### `check-test-liveness`

- **Command & enforces:** `cargo xtask check-test-liveness [--workspace-root PATH] [--allowlist PATH] [--log PATH]` — flags dead tests with no assertion (`NoCheck`), constant/self-equality tautologies (`Tautology`), unbeaded `#[ignore]` attributes (`Ignored`), and production placeholders (`Placeholder`) against `registries/test_liveness.toml`.
- **IDs:** `FW-60`, `CGR-06`, `§56.0`
- **Planted defect:** planted production placeholders (`later`, `never`), dead tests (`computes_and_discards`, `returns_ok_with_nothing_to_fail`), tautologies (`asserts_a_constant`, `compares_a_value_with_itself`), and unbeaded `#[ignore]` fail closed (`fw_60_04_planted_dead_tests_and_placeholders_fail_and_honest_ones_pass`, `xtask/tests/fw_60_04_test_liveness.rs`).
- **Honest control:** live workspace and honest test fixture (`helper`, `should_panic`, `Result`) pass cleanly and append a §56.0 log row (`fw_60_04_planted_dead_tests_and_placeholders_fail_and_honest_ones_pass`, `xtask/tests/fw_60_04_test_liveness.rs`).
- **Owning bead:** `FW-60.04`.

---

## M0 Battery Arms & Planned M0 Peer Checks (`BD-074.02`)

The batteries below are checks of the nightly lane, `cargo xtask ci --lane nightly` (`xtask/src/ci/registry.rs`), and
no subcommands of their own. Each entry has the same five fields and names the owners of its later arms.

### `envelope-battery`

- **Command & enforces:** `cargo xtask ci --lane nightly` — the in-process half of RULE 1.1: at most 8 threads per process, and one lineage's attempts, retries and resumes together stay inside its wall envelope.
- **IDs:** `G-SUB-08`, `RULE 1.1`
- **Planted defect:** a 9-thread pool, a retry storm past 3600 s, and a resumed chain past the remaining envelope are refused; a wrong `RAYON_NUM_THREADS` is set right by one restart or refused (`g_sub_08_planted_*`, `crates/fchem-runtime/tests/g_sub_08_in_process.rs`).
- **Honest control:** an 8-thread pool, retries inside the envelope, a resume within it and a correct `RAYON_NUM_THREADS` run (`g_sub_08_honest_*`, same file).
- **Owning bead:** `BD-030`. Planned: the process half, `BD-183` and `BD-606`.

### `lab-battery`

- **Command & enforces:** `cargo xtask ci --lane nightly` — no task outlives its region: the M0 task tree runs in the deterministic lab under the 12 fed oracles and with a cancel injected at every await point.
- **IDs:** `G-VV-CG4-01`, `PD-34`
- **Planted defect:** `PD-34`, a task that outlives its region, fails under the oracles and under the injection runner (`cg4_01_planted_pd34_*`, `crates/fchem-runtime/tests/lab_cg4_01.rs`).
- **Honest control:** the M0 tree passes both (`cg4_01_honest_*`, same file).
- **Owning bead:** `BD-029`.

### `accounting-battery`

- **Command & enforces:** `cargo xtask ci --lane nightly` — grants, charges and runnable threads add up for concurrent and nested reservations, and a campaign cannot be executed without approval.
- **IDs:** `G-SUB-101`, `G-SUB-102`, `OPEN-OWN-02`
- **Planted defect:** accounting mutants, 9 runnable threads on an 8-core grant, and fragments of one lineage on two grants are refused (`g_sub_101_planted_*`, `crates/fchem-runtime/tests/g_sub_101.rs`); executing an unapproved campaign is refused (`g_sub_102_planted_executing_a_campaign_is_refused_unapproved`, `crates/fchem-runtime/tests/g_sub_102.rs`).
- **Honest control:** union and sum match a tick oracle, 32 partitions run on 8 threads, two independent 8-core jobs fit a 16-core host (`g_sub_101_honest_*`), and the campaign's dry-run report runs (`g_sub_102_honest_the_dry_run_report_runs`).
- **Owning bead:** `BD-602`. Campaign execution stays closed until the owner decides `OPEN-OWN-02`.

### `boundary-battery`

- **Command & enforces:** the build arm at M0: `python3 -I planning/tools/verify_bd_003_07.py --out <new folder>` — a build that could break RULE 1.1 starts only inside a hard OS boundary. **State: `Unavailable`, never `PASS`:** no host has a qualified boundary, so the arms that need one are refused before they start (receipt `docs/delivery/BD-003.07/g_sub_100_build_arm.toml`). The builds themselves run under the owner's cooperative exception (`ADR-120`, `docs/delivery/BUILD_PATH.md`).
- **IDs:** `G-SUB-100`, `PD-250`, `OPEN-SUB-100`
- **Planted defect:** run: an unqualified path is refused before the build script's start marker, and a cooperative-exception receipt is refused as a hard boundary, both with `FCHEM-SUB-HOST-UNQUALIFIED`. Not run, because they need the boundary (`PD-250`): build scripts that exceed the memory, process and CPU limits.
- **Honest control:** a bounded build with every §46.1 receipt field. Not run: it needs the same boundary.
- **Owning bead:** `BD-003` (build arm). Planned: the nightly science arms and the lane's `boundary-battery`, `BD-606` (M1).

*Utility note:* `cargo xtask help` prints the subcommand table and exits `0`; it is not a governance check and is the sole utility entry excluded by `xtask/tests/docs_checks.rs`.
