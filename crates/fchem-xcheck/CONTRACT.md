# fchem-xcheck

## Purpose and layer

L0, M0 (FW-58.02). Compute the exact endpoints of a standard molar mass from the submitted formula using a
separate reader, arithmetic implementation and transcription. The crate has no Cargo dependencies.

Journey step served: a second calculation for K-VER molar-mass receipts in `fchem-admit` (FW-58.04).

Module families: [data, error, formula, rational].

## Public types and semantics

- `parse_formula` returns `Counts` for a neutral, unlabelled formula. Parentheses can nest. A hydrate introduced
  by `·` or `.` can have a multiplier. Every element total is at most 2^53.
- `table` reads the embedded CIAAW 2024 transcription. `StandardWeight` preserves a printed interval or
  expands a single value by its uncertainty in the last printed digits.
- `molar_mass_constant` uses the CODATA 2022 value and the declared coverage factor of five.
- `enclosure` reads text and `enclosure_of_counts` takes parsed counts. Both return two reduced `Rational`
  endpoints in g/mol. `enclosure_fraction` and `enclosure_decimal` expose the endpoints in other representations.
  `enclosure_with_mu` allows an explicit positive ordered interval for testing the scaling assumption.

## Invariants

The lower sum uses each lower weight times its count. The upper sum uses each upper weight. Multiplication by
the corresponding endpoint of the positive molar mass constant preserves the bounds. Checked integer arithmetic
must either retain the exact result or return an error. Reading the primary parser's counts or tables in the
second formula calculation would invalidate the independence claim.

## Error model

`XcheckError` distinguishes syntax, charge, isotope labels, unknown elements, unavailable weights, invalid data,
invalid scale intervals and arithmetic failures. Formula positions are byte offsets. A failed comparison carries
the error's `code()` on the admission record and contributes zero additional passes. A square bracket opens a
group, as in `K4[Fe(CN)6]`. With a digit right behind it, it is an isotope label, which this crate refuses.

## Determinism class

The primary result has exact rational endpoints for fixed input and table bytes. The reader uses ordered counts
and no randomness. This contract makes no cross-platform qualification claim.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `parse_formula`, `Counts`, `Rational` arithmetic and encoding | ExactValue | none | same-isa | none | tested worker only |
| `table`, `molar_mass_constant` transcription and parsing | ExactValue | none | same-isa | none | tested worker only |
| `weighted_sums`, `enclosure_of_counts`, `enclosure_with_mu` | CertifiedEnclosure | VerifiedInterval | same-isa | none | tested worker only |
| `enclosure`, `enclosure_fraction`, `enclosure_decimal` | CertifiedEnclosure | VerifiedInterval | same-isa | none | tested worker only |

## Cancellation behavior

Synchronous calls finish or return a typed error. The caller controls cancellation between calls.

## Unsafe boundary

The crate forbids unsafe code.

## Feature flags

None.

## Conformance tests

- [Hand calculations and refusals](tests/enclosure.rs) cover water, copper sulfate pentahydrate, missing weights,
  labels and count limits. Two negative controls use midpoints and an exact unit molar mass constant.
- [Seeded properties](tests/property.rs) cover round trips, monotonicity and inserted charge signs.
- [Receipt comparisons](../fchem-admit/tests/independent_checks.rs) check both units, separate table hashes
  and the unsupported-isotope case at the consumer boundary.

## No-claim boundaries

Agreement applies only to exact endpoints under the shared published definitions and coverage convention.
It does not establish outward floating-point rounding, the composition of a lot, an experimental result or
admission authority. Only the verifier can issue a receipt.
