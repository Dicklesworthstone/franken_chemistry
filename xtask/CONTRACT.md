# xtask

## Purpose and layer

CI: std-only workspace checks invoked via `cargo xtask` (`[alias] xtask = "run --package xtask --locked --"` in
`.cargo/config.toml`; BD-017; plan §44.1, §47.5). This crate is exempt from the 14-day `crates_exercised` journey
freeze (CGR-06; §44.4) and sits outside the scientific `L0`–`L6` layers.

In BD-017, `xtask` delivers the subcommand dispatcher, a reusable std-only minimal TOML reader (`registry_toml`),
a strict std-only RFC 8259 JSON reader (`json`), the typed parser and canonical serializer for
`registries/schedule.toml` (`schedule`), and `xtask check-schedule` (G-SUB-05; INV-SUB-15; KILL-PORT-01;
KILL-PORT-02; ADR-016; ADR-118).

## Public types and semantics

`run_cli` dispatches subcommands (`check-schedule`, `help`, no-subcommand usage). `registry_toml::parse_toml`
parses the TOML subset used by `registries/*.toml` into deterministic `BTreeMap`-backed `TomlValue` trees with
1-based line diagnostics. `json::parse_json` parses strict RFC 8259 JSON into `JsonValue`. `schedule::Schedule`
represents the §44.2–§44.3 creation rows (`RowId`, `RowStatus`, `ClosedKind`, `Layer`), forbidden alias map
(ADR-001, ADR-002), off-graph probes (ADR-016.8), excluded admission harness (`tests/admission-smoke/`), separate
workspaces, OPEN-ID-06 / OPEN-VV-01 confirmation records, and ADR-118 extraction records (`fchem-elements` ->
`fchem-core`). `check_schedule::evaluate_schedule` evaluates `Schedule` against `WorkspaceMetadata` and observed
disk probes to produce a deterministic `ScheduleVerdict`.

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
- `check-schedule` invokes `cargo metadata --format-version 1 --locked` via plain `cargo` on `PATH` (through the
  rch shim) and never mutates `Cargo.lock`.

## Error model

`xtask` is a CI gate tool (area `SUB`/`PORT` gates and kills; §29.6 mints no `FCHEM-*` refusal code for `check-schedule`).

- Exit `0`: no subcommand (prints usage), `--help`, or `check-schedule` PASS (zero findings).
- Exit `1`: G-SUB-05 gate failure; prints each finding with its rule (`G-SUB-05/off-row-crate`,
  `G-SUB-05/unopened-or-later-row-edge`, `G-SUB-05/probe-or-harness-dependency`, `G-SUB-05/third-live-probe`,
  or `KILL-PORT-02`), offending crate/edge, row, and remediation context.
- Exit `2`: unknown subcommand, invalid CLI flag, malformed `schedule.toml` (with 1-based line number), or
  unreadable/truncated workspace metadata.

## Determinism class

| Operation | Class | Scope |
|---|---|---|
| `registry_toml::parse_toml` and `format_toml_string` | Exact (`ExactValue`) | `cross-isa`; pure integer/UTF-8 parsing |
| `json::parse_json` and `format_json_string` | Exact (`ExactValue`) | `cross-isa`; pure RFC 8259 parsing |
| `schedule::Schedule::parse` and `to_toml_string` | Exact (`ExactValue`) | `cross-isa`; `BTreeMap`/`BTreeSet` canonical ordering |
| `check_schedule::evaluate_schedule` | Exact (`ExactValue`) | `cross-isa`; order-independent over metadata permutations |
| `WorkspaceMetadata::load_live` and `discover_probes_on_disk` | N/A (host I/O) | Reads live workspace state via `cargo metadata --locked` and filesystem |

## Cancellation behavior

Synchronous single-process CLI checks with no async runtime (`asupersync` is absent) and no detached threads.
TOML and JSON parsers enforce nesting caps (64 and 128 levels) and a 64 MiB JSON input cap.

## Unsafe boundary

`#![forbid(unsafe_code)]` is declared at both `xtask/src/lib.rs` and `xtask/src/main.rs` and inherited via
`[lints] workspace = true`. The Rust standard library and the external `cargo` binary invoked via `PATH` (rch
shim) form the sole trusted boundary; no FFI or third-party crates.

## Feature flags

None. Gate rules and fail-closed parser checks cannot be disabled by Cargo features.

## Conformance tests

- Dispatcher unit tests: no-subcommand exit 0 with usage; unknown-subcommand exit non-zero with usage; static
  checks on empty `[dependencies]`, `#![forbid(unsafe_code)]`, and `.cargo/config.toml` alias.
- Schedule parser unit tests: round-trip of all five §44.3 rows in committed `registries/schedule.toml`; rejection
  of unknown row ID, duplicate crate on two rows, missing `[harness]`, alias name on row, and malformed syntax
  naming its line.
- `check-schedule` rule unit tests: both directions for off-row crate, unopened/later-row edge vs downward
  composition-root edge on an open row, probe/harness dependency, third live probe vs two live probes, distinct
  `KILL-PORT-02` findings (crate ahead of row and closed-count overflow), ADR-118 `fchem-elements` -> `fchem-core`
  extraction accepted without counting as breadth, and truncated-metadata refusal.
- Property test: 64 seeded SplitMix64 permutations per fixture over workspace members, packages, dependencies, and
  resolve nodes asserting exact verdict equality.
- Integration tests (`xtask/tests/g_sub_05_schedule.rs`): all five G-SUB-05 planted/honest arms (off-row crate,
  unopened edge, probe/harness dependency, third probe, ADR-001/ADR-002 alias names) plus real CLI subprocess
  checks against fixture files under `xtask/tests/fixtures/schedule/`.

## No-claim boundaries

Green `xtask check-schedule` verifies only the §44.3 schedule rows, composition-root downward edges, off-graph
probe cap, and harness exclusion against `registries/schedule.toml`. It does **not** run or replace
`check-stack-lock` (BD-020), `check-substrate` (BD-019), `check-contracts`/`check-layers` (BD-022), `xtask loc`
(BD-021), `check-journey-coverage` / G-SUB-06 (BD-068), `check-licenses` (BD-026), or DSR qualification (BD-603).
It grants no scientific authority and certifies no upstream dependency pin.
