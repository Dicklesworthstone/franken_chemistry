# fchem-elements

## Purpose and layer

L0 (crate 1, Alembic, WP-01; BD-031, BD-032). Element identities, checked exact arithmetic, the pinned CIAAW
atomic-weight pack, interval molar mass over exact counts, and the §30.1 canonical encoding with `Id<K>`, on which
every FrankenChemistry identity is built (OPEN-SUB-07: the codec lives here). First consumer: the `J0-network`
stoichiometry stage. Small foundation primitives stay here until a shared extraction is justified (§44.4).

Journey step served: J0-network stoichiometry stage (J-B-01, `stoichiometry`).

## Public types and semantics

- `Element`: a case-sensitive conventional symbol or atomic number 1–118. Identity only.
- `Rational`, `RationalInterval`: reduced exact rationals and closed intervals with checked `i128` arithmetic.
  `Rational::from_f64_exact` gives the exact dyadic value of a finite `f64`. A rational encoding does not make an
  empirical input exact.
- `table::AtomicWeightTable`: the pinned pack `data/ciaaw-2024.tsv` (CIAAW Standard Atomic Weights 2024, Isotopic
  Compositions 2024, CODATA 2022 `M_u`), compiled in and digest-checked (`PACK_BLAKE3_HEX`). Published intervals stay
  intervals; `v(u)` becomes `[v − u, v + u]`; no conventional value is substituted. Each weighted element carries a
  provenance row; isotope labels are the mass numbers CIAAW lists. The metadata records edition, applicability
  predicate (normal terrestrial materials), source tier, transcriber and checker; the licence tier is recorded as
  unassigned (§33, BD-052, OPEN-DATA-13).
- `molar_mass`: `relative_molecular_mass` is `Σ count_i × [lo_i, hi_i]`, exact (rational) and with fs-ivl
  outward-rounded `f64` arithmetic; the `f64` enclosure contains the exact one. `molar_mass` multiplies by the pack's
  `M_u` interval (`value ± 5u`; since the 2019 SI `M_u` is not exactly 1 g/mol) and states the result in g/mol or
  kg/mol; `convert` changes units through one exact rational scaling and one outward-rounded fs-ivl operation.
- `codec`: `Canonical` (kind, version, fields), `Encoder`/`Decoder`, `Field` for primitives, `encode`/`decode`,
  `domain_tag`. Domain tag `org.franken-chemistry.<kind>.v<n>`; every field framed by a `u64` LE byte count; maps in
  `BTreeMap` order; rationals reduced; source literals (`SourceF64`) as exact `f64` bits; no locale, float formatting
  or implicit unit. Std-only, in-house.
- `codec::Id<K>`: `Id<K: IdKind>(ContentHash, PhantomData)`, the BLAKE3 domain hash of a value's framed fields
  with its domain tag as key-derivation context. `Id::of`, `display()` (`fchem:<kind>:<hex64>`), `pack_safe()`
  (`fchem.<kind>.<hex64>`), `short()` (display only), `from_display`, `from_pack_safe`, `from_full_bytes([u8; 32])`.
  There is no `From<[u8; 8]>` and no constructor from fewer than 32 bytes.

None of these values mints a colour, an observation, a validation or an operation grant. A molar-mass enclosure
becomes `Verified{lo, hi}` only through `fchem-admit` (BD-050), and then only under the table's applicability
predicate; it never establishes a batch's purity, identity or isotopic composition (§13.1; G-ID-92). Reference data
never enters the measured corpus (NL-01, NL-05).

## Invariants

- Every element is one of 118 symbols; symbol and atomic number round-trip.
- Rationals are reduced with positive denominators; interval endpoints are ordered; arithmetic never rounds.
- The pack loads only whole: every element is weighted or absent, every weighted element has one provenance row
  naming a known source, values parse exactly, and the digest equals the pin.
- Molar mass: the exact enclosure contains `Σ count_i × w_i` for every choice of `w_i` in its element's interval; the
  `f64` enclosure contains the exact one. Counts above 2^53 refuse rather than round.
- Codec: decode accepts only bytes the encoder could produce, so decode then encode is the identity; map insertion
  order never changes bytes; any field, kind or version change changes bytes and id.
- Lineage keeps all 32 id bytes (INV-ID-09); truncated forms parse nowhere.

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-ID-UNKNOWN-ELEMENT` | unknown symbol or atomic number; an element with no standard atomic weight in the pack; an isotope label the pack does not list; a pack refused whole (missing provenance row, malformed or duplicate row, digest mismatch, `M_u` outside [0.999, 1.001] g/mol) | use a listed element or isotope; restore or re-pin the pack |
| `FCHEM-NUM-OVERFLOW` | checked arithmetic exceeds `i128`; a count above 2^53; a value with no exact `f64` | reduce or split the input; never round |
| `FCHEM-NUM-NONFINITE` | a non-finite `f64` literal | record a finite literal |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | malformed exact encoding: zero denominator, malformed canonical bytes, malformed id text, truncated id; an empty or negative count vector | supply the encoder's bytes or a full id; supply non-negative counts |

Every refusal carries a repair; input is never repaired. The plan's catalogue has no code for a malformed pinned
pack or for malformed canonical bytes; the codes above are this crate's choices until it does.

## Determinism class

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

Rows follow §45.5 (CG5-01). Portability is the ISA set the tests were shown on; the typed `DeterminismClass` is
BD-604's, so these rows are text.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `Element::parse`, `from_atomic_number`, `symbol`, `Display` | ExactValue | none | cross-isa | none | shown: rch worker ISA (see run log) |
| `Rational`, `RationalInterval` arithmetic and parsing; `Rational::from_f64_exact` | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `AtomicWeightTable::pinned`, `parse`, `parse_with_digest`, `standard_atomic_weight`, `isotope`, `isotopes`, metadata accessors, `digest` | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `relative_molecular_mass`, `molar_mass`, `molar_mass_with`, `convert`, `MassEnclosure::from_exact` | CertifiedEnclosure (never ExactValue, §45.5 rule 3) | VerifiedInterval | cross-isa | none | shown: rch worker ISA |
| `outward`, `f64_at_or_below`, `f64_at_or_above` | CertifiedEnclosure | VerifiedInterval | cross-isa | none | shown: rch worker ISA |
| `codec::encode`, `encode_fields`, `decode`, `domain_tag`, `Encoder`, `Decoder`, `Field` impls | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `Id::of`, `display`, `pack_safe`, `short`, `from_display`, `from_pack_safe`, `from_full_bytes` | ExactValue | none | cross-isa | none | shown: rch worker ISA |

## Cancellation behavior

Synchronous kernels; no runtime, I/O or detached work. The pack is parsed once per process (`OnceLock`).

## Unsafe boundary

First-party source forbids unsafe code. Trusted boundary: the standard library and the pinned FrankenSim crates
`fs-blake3` and `fs-ivl` (with its closure `fs-evidence`, `fs-obs`, `fs-qty`, `fs-math`); no FFI.

## Feature flags

None. Exactness, digest and refusal checks cannot be disabled.

## Conformance tests

Each row names its gate, planted defect and the planted and honest tests (`file::function` under `tests/`, or a
source file holding a `compile_fail` doctest). `tests/contract_readback.rs` fails if a row is missing or names a test
that does not exist (§48.2).

| Gate | Planted defect | Planted tests | Honest tests |
|---|---|---|---|
| G-VV-CG3-04 | g/mol vs kg/mol unit-conversion mislabel on the atomic-weight data path (PD-29's kcal/kJ arm is fchem-packs', BD-052) | `cg3_04::cg3_04_planted_gram_kilogram_mislabel_is_detected`, `table::planted_pack_defects_refuse_the_whole_pack` | `cg3_04::cg3_04_honest_si_and_gram_inputs_agree_through_runtime_paths` |
| CGX-04 | PD-47: an 8-byte prefix key on `Id<K>` | `src/codec/id.rs` (compile_fail doctest: no From<[u8; 8]>), `codec::full_32_byte_ids_round_trip_and_cgx_04_short_prefix_cannot_be_a_key` | `codec::full_32_byte_ids_round_trip_and_cgx_04_short_prefix_cannot_be_a_key`, `codec::id_forms_match_their_patterns_and_refuse_truncation` |

The midpoint plant (a point molar mass in place of the interval) has no gate or PD id, so it has no row; it is
`molar_mass::planted_midpoint_molar_mass_is_caught_by_the_enclosure_property`.

## No-claim boundaries

Isotope-specific masses, the nuclide-mass table and `FCHEM-ID-ISOTOPE-CONVENTION` are BD-551's. Minting `Verified` is
BD-050's. Licence tiers and the corpus seal are BD-052's. The §45.5 property types are BD-604's. The wire-carried
concrete id kinds (specimen, exposure, checkpoint, protocol, run, seal, SlotClaimRef) are their owner beads'; this
crate provides only the generic `Id<K>` machinery.
