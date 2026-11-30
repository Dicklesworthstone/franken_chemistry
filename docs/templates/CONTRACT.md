<!--
  FrankenChemistry Crate Contract Template (BD-022.01; plan §0.2, §44.5, §45.5, §56.0 rule 2).
  Ten required `## ` headings copied verbatim byte-for-byte from FrankenSim `CONTRACT_SECTIONS`:
    source_repo:    https://github.com/Dicklesworthstone/frankensim (FD-01 pin)
    source_rev:     dca8bbb841e4f1303660983800cd6b8f6343fa16
    source_file:    xtask/src/main.rs
    source_lines:   212-223
    source_span:    xtask/src/main.rs:212-223
    file_blake3:    968418f7058420d47cc60d67b47a969910448b440a11ea2de47e8bce59af089a
    span_blake3:    44f9fe9fb2fba4fe706f12b5d238ab6a11b05fa01a8dc4de796d0343900cbe04
  Do not rename or drop any of the ten `## ` headings; `cargo xtask check-contracts` enforces
  exact byte-for-byte matching (INV-SUB-13) and the 80% non-shrink rule relative to HEAD (CGR-07).
-->

# <crate-name>

## Purpose and layer

<Layer (L0–L6, UTIL, or CI)>, <schedule row (M0–M3)>, crate <# of §44.2>: <one-line charter matching
`registries/loc_budget.toml`>.

Journey step served: <journey-id and stage (e.g., `J-B-01 / J0-network stoichiometry stage`), or
`none (<reason, e.g., CI gate crate exempt under CGR-06>)`>.

Module families: [<comma-separated top-level module families matching `registries/loc_budget.toml`>].

## Public types and semantics

<Describe every public type, function, and semantic invariant exposed by the crate. State clearly
that model outputs are `Estimated` and that nothing here mints `Verified` or `Validated` authority
outside `fchem-admit` (§6.0).>

## Invariants

- <List every crate invariant enforced by types, constructors, or runtime checks.>

## Error model

<List canonical typed refusal codes `FCHEM-<AREA>-<CODE>` from plan §29.6 with trigger condition and
repair action, or state explicitly if the crate is a non-scientific CI/support crate with exit codes.>

| Canonical code | Raised when | Repair |
|---|---|---|
| `<FCHEM-AREA-CODE>` | <condition> | <measurement, experiment set, or input repair> |

## Determinism class

Per-operation numerical and replay properties (§44.5, §45.5; ADR-107). Keep this heading verbatim as
`## Determinism class` (FrankenSim `xtask/src/main.rs:217`). Every public operation declares its own
row using all five §45.5 property columns; this table stays empty until the crate's first public
operation and **never** collapses to a single crate-level class (§56.0 rule 2(c)). The typed
property definitions live in §45.5's owner (`OPEN-SUB-07` default: `fchem-elements`'
canonical-encoding module; BD-604).

Allowed vocabularies (§45.5):
- `Numerical semantics`: `ExactValue` | `CertifiedEnclosure` | `BoundedApproximation` | `EmpiricalEstimate`
- `Bound provenance`: `Proof` | `ExhaustiveDomain` | `VerifiedInterval` | `DifferentialHighPrecision` | `EmpiricalBenchmark` (or `n/a (exact)` for `ExactValue`)
- `Replay scope`: `cross-isa` | `same-isa` | `one-host` | `none`
- `Stochastic estimand`: `none`, or the declared estimand with convergence and uncertainty evidence
- `Portability`: the ISAs and host classes on which the declared replay scope was shown

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|

## Cancellation behavior

<Describe cancellation semantics (synchronous/bounded kernel, cooperative `Checkpoint` polling, or
structured `asupersync` region close to quiescence). Note any explicit resource caps.>

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root with zero `allow(unsafe_code)` in first-party source
(INV-SUB-08; §44.5).

Exception form (use ONLY when a pinned dependency's macro expansion emits `allow(unsafe_code)`,
checked by `xtask check-substrate`, BD-019):
- Fallback root attribute: `#![deny(unsafe_code)]` (never `#![allow(unsafe_code)]`).
- Recorded macro source: `<pinned-crate@rev>`, `<macro-name>`, `<expanding file:line>`.

Trusted boundary: Rust `std` and the dependencies declared in `registries/trusted-boundary.toml`
(§44.5).

## Feature flags

<List every Cargo feature flag and its effect, or write `None.` Safety, exactness, and refusal checks
must never be disabled by feature flags.>

## Conformance tests

<List the owned gates (§48, §50), planted defects (CGR-06), unit/property tests, and e2e journey
checks.>

| Gate | Planted defect | Planted test | Honest control |
|---|---|---|---|
| `<GATE-ID>` | `<PD-nnn>` | `<test path>` | `<test path>` |

## No-claim boundaries

<State explicitly what this crate NEVER claims (epistemic authority, physical validity, unverified
extrapolation, etc.). This section must never be left empty; if a crate has no further exclusions,
write an explicit `none` statement.>
