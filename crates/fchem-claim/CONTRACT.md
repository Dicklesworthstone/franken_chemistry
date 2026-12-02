# fchem-claim

## Purpose and layer

L1, M0 row, crate 9 of §44.2 (Assayer, WP-05; BD-046, BD-047). The claim and colour core: origin × form over
FrankenSim's `fs_evidence::Evidence<T>` envelope, the sealed `EstimatedDeclaration`, and the ordered composition
axes (plan §6.0, §6.1, §6.3, §6.5, §6.7, §12).

Charter (ADR-003, App. J; X1 I-6; DR-X2-11): this is the one claim crate. It absorbs `fchem-ladder`, the claim half of
`fchem-provenance` and B4's `evidence_bridge`, none of which exists as a crate. `ClaimOriginClass` stays a tombstone
(§0.3): no type of that name exists, and §6.1 merges B1 `ChemClaimOrigin`, B2 `UseClass` and B3 `ClaimForm` here.
`UsePermission` is granted from this crate only, and a positive colour comes only from `fchem-admit` (§12); neither
grants nor admission handles exist at M0 (BD-450, BD-050).

Journey step served: all journeys, because every journey's output is a claim or a typed refusal; first the coating
refusal journey's requirement and refusal stages (J-B-02, §39.11), and J-A-01 `latent-budget` (J0-touch stage 4,
`tests/e2e_latent_budget.rs`).

Module families: [claim, codec, evidence_bridge, form, identified, origin, passport, permission, refs, refusal, slot].
At M0 `identified`, `passport` and `permission` are not yet written (BD-450 and later). BD-048 writes `slot` (§12.2
slot types, the `SlotSpec` registry, `SlotClaim`).

Layer edges: down to `fchem-elements` (L0: the shared codec, `Id<K>`, `Rational`, the codec refusal), plus the BD-048
edges below. The `fchem-registry` edge is absent; `ClaimSubject`'s registry references stay opaque `Id<K>` newtypes in
`refs`.

BD-048 layer edges: `fchem-specimen` (§44.2 row 9; `StateCheckpointRef`, BD-045) and `fchem-formulation`
(`CandidateDesign`, BD-041; inside row 9's closure through `fchem-registry`, row 7), for `SlotClaim.subject`.
`fchem-registry` stays absent; `ClaimSubject` keeps its opaque refs, bound to the slot subject by full 32-byte id.

## Public types and semantics

- `origin::ClaimOrigin` = `Computed{by, run}` | `Calibrated{by, run, calibration_set}` | `Measured{observation,
  witness}`; `ModelSource` = `Rung` | `Fitter{study, version}` | `FittedCard`. `Measured` carries a sealed
  `IngestWitness`, issued only by `IngestCapability::measured`; `IngestCapability` has no public constructor (BD-151's
  ingest path is its holder). `ClaimOrigin::decode` refuses `Measured` bytes; `IngestCapability::decode_origin` and
  `decode_claim` accept them.
- `form::ClaimForm` = `Prior` | `Ordinal(OrdinalForm)` | `AnchoredContrast{anchor, delta, band, edit_class}` |
  `Absolute` | `MechanismDiscrimination{hypotheses, llr, markers}` | `NoUsefulBound{cause}`; `RefusalCause` =
  `Upstream(NoUsefulBoundCause)` | `Code(FchemCode)`. `EditClassId` is closed to B4's six representation edit types
  (OPEN-GYM-05 default). `OrdinalForm::new` enforces INV-CLM-05; `FlipCalibrationReceipt` has no production producer.
- `claim::EstimatedDeclaration`: a private `fs_evidence::Color`; `new` admits only `Estimated`; read by value with
  `colour()`; no setter, no `From<Color>`.
- `claim::ChemClaim<T: ClaimValue>`: private fields, read by accessor: `id` (`ClaimId`, `fchem:claim:<hex64>`), `key`
  (`ClaimKey`, staged for the registry's method key), `subject` (`ClaimSubject`), `evidence` (the upstream envelope,
  unchanged), `origin`, `form`, `declared`, `quantity`, `provider_level`, and the private derived `rung`
  (`EvidenceRung` = N | E0 | E1 | V). Constructors: `computed` and `calibrated` (declaration required),
  `IngestCapability::measured_claim` (declaration optional).
- `claim::compose::{compose, CompositionStep, CompositionInput, ContrastLink, FormMap}`: composition on the ordered
  axes; `ChemClaim::as_input` is the only producer of an input.
- `evidence_bridge::ClaimValue` (for `f64` and `Rational`): the payload's one canonical encoding.
- `refusal::{Refusal, RefusalCode}`; `refs`: opaque content-addressed references.
- BD-066 (`refusal::*`, §7.6, §39.8, §39.10): `value::RefusalValue` (`{code, what, fix}` plus consumed denials; private
  fields; built only by `RefusalBuilder::build`), `value::DurCode` (`FCHEM-DUR-SERVICE-LIFE`, `FCHEM-DUR-BELOW-TESTED-T`),
  `value::ConsumedDenial`, `value::RefusalDefect`; `plan::EvidenceActionPlan::Actions { steps, contingencies,
  discrimination, cost, residual }` (the M0 form; `PlannedAction::Measure` only, `DiscriminationEstimate::NotEstimated`
  the honest value, `ProtocolId` syntax `PROT-<FAMILY>-<NN>`); `requirement::Requirement` (an S-expression requirement
  file: task, mode, verbatim source, horizon, optional use and tested temperatures in K, owner inputs with OPEN ids,
  requirement atoms; unknown clauses refused); `mr47::{screen, decide, refused_claim}`; `plan_assembly::{assemble,
  residual, PlanDeclaration}`; `resolvable::{check, ProtocolRegister, PlanDefect}` (a tab-separated register list).
- BD-068.06 (`refusal::proxy_transfer`, INV-WEDGE-05, §29.6, §51.1 KILL-WEDGE-14): `FormulationClaim { journey, design, key,
  evidence, provenance }`, `ClaimJourney { journey, flagship }` (the flagship tag is journey data from
  `data/journeys/INDEX.toml`, never a constant here; INV-WEDGE-01), `Citation` = `Gate(GateCitation)` |
  `Claim(MeasuredCitation)` (`MeasuredCitation::of` reads a real `ChemClaim`'s origin, subject, key and form),
  `check -> Decision { outcome: Result<Published, Refusal>, kill: Option<KillStatus> }`, and `KillStatus` (three
  separate fields: `TestDisposition`, `ScientificConclusion`, `PortfolioAction`, plus the §51.1 fallback;
  `encode`/`parse` as `fchem.kill-status.v1` tab-separated lines; a merged `status` field is rejected).
- `slot` (BD-048; §12.2, §6.3): `SlotId` (`<consumer-crate>::<law>::<parameter>`; the law may hold module
  segments, as §12.2's ids do); `SlotSemantics` = `Mechanical(MechanicalMeasure)` | `Diffusion(DiffusionSpec)` |
  `Source(SourceSpec)` | `Tensor(TensorSpec)` | `Scalar`, with one canonical text form that is also its encoding;
  `AdmissionVerdict` = `Admitted{grant, family, regime}` | `SeedPriorOnly` | `MeasuredMiss` | `UnmeasuredKilled` |
  `Pending`, where `OperationGrant` is uninhabited until BD-450; the append-only `VerdictHistory`; `SlotSpec` (private
  fields, produced only by `SlotRegistry`); `SlotValue` (an fs-qty `SemanticQty`, static form); `SlotClaim` (subject
  `(fchem_formulation::CandidateDesign, Option<fchem_specimen::StateCheckpointRef>)`, built only by
  `SlotClaim::new`); `SlotCacheKey`.
- Slot registry location: data, not code. `crates/fchem-claim/data/slots.toml` (schema `fchem.slots.v1`: `[[law]]`
  consumer catalogue, `[[slot]]`, `[[admission]]`) is compiled in and parsed at start by
  `SlotRegistry::load_default` / `shared`; its digest is BLAKE3 under `org.franken-chemistry.slot-registry.v1` over
  the sorted canonical text, so file order never changes it. `xtask check-slots` (G-RUNG-09) reads the same file.

Model outputs are `Estimated`. Nothing in this crate mints `Verified` or `Validated`: only `fchem-admit` does (§6.0),
and a composite's colour always folds in its step's own `Estimated` declaration.

## Invariants

- NL-01: no computed value constructs as `Measured` (sealed witness; compile_fail doctests in `src/origin.rs`).
- NL-06 / INV-CLM-01: a `Computed` or `Calibrated` claim declares an `EstimatedDeclaration` (required argument;
  compile_fail doctest in `src/claim/mod.rs`; decode refuses its absence); a positive colour never enters one.
- INV-CLM-04 / NL-07: a composite is never stronger than its weakest input on numerical kind, colour or ER rung, and
  its origin is `Computed`; authority is never inherited.
- INV-CLM-05: `flip_prob` is `Some` only with a calibration receipt for the form's edit class and one probability per
  pair.
- The rung is derived (§6.5 M0: None for a definitional quantity with Exact or Enclosure numerics; ER-N under GR-0;
  ER-E0 for a finite declared dispersion, in domain, provider at L2), never set; decode refuses ER-E1, ER-V and any
  stored rung above the re-derivation.
- Codec: every decode re-encodes and refuses unless the bytes are reproduced, so decode then encode is the identity.
- INV-RUNG-50 (types): `SlotClaim::new` refuses offered semantics or a quantity kind unequal to the slot's
  (`FCHEM-RUNG-SLOT-SEMANTICS`); no §12.3 conversion is registered at M0 (BD-350). A tensor names its frame
  (compile_fail doctest, E0061, `src/slot/semantics.rs`) and its component is never a tensor.
- INV-RUNG-02 / DR-X1-5: a state-sensitive slot refuses a subject, claim or cache-key subject without a
  `StateCheckpointRef` (`FCHEM-ID-STATE-REQUIRED`), and its cache key includes the checkpoint. `state_sensitive`
  defaults to `true`; a §8.6 class (WLF T_ref, M_c, sol fraction, aged Tg, latent fraction after partial recharge)
  cannot be registered `false`, and a state-independent slot states why (DR-X3-06).
- §54.0 rule 7: `MeasuredMiss` and `UnmeasuredKilled` are tombstones, never deleted: `VerdictHistory::remove`
  refuses every deletion and `SlotRegistry::supersedes` names a lost one. `Admitted` is not constructible before
  BD-450 (compile_fail doctest, E0599, `src/slot/verdict.rs`); no `SlotSpec` literal compiles (E0451,
  `src/slot/mod.rs`).
- INV-CLM-12 (BD-066): a `RefusalValue` has a code, a non-blank `what` and a fix with at least one step, or it does not
  construct (`RefusalDefect`). A refusal value carries no colour and no grant; a consumed denial never changes its
  code or fix. MR47: a requirement with a field-time horizon always refuses `FCHEM-DUR-SERVICE-LIFE` (no
  `ConditionalPrognosis` exists before BD-504); the screen reads the horizon clause, never the source text.
- INV-WEDGE-05 (BD-068.06): `refusal::proxy_transfer::check` publishes a formulation claim only when every citation in its
  evidence chain is an eligible formulation-level measured pair (origin `Measured`, subject the claimed design, key the
  claimed property, not a refusal form). Eligibility is read from the cited claim, never from a gate's label; gate
  results on the `provenance` side are never read as evidence. KILL-WEDGE-14 is measured only on a journey whose data
  declares a flagship; this crate holds no journey or flagship identifier (INV-WEDGE-01).

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-CLM-RAW-COLOR` | a `Verified` or `Validated` colour reaches `EstimatedDeclaration::new` or a decode (G-CLM-02) | declare `Estimated`; seek authority through `fchem-admit` (K-VER, K-OBS, K-PROMO, §7.1) |
| `FCHEM-CLM-FLIP-UNCALIBRATED` | `flip_prob` without a receipt for the edit class, or not one per pair; any decoded flip probabilities | omit flip probabilities, or calibrate them for that edit class on a held-out record |
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | an `Estimated` declaration with an unusable estimator identity or a NaN or negative dispersion (A6) | name the estimator and state a non-negative dispersion, or `+inf` |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | malformed claim bytes: non-canonical, a `Measured` origin without the ingest capability, an undeclared `Computed`/`Calibrated` record, an asserted rung | supply the encoder's bytes; re-ingest observations through BD-151 |
| `FCHEM-ID-STATE-REQUIRED` | a state-sensitive slot's subject, claim or cache key lacks a `StateCheckpointRef`; a §8.6 class registered `state_sensitive = false`; a state-independent slot without its reason (`FCHEM-RUNG-STATE-REQUIRED` parses to this code) | evaluate at a realized checkpoint; register the slot state-sensitive |
| `FCHEM-RUNG-SLOT-SEMANTICS` | a slot fill whose semantics or quantity kind differ from the slot's; a tensor component that is a tensor; a diffusivity whose dependence lacks T, c or state | fill with equal semantics, or through a registered §12.3 conversion (BD-350) |
| `FCHEM-CLM-NO-ADMISSION` | an `admitted` slot verdict in registry data before BD-450 | record `pending` or `seed-prior-only` |
| `FCHEM-DUR-SERVICE-LIFE` [402] | `mr47::screen`: a requirement asking a service-life or field-time statement (horizon over time, never, time to event, years, months); returned as a `RefusalValue`, not a `Refusal` (BD-066.03) | the measurement plan in the value's `fix`; a duty bound only through DUR4 (§9.6) |
| `FCHEM-DUR-BELOW-TESTED-T` | `mr47::screen`: no field-time horizon, but a use temperature below the lowest tested temperature (C042; OPEN-OWN-12) | measurements at that temperature |
| `FCHEM-CLM-PROXY-TRANSFER` | `refusal::proxy_transfer::check`: a formulation claim whose evidence chain holds no independently eligible formulation-level measured pair (only gate results of any class or label, model outputs, other formulations' or properties' measurements; an empty chain), or that cites such a claim beside an eligible pair (INV-WEDGE-05); on a journey declaring a flagship, KILL-WEDGE-14 fires with the §51.1 fallback | cite a `Measured` claim of this design and key; keep gate results in gate/provenance records |
| `FCHEM-CLM-GATE-AS-EVIDENCE` | `refusal::proxy_transfer::check`: a formulation output citing a gate result as evidence beside an eligible measured pair (§29.6); no kill event | cite only the measured pair; move the gate result to `provenance` |

Slot data that is malformed (a bad `SlotId`, registry syntax, an unknown key or table, a duplicate `SlotId` or
provider, an unresolved consumer, a claim subject that is not the slot subject) refuses with the codec's
`FCHEM-ID-COMPOSITION-UNCLOSED`; no §29.6 code names it.

BD-066 construction defects are not catalogue codes: a refusal value without its `what` or `fix` is a
`RefusalDefect` (INV-CLM-12), a malformed requirement file a `RequirementError`, a malformed register list a
`RegisterError`, and an unresolvable plan a list of `PlanDefect`s.

Not raised yet (owners): the rest of the §29.6 CLM authority row (`-NO-ADMISSION` beyond the BD-048 slot-verdict
case above, `-SELECTION-NOT-COVERED` at `grant()`, ...: BD-050, BD-450) and CLM use row (`-PERMISSION-EXCEEDED`, `-NO-IMPLICATION`: BD-450;
`-UNIT-SENSITIVITY`: BD-452; `-AMBIGUITY-UNDECLARED` with `fchem-arena`; `-NO-MONOTONE-MAP` at rank use).
A form that cannot survive composition becomes `Prior` (§6.7), not a refusal.

## Determinism class

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

Rows follow §45.5 (CG5-01) as text until BD-604's typed properties land. Portability is the ISA the tests ran on.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `ClaimOrigin::{class, is_measured, encode, decode}`, `IngestCapability::{measured, decode_origin}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `EditClassId::{parse, as_str}`, `Prob::new`, `OrdinalForm::new` and accessors, `FchemCode::parse`, `ClaimForm::{name, edit_class, encode, decode}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `EstimatedDeclaration::{new, colour, estimator, dispersion, encode, decode}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `ChemClaim::{computed, calibrated, accessors, rung, id, encode, decode}`, `IngestCapability::{measured_claim, decode_claim}`, `ClaimKey::new` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `compose`, `ChemClaim::as_input`, `CompositionInput` accessors (numerical kind, rung, form, origin, domain) | ExactValue (ordered lattices) | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `compose`: the composite's Estimated dispersion | EmpiricalEstimate (fs-evidence's IEEE-754 sum of declared dispersions) | EmpiricalBenchmark (upstream's) | cross-isa (as fs-evidence declares: Deterministic; fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |
| `ClaimValue` for `f64` (exact bits) and `Rational`; `refs::*::{from_full_bytes, display}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `SlotId::parse`, `SlotSemantics::{to_text, parse_text}` and the record constructors, `AdmissionVerdict`, `VerdictHistory` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `SlotRegistry::{load_str, load_default, shared, to_text, digest, supersedes}` (order-independent canonical text) | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `SlotClaim::{new, id}`, `SlotCacheKey::new`, `SlotValue` (`ClaimValue`: kind name and exact bits) | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `refusal::requirement::Requirement::{parse, render}` and accessors, `ProtocolId::parse` (exact rationals, no float) | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `refusal::mr47::{screen, decide}`, `RefusalBuilder::build`, `RefusalValue::{render, consume_denial}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `refusal::mr47::refused_claim` (BLAKE3 identities of canonical text; `NoClaim` numerics) | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `refusal::plan_assembly::{assemble, residual}` (exact rational cost sums), `EvidenceActionPlan::{render, cited}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `refusal::resolvable::{check, ProtocolRegister::parse}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `refusal::proxy_transfer::{check, MeasuredCitation::of, FormulationClaim::canonical_text}`, `KillStatus::{measured, of_run, encode, json, parse}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |

## Cancellation behavior

Synchronous kernels; no runtime, I/O or detached work. No async operation exists yet.

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root; no `allow(unsafe_code)` in first-party source. Trusted boundary: the
standard library, `fchem-elements`, and the pinned FrankenSim crates `fs-evidence` (with its closure), `fs-blake3` and
`fs-qty` at rev `dca8bbb841e4f1303660983800cd6b8f6343fa16`; no FFI.

## Feature flags

None. The colour seal, the ingest capability and every refusal cannot be disabled.

Test-only addition (BD-050): `admission-fixtures`, enabled only by `fchem-admit`'s dev-dependency, compiles
`IngestCapability::issue_for_admission_fixtures` so its K-OBS refusal fixtures can hold `Measured` claims; no
production build enables it and it disables no seal or refusal.

## Conformance tests

Each row names its gate, planted defect and the planted and honest tests as `<file>::<test fn>` (a `#[test]`), or a
bare source file holding a `compile_fail` doctest. `tests/contract_readback.rs` fails if a live row is missing or
names a test that does not exist (§48.2). Gate ids are BD-505's; no `GateKind` is declared here.

| Gate | Planted defect | Planted tests | Honest tests |
|---|---|---|---|
| G-CLM-02 | caller-minted `Color::Validated` / `Verified` at every boundary (A-2; RISK-02) | `tests/g_clm_02.rs::g_clm_02_every_boundary_refuses_raw_colour_and_estimated_crosses_unchanged`, `src/claim/mod.rs::g_clm_02_capability_boundaries_refuse_raw_colour`, `src/claim/declaration.rs` | `tests/g_clm_02.rs::boundary_list_matches_the_public_operations`, `src/claim/declaration.rs::new_admits_exactly_estimated_and_refuses_verified_and_validated` |
| G-CLM-03 | strongest-input rule on numerical kind, colour or ER rung; Computed ancestry yielding Measured; class-blind INV-CLM-05 receipt check | `src/claim/properties.rs::g_clm_03_planted_strongest_input_and_computed_to_measured_fail`, `src/claim/properties.rs::inv_clm_05_property_over_1e5_ordinals_and_planted_class_blind_receipt_check` | `src/claim/properties.rs::g_clm_03_claim_dag_arm_over_1e5_dags`, `src/claim/properties.rs::g_clm_03_core_lattice_arm_over_1e5_dags` |
| Metamorphic weakening | a rule that drops floor inputs (strengthens after one input weakens) | `src/claim/properties.rs::metamorphic_planted_strengthening_rule_is_caught` | `src/claim/properties.rs::metamorphic_weakening_one_input_never_strengthens_its_axis` |
| NL-01 | a `Measured` origin built outside the ingest capability or read from bytes | `src/origin.rs`, `src/origin.rs::measured_bytes_refuse_without_the_ingest_capability` | `src/origin.rs::every_origin_and_model_source_variant_round_trips_byte_identically` |
| NL-06 | an undeclared `Computed` claim; an asserted rung | `src/claim/mod.rs`, `src/claim/mod.rs::decode_refuses_undeclared_records_asserted_rungs_and_raw_colours` | `src/claim/mod.rs::rung_is_derived_none_n_e0_and_copying_fields_moves_no_authority` |
| INV-CLM-05 | `flip_prob` without a receipt for its edit class | `src/form.rs`, `src/form.rs::ordinal_constructor_inv_clm_05_both_arms` | `src/form.rs::ordinal_constructor_inv_clm_05_both_arms` |
| G-VV-CGX-06 | PD-49 arm 1: a state-sensitive slot with a `None` subject (BD-048); arm 2 (a grant no input supports) is BD-450's and the M1 activation over rung crates BD-136's | `tests/cgx_06_pd49_arm1.rs::pd_49_arm_1_state_sensitive_slot_with_none_subject_refuses`, `src/slot/claim.rs::state_sensitive_slot_refuses_a_missing_checkpoint` | `tests/cgx_06_pd49_arm1.rs::pd_49_arm_1_honest_subject_with_checkpoint_passes`, `tests/cgx_06_pd49_arm1.rs::pd_49_arm_1_refuses_exactly_when_the_checkpoint_is_missing` |
| INV-RUNG-50 types | an equal-unit fill with unequal semantics or kind; a tensor of tensors; D(T) only | `src/slot/claim.rs::unequal_semantics_kind_or_subject_refuse`, `src/slot/semantics.rs::records_refuse_what_section_12_2_forbids_and_keep_one_canonical_text`, `src/slot/semantics.rs` | `src/slot/claim.rs::honest_fills_pass`, `src/slot/properties.rs::slot_semantics_and_ids_round_trip_canonically` |
| INV-RUNG-02 cache key | a formulation-level key for a state-sensitive slot | `src/slot/properties.rs::state_sensitive_cache_keys_never_collide_across_checkpoints` | `src/slot/claim.rs::cache_key_binds_the_checkpoint_only_where_state_matters` |
| Slot registry | a §8.6 slot registered state-independent; a duplicate `SlotId`; an unresolved consumer; a file-order digest | `src/slot/registry.rs::section_8_6_classes_default_state_sensitive_and_refuse_false`, `src/slot/registry.rs::malformed_registries_refuse_with_their_codes`, `src/slot/mod.rs` | `src/slot/registry.rs::default_registry_loads_resolves_and_round_trips`, `src/slot/properties.rs::registry_digest_is_order_independent_and_state_sensitivity_defaults_true` |
| Verdict tombstones | a deleted tombstone; `Admitted` before BD-450 | `src/slot/verdict.rs::removing_a_tombstone_is_refused_and_supersession_keeps_it`, `src/slot/registry.rs::supersession_keeps_every_earlier_history_and_tombstone`, `src/slot/verdict.rs` | `src/slot/properties.rs::verdict_histories_are_append_only_and_keep_tombstones`, `src/slot/verdict.rs::each_constructible_variant_round_trips_and_admitted_refuses` |
| MR47 refusal | §39.11's variant not refused; a refusal value without its `what` or `fix` (INV-CLM-12) | `tests/mr47_refusal.rs::a_value_without_what_or_fix_is_rejected_at_construction`, `src/refusal/value.rs::a_value_without_what_or_fix_or_with_an_empty_fix_does_not_construct` | `tests/mr47_refusal.rs::the_section_39_11_variant_refuses_service_life`, `tests/mr47_refusal.rs::the_product_question_refuses_service_life_with_a_typed_value`, `tests/mr47_refusal.rs::random_field_time_requirements_always_refuse_never_a_number` |
| Resolvable fix | a plan citing an unregistered id, a step without a cost range, no contingencies or residual, a missing control arm, a plan claiming "resolves" | `tests/evidence_action_plan.rs::the_check_rejects_each_malformed_plan_and_accepts_the_assembled_one`, `tests/evidence_action_plan.rs::random_registered_subsets_pass_and_an_unregistered_id_always_fails` | `tests/evidence_action_plan.rs::the_product_questions_plan_cites_the_ids_in_order_and_names_the_owner_inputs` |
| MR47 rephrasing | a rephrasing that drops the field-time horizon or changes the code | `tests/mr47_rephrasing.rs::a_rephrasing_that_drops_the_field_time_horizon_fails_the_relation` | `tests/mr47_rephrasing.rs::every_rephrasing_refuses_with_the_same_code_and_protocol_set` |
| INV-WEDGE-05 / KILL-WEDGE-14 | a flagship formulation claim citing only proxies (each named class, unlabelled, an unknown class, a gate labelled as a measured pair, non-formulation claims, an empty chain); a non-flagship control | `src/refusal/proxy_transfer.rs::kill_wedge_14_planted_flagship_proxy_only_claims_refuse_and_fire`, `src/refusal/proxy_transfer.rs::kill_wedge_14_non_flagship_proxy_only_control_refuses_without_kill` | `src/refusal/proxy_transfer.rs::kill_wedge_14_honest_measured_pair_only_claim_passes`, `src/refusal/proxy_transfer.rs::kill_status_records_three_fields_and_rejects_a_merged_status`, `src/refusal/proxy_transfer.rs::gate_citation_properties_over_seeded_claims` |
| FCHEM-CLM-GATE-AS-EVIDENCE | a gate result cited as formulation evidence beside an eligible measured pair | `src/refusal/proxy_transfer.rs::gate_as_evidence_planted_mixed_output_refuses_without_kill` | `src/refusal/proxy_transfer.rs::kill_wedge_14_honest_measured_pair_only_claim_passes`, `src/refusal/proxy_transfer.rs::gate_citation_properties_over_seeded_claims` |

Arms not live here: G-CLM-02's PD-54 positive-literal lint (`xtask check-color`, BD-023, unbuilt); G-CLM-03's grant
arms (BD-450) and NL-70 (BD-459, M2). Registry `gate_evidence` for `fchem-claims.json` (BD-059/BD-063/BD-075) is not
written: no such registry exists yet. Gates owned here, live later:

| Owned gate | Planted defect | Live (bead) |
|---|---|---|
| G-VV-CGX-06 slot handoff | PD-49 (`None` subject, BD-048); unsupported grant (BD-450) | M0 arms; M1 over rung crates (BD-136) |
| G-CLM-70 operation-grant semantics | PD-171 | M0 (BD-450) |
| G-RUNG-06 per-slot admission | slot grant without its risk contract | each slot, from M1 |
| G-CLM-06 truthful fixes; G-CLM-73 joint uncertainty | PD-187; PD-173, PD-174 | M1 (BD-502; BD-452) |
| G-CLM-71; G-CLM-72; G-CLM-80 | PD-170, PD-121; PD-172; PD-182 | M1 (BD-451)/M4; M2 (BD-459)/M4; M2 (BD-500) |
| G-VV-CG5-01; G-VV-CGO-01 | PD-39; PD-60 | M0, every crate |

## No-claim boundaries

This crate carries colour but cannot raise it: it never mints `Verified` (model-free enclosures, `fchem-admit` from
M0) or `Validated` (deny-all until a `ReceiptStore` and an independent acquisition commitment exist; ADR-004 amended;
§7.1). A declared `Estimated` dispersion is the producer's statement, not a calibrated error. ER-E0 records that a
claim is estimated and unscored, never that it is accurate; ER-E1 and ER-V are unreachable at M0. A `Computed` claim is
never an observation, and no composite inherits authority, grants or an observation. Provider maturity is the
caller's statement until `capability-maturity.json` exists (§6.6). Grants, endpoint validation, joint
uncertainty budgets, validity-domain intersection and the §45.5 composite properties are later beads'.

BD-048's slot types decide nothing: no slot carries a grant, no provider is `Admitted` before BD-450 (its current
verdict is `Pending`, `SeedPriorOnly` or a tombstone), and a `SlotClaim` proves neither that its provider is admitted
nor that its value is right. The consumer catalogue is declared data checked against the pinned FrankenSim source by
review, not by reading it. A checkpoint is not yet checked to belong to a specimen of the subject's design
(fchem-specimen has no such accessor).

BD-066's refusal says nothing about service life: it records that a question was refused with a typed code and a
plan whose form checks against a register list. The screen reads the requirement's horizon clause, never its source
text, so a file written with the wrong horizon is screened as written. The register list is a transcription of
§23.3 (BD-086.07's `protocol.check` supersedes it at M1), the plan's costs are illustrative (C091 gives no model), and
`discrimination` is never estimated before BD-502 (M1) and the observability report (M2). This crate cannot ask
`fchem-admit` (which depends on it); the journey adapter asks and records the denial (fchem-vv, BD-066.07).

BD-068.06's proxy-transfer check is refusal machinery: it says nothing about any formulation's performance, and a
publishable claim's measured pair is not shown to be right. A `Specimen`-subject measurement is not traced to its
design here (no fchem-specimen accessor), so it is refused as not formulation-level. A fired KILL-WEDGE-14 is the
refusal plus the `KillStatus` record a caller logs: the kill register, the ledger and `gate_evidence` need BD-063, and
the G-GYM-15 passport audit over receipts is BD-100's (M1).
