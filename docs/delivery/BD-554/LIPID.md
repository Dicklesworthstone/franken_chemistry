# Can one liquid feed set three melting thresholds?

**Estimated. The original design failed its experimental proxy test.** Swapping L-menthol
for thymol changed the reported temperature at 20 mol% tripalmitin by **12.86 K**. Both
models predicted exactly zero. The strongest lead uses that difference by keeping two
domains separate. [Try the bath and its uncertainty](lipid_window.html).

**Follow-up.** [Including solid transitions](#crystals-that-transform-before-melting) brought all 61
naphthalene–alkane points within 3 K. A [separately masked wax study](#wax-transfer) reduced mean
error by 87% on the primary comparison and still missed its accuracy criterion. On [five other
solvent curves](#one-crystal-in-five-solvents), no positive-heat crystal law could rescue the
original liquid activities. [Dortmund](#temperature-dependent-liquid-interactions) reached 10/11
on a new heat test, but only 56/87 on the exposed solvent temperatures. All predictions are Estimated.

## What was predicted before unmasking

The target was an equilibrium indicator for a heated surface. Three isolated cells would use
trimyristin, tripalmitin and tristearin in that order. At 40, 50, 58 and 66 °C we wanted
0, 1, 2 and 3 fully liquid cells, with at least 1 K to spare at every comparison. The proposed
process makes an equimolar L-menthol and thymol stock separately and meters it onto the three
solid fats. The intended advantage is a single liquid dispensing step for different thresholds.
Stock must be liquid at 25 °C. Wetting, homogeneity, dissolution and optical readability remain
experimental questions. A partly molten cell could already flow. A release valve would require
a different endpoint.

We used the [BD-554 reference solver](liquidus.py) with one liquid, competing pure crystals,
constant heats of fusion and no pressure correction. The last solid disappears at the highest
of the species' saturation temperatures. With mole fraction x and activity coefficient γ,

`1/Tᵢ = 1/Tmᵢ − (R/ΔHᵢ) ln(xᵢ γᵢ)`.

* **Ideal**, the primary calculation, sets γ to one.
* **Sites** changes only the entropy of mixing. For an athermal lattice with rᵢ sites per molecule,
  ln γᵢ = ln(rᵢ/r̄) + 1 − rᵢ/r̄, where r̄ is the mole-weighted mean. We used the count of non-hydrogen
  atoms as a proxy for molecular volume. This approximation supplies no interaction energies.
* The baselines interpolate the pure melting points by mole fraction or always take the higher one.

The pure melting temperatures and molar fusion heats came from the same publication as each
challenge. These calculations require measurements. They fit no mixture parameters. The code
also runs [melt_window.py](melt_window.py) to check partial melting and component mass balance.
For instance, the original middle cell is predicted to be 66% liquid by mass at 50 °C in the
ideal model. Its last solid disappears over 4 K later.

### Predictions for the unmeasured ternaries

The original dose was four moles of carrier molecules per mole of lipid. A second search,
also before reveal, scanned 801 doses from 1.00 to 9.00. It maximized the smallest margin
over three ternaries, four corresponding binaries, both models and nominal and ±2% feed
doses. Of the 801 settings, 108 reached the margin. The selected dose was 2.96 with a
modeled worst margin of 2.02 K. Both models give a stock liquidus of 8.63 °C.

| Lipid | 4.00 ideal °C | 4.00 sites °C | 2.96 ideal °C | 2.96 sites °C |
|---|---:|---:|---:|---:|
| Trimyristin | 46.50 | 42.45 | 47.88 | 44.74 |
| Tripalmitin | 54.35 | 50.00 | 55.66 | 52.32 |
| Tristearin | 62.27 | 57.94 | 63.46 | 60.16 |

The sites model fails the original 1 K margin. Its middle prediction is just below 50 °C
before rounding. The two models share assumptions, so agreement cannot establish robustness
to omitted chemistry.

## Masked experiments

A search returned paper identifiers only. The project metadata reader screened compounds
and fields before the outcome tables were opened. We excluded identifiers found in the checked
project files or prior local quarantine filenames. Selection used the chain-length series and
carrier swap in one paper, then two aromatic and alkane series with compatible inputs.
The projection retained pure controls, sorted distinct liquid mole fractions, identities
and nominal pressures. It omitted every mixture result, phase assignment, article abstract,
eutectic coordinate and source order. Prediction ran from that projection in a separate
directory. The scorer also strips responses and phase labels and reverses the group and
point order before verifying identical inputs. This is a local, same-analyst mask on historical
publications. There was no external custodian, independent timestamp or control over prior
model-training exposure.

The frozen criterion for each study was mean absolute error (MAE) ≤3 K, at least 80% within
3 K and lower MAE than both baselines. All ten binaries are included. Eleven pure endpoints
were excluded by composition alone. The 121 interior readings include 121 distinct conditions.
Readings along a curve are correlated.

| Published experiment | Ideal MAE (K) | Within 3 K | Sites MAE (K) | Within 3 K | Linear / higher pure MAE (K) |
|---|---:|---:|---:|---:|---:|
| [Monoterpenes and fats](https://trc.nist.gov/ThermoML/10.1021/acs.jced.8b01200.html), 94.6 kPa | **1.75** | **33/36** | 2.85 | 25/36 | 6.55 / 4.89 |
| [Naphthalene and alkanes](https://trc.nist.gov/ThermoML/10.1016/j.tca.2006.03.011.html), 101 kPa | **1.42** | **56/61** | 2.13 | 45/61 | 7.16 / 18.44 |
| [Indole and alkanes](https://trc.nist.gov/ThermoML/10.1016/j.tca.2016.10.003.html), 100 kPa | 6.82 | 9/24 | 7.08 | 8/24 | 5.40 / 8.86 |

Ideal passed two studies. Sites passed none. The largest ideal error was 18.80 K on indole.
The four explicitly tabulated lipid eutectic temperatures gave 1.91 K ideal MAE (3/4 within
3 K) and 3.01 K sites MAE (2/4). These four measurements are separate from the 121.

| Binary partner series, in order | Ideal MAE by pair (K) | Counts within 3 K |
|---|---|---|
| L-menthol with trimyristin, tripalmitin, tristearin | 0.84, 1.62, 1.22 | 9/9, 9/9, 9/9 |
| Thymol with tripalmitin | 3.32 | 6/9 |
| Naphthalene with C20, C25, C36 alkanes | 0.83, 1.38, 2.20 | 24/24, 18/18, 14/19 |
| Indole with C20, C24, C50 alkanes | 8.21, 5.59, 6.67 | 3/8, 4/8, 2/8 |

The ideal branch matched 116/121 recorded crystal identifiers. A post-reveal control always
choosing the higher-melting pure substance matches 89/121, including the same 35/36 on lipids.
A second implementation recalculated the roots directly and reproduced the scores. These
identifiers do not establish actual crystal composition. The ThermoML records use method code
DTA. The publications describe differential scanning calorimetry, with microscopy also
reported for fats. The comparison uses reported equilibrium temperatures, not a simulated
scan or an observed optical threshold.

### Why the promising design failed

At 80 mol% carrier, tripalmitin limits the two calculated binary liquidus temperatures.
The two carriers also have the same number of heavy atoms. Both equations therefore predict
carrier independence. This **zero-shift prediction** requires no fitted pure melting point
or fusion heat once the common limiting branch is specified. It missed the measured shift
by 12.86 K against a 1 K tolerance. The original paper's [Table 3](https://www.academia.edu/96617072/Phase_Equilibrium_of_Fats_and_Monoterpenes_and_How_It_Affects_Chocolate_Quality)
also shows this difference.

The application gate required every nearest binary to meet its stage with a 1 K margin and
every prediction error to be ≤3 K. At dose 4 the four carrier fractions differ from the target
by at most 0.001. The L-menthol readings met all three stage margins at their reported centers.
The thymol reading missed its stage by 6.61 K and the ideal prediction by 10.96 K. Neither
model passed the joint gate. At dose 2.96 the nearest fractions differ by 0.0075 to 0.0505.
Three miss the 1 K margin, including one on the wrong side of its bath. This is a failed
proxy test. None of the four binary curves directly measures a ternary cell.

A stronger check uses [liquidus_transfer](thermal_activity.py) after reveal. Pretend we have
no pure melting temperatures, no fusion heats and no crystal assignments. Assume stable
separate pure solids, a single equilibrium liquid and positive fusion enthalpies. Species
saturation activity then rises with temperature. For ThermoML group 14 row 8 to describe
the warmer last-solid event, at least one of two species must saturate there.

* L-menthol is more concentrated in the colder liquid in group 12 row 9.
* Tripalmitin is equally concentrated in the colder liquid in group 18 row 8.

Neither species could saturate on the warm row under ideal mixing without supersaturating a
colder liquid. The lower temperature gaps are 8.97 and 8.95 K when treating the archive's
expanded uncertainty bands as simultaneous. Fraction errors break the exact tie. Using
group 18 row 7 instead survives a ±0.01 fraction stress but leaves only 0.05 K on the
tripalmitin comparison. No joint confidence level is implied.

Changing pure fusion parameters alone cannot fix this contradiction. The [fat study](https://doi.org/10.1021/acs.jced.8b01200)
reports solid solutions. Liquid interactions, changes of crystal composition or event
interpretation can matter. A separate [L-menthol and thymol study](https://doi.org/10.1021/acs.cgd.1c00306)
reports cocrystals, so the simple carrier model is itself questionable. None of this
identifies the mechanism for the missed temperature.

## Divided reference

**Post-reveal research proposal.** Keep exactly the original middle cell's inventory.
Instead of distributing both carriers uniformly, put half the tripalmitin in each of two
isolated domains and supply each with a different carrier at a 4:1 molar ratio. The mass
balance, in grams per 100 g of active ingredients, is

| Domain | L-menthol | Thymol | Tripalmitin |
|---|---:|---:|---:|
| M | 22.0048 | 0 | 28.4210 |
| T | 0 | 21.1531 | 28.4210 |

A prospective route is to pre-meter the same crystalline fat into two transparent wells,
dose the carriers independently, seal against exchange and equilibrate each domain
separately. Compare against separately homogenized and cooled binary controls and a
pooled ternary with the identical total inventory. Confirm composition, mass loss, phase
identity and thermal history before interpreting the readout. The manufacturing question is
whether this loading order reproduces the binary transitions without changing solid form.

The two observed limits leave a conditional bath interval (44.93, 53.88) °C. A ±1 K bath
error shrinks the open interval to (45.93, 52.88) °C. At its midpoint, about 49.4 °C,
T should be fully liquid while M retains solid. The remaining nominal margin is about 3.47 K.
This would make a two-threshold temperature reference. It need not record an earlier excursion.

**Decisive next test.** Randomize cell positions and blind the observer. Measure each domain
by calorimetry and polarized microscopy on the same thermal program. Compare fresh samples
and repeat cycles at 40, 49.4 and 60 °C, recording both directions, equilibration time, bath
gradients and ambiguous readings. Include identical-cell negatives and an intentional
exchange control. Reject the proposed indication if both domains give the same phase state
at the middle bath or if microscopy cannot distinguish them. Test the ternary independently.
The reported bands omit device-specific errors such as dose drift and leakage.

**Prior work checked 2026-12-16.** The four binaries and their phase diagrams were published.
[Lipid thermal indicators](https://patents.google.com/patent/US7036452B1/en) also predate this
proposal. Web, publication and patent-index queries combined “tripalmitin”, “menthol”, “thymol”,
“temperature indicator”, “phase change”, “two compartments” and “differential melting”.
The limited search did not establish priority for the matched-inventory layout or its
preparation. No synthesis, device performance, safety assessment or validation grant is claimed.

## Crystals that transform before melting

The earlier calculation continued the crystal adjacent to the melt all the way down in
temperature. Below a solid transition a different crystal can have lower Gibbs energy.
At fixed pressure, integrate the Gibbs–Helmholtz equation along the pure phase path. With
constant enthalpy between events, the dimensionless drive for species i is

```text
ln(xᵢ γᵢ) + Hmᵢ/R (1/T − 1/Tmᵢ) + Σⱼ max(0, Hj/R (1/T − 1/Tj)).
```

Each j joins adjacent pure crystal forms on heating. Its positive enthalpy contributes
only below its own temperature. At the transition the drive is continuous, while its
slope changes. The last solid disappears when the maximum drive is zero. The code
also solves for every possible crystal separately and checks the highest root.
See the [solid-transition term in the fugacity balance](https://porousmedia.rice.edu/resources/david_ting_thesis.pdf#page=122).
No mixture temperature enters the prediction.

**Retrospective test.** We matched the heats and temperatures by the two pure phases they
connect, ignoring source order. C25 and C36 each have two steps in the naphthalene study.
C24 has one in the indole study. The other pure records supply none. We retained ideal liquid
mixing, the same pure fusion values and no pressure correction. The four lipid eutectics and
the two failed indicator designs are unchanged.

| Study | Original MAE → corrected (K) | Within 3 K | Largest remaining error (K) |
|---|---:|---:|---:|
| Monoterpenes and fats | 1.75 → 1.75 | 33 → 33 of 36 | 10.96 |
| Naphthalene and alkanes | 1.42 → 1.17 | 56 → 61 of 61 | 2.94 |
| Indole and alkanes | 6.82 → 6.25 | 9 → 10 of 24 | 18.80 |
| Pooled by reading | 2.59 → 2.35 | 98 → 104 of 121 | 18.80 |

None matched to 10⁻⁶ K. Naphthalene with C36 accounted for the five recovered points
in that study. The extra phases only raise the predicted limit at fixed liquid activity.
They cannot lower a prediction that is already too warm.

### Wax transfer

For a fresh check, we selected the [Jennings and Weispfennig wax study](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2004.10.021.html)
from identifiers and metadata. The study reports visual equilibrium readings at 101.3 kPa.
Both C24 and C36 have independently reported transition sequences in the earlier studies.
Toluene is the only common solvent. We used its [pure WebBook data](https://webbook.nist.gov/cgi/cbook.cgi?ID=C108883&Mask=4)
and neglected the small differences in nominal pressure between studies. The pressure error
is unquantified. Mass fraction w gives wax mole fraction
`x = (w/Mwax) / (w/Mwax + (1−w)/Msolvent)`.

Bead `fc-bd-001-ncjm9` comments 1308–1310 record the criteria, selection and hashes before
the first score in 1311. The search returned identifiers to the analyst. A projection removed
temperatures, phase labels, abstracts and source order. The predictor received only pure inputs,
identities, formulas and compositions in a separate directory. This was a same-analyst historical
mask with no external custodian. Earlier mixtures were already known. No records were reclassified
after reveal.

| Comparison | Rows | Single-form ideal MAE (K) | All forms ideal MAE (K) | Within 3 K before → after | All forms sites MAE (K) |
|---|---:|---:|---:|---:|---:|
| C24 in toluene | 5 | 22.66 | 3.18 | 0 → 2 | 12.03 |
| C36 in toluene | 8 | 14.60 | 1.67 | 0 → 7 | 14.78 |
| **Primary, both in toluene** | **13** | **17.70** | **2.25** | **0 → 9** | **13.72** |
| Wax saturation, all solvents including toluene | 52 | 13.82 | 4.82 | 2 → 18 | 15.55 |

**The primary test failed.** It required at least 11 of 13 within 3 K. MAE passed 3 K
and beat single-form ideal, linear (118.32 K) and higher pure (42.31 K). The four misses
were 3.97, 3.66, 3.31 and 3.03 K in absolute value. Only the primary prediction included
the solvent crystal. The wider test assumes the wax is the limiting solid. C36 in heptane
reached 8/8, while C36 in carbon disulfide worsened from 6.14 to 8.62 K MAE.

**Experimental resolution, checked after reveal.** Comparing each corrected ideal point
directly to the reported temperature ± its expanded uncertainty gives 26/36 for fats,
11/61 for naphthalene and 6/24 for indole (43/121). Only 1/13 primary wax points is inside
the reported ±0.4 K and 2/52 across all solvents. This comparison holds the pure inputs
and compositions fixed. It measures agreement with individual temperature bands and
does not propagate input uncertainty or give a joint confidence level.

### Why an exact match is impossible under ideal mixing

Consider the 47 C36 readings. Allow the reported temperature bands and, as a stress test,
±5% relative error in each converted wax mole fraction. Assume one equilibrium liquid,
accessible separate pure crystals and positive fusion heats. Saturation activity increases
with temperature even across a change of solid form. Under ideal mixing this applies to
mole fraction. A component saturating on a warm row cannot be more concentrated in a
colder stable liquid.

* In group 13 row 6 (1-methylnaphthalene), either the solvent or the wax must saturate.
* Group 13 row 1 has more solvent and is colder by at least 12.2 K.
* Group 9 row 7 (carbon disulfide) has more wax and is colder by at least 12.3 K.

Both assignments fail. Expanding every temperature band by e on either side can close
each gap by at most 2e. Thus **at least 6.10 K of extra error** is necessary somewhere,
independent of any pure temperature, heat capacity or transition sequence. This argument
uses no crystal assignments. There are 29 contradicted warm rows, with shared comparisons.
Separately, **if** group 13 row 2 ends on pure C36, comparison to group 9 row 7 requires a
warm-to-cold wax activity coefficient ratio greater than 9.39. These temperatures differ.

### A test at a single temperature

The [ThermoML record](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2004.10.021.html)
labels the crystal in all 47 binary C36 readings as component 14. Visual observation
alone cannot identify a polymorph or establish pure solid equilibrium.

There is a stronger conditional test at **310.25 K and 101.3 kPa**. Write
`D = (μ_wax,liquid − μ_wax,solid)/T`. At fixed liquid composition and pressure,
Gibbs–Helmholtz gives `dD/dT = −(h̄_wax,liquid − h_wax,solid)/T²`.
Assume this partial fusion heat stays positive and the same pure solid is accessible.
The common bath lies strictly between the two measurement bands above. The liquid
from the colder row now has D < 0, while the liquid from the warmer row has D > 0
if its last crystal was pure C36. These statements require homogeneous liquid
continuations, including the supersaturated one.

Convexity makes the wax chemical potential nondecreasing in its own mole fraction.
Dilute the cold-row liquid to the lower stressed fraction and enrich the warm-row
liquid to the upper one. The signs survive. Subtract at the same T and P to cancel
both the pure solid and the pure liquid reference. At those **different compositions**
the warm-solvent minus cold-solvent excess chemical potential must exceed
`RT ln(x_cold / x_warm)`, about **5.780 kJ/mol**. The full chemical potential difference
must be positive. We checked the latter with secants of each model's molar mixing
Gibbs energy. Ideal mixing gives −5.78 kJ/mol. Heavy-atom site entropy gives
+8.68 kJ/mol, the required sign despite its poor temperature predictions.

Use `thermal.py` operation `solvent_contrast` to test independent energies. Supply
`pressure_Pa`, `T_K` and `cold` and `warm` readings in the `liquidus_transfer` format.
Put the common solute first in each pair. Supply `last_solid` only on the warm reading.
The result names the two probe fractions. Optional `probes` maps each solvent to
`x_first` and either `samples` or `cells` as for `liquid_support`. Use the same reference
and temperature for both. Moving the probes toward each other weakens the bound.
At equal mole fraction only the sign remains. A wide energy interval can leave it
unresolved. See [the finite-cell example](test_lipid_physics.py).

### Transfer to two solvents

The [ternary trial](wax_ternary.py) used all 14 C36 temperatures in groups 15–17
of the same paper. The source had already been used for binaries. I hid ternary
responses and phase labels, then froze the input and 70 predictions before scoring.
The same analyst had access to the source. This is an internal historical test.
Bead `fc-bd-001-boib2` records the rule in comment 1313 and the locks in 1315.

The first three models use measured pure properties. Two others use measured binary
temperatures as well. For each solvent take the nearest binary in absolute log wax
mole-fraction ratio. Infer `q = 1/γ = x exp(D_fusion)` at that point, using the full
dimensionless pure transition drive above. Assume q transfers locally in temperature
and concentration. Convert the solvent-only mass ratio to a solvent-only mole share z.
If a wax molecule samples either local environment with those probabilities, its
partition weights add, giving `q_mix = z q_A + (1−z) q_B`. A uniform environment
instead averages log q. Neither rule has a fitted ternary parameter.

| Model | MAE (K) | Worst (K) | Within 3 K | In reported ±0.42 K |
|---|---:|---:|---:|---:|
| Single-form ideal | 11.65 | 17.34 | 0/14 | 0/14 |
| Full-path ideal, primary | 3.95 | 5.83 | 4/14 | 0/14 |
| Heavy-atom sites | 11.98 | 23.52 | 3/14 | 0/14 |
| Binary insertion weights | 2.08 | 3.60 | 13/14 | 0/14 |
| Binary mean log weight | 2.16 | 4.31 | 8/14 | 3/14 |

The primary failed. Only binary insertion met the declared screen of MAE ≤3 K and
at least 12/14 within 3 K, with transfer also required to beat full-path ideal MAE.
Its pooled bias of −0.25 K hides a consistent error direction within each solvent pair.

**After reveal**, allow both binary and ternary temperatures anywhere in their expanded
bands, holding pure data and projected compositions fixed. For each row intersect
`[0,1]` with the two linear inequalities for overlap between the predicted and observed
q intervals. Intersect those necessary weight ranges across each solvent pair.

| Group, first solvent | Mean error (K) | Mole share | Necessary weight range, rounded out | Rows excluding mole share |
|---|---:|---:|---:|---:|
| 15, carbon disulfide | −2.72 | 0.7702 | 0.4461–0.4601 | 6/6 |
| 16, decahydronaphthalene | +1.89 | 0.7058 | 0.9337–1 | 6/6 |
| 17, decahydronaphthalene | +0.73 | 0.6710 | 0.6916–0.8617 | 1/2 |

The calculation permits reused binary anchors to vary independently, which favors
the model. Even then 13/14 exclude the nominal weights. The ranges are diagnostics.
No weight was substituted into a prediction. This test cannot distinguish preferential
solvation from temperature or concentration dependence of the binary activities,
missing solid phases, inaccurate compositions or non-equilibrium events.

### Can a different pure crystal model rescue insertion?

**No, under the common-solid assumptions.** This is a post-reveal test of the locked
binary insertion rule. It uses no melting point, enthalpy, heat capacity or transition
temperature. Let `Y(T) = exp((μ°liquid − μ°solid)/(RT))`. The
[Gibbs–Helmholtz relation](https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/DeVoes_Thermodynamics_and_Chemistry/12%3A_Equilibrium_Conditions_in_Multicomponent_Systems/12.01%3A_Effects_of_Temperature)
makes Y positive and strictly decreasing at fixed pressure when the pure fusion heat
stays positive. Switching between stable pure crystals preserves continuity.
At saturation `q = x Y(T)`, so the insertion model requires

```text
Y(T_mix) = (z x_A / x_mix) Y(T_A) + ((1−z) x_B / x_mix) Y(T_B).
```

Rows below use ThermoML group numbers and one-based ranks in increasing wax mass fraction.
Of 311 strictly ordered comparisons involving the 14 mixtures and their 17 selected
binary references, two contradict **every** such Y.

* **9/1 is colder than 15/1** even at the closest ends of the reported bands.
  Yet the first term alone requires at least 1.327 times the cold value at the warm
  temperature. With nominal compositions the predicted mixture q must decrease by
  more than 24.65%. Even allowing ±5% relative variation in every solute mole fraction,
  the required decrease exceeds 16.72%. Both selected binaries are more concentrated
  than this mixture. This challenges extrapolating a constant q into the dilute region.
* **16/3 is colder than 17/1.** They share reference 11/3. The second reference of the
  colder mixture is warmer than that of the warmer mixture, and both coefficients
  are smaller. The largest relative change in either predicted q must exceed 0.335%
  at nominal compositions. The ±5% stress leaves this comparison unresolved.

The stress holds anchor choices and solvent-only shares fixed. It is a sensitivity
test with no confidence claim. Visual crystal annotations do not establish equilibrium.
The first discriminating measurement is a binary activity at the dilute mixture's
actual wax concentration for each solvent, with the solid phase identified independently.

To reproduce the calculation, `thermal.py` accepts this synthetic request.

```json
{"operation":"insertion_order","inputs":{
  "solute":"X","pressure_Pa":101300,
  "anchors":{"a":{"solvent":"A","x_solute":[0.125,0.125],"temperature_K":[290,291]},
             "b":{"solvent":"B","x_solute":[0.125,0.125],"temperature_K":[320,321]}},
  "mixtures":{"m":{"binary":["a","b"],"first_share":[0.5,0.5],
                   "x_solute":[0.03125,0.03125],"temperature_K":[300,301]}}}}
```

Each composition is a mole fraction interval. The first share excludes the solute.
For any ordering of the anchor temperatures, write Y as a positive constant plus
nonnegative jumps on successively colder sets of anchors. The code checks every
possible such set, counting shared anchors once. If the cold sum never exceeds the
warm sum on any set, it cannot exceed it for any decreasing path. The upper ratio r
also bounds the required relative correction. When both rows are mixtures, a maximum
relative change d must allow `r (1+d) > 1−d`. Binary rows receive no correction.
An empty conflict list leaves joint feasibility unresolved.

### Which missing inputs matter?

For a component present in a stable liquid, its chemical potential cannot exceed that
of an accessible pure crystal. This necessary condition still holds if more solids are
available. Let m be the pure melting point, H its fusion heat and c the lowest temperature
to which positive fusion heat is required. Any constant liquid-minus-solid ΔCp must satisfy
`ΔCp ≤ H/(m−c)` for c below m. For c ≤ T < m this gives

```text
(G°liquid − G°crystal)/(RT) ≥ H/R × [ln(m/T) − c(1/T − 1/m)] / (m−c).
```

Use the warm endpoint of each reading and take c as the smallest such endpoint on
that binary curve. The bound tests the crystal adjacent to the melt, including its
continuation below a solid transition. We assume that continuation exists and its fusion
heat stays positive. A more stable solid only tightens the inequality. Combining the pure
and mixture expanded uncertainty bands, 15 of 121 readings exclude ideality under these
assumptions. Eleven persist with ±0.01 absolute mole-fraction stress, including all eight
indole–C50 points and the 80 mol% thymol point. At the latter, tripalmitin needs a partial
excess chemical potential at most −217 J/mol. The bands are simultaneous scenarios with
no joint coverage claim. These are necessary corrections, never input parameters.

The next discriminating evidence is a solvent-specific liquid free energy at independently
verified composition, together with phase identification and a check for scan-rate dependence.
The two C36 solvents above offer a large contrast. For the device, repeat the same measurement
with tripalmitin in thymol and L-menthol. Check whether changing the thermal history changes
the last solid. Pure calorimetry alone cannot identify molecular interactions or distinguish
equilibrium from a kinetic endpoint.

### Run the crystal calculation

Send this synthetic request to `python3 -IB "$B/thermal.py" -`. The answer is about 302.919 K.

```json
{"operation":"transition_liquidus","inputs":{
  "x":[0.5,0.5],"tm_K":[330,220],"fusion_J_mol":[15000,20000],"bracket_K":[150,400],
  "solid_transitions":[[{"transition_K":315,"transition_J_mol":12000},
                        {"transition_K":305,"transition_J_mol":8000}],null]}}
```

Give each species a single step, an array in descending temperature order, or null.
Use a bracket containing one last-solid root in a homogeneous liquid. `crystal_curve` accepts
the same steps. The original UNIFAC path checks local curvature in all composition
directions, including exchanges between two species at fixed amounts of the others.
It refuses negative or unresolved curvature. For binaries, it bounds the curvature over
successively smaller intervals to check the tangent against competing compositions. It
refuses unresolved intervals. Larger systems use sampled tangent checks. All systems sample
driving forces on both sides of the root. These numerical screens cannot certify global
stability or uniqueness.

For partial melting use `transition_partition` with the same `tm_K`, `fusion_J_mol` and
`solid_transitions`, replacing `x` and `bracket_K` with `grams`, `molar_mass_g_mol` and
`temperatures_K` arrays. The ideal material balance uses the same competing crystal forms.
The entire inventory contributes solid steps below the bath temperature. Dissolved molecules
contribute the remaining steps and fusion. Subtract the reported latent J/g at two temperatures
for the heat between them, excluding sensible heat. At a crystal switch the range accounts
for residual solid in either form. A pure melting point admits any liquid fraction.
An unresolved mixture invariant needs a phase amount or a different bath.

For independent molecular inputs, [`liquidus_from_gibbs`](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#calculator)
now accepts `calorimetry` in place of `phases`. Key the cards by component, each with `pressure_Pa`,
`tm_K`, `fusion_J_mol` and optional `solid_transitions`. Supply independent liquid energy tables
or cell spectra. In the [finite lattice test](test_lipid_physics.py) a change only in unlike-pair
energy moves the bracket from 303–304 K to 301–302 K with identical pure inputs. The test
demonstrates non-uniqueness. We have no converged molecular energy spectra for the actual mixtures.

For the bounds above, `liquidus_transfer` accepts `error_floor: true`. In `liquid_stability`,
use `positive_fusion_to_K` in place of `delta_cp_J_mol_K` on a pure card to allow either sign
of constant ΔCp. Use an independently justified lower temperature for that assumption.

## One crystal in five solvents

**Estimated. Both saturation forecasts failed.** A different pure naphthalene melting law alone
cannot reach the target with the original liquid activities and phase assumptions. The
[temperature-dependent model](#temperature-dependent-liquid-interactions) changes that bound.

[Cui et al.](https://trc.nist.gov/ThermoML/10.1021/je800628a.html) measured solubility in several solvents.
We used every binary row in the structured archive at 101 kPa. The abstract also mentions xylene,
which has no structured series there. The predictor received solvent identity and liquid mole
fraction, pure naphthalene fusion data from [Khimeche et al.](https://trc.nist.gov/ThermoML/10.1016/j.tca.2006.03.011.html)
and [Original UNIFAC parameters](https://www.ddbst.com/published-parameters-unifac.html).
We neglected the small pressure difference and used constant fusion heat. These are measured and
empirical inputs. The projection excludes same-paper pure measurements, phase labels and target
temperatures. This local historical mask has no independent custodian or guarantee about earlier
exposure or parameter training. After scoring, all 87 records identified naphthalene as the crystal.

The primary rule required 87 roots, at least 70 within 3 K, mean absolute error at most 3 K,
and lower error than ideal mixing both pooled and with equal weight per solvent. Refusals count as
misses. MAE below covers only the predictions made, so incomplete rows have different denominators.

| Calculation | Predicted | Within 3 K | Inside expanded band | Covered MAE (K) | Equal-solvent MAE (K) |
|---|---:|---:|---:|---:|---:|
| Ideal | 87/87 | 12 | 12 | 28.400 | 25.996 |
| Heavy-atom lattice | 87/87 | 12 | 12 | 34.724 | 31.926 |
| Activity coefficients frozen at pure melting, control | 87/87 | 32 | 17 | 6.690 | 5.986 |
| Original UNIFAC, primary | 68/87 | 25 | 13 | 6.110 | — |
| Original UNIFAC, secondary | 84/87 | 25 | 13 | 7.204 | — |

The primary requires the sampled binary liquid curve to be compatible with convexity. It refused
all 19 ethanol rows before we saw any temperatures. We then locked a secondary test of whether the
tangent at the proposed saturation composition supports the entire curve. All 68 shared predictions
agree. Of the 19 others, one had negative local curvature, two had a lower competing liquid relative
to the tangent and 16 passed the numerical screen. Every additional prediction was too warm by
more than 3 K. The frozen control checks the effect of holding activity coefficients fixed, without
a liquid stability screen.

| Solvent | Secondary predictions | Mean signed error (K) | Within 3 K |
|---|---:|---:|---:|
| Acetone | 18/18 | +2.39 | 12 |
| Ethanol | 16/19 | +11.86 | 0 |
| Toluene | 12/12 | +0.38 | 12 |
| Heptane | 21/21 | −12.06 | 0 |
| 1-butanol | 17/17 | +6.66 | 1 |

At each fixed bath, a row whose entire temperature band lies below the bath sets a lower bound on
the common saturation log activity. A warmer row sets an upper bound. This requires positive
partial fusion heat, homogeneous liquids and exact compositions. The Original UNIFAC bounds cross
by 0.972, 1.443 and 1.075 kJ/mol at 300, 310 and 320 K. Respectively 5, 5 and 4 of the contributing
states also fail a liquid tangent check. These contradictions concern the combined assumptions.

### Could a different crystal law reach 70 hits?

**Post-reveal diagnostic.** For the same pure crystal reference at fixed pressure,
`d ln(a_sat)/dT = ΔH_fus/(R T²)`. With positive fusion heat, saturation activity must rise,
even across a switch of stable pure forms. This argument needs no particular melting point,
heat capacity, partial fusion heat in solution or monotonicity of the liquid model.

Give each row a ±3 K window. Bound the solute log activity over that entire window, using both
directions of every interaction. For Original UNIFAC at fixed composition each Boltzmann factor
has endpoint extrema in temperature. After bounding the factors, surface-weighted ratios of affine functions have
endpoint extrema in composition. For the size and shape penalties also include the minimum at
unit ratio. The implementation uses rational arithmetic on decoded inputs with directed bounds on
logs and exponentials. Reported temperature and composition endpoints are rounded outward.

If the coldest possible temperature in B exceeds the warmest in A, yet even the largest activity
in B falls below the smallest in A, at most one row can agree. Along a chain of such comparisons
at most one can agree in total. Bipartite matching constructs disjoint chains so a shared
measurement never counts twice. The returned chains can be checked without trusting the optimizer.

| Allowed deviations | Ideal hit ceiling | Original UNIFAC hit ceiling |
|---|---:|---:|
| ±3 K, reported mole fractions | 37/87 | 57/87 |
| ±3 K plus each expanded band and ±0.001 absolute mole fraction | 41/87 | 68/87 |

The second composition allowance is a sensitivity assumption. Neither ceiling promises that many
hits are attainable. The calculation even permits homogeneous states that may separate. The
next useful evidence is independent liquid activity or Gibbs energy at matched temperature,
especially for ethanol and heptane, with phase identification and repeat equilibrium readings.
These data could distinguish an activity error from a change in the solid or the measured endpoint.

### Calculate a solute branch or check its order

Pass either synthetic JSON example as a file to `python3 -IB "$B/thermal.py" request.json`.
The first gives 323.079 K for the first component. The solvent requires no melting card.

```json
{"operation":"solute_saturation","inputs":{
  "pair":["A","B"],"pressure_Pa":101000,"x_first":0.4,
  "tm_K":360,"fusion_J_mol":24000,"bracket_K":[240,360]}}
```

Use optional `delta_cp_J_mol_K` for liquid minus high-crystal heat capacity and `solid_transitions`
for one descending sequence of pure solid steps. For Original UNIFAC, supply `counts` keyed by
species and `parameters` with `subgroups` and directed `interaction_K`. The default
`liquid_scope` is `whole_binary`. Use `at_saturation` for the secondary tangent test.
The slope uses the liquid curvature and partial excess heat from the temperature derivative of
the activity coefficient. A solid switch has no unique slope. The calculation assumes ordinary
melting within the bracket. It cannot rule out other solids or hidden thermal crossings.

```json
{"operation":"solute_order","inputs":{
  "solute":"A","pressure_Pa":101000,"observations":[
    {"solvent":"B","temperature_K":[299,301],"x_solute":[0.5,0.6]},
    {"solvent":"C","temperature_K":[309,311],"x_solute":[0.2,0.3]}]}}
```

The ideal example returns the chain `[0,1]` and at least one miss. For other experiments,
include all error allowances in the input windows. Supply the same optional group inputs as
above for nonideal liquids. All observations share one solute and pressure.

### Replay the five solvents

Use a fresh private directory on the build SSD with `B` set to this directory's absolute path.
Place the two ThermoML JSON files and the DDBST table linked above under `quarantine/` as
`je800628a.json`, `j.tca.2006.03.011.json` and `unifac.html`. Keep all source and projected
data out of Git. Bead `fc-bd-001-zcon5` records the pre-reveal rules and hashes.

```sh
mkdir blind
python3 -IB "$B/solvent_trial.py" project >blind/input.json
(cd blind && python3 -IB "$B/solvent_trial.py" predict <input.json >forecast.json)
(cd blind && python3 -IB "$B/solvent_score.py" extra <input.json >extra.json)
shasum -a 256 blind/*.json
python3 -IB "$B/solvent_score.py" score
python3 -IB "$B/solvent_score.py" order
```

The scorer checks all three masked digests before joining observations by group and liquid
composition. The separate order diagnostic uses all rows regardless of forecast availability.
Use `--replay solute=DIR --replay solute-order=DIR` to check both full reports.

### Does the liquid model transfer heat correctly?

A separate paper gives a way to test the temperature dependence of activity without choosing
a melting law. [Sugiura and Ogawa](https://trc.nist.gov/ThermoML/10.1016/j.jct.2009.06.001.html)
report solution heats for three other aromatics in both heptane and benzene at 298.15 K and
101 kPa. Their archived naphthalene–heptane rows cover density and sound speed. They do not
supply the missing naphthalene activity measurement.

We locked a second local forecast before reading the heat values (`fc-bd-001-3xabg`). For one
mole of solute initially in the same crystal state, subtraction of its two integral dissolution
heats gives

```text
ΔH_transfer = (H_excess / x_solute)_heptane − (H_excess / x_solute)_benzene
x_solute = molality / (molality + 1000 / solvent_molar_mass_in_g_per_mol)
```

The heat per mole of mixture must be divided by solute mole fraction. The common pure crystal
term cancels. We used each reported molality and paired the three readings per solvent by
ascending molality rank. These are nine contrasts on three solutes. They are not nine independent
tests of chemical transfer. The separate partial molar calculation describes adding an
infinitesimal amount to an existing solution.

| Prediction | Correct mean signs | MAE (kJ/mol solute) | Within 1 kJ/mol | Inside difference band |
|---|---:|---:|---:|---:|
| Ideal | 0/3 | 6.236 | 0/9 | 0/9 |
| Original UNIFAC, integral | 3/3 | 4.004 | 0/9 | 0/9 |
| Original UNIFAC, partial | 3/3 | 4.026 | 0/9 | 0/9 |

The primary integral model beat ideal and got all mean signs right. It failed the required
MAE of at most 1 kJ/mol and 8/9 hits. Mean underestimates were 2.901 kJ/mol for biphenyl,
5.122 for o-terphenyl and 3.989 for m-terphenyl. The two terphenyls have the same subgroup
inventory, so the model cannot distinguish their connectivity at equal molality.

**Post-reveal check.** Across all 27 within-solute combinations of heptane and benzene readings,
the integral prediction lay at least 1.98 kJ/mol below the difference band. Each band allows
both reported expanded uncertainties in full. This checks the pairing choice, without increasing
the number of measurements or implying simultaneous confidence. These results challenge the
liquid model on a related family. The origin of the naphthalene errors remains unresolved.

To replay, use another private directory with the linked ThermoML JSON at
`quarantine/j.jct.2009.06.001.json` and the same `quarantine/unifac.html`.
The source groups are 17, 21, 25, 29, 31 and 33. Derived mixing properties are excluded.
The projection and forecast digests are in [solvent_heat.py](solvent_heat.py).

```sh
mkdir blind
python3 -IB "$B/solvent_heat.py" project >blind/input.json
(cd blind && python3 -IB "$B/solvent_heat.py" predict <input.json >forecast.json)
shasum -a 256 blind/*.json
python3 -IB "$B/solvent_heat.py" score
```

## Temperature-dependent liquid interactions

The [Dortmund parameters](https://www.ddbst.com/PublishedParametersUNIFACDO.html) already used
for bulk mixtures now also drive liquid activities, partial enthalpies and solute saturation.
These are **Estimated** calculations with empirical interactions. We fitted no coefficients
to the outcomes. The thermodynamic identities constrain the calculation but cannot supply
the molecular parameters or establish which phases were present.

### Predicting new solvent contrasts

We locked the prediction and scoring rules for a separate set of rows from the
[same solution calorimetry study](https://trc.nist.gov/ThermoML/10.1016/j.jct.2009.06.001.html)
before revealing the new heats (`fc-bd-001-rtit2`). The comparison uses three cyclohexane,
four 1,4-dioxane and four chloroform series. Each solute has a benzene reference. Three
benzene series were already exposed. The 33 new solvent readings and the three p-terphenyl
benzene readings were masked. We retained all 45 readings including repeated molalities.

At 298.15 K and 101 kPa, take the mean of the three integral heats at the reported molalities
and subtract the corresponding mean in benzene. This cancels the pure solute contribution
if the same initial crystal was used. The difference band adds both mean expanded widths.
The shared references preclude treating these as 11 independent experiments.

| Liquid model | Within 1 kJ/mol | Correct sign | Inside difference band | MAE (kJ/mol solute) |
|---|---:|---:|---:|---:|
| Ideal | 2/11 | 0/11 | 2/11 | 3.642 |
| Original UNIFAC | 1/11 | 8/11 | 1/11 | 4.251 |
| Dortmund UNIFAC | 10/11 | 10/11 | 10/11 | 0.456 |

Dortmund met the registered screen. It returned all 11 predictions, reached at least nine hits
and ten correct signs, and had MAE under 1 kJ/mol and below both controls. It underestimated
o-terphenyl in 1,4-dioxane relative to benzene by 1.831 kJ/mol. On seven differences between
terphenyl isomers all three models got five hits. Dortmund MAE was 0.852 kJ/mol, close to
the ideal value of 0.855. The group counts cannot distinguish the isomers at equal molality.
Matched concentrations and a known initial crystal for each solute would help isolate this effect.
This local test has no independent custody or guarantee that parameter development excluded the data.

### Rechecking the two exposed panels

**Post-reveal diagnostic.** The older heptane–benzene comparison improved from 0/9 to 6/9
within 1 kJ/mol with MAE 0.623 kJ/mol. The target was eight. For naphthalene, Dortmund
returned all 87 temperatures under either stability scope. It reached **56/87** within
3 K against a target of 70. MAE was 2.722 K, or 2.466 K weighting each solvent equally.
Changing the low bracket from 150 to 260 K gave the same scores. Freezing activity coefficients
at the pure melting point gave 52 hits and 4.134 K MAE, but more hits inside the reported
expanded bands (33 versus 22).

| Solvent | Within 3 K | Mean predicted minus measured (K) |
|---|---:|---:|
| Acetone | 18/18 | +0.72 |
| Toluene | 12/12 | +0.65 |
| 1-butanol | 17/17 | +1.73 |
| Ethanol | 9/19 | +3.15 |
| Heptane | 0/21 | −5.98 |

For `solute_order`, `temperature_slices` (1–16) subdivides each observation interval.
The Dortmund calculation bounds the volume power with rational fourth roots. It bounds
the interaction polynomial divided by temperature over each slice, including any interior
extremum. With 12 slices and `required_hits` set to 70 we get the following upper bounds.

| Window | Any common positive fusion heat | Constant fusion heat, free melting point |
|---|---:|---:|
| ±3 K, reported mole fractions | 72/87 | 65/87 |
| Also allow each expanded band and ±0.001 mole fraction | 86/87 | 85/87 |

For constant heat let `h = ΔH_fus/R`. Each hit requires the same `h/T_m` to lie in
`[L + h/T_high, U + h/T_low]` where `[L,U]` encloses that row's log activity. Counting
overlaps on every lower edge bounds all possible positive heats and melting points.
For variable heat, if `ΔH_fus/R > h` throughout, `ln(a_sat) + h/T` must increase.
Testing disjoint conflicts as h increases shows that **70 nominal hits require the heat
to reach about 17.30 kJ/mol or less** somewhere in the tested range. This is a necessary
condition. Neither attaining that value nor achieving 70 hits has been demonstrated.
The wider windows leave even the constant-heat case undecided.

### What does the pure measurement rule out?

**Post-reveal diagnostic.** Use the separate [pure naphthalene measurements](https://trc.nist.gov/ThermoML/10.1016/j.tca.2006.03.011.html)
as constraints on the melting point and fusion heat at melting. We continue to neglect the
small pressure difference. Integrating the equilibrium identity from a solution temperature
`T` to the pure melting point `T_m` gives the mean heat over that path, weighted uniformly
in reciprocal temperature.

```text
mean ΔH_fus = −R ln(a_sat(T)) / (1/T − 1/T_m)
```

Below melting, positive heat requires negative log activity. If heat rises with temperature,
the mean cannot exceed the endpoint heat. The mean must also rise as the cold endpoint moves
toward melting. Both inequalities reverse for falling heat. Flat segments are allowed in
either direction. The calculation excludes incompatible rows, then counts disjoint conflicts
among the remaining rows. For constant heat it intersects every candidate set with the same
pure melting and heat intervals.

| Inputs allowed to vary | Constant heat | Nondecreasing with T | Nonincreasing with T |
|---|---:|---:|---:|
| ±3 K on solution temperatures | ≤58/87 | ≤65/87 | ≤62/87 |
| Also both expanded pure measurement bands | ≤62/87 | ≤66/87 | ≤66/87 |
| Also expanded solution bands and ±0.001 mole fraction | ≤85/87 | ≤86/87 | ≤86/87 |

With the pure bands and nominal solution windows, **all 21 heptane rows** require a mean
above the upper endpoint heat. For the other direction four ethanol rows are individually
incompatible and disjoint conflicts force at least 17 more misses. Any smooth single-phase
correction with a constant liquid-minus-solid heat capacity has monotone heat and therefore
cannot reach 70. For an unrestricted law to do so, the peak heat would have to reach at
least 20.55 kJ/mol and the minimum at most about 17.30 kJ/mol. These are necessary limits
under the stated assumptions. The wider solution windows remove this exclusion. Independent
liquid activity and phase identification in heptane and ethanol remain the decisive checks.

A [separate masked test at 25 °C](BATH.md) found that the heptane error reversed sign.
The [cross-study comparison](BATH.md#is-the-heptane-discrepancy-specific-to-a-model) shows
why the solvent bias on this panel alone cannot establish a general correction.

Use `fusion_reference` in `solute_order` with two-element intervals `tm_K` and `fusion_J_mol`
at the same pressure. Every solution window must lie strictly below the melting interval.
Set both endpoints equal for a fixed value. The mean heat bounds allow each row the full
reference uncertainty. The returned witnesses identify the excluded rows and which ordering
conflicts remain. With `required_hits`, the corresponding smallest possible peak is bounded
below by the requested rank among the lower endpoints of the mean heats.

### Run a liquid calculation

Save this synthetic example as `request.json` and run `python3 -IB "$B/thermal.py" request.json`.
The Dortmund tag belongs in `parameters`. Give both directed triples in units of K, 1 and
1/K. For Original UNIFAC omit the tag and supply directed scalar energies in K.

```json
{"operation":"liquid_properties","inputs":{
  "pair":["Ar","Sol"],"pressure_Pa":100000,"T_K":308,"x_first":0.35,
  "counts":{"Ar":{"ACH":4,"AC":1},"Sol":{"CY-CH2":2}},
  "parameters":{"model":"dortmund",
    "subgroups":{"CY-CH2":["42",1,0.88],"AC":["3",0.6,0.32],"ACH":["3",0.77,0.62]},
    "interaction_K":{"42":{"3":[180,-0.4,0.0001]},"3":{"42":[-35,0.16,0.00035]}}}}}
```

For `ln Ψ = −A/T − B − CT` the caloric derivative uses `A − CT²`. Only the volume
entropy uses the three-quarter power of group volume. Shape retains the ordinary volume.
Use the subgroup definitions of each family, including Dortmund primary alcohol `OH (P)`
and cyclic ether groups. The liquid tangent and partial heat sum are checked against
the bulk free energy. In this example the partial excess heats are 480.819 and 354.984 J/mol.
The molar excess heat is 399.026 J/mol, or 1140.075 J per mole of the first component.
Change the operation to `solute_saturation` and replace `"T_K":308` with
`"tm_K":355,"fusion_J_mol":22000,"bracket_K":[250,355]` for a root at 321.559 K.

### Replay the temperature-dependent calculations

Use a fresh private directory as in [the five-solvent replay](#replay-the-five-solvents).
Include those three files, the solution calorimetry JSON and `quarantine/dortmund.html`
from the parameter link above. [solvent_transfer.py](solvent_transfer.py) checks the sources,
the projection and the locked forecast. Only the projection enters the prediction step.

```sh
mkdir blind
python3 -IB "$B/solvent_transfer.py" project >blind/input.json
(cd blind && python3 -IB "$B/solvent_transfer.py" predict <input.json >forecast.json)
shasum -a 256 blind/*.json
python3 -IB "$B/solvent_transfer.py" score
python3 -IB "$B/solvent_transfer.py" recheck
python3 -IB "$B/solvent_transfer.py" order
python3 -IB "$B/solvent_transfer.py" anchor
```

## Replay

Bead `fc-bd-001-x3qpx` comments 1300–1306 contain the protocol, supplement, hashes before
reveal, second design and first score. The three source checksums are in [lipid_trial.py](lipid_trial.py).
Keep source and working files outside Git. Set `B` to the absolute path to this directory
and run from a fresh writable directory on the build SSD. The following uses the ThermoML
JSON links from the papers above.

```sh
mkdir quarantine isolated
for doi in 10.1021/acs.jced.8b01200 10.1016/j.tca.2006.03.011 10.1016/j.tca.2016.10.003
do
  curl -fsSL --max-time 45 "https://trc.nist.gov/ThermoML/$doi.json" -o "quarantine/${doi#*/}.json"
done
python3 -IB "$B/lipid_trial.py" project >isolated/projection.json
(cd isolated && python3 -IB "$B/lipid_trial.py" predict <projection.json >forecast.json)
(cd isolated && python3 -IB "$B/lipid_route.py" <projection.json >route.json)
shasum -a 256 isolated/*.json
python3 -IB "$B/lipid_score.py" >comparison.json
python3 -IB "$B/lipid_window.py" >window.json
shasum -a 256 comparison.json window.json
```

| File | SHA-256 |
|---|---|
| projection.json | `32a061cdcbef409cfe1c1d2ac81270e13839412124dfad77cae3557c323e370d` |
| forecast.json | `e64c582136055c4e891827eeaca5a561474d9f1b5a68f7c19a8e43a3df0decbc` |
| route.json | `64db3377ae946b56b31db703a8f21b45a6cb48e5db9800932e45715224a8e9e1` |
| comparison.json | `65be3ccdcb6a2e494396bfac70949414ec943983c4b6fda83488acefb8f64346` |
| window.json | `45690f376523ef25c32f9290855c6107c44c58b271c6c3f0fafc8db36ac81c8b` |

Run [the suite](README.md#run) with `--replay lipid=DIR --replay lipid-window=DIR` using
that directory. Replay checks archive bytes and regenerates the derived outputs. These
sources have now been seen. Future independent tests require other data and separate custody.

### Replay the wax study

Keep the three earlier inputs. Retrieve the fourth [ThermoML record](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2004.10.021.html)
into the same private directory. For the toluene control use the paired temperature and
fusion heat from the Scott, Guthrie et al. (1962, 2) entry in the [WebBook fusion table](https://webbook.nist.gov/cgi/cbook.cgi?ID=C108883&Mask=4).
Set `TM` to the kelvin value with two decimals and `H` to the integer J/mol value. The file
hash checks the exact transcription and units. Run in a fresh working directory with the
four JSON sources under `quarantine/`. Keep this control and all raw data out of Git.

```sh
curl -fsSL --max-time 45 --no-clobber https://trc.nist.gov/ThermoML/10.1016/j.fluid.2004.10.021.json \
  -o quarantine/j.fluid.2004.10.021.json
printf '{"tm":%s,"h":%s,"sites":7}\n' "${TM:?}" "${H:?}" >quarantine/toluene.json
mkdir wax_inputs
python3 -IB "$B/lipid_physics.py" >physics.json
python3 -IB "$B/wax_transfer.py" project >wax_inputs/projection.json
(cd wax_inputs && python3 -IB "$B/wax_transfer.py" predict <projection.json >forecast.json)
shasum -a 256 wax_inputs/*.json
python3 -IB "$B/wax_transfer.py" score >wax-score.json
python3 -IB "$B/wax_transfer.py" contrast >wax-contrast.json
python3 -IB "$B/wax_transfer.py" bath >wax-bath.json
mkdir ternary_inputs
python3 -IB "$B/wax_ternary.py" project >ternary_inputs/projection.json
(cd ternary_inputs && python3 -IB "$B/wax_ternary.py" predict <projection.json >forecast.json)
shasum -a 256 ternary_inputs/*.json
python3 -IB "$B/wax_ternary.py" score >wax-ternary.json
python3 -IB "$B/wax_ternary.py" diagnose >wax-weights.json
python3 -IB "$B/wax_ternary.py" order >wax-order.json
```

The [projector and scorer](wax_transfer.py) pin the source, input and forecast hashes.
The [suite runner](../../../planning/tools/check_research_suite.py) checks complete reports with
`--replay lipid-physics=DIR --replay wax=DIR --replay wax-contrast=DIR`. The contrast uses
zero-based indices in the C36 subset ordered by solvent number then increasing mass fraction.
The same workspace supports `--replay wax-bath=DIR --replay wax-ternary=DIR --replay wax-weights=DIR`
and `--replay wax-order=DIR`.
