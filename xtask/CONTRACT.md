# xtask

## Purpose and layer

CI: std-only workspace checks invoked via `cargo xtask` (`[alias] xtask = "run --package xtask --locked --"` in
`.cargo/config.toml`; BD-017, BD-021, BD-022; plan §44.1, §44.4, §44.5, §47.5). This crate is exempt from the 14-day
`crates_exercised` journey freeze (CGR-06; §44.4) and sits outside the scientific `L0`–`L6` layers.

Journey step served: none (CI gate crate; exempt from the 14-day journey freeze under CGR-06).

Module families: [bundle, check_chem_claims, check_color, check_contracts, check_corpus_licenses, check_durability_horizon, check_gates,
check_journey_coverage, check_layers, check_leads, check_licenses, check_maturity, check_oracles, check_runtime_identity,
check_schedule, check_scope, check_slots, check_stack_lock, check_status_fields, check_substrate, check_test_liveness,
ci, det_lints, dsr, journey, json, loc, plan, ratchet, registry_toml, schedule, scorecards, upstream_audit].

`check-status-fields` (FW-56.03) flags status fields and setters that bypass derivation.
`check-test-liveness` (FW-60.04) flags ineffective tests and production placeholders.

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

In BD-060, `xtask` adds the `ratchet` family: `check-tolerances` (G-VV-CGR-05, §48.13: per-entry and per-arm diffs of
`fchem-gate-tolerances.toml` against a base revision, append-only history rows, the per-semantics rules, exact-binomial
requalification of `statistical` regions from their OC records, sealed-region scope, PD-454's TaskSpec rule and the
thin-margin `live_default` rule), `check-non-deletion` (G-VV-CGR-07, D21: row and gate-id non-deletion across every
registry named in `registries/non_deletion.toml`, fail-closed coverage, and the 80 % contract shrink rule with removed
lines counted as moved when they appear verbatim in another contract or `docs/**.md`) and `check-closures`
(G-VV-CGR-08, §56.0 rule 1, §51.1: closure evidence over the tracked `.beads/issues.jsonl`, defect dispositions in
`fchem-defect-dispositions.json`, and the per-family KILL-VV-05 counts in `registries/cgr08_counts.json`). The checks
are functions over injected texts; only the CLI asks git for a base revision (`--base REV`), and `--base-file`,
`--no-base` and `--base-dir` inject one instead.

In BD-064, `xtask` adds `journey run <ID>` (`journey::{run, run_log, b3}`): it validates the journeys tree, encodes
the journey directory as the canonical bundle that `fchem_vv::journey::bundle` hashes, runs the `fchem-vv` `journeys`
target through plain `cargo test` (`--profile`, `--bead`, `--phase`, `--max-attempts`, `--out-root`), and writes the
collected §56.0 lines and the receipt under `<out-root>/ledger/journeys/<id>/`. It refuses a collected log whose line
count or BLAKE3 differs from the target's own trailer, any line `check-log` refuses (a repeated JSON key included), a
receipt whose `spec_hash` differs from xtask's own BLAKE3 of the bundle it sent, and a receipt naming another journey,
profile or path. A missing or unreadable `fchem-claims.json` is exit 2, never an empty row set. `check-layers` adds
`journey-target-missing-dep`: the target crate's normal `fchem-*` dependencies are exactly the declared UTIL set, so a
missing one fails as a seventh fails `util-undeclared-dep`. `json::parse_json_strict`
refuses repeated object keys and malformed `\u` escapes.

In BD-059 (partial), `xtask` adds `check-chem-claims` (`check_chem_claims::{model, check}`; G-VV-CGR-01, §49.3): the
rules decidable at M0 over `fchem-claims.json` (`--claims`), with rule 1 against a base registry (`--base REV`,
`--base-file`, `--no-base`; an unresolvable `--base` is exit 2, while outside a git checkout the default base is
reported absent) and corpus refs resolved against `--corpus` (default `data/vv-corpus/chem/chem-v1.tsv`, §48.5).
Every report lists the rules and clauses it does not check; a PASS is not G-VV-CGR-01 green.

In BD-059.03–.10, `check-chem-claims` adds `check_chem_claims::{structural, receipts, floor, manifest}`: rules 2
(receipts by `receipt:<path>` or `ledger:b3:<hex>` in `--receipt-store DIR`, fresh at `--candidate-rev REV` or by the
versioned execution-input digest over `registries/gate_inputs.toml`), 4, 6 (`registries/obligation_floor.toml`, the
§48.12 map as data; an absent map fails), 7, 8, 9, 11, 12, 14, the §49.5 notes and proxy rows, the month-6 freeze
(`registries/row_freeze.toml`), INV-CLM-08, and G-VV-CGR-02 manifest parity over `--corpus`. Every report adds one
keyed tally per row (`tallies` in `--json`), the undecided rows, the clauses failing closed until their input exists,
and the clauses not checked; a PASS is still not G-VV-CGR-01 green.

In BD-450.07, `check-chem-claims` also runs INV-CLM-70's lint arm (`check_chem_claims::permission_lint`) over
first-party sources: a code line naming `UsePermission` with an ordering (min/max/cmp/partial_cmp/clamp/sort, an
ordered collection, a comparison or an integer cast) or an Ord/PartialOrd derive or impl on it is an `inv-clm-70`
finding (tests/chem_claims_rule8_grants.rs). Rule 8's composed-row NL-07 clause stays unchecked: no
`fchem-claims.json` field names a row's inputs.

In BD-553, `xtask` adds the `bundle` family (`bundle::{locator, check}`) and `cargo xtask bundle-check` (G-DATA-94, §0.6, ADR-098): std-only git object resolution strictly by recorded 40-hex `(commit, tree, blob, path)` IDs (or a BLAKE3-verified authorized `git bundle`), never `HEAD` or working tree, with `resolved_blake3` and `raw_output_blake3` digest verification, rights/disposition checks, and explicit `Unavailable` reporting.

In BD-069.03 and BD-068.11, `check-gates` also reads `gate_evidence."G-WEDGE-00"` (`check_gates::exit_rows`): recorded
§37.5 rows and kill criteria with commit, date, three status fields and evidence files. Each file must still have its
recorded digest and show every cited lane stage or test as passed. Row 5 is the record `build-time` writes, and its
status must follow from its measured value. Green does not prove that every row is recorded or that the exit holds.

In BD-603, `xtask` adds the `dsr` family (`dsr::{sha256, policy, digest, receipt, qualify, integrate}`) and the `cargo xtask dsr-qualify` and `cargo xtask integrate` subcommands (G-SUB-103, §47.6, ADR-103, AR04): installed out-of-tree policy authority with gated strong promotion, clean candidate export with fresh `OUT_DIR` and mutable-source/undeclared-read controls, canonical BLAKE3 `execution_input_digest` excluding receipt-only prefixes, FIPS 180-4 SHA-256 DSR aggregate receipt join (`<head>|<dirt_sha>|<lock_sha>`), and single-transaction `git update-ref --stdin` compare-and-swap integration running zero candidate code, hooks included, at integration privilege. Its target is a clean checkout of `main` with its `master` mirror (`--repo`, ADR-124) or a bare repository (`--bare-repo`). A checkout that could not follow the new `main` is refused before any ref moves (BD-603.11). A qualified command takes over only a named list of the caller's variables, and the policy's toolchain must be the one the candidate pins (BD-603.02). An installed policy names the binary that may judge under it, and both commands refuse any other binary and any successor its predecessor did not approve (BD-603.01). Without `--policy` they use the policy compiled into them. Integration reads the receipt from outside the repository and compares its commit, tree, lockfile digests and kept output with what they describe (BD-603.04). A traced run counts connections to other machines as undeclared reads; a datagram sent without connecting is not seen (BD-603.03).

## Public types and semantics

`run_cli` dispatches subcommands (`check-schedule`, `loc`, `check-scope`, `check-contracts`, `check-layers`, `journey`,
`check-log`, `check-chem-claims`, `check-slots`, `check-corpus-licenses`, `check-tolerances`, `check-non-deletion`,
`check-closures`, `check-oracles`, `check-det-lints`, `check-cargo-env`, `check-color`, `check-substrate`, `check-runtime-identity`, `check-ratchet`, `check-maturity`, `bundle-check`, `dsr-qualify`, `integrate`, `ci`, `help`,
no-subcommand usage). `registry_toml::parse_toml` parses the TOML subset used by
`registries/*.toml` into deterministic `BTreeMap`-backed `TomlValue` trees with 1-based line diagnostics.
`json::parse_json` parses RFC 8259 JSON into `JsonValue` (a repeated object key keeps the last value);
`json::parse_json_strict` refuses a repeated key.
`schedule::Schedule` represents the §44.2–§44.3 creation rows (`RowId`, `RowStatus`, `ClosedKind`,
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

`ratchet::tol_file::TolFile` reads the §48.13 subset of `fchem-gate-tolerances.toml` (entries keyed `EntryKey` = gate
plus optional arm; `Region::{Exact, Numerical, Statistical}`; history rows) with BD-017's reader and a decimal pre-pass
into exact `ratchet::bignum::Dec` values; `OcRecord` is the M0 OC record ([U]; superseded by BD-505's CGR-80 record).
`ratchet::binomial::upper_tail` and `recompute` give exact `P[K > c]` for `K ~ Bin(n, p)` by integer arithmetic.
`ratchet::gate_tolerances::check_tolerances` returns a `TolVerdict` of per-entry `EntryReport`s (`Change`, regions,
recomputed OC, findings); `ratchet::non_deletion::check_non_deletion` returns an `NdVerdict` over two `Tree`s;
`ratchet::closures::check_closures` returns a `ClosureVerdict` with per-family `FamilyCount`s. Every finding is a
`ratchet::Finding` with a `cgr-05/…`, `cgr-07/…` or `cgr-08/…` rule slug.

`check-oracles` (G-VV-CGO-01, BD-061.02) reads `cargo metadata --format-version 1 --no-deps --locked` (or
`--manifests`) and `registries/oracles.toml`; it fails an unnoted or stale external dev-dependency note, an FD-15 crate
outside `[dev-dependencies]`, a library oracle linked at runtime by its consumer or in the normal/build closure of the
crate it verifies (PD-60; INV-VV-03), a frankensympy oracle (OPEN-VV-02) and missing evidence; it prints every note
and exits 0 on pass, 1 on findings, 2 on a usage error. A note whose dev-dependency is removed is retired in place,
never deleted.

`check_contracts::properties` (BD-604.03; §44.5, §45.5; ADR-107) reads each contract's per-operation table under
`## Determinism class` (one column per §45.5 property plus the operation name) and is called by `check-contracts`.

`check-cargo-env` (BD-030.05; §44.1, §46.3) reads `.cargo/config.toml` (or `--config PATH`; `--workspace-root PATH`)
with `registry_toml::parse_toml` and fails unless `[env] RAYON_NUM_THREADS` is present (a string or `{ value = … }`)
and is an integer in 1..=8; exit 0 pass, 1 finding, 2 usage.

`check-color` (G-VV-CGR-03, G-VV-CGR-04; BD-023.01-.03, BD-050.04; §47.5, §48.10, §7.3, INV-CLM-01, INV-CLM-02) checks every `fchem-*` member
of `cargo metadata --no-deps --locked` (or `--metadata`), keyed on the package name. Literal rule: a fail-closed
tokeniser reads `src/**/*.rs`; a positive `Color::Verified`/`Color::Validated` construction (aliases and imports
followed) outside `fchem-admit` and test code (`#[cfg(test)]` items, test-only modules) fails, a pattern read passes,
an untokenisable file refuses. Handle rule, from rustdoc JSON with private items (`cargo rustdoc --locked`,
format_version 61): a bare `AdmittedColor` field of either visibility in a public type outside `fchem-admit` fails,
and so does a public raw `fs_evidence::Color` field in a public `fchem-*` type. No promotion: a public function or
associated type of a numerical-only package (the `registries/schedule.toml` layers named in
`registries/authority_types.toml`) whose return type reaches an authority-bearing type (that registry's rows, every
`fchem-admit` type and re-export) fails; an empty set passes with one PENDING NotApplicable line. A missing or partial
rustdoc document is a refusal. One verifier (INV-CLM-02, ADR-004): from the same rustdoc JSON, exactly one impl whose
trait resolves to `fs_evidence::AdmissionVerifier` (aliases, re-exports and macro-generated impls counted; blanket
and synthetic copies skipped), in `fchem-admit`, on a non-public type; no `ClaimAdmissionHandle` type outside
`fchem-admit`, and in it private fields, no public by-value constructor and no trait impl beyond the non-constructing
derives; a token scan of every other package's production `src/` finds no `from_receipt` identifier. Exit 0 pass, 1
finding or refusal, 2 usage; one §56.0 line per package and rule.

`check-substrate` (BD-019, BD-006; §42, §42.7, §41.5, §44.5, §47.1) reads `cargo metadata --format-version 1 --locked`
for each present workspace (harness, main, worker, mcp at their fixed paths), first-party sources (lexed by
`det_lints`), rustdoc JSON for every crate outside the `Cx` naming set, `franken-stack.lock` and
`registries/runtime-identity.toml`. It applies the singleton rules (the asupersync count under the row's mode, an
`asupersync_free` closure, each fs-\* name once, `Cargo.lock` unchanged), the `Cx` rules, the package rules (the
forbidden closure on the production platforms, `cargo tree -i` parity, Franken-only direct dependencies) and the
source rules (`forbid` on crate roots, `unsafe`, `allow(unsafe_code)`, shared-tree paths). `check-runtime-identity`
(BD-019.05) compares each present workspace's asupersync ids with its approved row and scans interface crates'
rustdoc JSON for a `Cx`. Both: exit 0 pass, 1 finding, 2 usage; `--log` writes §56.0 lines (absent workspaces
PENDING).

`check-ratchet` (BD-025; `ratchet::enumeration`; INV-SUB-06; §23.2, §26.2, §43.2) reads
`registries/fchem-enumeration-ratchet.json` (`fchem.enumeration-ratchet/1`; per enum: crate, type, `ceiling`,
`current`, `ceiling_adr`, `ceiling_source`, `planned`) and counts each enum's variants from its crate's rustdoc JSON.
It fails when the count differs from `current` (`inv-sub-06/count`) or `current` exceeds `ceiling`
(`inv-sub-06/ceiling`). An absent crate counts 0. A present crate whose type is missing, ambiguous, not an enum or
stripped, or that lies outside the main workspace, fails (`inv-sub-06/unreadable`). A ceiling that differs from the
base revision (default HEAD; `--base-file`; `--no-base` records the rule not run) must cite an Appendix J ADR other
than the base row's (`inv-sub-06/ceiling-change`), and a base row is never dropped (`inv-sub-06/row-removed`).

`check-maturity` (BD-024; `check_maturity`; DR-X2-10; ADR-014; ADR-017) validates
`registries/capability-maturity.json` (`fchem.capability-maturity/1`; entries id, level, evidence, owner_crate,
optional level_name) and its schema document `registries/capability-maturity.schema.json` against FrankenSim's L1-L5
names verbatim (`docs/MATURITY_LEVELS.md` at the pinned rev): "L3-RANK" and "L4-COUPON" fail as
`maturity/rank-level`, any other level as `maturity/level`. The level rule also reports either rank string in the
root `README.md` with its line number (BD-074.05). The notation rule reads only the declared time fields
(keys or columns named date, due, deadline, month, week) of `registries/*.toml`, `capability-maturity.json`,
`data/journeys/**` and `docs/delivery/*.md`: an `M<n>` token that states no month or week fails
(`notation/m-phase-as-time`), as does one beside a month outside its ADR-017 range (`notation/phase-month-mismatch`);
an unreadable in-scope file fails. `--rules level,notation` selects the rules.

`ci` (BD-027.01-.06, BD-068.01): `cargo xtask ci [--lane merge|nightly|weekly]`, the one CI command
(`docs/delivery/CI.md`). `ci::aggregate` runs `CheckSpec`s (an xtask subcommand as a child of the same binary, a
program, an in-process check, or `Missing { owner }`) on at most 8 threads under each check's timeout and a lane
`Deadline`, killing a timed-out child's process group; `Outcome` is `Pass`, `Fail`, `Panicked`, `TimedOut` (naming the
limit), `CannotStart`, `Missing` or `Unavailable` (an rch refusal: blocked, never failed, never green); `exit_code` is
1 on any failure, 3 when only `Unavailable`, else 0. `ci::registry::REGISTRY` lists every §47.5 check with lane, kind,
owning bead, ids, timeout and planted/honest arms; checks that do not exist yet are `Kind::Missing` with their owner
(the nightly batteries BD-183/BD-606/BD-084); `self_check`
and `check_arm_sources` fail a missing registration, a duplicate, a check without a planted or honest arm, and an arm
that is not a live `#[test]`. `ci::run::base_option` names the option by which a check takes the commit it compares the
candidate with; the lane fills it from `FCHEM_MERGE_BASE`, and an empty one fails the check.
`check-stack-lock` (BD-020, BD-605.01-.02; §41.4-§41.6; G-SUB-03, G-SUB-10, G-SUB-105) aligns `franken-stack.lock`, active
workspace `Cargo.lock`s, `upstream.lock`, optional `.deps/` heads and clean-tree/input hashes (`--integrity`, §41.5
canonical TOML and length-delimited BLAKE3 streams), per-row workspace-scoped shared-rev rules (including admission
harnesses and active probes), direct `fchem-*` FD confinement (`dep_kinds`), and `--locked` lock byte-identity.
`upstream-audit` (BD-605.03-.05; §41.6 rule 3(b); G-SUB-105) runs read-only against scratch clones (never `.deps/` or
locks), records full 40-hex commits and blob hashes, diffs V0 rustdoc-JSON digests, classifies diffs (API, schema,
numerical, licence, performance; fail-closed on unmatched diffs), and opens qualification-candidate beads via `br create`.
`check-licenses` (BD-026; §44.5, §47.2; G-SUB-10, G-SUB-11) checks normal/build/workspace-dev closures against
`registries/licences.toml` (SPDX boolean expressions, `LicenseRef-*`, `license_file` BLAKE3, FD-19 rider override)
and scans sources outside `tests/oracles/` against `registries/trusted-boundary.toml`.
`check-journey-coverage` (BD-068.02; §37.3, §44.4; G-SUB-06, KILL-WEDGE-10) enforces the 14-day `crates_exercised`
freeze on non-exempt crates (ignoring `crates_linked`-only and no-op span stages) with §54.0 rule 7 verdicts. A frozen
crate's public items are compared with the base token by token (`extract_pub_items_from_sources`, `added_items`): items
of inline and file modules, methods by their type, `pub use` lists name by name, `#[cfg]` conditions, and the text of
macros that make items public. Not seen: a new field or variant of a type that is already public, and an item that
became reachable only because its module became public. A `--base` that names no commit is an error.
`ci::lanes` (`Lane`, `lane_timeout` 1..=3600, `child_env`, `check_config_text`, `preflight` = `sbh check --need 20G`),
`ci::log` (`libtest_results`, `judge_arms`, `arm_lines`), `ci::journeys` (`every_merge`, `classify`, `run_one`, `step`),
`ci::workflows::check` (no entry under `.github/workflows/`), `ci::run::run_lane` and `ci::cli::run_cli`. `journey run`
now sends the ledger (`ledger_events`, `read_baseline`, `baseline_path`), requires the target's one ratchet line and a
context per stage (`ratchet_line`), and keeps a clean receipt as the baseline (`clean_receipt`).
A merge compares against the installed receipt. The candidate must retain a regular file at every installed baseline
path, including profiles outside this run. It may update the file or add a first baseline. Registered events are append-only.
CI checks the recorded event ids, affected stages and required outcomes. A required withdrawal takes precedence over
a downgrade and leaves no grant. A downgrade to `Estimated` can only lower an evaluation the phase already permits.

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
- `check-tolerances`, `check-non-deletion` and `check-closures` fail closed: an unknown gate, an unresolvable OC record,
  an uncovered registry, an unknown extractor and an unpublished or stale count file are findings, never passes; a
  lowered error enclosure and a change of semantics are refused rather than requalified. A base file listed at the
  base revision whose blob cannot be read is an error, never an empty base, and `--base-file` with statistical entries
  needs `--base-oc-dir` holding every base OC record the base file names (a missing one exits 2). A statistical
  entry's registered OC characteristics never change, whether or not its region does, and a history row's evidence
  names workspace-relative files that resolve (a root-level file counts; a directory names no record). Keyed registry
  rows are counted (a repeated key is one identity per row; `json-keys` reads strict JSON, so a repeated object key is
  unresolvable); a coverage row whose extractor changes is also judged under the base's
  extractor; a tracked contract outside the candidate walk is read from disk. A close reason citing `docs/delivery/`
  must name a record under it. `check-contracts`, `check-tolerances` and `check-non-deletion` read a base revision only
  from the git root: a `--workspace-root` below it is refused (exit 2; set `GIT_DIR`/`GIT_WORK_TREE` to check an
  exported tree); `--no-base`, `--base-file` and `--base-dir` read no git.
- Live metadata checks invoke `cargo metadata --format-version 1 --locked` via plain `cargo` on `PATH` (through the
  rch shim) and never mutate `Cargo.lock`.

## Error model

`xtask` is a CI gate tool (area `SUB`/`PORT` gates and kills; §29.6 mints no `FCHEM-*` refusal code for these checks).

- Exit `0`: no subcommand (prints usage), `--help`, or check PASS (zero blocking findings).
- Exit `1`: gate failure naming each finding's canonical rule (`G-SUB-05/*`, `KILL-PORT-02`, `G-SUB-07/*`,
  `KILL-SUB-04`, `INV-SUB-13/*`, `CGR-07/*`, `check-layers/*`, or `INV-WEDGE-01/*`), offending crate/file/edge, and
  remediation context.
- `check-contracts` reads each contract's per-operation `## Determinism class` table (BD-604.03). A section with no
  per-operation header, a crate-wide Operation cell or a one-class prose line is `ADR-107/crate-level-single-class`;
  a header without all five property columns is `ADR-107/missing-property-column`; a cell that names no §45.5 value
  is `ADR-107/unknown-property-value`; an `ExactValue` row with `VerifiedInterval` provenance is
  `PD-483/interval-declared-exact-value`; a bounded semantics with no provenance is `ADR-107/bound-without-provenance`;
  a `CertifiedEnclosure` whose weakest named provenance is not `Proof`, `ExhaustiveDomain` or `VerifiedInterval` is
  `G-VV-103/enclosure-without-sound-bound`.
- Exit `2`: unknown subcommand, invalid CLI flag, malformed `schedule.toml` / `loc_budget.toml` (with line or field
  context), invalid UTC evaluation date, or unreadable/truncated workspace metadata.

## Determinism class

Per-operation numerical and replay properties (§44.5, §45.5; ADR-107).

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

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
| `ratchet::binomial::upper_tail`, `recompute`, `ratchet::gate_tolerances::check_tolerances`, `ratchet::non_deletion::check_non_deletion`, `ratchet::closures::check_closures` | `ExactValue` | n/a (exact) | `cross-isa` | none | exact integer and decimal arithmetic over injected texts; shown on rch worker ISA |
| `journey::schema::parse_and_validate_journey`, `journey::lint::lint_crate_paths`, `journey::lint::lint_workspace`, `journey::log::validate_jsonl` | `ExactValue` | n/a (exact) | `cross-isa` | none | deterministic TOML/JSON/token scans; shown on rch worker ISA |
| `check_contracts::properties::read_table`, `check_determinism_section`, `log_line` (BD-604.03) | `ExactValue` | n/a (exact) | `cross-isa` | none | exact token matching; shown on rch worker ISA |
| `ci::cargo_env::check_config_text`, `check_config_file`, `run_cli` (BD-030.05) | `ExactValue` | n/a (exact) | `same-isa` | none | exact TOML/integer parsing; shown on rch worker ISA |
| `check_color`, `check_substrate`, `check_runtime_identity`, `check_stack_lock`, `check_licenses`, `check_journey_coverage`, `ratchet::enumeration` and `check_maturity` rule evaluators over parsed metadata, sources, registries, locks, receipts and rustdoc JSON (BD-020, BD-023, BD-019, BD-006, BD-025, BD-024, BD-026, BD-068.02) | `ExactValue` | n/a (exact) | `same-isa` | none | sorted deterministic over their inputs; the `cargo metadata`, `cargo rustdoc` and `cargo tree` reads are host I/O (next row); shown on rch worker ISA |
| `ci::registry::self_check`, `check_arm_sources`, `scan_test`; `ci::log::libtest_results`, `judge_arms`, `arm_lines`; `ci::journeys::classify`, `every_merge`; `ci::lanes::check_config_text`, `lane_timeout`, `child_env`; `ci::workflows::workflow_files`; `journey::run::clean_receipt`, `ratchet_line` (BD-027, BD-068.01) | `ExactValue` | n/a (exact) | `same-isa` | none | exact text and JSON matching over injected texts; shown on rch worker ISA |
| `ci::aggregate::run_checks`, `run_check`, `run_process`; `ci::run::run_lane`; `ci::journeys::run_one`, `step`; `ci::lanes::preflight`; `ci::cli::run_cli`; `journey::run::ledger_events`, `read_baseline` (BD-027, BD-068.01) | `ExactValue` (outcomes of child processes; host I/O inputs) | n/a (host I/O) | `none` | none | wall-clock deadlines and child processes; the outcome set is independent of registration order and jobs (`xtask/tests/ci_aggregate.rs`) |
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
  KILL-DATA-05-rename properties (by name and by content hash); and the four G-DATA-06 planted arms (NC-ND, PoLyInfo,
  quarantine-tier, unlicensed), each rejected in 256 of 256 seeded cases. Also: quarantine-tier packs tracked outside
  `data/chemdb`; unregistered provenance sources (NL-11); oracle/evidence marks read from the parsed TOML root;
  case-insensitive SPDX ids; staged bytes from a subdirectory root (real git repo); a quarantined pack's generated
  sidecar excluded from payload digests via its `COMPOSITE` (fail-closed when `COMPOSITE` is missing or unparseable);
  the §33.3 expected tier identical to `fchem-packs` NL-04 (T-FACTS for an applied T-OPEN or share-alike row whose
  conditions name jurisdiction, or whose pack's citation names SRD/SRM terms under any licence string (DR-X2-12);
  else the map's tier); files directly inside `vendor/` or `third_party/` need a marker-level `LICENCE-RECORD.toml`;
  the T-FACTS cap and T-SHAREALIKE placement over packs tracked outside `data/chemdb`; arms that could not run
  (`git-unavailable`, `tracked-file-unreadable`, `tracked-not-hashed`) exit 1 with no kill; curator names trimmed
  before the two-key count; misregistered or duplicate hooks are harness `hook-slot` findings; "Standard Reference
  Database" named as NIST SRD terms.
- Ratchet unit/property/integration tests (BD-060): `xtask/tests/cgr_05_rules.rs` (history, per-semantics, per-arm,
  sealed, TaskSpec, thin-margin and OC-record rules), `xtask/tests/cgr_05_requalify.rs` (the plan's exact OC values,
  a float oracle, and at least 256 of 320 seeded edits on which direction alone never decides), `xtask/tests/cgr_07_rules.rs` (each
  deletion, coverage and shrink rule, and 288 seeded trees: additions never fail, any one removal always does),
  `xtask/tests/cgr_08_rules.rs` (evidence, bug, disposition and count rules, and 272 seeded tracker logs), and the
  gate arms `xtask/tests/cgr_05.rs` (PD-56, PD-451 both forms, PD-452), `xtask/tests/cgr_07.rs` (PD-58) and
  `xtask/tests/cgr_08.rs` (PD-59), registered in `crates/fchem-vv/src/planted/entries.rs`.
- Slot-registry lint (G-RUNG-09, BD-048.05; `xtask/tests/check_slots.rs`): return-type peeling and boundary discovery
  (qualified and generic entry points included), the matching logic on hand-built lists, the planted orphan-output,
  unresolved-consumer and unmarked-boundary arms, the honest toy workspace, the empty-workspace control, the
  add/remove-`SlotSpec` metamorphic arm and the e2e run over this workspace's registry.
- Determinism-table reader (BD-604.03): unit tests in `xtask/src/check_contracts/properties.rs`; the 256-case seeded
  row-permutation property and the workspace run (one §56.0 line per crate) in
  `xtask/tests/check_contracts_determinism.rs`; string-mirror parity with the typed sets in
  `crates/fchem-elements/tests/property_mirror_parity.rs`.
- `check-cargo-env` (BD-030.05): `xtask/tests/cargo_env.rs`, planted missing, zero, over-grant and non-integer values
  fail; the workspace's `.cargo/config.toml` passes.
- `check-color` (BD-023.01-.04): unit tests in `xtask/src/check_color/{lex,source,literal,rustdoc}.rs`;
  `xtask/tests/check_color_literal.rs`, `check_color_handle.rs`, `check_color_no_promotion.rs`; G-VV-CGR-03 arms in
  `xtask/tests/cgr_03.rs` (PD-54, public and private bare `AdmittedColor`, public raw `Color` fail; honest passes) and
  G-VV-CGR-04 arms in `xtask/tests/cgr_04.rs` (PD-55 fails; honest passes); the real-workspace run in
  `xtask/tests/check_color_real.rs` (its OPEN list is empty: any finding fails it). INV-CLM-02 (BD-050.04):
  `xtask/tests/check_color_verifier.rs` (a second impl, direct, aliased, re-exported or macro-generated, fails; the
  honest CLI exits 0). G-SUB-02/G-SUB-04's registered liveness arms: `xtask/tests/g_sub_liveness.rs`.
- `check-substrate` and `check-runtime-identity` (BD-006, BD-019): unit tests in `xtask/src/check_substrate/` and
  `check_runtime_identity.rs`; `xtask/tests/g_sub_02.rs` and `g_sub_04.rs` (every plant fails with its rule named,
  through the library and the CLI; honest fixtures pass); `runtime_identity.rs` (the 16-subset presence-only
  property).
- `check-ratchet` (BD-025): the INV-SUB-06 arms in `xtask/tests/enum_ratchet_arms.rs` (growth without a ratchet
  edit and `current` past `ceiling` fail; controls pass; the real workspace passes at the M0 values) and the count,
  ceiling, absence, ceiling-change, parse, round-trip and rustdoc-counting tests in `xtask/tests/enum_ratchet.rs`. `check-maturity` (BD-024): `xtask/tests/maturity_level.rs`, `maturity_notation.rs` and
  `maturity_arms.rs` (level and notation plants fail, L1-L5 and "month n"/"week n" pass; the real-repository run's
  OPEN list is empty).
- `ci` (BD-027.01-.06, BD-068.01): unit tests in `xtask/src/ci/{aggregate,registry,lanes,log}.rs` and
  `journey/run.rs`; `xtask/tests/ci_aggregate.rs` (failures named; cannot-start, panic, timeout and MISSING fail;
  an rch refusal is `Unavailable`, exit 3; 1000-case order and jobs independence), `ci_registry.rs` (self-check, every
  arm live, MISSING owners), `ci_lanes.rs` (lane selection, 3600 s cap, lane deadline named, config caps, sbh preflight
  both ways), `ci_gate.rs` (a failing check named and exit 1, cannot-start fails, a missed plant or an ignored arm
  fails, a `.github/workflows/` file fails, honest lanes pass, every log line passes `check-log`), `ci_history.rs` (the
  real lane over a small workspace with its own history: one commit that breaks all six history rules fails each check,
  a commit that only adds passes, a missing or unknown merge base fails, and every merge check that offers a base option
  is given one). A partial
  report from an interrupted suite earns no arm credit. An RCH disk admission stop blocks the lane. A separate
  failure in a completed suite fails the lane even if its registered arms passed (FW-68.01). The merge lane
  checks the rendered candidate under `<out-root>/web/out`. The clean site and four intended rejections
  must be recorded together. Missing, stale, duplicated and incomplete site evidence fails the lane.
  `ci_journeys.rs`
  (red receipts red; an allowed or derived refusal with its event and integrity `pass` not red; a red journey fails the
  lane naming the journey and stage).
- `check-stack-lock` (BD-020), `check-licenses` (BD-026), `check-journey-coverage` (BD-068.02), and G-SUB-105 pin integrity / shared-rev / read-only `upstream-audit` (BD-605): `xtask/tests/g_sub_03_stack_lock.rs`, `xtask/tests/g_sub_10_licenses.rs`, `xtask/tests/g_sub_06_journey_coverage.rs`, and `xtask/tests/g_sub_105_integrity.rs` (planted defects, seeded properties, and honest workspace/synthetic controls).

## No-claim boundaries

Green `xtask` runs verify the checks currently implemented (`check-schedule`, `loc`, `check-scope`,
`check-contracts`, `check-layers`, `journey`, `check-log`, `check-chem-claims`, `check-slots`,
`check-corpus-licenses`, `check-tolerances`, `check-non-deletion`, `check-closures`, `check-oracles`,
`check-det-lints`, `check-cargo-env`, `check-color`, `check-substrate`, `check-runtime-identity`,
`check-stack-lock`, `check-licenses`, `check-journey-coverage`, `check-durability-horizon`, `check-ratchet`,
`check-maturity`, `upstream-audit`). They do **not**
run or replace `fchem doctor`'s 80 % warning surface (BD-111), live BD-010 rustdoc baseline generation on remote hosts, or DSR qualification
(BD-603). `xtask` grants no scientific authority and certifies no upstream dependency pin. `check-durability-horizon`
(BD-139.03; home `[U]` until M2 opens `fchem-durability`) evaluates only `on_test_month <= 36 - H` roster eligibility
and makes no durability or admission claim.

A green `check-corpus-licenses` run does not pass checks (9) or (10) (BD-550), does not wire its CI triggers (BD-003,
BD-027), does not guard the `fchem-pack seal` entry point itself (BD-052.04), holds no KILL-DATA-05 content digest at
M0, and grants no licence: the T-FACTS cap is a curation cap, not an authorization (§33.2).

Since BD-060, `check-non-deletion` runs the CGR-07 gate-id non-deletion (PD-58). A green
`check-tolerances`, `check-non-deletion` or `check-closures` run does not prove that a cited test, record or receipt
exists or supports its closure, does not rerun the gate liveness of the registered arms (BD-058.04, BD-058.08), does
not check a live stochastic gate's OC (no `statistical` entry exists at M0; CGR-80 is BD-505's), does not decide
KILL-VV-05 (BD-137), and does not wire CI triggers (BD-003); a run without `--base` checks the static rules only.

A green `check-contracts` run reads each declared row; it does not check that a crate's table covers every public
operation (an empty table, the template's state, passes). A green `check-cargo-env` run does not prove that processes
started outside Cargo carry `RAYON_NUM_THREADS`, nor that non-Rayon pools honour it.

`check-color` exited 1 at its introduction on fchem-admit's two public `proposed: Option<&Color>` request fields;
since BD-050.04 made them private (`KVerRequest::new(..).proposing(..)`, `EvidenceRequest::new(..).proposing(..)`) it
exits 0. `check-substrate` previously exited 1 on the absent `franken-stack.lock` (BD-004; the forbidden-package rule fails
closed); with `franken-stack.lock` present it exits 0 over all 13 crates and 203 packages with full rustdoc JSON. A green `check-color` run does not see colour minted by macro expansion, `include!`, build scripts or
generated code, deserialised authority, items behind a disabled `cfg`, authority held inside a returned struct,
protocol-kernel modules (no `fchem-protocol` yet), impls on function-local types or identifiers a macro assembles. A green `check-substrate` or `check-runtime-identity` run does not
prove what a binary links at run time (G-SUB-106's dynamic arms, BD-081, BD-168), does not see macro-generated or
`include!`d code, and does not check confinement, lock rows or licences (BD-020, BD-026); a missing
`franken-stack.lock`, registry row or rustdoc JSON is a finding, never a pass.

A green `check-ratchet` run judges each closed enum's size, never whether a variant is right; its three ceilings
cite plan sections, not an Appendix J ADR (none states them), and the ceiling-change rule needs git (not run on rch
workers). A green `check-maturity` run does not judge whether a level was earned. Outside the registry and schema,
it checks the two forbidden rank terms in the root README and the declared time fields for phase notation.

`cargo xtask ci` running a check proves only that the check ran on this candidate and passed, with its registered
arms caught and passed in the same run; it says nothing about what the check cannot see, and a local run is not the
rch ISA matrix. A MISSING check fails every run until its bead builds it. The journeys step's baseline is the last
clean receipt xtask kept ([U] default), not an audited choice.
