# How much naphthalene dissolves at 25 °C?

**Estimated. The masked forecast failed.** The best model on this panel was Original UNIFAC.
The primary Dortmund forecast got 8 of 16 mole fractions within a factor of 1.20. Its
[earlier success on transfer heat](LIPID.md#predicting-new-solvent-contrasts) did not carry
over to absolute solubility. A separate check found incompatible heptane measurements
even without specifying either a liquid model or a melting curve. A
[third experiment](#does-a-third-experiment-resolve-the-conflict) strengthens the discrepancy.
Two further tests separate [vapor pressures](#the-solvents-without-the-crystal) from
[saturation in solvent blends](#five-alcohols-with-isooctane). A high concentration
score can coexist with an incorrect prediction of which phases are present.

## What we locked

At 298.15 K we predicted saturation in 12 solvents from a [separate pure fusion study](https://trc.nist.gov/ThermoML/10.1016/j.tca.2006.03.011.html),
constant fusion heat and the published [Original](https://www.ddbst.com/published-parameters-unifac.html)
or [Dortmund](https://www.ddbst.com/PublishedParametersUNIFACDO.html) parameters. The ideal
control uses the same pure measurements. All three assume the same pure crystal, negligible
pressure differences near one atmosphere and a stable liquid. None was fitted to the panel.

The 16 records come from [IUPAC Solubility Data Series volume 59](https://iupac.github.io/SolubilityDataSeries/volumes/SDS-59.pdf).
We used metadata and methods to select the records before viewing their solubilities.
Four solvents occur twice. Each received a single prediction per model.

| Source | Solvents | Method |
|---|---|---|
| Heric and Posey, 1964 | Hexane, hexadecane, cyclohexane, benzene, toluene | Equilibration with excess solid and refractometry |
| Chang, 1969 | Hexane, heptane, octane, cyclohexane, benzene, toluene, chloroform | Last-solid disappearance with interpolation to the bath |
| Dickhut and colleagues, 1989 | Ethanol through 1-pentanol, straight-chain primary alcohols | Equilibration with excess solid and UV analysis |

Bead `fc-bd-001-whvk2` records the rules, forecast and source hashes. The projection and
forecast in [solvent_bath.py](solvent_bath.py) reproduce without the outcome archives.
This is local masking. The earlier solvent panel was exposed, some solvent identities recur,
and the published parameter tables have no demonstrated training exclusion.

## A source numbering discrepancy

The initial scorer assigned the solute by the electronic component list. It stopped because
one expanded mole-fraction interval exceeded one. The [electronic heptane record](https://srdata.nist.gov/solubility/sol_detail.aspx?sysID=59_98)
lists naphthalene second. The [printed table on page 87](https://iupac.github.io/SolubilityDataSeries/volumes/SDS-59.pdf#page=117)
identifies it as component 1 and prints the columns in the order x₂, x₁. The
[database introduction](https://srdata.nist.gov/solubility/intro.aspx#Glossary.htm)
also assigns component 1 to the solute in compilations.

We inspected all 13 printed pages. All 16 electronic x₁ values equal the printed **naphthalene**
fractions, and all 16 electronic x₂ values equal the printed solvent fractions.
This conclusion is specific to the pinned records. The audit checks both fractions and
component identities. A different mapping or an incomplete page stops the replay.
Literal electronic component-2 scoring gives **0/16 for every model**. The results below
use the print identities resolved after reveal. The forecast bytes did not change.

## Absolute and conditional predictions

A hit requires the larger of measured and predicted mole fraction to be at most 1.20 times
the smaller. Errors are mean absolute natural logarithms of predicted divided by measured.
The equal-solvent column first averages the errors for a repeated solvent.

| Model | Hits | Mean error | Equal-solvent error | Hits from another solvent | Paired mean error |
|---|---:|---:|---:|---:|---:|
| Ideal | 5/16 | 0.722 | 0.831 | 18/74 | 0.494 |
| Original | 10/16 | 0.152 | 0.175 | 56/74 | 0.118 |
| Dortmund | 8/16 | 0.174 | 0.192 | 62/74 | 0.109 |

The primary required 16 predictions, at least 13 hits, mean error ≤ ln(1.20), and lower
errors than both controls under both weightings. All arms returned all predictions.
Dortmund missed the count and model comparisons. Its predicted underestimate in ethanol
held. Its predicted overestimate in heptane reversed.

For the secondary comparison one measured saturated solution sets the activity for a
different solvent in the same publication. At fixed temperature and pressure, equilibrium
with the same crystal requires equal solute activities relative to pure liquid. Only the
reference concentration enters each calculation. The 74 ordered pairs reuse all 16 readings.
The apparent improvement includes a new measured input and a different weighting of solvents.

## Can any common pure crystal explain the activities?

For each liquid model we bounded log activity over the reported fraction precision plus
half a printed digit. The stress case adds ±0.001 absolute mole fraction and the printed
temperature precision. For nonzero temperature widths we transport the log activity to
the bath using the integral of ΔH_fus/(R T²) with a positive fusion heat up to an assumed
40 kJ/mol. The heat may vary freely within that bound. We count overlapping closed intervals,
including liquid states that could be unstable. Every number below is a **hit ceiling** at
the stated precision, a different criterion from the factor-of-1.20 score.

| Dortmund | Common bath | Stress case |
|---|---:|---:|
| Heric and Posey | 2/5 | 2/5 |
| Chang | 5/7 | 5/7 |
| Dickhut and colleagues | 4/4 | 4/4 |
| Pooled, assuming a common crystal across publications | 10/16 | 11/16 |

Even under stress, the hexadecane and benzene results within Heric and Posey imply a gap
of at least 553 J/mol between the required pure chemical potentials. The corresponding
octane and benzene gap within Chang is at least 136 J/mol. A common melting correction
cannot remove either gap under these liquid and measurement assumptions. Overlap for
the alcohols leaves their compatibility open.

## Is the heptane discrepancy specific to a model?

**Post-reveal diagnostic, `fc-bd-001-tgsvq`.** Compare the printed records with
[Cui et al.](https://trc.nist.gov/ThermoML/10.1021/je800628a.html) in each common solvent.
On an ordinary stable branch,

```text
d ln(x_sat)/dT = ΔH_partial_fusion / (R T² · d ln(a)/d ln(x))
```

Positive partial fusion heat and positive liquid curvature require solubility to increase.
One strictly colder observation with a strictly higher fraction therefore contradicts the
joint assumptions. We allow the printed stress windows above and Cui's expanded temperature
bands plus ±0.001 absolute mole fraction. This assumes comparable pressure, materials and
equilibrium endpoints. It needs no fitted activity coefficients.

Only heptane shows a forced reversal among the five overlapping comparisons. Five
contradictions share the same Chang row. Even after adding ±3 K to **each** temperature
interval, two remain. The minimum number of inconsistent observations established this
way is one. No source has been identified as the culprit.

With the initial allowances, resolving all those conflicts by widening temperature alone
requires at least another 4.39 K per row if applied uniformly. Widening only mole fraction
requires at least another 0.017985 per row. These rounded limits come from different
pairs. The strongest next test is an independently assayed saturated heptane solution at
25 °C with documented purity, solid identity and convergence from both sides of equilibrium.

## Does a third experiment resolve the conflict?

**No.** [Dyshin et al.](https://doi.org/10.1134/S0036024408080037) report two days of
isothermal saturation at 298.15 K. Their article was submitted in 2007. The method and
authors differ from both earlier sources. The [original Table 1](https://csl.isc.irk.ru/BD/%D0%96%D1%83%D1%80%D0%BD%D0%B0%D0%BB%D1%8B/%D0%96%D1%83%D1%80%D0%BD%D0%B0%D0%BB%20%D1%84%D0%B8%D0%B7%20%D1%85%D0%B8%D0%BC%D0%B8%D0%B8%201989-2010/%D0%96%D0%A4%D0%A5_%D0%A2-82_%D0%9D%D0%BE%D0%BC%D0%B5%D1%80_08_2008.pdf#page=22)
and [English translation](https://www.academia.edu/53930789/The_volume_characteristics_of_solution_of_naphthalene_in_heptane_ethanol_mixtures_at_298_15_K)
agree. These are two versions of one experiment. The search exposed results, so this is
a follow-up to the locked forecasts, outside the original 16. See `fc-bd-001-6qzdt`.

Only the two neat solvent endpoints qualify for the binary comparison. Table 1's x is the heptane fraction **of
the solvent**, while m gives moles of naphthalene per kg of solvent. For a solvent molar
mass M in g/mol the dissolved fraction is m / (m + 1000/M). The table's endpoint molalities
also occur in its density series. We used nominal M of 100.205 for heptane and 46.069 for
ethanol. Both Original and Dortmund were within a factor of 1.20 in heptane. Neither
reached that tolerance in ethanol. Ideal missed both.

We allowed ±0.01 K thermostat precision, half the last printed digit in temperature
and molality, and another ±0.1 K and ±0.001 mole fraction. The last allowance is a
sensitivity assumption. The study gives no full solubility error budget. Naphthalene and
chromatography-grade heptane were used as received. Pressure and crystal identity remain
unconfirmed. [Cui's archive](https://trc.nist.gov/ThermoML/10.1021/je800628a.html) also
lists an ebulliometric method despite describing dynamic measurements in the abstract.
We used the archived solid–liquid temperatures and uncertainty bands.

| Heptane comparisons | Reversals | Minimum inconsistent rows | Reversals with ±3 K extra per row | Minimum then |
|---|---:|---:|---:|---:|
| Chang and Cui | 5 | 1 | 2 | 1 |
| Dyshin and Cui | 3 | 1 | 0 | 0 |
| All three | 8 | 2 | 2 | 1 |

The Dyshin point conflicts with Cui rows 4–6 in order of increasing mole fraction.
Chang conflicts with rows 4–8. Pairing Dyshin with row 4 and Chang with row 8 shows
why eliminating one observation cannot resolve the pooled discrepancy. A single
systematic error could still affect multiple rows. Under the stronger assumption
of **exactly identical temperature**, the Chang and Dyshin intervals are separated
by at least 0.00954 mole fraction. That gap alone proves nothing when temperatures
can differ. Ethanol has neither a forced reversal nor a same-bath gap. Phase-resolved
replication with a quantified concentration uncertainty would discriminate the alternatives.

## The solvents without the crystal

[Hongo et al.](https://doi.org/10.1021/je00016a010) measured vapor over ethanol with
hexane, heptane and octane at 298.15 K using a helium carrier. The prediction uses
the pure vapor pressures in [Table 1](https://www.electronicsandbooks.com/edt/manual/Magazine/J/Journal%20of%20Chemical%20%26%20Engineering%20Data/31-39/je00016a010.pdf).
In the ideal gas limit with negligible pressure corrections, pᵢ = xᵢ γᵢ pᵢ°. The
ethanol fraction here is p₁/(p₁+p₂), excluding helium. A split requires equal
chemical potentials of **both** species in both liquids. A coarse convex hull
proposes contacts. Refinement and numerical tangent checks precede the lever rule.

Before inspecting the mixed pressures we computed all 999 interior thousandths
for each system and each model. The first run refused 18 points because the
coarse chord could end before the actual contact. Refinement before testing the
feed resolved all 18 with every earlier numerical prediction unchanged. We locked
all 8,991 results in `fc-bd-001-gpq10`. Tables 4–6 contributed 17, 19 and 21 rows.
Each transcription was checked against the printed vapor fraction and both
activity coefficients at the reported precision.

| Liquid model | Both pressures within factor 1.10 | Both within 2% | Mean absolute log error | Equal-system error | Vapor fraction MAE |
|---|---:|---:|---:|---:|---:|
| Ideal | 0/57 | 0/57 | 0.84500 | 0.84693 | 0.21038 |
| Original | 44/57 | 12/57 | 0.04426 | 0.04452 | 0.01576 |
| Dortmund | 54/57 | 9/57 | 0.03070 | 0.03034 | 0.00987 |

Dortmund met the predeclared requirements for coverage, at least 80% hits and
lower error than both controls under both weightings. Original had more hits
at the authors' tighter 2% pressure precision. Published group fits could
include these measurements. There is no naphthalene in this test.

**After reveal** we checked the consequence of each predicted split. With fixed
liquid contacts both pressures must stay constant as the liquid amounts change.
Even allowing ±2% on measured pressures plus 5 Pa rounding, the ethanol pressure
intervals miss a common value by 473.6, 538.8 and 630 Pa for Original over 5, 9
and 11 rows respectively. Composition rounding by ±0.0005 stays inside each tie
line. Dortmund predicts one split in octane. Its five rows allow constant
pressures. Overlap alone cannot establish the liquid phases.

## A solute in two solvents

For solvent mole ratio u and total solute fraction z the overall fractions are
[z, (1−z)(1−u), (1−z)u]. Equilibrium sets ln(z γ₁) equal to the crystal chemical
potential relative to pure liquid in RT units. A measured saturated solution at
the same bath can set this value if the crystal and reference state agree.
The solver tests the liquid Gibbs tangent over the full composition triangle.
Stability along the fixed-ratio line alone can miss a downhill change of solvent ratio.
The search uses adaptive triangles and lower bounds on the mixing curvature in
two independent composition coordinates. These are floating-point estimates.

If requested, the solver can also find two liquids at saturation. It solves for
equal potentials of all components, checks the common plane against competing
compositions and balances **solvent moles** before reporting each liquid's
share of total moles. A narrow branch, further solids or an additional liquid
can escape this search. A refusal does not establish insolubility.

The three previously exposed interior rows of [Dyshin Table 1](#does-a-third-experiment-resolve-the-conflict)
use the mean molar mass of the solvent blend. All three models missed all three
solute fractions at factor 1.20 with the pure fusion card. Using either the
Dyshin or Dickhut ethanol saturation instead gave Original and Dortmund 3/3,
ideal 2/3. Using heptane gave Dortmund 2/3 from Dyshin and 3/3 from Chang.
Both controls missed all three with either heptane reference. These are
diagnostics on known outcomes (`fc-bd-001-895xk`).

## Five alcohols with isooctane

The new [Shayanfar et al. experiment](https://trc.nist.gov/ThermoML/10.1021/je7005049.html)
reports naphthalene molarity at 298.15 K and 101 kPa. We masked every ternary
response, retaining solvent mole fractions and six neat-solvent measurements.
The 10 endpoint repetitions agree with the binary records and are excluded.
Each alcohol contributes nine interior compositions. Only the named reference
enters the one-reference model. The two-endpoint comparison interpolates log molarity.
The fusion arm uses a measured fusion card and no solubility from this paper.

For conversion from mole fraction we estimate c = 1000 z / [(1−z)V + zVₛ]
in mol/L. V is the solvent-ratio average of pure molar volumes in cm³/mol
from [isooctane and the first three alcohols](https://trc.nist.gov/ThermoML/10.1021/je2011314.html)
and [2-propanol and 1-butanol](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2013.06.021.html)
at 298.15 K and 101.325 kPa. We neglect this small pressure difference.
Vₛ is the mean of two apparent volumes from Dyshin Table 2. For one kg of solvent
subtract the neat volume from the saturated solution volume and divide by the
dissolved moles. Volume additivity and transfer of these volumes are assumptions.

We recorded the homogeneous forecasts first. Seven Dortmund refusals already
failed the full-coverage requirement. We then locked a separate calculation
allowing two liquids **before** examining mixed concentrations. See
`fc-bd-001-9nqpu` for the order and hashes. Removing all 55 ternary responses
from the projection input reproduced the same forecast inputs. Both predictions
reproduced from those inputs alone. This was local masking. There was no
independent custody or exclusion of parameter training overlap.

| Calculation | Returned | Within factor 1.20 | Inside expanded band | Mean absolute log error on returned rows |
|---|---:|---:|---:|---:|
| Primary, Dortmund with alcohol reference | 38/45 | 38/45 | 14/45 | 0.0601 |
| Homogeneous Original with alcohol reference | 34/45 | 17/45 | 5/45 | 0.2033 |
| Ideal with alcohol reference | 45/45 | 5/45 | 0/45 | 0.6274 |
| Two measured endpoints | 45/45 | 15/45 | 1/45 | 0.2227 |
| Split allowed, Dortmund with alcohol reference | 45/45 | 43/45 | 16/45 | 0.0703 |
| Split allowed, Original with alcohol reference | 45/45 | 22/45 | 5/45 | 0.2010 |
| Split allowed, Dortmund with fusion card | 45/45 | 45/45 | 4/45 | 0.0934 |
| Split allowed, Original with fusion card | 45/45 | 33/45 | 8/45 | 0.1247 |
| Ideal with fusion card | 45/45 | 0/45 | 0/45 | 1.2526 |

The primary failed despite its lower mean error on the 34 shared rows
(0.0581 versus 0.2033 and 0.5160). The second Dortmund calculation met all
numerical criteria, including at least 36 hits, mean error ≤ ln(1.20) and
lower error than both matched controls. Both misses were in methanol. Using
either apparent volume and varying final solution volume by ±2% gave 42–43
hits. The bands use ThermoML's compiler-assessed 95% expanded uncertainties.
They are pointwise intervals. A high score at factor 1.20 gives little
assurance at that precision.

### A failure hidden by the concentration score

**Post-reveal diagnostic.** Under the [phase rule](https://goldbook.iupac.org/terms/view/P04533)
at fixed T and P, a crystal and two liquids in a three-component mixture have
no remaining intensive freedom. For a single such equilibrium the liquids have
fixed compositions. As the feed changes, the bulk molarity is a volume-weighted
average of two constants. Its weights vary monotonically by the lever rule.
This argument permits different actual phase volumes and does not require the
additive-volume approximation above.

Both Dortmund calculations give the same two contacts across seven methanol
feeds within each calculation. Even choosing any value inside each expanded
band, the series must rise by at least 0.148 mol/L and drop by at least
0.025 mol/L. Sampling just one layer at a time would require **at least three**
distinct concentrations. Original also fails this check over eight methanol rows.
Thus the seven-row split cannot explain the shape under these assumptions,
even for the fusion arm with 45/45 broad hits. We cannot infer actual phase
identity from a concentration table. Test the methanol series with phase counts,
separate layer assays, total inventories, densities and crystal identification.
Unreported composition errors, changing conditions or selective mixed sampling
would also affect this comparison.

### Is the error present before adding the crystal?

**Yes, in a solvent-only comparison.** Before looking up binary cloud points we
locked the methanol–isooctane contacts at 298.15 K (`fc-bd-001-sdgoz`, 99
interior feeds per model). The comparison required errors ≤ 0.05 in isooctane
mole fraction at both ends. Ideal predicts no separation. Both group models
predict too wide a gap against [Francis, printed page 200](https://iupac.github.io/SolubilityDataSeries/volumes/SDS-56.pdf#page=224).
[Kiser et al., page 202](https://iupac.github.io/SolubilityDataSeries/volumes/SDS-56.pdf#page=226)
independently report the methanol-rich side. Francis tabulates methanol,
Kiser isooctane. The replay checks both conversions against mass percentages.

| Model | Predicted low and high isooctane fractions | Low error vs Francis | High error vs Francis | Low error vs Kiser |
|---|---|---:|---:|---:|
| Original | 0.0524, 0.8925 | −0.0709 | +0.1295 | −0.0730 |
| Dortmund | 0.0656, 0.9181 | −0.0577 | +0.1551 | −0.0598 |

Errors are prediction minus observation. Moving the bath to either end of
the reported ±0.2 K range changes either predicted contact by less than 0.0006.
Kiser gives 2% relative solubility error. Francis lacks a full composition error
budget. The [SDS evaluation](https://iupac.github.io/SolubilityDataSeries/volumes/SDS-56.pdf#page=219)
treats the hydrocarbon-rich branch as tentative. These are cloud points.
Matched pressure, residual water, equilibrium phase compositions and exclusion
from model training remain unconfirmed. This limits the interpretation to a
diagnostic against independent publications.

**After reveal** we tested a necessary condition for a single homogeneous
liquid in the Shayanfar mixtures. Hold the dissolved solute fraction fixed
and exchange equal moles of the two solvents. The second derivative of
G/(RT) per mole along (0, 1, −1) must be nonnegative. A small exchange in
opposite directions between two portions would otherwise lower total G while
conserving every component. No pure crystal term enters that derivative.

At each nominal solvent ratio we inverted the concentration band including
±2% volume variation and both apparent solute volumes. We bounded the curvature
from above over 64 subintervals covering the resulting solute range. For
Dortmund the upper estimates are negative throughout rows 6–8 of the nine
interior methanol feeds in increasing isooctane order. For Original this holds
for rows 5–9. Changing fusion heat or melting temperature alone cannot make
those measured states stable homogeneous liquids in these models under the
tested assumptions. Other rows may still be unstable. This test does not
identify which liquid interaction or experimental assumption failed.

## Predicting both liquid layers

Can the liquid model predict partitioning before we introduce a crystal?
[Dechambre et al.](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2013.10.048.html)
assayed both layers by gas chromatography at 101.3 kPa. We kept one measured
coordinate, the alkane mole fraction in liquid 2, assumed to be the alkane-poor
layer. We withheld the aromatic mole fractions in both layers and the alkane
fraction in liquid 1. Methanol makes up the balance. This is a conditional
forecast with local masking. Prior training exposure and independent custody
are unknown.

The primary model used the [liquid–liquid UNIFAC interactions](https://doi.org/10.1021/i200013a024)
(LLE). An initial attempt incorrectly treated group 6 as methanol. In the
[LLE table](https://thermo.readthedocs.io/_modules/thermo/unifac.html)
that group denotes 1-propanol. We rejected that attempt before reading the
outcomes and used [CH₃ and OH for methanol](https://vtechworks.lib.vt.edu/server/api/core/bitstreams/d217f981-22e3-49fd-9a33-6d4b76f640ea/content#page=183).
Original and Dortmund retain their own methanol subgroup. Cyclohexane uses
six CH₂ groups except in Dortmund, which has a cyclic subgroup.

At fixed temperature and pressure we solve for equal log activities of
all three species and check the shared tangent plane over the composition
triangle. Close to merging layers, bounding each term of the curvature
separately lost too much precision. Interpolating the excess Hessian and
bounding its second-order remainder recovered three additional supported
solutions before reveal. The search can still miss roots. A refusal leaves
the physical question open.

We locked both forecasts in `fc-bd-001-p3jkm` before opening the reported
properties. A hit required all three withheld fractions within 0.05 absolute,
with refusals counting as misses. LLE needed full coverage, 11/13 hits on
isooctane and 6/7 on the separate cyclohexane test, and lower mean absolute
error than both alternatives on common rows.

| Model | Isooctane + o-xylene, returned / 13 | Hits / 13 | Cyclohexane + toluene, returned / 7 | Hits / 7 | Binary fractions within 0.05 / 4 |
|---|---:|---:|---:|---:|---:|
| Original | 0 | 0 | 0 | 0 | 1 |
| Dortmund | 12 | 0 | 2 | 0 | 2 |
| LLE | 2 | 0 | 4 | 0 | 3 |

There were no common rows for the error comparison. The isooctane sets
contain eight rows at 298.15 K and five at 283.15 K. Each begins with a
zero-aromatic row repeating the binary data. Both remain in the denominator.
Restricting to the 11 interior rows leaves zero hits. The seven cyclohexane
rows at 298.15 K are all interior. Only the aromatic measurements have
numerical expanded uncertainties. Of 22 such measurements in the primary
test, Dortmund returned 20 and LLE two. Neither got any inside the bands.

### Is the input coordinate responsible?

**Post-reveal diagnostics.** To test conditioning, combine equal moles of
the two measured layers and minimize the total liquid Gibbs energy at
that feed. This uses the answers. Phase amounts are synthetic. Out of 20
cases, Original and LLE each predicted two liquids 20 times, Dortmund 18.
Only LLE matched all six phase mole fractions within 0.05 in any case.
It did so for one binary endpoint and two of the 18 ternary cases. With
zero solver refusals, changing the input greatly improved coverage, while
the composition errors persisted.

We also tested the equilibrium conditions directly, without solving for
the layers. A correction to the total Gibbs energy depending only on the
two solvent amounts has zero derivative with respect to aromatic amount.
It leaves the aromatic chemical potential unchanged at fixed composition.
For each model, on all 18 interior rows, varying just the alkane-poor
layer's aromatic fraction within its band could equalize that potential.
This single comparison cannot rule out a solvent contribution.

Requiring **simultaneous** equality changes the result. We varied both
aromatic fractions independently inside their expanded bands, held both
alkane fractions fixed and adjusted methanol by balance. Gibbs–Duhem and
the excess Gibbs Hessian bound each log activity coefficient's variation.
We subdivided the two-dimensional range until at least one species had
disjoint log activities in each remaining box. All three models excluded
all 18 measured pairs under these assumptions. The calculation uses
floating-point bounds with a separation margin of 10⁻⁹ in log activity.
It cannot account for unreported alkane errors or establish a joint
confidence level. A surviving box would leave equilibrium unresolved.

Transferring the LLE table to the exposed Shayanfar methanol series gives
8/9 within a factor of 1.20 and 7/9 within the bands when allowing splits
and using measured saturation in methanol. With the fusion card alone it
gives 0/9 on both criteria. The reference calculation predicts one pair of
liquids over seven feeds whose reported bands require a nonmonotone response.
The homogeneous calculation has negative solvent-exchange curvature over
the full tested range for rows 5–8. Identifying the sampled layer, measuring
both phase inventories and confirming the crystal still matter. These
chromatography data contain no naphthalene.

### Varying both measured fractions in each layer

**Post-reveal sensitivity.** The missing alkane widths above concern the
ThermoML records. [Dechambre et al., Tables 1, 3 and 4](https://www.academia.edu/109106505/Towards_automated_characterisation_of_liquid_liquid_equilibria)
give average relative uncertainties for **both** reported components in
**both** phases. We used each printed fraction times its table's relative
scale as a half-width, then repeated at twice that width. These are two
sensitivity scenarios. They give no joint confidence level. Temperature
and pressure stay at their nominal values. Methanol follows by closure.

All three models still excluded simultaneous equilibrium on each of the
18 interior pairs at both scales. For an individual species, the following
counts require its two log activity ranges to be disjoint even at twice
the published relative scale. Ranges are numerical outer estimates.

| Model | Alkane / 18 | Methanol / 18 | Aromatic / 18 | Largest lower bound on aromatic gap (J/mol) |
|---|---:|---:|---:|---:|
| Original | 18 | 18 | 5 | 583 |
| Dortmund | 15 | 18 | 4 | 522 |
| LLE | 14 | 11 | 4 | 513 |

In Table 4 rows 5, 6 and 8, **all three species** have separated
potentials in all three models. Adding a term F(n₁,n₂) to total Gibbs
energy has zero partial derivative with respect to n₃ at fixed n₁,n₂.
Such a change alone cannot repair these rows under the stated assumptions.
An interaction depending on composition through the total mole count can
affect all three potentials. The test does not demand a three-body force.
The distinction matters when choosing a new liquid model.

The calculator bounds variations in the chemical potentials using
Gibbs–Duhem and the Hessian of the mixing free energy. It checks common
tangent heights as well as individual potentials. Subdivision only
excludes a pair if every subregion separates. A finite search may leave
possible pairs unresolved. Interval overlap alone establishes no match.

## Predicting cloud temperatures

[Trejo et al.](https://trc.nist.gov/ThermoML/10.1021/je0505321.html)
report visual liquid–liquid transition temperatures for methanol with
cyclohexane and the five hexane isomers. We supplied only identities,
methanol mole fractions, 100 kPa and the existing parameter tables.
The equilibrium calculation omits optical detection and cooling kinetics.
We searched 180–420 K. The input and forecast digests are in
[`solvent_cloud.py`](solvent_cloud.py) and `fc-bd-001-wnf64`.
This was local masking with no independent custody or training exclusion.

For a feed x and candidate liquid y, use dimensionless molar mixing
energy g = Gₘᵢₓ/(RT). A homogeneous liquid loses stability against a
split when its tangent rises above the energy at some other composition.
We search the minimum of

```text
[g(y) − g(x) − g′(x)(y − x)] / (y − x)².
```

Dividing removes the ever-present zero at the feed. Its limit there is
g″(x)/2. Enforcing g″(x) = 0 alone would miss separation into distinct
compositions. We check a negative distance just below the calculated
temperature and support over the full binary just above. Before reveal,
five Dortmund cases exhausted the normalized subdivision search. The
existing bulk tangent test resolved all five without changing any returned
temperature. The first and second forecasts remain recorded in the Bead.

**The primary LLE forecast failed.** It needed complete coverage, at least
57 of 71 temperatures within 5 K and lower mean absolute error than each
control on common rows. Refusals miss. Errors in the table are in kelvin.

| Model | Returned | Within 5 K / 71 | Within archive band / 71 | Returned MAE | MAE on 38 common rows |
|---|---:|---:|---:|---:|---:|
| Original | 38 | 0 | 0 | 85.56 | 85.56 |
| Dortmund | 71 | 0 | 0 | 23.02 | 20.22 |
| LLE | 71 | 6 | 2 | 35.66 | 23.32 |

All 33 Original refusals still favored separation at the upper search
limit. Dortmund overestimated the acyclic series on average and
underestimated the cyclic one. A shared temperature shift cannot resolve
both directions of error.

### How much molecular detail matters?

**Post-reveal diagnostic.** With one miscibility gap at each temperature
and a single onset on cooling, the set of compositions above any chosen
cloud-temperature threshold must be an interval. The cloud curve can rise
and then fall, with no interior valley. We used this restriction to test
shared curves without interpolating the measured temperatures.

* A formula-only curve shared across all five acyclic isomers could hit
  at most 43/60 within 5 K, or 29/60 inside the reported bands. Covering
  all 60 would require a uniform tolerance of at least 11.52 K.
* The two methylpentanes have identical subgroup counts in each model.
  Their grids have no matched composition. One shared curve can pass
  through all 22 reported bands, with minimum uniform tolerance 1.45 K.
  These data alone do not establish a need for a methyl-position term.
* Each of the six systems individually admits a curve inside all its
  reported bands when treating the supplied compositions as exact.

The least unimodal majorant of the lower endpoints is the smaller of the
running maxima from each side. A uniform expansion of both ends closes
twice that expansion in a gap. For maximum hit counts, the dynamic
program tracks rising and falling sequences over interval endpoints.
Rounding a proposed height down to an endpoint preserves order and all
existing hits. Repeated compositions must share one height.

## Are molecular charge surfaces enough?

**No.** The surface model distinguishes molecules with the same group
counts. It still misses liquid separation badly. Even supplying measured
mixing heats leaves an entropy problem in all four alcohol systems if
the reported liquids are stable and homogeneous.

### What we predicted

We used the [LVPP 20.06 GAMESS HF/TZVP cavities](https://github.com/lvpp/sigma/releases/tag/20.06)
and [GMHB1808 parameters](https://github.com/lvpp/sigma/tree/a4b6616dd508330df8b5852ba4f5fda95cac8ef4/pars/GMHB1808).
The quantum calculations provide the shape and surface screening charges
of each molecule. The interaction parameters were fitted to infinite
dilution activities. Some molecules occur in that fit. We did no fitting
to these experiments. This is a semiempirical model with one geometry per
molecule. See the [database paper](https://doi.org/10.1002/aic.16194)
and [contact equations](https://dwsim.org/help/main/72-model-and-data.html).

For example, at 300 K, 100 kPa and methanol mole fraction 0.4, the
homogeneous model estimates 1625 J/mol mixing heat with 2-methylpentane
and 1660 J/mol with 3-methylpentane. The charge inputs distinguish
the two structures. The difference has no measurement support here,
and the assumed uniform liquid may itself be unstable.

We recorded the conditions and tests in `fc-bd-001-aqody` before scoring.
Removing every response left the projected inputs unchanged. Prediction
ran from those inputs alone. The output and input digests in
[solvent_contact.py](solvent_contact.py) were locked before reveal.
There was no independent custodian or training-set exclusion.

* [Fang et al.](https://trc.nist.gov/ThermoML/10.1016/j.jct.2014.05.020.html)
  supplied the primary liquid mixing heats. We took all 15 binary points
  at 298.2 K and 100 kPa in set 2. The model omits pressure dependence.
* [Lien et al.](https://trc.nist.gov/ThermoML/10.1021/je020149l.html)
  supplied the four secondary alcohol–hydrocarbon series at 323.15 K
  and 101 kPa. The abstract exposed the sign and range of maxima before
  prediction. The 82 individual heats remained masked. The two acetone
  systems require a different hydrogen bond acceptor type.
* [Hammami et al.](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.10.013.html)
  supplied 41 visual transitions for methanol and cyclohexane at 101.32 kPa
  in set 5. Trejo had already exposed this chemical pair. We searched
  180–420 K for a single equilibrium cooling onset.

The heat test required complete coverage, 80% within 200 J/mol and lower
mean absolute error than ideal mixing, Original and Dortmund. We compared
integral heats on the homogeneous branch. Errors are in J/mol.

| Mixture | Surface hits | Surface MAE | Dortmund MAE |
|---|---:|---:|---:|
| Benzene + cyclohexane | 15/15 | 59.18 | 12.11 |
| Ethanol + octane | 6/20 | 296.17 | 124.21 |
| Ethanol + cyclohexane | 6/20 | 323.11 | 144.82 |
| 1-Propanol + octane | 12/20 | 185.13 | 268.68 |
| 1-Propanol + heptane | 6/22 | 247.79 | 91.05 |
| Four alcohol series pooled | 30/82 | 262.68 | 155.58 |

The surface model landed within the archive uncertainty on 0/15 primary
and 1/82 secondary rows. The corresponding ideal MAEs were 627.93 and
956.13 J/mol. Original gave 426.96 and 404.53 J/mol. No series met all criteria.

The cloud test required all 41 estimates, 33 within 5 K and lower MAE
than both controls on shared forecasts. The surface model returned 28,
all too warm, with **0/41** hits. Thirteen searches failed to isolate one
transition. MAE on the 28 common rows was 86.44 K for the surface model,
14.75 K for Dortmund and 31.04 K for LLE. None hit any archive band.

On the **previously exposed** Trejo series the surface model returned
51/71, with 0/71 hits and MAE 103.62 K. On Dechambre's 18 interior layer
pairs we compared the absolute difference in chemical potentials at the
printed compositions. Averaging over all three species and rows within
each ThermoML set gave 582, 609 and 696 J/mol for sets 1, 2 and 3.
Dortmund gave 59, 145 and 104 J/mol. The original results above stand.

### Can a heat correction alone repair the split?

**Post-reveal diagnostic.** A candidate split conserves the measured feed
by the lever rule. If its Gibbs energy is lower than that of the uniform
liquid, the latter cannot be the equilibrium of this model. A search on
a grid of 512 intervals found lower-energy splits at 50/82 alcohol feeds,
0/15 benzene feeds and all 41 reported cloud temperatures, even at the
upper ends of their temperature bands. In every such alternative,
enthalpy favored splitting and entropy opposed it. These are model
counterexamples. They do not identify the phases in the experiments.

We then held the model's **total mixing entropy** fixed and allowed each
heat to range anywhere inside its reported band. At fixed temperature the
intervals for G = H − TS must admit a convex curve if every feed is a
stable liquid. For three fractions a < x < b, write x = λa + (1 − λ)b.
The lower limit at x must lie below or on the chord joining the upper
limits at a and b. Checking all such chords suffices on this finite grid
because the lower convex hull of the upper limits then fits every band.

For a violation d in J/mol, allowing independent entropy changes of
±e at interior points closes at most
T e [1 + λ I(a > 0) + (1 − λ) I(b < 1)] of the gap. Pure references
stay fixed. The largest required e is the minimum uniform radius on the
grid. The implementation ignores gaps up to 10⁻⁷ J/mol for roundoff.

| Pair | Feeds violating a chord | With doubled heat widths | Minimum e at doubled widths (J/mol/K) |
|---|---:|---:|---:|
| Benzene + cyclohexane | 0/15 | 0/15 | 0 |
| Ethanol + octane | 5/20 | 4/20 | 1.077 |
| Ethanol + cyclohexane | 1/20 | 1/20 | 0.046 |
| 1-Propanol + octane | 7/20 | 5/20 | 1.079 |
| 1-Propanol + heptane | 5/22 | 5/22 | 0.539 |

Halving the charge grid step preserved all four incompatibilities. One
doubled-width count for 1-propanol + heptane fell from five to four.
The result assumes exact compositions, one bath and equilibrium liquid
measurements. These bands are sensitivity cases without joint coverage.
A positive radius gives a constraint on the entropy model under these
assumptions. It supplies neither an entropy correction nor a unique
microscopic mechanism.

**Controls added after the surface diagnostic.** With the same measured
heats, even at doubled widths, ideal mixing entropy and Original UNIFAC
entropy also fail on all four alcohol systems. Dortmund fails on three.
Ethanol + cyclohexane is the exception for Dortmund. No entropy choice
tested here excludes benzene + cyclohexane. The inconsistency extends
beyond the charge model. Independent activity measurements on the same
single-phase samples would test the entropy interpretation.

### How the surface calculation works

[solvent_surfaces.py](solvent_surfaces.py) converts segment coordinates
from bohr to Å, averages charge over neighboring patches and apportions
area linearly between bins spaced 0.001 e/Å² apart. It keeps hydroxyl
oxygen and its hydrogen separate from other sites.

For site fractions p and symmetric contact energies W, the pair
probabilities Cᵢⱼ = pᵢpⱼΓᵢΓⱼ exp(−Wᵢⱼ/RT) must have marginals p.
[thermal_surface.py](thermal_surface.py) solves this balance and compares
the segment log activities with their pure-liquid values. The volume
Flory–Huggins term accounts for size. Differentiating the normalization
at fixed composition gives a mean energy of Σ Cᵢⱼ Wᵢⱼ / 2 per segment.
The factor of two counts each contact once. The calculation subtracts
the same pure references for heat and for Gibbs energy. Cavity shape,
volume and contact energies stay fixed with temperature.

The binary cloud search compares tangent distances on grids of 128 and
256 intervals with extra probes near the feed. It refuses disagreement
of 0.05 K or more. Grid agreement cannot exclude a narrow gap between
samples, a second crossing between temperatures, an optical delay or
a competing crystal.


## Pressure and vapor composition

**Estimated. The surface forecast failed both tests.** At 323.15 K,
Dortmund UNIFAC predicted both pressure and vapor composition within
the chosen tolerances at 27 of 28 liquid compositions across two
studies. That result did not carry over to mixing entropy.

We chose ethanol and cyclohexane because we found a vapor experiment
at the same temperature as the earlier flow calorimetry. The first
test uses sets 14 and 15 of [Reddy, Benecke and Ramjugernath](https://trc.nist.gov/ThermoML/10.1016/j.jct.2012.11.005.html).
These are the cyclohexane and ethanol measurements in a paper titled
for ether mixtures. The second uses [Hwengwere, Table 6-3, p. 60](https://researchspace.ukzn.ac.za/server/api/core/bitstreams/c4fd1b0d-820c-4526-bd5f-f2183e4ce43f/content#page=87),
excluding both pure endpoints. In each study x and y are liquid and
vapor **cyclohexane** mole fractions. Forecasts use the homogeneous
liquid branch and an ideal vapor. We computed pure vapor pressures
from the NIST WebBook Antoine tables for
[cyclohexane](https://webbook.nist.gov/cgi/cbook.cgi?ID=C110827&Mask=4#Thermo-Phase)
(Gaw and Swinton) and [ethanol](https://webbook.nist.gov/cgi/cbook.cgi?ID=C64175&Mask=4#Thermo-Phase)
(Ambrose and Sprake). The inputs include measured properties and
empirical interaction parameters.

Each forecast used a projection without mixture responses. Bead
`fc-bd-001-q3pci` records the two SHA-256 pairs before each reveal.
Published data, previous mixture studies and the calorimetry were
accessible. We knew the first result before the second test. We
cannot exclude training overlap or shared apparatus and have no
independent custody of either holdout.

A hit requires relative pressure error ≤5% **and** absolute vapor
fraction error ≤0.03. The surface model needed 11/13 and then 13/15,
with complete coverage and both mean absolute errors smaller than
each group model's on that study. All arms returned every row.

| Model | Reddy hits | MAE (kPa) | MAE (y) | Hwengwere hits | MAE (kPa) | MAE (y) |
|---|---:|---:|---:|---:|---:|---:|
| Surface | 1/13 | 3.478 | 0.0462 | 3/15 | 2.806 | 0.0364 |
| Ideal | 0/13 | 18.978 | 0.1588 | 0/15 | 16.380 | 0.1892 |
| Original | 7/13 | 0.789 | 0.0208 | 10/15 | 1.232 | 0.0166 |
| Dortmund | 12/13 | 0.939 | 0.0126 | 15/15 | 0.940 | 0.0062 |

## Entropy from vapor and heat

**Post-reveal diagnostic.** Combine Reddy's paired observations with
the 20 heats from [Lien et al., set 9](https://trc.nist.gov/ThermoML/10.1021/je020149l.html).
Convert the calorimeter's ethanol fraction to 1 − x before matching.
The experiments share a nominal temperature but use different pressures,
compositions and materials. Even the cyclohexane purity information
differs between the two archives. The recorded liquid phase labels do
not show that every calorimeter outlet was a single equilibrated phase.

At the calorimeter pressure P₀, use pure liquids as references. For each
species, ln aᵢ = ln(yᵢ P / Pᵢˢᵃᵗ) + δᵢ. The supplied δᵢ must include

* ln(φᵢ in the mixed vapor / φᵢ in the saturated pure vapor),
* minus the integral of pure liquid molar volume from Pᵢˢᵃᵗ to P₀ divided by RT,
* plus the integral of partial liquid molar volume from P to P₀ divided by RT.

The last term follows the liquid at fixed composition. Zero corrections
assume ideal gas behavior and negligible pressure effects. Changing P₀
requires recalculating the corrections. These archives alone do not
resolve them. At nominal values and zero corrections some activities
exceed one. The calculator refuses that case because a stable solution
cannot improve its Gibbs energy by releasing a pure component.

The liquid fractions in the two studies need not coincide. At fixed T
and P₀ the equilibrium mixing Gibbs energy g in units of RT is convex.
Each vapor observation gives a support L(z) = z ln a₁ + (1−z) ln a₂.
It touches g at the observed liquid fraction and lies below g elsewhere.
For y in an interval, z ln y + (1−z) ln(1−y) reaches its minimum at
an endpoint and its maximum at the allowed y closest to z. This keeps
the two vapor fractions complementary.

For a contact somewhere in [l,h], both log activities are nonpositive.
The chord from pure 0 to the contact gives g(l) ≤ (l/h) max L(h).
The other pure endpoint gives g(h) ≤ ((1−h)/(1−l)) max L(l).
The lower convex hull of those caps bounds g from above. The largest
lower support bounds it from below. The code rejects reversed activity
ratios on separated feeds and support violations at hull vertices and
support kinks. These are necessary checks. They cannot prove a joint fit.
Finally Sₘᵢₓ = (Hₘᵢₓ − RTg)/T, with no fitted interpolation.

### Sensitivity to the measurement assumptions

Counts show how many of the 20 entropy intervals miss each modeled
range. Reported widths use the archive compilers' expanded uncertainty
estimates for heat, pressure and vapor composition. There is no
independent composition-error estimate in these records. The extra
widths are scenarios with no assigned coverage probability.

| Assumptions | Surface | Ideal | Original | Dortmund |
|---|---:|---:|---:|---:|
| Reported widths, exact x, chosen pure pressures, δ = 0 | 17 | 19 | 17 | 20 |
| Also allow ±0.005 in both liquid composition grids | 16 | 18 | 17 | 17 |
| Also span all in-range Antoine estimates | 16 | 18 | 17 | 17 |
| Also allow ±0.02 in each δ | 15 | 16 | 16 | 16 |
| Double reported widths, ±0.005 in x, all pure estimates, ±0.05 in δ | 10 | 13 | 4 | 0 |

In the last case all ten surface misses are high. Even allowing one
shared additive shift leaves a difference of at least 0.050 J/mol/K
between required corrections on the sampled grids. Dortmund's apparent
success depends on the widths. The experiments do not establish a
molecular cause. A useful next measurement would pair pressure, vapor
composition and mixing heat from the same characterized liquid at
323.15 K, with an independent check of vapor fugacity and phase identity.

**Heat alone.** With doubled heat widths and ±0.005 in liquid fraction,
the surface entropy still contradicts a convex Gibbs curve at four
feeds each for ethanol + octane, 1-propanol + octane and 1-propanol +
heptane. The earlier single conflict for ethanol + cyclohexane disappears.
Benzene + cyclohexane retains zero. For all four models on five panels,
zero composition width recovered all the original doubled-width counts.
Both diagnostics sample model values over composition intervals. Changing
16 subdivisions to 64 preserved all counts and the reported gaps at six
decimal places. These numerical checks do not enclose continuous extrema.


## Do the predicted layers explain the measurements?

**Post-reveal diagnostic.** A lower-energy split changes both the
calorimetric and vapor predictions. We refined the hull contacts until
both component chemical potentials agreed, checked the supporting line
on two grids and combined the layer heats by their mole shares. We used
the common activities to predict a bubble pressure and vapor composition.
This calculation treats each x as an overall liquid inventory. If a
paper sampled one layer, that coordinate alone cannot specify the feed.

For Reddy the joint hits rise from 1 to 5 out of 13. For Hwengwere they
rise from 3 to 6 out of 15. All 28 return results. These scores still
miss the original criteria. There is also a test independent of the
predicted vapor values. With both layers present at one temperature,
the equilibrium vapor has a single pressure and composition. Eight
Reddy feed boxes lie inside the proposed split even allowing ±0.005 in
x. At doubled reported widths their pressure intervals overlap, but the
vapor fraction intervals miss a common value by 0.051. We did not
assign the same uncertainties to the thesis.

The heat comparison uses all 97 feeds with no refusals. Hits are within
200 J/mol. Over the 82 alcohol feeds the mean absolute error falls from
262.68 to 221.72 J/mol. Benzene + cyclohexane stays at 15/15 and has no
predicted split.

| Alcohol pair | Uniform hits | With phase selection | MAE (J/mol) | Inside proposed split | Extra heat half-width (J/mol) |
|---|---:|---:|---:|---:|---:|
| Ethanol + octane | 6/20 | 4/20 | 405.49 | 16 | 156.36 |
| Ethanol + cyclohexane | 6/20 | 17/20 | 107.19 | 13 | 88.56 |
| 1-Propanol + octane | 12/20 | 8/20 | 243.07 | 11 | 41.82 |
| 1-Propanol + heptane | 6/22 | 13/22 | 139.36 | 10 | 18.05 |

**All four proposed splits conflict with the heat data under these
assumptions.** At fixed temperature and pressure only the mole shares
change along a tie line. The two layer heats are fixed, so their average
must be affine in overall x. We allowed any two endpoint heats. The
last column gives the minimum additional symmetric widening needed for
any line to pass through all retained heat boxes, after doubling each
reported heat width and allowing ±0.005 mole fraction. Only boxes fully
inside the predicted split count. These checks leave narrower gaps,
different endpoints, impurities, incomplete equilibration and systematic
measurement error open. They give no evidence of an actual split.

For a nonnegative slope m, one box [l,h] × [L,U] allows intercepts
between L − mh and U − ml. The gap between the largest lower bound
and the smallest upper bound is piecewise linear in m. Minimize it at
zero and the breakpoints of the two envelopes. A common open interval
in x also allows arbitrarily steep lines. Reflect x to test negative
slopes. Each unit of extra heat width closes two units of positive gap.

## Why does the model predict a split?

At equal mole fractions the largest contribution favoring separation is the
drop in electrostatic mismatch energy. The cost of losing configurational
entropy nearly cancels this and the other contributions. At 323.15 K and
101 kPa the net benefit for 1-propanol with heptane is only 8.1 J/mol.
The sign survives halving the surface charge bin spacing to 0.0005 e/Å²
for all four pairs. These are differences **within the model**.

| Split minus uniform at x = 0.5 (J/mol) | Electrostatic | H bonds | Contact ordering | Configuration | Total ΔG |
|---|---:|---:|---:|---:|---:|
| Ethanol + octane | −791.9 | −232.0 | −251.1 | 1171.0 | −104.0 |
| Ethanol + cyclohexane | −405.6 | −112.0 | −140.9 | 627.0 | −31.5 |
| 1-Propanol + octane | −351.5 | −108.3 | −89.5 | 530.7 | −18.7 |
| 1-Propanol + heptane | −226.1 | −69.8 | −60.3 | 348.1 | −8.1 |

For segment fractions p and contact probabilities C the ordering term
is RT times the number of contacts per molecule times
Σ Cᵢⱼ ln[Cᵢⱼ/(pᵢpⱼ)], relative to the pure liquids. The volume term is
RT Σ xᵢ ln(xᵢVᵢ/V̄). We checked the sum against the selected activities.
Changing an interaction would change the contact distribution too.
The table cannot identify a faulty parameter.

We checked the contact calculation against the [LVPP PySAC reference](https://github.com/lvpp/pysac/blob/092cb5dbd0e2a1485bd254d7264583b7b95d0c3e/pysac.py)
at x = 0.2, 0.5 and 0.8 on these four pairs and benzene + cyclohexane
at 298.2 K. We supplied the same binned areas, implemented the published
interaction in PySAC's energy callback and added the volume contribution
to the molecular log coefficients. We matched W/(RT) by multiplying
kcal energies by 4184 times PySAC's gas constant divided by our R in joules.
Across 15 uniform states the largest absolute log coefficient difference
was below 5 × 10⁻¹³ and the largest mixing heat difference below
2 × 10⁻⁹ J/mol. With the two default gas constants the heat discrepancy
reached 0.834 J/mol. This checks the solver given the same surfaces.
It cannot verify the underlying quantum calculation, averaging convention,
real phase identity or the physical completeness of the interaction.

## Can we predict the change in heat capacity on mixing?

**The locally masked test failed.** The primary forecast beat zero excess
on both error measures and returned all 26 values. It reached **18/26**
within 3 J/mol/K. The predeclared minimum was 21. Seven of the eight
misses involve ethanol with 1-hexene, where all eight errors were negative.

We used [Vega-Maza et al.](https://doi.org/10.1016/j.jct.2012.07.018),
ThermoML sets 8, 10 and 12 at 313.15 K. We selected all interior feeds
at 100 kPa before reading any capacities. Higher pressures were excluded
because this contact model has no pressure response. We checked the first
component against the composition variable and the InChIKey. Both
hydrocarbons are C₆H₁₂. The supplied 1-hexene geometry has an open chain
with a short terminal C–C distance. Cyclohexane has a ring.

Bead `fc-bd-001-uqma4` records the selection, criteria and pre-reveal hashes.
The projection was identical with every property value removed. The
forecast ran from that projection alone. The scorer then subtracted
x Cp₁ + (1−x) Cp₂ using the two pure endpoints of each experimental panel.
No calorimeter reading entered the prediction. The contact parameters
remain empirical. There was no independent custody or training exclusion.

| First component + second | Equilibrium hits | Equilibrium MAE | Uniform MAE | Zero MAE |
|---|---:|---:|---:|---:|
| 1-Hexene + ethanol | 1/8 | 8.356 | 8.356 | 12.654 |
| Cyclohexane + ethanol | 8/9 | 1.887 | 5.527 | 10.250 |
| Cyclohexane + 1-hexene | 9/9 | 0.849 | 0.849 | 1.044 |
| All feeds | 18/26 | 3.518 | 4.778 | 7.803 |
| Equal weight per pair | | 3.697 | 4.911 | 7.983 |

All errors are in J/mol/K. With the compiler's expanded half-widths
added using the endpoint weights, 17/26 primary forecasts lie in band.
These bands share pure references. They have no joint confidence interpretation.

### What the temperature derivative measures

At fixed profiles and composition, differentiate the normalized contact
probabilities with respect to β = 1/(RT). For pair energy W and
conditional partner probabilities q, solve (I + q)u = (Σⱼ qᵢⱼ Wᵢⱼ)ᵢ.
Because both contact marginals are fixed, the heat capacity per mole of
contacts is Σ Cᵢⱼ(Wᵢⱼ − uᵢ − uⱼ)² / (RT²). Multiply by the number of
contacts per molecule and subtract the pure references. Excess Cp may
have either sign.

Inside a persistent two-liquid interval, let s be the slope of the
enthalpy chord between the two phases. Differentiating the common
tangent to G/T gives dxᵢ/dT = (H′ᵢ − s)/(T G″ᵢ), with primes denoting
composition derivatives. Differentiating the lever rule at fixed feed
adds (H′ᵢ − s)²/(T G″ᵢ) to each phase's fixed-composition Cp before
mole weighting. Central differences of re-equilibrated enthalpies
at T ± 0.002 K agreed within 10⁻⁸ J/mol/K on all 26 feeds.

### Can different pure measurements explain the misses?

**Post-reveal diagnostic.** For any pair of pure values, absolute Cp
minus predicted excess Cp must lie on a straight line in x. Test that
line against the reported absolute intervals at printed compositions.
The largest gap between a reading and a chord through two other bands
determines the extra half-width. Widening every retained interval by
one unit closes two units of gap. We checked the widths and the
determining subsets independently by linear programming.

| Pair | Extra width with pure bands | With unrestricted pure values | Decisive x without pure bands |
|---|---:|---:|---|
| 1-Hexene + ethanol | 4.028 | 0.406 | 0.0999, 0.4998, 0.9003 |
| Cyclohexane + ethanol | 2.290 | 2.235 | 0.1999, 0.2999, 0.8000 |
| Cyclohexane + 1-hexene | 0 | 0 | Unresolved |

Neither ethanol curve fits by changing only the pure values. Halving
the charge spacing preserved every hit count and both conflicts.
At equal moles of cyclohexane and ethanol, 9.89 of the predicted
13.15 J/mol/K comes from movement of the modeled liquid endpoints.
The model puts a boundary at cyclohexane fraction 0.2393, between the
first two decisive feeds. Within its proposed interval, the seven
absolute capacity bands admit a common line, as a persisting split
requires. This alone cannot establish a split or its location.
The most discriminating repeat would pair calorimetry with direct
phase counts and layer composition measurements around that boundary.

## Does vapor support the split at 313.15 K?

**Estimated. The forecast failed.** The surface model puts two liquids
between cyclohexane mole fractions 0.23931 and 0.94084. At the same
temperature as the heat capacity study, seven liquid observations fall
inside this gap. Their vapor compositions vary far more than the model
allows. The other nine observations also challenge the model. On the
single-liquid side it overpredicts the vapor fraction by 0.03891 to 0.06805
on every row.

We used all 16 interior rows of [Avoseh (2015), Table 5-14, p. 75](https://researchspace.ukzn.ac.za/server/api/core/bitstreams/63ba1e3b-98ad-4d0d-bb0c-a0207aad3049/content#page=104).
The still used manual temperature control and sampled both liquid and vapor
([§4.4.2](https://researchspace.ukzn.ac.za/server/api/core/bitstreams/63ba1e3b-98ad-4d0d-bb0c-a0207aad3049/content#page=86)). We inspected the liquid
coordinates and uncertainties before scoring. Bead `fc-bd-001-mwlz8`
records the criteria and the input and forecast hashes before reveal.
We checked the extraction against the rendered page afterwards. The earlier
studies on this pair were visible. Masking was local and training overlap
is unknown. No thesis endpoints entered the predictions.

All arms used the [same WebBook sources](#pressure-and-vapor-composition)
evaluated at 313.15 K, ideal vapor and pressure-independent liquid
activities. For phase selection we interpreted x as overall liquid
composition. A hit requires pressure within 5% of the observation and
absolute vapor fraction error ≤0.03. The surface model needed 13 hits,
complete coverage and both mean errors strictly below both group models.
All arms returned 16 predictions. The last column is an exposed diagnostic.

| Liquid model | Joint hits | MAE (kPa) | MAE (y) | Most hits possible with arbitrary pure pressures |
|---|---:|---:|---:|---:|
| Equilibrated surface | 5 | 1.630 | 0.0406 | 10 |
| Homogeneous surface | 0 | 2.049 | 0.0466 | 11 |
| Ideal | 0 | 12.769 | 0.2119 | 5 |
| Original UNIFAC | 9 | 1.597 | 0.0108 | 14 |
| Dortmund UNIFAC | 10 | 1.319 | 0.0145 | 14 |

The reported pure ethanol pressure exceeds the selected reference by
0.971 kPa. Cyclohexane differs by −0.030 kPa. The discrepancy deserves
a calibration check. Even granting **any two positive pure pressures**
cannot rescue the surface score at the printed x values. For predicted
partial pressures A and B, allow multipliers u and v shared by the whole
panel. Write h = u/v and s = 1/v. Then y = Ah/(Ah+B) restricts h to
an interval. Each acceptable pressure band [L,U] requires
(Ah+B)/U ≤ s ≤ (Ah+B)/L. Count overlaps along every lower edge, since
any feasible s can decrease to one of them. The calculation uses rational
arithmetic on the recorded decimal predictions. It leaves activities,
phase choices and the original scores unchanged.

### How wide could a split be?

For a binary mixture with two liquids and vapor, the [phase rule](https://goldbook.iupac.org/terms/view/P04533)
leaves one degree of freedom. Fix T on one equilibrium branch and all
bulk feeds strictly inside the tie require the same pressure and vapor
composition. A sample of one equilibrium liquid cannot be strictly inside
the tie. Both interpretations assume a simple bubble curve with no extra
gas, competing branch or reaction. Neither requires an ideal gas.

We give every reading its own interval. A candidate open tie (a,b)
forces a row inside only when its entire x interval lies strictly inside.
For bulk feeds, any two disjoint pressure or vapor fraction intervals
exclude ties that force both rows inside. Pairwise overlap suffices for a
common point in each dimension. For layer samples one interior row suffices
to exclude a tie. The widest surviving interval can start at zero or a
lower x limit, since the constraints stay fixed between those limits.

The widths below apply to **any** such tie containing x = 0.5. The next
columns test the specific modeled tie. In Avoseh we scale the reported
standard uncertainties of 0.002 in x and y and 20 Pa in pressure. For
[Reddy](#pressure-and-vapor-composition) we keep ±0.005 in x and double
the reported expanded widths in P and y. These are sensitivity tests.

| Isotherm | Max width, layer | Max width, bulk | Interior rows | Fewest rows incompatible with a common P,y | Extra half-widths needed on all rows (Pa, y) |
|---|---:|---:|---:|---:|---|
| 313.15 K, 1× | 0.307 | 0.374 | 7 | 6 | 390, 0.034 |
| 313.15 K, 2× | 0.311 | 0.461 | 7 | 5 | 370, 0.032 |
| 313.15 K, 5× | 0.323 | 0.473 | 7 | 5 | 310, 0.026 |
| 323.15 K, 2× | 0.106 | 0.403 | 8 | 4 | 0, 0.0255 |

### Could temperature drift explain it?

At five times the reported standard uncertainties, the seven bulk feeds
still require a vapor fraction range of at least 0.052. Across the seven
locked model temperatures within ±0.30 K the range is 0.00161. Sampling
alone could miss a sharp change. The next test covers the whole interval
**if one smooth tie persists and spans those feeds throughout**.

Let a and b be the liquid endpoints. The common tangent slope of
G_mix/(RT) is ln(activity₁/activity₂). When we differentiate this slope
with respect to 1/T, the endpoint motion terms cancel by tangency.
By [Gibbs–Helmholtz](https://duncan.cbe.cornell.edu/cheme2200/THERMOLECTURES/ChemE_2200_lecture_T10.pdf#page=5)
the result is S/R, where S = [Hᴱ(b) − Hᴱ(a)]/(b−a). This assumes negligible
liquid pressure effects. From the minimum span of ln(y/(1−y)) subtract
the sum of the log ranges of the two pure pressures and any allowed
span of a correction to the log vapor ratio. Multiply the positive
remainder by R divided by the inverse-temperature span to bound the
peak |S| from below. Constant offsets cancel.

The surface model also puts an upper bound on |S| without solving for
contacts. Each contact energy lies between the averages of the two
sites' floors and ceilings by 2uv ≤ u²+v². The ceilings are the diagonal
misfit energies. The floors use the negative hydrogen bond coefficient
times the squared donor or acceptor strength. Fixed contact marginals
make both molar bounds affine in composition. Subtract the lower line,
which cancels from excess heat. If the pure spans are K₁ and K₂, the
remaining energy at x lies in [0, xK₁+(1−x)K₂]. Including the pure
subtractions gives |Hᴱ(b)−Hᴱ(a)| ≤ bK₁+(1−a)K₂, hence
|S| ≤ max(K₁,K₂)/(b−a) + min(K₁,K₂).

At 5×, covering the seven feeds requires width ≥0.607. The contact
bound then allows **at most 92.14 kJ/mol** per unit mole fraction.
Under the ideal vapor assumption, the measurements require **at least 223.95**. Allowing 0.05 total
variation in the log correction still requires 156.01. At 0.10 this
particular exclusion disappears. The correction and the persistence
of the gap need independent checks.

The vapor experiment runs at bubble pressures, while the heat capacity
experiment runs at 100 kPa. A narrower split, a loss of coexistence, a
different pressure response or a sampling problem remain possible.
Prioritize phase counts and paired liquid and vapor assays across the
boundary, with pure controls, actual temperatures and water analysis.
Check the single-liquid region too. A common pure reference change and
phase selection alone both miss the target.

## Can density predict the pressure response?

**Most of the useful signal came from pure liquid calorimetry.**
The first calculation overpredicted all 72 mixture heat capacities.
After seeing those results, we tested a different question on another
mixture. Given measured changes for the two pure liquids, can volume
data predict the remaining change on mixing? The second calculation
met its target on 1-hexene with ethanol. Its advantage over using the
pure changes alone did not carry over to both earlier mixtures.

We reused [Vega-Maza et al.](https://www.sciencedirect.com/science/article/pii/S0021961412002960).
The authors describe a flow calorimeter and a densimeter. The
[ThermoML record](https://trc.nist.gov/ThermoML/10.1016/j.jct.2012.07.018.html)
labels the density entries **by calculation**. We use the tabulated values
as inputs. Their reduction, correlations and independence from calorimetry
remain unverified. The earlier 100 kPa experiment was visible. These
were local column holdouts in one archive, with no independent custody.

### Two locked tests at 313.15 K

For a smooth liquid at fixed composition, molar Gibbs energy satisfies
Gₚ = V. Differentiating H = G − TGₜ and Cp = −TGₜₜ gives
Hₚ = V − TVₜ and Cpₚ = −TVₜₜ. With M in g/mol and density in kg/m³,
V = 1000 M/ρ in cm³/mol. One MPa times one cm³/mol gives one J/mol.
We used 46.069 g/mol for ethanol and 84.162 for either hydrocarbon.
We interpolated **molar volumes** linearly between composition nodes,
differenced at 293.15, 313.15 and 333.15 K and integrated pressure by
trapezoids. Each comparison starts from a measured mixture Cp.

* **First test.** Bead `fc-bd-001-wdq3e` recorded the hashes before
  reveal. We removed 177 response fields to check the projection.
  Sets 10 and 12 each supplied nine interior feeds at 100 kPa. We used
  density at 0.1, 1, 2, 5, 10, 15 and 20 MPa to predict Cp at the last
  four pressures. We needed 58 hits and lower mean absolute error than
  both controls overall and for each pair.
* **Second test.** After seeing sets 10 and 12 and the pure Cp series,
  we locked set 8 predictions in `fc-bd-001-rhd0t`. We left out the
  ambiguous zero-pressure entries in set 7, started at 5 MPa and predicted
  10, 15 and 20 MPa for all nine interior feeds. Removing 417 response
  fields preserved the inputs. The primary estimate adds the mole-weighted
  pure Cp changes from sets 2 and 4 and integrates only the **excess**
  volume V − xV₁ − (1−x)V₂. It needed 22 hits and lower mean absolute
  error than all three controls. Both tests required complete coverage.

A hit means absolute error ≤1 J/mol/K. All errors below are in J/mol/K.
“High” counts predictions above the published value.

| Panel and method | Hits | Mean absolute error | High |
|---|---:|---:|---:|
| First, full density response | **3/72** | 4.108 | 72 |
| First, pure volumes alone | 3/72 | 4.281 | 72 |
| First, constant Cp | 0/72 | 5.568 | 72 |
| Second, pure Cp changes plus excess volume | **25/27** | 0.353 | 22 |
| Second, pure Cp changes alone | 24/27 | 0.603 | 24 |
| Second, full density response | 0/27 | 3.515 | 27 |
| Second, constant Cp | 0/27 | 4.722 | 27 |

At the exact interior density coordinates the two primary results are
1/12 (mean error magnitude 2.801) and 9/9 (0.148). A second implementation
integrated in SI units before differencing temperature and reproduced all
324 estimates and controls within 5 × 10⁻¹⁰ J/mol/K.

**Exposed comparison.** Applying the second method to cyclohexane with
ethanol moved the pure Cp control from 31 to 34 hits out of 36 and
reduced mean absolute error from 0.656 to 0.401. With 1-hexene as the
other component it lost a hit (33 to 32) and increased error from
0.535 to 0.549. Keep the pure control in any replication.

### Does the result transfer to another publication?

**The replication failed at both temperatures.** We screened publication
metadata for matching mixture and pure pressure grids. The
[Torín-Ollarves et al. archive](https://trc.nist.gov/ThermoML/10.1016/j.jct.2011.08.012.html)
reports vibrating-tube densities and flow calorimetry. The paper title
calls the hydrocarbon iso-octane and ThermoML lists 2-methylheptane.
We used mass alone, 114.232 g/mol for C₈H₁₈ and 74.123 for 1-butanol.
The archive defines x by 1-butanol. The isomer identity remains unresolved.

We kept the second method, the 5 MPa reference and the 10, 15 and 20 MPa
targets. The 25 MPa calorimetry has no matching density node. We used a
20 K step around each bath and all nine interior feeds. Bead
`fc-bd-001-sjkct` records the criteria and prediction hashes before
reveal. Removing 1,013 property arrays including every mixture Cp
outside 5 MPa preserved the inputs. This was a local mask in a separate
publication with overlapping authors.

| Method | Hits at 293.15 K | MAE | Hits at 313.15 K | MAE |
|---|---:|---:|---:|---:|
| Pure Cp changes plus excess volume | **11/27** | 1.952 | **15/27** | 1.106 |
| Pure Cp changes alone | 12/27 | 1.794 | 15/27 | 1.165 |
| Full density response | 13/27 | 1.379 | 17/27 | 1.007 |
| Constant Cp | 13/27 | 1.433 | 6/27 | 2.070 |

Each bath needed 22 hits within 1 J/mol/K and lower mean absolute error
than all controls. Restricting the primary calculation to exact density
compositions gives 8/12 hits, compared with 9/12 for the full density
response. The 25/27 result on 1-hexene and ethanol gives no basis for
choosing the excess-volume method across mixtures. Keep the failed
replication separate from the earlier scores.

### Can pure-liquid errors explain the misses?

**They cannot rescue the 293.15 K replication.** At fixed temperature and
pressure, changing the two pure responses adds a line in composition,
`(1−x) δ₂ + x δ₁`. Even allowing completely free shifts at each pressure,
at most 8, 6 and 6 of the nine reported centers can land within 1 J/mol/K
at 10, 15 and 20 MPa. That makes **20/27** against the required 22.

These are post-reveal upper bounds on the hit count. They keep the original
forecasts, feed coordinates, density interpolation and initial mixture Cp
fixed. [The calculation](solvent_affine.py) asks how many residual bands
a single line can intersect, allowing either slope sign and including
boundary ties. The pressure slices have separate lines.

| Original experiment | Frozen hits | Best possible with arbitrary pure shifts |
|---|---:|---:|
| First density forecast, two mixtures | 3/72 | 70/72 |
| Pure changes plus excess volume, same archive | 25/27 | 26/27 |
| Replication at 293.15 K | 11/27 | 20/27 |
| Replication at 313.15 K | 15/27 | 24/27 |

A high ceiling does not establish that these shifts are physically plausible
or beat the controls. A low one rules out a rescue by changing only the
pure references for the scored centers. Errors in the starting calorimetry,
mixing response or experimental conditions remain possible.

### Can density predict the part that pure shifts leave unchanged?

**Zero curvature had lower mean absolute error in every panel.** Let
`d(x) = Cp(x,P) − Cp(x,5 MPa)`. At each interior feed x between anchors a
and b, predict

```
d(x) − (1−w) d(a) − w d(b),    w = (x−a)/(b−a).
```

The expression cancels every affine change, including the difference
between full density transfer and replacing the two pure responses with
measured ones. The calculation uses the same thermodynamic derivative,
20 K half-step and pressure trapezoids as the replication. It needs no
heat readings, even at 5 MPa. It still needs measured densities.

We locked 57 contrasts on two more ThermoML grids before scoring them
against flow calorimetry (Bead `fc-bd-001-3xyz5`). Removing **all**
non-density readings left the projection unchanged. This was local
masking of published records without independent custody. Each bath
required at least 80% within 1 J/mol/K and lower mean absolute error
than zero. The targets were 10, 15 and 20 MPa.

| Second liquid with 1-butanol | T (K) | Density hits | Zero hits | Density MAE | Zero MAE |
|---|---:|---:|---:|---:|---:|
| [Cyclohexane](https://trc.nist.gov/ThermoML/10.1016/j.jct.2014.01.020.html) | 313.15 | 20/21 | 20/21 | 0.3383 | 0.3132 |
| [1-Hexene](https://trc.nist.gov/ThermoML/10.1021/je301301j.html) | 293.15 | 13/18 | 14/18 | 0.7484 | 0.6799 |
| 1-Hexene | 313.15 | 16/18 | 16/18 | 0.3962 | 0.3951 |

All fractions refer to 1-butanol. Cyclohexane sets 4 and 6 support only
one centered bath, with anchors 0.1013 and 0.8999. For 1-hexene we took
one minus the density fraction in set 5 to align it with set 7. The last
density knot is 0.8999, so we excluded 0.9 and used 0.1001 and 0.7999.
The calculator interpolates molar volume between knots and combines
shared weights before varying density.

All 57 density intervals and all 57 calorimetry intervals include zero
when each reported expanded band can vary independently. The bands
carry no joint coverage guarantee and the contrasts reuse anchors.
These data cannot establish zero physical curvature. A more informative
experiment would repeat the same three feeds at both pressures and
report the covariance of the paired changes, including calibration drift.

### Can the same readings explain the whole panel?

**Yes, separately for each response shape.** Overlap on individual
contrasts alone cannot show this. For example, two pressure changes
can each fit only by moving their common starting measurement in opposite
directions. [The shared reading check](solvent_resolution.py) uses one
value for each cell throughout a panel. It was run after reveal.

| Liquid with 1-butanol | T (K) | Zero shape | Density shape |
|---|---:|---:|---:|
| Cyclohexane | 313.15 | 0.167–0.200 | 0.172–0.208 |
| 1-Hexene | 293.15 | 0.519–0.593 | 0.536–0.638 |
| 1-Hexene | 313.15 | 0.432–0.569 | 0.435–0.570 |

Each range brackets the **smallest common multiplier** on the reported
Cp half-widths needed for that shape. Values are rounded outwards.
For example, keeping less than 0.536 of every half-width around these
same 293.15 K centers would exclude the density shape. Keeping 0.638
suffices. These are sensitivity bounds with fixed density predictions.
They do not assign probabilities to the shapes.

Subtract the predicted contrasts, using zero at the starting pressure
and at both anchors. The remaining columns must differ only by lines in
composition. For the lower bound, fit a line to each pairwise difference
with the two half-widths added. The largest required multiplier is necessary.
For the upper bound, take the mean corrected value at each feed across
pressures. Fit each column minus that common profile with a line and
check all reconstructed cells simultaneously. For either fit the worst
three-feed chord gives the required multiplier. The code constructs
the slope and intercept and checks the witness using rational arithmetic.
Separate shifts are allowed at each pressure. Neither shape requires
more than the reported bands, even with a single shared reference column.

### Which six readings would distinguish the predictions?

**None of the 624 designs separated the models across the supplied density
bands.** The most promising midpoint signal was for 1-hexene at 293.15 K.
Its predicted contrast of −0.358 J/mol/K spans −9.762 to 9.047 under
independent density variation. First constrain the temperature curvature
of molar volume, for example by measuring the same feeds on a common
density calibration and retaining the calibration covariance.

The screen below uses only the density knots from the frozen projection,
with no interpolation in composition. We chose these designs after the
calorimetry comparison. A new test would need fresh specimens and a
forecast frozen before measuring them.

| Liquid with 1-butanol | T (K) | Choices | Best midpoint feeds, x of butanol | Pressures (MPa) | Contrast | Per-reading error below |
|---|---:|---:|---|---|---:|---:|
| Cyclohexane | 313.15 | 504 | 0.1, 0.4997, 0.8999 | 5 and 20 | −0.307 | 0.0383 |
| 1-Hexene | 293.15 | 60 | 0.1, 0.4982, 0.6001 | 5 and 20 | −0.358 | 0.0446 |
| 1-Hexene | 313.15 | 60 | 0.1, 0.6001, 0.8999 | 10 and 20 | 0.067 | 0.0084 |

The last two columns are J/mol/K conditional on midpoint densities. If
each Cp reading can err by e, the three weights at each pressure have
absolute sum two. The contrast can therefore err by 4e. The predicted
measurement ranges for zero and the density response are disjoint only
when the separation exceeds 8e. The printed error limits round down.
These are design targets. They exclude phase, interpolation and model errors.

### Could rounding alone hide the pressure signal?

**Yes, under rounding to the nearest 0.1 kg/m³.** The archived liquid
density tables specify four significant digits. All values have three
digits before the decimal point. The [calibration calculation](solvent_resolution.py)
constructs a single alternative density grid for each study. Every value
would round to the recorded number, yet all predicted pressure contrasts
vanish together. The largest changes are below 0.04420 kg/m³ for the
108 cyclohexane mixture readings and 0.04849 kg/m³ for the 80 1-hexene
mixture readings. These witnesses show what the printed digits permit.
The actual rounding rule and the original instrument readings are unknown.

At fixed pressure convert each open density bin to an interval in molar
volume. Give each feed and temperature one volume variable, including
temperatures reused between baths. Require the second temperature
difference to be affine in composition at each bath. Its pressure integral
then has zero chord contrast. Maximize the minimum distance to the volume
limits using the [rational phase solver](melt_window.py), invert the
volumes and check all bins and slopes again. Failure to find this stronger
witness would leave the pressure question open.

### What would make a new pressure test informative?

**First recover unrounded densities and characterize the error between
readings.** The following scenarios replace the supplied density bands.
They allow one additive calibration offset up to 0.65 kg/m³ in magnitude
plus an individual error up to r for every density. The offset is the
smallest reported half-width less half a printed digit. This is a
sensitivity assumption. The publications do not establish that split.

Each entry counts designs whose predicted contrast stays distinguishable
from zero for **every** allowed error, under the stated interpolation.
The first three columns assume exact calorimetry. The last allows
0.01 J/mol/K absolute error per Cp reading. All scenarios reuse the same
printed centers. A finer digit by itself cannot guarantee smaller errors.

| Mixture with 1-butanol | Shared only | r = 0.05 | r = 0.04 | r = 0.005 with Cp error |
|---|---:|---:|---:|---:|
| Cyclohexane, 313.15 K | 504/504 | 0/504 | 0/504 | 55/504 |
| 1-Hexene, 293.15 K | 60/60 | 0/60 | 0/60 | 27/60 |
| 1-Hexene, 313.15 K | 60/60 | 0/60 | 0/60 | 0/60 |
| 1-Hexene, paired baths | 120/120 | 0/120 | 4/120 | 22/120 |

At r = 0.005, the most forgiving Cp target among these designs uses the
293.15 K 1-hexene mixture at butanol mole fractions 0.1, 0.4982 and
0.6001, at 5 and 20 MPa. The midpoint contrast is −0.358 J/mol/K.
An error strictly below 0.03675 J/mol/K per Cp reading suffices in this
scenario. The same design needs fresh blinded data to test the physics.

Pairing the two baths instead uses twelve Cp readings. Weight each bath
contrast in proportion to a/T₁ and b/T₂. The 2:1 and 1:2 ratios of a to b
give volume coefficients proportional to (−2, 3, 0, −1) and (−1, 0, 3, −2).
Each eliminates one shared density. The normalized Cp weights are positive
and sum to one, so the same 8e separation rule applies. At r = 0.04
the best Cp target uses the first combination at the same three feeds
and 5 and 15 MPa. Below 0.001597 J/mol/K per reading suffices.
At or above 0.001599 none of the 120 paired choices separates.

For the bounds, write the contrast as a sum of c/ρ terms after combining
all weights for each reading. For shared shift u, expand each reciprocal
through u². The exact remainder is −c u³ / (ρ³ (ρ+u)). Sum the signed
coefficients before bounding the remainder. At fixed u, to move toward
zero change each density by another r times the sign of c times the sign
of the nominal contrast. This follows from monotonicity of each reciprocal.
Expanding at that corner retains the interaction between u and r. A lower
bound on the signed gap proves separation. A corner reaching the competing
range or crossing zero proves overlap by continuity. Otherwise return
`unresolved`. These are post-reveal bounds on the **model response**.
They exclude phase changes, interpolation error and changes in calibration
between measurement runs.

### Which original density should we recover first?

**Start with the 742.7 kg/m³ entry at 293.15 K and 10 MPa in the
1-hexene study.** The archive implies 49.82 mol% 1-butanol. The
[dissertation assigns 50.18 mol%](#which-composition-was-prepared).
Identify the sample by its preparation and run records before using
either label. Establish how much uncertainty belongs to individual readings.
With the reported bands treated as independent limits, **each of the
188 densities can span its entire band** while the others adjust to
make all the pressure contrasts vanish. Even perfect knowledge of one
reading inside its band would leave that explanation possible.

If only the last printed digit is uncertain, the answer changes. Use
closed ±0.05 kg/m³ bins to include both rounding ties. For four readings
the printed center is incompatible with jointly zero contrasts. All
four are in the 1-hexene study at 293.15 K. The table uses the
ThermoML coordinates from the original forecast and gives the required
offset from the printed center in kg/m³, rounded outwards.

| 1-Butanol mole fraction | Pressure (MPa) | Offset if all contrasts vanish |
|---:|---:|---:|
| 0.4982 | 10 | −0.05000 to −0.01750 |
| 0.4982 | 15 | −0.05000 to −0.01715 |
| 0.6001 | 10 | +0.00723 to +0.05000 |
| 0.6001 | 15 | +0.00679 to +0.05000 |

For the first reading, an original record within 0.010 kg/m³ of the
printed value with at most 0.005 kg/m³ additional error would exclude
joint zero. The whole recovered interval must miss the allowed offset
range. Touching is inconclusive. Compare readings on the **original
calibration**. A fresh instrument needs a link between calibrations.
The four ranges are separate projections of one feasible set. One
cannot freely combine their endpoints.

The [inverse calculation](thermal_recheck.py) uses V = M/ρ at fixed
composition. Each density band gives a volume interval. A single volume
must serve every temperature window and pressure segment that uses it.
Volume cannot increase upon isothermal compression of a stable liquid.
At each adjacent temperature triple and each consecutive pressure pair,
require the pressure trapezoid of the response to lie on a straight
line in mole fraction. Opposite slopes can cancel across a pressure
step. Requiring straight lines at both ends would discard that possibility.
The [solver](melt_window.py) checks rational primal and dual witnesses
at both extrema of every volume, then the calculator inverts the endpoints.

For the frozen grids, zero contrasts at all 57 original targets are
equivalent to these conditions under the original linear interpolation.
Differences of cumulative changes give the individual pressure segments.
The cyclohexane interpolation matrix is strictly diagonally dominant.
For 1-hexene the first and third knot intervals each contain two distinct
target feeds, which determine the values at their four ends. A feed in
the last interval then fixes the fifth knot. Thus a straight line at
every target forces the same line at every knot.

Adding a possible common calibration shift of ±0.65 kg/m³ still excludes
the same four centers. The sufficient distance for the first falls to
0.01437 kg/m³. Also allowing 0.001 J/mol/K of pressure integration error
per segment and composition chord leaves two exclusions and a first
distance of 0.00768 kg/m³. At 0.01 J/mol/K even without a common shift,
none remain. These are sensitivity tests. No experiment established the
error split or a pressure integration bound.

For a shared shift u with |u| ≤ s and reading d + e with |e| ≤ r,
keep the unshifted volume exact. Expand the shift contribution at d
as −Mu/d² + Mu²/d³. The remainder is bounded by
Ms³/[d³(d−s)] + 2Msr/(d−r−s)³ using the reciprocal identity and the
maximum second derivative over the band. Retain one linear u across
the grid and sum the signed quadratic coefficients before bounding.
This relaxation gives necessary ranges. A surviving range with a
shared shift leaves compatibility unresolved.

### Does pressure affect heat capacity at a fixed composition?

In a smooth single liquid, differentiating molar Gibbs energy gives
V = Gₚ and Cp = −T Gₜₜ, hence ∂Cp/∂P = −T Vₜₜ at fixed composition.
For three temperatures with spacings a = T₀−T₋ and b = T₊−T₀, integrate
twice by parts against a triangle with zero endpoints and height
2/(a+b) at T₀. The triangular average of (T₀/T) ∂Cp/∂P is exactly

```text
2 T₀ / (a+b) × [(V₀−V₋)/a − (V₊−V₀)/b].
```

Volumes in cm³/mol give J/mol/K per MPa. This uses just one isobar
and needs neither a temperature polynomial nor pressure interpolation.
A negative average implies a negative slope somewhere in the window.
The midpoint slope and the finite change to 20 MPa can still be unknown.

Across the original grid, **6 of 116 windows are strictly negative**
even with the reported bands. All six are at 5 MPa in 1-hexene with
1-butanol mole fractions 0.1, 0.4003 or 0.4982. Each spans 273.15 to
333.15 K with its peak at 293.15 or 313.15 K. The tightest separation
from zero occurs at 0.1 and 313.15 K, with an interval of −0.42850 to
−0.01961 J/mol/K per MPa. A response can be negative at every feed
and still be linear in composition. The two findings are consistent.

### Where should a replication check for a systematic offset?

A separate post-reveal survey uses every interior composition on
isobars with at least three temperatures. That covers 441 of 495
cyclohexane readings and all 200 1-hexene readings. The remaining
54 lack a third temperature. This expands the range of conditions
and asks about local pressure slopes, independently at each pressure.

* With the reported bands, 29 of 920 absolute windows exclude zero
  and **0 of 21 isobars** exclude a straight line across compositions.
* With only rounding, **8 of 21 isobars** exclude a straight line.
  The pressures are 0.1, 20, 30, 50 and 60 MPa for cyclohexane and
  30, 40 and 50 MPa for 1-hexene. The cyclohexane survey includes
  temperatures absent from the frozen projection.

On those eight isobars the calculation frees exactly one volume at
a time, leaving all others in their rounding bins. Of 240 omissions,
27 permit a straight line. At each of the three 1-hexene pressures,
**only one of 20** works, always in the same disputed series at 333.15 K.
The required offsets from the printed densities, rounded outwards, are

| Pressure (MPa) | Offset (kg/m³) |
|---:|---:|
| 30 | −1.04560 to −0.78052 |
| 40 | −1.14064 to −0.76123 |
| 50 | −1.17440 to −0.73736 |

All three ranges contain −1 kg/m³. This shows how one bias confined
to a single composition and isotherm could mimic a repeated signal.
These conditional offsets are **not corrections**. The calculation
assumes a straight line to locate a potential confounder. It cannot
diagnose an instrument fault, a transcription error or a physical cause.
Check the corresponding source records and repeat this temperature
series with independent calibration, randomized pressure order and
phase checks. Include neighboring feeds and temperatures. To test
transfer, freeze the prediction before collecting new calorimetry
on those same mixtures over the same temperature window.

### Which composition was prepared?

**The two records disagree.** [Table 3.26 of Torín Ollarves's
dissertation](https://uvadoc.uva.es/server/api/core/bitstreams/8d9e8f1b-7866-4d66-b7b1-cb5b1cc3fdae/content#page=92)
labels x₁ as 1-butanol. [ThermoML set 5](https://trc.nist.gov/ThermoML/10.1021/je301301j.html)
specifies the 1-hexene fraction, so we take its complement. The
[coordinate audit](solvent_coordinates.py) matches a series only if
all four temperatures at all ten pressures have identical densities.
All 200 archived interior densities match uniquely, yet four of the
five labels differ.

| Butanol fraction from ThermoML | Butanol fraction in Table 3.26 |
|---:|---:|
| 0.1000 | 0.1000 |
| 0.4003 | 0.3999 |
| 0.4982 | 0.5018 |
| 0.6001 | 0.6000 |
| 0.8999 | 0.9000 |

Using the dissertation labels on the five matched series changes
the rounding-only count of excluded centers from 4 to 6 out of 80.
Adding its sixth series at 0.8689 gives 6 out of 96. In both checks
the same 10 MPa entry ranks first with a sufficient distance below
0.02410 kg/m³. The more conservative 0.01750 threshold works under
either assignment. The three high-pressure omissions still single
out that series at 333.15 K. With the stated ±0.7 kg/m³ density
bands, joint zero survives and no center is excluded in either check.
These are alternative analyses of overlapping records. The frozen
coordinates and original scores remain unchanged.

Could the extra digits of excess volume in Table 3.27 recover density
precision? At each T and P the identity V − Vᴱ = x V₁ + (1−x) V₂
requires a straight line in x, regardless of the two pure volumes.
Allow every density to vary by ±0.7 kg/m³, every tabulated excess
volume by half a final digit (±0.0005 cm³/mol) and any pure volumes.
At the stated compositions and formula masses, the exact interval
test admits a line in **0 of 40 conditions**, even on just the five
matched series. The 0.6000 and 0.8689 excess columns also coincide
in all 40 positions. Keep the derived table out of the calculation.
This checks the consistency of the printed numbers under explicit
bounds. It establishes neither the cause nor the true composition.

### Why three temperatures can mislead

Let Δ denote a pressure change and F(T) = T₀ ΔCp(T)/T. With exact
pressure integrals the centered volume calculation gives the average
of F weighted by (h−|T−T₀|)/h² for |T−T₀| ≤ h. This follows by integrating
the second derivative of ΔG twice. It equals the midpoint under the
quadratic volume assumption. A linear interpolant on each half instead
has weighted mean (F₋ + 4F₀ + F₊)/6. If |F″| ≤ M, both the midpoint
and the interpolated mean differ from the true average by at most
Mh²/12, by integrating their Taylor and linear interpolation remainders.

For pure cyclohexane from 0.1 to 20 MPa, the density average is **−1.772**
and the three scaled calorimetry readings span **−7.144 to −5.768**.
The linear estimate is −6.685. Taking the tables and pressure trapezoids
as exact would require F to go at least 3.997 J/mol/K outside its sampled
range and peak |F″| to reach at least 0.151 J/mol/K³ (rounded).
The discrepancy occurs at every target pressure. Both lower bounds
fall to zero when we allow independent reported bands. Closer temperature
spacing alone amplifies density error as 1/h². Obtain the density reduction
and covariance, higher precision and intermediate calorimetry together.

A second check treats Cp as exact at each matched composition, including
pure endpoints. A single additive density offset common to all temperatures
and pressures on a path could move the predictions by at most 0.088 J/mol/K.
Each of the 12 paths has a discrepancy above 2 J/mol/K. If individual
densities vary independently, 45.3% to 78.7% of their reported half-widths
suffice, depending on the path. We propagate feasible slopes through
adjacent trapezoids, sharing each pressure node, and bisect the band
scale. Independent linear programs in the node volumes confirmed every
threshold within 10⁻⁵. These checks use the original temperature stencil.
Some paths share pure liquids. Feasibility under independent variation
cannot identify an actual instrument error or establish physical stability.

### Would pressure rescue the wide liquid split?

At common T and P, the lever rule requires specific volume 1000/ρ in
cm³/g to be affine in mass fraction xM₁/M. Three bulk compositions from
set 9 lie inside the [modeled tie](#does-vapor-support-the-split-at-31315-k).
At 100 kPa their nominal values require an extra half-width of
0.000594 cm³/g. At all seven pressures the reported density intervals alone
allow a line, as does widening x by ±0.005. Integrating the difference
between the outer volume chord and the middle sample changes the Gibbs
chord by −1.328 J/mol at 20 MPa. The band [−7.480, 4.824] includes zero.

We also tested whether the observed vapor could coexist with the proposed
liquid tie [a,b] at the calorimeter pressure P₀. At each bubble pressure Pᵢ,
the vapor gives a supporting slope sᵢ of the convex liquid Gibbs energy
at xᵢ. If the molar volume span over compositions stays below B throughout
compression, the Gibbs differences change by at most B|Pᵢ−P₀|. Compare
the two secants to a and b. The slope m of the tie must satisfy

```text
sᵢ − B |Pᵢ−P₀|/(b−xᵢ) ≤ m ≤ sᵢ + B |Pᵢ−P₀|/(xᵢ−a).
```

At common T, sᵢ equals a shared constant plus RT times the sum of
log(yᵢ/(1−yᵢ)) and log(φ₁/φ₂), where φ denotes vapor fugacity coefficients.
Pairwise comparisons cancel the constant. We use the largest pressure
distances, shortest distances to the tie endpoints and closest vapor
fractions within the boxes. We include only boxes strictly inside the tie.

Allow a total span of 0.05 in the log correction and use the
[earlier uncertainty conventions](#how-wide-could-a-split-be).
At 313.15 K and 100 kPa the required B is at least 365, 317 and 184
cm³/mol at 1×, 2× and 5× respectively (rounded). At 323.15 K and 101 kPa
the Reddy data require 535 and 262 at 1× and 2×. The hypothetical bound
B = 200 excludes the proposed ties except at 5× for Avoseh. The sampled
volume span at 313.15 K and 100 kPa is only 51.1 cm³/mol, but this does
**not** bound unsampled compositions or the path down to bubble pressure.
The gas correction, common temperature, equilibrium and phase identity
still need independent checks.

## Use the calculator

Set `B` to this directory's absolute path. Save any request as JSON and run
`python3 -IB "$B/thermal.py" request.json`. The synthetic ideal example returns 0.222372.

```json
{"operation":"solute_solubility","inputs":{
  "pair":["A","B"],"pressure_Pa":101325,"T_K":300,"tm_K":360,"fusion_J_mol":22500}}
```

To use another saturated solution replace both pure properties with
`"reference":{"solvent":"C","x_first":0.2}`. The ideal answer is 0.2.
For nonideal liquids supply [group parameters](LIPID.md#run-a-liquid-calculation) and
one `counts` entry per species, including the reference solvent when used. Pure cards also
accept `delta_cp_J_mol_K` and `solid_transitions`. The solver screens roots against competing
binary splits. Its search may miss narrow branches. Unresolved roots and trace limits refuse.

For two solvents add `"cosolvent":{"solvent":"C","x_in_solvents":0.3}` to
the inputs. This is 30 mol% C among B and C before adding A. Include C in any
group assignment. With `"allow_liquid_split":true` the result can include
`liquids` with individual compositions and mole shares. Then `x_first` and
`liquid_mole_fractions` refer to the overall dissolved inventory and
`activity_log_slope` is null. At a split boundary only the occupied liquid is listed.

For a binary vapor calculation this ideal example gives partial pressures
of 500 and 750 Pa, with first-component vapor fraction 0.4.

```json
{"operation":"binary_vapor","inputs":{
  "pair":["A","B"],"T_K":300,"x_first":0.25,"pure_pressure_Pa":{"A":2000,"B":1000}}}
```

### Start from structures

The staged Rust command can supply the subgroup counts. From the repository root, after
[building fchem](../../../annex/README.md#try-it), try these two isomers with synthetic
parameters. Both liquids have formula C₄H₁₀ and the example gives them equal pure vapor
pressures. The interaction table is empty because every group belongs to main group 1.

```sh
B=docs/delivery/BD-554
F="${CARGO_TARGET_DIR:-annex/target}/release/fchem"
python3 -IB "$B/thermal.py" --fchem "$F" - <<'JSON'
{"operation":"binary_vapor","inputs":{
  "pair":["straight","branched"],
  "structures":{"straight":"CCCC","branched":"CC(C)C"},
  "T_K":310,"x_first":0.5,
  "pure_pressure_Pa":{"straight":1500,"branched":1500},
  "parameters":{"subgroups":{"CH3":["1",1,1],"CH2":["1",1,1],"CH":["1",1.5,0.75]},
                "interaction_K":{}}}}
JSON
```

Look at `structure_basis` for each SMILES, its canonical form, molecule ID and assigned
groups. The straight chain has two CH₃ and two CH₂ groups. The branched chain has
three CH₃ and one CH. With these invented sizes and surfaces the estimated partial
pressures are 813.25 and 809.64 Pa. These numbers describe just the example.

Replace manual `counts` with one `structures` map in `inputs`. The executable path goes
on the command line only. The graph reader runs once per species, including any
reference solvent and cosolvent. Use different labels only for distinct molecules.
Repeated observations of a solvent reuse its label. Keep the parameter tables, pure
properties and measurement inputs explicit. For the solid amount, assay, inventory
and two-bath heat calculations, omit `molar_mass_g_mol` to
[use the molar mass ranges from each graph](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#let-the-graph-supply-the-molar-masses).

| Question | Operations accepting structures |
| --- | --- |
| Vapor, heat and liquid separation | `binary_vapor`, `liquid_properties`, `liquid_cloud`, `liquid_flash`, `liquid_tie_line` |
| [Layer composition and feed balance](#did-the-two-layers-come-from-the-same-charge) | `liquid_layer_test` |
| Solubility and saturation | `solute_solubility`, `solute_saturation`, `solute_order`, `solute_bath` |
| Transfer without crystals | `solute_transfer` accepts one or two `group_models` with `parameters` alone. |
| Last crystal and eutectic | [`group_phase_curve`](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#calculator) |
| Can any liquid compete with the pure phases? | [`liquid_stability`](ALCOHOLS.md#signed-interactions-and-temperature-dependent-stability) |
| [Solid amount and assay](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#how-much-solid-remains-in-the-bath) | `phase_partition`, `phase_contrast`, `phase_readout`, `phase_assay` |
| [Inventory with uncertain pure phases](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#inventory-with-uncertain-pure-phases) | `phase_inventory` |
| [Heat between two baths](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#heat-between-two-baths) | `phase_heat` |
| [Two independent weighings](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#two-independent-weighings) | `phase_inventory` or `phase_heat` with `grams` |
| [Two liquids and competing crystals](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#what-if-the-liquid-separates) | `phase_inventory` or `phase_heat` with `allow_liquid_split` |

For the [naphthalene comparison](../../rigor/NAPHTHALENE_TRANSFER.md), three entries suffice
when the labels in the request are `S`, `E` and `H`.

```json
{"S":"c1cccc2ccccc12","E":"CCO","H":"CCCCCCC"}
```

This gives 8 ACH and 2 AC for S, 1 CH₃, 1 CH₂ and a primary alcohol group for E,
and 2 CH₃ plus 5 CH₂ for H. The alcohol group is `OH` for original UNIFAC and
`OH (P)` for Dortmund. The calculator keeps the two assignments separate.

`fchem structure inspect` counts the [SMARTS patterns](thermal_groups.py).
Composite groups consume their constituent atoms once. The assignments must account
for the formula and every heavy atom in one neutral molecule without isotope labels.
The supported set covers acyclic alkanes from ethane, methanol, acyclic primary and
secondary monoalcohols, acetone, cyclohexane, hydrocarbons with six-membered aromatic
rings and at most methyl side chains, and saturated acyclic monocarboxylic acids for
original UNIFAC. Unsupported groups stop the calculation. Different stereoisomers
and even different connectivities can have the same counts. These models cannot
resolve differences between such structures from their counts alone.

To compare the native reader with the manual calculations, run
`python3 -IB "$B/test_thermal_groups.py" --fchem "$F"`.

### Can two vapor readings distinguish the liquid models?

Use `solute_transfer` for **unsaturated** liquids in a common bath. It compares the
same solute in two or more liquids without choosing its pure vapor pressure or
melting curve. Use `solute_bath` below for equilibria with a common pure solid.

Try this synthetic example from the repository root. Each liquid contains 50 mol% S.
The two interaction tables use invented parameters with opposite effects.

```sh
B=docs/delivery/BD-554
python3 -IB "$B/thermal.py" - <<'JSON'
{"operation":"solute_transfer","inputs":{
  "solute":"S","temperature_K":[309.98,310.02],"pressure_Pa":101000,
  "solutions":{"a":{"solvent":"A","x_solute":[0.5,0.5]},
               "b":{"solvent":"B","x_solute":[0.5,0.5]}},
  "group_models":[
    {"counts":{"S":{"CH2":1},"A":{"CH3":1},"B":{"ACH":1}},
     "parameters":{"subgroups":{"CH2":["1",1,1],"CH3":["1",1,1],"ACH":["3",1,1]},
                   "interaction_K":{"1":{"3":310},"3":{"1":0}}}},
    {"counts":{"S":{"CH2":1},"A":{"CH3":1},"B":{"ACH":1}},
     "parameters":{"model":"dortmund",
                   "subgroups":{"CH2":["1",1,1],"CH3":["1",1,1],"ACH":["3",1,1]},
                   "interaction_K":{"1":{"3":[0,-1,0]},"3":{"1":[0,0,0]}}}}],
  "vapor":{"blank_Pa":[-1,1],"readings":{
    "a":{"partial_pressure_Pa":[100,100],"ln_correction":[-0.05,0.05]},
    "b":{"partial_pressure_Pa":[126,126],"ln_correction":[-0.05,0.05]}}}}}
JSON
```

Omit `vapor` to design the comparison before obtaining readings. The ideal log fugacity
ratio a/b is zero. Original UNIFAC predicts about −0.231 and Dortmund about +0.231.
Each per-reading log error expands the ratio interval on both sides. For two models
the gap must exceed four times this error. Here a total log half-width below **0.05776**
per indication would separate all three predictions. Include all systematic errors that
do not cancel. A zero limit means that these bounds cannot guarantee separation.

With the synthetic readings, the observed log ratio spans about −0.3332 to −0.1291.
Only original UNIFAC survives the comparison. In a real experiment, use the solute
partial pressure on the instrument scale, subtract the **same** blank from every
indication, and include gas nonideality, sampling and pressure transfer in
`ln_correction`. The convention is `f = gain × (indication − blank) × exp(correction)`.
Use a positive common gain. A possible nonpositive corrected signal stops the calculation.

For 2–16 named liquids, the sample names match the readings exactly. The field
`x_solute` bounds the liquid mole fraction after equilibration. Use one temperature
interval and one total pressure in Pa. Verify phase identity, stock purity, equilibrium
and pressure matching independently. Omit `group_models` for the ideal test alone.
For other liquids supply [group counts and directed parameters](LIPID.md#run-a-liquid-calculation)
for each model. The program does not infer groups from the sample names.

The pair results eliminate the common pure-liquid reference. They report
`ln(fᵢ/fⱼ)` and `ln(γᵢ/γⱼ) = ln(fᵢ/fⱼ) − ln(xᵢ/xⱼ)`. The full `panel` test asks
whether the intervals for `fᵢ/(gain × xᵢ γᵢ)` can share one value at one blank.
For example, ideal mole fractions 1/8, 1/4, 1/2 and exact indications 10, 15, 24 Pa
with zero corrections require three different blanks within [4,7] Pa. Any pair fits.
The panel fails. Changing 24 to 25 makes 5 Pa work throughout.

`possible_blank_Pa` bounds the blanks left by this test. If none remain,
`conflicting_samples` identifies a conflicting subset and `extra_ln_half_width_lower`
bounds from below how much more log uncertainty each reading would have to allow.
A conflict calls for checking the experiment and model independently. The outer bounds
allow the uncertain temperature to vary by row. Overlap proves neither a joint equilibrium
nor stability. A match here cannot identify a crystal or establish behavior at saturation.
See the [naphthalene design](../../rigor/NAPHTHALENE_TRANSFER.md#what-to-measure-first).

### Can two saturated solutions share one solid?

```json
{"operation":"solute_bath","inputs":{
  "solute":"A","pressure_Pa":101325,"T_K":300,"observations":[
    {"solvent":"B","temperature_K":[300,300],"x_solute":[0.1,0.2]},
    {"solvent":"C","temperature_K":[300,300],"x_solute":[0.28,0.4]}]}}
```

The gap is about 839.28 J/mol. Supply `heat_upper_J_mol` if any temperature differs from
the bath. For an order check across temperatures in a single solvent use the following.

```json
{"operation":"solubility_order","inputs":{
  "pair":["A","B"],"pressure_Pa":101325,"observations":[
    {"temperature_K":[290,291],"x_first":[0.3,0.4]},
    {"temperature_K":[292,293],"x_first":[0.1,0.2]}]}}
```

These two intervals conflict. The additional uniform half-widths required on each axis
alone are at least 0.5 K or 0.05 mole fraction. Removing a contradiction cannot establish
agreement.

### A liquid feed or one layer coordinate

For a known feed, `liquid_flash` returns one or two liquids, their mole
shares and the Gibbs energy decrease per mole of feed relative to a
homogeneous liquid. This synthetic example gives B fractions about
0.14777 and 0.83223. The B-poor layer contains about 77.76% of the moles.

```json
{"operation":"liquid_flash","inputs":{
  "T_K":300,"pressure_Pa":101325,"mole_fractions":{"A":0.02,"B":0.30,"C":0.68},
  "counts":{"A":{"CH2":1,"OH":1},"B":{"CH2":2},"C":{"OH":2}},
  "parameters":{"subgroups":{"CH2":["1",1,1],"OH":["5",1,1]},
                "interaction_K":{"1":{"5":235},"5":{"1":235}}}}}
```

To use a measured coordinate instead, change the operation to
`liquid_tie_line` and replace the `mole_fractions` field with
`"components":["A","B","C"],"fixed_species":"B","mole_fraction":0.147767793578493,"branch":"lower"`.
Branches order the named mole fraction. They convey no density information.
One coordinate gives no phase amounts. The solver refuses when it finds
multiple supported pairs or cannot resolve distinct branches. Both operations
return estimates, assume at most two liquids and omit pressure corrections,
solid competition and vapor.

### Cloud temperatures and uncertain layers

The following synthetic symmetric mixture starts separating near
351.635 K. The numerical bracket checks the two sides of the computed
transition. It does not describe experimental error. Supply a window
containing one cooling transition. The grid can miss narrow reentrant
regions. Reversed, unresolved or repeated crossings detected by the
search refuse.

```json
{"operation":"liquid_cloud","inputs":{
  "pair":["A","B"],"pressure_Pa":101325,"x_first":0.25,"bracket_K":[120,620],
  "counts":{"A":{"CH2":2},"B":{"OH":2}},
  "parameters":{"subgroups":{"CH2":["1",1,1],"OH":["5",1,1]},
                "interaction_K":{"1":{"5":235},"5":{"1":235}}}}}
```

This request tests whether any two layers in the specified ranges can
share chemical potentials. The third fraction is one minus the first
two. The two ranges within each layer must stay inside the simplex at
every corner. The result excludes this pair and reports a positive
lower estimate of the gap for C in J/mol.

```json
{"operation":"liquid_layer_test","inputs":{
  "layers":[{"A":[0.01,0.03],"B":[0.14,0.16]},{"A":[0.01,0.03],"B":[0.69,0.71]}],
  "balance_species":"C","T_K":300,"pressure_Pa":101325,
  "counts":{"A":{"CH2":1,"OH":1},"B":{"CH2":2},"C":{"OH":2}},
  "parameters":{"subgroups":{"CH2":["1",1,1],"OH":["5",1,1]},
                "interaction_K":{"1":{"5":235},"5":{"1":235}}}}}
```

#### Did the two layers come from the same charge?

Give `liquid_layer_test` an **independent** overall analysis. Keep the
reported layers separate from that input. This synthetic example uses
[structure inspection](#start-from-structures) for counts and molar masses.
The interaction parameters, layer ranges and weighed amounts are invented.

```sh
F="${CARGO_TARGET_DIR:-annex/target}/release/fchem"
python3 -IB docs/delivery/BD-554/thermal.py --fchem "$F" - <<'JSON'
{"operation":"liquid_layer_test","inputs":{
  "T_K":300,"pressure_Pa":101325,"balance_species":"C",
  "layers":[{"A":[0.019,0.021],"B":[0.14,0.17]},
            {"A":[0.019,0.021],"B":[0.825,0.847]}],
  "grams":{"A":0.9214,"B":17.436,"C":21.7872},
  "structures":{"A":"CCO","B":"CCCC","C":"CO"},
  "parameters":{
    "subgroups":{"CH3":["1",0.5,0.5],"CH2":["1",0.5,0.5],
                 "OH":["5",1,1],"CH3OH":["6",2,2]},
    "interaction_K":{"1":{"5":235,"6":235},"5":{"1":235,"6":0},"6":{"1":235,"5":0}}}}}
JSON
```

Material balance alone permits **76.64–80.80%** of the liquid moles in the
first layer, rounded for display. The full result is `unresolved`. This
means the checks have not excluded every candidate. They do not prove
coexistence, stability or the presence of these particular layers.

For a contrasting case, replace the `grams` line with the following fields.

```text
"mole_fractions":{"A":0.02,"B":0.50,"C":0.48},
"first_layer_mole_share":0.5,
```

Now the result is `excluded` with `exclusion` set to `joint`. Half of each
layer can match this feed, and the reported ranges can accommodate a pair
in chemical equilibrium. No pair in the ranges meets both requirements at
once. Without the measured share the conflict disappears. Changing the
feed to 0.02, 0.49, 0.49 also removes it.

* Supply all three `mole_fractions`, or `grams` and `molar_mass_g_mol` for all
  three species. With structures the executable can supply the masses. Each
  input accepts a value or two ordered bounds. A point mole feed must sum
  to one within 10⁻¹² and is normalized. Ranges must admit a common unit sum.
* The optional `first_layer_mole_share` applies to the **first listed layer**.
  It is a mole share of liquid, independent of density or sampling order.
  With no feed the original test checks chemical potentials alone.
* `material_balance.first_layer_mole_share_interval` reports the lever-rule
  range, including limiting amounts. A null range means the material balance
  failed. `minimum_feed_shift_interval` bounds the smallest change needed
  to reconcile the feed with the layers alone, measured by the largest
  absolute change to any of the three mole fractions. It precedes the
  10⁻¹² numerical allowance. The layer share and discrepancy are independent
  of the chemical potential calculation.
* `exclusion` distinguishes `material_balance`, `chemical_potentials`,
  `both` and `joint`. For the joint check, each subdivision keeps the
  original layer order and the same feed. A null reason indicates that
  the test is inconclusive.

The weighted calculation normalizes each corner of the three mole ranges
and uses their convex hull. This preserves the shared denominator. For
example, 1–2 mol of each ingredient gives individual mole fraction ranges
of 0.2–0.5. Yet (0.5, 0.3, 0.2) requires an A/C ratio of 2.5 where only 2
is possible. Moving 1/30 from A to C reaches the nearest feasible feed.

Run `python3 -IB docs/delivery/BD-554/test_layer_balance.py` to reproduce
the balance and joint exclusion checks.

### Try a surface split

This synthetic liquid uses two equal-volume components. One is neutral
on every patch and the other has equal areas at opposite charge densities.
Run the request with `python3 -IB "$B/thermal.py" request.json` and NumPy.

```json
{"operation":"surface_split","inputs":{
  "pair":["A","B"],"x_first":0.4,"pressure_Pa":100000,"T_K":298,
  "profiles":{
    "A":{"volume_A3":80,"bins":[["other",0,100]]},
    "B":{"volume_A3":80,"bins":[["other",-0.008,50],["other",0.008,50]]}}}}
```

The candidate layers have A mole fractions 0.01367 and 0.98633. The
first takes about 60.28% of the moles. The split lowers the modeled
Gibbs energy by about 856 J/mol. An unresolved search leaves the phase
question open. Each bin specifies site type (`other`, `OH-O` or `OH-H`),
charge density in e/Å² and area in Å². These inputs are caller-supplied
and must correspond to the stated neutral alkanols or hydrocarbons.

* For `surface_liquid`, replace `pair` and `x_first` with
  `"mole_fractions":{"A":0.4,"B":0.6}`. It estimates homogeneous
  activities and excess Gibbs energy and enthalpy for two or three
  components. This example gives 4244 J/mol excess enthalpy.
* For `surface_cloud`, replace `T_K` with `"bracket_K":[160,600]`.
  The numerical onset here is about 442.42 K.
* For `surface_entropy`, replace `x_first` with `calorimetry`, a list
  of one to 128 records like `{"x_first":0.4,"excess_H_J_mol":[3000,3100]}`
  at one temperature and pressure. An incompatible result includes the
  strongest chord. One compatible sample cannot establish stability.
* For `liquid_entropy`, supply the same calorimetry, pair and bath.
  Omit `profiles` for ideal mixing entropy. To test a group model,
  supply both `counts` and `parameters` as in `liquid_cloud`.


### Try phase selection

In the synthetic `surface_split` request above, change the operation to
`surface_equilibrium` and add `"pure_pressure_Pa":{"A":3000,"B":2000}`
to the inputs. The refined liquid mole fractions of A are about 0.01433
and 0.98567. The total mixing heat is 272.31 J/mol and the vapor mole
fraction of A is 0.6. Omitting the pure pressures skips the vapor readout.
The supplied pressure identifies the liquid bath. The ideal vapor result
estimates bubble pressure under the assumption that liquid activities
change negligibly with pressure. The calculation uses NumPy, and SciPy
when resolving a split. The search compares 256 and 512 grid intervals
with additional points near the feed and pure limits. A narrow split
can still fall between samples.

To test the heat implication independently, send the following synthetic
request to `thermal.py`. The middle reading exceeds the line between the
other two by 100 J/mol. Widening all three intervals by 50 J/mol permits
a horizontal line. The operation returns zero-based indices for the
feeds it used. Fewer than two retained readings give `insufficient`.

```json
{"operation":"tie_heat","inputs":{
  "pair":["A","B"],"T_K":298,"pressure_Pa":100000,"tie_x_first":[0.1,0.9],
  "calorimetry":[{"x_first":[0.25,0.25],"excess_H_J_mol":[100,100]},
                 {"x_first":[0.5,0.5],"excess_H_J_mol":[200,200]},
                 {"x_first":[0.75,0.75],"excess_H_J_mol":[100,100]}]}}
```

### Try the pressure calculations

All examples are synthetic. Give pressure in Pa, density intervals
in kg/m³ and heat capacities in J/mol/K. Each isobar lists cold, middle
and hot density bands in that order. The first request should give a
Gibbs change of 200 J/mol and zero heat-capacity change.

```json
{"operation":"pressure_calorimetry","inputs":{
  "pair":["A","B"],"molar_mass_g_mol":{"A":60,"B":80},"x_first":0.5,"T_K":[290,300,310],
  "isobars":[{"pressure_Pa":1000000,"density_kg_m3":[[700,700],[700,700],[700,700]]},
             {"pressure_Pa":3000000,"density_kg_m3":[[700,700],[700,700],[700,700]]}]}}
```

The same constant volumes with a 2 J/mol/K drop at each temperature
require an excursion beyond the sampled range of the scaled changes.
The nominal minimum is 1.935 J/mol/K.

```json
{"operation":"calorimetry_average","inputs":{
  "pair":["A","B"],"molar_mass_g_mol":{"A":60,"B":80},"x_first":0.5,"T_K":[290,300,310],
  "isobars":[{"pressure_Pa":1000000,"density_kg_m3":[[700,700],[700,700],[700,700]]},
             {"pressure_Pa":3000000,"density_kg_m3":[[700,700],[700,700],[700,700]]}],
  "initial_Cp_J_mol_K":[[150,150],[150,150],[150,150]],
  "final_Cp_J_mol_K":[[148,148],[148,148],[148,148]]}}
```

Here independent density changes can reproduce the observed Cp shift.
A common additive offset preserves the temperature-independent density.
`max_shift_J_mol_K` is a conservative derivative bound. A null
`independent_fraction` means even the full independent bands fail.

```json
{"operation":"pressure_closure","inputs":{
  "pair":["A","B"],"molar_mass_g_mol":{"A":60,"B":80},"x_first":0.5,"T_K":[290,300,310],
  "isobars":[{"pressure_Pa":1000000,"density_kg_m3":[[699,701],[699,701],[699,701]]},
             {"pressure_Pa":3000000,"density_kg_m3":[[699,701],[699,701],[699,701]]}],
  "calorimetry":[{"pressure_Pa":1000000,"Cp_J_mol_K":150},{"pressure_Pa":3000000,"Cp_J_mol_K":149}]}}
```

The mixture example returns 147.5 from the pure changes and zero excess
correction. Omit `pure_Cp_J_mol_K` to get the full volume estimate of
150 at every subsequent pressure. With pure data only the specified
target pressures are returned. Output intervals vary density alone.

```json
{"operation":"mixture_calorimetry","inputs":{
  "pair":["A","B"],"molar_mass_g_mol":{"A":60,"B":80},"x_first":0.25,"T_K":[290,300,310],
  "initial_Cp_J_mol_K":150,"pure_Cp_J_mol_K":[{"pressure_Pa":1000000,"values":{"A":100,"B":160}},
    {"pressure_Pa":3000000,"values":{"A":99,"B":157}}],
  "profiles":[{"x_first":0,"isobars":[
    {"pressure_Pa":1000000,"density_kg_m3":[[800,800],[800,800],[800,800]]},
    {"pressure_Pa":3000000,"density_kg_m3":[[810,810],[810,810],[810,810]]}]},
    {"x_first":0.5,"isobars":[
    {"pressure_Pa":1000000,"density_kg_m3":[[700,700],[700,700],[700,700]]},
    {"pressure_Pa":3000000,"density_kg_m3":[[710,710],[710,710],[710,710]]}]},
    {"x_first":1,"isobars":[
    {"pressure_Pa":1000000,"density_kg_m3":[[600,600],[600,600],[600,600]]},
    {"pressure_Pa":3000000,"density_kg_m3":[[610,610],[610,610],[610,610]]}]}]}}
```

This request needs only interior densities. The center molar volume is
100 cm³/mol at 300 K and 101 at both neighbors. The anchor volumes
are constant. The resulting contrast is −12 J/mol/K over 2 MPa.
Supply 3 to 64 strictly increasing interior feeds within the span of
2 to 64 density profiles. The first and last feeds define the chord.

```json
{"operation":"pressure_contrasts","inputs":{
  "pair":["A","B"],"molar_mass_g_mol":{"A":101,"B":101},"T_K":[290,300,310],
  "feeds":[0.25,0.5,0.75],
  "profiles":[{"x_first":0.25,"isobars":[
    {"pressure_Pa":1000000,"density_kg_m3":[[1010,1010],[1010,1010],[1010,1010]]},
    {"pressure_Pa":3000000,"density_kg_m3":[[1010,1010],[1010,1010],[1010,1010]]}]},
    {"x_first":0.5,"isobars":[
    {"pressure_Pa":1000000,"density_kg_m3":[[1000,1000],[1010,1010],[1000,1000]]},
    {"pressure_Pa":3000000,"density_kg_m3":[[1000,1000],[1010,1010],[1000,1000]]}]},
    {"x_first":0.75,"isobars":[
    {"pressure_Pa":1000000,"density_kg_m3":[[1010,1010],[1010,1010],[1010,1010]]},
    {"pressure_Pa":3000000,"density_kg_m3":[[1010,1010],[1010,1010],[1010,1010]]}]}]}}
```

To search for the most informative measurements, change the operation in
that request to `calorimetry_design` and omit `feeds`. This example gives
one choice and requires per-reading error below 1.5 J/mol/K. The search
accepts 3 to 12 interior profiles at 2 to 8 pressures. It ranks choices
at midpoint densities and independently over the supplied bands. A null
`across_bands` means every density interval permits zero contrast.

To test a different error model use `calorimetry_precision` with that
same design input. Add `"shared_offset_kg_m3": 5`, `"reading_error_kg_m3": 2.51`
and `"Cp_error_J_mol_K": 0.001` to `inputs`. This replaces each band by
its midpoint plus the specified errors. The example still separates.
The `best` design tolerates the largest proven individual density error
at the requested Cp accuracy. `best_Cp` ranks the reverse question.
The `impossible_from_*` limits apply to every choice searched. A null
bound is inconclusive. For twelve readings also supply `adjacent` with
the next `T_K` triplet and its `profiles`. Repeat the last two temperatures
and their density bands exactly. This searches only the two paired
combinations above. Run each triplet separately for single-bath results.

For `calorimetry_recheck`, use the same design input without `feeds`.
The example excludes joint zero. Enter the actual density intervals
for each reading, 3 to 12 interior profiles, 3 to 6 increasing temperatures
and 1 to 8 increasing pressures, up to 120 cells. Keep all temperatures
in one grid. One pressure tests local slopes. Several test the changes
over consecutive pressure trapezoids. Optional `shared_offset_kg_m3`
adds one common error to the bands. Optional `quadrature_error_J_mol_K`
limits integration error per segment and interior knot relative to the
outer chord. Both default to zero. Inspect `absolute_isobars` separately
from `joint_zero`. If `projections` is present, `strict_below_kg_m3`
is a sufficient upper limit on the absolute recovered offset plus its
remaining error. The inequality is strict.

To check how much the answer depends on interpolation, run `calorimetry_envelope` on that
grid with at least two pressures. Omit `quadrature_error_J_mol_K`. The optional shared offset
still applies. Each row covers a fixed interior feed and three consecutive temperatures over
the full pressure span. It reports the change of the triangular average of (T_mid/T) Cp,
relative to the straight chord between the outer feeds.

For a single stable liquid at fixed temperature and composition, V cannot increase with P.
On a segment of width ΔP the integrated volume therefore lies between ΔP times the final
and initial volumes. Apply these bounds separately to the nine isotherms. The signed sum
can increase or decrease. Its distance from the trapezoid is bounded by half the sum of
the rectangle differences weighted by the absolute coefficients. Combine coefficients on
shared readings before varying density. For equal pressure steps the intermediate drops
telescope in the error bound.

For example, take equal molar masses of 100 g/mol, feeds 0.25, 0.50 and 0.75, temperatures
280, 300 and 310 K, and pressures 1, 4 and 5 MPa. Set every density to 1000 kg/m³ except
at the middle feed and temperature, where the three readings are 1000, [900, 1500] and 1250.
Compression limits the middle density to [1000, 1250]. The trapezoid gives [−150, −30] J/mol/K.
The monotone integral gives **[−240, 0] J/mol/K**, so the readings alone do not exclude zero.
The absolute error bound is 90 J/mol/K and is already accounted for in the monotone interval.
Adding it again would count the same uncertainty twice. Temperature and pressure coordinates
are fixed. Phase changes need a different treatment.

#### How precise must the stock assays be?

For `calorimetry_envelope` each `x_first` can be an exact mole fraction or a pair
`[low, high]` strictly inside (0, 1). Different stocks must have disjoint ranges. Reuse
the same stock at every temperature and pressure. A fresh preparation at each point would
need a different calculation. The inverse tests in `calorimetry_recheck` still need fixed
fractions.

For example, change the central assay below to `0.5` and the answer is −6 J/mol/K.
With the stated range it is **[−28.8, 16.8] J/mol/K**. The isotherms here are flat, so the
uncertainty comes entirely from composition. Pass this request to `thermal.py -` on standard input.

```json
{"operation":"calorimetry_envelope","inputs":{
  "pair":["A","B"],"molar_mass_g_mol":{"A":40,"B":120},"T_K":[290,300,310],
  "profiles":[{"x_first":0.25,"isobars":[
    {"pressure_Pa":1000000,"density_kg_m3":[[1000,1000],[1000,1000],[1000,1000]]},
    {"pressure_Pa":2000000,"density_kg_m3":[[1000,1000],[1000,1000],[1000,1000]]}]},
    {"x_first":[0.45,0.55],"isobars":[
    {"pressure_Pa":1000000,"density_kg_m3":[[1000,1000],[1250,1250],[1000,1000]]},
    {"pressure_Pa":2000000,"density_kg_m3":[[1000,1000],[1250,1250],[1000,1000]]}]},
    {"x_first":0.75,"isobars":[
    {"pressure_Pa":1000000,"density_kg_m3":[[1000,1000],[2000,2000],[1000,1000]]},
    {"pressure_Pa":2000000,"density_kg_m3":[[1000,1000],[2000,2000],[1000,1000]]}]}]}}
```

Each window uses the actual fractions a < x < b in both the molar masses and the chord.
For fixed density histories, multiplying the contrast by b−a makes it affine in each
fraction separately. Since b−a stays positive, each direction is monotone or constant.
Testing the eight corners covers the whole box. Bounds apply to each window separately.
Different rows can reach their limits at different assays. See the
[1-butanol and 1-hexene comparison](../../rigor/DENSITY_LINEAGE.md#what-a-new-comparison-must-control)
for a case where uncertainty between pressures is decisive.

#### When is a calibration offset shared?

In `calorimetry_envelope`, `shared_offset_kg_m3` is the maximum absolute offset in addition to
the supplied density bands. Set `offset_scope` in `inputs` to match how the instrument was
calibrated. Each group can have a different offset within the limit. This describes possible
errors without assigning them probabilities.

| `offset_scope` | Readings that share an offset |
| --- | --- |
| `global` (default) | The entire panel |
| `feed` | All readings on one stock |
| `state` | Every stock at one temperature and pressure |
| `feed_temperature` | One stock at one temperature over all pressures |
| `reading` | None. Each reading has its own offset. |

For `state`, a single sequence of shifts must allow every stock to compress. For example,
if one stock requires the shift to rise by 2 kg/m³ between the first two pressures and
another requires the same rise between the next two, ±1 kg/m³ fails. The sequence −2, 0, +2
fits both constraints at the ±2 limit. The calculator checks all pressure pairs. It then
bounds each window conservatively, so the reported endpoints need not be attainable.

Try the preceding example with both molar masses set to 100 g/mol, central fraction 0.5,
and every density 1000 kg/m³ except for the central stock at 300 K, where both densities
are 1001. Add `"shared_offset_kg_m3":0.65` and `"offset_scope":"state"` to `inputs`.
With straight lines the interval is [−0.601, −0.598] J/mol/K. With compression alone it
is [−2.159, +0.960] J/mol/K. The change of sign is possible even on smooth curves.
Take offsets −0.65 and +0.65 at the two pressures. For fractional pressure u, interpolate
each volume drop by 0.1u + 0.9u³ or its reflection 0.1u + 0.9(1−(1−u)³). Apply the first
to positive terms of the contrast and the second to negative terms for +0.102 J/mol/K.
Reversing them gives −1.301 J/mol/K. A single offset for the whole run excludes zero here.

#### Testing a proposed pair of liquid phases

The first phase test is unresolved because the three volumes obey the
lever rule. The second excludes the proposed tie under the specified
volume and gas bounds. Witness indices start at zero.

```json
{"operation":"tie_volume","inputs":{
  "pair":["A","B"],"molar_mass_g_mol":{"A":40,"B":80},"tie_x_first":[0,1],"T_K":300,
  "pressure_Pa":100000,"samples":[{"x_first":[0,0],"density_kg_m3":[1000,1000]},
    {"x_first":[0.5,0.5],"density_kg_m3":[1200,1200]},
    {"x_first":[1,1],"density_kg_m3":[2000,2000]}]}}
```

```json
{"operation":"tie_compression","inputs":{
  "pair":["A","B"],"T_K":300,"pressure_Pa":2000000,"tie_x_first":[0.1,0.9],
  "volume_span_cm3_mol":100,"log_correction_span":0.1,
  "vapor":[{"x_first":[0.75,0.75],"y_first":[0.8,0.8],"pressure_Pa":[1000000,1000000]},
           {"x_first":[0.5,0.5],"y_first":[0.2,0.2],"pressure_Pa":[4000000,4000000]}]}}
```

### Try the vapor checks

These synthetic requests use mole fractions of the first component.
`tie_vapor` returns indices starting at zero. The optional anchor restricts
the width search. The example needs 0.01 more half-width in y for a common
vapor. Touching x intervals at a tie endpoint stay undecided.

```json
{"operation":"tie_vapor","inputs":{
  "pair":["A","B"],"T_K":300,"tie_x_first":[0.2,0.8],"anchor":0.5,
  "vapor":[{"x_first":[0.3,0.31],"pressure_Pa":[950,1000],"y_first":[0.4,0.42]},
           {"x_first":[0.6,0.61],"pressure_Pa":[980,1010],"y_first":[0.44,0.46]}]}}
```

For `tie_drift`, supply ranges over the entire temperature path and the
maximum total change in the log vapor ratio correction. Include only feeds
on one tie. Optional [profiles](#try-a-surface-split) add the limit on its
minimum width.

```json
{"operation":"tie_drift","inputs":{
  "pair":["A","B"],"T_K":[299,301],"y_first":[[0.4,0.42],[0.44,0.46]],
  "pure_pressure_Pa":{"A":[2000,2010],"B":[1500,1510]},"log_correction_span":0}}
```

For `vapor_reference_ceiling`, give point forecasts and acceptable bands at
each composition. These two rows permit at most one hit under shared scaling.

```json
{"operation":"vapor_reference_ceiling","inputs":{
  "pair":["A","B"],"T_K":300,"vapor":[
    {"predicted_pressure_Pa":2000,"predicted_y_first":0.5,"pressure_Pa":[1900,2100],"y_first":[0.4,0.45]},
    {"predicted_pressure_Pa":2000,"predicted_y_first":0.5,"pressure_Pa":[1900,2100],"y_first":[0.5,0.55]}]}}
```

### Try the heat capacity calculation

Change the [synthetic split request](#try-a-surface-split) to
`"operation":"surface_response"` and keep its original inputs. The
uniform branch gives −6.129 J/mol/K. The two-liquid result gives
7.228 J/mol/K including 7.768 J/mol/K from phase motion. The latter
is added to the share-weighted capacities of the two layers. The
operation refuses unresolved contacts, nonpositive selected curvature
or a phase-count change at T ± 0.002 K. A narrower transition could
escape that numerical check.

To test a forecast against absolute Cp intervals, use the following
synthetic panel. The excess predictions explain all three measurements
with the supplied pure values. Absolute capacity inside the proposed
tie would need an extra 3 J/mol/K of half-width to admit any line.
Only feeds strictly inside the proposed tie enter that separate check.

```json
{"operation":"capacity_shape","inputs":{
  "pair":["A","B"],"T_K":300,"pressure_Pa":100000,"tie_x_first":[0.1,0.9],
  "pure_Cp_J_mol_K":{"A":[120,120],"B":[80,80]},
  "calorimetry":[{"x_first":0.25,"Cp_J_mol_K":[90,90],"excess_Cp_J_mol_K":0},
                 {"x_first":0.5,"Cp_J_mol_K":[106,106],"excess_Cp_J_mol_K":6},
                 {"x_first":0.75,"Cp_J_mol_K":[110,110],"excess_Cp_J_mol_K":0}]}}
```

### Test a heat reading against a vapor measurement

Run each synthetic request below with `python3 -IB "$B/thermal.py" -`
on standard input. Intervals include both endpoints. Pressures are
absolute Pa and compositions are mole fractions of the first species.
In this ideal example the pressure is 1250 Pa and the two partial
pressures are 500 and 750 Pa. The entropy interval collapses to about
4.676 J/mol/K. The calorimetry can also use a different composition.

```json
{"operation":"vapor_entropy","inputs":{
  "pair":["A","B"],"T_K":310,"pressure_Pa":101325,
  "pure_pressure_Pa":{"A":[2000,2000],"B":[1000,1000]},
  "vapor":[{"x_first":[0.25,0.25],"y_first":[0.4,0.4],"pressure_Pa":[1250,1250],
            "ln_correction":{"A":[0,0],"B":[0,0]}}],
  "calorimetry":[{"x_first":[0.25,0.25],"excess_H_J_mol":[0,0]}]}}
```

To calculate δ instead of supplying it, give the second virial
coefficients Bᵢᵢ and B₁₂ at the bath temperature, plus volume bounds
covering each pressure path. Use cm³/mol for all of these inputs.
With j the other species, the gas contribution to RTδᵢ is
(P − Pᵢˢᵃᵗ) Bᵢᵢ + P yⱼ² (2 B₁₂ − Bᵢᵢ − Bⱼⱼ). This follows from
differentiating nP Σᵢⱼ yᵢ yⱼ Bᵢⱼ with respect to nᵢ at fixed T and P,
then subtracting the pure saturated vapor contribution. See the
[binary virial expansion](https://srdata.nist.gov/solubility/IUPAC/SDS-10/SDS-10.pdf#page=22).
Liquid transfer adds (Pᵢˢᵃᵗ − P₀) Vᵢ + (P₀ − P) V̄ᵢ.
The calculator evaluates the extrema at interval corners, including
both pressure directions, then propagates each correction as a separate
interval. Ignoring dependence at this last step can widen the result.

This synthetic request gives log corrections about +0.011114 and
−0.002073. The dilute-gas screen refuses any |BP/RT| above 0.1 at a
relevant vapor pressure. This numerical cutoff cannot bound missing
higher terms. We lack an independently checked set of all coefficients
and volumes at 323.15 K for the historical samples, so none of these
synthetic values enter either study.

```json
{"operation":"vapor_entropy","inputs":{
  "pair":["a","b"],"T_K":310,"pressure_Pa":101325,
  "pure_pressure_Pa":{"a":[80000,80000],"b":[40000,40000]},
  "virial":{"pure_B_cm3_mol":{"a":[-400,-400],"b":[-1100,-1100]},
            "cross_B_cm3_mol":[-350,-350],
            "pure_volume_cm3_mol":{"a":[80,80],"b":[100,100]}},
  "vapor":[{"x_first":[0.25,0.25],"y_first":[0.4,0.4],"pressure_Pa":[50000,50000],
            "partial_volume_cm3_mol":{"a":[77,77],"b":[105,105]}}],
  "calorimetry":[{"x_first":[0.25,0.25],"excess_H_J_mol":[0,0]}]}}
```

To test a proposed total entropy directly, use `entropy_chords`. This
example fails at index 1 by 10 J/mol. Changing the second composition
to [0.1,0.3] leaves the comparison unresolved. Supply entropy ranges
across each composition box, including any interior extrema.

```json
{"operation":"entropy_chords","inputs":{
  "pair":["A","B"],"T_K":310,"pressure_Pa":101325,
  "readings":[
    {"x_first":[0.5,0.5],"excess_H_J_mol":[-100,-100],"mixing_S_J_mol_K":[0,0]},
    {"x_first":[0.2,0.2],"excess_H_J_mol":[-30,-30],"mixing_S_J_mol_K":[0,0]}]}}
```


## Replay

Use a fresh private directory on the build SSD. Keep the inputs and projections outside Git.
The reader uses `pdftotext -layout`. Place the following files under `quarantine/`.

- `project` needs `j.tca.2006.03.011.json`, `unifac.html` and `dortmund.html` from the
  [earlier replay](LIPID.md#replay-the-temperature-dependent-calculations).
- `score` adds the linked IUPAC `SDS-59.pdf`.
- `audit` additionally reads `59_ID.html` for each ID in `PANEL` using the
  [record URL pattern](https://srdata.nist.gov/solubility/sol_detail.aspx?sysID=59_98).
  The digest excludes the changing web form state and covers the record through the error notes.
- `compare` needs only the PDF and Cui's `je800628a.json`.
- `direct` needs the `score` and `compare` inputs and a local transcription named
  `S0036024408080037.tsv`. Copy the first and last rows of Dyshin Table 1, x then m,
  separated by one tab. Preserve printed trailing zeros, with no header and one LF
  after each row. The digest binds this transcription, not the article PDF.

```sh
mkdir blind
python3 -IB "$B/solvent_bath.py" project >blind/input.json
(cd blind && python3 -IB "$B/solvent_bath.py" predict <input.json >forecast.json)
shasum -a 256 blind/*.json
python3 -IB "$B/solvent_bath.py" score
python3 -IB "$B/solvent_bath.py" audit
python3 -IB "$B/solvent_bath.py" compare
python3 -IB "$B/solvent_bath.py" direct
```

### Replay the solvent blends

Use new private directories. Put source files in each directory's `quarantine/`.
For transcriptions use ASCII, tab-separated fields, no header and one LF per row.
Keep the original printed precision, including trailing zeros. Use the same
`unifac.html` and `dortmund.html` as above in all three cases.

* Hongo uses `hongo-pure.tsv` from Table 1, lowercase name then vapor pressure
  in kPa to three decimals for ethanol, hexane, heptane and octane in order.
  The scoring steps add `hongo.tsv` from Tables 4–6 in table order and increasing
  ethanol fraction. Prefix each row with the lowercase alkane name, then copy
  x₁, p₁, p₂, y₁, γ₁ and γ₂ in that order, pressures in kPa.
* Dyshin uses `dyshin.tsv`, all five rows of Table 1 in order, x then m.
  Add `SDS-59.pdf` and `j.tca.2006.03.011.json` from the bath replay.
* Shayanfar uses ThermoML JSON files `je7005049.json`, `je2011314.json` and
  `j.fluid.2013.06.021.json` from the three links above, plus
  `j.tca.2006.03.011.json` and `dyshin-density.tsv`. For each neat solvent in
  Dyshin Table 2, ethanol first, copy zero molality, neat density, saturation
  molality and saturated density (mol/kg and g/cm³). The projection reads
  neat-solvent values and mixture conditions. The score checks both forecast
  hashes before using any ternary concentrations.
* For the solvent-only comparison and solvent exchange check, add
  [`SDS-56.pdf`](https://iupac.github.io/SolubilityDataSeries/volumes/SDS-56.pdf)
  to the Shayanfar inputs. The reader uses `pdftotext -layout`.

```sh
# Hongo
mkdir vapor
python3 -IB "$B/solvent_blend.py" project >vapor/input.json
(cd vapor && python3 -IB "$B/solvent_blend.py" predict <input.json >forecast.json)
python3 -IB "$B/solvent_blend.py" score
python3 -IB "$B/solvent_blend.py" plateau

# Dyshin
python3 -IB "$B/solvent_blend.py" saturation

# Shayanfar
mkdir challenge
python3 -IB "$B/solvent_challenge.py" project >challenge/input.json
(cd challenge && python3 -IB "$B/solvent_challenge.py" predict <input.json >forecast.json)
(cd challenge && python3 -IB "$B/solvent_challenge.py" split <input.json >split.json)
python3 -IB "$B/solvent_challenge.py" score
python3 -IB "$B/solvent_challenge.py" carrier
```

### Replay the liquid layers

Use a new private directory with `quarantine/unifac.html`, `quarantine/dortmund.html`,
the Dechambre ThermoML JSON as `quarantine/j.fluid.2013.10.048.json` and the
[LLE interactions](https://raw.githubusercontent.com/CalebBell/thermo/master/thermo/Phase%20Change/UNIFAC%20LLE%20interaction%20parameters.tsv)
as `quarantine/lle.tsv`. The transfer step uses the three parameter files and
the Shayanfar score inputs above. `score` checks both projections and both
forecast hashes before scoring. The other three commands use exposed data.

```sh
mkdir layers
python3 -IB "$B/solvent_ties.py" project >layers/primary.json
python3 -IB "$B/solvent_ties.py" contrast >layers/secondary.json
(cd layers && python3 -IB "$B/solvent_ties.py" predict <primary.json >primary-forecast.json)
(cd layers && python3 -IB "$B/solvent_ties.py" predict <secondary.json >secondary-forecast.json)
python3 -IB "$B/solvent_ties.py" score
python3 -IB "$B/solvent_ties.py" diagnostic
python3 -IB "$B/solvent_ties.py" consistency
python3 -IB "$B/solvent_ties.py" transfer
```

For the separate four-coordinate sensitivity, add `quarantine/dechambre-ur.tsv`.
Transcribe footnote a from Tables 1, 3 and 4 in order. Each line is the
table number and four relative uncertainties in printed order (alkane
then aromatic in phase 1, then the same in phase 2). Preserve all three
decimals. Use ASCII tabs, no header and one LF per line. The digest
covers the transcription. Run `python3 -IB "$B/solvent_ties.py" uncertainty`.

### Replay the cloud temperatures

Use a new private directory with the same three parameter files as for
the liquid layers and [Trejo's ThermoML JSON](https://trc.nist.gov/ThermoML/10.1021/je0505321.json)
at `quarantine/je0505321.json`. The shape diagnostic uses exposed readings.

```sh
mkdir blind
python3 -IB "$B/solvent_cloud.py" project >blind/input.json
(cd blind && python3 -IB "$B/solvent_cloud.py" predict <input.json >forecast.json)
shasum -a 256 blind/*.json
python3 -IB "$B/solvent_cloud.py" score
python3 -IB "$B/solvent_cloud.py" shape
```

### Replay the charge surfaces

Use the three parameter files from the cloud replay. Add the following
to the private `quarantine/` directory and keep all projections outside
Git. These calculations use NumPy. `diagnostic` also needs
`je0505321.json` and `j.fluid.2013.10.048.json` from the preceding replays.

* [LVPP HF_TZVP.zip, release 20.06](https://github.com/lvpp/sigma/releases/download/20.06/HF_TZVP.zip)
* [j.jct.2014.05.020.json](https://trc.nist.gov/ThermoML/10.1016/j.jct.2014.05.020.json)
* [je020149l.json](https://trc.nist.gov/ThermoML/10.1021/je020149l.json)
* [j.fluid.2014.10.013.json](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.10.013.json)

```sh
mkdir blind
python3 -IB "$B/solvent_contact.py" project >blind/input.json
(cd blind && python3 -IB "$B/solvent_contact.py" predict <input.json >forecast.json)
shasum -a 256 blind/*.json
python3 -IB "$B/solvent_contact.py" score
python3 -IB "$B/solvent_contact.py" diagnostic
```


### Replay the vapor experiments

Use the private charge surface inputs above. Save these files under
`quarantine/` with the displayed filenames.

* [j.jct.2012.11.005.json](https://trc.nist.gov/ThermoML/10.1016/j.jct.2012.11.005.json)
* [C110827.html](https://webbook.nist.gov/cgi/cbook.cgi?ID=C110827&Mask=4) and [C64175.html](https://webbook.nist.gov/cgi/cbook.cgi?ID=C64175&Mask=4), in bar and kelvin
* [c4fd1b0d.pdf](https://researchspace.ukzn.ac.za/server/api/core/bitstreams/c4fd1b0d-820c-4526-bd5f-f2183e4ce43f/content) for the replication with `pdftotext`

The projections and forecasts are checked separately against the hashes in
[solvent_vapor.py](solvent_vapor.py). The second projection reads the
coordinate column from the digest-checked thesis. We checked the extracted
table against the scan after the forecast. Neither prediction command
requires the experimental archive in its working directory.

```sh
mkdir vapor
python3 -IB "$B/solvent_vapor.py" project >vapor/first.json
python3 -IB "$B/solvent_vapor.py" second-inputs >vapor/second.json
(cd vapor && python3 -IB "$B/solvent_vapor.py" predict <first.json >first.out)
(cd vapor && python3 -IB "$B/solvent_vapor.py" predict <second.json >second.out)
shasum -a 256 vapor/*
python3 -IB "$B/solvent_vapor.py" score
python3 -IB "$B/solvent_vapor.py" replication
python3 -IB "$B/solvent_vapor.py" entropy
python3 -IB "$B/solvent_vapor.py" chords
python3 -IB "$B/solvent_vapor.py" equilibrium
```

`entropy` compares the first vapor panel with Lien's set 9.
`chords` uses only the earlier charge surface inputs. It reruns
all five heat panels, including the benzene control. `equilibrium`
uses the five heat panels and both vapor tables, including the thesis.
It checks separate homogeneous and phase-selected predictions, vapor
plateaus and the linear heat constraint. This comparison needs SciPy.


### Replay the pressure calculations

Use a fresh private directory with the pinned
[ThermoML file](https://trc.nist.gov/ThermoML/10.1016/j.jct.2012.07.018.json)
in `quarantine/j.jct.2012.07.018.json`. Only the exposed diagnostic
also needs the [vapor test inputs](#replay-the-31315-k-vapor-test),
NumPy, SciPy and `pdftotext`. Compare both input and output hashes with
[solvent_density.py](solvent_density.py). The score commands recompute
both locks for the selected experiment.

```sh
mkdir density
python3 -IB "$B/solvent_density.py" project >density/input.json
python3 -IB "$B/solvent_density.py" second-inputs >density/second.json
(cd density && python3 -IB "$B/solvent_density.py" predict <input.json >first.out)
(cd density && python3 -IB "$B/solvent_density.py" second-predict <second.json >second.out)
shasum -a 256 density/*
python3 -IB "$B/solvent_density.py" score
python3 -IB "$B/solvent_density.py" second-score
python3 -IB "$B/solvent_density.py" diagnostic
```

For the different-publication test put
[j.jct.2011.08.012.json](https://trc.nist.gov/ThermoML/10.1016/j.jct.2011.08.012.json)
in `quarantine/` and compare the hashes with [solvent_compression.py](solvent_compression.py).

```sh
mkdir compression
python3 -IB "$B/solvent_compression.py" project >compression/input.json
(cd compression && python3 -IB "$B/solvent_compression.py" predict <input.json >forecast.json)
shasum -a 256 compression/*.json
python3 -IB "$B/solvent_compression.py" score
```

With both preceding archives present, run `python3 -IB "$B/solvent_affine.py"`
to reproduce the post-reveal ceilings. Keys 8, 10 and 12 identify the original
mixture tables. Temperature keys identify the replication.

For the contrast study place
[j.jct.2014.01.020.json](https://trc.nist.gov/ThermoML/10.1016/j.jct.2014.01.020.json)
and [je301301j.json](https://trc.nist.gov/ThermoML/10.1021/je301301j.json)
in the private `quarantine/` directory. Compare the hashes against
[solvent_curvature.py](solvent_curvature.py). The prediction step runs
from the projection alone. Score verifies both locks before using Cp.

```sh
mkdir curvature
python3 -IB "$B/solvent_curvature.py" project >curvature/input.json
(cd curvature && python3 -IB "$B/solvent_curvature.py" predict <input.json >forecast.json)
(cd curvature && python3 -IB "$B/solvent_resolution.py" design <input.json >design.json)
(cd curvature && python3 -IB "$B/solvent_resolution.py" precision <input.json >precision.json)
shasum -a 256 curvature/*.json
python3 -IB "$B/solvent_curvature.py" score
python3 -IB "$B/solvent_resolution.py"
python3 -IB "$B/solvent_resolution.py" screen | cmp - curvature/design.json
python3 -IB "$B/solvent_resolution.py" calibration | cmp - curvature/precision.json
(cd curvature && python3 -IB "$B/solvent_recheck.py" projected <input.json >recheck.json)
python3 -IB "$B/solvent_recheck.py"
```

The projected recheck reads only the locked density projection.
The full replay repeats it and adds `extended_isobar_survey` from the
same two source archives. Both are post-reveal diagnostics. The
original prediction, measurement choices and scores stay frozen.

For the separate coordinate audit, put the
[Valladolid dissertation](https://uvadoc.uva.es/server/api/core/bitstreams/8d9e8f1b-7866-4d66-b7b1-cb5b1cc3fdae/content)
in the private directory as `quarantine/Tesis1601-191120.pdf` alongside
`je301301j.json`. Run `python3 -IB "$B/solvent_coordinates.py"` with
`pdftotext` available. The replay checks both source hashes and reads
Tables 3.26 and 3.27 from PDF pages 92, 93 and 96.

### Replay the 313.15 K vapor test

In a private directory put [63ba1e3b.pdf](https://researchspace.ukzn.ac.za/server/api/core/bitstreams/63ba1e3b-98ad-4d0d-bb0c-a0207aad3049/content),
`C110827.html`, `C64175.html`, `unifac.html`, `dortmund.html` and
`HF_TZVP.zip` under `quarantine/`. The exposed diagnostic also needs
`j.jct.2012.11.005.json` and `lle.tsv` from the earlier vapor replay.
Use NumPy, SciPy and `pdftotext`. Compare both digests with the constants
in [solvent_phase.py](solvent_phase.py).

```sh
mkdir phase
python3 -IB "$B/solvent_phase.py" project >phase/input.json
(cd phase && python3 -IB "$B/solvent_phase.py" predict <input.json >forecast.json)
shasum -a 256 phase/*.json
python3 -IB "$B/solvent_phase.py" score
python3 -IB "$B/solvent_phase.py" diagnostic
```

### Replay the heat capacity experiment

Keep [j.jct.2012.07.018.json](https://trc.nist.gov/ThermoML/10.1016/j.jct.2012.07.018.json)
and the LVPP `HF_TZVP.zip` file under `quarantine/`. The calculator needs
NumPy and SciPy. Both commands check the input and forecast hashes
recorded in [solvent_capacity.py](solvent_capacity.py). The diagnostic
also recalculates the four earlier split energies from the same archive.

```sh
mkdir capacity
python3 -IB "$B/solvent_capacity.py" project >capacity/input.json
(cd capacity && python3 -IB "$B/solvent_capacity.py" predict <input.json >forecast.json)
shasum -a 256 capacity/*.json
python3 -IB "$B/solvent_capacity.py" score
python3 -IB "$B/solvent_capacity.py" diagnostic
```

Replays are exposed. None of these studies grants validation, establishes
the identity of a crystalline phase or supplies a measurement for the corpus.
