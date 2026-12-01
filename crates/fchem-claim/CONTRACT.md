# fchem-claim

## Purpose and layer

L1, M0 row, crate 15 of §44.2 (Assayer, WP-05; BD-046, BD-047). The claim and colour core: origin × form over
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
At M0 `identified`, `passport`, `permission` and `slot` are not yet written (BD-048, BD-450 and later).

Layer edges: down to `fchem-elements` (L0: the shared codec, `Id<K>`, `Rational`, the codec refusal). The planned
`fchem-registry` and `fchem-specimen` edges are absent because those crates do not exist; their references are
opaque `Id<K>` newtypes in `refs`, replaced by the owners' types when they land.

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

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-CLM-RAW-COLOR` | a `Verified` or `Validated` colour reaches `EstimatedDeclaration::new` or a decode (G-CLM-02) | declare `Estimated`; seek authority through `fchem-admit` (K-VER, K-OBS, K-PROMO, §7.1) |
| `FCHEM-CLM-FLIP-UNCALIBRATED` | `flip_prob` without a receipt for the edit class, or not one per pair; any decoded flip probabilities | omit flip probabilities, or calibrate them for that edit class on a held-out record |
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | an `Estimated` declaration with an unusable estimator identity or a NaN or negative dispersion (A6) | name the estimator and state a non-negative dispersion, or `+inf` |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | malformed claim bytes: non-canonical, a `Measured` origin without the ingest capability, an undeclared `Computed`/`Calibrated` record, an asserted rung | supply the encoder's bytes; re-ingest observations through BD-151 |

Not raised yet (owners): the rest of the §29.6 CLM authority row (`-NO-ADMISSION`, `-SELECTION-NOT-COVERED` at
`grant()`, ...: BD-050, BD-450) and CLM use row (`-PERMISSION-EXCEEDED`, `-NO-IMPLICATION`: BD-450;
`-UNIT-SENSITIVITY`: BD-452; `-AMBIGUITY-UNDECLARED` with `fchem-arena`; `-NO-MONOTONE-MAP` at rank use).
A form that cannot survive composition becomes `Prior` (§6.7), not a refusal.

## Determinism class

Rows follow §45.5 (CG5-01) as text until BD-604's typed properties land. Portability is the ISA the tests ran on.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `ClaimOrigin::{class, is_measured, encode, decode}`, `IngestCapability::{measured, decode_origin}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `EditClassId::{parse, as_str}`, `Prob::new`, `OrdinalForm::new` and accessors, `FchemCode::parse`, `ClaimForm::{name, edit_class, encode, decode}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `EstimatedDeclaration::{new, colour, estimator, dispersion, encode, decode}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `ChemClaim::{computed, calibrated, accessors, rung, id, encode, decode}`, `IngestCapability::{measured_claim, decode_claim}`, `ClaimKey::new` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `compose`, `ChemClaim::as_input`, `CompositionInput` accessors (numerical kind, rung, form, origin, domain) | ExactValue (ordered lattices) | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `compose`: the composite's Estimated dispersion | EmpiricalEstimate (fs-evidence's IEEE-754 sum of declared dispersions) | EmpiricalBenchmark (upstream's) | as fs-evidence declares | none | shown: rch worker ISA |
| `ClaimValue` for `f64` (exact bits) and `Rational`; `refs::*::{from_full_bytes, display}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |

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
caller's statement until `capability-maturity.json` exists (§6.6). Grants, `SlotClaim`, endpoint validation, joint
uncertainty budgets, validity-domain intersection and the §45.5 composite properties are later beads'.
