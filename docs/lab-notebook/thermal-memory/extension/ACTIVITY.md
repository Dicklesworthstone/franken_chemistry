# Can we predict the last crystal from liquid free energies?

> Forecast order is asserted for diacid.
> Git history cannot establish that these predictions preceded access to the outcomes.

**Both models missed the eutectic target.** In nine masked binary diacid systems the ideal
liquid predicted 116 of 121 interior temperatures within 3 K. It also identified the reported
solid species every time. The decisive gap was where the two liquidus branches meet. There the
study provided very few constraints. The new solver can use independent mixing energies or cell
spectra to challenge either model. The study did not provide these inputs.

[Calculator](#calculator) · [Forecast](diacid_trial.py) · [Scoring](diacid_score.py) · [Replay](#replay)

## Where a measurement would change the answer

Test **adipic acid + sebacic acid at 100 kPa**, with adipic acid mole fraction **0.45545**.
Identify the last equilibrium crystal as the sample melts. Record its composition and structure,
check the liquid composition, and distinguish the final disappearance from the first melting event.

| Conditional prediction at that composition | Last solid | Last-solid temperature |
|---|---|---:|
| Ideal liquid | Adipic acid | 396.97 K |
| Original UNIFAC | Adipic acid | 398.97 K |
| Simple diagram with the abstract's eutectic composition | Sebacic acid | Undetermined |

This is a **post-reveal experimental design**. For two separate pure solids with one simple eutectic,
the first species persists above its eutectic mole fraction, the second below. The two model switches
are at 0.39691 and 0.38245. The [published abstract](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00628.html)
places the switch at 0.514. Choose the midpoint between the reported switch and the nearer prediction.
This maximizes the distance to the nearest switch while both predictions oppose the reported diagram.
Among nine pairs this gives the largest margin, 0.05855 mole fraction. It excludes uncertainty in the
three switch locations. Both solvers also predict adipic acid at 0.42618 and 0.48473. Mixed crystals,
another phase or substantial hysteresis would call the simple diagram itself into question.

## Two other reports test the proposed composition

After selecting the experiment we searched by title and recorded the comparison rule before
reading results from the other studies. Both 2015 reports predate Wang and Hu. We compared
each unfilled binary result separately to the frozen predictions. Convert adipic mass fraction
w to nominal mole fraction (w/M₆)/(w/M₆ + (1−w)/M₁₀), using C = 12.011, H = 1.008 and O = 15.999.
The signed errors below are prediction minus report. Neither study supplies a phase assay at our
proposed composition in the accessible text.

| Binary source | Nominal adipic mole fraction | Ideal error in x | UNIFAC error in x | Ideal error in K | UNIFAC error in K |
|---|---:|---:|---:|---:|---:|
| [Garkushin et al., DTA](https://butlerov.com/files/reports/2015/vol42/6/115/15-42-6-115-19_07_201652.pdf) | 0.54405 | −0.14714 | −0.16160 | −0.748 | +0.434 |
| [Seki et al., before graphite](https://doi.org/10.1016/j.solmat.2015.05.003) | 0.56092 | −0.16401 | −0.17846 | +3.252 | +4.434 |

Both forecasts missed both compositions at 0.05 tolerance and got 1/2 temperatures within 3 K.
If these compositions locate a simple eutectic, both put the proposed test on the sebacic side.
The comparison assumes negligible pressure differences. Purity, preparation and the difference
between the nominal load and actual liquid composition could change that inference.

**What can we rule out without fitting?** At a simple eutectic both pure solids coexist with
one liquid. That fixes ln γᵢ = (Gₛᵢ − Gₗᵢ)/(RT) − ln xᵢ. For a symmetric regular solution,
gᴱ = Ωx(1−x), so both ln γ₁/(1−x)² and ln γ₂/x² must equal Ω/(RT) at that point.
The first report requires nominal activity coefficients of 0.746 and 1.359, the second 0.640 and
1.219. Opposite signs of the logarithms are already incompatible with one Ω.

Now vary each pure fusion temperature and heat across the expanded uncertainties in the original
ThermoML record, and independently allow ±3 K and ±0.05 in each reported eutectic. The constant-heat
log saturation is H(1/Tₘ−1/T)/R, so endpoints bound each pure input. Taking the outer range over
all 16 pure corners **before** comparing components gives these conservative necessary intervals.

| Source | Ω/(RT) from adipic | Ω/(RT) from sebacic |
|---|---:|---:|
| Garkushin et al. | [−3.196, −0.227] | [0.127, 2.344] |
| Seki et al. | [−4.512, −0.873] | [−0.286, 1.815] |

**Neither pair overlaps.** Even allowing Ω to depend on temperature cannot make it satisfy
both components at the same point. The widths are sensitivity tests. This result depends on
pure crystals, constant fusion heats, the chosen references and equilibrium. It neither establishes
a liquid mechanism nor rules out composition-dependent interactions.

Two other leads require separate treatment.

* [CN121318705A](https://patents.google.com/patent/CN121318705A/zh) reports a DSC peak 8.4 K above
  onset at a calculated recipe. Its equal-mass example gives about 0.420 for adipic mole fraction,
  whereas the molar masses imply 0.58052. The example labels adipic as A. The two events give
  ideal forecast offsets of −4.848 K (peak) and +3.552 K (onset), and UNIFAC offsets of −3.666
  and +4.734 K. Neither event identifies the last solid. We excluded the calculated optimum from
  experimental composition scoring.
* A [secondary abstract](https://eurekamag.com/research/111/996/111996357.php) for
  [Xie et al.](https://doi.org/10.1016/j.est.2026.125299) lists temperatures for both pairs but
  mislinks the DOI. The implied ideal and UNIFAC offsets are −4.848 and −3.666 K for C6/C10,
  −3.637 and −3.367 K for C8/C10. The C6/C10 temperature matches the patent peak. We could not
  confirm the primary text, specimen independence, endpoint or compositions. These comparisons
  stay separate. The [ternary study](https://doi.org/10.1134/S0036024416060091) also describes
  binaries, but its abstract supplies no additional numerical test.

## What was held out

We used the [Wang and Hu ThermoML record](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00628.html)
for saturated straight-chain C6–C10 **dicarboxylic** acids. These are different compounds from the
[Bradley monocarboxylic acids](ACIDS.md). The forecast received the five pure controls from the
same study (normal melting temperatures and molar fusion heats), molecular identities and formulas,
pressure, sorted unique liquid compositions and the [original UNIFAC parameters](https://www.ddbst.com/published-parameters-unifac.html).
The calculation assumes constant fusion enthalpies, negligible pressure shifts to 100 kPa, one
homogeneous liquid and separate pure solids. Each diacid has two COOH and n−2 CH₂ groups.

One operator projected the input, froze the forecast in a separate directory and then scored the
mixture measurements, crystal identities and eutectics. The abstract was withheld too. The scorer
repeats the projection after erasing outcomes and reversing order, rejects an identity swap and
reproduces the forecast. Composition sampling can still reveal study design. There was no independent
custodian. All outputs are **Estimated**, with no admission or grants.

| Model | Interior MAE | Equal-pair MAE | Worst | Within 3 K | Correct single species | Eutectic MAE | Within 3 K |
|---|---:|---:|---:|---:|---:|---:|---:|
| Linear in mole fraction | 6.412 K | 6.366 K | 16.778 K | 37/121 | — | — | — |
| Ideal | 1.238 K | 1.240 K | 4.474 K | 116/121 | 121/121 | 1.560 K | 6/9 |
| Original UNIFAC | 1.322 K | 1.327 K | 5.727 K | 112/121 | 121/121 | 1.942 K | 6/9 |

All 139 rows counted. The 18 pure endpoints each came within 3 K (MAE 0.0495 K, worst 0.801 K).
Neither model abstained or tied. The frozen rule requires both interior MAEs below linear and
at least 75% success separately on temperatures, single species and structured eutectic temperatures.
UNIFAC also had to beat ideal on both MAEs. Both missed the required seven eutectics. The same
three pairs failed for both models, C7/C9, C7/C10 and C8/C10. Ideal interior hits by chain parity
were 37/39 even–even, 64/67 mixed and 15/15 odd–odd. Only one pair was odd–odd.

**Why 121/121 can mislead.** The gap between the closest samples with opposite solid assignments
spans 0.29833–0.40285 mole fraction across the nine pairs. The two predicted switches and the
abstract composition all fall inside each gap. Against the abstract, both predictions come within
0.05 mole fraction only 4/9 times. The C8/C9 abstract entry required reversing component order.

Five of nine abstract temperatures differ from the structured values by more than the expanded
uncertainty listed for the latter. The largest difference is 5.66 K for C8/C10. The two sources
may describe different determinations. Using the abstract instead would give both models 7/9 hits,
with MAEs of 1.582 and 1.828 K. This secondary check leaves the original failures intact.

## Calculator

[thermal.py](../../../delivery/BD-554/thermal.py) accepts four new operations.
The [implementation](../../../delivery/BD-554/thermal_activity.py) separates thermodynamics
from the choice of a model or source of energies.

* `liquid_support` takes a binary `pair`, `pressure_Pa`, `T_K`, `x_first` and `samples`
  such as `[{"x_first":0.5,"mixing_G_J_mol":[-1500,-1490]}]`. Include the target composition.
  Supply simultaneous bounds on **total** molar mixing Gibbs energy, including ideal entropy,
  relative to pure liquids at the same temperature and pressure. The endpoints are zero.
  Optional [pure phase functions](ACIDS.md#fixed-pressure-calculator) add a test against
  precipitation. Alternatively supply `cells` as below, including both pure endpoints.
* `liquidus_from_gibbs` requires those phase functions. Replace the single temperature with
  increasing `temperatures_K` and supply one list of samples per temperature in `tables`, or
  one fixed set of cell spectra. The bracket runs from the warmest excluded liquid to the coldest
  undersaturated liquid. This assumes positive partial fusion heats throughout. Detectable reversals
  and unbracketed transitions are refused. Temperatures between samples are never interpolated.
* `group_phase_curve` is the empirical comparison. Use [phase_curve](PARAFFINS.md#calculator)
  with separate crystals, `counts` by identity and one `parameters` table. Alternatively
  [assign groups from SMILES](../../../delivery/BD-554/BATH.md#start-from-structures).
  Original UNIFAC takes directed interaction temperatures. The Dortmund model takes a
  directed triple for every interaction. Both models check analytical activities against
  sampled bulk energies. Neither sampled convexity nor ordinary fusion is guaranteed
  between samples.
* `eutectic_requirements` takes `pair`, `pressure_Pa`, `phases`, `temperature_interval_K` and
  `x_first_interval`. It returns the natural-log activity coefficients required by coexistence,
  the two Ω/(RT) intervals and any conflict with pure-liquid stability. Overlap is inconclusive.
  This inverse calculation consumes an observation and never feeds the predictive path.

For stable mixing energy g(x), the [common tangent construction](https://web.gps.caltech.edu/~asimow/tutorial1.html)
gives RT ln a₁ = g + (1−x)m and RT ln a₂ = g − xm for a supporting slope m. The greatest convex
curve below the upper limits must reach all lower limits. At the target, lower g as far as chords
to the other upper limits allow. Then require g + m(z−x) ≤ U(z) at each sampled z. This gives the
outer intercept extrema because further raising g narrows the slope range and raises the minimum
intercepts. Both crystal inequalities must hold for **the same slope**. Testing them separately
can admit incompatible liquid chemical potentials.

Run this synthetic 256-molecule example from the repository root. All configurations have equal
energy and volume. The multiplicity counts placements of A, with no fitted liquid interaction.

```sh
python3 -IB -Werror - <<'PY'
import json, math, subprocess, sys
def phase(g, h):
    return dict(g_ref_J_mol=[g,g], h_J_mol=[[h,h],[h,h]])
pure = dict(pressure_Pa=100000, grid_K=[200,400], liquid=phase(4000,12000),
            crystals={"alpha":phase(0,0)})
cells = [dict(counts=[i,256-i], states=[dict(energy_eV=0, volume_A3=25600,
                                             degeneracy=math.comb(256,i))]) for i in range(257)]
req = dict(operation="liquidus_from_gibbs",
           inputs=dict(pair=["A","B"], pressure_Pa=100000, x_first=.5, phases=dict(A=pure,B=pure),
                       temperatures_K=[230,262.5,262.8,263,280], cells=cells))
cmd = [sys.executable, "-IB", "-Werror", "docs/delivery/BD-554/thermal.py", "-"]
print(subprocess.check_output(cmd, input=json.dumps(req), text=True))
PY
```

The last-solid bracket is **262.5–263 K** with 262.8 K unresolved. The ideal bulk limit is
12000/(40 + R ln 2) = 262.22 K. The finite cell has mixing entropy R ln C(256,128)/256.
Use consistent microstate counting, volumes in Å³ and energies in eV per cell. The solver cancels
common species energy offsets before summing states. Sampling, bulk convergence, missing phases
and numerical error remain outside the input intervals.

The post-reveal `--audit` path supplies only three bulk free energies per temperature to the
bracket solver, using the same pure controls and group parameters as the analytical forecast.
All 121 analytical temperatures lie in their brackets after 14 subdivisions from 150–500 K.
Each bracket is 0.02136 K wide. This tests agreement between implementations. Both calculations
can share a physical error.

### Try a temperature-dependent liquid

For this synthetic control both pure substances melt at 300 K. They have one crystal
apiece, an enthalpy of fusion of 12,000 J/mol and equal group sizes and surfaces.
Run from the repository root.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"group_phase_curve","inputs":{
  "pair":["A","B"],"target_x":[0,0.2,0.5,0.8,1],
  "phases":{
    "A":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}},
    "B":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}}},
  "counts":{"A":{"CH3":1},"B":{"ACH":1}},
  "parameters":{"model":"dortmund","subgroups":{"CH3":["1",1,1],"ACH":["3",1,1]},
                "interaction_K":{"1":{"3":[55,0.06,0.00012]},"3":{"1":[55,0.06,0.00012]}}}}}
JSON
```

Both solids can disappear last at **268.934326 K** and mole fraction 0.5.
The corresponding ideal result is about 262.22 K. With these invented coefficients,
the symmetric equation is `12000/T − 40 − R ln(1 + exp(−55/T − 0.06 − 0.00012 T)) = 0`.
The difference shows how the assumed liquid changes the prediction. It says nothing
about the accuracy of either model for a specimen.

Supply each directed triple as `[A,B,C]` in K, dimensionless units and K⁻¹ respectively.
The liquid calculation reevaluates `A/T + B + CT` at each temperature. Its enthalpy
depends on `A − CT²`. For Dortmund the solver checks the pure fusion heat floor plus
the partial excess heat at 17 temperatures per branch and at the resolved crossings.
A nonpositive or unresolved value stops the comparison. The calculation assumes a single
convex liquid and ordinary fusion throughout. Discrete checks can miss extra transitions.

The solver uses SciPy's bracketed Brent method when installed. Standalone Python
uses bisection with the same residual checks. The Dortmund and standalone reports
give the method in `root_solver`. Last-place differences between methods are numerical.
Reproduce the checks with `python3 -IB docs/delivery/BD-554/test_group_curve.py`.

### How much solid remains in the bath?

A liquidus gives a temperature. The mass of crystal left at a specified temperature
also depends on how much of each substance went into the bath. The following example
uses the same **synthetic** phases and interactions as above. It uses the graphs of
butane and methanol to assign groups, with invented group sizes, a hypothetical assay
and explicit molar masses. These are not physical phase data for those substances.

Run from the repository root with the [staged executable](../../../../annex/README.md#try-it).

```sh
F="${CARGO_TARGET_DIR:-annex/target}/release/fchem"
python3 -IB docs/delivery/BD-554/thermal.py --fchem "$F" - <<'JSON'
{"operation":"phase_assay","inputs":{
  "pair":["B","C"],"structures":{"B":"CCCC","C":"CO"},
  "molar_mass_g_mol":{"B":58.123,"C":32.042},
  "mass_fraction_first":0.7075,"mass_fraction_error":0.001,
  "temperature_K":271,"temperature_error_K":0.15,
  "decision_mass_fraction":0.04,"assay_error":0.01,
  "identified_solid":"B","assay_readings":[0.110,0.112],
  "scenarios":{"base":{
    "B":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}},
    "C":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}}}},
  "parameters":{"model":"dortmund",
    "subgroups":{"CH3":["1",0.25,0.25],"CH2":["1",0.25,0.25],"CH3OH":["6",1,1]},
    "interaction_K":{"1":{"6":[55,0.06,0.00012]},"6":{"1":[55,0.06,0.00012]}}}}}
JSON
```

At the centre of this range the ideal comparison is all liquid. The Dortmund
calculation leaves about **11.09% of the feed** as solid B. Its remaining liquid has
B mole fraction 0.52929. Both readings concern the same specimen. Their error bands
intersect at 0.102–0.120 solid by mass. Only the group model fits (`group_only`).
The `inversion` uses the assay, identified solid, pure phase data and mass balance
to infer what the liquid activity coefficient would have to be. This comparison
cannot establish the model or identify a crystal on its own.

For a different question, keep the pair, masses, structures and parameters.
Manual `counts` can replace `structures` without the executable.

| Operation | Other inputs |
| --- | --- |
| `phase_partition` | One `phases` map such as the contents of `base`, `mass_fraction_first` and `temperature_K` |
| `phase_contrast` | `scenarios`, `mass_fractions_first` as a list, both feed and bath errors, and `minimum_solid_mass_fraction` |
| `phase_readout` | The example without `identified_solid` or `assay_readings` |
| `phase_assay` | Add one to 64 repeat readings and optionally a measured crystal identity |

Every mass fraction refers to the original charge. The solver compares both pure
solids, the whole liquid and the two ways one crystal can coexist with liquid. It
checks each equilibrium against the chemical potentials. For Dortmund and for
standalone Python it finds the stationary amounts by bisection and compares their
bulk Gibbs energies. With SciPy the original model retains its bounded minimization
for scalar masses. Intervals use bisection at both mass limits for either model.
The contrast and assay require monotone solubility, one convex liquid, distinct
pure crystals, equilibrium and no loss. Exact coexistence can leave amounts
undetermined. These estimates do not address kinetics or solid recovery.

#### Let the graph supply the molar masses

Omit the `molar_mass_g_mol` line in the example to use the standard atomic weight
ranges from `structure inspect`. Look for `structure_basis.mass_source` and the
original g/mol limits under each molecule. The reader rounds the two decimal
ends outwards. The same synthetic assay still returns `group_only`. The estimates
for solid B change with the allowed inputs.

| Uncertainty included | Solid B as a percentage of initial feed |
| --- | ---: |
| Graph molar masses alone at the stated feed and temperature | 11.081–11.099% |
| Graph masses, feed and bath errors together | 10.253–11.917% |

The values are rounded for display. Use `phase_partition` for the first row and
`prediction.solid_mass_fraction_by_scenario` in `phase_assay` for the second.
All four operations also accept explicit values or ordered pairs, for example
`"molar_mass_g_mol":{"B":[58.1167,58.1276],"C":[32.0399,32.0439]}`. An explicit
map supplies both species and takes precedence. Scalar inputs keep the point
report. With intervals, `phase_partition` reports `feed_x_first_interval`,
`mass_cases` and the liquid and solid fraction ranges for each model.

For first-component mass fraction `w` and mass ratio `r = M_second / M_first`,
the first mole fraction is `wr / (1 − w + wr)`. It increases with both inputs.
The calculation varies the two masses independently. A common isotope source
could narrow this range. At a fixed bath, as the first mole fraction rises, its
crystal fraction can only increase and the second crystal fraction can only
decrease. If opposite crystals remain at the two mass limits above the eutectic,
a completely liquid composition lies between them. The maximum liquid fraction
is then one even though neither endpoint is clear. Do not combine individual
solid maxima as though they occurred at the same composition.

#### Inventory with uncertain pure phases

Use `phase_inventory` when the pure Gibbs energies have widths or the charge
might be at the eutectic. At one bath temperature the calculation only needs
both phase grids to cover the bath at the same pressure. The pure melting points
can be outside the grids. These **synthetic** inputs combine a finite cell for A
with molar functions for B. The counts and interactions illustrate the calculation.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"phase_inventory","inputs":{
  "pair":["A","B"],"temperature_K":284,"mass_fraction_first":0.4,
  "mass_fraction_error":0.002,"molar_mass_g_mol":{"A":100,"B":[199,201]},
  "phases":{
    "A":{"pressure_Pa":100000,"grid_K":[200,400],"molecules_per_cell":1,
         "liquid":[{"energy_eV":0.1,"volume_A3":110,"degeneracy":32}],
         "crystals":{"alpha":[{"energy_eV":0,"volume_A3":100,"degeneracy":1}]}},
    "B":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[3920,4080],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}}},
  "counts":{"A":{"CH3":1},"B":{"ACH":1}},
  "parameters":{"model":"dortmund","subgroups":{"CH3":["1",1,1],"ACH":["3",1,1]},
                "interaction_K":{"1":{"3":[55,0.06,0.00012]},"3":{"1":[55,0.06,0.00012]}}}}}
JSON
```

At 284 K the ideal calculation leaves **4.63–5.61% of the charge** as solid A.
Dortmund leaves **14.01–14.84%**. Both dissolve all of B. For Dortmund, 63.09–64.79%
of the original A is in the liquid (`melted_fraction_by_species`). Values here
are rounded for display. Omit `counts` and `parameters` for the ideal case alone.
The same [graph and mass options](#let-the-graph-supply-the-molar-masses) work
when supplying a group model.

For each species the largest pure driving force among its crystals determines
the first limit on dissolution. The report retains all candidates for the
lowest crystal Gibbs energy, including ties. In a single convex liquid,
solve `ln(sᵢ γᵢ) = −(G_liquid,i − G_crystal,i) / (RT)` for the saturation
mole fraction of **that species**. Use one if the pure liquid already wins.
A numerical curvature check covers the full binary liquid. The group calculation
checks the signs on both sides of each proposed interior root with directed
bounds on activity.

* If `s_A + s_B < 1`, both species are solid. There is no liquid composition.
* If the sum exceeds one, clip the feed mole fraction of A to `[1 − s_B, s_A]`.
  The crystal of the excess component accounts for the remaining mass.
* At equality, the allowed liquid amount ranges from zero to the lever-rule
  maximum. The calculation retains this possibility when the bounds overlap.

Each reported range is an outer estimate. `liquid_x_first_interval` is conditional
on liquid being present. Different extrema can come from different inputs. A
possible lowest crystal need not be present. Nothing here establishes phase
completeness, bulk convergence of a finite cell or equilibration time.

Run `python3 -IB docs/delivery/BD-554/test_phase_inventory.py` to check these cases.

#### Heat between two baths

Use `phase_heat` for one closed charge at constant pressure, with only pressure–volume
work. Keep the inventory inputs and replace `temperature_K` with `initial_K` and
`final_K`. Here is the same synthetic example warmed from 230 to 284 K.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"phase_heat","inputs":{
  "pair":["A","B"],"initial_K":230,"final_K":284,"batch_g":150,"mass_fraction_first":0.4,
  "mass_fraction_error":0.002,"molar_mass_g_mol":{"A":100,"B":[199,201]},
  "phases":{
    "A":{"pressure_Pa":100000,"grid_K":[200,400],"molecules_per_cell":1,
         "liquid":[{"energy_eV":0.1,"volume_A3":110,"degeneracy":32}],
         "crystals":{"alpha":[{"energy_eV":0,"volume_A3":100,"degeneracy":1}]}},
    "B":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[3920,4080],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}}},
  "counts":{"A":{"CH3":1},"B":{"ACH":1}},
  "parameters":{"model":"dortmund","subgroups":{"CH3":["1",1,1],"ACH":["3",1,1]},
                "interaction_K":{"1":{"3":[55,0.06,0.00012]},"3":{"1":[55,0.06,0.00012]}}}}}
JSON
```

Here the ideal model gives **68.99–70.34 J/g**. Dortmund gives **61.05–62.09 J/g**,
including 0.884–0.899 J/g from mixing. For the 150 g batch the latter estimate
is 9.16–9.31 kJ. These display values are rounded. The optional `batch_g` accepts
one positive mass or a pair of limits and adds `heat_J` alongside `heat_J_g`.

Positive heat enters the charge. Reverse the two temperatures to reverse
the sign. The `initial` and `final` inventories show which phases contribute.
For each model, `pure_phase_change_J_g` includes sensible heating, melting
and any change of crystal. `mixing_change_J_g` is the change in excess enthalpy
of the liquid per gram of **initial charge**. The liquid term uses the actual
moles in solution and the composition of that liquid. A completely solid
state has zero mixing heat and no liquid molar excess property.

On a molar grid, the enthalpy at a node uses that node's bounds. Between nodes
it uses monotonicity, with no linear interpolation. Finite cells use the
pressure-dependent energy moments of their supplied states. Only differences
on the same reference enter the balance. For an uncertain liquid composition
each directed group term includes its possible interior extremum.

The outer estimates can be wide because the two baths can share uncertain
inputs. Read `enthalpy_order` in either direction. A `decrease_on_heating`
contradicts stable equilibrium. Check the pure heat capacities, liquid
interactions, missing phases and energy references. Consistent endpoint
order alone cannot establish heat capacity along the path, usable cooling
power or bulk convergence.

Reproduce the energy balances with `python3 -IB docs/delivery/BD-554/test_phase_heat.py`.

#### Two independent weighings

When each ingredient has a scale reading, supply `grams` for the two
ingredients. The same amounts determine the batch mass, liquid fraction
and heat. This synthetic example melts two crystals with a heat of
12 kJ/mol each in the ideal model.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"phase_heat","inputs":{
  "pair":["A","B"],"initial_K":230,"final_K":315,
  "grams":{"A":[40,60],"B":[80,120]},"molar_mass_g_mol":{"A":100,"B":200},
  "phases":{
    "A":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}},
    "B":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}}}}}
JSON
```

The final liquid contains **0.8–1.2 mol**. The heat into the charge is
**9.60–14.40 kJ**. The total mass ranges from 120 to 180 g and the heat
per gram from 75 to about 85.71 J/g. Multiplying the high ends gives
15.43 kJ, but a 180 g batch requires 60 g of A and 120 g of B. The
highest heat per gram requires only 80 g of B.

* Each amount can be a positive gram reading or a pair of positive
  ordered limits. The upper batch limit is 10¹² g. Leave out `batch_g`,
  `mass_fraction_first` and `mass_fraction_error`. The same `grams`
  work with `phase_inventory` at one `temperature_K`.
* For either model, `liquid_g` and `liquid_mol` cover all liquids.
  `dissolved_g`, `solid_g`, `dissolved_mol` and `solid_mol` give
  separate ranges by ingredient. A saturation limit on one ingredient
  depends on how much of its partner is available. A eutectic can
  leave the entire charge solid. The two mass ranges can admit a
  completely liquid state even when each extreme ratio leaves a solid.
* `heat_J` includes `pure_phase_change_J` and `mixing_change_J`.
  Each ingredient keeps the same total moles in both baths. The
  calculation checks the endpoints and every amount where a different
  limit on dissolved or solid moles becomes active. These are outer
  estimates. Extremes for different quantities may occur separately.

The [structure reader](../../../delivery/BD-554/BATH.md#start-from-structures)
can supply the molar mass ranges from `structures` when using a group model.
For example, in the two-liquid calculation below, replace the line containing
`molar_mass_g_mol` and `mass_fraction_first` with the following line.

```text
  "grams":{"B":[29.05,29.07],"C":16.021},
```

Each liquid then contains about 0.5 mol in this synthetic example. Check
`group.final_liquid.layers` for the individual `liquid_mol` ranges.

Reproduce the balances with `python3 -IB docs/delivery/BD-554/test_phase_weighings.py`.

#### What if the liquid separates?

Set `"allow_liquid_split":true` with a group model in `phase_inventory` or
`phase_heat` to allow one binary miscibility gap. Without the flag both
operations require a single convex liquid. This example uses the two graphs
only for their group counts. All masses, group sizes, interactions and phase
energies are **invented** to show the effect of separation.

```sh
F="${CARGO_TARGET_DIR:-annex/target}/release/fchem"
python3 -IB docs/delivery/BD-554/thermal.py --fchem "$F" - <<'JSON'
{"operation":"phase_heat","inputs":{
  "pair":["B","C"],"structures":{"B":"CCCC","C":"CO"},
  "molar_mass_g_mol":{"B":100,"C":200},"mass_fraction_first":0.3333333333333333,
  "initial_K":210,"final_K":300,"allow_liquid_split":true,
  "phases":{
    "B":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}},
    "C":{"pressure_Pa":100000,"grid_K":[200,400],
         "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
         "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}}},
  "parameters":{"model":"dortmund",
    "subgroups":{"CH3":["1",0.5,0.5],"CH2":["1",0.5,0.5],"CH3OH":["6",2,2]},
    "interaction_K":{"1":{"6":[235,0,0]},"6":{"1":[235,0,0]}}}}}
JSON
```

At 210 K both components are crystalline. At 300 K the charge is fully liquid.
Its pooled mole fraction of B is 0.5. The two layers contain equal numbers of
molecules, but one has **13.61% B** by mole and the other **86.39% B**. The
heat estimate is **84.15 J/g**, including 4.15 J/g from mixing in those layers.
Replacing them with one liquid at the pooled composition changes the energy.

Look under `final.group.miscibility_gap` for both contact compositions, common
log activities, and the possible layers ordered by increasing first-component
mole fraction. Each `mole_share_interval` uses total **liquid** moles. The
layer enthalpies appear under `group.final_liquid.layers`. For standalone
Python, replace `structures` with `"counts":{"B":{"CH3":2,"CH2":2},"C":{"CH3OH":1}}`
and omit `--fchem "$F"`.

The [liquid flash](../../../delivery/BD-554/BATH.md#a-liquid-feed-or-one-layer-coordinate)
proposes a common tangent and checks it across the binary. The inventory
calculation brackets its slope and checks both outer branches for convexity.
A crystal can displace one or both liquids. If the saturation chemical potential
coincides with that of both layers, a range of phase amounts can satisfy the
balances. A gap in the liquid model alone does not imply two layers in the
actual charge. The calculation refuses unresolved contacts or additional
nonconvex regions. It cannot identify which layer floats.

Reproduce these checks with `python3 -IB docs/delivery/BD-554/test_phase_layers.py`.

## What does the butanoic acid contradiction require?

The [earlier test](LATTICES.md#removing-the-pure-inputs) compares two points at 84.5 kPa in
[Noshadi and Sadeghi](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2018.12.035.html).
Both name a butanoic acid crystal. Neither establishes its composition. The temperature intervals
using the reported expanded uncertainties are separated by 3 K.

Let α denote solid activity relative to the stable pure crystal. At equilibrium xγ = α aₛₐₜ.
For positive pure fusion enthalpy, aₛₐₜ increases with temperature. Therefore

`(γ_warm / γ_cold) (α_cold / α_warm) > x_cold / x_warm`.

The required product exceeds **1.53588** at nominal composition. The nominal UNIFAC liquid ratio
is 1.30335, insufficient for pure solids. The stated purity is 99 mass percent by supplier with no
purification. For sensitivity only, assume up to q = 0.01 impurity by mass in each stock, with
nonreacting molecular impurities of at least 18 g/mol. For nominal x and molar masses M of the
acid and S of the partner, the smallest fraction is x(1−q)/(1−q + q[xM+(1−x)S]/18). The largest
occurs when only the other stock is contaminated, entirely by the acid. It is y/(y+(1−q)(1−x))
where y = x + q(1−x)S/M.

This gives a lower bound of 1.44503 on the product. Adding ±0.05 composition and ±3 K temperature
stress still requires more than 1.19155. An ideal liquid with accessible stable pure solid then
requires α_warm < 0.83924 because α_cold ≤ 1. These are conditional bounds. Supplier purity does
not identify impurities, and the nominal activity calculation cannot be transferred to changed
compositions. Independent liquid activities and coexisting solid assays are still needed.

The [exposed comparison](acid_activity.py) uses all ten short-acid pairs and the
[earlier WebBook inputs](LATTICES.md#experiment). Both models accepted all rows.

| Model | Interior MAE | Equal-pair MAE | Worst | Within 3 K | Correct species | Eutectics within 3 K |
|---|---:|---:|---:|---:|---:|---:|
| Ideal | 2.916 K | 3.020 K | 11.221 K | 172/271 | 254/271 | 7/10 |
| Original UNIFAC | 5.034 K | 5.425 K | 21.431 K | 134/271 | 251/271 | 5/10 |

The 10 endpoints have MAE 0.430 K and maximum error 1.300 K in both arms. Keep the ideal
baseline for comparison. The group model has no demonstrated advantage here.

## Replay

Run from the repository root with Python and SciPy. Keep raw sources, projections and output
outside Git. The [WebBook check](webbook_snapshot.py) allows only the documented CDN token
changes. The diacid input SHA256 is `e67d23636f4ae74a37c7a7eb482963b24ab4f7b4025d80a564f6904817bce808`.
The forecast SHA256 is `6880745900b61c502ea6bac2fb6dc8d18960377e9e8ab6072e2ebc7c01fddc59`.
The scorer returns signed errors per observation, source comparisons, numerical brackets in
aggregate and the proposed experiment. The two acid studies remain separate.

```sh
E="$PWD/docs/lab-notebook/thermal-memory/extension"
RERUN=$(mktemp -d "$BUILD_SSD/scratch/acid-replay.XXXXXXXX")
cd "$RERUN" || exit
mkdir quarantine isolated
python3 -IB - <<'PY'
from pathlib import Path
from subprocess import check_output
files = {"unifac.html": "https://www.ddbst.com/published-parameters-unifac.html"}
for doi in ("10.1021/acs.jced.6b00628", "10.1016/j.fluid.2018.12.035"):
    files[doi.split("/")[1]+".json"] = "https://trc.nist.gov/ThermoML/"+doi+".json"
for cas in ("64186","64197","79094","107926","109524"):
    files[f"C{cas}.html"] = f"https://webbook.nist.gov/cgi/cbook.cgi?ID=C{cas}&Mask=4"
for name, url in files.items():
    data = check_output(["curl", "-fsSL", "--max-time", "30", url])
    with (Path("quarantine")/name).open("xb") as f:
        f.write(data)
PY
python3 -IB -Werror "$E/diacid_trial.py" project
cp -n diacid-input.json isolated/
(cd isolated && python3 -IB -Werror "$E/diacid_trial.py" predict)
python3 -IB -Werror "$E/diacid_score.py" --audit
python3 -IB -Werror "$E/acid_activity.py"
```

From that same directory run
`python3 -IB -Werror "$E/diacid_score.py" --reported "$w" "$temperature_C"` for each external report.
Use the published adipic mass percentage divided by 100 for w, and the unfilled binary melting
temperature in degrees Celsius. This mode checks the input and forecast digests again.
