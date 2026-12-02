# fchem-formulation

## Purpose

Partial executable foundation for BD-041 (§31): compile commanded compositions and
water-aware polyurethane equivalents. This is arithmetic infrastructure for the
stoichiometry stage of J0-network and the two illustrative §31 recipes. It does not
complete BD-041 or confer physical authority.

## Inputs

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

## Outputs

`ExactSimplex` validates nonnegative exact unit sums. `from_masses` and `from_pphp`
explicitly derive a commanded feed basis, retaining their inputs and exact total.
They never normalize an already-declared invalid mass fraction vector.

`compile_pu` returns OH, water, additional and acid equivalents, total counted
active-H equivalents, required NCO equivalents, NCO equivalent weight, and the
required isocyanate mass interval. Conversion receipts preserve original sourced
inputs, units, exact relations, output bounds, and the full BLAKE3 digest of the
`PU-CONV-1` conventional specification. The constants are explicitly unverified
plan conventions; this hash is not a sourced or admitted atomic-weight pack.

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

## Refusal codes

| Code | Cause and repair |
|---|---|
| `FCHEM-ID-COMPOSITION-UNCLOSED` | Non-unit simplex, negative amount, zero denominator domain, invalid semantic range, duplicate names, invalid pphp reference or excessive slots. Correct the input; no silent repair. |
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | Missing water accounting or non-command source. Provide explicit water/moisture bounds and their source, or a labelled dry assumption. |
| `FCHEM-NUM-OVERFLOW` | Checked `i128` operation is not representable. Reduce the bounded problem or supply representable exact inputs; no bigint fallback. |

## Determinism class

| Operation | Class |
|---|---|
| Semantic input constructors and exact simplex validation | C0, exact, cross-ISA |
| Commanded mass/pphp basis conversion | C0, exact, cross-ISA |
| PU equivalent and dosage compilation | C0, exact, cross-ISA; sorted ingredient reductions |
| Conversion convention digest | Full upstream `fs-blake3` domain-separated identity |

## Claim origin, form and permission

Outputs are computed conditional arithmetic records. They are not measured batch
properties, empirical prediction intervals, `Verified`, or `Validated` claims.
No admission handle or operation grant is emitted. Conditional arithmetic is not
a recipe's production qualification. The conventional constants remain the [U]
values recorded in plan §31.2. Measurements keep their declared origin in the
trace; a computed dose never becomes a measurement.

## Validity domain

Commanded feed recipes with declared functional-equivalent semantics, explicit
water, and the chosen acid convention. A pphp dose is numerical grams on a 100 g
polyol batch. Bounds for uncertain ingredient specifications are conditional on
the supplied intervals and convention. An exact point input is the caller's
declared point, not proof of exact physical knowledge.

## Oracles and tests

`tests/formulation.rs` pins independent Python `fractions.Fraction` evaluations
of the §31.2 relations on §31.5–31.6 illustrative inputs, including exact endpoint
ranges. Tests cover missing water, two equivalents per mole, amine EW, acid
conventions, uncertainty/source retention, invalid domains, overflow, slot bounds,
permutation invariance, exact closure, pure/zero endpoints, split equivalents,
and explicit pphp reference semantics. These are synthetic controls, not measured
material evidence, and are not claimed as full plan gate admission.

## Known gaps

General molecular graphs and polymer architectures beyond linear homopolymers, authenticated catalogue/source admission,
sourced atomic-weight admission, protocol and claim passport integration, full conversion-kind
coverage, alias detection when one physical ingredient is entered under different labels, and
performance-gate receipts remain open. Measured masses, reaction extents and
losses need BD-554's joint `RealizedComposition`; this crate does not emit a
`final-after-co2` fraction or independent marginal intervals for that basis.

## Commanded recipe identity

`recipe::FormulationSpec` (`ExactRecipe`) adds the BD-041.01/.02/.03/.05 kernel
slice: declared ingredient references, roles, packages, stages, entered exact
amounts, and `MassGrams`, `MassFraction` or explicit-polyol-reference `Pphp` bases.
Slot and amount key sets must match. Pphp reference slots must be declared polyols
and total exactly 100. Fractions already declared as fractions must total exactly
one; they are never repaired by normalization. All arithmetic and identity
encoding remain fallible and bounded.

Feed, package and stage simplexes are derived explicitly and retained with their
source amounts, entry basis and denominator. Package/stage projections are
conditional compositions within the named group, not additional whole-recipe
fractions. A zero-only group has no normalized basis: its zero commands remain in
the slots and feed. Typed `BasisScope` names keep feed, package and stage scopes
distinct even when their text labels coincide. A declared solids projection accepts one exact nonvolatile mass fraction in [0,1] for every slot
(`FormulationSpec::with_solids` or repeated `--nonvolatile SLOT FRACTION` in the design example).
It multiplies each entered amount by that ingredient's declared fraction, retains those contributions and
their positive sum, and normalizes them into a solids simplex. The design receipt also reports the total
solids as a fraction of the wet feed. Missing/extra declarations, out-of-range fractions and a zero solids
denominator refuse. Recipe identity includes the individual declarations, even when two loadings have
the same normalized solids proportions. Omitting the optional projection preserves previous recipe identities.
This conditional C0 arithmetic describes commanded solids only. Actual cured mass and final-after-CO2
composition require separate physical inputs.

`FormulationId` uses the shared `fchem-elements` canonical codec and full-width
`Id<K>` machinery. It hashes the sorted slots (ingredient/specification, role,
package, stage) and exact fractions for every named commanded basis. The entered
amounts and basis remain a separate trace, so uniform batch scaling and equivalent
mass/pphp/fraction entry preserve identity. A specification revision, role,
package, stage or normalized-composition change changes identity. Slot names and
explicit zero slots are part of the commanded record; identity is not an assertion
of chemical equivalence between differently decomposed recipes.

`IngredientRef` supports molecular graphs, linear homopolymer specifications, immutable opaque grades and bounded core/shell
PCM subassemblies. A grade requires supplier, grade, revision, a full 64-character
document BLAKE3 digest and a caller-declared `SourceTier`. A tier declaration and
document digest neither authenticate unavailable bytes nor grant rights. No
source document payload is stored. Capsule core-fraction intervals remain
intervals. A molecular ingredient stores a validated `fchem_molgraph::Molecule` and hashes its complete
typed identity. The design command accepts a constitution with
`--molecule-slot NAME AMOUNT ROLE PACKAGE STAGE SMILES` and returns its full identity, plain
SMILES, exact formula and unassigned stereo policy. Linear homopolymer ingredients carry their own PolymerSpec.
Opaque grade references remain opaque.
`require_resolved_composition` refuses opaque grades and unresolved PCM composites with
`FCHEM-ID-UNKNOWN-COMPOSITION` and names the required specification/composition.
The arithmetic PU compiler still operates on explicitly supplied functional
equivalents; it does not infer them by looking up an opaque grade.

`LotReceipt` retains batch/COA references separately; a new lot never mutates a
`FormulationId`. Measured masses, achieved state, grants and empirical properties
have no input fields in the commanded recipe identity.

### Recipe identity conformance

`tests/recipes.rs` checks exact feed/package/stage derivations, entry-basis
equivalence, 1,000 deterministic scale/insertion-order cases, identity sensitivity
to metadata and composition, lot separation, retained capsule intervals,
zero-only groups, reference-size limits, overflow, exact closure and opaque-grade
refusal. These are bounded synthetic kernel tests, not a full G-ID/G-DATA gate or
BD-041 close-out. Every new public recipe/reference operation is synchronous,
Cx-free and exact over its encoded inputs; identity uses the shared canonical
BLAKE3 path. No operation emits a colour, admission handle or rights grant.

## Commanded routes and candidates

`route::ProcessRoute` hashes a bounded, ordered action sequence independently of
the formulation: Mix (seconds, rpm), Apply (wet micrometres), Cure and PostCure
(temperature in kelvin and relative-humidity fraction over seconds), Foam
(seconds and absolute pascals), and Cut (three millimetre dimensions). Environment
profiles begin at time zero, have strictly increasing times and declare linear
or previous-knot interpolation. They retain every knot; no sorting, clipping or
implicit interpolation repairs a malformed history. Durations, dimensions,
absolute temperatures, mixing speeds and pressures are positive; humidity is in
[0, 1]. These are commanded settings, not recorded physical exposure.

Split consumes one active stream and creates fresh named streams with strictly
positive exact fractions summing to one. Merge consumes two or more distinct
active streams and creates a fresh output. Unknown, consumed or reused stream
names refuse. The bounds are 256 operations, 256 profile knots and 256 distinct
streams, in addition to the shared canonical byte/depth bounds. Final streams are
reported; topology validation does not prove process feasibility, reaction mass
balance or delivery of every input to one final product.

`ProcessRoute::on_feed` explicitly commands the whole combined feed.
`ProcessRoute::new` commands package inputs; `CandidateDesign::new` requires that
set to match all declared packages, including explicitly zero-only packages.
These are different typed bindings and different route IDs, even if a package is
literally named `feed`. Stream-name text never chooses a binding implicitly.

`CandidateDesign` binds full typed formulation and route IDs; its architecture
is always `None` (the M0 uniform-layer interpretation). Changing a cure schedule
changes route and candidate identity while leaving formulation identity alone;
changing a specification revision changes formulation and candidate identity
while leaving route identity alone. No action can set conversion, network
density, molecular weight or another achieved material state. Architecture
construction, chemistry/process solvers and execution receipts remain absent.

`tests/routes.rs` exercises both independent identities, operation-order and
profile-field sensitivity, every action family, stream lifecycle/refusals,
exact split closure, resource bounds, package matching, explicit zero packages,
and the whole-feed/package-name collision control. Errors use
`FCHEM-ID-COMPOSITION-UNCLOSED` with the specific invalid command and its repair.

## Recipe-bound PU arithmetic

`bound_pu::compile_bound_pu` requires a validated `FormulationSpec`, an explicit positive total batch mass in grams
and a `PuBinding` pinned to its exact `FormulationId`. Changed ingredient/specification, role, package or composition
records reject stale property bindings. Uniform scaling and equivalent entry bases preserve composition identity;
the calculation separately retains its explicit batch scale.

Exactly one isocyanate slot supplies NCO content. Every positive nonwater/nonisocyanate slot has one OH, equivalent
weight, acid or explicit exclusion-with-rationale assignment. Unknown, duplicate, overlapping and unaccounted
positive slots refuse. Roles do not prove functional chemistry or inertness. Zero slots remain in the command
record without requiring invented properties.

Residual participating water is an explicit sourced interval or declared zero, excludes commanded Water slots, and
is already inside nonwater slot masses. Its upper bound cannot exceed that mass. Total water combines the two
sources once, retaining the original inputs in a conversion receipt and using `InputKind::Derived` for the aggregate.
Derived provenance carries no measured origin or admission grant.

`BoundPuBalance` keeps the complete recipe, binding, exact slot masses, water decomposition, unchanged `PuRecipe`
and `PuBalance`, supplied isocyanate mass, and supplied-index interval/receipt. The supplied index is computed
independently of target index, including target zero. Required-dose intervals remain intervals; no manufacturing
dose is chosen or written back. All fields remain private behind read-only accessors. Existing typed refusal codes
and checked rational overflow behavior apply.

The 16 bound-PU tests cover independent coating/foam and supplied-index oracles, range retention, scale/basis
equivalence, residual water exactly once, zero-dose/zero-target cases, stale bindings and accounting failures.
These calculations are conditional on the supplied functional-property meanings and source applicability. They
do not resolve hidden composition, predict achieved conversion or qualify a batch.

## Design JSON command

`examples/design.rs` is a bounded synchronous entry point over the public recipe/route/candidate APIs.
It emits `fchem.design.v1` with raw arguments, full declared source references, exact basis traces, ordered commands
and all three full identities; authority is unadmitted, colour is null and grants are empty. Help uses
`fchem.design.help.v1`. Success/help exit 0; typed `fchem.refusal.v1` responses exit 2. Intake is bounded before
collection, with 4,096 arguments, 2,048 bytes each and 256 KiB total, in addition to library limits.

Twelve parser/rendering tests exercise the executable's real code. Fourteen actual processes additionally passed
independent Python JSON parsing and exact-fraction assertions for basis closure, identity behavior, source/operation
retention, UTF-8/control escaping, profiles, branching and refusal exits. Full invocation and interpretation
examples are in `docs/implementation/SR0.md`. This is a usable example interface, not the future `fchem` daemon.

## Bound PU command

The `bound_pu` example evaluates a complete design at a declared batch mass using independently pinned
properties. Keep the original full `recipe.id` from the `design` output with the property declarations.
A changed specification or formulation requires rechecking and rebinding those declarations. The binding
uses the formulation ID, so changing only the ordered process preserves its applicability to the recipe.

Pass the binding flags first, then `--design` and the ordinary design arguments. For example, with
`FORMULATION_ID` set to the saved ID and the Bash array `design_args` holding the matching two-slot
synthetic design (`poly` and `iso`):

```bash
cargo run --locked -p fchem-formulation --example bound_pu -- \
  --expect-formulation "$FORMULATION_ID" --batch-g 20 --index 100 --acid-convention exclude \
  --oh poly 50 60 illustrative "polyol fixture" --nco iso 40 42 illustrative "NCO fixture" \
  --residual-water-g 0 0 illustrative "dry fixture" --design "${design_args[@]}"
```

`--help` gives the full schemas for both halves. Each material-property interval identifies a source kind
and source label. Positive nonwater slots other than the isocyanate need an OH, total active-H, acid, or
explicit exclusion declaration. Residual moisture excludes commanded water slots. The output retains
the complete design, slot masses in grams, commanded water, source-labelled water and conversion
receipts, supplied isocyanate mass, required dose range, and supplied index range. The acid convention
and exclusion rationales remain explicit. All endpoints are exact rational strings. The calculation
carries unadmitted authority. A typed refusal exits 2; success and help exit 0.

## Linear polymer ingredients

`IngredientRef::polymer` retains a linear homopolymer specification. The recipe hashes the full
`PolymerSpecId` under a separate ingredient tag. Changes to distribution inputs, repeat chemistry,
or declared end groups therefore distinguish recipes even at equal feed fractions. A polymer population
refuses requests for a single resolved chain composition with `FCHEM-ID-UNKNOWN-COMPOSITION`.

The design example accepts a two-site repeat, exact Mn and Mw in g/mol, number or weight basis of
the source distribution, source and calibration declarations, and either unknown ends or two one-site
terminal fragments. For example, this synthetic single-slot design declares unknown ends:

```sh
cargo run --locked -p fchem-formulation --example design -- \
  --basis mass --polymer-slot resin 1 polyol A feed '*CCO*' 1000 1500 number \
  'fixture revision 1' 'supplier nominal' unknown --whole-feed --mix feed 60 300
```

Replace `unknown` with e.g. `pair '*C' '*O'` for an unordered pair of terminal fragments. Output
retains the repeat-unit identity and spelling, moments, exact Mw/Mn, basis, source, calibration,
end-group declaration and polymer identity. Linkage orientation and tacticity are unassigned.
The role and end caps supply no functional-site assay for PU calculations. See `tests/polymer_design.rs`.

## Normalizing coupled masses

`coupled::CoupledMassFraction` evaluates the normalized payload of a carrier on a caller-declared
line segment. For a capsule, its core fraction in the article equals carrier mass times core
share divided by total basis mass. Specify two simultaneous `MassState` endpoints in common
mass units. At coordinate `t` all three quantities follow the same linear interpolation.
The bounds apply to the whole segment, including its interior.

With fixed carrier mass or fixed payload share, a positive affine denominator gives exact
endpoint extrema. When both factors vary, the solver subdivides the segment and encloses their
product on each subsegment. The receipt reports the outer range, the range between attained
witness values, the maximum remaining endpoint gap, and the minimum denominator. At 256
subdivisions the plan's normalized capsule control with mass `t` and share `1−t` has outer
bounds `[0, 129/512]` and attained range `[0, 1/4]`. Its two endpoints both have zero payload.
The corresponding generation/retention control attains `9/16` inside the segment. See
`tests/coupled_fraction.rs` for the §31.8 / PD-440 controls and subdivision checks across
1,000 generated supports. These calculations describe a specified dependence; they do not
infer a joint support or an uncertainty distribution from marginal data.

## Running the PCM-loaded foam example

From the repository root, run the synthetic §31.6 recipe with the repository's Rust toolchain.
The native `visco_pcm_b` example builds a typed recipe, obtains its formulation ID directly, binds the
PU properties in process, and prints one complete `fchem.foam.v1` JSON record. The shared Rust fixture
uses checked rational arithmetic for the commanded dose and batch mass. These commands keep the same index-90
pMDI dose and 100 g polyol reference. The first uses nominal OH and NCO values and allows all generated
CO₂ to escape. The second uses the specified grade ranges and retains all generated gas.

```sh
cargo run --quiet --locked -p fchem-formulation --example visco_pcm_b -- --point 4 0.85 > nominal.json
cargo run --quiet --locked -p fchem-formulation --example visco_pcm_b -- --specs ranged --retained-co2 1 > ranged.json
```

Use `--retained-co2 1/4 3/4` for bounded fractional retention. Read `gas.escaped_co2` for the gram
bounds, `composition.marginals` for final mass and loading on the final-after-CO₂ basis, and `point`
for the selected joint realization when supplied. The record retains the grade declarations and
stoichiometric receipts under `bound_pu`. Every material reference and route condition in this
example is illustrative. The calculation supplies mass fractions without assigning any DSC enthalpy.
Use `--help` for the wrapper's JSON flag schema. Invalid options, duplicate declarations and infeasible
selected compositions return a typed JSON refusal with exit status 2. The runner invokes no subprocess
and derives neither identity nor composition by parsing its own JSON output.

### Binding a full-transition DSC budget

The `foam` example accepts an optional DSC record for the ordered capsule core. Pass the
card's measured enthalpy magnitude interval in J per gram of core, source label, revision,
full document digest, declared source tier, scan branch, positive ramp-rate magnitude in
K/min, cycle, thermal history, and the core ingredient described by the card. The ingredient
uses the same `molecule`, `grade`, or `polymer` syntax as a capsule component. The record
must match the recipe's core identity. The record remains a caller declaration.

```text
--core-dsc J/g-core LO HI SOURCE REVISION DOC_BLAKE3 TIER melting|crystallization SCAN_K_PER_MIN CYCLE THERMAL_HISTORY CORE_COMPONENT
--dsc-point-j-g-core H
```

The second flag selects an enthalpy from the measured interval for an existing `--point`
or `--reaction-point`. The JSON field `latent_budget.total_batch` is the retained core mass
times its full-transition enthalpy. Dividing those joules by the same realization's final
mass yields `latent_budget.per_final_mass`. Varying only CO₂ escape changes the latter.
Without a DSC record, `latent_budget` is null. Quantifying usable heat after foaming, leakage,
or repeated cycling requires observations on the article.

The `modeled_step` field names the foamed stream and its zero-based index in the supplied
route. The whole-batch calculation requires one foaming step that receives all positive-mass
inputs. A subsequent split changes the amount in each resulting article; the reported batch
budget belongs to the foaming step.
