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
and [GMHB1808 parameters](https://github.com/lvpp/sigma/tree/master/pars/GMHB1808).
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


Replays are exposed. None of these studies grants validation, establishes
the identity of a crystalline phase or supplies a measurement for the corpus.
