# Why changing the crystal model cannot rescue this screen

> Forecast order is asserted for lattices.
> Git history cannot establish that these predictions preceded access to the outcomes.

**The masked forecast failed.** Separate pure crystals predicted the assigned species correctly
in 326 of 346 interior observations. Only 234 temperatures landed within 3 K. With the same
pure functions and an ideal liquid, even adding arbitrarily stable new crystals can give at most
250 hits. The required count was 260. The most informative next measurement is liquid activity
with confirmed crystal identity in the two butanoic acid mixtures below.

The [follow-up study](ACTIVITY.md) tests how impurities and solid composition affect that conclusion.
It also compares ideal and nonideal liquids on nine additional masked diagrams.

[Calculator](#calculator) · [Prediction](lattice_trial.py) · [Scoring](lattice_score.py) · [Replay](#replay)

## Experiment

We selected published binary systems by metadata, complete pair coverage, composition data and
availability of pure controls. The first three studies provided normal melting temperatures
and fusion heats. For the fourth we used separate NIST WebBook medians of Tfus and fusion heat
([C1](https://webbook.nist.gov/cgi/cbook.cgi?ID=C64186&Mask=4),
[C2](https://webbook.nist.gov/cgi/cbook.cgi?ID=C64197&Mask=4),
[C3](https://webbook.nist.gov/cgi/cbook.cgi?ID=C79094&Mask=4),
[C4](https://webbook.nist.gov/cgi/cbook.cgi?ID=C107926&Mask=4),
[C5](https://webbook.nist.gov/cgi/cbook.cgi?ID=C109524&Mask=4)).
Temperatures accompanying heat records do not enter the Tfus median. The medians need not
describe a common specimen. Each phase has constant enthalpy here. We assumed negligible pressure
shifts from normal conditions to 84.5–101 kPa. The results are conditional on those inputs.

| ThermoML study | Pair codes in component order | Pressure, kPa | Rows |
|---|---|---:|---:|
| [Wei et al.](https://trc.nist.gov/ThermoML/10.1016/j.jct.2013.01.019.html) | O octadecane, D dodecanol | 101 | 17 |
| [Wang et al.](https://trc.nist.gov/ThermoML/10.1021/je100749m.html) | A adipic, B benzoic, G glutaric acid | 101 | 57 |
| [Cabaleiro et al.](https://trc.nist.gov/ThermoML/10.1016/j.jct.2014.03.029.html) | E diphenyl ether, P biphenyl | 100 | 11 |
| [Noshadi and Sadeghi](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2018.12.035.html) | C1–C5 unbranched monocarboxylic acids, numbered by carbon count | 84.5 | 281 |

Bead `fc-bd-001-3hxpf` comments 1172 and 1173 recorded the test and locks before reveal.
The predictor ran in a separate directory with only pure controls, pressures, compound keys and
sorted unique liquid mole fractions. We hid the mixture measurements, phase assignments,
branch boundaries, counts of repeats, summaries and paper abstracts. Selection and scoring
were self-operated. Composition choices can still convey information about the diagram.
The studies are published, some controls come from the same papers, and there was no independent
custodian. These are **Estimated** calculations without an admission grant.

### Frozen results

The primary calculation assumes an ideal liquid and separate pure crystals. Controls were
mole-linear interpolation between the pure melting points and ideal mixing on one shared
lattice. The latter substitutes even chemically dissimilar molecules and is a limiting case.
The assigned crystal indicates a branch in the database. It does not establish crystal purity,
structure or the composition of a mixed solid.

| Model | Pooled MAE, K | Mean of pair MAEs, K | Worst absolute error, K | Within 3 K |
|---|---:|---:|---:|---:|
| Separate crystals | 2.652 | 2.572 | 11.221 | 234/346 |
| Linear | 13.728 | 12.993 | 37.153 | 43/346 |
| Shared ideal lattice | 15.069 | 14.572 | 37.058 | 29/346 |

The primary model beat both linear error criteria and cleared 75% for species. No predicted
ties occurred. It missed the 75% criteria for temperature and joint eutectics (8/15, needed 12).
The 20 pure endpoints were all within 3 K for all three models, with MAE 0.215 K and maximum
1.30 K. They are controls. There were 266 distinct pair/composition inputs including endpoints.
The scorer counts each of the 366 original observations once, including repeated compositions
and both crystal assignments at the shared E/P composition. The rows are correlated.

Signed eutectic errors are prediction minus observation, using the first component's mole fraction.
Joint hits require both |ΔT| ≤ 3 K and |Δx| ≤ 0.05 before rounding. We score the pinned ThermoML
properties, using the component on the composition property itself. The Wang abstract and
machine-readable eutectic records differ. Substituting the abstract would change the errors.
We retained the locked source throughout.

| Pair | Primary MAE, K | Within 3 K | Species correct | ΔT, K | Δx | Joint |
|---|---:|---:|---:|---:|---:|:---:|
| O/D | 2.306 | 9/15 | 13/15 | −3.121 | +0.103 | No |
| A/B | 1.102 | 16/17 | 17/17 | −2.474 | +0.025 | Yes |
| A/G | 2.982 | 11/17 | 17/17 | +3.014 | −0.014 | No |
| B/G | 0.656 | 17/17 | 17/17 | −2.836 | +0.021 | Yes |
| E/P | 1.341 | 9/9 | 8/9 | +0.701 | +0.014 | Yes |
| C1/C2 | 3.661 | 13/26 | 25/26 | +6.133 | −0.040 | No |
| C1/C3 | 3.216 | 12/27 | 25/27 | −0.366 | −0.020 | Yes |
| C1/C4 | 3.919 | 8/16 | 13/16 | −5.113 | −0.172 | No |
| C1/C5 | 3.291 | 17/23 | 20/23 | −2.873 | +0.140 | No |
| C2/C3 | 2.859 | 18/29 | 27/29 | +2.126 | −0.055 | No |
| C2/C4 | 3.549 | 17/36 | 35/36 | +1.884 | −0.034 | Yes |
| C2/C5 | 1.843 | 31/35 | 35/35 | +1.324 | +0.007 | Yes |
| C3/C4 | 1.884 | 19/25 | 23/25 | +2.764 | −0.046 | Yes |
| C3/C5 | 3.965 | 11/20 | 18/20 | +4.292 | −0.104 | No |
| C4/C5 | 2.010 | 26/34 | 33/34 | +1.839 | −0.022 | Yes |

## What the failures rule out

The following calculations were made **after reveal**. They never enter the predictions.

**Keep the pure functions fixed.** For the homogeneous liquid to be stable against precipitation
of any available pure solid i, ln(xᵢ γᵢ) ≤ (Gₛᵢ − Gₗᵢ)/(RT). The right side increases with
temperature for positive fusion heat. At the observed temperature plus 3 K, the ideal liquid
(γᵢ = 1) already violates this inequality in 96 of the 112 misses. The direct
`phase_activity` test and the forward liquidus calculation agree on all 346 rows. Additional
solids can only make precipitation easier while the original pure solids remain accessible.
The other 16 misses lie below the observed temperature. None of the observations exceeds
the ideal shared-lattice prediction by more than 3 K. Falling between the predictions does
not establish partial miscibility.

### Removing the pure inputs

For the same species in equilibrium with its stable pure crystal at one pressure,
[d ln(aᵢ)/dT = ΔHfus,ᵢ/(RT²)](https://catalogimages.wiley.com/images/db/pdf/9780471497080.c01.1.pdf#page=35).
With positive fusion enthalpy throughout, activity strictly increases, even across changes of
stable crystal form. If the warm temperature interval lies wholly above the cold interval,

`γ(warm)/γ(cold) > x(cold)/x(warm) ≥ x_min(cold)/x_max(warm)`.

This needs no estimate of the pure melting point, fusion heat or heat capacity. The CLI finds
the strongest such contradiction to ideality by sorting the temperature intervals and tracking
the largest eligible cold lower fraction. The scorer cross-checks every ordered pair.

Three of 12 species groups give a contradiction with ±3 K and nominal compositions. The strongest
ratios exceed 1.0215 for adipic, 1.0319 for propanoic and 1.5358 for butanoic acid. For the last
case, compare [ThermoML](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2018.12.035.json)
group 26 row 8 (with pentanoic acid) and group 13 row 10 (with formic acid), counting rows
from one. The latter composition must be complemented. Even widening each composition by ±0.05
leaves a 1 K gap between temperature intervals and requires a ratio above 1.2649. Neither other
conflict survives this stress test. These widths are sensitivity choices without a joint
confidence interpretation. Pressure mismatch, incorrect phase assignment, a solid solution,
metastability or errors outside the assumed ranges could invalidate this inference.

**Can a constant liquid interaction explain every row?** For the frozen pure functions and
a symmetric regular liquid, stability requires Ω ≤ [−RT ln xᵢ − ΔHᵢ(1−T/Tₘᵢ)]/(1−xᵢ)².
The bound increases with T. Use each species at the warm end to obtain upper limits. Equality
for the assigned pure crystal gives a lower limit at the cold end. In eight pairs the largest
lower limit exceeds the smallest upper limit, even allowing a separate Ω per pair and ±3 K.
They are C1/C2, C1/C3, C1/C4, C1/C5, C2/C4, C2/C5, C3/C4 and C3/C5. The C2/C5 conflict is
only 5.33 J/mol and especially sensitive to rounding and pure inputs. For the other seven
pairs this necessary test is inconclusive. No coefficient was fitted. This analysis rules out
explaining every row under those assumptions. It does not score any alternative model.

## Calculator

Use independent free energies to supply interaction bounds. For either phase, the symmetric
regular approximation adds RT Σ zᵢ ln zᵢ + Ω z₁z₂ to the pure weighted average. A constant Ω
implies a partial excess chemical potential Ω(1−zᵢ)² and the same partial excess enthalpy.
An independently calculated equimolar excess Gibbs energy gives Ω = 4 Gᴱ(1/2) under this
assumption. Check the composition and temperature dependence separately before relying on it.

For liquid x and trial solid composition y, the [solver](../../../delivery/BD-554/thermal_equilibrium.py)
minimizes Gₛ(y) − y μ₁(liquid) − (1−y) μ₂(liquid) on each common lattice. The last crystal
disappears at a zero of the lowest such gap. The [support calculation](../../../delivery/BD-554/regular.py)
keeps both global minima across a [miscibility gap](https://www.phase-trans.msm.cam.ac.uk/2003/C9.examples.pdf#page=46).
It includes a metastable pure end member when the lattice can stabilize in a mixture. Bounds
cover possible contact compositions, **not phase amounts**. Inputs must identify both end
members of each common lattice. Distinct lattices can have different coefficients.

The liquid must be convex (Ωₗ < 2RT throughout). The sufficient monotonicity test requires
min ΔHfus + min(0, Ωₗ) > Ωₛ/4 for each lattice with Ωₛ ≥ 0. This follows by differentiating
the reduced liquid-to-solid driving force in reciprocal temperature at fixed x,y and using
y(1−y) ≤ 1/4. The separate-crystal eutectic is the first T where the minimum of liquid G
relative to the straight line between stable pure crystals reaches zero. The calculator
refuses unresolved crossings and possible liquid demixing. Regular solutions use SciPy.
Intervals exclude model error, roundoff, finite-size error, missing forms and kinetic effects.

Synthetic CLI example in J/mol, K and Pa. At the equimolar point expect about 257.21 K, with
two crystal compositions near 0.01014 and 0.98986 in the first component. A single crystal
with composition 0.5 would be unstable.

```sh
B=docs/delivery/BD-554
python3 -IB -Werror "$B/thermal.py" - <<'JSON'
{"operation":"phase_curve","inputs":{"pair":["A","B"],"target_x":[0,0.5,1],
 "liquid_interaction_J_mol":[-1000,-1000],
 "solid_model":"regular_lattices","solid_interaction_J_mol":{"alpha":[10000,10000]},
 "phases":{
  "A":{"pressure_Pa":100000,"grid_K":[200,400],
       "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
       "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}},
  "B":{"pressure_Pa":100000,"grid_K":[200,400],
       "liquid":{"g_ref_J_mol":[4000,4000],"h_J_mol":[[12000,12000],[12000,12000]]},
       "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}}
 }}}
JSON
python3 -IB -Werror "$B/thermal.py" - <<'JSON'
{"operation":"liquidus_constraint","inputs":{"smiles":"A","pressure_Pa":100000,
 "observations":[
  {"pure_crystal":"A","pressure_Pa":100000,"T_K":240,"uncertainty_K":3,"x_interval":[0.6,0.7]},
  {"pure_crystal":"A","pressure_Pa":100000,"T_K":250,"uncertainty_K":3,"x_interval":[0.3,0.4]}]}}
JSON
python3 -IB -Werror "$B/test_thermal_lattices.py"
```

Omit the liquid coefficient for the ideal liquid. Omit both solid fields for separate pure
crystals, or use `shared_lattices` without solid coefficients for ideal solid substitution.
For the order check supply the named component's liquid mole fraction on every row. A null
`ideality_conflict` means no contradiction was found. Indices in JSON start at zero.

## Replay

Use a fresh directory outside Git. The [prediction script](lattice_trial.py) pins all nine
source hashes. For fresh WebBook downloads, the [content check](webbook_snapshot.py) also
compares hashes derived from the archived pages after masking four transient CDN tokens.
This replay option was added after reveal. It prints each changed file hash to standard error,
checks every other byte including the full tables, and leaves the original raw locks in place.
The projection hash is
`127dface4855623a3f05e196a62bd37e5750f1a23ec826eabe0e1740f01e8cf7`.
The forecast hash is `3ac221f471a94fc2b3e7e85fc9337d1cc5eaa7bb18c6fc38dd4a1741374069b0`.
The [scorer](lattice_score.py) reverses groups and row order, erases mixture responses and phase
identities, checks the same projection and forecast, and rejects a component swap. It uses
the upper endpoint only after checking widths below 1e−7. See `pairs[].rows` for every signed
error, `endpoints` for pure controls and `post_reveal` for the separate diagnostics.

```sh
E="$PWD/docs/lab-notebook/thermal-memory/extension"
D=$(mktemp -d "$BUILD_SSD/scratch/lattices.XXXXXXXX")
cd "$D" || exit
mkdir quarantine isolated
python3 -IB - "$E" <<'PY'
import subprocess, sys
sys.path.insert(0, sys.argv[1])
import lattice_trial as trial
files = {trial.ROOT/(doi.split("/")[1]+".json"): "https://trc.nist.gov/ThermoML/"+doi+".json"
         for doi in trial.SOURCES}
for cas, _ in trial.WEBBOOK:
    files[trial.ROOT/f"C{cas}.html"] = f"https://webbook.nist.gov/cgi/cbook.cgi?ID=C{cas}&Mask=4"
for path, url in files.items():
    data = subprocess.check_output(["curl", "-fsSL", "--max-time", "30", url])
    with path.open("xb") as f:
        f.write(data)
PY
python3 -IB -Werror "$E/lattice_trial.py" project
cp -n lattice-input.json isolated/
(cd isolated && python3 -IB -Werror "$E/lattice_trial.py" predict)
python3 -IB -Werror "$E/lattice_score.py"
```
