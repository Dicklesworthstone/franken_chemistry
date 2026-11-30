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

Today all code is in `lib.rs`; the families are the charter's (`registries/loc_budget.toml`) for BD-041's remaining
children.

## Public types and semantics

Public input types: `QuantityInput` (with `InputKind`: command, specified, measured, illustrative),
`OhNumber`, `AcidNumber`, `NcoContent`, `EquivalentWeight`, `IsocyanateIndex`, `PolyolInput`, `EquivalentInput`,
`AcidInput`, `AcidConvention`, `PuRecipe`, `AmountBasis`, `Unit`, `NamedInput`. Outputs: `ExactSimplex`,
`SimplexDerivation`, the `compile_pu` result, and `ConventionReceipt` (from `pu_convention()`).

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

## Error model

Every refusal is a typed error carrying one canonical code; nothing is repaired silently.

| Code | Cause and repair |
|---|---|
| `FCHEM-ID-COMPOSITION-UNCLOSED` | Non-unit simplex, negative amount, zero denominator domain, invalid semantic range, duplicate names, invalid pphp reference or excessive slots. Correct the input; no silent repair. |
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | Missing water accounting or non-command source. Provide explicit water/moisture bounds and their source, or a labelled dry assumption. |
| `FCHEM-NUM-OVERFLOW` | Checked `i128` operation is not representable. Reduce the bounded problem or supply representable exact inputs; no bigint fallback. |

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

## Cancellation behavior

Synchronous, bounded kernels with no runtime and no I/O. Inputs are capped (64 active-hydrogen slots, 512 bytes per
label), so every call finishes in bounded time; there is nothing to cancel mid-operation.

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root with zero `allow(unsafe_code)` in first-party source
(INV-SUB-08; §44.5).

Trusted boundary: Rust `std`, `fchem-elements`, and `fs-blake3` at the pinned FrankenSim revision.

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

| Gate | Planted defect | Planted test | Honest control |
|---|---|---|---|
| none owned yet (BD-041's gates land with its remaining children) | — | the refusal tests in `tests/formulation.rs` (missing water, invalid domains, overflow) | the §31.5–31.6 `Fraction`-pinned cases in `tests/formulation.rs` |

## No-claim boundaries

No output is a measured batch property, a prediction interval, or a `Verified` or `Validated` claim, and none
qualifies a recipe for production.

**Known gaps.**

Ingredient catalogue identity, sourced atomic-weight admission, routes and
`CandidateDesign`, protocol and claim passport integration, full conversion-kind
coverage, alias detection when one physical ingredient is entered under different labels, and
performance-gate receipts remain open. Measured masses, reaction extents and
losses need BD-554's joint `RealizedComposition`; this crate does not emit a
`final-after-co2` fraction or independent marginal intervals for that basis.
