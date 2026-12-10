# `plan/spec/` Schema (BD-600.01; ADR-113, ADR-117; §56.7 item 6)

## Format and Std-Only Rule

- **Serialization format:** Strict TOML subset parsed exclusively by the std-only parser in
  `xtask/src/registry_toml.rs` (`xtask` adds zero external dependencies, BD-017).
- **File layout:** One `.toml` file per normative record kind under `plan/spec/`, each holding
  zero or more `[[<kind>]]` array-of-table entries.
- **Single defining source (ADR-117):** Every normative object has exactly one defining record
  keyed by a unique `id`. Duplicate IDs, unknown record kinds, unknown fields, missing required
  fields, and malformed values are rejected with `(file, line, field)`.
- **Outputs are never inputs:** Appendix K, summary counts, cross-references, `work_package`
  `Draws on` columns, rendered §50.0 `PASS`/`PENDING` strings, import tables, and branch
  manifests are **derived outputs** of `xtask plan render`, NEVER input fields. Supplying any
  derived output field (`draws_on`, `count`, `appendix_k`, `cross_references`) or any second
  outcome lattice (`status`, `outcome_lattice`, `gate_status`, `kill_status`, `verdict`,
  `pass_fail`, `result_state`) is a parse error.
- **Authority before BD-600 closes:** Until `BD-600.04`/`.05` populate `plan/spec/` and
  `BD-600.10` reconciles the first render, `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
  remains authoritative. Once rendered tables are committed, hand edits fail
  `cargo xtask plan check --rendered` (BD-600.09).

## Normative Record Kinds (18 Kinds; §56.7 item 6)

| # | File | Table Key | Required Fields | Optional Fields |
|---|---|---|---|---|
| 1 | `operations.toml` | `[[operation]]` | `id`, `name`, `crate_name`, `determinism_class` | `required_evidence`, `allowed_claim_effects` |
| 2 | `gates.toml` | `[[gate]]` | `id`, `family`, `section`, `phase`, `owner_crate`, `failing_implementation`, `acceptance_region`, `fallback` | `baseline_acceptance_region`, `requalification_history`, `engineering_completion`, `empirical_test`, `research_targets`, `allowed_claim_effects`, `engineering_claim_effects`, `required_arms`, `cross_isa_arms`, `status_id`, `deferred_owner`, `deferred_date`, `deferred_acquisition`, `honest_arm_live`, `claimed_outcome_override`, `scope`, `evidence_deps`, `test_disposition`, `scientific_conclusion`, `portfolio_action` |
| 3 | `kills.toml` | `[[kill]]` | `id`, `family`, `phase_or_date`, `trigger`, `fallback`, `fallback_action` | `reentry_criteria`, `registered_policy`, `superseded_by`, `status_id`, `scope`, `evidence_deps`, `test_disposition`, `scientific_conclusion`, `portfolio_action` |
| 4 | `open_items.toml` | `[[open_item]]` | `id`, `owner`, `deadline`, `fail_closed_default`, `resolution_path` | `status_id` |
| 5 | `adrs.toml` | `[[adr]]` | `id`, `title`, `decision`, `source` | `superseded_by` |
| 6 | `beads.toml` | `[[bead]]` | `id`, `title`, `wp`, `phase` | `produces`, `edges` (`[{ to, kind }]`, closed §54.16 enum: `science`, `policy`, `resource`), `evidence_deps` |
| 7 | `branch_conditions.toml` | `[[branch_condition]]` | `id`, `name`, `requires_min_isas` | `requires_workspace_non_empty`, `requires_locked_immutable`, `generates_lock_under_locked`, `allows_empty_workspace_compile`, `incompatible_with`, `requires_branches`, `activates_obligations`, `defers_arms`, `scope`, `evidence_deps`, `test_disposition`, `scientific_conclusion`, `portfolio_action` |
| 8 | `status_records.toml` | `[[status_record]]` | `id`, `subject_id`, `evidence`, `scope` (`{ hypothesis, operation, material_family, observable, domain, intended_use }`), `test_disposition`, `scientific_conclusion`, `portfolio_action` | `kill_kind` (`MEASURED-MISS` \| `UNMEASURED-KILLED`), `conclusion_rule`, `reopen_conditions` |
| 9 | `allowed_claim_effects.toml` | `[[allowed_claim_effect]]` | `id`, `label`, `empirical`, `requires_min_isas` | `requires_gates` |
| 10 | `required_evidence.toml` | `[[required_evidence]]` | `id`, `subject_id`, `artifact_kind`, `recorded` | `producer_bead` |
| 11 | `version_ranges.toml` | `[[version_range]]` | `id`, `dependency`, `scope`, `min_inclusive`, `source` | `max_inclusive`, `max_exclusive` |
| 12 | `resource_units.toml` | `[[resource_unit]]` | `id`, `resource`, `unit`, `source` | `limit` |
| 13 | `refusal_codes.toml` | `[[refusal_code]]` | `id`, `area`, `summary`, `deciding_measurement` | `aliases` |
| 14 | `fd_rows.toml` | `[[fd_row]]` | `id`, `crate_name`, `dependency`, `surface`, `disposition` | — |
| 15 | `crate_rows.toml` | `[[crate_row]]` | `id`, `layer`, `workspace`, `phase`, `charter` | — |
| 16 | `host_classes.toml` | `[[host_class]]` | `id`, `isa`, `os`, `max_gib`, `max_cores`, `max_wall_s`, `enforcement` | — |
| 17 | `phase_tables.toml` | `[[phase_table]]` | `id`, `months`, `exit_gate`, `tooling_exit` | `acceptance_gates`, `summary_obligations` (`[{ gate_id, rows }]`), `phase_obligations` |
| 18 | `work_packages.toml` | `[[work_package]]` | `id`, `title`, `phase`, `owner` | — (`Draws on` is derived from `beads.toml` edges) |

## Closed Enumerations

- **Bead edge kinds (§54.16):** `science`, `policy`, `resource`.
- **`test_disposition` (§54.0 rule 7):** `CriterionMet`, `CriterionNotMet`, `Pending`,
  `NotApplicable`, `Underpowered`, `Unavailable`, `AwaitingAcquisition`, `OperationallyBlocked`,
  `Superseded`.
- **`scientific_conclusion` (§54.0 rule 7):** `Inconclusive`, `EvidenceOfNoMaterialBenefit`,
  `CounterexampleFound`, `Disproven`.
- **`portfolio_action` (§54.0 rule 7):** `Continue`, `Stop`, `Shelve`, `Reopen`.
- **`kill_kind` (§51.0 / §54.0 rule 7):** `MEASURED-MISS` (requires `CriterionNotMet`) or
  `UNMEASURED-KILLED` (requires `Underpowered`, `Unavailable`, `AwaitingAcquisition`, or
  `OperationallyBlocked`; never `Pending`, `NotApplicable`, or `Superseded`).
- **`fallback_action` (§54.0 rule 7 fallback-as-policy):** `Stop` or `Shelve` (`Shelve`
  requires non-empty `reentry_criteria`).
- **`host_class.enforcement` (§46.6):** `hard-os` or `cooperative`.

## Separate Gate Fields (ADR-117; §37.5; PD-456)

Every `[[gate]]` record (covering all 264 gates across §50 and §48 CG rows) keeps separate
fields for:

1. `engineering_completion` — engineering exit rows (never mixed with empirical criteria or
   non-exit research targets).
2. `empirical_test` — empirical test criteria (kept separate so an engineering-complete phase
   with an OPEN empirical test grants zero empirical claim effects).
3. `allowed_claim_effects` / `engineering_claim_effects` — claim effects separated into
   empirical vs engineering-only grants.
4. `fallback` — named fallback when the gate fails.
5. `status_id` — reference to a §54.0 rule 7 three-field `[[status_record]]` (omitted when
   unmeasured, rendering `PENDING` under §50.5, never `PASS`).
