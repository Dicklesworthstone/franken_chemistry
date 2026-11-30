# fchem-sample

## Purpose and layer

L0 sample crate for BD-022.05 honest control arm.

Journey step served: J0-network stoichiometry stage.

Module families: [exact, table].

## Public types and semantics

Pure exact arithmetic fixture types; mints no epistemic colour or validation authority (§6.0).

## Invariants

- All arithmetic is checked integer arithmetic without silent truncation.
- Canonical identity encodings preserve full 32-byte digests.
- Contract text stays above 80% of HEAD unless moved to a linked part file.

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-NUM-OVERFLOW` | checked arithmetic overflows `i128` | split or bound inputs |

## Determinism class

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `exact_add` | `ExactValue` | n/a (exact) | `cross-isa` | none | x86_64 and aarch64 |

## Cancellation behavior

Synchronous bounded kernel with no async runtime and no detached threads.

## Unsafe boundary

`#![forbid(unsafe_code)]` at crate root with zero `allow(unsafe_code)`.

## Feature flags

None.

## Conformance tests

Covered by `xtask/tests/g_contracts_layers.rs` BD-022.05 honest control.

## No-claim boundaries

Does not claim physical material validity, measurement authority, or empirical qualification.
