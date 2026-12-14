# Melting windows from an issued recipe

The [lab notebook](../../lab-notebook/README.md) connects these calculations to experiment protocols,
forecast tables, interactive plots and the results that changed the candidate designs.

The [pressure indicator study](../../lab-notebook/pressure/RESULTS.md) applies the melting model to
575 masked temperatures and tests a two-cell design. [Change the bath temperature](../../lab-notebook/pressure/indicator.html)
to see when the predicted signal fails.

Use this **off-graph research calculation** to compare two arrangements of the same PCM inventory.
It reads the JSON emitted by the Rust `recipe` example. All thermodynamic results are **Estimated**.
This is an independent Python reference for BD-554. It does not issue an enclosure receipt, a probability
law, a measurement or a grant. It has no dependency on a literature database.

| Question | Program |
|---|---|
| How much melts between two temperatures, including possible weighing extremes? | `melt_window.py` for ideal liquids |
| What is the last-solid temperature? | `liquidus.py` for one liquid |
| What are the excess energy and heat capacity of a homogeneous liquid? | `mixing.py` |
| Does a binary liquid split? How much heat is available in a nonideal melt interval? | `coexist.py split` or `coexist.py window` |
| When does melting start and finish if the crystals can mix? | [Run a binary phase diagram](#allow-mixed-crystals) |
| Which blend still absorbs heat after reuse, and does it beat a pure ingredient? | [Equilibrium and contact search](#search-a-composition-grid) with `screen.py` |
| How fast does heat enter a layered article? | [`slab.py` and `exposure.py`](#heat-flow-over-time) |
| How well does this reproduce measured panel temperatures and fluxes? | `heat_meter.py` |
| What happens when a finite probe touches a compressed sample repeatedly? | [`cycles.py`](#finite-contact-rest-and-reuse) |
| What if some whole-batch observations occur more often? | [Run the counted example](counted/README.md) with `cycles.py blend` or use `reversible.py --empirical` |
| How do final mass and retained loading affect heat uptake? | [Run the finished article example](counted/README.md#using-the-finished-weighing) with `cycles.py blend` |
| Does transition heat still help on the third use of a published foam? | [`foam_contact.py`](#published-foam-comparisons) |
| How long should the sample rest between uses? | [Compare recovery intervals](#compare-recovery-intervals) against the unfilled foam |
| Does moving the same phase-change material to the front help? | [Compare layers at fixed inventory](#compare-layers-at-fixed-inventory) |
| Does pressure change that choice? | [Use measured compression inputs](#load-the-published-pu-foams) |
| Can earlier temperatures distinguish a later heat gain from a loss? | [Test a paired probe experiment](#predict-the-last-use-from-earlier-temperatures) |
| What does a sensor below the surface measure? | [`sensor.py` and `contact_replay.py`](#buried-sensor-and-real-robot-contacts) |
| Does a heated layer stay connected through its original bonds or through replacements? | [`reversible.py`](#reversible-coatings) |

## Run

Python 3.10+ suffices for ideal point estimates, mixing and ideal equilibrium screening. For heat flow, coexistence,
balance optimization and tests use NumPy and SciPy with HiGHS. Set numerical thread counts to one.
From the project root run

```sh
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -I -B "$D/test_melt.py"
python3 -I -B "$D/test_coexist.py"
python3 -I -B "$D/test_screen.py"
python3 -I -B "$D/test_slab.py"
python3 -I -B "$D/test_cycles.py"
python3 -I -B "$D/test_foam_contact.py"
python3 -I -B "$D/test_reversible.py"
python3 -I -B "$D/test_joint.py"
python3 -I -B "$D/test_liquid_response.py"
```

For a new blend, use a directory on the build SSD and choose a fresh output path for each report.
For example, with an existing `blend.toml` using `fchem.recipe.v1` and `entry_basis = "mass_g"`

```sh
run_dir=$(mktemp -d "$BUILD_SSD/scratch/melt.XXXXXXXX")
cargo run --locked -p fchem-formulation --example recipe -- blend.toml > "$run_dir/feed.json"
python3 -I -B "$D/melt_window.py" "$run_dir/feed.json" cards.json 299.15 303.15
cargo run --locked -p fchem-formulation --example recipe -- weighed blend.toml weighing.toml > "$run_dir/weighed.json"
python3 -I -B "$D/melt_window.py" "$run_dir/feed.json" cards.json 299.15 303.15 --weighed "$run_dir/weighed.json"
```

Omit an optional input such as `--weighed`, `--sample` or `--activity` to use the default. If supplied, the
path must point to a JSON object with unique keys and finite numbers. An empty path or a file containing
only `null` causes a refusal. A field inside an object can still be null where the protocol allows it.

Use only intact, nonreacting, nonvolatile molecular ingredients with positive mass. Supply trusted compiler
reports. The tool checks slot maps, grams, totals, calibration support, formulation and recipe bindings.
It cannot authenticate JSON or establish the applicability of the supplied pure properties.

* With no packages or route, assume one liquid. A single explicit mix of every slot works too.
* To model physically isolated cells, use one complete `premix` per package, such as
  `ops = ["premix A1+A2", "premix B1+B2"]` with the respective slots in packages A and B.
  To pool the material, append `"mix A:B"`. A missing or repeated input fails. Isolation, no migration
  and perfect mixing within each cell are assumptions. The compiler does not establish that seals work.
* Key `cards.json` by each slot's **ingredient.id**, including the prefix. Repeated identities
  in a mixed cell share a single chemical potential. Example of the shape with synthetic values

```json
{
  "replace-with-first-ingredient-id": {"g_mol": 100, "tm_K": 330, "fusion_J_mol": 20000},
  "replace-with-second-ingredient-id": {"g_mol": 140, "tm_K": 345, "fusion_J_mol": 32000}
}
```

`delta_cp_J_mol_K` optionally gives constant liquid minus solid heat capacity. Default zero.
The command and optional selected point report liquid mass fraction and enthalpy relative to an all-solid
reference at each temperature. `window_J_g` is the difference per gram of **entire feed**. Excludes solid
sensible heating, container mass and heat loss. A negative difference is possible for negative ΔCp.
An endpoint right on a eutectic or pure melt requires a phase fraction and the program refuses there.

## Reversible coatings

Run the synthetic example, then inspect the first interface cell and the uniform control.

```sh
python3 -IB "$D/reversible.py" "$D/reversible.json" |
  jq '.command | [.layered, .pooled_control][] | .cases[] |
      [.ineffective, .layers.interface.events_by_cell[0], .layers.body.min_index]'
```

The two bifunctional and tetrafunctional precursor inventories are split between a 22 g skin and an
88 g body over 0.1 m². The synthetic example gives three interface crossings at zero loss. Its pooled
control stays above threshold. Both use the same mass, geometry, boundary temperatures and contacts.
The example contains illustrative rate constants. Substituting a different chemical system requires
its own rates, functionality, thermal properties and equivalent masses.

For an issued recipe, omit `illustrative_g` from your study JSON. Use the two `ingredient.id` strings as
precursor IDs in A, B order. Each layer lists the corresponding two slot names, also in A, B order.
The first layer faces the front plate. Use an intact premix per layer, or a single homogeneous feed.
The model assumes all dispensed mass stays in the film. It refuses volatile feeds, incomplete premixes
and a final mix presented as separate layers.

```sh
python3 -IB "$D/reversible.py" study.json --feed feed.json
python3 -IB "$D/reversible.py" study.json --feed feed.json --weighed weighed.json
python3 -IB "$D/reversible.py" study.json --feed feed.json --sample joint.json
```

* `--weighed` takes a Rust support report including normalization, without a selected balance point.
  For each layer, two complete batches attain the low and high A/B mass ratios. At fixed calibration
  use opposing indication endpoints, then test the four calibration corners because the ratio is
  monotone or constant in offset divided by scale. Other indications stay at their midpoints.
  Each witness uses one shared calibration. These scenarios bound the mass ratio only.
* `--sample` uses the same sourced joint reports as `coexist.py`. The command stays separate from each
  draw. Each batch sets both the thickness and site concentrations. No probability law is inferred.
  Report identities are compared as provided. Their authenticity requires separate evidence.

Each precursor has a fixed number of sites per molecule and an equivalent mass in grams per mole of
sites. Each channel consumes one A and one B site. For extent `z_i` in mol/kg and total extent `z`,
the rate is `kf_i (a-z)(b-z) - kr_i z_i`. Use natural logs of Arrhenius prefactors in kg/(mol s)
and 1/s, and activation energies in kJ/mol. The model assumes elementary reversible channels with
constant prefactors, so the association heat is `Ef - Er` kJ/mol. The initial unreacted mixture ages
isothermally for `age_s`. The heat ledger starts after aging. During the run, reaction heat and
finite-volume conduction evolve together. No species cross the layer boundary.

Plate rows give elapsed seconds, front K and rear K with linear interpolation. Contact resistances
use m² K/W. A null rear resistance insulates that side. At each knot, compare the sum of channel
extents with `equilibrium_total_mol_kg` at the same local temperature. The equilibrium comparison
leaves the evolving chemistry untouched. Every `ineffective` fraction removes that share of bonds
independently for branching only. This sensitivity leaves heat and reaction rates unchanged.

The reported index is `(1-loss) z sqrt((fA-1)(fB-1)/(a b))`. A value above one supports a gel in the
ideal random tree model. The layer gel mass fraction averages local gel fractions by mass. It cannot
establish connectivity across interfaces, tack, detachment, healing or mechanical strength.
Read `initially_above` alongside each local event list. Times start at the first plate knot. The solver
refines bracketed changes on its adaptive steps and the `probe_s` grid. Tangencies or shorter excursions
can escape detection. Repeat with smaller steps and more cells for critical comparisons.

### What survives bond exchange

Set `track_from_knot` to the zero-based plate row at which to start tracking bonds. It defaults to zero,
immediately after aging. Changing the reference leaves the reaction, conduction and heat ledger unchanged.
For each channel and cell, `surviving_mol_kg` starts at the reference extent and decays by
`exp(−∫ kr_i(T(t)) dt)`. Three-point Gauss quadrature uses the local temperature on every solver and probe
subinterval. A re-formed bond counts toward current connectivity only. This treats the first dissociation
as irreversible for tracking, even if the same partners later recombine.

```sh
python3 -IB "$D/reversible.py" "$D/reversible.json" |
  jq '.command.layered.cases[0].layers | map_values({
    first_cell_loss_s: .first_survivor_loss_interval_s_by_cell[0],
    current: .network_at_knots[2], surviving: .surviving_network_at_knots[2]})'
```

In the synthetic example the body stays above the branching threshold. At 2,952 s its current network has
about 0.301 mol of effective strands per kg. Restricting the calculation to unbroken bonds gives zero
effective strands. Individual bonds can still survive. These are local random-tree estimates. They do
not measure mechanical memory, stress relaxation, exchange between neighboring chains or peel force.

* `network_at_knots` uses all current bonds. `surviving_network_at_knots` uses just the reference bonds
  that have never broken. Entries before the reference are null for the latter. Both apply the same
  independent ineffective-bond fraction. The calculation assumes equivalent sites and random mixing
  within a cell, without loops or preferential bond lifetimes by network position.
* In each precursor family the number of paths to the infinite cluster is binomial given the site
  probability from the branching equations. A molecule with `m ≥ 3` such paths contributes one junction,
  `m/2` effective strands and `(m−2)/2` phantom strands. Layer averages use local mass weights.
  `min_cell_strand_mol_kg` reports the weakest cell. `min_cell_strand_ratio_to_reference` takes the minimum
  **after** dividing each cell by its own reference count. It is null before the reference and whenever
  any denominator is zero. Current counts can grow beyond the reference.
* `first_survivor_loss_interval_s_by_cell` gives the two adjacent numerical sample times around the
  first loss in the unbroken network. These are elapsed program seconds. A null interval with
  `above_at_reference` true means no loss during observation. With false, there was no initial network
  to lose. These intervals describe the numerical grid and carry no experimental uncertainty estimate.

### Conditional frozen shear

An optional `dry_response` object maps requested layer names to cards. Each card needs these fields.

| Fields | Meaning |
|---|---|
| `precursors`, `mass_fraction_A` | The two complete precursor records in study order and the dry A mass fraction. All feed mass must remain in the layer. |
| `origin`, `phase`, `method`, `source` | Require `measured`, `homogeneous_dry`, the Tg method and the measurement source. |
| `tg_K`, `conversion_A`, `margin_K` | Measured [low, high] Tg, covered [low, high] A conversion, and a positive temperature margin. |
| `dry_kg_m3`, `density_source` | Independently specified dry reference density and its source. Identify assumptions explicitly. |

At each knot, every cell in the layer must lie within the declared chemical conversion range before
thinning and strictly above the upper Tg plus margin. Each weighing and pooled control is checked again.
An unmatched card or failed thermal premise returns `FCHEM-RUNG-PLATEAU-PREMISE` in
`frozen_shear_at_knots` while preserving the network. Malformed input fails the study. With no card
the shear field is absent. The program checks declarations and cannot authenticate the measurements.

Conditional on those premises, the two local shear scales in Pa are the current strand and phantom
amounts times dry density times RT (§15.2–3). They assume frozen topology on the observation timescale.
These **Estimated** values omit entanglement, frequency dependence, multiphase response and interfaces.
They cannot establish a film modulus, tensile strength or tack. Use a matched temperature and frequency
sweep on the prepared material to test the assumptions.

## What changes with weighing uncertainty

The support is a box of net readings with one shared positive scale and one shared additive offset.
For each of `weighed.min` and `weighed.max`, append the **array elements** of `recipe_args` as individual
arguments to the same Rust `recipe weighed` invocation. Pass the resulting JSON back via `--weighed`.
The tool checks its exact rational balance and returns `selected` for that point. A point report does
not request optimization. These witnesses describe possible weighings, without assigning likelihoods.

For constant fusion heat the ideal liquid saturation is
`s_i = exp[ΔH_i/R (1/Tm_i − 1/T)]`. For constant ΔCp integrate the same differential relation with
`ΔH_i(T) = ΔH_i(Tm_i) + ΔCp_i (T − Tm_i)`. The liquid inventory satisfies
`L = Σ min(n_i, s_i L)` in moles. Below the eutectic the stable solution is zero.
Otherwise the point solver removes supersaturated species from the fully dissolved set until the
remaining liquid closes. Each pure solid competes with one homogeneous ideal liquid.

The separate optimizer enumerates consistent solid sets at both endpoints. In a region with residual
crystals S, `L = Σ(i outside S) n_i / (1 − Σ(i in S) s_i)`. At fixed temperatures each region and
its enthalpy are linear in component inventories. With `u = offset / scale`, normalize the vector
`reading_i + u` by its total, carrying both the reciprocal total and the scaled offset through one
linear program. The same realization drives **both temperatures and every cell**. A phase boundary can
cut through the interior of the weighing box. Original box corners alone can miss a maximum.

Each extreme is replayed by the point solver after snapping to a rational reading. HiGHS, phase
classification and replay use floating point. These are numerical extrema estimates, with no outward
rounding or proof of optimality. The search is capped at ten summed component counts across the cells
and 4096 paired regions. Excludes solid solutions, compound crystals, hysteresis and kinetics.

## Test a nonideal liquid separately

`liquidus.py` predicts the **last** crystal to disappear on equilibrium heating. It also accepts a
composition without a recipe. Example input for `python3 -I -B "$D/liquidus.py" input.json`

```json
{"x":[0.2,0.8],"tm_K":[330,345],"fusion_J_mol":[20000,32000],"bracket_K":[200,400]}
```

Optional `activity` in that JSON supplies original UNIFAC. Give `counts` as one subgroup-count object per
component in order, `subgroups` as a map from subgroup name to `[main_group_name, R, Q]`, and
`interaction_K` as nested maps from main group to every other main group, in **both** directions.
Use string group names. For the recipe command, pass `--activity groups.json` with the same three fields
and `bracket_K`, but key `counts` by ingredient ID. The group assignment and rights to use
[the interaction parameters](https://www.ddbst.com/published-parameters-unifac.html) are the caller's
responsibility. No parameter table is bundled.

The solver zeros the largest solid driving force `ln(x_i γ_i) + ΔH_i/R (1/T − 1/Tm_i)` by bisection.
Use a bracket with one transition and no liquid demixing. The solver does not verify global stability.
Values are conditional on the pure crystals and constant fusion heats. The optional `last_solid`
comparison leaves ideal window heat unchanged. A nonideal heat curve also needs phase partitioning
and mixing enthalpy. Never infer useful cooling, recharge or cycle life from the last-solid temperature.

## Account for nonideal mixing

Use the same JSON for `python3 -I -B "$D/mixing.py" liquid.json` and
`python3 -I -B "$D/coexist.py" split liquid.json`. This synthetic symmetric example separates into
two liquids. Give the two directions zero interaction instead for a homogeneous control.

```json
{
  "x": [0.35, 0.65],
  "temperature_K": 300,
  "activity": {
    "model": "original",
    "counts": [{"u": 1}, {"v": 1}],
    "subgroups": {"u": ["A", 1, 2], "v": ["B", 1, 2]},
    "interaction_K": {"A": {"B": 600}, "B": {"A": 600}}
  }
}
```

Use a consistent group decomposition and parameter family. For `"model": "dortmund"` use
[modified UNIFAC groups](https://www.ddbst.com/PublishedParametersUNIFACDO.html) and replace each
directed scalar with `[A, B, C]` in K, dimensionless and inverse K. The interaction factor is
`exp(−A/T − B − CT)`. A missing pair refuses. These are empirical interactions and omit pressure dependence.

For the specified homogeneous phase, `mixing.py` returns molar excess G, H and Cp. The surface sums in
the residual free energy have temperature derivatives determined by the weighted mean and variance
of `A − C T²`. Subtract each pure-component reference at the same temperature. This implements
`Hᴱ = Gᴱ − T ∂Gᴱ/∂T` and `Cpᴱ = ∂Hᴱ/∂T` at fixed composition. Cp here excludes changes in phase amounts.
The `split` command minimizes free energy at the supplied binary feed, with only liquids allowed.

## Liquid response

Use [liquid_response.py](liquid_response.py) for density, acoustic delay, impedance and sodium
D-line refractive index of one homogeneous liquid. This [example](liquid_response.json) has synthetic
inputs. [Measured-system results and limits](../../lab-notebook/liquid-response/RESULTS.md)
cover 15 publications. All estimates are off-graph and carry no grant.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/liquid_response.py" "$D/liquid_response.json"
```

Use the same pressure, temperature and measurement protocol for all inputs to a state. Supply stable
chemical identifiers, molecular mass in kg/mol and density `rho` in kg/m³. The optional speed `c`
in m/s and index `n` must be present throughout if used. Set frequency_MHz when known. Provide all
mole fractions in `x`, including zero fractions. A binary sample's `x` is the mole fraction of its
**first** identifier. Supply only interior samples. The pure cards define the two endpoints.

- Use `interpolation="reduced"` for a sparse curve. One measured binary point fixes a constant
  departure coefficient after dividing by x(1−x). Additional points allow asymmetric response.
  The default `linear` interpolates the actual molar departures between controls and the pure limits.
- Try `interpolation="volume_reduced"` for components of very different molar volume. Divide
  the departure per ideal volume by the product of the ideal volume fractions and interpolate in
  volume fraction. The input fractions remain **mole fractions**. Use the original pure volumes
  to define the coordinate even when transferring the fitted departures to another temperature.
- For each active pair supply an experimental curve. The default `rule="kohler"` projects onto
  the pair at its normalized mole ratio. Use `muggianu` as an alternative or `additive` with
  `pairs=[]` for the pure-only reference. A missing active pair otherwise causes a refusal.
- A `target` object with `temperature_K` and new pure `components` tests a temperature change.
  It holds the molar departures fixed, with unchanged identities, masses, pressure and frequency.
  This approximation must be checked for the particular temperature interval.

The model cannot infer phase stability, reactions, uncertainty bounds or safety. The 10 mm delay
is a one-way calculation at the reported speed. It ignores attenuation and dispersion.

### Ternary and acoustic corrections

These [three prediction tests](../../lab-notebook/ternary-response/RESULTS.md) compare corrections on
published mixtures. Both commands below use synthetic inputs and produce Estimated outputs.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/ternary_response.py" "$D/ternary_response.json"
python3 -IB "$D/acoustic_transfer.py" "$D/acoustic_transfer.json"
```

[Ternary response](ternary_response.py) takes a complete three-component `reference`, all three
binary curves, a requested composition `x` and one or three measured `anchors`. Supply their
`observed` fields in the pure-card units. One point fixes a constant reduced ternary departure.
Three non-collinear points fit an affine one. The product of all three mole fractions forces the
correction to zero on each edge. An optional `target` must contain a complete state including its
own binary curves. This transfers only the ternary correction. Negative weights indicate extrapolation.
`weight_l1` measures amplification of molar residual errors and gives no confidence interval.

[Acoustic transfer](acoustic_transfer.py) takes the ordinary liquid input with a required `target`
and sound speeds throughout. It updates the pure-volume-weighted speed at the new temperature and
holds the ratio of modeled to volume-weighted speed fixed at each composition. Volume and refraction
departures remain fixed. Both the speed ratio and volume coordinate are optional modeling choices.
On acetic acid and water the volume coordinate missed six speed targets out of thirty.

## Allow mixed crystals

Run a phase diagram directly from pure-component cards. Each fraction is the mole fraction of the
**first** ingredient in each pair. For the same model on an issued recipe, pass its pair file to
`coexist.py window`, `exposure.py blend` or `cycles.py blend`. No recipe is required for the diagram.

```sh
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB "$D/coexist.py" diagram "$C/synthetic-cards.json" "$C/regular.json" 270 345 0 .1 .25 .5 .75 .9 1
python3 -IB "$D/coexist.py" window "$C/recipe.json" "$C/synthetic-cards.json" 270 345 --activity "$C/regular.json"
python3 -IB "$D/cycles.py" blend "$C/recipe.json" "$C/synthetic-cards.json" "$C/article.json" \
  "$C/protocol.json" --activity "$C/regular.json" --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --empirical "$C/observations.json"
```

In the first [illustrative pair](counted/regular.json) at equal moles, melting starts at 293.78 K and
finishes at 300.94 K. The jump at onset is 123.45 J/g. Each diagram gives `solidus_K`, `liquidus_K` and
`onset_jump_J_g`. A continuous onset has zero jump. A null means the boundary lies outside the requested
window. For a recipe, see `transitions_in_window` on the command and each joint selection. The phase
lists give mole shares and compositions. The liquid fraction and available heat use mass.

The regular model adds RT Σ xᵢ ln(xᵢ) + Ω x₁x₂ to each phase's pure molar Gibbs energies.
The enthalpy contribution is Ω x₁x₂ for temperature-independent Ω. The [solver](regular.py) finds
supporting lines for the stable compositions of both phases, including a common tangent between
two solid solutions. See [MIT's notes on miscibility gaps](https://ocw.mit.edu/courses/10-626-electrochemical-energy-systems-spring-2014/44f585f1fafca125ca338f3d72560a08_MIT10_626S14_S11lec38.pdf).
It tracks where the crystal-only and liquid-only states lose stability. The heating chart inserts
both boundaries and represents an invariant heat jump at one temperature. The remaining curve uses
the requested grid. An endpoint with an unknown phase fraction refuses.

Supply a nonempty source and one explicit pair per distinct binary, keyed by ingredient IDs in either
order. Both `solid_J_mol` and `liquid_J_mol` are required, even for zero. Zero means ideal mixing in
that phase. Omitting the activity file keeps the original pure-crystal model. A single active ingredient
in a compartment follows its pure melting curve. A ternary compartment, a nonconvex regular liquid,
an unresolved narrow interval or insufficient fusion heat to exclude re-entry is outside this solver.
It also omits polymorphs, distinct compounds and nucleation kinetics. All outputs remain **Estimated**.

**Why it matters for cooling.** On the five synthetic batch selections above, using the indicated
interaction energies changes mean front heat transfer from 13.816 to 11.900 kJ/m² on first contact
and from 8.800 to 11.765 kJ/m² on second contact. All five selections give this direction of change
at the original resolution and with 2× and 4× as many cells in both bodies and correspondingly
smaller time and temperature steps. These are sensitivity cases. Selecting a model requires phase
and calorimetry data for the actual blends.

**Can mixed crystals explain the [polyol miss](../../lab-notebook/pressure/RESULTS.md)?**
With an ideal liquid, a supporting line of the stable solids cannot exceed the pure solid values at
either end. Below the pure-crystal eutectic the liquid curve lies above that line everywhere. Solid
mixing alone therefore cannot explain an earlier onset under these assumptions.

In a post-reveal check we used the original pure inputs and swept solid Ω over 0, 3, 8, 14, 24 and
34 kJ/mol, and liquid Ω over −3, 0 and 3 kJ/mol. At 27.5 mol% erythritol, none of the six ideal-liquid
cases started melting below 84.92 °C. Holding solid Ω at 14 kJ/mol and changing liquid Ω from 0 to
−3 kJ/mol moved the estimated onset from 85.18 to 79.10 °C. The last-solid MAE across the same 15
[published figure markers](https://doi.org/10.1016/j.solmat.2017.08.005) worsened from 1.38 to
3.25 K. These trial parameters have no measured support. Independent liquid activity and solid
composition measurements would distinguish the hypotheses.

## Compare two arrangements of the same material

[two_cell.toml](two_cell.toml) is an illustrative 100 g feed. The cooler package combines decanoic and
dodecanoic acids. The warmer package adds octadecanoic acid to a different ratio of the same two acids.
Compile it as above. As a control, compile a separate copy with `"mix A:B"` appended to `ops`.
Use each resulting feed report in both windows. Supply your own pure cards and activity file keyed by
ingredient ID. Omit `--activity` to cross-check the ideal calculation.

```sh
python3 -I -B "$D/coexist.py" window feed.json cards.json 292.15 294.15 --activity groups.json
python3 -I -B "$D/coexist.py" window feed.json cards.json 300.15 302.15 --activity groups.json
```

Here `groups.json` is the activity object with an explicit model and `counts` mapped by ingredient ID.
Each saturated straight-chain acid with n carbons has one CH3, n−2 CH2 and one COOH. The two cells
share the same pure cards. Temperatures and recipes are design choices. No DSC evidence for these blends
is supplied. Compare the integrated heat in each window by measuring the separated and pooled blends
with matching scan histories. A transition shifted by even half a kelvin can change the ranking.

[two_cell_shifted.toml](two_cell_shifted.toml) tests a different allocation and a larger fraction of
dodecanoic acid in the warm package. Evaluate the same two windows with both endpoints moved together
by −0.5, −0.25, 0, +0.25 and +0.5 K. For a sensitive control, move 0.025 g from B_dodecanoic to B_decanoic
while holding the package mass fixed. When crystals of both other ingredients remain, all dodecanoic
acid in B is liquid. Its amount then sets the liquid inventory through the equilibrium mole fraction.
This is a testable modeling assumption. [Kant et al., Table 2](https://doi.org/10.1016/j.egyr.2016.10.002)
report experiments on the same three acids at other compositions. [Zhou et al., Tables 2 and 6](https://www.mdpi.com/1996-1944/19/2/356)
calculate this system but test a different ternary mixture containing myristic acid. Neither example
establishes novelty or performance. See the [calorimetry check](#ternary-calorimetry-check) before
using a calculated chart to rank materials.

For each cell the liquid free energy per mole relative to pure crystals is
`RT Σ xᵢ(ln xᵢ − ln sᵢ) + Gᴱ`. Its enthalpy on the same basis is `Σ xᵢ ΔHᵢ(T) + Hᴱ`.
The solver minimizes free energy subject to component conservation, using a lower convex chain for
binaries and linear programming for ternaries. The two endpoint assemblies are solved separately.
Liquid vertices on the same finely divided surface can appear as adjacent entries in `phases`.
Count them as numerical weights. They do not establish physically distinct liquids.

Two starting grids refine around competitive phases. A mismatch over 0.05 J/g in enthalpy,
0.0005 in liquid mass fraction or 0.001 J/mol in free energy refuses. The code also checks whether
alternative phase amounts on the supporting plane could change the answer appreciably. These checks
can miss narrow phase regions. No global error bound, solid solutions, compound crystals, heat transfer,
crystallization delay, or evidence of stable cycling is provided. At most eight cells with one to three
distinct components each. The mass denominator excludes shell, carrier and foam.

To replay joint weighings, pass `--sample sample.json` with a nonempty `source`, `origin` equal to
`illustrative` or `batch_record`, a `weighing_record_blake3` and a `reports` array of 1–64 complete
`recipe weighed` reports. Use `--balance-point SCALE OFFSET_G ROW_SOURCE` and one
`--feed-reading SLOT INDICATED_G` per slot in each invocation. Give every row a distinct source.
All reports must describe the same weighing support and recipe. The sample mean and range summarize
only these rows. Use independently sourced joint samples for empirical comparisons. Synthetic stresses
and optimized extremes cannot establish population frequencies or measurement uncertainty.

## Search a composition grid

Run `python3 -I -B "$D/screen.py" search.json`. This synthetic example uses 100 mass parts.
The second component varies from 5 through 80 parts. The first takes the balance.

```json
{
  "components": ["a", "b"],
  "scenarios": [{
    "a": {"g_mol": 100, "tm_K": 330, "fusion_J_mol": 20000},
    "b": {"g_mol": 140, "tm_K": 345, "fusion_J_mol": 32000}
  }],
  "window_K": [303, 320],
  "parts": 100,
  "bounds": [[5, 80]],
  "tolerance_parts": 1,
  "shifts_K": [-0.5, 0, 0.5]
}
```

For a ternary add a third key and a second inclusive integer interval. Each scenario is a complete
card map. For tolerance `d` the screen checks **every integer offset** from −d through d, jointly
for all minor components. Total mass stays fixed. Each shift moves both endpoints together.
The earlier three-point sample can miss a minimum for d > 1. In the [interior regression](test_screen.py)
1, 11 and 21 parts give a minimum of 4.28 J/g, while 6 parts gives just 2.20 J/g.

The default objective maximizes the minimum equilibrium J/g of active material. List the phase models
with repeated `--activity` options. Use `ideal` for separate pure crystals and an ideal liquid (the default),
or supply [regular pair parameters](#allow-mixed-crystals) for a binary. Each requested model runs
against every card map and shift. Indices start at zero in input order. A tie goes to the lexicographically
first commanded minor vector. A failed case stops the comparison. This finite search establishes
neither a probability nor a continuous bound. Check the chosen command separately with calorimetry.

### Select for repeated contact

This example uses **invented properties** for two ingredient IDs from the counted example. The search
considers one uniform premix in the same fixed article geometry, at the same loading, for all commands.
It also tries each ingredient alone. The output is an estimate with no recipe or measurement identity.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB -Werror "$D/screen.py" "$C/screen.json" --activity ideal --activity "$C/regular.json" \
  --contact "$C/article.json" "$C/protocol.json" --freeze-shift-K 0 --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --include-instant
```

The [input](counted/screen.json) spans 13 commands from 2 through 14 minor parts out of 50, with ±1 part
dispensing tolerance. The [protocol](counted/protocol.json) uses two 300 s contacts with 1,800 s rest.
Each use scores the cumulative heat entering the front face minus that of a matched sensible-only
article. Each simulation preserves its own thermal and phase history between uses. The score is the
**smallest** increment across all uses, compositions, cards, temperatures, models, freezing shifts
and requested rate assumptions. The screen chooses the command with the largest such score.

- `limiting_contact` identifies one complete history and its weakest use (numbered from 1).
  `limiting_parts` at the top level refers to the separate equilibrium minimum for the selected command.
- `equilibrium_choice` selects on equilibrium heat alone. When both models are requested,
  `ideal_choice` selects on ideal heat alone. Both alternatives are then scored under every requested stress.
- `pure_controls` holds exact single-component references at the same loading, with no minor dosing error.
  `margin_over_controls_J_m2` subtracts the larger of zero and the best pure score from the selected
  blend score. This is a difference of minima. The two limiting cases can differ.
- With no relaxation file, only instantaneous transitions run. With a file, the default score uses
  the supplied rates. Add `--include-instant` to test both. A zero-capacity chart contributes zero gain.
  An unresolved final observation, ambiguous endpoint or decreasing transition chart stops the search.
  The last case needs a heat-capacity model for the individual phases.

**Result.** Keep the first ingredient alone for this simulated duty. In the [saved run](../../lab-notebook/cooling-rate/screen.json),
the ideal and two-model equilibrium choices both use 36 + 14 parts. At 37 + 13 actual parts, with ideal
mixing, 4 K freezing shift and instantaneous response, the excess uptake falls from 11.366 kJ/m² on use 1
to effectively zero on use 2. With finite rates alone its minimum is 2.99 J/m². Switching to 48 + 2
parts reduces the two-model equilibrium minimum from 172.07 to 171.43 J/g but improves repeat use.
The neat first ingredient still wins. The second alone gives zero increment.

| Grid factor | Best blend (48 + 2) | Equilibrium choice (36 + 14) | Pure first ingredient |
|---:|---:|---:|---:|
| 1 | 6,021.6 | < 0.001 | 6,266.4 |
| 2 | 6,048.4 | < 0.001 | 6,291.5 |
| 3 | 6,055.9 | < 0.001 | 6,297.4 |
| 4, fixed commands only | 6,059.1 | < 0.001 | 6,300.1 |

All entries are minimum incremental J/m². Multiply article and probe cell counts by the grid factor
and divide `grid_K`, `step_s` and `rest_step_s` by it. The full fourfold grid exceeded the work cap.
That row checks only `bounds` of `[[2,2]]` and `[[14,14]]` with the same tolerance. The search covers
no variation in conductivity, retained loading or conditioning history outside the stated inputs.
Measured melting and freezing curves and matched repeated contacts would test this ranking.

## Heat flow over time

Run `python3 -I -B "$D/slab.py" column.json` for a stack of one-dimensional layers. This example starts
on an isothermal melting plateau with all the material solid. The hot face is held 4 K above melting.

```json
{
  "layers": [{
    "name": "slab", "thickness_m": 0.1, "cells": 400, "k_W_mK": 0.035,
    "rho_kg_m3": 50, "cp_J_kgK": 1500, "initial_K": 300,
    "melt": [[300, 0], [300, 60]], "initial_J_g": 0
  }],
  "forcing": [[0, 304, 300], [300, 304, 300]], "step_s": 0.125
}
```

Each forcing row gives seconds, front K and rear K. Temperatures vary linearly between rows.
Omit `rear_resistance` for insulation. Set it to zero for imposed rear temperature. Positive resistances
are in m² K/W. A layer's `resistance_before` is at its front and defaults to zero. The first such
resistance describes contact with the hot plate. Each layer has constant density, conductivity and
sensible specific heat. There is no lateral loss, convection within the material, expansion or damage.

Supply a nondecreasing `melt` chart of [K, cumulative transition J/g of layer] beginning at zero J/g.
Use repeated temperatures for an isothermal jump. Exclude the sensible baseline already in `cp_J_kgK`.
An optional `freeze` chart must have the same capacity and lie at lower or equal temperatures for a
given transition heat. At each step the solver retains the old transition inventory wherever the two
branches allow it. Supply `initial_J_g` whenever the temperature alone leaves several possible states.
This rate-independent approximation has no nucleation or finite growth kinetics. Without charts
the material exchanges only sensible heat.

Backward Euler acts on cell energies. Each Newton step inverts the enthalpy graph and solves a
tridiagonal system. Failed steps are bisected. At each requested time and for each layer, positive
front flux enters and positive rear flux leaves. Cumulative front minus rear heat equals the
sensible change plus transition change, up to the reported residual. `inventory_J_m2` includes the
initial transition energy. `transition_J_m2` measures the change. The balance is checked to
1e-5 J/m² plus 1e-7 times the sum of absolute ledger entries. Refine time, space and chart spacing
separately for critical comparisons. See the §38.1 GF-11 and GF-54 checks in `test_slab.py`.
Sensible energy is aggregated across phases. There are no uncertainty intervals or sustained
absorption grants.

### Compare arrangements of the same feed

Use the `two_cell_shifted.toml` recipe with the matching pure cards. Save the following as
`exposure.json`. The values are illustrative. The neat blend supplies the transition curve.
The loading, carrier and composite transport parameters are assumptions.

```json
{
  "initial_K": 295.15, "hot_K": 307.15, "times_s": [0, 10, 60, 120, 180, 240, 300, 900],
  "thickness_m": 0.01, "cells": 60, "step_s": 0.5, "grid_K": 0.05,
  "k_W_mK": 0.035, "rho_kg_m3": 50, "cp_J_kgK": 1500, "resistance_before": 0.01,
  "active_mass_fraction": 0.15, "front_to_back": ["B", "A"]
}
```

```sh
python3 -I -B "$D/exposure.py" blend feed.json cards.json exposure.json
```

For `--weighed weighed.json` use a report with one complete balance point. The same scale and offset
apply to every reading. `front_to_back` lists each isolated package once. Each layer gets its actual
fraction of the thickness at uniform density and active loading. The article uses exactly `cells`
grid cells, at least one per layer. A tie in allocating cells is resolved by layer name, so reversing
the stack preserves each layer's grid. Layer contact is perfect.
Omit the list to distribute the isolated compartments evenly. For the pooled control, also add
the final `mix A:B` operation to the recipe and issue a fresh report. A route alone cannot establish
that compartments remain isolated in a physical product.

The ideal calculation inserts the first melt at the temperature where the saturation mole fractions
sum to one. The first component to run out sets the size of that jump. Other changes are linearly
interpolated on the requested temperature grid. For regular pairs see [mixed crystals](#allow-mixed-crystals).
With UNIFAC `--activity groups.json`, the same format as
`coexist.py window`, the program samples the nonideal phase calculation instead. This can smear
jumps or miss narrow intervals. Decreasing excess heat needs a separate heat-capacity model.
The blend chart starts at the initial equilibrium state and covers only the additional transition
energy up to the hot face. The reported incremental front heat compares an otherwise identical
sensible control. It need not equal the transition heat because the two temperature fields differ.

### Start with a partially recharged article

Run `python3 -I -B "$D/exposure.py" recharge coupled.json heating.json`. Use a trusted
`fchem.weighed-article-coupled-recharge.v1` report. Keep the geometry, time, conductivity, contact,
hot temperature and sensible capacity fields from the previous example. Remove `initial_K`,
`rho_kg_m3`, `active_mass_fraction`, `front_to_back` and `grid_K`. Add the expected
`recipe_blake3`, `weighing_record_blake3`, `capsule_id`, face `area_m2`, a `heating_source`
for the heating properties and a `melt_fraction` chart such as `[[330, 0], [335, 1]]` for a
330 K onset. This shape and the constant heating heat capacity require independent support
over the full heating range. The recharge model may cover a colder range only.

The selected article mass fixes density. The final stage fixes starting temperature. Each
class contributes its crystallized fraction times its share of **melting** capacity. The program
recomputes the retained core and checks the next-melt totals and mass basis. It applies this
recovery factor once. The two scenarios use the low and high melting enthalpies for the same
selected weighing. They are conditional simulations, with no general enclosure or population
interpretation. The remaining material stays uncrystallized during heating. Neither the paired
rest observation nor the crystallization energy fraction supplies the melting inventory.

### Replay the published panel experiment

Download the original `Dataset.txt` from [Fantucci, Goia, Perino and Serra (2018), version 1](https://data.mendeley.com/datasets/ygxk82g498/1)
(CC BY 4.0). Keep it outside Git. Run `python3 -I -B "$D/heat_meter.py" /path/to/Dataset.txt`.
The program checks the file digest. It passes only time and plate temperatures to the solver,
with nominal properties taken from the workbook. Two repeats of the imposed history precede the
scored cycle. The original run froze predictions before reading numerical sensor and flux outcomes.
Replays use public historical data. Floating-point or serialization differences can change the
reported forecast digest. If it differs from the frozen digest, the replay reports numerical errors
and sets both `meets_both` and `passing_cases` to null.

| Test, 260 times each | Sensible core MAE (K) | Branch model core MAE (K) | Reduction | Both criteria |
|---|---:|---:|---:|---|
| RT28HC, 12 K | 1.949 | 0.860 | 55.9% | yes |
| RT28HC, 6 K | 1.172 | 1.063 | 9.3% | no |
| SP26E, 12 K | 1.333 | 1.077 | 19.2% | no |
| SP26E, 6 K | 0.957 | 0.873 | 8.7% | no |

Only one test met both preselected criteria of at most 1 K mean absolute core error and at least
25% improvement over the matched sensible control. The pooled 0.968 K error conceals three misses.
The output includes two interface temperatures, absolute flux magnitudes on both faces, peak core
error, bias, a common-branch comparison and mesh sensitivity. These correlated samples come from
two panel materials. This test cannot validate foam transport, blend thermodynamics or a useful life.

For a retrospective sensitivity test, append `--relaxation panel-rates.json` to the command above.
Use a single object such as `{"melt_s":30,"freeze_s":600,"source":"Illustrative sensitivity case"}`.
This changes the core in the branch and refined models only. The replay suppresses frozen pass
marks even if the chosen times yield the same forecast bytes. Applying these same illustrative times
to all four panels changed pooled core MAE from 0.968 to 0.963 K (refined 0.969 to 0.964 K).
Upper-face flux magnitude MAE changed from 7.981 to 7.976 W/m² and lower-face MAE from 7.935 to
7.981 W/m². The 12 K wax case accounts for most of the core change. This mixed result on previously
seen data gives no basis for adopting those times as material parameters.

**Post-reveal check.** Could a different initial phase fraction alone explain the mean temperature
offset? For a one-dimensional column with constant conductivities and no lateral loss or heat source,
integrate the heat equation over duration τ. In the thermal resistance coordinate the deviation of
mean temperature from the line between the mean plate temperatures is the integral of the local
change in stored heat against a kernel of magnitude at most R/4, divided by τ. Here R is total
resistance per unit area. At the symmetric panel's center that line is the average of the two plates.
If temperatures stay within the plate extrema, a generous limit on the absolute mean difference is
`R × (areal sensible capacity × temperature span + full areal transition energy) / (4τ)`.
This allows even complete phase conversion and requires no periodic return to the starting inventory.

`posthoc_storage` uses trapezoidal time averages over the recorded span. For SP26E at 6 K the
observed difference was 0.792 K and the conditional limit 0.548 K. For RT28HC at 6 K they were
0.574 K and 0.551 K. These are model diagnostics. The smaller excess especially needs measurement
uncertainties. Check sensor offsets and positions, plate contact, lateral losses and nominal
properties before adjusting phase kinetics. The original predictions and success criteria are unchanged.

## Ternary calorimetry check

**Both ideal predictions missed the targets.** [Kant et al., Tables 2 and 3](https://pure.tue.nl/ws/portalfiles/portal/106457116/1_s2.0_S235248471630049X_main.pdf#page=4)
report differential scanning calorimetry at 2 K/min on 43 commercial fatty-acid mixtures.
CLS contains decanoic, dodecanoic and octadecanoic acids. CPS replaces dodecanoic with hexadecanoic.
The study, approximate range and some peak-count information were known. A search excerpt exposed
CLS-361, so its values are excluded from the primary comparison. The other numerical endpoints
were masked by the analyst until the forecasts were frozen. This was a retrospective test.

For each composition use the three weight percentages as grams in one homogeneous 100 g sample.
Use the first temperature from `exposure.py:first_melt` between 260 and 370 K for the predicted onset.
Subtract the equilibrium heat at 260 K from that at 370 K and divide by 100 g for total fusion heat.
Compare with the first onset and the **sum** of reported peak areas. A missing second peak contributes
zero. The illustrative pure cards predated the test. Heat capacity changes were set to zero.
No mixture data were fitted. The controls use the lowest pure melting point and the unweighted
mean of the three pure fusion heats per gram.

| Family | Rows | Onset MAE / control (K) | Heat MAE / control (J/g) | Within both limits |
|---|---:|---:|---:|---:|
| CLS excluding CLS-361 | 21 | 4.22 / 15.16 | 42.68 / 48.16 | 0 |
| CPS | 21 | 7.27 / 11.54 | 52.70 / 60.63 | 0 |

Each family had to improve on each control by at least 25% and reach mean absolute errors of at
most 2 K and 20 J/g. All 42 heat predictions were high. Only five came within 20 J/g. Including
the exposed row gives pooled errors of 5.68 K and 46.69 J/g. The ideal equilibrium model predicts
one common first-melt temperature per family while all three crystals are present. Even a 5% melted
heat threshold fell inside that first jump for every row. It cannot rank those onsets.

After seeing the results, substituting the study's own pure onsets and fusion heats from Table 1
reduced the 42-row errors from 5.75 to 3.27 K and from 47.69 to 32.15 J/g. Heat was still high
on 40 rows. This diagnostic cannot distinguish missing phase behavior from a mismatch between
equilibrium enthalpy and measured peak areas. Measure both heating and cooling curves for the actual
lots, separating scan-rate effects and thermal history, before trusting a predicted reuse advantage.

## Finite contact, rest and reuse

`cycles.py` uses the same solver as `slab.py`. The hot side is a finite sensible body. At each contact,
a freshly conditioned probe touches the **same** article. Between contacts the probe is removed and
the article exchanges heat with its surroundings. Each material cell retains its grams, temperature,
transition inventory and total energy across changes in thickness. Sensible and transition changes
are relative to the start of each stage.

For a blend, reuse `exposure.json` above. Here `hot_K` is the probe's uniform starting temperature,
`resistance_before` describes the probe contact and `initial_K` is also the return ambient. Save this
illustrative protocol as `protocol.json`.

```json
{
  "source": "Illustrative finite contact, constant area, assumed loaded conductivity and fixed surface resistances",
  "probe": {"cells": 24, "thickness_m": 0.002, "k_W_mK": 0.4, "rho_kg_m3": 1000, "cp_J_kgK": 3500},
  "probe_back_resistance": null, "contact_rear_resistance": null,
  "ambient_K": 295.15, "rest_s": 1800, "rest_step_s": 3,
  "rest_front_resistance": 0.1, "rest_rear_resistance": 0.1,
  "cycles": 3, "strain": 0.25, "pressure_Pa": 4000,
  "loaded_k_W_mK": {"A": 0.042, "B": 0.042}, "cell_size_m": 0.0006
}
```

```sh
python3 -IB "$D/cycles.py" blend feed.json cards.json exposure.json protocol.json --freeze-shift-K 4
```

- List the **loaded** conductivity of every layer. For a homogeneous or evenly dispersed blend the
  key is `article`. Compression at fixed area reduces thickness by the factor `1-strain` and increases
  density by its reciprocal. Supply either one strain or an object with a strain for each layer,
  using exactly the same keys as `loaded_k_W_mK`. Values must lie in [0, 1). In `cycles.py`, pressure
  identifies the condition and the caller supplies strain and transport. Mechanical work, lateral
  expansion, leakage and contact area changes are omitted.
- A null resistance means insulation. Other values are area resistances in m² K/W. The probe back
  can exchange heat with a reservoir at `hot_K`, the article rear with `ambient_K`. Rest uses ambient
  on both faces. The output omits instantaneous contact flux at time zero. At positive times compare the two
  face temperatures on either side of the resistance. The cell-scale flag warns when the sensible
  diffusion length does not exceed the declared loaded cell size, or time is at most 1 s. Clearing
  it confers no validity. No perception or comfort prediction.
- The blend starts on the equilibrium heating branch at the initial temperature. `--freeze-shift-K`
  translates the same chart down by that many kelvin on cooling. Zero is reversible. A positive shift
  can leave energy trapped after the article returns to ambient. The shift is a sensitivity assumption,
  with no fitted kinetics or new DSC evidence. The chart covers only the heating window. Remaining
  chart capacity is the difference between the chart top and current inventory. Some of that capacity
  may be unreachable with a finite probe.
- Optional `--activity` and `--weighed` work as for `exposure.py`. In place of `--weighed`,
  `--sample sample.json` accepts the complete `coexist.py` sample format. Each selection drives a
  separate history. The terminal front-heat minima and maxima identify actual rows, including
  potentially different rows on later cycles. These are sample statistics only.
- For independent melting and freezing curves run `python3 -IB "$D/cycles.py" stack stack.json`.
  Supply `layers` as in `slab.py`, `hot_K`, `times_s`, `step_s` and `protocol` as above with
  `contact_resistance` added inside `protocol`. Use zero resistance before the first free layer
  and reserve the name `probe`. Free layer thicknesses and conductivities apply during rest.

For every session, `front_J_m2` is heat crossing **into the article** from the probe, equal to
probe supply minus its sensible change. It also equals article sensible plus transition change
plus rear heat within numerical tolerance. Follow `after_rest.inventory_J_m2` into the next
session's starting state. The matched sensible control undergoes its own full history.

### Finite transition times

Give a layer in `slab.py` or `cycles.py stack` an optional `relaxation` object. With `cycles.py blend`
use `--relaxation rates.json` keyed by the actual layer names. An evenly dispersed article uses

```json
{"article":{"melt_s":30,"freeze_s":600,"source":"Illustrative sensitivity case, no kinetic fit"}}
```

For isolated layers provide one entry per layer with transition heat in the chosen temperature window.
The freezing shift specifies **where** the cooling branch lies. The two time constants specify **how fast**
the transition inventory approaches each branch. Zero seconds recovers instantaneous response for that
direction. Omit the option for the original calculation.

For a step of duration Δt, a branch with time constant τ moves the fraction
`a = 1 − exp(−Δt/τ)` of the distance from the last accepted inventory q to its target Q at the
new local temperature. The solver inverts the sum of sensible enthalpy and `a Q(T)` after subtracting
`(1 − a) q` from the new specific enthalpy. This couples the transition to heat flow within the step,
including at isothermal jumps. Below the melting inventory use the heating branch, above the freezing
inventory use the cooling branch, and between them keep q. Energy transferred into latent storage
can cool an insulated sample even after the probe is removed. The rate law is exact at fixed
temperature for a single first-order process. During a ramp check convergence by reducing both time steps.
This approximation omits explicit nucleation, size distributions, ageing and leakage.

Each rate run reports a separate `instant_control_front_J_m2` with the same heating and cooling charts.
`rate_effect_front_J_m2` subtracts that control from the finite-rate result. Both controls start from the
same preparation and keep their own histories. With `--sample`, `paired_totals` sums each complete weighing
across contacts before taking extrema, retaining the witnesses. These are finite-sample comparisons.

### Published foam comparisons

Use Python 3.11+ with NumPy, SciPy and `b3sum` on PATH. The simulation calls the
[FW-50 reader](../FW-50/inspect_anchors.py) directly. Run from the repository root.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PW05 "$D/foam_contact.json"
python3 -IB "$D/foam_contact.py" PW1 "$D/foam_contact.json"
```

The example uses the local CC BY 4.0 packs. The output includes attribution, source claims, methods,
units and uncertainty fields for the foam and its unfilled comparison material. The reader checks
the seals, pack contents, rights records and journey bindings. By default the model uses the reported
bulk density, conductivity and specific heat at zero strain. The imposed probe, contact resistance,
pressure, cell size, preparation and time constants are assumptions.

* **PW05 and PW1**, compared with P05 and P1 respectively, use the fresh samples in Tables 3–5 of
  [Sobolciak et al. (2021)](https://doi.org/10.3390/polym13121987). The paraffin DSC peak temperatures
  approximate sharp transitions. The measured crystallization heat differs from the melting heat.
  The simulation uses one melting budget per gram of composite to conserve energy and reports the
  difference separately. It excludes leakage checkpoints and the higher-temperature polymer transition.
  The example restricts temperatures to 295–340 K to isolate the paraffin transition. Treat constant
  transport and use of finite-scan peaks throughout that window as modeling assumptions.
* **PUF-PCM5.0**, compared with PUF, uses the heating scan from
  [Gama et al. (2018)](https://doi.org/10.3390/ma11101896). The [PU example](foam_pu.json) uses
  303.15 K for the probe, 293.15 K ambient and a 2 K shift for the illustrative cooling branch.
  The model integrates a triangular excess heat capacity through onset, peak and end.
  Only the heating branch has tabulated temperatures. The measured energy already includes the loading.

The three comparisons answer different questions. `incremental_front_J_m2` isolates transition storage
at the same transport properties. `rate_effect_front_J_m2` isolates kinetic delay. `minus_foil_front_J_m2`
compares two actual formulations with different densities and transport. All three are **Estimated**.

With the supplied PW05 example, the front heat difference from P05 over each 300 s contact is
+2.54, −0.44 and −1.08 kJ/m². Doubling both grids and halving both time steps gives +2.54, −0.45
and −1.08 kJ/m². Changing only the rest from 300 to 1,800 s gives +2.54, +2.27 and +2.27 kJ/m².
The reversal depends on the assumed recovery time. A cooling and reheating experiment at the specified
rest times and a matched contact measurement are needed to test this prediction.

### Compare recovery intervals

Run this [sample protocol](foam_contact.json) on the published PW05 and P05 inputs.
All heat transfers are **Estimated**. The study supplies the material properties. The contact schedules,
recovery times, kinetic parameters and performance targets are assumptions.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PW05 "$D/foam_contact.json" \
  --rest-grid-s 60 120 300 450 600 900 1200 1800 --freeze-grid-s 60 600 1200 --retain-fraction 0.9
```

Each grid replaces the corresponding value in the base test. Omitting the freezing grid keeps the supplied
freezing time. The solver starts fresh for each pair of rest and freezing time, then carries each sample
through the requested uses. It checks **all** tested rests because the difference between two recovering
materials can change sign more than once.

- `--minimum-gain-J-m2` requires a strictly larger cumulative heat uptake advantage than the given threshold
  on every contact, by default greater than zero. The comparator is the unfilled foam. The separate field
  `incremental_front_J_m2` compares the filled foam with its own transition disabled.
- `--retain-fraction` requires at least this fraction of the filled sample's own first-use heat uptake
  on each use under the same assumptions. The default is zero. This ratio concerns total front heat,
  including sensible heat. It does not measure the fraction recrystallized.
- `shortest_for_gain_alone_s` checks the first condition. `shortest_sampled_rest_s` requires both.
  A null value means no sampled interval satisfied the corresponding conditions.

**The 60 s result reverses on use four.** In the [three-use run](../../lab-notebook/cooling-rate/recovery.json),
both foams absorb much less heat after a short rest. PW05 still beats P05 at 60 s but drops to 54.6% of
first-use heat in its weakest case. After observing this, we added the illustrative 90% target.
The shortest sampled interval meeting both conditions was 1,200 s. A separate
[ten-use run](../../lab-notebook/cooling-rate/recovery-ten.json) tests the two shortest intervals and
the two around the later sign change. With the 60 s rest and 1,200 s freezing time, the gain falls from
+2,151 J/m² on use three to −231 J/m² on use four.

| Rest (s) | Minimum gain over P05, 3 uses (J/m²) | Minimum fraction of first, 3 uses | Minimum gain, 10 uses (J/m²) |
|---:|---:|---:|---:|
| 60 | +2,144 | 54.6% | −1,225 |
| 120 | −163 | 68.4% | −2,017 |
| 300 | −1,666 | 83.2% | — |
| 450 | −1,379 | 86.9% | — |
| 600 | −894 | 89.0% | — |
| 900 | −23 | 91.9% | −113 |
| 1,200 | +622 | 94.0% | +585 |
| 1,800 | +1,438 | 96.5% | — |

For the ten-use run change `protocol.cycles` to 10 and pass `--rest-grid-s 60 120 900 1200`. Dashes
indicate untested combinations. For the [finer ten-use run](../../lab-notebook/cooling-rate/recovery-fine.json)
test only 1,200 s, double both cell counts and halve both time steps. The minimum gain changes from
+585 to +587 J/m² and the minimum fraction stays near 93.8%. Finer three-use checks at 60, 120, 900
and 1,200 s preserve all four signs. These are discrete sensitivity checks. Neither the minimum continuous
rest nor long-term service performance follows. A useful bench comparison would measure both samples
on contacts three and four after 60 s rests, and repeat through contact ten after 1,200 s rests.

### Compare layers at fixed inventory

Use [these volume profiles](foam_layout.json) with the published foam pairs above. The two constituents
are the filled **composite** and its unfilled counterpart. For each pair, every design and its uniform
control have the same relaxed thickness and quantities of both foams. The measured properties belong to the
original specimens. The layouts, interfaces, mixing laws and thermal responses are hypothetical.
See the [research results and replays](../../lab-notebook/cooling-rate/LAYERS.md).

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PW05 "$D/foam_contact.json" \
  --layout "$D/foam_layout.json" --freeze-grid-s 60 600 1200
```

- A profile lists equal-depth slices from probe to back. Entries are integer volume parts of the filled
  composite out of `parts`. For example, `[4,4,0,0]` with four parts places all the PW05 in the front half
  and all the P05 in the back half. The mean must equal `uniform`. All profiles use the same number of
  slices and must divide the spatial grid evenly. Adjacent identical slices form one region.
- Each distinct boundary inside the article adds the chosen `interface_m2K_W` resistance in m² K/W,
  in contact and at rest. Include zero to see the perfect-contact case. The probe contact has its own
  resistance. The uniform control has no internal boundaries.
- To test differences in surface contact, optionally include `face_resistance_m2K_W` in the layout.
  Give one absolute nonnegative probe resistance for **each named profile**. For a layout containing
  only `loaded-front`, use `{"face_resistance_m2K_W": {"loaded-front": 0.04}}` as the additional field.
  The uniform control always uses `protocol.contact_resistance`. Omitting the map applies that same
  value to every profile. This option changes only the probe boundary during contact.
- For a filled volume fraction `a`, density and volumetric heat capacity are volume averages. The
  DSC chart scales by the **mass** fraction `a ρ_filled / ρ_local`. The solver checks the resulting
  mass, sensible heat capacity and latent capacity per unit area against the two constituent quantities.
  It tests both arithmetic (parallel) and harmonic (series) averages for local bulk conductivity.
  Unmixed layers need one history for both comparisons because their conductivity is identical.
- For each contact, subtract the uniform control's cumulative front heat from the design's under the
  same bulk law, freezing time and use number. The score is the smallest of these paired differences
  across all uses and assumptions. `choice_by_minimum_paired_heat` maximizes this score and favors
  the uniform article on a tie. It makes no selection on recovery, mechanics or manufacturability.
- In each design, `worst_contact.case_index` points into `cases`. Its `uniform_index` points into
  `uniform`. Both indices start at zero. Uses start at one. Each contact records input, sensible,
  transition and rear-boundary heat in J/m². `recharged_J_m2` is the net decrease in transition
  inventory during rest. `after_rest_available_J_m2` is the full latent capacity minus the inventory
  still stored. The minimum paired difference in this quantity has its own witness.

### Load the published PU foams

Use [foam_compression.json](foam_compression.json) with any of the three published-foam commands.
The third command reproduces the first [pressure comparison](../../lab-notebook/cooling-rate/COMPRESSION.md).

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PUF-PCM5.0 "$D/foam_pu.json" --compression "$D/foam_compression.json"
python3 -IB "$D/foam_contact.py" PUF-PCM5.0 "$D/foam_pu.json" --compression "$D/foam_compression.json" \
  --rest-grid-s 60 300 1200 --freeze-grid-s 60 600 1200
python3 -IB "$D/foam_contact.py" PUF-PCM5.0 "$D/foam_pu.json" --compression "$D/foam_compression.json" \
  --layout "$D/foam_layout.json" --freeze-grid-s 60 600 1200
```

Change `protocol.pressure_Pa` in a copy of the PU test. The model accepts positive nominal pressures
through 55,000 Pa, the lower of the two stresses at 10% compression in Table 3. This is a limit on the
interpolation. It says nothing about safe operating pressure. The reader checks each grade's units,
method and observation identity against its density row. The PE pairs lack these matched anchors.
Omit `--compression` for the original zero-strain comparison.

Each of the following choices is an assumption. Describe the scenario in the required `source` string.

- **Curve.** Let `x = strain / 0.1` and let `S` be stress at 10% compression. Use
  `stress = S g x / (1 − x + g x)`. For `secant`, set `g = 1`. For `rational`, set
  `g = 0.1 E / S` using the reported compressive modulus as the initial slope. Both curves pass
  through the origin and through the measured stress at 10%. Neither resolves creep or unloading.
- **Sharing.** Each through-thickness region sees the nominal pressure. Within a mixed region,
  `equal_stress` averages the two strains by relaxed volume. Under `equal_strain`, the solver finds
  the common strain whose area-weighted stress equals the applied pressure. It uses the relaxed
  fractions as area shares. The two choices agree for an unmixed region.
- **Transport.** For a grade at strain `e`, `fixed_k` keeps its relaxed conductivity and
  `fixed_diffusivity` divides it by `1 − e`. The latter holds the grade's sensible diffusivity
  fixed as its density increases. Compute both local thermal mixing rules using the **compressed**
  volume shares. Mass fractions stay fixed. Neither option measures loaded conductivity.

The `compression` object reports the two pure-grade responses. Each `load` records regional strains,
loaded conductivity and total loaded depth. Direct and recovery comparisons give the plain control its
own `foil_load`. Each rest restores relaxed geometry and conductivity while carrying cell energies and
phase inventories forward. This assumes instantaneous elastic recovery at fixed area with no mechanical
heating. Contact and join resistances are explicit inputs. The model does not infer them from pressure.

### Predict the last use from earlier temperatures

[`probe_study.py`](probe_study.py) takes a named layout, a uniform control with the same material
inventory and a [grid of sensor assumptions](foam_probe.json). It asks whether the candidate absorbs
more heat than the control on the **last contact**. This differs from the layout score, which uses the
weakest contact across the whole duty. The [50 kPa study](../../lab-notebook/cooling-rate/PROBES.md)
includes a counterexample to relying on a single contact.

Run the 1 kPa example below from the repository root. The pressure, thermal properties and local
conductivity assumptions are in the input files. The physical thickness of the probe stays fixed.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/probe_study.py" PUF-PCM5.0 "$D/foam_pu.json" "$D/foam_layout.json" "$D/foam_probe.json" \
  --compression "$D/foam_compression.json" --refine
```

- The profile's possible probe resistances are `face_grid_m2K_W`. The uniform control keeps
  `protocol.contact_resistance`. Start from a layout without surface overrides. Each `cases` entry
  points to its matched `uniform` history by zero-based `uniform_index`. Both use the same freezing
  time and local mixing law. `gain_J_m2` is the candidate's heat intake minus the control's by use.
- The positive-time `trace` separates the probe midpoint, probe mean, both contact faces, instantaneous
  flux, cumulative front heat, probe supply and remaining latent inventory. The probe midpoint is
  the middle cell temperature or the average of the two central cells. It represents an ideal point
  sensor with no additional lag. For an insulated probe, the drop in its **mean** temperature times
  its areal heat capacity gives the transferred heat. A midpoint drop need not do so.
- The matcher uses `probe_center` during contact and optionally `rest_face` on the exposed foam at
  the end of rest. Use a conservative `cell_size_m` for both compressed and relaxed faces. Times at
  or below 1 s, or with sensible diffusion length at most this size in any case, are excluded.
  The last use and its rest never supply readings. Their simulated histories stay available for review.
- `probe_only` and `with_rest_face` count pairs of cases with opposite answers. Each earlier sample
  consists of two temperatures, one for each article. Two cases overlap if all their corresponding
  temperatures differ by at most twice `error_K`, the assumed absolute error per reading. Each prefix
  uses all eligible observations through that use. `best_single_sample` maximizes the smallest
  separation of opposing cases over the sampled channels and times. A zero gap means an exact tie.
  When the simulated cases all give the same answer there are no opposing pairs to distinguish.
- Add `--readings readings.json` to filter cases using paired readings. The following abbreviated
  example shows the format for the 50 kPa study. Match the specimen, selected profile, pressure,
  contact duration and rest duration. Use the same geometry, preparation and boundary conditions.
  Use numbers start at one. Times are seconds from the start of the named stage.

```json
{
  "source": "Illustrative simulated data, 50 kPa study",
  "specimen": "PUF-PCM5.0", "profile": "loaded-front",
  "pressure_Pa": 50000, "contact_s": 300, "rest_s": 300,
  "samples": [
    {"use": 1, "channel": "probe_center", "time_s": 60, "candidate_K": 302.454, "uniform_K": 302.416},
    {"use": 1, "channel": "rest_face", "time_s": 300, "candidate_K": 293.573, "uniform_K": 293.427}
  ]
}
```

One history must explain every reading within the declared error. If none does, the calculation
refuses. With no readings, every case remains possible. `compatible.last_use` is positive if all
remaining gains are strictly positive, nonpositive if all are at most zero, and ambiguous otherwise.
`--refine` repeats the calculation with twice the cells and half the time steps. Check
`refinement.sign_changes` for the affected case indices. Use `refinement.combined` to retain **both**
predictions for any case matching on either grid. A failed fit on either grid still refuses.
All ranges describe sampled models only. Uncertainty in the actual apparatus, calibration, freezing
curves and thermal contact needs independent measurements.

## Buried sensor and real robot contacts

For a short sensible contact use `python3 -IB "$D/sensor.py" sensor.json`. Example inputs follow.

```json
{
  "times_s": [0.1, 0.5, 1, 2, 5], "probe_K": 303, "target_K": 295,
  "probe_effusivity": 1000, "target_effusivity": 400,
  "resistance": 0.001, "beta": 0.4
}
```

Both bodies are homogeneous and semi-infinite. Effusivity is √(kρc) in J/(m² K √s). The effective
sensor depth parameter β is depth divided by twice the square root of probe diffusivity, in √s.
At zero contact resistance, the fraction of initial temperature difference seen at the sensor
is `e_target / (e_probe + e_target) × erfc(β / √t)`. With resistance, the solution includes the
time-dependent interface drop. The implementation uses the scaled complementary error function.
The flux and integral refer to the interface. The sensor temperature refers to the specified depth.

Replay the [Bhattacharjee, Clever, Wade and Kemp robot data](https://github.com/Healthcare-Robotics/thermal-ambiguity-ToH/tree/70dbe35c6096b3793ed0565656d6ff2a30fdcf5a/robot_study/test)
with `python3 -IB "$D/contact_replay.py" /path/to/robot_study/test`. Use the original 270 robot
files outside Git. The reader checks the aggregate digest before extracting the numeric buffers.
It never unpickles objects. Only the robot traces are used.

The [study](https://arxiv.org/abs/2012.02176) supplies separately calibrated effusivities of
892 for the probe, 23,664 for aluminum and 331 for pine. Use the first force reading above 2 N
to locate contact. Average from 0.7 to 0.3 s before that event for the active sensor and the
temperature proxy for the target. Use the passive sensor for ambient and the cold block channel
for chilled wood. Fit one shared β and resistance on the 30 aluminum trials in groups 1–10.
Predict the next 5 s at 200 Hz for all other trials. Freeze predictions before scoring. The replay
checks all 1,000 readings per trace and compares the forecast digest with the original. Floating-point
or serialization differences can change that digest. When `matches_frozen_bytes` is false, errors
remain available and each `passes` field is null. The pooled result never has a pass criterion.

| Held-out condition | Trials | Constant sensor MAE | Nominal model MAE | Calibrated model MAE |
|---|---:|---:|---:|---:|
| Aluminum | 60 | 1.290 K | 1.581 K | 0.140 K |
| Ambient wood | 90 | 0.294 K | 0.776 K | 0.094 K |
| Cold wood | 90 | 1.605 K | 3.034 K | 0.213 K |

The nominal model used the published effusivities with β and resistance from the example.
The calibrated predictions met the preselected ≤0.5 K criterion in each condition and reduced
both wood errors by at least 25% against both the constant sensor and a metal-only response.
The fit reached the resistance floor and is poorly conditioned. Neither the inferred resistance
nor a unique physical sensor depth is established. These are correlated measurements from one
session, with label masking by the analyst. The paper and apparatus were known. This evidence
concerns the observed sensor temperature only. It cannot qualify heat flux, cycling or foam.
