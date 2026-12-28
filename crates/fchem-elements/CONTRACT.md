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
- `enclosure::{rational_enclosure, interval_enclosure}`: infallible outward binary64 inputs for conditional
  model kernels over the entire supported `i128` rational range. Both integer casts are enclosed before fs-ivl
  division; an interval keeps its endpoint support and exact zero remains zero. Unlike the tighter
  `molar_mass::outward` adapter, this path does not require converting each binary64 endpoint back to an `i128`
  rational. Numerical enclosure supplies no empirical authority to the receiving model.
- `enclosure::phase_tpd::{Composition, FloryHuggins}`: exact volume fractions that sum to one, and an outward
  enclosure of the Flory-Huggins tangent-plane distance at one trial composition, over every declared segment count
  and interaction. An upper bound below zero proves the feed unstable in that model, whoever proposed the trial. It
  contains no search, and a feed fraction of zero is refused. The model may be wrong for a real mixture.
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
  or implicit unit. Std-only, in-house. Fixed-version implementations are unchanged. A historical-schema owner may
  override `Canonical::schema_version` and `decode_version`; `domain_tag_for(value)`, encoding and `Id::of` use that
  value's original version, while `domain_tag::<T>()` retains its static-version meaning. Decoding rejects a wrong
  kind, noncanonical version spelling, unsupported version, trailing bytes or a value that would re-encode under a
  different version; it never silently upgrades historical records (`tests/codec_versions.rs`).
- `codec::Id<K>`: `Id<K: IdKind>(ContentHash, PhantomData)`, the BLAKE3 domain hash of a value's framed fields
  with its domain tag as key-derivation context. `Id::of`, `display()` (`fchem:<kind>:<hex64>`), `pack_safe()`
  (`fchem.<kind>.<hex64>`), `short()` (display only), `from_display`, `from_pack_safe`, `from_full_bytes([u8; 32])`.
  There is no `From<[u8; 8]>` and no constructor from fewer than 32 bytes.
- `codec::properties` (BD-604.01; §45.5; ADR-107; OPEN-SUB-07 default owner): the five property types
  `NumericalSemantics` (`ExactValue` | `CertifiedEnclosure` | `BoundedApproximation` | `EmpiricalEstimate`),
  `BoundProvenance` (`Proof` | `ExhaustiveDomain` | `VerifiedInterval` | `DifferentialHighPrecision` |
  `EmpiricalBenchmark`), `ReplayScope` (`none` < `one-host` < `same-isa` < `cross-isa`, the only ordered one),
  `StochasticEstimand` (`None` | `Declared{estimand, convergence, uncertainty}`) and `Portability` (ISA and host-class
  sets); each composes by its own rule (weakest input, with an enclosure kept only through fs-ivl or exact arithmetic;
  weakest step; weakest owner; declared per operation; intersection). `OperationProperties` is one row: `new` refuses a
  bounded semantics without provenance and `ExactValue` with `VerifiedInterval` (PD-483); `from_cells` reads a
  `## Determinism class` row by leading tokens; `compose`, `to_json`, and one canonical encoding (kind
  `operation-properties`, version 1). `DeterminismClass` keeps the §45.1 names at the adapter boundary and maps each to
  a replay scope only; `Statistical` needs a declared estimand and its seeds' scope.
- `codec::bound` (BD-604.02; §45.5 rules 1-5): `BoundClaim` (operation, semantics, provenance chain over declared
  `DomainId`s) and `require_sound_bound`, which refuses `FCHEM-CLM-BOUND-UNPROVEN` unless every step's provenance is
  `Proof`, `ExhaustiveDomain` or `VerifiedInterval` over the claim's declared domain; replay scope never enters it
  (rule 1). `compare_replay_scopes` refuses mixed scopes (rule 4) until §45.6 lands.
- `table` pack metadata (BD-551.01; INV-ID-92): `AtomicWeightTable::predicate()` is the pack's
  `ApplicabilityPredicate` (an enumerated `Applicability::NormalTerrestrial`, the CIAAW definition of normal material
  quoted verbatim from `https://www.ciaaw.org/normal-materials.htm`, and its source row and locator), carried as four
  meta keys hashed with the pack; `stamp()` is the `TableStamp` (edition and BLAKE3 content hash) and `metadata()` the
  `PackMetadata` (stamp plus predicate). A pack without its version, any predicate key, a known predicate kind and
  source, or a 64-hex pin refuses to load.
- `nuclide::NuclideMassTable` (BD-551.02; OPEN-DATA-13): the pinned `data/nuclide-masses-ame2020.tsv` (AME2020
  `mass_1.mas20` atomic masses, compiled in, digest-checked by `NUCLIDE_PACK_BLAKE3_HEX`). Rows: the stable nuclides of
  H, C, N and O only, each with one provenance row (the AME2020 file) and one check row (CIAAW's republished CSV), which
  must equal the value exactly. A value with standard uncertainty `u` is the interval `[v − k·u, v + k·u]` with
  `k = 6`, the factor CIAAW applies to AME uncertainties (quoted in the pack). `mass(element, A)` refuses
  `FCHEM-ID-UNKNOWN-ELEMENT` for a nuclide without a row.
- `isotope` (BD-551.02, BD-551.03): `AtomKey` and `LabelledCounts` (element counts keyed by an optional isotope
  label), `IsotopicDeclaration` (`Undeclared` | `NormalTerrestrial` | `Modified{elements}`), `check_predicate` (the
  basis a request may take, or `FCHEM-ID-ISOTOPE-CONVENTION`), and `molar_mass_claim` / `ordinary_molar_mass_claim`,
  which return a `MolarMassClaim`: the `MassEnclosure`, the unit, the pack's `PackMetadata`, the `MassBasis`
  (`StandardAtomicWeights`, or `IsotopeSpecific` with the nuclide table's stamp and the labelled atom counts) and the
  declaration. An unlabelled formula's claim takes exactly `molar_mass::molar_mass`'s enclosure; a labelled atom takes
  its nuclide's interval and every unlabelled atom its standard interval, on the same fs-ivl and `M_u` path, so the
  ordinary and the labelled formula carry distinct claims. `MassEnclosure` compares by value (exact interval and `f64`
  bits).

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
- INV-ID-92 (BD-551.01): every `MolarMassClaim` carries the pack's version, content hash and applicability predicate;
  an isotope-specific one also carries the nuclide table's version and hash and its labelled atoms.
- The predicate (BD-551.03): a material declared isotopically modified gets a claim only when every atom of each
  modified element is labelled; declared normal, it gets no claim for a labelled formula; undeclared, an unlabelled
  formula is priced under the predicate. A label is never dropped and a standard weight never stands in for a nuclide.
- The nuclide table loads only whole: every value has a provenance row and an equal check row from a second
  publication, under the pin.

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-ID-UNKNOWN-ELEMENT` | unknown symbol or atomic number; an element with no standard atomic weight in the pack; an isotope label the pack does not list; a pack refused whole (missing provenance row, malformed or duplicate row, digest mismatch, `M_u` outside [0.999, 1.001] g/mol) | use a listed element or isotope; restore or re-pin the pack |
| `FCHEM-NUM-OVERFLOW` | checked arithmetic exceeds `i128`; a count above 2^53; a value with no exact `f64` | reduce or split the input; never round |
| `FCHEM-NUM-NONFINITE` | a non-finite `f64` literal | record a finite literal |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | malformed exact encoding: zero denominator, malformed canonical bytes, malformed id text, truncated id; an empty or negative count vector | supply the encoder's bytes or a full id; supply non-negative counts |
| `FCHEM-CLM-BOUND-UNPROVEN` | `codec::bound::require_sound_bound`: a `Verified` claim whose weakest provenance step is `DifferentialHighPrecision` or `EmpiricalBenchmark`, whose step covers another domain or none, whose bounded semantics has no step, or whose semantics is `EmpiricalEstimate` (§45.5 rule 5; §29.6 lists fchem-vv and fchem-admit as raisers, which call this rule) | prove the bound (`Proof`, `ExhaustiveDomain` or `VerifiedInterval` over the declared domain) or claim no more than `Estimated` |
| `FCHEM-ID-ISOTOPE-CONVENTION` | `isotope::check_predicate` and `molar_mass_claim` (BD-551.03; §13.1; §29.6 lists `fchem-elements` with `fchem-admit`): a material declared isotopically modified with an unlabelled atom of a modified element, or naming no modified element (no isotope data); a material declared normal terrestrial over an isotope-labelled formula | label every atom of each modified element with its nuclide, or declare the material normal if it is; never drop a label |
| `FCHEM-ID-UNKNOWN-ELEMENT` (nuclide table) | `NuclideMassTable::mass` and `molar_mass_claim`: an isotope label without a row in the pinned nuclide-mass table (BD-551.02; OPEN-DATA-13 extended); the nuclide table refused whole (missing provenance or check row, a check row differing from its value, a unit other than micro-u, digest mismatch) | use a rowed nuclide, or extend the table from AME2020 with provenance and check rows and re-pin |

`RefusalCode::Raised` holds the code of another crate. This crate never raises it: a refusal that crosses crates keeps
its code with it.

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
| `enclosure::rational_enclosure`, `enclosure::interval_enclosure` | CertifiedEnclosure | VerifiedInterval | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) |
| `enclosure::phase_tpd::FloryHuggins::tangent_plane_distance` | CertifiedEnclosure of the declared model's value (its colour stays Estimated) | VerifiedInterval | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) |
| `codec::encode`, `encode_fields`, `decode`, `domain_tag`, `domain_tag_for`, `Encoder`, `Decoder`, `Field` impls | ExactValue | none | cross-isa | none | shown: rch worker ISA; historical-schema extension requires its own test record |
| `Id::of`, `display`, `pack_safe`, `short`, `from_display`, `from_pack_safe`, `from_full_bytes` | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `codec::properties::OperationProperties::new`, `from_cells`, `compose`, `to_json`, the property types' `token`, `parse_token`, `weakest`, `intersect`, `DeterminismClass::declare`, `ArithmeticPath::compose`, `portability_from_cell`, their `Field` and `Canonical` encodings | ExactValue | n/a (exact) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) |
| `codec::bound::require_sound_bound`, `check_declaration`, `compare_replay_scopes`, `BoundClaim::from_declaration`, `DomainId` | ExactValue | n/a (exact) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) |
| `AtomicWeightTable::predicate`, `stamp`, `metadata`, `Applicability::as_str`, `Applicability::parse`, `TableStamp::display` (BD-551.01 pack metadata and hash accessors) | ExactValue | Proof | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) |
| `NuclideMassTable::pinned`, `parse`, `parse_with_digest`, `mass`, `masses`, `meta`, `source`, `edition`, `coverage_k`, `digest`, `stamp`, `nuclide::display` (BD-551.02) | ExactValue | Proof | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) |
| `isotope::check_predicate`, `IsotopicDeclaration::modified`, `IsotopicDeclaration::label`, `MolarMassClaim::conditions`, `MolarMassClaim::is_isotope_specific` (BD-551.03 predicate check) | ExactValue | Proof | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) |
| `isotope::molar_mass_claim`, `isotope::ordinary_molar_mass_claim` (BD-551.01-.03: fs-ivl outward rounding over standard and nuclide intervals) | CertifiedEnclosure (never ExactValue, §45.5 rule 3) | VerifiedInterval | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) |

BD-604 reads this table: `OperationProperties::from_cells` types each row, `cargo xtask check-contracts` refuses a
crate-level class, a missing property column, an unknown value and PD-483 (BD-604.03), and
`tests/e2e_j0_network_properties.rs` logs each row as a five-property object (BD-604.07). Replay is
`tests/replay_scope.rs` (one host per run; BD-604.05) and soundness `tests/enclosure_soundness.rs` (BD-604.04), run
separately; neither pass is read as the other's.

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
| G-VV-103 | an enclosure rounded to nearest without the outward step; an operation whose bytes depend on its thread; PD-483 (an fs-ivl operation declared `ExactValue`); an `EmpiricalBenchmark` enclosure claimed `Verified` | `enclosure_soundness::the_checker_catches_a_rounded_but_not_outward_enclosure`, `replay_scope::a_thread_dependent_operation_is_caught`, `bound_rule::rule_3_pd_483_an_interval_operation_declared_exact_value_is_refused`, `bound_rule::rule_5_refuses_every_unsound_provenance_and_passes_verified_interval_over_its_domain` | `enclosure_soundness::fs_ivl_operations_enclose_the_double_double_reference_in_every_domain_class`, `enclosure_soundness::element_operations_enclose_the_double_double_reference_in_every_domain_class`, `replay_scope::every_operation_repeats_its_bytes_across_runs_and_thread_counts_on_this_host` |
| G-ID-92 | an enriched lot without isotope data given a standard molar mass; ordinary and `[2]H` 1,4-butanediol sharing one mass claim; an unrowed isotope priced from a standard weight (the K-VER no-batch-value arm and the three gate checks are fchem-admit's `tests/g_id_92.rs`; the `fchem.passport.v1` arm is BD-100's, M1) | `predicate::the_predicate_admits_normal_material_refuses_modified_material_without_isotope_data`, `isotope::an_isotope_without_a_row_refuses_unknown_element` | `isotope::ordinary_and_deuterated_formulas_give_distinct_claims_each_enclosing_its_point_value`, `predicate::the_ordinary_material_interval_encloses_every_point_value_under_the_table` |

The midpoint plant (a point molar mass in place of the interval) has no gate or PD id, so it has no row; it is
`molar_mass::planted_midpoint_molar_mass_is_caught_by_the_enclosure_property`.

## No-claim boundaries

The nuclide-mass table covers the stable nuclides of H, C, N and O only (BD-551.02); any other label refuses until
the table is extended from AME2020 with provenance and check rows. Minting `Verified` is
BD-050's. Licence tiers and the corpus seal are BD-052's. The §45.5 property types are BD-604's. The wire-carried
concrete id kinds (specimen, exposure, checkpoint, protocol, run, seal, SlotClaimRef) are their owner beads'; this
crate provides only the generic `Id<K>` machinery.

BD-604's soundness test is a differential check against a double-double reference over sampled inputs, not a proof:
it leaves fs-ivl's `VerifiedInterval` provenance resting on fs-ivl's own argument and never makes it
`ExhaustiveDomain`. Its replay test shows one host per run; no row here becomes `cross-isa` (OPEN-SUB-102). fs-ivl's
elementary functions (`exp`, `ln`, ...) rest on fs-math's empirical ULP budgets, `EmpiricalBenchmark` by rule 5; this
crate calls none of them. `require_sound_bound` is the rule; BD-050's mint and fchem-vv's G-VV-103 arms are its callers.

BD-551 (isotope-conditional molar mass): a `MolarMassClaim` states only that, under the pinned table (version and
hash), its normal-material predicate and, for labelled atoms, the pinned nuclide table, the interval arithmetic encloses
the formula-derived molar mass. It never establishes a lot's purity, identity or isotopic composition; a declaration is
the requester's statement, never checked against a measurement (measured isotope constraints are K-OBS's, deny-all at
M0). The nuclide table rows nine nuclides; every other isotope refuses until a sourced row is added (OPEN-DATA-13). The
licence tier of both tables stays unassigned (BD-052).
