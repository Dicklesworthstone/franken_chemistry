# fchem-elements

## Purpose and layer

L0: provide conventional element identities and checked exact arithmetic for the SR0 formula and stoichiometry
stage of `J0-network`. This is the identity portion of BD-031/BD-032, not the planned atomic-weight pack.
Small foundation primitives stay in this crate until a shared foundation extraction is justified (§44.4).

## Public types and semantics

`Element` accepts case-sensitive conventional symbols or atomic numbers 1 through 118 and exposes the corresponding
identity. `Rational` and `RationalInterval` encode exact arithmetic with checked integer operations; a rational
encoding does not establish that an empirical input is exact. `Refusal` carries a canonical code and repair.
These values mint no colour, physical observation, empirical validation or operation grant.

## Invariants

Every element value refers to one of the 118 symbols. Symbol and atomic number round-trip bijectively.
Rational denominators are nonzero and normalized positive; numerator and denominator are coprime.
Closed interval endpoints are ordered. Arithmetic refuses overflow and invalid domains, never rounds.

## Error model

`FCHEM-ID-UNKNOWN-ELEMENT` names an unsupported identity and the correction required. Numeric overflow refuses
`FCHEM-NUM-OVERFLOW`; malformed exact encodings, zero denominators or invalid composition data refuse
`FCHEM-ID-COMPOSITION-UNCLOSED`. Every refusal carries a repair; input is never repaired.

## Determinism class

| Operation | Class | Scope |
|---|---|---|
| Symbol/atomic-number lookup, ordering and rendering | C0 | Exact; cross-ISA |
| Rational and rational-interval operations | C0 | Exact checked integers; cross-ISA |

## Cancellation behavior

Synchronous kernels only, with no runtime, I/O or detached work. Symbol lookup scans a fixed 118-entry table.

## Unsafe boundary

First-party source forbids unsafe code. The standard library is the underlying trusted boundary; no FFI.

## Feature flags

None. Exactness and refusal checks cannot be disabled.

## Conformance tests

The conventional symbol sequence is indexed by atomic number; tests check all 118 round-trips, uniqueness,
case sensitivity and invalid symbols/numbers. No empirical data or numerical property fixtures are synthesized.

## No-claim boundaries

Sourced atomic-weight intervals, isotope mass tables, source/licence receipts and molar-mass admission remain absent.
The symbol table must never be represented as a measured atomic-weight pack or as evidence about a physical sample.
