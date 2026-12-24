<!--
  fchem-specimen crate contract (BD-044.02, BD-045; plan §8.6, §24.1, §29.6, §30, §44.2 row 8, §44.5, §45.5, §56.0
  rule 2). Headings follow docs/templates/CONTRACT.md (FrankenSim CONTRACT_SECTIONS, xtask/src/main.rs:212-223 at
  dca8bbb8).
-->

# fchem-specimen

## Purpose and layer

L1, M0 (moved from M1 by ADR-016.2), crate 8 of §44.2 (Alembic group, WP-03; FD columns 01 and 03): SpecimenRef,
ordered ExposureHistory hashing, StateCheckpoint and ObservationRef (A-4 order-reversal identity).

Journey step served: the coating refusal journey `J-B-02` (first receipt; the state-qualified subject of
`TASK-J-B-02-01`'s atom `(obs probe_tack_work :after E)`) and A-4, the wet→hot ≠ hot→wet order-reversal identity
(G-ID-01). J-B-02's `journey.toml` declares no stage owned by this crate yet, so BD-045.07 logs the subject parts as
non-journey checks until BD-066 composes the journey. Crate created 2026-11-30; G-SUB-06 asks BD-066 to list it in
`crates_exercised` within 14 days.

Module families: [checkpoint, exposure, history, interpretation, observation, refusal, specimen].

BD-552.04's competing interpretations live here beside their specimen and observation types, using the existing
`fchem-registry::RecordStore`. This preserves the dependency direction: a registry-owned consumer of these types
would introduce a registry → specimen → registry cycle. The identity records remain in the shared canonical store.

The `fchem-*` edge of §44.2 row 8 is `fchem-registry` (its `MaterialState`, `FormulationId`, `ProcessRouteId` and
`PhaseTag`). The §30.1 codec and `Id<K>` come from `fchem-elements` (L0; OPEN-SUB-07), the same direct edge
`fchem-registry` takes. FrankenSim crates at the pinned rev `dca8bbb8`: `fs-blake3` (hashes) and `fs-matdb` (its
`ObservationId`, FD-03). No crates.io dependency.

## Public types and semantics

Every id here is the full 32-byte BLAKE3 domain hash of the value's §30.1 canonical encoding (domain tag
`org.franken-chemistry.<kind>.v1`, `u64` LE framing, `BTreeMap` key order, exact rationals), with display form
`fchem:<kind>:<hex64>` and pack-safe form `fchem.<kind>.<hex64>`. Decoding re-runs the public constructors, so decoded
bytes give a value the constructors accept or a refusal. Nothing in this crate is a model output: it computes no
property, mints no `Verified` or `Validated` authority (that is `fchem-admit`'s, §6.0) and grades nothing.

- `specimen::SpecimenRef` (kind `specimen`, §30.2): a candidate design, a recipe revision, an origin, a geometry, an
  optional cut label and parent specimen ids. `SpecimenRef::measured` takes a lot and a route receipt hash (public at
  M0; BD-151 gates it behind the ingest capability). `SpecimenRef::virtual_specimen` returns the `VirtualSpecimen`
  builder: `recipe_revision`, `solver(name, version)` (one or more), `seed`, `conditioning(segments)`, `build`. A
  virtual specimen is synthetic (`is_synthetic`), has no lot and binds its solver versions, seed and conditioning
  stage (`virtual_binding`, `conditioning_id`). `cut(label)` makes a child specimen whose parents are `[self.id()]`.
  `material_state(phase)` is the `fchem-registry` `MaterialState` of the design's formulation, the phase and the
  design's route: specimen, lot, cut, seed and exposure do not enter it. `CandidateDesign` is an interim pair
  (`FormulationId`, `ProcessRouteId`) until BD-041's design type lands. There is no foil role on a specimen
  (INV-GYM-15; a `compile_fail` doctest).
- `exposure::ExposureSegment` from `SegmentSpec`: kind (`Exposure`, `Recovery`, `Cycling { cycles }`), duration (s),
  temperature (K), ambient relative humidity (a fraction in [0, 1]; the environment's, never the specimen's moisture),
  medium, strain and irradiance (W/m²), all exact rationals.
- `history::ExposureHistory` (kind `exposure`): an ordered list of segments, hashed in order. `ExposureHistoryId`
  is the order-sensitive identity; `prefix(n)` and `total_duration_s` are helpers. There is no dose function and no
  identity over sums.
- `history::signature::ExposureSignature` (FW-72.07): exact-rational depth-2 truncated Chen-Lyons rough-path
  signature (`S^(1)`, `S^(2)`, antisymmetric Levy area `A_ij = (1/2)(S^(2)_ij - S^(2)_ji)`, O(D^2) Chen
  concatenation `chen_concat`, and `check_signature_regime` raising `FCHEM-ID-HISTORY-MISMATCH`). Strictly a
  diagnostic feature/distance layer; `ExposureHistoryId` remains the sole 32-byte canonical cache key.
- `checkpoint::StateCheckpointRef` (kind `checkpoint`): parent (`CheckpointParent::Specimen` for the root,
  `Checkpoint(id)` after), specimen id, applied-history-prefix id, depth, elapsed time (exact), age reference,
  reservoirs (`Reservoirs`, named exact values such as `specimen_moisture`) and state schema. `root`, `advance`
  (applies the next segment of a history), `chain` (root plus one checkpoint per segment) and `verify_chain`. Its
  pack-safe form is 81 bytes (§30.1). `ReadoutBinding` binds a protocol hash to a checkpoint id; `cache_key` is a
  BLAKE3 under `READOUT_KEY_DOMAIN` over both.
- `observation::ObservationRef` (kind `observation`): wraps `fs_matdb::ObservationId` (`matdb_id`) with the specimen
  id, raw artefact hash, method and revision, instrument and calibration hash, condition trace hash, `Censoring`,
  `RightsRecordId` (kind `rights-record`), `PhysicalMeasurementEventId` (kind `measurement-event`) and the
  `ChainRoot` (`LabAcquisition`, `ReportedEvent`, `EvaluatedReference`). Built from `ObservationDraft`, whose
  `OfferedRoot` may also be a `SimulatedTrace`, which `ObservationRef::new` refuses.
  `observation::measurement` (BD-453.01 / .02; §8.4, INV-ID-05) attaches a mandatory target-scoped `MeasurementModel`
  (`estimand`, `method`, `lab`, `independence_group`, `components`, `scope`, `n_replicates`, `calibration_regime`),
  `UncertaintyComponent` (`kind`, `value`, `dof`, `source`, `transfer`), the six `ComponentKind`s, and
  `ReferenceScope` (`SameLab` / `CrossLab`) to every anchor or reference `ObservationRef` via `AnchorObservationRef`,
  refusing duplicate `UncertaintySourceId`s with `FCHEM-CLM-SOURCE-DOUBLE-COUNT` (BD-452), and provides the C128
  decomposition and shared-`u_cal` variance algebra. `observation::scope` (BD-453.03; G-ID-04, OPEN-ID-04) evaluates
  scope-follows-budget rules (`FCHEM-ID-REFERENCE-SCOPE`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, ER-E1 `DeclaredBracket`).
  `observation::provenance` (BD-557.01; §36.8, ADR-094) defines `ProvenanceStep`, `StepInput`, `StepReceipt`, the six
  `TransformRole`s, the §36.8 role table (with ED-10 no-silent-scoring flags), and the origin map.
- `refusal::Refusal` (code, reason, `next_actions`) and `refusal::Error` (`Refused`, `SimulatedRoot`,
  `OutOfDomain`) with `code()` and `repair()`.
- `interpretation::InterpretationRevision` (kind `interp`, BD-552.04): unchanged `SpecimenId`, a
  `StructureRef` or schema-qualified `EnsembleRef`, a canonical set of `ObservationRefId`s and an optional
  `supersedes` predecessor. Its identity is a knowledge revision, never a specimen or an observation. `new` sorts
  and de-duplicates evidence references; decoding refuses non-canonical ordering or duplicate references.
  `InterpretationStore` registers specimens and observations explicitly, refusing imported observations whose
  resolved specimen is synthetic. It then checks every revision's subject,
  evidence and predecessor before insertion. References to missing records or another specimen are rejected
  atomically. Several live alternatives may coexist; supersession retains the predecessor's original bytes, and
  replaying a historical revision never makes it live again. The store holds one canonical copy per identity in
  `RecordStore`, with typed indexes only. `live_revisions` returns content-ID order; counts are exact record counts.

## Invariants

- INV-ID-11: specimen, lot, cut, parents, seed, solver versions and exposure never enter `MaterialStateId`
  (`material_state` reads the design's formulation and route and the phase only; G-ID-06).
- Exposure histories are order-sensitive: two orderings of distinct segments have distinct ids, checkpoints and
  readout cache keys, whatever their summed dose (A-4; G-ID-01; §8.6).
- A virtual specimen always binds at least one solver with a version, a seed and a non-empty conditioning stage
  (§24.1), is synthetic and has no lot; a measured specimen names a lot and a route receipt.
- A checkpoint chain is parent-bound: the root's parent is its specimen and its depth 0; each later checkpoint's
  parent is the previous checkpoint's id, its exposure the id of the applied prefix and its time the exact sum of
  the applied durations. A chain verifies only against the specimen and history it was built from.
- NL-05: an observation is never of a synthetic specimen and never rooted in a simulated trace; it always carries a
  rights record id and a physical measurement event id.
- INV-ID-90: adding an interpretation never creates a specimen or ingests observations. The original specimen,
  observation bytes and M0 evidence-unit count remain unchanged. A predecessor and all supporting observations must
  belong to the same specimen. `interp`, `specimen` and `observation` IDs are distinct types without conversions.
- Ambient relative humidity lives on segments (environment); specimen moisture lives in checkpoint reservoirs
  (state). No constructor copies one into the other.
- Ids are 32 bytes; decode accepts only bytes the encoder could write (unknown tags, trailing bytes, blank required
  strings and a root checkpoint at depth ≠ 0 refuse).

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-ID-HISTORY-MISMATCH` | A checkpoint advanced along, or a chain verified against, a history or specimen it was not built from; a reordered, skipped or extra link; an advance past the history's last segment (§7.6) | Rebuild the chain from the specimen along the history the claim names |
| `FCHEM-ID-MISSING-AXIS` | A blank lot, geometry, cut label, medium, solver name or version, age reference, schema or reservoir name; a virtual specimen with no solver or no seed; an observation with no rights record or measurement event, or a blank method, revision or instrument | State the missing value; a virtual specimen names every solver version and its seed |
| `FCHEM-PROT-NO-CONDITIONING` | A virtual specimen built with no conditioning stage or an empty one (§24.1) | Add the conditioning segments the protocol prescribes |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | Malformed canonical bytes (the shared codec's code): an unknown tag, a non-`ChainRoot` observation root, a root checkpoint at depth ≠ 0, trailing bytes | Supply encoder-produced bytes |
| `FCHEM-ID-REFERENCE-SCOPE` | `decompose_reproducibility` offered `sigma_R < sigma_r` (undefined between-lab variance; BD-453.02), or a reference lacking an identified between-lab component / `TransferCondition` for cross-lab scope (BD-453, G-ID-04) | Supply an interlaboratory study with `sigma_R >= sigma_r` and a registered `TransferCondition`, or stay at `SameLab` scope |
| `FCHEM-CLM-SOURCE-DOUBLE-COUNT` | Two `UncertaintyComponent` entries in one `MeasurementModel` share an `UncertaintySourceId` (BD-452 / BD-453.01) | Keep each named uncertainty source once per `MeasurementModel` |
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | Incomplete `MeasurementModel` budget offered for ER-V (A6) or for ER-E1 without a `DeclaredBracket` (BD-453.03; G-ID-04) | Complete all four same-lab components (`Repeatability`, `Calibration`, `SpecimenHeterogeneity`, `SystematicCorrection`), or supply an ER-E1 `DeclaredBracket` |

Two errors carry no §29.6 code, because §29.6 lists none for them: `Error::SimulatedRoot` (NL-05: a synthetic
specimen or a simulated trace offered as an observation root; repair: measure a physical specimen) and
`Error::OutOfDomain` (a segment value outside its domain: duration ≤ 0, temperature below 100 K, ambient RH outside
[0, 1], negative strain or irradiance, zero cycles; repair: state the commanded value, a temperature in kelvin). Both
carry a repair action.

Interpretation storage uses `fchem_registry::Error`: invalid ensemble schemas and missing or cross-specimen
references return its typed `Rejected` variant with the required repair in the reason. The catalogue supplies no
interpretation-specific code. Canonical decode errors retain `FCHEM-ID-COMPOSITION-UNCLOSED`; a content collision
retains the registry's Sev-0 `Collision`. A failed insertion changes no stored record, index or live revision.

## Determinism class

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `SpecimenRef::measured`, `virtual_specimen`, `VirtualSpecimen` builder and `build`, `cut`, accessors, `id`, `display`, `pack_safe`, its codec | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `SpecimenRef::material_state` | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `ExposureSegment::new`, accessors, `spec`, `Display`; `SegmentKind` | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `ExposureHistory::new`, `then`, `segments`, `len`, `is_empty`, `prefix`, `total_duration_s`, `id`, `display`, `pack_safe`, its codec | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `StateCheckpointRef::root`, `advance`, `chain`, `verify_chain`, accessors, `id`, `display`, `pack_safe`, its codec | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `ReadoutBinding::new`, `protocol`, `checkpoint`, `cache_key` | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `ObservationRef::new`, accessors, `matdb_id`, `id`, `display`, `pack_safe`, its codec | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `EnsembleRef::new`, accessors, `InterpretationAssertion` field codec | ExactValue | n/a (exact) | same-isa | none | cross-ISA arm not measured |
| `InterpretationRevision::new`, accessors, `id`, its codec | ExactValue | n/a (exact) | same-isa | none | cross-ISA arm not measured |
| `MeasurementModel::{new, canonical_encode, canonical_decode, canonical_content_hash, structural_identity_hash}`, `AnchorObservationRef::{new, canonical_encode, canonical_decode}` (`BD-453.01`) | ExactValue | n/a (exact) | cross-isa | none | shown: rch x86_64 Linux workers |
| `decompose_reproducibility`, `c128_single_new`, `c128_single_lab_mean`, `c128_l_lab_mean`, `MeasurementModel::compile_c128_l_lab_mean`, `accept_as_sigma` (`BD-453.02`) | EmpiricalEstimate | n/a (closed-form C128 balanced random-effects algebra; binary64 rounding) | same-isa | none | cross-ISA arm not measured |
| `evaluate_reference_scope`, `missing_same_lab_components`, `has_identified_between_lab_transfer` (`BD-453.03`) | ExactValue | n/a (exact scope/completeness predicates + C128 compile) | same-isa | none | cross-ISA arm not measured |
| `ProvenanceStep::{new, canonical_encode, canonical_decode}`, `TransformRole::{role_table_entry, origin_mapping}`, `measurement_model_ref` (`BD-557.01`) | ExactValue | n/a (exact canonical BLAKE3 step identity and §36.8 role/origin maps) | cross-isa | none | shown: rch x86_64 Linux workers |
| `InterpretationStore::insert_specimen`, `insert_observation`, `insert_revision` | ExactValue | n/a (exact) | same-isa | none | cross-ISA arm not measured |
| `InterpretationStore::specimen`, `observation`, `revision`, `live_revisions`, record counts, `seal` | ExactValue | n/a (exact) | same-isa | none | cross-ISA arm not measured |

## Cancellation behavior

Synchronous and bounded by the supplied records: segment and history operations are linear in their inputs.
Interpretation construction sorts evidence references in O(n log n); insertion checks them against ordered indexes,
and live-revision queries and seals scan stored records. No async operation, no `Checkpoint` polling and no resource
cap beyond the caller's input and store sizes.

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root with zero `allow(unsafe_code)` in first-party source (INV-SUB-08; §44.5).

Trusted boundary: Rust `std` and the dependencies declared in `registries/trusted-boundary.toml` (§44.5).

## Feature flags

None.

## Conformance tests

Owned gates (BD-044 parent table, row by row):

| Gate | Owner(s) | Planted defect | Live (bead) |
|---|---|---|---|
| G-ID-01 order-reversal identity (A-4) | `fchem-specimen` | Additive dose used as identity (§30.7) | Commit 1; an exit item of G-WEDGE-01 (BD-045 at M0) |
| G-ID-06 state distinctness | `fchem-specimen` | A specimen cut changes `MaterialStateId` | M0 (BD-045) |
| G-ID-90 immutable versioned identities | `fchem-registry`, `fchem-specimen` | PD-444, PD-445 | M0 (BD-552) |
| G-ID-04 scoped reference uncertainty | `fchem-specimen` (§8.7) | PD-175 | M1 (BD-453) |
| G-DATA-97 transformation-role trace | `fchem-specimen`, `fchem-packs` | A forward trace offered as an observation; a prediction relabelled `ObservableExtraction`; a role-bound latent-state record offered to `Chemdb` | M1 (BD-557) |
| G-VV-CG5-01; G-VV-CGO-01 | every crate | PD-39; PD-60 | M0 |

Later gates naming this crate: G-DUR-60, G-GYM-530 and G-GYM-531 (later phases).

Live arms:

| Gate | Planted defect | Planted test | Honest control |
|---|---|---|---|
| G-ID-01 order-reversal identity (BD-045.05) | Additive dose used as identity | `g_id_01_order::g_id_01_planted_arm_additive_dose_identity_fails` | `g_id_01_order::g_id_01_honest_arm_order_reversal_gives_distinct_bindings_and_cache_keys` |
| G-ID-06 state distinctness (BD-045.06) | A specimen cut changes `MaterialStateId` | `g_id_06_state::g_id_06_planted_arm_specimen_cut_in_material_state_fails` | `g_id_06_state::g_id_06_honest_arm_specimen_cut_and_exposure_never_enter_material_state` |
| G-ID-04 same-lab vs arbitrary-lab (BD-453.04) | Planted `scope-overreach` admits arbitrary-lab transfer from same-lab budget | `g_id_04_scope::g_id_04_planted_arm_scope_overreach_fails` | `g_id_04_scope::g_id_04_honest_arm_same_lab_admitted_and_arbitrary_lab_refused` |
| G-ID-04 σ_R decomposition (BD-453.04) | Planted `sigma-readd` adds reported `σ_R` to `σ_r²` | `g_id_04_scope::g_id_04_planted_arm_sigma_readd_fails` | `g_id_04_scope::g_id_04_honest_arm_sigma_r_decomposes_to_8_28_k_without_readd` |
| G-ID-04 shared calibration (BD-453.05) | `PD-175`: shared calibration offset averaged away over labs | `g_id_04_bracket::g_id_04_planted_arm_pd175_shared_calibration_averaged_away_fails` | `g_id_04_bracket::g_id_04_honest_arm_shared_calibration_never_falls_below_u_cal` |
| G-ID-04 bracket ER-V vs ER-E1 (BD-453.05) | Planted `bracket-bypass` admits incomplete budget for ER-V | `g_id_04_bracket::g_id_04_planted_arm_bracket_bypass_for_er_v_fails` | `g_id_04_bracket::g_id_04_honest_arm_incomplete_budget_refused_er_v_and_bracketed_er_e1` |

Unit, property and e2e tests: `tests/specimen.rs` (BD-045.01: hashed fields, refusals, 1,000-case round trip and C1
replay), `tests/exposure_history.rs` (BD-045.02: fields, B4 pair, refusals, 1,000-case reorder metamorphic test),
`tests/checkpoint.rs` (BD-045.03: parent binding, 81-byte pack-safe form, HISTORY-MISMATCH, 1,000-case divergence
property), `tests/observation.rs` (BD-045.04: wrapped id, NL-05, missing fields, 1,000-case round trip),
`tests/e2e_requirement_subject.rs` (BD-045.07: J-B-02 requirement subject and the planted ambient-RH-as-moisture
case), `tests/contract_readback.rs` (BD-044.02: this file read back), and `tests/interpretation.rs` (BD-552.04:
competing revisions share evidence, supersession preserves history even after citations are dropped, failed
cross-specimen/missing references and synthetic observation imports are atomic, canonical bytes are strict, and
1,000 added revisions leave the evidence count unchanged). G-ID-90's full
registry/polymer/journey battery, G-ID-04, G-DATA-97 and the CG5-01 / CGO-01 arms remain separate work.

## No-claim boundaries

- A specimen, its lot, cut, seed or exposure history never enters `MaterialStateId` (INV-ID-11): this crate makes no
  claim about the material state beyond passing recipe, phase and route to `fchem-registry`.
- A virtual specimen is synthetic: it binds solver versions and a seed, carries no lot, and is never offered as a
  physical specimen or an observation's subject.
- A simulated trace never qualifies as an observation root (NL-05; §30.2); computed values never enter the measured
  corpus (NL-01).
- No dose model, state model, ageing prediction, service-life estimate or moisture value: an exposure history is a
  commanded sequence, not a realised one, and reservoir values are whatever the caller supplies.
- No `Verified` or `Validated` authority and no grading; observation references name records, they do not vouch
  for their content (rights and event records are `fchem-packs`', BD-555; provenance roles BD-557).
- An interpretation records an assertion, not an admitted structure, property or equivalence relation. Ensemble
  references require their owner's schema validation before use. M0 evidence counts distinct `ObservationRef`s;
  they are not counts of independent physical events, which require BD-555's adjudication and grouping.
