# Can a better melting point explain the alcohol mixtures?

**The forecast failed.** The two-reference model predicted a higher eutectic temperature than the
reported median in all five mixtures. Only one error was within 3 K. For the two octanol systems,
substituting a measured pure melting point made both errors larger. The immediate question is
whether the experimental readings represent one equilibrium event.

A [separate masked comparison](#the-other-85-temperatures) on 85 other temperatures in the
same file found a much better match to a composition-dependent melting curve. It leaves
the five original predictions and their failed score intact.

## What was withheld

[Carareto et al.](https://doi.org/10.1016/j.fluid.2011.01.028) studied five binary alcohol systems.
We used the [ThermoML file](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2011.01.028.json),
groups 2, 4, 6, 8 and 10. The forecast used the identities, endpoint names and design metadata.
No temperature, composition or fitted parameter from this paper entered the prediction. We excluded
the five groups labelled triple points. The archive already existed locally. Earlier analyst access
cannot be ruled out. The forecasting process ran in a directory containing only the projected input.
This was a local mask, without independent custody or external timestamps. Bead `fc-bd-001-t0w3r`
comments 1280–1283 record the protocol, prediction hashes, scorer hash and first result.

For each system remove the shorter alcohol from the C10–C18 even-chain library used by the
[earlier comparison](TRIESTERS.md#what-was-hidden). C8 is outside the library. The longer alcohol is
a measured input and may be a reference. The primary model uses the two nearest remaining melting
points and the existing fusion heat estimate. It assumes separate pure crystals, an ideal liquid,
constant fusion enthalpies and one common pressure. We used 101325 Pa because the selected groups
give no pressure constraint. The later library papers and shared authors limit independence.

The primary rule required five predictions, lower mean absolute error (MAE) than copying the nearest
reference, MAE at most 3 K and at least four pair medians within 3 K. The 62 readings have different
feed compositions. Each system contributes once to the primary score. The separate row score
compares the same invariant to every reading in that system.

| Model | Pair MAE (K) | Worst (K) | Pairs within 3 K | Rows within 3 K | Octanol pair MAE (K) |
|---|---:|---:|---:|---:|---:|
| Copy nearest | 19.181 | 24.16 | 0/5 | 0/62 | 23.690 |
| Affine heat and entropy | 10.722 | 16.92 | 1/5 | 7/62 | 15.434 |
| One reference | 3.796 | 6.01 | 1/5 | 12/62 | 5.669 |
| **Two references** | **3.477** | **5.03** | **1/5** | **21/62** | **4.603** |
| Two references with original UNIFAC | 3.519 | 5.10 | 1/5 | 21/62 | 4.658 |
| Measured target melting point | 3.171 | 5.66 | 3/5 | 36/62 | 5.287 |

The last control replaces only the shorter alcohol's melting temperature. The C8 value comes from
[the 2014 alcohol study](https://doi.org/10.1016/j.tca.2014.05.022). No coefficients or
tolerances were changed after the reveal. All model outputs are Estimated and carry no grants.

## Where a single temperature fails

At fixed pressure, [the phase rule](https://ocw.mit.edu/courses/3-012-fundamentals-of-materials-science-fall-2005/035a066821e0c4505acb061efe0f7107_lec19t_note.pdf#page=5)
gives two components and three equilibrium phases zero degrees of freedom. Changing the bulk feed
can change amounts while the same three phases coexist at their invariant temperature. This argument
requires the same phases, pressure and equilibrium throughout. It does not require an ideal liquid.

The first replay checked intersection of the reported expanded bands and separately ±3 K. The
minimum miss counts and extra half-widths below are **post-reveal diagnostics**. We treat the
expanded uncertainties as hard bounds for this sensitivity test. They have no assumed simultaneous
confidence level. Nothing was omitted from the score.

| Alcohols by carbon count | Primary error (K) | Readings | Minimum misses at reported widths | Extra half-width needed (K) | Minimum misses at ±3 K |
|---|---:|---:|---:|---:|---:|
| 8 + 12 | +5.03 | 9 | 2 | 0.895 | 0 |
| 8 + 14 | +4.18 | 13 | 5 | 1.870 | 1 |
| 10 + 14 | +3.43 | 14 | 2 | 0.435 | 0 |
| 10 + 16 | +3.46 | 17 | 0 | 0 | 0 |
| 12 + 18 | +1.29 | 9 | 0 | 0 | 0 |

C8 + C14 spans 6.24 K. Every single-temperature prediction must miss at least one reading by
at least 3.12 K. Even an arbitrary common thermometer offset preserves this spread. This
does **not** explain the positive bias against the medians or prove a particular transition was
mislabelled. The [authors' abstract](https://hero.epa.gov/reference/4940894/) reports additional
transitions and some solid solubility. It describes DSC while the archived eutectic groups say DTA.
Check the original traces and the event definition, especially for the two extremes in group 4.
Independent measurements should distinguish onset, peak and clearing temperature and identify the
solid phases under a common pressure and thermal history.

## Try the calculators

Both examples use synthetic data. From the repository root run

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"invariant_check","inputs":{"pair":["A","B"],"pressure_Pa":100000,
 "observations":[{"pressure_Pa":100000,"temperature_K":[280,282]},
                 {"pressure_Pa":100000,"temperature_K":[284,288]},
                 {"pressure_Pa":100000,"temperature_K":[281,284]}]}}
JSON
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"eutectic_bounds","inputs":{"target":"A","pressure_Pa":100000,
 "tm_K":[150,500],"fusion_J_mol":[1000,500000],
 "partners":{"B":{"tm_K":[320,320],"fusion_J_mol":[38000,38000]},
             "C":{"tm_K":[290,290],"fusion_J_mol":[29000,29000]}},
 "observations":[{"partner":"B","pressure_Pa":100000,"temperature_K":[291.64,291.66]},
                 {"partner":"C","pressure_Pa":100000,"temperature_K":[276.90,276.92]}]}}
JSON
```

The first command identifies two incompatible rows by zero-based index. Half the positive gap
between the largest lower bound and smallest upper bound is the minimum extra allowance on every
side. The maximum number of overlapping closed intervals gives the most readings any temperature
can fit. The example requires 1 K extra and forces at least one miss at the original widths.

The second command asks which **single** melting point and fusion heat of A could explain its
invariants with B and C. Both bands admit a target at 300 K and 25 kJ/mol. No feed composition
is substituted for a eutectic liquid composition.

For each partner B with known melting temperature M and fusion heat Q, ideal saturation at
temperature T requires `x_B = exp[(Q/R)(1/M − 1/T)]`. For the target with melting point m and
fusion heat H, use `x_A = 1 − x_B`. Thus

```text
1/m = 1/T + R ln(1 − x_B) / H
```

Below M the right side decreases with T and increases with M and Q. Intersect the readings of
each binary first, then use opposite corners of the partner and temperature intervals. These
give upper and lower lines in 1/H. Requiring every lower line to lie below every upper line
bounds 1/H across all partners. Both envelopes decrease or stay constant, so evaluating their
extremes gives the marginal limits on m. The two output intervals are correlated. Arbitrary
combinations of endpoints need not be possible. An overlap cannot establish equilibrium.

Under the ±3 K stress, the two decanol systems admit a shared 275.55–278.07 K target melting
point with the forecast heat fixed. Allowing both pure properties to vary widens the projection
to 274.84–282.59 K. Neither projection supplies a new measured value. For octanol the repeated
temperatures already conflict before the solver uses a single pure property.

## Liquid stability

**Post-reveal result.** Even if the liquid composition is completely unknown, an ideal liquid
fails a necessary stability condition for 22 of 22 octanol readings at ±3 K after substituting
calorimetry for the shorter alcohol. That conclusion depends on the partner's pure phase
functions. With only the α form of tetradecanol available, the count for C8 + C14 falls from
13 to 6. With β available, all 13 fail. The data do not identify the crystal form.

### Reproduce a bound

This synthetic binary has identical pure components. At 200 K, mixing ideally saves at most
`RT ln 2` per mole against a 4 kJ/mol cost of melting. A stable liquid would require at least
another 2.847 kJ/mol of stabilization. Run from the repository root.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"liquid_stability","inputs":{"pair":["A","B"],"pressure_Pa":100000,
 "temperature_interval_K":[200,200],"cards":{
 "A":{"pressure_Pa":100000,"tm_K":[300,300],"fusion_J_mol":[12000,12000],"delta_cp_J_mol_K":[0,0]},
 "B":{"pressure_Pa":100000,"tm_K":[300,300],"fusion_J_mol":[12000,12000],"delta_cp_J_mol_K":[0,0]}}}}
JSON
```

The output gives an **upper** bound on excess Gibbs energy, here −2847.37 J/mol.
`min_ln_gamma_upper` bounds the smallest log activity coefficient among present components.
An ideal liquid is excluded when that bound is negative. With an assay this can happen even
if the total energy test is inconclusive. A pure endpoint cannot gain energy from mixing.
The two entries of `single_pure_drop_J_mol_lower` are alternatives. Each gives the minimum
required decrease in that pure liquid–solid Gibbs difference if only that species changes
and the liquid stays ideal. This comparison allows any composition.

Supply an optional `x_first_interval` only for a **liquid** mole fraction measurement.
The bulk feed can be very different. For competing crystals, supply
[`phases`](../../lab-notebook/thermal-memory/extension/ACIDS.md#fixed-pressure-calculator)
in place of `cards`. Each named substance needs a liquid and its accessible pure crystals at
the same pressure. Each card bounds liquid minus crystal heat capacity throughout the interval
from the coldest temperature to melting. A latent heat, a heat capacity and a Gibbs difference
have different roles and units.

### Why composition can be eliminated

Write `dᵢ = max(0, (Gᵢ(liquid) − Gᵢ(crystal))/(RT))` with the lowest accessible crystal
Gibbs energy. Stability against separating either pure phase requires `ln(xᵢ γᵢ) ≤ −dᵢ`.
The pure liquid is also a competitor. Summing with mole fractions gives
`Gᴱ/(RT) ≤ −Σ xᵢ(dᵢ + ln xᵢ)`. The convex sum on the right before negation is smallest at
`xᵢ = exp(−dᵢ)/Z`, where `Z = Σ exp(−dᵢ)`. Thus `Gᴱ/(RT) ≤ ln Z`. At least one log
activity coefficient must also be at most `ln Z`. A measured liquid range can tighten both
bounds. Additional solids can tighten the stability requirements while the pure phases remain
accessible. Suppressing one solid kinetically changes that assumption.

For a card, integrate the fusion enthalpy divided by `RT²` from the observation to melting.
Using the largest allowed heat capacity difference gives the smallest enthalpy upon cooling.
Positive fusion heat throughout permits using the warmest observation and the lowest heat.
Check **both** melting endpoints. For a melting anchor `m > T`, the derivative of
`R d` with respect to `m` is `H/m² − ΔCp (1/T − 1/m)`. For positive heat capacity
difference it can turn negative. The interior stationary point is a maximum. A synthetic
test at 200 K with melting in 300–350 K, heat 6000 J/mol and difference 39 J/(mol K)
allows an ideal liquid at the upper anchor even though the lower one excludes it.
Multiplying a positive deficit by the cold-end `RT`
then gives a conservative lower bound in J/mol. Phase functions use the same monotonicity.

### What the pure measurements change

The two width columns count readings incompatible with **any** ideal liquid composition.
The two final columns use each pair's median temperature as a sensitivity point. Both energy
columns are lower bounds in J/mol rounded to the nearest unit. The last column assumes only
the longer alcohol's pure Gibbs difference changes. No observation was dropped.

| Alcohols | Reported widths | ±3 K | Liquid stabilization | Partner-only decrease |
|---|---:|---:|---:|---:|
| C8 + C12 | 9/9 | 9/9 | 652 | 3010 |
| C8 + C14 | 13/13 | 13/13 | 485 | 5029 |
| C10 + C14 | 14/14 | 9/14 | 395 | 2117 |
| C10 + C16 | 17/17 | 1/17 | 256 | 3441 |
| C12 + C18 | 4/9 | 0/9 | 167 | 2032 |

The `bands` calculation replaces only the shorter alcohol. It uses the triple point and
fusion heat from the adiabatic calorimetry of [C8 and C10](https://trc.nist.gov/ThermoML/10.1021/je0340856.html)
and [C12](https://trc.nist.gov/ThermoML/10.1021/je025524o.html). It uses the tabulated
heat capacities of both phases at the transition, allowing the reported expanded widths
simultaneously. The widths are sensitivity ranges. The constant extrapolation below melting
and the transfer of triple-point and saturation data to 101325 Pa are assumptions outside
those ranges. Partners keep their original constant-heat inputs. Replacing C12 as well in
C8 + C12 still excludes all nine at ±3 K.

The frozen cards exclude 17/22 octanol readings at ±3 K. Using new central transition
temperatures and heats alone excludes 22/22. Including the heat capacity correction retains
22/22. The [WebBook octanol table](https://webbook.nist.gov/cgi/cbook.cgi?ID=C111875&Mask=4#Thermo-Phase)
reports a slightly different value from the same publication. Using that entry separately
also gives 22/22. For C10 + C16, the count drops from 14/17 to 1/17 under the new inputs.
Passing this necessary test cannot establish coexistence or repair the original prediction.

**The two pure inputs can cancel.** For C10 + C16, changing only decanol's transition
temperature nearly halves the required stabilization at the median. Changing only its fusion
heat increases it. Changing both leaves almost the same deficit as before. The slopes with
temperature differ, so the same two models can give very different ±3 K counts. These controls
use the same calorimetry source in every column after the first. The triple point differs from
the original normal-melting control. All entries are minimum stabilization in J/mol at the median.

| Alcohols | Frozen | Change T only | Change H only | Change both | Both and heat capacity |
|---|---:|---:|---:|---:|---:|
| C8 + C12 | 355 | 384 | 629 | 674 | 662 |
| C8 + C14 | 277 | 310 | 450 | 499 | 495 |
| C10 + C14 | 290 | 171 | 608 | 417 | 412 |
| C10 + C16 | 271 | 139 | 485 | 271 | 269 |
| C12 + C18 | 170 | 173 | 192 | 195 | 195 |

The [tetradecanol transition table](https://webbook.nist.gov/cgi/cbook.cgi?ID=C112721&Mask=4#Thermo-Phase)
provides separate direct α and β fusion entries. Extrapolating each with constant fusion
heat gives 6/13 and 13/13 exclusions respectively for C8 + C14 and 0/14 and 12/14 for C10 + C14
at ±3 K. The α-only test removes the β competitor. It cannot justify that removal. A useful
next measurement is diffraction on the solid at the thermal event, paired with an equilibrium
liquid assay, pressure and separate onset and peak readings on the same sample. The
[related thesis record](https://bv.fapesp.br/pt/dissertacoes-teses/75623/estudo-do-equilibrio-solido-liquido-em-sistemas-binarios-de)
also describes DSC and microscopy. The original traces and row-level event assignments remain
unconfirmed.

## Competing crystals

Can the two fusion measurements and the solid transition describe one stable equilibrium?
Take both forms to the **same** pure liquid at one pressure. For each crystal, let
`g = G_liquid − G_crystal` and `h = H_liquid − H_crystal`. At temperature T, extrapolating
from melting point m and fusion heat H with constant liquid minus solid heat capacity C gives

```
h(T) = H + C (T − m)
g(T) = h(T) − T [H/m + C ln(T/m)]
```

At an equilibrium transition from i to f, `g_i − g_f` must vanish, `h_i − h_f` must equal the
transition heat and neither solid may lie above the liquid. These are separate necessary
conditions. The heat of the transition is a check on the difference between direct paths.
Adding it to a direct fusion heat for the same starting form would count it twice.
When the sign of the path heat difference is fixed, the derivative of `(g_i − g_f)/T` has
the opposite sign. Comparing at common temperature endpoints avoids a false crossing between
two different temperatures. An interval containing zero still leaves equality undecided.

Try a synthetic example from the repository root. At 260 K the two solids tie 2,400 J/mol
below the liquid. Both residuals vanish. The species label identifies the input only.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"transition_cycle","inputs":{"smiles":"O","pressure_Pa":100000,
 "forms":{"a":{"pressure_Pa":100000,"tm_K":[300,300],"fusion_J_mol":[18000,18000],"delta_cp_J_mol_K":[0,0]},
          "b":{"pressure_Pa":100000,"tm_K":[320,320],"fusion_J_mol":[12800,12800],"delta_cp_J_mol_K":[0,0]}},
 "transition":{"initial":"a","final":"b","pressure_Pa":100000,
               "temperature_K":[260,260],"enthalpy_J_mol":[5200,5200]}}}
JSON
```

### Tetradecanol after reveal

The [WebBook entries](https://webbook.nist.gov/cgi/cbook.cgi?ID=C112721&Mask=D&Units=SI#Thermo-Phase)
from the [1974 study](https://doi.org/10.1016/0021-9614(74)90009-3) give a different result.
Assume transfer to 101,325 Pa and positive fusion enthalpy throughout each path. The β → α
event sits above **both** fusion points. Even if all three temperatures can move independently,
the smallest common half-width that can restore their ordering is about 0.20 K. A shared
thermometer offset cancels. A separate entry lacks a destination in the table. A
[later thesis, Table 2.4](https://central.bac-lac.gc.ca/.item?app=Library&id=TC-NSHD-49088&oclc_number=1008602208&op=pdf#page=92)
associates a transition with γ. The replay keeps the unnamed entry unresolved.

| C14 assumptions | Indirect minus reported heat (J/mol) | Both solids above liquid | Ideal liquid excluded at reported widths | At ±3 K |
|---|---:|:---:|---:|---:|
| Central values, constant fusion heats | +610 | Yes | 27/27 | 25/27 |
| Half a displayed digit on each reported value | +608.5 to +611.5 | Yes | 27/27 | 25/27 |
| Same rounding and each C between −94.2 and +94.2 J/(mol K) | +533.14 to +686.86 | Yes | 27/27 | 24/27 |

Rounding here allows ±0.05 K and ±0.5 J/mol. It covers the small central Gibbs discrepancy
(about +0.46 J/mol), while at least another 0.15 K of independent movement is needed for
temperature ordering. The capacity range uses the largest absolute C including reported widths
among the three shorter controls. Both choices are sensitivity tests. Neither measures C14
uncertainty. Even allowing C to vary, transporting both heats changes their difference by at
most `sup |C| × (|T − m_i| + |T − m_f|)`. Dividing the smallest absolute uncorrected residual
by the largest summed span requires about 1,017 J/(mol K) centrally or 761 after rounding
to close the heat difference alone. Different thermal histories or metastable events remain
possible. This calculation cannot certify which events occurred.

For `liquid_stability`, replace a species' card with `{"forms":{"α":cardA,"β":cardB}}` to
allow both crystals. The largest positive fusion drive sets the restriction on that species'
activity. Ties remain in `form_competition`. With the shorter alcohols' measured input bands
and both C14 forms accessible, only β survives the pure-phase comparison on all 27 rows in
every scenario, at both widths. That conditional result cannot identify a crystal in a sample.
The exclusions concern a stable **ideal** liquid at any composition. They leave nonideal
liquids and the actual experimental event open. All original misses stand.

## Can UNIFAC explain the readings?

**The two octanol pairs still fail, even allowing ±3 K and any liquid composition.**
This post-reveal test uses the same [original UNIFAC parameters](https://www.ddbst.com/published-parameters-unifac.html)
as the forecast. It asks whether the model can stabilize a liquid against the accessible pure
phases anywhere in the temperature interval. The bound applies even if the composition at
the event is unknown. No local liquidus root or fitted correction enters the comparison.

| Alcohols | Readings | Frozen, reported widths | Frozen, ±3 K | Substituted, reported widths | Substituted, ±3 K |
|---|---:|---:|---:|---:|---:|
| C8 + C12 | 9 | 9 | 8 | 9 | 9 |
| C8 + C14 | 13 | 13 | 9 | 13 | 13 |
| C10 + C14 | 14 | 14 | 9 | 14 | 11 |
| C10 + C16 | 17 | 17 | 11 | 17 | 1 |
| C12 + C18 | 9 | 4 | 0 | 4 | 0 |
| **Excluded** | **62** | **57** | **37** | **57** | **34** |

Frozen retains the original pure predictions and partner inputs. Substituted uses the full
calorimetry bands for C8, C10 and C12 wherever present, both C14 forms with the capacity
stress range, and the original C16 and C18 partners. All cases assume transfer to 101,325 Pa.
With these substitutions, the smallest additional stabilization needed across the ±3 K
octanol rows exceeds 180 J/mol for C8 + C12 and 33 J/mol for C8 + C14. C10 + C16 is much
more sensitive to the pure data. An exclusion could reflect the assumed pure properties,
failure of the liquid model or a different event. No surviving row establishes equilibrium.

### A bound over the whole liquid composition range

Give `liquid_stability` the same `counts` and `parameters` as `group_phase_curve`. The optional
`group_stability.gap_J_mol_lower` reports a lower bound on the extra stabilization required.
Zero is inconclusive. The original sign test requires at most two active main groups with both
directed interaction temperatures nonnegative. For other cases use the
[interval calculation](#signed-interactions-and-temperature-dependent-stability) below.

To see why, write the [original UNIFAC](https://thermo.readthedocs.io/thermo.unifac.html)
mixing energy in units of RT. The residual per surface area is a sum of terms
`−y ln(p + (1−p)y)` with surface fraction y and `p = exp(−a/T)` in (0,1]. Each term is
concave, so subtracting the area-weighted pure residuals leaves a nonnegative contribution.
The shape term is five times the mean area times the relative entropy of surface fractions
against volume fractions, also nonnegative. Only the size term can reduce the ideal sum.
With group volumes rᵢ and `r̄ = Σ xᵢ rᵢ`, comparison to pure phases therefore gives the floor

```
Σ xᵢ [dᵢ + ln xᵢ + ln(rᵢ/r̄)] ≥ Σ xᵢ [dᵢ + ln xᵢ + ln(rᵢ/u) + 1 − rᵢ/u].
```

The inequality is the tangent to `−ln r̄` at any positive u. A numerical search picks u near
the minimum to tighten the bound. The right side still has the analytic entropy minimum
used in [liquid stability](#why-composition-can-be-eliminated), including a restricted liquid
assay interval. A poor pivot can weaken the test but cannot rule out a feasible liquid.
The bound applies to the sum, so it gives no separate activity coefficient for either molecule.

### Signed interactions and temperature-dependent stability

Use `activity_grid` to cover a liquid composition and temperature range when
the directed interactions have either sign or more than two main groups occur.
The same option works with original and Dortmund UNIFAC. This calculation
asks whether the liquid can compete with the pure phases anywhere in that
range. The composition must describe the **liquid**. If the only known quantity
is the bulk feed, omit `x_first_interval` to cover all liquid compositions.

This synthetic example uses the same invented group parameters and pure phases as
[the solid assay](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#how-much-solid-remains-in-the-bath).
Run it from the repository root. Both substances have an assumed 300 K melting
point and a 12 kJ/mol fusion heat. The molecules only determine the subgroup counts.

```sh
F="${CARGO_TARGET_DIR:-annex/target}/release/fchem"
python3 -IB docs/delivery/BD-554/thermal.py --fchem "$F" - <<'JSON'
{"operation":"liquid_stability","inputs":{
  "pair":["B","C"],"structures":{"B":"CCCC","C":"CO"},
  "pressure_Pa":100000,"temperature_interval_K":[264,266],
  "activity_grid":{"x_slices":32,"temperature_slices":1},
  "cards":{
    "B":{"pressure_Pa":100000,"tm_K":[300,300],"fusion_J_mol":[12000,12000],"delta_cp_J_mol_K":[0,0]},
    "C":{"pressure_Pa":100000,"tm_K":[300,300],"fusion_J_mol":[12000,12000],"delta_cp_J_mol_K":[0,0]}},
  "parameters":{"model":"dortmund",
    "subgroups":{"CH3":["1",0.25,0.25],"CH2":["1",0.25,0.25],"CH3OH":["6",1,1]},
    "interaction_K":{"1":{"6":[55,0.06,0.00012]},"6":{"1":[55,0.06,0.00012]}}}}}
JSON
```

The ideal comparison is inconclusive. With the stated liquid model,
`group_stability.gap_J_mol_lower` exceeds **62 J/mol** over the entire range.
Change `x_slices` to 8 and the looser bounds leave two regions unresolved, from
0.375 to 0.5 and from 0.5 to 0.625 mole fraction B. No observation changed.

Each rectangle bounds both log activity coefficients before adding ideal mixing.
For each component, add that lower bound to the smallest allowed pure driving
force in units of RT. The two resulting constants play the role of `dᵢ` in the
entropy minimum above. This bounds the average Gibbs gap and the largest
present component's chemical potential gap over the entire interval. At a pure
end, only that species competes. A positive `largest_component_gap_J_mol_lower`
can rule out the liquid even when the average is inconclusive. A remaining
region in `unresolved_regions` only says the test did not exclude it. The
calculation cannot establish equilibrium or eliminate a competing liquid split.

The two slice counts are positive integers with a product at most 256. A
point interval uses one slice. Dortmund defaults to 32 composition slices
and one temperature slice. Omit the grid with original parameters to replay
the earlier sign test. To run without the native program, replace `structures`
with `"counts":{"B":{"CH3":2,"CH2":2},"C":{"CH3OH":1}}` and omit `--fchem "$F"`.

## The other 85 temperatures

**The ideal last-solid forecast passed the prespecified comparison.** Average the absolute
errors within each pair, then give each of the five pairs the same weight. The mean was
1.41 K. Eleven readings missed by more than 3 K, including one by 8.76 K.

The [paper](https://doi.org/10.1016/j.fluid.2011.01.028) discusses liquidus lines and other
thermal transitions. The [archive](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2011.01.028.json)
labels groups 1, 3, 5, 7 and 9 as triple points. Each covers both pure endpoints and a series
of compositions. We retained those labels and asked what would happen **if** these temperatures
tracked the disappearance of the last solid. We took x as the reported liquid mole fraction
of the shorter alcohol and assumed a common pressure of 101,325 Pa.

Bead `fc-bd-001-ykabr` comments 1296–1299 record the rule, forecasts, scorer and first result.
The odd groups were excluded from the earlier score. The forecast used the existing two-reference
pure predictions, original partner inputs and projected fractions. The projection reproduced even
after removing every property value. The isolated forecast directory initially contained only
that projection. This local mask came after the earlier study on the same article. Prior access
cannot be ruled out. There was no independent custodian.

The ideal curve had to cover all 85 points, reach a pair-weighted mean absolute error (MAE)
of at most 3 K, reach that threshold for at least four pairs and strictly beat both the fixed
eutectic forecast and a straight line between the same pure temperatures. The interior scores
exclude the ten pure endpoints. The hindsight median uses the answers and bounds how well
any single constant per pair could do on absolute error.

| Method | Pair MAE (K) | Pair MAEs ≤3 K | Rows within 3 K | Interior MAE (K) | Interior within 3 K |
|---|---:|---:|---:|---:|---:|
| Fixed eutectic | 25.488 | 0/5 | 11/85 | 25.855 | 8/75 |
| Pure endpoint line | 5.978 | 0/5 | 28/85 | 6.708 | 18/75 |
| Ideal last solid | 1.413 | 5/5 | 74/85 | 1.550 | 64/75 |
| Original UNIFAC | 1.398 | 5/5 | 75/85 | 1.533 | 65/75 |
| Hindsight median | 11.441 | 0/5 | 12/85 | 10.326 | 12/75 |

The event choice matters more here than switching liquid models. All 62 earlier readings
have a nominal composition match in the odd groups. The latter temperature is higher in
62/62 comparisons. Their temperature intervals are disjoint for 61/62 at reported widths
and 60/62 at ±3 K per event. Matching compositions do not establish a common specimen.
Only the original traces and phase assignments can settle the interpretation.

## Identify a liquidus conflict

The remaining analysis uses the exposed temperatures. Try these synthetic readings from
the repository root. Each row gives a liquid mole fraction of A and a kelvin interval.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"liquidus_heat_contrast","inputs":{"pair":["A","B"],"pressure_Pa":100000,
 "observations":[{"x_first":1,"temperature_K":[300,300],"pressure_Pa":100000},
                 {"x_first":0.6,"temperature_K":[290,290],"pressure_Pa":100000},
                 {"x_first":0.45,"temperature_K":[280,280],"pressure_Pa":100000}]}}
JSON
```

* `liquidus_shape` uses those same inputs with exact x. The example permits a curve that
  decreases then increases, including a missing branch. Compare the strict turn bounds and
  the separate single-temperature `invariant` result. At each x the greater of the left
  and right running minima of the upper limits is the highest possible such curve. Half the
  largest positive difference between a lower limit and this curve gives the minimum extra
  half-width. Repeats at identical x have to agree.
* `liquidus_branches` also takes `pure` with one entry per species, for example
  `{"A":{"tm_K":[150,500],"fusion_J_mol":[1000,500000]},"B":{"tm_K":[150,500],"fusion_J_mol":[1000,500000]}}`.
  It intersects pure endpoints with the input intervals. With convex liquid free energy,
  ordinary fusion and separate pure crystals, the second component can be last on a prefix
  of increasing x and the first component on the remainder. The solver checks every permitted
  switch against [the common-reference constraints](../../lab-notebook/thermal-memory/extension/CONTACT.md).
  Counts refer to distinct interior fractions. A necessary interaction range belongs to its
  own switch. A survivor leaves the model unresolved. Both constant-heat hypotheses fail
  in the example.
* `liquidus_heat_contrast` needs no pure inputs. Here it requires the liquid minus solid
  heat capacity of A to reach at least 1,737 J/(mol K) somewhere. It accepts intervals for
  `x_first` and tests both components. Measure the liquid composition independently if it
  could differ from the feed.

### A three-reading test

For an ideal liquid and one accessible pure crystal per component, let H be positive fusion
enthalpy. Put y = 1/T. The saturation value of `−R ln x` increases with y at rate H. Consider
three decreasing fractions of one component, `xᵢ > xⱼ > xₖ > 0`, with `Tⱼ > Tₖ`. The other
component is more dilute and warmer at j than at k. It must be undersaturated at j, so the
chosen component must be the last crystal there. This also requires `Tᵢ > Tⱼ`.

At i and k the chosen component need only be at or below saturation. Its mean heat over
the warmer inverse-temperature interval is therefore at least `R ln(xᵢ/xⱼ)/(yⱼ−yᵢ)`.
Over the colder interval the mean is at most `R ln(xⱼ/xₖ)/(yₖ−yⱼ)`. The calculator takes
the permissive interval endpoints throughout. A positive difference rules out constant H.

For continuous heat transport without an intervening transition, divide this positive
difference by an upper bound on the separation of the mean temperatures. Uniform weighting
in y puts each temperature mean between the harmonic and arithmetic means of its endpoints.
Using the arithmetic mean on the warm side and the harmonic on the cold side bounds their
separation from above. The resulting lower bound concerns the largest liquid minus solid
heat capacity somewhere along the path. It gives no value at a particular temperature.

| Alcohols | Ideal curve MAE (K) | Worst error (K) | Constant heat models still possible at reported widths | At ±3 K |
|---|---:|---:|---|---|
| C8 + C12 | 1.91 | 4.40 | Neither | Ideal and regular |
| C8 + C14 | 1.65 | 8.76 | Neither | Regular only |
| C10 + C14 | 1.19 | 6.00 | Neither | Ideal and regular |
| C10 + C16 | 0.89 | 4.77 | Ideal and regular | Ideal and regular |
| C12 + C18 | 1.43 | 6.87 | Regular only | Ideal and regular |

All five curves satisfy the shape test at reported widths. The last two columns allow
melting points anywhere in 150–500 K consistent with the endpoints and fusion heats anywhere
in 1–500 kJ/mol. Regular means one temperature-independent interaction in a convex liquid.
With the original pure inputs fixed, every ideal curve misses at least one row even at ±3 K.

The C8 + C14 conflict at ±3 K survives without those pure bounds. Rows 4, 17 and 18
(zero-based after sorting by increasing octanol fraction) require tetradecanol mean fusion
heats of at least 38.87 kJ/mol on the warm side and at most 28.43 on the cold side. The
heat-capacity bound is about 352 J/(mol K) at the archived fractions. Allowing ±0.001
in each mole fraction lowers the strongest bound to about 304. At ±0.01 this particular
test is inconclusive. These are sensitivity ranges. A phase change, nonideal activities,
mixed crystals or a different experimental event could invalidate the assumptions.

## Changing the solvent

**No change to the pure melting points, heats or heat capacities alone can reconcile
these three readings** under the last-solid interpretation, the nominal liquid fractions
and either of the two liquid models below. This is a diagnostic after the reveal.

Take group 3, row 16 in octanol + tetradecanol. Count from zero after sorting by increasing
fraction of the shorter alcohol. The liquid can lose its last pure crystal only if at
least one component is saturated. Even allowing ±3 K independently at each reading,

* Octanol cannot be saturated. It has higher calculated activity in a colder liquid
  in the same system (group 3, row 18).
* Tetradecanol cannot be saturated either. It has higher calculated activity in a
  colder liquid with **decanol** (group 5, row 16). The temperature intervals are
  separated by at least 2.38 K.

This comparison uses only interior measurements. Repeating it with the ten endpoints
gives the same conflicting warm row. The pure octanol endpoint then gives a stronger
octanol comparison. No individual pair gives a contradiction in this test. The
[previous heat test](#a-three-reading-test) uses a different set of rows and assumptions.

### Why the pure data cancel

Write `sᵢ(T)` for the liquid activity in equilibrium with the most stable accessible
pure crystal of i, relative to the pure liquid at the same T and pressure. For
[positive fusion enthalpy](../../lab-notebook/thermal-memory/extension/LATTICES.md#removing-the-pure-inputs),
`d ln sᵢ/dT = ΔHfus,ᵢ/(RT²) > 0`. At a change of stable crystal the two saturation values
agree. The magnitude of the heat and the identities of the individual forms can vary.

At a cold reading c, stability against precipitation requires `aᵢ(c) ≤ sᵢ(Tc)`.
If i were the last pure crystal at the warm reading w, then
`aᵢ(c) ≤ sᵢ(Tc) < sᵢ(Tw) = aᵢ(w)`. For touching temperature intervals replace the strict
inequality with a weak one. The colder crystal need never be named. The two components
may have different colder witnesses. The calculator checks each against the greatest
eligible lower activity, retaining the source row. It returns a conflict only when
every allowed last crystal fails. A missing conflict leaves the question open.

### What a mixed crystal would require

Let `dᵢ` be a lower bound on `ln[aᵢ(c)/aᵢ(w)]` from the colder comparison for i.
At the warm event the liquid chemical potential of i lies at least `RT dᵢ` below
that of the corresponding pure crystal. An equilibrium mixed solid of mole fractions
y must therefore lie at least `RT Σ yᵢdᵢ ≥ RT min dᵢ` below separated pure crystals
of that same overall composition. If the solid mixes **ideally** on those pure
references, it must also satisfy `yᵢ ≤ exp(−dᵢ)`. The energy bound allows nonideal solids.

The table gives conservative lower bounds at ±3 K. Mole fraction changes apply
independently to each reading. The percentages concern the solid at the warmer event.

| Liquid | Mole fraction half-width | Stabilization (J/mol) | Minimum octanol in an ideal solid (mol %) |
|---|---:|---:|---:|
| Ideal | 0 | 73.30 | 3.10 |
| Original UNIFAC | 0 | 29.67 | 1.27 |
| Ideal | 0.0005 | 58.03 | 2.46 |
| Original UNIFAC | 0.0005 | 13.43 | 0.57 |
| Ideal | 0.001 | 42.75 | 1.82 |

Original UNIFAC is inconclusive at ±0.001. Both tests are inconclusive at ±0.01.
The same pattern of exclusions holds with the reported temperature widths. The
fraction widths are sensitivity choices. The archive gives digit counts without
an uncertainty interval for these fractions.

The [authors' abstract](https://hero.epa.gov/reference/4940894/) reports solid solutions
in a region of each diagram and additional transitions. It describes DSC and Dortmund
UNIFAC. The archived groups carry DTA and triple-point labels. We tested **original**
UNIFAC as used in the forecast. None of these observations identifies the phase at row 16.

The decisive check is to establish whether the three events actually mark the final
disappearance of a crystal at the same pressure. Confirm the liquid compositions at
the event, and measure the composition and structure of residual crystals approaching
the warm event. Under the nominal assumptions, an octanol fraction below 1.27 mol %
would also challenge both ideal-solid explanations. An impure specimen, different event,
nonequilibrium path or errors in the assumed liquid activities can change that conclusion.

### Component activity bounds

For the [original group model](https://thermo.readthedocs.io/thermo.unifac.html), put
`v = rᵢ/r̄`, `b = v q̄/qᵢ` and `h(u) = u − 1 − ln u`. As the component fraction increases,
both ratios move monotonically toward one. Bound the size term `−h(v)` and the shape
term `5 qᵢ h(b)` at opposite endpoints. Include the log mole fraction separately.

With two active main groups a residual term per unit area has the form
`f(y) = −y ln D(y)`, where y is its surface fraction, `D(y) = p + (1−p)y` and
`p = exp(−a/T)` for the interaction directed **into** this group. Its contribution
to the partial coefficient is `qᵢ [f(y) + f′(y)(z−y) − f(z)]` with z the corresponding
pure surface fraction. For nonnegative a, the curvature magnitude
`−f″(y) = [1 − (p/D(y))²]/y` decreases with p (take the continuous limit at zero).
The tangent excess is the integral of that curvature magnitude weighted by distance
from z. It shrinks as y moves toward z or T increases. This bounds the entire box,
including asymmetric interactions. The calculation does not assume that the sum
of all terms is monotone or that group parameters are exact physical properties.

### Try the cross-solvent test

These three synthetic readings reproduce the logic without the article. Removing any
one of them eliminates the conflict.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"liquidus_transfer","inputs":{"pressure_Pa":100000,"observations":[
 {"pair":["A","B"],"x_first":[0.45,0.5],"temperature_K":[260,261],"pressure_Pa":100000},
 {"pair":["A","C"],"x_first":[0.75,0.8],"temperature_K":[230,240],"pressure_Pa":100000},
 {"pair":["D","B"],"x_first":[0.2,0.25],"temperature_K":[240,250],"pressure_Pa":100000}]}}
JSON
```

Each row names its own pair. Use consistent species identifiers across pairs.
The optional `last_solid` field names one required pure species at that row.
Supply 2–512 rows. A scalar `x_first` is an exact decoded liquid mole fraction.
For a second comparison add `counts` keyed by species and one common `parameters`
table as in `group_phase_curve`. At most two active main groups per pair and
nonnegative directed interactions are supported.

### Does identifying the crystal matter for acids?

We repeated the [15-pair comparison](../../lab-notebook/thermal-memory/extension/LATTICES.md)
on the same 346 exposed interior observations, grouping only within a study. Each liquid
supplies a stability inequality for both species. The assigned calculation uses the
archived crystal identity **only at the warmer reading**. The unassigned calculation
tests both choices. All counts below refer to warmer rows with a contradiction, using
an ideal liquid and ±3 K. Counts in parentheses require strictly disjoint temperatures.

| Study | Rows | Assigned | Unassigned | Assigned with ±0.05 in x | Unassigned with ±0.05 in x |
|---|---:|---:|---:|---:|---:|
| Wei | 15 | 0 | 0 | 0 | 0 |
| Wang | 51 | 2 (2) | 2 (2) | 0 | 0 |
| Cabaleiro | 9 | 0 | 0 | 0 | 0 |
| Noshadi and Sadeghi | 271 | 13 (8) | 8 (4) | 3 (3) | 0 |

No pair tested alone gives a conflict. In the last study, even without assignments
at nominal fractions, group 13 row 7 requires a warm-to-cold activity coefficient
ratio above 1.1205 for at least one component if a pure crystal is last. Here rows
start at **one in source order**, following the acid study. At ±0.05 the earlier
butanoic-acid ratio above 1.2649 still follows from group 13 row 10 and a strictly
colder liquid at group 26 row 8 **if the warmer solid is pure butanoic acid**.
Establish that phase assignment first. Neither test independently measures activities.

## Replay

In a private directory outside the repository put these five originals under `quarantine/`.
Keep the archived source bytes and individual observations outside Git.

- `j.fluid.2011.01.028.json` from the [test article](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2011.01.028.json)
- `j.fluid.2014.01.004.json` and `j.fluid.2019.05.020.json` from the [reference library](TRIESTERS.md#replay)
- `j.tca.2014.05.022.json` from the [octanol control](https://trc.nist.gov/ThermoML/10.1016/j.tca.2014.05.022.json)
- `unifac.html` from [the original parameter tables](https://www.ddbst.com/published-parameters-unifac.html)

For the 85-temperature comparison, set `T` to the absolute BD-554 directory.
Run `python3 -IB -Werror "$T/alcohol_events.py"` and then
`python3 -IB -Werror "$T/alcohol_branches.py"`. To inspect the projection separately,
run the first script with `--project`, copy only `curve-input.json` into a fresh private
directory and run `python3 -IB -Werror "$T/alcohol_trial.py" curve` there. The forecast
SHA-256 is `1669eb7a6837e1be3215bf7851c4e688a9d1510fbc79a6ee755365ecca29c377`.

Run `python3 -IB -Werror "$T/alcohol_branches.py" --transfer` for the comparison
across solvents. Run `python3 -IB -Werror "$T/lattice_transfer.py"` separately in the
[lattice study workspace](../../lab-notebook/thermal-memory/extension/LATTICES.md#replay).
The latter reproduces the original failed screen and checks the new results by
exhaustive enumeration of the colder comparisons.

For the separate `alcohol-stability` replay, add
[`je0340856.json`](https://trc.nist.gov/ThermoML/10.1021/je0340856.json),
[`je025524o.json`](https://trc.nist.gov/ThermoML/10.1021/je025524o.json),
[`C111875.html`](https://webbook.nist.gov/cgi/cbook.cgi?ID=C111875&Mask=4) and
[`C112721.html`](https://webbook.nist.gov/cgi/cbook.cgi?ID=C112721&Mask=4) to the same
`quarantine/`. Run `python3 -IB -Werror "$T/alcohol_stability.py"` with `T` as below.
The reader checks both article digests, substance identities and the two specific SI table
digests. A changed table requires review. The separate output leaves the first score intact.
For `alcohol-forms`, run `python3 -IB -Werror "$T/alcohol_stability.py" --forms` on those same files.
For `alcohol-groups`, run `python3 -IB -Werror "$T/alcohol_stability.py" --groups` on the same inputs.

From that directory set `T` to the absolute path of `docs/delivery/BD-554`. Run
`python3 -IB -Werror "$T/alcohol_score.py"`. It reconstructs and checks the projected inputs,
predictions and controls before opening the test article. It verifies the article digest and
reverses the groups and records as an order check. The [research suite](README.md#run) checks the
entire first report against SHA-256 `b7117c0c741b1d20cac46a52cf8a3aefbef7673621290ef1ad385d682f28a994`.
A matching replay must still return `passed=false`.

Run this separate follow-up for the two miss counts and the extra width in each group.

```sh
python3 -IB - "$T" <<'PY'
import json, subprocess, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import alcohol_score as a
source = a.trial.pinned(Path("quarantine", a.ARTICLE+".json"), a.SOURCE)
for number, rows in a.readings(a.trial.document(source)).items():
    for width in [None, 3]:
        bands = [dict(pressure_Pa=a.trial.P, temperature_K=[
            a.nextafter(t-(width or u), -a.inf), a.nextafter(t+(width or u), a.inf)])
            for t, u in rows]
        request = dict(operation="invariant_check", inputs=dict(pair=["short","long"],
                       pressure_Pa=a.trial.P, observations=bands))
        result = json.loads(subprocess.check_output([sys.executable, "-IB", str(Path(sys.argv[1])/"thermal.py"), "-"],
                                                   input=json.dumps(request), text=True))
        print(number, width, result["minimum_misses"], round(result["minimum_additional_half_width_K"][0], 4))
PY
```
