<!--
  fchem-registry crate contract (BD-042.03; plan §13, §30, §44.2 row 7, §44.5, §45.5, §56.0 rule 2).
  Headings follow docs/templates/CONTRACT.md (FrankenSim CONTRACT_SECTIONS, xtask/src/main.rs:212-223 at dca8bbb8).
-->

# fchem-registry

## Purpose and layer

L1, M0, crate 7 of §44.2 (Alembic group, WP-02; FD columns 01 and 03): Content-addressed records, StructureRef and
MaterialStateId mapping (separate from specimen and durability per ADR-006).

Journey step served: `J-B-01 / J0-network identity stage` (first receipt, §44.2 row 7); also
`J-A-01 / J0-touch identity stage`. Crate created 2026-11-30; G-SUB-06 asks BD-065 to list it in
`crates_exercised` within 14 days.

Module families: [equivalence, equivalence_mapping, estimand, formulation_concept, material, record, refusal, registry, state, structure, transport].

The `fchem-*` edges of §44.2 row 7 are `fchem-molgraph`, `fchem-polymer` and `fchem-formulation`, all three declared:
polymer owns `PolymerSpecId` and `NetworkModelId`, formulation `IngredientRef`. The §30.1 codec and `Id<K>` come from
`fchem-elements` (L0; OPEN-SUB-07). fs-matdb (FD-03) is consumed at the pinned FrankenSim rev `dca8bbb8`.

## Public types and semantics

- `estimand` (BD-454.01–.05; §8.1; ADR-073, G-ID-70): `Estimand { quantity: fs_qty::QuantityKind, scale:
  PopulationScale, history: InterventionSpec, operator: MeasurementOperatorRef, condition: TargetCondition }` and
  `ProtocolTransfer { from: EstimandOrImpl, to: EstimandOrImpl, mapping: TransferModelRef, uncertainty:
  UncertaintySourceId, domain: ValidityDomain, version: u32 }`. `operator` is held strictly by reference
  (`fchem-specimen` owns `MeasurementModel` at BD-453). `estimand_digest` exports the canonical 32-byte `EstimandId`
  for `KeyEntry::key_id` (`EstimandKeyId`) and L4 `ProtocolCard`s (verified on cards at BD-142). `comparable(a, b,
  transfers)` returns `Same`, `TransferRequired(transfer)` or `Incomparable(reason)` before any pooling, scoring or
  anchoring: uncalibrated axes are always `Incomparable`, differing operators never return `Same`, cross-method joins
  without a transfer refuse `FCHEM-ID-POOLED-METHOD`, and convention changes without a transfer refuse
  `FCHEM-ID-ESTIMAND-MISMATCH` (PD-176). `select_card` / `compare_selected_cards` enforce `FCHEM-ID-SOURCE-AMBIGUOUS`
  when multiple eligible cards match without a registered `CardSelector`; `check_joint_support` enforces
  `FCHEM-ID-JOINT-SUPPORT` so disjoint marginal axis supports are never pooled.
- `equivalence` (BD-552.01): `NormalizationId` plus a positive version, the five `EquivalencePurpose` variants,
  immutable `EquivalenceClass` (`equiv`) and separate `NormalizationReceipt` records. Class identity hashes only
  normalization, version, purpose and normalized form. `NormalizationReceipt::from_smiles` recomputes the existing
  full `MoleculeId` and retains the exact input spelling; different spellings have distinct receipts and one class.
  A canonical receipt is recomputed on decoding. External retrieval/substitution/property-transfer declarations
  retain their actual `IngredientRef` and preimage; they implement no new normalization or scientific model.
- `transport` (BD-552.06): `GraphInvariantProof::verify` establishes only element-composition or formal-charge
  preservation between checked canonical-graph receipts of closed molecules; open attachment sites refuse.
  The private proof binds class, source, target and invariant.
  `check_transport` returns a `TransportReport` on both success and refusal, retaining the query, purpose and applied
  rule. All empirical-property requests and physical-evidence merges refuse at M0, including requests carrying a
  `PropertyTransfer` purpose. No value or admission authority is returned.
- `equivalence_mapping` (BD-552.02): immutable `EquivalenceMapping` records retain full old/new class preimages,
  author, reviewer and rationale. `MappingVariant::{OneToOne, Split, Merge, Unresolved}` checks cardinality,
  distinct sorted IDs, one normalization per side, a changed normalizer/version and an unchanged purpose.
  Attribution is recorded text, not an authenticated signature or evidence of independent review. A split has no
  authority-transfer operation. Unresolved mappings retain nonempty candidate sets without choosing a successor.
- `formulation_concept` (BD-552.03): `FormulationConceptId` hashes the founding `FormulationId` alone;
  each `FormulationReencoding` separately hashes its concept, prior recipe, successor and mapping. `FormulationLineage`
  retains canonical records and full submitted recipe specifications, including batch metadata omitted from recipe
  identity. `append` accepts a registered OneToOne CanonicalGraphIdentity mapping and checks every changed direct
  molecule reference against its direction, preserving all amounts, bases, steps, receipts and slot metadata.
  Failed appends are atomic. Historical recipes may branch; an already reached successor, including convergence
  or reversion, refuses. `heads` returns every current branch. Nested, polymer and grade replacement adapters remain
  outside this M0 slice. Lineage membership supplies no property, evidence or equivalence authority.
- `record::RecordStore`: an in-memory content-addressed store. `insert` keeps a value's complete §30.1 encoding under
  `Id::of(value)`, the full 32-byte BLAKE3 domain hash (domain tag `org.franken-chemistry.<kind>.v<n>`, `u64` LE
  framing, `BTreeMap` key order, exact rationals, `f64` bits; the codec is `fchem-elements'`). `get`, `encoding`,
  `contains` and `lookup_text` (display `fchem:<kind>:<hex64>` or pack-safe `fchem.<kind>.<hex64>` only) are its cache
  lookups; `seal` is one BLAKE3 (`org.franken-chemistry.registry-seal.v1`) over every kind, full id and encoding
  digest in key order. `record_upstream_key` records a reused upstream key under its source spelling and its compiled
  name, and `resolve_upstream_key` finds the one record from either (§30.7 rule 6). `record::join_on_id` is the inner
  join of two keyed lists on the full id. `UpstreamKey` (kind `upstream-key`) is the two-spelling record.
- `structure::StructureRef`: `(StructureKind, ContentHash)` over the five kinds `Molecule`, `RepeatUnit`, `Network`,
  `Formulation`, `ProcessRoute` (§30.2), one constructor per kind from its source identity, kind and hash both in
  equality and in the record id (kind `structure`). `MoleculeId` is `fchem-molgraph`'s; `RepeatUnit` takes the
  repeat-unit graph's `MoleculeId` (its graph with `*` attachment sites; BD-043.02 step 2 default); `FormulationId`,
  `ProcessRouteId` (`fchem-formulation`, BD-041.05) and `NetworkModelId` (`fchem-polymer`, BD-038.04) are the owners'
  full-width `Id<K>` types, re-exported (kinds `formulation`, `route`, `network`, unchanged from the interim aliases).
- `state::PhaseVocabulary` and `state::PhaseTag`: the closed `chemreg` phase/morphology vocabulary,
  `data/chemreg/phase_vocabulary.toml`, compiled in. `PhaseVocabulary::check` is the record check; `PhaseTag::parse`
  admits only a tag the committed file lists.
- `material::MaterialState` and `material::Chemistry`: the §30.3 mapping. `to_fs_matdb` fills fs-matdb's
  `MaterialStateId` (`chemistry` = `fchem:formulation:<hex64>` or `fchem:molecule:<hex64>`, `phase` = the tag,
  `process` = `fchem:route:<hex64>`, `revision` = 0); `from_fs_matdb` reads one back; `xtask_args` gives FrankenSim
  xtask's `--material-state` arguments; `require_stated_phase` is the guard a state-sensitive law calls. The record
  kind is `material-state`.
- `registry::IngredientRef`: BD-041.03's `IngredientRef` (`fchem-formulation`), re-exported, with its four cases
  (`Molecule`, `Polymer` by `PolymerSpecId`, `PcmSubassembly { core, shell, core_mass_fraction }`, `OpaqueGrade`; codec
  VERSION 2). `ResolveStructure::resolve` gives a `Molecule` its `StructureRef`, refuses an opaque grade
  `FCHEM-ID-UNKNOWN-COMPOSITION`, and refuses `Polymer` and `PcmSubassembly` `FCHEM-ID-MISSING-AXIS`: §30.2 names no
  polymer-spec or capsule structure kind, so nothing is relabelled (fail-closed; OPEN until the plan names the kind).
- `IngredientRef::id` hashes every case into a §30.2 `ingredient` record, opaque grades included (§31.1: an
  `OpaqueGrade` plus `SpecRevisionRef` is a first-class ingredient whose structure may stay hidden). Identity and
  structure resolution are separate: an opaque grade has an identity and no structure.
- `registry::OpaqueGrade { supplier, grade, spec }` and `registry::SpecRevisionRef { doc_hash, revision, tier }`
  (§31.1), built only through constructors that refuse a blank grade, supplier name or revision label
  (`FCHEM-ID-MISSING-AXIS`). `registry::Supplier` is a stated name or `Supplier::NOT_NAMED_BY_SPEC` when the spec
  document names none (recorded, never guessed; §31.1 types it as a `String`). `registry::LicenseTier` is §33.2's
  enum, owned by `fchem-formulation` and re-exported, read only from the four §33.2 display names.
- `record::keys` (BD-055.01; §8.2): `KeyRegistry::tg` holds the six method-keyed Tg keys (`tg_dsc_midpoint`, the
  anchor key; `tg_dsc_onset`; `tg_dma_tan_delta_peak`, `tg_dma_loss_modulus_peak`, `tg_dma_storage_onset`; `tg_tma`),
  each with its §8.2 mandatory axes, and the legacy `glass_transition_temperature` (no axes, never anchors) under both
  spellings (`glass-transition-temperature` compiled). `KeyEntry`, `MethodFamily` (dsc, dma, tma, calorimetry,
  unstated), `AnchorRole`; `KeyRegistry::{build, entries, entry, get, spellings, check_query}`; `KeyQuery` of
  `AxisState::{Stated, Unknown}`, read from and written to validity bounds with unknown context as `<axis>_known
  [0,0]` (`from_validity`, `to_validity`).
- `record::rekey` (BD-055.02): the content-addressed `rekey.v1` record (kind `rekey`, text schema `fchem.rekey.v1`):
  `PackRef` (FrankenSim rev, pack id, compiled content hash), claim id, source and compiled key spellings, target key,
  `method_family`, `AddedAxis` list (`<axis>_known [0,0]`, or `value_qualifier_approximate [1,1]` with a caveat),
  source label, `anchor_eligible`. `Rekey::{new, validate, id, file_name, to_text, parse_text, to_fields}`, its codec,
  and `load_dir` (each file named by its record's address). The five `seed-v1` records live in `data/chemreg/rekey/`
  (BD-055.03).
- `record::chemreg::ChemregSeal` (BD-056.04): the `data/chemreg` seal, `fchem.chemreg-seal.v1` in `data/chemreg/SEAL`.
  BLAKE3 (`org.franken-chemistry.chemreg-seal.v1`) over the store seal of every record its reader admits (`rekey/`
  through `load_dir` and `validate`), the key-registry digest (`key_registry_digest`) and every registry file but
  `SEAL` as (path, BLAKE3) in path order. `scan`, `scan_with`, `seal_text`, `check_seal_file`, `write_seal_file`.
  A hidden entry, a symlink, a non-UTF-8 name or a file in a record directory no reader admits refuses (rejected, no
  §29.6 code); `.DS_Store` and `._*` are skipped.

Nothing here emits a number about a material, so nothing here carries an epistemic colour; model outputs elsewhere
are `Estimated`, and nothing in this crate mints `Verified` or `Validated` (§6.0).

## Invariants

- INV-ID-09: every identity is 32 bytes. The store key is private and built only from an `Id<K>`, which has no
  constructor from fewer bytes; the text lookups and every `from_display` read refuse a truncated digest; no join,
  cache key or seal here takes a prefix (G-ID-05).
- A stored encoding is never overwritten: a different encoding under a held id is a Sev-0 `Collision` and the store
  is unchanged; `get` re-hashes what it decodes.
- One upstream key spelling names one record; a conflicting second binding refuses and changes nothing.
- INV-ID-90: equivalence, ingredient, specimen and interpretation identities are distinct. A normalization version
  or purpose change mints a new class without modifying historical records. Retrieval never changes ingredients,
  drops counterions or hydration, merges observations, or supplies a property-preservation proof.
- Migration records and formulation re-encoding links are append-only. Every historical recipe encoding remains
  retrievable under its original ID, and adding links never changes the concept ID. Retained full prior specs prevent
  substitution of unhashed batch metadata. Neither a migration nor a concept is a claim/evidence lookup alias.
- `StructureRef` kinds never convert into one another (there is no such API; a `compile_fail` doctest in
  `src/structure.rs` shows a route id offered as a formulation id does not compile).
- The phase vocabulary is closed: a tag is admitted only from the committed, record-checked file.
- INV-ID-12: recipe and route are separate inputs to `MaterialState`, so two recipes under one route, or one recipe
  under two routes, give distinct states. INV-ID-11 and INV-ID-08: `MaterialState` takes no specimen, cut, exposure or
  lot, and `IngredientRef` has no lot case (a `compile_fail` doctest in `src/registry.rs`).
- This crate writes revision 0 only; later revisions are `MaterialCard::supersede`'s (§30.3).
- No flagship identifier in `src/` (INV-WEDGE-01); journey identities are data under `data/journeys/`.
- OPEN-ID-01 (BD-055.01): no default heating rate. A query on a key that declares `heating_rate` refuses
  `FCHEM-ID-MISSING-AXIS` naming it when the rate is omitted, `heating_rate_known [0,0]` or not positive; any
  omitted mandatory axis is named the same way, in declared order.
- INV-ID-03: unknown historical context is `<axis>_known [0,0]`, never absent and never zero; it reads as
  `AxisState::Unknown` and writes back unchanged.
- A `rekey.v1` record targets a registered native key name; a method-named target matches its `method_family`; only
  `tg_dsc_midpoint` may be marked `anchor_eligible`, never the legacy key or a method-unstated row.

## Error model

Typed `FCHEM-ID-*` refusals (§29.6 ID row) with ranked repairs, plus two integrity faults §29.6 has no code for.

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-ID-STATE-REQUIRED` | A state-sensitive law meets phase `unstated`; a phase tag outside the closed vocabulary (BD-043.04 defaults) | Record the achieved phase with a listed tag; add a tag by review |
| `FCHEM-ID-UNKNOWN-COMPOSITION` | An opaque grade is resolved to a structure | Supply its composition, or use measured cards only |
| `FCHEM-ID-MISSING-AXIS` | An opaque grade's name, a named supplier or a spec revision label is blank (§31.1); a `Polymer` or `PcmSubassembly` reference is resolved to a structure (no §30.2 kind) | State the value as the datasheet prints it, or record that the spec names no supplier; resolve a capsule's core and shell, or a spec's repeat units, separately |
| `FCHEM-ID-SOURCE-AMBIGUOUS` | One upstream key spelling offered for two key records, a reused key's compiled spelling that is another registered key's name (`KeyRegistry::build`), or multiple eligible cards matching one estimand query with no registered disambiguating `CardSelector` (`select_card`, BD-454.04) | Name the manifest version; record one spelling pair; register an explicit `CardSelector` |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | Malformed canonical bytes, a truncated identity, a non-identifier key spelling (the shared codec's code) | Supply encoder-produced bytes and full 64-hex ids |
| `FCHEM-ID-EQUIVALENCE-TRANSPORT` | A transport request lacks a matching canonical-graph invariant proof; every empirical-property request or physical-evidence merge at M0 | Preserve actual species and observations; recompute the graph invariant or obtain a registered property-, condition- and state-specific model |
| `FCHEM-ID-ESTIMAND-MISMATCH` | Convention or estimand mismatch (e.g. PD-176 DSC midpoint relabelled as onset), uncalibrated measurement axis, or legacy key offered as an anchor without a registered `ProtocolTransfer` (`comparable`, `check_comparable_for_use`, BD-454.03/.07) | Register a validated `ProtocolTransfer` with `uncertainty` and `ValidityDomain`, or keep estimands unpooled |
| `FCHEM-ID-POOLED-METHOD` | Cross-method pooling (e.g. DSC with DMA) without a registered `ProtocolTransfer` (INV-ID-04; `comparable`, BD-454.03) | Register a validated `ProtocolTransfer` or keep method keys separate |
| `FCHEM-ID-JOINT-SUPPORT` | Requested axis combination lacking joint support on any single `SupportRecord` (disjoint marginal records never pooled; `check_joint_support`, BD-454.05) | Acquire or cite a record measuring all requested axes jointly |

Integrity faults: `Error::Collision`, a hash collision on distinct content, is Sev-0 (§13 table) and is an incident,
never a refusal to repair; `Error::RevisionNotZero` is a revision other than 0 on the xtask path (use
`MaterialCard::supersede`).

Normalization forwards the molecular parser's `FCHEM-IO-*` codes and repairs. Missing normalization declaration
text uses `FCHEM-ID-MISSING-AXIS`; invalid record layouts use the shared codec refusal. Invalid normalization IDs,
versions or payload limits are `Error::Rejected` (no new catalogue code is invented). Normalized forms and retained
preimages are bounded to 1 MiB each; canonical graph forms contain all 32 bytes of `MoleculeId`.
Mappings admit at most 1024 classes per side and 16 MiB of aggregate normalized forms. Malformed mapping layout or
lineage ancestry, unsupported replacement kinds and recipe deltas use `Error::Rejected` with a concrete reason;
the canonical decoder translates invalid imported records to the shared codec refusal.

BD-055: `KeyRegistry::check_query` raises `FCHEM-ID-MISSING-AXIS` (above) for an omitted mandatory axis and for an
omitted, unknown or non-positive `heating_rate` (OPEN-ID-01). `Error::Rejected` has no §29.6 code (catalogue gap,
reported; `code()` is `None`): a `rekey.v1` record or key-registry entry that fails validation (a missing field, a
`method_family` outside the five, an unregistered or mismatched target key, an anchor where none is allowed, an anchor
on a DSC midpoint whose record adds `heating_rate_known [0,0]` (§8.5; OPEN-ID-01), a source label spelled `-`, the
text form's "no label", a key or axis outside the §8.1 naming rules, a misnamed record file) or a query on an
unregistered key.

## Determinism class

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

Rows follow §45.5 (CG5-01); one row per public operation. Portability is where the tests were shown: the rch Linux
x86_64 workers. Every operation is integer and byte work with no floating-point arithmetic (`f64` source literals are
carried as bits), so cross-isa is the declared scope; other ISAs are not yet shown. The two BD-055 rows
(`KeyRegistry`, `Rekey`) follow the BD-055.01/.02 bead text and the convention other crates use: their exactness holds
by construction (Bound provenance `Proof`), and their "cross-isa" fails closed to `same-isa` / `DeterministicPerIsa`
on the §45.4 `OPEN-SUB-102` single-ISA branch.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `NormalizationId::new`, `Normalization::new`, `EquivalenceClass::{declared, canonical_graph, id}`, `NormalizationReceipt::{from_smiles, declared, id}`, accessors and codecs | ExactValue | Proof | cross-isa | none | shown: rch x86_64 Linux workers; single-ISA policy above |
| `GraphInvariantProof::verify`, `check_transport` | ExactValue | Proof | cross-isa | none | shown: rch x86_64 Linux workers; single-ISA restriction above |
| `EquivalenceMapping::{new, id}`, accessors and codec; `FormulationConcept::{new, id}`, accessors and codec; `FormulationReencoding` accessors and codec | ExactValue | Proof | cross-isa | none | shown: rch x86_64 Linux workers; single-ISA restriction; attribution is not scientific proof |
| `FormulationLineage::{new, register_mapping, append, recipe}`, accessors | ExactValue | Proof | cross-isa | none | shown: rch x86_64 Linux workers; single-ISA restriction; no claim transport |
| `RecordStore::new`, `insert`, `get`, `encoding`, `contains`, `lookup_text`, `len`, `is_empty` | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `RecordStore::seal`, `StoreSeal::as_bytes`, `to_hex` | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `RecordStore::record_upstream_key`, `resolve_upstream_key`; `UpstreamKey::new`, `source`, `compiled`, its codec | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `join_on_id` | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `StructureRef::molecule`, `repeat_unit`, `network`, `formulation`, `process_route`, `kind`, `content_hash`, `id`, `display`, `pack_safe`, its codec; `StructureKind::tag`, `as_str` | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `PhaseVocabulary::committed`, `check`, `entries`, `contains`, `digest`; `PhaseTag::parse`, `as_str`, `is_unstated` | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `Chemistry::field`, `parse`; `MaterialState::new`, accessors, `chemistry_field`, `process_field`, `to_fs_matdb`, `from_fs_matdb`, `xtask_args`, `require_stated_phase`, `id`, its codec | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `ResolveStructure::resolve` (on `IngredientRef`) | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `IngredientRef::id`, `display`, `case`, its codec; `OpaqueGrade::new`, accessors; `SpecRevisionRef::new`, accessors; `Supplier::named`, `name`; `LicenseTier::tag`, `display_name`, `from_display_name` | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `KeyRegistry::tg`, `build`, `entries`, `entry`, `get`, `spellings`, `check_query` (f64 comparisons only, no arithmetic); `KeyQuery::from_validity`, `to_validity` (bounds carried as bits); `KeyEntry`, `MethodFamily` accessors | ExactValue | Proof | cross-isa | none | shown: rch worker ISA |
| `Rekey::new`, `validate`, `id`, `file_name`, `to_text`, `parse_text`, its codec; `load_dir`; `AddedAxis::new`, `unknown`, `approximate`; `PackRef::new` | ExactValue | Proof | cross-isa | none | shown: rch worker ISA |
| `Estimand::{new, validate, digest, digest_b3}`, `estimand_digest`, `estimand_for_seed_v1_row`, `estimand_of_rekey`, `ProtocolTransfer::{new, validate, id, domain_covers}`, `KeyEntry::{with_estimand, estimand, estimand_digest, key_id}`, `comparable`, `check_comparable_for_use`, `EligibleCard::{new, validate}`, `CardSelector::{new, validate}`, `select_card`, `compare_selected_cards`, `SupportRecord::{new, validate, jointly_covers}`, `JointSupportQuery::{new, validate}`, `check_joint_support` (BD-454; byte/order comparisons only, no float arithmetic) | ExactValue | Proof | cross-isa | none | shown: rch x86_64 Linux workers; single-ISA policy above |

## Cancellation behavior

Synchronous kernels hold no lock, thread or async region, so there is nothing to cancel. Mapping normalization sorts
bounded class sets; lineage appends stage a copy of retained records for atomic insertion. Callers bound store and
lineage size; record hashing and seals traverse the relevant encoded bytes.

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root with zero `allow(unsafe_code)` in first-party source
(INV-SUB-08; §44.5).

Trusted boundary: Rust `std` and the dependencies declared in `registries/trusted-boundary.toml`
(§44.5).

## Feature flags

None.

## Conformance tests

Each row names its gate, planted defect and the planted and honest tests (`file::function` under `tests/`, a lint
file, or a source file holding a `compile_fail` doctest). `tests/contract_readback.rs` fails if a row is missing or
names a test that does not exist (§48.2). Rows marked "not yet" are owned gates whose arms arrive with the named bead.

| Gate | Planted defect | Planted test | Honest control |
|---|---|---|---|
| G-ID-05 32-byte identities (BD-043.05) | A join on `provenance_prefix` (also an 8-byte cache key and an 8-byte seal) | `g_id_05::g_id_05_planted_arm_provenance_prefix_join_cache_and_seal_fail`; `lints/g_id_05.yml` over tests/g_id_05.rs (must match) | `g_id_05::g_id_05_honest_arm_full_width_join_lookup_and_seal`; `lints/g_id_05.yml` over src/ (must not match) |
| G-WEDGE-00 row 3 fs-matdb pack round trip (BD-043.06) | [U] A record set re-encoded with a reordered map | `matdb_pack_round_trip::matdb_pack_round_trip_planted_reordered_map_is_caught` | `matdb_pack_round_trip::matdb_pack_round_trip_honest_arm_replays_bit_identically` |
| G-VV-CGX-04 identity and cache poisoning (registry arm) | PD-47, a short-prefix alias | `record::record_unit_ids_are_32_bytes_and_short_forms_are_refused_as_keys` | `record::record_property_encode_decode_encode_and_field_sensitivity_over_every_kind` |
| G-VV-CG3-02 canonicalisation completeness | PD-27, ties broken by input order | not yet: `fchem-molgraph`'s arm (BD-036.12); this crate keys on its ids | not yet |
| G-ID-90 immutable versioned identities, purpose-typed equivalence (partial BD-552.01/.06) | Version alias, forged normalization preimage, mismatched graph proof, PD-445 property/evidence transport across retrieval | `equivalence::decoder_rechecks_graph_receipt_and_rejects_forged_preimage`; `equivalence::graph_proof_is_scoped_to_invariant_subjects_and_version`; `equivalence::retrieval_of_salt_parent_never_drops_counterions_or_transfers_properties` | `equivalence::equivalent_spellings_share_class_but_keep_distinct_receipts_and_preimages`; `equivalence::seeded_serialization_and_version_properties_preserve_historical_bytes`; `equivalence::seeded_retrieval_queries_never_authorize_transport` |
| G-ID-90 attributed normalizer migrations (BD-552.02 slice) | Missing review attribution, ambiguous context, noncanonical set order, inherited authority alias | `equivalence_mapping::decoder_rejects_noncanonical_sets_unknown_variant_and_missing_review_fields`; `equivalence_mapping::planted_omission_of_attribution_is_detectable`; `equivalence_mapping::missing_attribution_invalid_cardinality_and_mixed_contexts_refuse` | `equivalence_mapping::four_variants_round_trip_with_full_class_preimages_and_attribution`; `equivalence_mapping::seeded_splits_are_order_invariant_and_never_alias_old_authority` |
| G-ID-90 founder-stable formulation lineage (BD-552.03 slice) | Chain-dependent concept hash, altered recipe fields, substituted prior batch metadata, split used as replacement authority | `formulation_concept::recipe_amounts_basis_and_every_slot_axis_are_preserved`; `formulation_concept::caller_cannot_substitute_unhashed_prior_batch_metadata`; `formulation_concept::split_merge_unresolved_and_retrieval_relations_never_authorize_recipe_reencoding` | `formulation_concept::concept_hash_has_only_the_founder_under_the_pinned_domain`; `formulation_concept::second_third_and_branched_reencodings_leave_every_old_identity_and_byte_unchanged`; `formulation_concept::thousand_seeded_lineages_keep_founder_hash_and_all_historical_bytes` |
| G-ID-70 relabelled convention (BD-454.07) | PD-176: a DSC midpoint relabelled as an onset without a registered `ProtocolTransfer`, accepted | `g_id_70::g_id_70_relabelled_convention_planted_pd176_fails` | `g_id_70::g_id_70_relabelled_convention_honest_refuses_estimand_mismatch` |
| G-ID-70 software revision (BD-454.07) | Software revision without a registered transfer refuses (honest transfer pools; plan names no PD for this arm) | `g_id_70::g_id_70_software_revision_without_transfer_refuses` | `g_id_70::g_id_70_software_revision_honest_with_registered_transfer_pools` |
| G-ID-70 uncalibrated axis (BD-454.07) | Same extraction code on an uncalibrated axis treated as equivalent | `g_id_70::g_id_70_uncalibrated_axis_planted_same_code_equiv_fails` | `g_id_70::g_id_70_uncalibrated_axis_honest_is_incomparable` |
| G-VV-CG5-01; G-VV-CGO-01 | PD-39; PD-60 | not yet: every crate's arm at M0 | not yet |
| Tg key family (BD-055.01) | An omitted, `heating_rate_known [0,0]`, zero, negative or NaN heating rate; a prefixed, non-snake_case or duplicate key; a legacy entry under one spelling; a compiled spelling bound twice or naming another registered key | `tg_keys::tg_keys_unit_missing_or_unknown_heating_rate_refuses_naming_it`, `tg_keys::tg_keys_unit_legacy_key_records_both_spellings`, `tg_keys::tg_keys_unit_historical_records_keep_unknown_context_as_known_00` | `tg_keys::tg_keys_unit_each_key_has_exactly_its_axes_and_names_follow_the_rules`, `tg_keys::tg_keys_property_mandatory_axis_check_matches_the_oracle` |
| rekey.v1 record type (BD-055.02) | A missing field; an unregistered target key; a sixth `method_family` in text and in canonical bytes; misspelled axes; an anchor on the legacy key; an anchor on a DSC midpoint that adds `heating_rate_known [0,0]`; a source label `-` (the text form's "no label") | `rekey_record::rekey_unit_missing_field_is_refused_and_the_address_is_stable`, `rekey_record::rekey_unit_unregistered_target_key_is_refused`, `rekey_record::rekey_unit_legacy_record_validates_and_a_sixth_method_family_is_refused`, `rekey_record::rekey_unit_source_label_dash_is_refused_so_the_text_form_is_one_to_one`, `rekey_record::rekey_unit_anchor_on_a_midpoint_needs_a_stated_heating_rate` | `rekey_record::rekey_property_encode_decode_encode_is_byte_identical` |
| rekey.v1 seed-v1 records (BD-055.03) | Row 2 promoted to `tg_dma_storage_onset` (OPEN-ID-05); `anchor_eligible = true` on any row; a record without either spelling; a misnamed record file | `rekey_records::rekey_records_unit_planted_promotion_anchor_and_misnamed_file_are_caught` | `rekey_records::rekey_records_unit_five_records_canonical_axes_both_spellings_zero_anchors` |
| data/chemreg seal (BD-056.04) | A hidden entry, a symlink, a stray file in `rekey/`, a record under another name; a registry-file byte, a new file or a key-registry change left with the old SEAL | `chemreg_seal::chemreg_changes_move_the_seal_and_planted_layouts_refuse` | `chemreg_seal::committed_chemreg_seal_agrees_with_the_registry` |

Further unit, property and e2e tests: `record` (Sev-0 collision unit tests in `src/record.rs`; key spellings),
`structure_ref`, `chemreg_vocabulary`, `material_state`, and `e2e_identity` (`J0-network`/identity and
`J0-touch`/identity on `data/journeys/<dir>/fixtures/identity.toml`).

## No-claim boundaries

- Records are identity, not property claims: a digest proves which bytes were encoded, never that a material is
  completely specified (§30.7; INV-ID-90). A hash collision on distinct content is Sev-0 (§13 table).
- Equivalence declarations assert no completeness or scientific transport authority. Parent and tautomer retrieval
  normalizers and registered property-transfer models are not implemented by this slice. Graph proofs preserve two
  exact encoded invariants only; they neither validate a measurement nor identify a physical measurement event.
- An attributed normalizer migration is an assertion, not proof of scientific equivalence. No adapter in this slice
  remints molecule IDs merely because a normalization label changes. Formulation re-encoding can preserve declared
  historical lineage across explicit old/new digests; it cannot carry claims or observations to the new recipe.
- No property value, uncertainty, colour or admission is produced or implied; the carrier claim in the pack round-trip
  test is a fixture, not a measurement.
- A `FormulationId`, `ProcessRouteId`, `NetworkModelId` or `IngredientRef` here is the owner's id; this crate claims
  nothing about BD-041's and BD-038's hashed contents. The `RepeatUnit` kind does not certify that a graph is a repeat
  unit, and its key ignores site typing (`fchem_polymer::RepeatUnit::key` is the typed key).
- `MaterialStateId` revision 0 only; no supersession, specimen, exposure or lot identity (BD-045, fs-matdb).
- A Tg key names a method and its context; it certifies neither the method nor the value. Anchoring is decided
  elsewhere (GR-3, BD-450); estimand comparability and pooling refusals (`BD-454`) check metrological comparability
  by operator reference without minting `Verified` or `Validated` or dereferencing `MeasurementModel` (`BD-453`). A
  `rekey.v1` record is identity for a relabelling, not a property claim; the five records keep `anchor_eligible = false`.
- OPEN (BD-055): re-emitting the five rows under UA-03's `ThermalTransitionTestContext` is not built (the plan's
  re-key target once UA-03 lands); `data/chemreg/SEAL` is BD-056's.
