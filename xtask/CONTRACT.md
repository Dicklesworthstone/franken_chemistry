# xtask

## Purpose and layer

CI: std-only workspace checks invoked via `cargo xtask` (`[alias] xtask = "run --package xtask --locked --"` in
`.cargo/config.toml`; BD-017, BD-021, BD-022; plan §44.1, §44.4, §44.5, §47.5). This crate is exempt from the 14-day
`crates_exercised` journey freeze (CGR-06; §44.4) and sits outside the scientific `L0`–`L6` layers.

Journey step served: none (CI gate crate; exempt from the 14-day journey freeze under CGR-06).

Module families: [check_chem_claims, check_color, check_contracts, check_corpus_licenses, check_journey_coverage,
check_layers, check_licenses, check_maturity, check_runtime_identity, check_schedule, check_scope, check_slots,
check_stack_lock, check_substrate, ci, dsr, journey, json, loc, plan, ratchet, registry_toml, schedule, scorecards,
upstream_audit].

In BD-017, `xtask` delivers the subcommand dispatcher, a reusable std-only minimal TOML reader (`registry_toml`),
a strict std-only RFC 8259 JSON reader (`json`), the typed parser and canonical serializer for
`registries/schedule.toml` (`schedule`), and `xtask check-schedule` (G-SUB-05; INV-SUB-15; KILL-PORT-01;
KILL-PORT-02; ADR-016; ADR-118).

In BD-021, `xtask` adds `registries/loc_budget.toml` parsing and validation, std-only non-test Rust LOC counting with
costs beside LOC (`build_time_ms`, `test_time_ms`, git churn), the 80 % / 100 % / ceiling rules, `[[debt]]` and
`[[amendment]]` record validation against a CI-supplied UTC evaluation date, §54.0 rule 7 three-field `KILL-SUB-04`
reporting (`loc`), and charter-to-module-family enforcement (`check_scope`; G-SUB-07; PD-252; ADR-118).

In BD-022, `xtask` adds the `docs/templates/CONTRACT.md` template copied verbatim from FrankenSim's `CONTRACT_SECTIONS`
(`dca8bbb841e4f1303660983800cd6b8f6343fa16:xtask/src/main.rs:212-223`), `xtask check-contracts` (verbatim headings,
INV-SUB-13 dependency-target rule, journey-step and non-empty no-claim checks, and CGR-07 file-level and per-section
80 % non-shrink with move detection), and `xtask check-layers` (`L0`–`L6`, `UTIL`, `CI` layer direction and
INV-WEDGE-01 core isolation from `data/journeys/` and gym crates).

In BD-018, `xtask` adds `journey` (`--check-schema` for `data/journeys/INDEX.toml`, §37.2 layout, `journey.toml`
schema against `registries/schedule.toml` with INV-WEDGE-02/-03/-06 and INV-WEDGE-01 crate-path checks; `--lint`
for the INV-WEDGE-01 identifier lint over crate/module/public-type/cfg-feature positions and the core-crate
constant-and-branch lint) and `check-log` (std-only §56.0 JSON-lines log schema validator against
`docs/delivery/LOG_SCHEMA.md`).

In BD-054, `xtask` adds `check-corpus-licenses` (§33.6, G-DATA-06): checks (1)-(8) over `data/chemdb/`,
`quarantine/`, `data/chemreg/` and the tracked tree, read from disk without depending on `fchem-packs`; checks (9) and
(10) as `RightsHook` slots that report `not live` (BD-550) and are never passed; the KILL-DATA-05 detector (listed
names, deny-list digests, listed-source packs, restricted SPDX headers, vendored-licence records, CI fetches); the
KILL-WEDGE-04 / KILL-DATA-05 finding table; and a corpus-bound seal receipt (`--receipt`, `--verify-receipt`,
`--seal`). Git is asked only by the CLI (`git ls-files -z`); `--tracked-list` injects a listing instead.

## Public types and semantics

`run_cli` dispatches subcommands (`check-schedule`, `loc`, `check-scope`, `check-contracts`, `check-layers`, `help`,
no-subcommand usage). `registry_toml::parse_toml` parses the TOML subset used by `registries/*.toml` into deterministic
`BTreeMap`-backed `TomlValue` trees with 1-based line diagnostics. `json::parse_json` parses strict RFC 8259 JSON into
`JsonValue`. `schedule::Schedule` represents the §44.2–§44.3 creation rows (`RowId`, `RowStatus`, `ClosedKind`,
`Layer`), forbidden alias map (ADR-001, ADR-002), off-graph probes (ADR-016.8), excluded admission harness
(`tests/admission-smoke/`), separate workspaces, OPEN-ID-06 / OPEN-VV-01 confirmation records, and ADR-118 extraction
records (`fchem-elements` -> `fchem-core`). `check_schedule::evaluate_schedule` evaluates `Schedule` against
`WorkspaceMetadata` and observed disk probes to produce a deterministic `ScheduleVerdict`.

`loc::LocBudget` parses and validates `registries/loc_budget.toml`, `loc::count::count_non_test_rust_loc` counts
non-test Rust lines outside comments, blanks, and `#[cfg(test)]`, `loc::records::validate_records` enforces §44.4 debt
and amendment schemas against `UtcDate`, `loc::thresholds::evaluate_crate_threshold` and `KillSub04Report` enforce the
80 % / 100 % / ceiling / PD-252 / ADR-118 / §54.0 rule 7 semantics, and `loc::evaluate_loc_budget` produces a dated
`LocReceipt`. `check_scope::evaluate_scope` checks discovered top-level module families against `loc_budget.toml` and
`CONTRACT.md` charters. `check_contracts::evaluate_contracts` enforces verbatim `CONTRACT_SECTIONS`, INV-SUB-13, and
CGR-07 non-shrink. `check_layers::evaluate_layers` enforces §44.2 layering and INV-WEDGE-01.

`xtask` emits CI lint verdicts only; it mints no epistemic colour (`Verified`/`Validated`), no scientific claim,
and no operation grant (§6.0).

## Invariants

- First-party dependencies are strictly empty (Rust `std` only; no registry or workspace crates).
- Every §44.3 crate appears on at most one row; unknown row IDs, duplicate row IDs, duplicate crates across rows,
  alias crate names on rows (ADR-001, ADR-002), and missing or misclassified `[harness]` records are rejected.
- `check-schedule` fails closed on malformed `schedule.toml` (naming the line) and on truncated or schema-invalid
  workspace metadata (exit 2, never a pass by default).
- `evaluate_schedule` is strictly order-independent: permuting `workspace_members`, `packages`, `dependencies`,
  and `resolve.nodes` leaves `ScheduleVerdict` identical.
- `loc` never coerces unavailable build or test timings to `0`, enforces exact integer threshold arithmetic (no float
  rounding), never blocks a `DEBT-nnn`-recorded correctness/security/data-integrity fix (ADR-118), and emits
  `KILL-SUB-04` with three distinct §54.0 rule 7 fields (`test_disposition`, `scientific_conclusion`,
  `portfolio_action`).
- `check-scope` and `check-layers` fail closed on missing charters or missing layer assignments (never pass by default).
- `check-contracts` enforces exact byte-for-byte `CONTRACT_SECTIONS` strings independent of section order and checks
  CGR-07 non-shrink at both whole-file and per-section granularity relative to base revision.
- Live metadata checks invoke `cargo metadata --format-version 1 --locked` via plain `cargo` on `PATH` (through the
  rch shim) and never mutate `Cargo.lock`.

## Error model

`xtask` is a CI gate tool (area `SUB`/`PORT` gates and kills; §29.6 mints no `FCHEM-*` refusal code for these checks).

- Exit `0`: no subcommand (prints usage), `--help`, or check PASS (zero blocking findings).
- Exit `1`: gate failure naming each finding's canonical rule (`G-SUB-05/*`, `KILL-PORT-02`, `G-SUB-07/*`,
  `KILL-SUB-04`, `INV-SUB-13/*`, `CGR-07/*`, `check-layers/*`, or `INV-WEDGE-01/*`), offending crate/file/edge, and
  remediation context.
- Exit `2`: unknown subcommand, invalid CLI flag, malformed `schedule.toml` / `loc_budget.toml` (with line or field
  context), invalid UTC evaluation date, or unreadable/truncated workspace metadata.

## Determinism class

Per-operation numerical and replay properties (§44.5, §45.5; ADR-107).

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `registry_toml::parse_toml`, `format_toml_string` | `ExactValue` | n/a (exact) | `cross-isa` | none | pure UTF-8/integer; shown on rch worker ISA |
| `json::parse_json`, `format_json_string` | `ExactValue` | n/a (exact) | `cross-isa` | none | pure RFC 8259; shown on rch worker ISA |
| `schedule::Schedule::parse`, `to_toml_string` | `ExactValue` | n/a (exact) | `cross-isa` | none | `BTreeMap`/`BTreeSet`; shown on rch worker ISA |
| `check_schedule::evaluate_schedule` | `ExactValue` | n/a (exact) | `cross-isa` | none | order-independent; shown on rch worker ISA |
| `loc::count::count_non_test_rust_loc`, `loc::records::validate_records`, `loc::thresholds::evaluate_crate_threshold`, `loc::evaluate_loc_budget` | `ExactValue` | n/a (exact) | `cross-isa` | none | exact integer arithmetic; shown on rch worker ISA |
| `check_scope::evaluate_scope` | `ExactValue` | n/a (exact) | `cross-isa` | none | sorted deterministic; shown on rch worker ISA |
| `check_contracts::check_contract_text`, `check_file_shrink`, `check_section_shrinks`, `evaluate_contracts` | `ExactValue` | n/a (exact) | `cross-isa` | none | exact byte/line matching; shown on rch worker ISA |
| `check_layers::evaluate_layers` | `ExactValue` | n/a (exact) | `cross-isa` | none | deterministic edge/cycle traversal; shown on rch worker ISA |
| `journey::schema::parse_and_validate_journey`, `journey::lint::lint_crate_paths`, `journey::lint::lint_workspace`, `journey::log::validate_jsonl` | `ExactValue` | n/a (exact) | `cross-isa` | none | deterministic TOML/JSON/token scans; shown on rch worker ISA |
| `WorkspaceMetadata::load_live`, git churn/base readers, filesystem scans | `ExactValue` (parsed outputs; host I/O inputs) | n/a (host I/O) | `none` | none | depends on local working tree, `cargo`, and `git` |

## Cancellation behavior

Synchronous single-process CLI checks with no async runtime (`asupersync` is absent) and no detached threads.
TOML and JSON parsers enforce nesting caps (64 and 128 levels) and a 64 MiB JSON input cap.

## Unsafe boundary

`#![forbid(unsafe_code)]` is declared at both `xtask/src/lib.rs` and `xtask/src/main.rs` and inherited via
`[lints] workspace = true`. The Rust standard library and the external `cargo` (via rch shim) and `git` binaries
invoked on `PATH` form the sole trusted boundary; no FFI or third-party crates.

## Feature flags

None. Gate rules and fail-closed parser checks cannot be disabled by Cargo features.

## Conformance tests

- Dispatcher unit tests: no-subcommand exit 0 with usage; unknown-subcommand exit non-zero with usage; static
  checks on empty `[dependencies]`, `#![forbid(unsafe_code)]`, and `.cargo/config.toml` alias.
- Schedule parser and `check-schedule` unit/property/integration tests (`xtask/tests/g_sub_05_schedule.rs`): round-trip
  of `registries/schedule.toml`, 64 seeded metadata permutation tests, and all five G-SUB-05 planted/honest arms.
- LOC budget, record, threshold, and `check-scope` unit/property/integration tests (`xtask/tests/g_sub_07_loc.rs`):
  all 36 §44.2 rows, `fchem-viz` rejection, counting rule + metamorphic invariance, unavailable timing check, 5-point
  threshold arithmetic, ceiling merge classes, KILL-SUB-04 three-field check, 1,000-case seeded date-monotonicity
  property, scope/charter checks, and all four G-SUB-07 (PD-252) planted/honest arms.
- Contracts and layers unit/property/integration tests (`xtask/tests/g_contracts_layers.rs`): template byte-for-byte
  span check, heading exactness + whitespace/case/rename failures, 200-case seeded Fisher-Yates section-reordering
  property, INV-SUB-13 dependency-target rule, journey-step and no-claim checks, CGR-07 whole-file and per-section
  shrink (81 % / 79 % / moved + real git repo tests), `{L0..L6, UTIL, CI}` + INV-WEDGE-01 layer tests, and all four
  INV-SUB-13 / CGR-07 planted/honest arms.
- Corpus-licence unit/property/integration tests (`xtask/tests/check_corpus_licenses.rs`, `xtask/tests/g_data_06.rs`):
  per-check planted/honest arms; 256-case seeded order, permitted-terms, quarantine-rename, cap-split and
  KILL-DATA-05-rename properties; and the four G-DATA-06 planted arms (NC-ND, PoLyInfo, quarantine-tier, unlicensed),
  each rejected in 256 of 256 seeded cases.

## No-claim boundaries

Green `xtask` runs verify only the checks currently implemented (`check-schedule`, `loc`, `check-scope`,
`check-contracts`, `check-layers`). They do **not** run or replace `check-stack-lock` (BD-020), `check-substrate`
(BD-019), `check-color` (BD-023), `check-journey-coverage` / G-SUB-06 (BD-068), `check-licenses` (BD-026),
`fchem doctor`'s 80 % warning surface (BD-111), `CGR-07` gate-id non-deletion (`PD-58`, BD-060), or DSR qualification
(BD-603). `xtask` grants no scientific authority and certifies no upstream dependency pin.

A green `check-corpus-licenses` run does not pass checks (9) or (10) (BD-550), does not wire its CI triggers (BD-003,
BD-027), does not guard the `fchem-pack seal` entry point itself (BD-052.04), holds no KILL-DATA-05 content digest at
M0, and grants no licence: the T-FACTS cap is a curation cap, not an authorization (§33.2).
