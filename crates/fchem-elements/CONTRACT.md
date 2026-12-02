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

`codec` supplies the §30.1 foundation for owner-defined records: `Canonical`, a bounded `Encoder`, a lossless
decoded `Value`, and typed `Id<K>` backed by the pinned upstream `fs-blake3`. An identity names encoded content;
it does not establish chemical equivalence, provenance, source availability or physical specimen identity.

`mass_table::MassTable::parse` reads one bounded versioned neutral-atom molar-mass table in g/mol, retaining supplied rational intervals. It rejects ambiguous rows, unknown symbols, nonpositive masses and incompatible kinds. The full domain-separated BLAKE3 fingerprint binds the exact input bytes. Source and version are caller declarations.

## Invariants

Every element value refers to one of the 118 symbols. Symbol and atomic number round-trip bijectively.
Rational denominators are nonzero and normalized positive; numerator and denominator are coprime.
Closed interval endpoints are ordered. Arithmetic refuses overflow and invalid domains, never rounds.

Canonical fields have a one-byte type tag followed by a `u64` little-endian payload byte length. A record begins
with a framed schema name; its remaining fields follow that schema's order. Sequences retain order and map keys
use strictly increasing `BTreeMap<String, _>` order. Designed rationals use reduced signed `i128` numerators and
positive `u128` denominator magnitudes (currently bounded by `i128::MAX`). Source literals use finite exact
IEEE-754 bits, preserving negative zero. There is no inferred unit or normalization of text.

An encoding is at most 1 MiB, 64 nested containers and 65,536 total values. Decode refuses malformed lengths,
unknown type tags, trailing data, duplicate/unsorted map keys, unreduced rationals and non-finite floats. A
`Canonical` implementation must emit one value; its owner is responsible for including every semantic field,
units and unknown states under an explicit schema. Encoding failures do not partially append a compound value.

`Id<K>::of` hashes the canonical encoding in domain `org.franken-chemistry.<kind>.v<n>` through upstream
`hash_domain`. All 32 bytes participate in equality, ordering, hashing and nested record encodings. Display and
pack-safe forms are `fchem:<kind>:<hex64>` and `fchem.<kind>.<hex64>`. Parsing requires the matching kind, exact
separators and lowercase full-width digest; abbreviated IDs never become keys. `parse` and `from_bytes` read
references, not certificates of record existence; `matches` recomputes the digest on retrieved content. The
schema version is bound into the hash domain and nested ID encoding, not an additional display segment.

## Error model

`FCHEM-ID-UNKNOWN-ELEMENT` names an unsupported identity and the correction required. Numeric overflow refuses
`FCHEM-NUM-OVERFLOW`; malformed exact encodings, zero denominators or invalid composition data refuse
`FCHEM-ID-COMPOSITION-UNCLOSED`. Every refusal carries a repair; input is never repaired.
Malformed/oversized canonical values and identity spellings also use `FCHEM-ID-COMPOSITION-UNCLOSED` with a
specific encoding reason and repair. Non-finite source literals refuse `FCHEM-NUM-NONFINITE`.
`FCHEM-ID-UNKNOWN-COMPOSITION` is available to ingredient consumers that require resolved composition.

## Determinism class

| Operation | Class | Scope |
|---|---|---|
| Symbol/atomic-number lookup, ordering and rendering | C0 | Exact; cross-ISA |
| Rational and rational-interval operations | C0 | Exact checked integers; cross-ISA |
| Canonical encode/decode, source-bit preservation | C0 | Bounded typed bytes; cross-ISA |
| Typed content IDs and full-width forms | C0 | Pinned upstream BLAKE3; cross-ISA |

## Cancellation behavior

Synchronous kernels only, with no runtime, I/O or detached work. Symbol lookup scans a fixed 118-entry table.

## Unsafe boundary

First-party source forbids unsafe code. The standard library is the underlying trusted boundary; no FFI.

## Feature flags

None. Exactness and refusal checks cannot be disabled.

## Conformance tests

The conventional symbol sequence is indexed by atomic number; tests check all 118 round-trips, uniqueness,
case sensitivity and invalid symbols/numbers. No empirical data or numerical property fixtures are synthesized.

`tests/codec.rs` checks independent byte-framing vectors, reduced rational encodings, exact finite floating bits,
map ordering, schema/kind/version separation, full-width IDs, preimage verification, truncation and hostile
lengths, transactionality and byte/depth/field bounds. A deterministic 1,000-case nested-record generator checks
decode/re-encode identity and field-sensitive hashes. Compile-fail doctests reject short hashes and cross-kind
assignments. These are implementation tests for parts of BD-032.04/.05, not qualified substrate or journey gates.

## No-claim boundaries

Sourced atomic-weight intervals, isotope mass tables, source/licence receipts and molar-mass admission remain absent.
The symbol table must never be represented as a measured atomic-weight pack or as evidence about a physical sample.
