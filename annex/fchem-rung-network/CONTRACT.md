# Ideal step-growth network calculations

This crate implements the first network statistics in plan §15 and BD-116.
Inputs describe two distinct families of reactive groups on molecular populations.
Each population has a unique name, an integer functionality, a declared amount in moles
of molecules, and a precursor mass in grams. These counts and masses share a batch scale.
The chemical model assumes equal independent reactivity within each family, random A–B
bonding, and a tree-like infinite-system network with intramolecular loops excluded.

The calculated outputs describe that model under the supplied inputs. They carry
Estimated meaning with unadmitted authority. Neither exact arithmetic nor numerical
enclosure establishes empirical agreement or issues a scientific grant.

## Counted input basis

NetworkInput::new takes the A populations, B populations, and a sourced conversion interval
for family A. The group ratio is r = N_A/N_B, and family B conversion is r p_A.
The full support must keep both conversions in [0, 1]. The definition of family A stays
fixed when A is in excess. Conversion is a declared input and has no cure-time interpretation.

The number fraction on functionality f is N_f / Σ N_f. The group fraction is
f N_f / Σ f N_f. The number average is f_n = Σ f N_f / Σ N_f, and the group average is
f_w = Σ f² N_f / Σ f N_f. Gram masses enter the species sol inventory. Both distributions
are derived from the same counts, so callers cannot substitute mass fractions into branching
statistics. Populations are sorted by name before accumulation, with duplicate names refused.
Counts and masses must vanish together. Zero-functionality populations contribute precursor
mass while carrying no reactive groups.

The supported envelope is 128 populations across both families and functionality at most 64.
All rational arithmetic is checked and can return FCHEM-NUM-OVERFLOW.
Invalid supports and unsupported input domains return FCHEM-RUNG-OUT-OF-DOMAIN.

## Gel threshold

gel_point returns the exact squared threshold

p_A,c² = 1 / [r (f_w − 1)(g_w − 1)].

The square root is enclosed with the pinned FrankenSim fs-ivl. Integer-to-floating-point
conversion brackets both integer casts before interval division. When numerator and
denominator are integer squares, the exact rational root is also retained. No branching
gives an absent threshold. A threshold above the maximum attainable A conversion remains
visible with reachable = false. Exactly reaching the threshold does not establish a
positive gel fraction.

The plan's §31.5 control includes 0.06 g water as a declared ideal bifunctional linker, with
its two equivalents per molecule from PU-CONV-1. On that control the diol, triol, and water
give group-weighted f_w ≈ 2.28661453. At index 105 the ideal gel thresholds are approximately
0.638786 for a trifunctional B population and 0.903380 for a difunctional B population.
The network mass basis is the declared precursor inventory.

## Verification

tests/inputs.rs checks group and number weighting, mass shares, canonical population order,
excess-A conversion limits, zero and inert populations, and malformed inputs.
tests/gel.rs covers rational and irrational roots, the §31.5 controls, inaccessible thresholds,
and 1,000 seeded rational cases whose floating-point enclosure endpoints are converted back
to exact rationals before the squared-root containment check.

## Determinism class

| Calculation | Class and basis |
|---|---|
| Population counts, functionality moments, squared threshold | C0, reduced checked rationals and canonical name order |
| Root enclosure | Pinned fs-ivl outward binary64 arithmetic and its documented strict-math requirements |
| Uniform A–B bond scission: occupied-bond support | C0, checked exact rational products of retained source supports |
| Scission topology and reverse-gel threshold | Existing interval recursion and outward fs-ivl root arithmetic; conditional model enclosures |
| DiBenedetto Tg(p) | C0, checked exact rational model envelope over all declared parameter/conversion supports; Derived output |
| Linear-precursor Langley trapping and plateau split | Existing enclosed finite-path roots, exact contour weights, and outward fs-ivl arithmetic; conditional model enclosures |

The full BD-116 gates, model admission, benchmark qualification, and cross-host determinism
receipts remain separate work. This contract records the implemented numerical scope.

## Finite-component recursion and network amounts

The branching recursion encloses the physical finite-component probabilities for each
family. A no-gel input has finite-component probability one. Above the ideal threshold,
the solver brackets the nontrivial root, checks its enclosure and residual, and refuses
when the declared numerical support cannot be established. A numerical enclosure describes
this ideal model; it does not account for missing loops, unequal reactivity or phase effects.

Species sol shares use their own precursor mass fractions and functionality powers. Their
sum gives the chemical sol fraction on the participating precursor basis. The output also
contains effective strand and junction amounts, the phantom-network strand amount, and a
dangling fraction. For a conversion support, monotonicity supplies the sol and effective
amount ranges from the endpoint solutions. The dangling fraction uses a separately marked
conservative enclosure because its maximum need not occur at a conversion endpoint.
An optional point solution must lie within the original declared conversion support.

## Binding the PU recipe

The bound adapter keeps the actual formulation identity, original sourced PU property
supports and excluded feed visible. A non-point equivalent-count support requires an
explicit selected scalar within that support; the adapter does not select its midpoint.
That selection defines a conditional property realization, not a new measurement.

Pass `--select-equivalents SLOT EQ` for each ranged capacity or `--select-nominals` once for all slots.
The latter calls `compile_bound_network_at_nominals`. It evaluates each ranged participating assay at its
labelled nominal, keeps singleton assays as given and uses the PU compiler to combine disjoint OH and counted
COOH sites. Total active-H equivalent weight is a separate alternative. The NCO count uses the supplied
isocyanate mass. A missing nominal or mixing the two selection modes refuses. The report adds
`binding.equivalent_selection = "labelled-assay-nominals"` for this option and retains the original ranges,
batch, identity and selected counts. Residual water and conversion still require independent declarations.

Each participating nonwater slot needs a sourced functionality declaration. A declaration for any other slot is
refused. The refusal names the slot and says why: it is water, it is excluded, none of its groups are counted in this batch,
or the recipe does not have it. A mixture
declares fractions by molecule number and by precursor mass separately. Molecule counts
derive from the selected group count and number-average functionality; group weighting
then drives branching, while the separate mass allocation drives the sol inventory.
Each isocyanate population must contain enough mass for its own declared NCO groups.

Residual water is attributed to the ingredient slots that carry it, with exact closure to
the selected participating water amount. A ranged residual-water support requires an explicit
per-slot selection, including a zero attribution when selecting its dry endpoint. Only an
exactly zero support may omit attribution; the compiler never silently selects dry chemistry
from a moisture interval. Its mass is removed from those carrier populations
before network masses are formed. Positive participating water requires the explicit
ideal bifunctional-linker assumption. This A2 representation preserves precursor mass;
it models neither CO2 release nor a measured cured mass. Solvent, catalyst and other
explicitly excluded feed remain outside the participating precursor basis.

## Strict recipe-file input

`network` accepts a binding tail beginning `--bound-pu --recipe FILE`, with `-` for bounded UTF-8 stdin. The shared
`RecipeDecl::bind_pu` adapter supplies the validated original cards, commanded amounts and full property ranges,
without reconstructing an independent recipe from flags. File mode accepts explicit residual moisture, inactive-slot
rationales, a physical total for ratio recipes and an optional expected formulation identity; chemistry/index/route
overrides refuse. Gram recipes use their resolved commanded total and reject a different total.

The model still requires its functionality, conversion and water-connectivity declarations, and an explicit supported
equivalent-count selection for every nonsingleton reactive account. Disjoint OH and included COOH sites aggregate
under the original physical slot, so source labels never replace precursor identities. Original recipe/route/candidate
IDs and the complete recipe report remain in the bound-PU output. The mechanics path consumes the same result and
still requires its separate retained-mass and density premises.

`tests/recipe_network_cli.rs` carries the strict coating fixture into network statistics and conditional mechanics,
checks independent exact equivalent and dose values, preserves card ranges and original identities, and exercises
missing accounting, unsupported selections and contradictory overrides. Runnable commands are in
`../../docs/implementation/SR0.md`. This input adapter does not admit a network result or open an M1 schedule row.

### The J-B-01 coating file

From the repository root, run the journey's illustrative recipe through the staged solver with an explicit
trifunctional B assumption. The example uses the four original slots and no extra moisture.

```bash
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example network -- \
  --select-nominals --gel-assay-range --conversion 0.6 1 illustrative "declared conversion support" \
  --point-conversion 0.95 \
  --functionality polyester_diol 2 "ideal diol" \
  --functionality triol 3 "ideal triol" \
  --functionality hdi_trimer 3 "ideal trimer" \
  --water-network bifunctional-linker \
  --bound-pu --recipe data/journeys/j-b-01-network/recipes/network.toml \
  --residual-water-g 0 0 illustrative "all participating water is commanded"
```

The commanded 41.53 g of trimer supplies `452677/2100850` NCO equivalents under PU-CONV-1. The labelled assays
give an index of about 104.997562. The ideal gel threshold has square `6100465829017/14950724235200`.
At conversion 0.63878 this model gives a small gel fraction, while the control dosed to exactly 105 is still
below gel. This difference tests the arithmetic of the dose. The card ranges do not establish a physical
difference between films. At conversion 0.95 the conditional sol fraction is about 0.0037141.

`--gel-assay-range` reports the threshold over the full slot-equivalent box at fixed water, functionality
profiles and dose. For this recipe the root ranges from about 0.62433 to 0.65384. To see why two corners
suffice, let bᵢ be the group-weighted functionality minus one in slot i. The inverse squared threshold is
bᴮ Σᵢ(eqᵢ bᵢ) / eqᴮ, summing over A slots including water. Each bᵢ is nonnegative. High A and low B
therefore give the lower threshold. Low A and high B give the upper threshold. The solver rechecks
stoichiometric feasibility and the NCO mass of each bin at both extremes. A slot that can switch
participation or an unsupported corner refuses only this range. No branching gives two absent thresholds.

The box encloses possible assay correlations without assigning probabilities. Each endpoint's reachability
applies to its own corner. The sol, strand and mechanics outputs still describe the selected assays only.

These are illustrative estimates without grants. The example reads the recipe's grade references and assay
declarations. The journey owns independent card checks. Dry volume and method-keyed thermal evidence are
absent, so this run supplies no modulus or tack verdict. The M0 stage schedule is unchanged.

## Reference volume and conditional plateau

A separately sourced reference volume converts strand and junction amounts to densities.
Actual dry density and strand molar mass require a further sourced retained participating
mass, accepted by the CLI as --dry-mass-g. The adapter does not substitute the original
precursor inventory for that retained mass and applies no automatic CO2 correction.

The strands are counted for the whole batch, so the volume and the mass must be those of the
whole batch. `NetworkDensity::of_the_whole_batch` refuses a volume at which the reactants would
weigh less than 200 or more than 3000 kg per m³, and a dry mass below half of what the gel alone
holds. `fchem network` and `fchem migrate ledger` use it. The limits find a volume in cm³ and the
values of a cut test piece. They do not find an error of less than a factor of about two.

The affine and phantom plateau calculations use the corresponding effective strand
density in nu RT. They require a caller-declared homogeneous scope, a measured Tg record
with the same declared scope and a named measurement method, and a positive temperature
margin. The entire use-temperature support must satisfy the thermal premise. Scope
matching checks the caller's declarations; it does not authenticate a phase association
against the recipe. A failed plateau premise leaves valid network results available and
reports the mechanical refusal separately. These remain conditional Estimated outputs
with unadmitted authority and no grants.

## Trapped entanglements and relaxing response

`entanglement` supplies the third permanent plateau member required by §15.2 and
BD-116.05 for an explicitly declared subset: end-linked linear precursors with two
reactive ends, independent branches, and random mixing of entanglement partners.
The caller identifies the entangling species and their exact positive contour-length
fractions. Those fractions must sum to one. Every selected species must be a positive
bifunctional population in the same network solution. Functionality alone does not
establish linear topology; the required source declaration states that assumption.
Mass fractions, number fractions, gel fraction and all functionality-two molecules
are never silently substituted for entangling contour.

For selected species i on reactive family X, the probability of an active linear
contour is `a_i = (1 - P(F_X_out))²`. With declared contour weights c_i, the model uses
`a = sum(c_i a_i)` and the Langley four-tail criterion `T_e = a²`: both ends of both
entangled chains must reach the infinite network. This criterion and the meaning of
the active-strand probability follow Tsimouri et al., *Macromolecules* 57 (2024),
Appendix eq. 14, [doi:10.1021/acs.macromol.3c02544](https://doi.org/10.1021/acs.macromol.3c02544).
The explicit contour mixture is a conditional extension of that independent-pair
criterion, not a general theory for branched, cyclic or selectively interacting chains.

`EntanglementModel::on_declared_dry_reference` requires a sourced precursor plateau
`G_N0 >= 0` in Pa, a sourced constraint factor `h` wholly in [0,1], and the same
family/phase with an explicit method and temperature/frequency applicability bands.
`G_N0` is already on the queried dry network reference volume with any dilution
accounted for by its source. The complete query must lie inside its source bands;
there is no automatic thermal shift, swelling or extraction correction. A process
command cannot substitute for either material parameter. The existing measured Tg
premise remains mandatory for every mechanical response.

The response keeps four quantities separate:

- chemical permanent shear: `(nu_e - h mu_e) R T`;
- trapped permanent shear: `G_N0 T_e`;
- the third permanent member: the sum of those two terms;
- temporary precursor-plateau amplitude: `G_N0 (1 - T_e)`.

The temporary amplitude can populate a relaxing response only; it is never an
equilibrium modulus. No relaxation time or spectrum is inferred. The model's total
in the declared precursor-plateau band is computed as chemical shear plus `G_N0`,
retaining their common precursor amplitude rather than adding two uncertain marginal
pieces. Below gel, the active-contour and trapping factors and all permanent terms
are exactly zero, even with a nonzero precursor plateau. At complete conversion of
a perfect selected linear network, `T_e = 1` and the temporary term vanishes. `h = 0`
and `h = 1` reuse the existing affine and phantom chemical members exactly. An
entanglement contribution can place the third member above the affine member; the
spread is still not a physical error bound.

The existing `network` command accepts these optional flags before `--bound-pu`:

```text
--entanglement-plateau-pa LOW HIGH KIND SOURCE
--entanglement-h LOW HIGH KIND SOURCE
--entanglement-reference FAMILY_OR_PHASE METHOD TEMP_LOW_K TEMP_HIGH_K FREQ_LOW_HZ FREQ_HIGH_HZ
--entanglement-linear-slot SLOT CONTOUR_FRACTION
--entanglement-topology-source SOURCE
```

Repeat `--entanglement-linear-slot` for each selected recipe slot. It selects that
slot's positive bifunctional population; a mixed-functionality slot still requires
an explicit contour fraction for that population. Topology and reference failures
return `FCHEM-RUNG-SLOT-SEMANTICS` within the optional entanglement output while
preserving valid network, density, affine and phantom results. The output retains
the parameter sources, contour declarations and reference bands alongside permanent
and temporary values. It stays `Estimated`, unadmitted, with no grants.

`tests/entanglement.rs` checks perfect and below-gel limits, an exact A3+B2 four-tail
control, the incorrect gel-fraction shortcut, interior uncertainty realizations,
affine/phantom endpoints, mixed contour weights, mismatched solutions and unsupported
parameters/reference states. `tests/network_cli.rs` exercises the same public command
with sourced declarations, scoped refusals and preserved chemical outputs. This
addition does not close the full BD-116 gates, add generalized chain topology, or
establish empirical validity.

## Running the illustrative J0-network recipe

The native Rust example compiles the recipe to a typed formulation identity and binds the
nominal PU properties and functionality declarations to the network command in the same
process. Fixture arithmetic uses checked rationals; preparation needs no external interpreter,
child command or JSON parsing. It prints the complete fchem.network.v1 JSON record. The default active-H
conversion is 0.95. The input recipe contains 70 g diol, 10 g triol, 0.06 g water, and a
synthetic isocyanate grade with equivalent weight 111.1 g/eq at index 105. Solvent and catalyst
remain visible as excluded feed. The sol fraction uses the participating precursor inventory.

    cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example j0_network
    cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example j0_network -- --conversion 0.95 1 --point 1
    cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example j0_network -- --conversion 0.85 0.95

The first gives an ideal gel threshold near 0.90338 and chemical sol fraction near 0.30590.
At full conversion the chemical sol fraction is near 0.028017. The third support crosses the
ideal threshold. Read gel_point, network.sol_fraction, network.species_sol and network.regime
for these results. The point field contains the optional selected conversion.

The option --isocyanate-functionality 3 changes the declared ideal functionality while
retaining the synthetic 111.1 g/eq grade assumption and its index-105 group count. This
gives the 0.638786 threshold control. Every material reference and property in this example
is illustrative. Mechanical outputs remain absent until the required reference volume and
method-keyed thermal measurements are supplied. Dry density and strand molar mass also
require the separately sourced retained participating mass described above.

`tests/j0_network_cli.rs` checks the typed recipe/PU binding, independently reduced exact
fixture masses, functionality selection, conversion and point supports, scission wiring,
bounded options and typed JSON refusal/help paths. The native entrypoint preserves the
illustrative sources and carries no scientific admission authority.

## Declared random bond scission

`RandomBondScission::uniform_independent_ab` and `solve_scission` implement the narrow
random-bond scission extension described in plan §15.2 and §15.4. BD-116.03 explicitly
leaves that extension to the later full-network scope; this addition does not close its
full gates or the kinetic-MC and fragment-distribution work of BD-153/BD-353.

The loss fraction is the fraction of **initially formed A–B bonds** deleted, with the same
independent survival probability for every such bond. Its source and bounded support are
required. A process command does not establish achieved scission. The original conversion
declaration remains unchanged. The occupied-bond probabilities are derived exactly as
`p_A,occupied = p_A,initial (1 − s)` and `p_B,occupied = r p_A,occupied`; the existing
interval branching recursion then supplies the surviving strand and junction amounts,
dangling fraction, total sol and species sol shares. The two uncertain inputs are evaluated
over their full Cartesian support, which encloses dependent supports without asserting a
joint probability law or statistical independence of the input uncertainties.

`ReverseGelPoint` reports the conditional critical bond-loss fraction
`s* = 1 − p_A,c / p_A,initial`, with an exact rational value when available and an outward
enclosure otherwise. A fully unbranched initial support returns `NoInitialNetwork`.
A support spanning the initial gel threshold explicitly records the already ungelled
realizations, and its threshold range starts at zero. At the threshold the ideal infinite
network is absent. These are topology results; no elapsed-time law is inferred.

Sol remains on the participating precursor mass basis. Cleavage of the connecting bonds
does not delete precursor mass or establish measured extractables, fragment sizes,
diffusivities, material escape, or a chemical aging mechanism. Selective bond classes,
cleavage within a precursor, loops, further cure and bond formation require another model.
Original mechanical results remain original-state results. The CLI reports post-scission
mechanics as absent because that state needs its own reference-state and plateau premise.

The existing `network` command accepts both of these options before `--bound-pu`:

    --scission 0.05 0.1 illustrative "declared fraction of formed A-B bonds cleaved"
    --scission-model uniform-independent-ab

They add a separate `scission` object to the JSON record while retaining the original
`network`, `binding`, `densities`, and `plateau`. The explicit model is required; unsupported
selective cleavage or incomplete declarations refuse. The native illustrative command provides:

    cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example j0_network -- --conversion 1 --scission 0.05 0.1

`tests/scission.rs` checks the independent A3+B3 closed forms, exact and irrational reverse
thresholds, original source preservation, complete and zero bond loss, supports crossing
gel, interior support realizations and monotonicity across 21 declared loss fractions.
`tests/network_cli.rs` drives the same public command path and checks complete declarations,
source visibility, original/post-scission separation and typed refusal paths. All results
remain conditional `Estimated` outputs with unadmitted authority and no grants.

## Sourced DiBenedetto Tg during cure

`TgParameter`, `DiBenedettoValidity`, `DiBenedettoModel` and `TgPrediction` implement the
SR1b Tg(p) model of plan §15.2 and Appendix E.4. BD-302.06 names this model as the upstream
slot for later vitrification/cure-stall events; those events, time integration, admission
and cure kinetics remain outside this implementation.

Both endpoint parameters retain their source kind, source label, positive-kelvin support,
Tg method, and family/phase label. The model refuses unlike endpoint methods or scopes.
Lambda must have its entire sourced support in (0,1]. The caller explicitly declares a
single-phase thermoset during cure and a conversion-validity interval within [0,1], with
the basis for that applicability declaration. Every query must lie wholly inside that
interval and use the same reacted-group conversion definition as the parameter source.
These labels record assertions; they do not authenticate evidence or issue an admission.

For `u = lambda p / ((1-p) + lambda p)`, the implementation evaluates `u` exactly at the
monotone endpoint corners and then encloses `Tg = (1-u) Tg0 + u Tg_infinity`. The endpoint
temperature weights are nonnegative. Taking the extrema over both ends of the `u`
support handles overlapping endpoint bands without assuming a temperature ordering.
Equal endpoints give a constant Tg without dividing by their difference. The full
Cartesian support encloses possible dependent parameter supports; no joint probability
law or physical model-error bound is inferred. Overflow refuses through the existing
checked-rational error path.

Every result retains all parameter records, validity, and conversion. `temperature_k()`
returns `QuantityInput::derived`, including at p=0 and p=1, so the prediction cannot pass
`MeasuredTg::new` or supply the measured Tg premise required for a plateau calculation.
Exact arithmetic does not turn the conditional model into a verified material property.
Bond occupancy after scission is not substituted for the initial chemical conversion.

The `cure_tg` example is usable independently of the recipe compiler. This is an
illustrative calculation with synthetic parameters and no empirical authority:

```bash
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example cure_tg -- \
  --uncured-tg-k 250 250 illustrative "synthetic uncured Tg" "DSC midpoint" "synthetic phase" \
  --fully-cured-tg-k 350 350 illustrative "synthetic cured Tg" "DSC midpoint" "synthetic phase" \
  --lambda 1/2 1/2 illustrative "synthetic lambda" \
  --validity single-phase-thermoset 0 1 "synthetic applicability" \
  --conversion 1/2 1/2 illustrative "declared reacted-group conversion"
```

The result has schema `fchem.cure-tg.v1`, normalized shift 1/3, and predicted Tg 850/3 K.
Its `authority` is unadmitted, `model_status` is Estimated, and `grants` is empty.
Success and help exit 0; a typed JSON refusal exits 2. `--help` lists the complete schema.
No curve value outside the declared conversion domain is silently extrapolated.
This model screens for possible unit errors. It requires a glass transition of at least 100 K before cure and
130 K after cure. The 130 K limit also applies to `MeasuredTg::new`. These are input limits for this model.
The model assumes Tg can stay level or rise on curing. It refuses a fully cured band wholly below the uncured
one. Bands that overlap or touch are accepted. Check endpoint order and temperature units before retrying.

The other temperatures of `network` have limits for the same reason. The use temperature must reach 100 K, and so must the
lower end of the reference band of an entanglement plateau or of a bulk modulus. Every step of the process that has a
temperature must be at 150 K or above, in a recipe file and with `--cure` and its three siblings. A value in °C above
a limit can pass.

`tests/tg.rs` covers analytic endpoints and the nonlinear midpoint, eleven exact linear
controls, an 81-case interior parameter grid, tight uncertainty limits, overlapping and
equal endpoint bands, source preservation, invalid supports, method/scope mismatches,
and rejection of every predicted Tg by the measured plateau premise. `tests/cure_tg_cli.rs`
exercises the command, exact JSON values, provenance, bounded intake and refusal paths.

## Equilibrium Young's modulus of the dry network

Plan §12.3 and BD-350.04 define the elastic conversion for a homogeneous isotropic
material. The optional network flag selects one permanent model member and supplies
a positive, sourced relaxed bulk modulus, in pascals, for the same dry state:

```text
--equilibrium-young MEMBER isotropic-dry K_LOW_PA K_HIGH_PA KIND SOURCE FAMILY_OR_PHASE TEMP_LOW_K TEMP_HIGH_K CONVERSION_LOW CONVERSION_HIGH
```

`MEMBER` selects `affine`, `phantom` or `trapped`. The trapped choice also requires
the linear-precursor declarations above. The declared bulk record covers the whole
temperature and family-A conversion supports of the network query. Scope, temperature
and conversion checks run even below gel. The caller declares homogeneous isotropy
and the shared dry reference state. The command refuses a bulk modulus outside 0.1 to
100 GPa: a dense dry polymer has about 1 to 10, so such a value is in another unit or
belongs to a foam. The library accepts any positive value.

The returned equilibrium uniaxial modulus is `E = 9KG / (3K + G)`. This function
increases in both positive bulk modulus and nonnegative permanent shear modulus, so
outward interval arithmetic at the lower and upper corners encloses the model over
the entire input box. Pre-gel E is exactly zero, including for a melt with a large
relaxing amplitude. The numerical support describes the model only. The command keeps
its original shear outputs beside the new estimate or its scoped refusal. A converted
value has no grants and the command does not install a Maxwell material card.

## Undrained simple shear at a declared film prestate

Plan §12.3 and BD-350.06 define a current-configuration tangent at fixed solvent
content. The network command accepts a dry-to-current deformation gradient in
row-major order. For example, a film held at its original lateral dimensions
and currently three times its dry thickness can use

```text
--deformed-shear phantom "coating phase" "lab XYZ" "conditioned film" "example thickness and lateral constraints" 1 0 0 0 1 0 0 0 3
```

The caller supplies the usual reference volume and plateau query. The phase
must match, and the checkpoint, orthonormal reporting frame and gradient
source must be named. This is the conditional response of the same Gaussian
chemical network with its selected affine or phantom dry permanent modulus
G₀. Changes in strand population, phase, temperature applicability, or
constitutive law under swelling require separate evidence.

At F and J = det(F) > 0, write B = FFᵀ. The material contribution to Cauchy
stress is G₀B/J up to isotropic pressure. For an incremental spatial
displacement gradient ∂uᵢ/∂xⱼ = γ, i ≠ j, the updated gradient is
(I + γ eᵢ⊗eⱼ)F. Its determinant stays J. Differentiating σᵢⱼ gives G₀Bⱼⱼ/J.
The JSON reports all six ordered planes in the named spatial frame, using
one-based axis labels. Each includes the tangent, initial shear stress and
the difference σⱼⱼ − σᵢᵢ. The latter two are independent of hydrostatic
pressure. For the example, G₁₃ = 3G₀ and G₃₁ = G₀/3. Isotropic swelling to
J=8 instead gives Gᵢⱼ=G₀/2 in every plane. A rotation applies to the rows
of F before evaluation in the reporting frame.

The command refuses a gradient that gives less than half or more than 1000 times the dry
volume. That finds stretches written in percent. The library accepts any J > 0.

Geometry uses checked rationals; the dry-modulus enclosure propagates by
outward interval multiplication. The gradient is a point declaration.
The calculation does not infer equilibrium swelling, include solvent
transport, or establish an empirical validity or admission claim.

## Loaded film stress and substrate reaction

Add a normal service load to a declared deformation with

```text
--face-normal-stress NX NY NZ LOW_PA HIGH_PA KIND SOURCE FRAME CHECKPOINT
```

The face normal is an outward direction in the current orthonormal reporting
frame and can be supplied at any nonzero scale. Both frame and checkpoint
must match the deformation. The applied scalar is the normal component of
Cauchy stress, positive in tension. Zero gives a zero **normal** load.
An oblique face can still carry shear traction, which appears in the output.

For unit direction n, B = FFᵀ and β = n·B·n, the condition n·σ·n = t fixes
σ = (G₀/J)(B − βI) + tI. The command reports the current Cauchy tensor, the
first Piola–Kirchhoff tensor P = JσF⁻ᵀ (force per original dry area), and
traction σn (force per current face area). P rows refer to spatial force and
columns to dry reference face normals. The grouping of each component retains
its shared dry modulus and applied-load supports. All values are conditional
model estimates for the supplied prestate and imposed normal stress.

For F = diag(1,1,J) with a normally unloaded top face, the signed in-plane
Cauchy stress is G₀(1/J − J), and the nominal in-plane stress on the dry
reference is G₀(1 − J²). Multiplying the latter by the original lateral
face area gives the in-plane force transmitted across that face. At J=3,
they are −8G₀/3 and −8G₀ respectively. Absolute stresses require the face
load. The tangents and stress differences remain available independently.
This operation uses a supplied deformation; an uptake or adhesion failure
prediction needs its own material data and constitutive law.

## Gel thresholds from finite moment ambiguity (BD-562 subset, ADR-096)

`gel_point_over_sets` accepts two `fchem-polymer::MwdAmbiguitySet` values, a
sourced exact positive group ratio r = N_A/N_B, and an explicit Cartesian-family
premise. It preserves each family's joint mass/functionality constraints, source
identity and original support; it does not infer independence from separate
marginal measurements. If only separate family evidence is available, the
Cartesian product must be labelled as an outer relaxation. All some/every/no
verdicts quantify over that declared model support, not over a proven physical
population. A varying group ratio requires a joint stoichiometry model and is
refused; no midpoint is substituted.

The exact branching interval is r(f_w,A−1)(f_w,B−1). Integer functionalities and
globally positive group-moment denominators establish nonnegative factors.
Product extrema are exact under the explicit Cartesian premise. Finite squared
gel thresholds are the reciprocal endpoints in reverse order. Existing
`fs_ivl` operations enclose their square roots outward. `GelThresholdRange`
distinguishes `NoBranching`, finite thresholds and `UnboundedAbove`, where some
members have no finite threshold and positive branching can approach zero.
An infinite endpoint is not serialised as a floating JSON value.

`maximum_conversion_a` is min(1,1/r). `threshold_reachable` includes the critical
point (branching×p_A² >= 1); `positive_gel_at_maximum` and `positive_gel_at` use
the strict positive-gel condition (branching×p_A² > 1). Thus a bifunctional pair
at r=1 reaches criticality at full conversion without being reported as positive
gel. Point conversion queries outside the common stoichiometric interval refuse.
An ambiguity member with zero group count also refuses instead of being dropped.
Unsupported domains use `FCHEM-RUNG-OUT-OF-DOMAIN`; exact arithmetic overflow
retains its original numeric code.

`cli::ambiguity_gel` holds the command. `fchem network gel-range --input FILE|-` runs it on a document and does not offer
the synthetic control. The `ambiguity_gel` example is a bounded synthetic §13.4 control:

```text
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network \
  --example ambiguity_gel -- --conversion 7/10
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network \
  --example ambiguity_gel -- --exclude-tetrol --conversion 7/10
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network \
  --example ambiguity_gel -- --fw-upper 13/4
```

The first retains both a pure triol and equal-number diol/tetrol populations with
Mn=Mw=2000 and f_n=3: f_w spans [3,10/3] and the squared gel threshold spans
[3/7,1/2] against a bifunctional B family at r=1. At p_A=7/10, some members have
positive gel. Excluding tetrol leaves the triol alone and no positive gel at that
conversion. A new upper f_w constraint of 13/4 contracts the squared threshold
to [4/9,1/2]. The output is one strict JSON object with all supports, premises,
constraints, exclusions, source identities and exact rational intervals. It is
labelled synthetic, `Estimated`, unadmitted, with no grants. Help and success
exit 0; typed refusals exit 2 without partial results.

`tests/ambiguity.rs` authors five exact controls for the plan comparison,
measurement contraction, zero branching, unbounded thresholds, strict
criticality, stoichiometric limits and memberwise agreement with the existing
network solver. The floating root endpoints are squared in exact arithmetic to
check their outward relation to member radicands. These tests are not a qualified
G-ID-91 receipt. This adapter reports a numerical enclosure conditional on an
ideal network model, with `Estimated` physical status and no admission. General
continuous support, uncertain joint stoichiometry, nonlinear w_sol/strand
extrema and full BD-562 qualification remain open.

## Authored finite-support ambiguity documents

The same `ambiguity_gel` example also accepts `--input PATH|-`. Its
`fchem.ambiguity-gel.input.v1` document supplies both finite joint supports,
architectures, independent Cartesian-family premise, exact sourced A/B group
ratio, sourced moment intervals, optional population exclusions and an optional
exact A-conversion query. Sources and premises are explicit; neither a
distribution nor an architecture is fitted from the moments. Exclusions and
constraints enter each family atomically through `from_declarations`, including
cases where an excluded inert state would otherwise make f_w undefined.

The authored path emits one `fchem.network.ambiguity.v1` JSON record with
`input_mode: "authored"`, `synthetic: null`, `colour: "Estimated"`,
`admitted: false` and empty grants. Authorship establishes no empirical or
synthetic status. The original source text and all parsed population labels,
source kinds, architecture/support premises and exclusion records are retained.
The existing built-in example keeps `synthetic: true`.

A separate `fchem:ambiguity-gel-document` identity hashes the complete original
UTF-8 document using the existing versioned canonical encoding. It includes
metadata, comments and formatting outside the canonical mathematical family-set
IDs. Changing only a point source or source kind therefore changes the document
identity without changing the model bounds. Bounded readable documents keep
their raw text and document identity on refusal; unreadable or oversized payloads
are omitted. No accepted threshold is emitted before the complete query succeeds.

A group ratio outside 1/50 to 50 refuses, because an index of 105 written as 105 would otherwise pass as a mixture that
never gels. Intake permits at most 64 KiB, 512 lines, 2048 bytes per line, 512 bytes per field,
eight populations per family and twelve combined moment/exclusion records per
family. Complete kernel work bounds remain enforced. File and stdin readers
read at most the byte cap plus one byte, then refuse overflow. Duplicates,
unknown rows, contradictory constraints, nonfinite/exponent encodings, unsupported
ratios/conversions and missing premises refuse without defaults or midpoint
selection.

`examples/inputs/ambiguity-gel.input` supplies a fully authored illustrative
control. `examples/ambiguity_gel/README.md` documents the complete row grammar,
identity semantics and meaningful refinements. `tests/ambiguity_gel_input_cli.rs`
and `tests/ambiguity_gel_input_process.py` cover the native parser/solver entry
points, exact controls, resource/refusal paths, provenance and strict JSON. These
are authored regression checks, not a claim of Rust execution in the editing
environment or closure of the broader scientific gates.
