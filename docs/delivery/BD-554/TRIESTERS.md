# What melts last in a triglyceride blend?

**Estimated, retrospective, no grants.** The two-reference temperature model passed the pooled comparison.
Its ideal-liquid calculation put 87 of 109 liquidus temperatures within 3 K. Original UNIFAC raised that to
96 using the same pure inputs. The group model still missed 11 crystal identities and one temperature by
8.75 K. A [common bath](#one-common-bath) rules out the proposed opposite-crystal test under the chosen
assumptions. A more useful comparison asks whether any solid remains in 27% 1-dodecanol by mass in triolein.

## What was hidden

The [triolein paper](https://doi.org/10.1016/j.fluid.2015.06.015) and
[trilaurin paper](https://doi.org/10.1016/j.fluid.2016.04.008) share the same four authors.
Each reports six binaries, three straight-chain acids and three alcohols. They span even C10–C14 and C14–C18
respectively. Two C14 compounds recur. These are 12 systems, ten distinct target structures and one author
group. Points along a curve are correlated. The reference library includes a later study, so this is a
transfer across articles, with no chronological holdout or independent custody.

Bead `fc-bd-001-t0w3r` records the protocol in comment 1258, input and forecast hashes in 1259, scoring
code hash in 1260 and first results in 1261. The analyst used article metadata, identities, compositions,
method and pressure information, and the triglyceride's pure measurements. The mask omitted mixture
temperatures, crystal assignments and the acid or alcohol's pure results from the new papers. The initial
forecast ran in a separate directory with only the projection as data. Replay strips the responses and
phase labels, reverses the record order, and checks for an identical projection and forecast. This cannot
prove absence of prior knowledge. The original 54 notebook freezes are a separate collection.

Each job excludes its target from the [2014](https://doi.org/10.1016/j.fluid.2014.01.004) and
[2019](https://doi.org/10.1016/j.fluid.2019.05.020) reference library. The four other same-family
homologs supply an affine estimate of fusion enthalpy. The primary arm uses the existing
[damped reciprocal-gap model](../../lab-notebook/thermal-memory/extension/CRYSTAL.md) with the two nearest
melting references. Ties favor the shorter chain. A target can be a reference in another job. The
triglyceride has a supplied pure card in every arm. The projection takes the median of each partner's
reported normal melting points and molar fusion heats. For trilaurin the two melting entries span 0.34 K
and the three heat entries span 3.81 kJ/mol. The medians need not describe one specimen.

## Locked comparison

Use one liquid, separate pure crystals and constant fusion heats, neglecting pressure shifts between normal
melting and the 94.6 kPa mixture data. At saturation of solid `i`, the assumed balance is
`H_i (1 - T/Tm_i) + RT ln(x_i γ_i) = 0`. The higher saturation temperature gives the liquidus.
The crossing of the two branches gives the eutectic. Ideal uses `γ_i = 1`. The alternative uses
[original UNIFAC](https://www.ddbst.com/published-parameters-unifac.html) and checks the liquid chemical
potentials against a sampled Gibbs surface. Neither the homolog rules nor UNIFAC are ab initio.

The primary arm had to beat nearest-copy mean absolute error (MAE) separately on interior liquidus and
eutectic temperatures, with MAE at most 3 K, at least 75% within 3 K and complete coverage. All eight arms
returned every prediction. Exclude 24 pure endpoints from the mixture scores. The table reports errors in K
and counts within 3 K. Each article column gives liquidus / eutectic MAE.

| Method | Liquidus MAE | Within / 109 | Worst | Eutectic MAE | Within / 12 | Worst | Triolein | Trilaurin |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Copy nearest heat and temperature | 8.757 | 30 | 22.95 | 3.860 | 6 | 12.23 | 12.45 / 1.60 | 5.13 / 6.13 |
| Affine H/S | 2.209 | 84 | 11.46 | 1.791 | 11 | 11.16 | 2.84 / 2.31 | 1.59 / 1.27 |
| One melting reference | 2.215 | 81 | 10.58 | 1.440 | 10 | 3.64 | 2.85 / 1.04 | 1.59 / 1.84 |
| **Primary, two references** | **1.957** | **87** | 10.58 | **1.261** | **11** | 3.75 | 2.54 / 1.04 | 1.39 / 1.48 |
| Two references with UNIFAC | 1.502 | 96 | 8.75 | 0.826 | 12 | 1.35 | 2.00 / 0.61 | 1.02 / 1.04 |
| Older target temperature | 1.974 | 86 | 10.58 | 1.348 | 11 | 4.38 | 2.60 / 1.13 | 1.35 / 1.56 |
| Older target heat | 2.027 | 86 | 10.58 | 1.194 | 12 | 2.67 | 2.71 / 0.93 | 1.36 / 1.46 |
| Both older target properties | 2.044 | 87 | 10.58 | 1.284 | 11 | 3.34 | 2.77 / 1.03 | 1.33 / 1.54 |

The final three controls give the ideal model extra target information. None improved pooled liquidus MAE.
The primary passed the **pooled** rule but hit only 38/54 on triolein, below 75%. It hit 49/55 on trilaurin.
Its only eutectic miss was 1-decanol with triolein. The alternative hit 43/54 and 53/55. On myristic acid
with triolein the alternative worsened MAE from 2.76 to 3.25 K.

For pure melting the primary hit 12/12 with MAE 0.552 K, versus 11.892 K for nearest copy, 2.598 K for H/S
and 0.943 K for one reference. Fusion heat mean absolute percentage error was 7.51% versus 21.53% for
nearest copy on ten records. The trilaurin file has no target heat for either C14 compound. The comparison
uses the listed crystal forms, including two alcohol heats labeled Crystal 2. No claim about polymorph
equivalence follows.

## Diagnostics after reveal

* **Identity.** Compare the predicted side of the eutectic with the ThermoML crystal label. The primary
  agreed on 93/109 interior points and UNIFAC on 98/109. The trilaurin authors report partial solid
  solutions for 1-tetradecanol and 1-hexadecanol. A matching label cannot establish pure crystals.
* **Pure inputs.** On the ten pairs with both measurements, replace both target estimates by the same
  paper's pure values. Ideal MAE moved from 2.146 to 1.997 K over 91 points. UNIFAC moved from 1.655 to
  1.462 K with the same 78/91 hits. Its largest error on myristic acid with triolein fell from 8.75 to
  6.84 K. Better target constants alone did not resolve it. Two numerical formulations agreed within
  0.0000001 K on both the older and same-paper card comparisons.
* **Can changing parameters suffice?** For each binary, allow each pure melting point anywhere in
  150–500 K and each fusion heat in 1–500 kJ/mol, shared across its curve. Allow ±0.005 in liquid mole
  fraction. With a ±1 K temperature allowance, seven diagrams fail necessary ideal-liquid conditions
  and five still fail allowing one constant regular-solution interaction. At ±3 K none are excluded.
  These are sensitivity choices. Feasibility does not establish the model. The reported conflicting
  indices count from zero in increasing target mole fraction.
* **Distinguishing experiment.** Compare which pure solid remains just above each model's own eutectic.
  Allow ±0.001 absolute mass fraction in weighing. With the primary cards 11/12 pairs separate. The
  strongest nominal feed, 28.49% 1-decanol by mass in triolein, loses separation with same-paper
  constants. Requiring separation across the primary, older and same-paper target cards leaves 6/10
  complete pairs. At **26.58% 1-decanol by mass**, the ideal model predicts triolein as the remaining
  solid and UNIFAC predicts 1-decanol. At the calculated unrounded set point each predicts at least
  5.94% primary solid by mass under those assumptions. The lever-rule bound concerns the limit from
  above **at two different temperatures**. It gives no common experimental set point.

## One common bath

At 26.58% 1-decanol in triolein, one bath would have to be **above 274.216 K and below 272.456 K**
to leave opposite single crystals across the three input choices. Even perfect temperature control
and allowing any positive amount of solid leave a 1.760 K gap with the same weighing allowance.

For a finite test, assume 94.6 kPa, ±0.001 absolute feed mass fraction, ±0.25 K and a 2% solid mass
threshold. These are design choices. Keep the triglyceride fixed and repeat with each of the three
target cards. Assume equilibrium, a single convex liquid, separate pure crystals, monotone branches
and no other phases. The ten complete binaries each contribute 99 feeds at 1–99% in steps of 1%.

* **Opposite single crystals** failed at all 990 feeds. For each binary and each assignment of crystals
  to models, the calculation also found a feed at which neither crystal had enough temperature range.
  Lowering the first component's fraction can only worsen its solid requirement. Raising it can only
  worsen the second's. This excludes intermediate feeds too, subject to those model assumptions.
* **Liquid versus residual solid** separated at 115/990 feeds. The widest window was 36% 1-decanol in
  triolein at 275.554 K. Its cold end fell 0.576 K below the published upper eutectic bound. A separate
  post-reveal check raised the lower bound to at least that published limit for each pair, then recentered
  the bath. This left 106/990 feeds. The other six binaries had no such window in either calculation.

| Alcohol in triglyceride | Feeds before → after | Best mass % after | Bath (K) | Remaining margin (K) |
|---|---:|---:|---:|---:|
| 1-decanol in triolein | 31 → 24 | 45 | 276.796 | 0.666 |
| 1-dodecanol in triolein | 48 → 48 | 27 | 290.096 | 0.660 |
| 1-tetradecanol in triolein | 11 → 11 | 22 | 301.763 | 0.043 |
| 1-octadecanol in trilaurin | 25 → 23 | 21 | 319.575 | 0.276 |

**First test to try.** At 27% 1-dodecanol by mass in triolein and 290.10 K, the ideal liquid was clear
of the solid boundary in all 27 checks (three pure cards × three feed fractions × three temperatures,
using the centre and both error limits). Direct Gibbs minimization with original UNIFAC gave 4.44–9.69%
solid 1-dodecanol by mass at those points. The cold end clears the published upper eutectic bound by
over 12 K. The decanol alternative gains just 0.006 K of margin and needs the exposed measurement to
choose its new setting. The table uses unrounded midpoints. The 27 checks above use the rounded setting.

For the 91 existing interior compositions, use the original window before the extra published constraint.
At 80 there was no contrast. At six the reported liquidus, last crystal and expanded temperature
uncertainties supported the group model's phase assignment. Five were inconclusive. These are retrospective
inferences at the reported compositions. Neither published curve directly measured the predicted solid
mass at the selected bath. A deciding experiment needs an independently weighed sample, a reversible
boundary approached from both directions and an assay of solid identity and amount. No kinetics,
optical response, new material or independent validation follows.

### How the window is calculated

With unit feed mass, first fraction `w`, weighing error `e` and required solid mass `f`, removing pure
crystal leaves liquid mass `1-f`. For first-component solid, the leanest residual liquid has first fraction
`(w-e-f)/(1-f)`. For second-component solid the limiting fraction is `(w+e)/(1-f)`. Convert to mole
fractions and require the correct side of every relevant eutectic. The cold bound must exceed every
applicable eutectic or, for a fully liquid readout, both endpoint liquidus upper bounds. The hot bound
must stay below every required crystal's limiting liquidus. The margin is half the common open interval
minus the temperature error. A margin of at most 0.0000001 K gives no set point.

## Calculator

`thermal.py` accepts a measured symmetric triglyceride as the partner of a missing straight-chain acid or
alcohol in `mixture`. Use the exact spelling `O=C(OCC(OC(=O)TAIL)COC(=O)TAIL)TAIL` with three identical
tails. The acyl chain including its carbonyl must have 8–20 carbons, saturated or with one explicitly
cis internal double bond. For example, trilaurin uses eleven `C` characters per tail. Supply molar mass
in g/mol, melting temperature in K and fusion heat in J/mol. This does not extend the homolog fit to
triglycerides.

Set `include_crystal` to true for the two-reference comparison. To add the activity calculation, pass
`group_liquid` with `pressure_Pa` and `parameters` in the [group table format](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#calculator).
The selected temperature input is `crystal` when requested and `card` otherwise. Optional
`contrast_mass_fraction_error` compares those two liquid models at the selected pure inputs. Overlapping
switches or inadequate weighing precision refuse only the contrast. The three-card sensitivity check in the
study uses the separate `eutectic_contrast` calculation. Both compare limits at each model's own eutectic.

For a common temperature use `thermal.py request.json` with `operation` set to `phase_contrast`.
Under `inputs` supply `pair`, `counts`, `parameters`, `molar_mass_g_mol` keyed by species, `scenarios`
(each name maps to the two pure `phases` used by `phase_curve` at one shared pressure),
`mass_fractions_first` (1–256 distinct feeds), `mass_fraction_error`, `minimum_solid_mass_fraction` and
`temperature_error_K`. Read `feeds` for bounds and `screens` for counts and best margins. A null solid
in a resolved comparison means fully liquid. A null comparison or set point gives no usable contrast.

For amounts at one temperature use `phase_partition` with the same pair, groups, parameters and molar
masses. Supply one point-valued `phases` map, `mass_fraction_first` and `temperature_K` in place of the
scenarios, grid and tolerances. This minimizes total Gibbs energy and checks the resulting chemical
potentials. See [CommonBath](test_thermal_activity.py) for synthetic requests and the independent ideal
balance check, and [triester_hold.py](triester_hold.py) for building requests from the locked trial.

## Replay

Use a fresh private workspace on the build volume. Keep the ThermoML inputs, parameter table, projected
jobs and individual forecasts outside Git. Python 3.15.0 and SciPy 1.18.1 produced the recorded hashes.
Skip acquisition if the five original files are already in `quarantine/`. Changed source bytes, missing
inputs or numerical drift can prevent exact replay.

```sh
R="$PWD"
B="$R/docs/delivery/BD-554"
W="$(mktemp -d "$BUILD_SSD/scratch/triester.XXXXXXXX")"
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
(
  set -e
  cd "$W"
  mkdir quarantine
  python3 -IB "$R/docs/lab-notebook/pressure/intake.py" \
    10.1016/j.fluid.2014.01.004 10.1016/j.fluid.2019.05.020 \
    10.1016/j.fluid.2015.06.015 10.1016/j.fluid.2016.04.008
  curl -fsSL https://www.ddbst.com/published-parameters-unifac.html -o quarantine/unifac.html
  python3 -IB "$B/triester_trial.py" mask
  mkdir isolated
  cp triester-input.json isolated/
  (cd isolated && python3 -IB "$B/triester_trial.py" forecast)
  python3 -IB "$B/triester_score.py"
  python3 -IB "$B/triester_hold.py"
)
python3 -IB -Werror planning/tools/check_research_suite.py --replay "triester=$W" --replay "triester-hold=$W"
```

The scorer can also start with just the five files. It checks the locked projections, forecasts and older
controls before joining the measured outcomes. If archived files are present under `isolated/` or as
`triester-controls.json`, those bytes must also match. The suite checks the complete replay report including
post-reveal diagnostics. Success means the calculations reproduced. No validation status changes.
