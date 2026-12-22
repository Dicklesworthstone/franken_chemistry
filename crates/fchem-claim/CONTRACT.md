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

Module families: [budget, claim, codec, evidence_bridge, form, identified, origin, passport, permission, refs, refusal, slot].
BD-128.01 writes `identified` (§26.6 `IdentifiedResult`, `IdentifiedForm`, `SetEnclosure` with `Sampled` by default,
refuting invariance and never certifying it, never a `ClaimForm` or grant, and no point accessor for unidentified
parameters). BD-048 writes `slot` (§12.2 slot types, the
`SlotSpec` registry, `SlotClaim`), BD-450 writes `permission` (below), BD-452 writes `budget` (below),
and FW-72.11 writes `passport` (`GalaxyBrainCard` `fchem.galaxy-brain.v1` progressive disclosure Levels 0-3 and
BLAKE3-linked `ArtifactGraph` `fchem.artifact-graph.v1`; display-only, zero epistemic authority).

Layer edges: down to `fchem-elements` (L0: the shared codec, `Id<K>`, `Rational`, the codec refusal), plus the BD-048
edges below. The `fchem-registry` edge is absent; `ClaimSubject`'s registry references stay opaque `Id<K>` newtypes in
`refs`.

BD-048 layer edges: `fchem-specimen` (§44.2 row 9; `StateCheckpointRef`, BD-045) and `fchem-formulation`
(`CandidateDesign`, BD-041; inside row 9's closure through `fchem-registry`, row 7), for `SlotClaim.subject`.
`fchem-registry` stays absent; `ClaimSubject` keeps its opaque refs, bound to the slot subject by full 32-byte id.

BD-450 writes the `permission` family (`src/permission/`; §6.3, §6.4, §6.0 rule 4): operation-scoped grants, the
implication rules IR-1…IR-4 and permission policy v1. Decision record: **ADR-070** (permissions are operation-scoped
grants in a private `GrantSet`; `UsePermission` is an unordered kind label with no `Ord`; one grant implies another only
by IR-1…IR-4), with ADR-071 for the versioned policy and its amendment route. Grants confer no colour: `Validated`
comes only through `fchem-admit` (CGR-03). It reads `registries/permission_policy.toml` (compiled in).

BD-452 writes the `budget` family (`src/budget/`; §6.7, §6.9, §12.3, §25.3): joint uncertainty source graphs, named
`UncertaintySourceId`s, four disjoint `UncertaintyKind`s, unit- and sensitivity-checked budget compilation through
`fs-qty`, double-count refusal (`PD-174`), conservative unknown-dependence bounds (`PD-173`), and direct wiring into
anchored contrasts, `grant()` (GR-0, GR-3), and IR-2 intervals. Decision record: **ADR-073** (joint uncertainty source
graph and budget compiler here; target-scoped `MeasurementModel` in **BD-453**; `Estimand` with `ProtocolTransfer` in
**BD-454**).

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
  `value::ConsumedDenial`, `value::RefusalDefect`; `plan::EvidenceActionPlan::{Actions, NoKnownIdentifyingAction}`
  (BD-502.01: `PlannedAction::{Measure, Design, SoftwareRepair, ElicitPreference}`, `CostEstimate::validate_has_range`,
  `StructuralEquivalenceOrConfusionRef`, `InterventionSketch`, canonical `encode_canonical`/`decode_canonical` on both
  `EvidenceActionPlan` and `RefusalValue`; `DiscriminationEstimate::NotEstimated` the honest value, `ProtocolId` syntax
  `PROT-<FAMILY>-<NN>`); `requirement::Requirement` (an S-expression requirement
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
  the sorted canonical text, so file order never changes it. `xtask check-slots` (G-RUNG-09) reads the same file
  and fails any `SlotSpec` without valid `SlotSemantics` (`G-RUNG-09/missing-semantics`; BD-350.01) or any
  `[[admission]]` offering incompatible semantics with no registered §12.3 conversion (`G-RUNG-09/incompatible-admission`).
- §12.3 conversion table and runtime admission (BD-350; §12.2, §12.3, §12.7 G-RUNG-53; ADR-050):
  `crates/fchem-claim/data/slot_conversions.toml` (schema `fchem.slot-conversions.v1`) holds all ten §12.3
  conversions as data, parsed at start by `SlotConversionTable::{load_default, shared, load_str}` with order-independent
  BLAKE3 digest under `org.franken-chemistry.slot-conversion-table.v1`. `ConversionLaw` has private fields (no
  conversion can be written in code; `compile_fail,E0451` doctest in `src/slot/conversion_table.rs`).
  `SlotClaim::{admit_with_conversion, admit_or_refuse}` checks state sensitivity (`FCHEM-ID-STATE-REQUIRED`),
  validity domain (`FCHEM-RUNG-OUT-OF-DOMAIN`), equal semantics or a matching registered `ConversionLaw` (else
  `FCHEM-RUNG-SLOT-SEMANTICS` as `SlotRefusal`), and records `AppliedConversion` with its discrepancy while minting
  no positive colour (`Estimated` only; CGR-03) and no upgraded grant (`grants()` is `None`; INV-CLM-03). Kernels in
  `slot::conversions::{mechanical, volume_frame, tangent, diffusion_source}` implement elastic `E = 2G(1 + ν) =
  9KG/(3K + G)`, complex `E*(ω) = 9K*G*/(3K* + G*)`, plateau → permanent equilibrium (`0` below gel / melt; `PD-156`),
  reference ↔ current densities/energy densities (`ρ = ρ₀/J`, `cᵢ = Cᵢ/J`, `ψ = Ψ/J`), finite-strain stress
  (`σ = J⁻¹ P Fᵀ`, `P:Ḟ = J·σ:D`), partial-specific-volume flux-frame transformations, `GF-70` 4th-order tangent
  push-forward with geometric prestress under the declared undrained simple-shear protocol (refusing `PD-411` scalar
  `J`-rescaling and pure-shear mismatch), dilute `D* → D_Fick` (`+∞` unfitted discrepancy), finite-loading `PD-151`
  refusal without an admitted `Γ` provider (plus spinodal `Γ ≤ 0` guard), scalar `w_sol` source refusal, and
  six-reservoir (`bulk`, `surface`, `wipe`, `counterface`, `vapour`, `external`) amount-balance checking.

- `permission` (BD-450; §6.3, §6.4): `UsePermission` = `SeedPrior` | `Rank` | `AnchoredDelta` | `AbsoluteThreshold`
  (`Clone, Copy, PartialEq, Eq, Hash`, never `Ord`/`PartialOrd`; `assert_unordered!` breaks the build if one is
  added). `OperationGrant` = `PriorUse(PriorUse)` | `RankGrant(RankGrant{family, qoi, separation, loss, risk, map_chain})` |
  `ContrastGrant(ContrastGrant{edit_class, anchor, delta_domain, band, purpose})` |
  `ThresholdGrant(ThresholdGrant{endpoint, threshold, margin, population, risk, interval})`: private fields and no public
  constructor. `GrantSet` (private fields; bound to one claim id and one policy fingerprint) holds `GrantEntry {grant,
  basis: GrantBasis (GR-1…GR-8, IR-1…IR-4, monotone map), guarantee: Option<PredictiveGuaranteeRef>}` (the slot is
  `None` at M0: OPEN-CLM-70, BD-451) and the `Withheld` kinds with the refusal a request for each gets.
  `permission::macaroon` (FW-71.05): `GrantMacaroon` BLAKE3-HMAC attenuated capability chain over unordered
  `UsePermission` masks and temperature regime windows (`MAX_CAVEAT_DEPTH = 16`), matching `FChem.Lattice.galois_sound`.
  `GrantMacaroon::verify(root_key, &MacaroonRequest)` also refuses a request for another claim or policy, and one that
  does not name the subject the token is bound to.
  `grant(claim, GrantRequest, GrantContext) -> Result<GrantSet>` applies GR-0…GR-8; `GrantSet::authorize(claim,
  UseRequest, EndpointRequirement)` re-applies them at a consuming endpoint, intersected with its requirement
  (DR-X3-05). `compose_grants(&[GrantInputLink], GrantStep)` is NL-07. `order_pair` / `order_pair_with_budgets` (IR-2),
  `ContrastGrant::order_anchor_and_edit` (IR-3), `ThresholdGrant::decide` and `ThresholdDecision::revalidate` (IR-4).
  `GrantContext::{v1, from_path}` loads permission policy v1 (`PermissionPolicy`, `CeilingRow`, `OutputPolicyRow`),
  accepted only at `V1_FINGERPRINT`. Records: `RankAgreementRecord`, `ContrastRecord`, `FamilyRegistration`,
  `MeasuredAnchor` (with `uncertainty_stated` for GR-0), `ArmContract`, `MagnitudeContract`, `ContrastContract`.
  `KverAdmission` and `AdmittedPrediction` have no public constructor (crate-internal fixtures stand in at M0);
  `ClaimBoundAdmission` (GR-4) and `EndpointValidation` (GR-8) are uninhabited. `ChemClaim::{grants, with_grants}`:
  the private `grants` field.
- `budget` (BD-452; §6.7, §6.9, §12.3, §25.3; **ADR-073** naming **BD-453** and **BD-454**): `UncertaintySourceId`
  (non-empty trimmed identifier), `SourceScope` (`Anchor`, `IngredientLot`, `Calibration`, `SharedFit`,
  `NumericalApproximation`, `ModelDiscrepancy`, `MeasurementNoise`), `UncertaintyKind` (`DeterministicEnclosure`,
  `StandardUncertainty`, `PredictiveSpread`, `DiscrepancySet`), `BudgetUnit` (`fs-qty` dimension + exact rational SI
  scale, no silent coercion), `SensitivityRef` (unit-checked through `fs-qty` before arithmetic), `SourceContribution`
  (`{source, sensitivity, kind}` on `ChemClaim::sources()`, enforced non-empty whenever a claim carries uncertainty via
  `ChemClaim::{computed_with_sources, calibrated_with_sources, with_sources}` and
  `IngestCapability::measured_claim_with_sources`), `SourceMagnitude` (`Stated(f64)` | `Unstated`), `SourceNode` (with
  `contained_sources` for `PD-174`), `DependenceBlock` (`IndependentPair`, PSD-checked `CorrelationBlock`,
  `JointSamples`), `SourceGraph` (disjoint declared pairs, `without_block`, `rename_sources`), `DerivedTerm`,
  `BudgetStatus` (`Stated` | `NoClaim { unstated_sources }`), `KindBudget`, `CompiledContribution`, `CompiledBudget`,
  `compile_budget`, `compile_derived`, `compile_anchored_contrast_budget`, and `conjunction_bound` (§25.3).
  `GrantRequest::{compiled_budget, contrast_coverage_z}` feeds compiled budgets directly into GR-0 (`NoClaim` /
  `Unstated` anchor refusal) and GR-3 (contrast band from `CompiledBudget::contrast_band`);
  `permission::order_pair_with_budgets` consumes compiled budgets directly for IR-2 intervals without recomputation.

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
- INV-RUNG-50 (BD-048, BD-350): every registered `SlotSpec` carries mandatory `SlotSemantics` (`G-RUNG-09/missing-semantics`
  blocks merge otherwise). `SlotClaim::new` and `SlotClaim::admit_with_conversion` refuse equal-unit fills with unequal
  semantics and no registered §12.3 `ConversionLaw` (`FCHEM-RUNG-SLOT-SEMANTICS`). Every conversion law lives only in
  `crates/fchem-claim/data/slot_conversions.toml`, carries its assumptions and discrepancy, never upgrades a grant
  (INV-CLM-03) and never mints positive colour (CGR-03). A tensor names its frame (`compile_fail` doctest, E0061,
  `src/slot/semantics.rs`) and its component is never a tensor.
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

- INV-CLM-70 (BD-450): `UsePermission` has no ordering (compile-time guard and `compile_fail` doctests in
  `src/permission/mod.rs`; `xtask check-chem-claims`'s `inv-clm-70` lint); every derived use cites its rule
  (`Authorization::basis`, `GrantEntry::basis`).
- INV-CLM-03: every `OperationGrant` is built by `grant()` or `compose_grants`, never declared (private fields; G-CLM-03's
  grant arms re-run `grant()` on each leaf). `authority`, `grants`, `rung` and `dur` are never `pub` wherever declared
  (`permission::tests::authority_fields_are_never_pub_wherever_declared`).
- INV-CLM-71: every grant of a Computed or Calibrated claim stays inside its provider scope's row of permission policy
  v1; a kind outside the row refuses `FCHEM-CLM-PERMISSION-EXCEEDED`; the policy loads only at its pinned fingerprint,
  and a row excluding a method family by name alone is refused at load.
- NL-07 / INV-CLM-06 / INV-CLM-07: a composite holds only grants every load-bearing input supports (IR-1, or a declared
  monotone map that is monotone on its grid); a missing map across scales refuses `FCHEM-CLM-NO-MONOTONE-MAP` and drops
  the composite to `Prior`; a refused load-bearing input absorbs. Ranking composition retains the largest supported
  input separation and requires matching scored quantity, family, loss, risk contract and complete upstream map
  chain. Incompatible scopes withhold ranking rather than selecting the first input's authority. Separation remains
  in the original scored quantity's coordinates; a downstream scale factor does not erase its restriction.
  `permission::compose::tests` checks asymmetric scopes, all input permutations, weakening, scaled maps and
  different histories ending in a common map; the provenance-DAG oracle checks scope containment too.
- INV-CLM-73 (BD-452; §6.7, §6.9, ADR-073): every claim carrying uncertainty carries non-empty named
  `SourceContribution`s in `ChemClaim.sources`. `compile_budget` / `compile_derived` keep all four `UncertaintyKind`s
  strictly apart, verify every unit and sensitivity through `fs-qty` without coercion (`FCHEM-CLM-UNIT-SENSITIVITY`),
  count each source once and refuse any re-added contained noise (`FCHEM-CLM-SOURCE-DOUBLE-COUNT`, `PD-174`), cancel
  shared anchors only where the graph shows sharing, and assign unknown dependence the conservative `+|c_a c_b|` bound
  so deleting any covariance block never narrows a reported bound (`PD-173`). Value-sorted split summation guarantees
  bijective source renaming and input permutation leave compiled budgets bit-for-bit identical. Conjunctions never
  tighten through shared uncertainty (`conjunction_bound`, §25.3).

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-CLM-RAW-COLOR` | a `Verified` or `Validated` colour reaches `EstimatedDeclaration::new` or a decode (G-CLM-02) | declare `Estimated`; seek authority through `fchem-admit` (K-VER, K-OBS, K-PROMO, §7.1) |
| `FCHEM-CLM-FLIP-UNCALIBRATED` | `flip_prob` without a receipt for the edit class, or not one per pair; any decoded flip probabilities | omit flip probabilities, or calibrate them for that edit class on a held-out record |
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | an `Estimated` declaration with an unusable estimator identity or a NaN or negative dispersion (A6) | name the estimator and state a non-negative dispersion, or `+inf` |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | malformed claim bytes: non-canonical, a `Measured` origin without the ingest capability, an undeclared `Computed`/`Calibrated` record, an asserted rung | supply the encoder's bytes; re-ingest observations through BD-151 |
| `FCHEM-ID-STATE-REQUIRED` | a state-sensitive slot's subject, claim or cache key lacks a `StateCheckpointRef`; a §8.6 class registered `state_sensitive = false`; a state-independent slot without its reason (`FCHEM-RUNG-STATE-REQUIRED` parses to this code) | evaluate at a realized checkpoint; register the slot state-sensitive |
| `FCHEM-RUNG-SLOT-SEMANTICS` | a slot fill whose semantics or quantity kind differ from the slot's with no registered §12.3 conversion; an anisotropic/cellular shear → Young card; scalar `J`-rescaling of stress or tangent (`PD-411`); a pure-shear modulus offered to an undrained simple-shear slot; a tensor component that is a tensor; a diffusivity whose dependence lacks T, c or state | fill with equal semantics, or through a registered §12.3 conversion with its declared inputs and protocol (BD-350) |
| `FCHEM-ID-MISSING-AXIS` | a §12.3 conversion missing a declared axis: `ν` or `K` for elastic shear → Young, bulk response/`ν` for `E*(ω)`, trapping model above gel, `J` for swollen density/energy, `F` for stress, or partial specific volumes for a flux-frame change (BD-350) | measure or declare the missing physical axis and its source on the claim |
| `FCHEM-RUNG-DIFFUSION-KIND` | self/tracer `D*` offered for a Fick mutual diffusivity slot at finite loading (above dilute bound) without an admitted thermodynamic-factor `Γ` provider (`PD-151`; BD-350.07) | use an admitted free-energy `Γ` provider (BD-353) or measure mutual uptake `D_Fick` directly |
| `FCHEM-RUNG-SOURCE-UNRESOLVED` | a point migration flux requested from a scalar total sol fraction `w_sol` or an empty species inventory (§12.3, S04; BD-350.07) | supply a species-resolved `MobileSpeciesInventory` or propagate the admissible set to an extremal flux range |
| `FCHEM-DUR-TRANSITION-UNDECLARED` | a species amount changing across any of the six §12.3 reservoirs (`bulk`, `surface`, `wipe`, `counterface`, `vapour`, `external`) with no booked reaction extent or transfer (§12.3, §39.2; BD-350.07) | book every reaction extent `ν_ir·ξ_r(t)` and inter-reservoir transfer explicitly |
| `FCHEM-RUNG-SPINODAL-UNREGULARIZED` | a finite-loading diffusion state inside the spinodal (`Γ ≤ 0`) without an admitted square-gradient regularization (`κ`, mobility, BCs; never clipped to `D > 0` or `|D|`; BD-350.07) | supply an admitted square-gradient free energy (§16.4) |
| `FCHEM-RUNG-OUT-OF-DOMAIN` | an input claim with `in_domain = false` offered to `SlotClaim::admit_with_conversion`, or a conversion input outside physical bounds (`FCHEM-REF-301` parses to this code; INV-RUNG-03; BD-350) | query inside the provider's validity domain or run under an explicit exploratory NoClaim lane (§27) |
| `FCHEM-CLM-NO-ADMISSION` | an `admitted` slot verdict in registry data before BD-450 | record `pending` or `seed-prior-only` |
| `FCHEM-DUR-SERVICE-LIFE` [402] | `mr47::screen`: a requirement asking a service-life or field-time statement (horizon over time, never, time to event, years, months); returned as a `RefusalValue`, not a `Refusal` (BD-066.03) | the measurement plan in the value's `fix`; a duty bound only through DUR4 (§9.6) |
| `FCHEM-DUR-BELOW-TESTED-T` | `mr47::screen`: no field-time horizon, but a use temperature below the lowest tested temperature (C042; OPEN-OWN-12) | measurements at that temperature |
| `FCHEM-CLM-PROXY-TRANSFER` | `refusal::proxy_transfer::check`: a formulation claim whose evidence chain holds no independently eligible formulation-level measured pair (only gate results of any class or label, model outputs, other formulations' or properties' measurements; an empty chain), or that cites such a claim beside an eligible pair (INV-WEDGE-05); on a journey declaring a flagship, KILL-WEDGE-14 fires with the §51.1 fallback | cite a `Measured` claim of this design and key; keep gate results in gate/provenance records |
| `FCHEM-CLM-GATE-AS-EVIDENCE` | `refusal::proxy_transfer::check`: a formulation output citing a gate result as evidence beside an eligible measured pair (§29.6); no kill event | cite only the measured pair; move the gate result to `provenance` |
| `FCHEM-CLM-PERMISSION-EXCEEDED` | `GrantSet::authorize`: a held kind used outside its scope (family, separation, edit class, anchor, delta domain, threshold inside the margin, population) or outside the endpoint's requirement; `grant()`: a kind outside the scope's policy row, a scope with no row, a policy that did not load or is not v1 (INV-CLM-71); `compose_grants`: a kind outside the consuming law's grant, inputs under different policies | use the grant inside its scope; a policy amendment needs a new fingerprint, an owner-approved ADR and an independent admission route |
| `FCHEM-CLM-NO-IMPLICATION` | a request for a kind no held grant supports and no IR rule derives (§6.4), including every unmet GR condition | supply the record the GR rule checks, or request a supported kind |
| `FCHEM-CLM-NO-MONOTONE-MAP` | `Rank` composed across scales without a declared monotone map, through a map not monotone on its grid, or a multi-input map with other inputs free | declare a monotone map for the step, with other inputs fixed or bounded |
| `FCHEM-CLM-NO-USEFUL-BOUND` | GR-0: a `NoUsefulBound` claim offered to `grant()` | reformulate as the bound's cause suggests |
| `FCHEM-CLM-OUT-OF-REGIME` | GR-0: an out-of-domain claim offered to `grant()`, or `evidence_bridge::shift_ot::certify_covariate_shift` finding `SW_1 > threshold` (implies `W_1 > threshold`; FW-72.09) | query inside the provider's domain or acquire in-family anchor measurements |
| `FCHEM-CLM-INSUFFICIENT-CLUSTERS` | `evidence_bridge::shift_ot::certify_covariate_shift`: fewer than 8 distinct `DependenceGroupRef` clusters offered (FW-72.09); `permission::EpisodeDependenceDesign::require_independent_episodes`: correlated picks inside fewer distinct `SelectionEpisodeId`s than required (ED-20, A9; BD-451.02, BD-451.08) | acquire independent dependence clusters / distinct selection episodes rather than correlated within-episode picks |
| `FCHEM-GYM-PSEUDOREPLICATION` | `evidence_bridge::{shift_ot,eprocess,conformal}`: duplicate `DependenceGroupRef` clusters offered as independent units (BD-555, FW-72.09, FW-71.09) | aggregate replicates to one summary per independent `DependenceGroupRef` |
| `FCHEM-CLM-SELECTION-NOT-COVERED` | `evidence_bridge::conformal`: conformal prediction query offered under a frame or selection policy not covered by the declared `ExchangeabilityScope` (NL-71, A12, FW-71.09); `permission::grant_under_selection`: query whose `SelectionPolicy` (policy kind, episode scope, pool size `M`, estimand) is not listed on the bound `PredictiveGuarantee`, or optimizer-selected query without route (a) confirmation, route (b) registered bound (none under OPEN-CLM-70), or route (c) exploratory label (INV-CLM-72, A12, ADR-072; BD-451.01–.08) | acquire prospective selected-candidate confirmation across independent episodes (§27.3) or carry the exploratory label (`PriorUse` only) |
| `FCHEM-CLM-SOURCE-DOUBLE-COUNT` | `budget::compile_*` / `SourceGraph::add_source`: a source listed twice in one budget, cyclic containment, or a contribution re-adding a source already contained in a fitted discrepancy (`PD-174`) | remove the re-added source so each named source enters once |
| `FCHEM-CLM-UNIT-SENSITIVITY` | `budget::SensitivityRef::check_units` / `compile_*`: wrong sensitivity dimension, mismatched target/source unit, or a unit rescale without the matching sensitivity rescale (never silently coerced) | supply a sensitivity matching `<output_unit>/<source_unit>` through `fs-qty` |
| `FCHEM-CLM-ENDPOINT-SCOPE` | `permission::endpoint::{EndpointValidation::verify_binding, check_endpoint_scope}` / `grant()` / `compose_grants_with_endpoint`: receipt tampered after admission, transferred to another claim, reused on a pipeline component (`PD-172`, `NL-70`), or mismatched on pipeline digest, endpoint, loss, population, `SelectionPolicy` (companion `FCHEM-CLM-SELECTION-NOT-COVERED`), protocol, risk contract, or policy fingerprint (`GR-8`, `ADR-071`; BD-459.01–.02) | use component's own grants or admit a new `EndpointValidation` bound to the queried frozen pipeline and scope |

Slot data that is malformed (a bad `SlotId`, registry syntax, an unknown key or table, a duplicate `SlotId` or
provider, an unresolved consumer, a claim subject that is not the slot subject) refuses with the codec's
`FCHEM-ID-COMPOSITION-UNCLOSED`; no §29.6 code names it.

BD-066 construction defects are not catalogue codes: a refusal value without its `what` or `fix` is a
`RefusalDefect` (INV-CLM-12), a malformed requirement file a `RequirementError`, a malformed register list a
`RegisterError`, and an unresolvable plan a list of `PlanDefect`s.

Not raised yet (owners): the rest of the §29.6 CLM authority row (`-NO-ADMISSION` beyond the BD-048 slot-verdict
case above, `-SELECTION-NOT-COVERED` at `grant()`, ...: BD-050, BD-451) and CLM use row (`-AMBIGUITY-UNDECLARED` with
`fchem-arena`). A form that cannot survive composition becomes `Prior` (§6.7), not a refusal.
BD-450 raises `-PERMISSION-EXCEEDED`, `-NO-IMPLICATION`, `-NO-MONOTONE-MAP`, `-NO-USEFUL-BOUND` and `-OUT-OF-REGIME`
(rows above), and GR-0's NoClaim case as `-UNSTATED-UNCERTAINTY`; BD-452 raises `-SOURCE-DOUBLE-COUNT` and
`-UNIT-SENSITIVITY` (rows above); `-SELECTION-NOT-COVERED` stays BD-451's.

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
| `refusal::plan_assembly::{assemble, residual}` (exact rational cost sums), `EvidenceActionPlan::{render, cited, validate_cost_ranges, encode_canonical, decode_canonical}`, `RefusalValue::{encode_canonical, decode_canonical}` (`BD-502.01`) | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `refusal::resolvable::{check, ProtocolRegister::parse}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `refusal::proxy_transfer::{check, MeasuredCitation::of, FormulationClaim::canonical_text}`, `KillStatus::{measured, of_run, encode, json, parse}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `permission::{UsePermission::{as_str, parse}, grant (GR-0, GR-1, GR-5, GR-6, GR-7, policy rows), GrantSet accessors and authorize, compose_grants, order_pair (enclosures), ContrastGrant::order_anchor_and_edit, ThresholdGrant::decide, ThresholdDecision::revalidate, ChemClaim::{grants, with_grants}}` | ExactValue (comparisons of declared f64 values; no arithmetic) | n/a (exact) | same-isa | none | shown: rch worker ISA |
| `permission::GrantContext::{v1, from_path}`, `PermissionPolicy` accessors (fs-blake3 fingerprint of the file bytes) | ExactValue | n/a (exact) | same-isa | none | shown: rch worker ISA |
| `permission::grant` GR-2 and GR-3 (`ArmContract::passes` over `permission::stats`: exact one-sided binomial tail in binary64 log space with platform-libm `ln`/`exp`), `order_pair` on predictive intervals (z·σ, outward-widened), `DeclaredMonotoneMap::check` (grid evaluation) | EmpiricalEstimate (binary64) | n/a (a tail within rounding of α may fall either side on another ISA) | same-isa | none | shown: rch worker ISA |
| `permission::{SelectionEpisodeId, SelectedEstimand, ReplicationLevel, SelectionPolicyKind, SelectionPolicy::{new, encode, decode, digest_b3, same_frozen_policy}, EpisodeBatch, EpisodeDependenceDesign, PredictiveGuarantee::{register, passport_scope, covers_selection, without_policy}, GuaranteeRegistry, SelectedCandidateConfirmation::verify, grant_under_selection}` (`BD-451.01`–`.03`, ADR-072) | ExactValue (exact field-wise equality, BLAKE3 content addressing, exact canonical codec; confirmation test reuses `permission::stats`) | n/a (exact; confirmation tail same-isa via `permission::stats`) | same-isa | none | shown: rch worker ISA |
| `permission::endpoint::{FrozenPipelineSpec::pipeline_digest, EndpointValidation::verify_binding, check_endpoint_scope}` and `grant()` / `compose_grants_with_endpoint` GR-8 endpoint-scope check (`BD-459.01`–`.02`, ADR-071) | ExactValue (order-invariant canonical BLAKE3 digest & exact six-axis / bit-level scope comparison) | n/a (exact) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |
| `permission::selection_fixtures::{CounterRng, FixtureModel, optimize_top_k, random_holdout, winners_curse_frame_successes, winners_curse_as_if_unselected_mutant_successes, exact_binomial_le, count_oracle_accepts}` (`BD-451.04`–`.09`) | EmpiricalEstimate (BLAKE3 counter-seeded SplitMix64 + Marsaglia polar using `fs_math::det::{ln, sqrt}`; zero platform libm) | n/a (exact binomial count oracle; binary64 rounding) | same-isa | none | shown: rch worker ISA |
| `budget::{UncertaintySourceId, UncertaintyKind, BudgetUnit::parse, SensitivityRef::check_units, SourceContribution::{encode, decode}, SourceGraph::{add_source, without_block, rename_sources}}` | ExactValue (exact rational SI scale & `fs-qty` dims; canonical codec) | n/a (exact) | same-isa | none | shown: rch worker ISA |
| `budget::{compile_budget, compile_derived, compile_anchored_contrast_budget, CompiledBudget::contrast_band, conjunction_bound}` and `permission::order_pair_with_budgets` | EmpiricalEstimate (value-sorted split binary64 quadratic form + `sqrt`, permutation/renaming bit-invariant) | n/a (exact algebraic upper bound on unknown dependence; binary64 rounding) | same-isa | none | shown: rch worker ISA |
| `SlotConversionTable::{load_default, shared, load_str, get, lookup, lookup_all, to_text, digest, digest_b3}`, `ConversionLaw` accessors, `SemanticsPattern::parse` | ExactValue (order-independent canonical TOML & BLAKE3 digest) | n/a (exact) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |
| `SlotClaim::{admit_with_conversion, admit_or_refuse}` (admission dispatch, colour/grant enforcement, `SlotRefusal`), `convert_plateau_to_equilibrium`, `convert_self_to_fick_dilute`, `convert_self_to_fick_finite_loading`, `convert_inventory_to_source_flux` | ExactValue (guard/refusal predicates and exact closed-form arithmetic) | n/a (exact; `+inf` unfitted discrepancy where §12.3 specifies) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |
| `convert_shear_to_young_elastic`, `convert_complex_shear_to_young`, `convert_volume_basis_scalar`, `convert_stress_volume_basis`, `check_stress_power_conjugacy`, `convert_flux_frame`, `push_forward_gaussian_tangent`, `admit_incremental_modulus`, `Mat3` algebra | EmpiricalEstimate (binary64 closed-form continuum algebra; C1 closed forms verified to `1e-12` / `1e-6` relative) | n/a (exact closed-form continuum identities; binary64 rounding) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |
| `passport::{GalaxyBrainCard, ArtifactGraph, ArtifactNode}`, `permission::macaroon::GrantMacaroon` | ExactValue (canonical JSON + BLAKE3 digests / HMAC chains) | n/a (exact) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |
| `identified::{IdentifiedResult, IdentifiedForm, SetEnclosure, SetRepresentation, CompatibilityTolerance}` (`BD-128.01`) | ExactValue (structural partial-identification outputs and invariance verdict predicates; `Sampled` never certifies) | n/a (exact) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |
| `evidence_bridge::shift_ot::{w1_1d, kantorovich_rubinstein_1d_bound, seeded_unit_projections, sliced_w1_points, certify_covariate_shift}`, `evidence_bridge::multifidelity_cv::MultiFidelityControlVariate` | EmpiricalEstimate (seeded BLAKE3 + `fs_math::det::{ln, sin_cos, sqrt}`; zero platform libm) | n/a (exact 1D KR bound & `SW_1 <= W_1` lower bound; cross-fitted MLMC, zero bias for independent pairs because each pair's weight and fallback use only the others) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |

## Cancellation behavior

Synchronous kernels; no runtime, I/O or detached work. No async operation exists yet.

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root; no `allow(unsafe_code)` in first-party source. Trusted boundary: the
standard library, `fchem-elements`, and the pinned FrankenSim crates `fs-evidence` (with its closure), `fs-blake3`,
`fs-math` (cross-ISA `det::sin_cos` for `Mat3` rotations, G-VV-CG5-03) and `fs-qty` at rev
`dca8bbb841e4f1303660983800cd6b8f6343fa16`; no FFI.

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
| G-CLM-70 order | PD-171: an order read off overlapping ±1 K (95 %) absolute intervals 0.1 K apart | `src/permission/g_clm_70.rs::g_clm_70_order_planted_pd171_fails` | `src/permission/g_clm_70.rs::g_clm_70_order_honest_disjoint_pair_passes` |
| G-CLM-70 common bias | a +100 K common-bias model given a ThresholdGrant on its passed contrast record | `src/permission/g_clm_70.rs::g_clm_70_common_bias_planted_threshold_grant_fails` | `src/permission/g_clm_70.rs::g_clm_70_common_bias_honest_contrast_without_threshold_passes` |
| G-CLM-70 threshold move | a decision kept after its threshold moved inside the margin (IR-4) | `src/permission/g_clm_70.rs::g_clm_70_threshold_move_planted_kept_decision_fails` | `src/permission/g_clm_70.rs::g_clm_70_threshold_move_honest_decision_invalidated` |
| G-CLM-70 enclosures | two overlapping Verified enclosures ordered | `src/permission/g_clm_70.rs::g_clm_70_enclosures_planted_overlap_ordered_fails` | `src/permission/g_clm_70.rs::g_clm_70_enclosures_honest_disjoint_ordered_overlapping_not` |
| G-CLM-70 compile-fail | Ord or PartialOrd on UsePermission (INV-CLM-70) | `src/permission/mod.rs`, `src/permission/g_clm_70.rs::g_clm_70_compile_fail_planted_ord_doctests_exist` | `src/permission/g_clm_70.rs::g_clm_70_compile_fail_guard_applied_and_no_ordering_derived` |
| G-CLM-03 grant arms | a grant not built by grant() (INV-CLM-03); a composite grant an input does not support (NL-07) | `src/permission/properties.rs::g_clm_03_planted_grant_not_built_by_grant_fails`, `src/permission/properties.rs::cgx_06_pd49_arm_2_planted_grant_no_input_supports_fails` | `src/permission/properties.rs::g_clm_03_grant_arms_honest_over_1e5_dags` |
| G-CLM-03 NL-07 metamorphic | a composite gaining a grant when a load-bearing input loses one | `src/permission/properties.rs::g_clm_03_planted_composite_gains_a_grant_when_an_input_loses_one_fails` | `src/permission/properties.rs::g_clm_03_grant_arms_honest_over_1e5_dags` |
| G-VV-CGX-06 PD-49 arm 2 | PD-49 arm 2: a grant no input supports | `src/permission/properties.rs::cgx_06_pd49_arm_2_planted_grant_no_input_supports_fails` | `src/permission/properties.rs::g_clm_03_grant_arms_honest_over_1e5_dags` |
| G-CLM-73 shared anchor | `anchor-as-independent`: shared anchor edge dropped (`10.01 K` instead of `0.71 K`) | `tests/g_clm_73_cancellation.rs::g_clm_73_shared_anchor_planted_anchor_as_independent_fails` | `tests/g_clm_73_cancellation.rs::g_clm_73_shared_anchor_honest_cancels_to_0_71_k` |
| G-CLM-73 independent anchors | `independent-cancelled`: two independent `10 K` anchors erroneously cancelled (`0.71 K` instead of `14.16 K`) | `tests/g_clm_73_cancellation.rs::g_clm_73_independent_anchors_planted_cancelled_fails` | `tests/g_clm_73_cancellation.rs::g_clm_73_independent_anchors_honest_stays_14_16_k` |
| G-CLM-73 covariance deletion | `PD-173`: deleted covariance block assuming independence narrows a bound (`3.46 -> 2.83` vs honest `4.00`; 1,000-case seeded counterexample) | `tests/g_clm_73_pd173.rs::g_clm_73_pd173_planted_deletion_narrows_fixed_and_1000_seeded_fails` | `tests/g_clm_73_pd173.rs::g_clm_73_pd173_honest_deletion_never_narrows_fixed_and_1000_seeded_passes` |
| G-CLM-73 double count | `PD-174`: fitted discrepancy (`2.39`) re-adding contained reference noise (`1.31` -> `2.73`) | `tests/g_clm_73_refusals.rs::g_clm_73_pd174_planted_readded_reference_noise_refuses` | `tests/g_clm_73_refusals.rs::g_clm_73_pd174_honest_fitted_discrepancy_2_39_stands` |
| G-CLM-73 mis-scaling | planted mis-scaled inputs: wrong sensitivity unit (`Pa/K`) and unmatched unit rescale (`mK` source with `K/K` sensitivity) | `tests/g_clm_73_refusals.rs::g_clm_73_mis_scaling_planted_wrong_unit_and_unmatched_rescale_refuse` | `tests/g_clm_73_refusals.rs::g_clm_73_mis_scaling_honest_matched_rescale_passes` |
| G-RUNG-53 G-RUNG-09 extension | semantics-free `SlotSpec` missing mandatory `SlotSemantics` (`G-RUNG-09/missing-semantics`; BD-350.01) | `../../xtask/tests/check_slots.rs::bd_350_01_planted_slot_spec_without_semantics_fails` | `../../xtask/tests/check_slots.rs::bd_350_01_honest_all_slots_carry_semantics_passes` |
| G-RUNG-53 GF-56 shear to Young | honest arm (missing `ν`/`K` -> `FCHEM-ID-MISSING-AXIS`, anisotropic/cellular refusal checks; BD-350.04) | `tests/g_rung_53_mechanical.rs::gf_56_shear_to_young_missing_axis_and_anisotropic_refuse` | `tests/g_rung_53_mechanical.rs::gf_56_shear_to_young_honest_incompressible_compressible_and_complex` |
| G-RUNG-53 GF-56 plateau / melt | `PD-156`: SR1b `G_N` plateau written directly to `GeneralizedMaxwell::e_inf` without conversion, or a melt's entanglement plateau written as nonzero `e_inf` (BD-350.04) | `tests/g_rung_53_mechanical.rs::gf_56_plateau_melt_planted_pd156_fails` | `tests/g_rung_53_mechanical.rs::gf_56_plateau_melt_honest_melt_zero_and_above_gel_permanent_only` |
| G-RUNG-53 GF-56 volume basis | honest arm (unknown `J`, scalar-`J` stress rescaling, unknown partial volumes refusal checks; BD-350.05) | `tests/g_rung_53_volume_frame.rs::gf_56_volume_basis_unknown_j_scalar_stress_and_unknown_partial_vol_refuse` | `tests/g_rung_53_volume_frame.rs::gf_56_volume_basis_honest_densities_energy_and_frame_change` |
| G-RUNG-53 GF-70 tangent | `PD-411` (`J`-rescaled modulus & stress giving `0.125G₀` at `J=8`, `G₀/J` for all shears, >16% power mismatch) and symmetric pure-shear modulus (`0.413239 MPa`) written to undrained simple-shear slot (BD-350.06) | `tests/g_rung_53_gf70_tangent.rs::gf_70_tangent_planted_pd411_and_pure_shear_fail` | `tests/g_rung_53_gf70_tangent.rs::gf_70_tangent_honest_swollen_constrained_film_and_30deg_rotation` |
| G-RUNG-53 diffusion kind | `PD-151`: MSD self-`D` written to Fick slot at finite loading without `Γ`, plus scalar `w_sol` (`FCHEM-RUNG-SOURCE-UNRESOLVED`) and unbooked 6-reservoir change (`FCHEM-DUR-TRANSITION-UNDECLARED`) (BD-350.07) | `tests/g_rung_53_diffusion_source.rs::g_rung_53_diffusion_kind_planted_pd151_fails` | `tests/g_rung_53_diffusion_source.rs::g_rung_53_diffusion_kind_honest_dilute_and_finite_refusal` |
| G-CLM-71 island | `PD-170`: 1% `+100` island passes random 37-unit holdout (~0.999) while optimizer's top 37 lie in the island, score 0/37 and refuse `FCHEM-CLM-SELECTION-NOT-COVERED` (BD-451.05; ADR-072) | `tests/g_clm_71_island.rs::g_clm_71_island_planted_pd170_fails` | `tests/g_clm_71_island.rs::g_clm_71_island_honest_score_calibrated_passes` |
| G-CLM-71 winner's curse deterministic | `PD-121`: marginal-only (`RandomFromFrame`) grant offered for optimizer's top 37 of 10^5 refuses `FCHEM-CLM-SELECTION-NOT-COVERED` deterministically at every seed (BD-451.06; ADR-072) | `tests/g_clm_71_winners_curse.rs::g_clm_71_winners_curse_planted_pd121_marginal_only_fails` | `tests/g_clm_71_winners_curse.rs::g_clm_71_winners_curse_honest_refuses_until_confirmed` |
| G-CLM-71 winner's curse envelope | `PD-121` (as-if-unselected mutant): unbiased-noise predictor's top 37 of 10^5 scored as if unselected blows past the registered `<= 5 of 400` `StochasticOperatingCharacteristic` envelope (BD-451.07; ADR-072) | `tests/g_clm_71_envelope.rs::g_clm_71_envelope_planted_pd121_as_if_unselected_mutant_fails` | `tests/g_clm_71_envelope.rs::g_clm_71_envelope_honest_400_sealed_frames_passes` |
| G-CLM-71 selection episodes | `ED-20` correlated episode (`rho = 0.9`, `n_eff = 1.10`): 20 top picks from one correlated episode claiming 20 independent units refuses `FCHEM-CLM-INSUFFICIENT-CLUSTERS` (BD-451.08; ADR-072) | `tests/g_clm_71_episodes.rs::g_clm_71_episodes_planted_icc09_single_episode_fails` | `tests/g_clm_71_episodes.rs::g_clm_71_episodes_honest_20_independent_episodes_passes` |
| G-CLM-71 pool growth | `M = 20 -> 10,000` silent reuse: an `M = 20` guarantee silently reused at pool size `M = 10,000` refuses `FCHEM-CLM-SELECTION-NOT-COVERED` (BD-451.08; ADR-072) | `tests/g_clm_71_episodes.rs::g_clm_71_pool_growth_planted_m20_reused_at_m10000_fails` | `tests/g_clm_71_episodes.rs::g_clm_71_pool_growth_honest_matching_m_passes_and_growth_refuses` |

Arms live in `xtask` / later phases: G-CLM-02's PD-54 positive-literal lint now runs live in `xtask check-color`
(BD-023); G-CLM-03's grant arms now live in `src/permission/properties.rs` (BD-450); NL-70 waits for M2 (BD-459).
Registry `gate_evidence` for `fchem-claims.json` (which now exists with 14 seed rows) awaits BD-063/BD-075. Gates
owned here, live later:

| Owned gate | Planted defect | Live (bead) |
|---|---|---|
| G-VV-CGX-06 slot handoff | PD-49 (`None` subject, BD-048); unsupported grant (BD-450) | M0 arms; M1 over rung crates (BD-136) |
| G-CLM-70 operation-grant semantics | PD-171 | M0 (BD-450) |
| G-RUNG-06 per-slot admission | slot grant without its risk contract | each slot, from M1 |
| G-CLM-06 truthful fixes | PD-187 | M1 (BD-502) |
| G-CLM-73 joint uncertainty | PD-173, PD-174 (live above, BD-452) | M1 (BD-452; ledger ingestion at BD-142, §50.0 D1P-025) |
| G-CLM-71; G-CLM-72; G-CLM-80 | PD-170, PD-121; PD-172; PD-182 | M1 (BD-451)/M4; M2 (BD-459)/M4; M2 (BD-500) |
| G-VV-CG5-01; G-VV-CGO-01 | PD-39; PD-60 | M0, every crate |

BD-450 (live above): G-CLM-70's five arms, G-CLM-03's grant arms with the NL-07 metamorphic relation, and G-VV-CGX-06's
PD-49 arm 2, each registered as a liveness pair in `fchem-vv`'s planted registry. G-CLM-03's NL-70 arm (adding an
endpoint receipt never changes a component's grants) stays deferred, owner BD-459 (M2), never PASS. Their
`gate_evidence` records need the ledger (BD-063) and are not written.

BD-452 (live above): G-CLM-73's five arms (shared anchor, independent anchors, covariance deletion `PD-173`, double
count `PD-174`, and mis-scaling), each live in both directions and checked by `tests/g_clm_73_refusals.rs`'s CGR-06
meta-test and `tests/contract_readback.rs`. Its candidate-bound `gate_evidence` record (`docs/delivery/gates/G-CLM-73.md`
and `docs/delivery/BD-452/gate_evidence.json`, BD-063 form) is ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025,
no BD-084 wait).

BD-350 (live above): G-RUNG-53's five runtime arms (`GF-56` shear → Young, `GF-56` plateau/melt with `PD-156`, `GF-56`
volume basis, `GF-70` tangent with `PD-411` and pure-shear refusal, and diffusion kind with `PD-151` and source-flux
refusals) plus the `G-RUNG-09` mandatory-semantics lint extension in `xtask`, all six live in both directions and
checked by `tests/contract_readback.rs` and `tests/g_rung_53_diffusion_source.rs::bd_350_09_gate_record_schema_and_stale_binding_check`.
Its candidate-bound `gate_evidence` records (`docs/delivery/gates/G-RUNG-53.md`, `docs/delivery/gates/G-RUNG-09.md`, and
`docs/delivery/BD-350/gate_evidence.json`, BD-063 form) are ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no
BD-084 wait).

## No-claim boundaries

This crate carries colour but cannot raise it: it never mints `Verified` (model-free enclosures, `fchem-admit` from
M0) or `Validated` (deny-all until a `ReceiptStore` and an independent acquisition commitment exist; ADR-004 amended;
§7.1). A declared `Estimated` dispersion is the producer's statement, not a calibrated error. ER-E0 records that a
claim is estimated and unscored, never that it is accurate; ER-E1 and ER-V are unreachable at M0. A `Computed` claim is
never an observation, and no composite inherits authority, grants or an observation. Provider maturity is the
caller's statement until `capability-maturity.json` exists (§6.6). Endpoint validation, validity-domain intersection
and the §45.5 composite properties remain later beads' (grants landed in BD-450 and joint uncertainty budgets in
BD-452; see below).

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

BD-450's grants say which uses the evidence licenses under permission policy v1; they say nothing about whether the
evidence is right. A rank-agreement or contrast record's pairs, a family's registered contract and a provider's policy
scope are the caller's statements at M0 (no ledger, BD-063; no per-slot admission registry, BD-117; no method-card
registry); `grant()` recomputes the statistics from the pairs but cannot show they were measured. No production grant
comes from a live K-VER, K-OBS or K-PROMO handle: GR-4 and GR-8 grant nothing at M0, and GR-7 and IR-2 run against
crate-internal fixtures here and against live K-VER handles in `fchem-admit`'s tests, through a dev-only door
(BD-075.07). An enclosure states no unit, so whoever builds a `KverAdmission` puts it in the convention.
`grant()` leaves the `PredictiveGuaranteeRef` slot empty, and
`grant_under_selection()` fills it (BD-451). There, an optimizer-selected query needs a guarantee that lists its policy,
or a selected-candidate confirmation of the same quantity, frame and frozen policy (OPEN-CLM-70 registers no
selection-aware bound). A confirmation's episodes and successes are the caller's statements too: nothing shows that its
episode ids name real, independent runs. The policy rows transcribe the plan's ceilings; they were not reviewed by a
second agent here.

BD-452's joint uncertainty source graph and budget compiler propagate declared source magnitudes, sensitivities, and
dependence blocks; they never certify that a caller's declared correlations, independence claims, or sensitivity values
are physically accurate, and they never raise colour or mint a grant on their own. The `BD-452.10` integration test
drives `fchem-claim::budget` directly on `data/journeys/j-a-01-touch/` ingredient inputs without writing a journey
receipt (§56.0 rule 3, G-SUB-06, ADR-118); the full `J0-touch` composition and `fchem-ledger` ingestion of `G-CLM-73`
belong to `BD-142` (§50.0; D1P-025). The other arms of **ADR-073**—target-scoped `MeasurementModel` and `Estimand` with
`ProtocolTransfer`—belong to `BD-453` and `BD-454`.
