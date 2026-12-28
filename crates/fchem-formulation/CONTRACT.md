# fchem-formulation

## Purpose and layer

L1, schedule row M0 (BD-040, BD-041; ADR-006, ADR-016; material split with `fchem-registry`). Charter
(`registries/loc_budget.toml`): exact simplex `FormulationSpec`, `ProcessRoute`, `CandidateDesign`, formulator-native
kinds and water-aware equivalent compilation.

Partial executable foundation for BD-041 (§31): compile commanded compositions and
water-aware polyurethane equivalents. This is arithmetic infrastructure for the
stoichiometry stage of J0-network and the two illustrative §31 recipes. It does not
complete BD-041 or confer physical authority.

Journey step served: J0-network stoichiometry stage (J-B-01, `stoichiometry`).

Module families: [basis, design, equivalents, formulation, pu, recipe, refusal, route, simplex, units].

Each family is a module of that name under `src/` (`recipe` is a directory: `mod.rs`, the `fchem.recipe.v1` reader
`file.rs` and its strict TOML-subset parser `toml.rs`); `lib.rs` re-exports the public types.

## Public types and semantics

Public input types: `QuantityInput` (with `InputKind`: command, specified, measured, illustrative, derived),
`OhNumber`, `AcidNumber`, `NcoContent`, `EquivalentWeight`, `IsocyanateIndex`, `PolyolInput`, `EquivalentInput`,
`AcidInput`, `AcidConvention`, `PuRecipe`, `AmountBasis`, `Unit`, `NamedInput`. Outputs: `ExactSimplex`,
`SimplexDerivation`, the `compile_pu` result, and `ConventionReceipt` (from `pu_convention()`).

`QuantityInput::derived` preserves the computed origin of an intermediate passed between conditional kernels.
It requires a nonempty source label and carries no observation or admission authority. A derived value does not
satisfy a measured DSC-card or measured Tg-anchor requirement; callers must retain the owning calculation and its
inputs rather than relabel its output as a measurement.

BD-041 types (§31.1–§31.6):

- `IngredientRef` (§31.1; kind `ingredient`, codec VERSION 2): `Molecule(MoleculeId)`, `Polymer(PolymerSpecId)`,
  `PcmSubassembly { core, shell, core_mass_fraction }` (built by `pcm_subassembly`, fraction in [0, 1], nesting at
  most 4) and `OpaqueGrade(OpaqueGrade { supplier, grade, spec: SpecRevisionRef { doc_hash, revision, tier } })`.
  `id`, `display`, `case`; `resolved_composition(CompositionUse)` refuses an opaque grade, or a capsule holding one,
  for element balance, group contribution and composition closure. `formulation::require_resolved` refuses an
  ensemble member. `Supplier` is a name or `NOT_NAMED_BY_SPEC`; `LicenseTier` is §33.2's four tiers. `LotReceipt`
  is a receipt with no codec: a lot never enters an ingredient identity (INV-ID-08).
- `IngredientCard { ref, roles, kinds, tier }`: `Role` (12 roles; `matrix`, tag 12, appended by BD-067 for a composite's host card), formulator-native semantic values under PU-CONV-1
  (`OhNumber`, `AcidNumber`, `NcoContent`, `EquivalentWeight`, `Density`, `CoreMassFraction`), and the exact eq/kg
  `FunctionalGroup` totals derived from them.
- `equivalents`: the `CONVENTION` text, `pu_constants()` and `conventional_weight_checks()` against the pinned
  atomic-weight pack; conversions `ew_oh`, `eq_oh`, `eq_cooh`, `ew_nco`, `eq_from_ew`, `eq_water`,
  `isocyanate_index`, `achieved_index`, `parts_to_mass`, `mass_to_parts`, `mass_ppm`, `solids_fraction`,
  `mix_ratio_by_mass`, `mix_ratio_by_volume`, `pcm_capsule_loading_feed`, `pcm_core_loading`,
  `functionality_distribution`, `functionality_number_average`, `functionality_number_from_distribution` and
  `functionality_group_weighted`, each returning a `Conversion` with its `ConversionReceipt`.
- `FormulationSpec` (`ExactRecipe` is the same type): exact commanded amounts per `Slot`, the entry basis and the
  derived `ExactSimplex` bases (`feed`, `solids`, `package:<x>`), with `BasisStep` receipts; `FormulationId` hashes
  the merged ingredient fractions on the feed basis, never batch size, entry basis or route. `RecipeDecl::from_toml`
  reads `fchem.recipe.v1`; `compile` gives a `CompiledRecipe` (cards, target index, nominal and range equivalent
  balances and the exact `PuRecipe` inputs each was compiled from (`pu_nominal`, `pu_range`; BD-065, for K-VER
  recomputation), achieved index, route, core fractions; `admitted()` is false) and `final_after_co2_rows` the §31.6
  derivation-only `FinalAfterCo2Rows`.
- `ProcessRoute`/`ProcessRouteId` (typed `Operation` steps; kind `route`) and `CandidateDesign` (formulation id,
  route id, no architecture at M0; kind `candidate`).
  Legacy routes keep schema 1, their exact bytes and IDs. `ProcessRoute::with_inputs` builds schema 2 with a
  `RouteInputs` whole-feed or explicit package-to-stream binding. `Operation::OnStream` retains the six action
  families through `StreamAction`: mixing time/rpm, wet or dry film thickness, cure/post-cure profiles, foaming
  time/absolute pressure, and cut dimensions. `EnvironmentProfile` retains every exact T/RH/time knot and its
  `Linear` or `Previous` interpolation, including the terminal setpoint. `Split` requires positive exact mass
  fractions summing to one; `Merge` consumes distinct live input streams. Output names cannot be reused.
  `validate_recipe_binding` and recipe compilation check every explicit package while retaining zero-amount slots.
  The existing composition rules still refuse a zero-only package because it has no positive simplex basis;
  named legacy mix inputs do not imply checked material-flow topology. These are commanded identities and
  conservative branch rules, not achieved-state predictions or records of observed processing.
- `RecipeDecl::bind_pu(&RecipePuContext)` compiles the original declaration and returns an immutable
  `BoundRecipePu` containing both the complete `CompiledRecipe` and `BoundPuBalance`. It retains card ranges,
  sources and labelled nominals, the original commanded amounts, and route/candidate identity. Gram recipes use
  their resolved feed total; an explicitly supplied gram total must match. Ratio recipes require an explicit
  physical batch mass. Additional participating moisture and per-slot inactivity rationales are supplied separately;
  role names alone never establish inactivity, and unsupported positive-slot chemistry refuses.
- `PuBinding` permits disjoint OH and COOH channels on one physical slot. Total active-H equivalent weight cannot
  overlap those channels, and inactive/reactive declarations cannot overlap. Internal site labels are bounded and
  collision-free; `active_h_by_slot` sums counted sites under the original physical slot names. The shared kernel
  permits up to 128 site contributions only behind validated 64-physical-slot recipe paths; raw `PuRecipe` APIs keep
  their 64-contribution limit.
- `PcmLatentBudget::joint_segment` binds a `PcmLatentSegment` to the complete parent recipe/gas/DSC budget and a
  source-labelled finite segment of `PcmJointState` inputs (escaped CO2 grams, capsule core share, J/g-core).
  `evaluate` uses one coordinate for every input and returns an exactly mass-closed article with its latent budget.
  `enclosure` returns `JointLatentEnclosure`: total J and J/g-final-article bounds, attained inner ranges,
  optimization gaps, methods, `Exact`/`Conservative` status, and a strictly positive final-mass lower bound.
  With varying article mass, each subinterval bounds `m(t) p(t) / b(t)` for affine carrier mass, payload share
  and positive basis mass. Its rational quadratic Bernstein controls are the endpoint fractions and
  `(m₀ p₁ + m₁ p₀) / (b₀ + b₁)`. Only evaluated points contribute to the attained range. If the two factors
  `m/b` and `p` move together or the middle control lies between the endpoints, one interval suffices.
  The declared segment stays separate from the unchanged parent box; it establishes neither a probability law
  nor measured covariance or coverage of other joint supports.

**Inputs.**

Exact `i128` rational commanded amounts; explicitly declared mass or pphp bases;
typed OH numbers, acid numbers, active-hydrogen equivalent weights, NCO mass percent,
and a commanded isocyanate index. Every non-command input retains a source label,
origin, and rational interval. Water is an explicit total including moisture, or an
explicit zero assumption. Its absence is refused. Acid counting uses an explicit
convention. At most 64 active-hydrogen slots and 512 bytes per label are accepted.

`additional_active_h` equivalent weights include only the functional sites the
caller declares in their source; a site must not also be entered in the OH channel.
Contribution labels must be unique across OH, equivalent-weight and acid rows.
Separate site contributions from one material need distinct explicit labels and
source-declared disjoint sites; repeated labels refuse rather than guessing intent.
This partial kernel cannot infer a hidden grade's functional-group distribution.
Masses are grams, or a pphp recipe evaluated on its 100-polyol-gram reference batch.

**Outputs.**

`ExactSimplex` validates nonnegative exact unit sums. `from_masses` and `from_pphp`
explicitly derive a commanded feed basis, retaining their inputs and exact total.
They never normalize an already-declared invalid mass fraction vector.

`compile_pu` returns OH, water, additional and acid equivalents, total counted
active-H equivalents, required NCO equivalents, NCO equivalent weight, and the
required isocyanate mass interval. Conversion receipts preserve original sourced
inputs, units, exact relations, output bounds, and the full BLAKE3 digest of the
`PU-CONV-1` conventional specification. The constants are explicitly unverified
plan conventions; this hash is not a sourced or admitted atomic-weight pack.

**Claim origin, form and permission.**

Outputs are computed conditional arithmetic records. They are not measured batch
properties, empirical prediction intervals, `Verified`, or `Validated` claims.
No admission handle or operation grant is emitted. Conditional arithmetic is not
a recipe's production qualification. The conventional constants remain the [U]
values recorded in plan §31.2. Measurements keep their declared origin in the
trace; a computed dose never becomes a measurement.

**Validity domain.**

Commanded feed recipes with declared functional-equivalent semantics, explicit
water, and the chosen acid convention. A pphp dose is numerical grams on a 100 g
polyol batch. Bounds for uncertain ingredient specifications are conditional on
the supplied intervals and convention. An exact point input is the caller's
declared point, not proof of exact physical knowledge.

## Invariants

- Checked rational arithmetic; no rounding, clipping, floating-point acceptance,
  nominal substitution, or overflow wrapping.
- Water contributes two equivalents per mole, using exactly 9.0075 g/eq.
- NCO mass percent has positive lower bound and upper bound at most 100; equivalent
  weights and total active-H equivalents have strictly positive lower bounds.
- Datasheet and measurement intervals survive conversions. Enclosures hold over
  all declared combinations and make no probabilistic independence assertion.
- The acid convention is returned, including excluded acid equivalents.
- No result or conversion receipt can be assigned admission authority through this
  API. `admitted()` always returns false.
- No unsafe code, runtime, external registry dependency, I/O, or floating arithmetic.
- Every derived basis sums to exactly one; an `f64` amount, an unquoted number or a negative amount is refused, never
  rounded or clipped (G-VV-CG0-04, G-VV-CG0-03).
- Slots with one ingredient identity merge before any fraction is taken, so a split ingredient equals the pure one
  bitwise (G-VV-CG3-07 formulation part); `FormulationId` and the index are invariant under slot order.
- A datasheet nominal is used only when labelled as one; no midpoint is ever taken. Ranges travel with every value.
- An opaque grade has an identity and no composition: nothing is inferred from a grade name.
- A route temperature is in kelvin and at least 100 K. A lower setpoint, such as 23 K for 23 °C, is refused and never
  converted.
- Explicit stream routes never silently discard speed, pressure, dimensions, interpolation or branch fractions.
  Legacy routes are never silently upgraded; schema-2 decoding rechecks stream existence and conservation.

## Error model

Every refusal is a typed error carrying one canonical code; nothing is repaired silently. When a recipe file is refused,
the reason does not repeat the code. A refusal of a value begins with the name of its slot, or with its place in the list
if the slot has no name. A temperature limit names the step of a ramp and the time of a profile.

| Code | Cause and repair |
|---|---|
| `FCHEM-ID-COMPOSITION-UNCLOSED` | Non-unit simplex, negative amount, zero denominator domain, invalid semantic range, duplicate names, invalid pphp reference or excessive slots; or a joint realization whose streams do not add up to the dispensed mass. Correct the input; no silent repair. |
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | Missing water accounting or non-command source. Provide explicit water/moisture bounds and their source, or a labelled dry assumption. |
| `FCHEM-NUM-OVERFLOW` | Checked `i128` operation is not representable. Reduce the bounded problem or supply representable exact inputs; no bigint fallback. |
| `FCHEM-ID-MISSING-AXIS` | A blank or over-long grade, supplier or revision label; a functionality distribution asked of a spec that is not a network precursor; a volume ratio without both densities at one temperature; a recipe file missing a required key; a `final-after-co2` row without its capsule, isocyanate or feed basis. State the missing value. |
| `FCHEM-ID-UNKNOWN-COMPOSITION` | A composition-dependent operation on an opaque grade (or a capsule holding one), or an ensemble member offered as a resolved composition. Supply the composition, or keep the grade opaque and use measured cards. |
| `FCHEM-DATA-MARGINAL-COMPOSITION` | Separate bounds on single fractions offered where one joint realization is needed. Bind the streams to one joint support and read every share from the same realization. |
| `FCHEM-DATA-COMPOSITION-ENCLOSURE` | The `final-after-co2` denominator is not strictly positive (CO2 loss at or above the feed), or a coupled enclosure has invalid physical endpoints or a subdivision count outside 1..=65,536; or a joint realization has a stream that can be negative, a total not proved positive, an unsupported point or law, a linear program asked for on a fraction that is not certified affine, or a record that does not replay. Supply a strictly positive denominator throughout a valid support and a bounded solve. |
| `FCHEM-GYM-WITNESS-SCOPE` | Linear feasibility/impossibility certificate (`simplex::feasibility`) queried with a blank declared scope label, empty/oversized slot list, or mismatched constraint vector dimensions. Declare the exact recipe family scope and matching slots. |
| `FCHEM-IO-*` | A recipe file's SMILES refused by `fchem-molgraph`; its code passes through unchanged. Correct the SMILES. |

## Determinism class

Every operation below is integer-only checked rational arithmetic, so its value does not depend on the ISA by
construction (the earlier table's "C0, exact, cross-ISA"). Replay has been shown only on x86-64 Linux (the rch
workers), so the declared replay scope is `same-isa` until a second-ISA run exists (OPEN-SUB-102).

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| Semantic input constructors and exact simplex validation | `ExactValue` | n/a (exact) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| Commanded mass/pphp basis conversion | `ExactValue` | n/a (exact) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| PU equivalent and dosage compilation (sorted ingredient reductions) | `ExactValue` (interval endpoints exact) | n/a (exact) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| Conversion convention digest (full upstream `fs-blake3` domain-separated identity) | `ExactValue` | n/a (exact) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| `IngredientRef::id`, `display`, `case`, `pcm_subassembly`, `resolved_composition`, its codec; `OpaqueGrade::new`; `SpecRevisionRef::new`; `Supplier::named`; `LicenseTier`; `formulation::require_resolved`; `parse_linear_flory_schulz_polymer`; `parse_canonical_molecule_smiles` | `ExactValue` | n/a (exact) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| `IngredientCard::new` and its lookups; `pu_constants`, `conventional_weight_checks` | `ExactValue` | n/a (exact) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| `equivalents` conversions (each input occurs once, so the interval is the exact range) | `ExactValue` (interval endpoints exact) | n/a (exact) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| `RecipeDecl::from_toml`, `FormulationSpec::from_amounts`, `basis`, `ingredient_fractions`, `id`, `ProcessRoute`, `CandidateDesign` ids | `ExactValue` | n/a (exact) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| `ProcessRoute::with_inputs`, `validate_recipe_binding`, schema-2 codec; `EnvironmentProfile` constructors | `ExactValue` (commanded topology and setpoints only) | n/a (exact) | `same-isa` | `none` | x86-64 Linux |
| `RecipeDecl::compile` range balance and achieved-index range; `final_after_co2_rows` | `CertifiedEnclosure` | `Proof` (checked rational interval arithmetic encloses every combination; may be wider than the attainable range) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| `compile_bound_pu`, `FoamGasSupport`, `FoamComposition`, `PcmLatentBudget`, `CoupledMassFraction` | `CertifiedEnclosure` | `Proof` (exact rational monotone-extrema and subdivision enclosures) | `same-isa` | `none` | x86-64 Linux (rch workers) |
| `WeighedFeed::achieved_pu_index`, `WeighedPuIndex::index_at` | `CertifiedEnclosure` | `Proof` (monotone site, assay and reading bounds, positive active-H denominator and linear-fractional extrema at the four shared calibration corners) | `same-isa` | `none` | x86-64 Linux |
| `RealizedComposition::bind`, `from_foam`, `enclose_with`, its record codec | `CertifiedEnclosure`; `evaluate` is `ExactValue` | `Proof` (corners of a multilinear fraction, weak duality, or cells bounded at their corners; see the joint realization section) | `same-isa` | `none` (a `JointLaw` keeps the draws it was given and samples nothing) | x86-64 Linux (rch workers) |
| `RecipeDecl::bind_pu` | `CertifiedEnclosure` (conditional on the retained assay and moisture declarations) | `Proof` (exact batch scaling and the shared bound-PU kernel; original commands and full input ranges retained) | `same-isa` | `none` | x86-64 Linux |
| `PcmLatentSegment::evaluate` | `ExactValue` (conditional on one declared segment coordinate) | n/a (exact) | `same-isa` | `none` | x86-64 Linux |
| `PcmLatentSegment::enclosure`; `CoupledMassFraction` constant-denominator quadratic path | `CertifiedEnclosure` | `Proof` (affine positive-denominator minimum; exact rational stationary-point extrema or interval subdivision, with residual gap) | `same-isa` | `none` | x86-64 Linux |

## Cancellation behavior

Synchronous, bounded kernels with no runtime and no I/O. Inputs are capped (64 raw active-hydrogen contributions,
or up to 128 disjoint contributions behind validated 64-physical-slot recipes; 512 bytes per label), so every call
finishes in bounded time; there is nothing to cancel mid-operation. A recipe document is capped at
256 KiB, a recipe at 64 slots and a capsule at nesting depth 4.
Legacy routes retain their 64-operation bound. Stream-bound routes allow at most 256 operations, 256 distinct
stream names, 64 inputs or outputs per branch rule, and 256 knots per environment profile.
Joint PCM segment enclosures permit at most 65,536 subdivisions; analytic endpoint and quadratic paths use one.

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root with zero `allow(unsafe_code)` in first-party source
(INV-SUB-08; §44.5).

Trusted boundary: Rust `std`, `fchem-elements`, `fchem-molgraph` (SMILES and `MoleculeId`), `fchem-polymer`
(`PolymerSpecId`, functionality distributions), and `fs-blake3` at the pinned FrankenSim revision.

## Feature flags

None.

## Conformance tests

`tests/formulation.rs` pins independent Python `fractions.Fraction` evaluations
of the §31.2 relations on §31.5–31.6 illustrative inputs, including exact endpoint
ranges. Tests cover missing water, two equivalents per mole, amine EW, acid
conventions, uncertainty/source retention, invalid domains, overflow, slot bounds,
permutation invariance, exact closure, pure/zero endpoints, split equivalents,
and explicit pphp reference semantics. These are synthetic controls, not measured
material evidence, and are not claimed as full plan gate admission.

`tests/pu_cli.rs` exercises the `pu` example's JSON interface, including its refusals.

`tests/route_flow.rs` checks historical route bytes/IDs against an independent v1 encoder, detailed command and
candidate sensitivity, exact split/merge flow, package coverage, retained zero-amount slots, zero-only-basis refusals,
environment knots and codec refusals. The annex's shared formulation-adapter tests carry complete process declarations
to these core IDs and preserve the separate source transcript; existing v1 whole-feed cure IDs remain unchanged.

`tests/bound_pu_sites.rs` checks exact disjoint-site aggregation, exclusion conventions, retained source receipts,
unchanged single-channel results, physical-slot attribution, bounded labels and the separate raw/recipe limits.
`tests/recipe_bound_pu.rs` carries the original strict recipe through bound PU, gas, composition and an independently
supplied identity-matched DSC card. It checks gram/ratio scaling, command and candidate preservation, additional
moisture, explicit exclusions, unsupported assays and full-range propagation. These are local kernel controls;
they do not establish a weighed batch, route material-flow topology or scientific admission.

`tests/pcm_joint.rs` checks the finite-segment latent API against independent exact polynomial controls, including
an interior maximum that exceeds both endpoints. It covers parent-box and source retention, exact mass/simplex
closure, positive-denominator proofs, inner/outer bounds and optimization gaps, refinement, support splitting and
reversal, common mass-scale cancellation, invalid inputs and zero heat. These are numerical kernel controls for a
bounded slice of BD-554, not its full scientific-admission or joint-law evidence.

BD-041 tests: `tests/ingredient.rs` (§31.1 identity, opaque grades, cards), `tests/kinds.rs` (PU-CONV-1 conversions,
nominals, functionality), `tests/recipe.rs` (the strict reader and both fixtures), `tests/design.rs` (routes and
`CandidateDesign`), `tests/gates.rs` (each gate's planted defect and honest control), `tests/properties.rs` (seeded
properties, 1,000 cases each, seed logged), `tests/g_data_15.rs` (§31.5 and §31.6 bit-identical, three planted
recipes), `tests/e2e_j0_network_index.rs` (J-B-01 `stoichiometry`) and `tests/contract_readback.rs` (this table).

| Gate | Planted defect | Planted test | Honest control |
|---|---|---|---|
| SR0 kernel (no gate id) | — | the refusal tests in `tests/formulation.rs` (missing water, invalid domains, overflow) | the §31.5–31.6 `Fraction`-pinned cases in `tests/formulation.rs` |
| G-VV-CG0-04 (PD-09) | `f64` mass fractions [0.7, 0.2, 0.1] | `gates::pd_09_f64_mass_fractions_are_refused` | `gates::pd_09_f64_mass_fractions_are_refused`, `properties::cg0_04_every_derived_basis_sums_to_exactly_one` |
| G-VV-CG0-03 (PD-542; formulation arm) | a negative amount | `gates::pd_542_negative_amounts_are_refused_never_clipped`, `properties::cg0_03_negative_amounts_are_refused_never_clipped` | `gates::pd_542_negative_amounts_are_refused_never_clipped` |
| G-VV-CG3-07 (PD-31; formulation part) | identity merging skipped (per-slot mixing entropy R ln 2 for a pure substance) | `gates::pd_31_same_identity_slots_merge` | `gates::pd_31_same_identity_slots_merge`, `properties::cg3_07_pure_endpoint_zero_component_and_same_identity_split` |
| G-VV-CG3-11 | pphp read as percent of the feed or converted against the feed total; the molar mass of NCO rounded to 42 | `cg3_11_paths::cg3_11_planted_wrong_conversions_disagree_with_the_mass_path` | `cg3_11_paths::cg3_11_honest_every_conversion_path_gives_one_composition_and_index` |
| G-DATA-15 | water dropped from the index; a pphp dose entered as a simplex; `f64` sums | `g_data_15::the_three_planted_recipes_are_refused` | `g_data_15::section_31_5_reproduces_bit_identically`, `g_data_15::section_31_6_reproduces_bit_identically` |
| G-DATA-90 (a) joint propagation | `independent-marginals`: each share drawn from its own bounds | `g_data_90::arm_a_joint_realizations_close_and_independent_marginals_are_refused` | `g_data_90::arm_a_joint_realizations_close_and_independent_marginals_are_refused` (10,000 realizations), `joint_realization::section_31_6_is_reproduced_on_its_own_support` |
| G-DATA-90 (a) balance | `per-ingredient-noise`; `overwrite-programmed` | `g_data_90::arm_a_a_shared_scale_cancels_and_per_ingredient_noise_does_not`, `g_data_90::arm_a_a_reading_written_over_the_command_is_refused` | the same two tests, `shared_balance::a_common_scale_leaves_every_fraction_alone_and_an_offset_does_not` |
| G-DATA-90 (b) nonlinear (PD-440) | a vertex-only solver that claims 0 for the maximum of x(1 − x) | `g_data_90::arm_b_pd_440_a_vertex_only_solver_is_refused_on_a_curved_share` | `g_data_90::arm_b_pd_440_a_vertex_only_solver_is_refused_on_a_curved_share`, `constrained_ranges::splitting_never_excludes_a_supported_realization` |
| G-DATA-90 (c) denominator | `vanishing-denominator`: a finite fraction over a total that can be zero | `g_data_90::arm_c_a_finite_fraction_over_a_vanishing_total_is_caught` | `g_data_90::arm_c_a_finite_fraction_over_a_vanishing_total_is_caught`, `constrained_ranges::a_total_that_can_vanish_is_always_refused` |
| `i128` overflow (no gate id) | three amounts of `i128::MAX/2` | `gates::overflow_is_refused_and_large_recipes_within_headroom_pass` | `gates::overflow_is_refused_and_large_recipes_within_headroom_pass` |

The gate rows are evidence for the registry's `gate_evidence` records, which are not written yet (`fchem-claims.json`
has none for these gates), so no gate is claimed met.

## No-claim boundaries

No output is a measured batch property, a prediction interval, or a `Verified` or `Validated` claim, and none
qualifies a recipe for production.

### Joint realization (§31.8, BD-554.01)

`basis::joint::RealizedComposition` holds what one batch became, beside the recipe that commanded it (ADR-090). It
names the recipe by `FormulationId` and never changes that identity. Its own identity is `RealizedCompositionRef`.

`basis::weighed` has types with the same names for one case: a feed weighed on one balance. The recipe commands and
their saved records use those. Use `basis::joint` when a batch has several balances, gas streams, reaction extents or
losses. No command writes its records yet.

Each stream's mass is an exact polynomial in named variables: readings, one scale and offset per balance, reaction
extents, retained fractions and other inputs. All variables share one `JointSupport` of bounds and linear constraints.
`bind` checks, for every value of the variables at once (INV-DATA-90):
- the streams add up to the dispensed mass, as polynomials, else `FCHEM-ID-COMPOSITION-UNCLOSED`;
- no stream mass can be negative and every basis total has a positive lower bound, else
  `FCHEM-DATA-COMPOSITION-ENCLOSURE`;
- the support has a point that satisfies it, so no bound holds only because the set is empty;
- a weighed mass is a reading kept beside the programmed amount, never a copy of it.

The mass checks use the linear constraints as well as the bounds, so a constraint can prove a total positive where the
bounds alone cannot.

Each basis is a `NormalizationMap` with its expression class, denominator bound and one `EnclosureReceipt` per stream.
`Exact` means both ends occur in a realization that meets every constraint. Otherwise the receipt is `Conservative`
and gives the gap to the values it did reach. The method is the first of these that applies:

| Method | When | Why the bound holds |
|---|---|---|
| `box-corners` | stream and total are certified `AffineOverPositiveAffine`, and the extreme corners meet the constraints | an affine fraction with a positive total is monotone in each variable |
| `linear-program` | the same certificate, when the constraints rule out an extreme corner | weak duality, which is valid for any multipliers the search suggests |
| `subdivision` | any other fraction | each cell is bounded at its own corners when no variable is squared, otherwise by interval arithmetic, and dropped only when a constraint rules it out |
| `interval-quotient` | the exact numbers need more than 128 bits | interval arithmetic |

ADR-090 allows vertex bounds only under the affine certificate, so a curved fraction always takes the subdivision. When
no variable is squared, one cell is often enough: the fraction is monotone in each variable alone, so its range over a
cell is at the cell's corners, and the bound is `Exact` if a batch in the support reaches it.

`enclose_with` runs one named method. It refuses a linear program for a fraction that is not certified affine, because
the vertices of x(1 − x) on [0, 1] give 0 and its maximum is 1/4 (PD-440). A subdivision into n cells gives 1/2, 3/8, 9/32
and 129/512 there for n = 2, 4, 16 and 256. Binding a batch uses 256 cells per end. The split takes coupled variables in
turn. The plan fixes neither that rule nor a gap to aim for, so the receipt always reports the gap.

Two fraction bounds need not occur together. Use `evaluate` for fractions from one batch. `from_marginals` always
refuses `FCHEM-DATA-MARGINAL-COMPOSITION`, because separate bounds do not say which values occur together.

A `JointLaw` is built only from a sample of whole draws or from a mean and covariance, each with its source. A
covariance must be positive semidefinite and keep every equality constraint fixed. Each variable, and each sum an
inequality limits, may vary no more than its bounds and mean allow. These conditions are necessary, not sufficient. A
covariance fixes two moments and no shape.

`to_bytes` and `from_bytes` store the declared inputs and the derived results. Reading derives the results again and
refuses any difference. A batch whose record would be too large to read back is refused when it is bound.
`from_weighed` and `from_foam` restate the batch models described below.

`tests/joint_realization.rs` compares the bounds with `WeighedFeed::fraction_bounds`, `FoamComposition::marginals` and
the printed §31.6 intervals, and runs 1,000 random batches. `tests/shared_balance.rs` checks that one balance's scale
error cancels from every fraction and its offset does not. `tests/constrained_ranges.rs` compares the linear program
with every vertex of 1,000 random supports, found separately. `tests/e2e_realized_foam.rs` logs the illustrative foam.
All their data are synthetic.

### Weighed batch feed (§31.8, partial BD-554)

`basis::weighed::WeighedFeed::bind` pairs a compiled recipe with separately recorded net balance indications.
The weighing record binds the formulation ID and the absolute programmed batch total. A gram recipe must match
that total. For relative recipes the programmed slot masses equal the commanded feed fractions times that total.
A single calibration rectangle covers all slots, with corrected mass in grams equal to scale times net indication
plus offset, once per independently dispensed slot. Cumulative readings and gross/tare pairs require a different
measurement model. Individual indication intervals form a box conditional on the same calibration. No probability
law or covariance estimate is inferred.

`evaluate` returns one jointly feasible set of masses and fractions. `fraction_bounds` gives exact individual
projections. For each projection, monotonicity selects opposite reading endpoints for the slot and its complement.
The remaining ratio is monotone or constant in offset divided by scale, so its attainable extreme endpoints suffice.
The constructor checks the smallest corrected mass per slot and requires a strictly positive lower bound for
the corrected total throughout the support.

`feed.normalization()?.project(&members)` returns a `FractionEnclosure` for the combined share of a nonempty
set of known slots. The recipe command takes these sets from each package and the solids basis when present.
The denominator always covers the entire feed. Group projections can overlap. Only the groups under
`balance_point` describe one simultaneous selection of the readings and calibration.

For a group of k slots out of n, divide both corrected sums by the positive scale. With u = offset / scale,
the fraction becomes (group readings + k u) / (total readings + n u). The normalization map certifies this
affine ratio on the transformed box and checks the minimum denominator there. `total_over_scale_min_g`
reports that bound. `corrected_total` still gives the physical mass interval. The same opposing corners
argument used for one slot applies to all members together (ADR-090, INV-DATA-90). This result does not
certify reaction extents or retained fractions after processing.

Run `cargo run --locked -p fchem-formulation --example recipe -- weighed RECIPE.toml WEIGHING.toml`.
Add `--check-command` immediately after the second path for a joint test of the exact programmed feed.
`WeighedFeed::masses` links each slot to its indication, programmed grams, record source and shared balance.
`WeighedMass::corrected_g` projects a single slot. Even when all these projections contain their targets,
`WeighedFeed::match_command` can return `Ok(CommandVerdict::Incompatible(conflict))` because the calibration
must agree across slots.

For each target m and indicated interval [l,h], the offset lies between m − h×scale and m − l×scale.
Include the balance's own offset limits. Each lower line must be at or below every upper line, giving at
most 65² inequalities with the 64-slot limit. Their intersection with the allowed scale range is exact.
`Ok(CommandVerdict::Compatible(m))` gives that scale interval and a witness at its lower endpoint. Replay it with
`feed.evaluate(&m.readings_g, m.feasible_scale.lo(), m.offset_g)` for a returned match `m`.
This tests possibility under the recorded assumptions. It says nothing about tolerances, an actual dispense,
an article or a selected `--balance-point`. The original report stays intact. The CLI appends
`command_match.status` (`compatible` or `incompatible`), marginal checks and the feasible scale and witness
(both null if incompatible). A conflict cites either parallel offset constraints that cannot meet or a
required minimum scale greater than the allowed maximum. Each scale bound comes from a calibration limit
or two offset constraints. Slot names and exact grams identify the original readings. Before reporting,
`WeighedFeed::check_command` checks those constraints directly, or substitutes the witness and checks both
extrema using the tight constraints. A failed check or arithmetic exhaustion returns a typed refusal and no
partial report.

For the dispensed feed, `joint_support().realize(nominal, sample)` uses the original formulation ID.
It replays every selection with a single shared calibration and checks the complete weighing record.
An optional `JointSampleReceipt` provides the source, distinct labelled observations and positive counts.
`JointLaw::mean_fraction` weights each batch's normalized share. Projection endpoints alone cannot create a law.
`JointLaw::finish_article` takes an article bound to the same weighing record and one indicated mass per
selection label. Each `FinishedObservation` keeps the original count, balance selection, feed point, final
reading and article point together. A missing, extra or out-of-support reading rejects the sample.
`FinishedLaw::mean_retained_fraction` uses each corrected finished mass as the denominator before weighting.
Only slots with sourced full retention are eligible. Loss and remainder have no assigned chemical identity.
`NormalizationMap::enclose` retains the supporting map, exact member set and projection in one receipt.
This is the balance-box subset of ADR-090 and INV-DATA-90. It does not cover general reaction extents,
partial stream retention or a population law. The [counted example](../../docs/delivery/BD-554/counted/README.md)
describes the report format and the off-graph thermal and reversible-network consumers.

`--save-point NEW_FILE` before `--balance-point` preserves a single labelled selection and any indicated
article mass. `--replay-point FILE` re-evaluates the selection without inferring a distribution.
`--save-sample NEW_FILE` before `--empirical` stores the counted feed and any final readings together.
Use `--replay-sample FILE` for that format, even for one observation with count one.
Both modes create a new file only after validating every report. Replay requires the original recipe and
weighing bytes, checks the file kind and digest and reconstructs the results, including newly requested
checks. The binary input is limited to 2 MiB. Its checksum detects corruption but gives no assurance of
authorship. At most one of the recipe, weighing and replay inputs may use standard input.

Either document may come from standard input via `-`. The weighing document uses the existing bounded TOML reader.
Header components, arrays and inline tables share a nesting limit of 16. Inline tables are closed at their
closing brace. A later header cannot extend them. Decimal numbers require an integer part without leading zeros.
A refusal gives the line and names the character that stopped the reader, such as a curly quote or a no-break space from
a pasted document. A byte-order mark at the start of a document is skipped.
The following two-slot example shows its shape. Replace the ID with the full ID printed by the recipe command
and provide the batch's programmed total and every slot's indication or indicated range.

```toml
schema = "fchem.weighing.v1"
origin = "illustrative"
formulation_id = "<full formulation ID from the issued recipe>"
programmed_total_g = "10"
source = "synthetic weighing event A"
calibration_source = "synthetic balance calibration B"
scale = ["0.99", "1.01"]
offset_g = "0"
[indicated_g]
binder = "3"
filler = ["6.9", "7.1"]
```

The reader refuses values that belong in another unit. `scale` and the DSC `correction_gain` are multipliers from
0.5 to 2, so 100% is written `1`. The DSC `sample_mass_mg` is at least 0.01 mg, a core enthalpy is at most
3000 J/g-core, whether reported or reduced from a trace, and the temperature of a rest is at least 100 K.

Origin accepts `illustrative` or the caller's `batch_record` declaration. The report retains the calibration,
sources, input document hashes, commanded slot masses, indicated grams, corrected total and fraction projections.
The reported fractions apply to dispensed feed before reaction, transfer or gas loss. Physical validation and
acceptance of the batch require separate evidence.

For a polyurethane batch, add the following section to the weighing record. The section below fits the
illustrative §31.5 coating. Residual water is a physically scoped amount already present in the weighed
ingredients, additional to explicit water slots. Each excluded slot supplies its own rationale.

```toml
[pu]
residual_water_g = ["0", "0.02"]
residual_water_source = "illustrative moisture specification"
[pu.inactive]
solvent = "assumed to contribute no active H"
catalyst = "assumed to contribute no active H"
```

The report carries the index based on commanded masses alongside the achieved index from corrected indications.
`WeighedFeed::achieved_pu_index` uses the original assay ranges, acid convention and the same balance
correction for every slot. It proves a positive lower bound for counted active-H equivalents before division.
The extrema cover the declared box of assay, residual moisture and indicated mass ranges. A sole shared scale
cancels when residual moisture is zero. An additive offset or a separate moisture amount can affect the index.

With a declared PU balance and a selected weighing, the recipe report also emits `balance_point.pu_index`.
`WeighedPuIndex::index_at` first checks the complete selection against the original weighing. It fixes
only the indications and shared calibration. The original assay and residual water ranges still apply.
The same operation supplies the coupled recharge report's selected index.

### Final article mass and retained input fractions

An optional `[article]` in the same weighing document records one independent net weighing of the whole
article after processing. It cites the same feed event and balance calibration. The model permits material to
leave the batch, and each named retained slot needs a source supporting complete retention of its input mass.
A weighed coupon, gross/tare subtraction, additions during processing or a different calibration require a
different accounting model. A retained input mass can become part of a reaction product.

```toml
[article]
feed_source = "synthetic weighing event A"
calibration_source = "synthetic balance calibration B"
source = "synthetic whole article after conditioning"
indicated_g = ["8.8", "9.0"]
[article.retained]
filler = "synthetic nonvolatile filler retained in this article"
```

The `article` output gives corrected mass, unassigned net loss, retained slot fraction projections and the fraction
of remaining article mass. No chemical identity is assigned to the loss. The bounds require a positive final mass,
nonnegative loss and enough final material to accommodate all declared retained slots throughout the shared support.
The remainder comes from bounding the retained group together. `WeighedArticle::evaluate` returns one closing
composition at a selected set of readings and a common calibration. The method uses interval endpoints of the
readings and shared offset/scale for the linear-fractional projections.

An additional `[article.partial_retention.<slot>]` declares a sourced, fixed fraction of an input slot's mass
remaining in the article. Complete and partial declarations must name disjoint slots. For example:

```toml
[article.partial_retention.solvent]
fraction = "1/4"
source = "reference supporting this conditional retained-input fraction"
```

The fraction is an exact **condition of the calculation**, with a required source; its physical truth and
uncertainty are not established by the weighing. It must lie in `[0,1]`. Fraction intervals and inferred retention
laws are outside this interface. `finish_article_with_partial_retention` retains the complete original feed and
article support. For every declared slot it reports retained and outgoing input-basis masses. It separates total
net loss from the unassigned loss after those outgoing masses. Every supported realization must accommodate both
the retained mass and the assigned outgoing mass; an inconsistent support refuses without silently trimming it.

For fixed retained weights `q_i`, group fractions use `(sum(q_i*r_i) + sum(q_i)*u)/(a+u)`, where `u=offset/scale`.
Unassigned loss is projected from the combined shared-variable expression, preserving dependence between the
original net loss and assigned outgoing material. `FinishedLaw::mean_retained_fraction` averages each article's
retained share with its original count. Finished-sample replay binds every fraction and source; legacy replay
bytes remain unchanged when no partial declaration exists. Recipe identities remain independent of these records.
The recipe and recharge reports carry the same declarations. A partially retained capsule still requires a
separate retained-core model before DSC capacity can be transferred; the current intact-core calculation requires
complete capsule retention. These conditional mass allocations infer no reaction, evaporation rate or validation.

**Known gaps.**

Sourced atomic-weight admission (PU-CONV-1's O 15.999 and K 39.098 lie outside the pinned
pack's intervals; `conventional_weight_checks`), `CandidateDesign` architecture (refused at M0), protocol and claim passport integration, full conversion-kind
coverage, alias detection when one physical ingredient is entered under different labels, and
performance-gate receipts remain open. Reaction extents, species-resolved losses and their coupling to weighed feed still need BD-554's joint `RealizedComposition`; the `final-after-co2` rows here are a
derivation from the commanded feed (`derivation_only()`), not a realized composition or independent marginals.

### DSC heat capacity of a retained PCM capsule population

The optional `article.latent` table on a `fchem.weighing.v1` record selects one retained capsule slot and one DSC branch. The outputs are the full-transition latent energy magnitude contributed by **that slot** in J/article and J/g of the whole finished article. Other capsule populations, sensible heat, partial transitions, recharge kinetics and use-temperature history are outside the integral.

The parent article must declare complete slot retention. `core_retention_source` separately states that the core survives at its recipe core/shell mass share at this checkpoint. `enthalpy_transfer_source` identifies the premise for applying the measured core's full branch integral at the declared scan, cycle, thermal history and all supported loadings, with additive heat. Each is a sourced caller declaration. The DSC core ingredient ID (including a grade's specification revision), scan branch and J/g-core basis must match. The command reuses `CoreDscCard` and its validation of a positive scan rate, nonnegative measured enthalpy and identified record.

Append the following fields after an article table retaining the capsule slot. The independent DSC record must supply its core ingredient ID and its own document digest. The recipe report displays the ordered core ID at the capsule ingredient's `subassembly.core.id`.

```toml
[article.latent]
capsule_slot = "mpcm"
branch = "melting"
core_retention_source = "reference to intact core and unchanged core/shell loading"
enthalpy_transfer_source = "reference to full-transition transfer on the same second heating scan"
[article.latent.dsc]
core_ingredient_id = "<fchem:ingredient:... from the DSC record>"
document_blake3 = "<blake3:... of the DSC record>"
revision = "r1"
tier = "T-OPEN"
basis = "J/g-core"
source = "DSC scan reference"
enthalpy = ["180", "200"]
branch = "melting"
scan_rate_k_per_min = "5"
cycle_index = "2"
thermal_history = "second heating after full crystallization"
```

With a separate capsule indication of 8–10 g, a 50–60 g article indication, scale 1–2, offset 0–1 g, core loading 0.80–0.90, and core integral 180–200 J/g, the synthetic control yields **1,152–3,780 J/article** and **96/5–660/17 J/g-finished-article**. For the normalized result, the article's coupled retained-fraction projection is multiplied by the core share and core enthalpy. This keeps the same calibration in both weighings. These are conditional coordinate bounds over the declared box, with no measured article capacity or admission grant inferred.


### Calorimeter trace to retained article energy

A core scan can supply raw time, signed heat flow and baseline in place of the precomputed
`article.latent.dsc.enthalpy`. Keep the core identity, record digest, scan branch, rate, cycle,
history and transfer declarations. Add the following tables to that DSC record.

```toml
[article.latent.dsc.trace]
sign_convention = "endotherm-positive"
sample_mass_mg = "1"
correction_gain = "1"
window_correction_mj = "0"
reduction_source = "synthetic calibration, weighed core sample and linear signal between readings"
samples = [["0","1","1"], ["10","16","2"], ["20","7","3"]]
[article.latent.dsc.trace.tail]
method = "first-order-return"
tau_s = ["5","10"]
source = "synthetic isolated transition, initial equilibrium and zero event input after 20 s"
```

Each row contains seconds, indicated mW and baseline mW. Time must increase.
The indicated excess power is oriented to the branch using the declared endotherm or exotherm sign.
Signed trapezoids integrate the observations across the stated window.
The signed `window_correction_mj` includes any uncertainty in baseline subtraction, time sampling and
interpolation, on the indicated branch-oriented scale. Zero asserts exact interpolation and baseline
for this control. `correction_gain` is true power per indicated excess power.
The gain and sample mass apply once to the sum of window and omitted heat.

For the first-order return, the source must support an equilibrated pre-event instrument, a complete
input event by the final reading and exponential decay of the baseline-subtracted residual. The area
remaining after the last reading is the residual power times the time constant. Supply
`terminal_correction_mw` as an interval of true-minus-indicated branch-oriented power if the
final excess power has baseline or measurement uncertainty. This endpoint correction changes the
tail and is separate from the area correction inside the window. Its omission declares an exact
terminal residual on the indicated scale. The tail source must support this declaration.
For a 4 mW residual, a correction of −1 to +1 mW and a 10 s time constant give a 30–50 mJ tail. If another response
applies, select `method = "bounded"` and supply `indicated_mj` with a source covering *both* sides of
the window. Missing support for omitted heat returns `FCHEM-PROT-TAIL-UNBOUNDED`. Completely
unobserved earlier transitions, coalescing peaks and different thermal histories require independent
evidence before selecting a full-branch heat.

The example's 160 mJ window and residual 20–40 mJ on a 1 mg core give 180–200 J/g core. JSON reports
the window, omitted part and full integral separately. The typed card retains the complete trace,
calibration and reduction. Its heat has derived origin. A weighing document can use this same
reduction for the article report and subsequent recharge calculations without re-entering the
measured inventory or treating the derived integral as an independent measurement.

### Measured melting heat after a documented rest

For a rest-and-repeat comparison of a core aliquot, include a reference melting trace in
`article.latent.dsc`. Add a later melting acquisition under `article.latent.repeat.dsc`,
with the same complete DSC fields and nested `trace` and `trace.tail` tables. The parent specifies
the elapsed rest and supported specimen temperature.

```toml
[article.latent.repeat]
duration_s = "1800"
temperature_k = ["289","291"]
matching_source = "same sealed core aliquot, mass and instrument power calibration in both cycles"
conditioning_source = "reference fully crystallized, completely melted, then rested before reheating"
```

The `rest_repeat` result is the ratio of repeat to reference integrated melting heat for this
acquisition sequence. Both scans must use the same core, heating rate, sample-mass support and
gain support, with a later cycle index and a strictly positive reference heat throughout its
support. Both must bound their omitted tails. The operator supplies the evidence for one
unchanged aliquot and calibration, as matching numerical ranges alone do not establish that.
Each trace keeps its own baseline, window correction and tail support. The ratio uses the
indicated full areas, which cancels the common gain and mass exactly. For 180 and 90 indicated
mJ this gives 1/2 even with a common gain of 1–2 and mass of 1–3 mg. Bounds above one remain
visible. This observation characterizes the core scan and rest sequence. Transferring it to
a foam article's cooling history requires separate evidence.
