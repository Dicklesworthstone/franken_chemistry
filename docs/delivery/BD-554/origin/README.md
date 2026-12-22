# Do two molecular graphs predict when a gas becomes a liquid?

**Estimated.** Starting from `N#N` and `[H][H]`, the calculation produced two liquid–vapor boundaries
without supplying a measured geometry, boiling point, critical constant or fluid parameter. Neither
molecule cleared the [predeclared three-part screen](PROTOCOL.md). The useful result is that we can
now test the molecular interaction and the fluid approximation separately. Both show discrepancies.

[Replay the calculations](#replay) · [Nitrogen forecast](frozen/N2/forecast.json) ·
[Hydrogen forecast](frozen/H2/forecast.json) · [Physical diagnostics](#where-the-prediction-breaks)
· [Direct test of the liquid](#where-is-the-energy-error)
· [Sparse nitrogen correction](#can-21-poses-predict-the-nitrogen-correction)
· [Emergent densities](#can-we-find-both-densities-without-supplying-either)
· [Temperature predictions](#can-one-temperature-predict-two-more)
· [Larger electronic basis](#what-did-six-reserved-poses-miss)
· [Quantum hydrogen](#does-quantum-rotation-explain-the-hydrogen-error)
· [Nitrogen bond length](#does-the-bond-length-matter)
· [Corrected liquid](#how-do-the-corrected-interactions-change-the-liquid)
· [Fixed pressures](#can-pressure-determine-the-coexistence-temperature)
· [Size and chemical potential](#does-the-prediction-survive-a-larger-volume)
· [Independent phase weights](#can-a-single-box-find-the-relative-phase-weights)
· [Larger box without a phase wall](#does-the-phase-weight-prediction-survive-in-the-larger-box)
· [Time dependence](#how-sensitive-are-the-phase-weights-to-sampling-time)
· [Common activity](#how-does-volume-change-the-width-of-the-transition)
· [Longer warmup](#did-a-longer-warmup-remove-the-drift)
· [Dilute gas](#what-changes-when-three-molecules-share-their-orientations)
· [Pressure from count weights](#can-three-molecules-sharpen-the-pressure-estimate)
· [New vapor trajectories](#does-the-gain-transfer-to-a-larger-gas-sample)
· [Direct hydrogen correlation](#does-the-small-basis-correction-transfer-to-hydrogen)
· [Nine hydrogen poses](#can-nine-poses-predict-the-next-hydrogen-basis)
· [Spin mixtures](#can-the-spin-mixture-explain-the-remaining-error)
· [Long-range failure](#what-happens-beyond-19-å)
· [Direct dissociation test](#can-we-predict-the-interaction-without-density-fitting)
· [Charge conservation](#where-did-the-extra-attraction-come-from)
· [Five-zeta retest](#does-the-fix-survive-the-five-zeta-mp2-calculation)
· [Hydrogen gas and liquid](#how-much-does-the-tail-change-the-gas-and-liquid)
· [Hydrogen at the well](#what-changes-when-the-correlation-basis-grows)
· [Hydrogen bond motion](#what-does-bond-motion-change-in-hydrogen)
· [Basis dependence of vibration](#does-the-bond-correction-survive-a-larger-basis)
· [Angular sensitivity](#can-nine-orientations-settle-the-sign)
· [Twelve new orientations](#what-did-twelve-new-orientations-reveal)
· [A third distance](#does-the-polar-correction-transfer-to-315-å)
· [Cheaper angular means](#can-five-directions-recover-the-mean)
· [Prospective test](#did-five-directions-predict-the-mean-at-348-å)
· [Integrated gas response](#do-the-new-means-change-the-hydrogen-discrepancy)
· [Limits on other shapes](#could-a-different-local-shape-reverse-the-signs)
· [Electronic basis extrapolation](#can-basis-extrapolation-change-the-sign-of-the-hydrogen-gas-correction)
· [Direct 6Z test](#could-we-predict-the-next-hydrogen-correlation-step)
· [Four-electron test](#what-changes-when-all-four-electrons-can-excite)
· [Direct 92-orbital test](#does-the-correction-survive-in-92-orbitals)
· [Two new distances](#can-three-tilt-pairs-predict-the-other-twists)
· [What the five distances miss](#how-much-of-the-gas-change-lies-outside-the-test)
· [Eight hydrogen distances](#what-did-the-expanded-hydrogen-grid-change)
· [Quantum paths across distance bands](#does-motion-change-which-distances-matter)
· [Choosing the next hydrogen distance](#where-could-one-new-distance-distinguish-the-curves)
· [Whole-molecule exchange](#can-exchange-of-whole-molecules-explain-the-discrepancy)

## Can pressure determine the coexistence temperature?

**Yes in this finite nitrogen model.** The two predicted temperatures put the simulated
pressure within 0.27% of the request. Predicted enthalpy gaps were within 0.62%.
The earlier approximation missed the pressures by 21–39% at the same temperatures.

| Target (MPa) | Predicted T (K) | Simulated P (MPa) | Predicted ΔH (kJ/mol) | Simulated ΔH (kJ/mol) |
|---|---:|---:|---:|---:|
| 0.50 | 91.271 ± 0.063 | 0.49877 ± 0.00327 | 4.866 | 4.843 ± 0.017 |
| 1.25 | 103.914 ± 0.067 | 1.25335 ± 0.00751 | 3.958 | 3.934 ± 0.015 |

To evaluate a different pressure, use the [replay environment](#replay) and run
`rch exec -- "$py" -IB -Werror "$p/isobar.py" --pressure-pa 800000`.
The example gives 97.353 K, 1.200 and 24.717 mol/L and 4.464 kJ/mol.
The CLI accepts any pressure between the two targets. The diagram solves 76 points
10 kPa apart. Only the two endpoints have separate simulations.

We asked for the temperature at which the two nitrogen populations would have equal weight
at **0.50 MPa and 1.25 MPa**. The only input samples came from the matched QZ simulation
at 100 K in the 18.5 Å box. Neither target temperature nor either density was supplied.
[isobar.py](isobar.py) fixed the two predictions, including the vaporization heat,
before [isobar_windows.py](isobar_windows.py) generated any new samples. The
[prediction record](diagnostics/isobar.json) has SHA-256
`dc34161ac7d8e9f8243974cd538ec3c43fcbc9beb809f17dd6540a39f3e84379`
(fc-bd-001-rbmp8 #1912 and #1913).

### From a count distribution to a pressure crossing

Let E be the interaction energy divided by k, in kelvin. At each count N, retain its mean
uₙ and variance vₙ in the 100 K ensemble. Write s = 1/(100 K) − 1/T. Changing temperature
multiplies the weight of each configuration by exp(s E). Expanding the log of the
conditional average of this factor through second order gives

    log wₙ(T,z) ≈ log wₙ(100 K,z₀) + N log(z/z₀) + s uₙ + ½ s² vₙ
    ⟨E⟩ₙ(T) ≈ uₙ + s vₙ

This retains the entire count distribution. At each trial T, solve for activity z so the
restricted sums below and above the fixed count split agree. Infer pressure from the
vacuum-normalized sum on either branch. Vary T within 85–110 K to find the requested
pressure, then use the energy derivative on each branch to obtain the enthalpy difference.
Because activity includes the translational normalization, common kinetic contributions
cancel between the two phases. The expansion omits third and higher conditional cumulants.

The prediction supplies two different error estimates. Repeating the pressure inversion
with one block omitted measures sampling uncertainty in T at fixed pressure. To compare
with the new simulations, repeat each omission at the **same frozen temperature**.
Otherwise pressure would have essentially zero estimated prediction uncertainty by construction.
[Tests](test_isobar.py) check a finite partition sum with a known crossing, derivatives
at the anchor and the Clapeyron identity at both targets.

### Independent simulations at the predicted temperatures

The predeclared tests compare predicted minus simulated quantities, divided by the
simulation result. The limits are 3% for pressure, 8% for low density, 3% for high
density, 2% for activity and 5% for enthalpy. Every seed, time half and block omission
must also pass the [two-peak checks](#how-well-separated-are-the-populations).
The two temperatures test a numerical prediction about a fixed finite model.
They provide no new experimental evidence.

| Target (MPa) | Pressure error | Low density error | High density error | Activity error | ΔH error |
|---|---:|---:|---:|---:|---:|
| 0.50 | +0.246% | −1.160% | +0.024% | −0.180% | +0.480% |
| 1.25 | −0.268% | −1.695% | +0.026% | +0.024% | +0.614% |

All ten quantities were within tolerance. The two pressure residuals were +1.23 ± 4.19
and −3.35 ± 9.25 kPa, combining both sampling errors at fixed temperature. Both vapor
densities came out low. Both heat estimates came out high. With only two temperatures
and a shared training run, these directions deserve rechecking on new systems.
The earlier approximate fluid at the same temperatures gave pressures of 0.302 and
0.991 MPa and heats of 7.227 and 5.292 kJ/mol. The [comparison](isobar_check.py)
retains these controls alongside every [numerical result](diagnostics/isobar-test.json).

The [512 independent windows](diagnostics/N2.isobar.windows.json) took 403 s with two
workers. Peaks occurred at counts 2 and 100, then 6 and 89. Both seeds, both time
halves and all 16 block omissions per target retained two peaks. The largest energy
correlation scales among populated counts were 97 and 149 sweeps. The alternative
high-density pressure checks from perturbing the volume were −0.030 ± 0.422 and
0.896 ± 0.305 MPa. They remain noisy, including a negative central estimate. The
agreement above concerns pressure from branch weights in one finite volume. The
uncertainties include sampling variation only. They exclude finite size, missing
interactions, any solid competitor and error from truncating the expansion.

## Does the prediction survive a larger volume?

**The two pressure forecasts transferred. A separate check on the liquid exposed a discrepancy.**
We kept the same nitrogen pair interaction, 9 Å cutoff and 100 K source calculation.
Increasing the box edge from 18.5 to 21.5 Å increased the volume by 57%. With no refit, the
original temperatures produced 0.50221 ± 0.00236 and 1.25979 ± 0.00560 MPa in the bigger box.
The [original forecast](diagnostics/isobar.json) reproduced byte for byte before sampling.
The design and limits are in fc-bd-001-eq4pc #1918–1919.

| T (K) | Comparison | Pressure | Vapor density | Liquid density | Activity | ΔH |
|---|---|---:|---:|---:|---:|---:|
| 91.271 | Forecast | −0.439% | −1.248% | +0.284% | −0.038% | +0.725% |
| 103.914 | Forecast | −0.777% | −1.512% | −0.264% | −0.234% | +0.139% |
| 91.271 | Smaller box | −0.683% | −0.089% | +0.260% | +0.143% | +0.244% |
| 100.000 | Smaller box | −0.589% | −1.448% | −0.480% | −0.024% | −0.084% |
| 103.914 | Smaller box | −0.511% | +0.187% | −0.290% | −0.257% | −0.472% |

Each entry subtracts the 21.5 Å result from the indicated estimate and divides by the
21.5 Å result. The first two rows test the temperature expansion and transfer together.
The last three isolate volume at fixed temperature by comparing simulations. All 10 forecast
and 15 volume differences met the [original limits](#independent-simulations-at-the-predicted-temperatures).
None exceeded three combined block standard errors. The smaller box gave lower pressure at
all three temperatures. Two sizes cannot determine the infinite-volume limit.

The [1,200 new windows](diagnostics/N2.size.windows.json) cover N = 0…199 twice at each
temperature. In ascending temperature order the most probable counts changed from
(2, 100), (4, 93), (6, 89) to (4, 157), (8, 145), (10, 140). Both peaks survived in
all six boxes, all 12 single-seed analyses, 12 time halves and 96 block omissions.
In the larger box the log peak-to-edge ratios were 27.99, 15.09 and 10.55. The last four
counts carried less than 10⁻³⁸ probability. The worst populated energy correlation scales
were about 175, 134 and 176 sweeps in 400-sweep blocks. Long modes may still escape these checks.
The much noisier liquid pressures from volume perturbations were 0.544 ± 0.434, 1.242 ± 0.383
and 1.551 ± 0.230 MPa. The [full report](diagnostics/size.json) includes both estimators.

### Does independent particle exchange agree?

Fix activity z at the **old** predicted value, using the original simulation at the 100 K
anchor. Reweight the new fixed-count calculation at that z. In parallel, [a separate sampler](grand.mjs)
actually inserts and removes molecules in the 21.5 Å box. Each branch has two starting counts,
0 and 8 in the vapor or 125 and 160 in the liquid. The allowed ranges are 0…59 and 60…199.
Each proposal attempts insertion or deletion with probability ¼ each. Other moves reorient
or translate one molecule. For insertion the acceptance odds are zV exp(−ΔU/kT)/(N+1).
Deletion uses the reverse odds. Rejected proposals, including wall hits, count toward the
fixed number of proposals per sweep. Otherwise the observed distribution would be biased.

The [12 trajectories](diagnostics/N2.grand.json) each include 3,000 warmup sweeps and 16
blocks of 1,000 production sweeps. All moved in both directions. [Invert](grand_check.py) the
conditional mean count from the fixed-count weights for each independently observed mean.
The required shift is δ = log(z*/z), a change in chemical potential in units of kT at fixed T.
The initial limit was |δ| ≤ 0.02. An additional flag marks |δ| above three sampling SE.
The contrast deletes the same canonical blocks on both sides and combines independent
grand sampling errors in quadrature. The contrast tests consistency of two responses.
Confining each phase prevents this method from testing their relative normalization.

| T (K) | Vapor δ | Liquid δ | Vapor minus liquid |
|---|---:|---:|---:|
| 91.271 | −0.0096 ± 0.0078 | +0.0097 ± 0.0293 | −0.0193 ± 0.0304 |
| 100.000 | −0.0046 ± 0.0080 | +0.0020 ± 0.0254 | −0.0066 ± 0.0256 |
| 103.914 | +0.0121 ± 0.0113 | **−0.0452 ± 0.0136** | **+0.0574 ± 0.0182** |

Seven of nine central values were within the limit. The two misses also exceeded three SE.
Some apparent hits have sampling errors larger than the tolerance. In the warmest liquid,
the open box averaged 136.746 molecules versus a predicted 138.998. The two individual
shifts were −0.0146 and −0.0692. The chronological halves gave −0.0415 and −0.0488.

### What happened when we repeated the failed check?

We selected 103.914 K **after** the two misses. Eight [fresh four-stream repeats](diagnostics/N2.grand-repeat.json)
kept the activity, Hamiltonian, proposal rates and run lengths fixed (#1920). Only the new
runs enter the [replication estimate](diagnostics/grand-repeat.json). Dropping whole repeats,
plus the same canonical block analysis, gave vapor −0.0074 ± 0.0035, liquid −0.0217 ± 0.0110
and contrast +0.0144 ± 0.0125. The liquid still missed. The individual hit counts were
8/8, 4/8 and 5/8. The first and repeat liquid shifts differed by −0.0235 ± 0.0130
after accounting for the shared fixed-count simulation.

In the repeat the mean liquid count rose to 137.987. At the imposed activity the two methods
gave mean total interaction energies U/k of −64,083 and −63,126 K. Averaging the fixed-count
energies over the **observed** counts instead gave −63,152 K. This reduced the discrepancy
from 957 to 26 K per box. This exploratory decomposition points to the count distribution.
It cannot establish which sampler, if either, has a systematic bias.

### Replacing both samples

For the last check (#1921), [dense.py](dense.py) drew independent samples for **both**
methods at the same temperature and activity. The [archive](diagnostics/N2.dense.json)
contains 560 fixed-count windows (four streams for N = 60…199) and eight new pairs of
open-box trajectories. The primary comparison uses only these fresh samples. We also
crossed both fixed-count datasets with each of the three open-box datasets.

The [analysis](dense_check.py) checks the mean count and a second identity. Let uₙ and dₙ
denote the fixed-count acceptance averages at a reference activity z₀ and pₙ the histogram
from the open box. Detailed balance at activity z* implies

    pₙ₊₁ dₙ₊₁ = (z*/z₀) pₙ uₙ

Sum both sides over **interior links** N = 60…198 before taking the ratio. This estimates
log(z*/z) without multiplying 139 successive ratios. The two approaches use the same data,
so their agreement cannot count as independent evidence. We also doubled the reference
odds in both calculations while leaving the physical activity unchanged.
[Tests](test_size.py) check these identities on tilted Poisson laws with both walls populated.
They also check the sampler with an attractive pair and up to three hard spheres.
The [cross-comparison](diagnostics/dense.json)
uses whole fixed-count streams and pairs of open-box starts for uncertainty. The first open-box
dataset has only two individual streams. Treat its uncertainty here as a sensitivity check.

| Fixed-count runs | Open-box runs | Predicted N | Observed N | Count shift | Flow shift |
|---|---|---:|---:|---:|---:|
| First | First | 138.998 | 136.746 | −0.0452 | −0.0473 |
| First | Repeat | 138.998 | 137.987 | −0.0217 | −0.0211 |
| First | New | 138.998 | 138.516 | −0.0106 | −0.0118 |
| New | First | 138.435 | 136.746 | −0.0362 | −0.0401 |
| New | Repeat | 138.435 | 137.987 | −0.0101 | −0.0099 |
| **New** | **New** | **138.435** | **138.516** | **+0.0019 ± 0.0103** | **+0.0003 ± 0.0096** |

Replacing only the fixed-count runs left the initial discrepancy outside the limit.
Replacing only the open-box runs with the last set brought it inside. With both replaced,
the primary count estimate was within the limit and below three SE. Doubling the reference
odds gave +0.0013 and −0.0002. The fresh open-box halves gave −0.0008 and +0.0046.
The fixed-count halves gave +0.0025 and +0.0022. Sampling stopped there.

The initial failure was sensitive to which trajectories we drew. It remains a failed trial.
Even the last estimate plus two SE exceeds 0.02. These data do not establish equivalence
within tolerance. All three confined comparisons leave the relative weight of the phases
undetermined. Multiplying every liquid weight by the same constant would leave each
conditional distribution unchanged.

## Can a single box find the relative phase weights?

**Yes for one finite nitrogen model, with appreciable sampling uncertainty.** Six runs
completed 432 round trips between vapor and liquid. At the activity where the earlier
fixed-count calculation gave equal probabilities, the independent estimate was **45.42%
liquid**. Increasing the activity by 0.228% brought that estimate to 50%. The new
calculation tests the relative normalization that the confined runs could not see.
It leaves their two original misses intact.

This test uses the **18.5 Å** box at 103.91376274466162 K, the warmest locked state with
the smaller barrier. See the [larger test](#does-the-phase-weight-prediction-survive-in-the-larger-box)
for a different imposed activity and split. Both methods in this smaller test
share the 9 Å matched-bond nitrogen pair interaction, angular cells, periodic boundary,
split after N = 37 and upper count 127. The imposed activity 0.000703283415579896 Å⁻³
comes from the earlier [fixed-count estimate](diagnostics/isobar-test.json). We used the
earlier peak positions and barrier height to design a sampling bias, then fixed that bias
before sampling (fc-bd-001-eyb2f #1924). No measurements entered this test.

### Obtaining the two weights independently

The [sampler](grand.mjs) uses the same insertion, deletion, rotation and translation moves
as the confined runs. Now every stream can traverse the entire count range. An attempted
change from N to M adds B(M) − B(N) to the log Metropolis ratio. The [design](crossing.py) uses

    s = clip((N − 5)/82, 0, 1)
    B(N) = 8.3 sin²(πs) + a s

At each of three fixed tilts a, we started one run near each peak. Each stream used 20,000
warmup sweeps followed by 32 blocks of 20,000 sweeps, with 100 proposals per sweep.
The [raw archive](diagnostics/N2.crossing.json) retains count histograms, energy sums,
exchange ledgers and the order of visits to the two landmarks. One round trip requires
a visit to N ≤ 8, then N ≥ 88 and back, or the reverse. Visits are recorded after complete
sweeps, including rejections. These are equilibrium sampling diagnostics, not kinetic rates.

| Tilt | Starting N | Seed | Trips | Fewest visits per count, N = 6…89 | Corrected log odds |
|---:|---:|---:|---:|---:|---:|
| 0.5 | 6 | 2372770225 | 68 | 3,121 | −0.043 |
| 0.5 | 89 | 732238690 | 61 | 2,780 | −0.328 |
| 1.5 | 6 | 3386674451 | 71 | 2,275 | −0.257 |
| 1.5 | 89 | 1746142916 | 76 | 2,384 | −0.264 |
| 2.5 | 6 | 105611381 | 81 | 1,291 | +0.008 |
| 2.5 | 89 | 2760047142 | 75 | 1,393 | −0.073 |

The [analysis](crossing_check.py) multiplies each visit and its energy by exp(−B(N)).
The unknown partition function of a biased run multiplies *both* corrected phase sums by
the same factor. That factor cancels in the ratio, including when we sum across runs.
The uncorrected visit fraction above the split was 76.27%. After correction the log
liquid-to-vapor ratio was **−0.1836 ± 0.0725**. Equal weights give zero. At the same fixed
activity, deleting blocks from the original canonical windows gave a reference SE of 0.2313.
The difference met the predeclared absolute limit of 0.5 and was below three combined SE
(combined SE 0.2424). The sampling comparison cannot establish exactly equal weights.

The corrected log ratios by tilt were −0.184, −0.261 and −0.031. Vapor and liquid starts
gave −0.100 and −0.269. The first and second halves gave −0.130 and −0.238.
All runs exceeded five trips each and 100 visits at every count from 6 through 89, with
more than 100 total trips. Weight-only Kish effective sample sizes of 447,945 and 826,298
exceeded 1,000 per phase. Those numbers ignore serial dependence. Deleting entire streams
gave an SE of 0.0714. Deleting groups of 80,000 sweeps gave 0.0725. Using the larger SE,
4/SE² gives about 761 independent balanced observations of equivalent log-odds precision,
above the required 100. This is a precision proxy for the ratio. There were 3.84 million
recorded sweeps, many strongly correlated.

### Reconstructing pressure, densities and heat

Changing the activity from z to z′ multiplies each corrected count weight by (z′/z)ᴺ.
Find the z′ at which the two sums agree. The empty and single-molecule terms have exact
relative weights 1 and z′V because neither state has pair energy. If H is the reweighted
histogram, the restricted vapor partition sum relative to vacuum is

    Ξᵥ = (1 + z′V) sum(H₀ … H₃₇) / (H₀ + H₁)

We observed 1,486 empty and 6,647 singleton sweeps. Calculate P = kT log(Ξᵥ)/V.
For the two phases, compute mean N and total energy per mean molecule, then include
the pressure-volume term in ΔH. All five [secondary comparisons](diagnostics/crossing.json)
met the earlier numerical limits. The unusually small pressure difference of 8 Pa is
well below the combined sampling uncertainty of 8,660 Pa.

| Quantity | Crossing runs ± sampling SE | Fixed-count windows |
|---|---:|---:|
| Pressure (MPa) | 1.25336 ± 0.00431 | 1.25335 |
| Vapor density (mol/L) | 1.9644 ± 0.0036 | 1.9670 |
| Liquid density (mol/L) | 23.156 ± 0.026 | 23.174 |
| Activity (10⁻³ Å⁻³) | 0.70488 ± 0.00063 | 0.70328 |
| Enthalpy gap (kJ/mol) | 3.9335 ± 0.0058 | 3.9340 |

### How sensitive is the liquid probability?

This exploratory [inverse calculation](crossing_response.py) uses the same samples after
the test. At fixed temperature, the chemical potential shift is RT log(z′/z). The derivative
of liquid probability with respect to log activity is the covariance of N with the indicator
N ≥ 38. At equal weights that derivative is 20.20. A small reservoir change can therefore
redistribute substantial probability between the two peaks.

| Requested liquid probability | Activity change | Chemical potential change (J/mol) |
|---:|---:|---:|
| 10% | −2.468% | −21.59 ± 0.78 |
| 50% | +0.228% | +1.96 ± 0.78 |
| 90% | +2.985% | +25.41 ± 0.79 |

These are [probabilities for the whole finite box](diagnostics/crossing-response.json).
They describe neither liquid volume fractions nor a macroscopic transition width. The
estimates share samples and a common reference. Errors cover sampling only. The original
experimental screens still failed. The next physical questions are how the normalization
changes with box size and whether the electronic interaction is accurate enough to transfer.

## What changes when three molecules share their orientations?

At 103.91376274466162 K the same nitrogen molecule participates in two sides of a triangle.
Averaging the orientation independently on each side gives B₃ = 1,604.1 cm⁶/mol². Giving
each molecule a single orientation raises it by **300.7 ± 9.3**. The fluid approximation
gives 2,024.4 from its repulsive volume alone, about 6.3% above the shared result.
This is a difference within one pair model. It says nothing directly about the sign
of a missing three-molecule electronic energy or a correction to the liquid pressure.

[Two integrations](dilute.py) used the same fixed-bond QZ interaction, 24 angular cells,
closed inner core and 9 Å cutoff as the [exchange calculation](diagnostics/crossing.json).
The [archive](diagnostics/dilute.json) includes every scramble. Uncertainties here are one
numerical standard error. They omit electronic, angular discretization and other model errors.

| Quantity | Side lengths (A) | Cartesian positions (B) |
|---|---:|---:|
| B₂ (cm³/mol) | −134.15765 | −134.150 ± 0.015 |
| B₃ without images (cm⁶/mol²) | 1,904.8 ± 9.3 | 1,888.1 ± 19.7 |
| Change in B₃ at 18.5 Å | −26.566 ± 0.012 | −26.42 ± 0.29 |
| Change in B₃ at 21.5 Å | −0.62046 ± 0.00027 | −0.609 ± 0.015 |

Let f = exp(−U/kT) − 1. With one molecule at the origin B₂ is −½ times the integral of
f over relative position and normalized orientations. B₃ is −⅓ times the integral of
f₁₂ f₂₃ f₃₁ over two positions and all three orientations. Open chains cancel because the
integral over one neighbor in the cutoff ball is independent of the central axis. These
are coefficients of the density expansion of log Ξ/V. In a finite box this normalization
need not equal a volume derivative. Dividing by (10²⁴/Nₐ) once or twice converts Å³ or Å⁶
per molecule to the molar units above.

* A integrates the product of the three angular means on a midpoint grid, then samples
  the [shared-axis correction](triangle.py). The paired 1,800 to 3,600 bin B₃ change
  was +0.19 ± 0.34. The finer B₂ differs from Gauss quadrature by 0.0000002 cm³/mol.
* B samples two independent vectors from the first molecule and three independent axes.
  Each radial shell gets probability proportional to its volume times the mean absolute
  midpoint f plus a positive floor. The conditional position is uniform in shell volume.
  Multiply each contribution by shell volume divided by probability. Evaluate the
  simulation cubics at the actual radii. Only the third separation can cross a boundary.
  Evaluate it twice on the same draw, with and without minimum images.

### Why a cutoff below half the box length still matters

Individual pairs cannot see two images at once. A loop of three edges can end at a
periodic copy of its starting point. For box length L and cutoff R, include all nonzero
lattice offsets at distance D < 3R. At 18.5 Å there are six axial and twelve face-diagonal
images. The diagonals alone contribute −0.000049 cm⁶/mol². At 21.5 Å only six axial
images remain. For L ≥ 27 Å this contribution vanishes.

In A, let d be the resultant length of edges r and s and let t be the last edge.
Changing variables from the two polar angles to s and t gives the rotationally averaged
measure 4π² r s t dr ds dt dd / D. The remaining relative azimuth is uniform.
For D > 2R, integrate d from D−t to r+s. Sample R−r, R−s, R−t uniformly in the
simplex with sum below 3R−D. [Tests](test_dilute.py) check vector closure, an independent
sphere-overlap integral, the analytic simplex moments and the isolated hard-sphere result.

The limits recorded before execution (Beads #1932) used 16 scrambles per integral,
2¹⁷ points per radial grid (900, 1,800 and 3,600 bins), 2¹⁶ per image distance and
2¹⁹ per Cartesian scramble. Fixed total 17,825,792 points, single thread, 1,000 s cap.
All nine numerical checks passed. Compare fine B₂ to Gauss within 0.01, direct B₂ to
Gauss and the three B₃ totals across methods within three combined SE. For adjacent
meshes use the larger of 25 and three paired SE. For image shifts use the larger of
1 and three combined SE. SE ceilings were 0.6 for B₂, 250 for B₃ and 5 for shifts.
Pair differences within a scramble and combine independent methods in quadrature.
The nine checks share samples. They are numerical diagnostics on the same interaction.
Both original experimental screens remain failed.

## Can three molecules sharpen the pressure estimate?

**In this 18.5 Å simulation the estimated pressure standard error fell by 60.7%.** We
kept the original nitrogen trajectories, temperature, threshold, inferred activity and
densities. The [new calculation](anchor.py) uses the first four molecular weights to
normalize the partition sum of the **entire** vapor branch. It never extends a cubic
virial equation of state to the liquid. This is a retrospective estimate of precision.
The pressure changed by +5.53 ± 4.31 kPa. The data cannot tell us which central value
is closer to a physical measurement.

| Source of normalization | Pressure (kPa) | Enthalpy gap (J/mol) |
|---|---:|---:|
| Exchange, N = 0…1 | 1,253.36 ± 4.31 | 3,933.54 ± 5.78 |
| Exchange, N = 0…3, side lengths | 1,258.89 ± 1.70 | 3,936.12 ± 5.56 |
| Exchange, N = 0…3, Cartesian | 1,258.89 ± 1.70 | 3,936.12 ± 5.56 |
| Independent fixed-count windows | 1,253.35 ± 7.51 | 3,934.04 ± 14.79 |

For x = zV, write the grand sum as Σ qₙ xⁿ with qₙ = Qₙ/Vⁿ including indistinguishability.
Expand its logarithm to third order and eliminate x in favor of mean count. If u = B₂/V
and v = B₃/V² in molecular units, the first four weights are

    q₀ = q₁ = 1,   q₂ = 1/2 − u,   q₃ = 1/6 − u + 2u² − v/2.

Here v includes both sets of periodic images. The side-length result gives q₂ = 0.5351843
and q₃ = 0.2042623. With H the unbiased visit weights tilted to the equal-mass activity,
the vapor sum follows from its measured fraction in the known counts,

    Ξgas = (Σₙ₌₀…₃ qₙ xⁿ) × (Σₙ₌₀…₃₇ Hₙ) / (Σₙ₌₀…₃ Hₙ).

Use kT log(Ξgas)/V for the same finite pressure convention as before. The change in
enthalpy gap is ΔP times the difference in molar volumes. [Tests](test_anchor.py)
include an exact counterexample with biased first counts, a hard-sphere inversion
and a second pressure calculation directly from the archived probabilities.

The two molecular estimates share all exchange samples. For each omission solve equal
mass again, then form the paired pressure change. Use the larger jackknife error from
dropping one of six streams or one of 48 four-block batches. Add the independent
delete-scramble contribution in quadrature (0.19 Pa in A and 3.17 Pa in B), retaining
the correlation between B₂ and periodic B₃. Both [estimates](diagnostics/anchor.json)
passed the predeclared 20% precision improvement threshold (#1934) with shifts and
differences from the fixed-count estimate below three SE. The two methods differ by
1.28 Pa. This leaves the dominant uncertainty in the sampling. A second independent
exchange experiment would test how reliably this error estimate transfers.

## Does the gain transfer to a larger gas sample?

**Yes for the confined 21.5 Å vapor.** Before drawing any of the new trajectories,
we [predicted](vapor_lock.py) the pressure of the gas restricted to N = 0…59 at
103.91376274466162 K and z = 0.0007034499651304265 Å⁻³. The old fixed-count
calculation supplied adjacent probability ratios. Tilt them from the original reference
activity to z and sum relative to vacuum. The [prediction and schedule](diagnostics/vapor-lock.json)
were frozen in #1937. The temperature and interaction were already public within this study.
Only the new simulation draws were held out. This tests sampling and normalization for
one Hamiltonian. The gas wall precludes a test of interphase equilibrium.

| 21.5 Å gas pressure | kPa ± one SE |
|---|---:|
| Fixed-count prediction | 1,255.83 ± 4.93 |
| Exchange with N = 0…1 | 1,254.35 ± 4.63 |
| Exchange with N = 0…3, side lengths | 1,256.33 ± 2.11 |
| Exchange with N = 0…3, Cartesian | 1,256.33 ± 2.11 |

The [new run](vapor.py) used 32 independent pairs of starts at 0 and 8 molecules,
64 distinct seeds, 3,000 warmup sweeps and 16,000 production sweeps per stream.
Each sweep made 16 proposals. All [1,024,000 observations](diagnostics/N2.vapor.json)
count, including rejections. Visits to the first four states numbered 192, 1,186,
4,268 and 11,103. The 13.2 s run stopped at its original sample count. We did not
pool any earlier observations. The [score](diagnostics/vapor-score.json) uses
only the six axial images at this box size. Keep z fixed in every pair omission.
Independent randomized integration contributes 0.06 Pa in A and 1.55 Pa in B.

The pressure in A differed from the forecast by **+0.50 ± 5.37 kPa**. The paired
change from the short normalization was +1.98 ± 3.75 kPa. The measured SE dropped
54.3% for both methods. Both met all five [predeclared checks](vapor_check.py).
The forecast discrepancy must fit within 2% and three combined SE. The exchange SE
must be positive and at most 1% of the prediction and 80% of the old SE. The paired
change must fall within three paired SE. Both use the same samples. The old SE was
smaller than the planning estimate of 6–15 kPa. Sampling errors do not bound bias
from slow relaxation. The two starts separately gave 1,254.61 and 1,258.07 kPa in A.

## Does the phase-weight prediction survive in the larger box?

**Yes, within the predeclared numerical limits.** At the activity of the earlier confined vapor
test the prediction was **42.61% liquid**, with the other 57.39% in vapor. Six new trajectories
that could move between phases gave **42.96% liquid** and 57.04% vapor. The temperature,
interaction and original fixed-count results were already known. Only these simulation
draws were held out. The two experimental screens remain failed.

The [forecast](diagnostics/bridge-lock.json) and rules were recorded before sampling in
fc-bd-001-ofeag #1946. This is the same periodic 21.5 Å nitrogen cube at 103.91376274466162 K,
with the matched rigid QZ pair surface, small-basis correlation correction and 9 Å cutoff.
We fixed z at 0.0007034499651304265 Å⁻³ in both calculations, including every deletion.
That is below the activity that would give equal weights in the earlier windows.
Counts 0–59 define vapor and 60–199 define liquid. There is no wall between 59 and 60.
The finite upper cutoff remains. The labels distinguish regions of the count distribution.

### Cost and sampling design

The fixed-count barrier at the earlier equal-weight point was 10.55 kT. To avoid waiting
for spontaneous crossings, the [design](bridge_lock.py) uses the old log weights at the
imposed activity to flatten the distribution up to the dense peak. The tilt favors the
slower dense states. For m = min(N, 140) the fixed bias is

    B(N) = log w(10) − log w(m) + 1.5 m / 140

The [sampler](bridge.py) uses differences of this bias in the acceptance ratio.
Each recorded visit and energy receives weight exp(−B(N)) in the [analysis](bridge_check.py).
This corrects the deliberate oversampling of liquid, from 77.31% of visits to 42.96% of
the weight. An [exact control](test_bridge.py) changes only the true liquid weight and
recovers the planted discrepancy even when using the original forecast to set the bias.

For planning, 432 trips in 3.84 million sweeps in the small box imply 8,889 sweeps per trip.
Scaling by (130/80)² for count diffusion and by 100/144 for the proposals per sweep
gave 16,300 sweeps per trip. That suggested 236 trips, or 118 under half the mobility,
and about 0.10 sampling SE on log odds under inverse square-root scaling. The elapsed
estimate scaled the earlier 264.4 s by volume and proposal count to 598 s. These estimates
assume comparable motion after biasing. Each of the six concurrent workers had a 1,200 s
timeout. The run took 386.8 s with no sample extension.

Each stream used 20,000 warmup sweeps and 32 blocks of 20,000 production sweeps at
144 proposals per sweep. The [raw archive](diagnostics/N2.bridge.json) includes all
3,840,000 production observations, including rejections. A trip crosses from N ≤ 10
to N ≥ 140 and back, or the reverse. Hits continue across block boundaries.

| Start | Seed | To liquid | To vapor | Trips | Minimum visits per count, 10–140 | Log odds |
|---:|---:|---:|---:|---:|---:|---:|
| 10 | 84453809 | 59 | 59 | 59 | 2,224 | −0.539 |
| 140 | 2738889570 | 68 | 67 | 67 | 1,876 | −0.188 |
| 10 | 1098358035 | 64 | 63 | 63 | 1,896 | −0.337 |
| 140 | 3752793796 | 57 | 56 | 56 | 1,866 | −0.323 |
| 10 | 2112262261 | 63 | 63 | 63 | 1,890 | −0.241 |
| 140 | 471730726 | 58 | 57 | 57 | 1,884 | −0.096 |

The [score](diagnostics/bridge-score.json) compares log liquid-to-vapor odds.
The fixed-count prediction was −0.29776 ± 0.22782 and exchange gave −0.28352 ± 0.06342.
The difference of **+0.01424 ± 0.23649** was within 0.5 and three combined SE.
All seven sampling checks passed. The 365 trips exceeded 100 overall, five per stream
and 100 visits per intervening count per stream. Weight-only Kish sizes were 191,856
and 912,949 versus a minimum of 1,000 each. Deleting a stream gave SE 0.06342 and deleting
80,000 consecutive sweeps gave 0.05996. The larger gives 994 balanced independent Bernoulli
draws of equivalent log-odds precision (4/SE²), above 100. The starting-state contrast
and the time-half contrast each had to stay within 0.5. Insufficient sampling returns
`FCHEM-RUNG-OUT-OF-DOMAIN`. A well-sampled miss remains a miss.

### Pressure and the equal-weight point

At fixed z, only N ≤ 59 enters the vapor partition sum. The short anchor S01 uses the
vacuum and singleton, and S03 adds the two- and three-molecule integrals for this cube.
The smallest visit count over N = 0…3 and all streams was 1,677, above the required 100.
Both periodic integrations use the same exchange draws.

| Fixed-activity vapor estimate | kPa ± one SE |
|---|---:|
| Fixed-count prediction | 1,255.83 ± 4.93 |
| Exchange S01 | 1,256.51 ± 1.67 |
| Exchange S03, side lengths | 1,257.19 ± 1.36 |
| Exchange S03, Cartesian | 1,257.19 ± 1.36 |

All three exchange estimates were within 2% and three combined SE, with positive SE below
1% of the forecast. Both paired shifts from S01 were +0.68 ± 1.75 kPa, within three paired
SE. The SE fell by 18.2% here. The 54.3% gain in the confined test was specific to those
samples. The S03 errors include the independent integration variance.

For a separate comparison, solve for equal phase weights again in every deletion and use
S01. An activity increase of 0.2241 ± 0.0505% makes the two weights equal. The five
comparisons below met the locked relative limits and none exceeded three combined SE.

| Quantity at equal weights | Earlier windows | Exchange | Signed difference | Limit |
|---|---:|---:|---:|---:|
| Pressure (kPa) | 1,259.79 | 1,260.30 | +0.041% | 3% |
| Vapor (mol/L) | 1.9634 | 1.9626 | −0.042% | 8% |
| Liquid (mol/L) | 23.2416 | 23.1304 | −0.478% | 3% |
| Activity (10⁻⁶ Å⁻³) | 705.097 | 705.026 | −0.010% | 2% |
| Enthalpy gap (J/mol) | 3,952.69 | 3,935.50 | −0.435% | 5% |

## How sensitive are the phase weights to sampling time?

**In the larger box, five of six streams shifted toward liquid in the second half.**
The [retrospective check](blocking.py) used only the two archived runs. It keeps each
stream intact for the paired comparison, swaps its halves in all 64 combinations and
recomputes the pooled, weighted log-odds difference. At equilibrium, time reversal of
a reversible stationary trajectory would exchange those halves. This is a diagnostic
under that assumption. It cannot establish equilibration or provide calibrated coverage.

| Box | Early log odds | Late log odds | Late minus early ± paired SE | Swaps at least as extreme |
|---|---:|---:|---:|---:|
| 18.5 Å | −0.130 | −0.238 | −0.107 ± 0.273 | 52/64 |
| 21.5 Å | −0.411 | −0.155 | +0.256 ± 0.115 | 6/64 |

Starting near liquid instead of vapor shifted log odds by −0.169 ± 0.121 in the smaller
box and +0.174 ± 0.095 in the larger one. Swapping labels within the three matched pairs
gives just eight assignments per box. Two of eight were as extreme in each case.
The opposite signs caution against applying a common correction.

The [deletion scan](diagnostics/blocking.json) uses groups of 20, 40, 80, 160, 320 and 640
thousand consecutive sweeps without crossing a stream boundary. The SE range was 0.0714–0.1008
in the small box and 0.0600–0.0697 in the large box. Treating sweeps as independent would
give 0.00186 and 0.00251. Neither raw visits nor Kish counts capture this dependence.
The original scores stand. Longer independent starts with a predeclared relaxation test
would help distinguish a transient from random variation. Two finite volumes and a shared
pair interaction cannot establish a bulk limit, electronic accuracy or experimental agreement.

## How does volume change the width of the transition?

**The larger box needed 36% less change in chemical potential to go from 10% to 90% liquid.**
Both simulations used the same rigid nitrogen interaction and temperature, 103.91376274466162 K.
Their starting activities differed. The [calculator](rounding.py) removes each run's bias and
multiplies the weight at count N by (z/z₀)ᴺ, where z is common to both and z₀ belongs to that run.
It retains the original splits after 37 and 59 molecules. These [results](diagnostics/rounding.json)
reuse the exposed six-stream studies. They exclude the longer warmup experiment.

| Activity (10⁻⁶ Å⁻³) | Liquid, 18.5 Å | Liquid, 21.5 Å | Large minus small (percentage points ± SE) |
|---:|---:|---:|---:|
| 693 | 20.23% | 10.19% | −10.05 ± 1.29 |
| 705 | 50.33% | 49.88% | −0.45 ± 2.42 |
| 717 | 79.88% | 89.44% | +9.55 ± 1.34 |

For each distribution solve for z₁₀, z₅₀ and z₉₀, then take RT log(z₉₀/z₁₀). Differentiating
log liquid-to-vapor odds with respect to log z gives the difference in conditional mean counts.
Keeping this count gap fixed at its midpoint gives the approximation 2 RT log(9) / gap.

| Box | Midpoint count gap | Width (J/mol) | Width minus midpoint approximation (J/mol) |
|---|---:|---:|---:|
| 18.5 Å | 80.80 ± 0.11 | 47.003 ± 0.062 | 0.01581 ± 0.00042 |
| 21.5 Å | 126.69 ± 0.16 | 29.972 ± 0.039 | 0.00315 ± 0.00006 |

The volume ratio is 1.56964. Multiplying each width by its volume gives a large-to-small
ratio of **1.00089 ± 0.00184**. This is consistent with inverse-volume rounding in these
two boxes. Each deletion recomputes both endpoints together so their common shift cancels.
Use the larger SE from deleting a whole stream or 80,000 contiguous sweeps, and combine the
two independent boxes in quadrature. These sampling errors exclude slow relaxation, cutoff
and interaction errors. Two sizes cannot establish the limiting law.

In the site's research notes, **Nitrogen phases** puts both curves on one slider.
For a custom activity inside the shared range 0.000693 to 0.000717 Å⁻³ use
`rch exec -- "$py" -IB -Werror "$p/rounding.py" --activity 0.0007051`.

## Did a longer warmup remove the drift?

**Inconclusive.** Both contrasts missed the precision requirement. The late shift toward liquid
in the original 21.5 Å study reversed in the new sample. We cannot tell whether either run had
reached equilibrium. Neither the large number of visits nor the number of trips settles that question.

The [design](drift_lock.py) and [forecast](diagnostics/drift-lock.json) were fixed in
fc-bd-001-19544 #1952 before sampling. We expected no systematic change across halves or
between starts. The earlier results, interaction and activity were exposed. We held out 12 seeds,
all distinct from the 4,107 seed values in the prior archives. The [sampling code](drift.py) used
six workers at a time. Each stream started with 10 or 140 molecules, alternating by stream.
We kept the same bias, 103.91376274466162 K, z = 0.0007034499651304265 Å⁻³, count support and
split after 59. The warmup increased from 20,000 to 100,000 sweeps. Within the same per-stream
budget, this left 28 blocks of 20,000 production sweeps instead of 32. Each sweep made 144 proposals.

The six-worker pilot suggested 774 s for the 12 streams. Each worker had an 800 s timeout,
giving 3,200 s for the run and its identical-seed replay together. The original run took
752.1 s and the identical-seed replay took 813.5 s. All twelve ledgers matched byte for byte.
Each run made 1,140,480,000 proposals including warmup. The [archive](diagnostics/N2.drift.json)
includes all 6,720,000 production observations, including repeated states. There were 657 trips,
44–62 per stream against a required five. Every stream had at least 1,497 visits to each count
from 10 through 140 against a required 100. Both phases appeared in both halves of each stream.

### What could the test detect?

The [score](drift_check.py) uses the log of the ratio of bias-corrected liquid and vapor weights.
For the primary comparison subtract early from late within each stream, then average the 12
differences equally. For the secondary comparison subtract the vapor start from the liquid start
in each consecutive pair, then average the six differences. Use the sample standard deviation
of those differences divided by the square root of the number of independent pairs. The previous
retrospective analysis compared ratios of pooled weights. Its numbers use a different statistic.

We chose a material shift of 0.30 log odds, about 7.4 percentage points starting at equal weights.
For each contrast an SE above 0.10 or equal to zero makes the result inconclusive. Otherwise a
two-sided 95% Student interval excluding zero signals a shift. An interval containing zero must fit
strictly inside ±0.30 to bound the shift. Anything else is inconclusive. These are per-contrast
intervals under an approximate normal model. We report sign swaps separately.

For a power calculation we used a reversible Gaussian chain for the log odds per block.
Under stationarity the covariance between blocks i and j is σ² φ^|i−j|. Under a transient the
initial mean moves away from zero and decays by φ each block. We chose its amplitude to give
a mean half contrast of 0.30. We scaled σ from the six exposed contrasts assuming independent
blocks, then held σ fixed for the slow case. The [controls](test_drift.py) derive the contrast
variance again from independent innovations and integrate over the sample mean to check the
original calculation over sample variance.

| Block correlation φ | Expected time SE | Power before SE rule | Power with SE rule | False alarm with SE rule |
|---|---:|---:|---:|---:|
| 0 | 0.091 | 84.84% | 64.98% | 4.78% |
| exp(−1/14) | 0.198 | 28.18% | 0.48% | 0.22% |

The nominal test alone has 5% false alarms under either stationary Gaussian control. These
controls illustrate why a slow process can produce an inconclusive result. They do not model
the full particle dynamics or calibrate coverage for nitrogen.

### What changed in the new draws?

| Contrast | Mean ± SE | 95% interval | Sign swaps at least as extreme |
|---|---:|---:|---:|
| Late minus early | −0.110 ± 0.110 | [−0.351, +0.131] | 1,410/4,096 |
| Liquid minus vapor start | +0.127 ± 0.171 | [−0.312, +0.567] | 46/64 |

The [result](diagnostics/drift-score.json) returns `FCHEM-RUNG-OUT-OF-DOMAIN` for a relaxation
conclusion. Four streams shifted toward liquid. The pooled liquid fraction was 43.08%, with
log odds −0.279 ± 0.067 from whole-stream omissions. These are descriptive estimates. No earlier
draws entered the calculation. We did not discard any stream or extend the run.

### A narrow width can hide a shifting midpoint

We then [recomputed the endpoints](shape.py) on each stream, half and whole-stream omission.
For a two-count law a constant log-odds offset translates both endpoints equally. More generally,
multiplying count weights by exp(sN) translates the entire curve in chemical potential by −RTs.
Both operations leave the corresponding width unchanged in those examples. Changing the shape
within a phase can change the width. [Tests](test_shape.py) distinguish these cases.

| 21.5 Å estimate in J/mol | Original six streams | New twelve streams |
|---|---:|---:|
| Midpoint relative to the imposed activity | 1.934 ± 0.435 | 1.896 ± 0.454 |
| 10%–90% width | 29.972 ± 0.039 | 29.881 ± 0.023 |
| Width, late minus early | +0.022 ± 0.068 | +0.007 ± 0.055 |
| Width, liquid minus vapor start | −0.099 ± 0.047 | −0.103 ± 0.034 |

In the [new sample](diagnostics/shape.json) the endpoint correlation under stream deletion was
0.9991. Assuming independent endpoints would give a width SE of 0.642 J/mol. The change in width
between runs was −0.091 ± 0.045 J/mol. This comparison is retrospective. Treat the small error
as conditional on the sampled streams.

Every full-stream pair gave a narrower transition from the liquid start, three of three earlier
and six of six later. The sign was mixed within the separate halves. In both schedules every vapor
start had an odd seed and every liquid start an even seed. This coincidence cannot show that parity
matters or isolate a starting-state effect. A new test should balance both parities at both starts
and randomize assignment before sampling (fc-bd-001-1lfb4). The original verdicts stand.

### Would balancing the starts settle the question?

**Unlikely at this budget.** The [proposed experiment](allocation.py) keeps the same number
of streams (twelve), 100,000 warmup sweeps, 28 production blocks, physical inputs and coverage checks as
the longer warmup run. We drew twelve distinct candidate seeds from the operating system,
six odd and six even, excluding all 4,119 seed values archived at the time. An independent uniform draw
selected assignment 332, counting from zero. Three of the six in each group start at 140,
the other three at 10. The [schedule and power calculation](diagnostics/allocation.json)
cost two waves of six workers, with a ceiling of 3,200 seconds including a full replay.
**We did not run these trajectories.**

The replay checks the names and bytes of the 21 seed-bearing sources in
`59ab783d32a315dcb17f308f17ebaf42d21eb7c3`. It also scans every later diagnostic for
reuse of any of the twelve proposed seeds. For example, the hydrogen timing simulation
added seed 554670. It is checked for collisions and leaves the historical count unchanged.

The forecast is zero liquid-start minus vapor-start difference for each outcome below.
Repeat each comparison for the within-stream change from early to late. Weight both parity
groups equally and keep all streams. Require both phases in each half. Use the variance
within each of the four cells, summed and divided by twelve, for the squared standard error.
An SE of zero or above one third of the stated shift makes the comparison inconclusive.
For the sharp null of no effect on any stream, count all assignments whose absolute contrast
is at least as large as the observed one. Require a fraction at most 0.05/6 to flag a shift.
Failing to detect a shift does not bound it.

| Outcome | Shift to detect | Power for full stream | Power for change over time |
|---|---:|---:|---:|
| Log liquid-to-vapor odds | 0.30 | 11.20% | 3.92% |
| Midpoint | 2 J/mol | 10.41% | 3.75% |
| 10%–90% width | 0.10 J/mol | 7.46% | 1.77% |

These are upper bounds **in a planning model**, before the SE requirement. We use independent
Gaussian streams with a common spread estimated separately for each column and outcome from
the twelve exposed longer-warmup streams. The midpoint shift approximates the log-odds margin
divided by the measured slope. The width shift is close to the retrospective difference.

There are 20 × 20 assignments. Complementary assignments tie, so only the two extremes can
pass. At either extreme the groups separate completely in both parity strata in the same
direction. For a shift d in units of stream standard deviation, integrate over the maximum t
of three standard normal draws. With Φ and φ the normal distribution and density, the chance
of separation in one direction in one stratum is G(d) = ∫ 3φ(t)Φ(t)²Φ(d−t)³ dt. The two-sided
chance is G(d)² + G(−d)². At zero it is 2/400. [Tests](test_allocation.py) also enumerate
the exact null and inject parity, starting-state and time effects.

To reach 80% power for width alone under this six-comparison rule, the stream standard
deviation would have to fall from 0.096 to at most 0.033 J/mol even before the precision
check. We have no evidence of that gain. A larger campaign requires separate approval.

## How do the corrected interactions change the liquid?

**The fluid approximation captured the pressure change but exaggerated the change in
heat of vaporization by 62%.** We took [both matched interactions](#does-the-bond-length-matter)
from the dilute gas study and used them in two different calculations at 100 K. In the
first we solved the approximate fluid equations. In the second we obtained both densities
directly from molecular simulations. No experimental properties entered either calculation.

| Method at 100 K | Pressure (MPa) | Low density (mol/L) | High density (mol/L) | ΔH (kJ/mol) |
|---|---:|---:|---:|---:|
| TZ approximation | 1.068 | 1.622 | 20.758 | 4.701 |
| TZ simulation | 1.327 ± 0.007 | 2.241 ± 0.019 | 22.189 ± 0.067 | 3.546 ± 0.017 |
| QZ approximation | 0.720 | 1.012 | 23.401 | 5.881 |
| QZ simulation | 0.964 ± 0.004 | 1.456 ± 0.008 | 24.109 ± 0.074 | 4.273 ± 0.015 |

Only the MP2 basis changes from triple to quadruple zeta. Both interactions include the
same small-basis correlation correction computed at a common bond length. All four rows
use the same **9 Å cutoff**. This differs from the 14 Å phase curves in the main diagram.
The simulation uses an 18.5 Å periodic box. ΔH is the enthalpy per mole on the low-density
branch minus that on the high-density branch. The ± values give block jackknife standard errors.

| QZ minus TZ | Simulation | Approximation | Absolute mismatch | Limit |
|---|---:|---:|---:|---:|
| Pressure (kPa) | −362.97 ± 8.28 | −348.13 | 14.85 | 36.30 |
| Low density (mol/L) | −0.785 ± 0.020 | −0.610 | 0.175 | 0.079 |
| High density (mol/L) | +1.920 ± 0.100 | +2.643 | 0.723 | 0.301 |
| ΔH (kJ/mol) | +0.727 ± 0.023 | +1.180 | 0.453 | 0.073 |

All four changes exceeded three combined standard errors. The predeclared test
(fc-bd-001-rxl9o #1905) required the same sign and agreement to the larger of three
combined errors or 10% of the simulated change. Even the pressure comparison benefits
from cancellation. The approximation underestimates the pressure by 259 and 244 kPa.

[matched_fluid.py](matched_fluid.py) ran [512 windows](diagnostics/N2.pair.windows.json)
in 151 s with five workers. Each interaction had two independent runs at every count from
0 through 127, using the [same sampling method](#from-counts-to-pressure) as the earlier study.
Peaks occurred at 7 and 87 molecules for TZ and 4 and 93 for QZ. Both runs, both time halves
and every block omission passed the peak tests for each interaction. Moving the divider
or doubling the reference activity changed pressure by less than 0.74 kPa.

The two-particle estimates of B₂ were −123.7 ± 13.0 and −168.0 ± 18.1 cm³/mol against
direct integration at −131.9 and −144.7. The pressure from high-density volume perturbations
was noisy at 1.664 ± 0.219 and 0.397 ± 0.359 MPa. These checks and the longest observed
energy correlation scales of 132 and 168 sweeps leave room for sampling bias.
[Analysis](basis_fluid.py) and [results](diagnostics/basis-fluid.json) retain every check.
[Tests](test_basis_fluid.py) compare both splines at each endpoint and all quadrature
nodes, integrate the Mayer function and repeat ten complete particle-count windows.
One box and rigid pair interactions cannot establish the bulk phase diagram of nitrogen.

## Can we find both densities without supplying either?

**Yes for the finite nitrogen model at 135 K.** The distribution of molecule counts develops two
peaks in each of two periodic boxes. With the same electronic interaction, the earlier fluid
approximation underestimates the pressure and the low density and overestimates the internal energy
gap. This test isolates the approximation used to turn pair interactions into a liquid.
It leaves open whether the interaction describes real nitrogen or whether a solid would be more stable.

| Calculation | Low (mol/L) | High (mol/L) | Pressure (MPa) | ΔU (kJ/mol) | ΔH (kJ/mol) |
|---|---:|---:|---:|---:|---:|
| Earlier fluid approximation | 1.289 | 24.128 | 1.208 | 6.354 | 7.241 |
| 18.5 Å box | 1.862 ± 0.012 | 24.673 ± 0.081 | 1.590 ± 0.008 | 4.466 ± 0.022 | 5.255 ± 0.024 |
| 21.5 Å box | 1.865 ± 0.014 | 24.836 ± 0.053 | 1.591 ± 0.005 | 4.502 ± 0.014 | 5.291 ± 0.018 |

All three rows use the frozen MP2 triple-zeta interaction truncated at 9 Å. Gaps are low minus high.
The ± values are delete-one-block jackknife standard errors, excluding finite-size and model error.
The [full analysis](diagnostics/populations.json) retains the probability at every count and the
[raw samples](diagnostics/N2.windows.json) retain all nine block moments for each window.

### From counts to pressure

[windows.py](windows.py) runs [canonical simulations](population.mjs) independently at every N
from zero through 127 or 199. The box sizes keep the nearest-image cutoff valid. Each window
starts from a randomized lattice, discards 1,200 sweeps and records eight blocks of 400 sweeps.
Two runs use disjoint seeds at each count. The 656 windows took 397 s on three numerical workers.
The incremental energies are checked against every pair from scratch every twentieth production sweep.

Each sweep tests 16 randomly oriented insertions and every reverse deletion. For insertion cost ΔU,
the odds are `x = zV exp(−ΔU/kT)/(N+1)` at activity z = 0.001 Å⁻³. Average `x/(1+x)` at N
and the reciprocal-odds probability `1/(1+x)` at N+1. By detailed balance their ratio gives
Π(N+1)/Π(N). This already includes the indistinguishability factor. Set the vacuum weight to one,
accumulate in logs and shift each log weight by `N log(z′/z)` to change activity.
[populations.py](populations.py) solves for equal mass on either side of 0.006 molecules/Å³.
See also [NIST's treatment of number distributions](https://pages.nist.gov/tmmc-lnpy/examples/usage/Basic_usage.html).

For either branch b, let Ξᵦ sum the vacuum-relative weights within it. The reported pressure is
`kT log(Ξᵦ)/V`. The total-box log sum has an extra log 2 at equal weights. The branch density is
⟨N⟩ᵦ/V and interaction energy per molecule is ⟨U⟩ᵦ/⟨N⟩ᵦ. Add pressure times the molar volume
difference for ΔH. Kinetic terms cancel. This pressure convention is a finite-size estimator.

### How well separated are the populations?

Before sampling, fc-bd-001-3mvej #1893 required both peaks inside their respective intervals,
each at least twice the larger of the two probabilities at the split, and under 0.1% total probability
in the last four bins. The peaks occur at N = 6 and 93, then 9 and 150. The log ratio of the
smaller peak to the higher edge probability is 8.57 and 12.36. Both runs per volume, both time
halves and every block omission clear the screens. Separating at 0.005 or 0.007 changes pressure
by under 56 Pa. Doubling the reference activity for trial odds shifts it by under 316 Pa.
The longest energy correlation estimates from block variances are 174 and 224 sweeps.
Slow rearrangement could still escape these checks. Two sizes cannot establish a bulk limit.

**An independent pressure check is weaker.** Fixed-membership perturbations of log volume by ±0.002
give low-density pressures of 1.608 ± 0.020 and 1.602 ± 0.015 MPa. The high-density results are
0.523 ± 0.572 and 1.696 ± 0.389 MPa. In particular the smaller box gives a much lower central
estimate. This estimator is noisy and shares the core approximation discussed below.
The two-particle weights imply B₂ of −140.9 ± 18.8 and −135.1 ± 23.0 cm³/mol against −130.46
from direct quadrature. [Numerical tests](test_populations.py) also recover the ideal factorial law
and two-particle hard-sphere and attractive square-well results, and reject a forced split in a
single-peaked ideal gas.

## Can one temperature predict two more?

**The 135 K simulation predicted both nearby pressures within 0.5%.** The predictions were
[frozen](diagnostics/response.json) in fc-bd-001-x2nkv #1897 before either new simulation.
Using the same 18.5 Å box, we then ran [512 new windows](diagnostics/N2.neighbors.json) with
disjoint seeds in 125 s. This tests the thermal response of a fixed model. The experiments
used to assess our original nitrogen forecast were already known.

| T | Predicted P (MPa) | Simulated P (MPa) | P error | Low density error | High density error | Activity error |
|---|---:|---:|---:|---:|---:|---:|
| 131 K | 1.29864 | 1.30056 ± 0.00750 | −0.15% | −2.05% | −0.51% | +0.34% |
| 139 K | 1.92572 | 1.91802 ± 0.00785 | +0.40% | −1.24% | −0.40% | +0.52% |

Errors are prediction minus simulation divided by simulation. The signed differences in
pressure are −1.92 ± 10.14 and +7.70 ± 11.54 kPa including both sampling errors. The
predicted slope was 78.39 kPa/K against a simulated secant of 77.18 kPa/K (+1.56%).
All nine [numerical checks](diagnostics/thermal.json) cleared their respective limits of
3%, 8%, 3%, 2% and 10%. The two peaks remained resolved for each seed and pooled pair.
The two low-density estimates both fell short. The lower temperature miss is about two
combined sampling errors. A local expansion can miss curvature.

[response.py](response.py) uses only 135 K samples. Write E = U/k, a = log z and
S = E/T² + N a′. For each branch b, differentiating the restricted sum gives

- `(log Ξᵦ)′ = ⟨S⟩ᵦ`
- `(log Ξᵦ)″ = Varᵦ(S) − 2⟨E⟩ᵦ/T³ + ⟨N⟩ᵦ a″`
- `⟨N⟩ᵦ′ = Covᵦ(N,S)`

Equate the first derivatives across branches to obtain a′, then the second derivatives
to obtain a″. Include the within-count energy variance. Predict log activity and pressure to
second order, densities to first order. The pressure derivative agrees with ΔH/(T ΔV).
[Tests](test_response.py) also compare both derivatives with fresh exact sums for a finite
two-level model. For related methods see the NIST discussion of
[extrapolating number distributions](https://pages.nist.gov/thermoextrap/examples/usage/basic/Macrostate_Dist_Extrap.html).

## Where is the energy error?

**The fluid approximation makes the liquid too strongly bound in a direct test on its own
nitrogen interaction.** At 148.78 K, it predicts 4.404 kJ/mol for the vapor minus liquid internal
energy. Four independently seeded pairs of simulations give 3.230–3.272 kJ/mol. The same discrepancy
appears at 157.04 K. These are comparisons between two calculations using the same electronic data.
They do not establish the equilibrium densities of real nitrogen.

The test holds the original 9 Å cutoff MP2 model, temperature and both predicted densities fixed.
This separates the approximation for the fluid from uncertainty in the underlying dimer energies.
The [energy balance](diagnostics/balance.json) reports residual internal energies relative to
isolated rigid molecules. The common kinetic terms cancel. Values are kJ/mol, rounded.

| T | Phase | Density (mol/L) | Fluid approximation | Direct sampling, range of four runs |
|---|---|---:|---:|---:|
| 148.78 K | Vapor | 2.857 | −0.755 | −0.770 to −0.747 |
| 148.78 K | Liquid | 19.857 | −5.159 | −4.042 to −3.990 |
| 157.04 K | Vapor | 4.558 | −1.159 | −1.139 to −1.117 |
| 157.04 K | Liquid | 16.640 | −4.178 | −3.399 to −3.336 |

The two temperatures have different evidentiary roles.

- **Exploration at 157.04 K.** The [initial pressure test](diagnostics/pressure.json) used 64 and
  125 molecules per periodic box. Each of two seeds per size and density ran 600 equilibration
  sweeps and 2,400 production sweeps. The pressure difference changed sign with size. The enthalpy
  difference of 2.82–2.84 kJ/mol versus the predicted 3.59 motivated the second test. The longest
  estimated energy correlation scale was 285 sweeps, exceeding the 200-sweep blocks.
- **Energy test at 148.78 K.** Before sampling, fc-bd-001-j2ssf #1889 specified a reduction of at
  least 10% of the predicted internal energy difference and more than three combined block standard
  errors for every size and seed pair. [All four comparisons](diagnostics/energy.json) met that
  criterion. The reduction was 25.7–26.7%. Two seeds each at 125 and 216 molecules per box used
  2,400 equilibration sweeps and 9,600 production sweeps. Eight 1,200-sweep blocks gave standard errors
  of 0.011–0.019 kJ/mol for the energy differences. Energy correlation scales were 55–404 sweeps.
  Finite-size bias, incomplete mixing and angular discretization remain outside those errors.

**Pressure and chemical potential remain inconclusive.** Neither temperature cleared the pressure
criterion of a common direction beyond three block standard errors for every size, seed and step.
The estimated liquid minus vapor chemical potential at 148.78 K ranged from −0.003 to +0.048 in
units of kT. The liquid insertion weights had effective fractions of just 0.55–0.82% even before
allowing for correlation. A near-zero difference cannot on its own establish coexistence.

### How the direct check works

[pressure.py](pressure.py) sends the original radial cubic coefficients and angular cells to
[rotors.mjs](rotors.mjs). Each molecule carries a single unit axis for all its neighbors.
Metropolis moves translate one center or redraw its axis at fixed volume and temperature.
One sweep visits every molecule. The nearest periodic image suffices even after compression.
The sampling uses the same cell convention as the independent B₃ test. It cannot resolve
variations inside a cell.

For each saved configuration rescale all center distances by `exp(δ/3)` to test a change δ in
log volume. Recompute the energy, including pairs crossing the cutoff. With
`W(δ) = ⟨exp(−ΔU/kT)⟩`, estimate `Z = 1 + [log W(δ) − log W(−δ)]/(2Nδ)`
at δ = 0.002 and 0.004. An infinite core precludes exact expansion reweighting at contact.
The nitrogen grid's lowest energy at the 2.4 Å core edge exceeds 7,650 K, so the estimate
neglects that suppressed contribution. The exact two-hard-sphere test uses compression only.
Sixteen [Widom insertions](https://stp.clarku.edu/simulations/widom/index.html) per sweep estimate
the excess chemical potential. Each pressure and insertion estimate uses the logarithm of the
mean weight, with first-order block errors and paired autocovariance diagnostics.

To compare the phase energies separately, differentiate the residual Helmholtz energy at fixed
number density and check the difference against `ΔH − PΔV`. [Tests](test_pressure.py)
also compare 4,096 random poses with the independent spline and cell routines, recover the
ideal gas and finite hard-sphere limits, and check the exact states displayed in the diagram.
These calculations test issued points. A new coexistence prediction still requires a free energy
across densities, consistent chemical potentials, finite-size scaling and competing phases.

## Results frozen before source lookup

| Species | Critical temperature | Critical pressure | Normal boiling point at 101325 Pa | Screen |
|---|---:|---:|---:|---|
| N₂ | 171.06 K (+35.5%) | 5.055 MPa (+48.8%) | 109.05 K (+40.9%) | 0/3 |
| H₂ | 28.78 K (−13.3%) | 1.232 MPa (−5.2%) | 20.61 K (reference missing) | 2/3, incomplete |

Signed errors are relative to the medians from the WebBook [nitrogen](https://webbook.nist.gov/cgi/cbook.cgi?ID=C7727379&Mask=4#Thermo-Phase)
and [hydrogen](https://webbook.nist.gov/cgi/cbook.cgi?ID=C1333740&Mask=4#Thermo-Phase) phase tables.
The screens are 15%, 35% and 15% in column order. The scorer takes one vote per work. For N₂, it
retains the two discrepant Cardoso pressure rows as a single within-work median, keeps their full range
and excludes Weber's borrowed, unobserved critical temperature. There are three, three and two works
respectively. The N₂ pressure range spans about elevenfold. Neither removing that work nor taking its
two rows as separate observations would rescue the primary forecast. Some publications are compilations
and may share original experiments. Hydrogen has one historical determination each for the critical
properties, both indirect, with unresolved spin composition. There is no eligible boiling row.

A separate comparison with [NBS Technical Note 641, table 11-2](https://nvlpubs.nist.gov/nistpubs/Legacy/TN/nbstechnicalnote641.pdf#page=104)
puts H₂ boiling within 1.1% for normal hydrogen. That comparison stays outside the screen.
The heat of vaporization at each model's own normal boiling point exposes a further problem.
N₂ gives 11.75 kJ/mol, about 110% above [Giauque and Clayton's calorimetry](https://doi.org/10.1021/ja01339a024)
as reported in the WebBook. The adjacent vapor-pressure-derived estimate also falls well below
the prediction. H₂ gives 1.57 kJ/mol, about 73% above the median of the two nearby normal-hydrogen
entries in [NBS TN 641, table 9-5](https://nvlpubs.nist.gov/nistpubs/Legacy/TN/nbstechnicalnote641.pdf#page=89).
The hydrogen comparison uses a compilation and 4.184 J/cal. The diagnostic compares heats near each
system's boiling condition, which can correspond to very different temperatures.

### Controls and numerical sensitivity

Signed errors in percent in the same order. A dash means no resolved endpoint. The final column
uses the supplementary normal-hydrogen comparison. Nothing in that column contributes to a pass.

| Model | N₂ Tc | N₂ Pc | N₂ Tb | H₂ Tc | H₂ Pc | H₂ Tb, extra |
|---|---:|---:|---:|---:|---:|---:|
| Primary | +35.5 | +48.8 | +40.9 | −13.3 | −5.2 | +1.1 |
| 9 orientations | +35.7 | +49.0 | +41.1 | −13.3 | −5.3 | +1.0 |
| Double zeta | +19.1 | +24.2 | +25.3 | −35.2 | −37.6 | −21.0 |
| Cutoff 9 Å | +31.0 | +43.4 | +37.9 | −15.5 | −7.6 | −0.7 |
| Hartree–Fock | — | — | — | — | — | — |
| First-order attraction | +3.7 | +11.9 | −4.6 | −33.2 | −28.5 | −26.8 |
| 32 radial nodes per interval | +35.5 | +48.8 | +40.9 | −13.3 | −5.2 | +1.1 |

First-order attraction replaces only the attractive Mayer function by its linear term. It meets the
three nitrogen tolerances and misses two hydrogen temperatures. Picking a different approximation for
each molecule after the comparison would erase that transfer failure. Hartree–Fock produced no
subcritical loop on either search interval. Doubling radial quadrature moved each primary temperature
by less than 0.001 K. The smaller electronic basis moved Tc by 20.71 K and 7.29 K respectively.
These are sensitivities of the calculation. They do not bound the errors of a new prediction.

## From a graph to two densities

1. [molecule.ts](molecule.ts) uses the existing FrankenChemistry Rust/WASM graph parser. The pilot
   accepts just two neutral, unlabeled, closed-shell diatomics. The electronic calculation uses their
   nuclear identities. The graph's mass and any measured property cards play no part in it.
2. [surface.py](surface.py) minimizes the isolated bond energy at density-fitted MP2 with aug-cc-pVTZ.
   The calculated bonds are 1.114215 Å and 0.737438 Å. For each rigid pose it subtracts both fragment
   energies in the full dimer basis, with ghost functions on the other molecule. One core orbital per
   real nitrogen is frozen. Hydrogen has none. Each grid includes the same-geometry RHF control.
   The primary and double-zeta grids each have 24 orientations and 21 radii. A coarser orientation
   grid has 9 × 21 poses. Total across both molecules is 2,394 distance–orientation samples.
3. [fluid.py](fluid.py) interpolates each pose in radius, assumes exclusion below 2.4 Å and truncates
   at 14 Å. For number density ρ and temperature T, integrate
   `B₂ = 2π ∫ r² ⟨1 − exp(−U/kT)⟩ dr` over rotations and radius. Write `B₂ = 4b − D` where
   `4b` is the repulsive contribution and `D` the magnitude of the attractive contribution.
   Using packing fraction `η = bρ`, the residual Helmholtz energy per particle in units of kT is
   `η(4−3η)/(1−η)² − (D/b)η`. This combines the
   [Carnahan–Starling hard-sphere approximation](https://doi.org/10.1063/1.1672048) with an attraction
   that matches the computed dilute coefficient. The density dependence beyond B₂ is an assumption.
4. [forecast.py](forecast.py) finds merging spinodals and solves equality of pressure and chemical
   potential on the two mechanically stable branches. It evaluates heat from a fixed-density derivative.
   Tests independently check the pressure derivative, common tangent, Maxwell area, dilute limit and
   Clapeyron equation. The temperature scan is 30–600 K for N₂ and 8–600 K for H₂. Coexistence is
   conditional on the fluid phases. There is no crystal competitor, nuclear quantum motion, spin
   conversion, molecular flexibility or nonadditive electronic energy.

## Where the prediction breaks

**Pair physics.** At 100, 150, 200, 250, 300 and 400 K the frozen primary B₂ errors in cm³/mol are

| Molecule | 100 K | 150 K | 200 K | 250 K | 300 K | 400 K | Mean absolute error |
|---|---:|---:|---:|---:|---:|---:|---:|
| N₂ | −82.69 | −41.17 | −27.44 | −20.28 | −16.34 | −11.30 | 33.20 |
| H₂ | +10.93 | +8.07 | +6.32 | +5.24 | +4.48 | +3.52 | 6.43 |

N₂ uses the six matching [Battino, Rettich and Tominaga table 1](https://srd.nist.gov/JPCRD/jpcrd249.pdf#page=6)
entries. H₂ uses linear interpolation between the bracketing **normal** hydrogen noninteger-temperature
PVT-derived rows of [Goodwin et al. table 2](https://nvlpubs.nist.gov/nistpubs/jres/68A/jresv68An1p121_A1b.pdf#page=2).
No extrapolation or use of the para series. Predicted B₂ has the wrong sign for N₂ at 400 K and H₂ at
100 K. The reference selection and analysis are retrospective. The model already disagrees in a regime
that does not use the dense approximation. B₂ alone cannot isolate electronic correlation, the repulsive
wall, anisotropy, truncation or the classical treatment of nuclear motion.

**Density dependence.** Expanding the fluid equation forces `B₃ = 10b²`. [triangle.py](triangle.py)
independently estimates B₃ for three rotors on the *same* classical, pair-additive surface. The
[triangle integral](https://ronlevygroup.cst.temple.edu/courses/2020_fall/chem5302/lectures/lecture-notes-7.pdf#page=5)
uses `−8π²/3 ∫ r s t ⟨f₁₂ f₁₃ f₂₃⟩ dr ds dt` over valid side lengths, with
`f = exp(−U/kT) − 1`. The first pass sums products of independent angular means on a midpoint mesh.
The second samples a single orientation per vertex, maps it to angular cells with the original quadrature
weights and integrates the difference. Terms linear in centered edge fluctuations have zero conditional
mean. The correction includes pair and triple products of those fluctuations.

| Molecule and model temperature | Closure | Independent orientations on each edge | Shared rotors ± sampling SE |
|---|---:|---:|---:|
| N₂ at 109.05 K | +1831 | −3846 | −3172 ± 29 |
| N₂ at 171.06 K | +1736 | +1812 | +1988 ± 9 |
| H₂ at 20.61 K | +872 | +263 | +405 ± 10 |
| H₂ at 28.78 K | +827 | +947 | +983 ± 4 |

Units are cm⁶/mol². Each estimate uses 2,800 radial points and eight independently scrambled Sobol
rules of 65,536 points. The SE describes scramble variation only. Halving the mesh changed those estimates
by less than 3 cm⁶/mol². Using the coarser angular surfaces at their own boiling points gave −3238 and +378.
A short-cutoff cross-check initially gave the opposite sign for N₂ at 110 K. The independent-edge values
at 6, 7, 9 and 14 Å are about +240, −1406, −3201 and −3444. Both 6 and 14 Å cases remain in the direct
product regression. These diagnostics show that the closure fails to reproduce even its pair model's next
virial coefficient. A third-order density series alone cannot establish liquid stability.

### Can a higher electronic approximation explain the direction of the error?

After the reveal, fc-bd-001-ii8y0 specified three orientations per molecule. Rank all 24 minima
on the smaller basis by increasing MP2 energy, then take ranks 1, 12 and 24. Recompute each at its
original separation and bond length with density-fitted CCSD(T), both ghost fragments and the same
core policy. The six MP2 replays match to within 0.000002 K. Energies below are divided by Boltzmann's
constant. A positive change means weaker attraction.

| Species | Rank | Separation (Å) | MP2 (K) | CCSD (K) | Triples (K) | CCSD(T) (K) | Change from MP2 (K) |
|---|---:|---:|---:|---:|---:|---:|---:|
| N₂ | 1 | 4.12 | −160.34 | −84.96 | −32.76 | −117.71 | +42.63 |
| N₂ | 12 | 3.80 | −135.23 | −52.50 | −32.16 | −84.66 | +50.57 |
| N₂ | 24 | 4.80 | −56.99 | −15.97 | −17.44 | −33.41 | +23.59 |
| H₂ | 1 | 3.64 | −28.29 | −29.43 | −3.86 | −33.30 | −5.01 |
| H₂ | 12 | 3.80 | −15.32 | −16.84 | −4.32 | −21.16 | −5.84 |
| H₂ | 24 | 3.96 | −7.11 | −8.85 | −1.75 | −10.60 | −3.49 |

The predicted direction holds at all six sampled minima. The [electronic](correlation.py) and
[virial outputs](diagnostics/) support testing a distance- and orientation-dependent correction.
These six related samples cannot establish the size or even sign of the integrated correction.
The test used aug-cc-pVDZ, while the primary predictions used aug-cc-pVTZ. The one-worker
calculation took about 389 s for N₂ and 4 s for H₂. The primary forecasts remain unchanged.

### Does the correction transfer across distances and densities?

**Partly.** For H₂ the mean absolute error in B₂ fell from 6.43 to 2.07 cm³/mol. Yet the predicted
normal boiling point moved from 20.61 to 26.73 K, increasing the error against the
[supplementary NBS comparison](https://nvlpubs.nist.gov/nistpubs/Legacy/TN/nbstechnicalnote641.pdf#page=104)
from +1.1% to +31.1%. The same classical fluid approximation gave Tc = 39.02 K, Pc = 1.796 MPa
and heat of vaporization = 2.189 kJ/mol. A better dilute coefficient at 100–400 K gives little
assurance about a liquid below 30 K. These are **post-reveal estimates** using the same two
reference tables as above. The original screens stand.

[hydrogen.py](hydrogen.py) calculated the same 858 H₂ poses at four electronic levels and reserved
72 additional poses for checking interpolation. All use the 0.754933 Å MP2 double-zeta bond.
The fine and coarse quadratures have 24 and 9 orientations and the same 26 radii from 1.8 to 19 Å.
Each calculation subtracts both ghost fragments. DZ and TZ denote aug-cc-pVDZ and aug-cc-pVTZ.
The composite adds the difference between CCSD(T) and MP2 at DZ to MP2 at TZ at each pose.
No coefficients were fitted. The first table reports signed B₂ errors and their mean absolute
value in cm³/mol against [Goodwin et al.](https://nvlpubs.nist.gov/nistpubs/jres/68A/jresv68An1p121_A1b.pdf#page=2).
The last column gives the classical boiling point in K for each model.

| H₂ | 100 K | 150 K | 200 K | 250 K | 300 K | 400 K | MAE | Tb |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| MP2 DZ | +17.57 | +13.04 | +10.43 | +8.79 | +7.61 | +6.03 | 10.58 | 16.17 |
| CCSD DZ | +15.31 | +11.48 | +9.22 | +7.80 | +6.76 | +5.36 | 9.32 | 17.62 |
| CCSD(T) DZ | +11.08 | +8.57 | +6.96 | +5.93 | +5.15 | +4.08 | 6.96 | 20.55 |
| MP2 TZ | +9.96 | +7.54 | +5.98 | +4.99 | +4.25 | +3.24 | 5.99 | 21.40 |
| Composite | +2.75 | +2.67 | +2.24 | +1.92 | +1.63 | +1.18 | 2.07 | 26.73 |
| CCSD(T) DZ with translation | +14.47 | +10.47 | +8.23 | +6.86 | +5.87 | +4.57 | 8.41 | — |
| Composite with translation | +6.46 | +4.69 | +3.57 | +2.89 | +2.37 | +1.68 | 3.61 | — |

The classical composite still has the wrong sign at 100 K. Its largest B₂ changes over these six
temperatures were 0.0028 cm³/mol for the angular rule, 0.269 for starting at 2.4 Å, 0.2485 for
ending at 14 Å and less than 10⁻⁹ for doubling the radial quadrature. For MP2 TZ on the original
radial domain, changing only the H₂ bond to the DZ optimum moved B₂ by −0.75 cm³/mol at 100 K.

**Independent electronic checks.** At 2.82, 3.56 and 5.75 Å the angularly weighted mean absolute
errors of the H₂ composite interpolant were 1.500, 0.183 and 0.00040 K. Across all orientations
the maxima were 1.908, 0.388 and 0.0011 K. These checks isolate radial interpolation. A separate
test of the electronic approximation in [probes.py](probes.py) used direct CCSD(T) TZ at three
orientations and four radii. Composite minus direct ranged from +2.68 to +3.31 K at 2.95 Å and
+0.061 to +0.699 K at 3.64 Å. Absolute discrepancies at 4.8 and 7.7 Å were below 0.138 and 0.0054 K.
This leaves a systematic error in the repulsive region. All twelve differences appear in
[comparison.json](diagnostics/comparison.json). These selected poses cannot bound the full integral.

**Nitrogen.** The original DZ grid also changed the bond to 1.131709 Å. Another 504 DZ poses hold
it at the TZ value, 1.114215 Å. At 100 K the change of geometry increases B₂ by 14.79 cm³/mol.
Changing from DZ to TZ at this same bond then decreases it by 58.42 cm³/mol. The smaller
experimental error of DZ is insufficient evidence for selecting it. Errors below use
[Battino et al.](https://srd.nist.gov/JPCRD/jpcrd249.pdf#page=6) in the same units and order.

| N₂ MP2 | 100 K | 150 K | 200 K | 250 K | 300 K | 400 K | MAE |
|---|---:|---:|---:|---:|---:|---:|---:|
| DZ at DZ bond | −39.06 | −20.49 | −13.89 | −10.07 | −8.02 | −5.06 | 16.10 |
| DZ at TZ bond | −24.27 | −12.87 | −8.83 | −6.30 | −5.03 | −2.95 | 10.04 |
| TZ at TZ bond | −82.69 | −41.17 | −27.44 | −20.28 | −16.34 | −11.30 | 33.20 |
| TZ, 9 angles | −82.98 | −41.30 | −27.53 | −20.35 | −16.39 | −11.34 | 33.31 |
| TZ, end at 19 Å | −85.19 | −42.84 | −28.69 | −21.28 | −17.17 | −11.92 | 34.51 |
| TZ with translation | −81.21 | −40.66 | −27.17 | −20.11 | −16.22 | −11.22 | 32.77 |

The N₂ TZ probes used all 24 orientations at 3.40, 4.22 and 5.75 Å to check interpolation
(weighted mean absolute errors 0.487, 0.478 and 0.013 K) and at 16 and 19 Å to extend the tail.
The extended tail worsens the original error. No extrapolation beyond the last radius was used.

**Translation alone.** [nuclear.py](nuclear.py) uses closed Gaussian paths for the relative motion
of two distinguishable molecules, following the [path integral formulation](https://nvlpubs.nist.gov/nistpubs/jres/114/5/V114.N05.A01.pdf#page=4).
At each temperature the central potential has dimensionless action
`−log ⟨exp(−U/kT)⟩`, preserving the classical angular average. The calculation uses
half the midpoint molecular mass from the graph for the reduced coordinate. For each path compare
the mean of the Boltzmann factors with the exponential of the mean negative action. Integrating
the difference gives a nonnegative correction to B₂ in the infinite-domain limit. The radial
anchor extends four free-path scales beyond the last radius.

Eight independent repetitions of 8,192 paths each used nested 16, 32 and 64 slices. The H₂
composite correction was +3.709 ± 0.048 at 100 K and +0.502 ± 0.006 cm³/mol at 400 K.
The largest 32-to-64 change was 0.0045 cm³/mol. Errors here describe sampling only. This central
control omits rotation, exchange, nuclear spin, vibration and many-body interactions.
The correction was applied only to B₂. [virial.json](diagnostics/virial.json)
contains all six temperatures, the sensitivity runs and the classical phase predictions.

## Does quantum rotation explain the hydrogen error?

**It makes the discrepancy larger.** The second virial coefficient B₂ sets the leading
correction to the ideal gas pressure. On the original 24-angle composite interaction the
new calculation predicts a larger B₂ than the central translation control at all six
temperatures. At 100 K, keeping the molecular axes fixed while moving their centers gives
4.034 cm³/mol. Letting both axes rotate gives 4.248. Both exceed the existing experimental
comparison. The new energies and path calculations never read a fluid reference table.

| T (K) | Classical | Central translation | Coupled, normal H₂ | Coupled − central | Coupled − experiment |
|---|---:|---:|---:|---:|---:|
| 100 | 0.199 | 3.915 | 4.248 ± 0.030 | +0.332 ± 0.013 | +6.801 |
| 150 | 9.167 | 11.200 | 11.380 ± 0.017 | +0.180 ± 0.004 | +4.885 |
| 200 | 12.990 | 14.323 | 14.428 ± 0.011 | +0.105 ± 0.002 | +3.679 |
| 250 | 14.947 | 15.932 | 16.008 ± 0.008 | +0.076 ± 0.002 | +2.980 |
| 300 | 16.043 | 16.796 | 16.853 ± 0.002 | +0.056 ± 0.002 | +2.436 |
| 400 | 17.058 | 17.568 | 17.604 ± 0.002 | +0.036 ± 0.001 | +1.728 |

All coefficients are cm³/mol. The last column uses the earlier normal-hydrogen
[Goodwin comparison](https://nvlpubs.nist.gov/nistpubs/jres/68A/jresv68An1p121_A1b.pdf#page=2).
Each of eight independent blocks contains 8,192 paths per temperature. Standard errors for
differences use the paired blocks. The coupled shift relative to central translation exceeded
both 0.1 cm³/mol and three standard errors at 100, 150 and 200 K. The largest changes for
32 to 64 slices, 24 to 9 angular cells and a smooth angular representation were 0.0103,
0.0288 and 0.0267 cm³/mol. Some differences are statistically detectable despite falling
below the declared size threshold. All six central replays agree with the older independent
translation calculation within three combined standard errors. See fc-bd-001-u22wf #1900
and [the full results](diagnostics/rotors.json).

### How spin enters the calculation

Use a closed Gaussian path for the relative position and an independent spherical path for
each freely rotating molecule. At every step evaluate the same electronic interaction using
the two current axes and the current separation vector. The orientation-averaged potential
serves as a variance control. See the [rigid-rotor formulation and parity discussion](https://tsapps.nist.gov/publication/get_pdf.cfm?pub_id=960106#page=7).

[rotor_paths.py](rotor_paths.py) builds the directed free-rotor kernel
`K(t,c) = Σⱼ (2j+1) exp[−t j(j+1)] Pⱼ(c)`, with c the cosine between axes. The total
dimensionless time is ℏ²/(2 I kT), using the graph mass and the computed bond for the moment
of inertia. Sample paths ending on the initial axis or its antipode in proportion to K(t,+1)
and K(t,−1). Recursively sample each midpoint with density proportional to the product of
the two half-time kernels. The proposal is an exponential about the bisector. A tabulated
residual corrects it by rejection. The kernel calculation truncates the rotational sum
above j = ⌈√(48/t)⌉ and the scaled angle (1−c)/(2t) above 32.

For a homonuclear molecule the two closures add for even j and subtract for odd j.
Let s = +1 for direct closure and −1 for antipodal closure. Its free mean is the ratio of odd
to even rotational partition functions. For ortho fraction x, weight each molecular path by
`1 − x + x s/⟨s⟩`. Multiply the two weights before averaging. Keeping negative contributions
is essential. The normal mixture fixes x = 0.75. The offline diagram can evaluate other
mixtures by combining the two like and one unlike pair contributions within each block.

[coupled.py](coupled.py) adds the path correction to the classical integral. Each path
contributes the mean single-slice Boltzmann factor minus the Boltzmann factor of its mean
energy, integrated with 2πr² dr. The main angular cells retain their original weights.
The [smooth control](angular.py) projects the radial cubics onto exchange-symmetric even
angular functions through degree four. It drops the fourth azimuthal harmonic, which vanishes
at the sampled angles. [Tests](test_coupled.py) check the free heat kernel, midpoint law,
axis reversal, isotropic recovery and an independent finite-slice spherical harmonic
diagonalization in a P₂ field, including both parity sectors.

### Does the electronic basis matter more?

At 100 K the basis effect is about six times the coupled shift from central translation.
[hydrogen_basis.py](hydrogen_basis.py) evaluated both ghost fragments at [234 geometries](diagnostics/H2.qz.json)
on the nine-angle grid at the same H₂ bond. This changes only the MP2 basis in the composite.
[hydrogen_check.py](hydrogen_check.py) used identical free paths across bases and reproduced
every coarse and central block at all three resolutions.

| Nine angles, same bond | B₂ at 100 K | B₂ MAE across six temperatures | Classical Tb (K) |
|---|---:|---:|---:|
| Classical composite TZ | +0.202 | 2.067 | 26.72 |
| Classical composite QZ | −2.056 | 0.781 | 28.56 |
| Coupled composite TZ | +4.276 | 3.764 | — |
| Coupled composite QZ | +2.166 | 2.524 | — |

The coupled TZ minus QZ shift is 2.111 ± 0.006 cm³/mol at 100 K. All three basis
comparisons, including uncorrected MP2, fail the predeclared stability test (#1902).
The QZ quantum errors remain positive at +4.72, +3.40, +2.49, +1.97, +1.56 and +1.01.
[The complete comparison](diagnostics/H2.basis.json) retains both bases. A cancellation
between missing quantum motion and missing electronic attraction could make a classical
calculation appear accurate. The DZ correlation correction remains approximate. Both
studies omit intramolecular vibration and exchange of entire molecules. These gas
calculations do not resolve liquid hydrogen near its boiling point.

## Does the small-basis correction transfer to hydrogen?

The original nine-angle calculation used a small-basis approximation to the
CCSD(T) minus MP2 interaction. We can test that step directly while preserving the bond
length, angular weights, electronic solver settings and quantum paths. At each pose
[hydrogen_cc.py](hydrogen_cc.py) evaluates the dimer and both monomers in the full
pair basis, then subtracts the monomer energies. Every H₂ electron is active.
The primary grids cover the same 26 radii from 1.8 to 19 Å. At each of nine orientations
we reserve three additional separations, 2.82, 3.56 and 5.75 Å, for a separate test.
No interpolant uses those energies until the final radial sensitivity control.

[correlation_check.py](correlation_check.py) compares six surfaces at six temperatures.
The direct TZ calculations use CCSD and CCSD(T) respectively, to isolate perturbative
triples. Keeping MP2 at either TZ or QZ, we can change the correction from DZ to TZ.
At QZ the result still uses a transferred increment. The sixth surface repeats
direct TZ CCSD(T) after inserting all 27 extra samples. The same free paths and
eight blocks are used for every difference. The classical radial integrals split
at every knot of **both** curves to expose cancellation across separations.
The protocol and thresholds were fixed in fc-bd-001-pnwuu #1911.

**The small basis changes the answer appreciably.** At 100 K, replacing the DZ
increment by direct TZ correlation lowers the quantum B₂ by 0.836 ± 0.002 cm³/mol.
Changing the underlying MP2 basis with the TZ increment held fixed lowers it by a
further 2.144 ± 0.006. The latter shift is still too large for convergence.

| Electronic interaction | Classical B₂ at 100 K | Quantum B₂ at 100 K | Quantum B₂ MAE | Classical Tb (K) |
|---|---:|---:|---:|---:|
| MP2 TZ + DZ increment | +0.202 | 4.276 ± 0.036 | 3.764 | 26.72 |
| Direct CCSD TZ | +5.527 | 9.347 ± 0.031 | 6.584 | 22.69 |
| Direct CCSD(T) TZ | −0.676 | 3.441 ± 0.037 | 3.272 | 27.38 |
| Direct CCSD(T) TZ with extra distances | −0.686 | 3.439 ± 0.037 | 3.276 | 27.37 |
| MP2 QZ + DZ increment | −2.056 | 2.166 ± 0.039 | 2.524 | 28.56 |
| MP2 QZ + TZ increment | −2.973 | 1.297 ± 0.040 | 2.017 | 29.26 |

B₂ and its mean absolute error are in cm³/mol. The errors use the earlier normal
hydrogen comparison at 100, 150, 200, 250, 300 and 400 K. For direct CCSD(T) TZ
the signed quantum errors are +5.99, +4.31, +3.21, +2.58, +2.09 and +1.44. For MP2 QZ
with the TZ increment they are +3.85, +2.78, +2.00, +1.56, +1.19 and +0.71.
The classical MAE of the latter is just 0.399. Omitting nuclear motion can therefore
give a misleading impression of agreement. The boiling estimates use a classical
fluid and give no evidence for a quantum liquid.

Both changes of correlation basis stay inside the B₂ magnitude limit at all six
temperatures, but the classical TZ calculation changes sign at 100 K. Adding
perturbative triples changes the 100 K quantum coefficient by −5.906 ± 0.011 and
also reverses the classical sign. The triples and MP2 basis controls both exceed
the magnitude limit. Moving from 32 to 64 slices changed the quantum integral by
at most 0.0095 across all six interactions and temperatures.

The [261 counterpoise calculations](diagnostics/H2.cc-tz.json) took 509 s on six
workers with peak memory below 388 MiB per worker. All 234 original MP2 values
reproduced exactly. All 27 reserved energies passed the larger of 0.2 K and 10%
of their absolute value. At 2.82 Å every interpolated energy was high by
1.33–1.81 K. Inserting the extra knots changed quantum B₂ by at most 0.0092 cm³/mol.
The [full diagnostics](diagnostics/H2.correlation.json) preserve each error and all
path blocks. The original mesh and refined mesh remain separate.

For the classical MP2 basis change with the same TZ increment at 100 K, contributions
to ΔB₂ below 2.95 Å, from 2.95 to 3.64, from 3.64 to 5.50 and above 5.50 Å were
−0.364, −1.370, −0.550 and −0.013 cm³/mol. This points to the **2.95–3.64 Å**
range for an independent higher-basis check. It accounts for about 60% of the signed
change. This decomposition describes the classical integral. Quantum paths visit
several intervals. Cutting direct TZ at 14 Å instead of 19 Å moved classical B₂
by up to 0.2503 cm³/mol, leaving the long-range tail relevant as well.

## Can nine poses predict the next hydrogen basis?

**Yes on the reserved H₂ grid.** Given the earlier TZ and QZ energies, nine additional
MP2 calculations in the larger aug-cc-pV5Z basis predicted all 225 reserved values within
the specified tolerance. A simpler extrapolation missed four energies and gave a more
accurate second virial coefficient at all six temperatures. The distance dependence
of the errors explains how both results can hold.

[Before computing the new energies](diagnostics/H2.5z-lock.json) we fixed the bond,
orientations, radii, basis, scoring and two predictions (#1957 and #1958). The
experimental comparisons were already known. The new electronic calculations were
held out. All surfaces use the same CCSD(T) minus MP2 correction at TZ. The calculation
therefore tests the MP2 basis step alone.

Let D be the MP2 energy at QZ minus the value at TZ for the same pose. Add a multiple
of D to QZ. The [inverse-cube rule](quintet_lock.py) uses the same multiplier
(5⁻³ − 4⁻³)/(4⁻³ − 3⁻³) everywhere. The nine-pose rule evaluates 5Z at 3.32 Å once
per orientation. Divide its change from QZ by D at that distance, then use this
multiplier at all other distances for that orientation. Both rules use the original
26 radial knots. A separate control applies the inverse-cube rule directly to B₂.

| Method | Reserved MP2 energies within tolerance | Mean absolute error (K) | Quantum B₂ at 100 K | Error vs full 5Z ± paired SE |
|---|---:|---:|---:|---:|
| Reuse QZ | 218/225 | 3.003 | 1.29691 | +0.79363 ± 0.00173 |
| Inverse cube | 221/225 | 0.472 | 0.50984 | +0.00655 ± 0.00051 |
| Nine poses | 225/225 | 0.316 | 0.61590 | +0.11261 ± 0.00032 |
| Extrapolate B₂ | — | — | 0.53345 | +0.03016 ± 0.00044 |
| Direct MP2 5Z with TZ increment | — | — | 0.50329 ± 0.04152 | — |

B₂ is in cm³/mol. The MP2 tolerance is the larger of 0.2 K and 10% of the absolute
direct energy. The inverse-cube rule **failed** its all-pose test with 230/234.
All four misses were at 3.15 Å, with errors from −0.50 to −0.21 K. The nine-pose
maximum absolute error was 5.26 K in the repulsive region where the tolerance grows.
The [full results](diagnostics/H2.5z-score.json) preserve each signed difference.

Both energy predictions and the direct extrapolation of B₂ met all twelve integral
checks. The sign had to agree and each absolute error had to be at most 0.20 cm³/mol,
including three paired standard errors for the quantum estimate. The paths use eight
blocks of 8,192 draws at each temperature and the earlier 16, 32 and 64 slices.
At 100 K the classical inverse-cube errors in the four bands separated by 2.95,
3.64 and 5.50 Å were −0.02918, −0.07391, +0.06087 and +0.03644. They sum to −0.00579.
The nine-pose errors beyond 3.64 Å alone add +0.12431. Quantum paths cross band edges.

At 100 K the 5Z step changed the classical integral by −0.840, including −0.429
between 2.95 and 3.64 Å. The quantum change was −0.794 ± 0.002. Both stayed within
the separate stability threshold of 1 cm³/mol or 5% of the absolute 5Z value,
whichever was greater, with no sign change at any temperature. This leaves the
correlation basis, orientation grid, finite cutoff and rigid bond open.

The [full grid](diagnostics/H2.5z.json) took 178.3 s with four single-thread workers,
peaking at 1,379 MiB per worker. Repeating the [nine calculations](diagnostics/H2.anchors.json)
in a separate copy lacking the full grid and its scores took 11.9 s with the same
worker count. [Prediction and path integration](diagnostics/H2.reduced.json) took
another 24.7 s including startup. The nine energies, both B₂ values at each temperature
and all 144 path estimates matched exactly. The cost comparison excludes the existing
TZ and QZ inputs. Rotating the coordinates and swapping the two fragments changed
the nine independently recomputed energies by at most 6.1 × 10⁻⁹ K.

## Can the spin mixture explain the remaining error?

**No in this rigid model.** The mean absolute error against the six previously
examined, interpolated normal hydrogen values fell from 2.017 to 1.567 cm³/mol
on changing QZ to 5Z. All six 5Z errors are positive. At 100 K the error is
+3.056 cm³/mol and the predicted sign is still wrong.

[Using the same paths](spin_range.py), compute the even-even, mixed and odd-odd
contributions separately. Average both orders of the mixed pair. For independent
odd fractions x on the two molecules the weights are (1 − x)², 2x(1 − x) and x².
At x = 0.75 all 144 normal-mixture values reproduced within 4 × 10⁻¹⁵ cm³/mol.
At each temperature check both endpoints and any interior vertex of the quadratic.
The [archived ranges](diagnostics/H2.spin.json) span 0.48955 to 0.54865 at 100 K.

The predeclared sensitivity test (#1959) expands both endpoints by three times the
largest component SE plus the largest absolute mean change from 32 to 64 slices.
The nonnegative mixture weights sum to one, so the norm of the centered block vector
cannot exceed the largest component norm. This accounts for shared sampling.
Even the expanded ranges missed all six comparisons. The lower endpoints stayed
0.454–2.886 cm³/mol above the earlier references. This check omits measurement and
interpolation errors, nuclear vibration and exchange of whole molecules. The width
is a sensitivity estimate. It gives no bound on all missing physics.

## What happens beyond 19 Å?

**The extrapolation failed at all 36 new poses.** At 100 K we predicted a change
of −0.16663 cm³/mol from adding the 19–40 Å interval. The calculation returned
−0.49167. Its last band, 32–40 Å, contributed −0.22037 to the classical integral,
more than any of the three closer bands. A small error in a weak interaction can
matter here because the integral weights it by the square of the separation.

The [forecast](diagnostics/H2.tail-lock.json) in #1963 fits the last two known
energies, at 16 and 19 Å, with A x⁵ + B x⁶ where x = 19 Å / r. Subtract the angular
mean from A and choose B to reproduce each 19 Å value exactly. The angular mean
of the fifth-power term then vanishes. We [computed](long_range.py) the interaction
at 22, 26, 32 and 40 Å for all nine angles, using MP2 5Z plus the TZ increment and
both counterpoise fragments in each basis. The [new energies](diagnostics/H2.tail.json)
took 99.6 s on four workers with peak memory below 1,506 MiB per worker.
Each prediction missed the larger of 5 microkelvin and 5% of the absolute result.

For the [direct shell integral](long_range_check.py), interpolate r⁵U linearly in
1/r between knots. The entire interior stays fixed. Integrate the Mayer function
and independently evaluate its first-order term. At 100 K they differ by less than
0.000003 cm³/mol. Use eight new blocks of 8,192 paths per temperature out to 40 Å
plus four thermal lengths. Pair the calculations with and without the extra
interaction on each path, taking the exponential difference before summing.
The [quantum change](diagnostics/H2.tail-score.json) differs from the classical
change by less than 0.000001 cm³/mol at 100 K. This close agreement says little
about errors in the common electronic energies.

The predeclared size limit of 0.25 cm³/mol failed at 100 and 150 K and held at
200, 250, 300 and 400 K. The 0.01 cm³/mol forecast tolerance failed at all six
temperatures in both treatments. The quantum comparisons include three paired SE.
We keep these results separate from the 19 Å calculation.

### Why does the last interval contribute so much?

**Part of the effect comes from the solver.** After seeing that failure we
specified a separate [precision test](tail_precision.py) in fc-bd-001-ps44u.
It repeats all 36 outer poses and the nine 19 Å endpoints. Tighten the
Hartree–Fock energy and gradient tolerances to 10⁻¹² and 10⁻⁹, and the coupled
cluster energy and amplitude tolerances to 10⁻¹³ and 10⁻¹¹. Keep the same
auxiliary bases. Independently evaluate conventional Hartree–Fock without
density fitting at 19 and 40 Å for the first orientation, with the same tighter
thresholds. The [47 calculations](diagnostics/H2.precision.json) took 468 s on
four single-thread workers with peak memory below 1,592 MiB per worker.

All three predictions for this follow-up held. At 40 Å the mean absolute change in
the TZ correction was 345.21 microkelvin (predicted above 200), while MP2 5Z
changed by only 0.004 microkelvin (predicted below 20). The contribution from
perturbative triples barely moved. At the first orientation, removing density
fitting from the Hartree–Fock calculation raised the energy by 225.99 microkelvin
at 19 Å and 105.14 at 40 Å (predicted above 50 in magnitude at 40 Å).
The latter difference alone exceeds the magnitude of the unfitted 40 Å interaction,
4.29 microkelvin. One orientation cannot determine an angular average.

| Settings for the classical 19–40 Å contribution at 100 K | ΔB₂ (cm³/mol) |
|---|---:|
| Original forecast | −0.166632 |
| Original solver | −0.491668 |
| Tighter settings beyond 19 Å, old 19 Å values | −0.250025 |
| Tighter settings at all five distances | −0.246590 |

With the old endpoint fixed, the outer energies alone account for 0.24164 cm³/mol
of the change. Recomputing the endpoint adds 0.00344. Only **3/36** of the original
predictions met the original tolerance against the tighter calculation.
The [comparison](diagnostics/H2.precision-score.json) leaves the quantum calculation
and the original failures untouched. That discrepancy motivated the following
tests of dissociation, reference fitting and correlation fitting separately.

## Can we predict the interaction without density fitting?

**36 of 36 reserved energies and four of four angular means met their tolerances.**
This is a new numerical test of conventional CCSD(T) with aug-cc-pVTZ (TZ).
The old fitted composite forecasts still scored 0/36 and 3/36. Those values, the
geometries and the experimental comparisons were known before this study.

The [design](diagnostics/H2.asymptote-lock.json) was fixed in #1965 before the
[calculation](dissociation.py). Keep the 0.754933 Å bond, all electrons, the same nine
orientations and full counterpoise with both ghost fragments. Use conventional
two-electron integrals throughout the primary calculation. With 92 atomic orbitals,
one dense fourth-order tensor takes about 547 MiB. A corresponding five-zeta tensor
would exceed the memory budget. The [105 calculations](diagnostics/H2.direct.json)
took 420 s on four single-thread workers, each peaking below 858 MiB.

[Fit](asymptote.py) only 11, 14, 16 and 19 Å. With x = 19 Å / r, divide the angular
mean by x⁶, then fit a line in x² through the 19 Å endpoint. For each orientation
subtract the angular mean, divide by x⁵ and interpolate a cubic in x. Remove numerical
roundoff in the weighted mean of each anisotropic coefficient. This allows a leading
direction-dependent quadrupole term while the mean starts at sixth order. The
[predictions](diagnostics/H2.asymptote-prediction.json) in #1968 came from a copy
containing only the 36 training rows, after the run finished and before scoring.

At 22, 26, 32 and 40 Å the largest error was **0.0585 µK** per pose and 0.0476 µK
for an angular mean. The limits were the larger of 5 µK and 5% per pose, or 0.5 µK
and 2% for a mean. Nine numerical zero controls at 400 Å gave a largest absolute
interaction of 0.01564 µK. Six tighter repeats with exchanged fragments and rotated
axes changed by at most 0.01452 µK. Both limits were 0.25 µK. The weakest absolute
reserved mean was over 1,200 times the larger control, above the required factor
of ten. The [scorer](dissociation_check.py) withholds integrals on a failed energy test.

| Angular mean interaction (µK) | 19 Å | 40 Å |
|---|---:|---:|
| Conventional TZ CCSD(T) | −1714.73 | −19.50 |
| Fit correlation only, same conventional orbitals | −1714.88 | −19.74 |
| Fit both reference and correlation in TZ | −1743.67 | −33.12 |
| Previous tightened MP2 5Z plus TZ increment | −1953.96 | −133.71 |

The [18 intermediate calculations](diagnostics/H2.asymptote-score.json) isolate
the two steps in TZ. At 40 Å fitting correlation alone changed the mean by −0.250 µK.
Fitting the reference as well changed it by a further −13.379 µK, including orbital
relaxation. The last row also changes basis, so the same decomposition cannot be
inferred from it.

## Where did the extra attraction come from?

**The auxiliary fit lost a small amount of electron charge.** At large separation
the Coulomb interaction omitted between two equal residual densities is approximately
δq²/r in atomic units. This predicts a negative error in the interaction energy.
Even a small inverse-distance term eventually overwhelms a sixth-order attraction
and would make the classical B₂ integral diverge. The isolated H₂ deficits were
0.00005411 electrons in TZ and 0.00015821 in 5Z. At 40 Å they predicted errors
of −12.23 and −104.56 µK, against −12.31 and −105.14 µK respectively.

The [correction](charge.py) changes the fitted two-electron operator. Let J be
the auxiliary Coulomb metric, B the three-centre integrals (auxiliary rows),
Q the integrated auxiliary functions grouped by fragment and S the target
overlaps. Give half of each orbital product to each of its two centres. Include
ghost centres in the same partition. With C = J⁻¹B, D = S − QᵀC and H = QᵀJ⁻¹Q,
the constrained coefficients C′ = C + J⁻¹QH⁻¹D satisfy QᵀC′ = S. Expanding the
robust expression BᵀC′ + C′ᵀB − C′ᵀJC′ gives BᵀC − DᵀH⁻¹D. Apply this rank-two
subtraction to both Coulomb and exchange during iteration. An [independent dense
test](check_charge_integrals.py) solves the full saddle point system for a smaller
dimer and ghost calculation and checks both contractions.

| RHF interaction error (µK) | Cases | RMS before | RMS after | Largest remaining |
|---|---:|---:|---:|---:|
| TZ, nine angles at 19, 24, 36 and 40 Å | 36 | 19.1035 | 0.0166 | 0.0737 |
| 5Z, first angle only at 19 and 40 Å | 2 | 176.2461 | 0.0122 | 0.0162 |

The [38 cases](diagnostics/H2.charge.json) include 18 new conventional references
at 24 and 36 Å. The 19 and 40 Å comparisons were already exposed. The isolated-charge
predictions agreed within 2.83% in all six comparisons (TZ means and 5Z single poses).
The limits in fc-bd-001-39y4s were 20% at 19 Å and 15% elsewhere. Both bases exceeded
the required 90% RMS reduction and met maximum residual limits of 1 and 5 µK
respectively. The [score](diagnostics/H2.charge-score.json) covers RHF only.
The run took 20.1 s on two workers. Repeating after releasing the temporary solver
override at each step reproduced every energy exactly.

## Does the fix survive the five-zeta MP2 calculation?

**Yes on the 19–40 Å interval.** Keep the charge constraint in the
[5Z reference](composite_tail.py), retain the original RI approximation to
MP2 correlation and add the conventional TZ CCSD(T) minus MP2 increment.
The increment was known. The new MP2 energies were reserved. This test
changes both the reference treatment and the source of the increment.

The [87 counterpoise cases](diagnostics/H2.constrained-5z.json) use the
same distances, angles, 400 Å control and six repeats as the conventional
test. The first attempt stopped in a DIIS eigensolve for a ghost at 14 Å.
Plain self-consistent iteration passed that case and its neighbors. The full
run used plain iteration throughout with unchanged convergence tolerances,
taking 107 s on three single-thread workers with peak memory below 1,354 MiB
per worker. The fit and gates were fixed in fc-bd-001-56grd. The
[prediction](diagnostics/H2.constrained-prediction.json) in #1969 used only
the 36 training rows after that run and before scoring.

| Against the new 5Z composite | Result |
|---|---:|
| Original two-distance forecast within tolerance | 7/36 |
| New expansion within tolerance | 36/36 |
| Angular means within tolerance | 4/4 |
| Largest absolute pose error | 0.302 µK or less |
| Largest 400 Å residual | 0.193 µK |
| Largest repeat change | 0.131 µK |

The weakest angular mean, −19.474 µK at 40 Å, exceeds the numerical control
by a factor of 100. At 100 K the predicted classical 19–40 Å contribution was
−0.131336 cm³/mol. The direct knots gave −0.131441, just +0.000439 relative to
the direct TZ knots. All [six integral checks](diagnostics/H2.constrained-score.json)
passed the 0.01 limit. The larger numerical floor leaves little margin under the
0.25 µK control. These two calculations share a conventional TZ correlation
increment. Their agreement cannot establish convergence of that increment,
the inner potential or the behavior past 40 Å. We retain the earlier conventional
TZ expansion for the matched calculation below.

## How much does the tail change the gas and liquid?

**The calculated normal hydrogen B₂ at 100 K falls from +0.5033 to +0.3698 cm³/mol.
It still has the wrong sign.** The [matched curve](matched_tail.py) retains MP2 5Z
plus the TZ increment through 11 Å. For s = (r − 11 Å) / 8 Å give the conventional
TZ expansion weight s²(3 − 2s) over the join. From 19 Å onward use that expansion
alone. The weight has zero slope at each end. Beyond 40 Å this is an extrapolation.
Neither the fitted reference nor the charge correction enters the outer expansion.

At 100 K the classical contributions in cm³/mol are +0.014065 over the join,
−0.131857 from 19 to 40 Å and −0.015721 beyond 40 Å. Interpolating the independent
direct knots on 19–40 Å instead gives −0.131880. All six differences are below
0.000023, against a limit of 0.01. Integration in reciprocal distance includes
the radial Jacobian. [Independent tests](test_matched_tail.py) integrate directly
in r through infinity and check every interval and join.

| T (K) | Quantum shift | Matched B₂ ± sampling SE | Signed error |
|---:|---:|---:|---:|
| 100 | −0.13351 | 0.3698 ± 0.0415 | +2.923 |
| 150 | −0.08901 | 8.6408 ± 0.0192 | +2.146 |
| 200 | −0.06676 | 12.2498 ± 0.0121 | +1.501 |
| 250 | −0.05341 | 14.1749 ± 0.0079 | +1.146 |
| 300 | −0.04450 | 15.2533 ± 0.0032 | +0.837 |
| 400 | −0.03338 | 16.3046 ± 0.0023 | +0.428 |

All entries after temperature are in cm³/mol. The [new path estimates](diagnostics/H2.matched-tail.json)
use eight independent blocks of 8,192 free paths per temperature, pairing the
cutoff and joined interactions on 16, 32 and 64 slices. Subtract the classical
change as a control, then add back its integrated value. The SE of the change
at 100 K is 1.22 × 10⁻⁸. The old inner estimate dominates the total sampling
uncertainty. Moving the join start to 14 or 16 Å changes the 100 K result by
−0.00557 or −0.00897. For every temperature, including three paired SE, these
sensitivities stayed within 0.05 and the quantum minus classical shifts within
0.001. The 32 to 64 slice mean shift changed by at most 3.7 × 10⁻⁹.
The predicted decrease of 0.10–0.25 at 100 K and positive sign held (#1966).
The six earlier interpolated comparisons give an MAE of 1.497, down from 1.567.
The classical MAE is 0.293. The cancellation with omitted nuclear motion persists.

| Classical [phase model](hydrogen_phase.py) | Normal boiling (K) | Critical T (K) | Critical pressure (MPa) |
|---|---:|---:|---:|
| 19 Å cutoff | 29.9455 | 44.5033 | 2.15691 |
| Matched tail | 29.9380 | 44.5472 | 2.15102 |

The [endpoint changes](diagnostics/H2.phase-tail.json) were −0.025%, +0.099%
and −0.273%, within the 1% prediction (#1967). Doubling quadrature order from
32 to 64 changed each by less than 0.0007%. The new pressure is still 65.5%
high and the critical temperature 34.3% high against the earlier comparisons.
The supplemental boiling estimate is 46.8% high. These curves omit nuclear
quantum motion. The calculation leaves the short-range interaction, correlation
basis, angular resolution, bond vibration and dense fluid approximation unresolved.

## What changes when the correlation basis grows?

**The predicted decrease failed.** At 100 K the matched rigid-rotor estimate
rose from +0.3698 to **+0.4500 ± 0.0415 cm³/mol**. The sign is still wrong.
At the original 19 Å cutoff the change was +0.08605 ± 0.00038 against a
prediction of −1.00 to −0.05. In contrast, the inexpensive interpolation
predicted every reserved energy within tolerance and reproduced the integral
to within 0.006 cm³/mol at all six temperatures.

Both long-range calculations used the same triple-zeta (TZ) estimate of
CCSD(T) minus MP2. To test that assumption, hold the H₂ bond and five-zeta
MP2 interaction fixed. Change just this difference from TZ to quadruple-zeta
(QZ). Use all electrons, the same fitted Hartree–Fock reference treatment and
the corresponding resolution-of-the-identity (RI) basis for correlation.
Each [calculation](well.py) subtracts both ghost-fragment energies from
the dimer energy in the full pair basis.

### How the full calculation fits

There are only two occupied spatial orbitals in the dimer. For each occupied
pair, reshape its doubles amplitudes as a virtual-by-virtual matrix T. Slice
the density-fitting factors by auxiliary index P. The virtual part of the
contraction is a sum of Vₚ T Vₚᵀ. This order works even when T lacks symmetry.
The [implementation](ri_pairs.py) groups eight auxiliary matrices at a time
and changes only the integral object of the calculation in progress. PySCF
still solves the amplitude equations and evaluates perturbative triples.

At QZ, 320 factors of dimension 182 occupy 80.87 MiB in double precision.
An explicit dense four-index array would occupy 8,371 MiB. The stock solver
can work in blocks, so its actual memory use is lower. At 3.32 Å,
orientation 4 (zero based), the stock and factorized QZ calculations
differed by at most 1.20 × 10⁻⁹ K across RHF, MP2, CCSD and CCSD(T).
They took 624.35 and 18.93 s wall time under changing load. The
[single-thread TZ comparison](check_ri_pairs.py) used 10.52 and 2.43 CPU
seconds respectively. The [tensor tests](test_ri_pairs.py) use an explicit
four-index calculation, nonsymmetric slices and strided inputs.

The [design](diagnostics/H2.well-lock.json) was fixed in #1971 before new
QZ coupled-cluster results. The prior MP2 grid and experimental comparisons
were exposed. At 2.70, 3.32 and 4.80 Å, take the ratio of QZ and TZ increments
for each of nine orientations. Use a shape-preserving cubic in distance,
holding the ratio constant beyond the anchors. The [predictions](diagnostics/H2.well-prediction.json)
were frozen from those 27 interactions in #1972 before inspecting reserved
results. The alternatives reuse TZ or extrapolate the DZ to TZ change as
the inverse cube of the basis cardinal number. The error limit is the larger
of 0.2 K and 10% of the absolute QZ increment. The [score](well_check.py)
also tests interpolation between the full QZ knots at 2.82, 3.56 and 5.75 Å.

| Method | Reserved poses within tolerance | Largest error (K) | Largest error at 2.95–3.64 Å (K) |
|---|---:|---:|---:|
| Reuse TZ | 203/207 | 9.031 | 1.082 |
| Inverse cube | 182/207 | 17.790 | 1.849 |
| Three distances | 207/207 | 4.370 | 0.042 |

All 27 training poses are excluded from each score. The largest error of the
three-distance method occurred deep in the repulsive region at 1.8 Å. There
the relative allowance exceeded 4.37 K. The energy screen alone cannot
establish accuracy in the integral. Even a small error can matter if it
persists over the attractive region.

The strict repeats rotate the coordinates, exchange the molecules and tighten
solver thresholds. Across nine poses near the well the largest change was
7.40 × 10⁻⁶ K, below the 10⁻⁴ K limit. Replacing fitted RHF by conventional
RHF at both basis sizes changed the QZ minus TZ increment shift by at most
0.00222 K against 0.05 K allowed. These controls retain RI correlation.

All 27 extra radial predictions passed, with maximum error 0.01372 K.
Recomputing earlier QZ MP2 and TZ controls changed them by at most 0.000369 K
and 0.000244 K respectively, below 0.01 K. The [full record](diagnostics/H2.well.json)
contains 346 interactions. The six single-thread workers took 1,383.22 s
including a 60 s charge for an aborted scheduler attempt. The first attempt
logged one row before the queue refill failed. The replacement run started
from scratch. The largest worker peak was 1,755.72 MiB.

### Which part of correlation changes the gas?

The [path calculation](well_paths.py) uses the same 8 blocks of 8,192 paths
at each temperature for all inner potentials. Require the original 5Z plus
TZ blocks to reproduce at 16, 32 and 64 steps. Compute four complete
virial coefficients, changing either, neither or both of CCSD minus MP2
and the perturbative triples term. Attribute to each the average of its
change when switched first and when switched last. This shares the nonlinear
interaction between the switches equally. The two terms must add back to
the total change to 10⁻¹⁰ cm³/mol on every classical answer and all 144
blocks across temperatures and resolutions.

| T (K) | CCSD − MP2 change | Triples change | New cutoff B₂ | Matched B₂ ± SE | Matched signed error |
|---:|---:|---:|---:|---:|---:|
| 100 | +0.43719 | −0.35114 | 0.58934 | 0.45003 ± 0.04150 | +3.003 |
| 150 | +0.30755 | −0.24264 | 8.79472 | 8.70185 ± 0.01906 | +2.207 |
| 200 | +0.24416 | −0.18979 | 12.37096 | 12.30131 ± 0.01209 | +1.553 |
| 250 | +0.20555 | −0.15780 | 14.27606 | 14.22033 ± 0.00789 | +1.192 |
| 300 | +0.17946 | −0.13633 | 15.34092 | 15.29448 ± 0.00321 | +0.878 |
| 400 | +0.14584 | −0.10886 | 16.37493 | 16.34010 ± 0.00227 | +0.464 |

All columns after temperature use cm³/mol. At 100 K we expected triples
to dominate. Their absolute contribution was **smaller** by 0.08605 ±
0.00038, even after allowing three paired SE. This decomposition depends
on the four chosen surfaces. It does not assign a unique physical cause.
The classical change at the cutoff was +0.09020, of which +0.05031 came
from 2.95–3.64 Å. The [path record](diagnostics/H2.well-paths.json) keeps
the separate classical bands, the absolute contributions and all block values.

At 100 K the three-distance approximation missed the cutoff quantum B₂ by
−0.005454 ± 0.000032. Inverse-cube extrapolation missed by −0.30212 ±
0.00081. The sparse estimate preserved the sign and met the 0.20 limit
at all six temperatures for both classical and quantum motion, including
three paired SE for the latter. The largest 32 to 64 slice difference
including three SE across all variants was 0.02025 or less against 0.05.
Only sampling variability enters the reported SE.

The cutoff comparisons keep the original 19 Å boundary. For a separate
comparison with the matched interaction, recompute all paths that enter
the join, including their earlier slices inside the well. Use the same
outer seeds as the earlier matched calculation. Pair old and new within
each simulation, then combine inner and outer SE in quadrature because
their seeds are independent. The earlier direct TZ expansion stays fixed.

Recomputing the join contributed −0.00580 to the 100 K basis change,
giving +0.08025 ± 0.00038 overall. On the same six previously exposed
comparisons the matched quantum MAE rose from 1.497 to 1.549 cm³/mol.
The new matched classical MAE is 0.286. Agreement improved when omitting
quantum motion, which still leaves the possibility of error cancellation.

| Classical fluid | Normal boiling (K) | Critical T (K) | Critical pressure (MPa) |
|---|---:|---:|---:|
| 5Z + QZ, cutoff | 29.8747 | 44.3781 | 2.14746 |
| 5Z + QZ, matched | 29.8708 | 44.4289 | 2.14206 |

Both new curves use exactly the classical B₂ potential. Doubling the radial
quadrature order moved each endpoint by less than 0.00056%. The matched
critical temperature is still 33.9% high and critical pressure 64.8% high.
These retrospective models cannot change either frozen forecast.

### Can a cheaper surface supply the missing angular structure?

There are two separate tests at 3.32 Å. The first predicts the *change* in
CCSD(T) minus MP2 from TZ to QZ. Fit five real angular products of degree
at most two per molecule by weighted least squares. Reversing either axis
or exchanging the molecules leaves the answer unchanged. The quadrature
mean is preserved. Compare against the constant mean and the original cells.

The second predicts the *full* QZ CCSD(T) pair energy. After the first
numerical controls and before any of the 24 new orientations, we froze
[three predictions](diagnostics/H2.angular-transfer.json) in #1974.
The [transfer](angular_transfer.py) starts from the earlier 24-angle
TZ MP2 plus DZ correction surface. Fit just the residual between that
model and the full QZ interaction at the nine coarse orientations. Add
this smooth residual to the earlier calculation at each finer pose.

| Prediction at 3.32 Å | Weighted RMS error (K) | Maximum absolute error (K) |
|---|---:|---:|
| Increment change, constant | 0.13039 | 0.33379 |
| Increment change, cells | 0.09980 | 0.19738 |
| Increment change, smooth | 0.00443 | 0.02301 |
| Full energy, cells | 8.73456 | 19.71693 |
| Full energy, smooth | 0.46131 | 2.00947 |
| Full energy, fit the residual | **0.08203** | **0.30752** |

Both predictions [met their targets](diagnostics/H2.well-score.json). The
smooth increment change had to beat both alternatives in RMS and stay below
0.05 K RMS and 0.15 K maximum. The mean shift from nine to 24 orientations
was −0.000568 K, inside 0.05 K. For full energy the residual fit had to beat
both alternatives with RMS below 0.15 K and maximum below 0.4 K. The first
scoring pass stopped on a nine versus 24 dimension mismatch. Each call now
specifies its pose indices and [tests](test_well.py) independently check
all 24 errors, axis reversal, molecule exchange and the weighted mean.

To estimate angular sensitivity, apply the same transfer to the 5Z MP2 plus
QZ increment surface at all 26 distances. At 100 K, using 24 angular cells
instead of nine changes the cutoff quantum B₂ by −0.03108 ± 0.00831 cm³/mol.
Projecting the 24 curves onto the earlier degree-four basis changes it by
−0.06073 ± 0.00665 relative to the same nine cells. Both retain the sign and
stay within 0.20 including three paired SE at all six temperatures. Changing
the smooth angular quadrature order from six to eight moved the classical
answer by less than 3.1 × 10⁻¹⁴ against 0.001 allowed. Only the full QZ
energy at one distance had a direct 24-angle test. Transfer to the 5Z composite
and across distances remains an assumption. The next physical check should
isolate bond vibration at fixed electronic method. These comparisons cannot
establish basis convergence or repair the dense-fluid approximation.

## What does bond motion change in hydrogen?

We compared three ways to describe a hydrogen molecule in the dilute gas.
The original calculation uses one fixed bond length. A second calculation
puts each molecule at the minimum of its isolated potential. A third lets
each bond fluctuate independently in its vibrational ground state.
The [plan](diagnostics/H2.stretch-lock.json) fixed the electronic method,
geometry, mass, integration rules, expected signs and numerical tolerances
before the [new calculations](stretch.py). Both experimental comparisons
and the earlier rigid surfaces were already known.

### Which bond length sets the rotation?

The [isolated calculation](stretch_bond.py) uses 81 energies at 0.02 Å
spacing from 0.30 to 1.90 Å. Fit a cubic spline and solve the J = 0 radial
Schrödinger equation on 640 intervals with zero amplitude at both ends.
The reduced radial wavefunction already includes the factor of distance.
Its squared entries sum to one without any further radial weighting.
The kinetic coefficient ℏ²/mₚ is 48.16 K Å² with energy divided by kB.
We use the same proton masses for vibration, rotation and translation
in all comparisons here. The earlier graph-based gas used a slightly
different molecular mass.

| Length | Å |
|---|---:|
| Original rigid bond | 0.75493 |
| Potential minimum | 0.74298 |
| Mean | 0.76821 |
| Standard deviation | 0.08894 |
| Effective for rotation | 0.75265 |

The effective length is ⟨r⁻²⟩⁻¹ᐟ² because the rotational energy at fixed
angular momentum is proportional to 1/r². It lies between the minimum and
the mean, as predicted. The zero-point energy is 3,133 K above the minimum
and the next vibrational level lies 5,979 K higher. Halving the number of
kinetic intervals or electronic knots, or bringing each wall inward by
0.04 Å, changed the lengths by at most 0.000007 Å and the zero-point energy
by at most 0.24 K. The allowed changes were 0.0001 Å and 1 K.

The [rotational check](stretch_relax.py) puts the centrifugal term inside
the radial Hamiltonian at J = 0 through 12. For each temperature, sum the
first band with degeneracy 2J + 1 separately for even and odd J, relative
to J = 0. The rigid rotor with the effective length reproduced all twelve
sums within 0.674% against a 5% target. Dropping J = 11 and 12 changed them
by less than 10⁻¹⁰ against 10⁻⁶ allowed. This checks the free molecule only.

### How do the two bonds move?

We use the same fitted all-electron CCSD(T) method and aug-cc-pVTZ basis
for the isolated molecule and every dimer. For each dimer subtract the
two separate monomer energies computed with the neighbor's ghost basis.
The two-point Gaussian rule for the ground-state distribution puts 54.74%
at 0.68734 Å and 45.26% at 0.86602 Å. Integrate over the product of two
such rules. Swapping unequal lengths gives the same interaction only when
the orientation also permits molecular exchange. At unequal polar angles,
we computed both assignments.

The [prediction program](stretch_check.py) sees only the isolated curve
and 1,248 calculations on the original nine angles and 26 distances.
It predicts the **averaged minus original** energy by shape-preserving
cubic interpolation at three more distances and by symmetric angular
products of degree two per molecule at 24 new orientations at 3.32 Å.
The tolerance for each change is the larger of 0.25 K and 15% of its
absolute calculated value. The direct grid is independent of either fit.

**All 51 predictions passed.** The maximum error was 0.05554 K at the
27 distance checks and 0.36979 K at the 24 angle checks. The angular
maximum exceeded the fixed 0.25 K floor but met the proportional limit.
We froze the [numerical predictions](diagnostics/H2.stretch-prediction.json)
in #1979 while the same job was computing the controls, before inspecting
any of the reserved energies. These checks only cover three extra radii
and a single angular grid at one distance.

The [electronic archive](diagnostics/H2.stretch.json) stores 81 monomer
and 1,674 pair calculations. Six single-thread workers finished in 1,399 s
on the first attempt. The largest reported worker peak was 363.72 MiB.
Recomputing earlier rigid energies changed them by at most 0.000544 K
against 0.01 K allowed. Nine tighter repeats with axes permuted and
fragments exchanged differed by at most 0.0000052 K against 0.0001 K.

We compared two and three nodes at 15 poses and three and four nodes at
three poses. Require agreement within the largest of 0.1 K, 0.5% of the
higher-order potential magnitude and 5% of its absolute change from the
original bond. All [18 checks](diagnostics/H2.stretch-score.json) passed.
The maximum absolute difference was 0.02125 K.

### Can the neighbors distort each other's vibrations?

The direct average fixes each bond's probability law. To estimate the
effect of allowing the bonds to respond to each other, expand the trial
states in polynomials times the isolated ground state u. The discrete
ground-state equation reduces the matrix element of H − E₀ between u f
and u g to a sum of t uᵢ uᵢ₊₁ Δfᵢ Δgᵢ, where −t is the off-diagonal
kinetic matrix entry. Choose orthonormal polynomials localized at the
Gaussian nodes by dividing each cardinal polynomial by the square root
of its weight. Add the two projected monomer operators and the diagonal
pair energies. Compare the lowest eigenvalue with the independent average.
The shift must be nonpositive to 10⁻⁸ K in this space. Quadrature of the
potential prevents a rigorous bound on the true energy.

We tested a second effect separately. Rotation stretches an isolated
molecule. Mix the first-band probabilities at J = 0…12 using the free
thermal weights within each parity, then combine 25% even and 75% odd.
Average each cardinal polynomial against this new distribution to get
new weights on the same nodes. Require positive weights that preserve
moments through degree n − 1 and recover the original weights at J = 0.
The mean extension runs from 0.00089 Å at 100 K to 0.00254 Å at 400 K,
within the predicted 0 to 0.01 Å. This diagnostic holds the effective
rotational inertia fixed and neglects correlations between instantaneous
rotation and vibration in the interacting pair.

Both [response tests](diagnostics/H2.stretch-relax.json) used the same 18
higher-order comparisons. The tolerance was 10% of the absolute higher-order
shift with a floor of 0.02 K for pair relaxation and 0.03 K for centrifugal
extension. The maximum differences were 0.01431 K and 0.01080 K, respectively.
All 18 relaxation and 108 temperature-dependent extension checks passed.
This allowed us to estimate each change separately in the gas.

### How much does the gas change?

The [coupled calculation](stretch_paths.py) uses 8 independent blocks of
8,192 paths per temperature with a common 19 Å cutoff. Follow both molecular
axes and the separation on 16, 32 and 64 time slices. Use the same free
translation and rotational random streams for each interaction. Separate
streams for each level of the rotational bridge keep rejection sampling at
one level from shifting the next level's random numbers. Cross the three
interactions with all three rotational lengths. Assign half the change
from switching interaction first and half from switching it last to the
interaction. Do the same for rotation. The two contributions add back to
the full change within each block. All errors below are one sampling SE.
Differences use paired samples.

**At 100 K the two effects partly cancel.** Moving both rigid bonds to the
minimum raises B₂ by 0.49838 ± 0.01252 cm³/mol. Averaging the vibrations
lowers it from there by 0.79975 ± 0.01295. The combined change of
−0.30137 ± 0.00561 meets the predicted interval of −3 to −0.1. The change
in interaction contributes −0.31151 ± 0.00414 and the change in rotational
inertia contributes +0.01014 ± 0.00726, within the expected ±0.2.
This split compares the original and final states directly.

| T (K) | Rigid TZ | Minimum TZ | Averaged TZ | Combined change ± SE | Transfer to 5Z + QZ ± SE | Transferred signed error |
|---:|---:|---:|---:|---:|---:|---:|
| 100 | 3.49194 | 3.99032 | 3.19056 | −0.30137 ± 0.00561 | 0.37746 ± 0.02885 | +2.931 |
| 150 | 10.80906 | 11.06038 | 10.69969 | −0.10937 ± 0.00333 | 8.71332 ± 0.01751 | +2.218 |
| 200 | 13.95825 | 14.09749 | 13.94177 | −0.01648 ± 0.00140 | 12.36883 ± 0.00926 | +1.620 |
| 250 | 15.62440 | 15.70016 | 15.66056 | +0.03616 ± 0.00040 | 14.33847 ± 0.00754 | +1.310 |
| 300 | 16.50646 | 16.53970 | 16.57379 | +0.06733 ± 0.00050 | 15.42016 ± 0.00637 | +1.004 |
| 400 | 17.32485 | 17.30934 | 17.42709 | +0.10225 ± 0.00031 | 16.49144 ± 0.00304 | +0.615 |

All B₂ columns use cm³/mol. Across the three main estimates and the net
change, the largest 32 to 64 slice difference including three SE was
0.02479 against 0.05 allowed. The largest paired SE on the net change
was 0.00561 against 0.10 allowed. The [archive](diagnostics/H2.stretch-paths.json)
contains both switching orders through their component block values.

The transfer adds the TZ energy change to the earlier 5Z MP2 plus QZ
increment grid. Its 100 K **cutoff** result moves from 0.63581 ± 0.03147
to 0.37746 ± 0.02885. The paired shift is −0.25835 ± 0.00564, about 8.1%
of the old discrepancy on these samples. This leaves the wrong sign.
Across the six previously exposed comparisons, the mean absolute error
falls from 1.630 to 1.616. The shift helps at 100 and 150 K and hurts at
the four warmer temperatures. This comparison keeps both the masses and
the 19 Å cutoff fixed. The earlier matched-tail result used different
samples, masses and an outer contribution.

The size of the response depends on electronic structure. Adding the
MP2 bond shift to the original CCSD(T) grid instead of computing the
CCSD(T) bond shift changes B₂ by −0.19515 ± 0.00028 at 100 K. That is
large relative to the correction itself. Transferring it across basis
sets therefore needs a direct check. No basis uncertainty is included
in the sampling errors.

### Where did the rotation prediction fail?

Pair relaxation changed B₂ by −0.00936 ± 0.00012 cm³/mol at 100 K. Its
absolute effect stayed below 0.01030 including three paired SE across
all six temperatures, within the 0.1 target. We tested centrifugal
extension separately and predicted a decrease smaller than 0.3 cm³/mol
in magnitude at each temperature. **The sign prediction failed at 400 K.**

| T (K) | Centrifugal change ± SE | Classical below 3.64 Å | Classical 3.64–19 Å |
|---:|---:|---:|---:|
| 100 | −0.03787 ± 0.00024 | +0.01036 | −0.05346 |
| 150 | −0.02256 ± 0.00009 | +0.01405 | −0.03921 |
| 200 | −0.01561 ± 0.00004 | +0.01793 | −0.03528 |
| 250 | −0.01059 ± 0.00004 | +0.02227 | −0.03431 |
| 300 | −0.00620 ± 0.00002 | +0.02683 | −0.03425 |
| 400 | +0.00227 ± 0.00003 | +0.03591 | −0.03467 |

All eight 64-slice blocks gave a positive shift at 400 K. The block means
at 16, 32 and 64 slices were +0.002264, +0.002268 and +0.002269. We then
split the classical calculation by distance. The short-range increase
overtakes the long-range decrease. Their sum changes sign too. A quantum
path visits multiple regions, so the two classical columns only decompose
the classical change. The [tests](test_stretch.py) retain the counterexample.
These dilute calculations establish neither a new phase forecast nor the
accuracy of an interacting vibration–rotation model.

## Does the bond correction survive a larger basis?

**Copying the smaller-basis correction missed 13 of 54 vibration checks.
Predicting its basis dependence passed all 54.** The new model also passed
all 324 checks on the rotational change. It lowered the gas error at all
six temperatures. **We underestimated the size of the change at 100 K
and got the sign of the centrifugal contribution wrong at 400 K.**
Both original experimental phase forecasts still fail.

The earlier transfer used a large electronic basis for the rigid interaction
and a smaller one for the change caused by vibration. We can test that shortcut
without repeating the entire calculation. Subtract a rigid calculation at
the **same basis** from every displaced calculation. Then compute how that
displacement response changes with basis size.

Call the response at fixed orientation, separation and bond lengths D.
Use the same two lengths per molecule as before. For MP2, calculate
D(5Z) − D(TZ). For the CCSD(T) minus MP2 increment, calculate D(QZ) − D(TZ).
Retain both mixed assignments at unequal polar angles. The existing
234 rigid calculations supply the reference energy for each method.
We keep the earlier proton masses, ground-state bond distribution and
rotating distributions throughout. This isolates the effect of changing
the interaction energy calculation.

The [plan](diagnostics/H2.stretch-basis-lock.json) in #1982 fixed six
separations at 2.25, 2.70, 3.32, 4.12, 5.50 and 7.70 Å. At each, use all
nine orientations and all 30 distinct combinations of orientation and
displacements. Fit each mixed difference times r⁶ with shape-preserving
cubic interpolation, holding the scaled endpoints constant outside the
training range. Divide by r⁶ and add the original TZ response. The
alternate calculation uses r⁵. Both end at 19 Å. These powers control
interpolation and extrapolation and make no claim about the exact
asymptotic interaction.

The [prediction](stretch_basis_check.py) uses 180 training records.
We recorded the digest of the [resulting forecasts](diagnostics/H2.stretch-basis-prediction.json)
in #1984 before inspecting the reserved energies. Some of those jobs were
already running. We had already seen the rigid interaction and the
smaller-basis shifts. Only the larger-basis displaced results were new.
At each of six **other** separations, we reserved three orientations,
one per polar pair, cycling the azimuth. The 18 poses cover all nine
angular cells twice. Each pose tests two contributions and their sum
against direct larger-basis calculations. First average over the J = 0
distribution. Then measure how the average changes under each of the six
free rotational distributions. All 54 vibration comparisons must meet
the larger of 0.05 K and 10% of the absolute calculated response before
using the new interaction for the gas. The 324 rotational comparisons
have a 0.005 K floor and the same relative criterion. They separately
govern use of the centrifugal correction.

We made two predictions for the [paired gas comparison](stretch_basis_paths.py).
At 100 K the larger-basis response should lower B₂ by less than 0.1 cm³/mol
and leave it positive. At 400 K the centrifugal contribution should stay
positive, as in the earlier counterexample. Include three standard errors
in those tests. With the same margin, the change from r⁶ to r⁵ should
stay within 0.1 cm³/mol for the vibrationally averaged gas and 0.01 cm³/mol
for the centrifugal effect at every temperature.

For each supported calculation keep the old normal mixture, effective inertia,
eight path blocks, 16/32/64 slices and common random numbers. Pair the results
within each block before computing a standard error. To separate the two
electronic contributions, switch the MP2 and correlation increment in both
orders and average each contribution over those orders. This shares their
nonlinear cross term equally. The old control must reproduce every saved
block at all three resolutions to within 10⁻¹⁰ cm³/mol.

### What the reserved poses showed

The [raw calculation](diagnostics/H2.stretch-basis.json) contains 246
configurations at each basis, with both ghost fragments. It took 1,307.5 s
including 225 s charged for the interrupted first attempt. The first pool
lost a worker after 26 completed pairs. The cause is unknown. We retained
those pairs, checked the digest of their log and ran the remaining 220
with separate pools for each basis. Each pool used six single-thread
workers. The largest recorded worker peak was 2,250.3 MiB rounded up.
This is a sampled resource check. We verified every archived pair against
the logs and the 180 training records against the prediction inputs.

The [numerical controls](diagnostics/H2.stretch-basis-score.json) agreed
within 0.000092 K for three rigid replays and 0.000011 K for three
mixed displacements with exchanged centers, rotated axes and tighter
thresholds. The limits were 0.01 and 0.002 K respectively.

| Method | Vibration hits, MP2 / increment / sum, each of 18 | Rotation hits, each of 108 | Mean absolute error on the sums, vibration / rotation (K) |
|---|---|---|---|
| Copy TZ | 12 / 15 / 14 | 78 / 97 / 78 | 0.249900 / 0.026962 |
| Six distances, r⁶ | 18 / 18 / 18 | 108 / 108 / 108 | 0.007835 / 0.000526 |
| Six distances, r⁵ | 18 / 18 / 18 | 108 / 108 / 108 | 0.008998 / 0.000627 |

At 3.64 Å in angular cell 8, copying TZ gave −0.14747 K for the
vibrational shift. The r⁶ estimate was −0.28001 K and the direct result
was −0.28422 K. The limit was 0.05 K. These counts reuse the same 18
poses under different weights and energy sums. They test radial transfer
at the sampled angles. They cannot decide whether nine cells suffice.

### What changed in the gas

The [paired results](diagnostics/H2.stretch-basis-paths.json) below use
cm³/mol. The first column of estimates includes vibration and effective
rotational inertia. The next two columns give changes, first against
the old transfer, then from adding centrifugal extension to the new
model. The final column gives the signed error of that last model
against the previously exposed comparison. Errors after ± cover only
sampling. All eight blocks had negative changes for both effects at
every temperature.

| K | Updated B₂ | Change from copying TZ | Centrifugal effect | Final signed error |
|---:|---:|---:|---:|---:|
| 100 | 0.24746 ± 0.02902 | −0.129997 ± 0.000289 | −0.043903 ± 0.000250 | +2.75666 |
| 150 | 8.62438 ± 0.01754 | −0.088940 ± 0.000058 | −0.027133 ± 0.000089 | +2.10205 |
| 200 | 12.30007 ± 0.00928 | −0.068761 ± 0.000027 | −0.019864 ± 0.000043 | +1.53178 |
| 250 | 14.28182 ± 0.00756 | −0.056651 ± 0.000016 | −0.014854 ± 0.000037 | +1.23850 |
| 300 | 15.37157 ± 0.00638 | −0.048593 ± 0.000009 | −0.010596 ± 0.000024 | +0.94472 |
| 400 | 16.45312 ± 0.00305 | −0.038322 ± 0.000005 | −0.002440 ± 0.000030 | +0.57440 |

At 100 K the MP2 change contributed −0.147025 and the correlation
increment +0.017028. The decrease exceeded 0.1 even allowing three
paired standard errors. B₂ stayed positive as predicted, still the
wrong sign against the reference. With centrifugal extension it was
+0.20356 ± 0.02908. Across the six temperatures mean absolute error
fell from 1.61636 to 1.54448, then 1.52468. Changing the power to r⁵
gave 1.54472 and 1.52491. Both interpolation limits and the last
slice checks passed. Neither brackets the remaining systematic error.

### Why did the centrifugal effect reverse?

At 400 K the original TZ calculation gave +0.002269. With the larger
rigid surface and the same TZ response it gave +0.004145. Updating
the response reversed the sign in every block. The classical model
also reversed, from +0.003126 to −0.003529. In the latter calculation
separations below 2.95 Å contributed +0.032375 and those above 3.64 Å
contributed −0.036407. The small net is sensitive to this cancellation.

After observing the sign, we separated three changes on the **same**
paths and froze two attribution checks in #1985. For each of eight
combinations, subtract the matching J = 0 result from the rotating
result. Average the change due to each switch over all six orders.
The [reconstruction](diagnostics/H2.stretch-basis-split.json) recovered
both endpoints to within 10⁻¹⁰ in every block and slice count.

| Switch at 400 K | Contribution to centrifugal change (cm³/mol) |
|---|---:|
| Update the J = 0 average | +0.00005416 ± 0.00000003 |
| Update the MP2 rotational response | −0.00716615 ± 0.00000108 |
| Update the CCSD(T) − MP2 rotational response | +0.00052740 ± 0.00000012 |
| Net | −0.00658459 ± 0.00000095 |

The MP2 response accounted for more than half the negative change.
The absolute contribution of the J = 0 average was less than one tenth
of its magnitude. Both contrasts passed with three paired standard
errors. This identifies the term responsible in the calculation. The
physical sign remains unresolved. We still need to test angular
resolution and basis convergence near the repulsive wall and well.
The [tests](test_stretch_basis.py) reconstruct the projections and
switching contributions independently and check refusal on changed inputs.

## Can nine orientations settle the sign?

**No.** At 400 K the centrifugal effect stayed negative when we changed
the angular representation. Yet all three models share the same nine
larger-basis displacement directions. A correction invisible on those
directions reversed the sign in a [counterfactual test](stretch_witness.py).
No new electronic calculation or experimental measurement enters this comparison.

### How well do the orientations predict one another?

In #1989 we specified a retrospective test on previously exposed data.
For each target angle, omit it at **all** training distances. The radial
fits are independent by angle. Fit five symmetric angular products of
degree at most two per molecule to the difference between the larger-basis
and TZ responses on the other eight angles. Add the predicted difference
to the target TZ response. Retain both mixed bond assignments at unequal
polar angles. This tests angular transfer of the basis change.

The [angular checks](diagnostics/H2.stretch-angles.json) use 18 displaced
poses at six other distances. At each distance normalize the weights of
the three reserved orientations. These conditional means leave two
azimuths per polar pair untested. Compare MP2, the CCSD(T) increment
over MP2 and their sum for J = 0 and six centrifugal changes. The
limits are 10% of the absolute direct mean with floors of 0.05 K
and 0.005 K respectively. All 126 means passed. Copying TZ passed 91.
The [calculation](stretch_angles.py) also predicts the 24-direction
TZ means at 3.32 Å from the nine TZ directions. All 21 passed.
Individual errors can cancel. At 400 K and 2.40 Å the combined
centrifugal mean error was +0.00168 K with a maximum absolute
individual error of 0.01861 K.

### Does changing the angular representation change the gas?

For the rigid interaction use the earlier [residual transfer](angular_transfer.py).
For the bond response use the five angular products on the nine directions
to predict 24. Then compare the cells with a smooth degree-four projection
of their radial cubics. The [paired paths](stretch_mesh.py) retain the
proton masses, effective inertia, normal mixture, 19 Å cutoff and the
original eight blocks of 8,192 draws. Both nine-cell controls reproduce
every block at 16, 32 and 64 slices to within 10⁻¹⁰ cm³/mol.

| Model | Centrifugal effect at 400 K ± one sampling SE | Signed error at 100 K | Six-temperature MAE |
|---|---:|---:|---:|
| Nine cells | −0.002440 ± 0.000030 | +2.75666 | 1.52468 |
| 24 cells | −0.002518 ± 0.000032 | +2.73971 | 1.51271 |
| Smooth | −0.002642 ± 0.000033 | +2.71180 | 1.49675 |

All values are cm³/mol. Errors use the previously exposed reference
after centrifugal extension. Across [all six temperatures](diagnostics/H2.stretch-mesh.json),
changes from nine cells including three paired SE stayed below 0.07372
for B₂ and 0.000349 for the centrifugal effect. Limits were 0.20 and
0.002. All three signs at 400 K resolved as negative with that margin.
Classical angular orders six and eight agreed within 0.001. The final
slice comparison passed the 0.05 limit including three SE.

The table below separates the signed experimental residual from the
small difference between rotating and fixed-weight bond averages.
Both use cm³/mol. The span of the residuals comes from changing only
the angular representation, with the smooth result at the low end.

| T (K) | Signed B₂ error across models | Rotation, nine cells | Rotation, 24 cells | Rotation, smooth |
|---:|---:|---:|---:|---:|
| 100 | +2.71180 to +2.75666 | −0.043903 | −0.043984 | −0.044148 |
| 150 | +2.06692 to +2.10205 | −0.027133 | −0.027215 | −0.027332 |
| 200 | +1.50252 to +1.53178 | −0.019864 | −0.019948 | −0.020060 |
| 250 | +1.21666 to +1.23850 | −0.014854 | −0.014929 | −0.015040 |
| 300 | +0.92439 to +0.94472 | −0.010596 | −0.010668 | −0.010792 |
| 400 | +0.55825 to +0.57440 | −0.002440 | −0.002518 | −0.002642 |

### A correction that the grid cannot see

Let a and b be the two polar cosines and P₄ the fourth Legendre
polynomial. Both sampled polar cosines are roots of P₄. Take the
average of P₄(a)² and P₄(b)². This factor lies between zero and one
and respects molecular exchange and reversal of either axis. Multiply
by 64t³(1−t)³ for t = (r−2.4)/3.1 between zero and one, setting
the correction to zero outside. For each pair of bond nodes multiply
again by the mean bond length minus the rigid length, divided by the
long node minus that rigid length. This factor has magnitude at most
one on the two-node grid. The term vanishes for rigid bonds and
only modifies the larger-basis displaced model.

We added this term to the nine-cell interaction before taking the
Boltzmann weight. Its [seven fixed amplitudes](diagnostics/H2.stretch-witness.json)
were −8, −4, −2, 0, 2, 4 and 8 K. At +4 K the 400 K centrifugal
change was −0.000176 ± 0.000030 cm³/mol. At +8 K it was
+0.002087 ± 0.000030. The signs held at all three slice counts
including three SE. Zero amplitude reproduced both original blocks
at every resolution. Independent polar integrations in each cell
at orders 12 and 20 agreed within 4 × 10⁻¹² cm³/mol.

This construction shows a missing constraint. It supplies no evidence
that real hydrogen has that correction. The maximum response occurs
for **collinear molecules 3.95 Å apart with both bonds at 0.86602 Å**.
That geometry sets the extra test below. Both original phase forecasts still fail.

## What did twelve new orientations reveal?

We [froze the predictions](diagnostics/H2.offgrid-lock.json) in #1990
before computing the new energies. The previous angular results and the
experimental comparisons were already known. The new evidence comes from
electronic calculations on different polar axes at **2.70 Å** on the
repulsive wall and **3.32 Å** in the well, plus the axial test at **3.95 Å**.

Use six Gauss–Lobatto nodes on the polar cosine from −1 to 1. Keep the
positive half by inversion symmetry. For each pair of interior cosines
use three midpoint azimuths. A molecule on the pole has no azimuth, so
count those pairs once with their full weight. Fold by exchange to get
[twelve orientations](offgrid.py). Calculate both short–long assignments
when the polar cosines differ. The polar rule integrates even powers
through eight exactly. In particular the mean of P₄² is 1/9, compared
with zero on the old grid.

For each orientation subtract the rigid value from the displaced pair
interaction. Use the old two bond lengths, first with the J = 0 weights
and then with each temperature's weights. Take the change from J = 0
separately at each temperature. [Compare](offgrid_check.py) MP2 at 5Z,
CCSD(T) minus MP2 at QZ and their sum. The error limit is 10% of the
absolute new angular mean, with floors of 0.05 K for the ground state
and 0.005 K for the six changes. The old nine angles and their degree-two
fit give the same angular integral by construction. That makes **42**
comparisons, counting each mean once. Individual errors test the fit
against a constant prediction equal to the old mean.

**All 42 means passed, but the model missed individual orientations.**
The [114 pairs](diagnostics/H2.offgrid.json) include one old mixed pose
and three tighter calculations with exchanged centers and rotated axes.
The old control reproduced exactly. The largest repeat discrepancy was
0.0000112 K against a limit of 0.002 K. The largest absolute mean error
across both components and their sum was 0.000756 K at J = 0 and
0.0000426 K across the six thermal changes.

| Combined thermal change at 400 K | Predicted mean (K) | Direct mean (K) | Fit RMS error (K) | Largest point error (K) |
|---|---:|---:|---:|---:|
| Wall, 2.70 Å | +1.575954 | +1.575997 | 0.03925 | 0.32916 |
| Well, 3.32 Å | −0.047899 | −0.047903 | 0.00881 | 0.06056 |

The constant prediction gave RMS errors of 0.46764 and 0.12490 K.
As a separate check we averaged the Boltzmann weights at each radius.
For the 400 K centrifugal contribution to the classical B₂ integrand,
the nine cells, 24 cells and direct rule gave +0.0629974, +0.0629994
and +0.0629991 at the wall and −0.0058147, −0.0058138 and −0.0058156
at the well, in cm³ mol⁻¹ Å⁻¹. These are local contributions. Two
distances cannot determine their integral.

### Could the proposed hidden change explain the new energies?

At 3.95 Å end to end, the smooth model predicted a 400 K thermal
change of −0.020783 K. The direct calculation gave −0.006654 K.
Dividing the difference by the change in the normalized mean bond
length gives a local equivalent amplitude of **+0.618 K**, below
the predeclared magnitude of 4 K. The ground-state equivalent was
+0.988 K. Neither determines the shape of a missing interaction.

We also asked in #1992 what the specific hypothetical +4 K peak
would do to each mean, before inspecting the new energies. Multiply
the peak by the radial factor, the change in the bond factor and
1/9. At 400 K this gives +0.0004345 K at the wall and +0.0059138 K
at the well. The [observed changes](diagnostics/H2.offgrid-score.json)
from the old means were +0.0000426 and −0.0000038 K. A pure +8 K
change predicts twice those positive shifts. Neither pattern matches.
Other angular corrections could cancel or vary with separation.

After the numerical and mean tests passed, `offgrid_check.py --replay`
reproduced the three archived gas calculations at all six temperatures,
including every paired block and slice count. This leaves the negative
400 K sign and positive 100 K residuals in the table above. The replay
uses the original potentials. The new orientations constrain them only
at the sampled geometries. The sign in real hydrogen remains open.

The first calculation was interrupted by a host restart. Its external
volume became unavailable. We charged 700 s against the 2,850 s limit,
rechecked the frozen protocol byte for byte and recomputed every pair
with the same solver using memory-backed scratch. The final ledger
records 1,150 s including that charge and a peak of 1,693 MiB per
worker with six single-thread workers. No earlier rows were reused.
When the volume came back, all 114 first-stage rows and all four
completed two-basis rows matched the recomputed energies exactly.

### Can the interior directions predict the axial errors?

**Yes in a retrospective test at these two separations.** The largest
individual errors motivated a correction in fc-bd-001-9kpkh. All
energies were already exposed. At each separation we excluded all
three orientations with a molecule on the pole. We used the nine
remaining new directions to fit the residual from the original
degree-two prediction. The fit uses the quadrature weights, with
separate coefficients for MP2 and the correlation increment.

The [two extra terms](polar.py) are P₄(a) + P₄(b) and
P₄(a)P₂(b) + P₂(a)P₄(b). Each vanishes at the original nine
directions and integrates to zero. Both respect exchange and axis
reversal. The weighted design has condition number 2.11. The
[independent tests](test_polar.py) check that changing any excluded
value changes its error without affecting the fitted coefficients.

| Combined weighted RMS error on the three excluded directions (K) | Original | Corrected |
|---|---:|---:|
| Wall, J = 0 | 0.598342 | 0.113397 |
| Wall, 400 K change | 0.062902 | 0.011379 |
| Well, J = 0 | 0.111219 | 0.017150 |
| Well, 400 K change | 0.013433 | 0.001724 |

All [14 comparisons](diagnostics/H2.polar.json) exceeded the proposed
twofold improvement. The ratios ranged from 5.28 to 7.80. One direction
in the well got worse at every temperature. With one polar cosine
0.76506 and the other 1, the 400 K error changed from −0.000216 to
+0.000490 K. The end-to-end well error shrank from −0.060561 to
−0.008624 K. These two separations supplied the coefficients for the
next test. The gas results and the 3.95 Å comparison still use the
original interaction.

## Does the polar correction transfer to 3.15 Å?

**Yes for the combined energy at this distance.** The largest error in the
400 K centrifugal change fell from 0.09327 to 0.02053 K. For molecules
aligned end to end we predicted +0.845088 K against +0.765491 K with
the old model. The direct calculation gave **+0.858758 K**. Five of
twelve individual errors increased, by as much as 0.009996 K at 400 K.

Before running the new pairs, we [froze both predictions](diagnostics/H2.polar-radius-lock.json)
in #2003. At 3.15 Å the earlier nine rigid energies and small-basis
bond response were known. The larger-basis displacements and the new
angular rule there were held out. For each of the two polar terms,
multiply the fitted coefficient by r⁷ at 2.70 and 3.32 Å, interpolate
linearly, then divide by r⁷. This [choice of scaling](polar_radius.py)
was a hypothesis. The original model uses the interpolated basis change
on nine directions, transferred to twelve by the degree-two fit.

The [96 pairs](diagnostics/H2.polar-radius.json) comprised 21 rigid poses,
71 displaced poses with both assignments at unequal polar angles, three
tighter repeats and one previously computed mixed pair. We subtracted
each rigid energy before averaging over the bond lengths. All 13 controls
passed. The mixed pair reproduced exactly. The maximum discrepancy was
0.0000103 K on the repeats and 0.0000711 K on the nine old rigid poses,
against limits of 0.002 and 0.01 K respectively.

| Combined error in K, original → corrected | Three axial RMS | Nine interior RMS | Worst of twelve |
|---|---:|---:|---:|
| J = 0 | 0.170280 → 0.031546 | 0.093775 → 0.077613 | 0.886212 → 0.168061 |
| 100 K change | 0.006674 → 0.000925 | 0.004026 → 0.003388 | 0.032623 → 0.007178 |
| 400 K change | 0.019089 → 0.002647 | 0.011516 → 0.009691 | 0.093266 → 0.020534 |

The [score](diagnostics/H2.polar-radius-score.json) weights each RMS
within its group. The required twofold axial improvement ranged from
5.40 to 7.22 across the seven bond distributions. Interior RMS and the
worst error both fell in all seven. All 21 angular means passed for MP2,
the CCSD(T) increment and their sum. Each limit was 10% of the absolute
direct mean with a floor of 0.05 K at J = 0 and 0.005 K for thermal changes.
Both models have the same mean by construction. Substituting the newly
computed nine directions reduced the combined 400 K signed mean error
from +0.0003201 to −0.0000053 K. This diagnostic leaves the frozen verdict intact.

### What matters to the local gas calculation?

In #2004, after launch and before inspecting the energies, we predicted
that at least ten of twelve local errors would improve by less than 20%
or get worse. Use the same direct rigid energies, twelve directions and
classical Boltzmann weights at 3.15 Å. Compare the J = 0 contribution to
the B₂ integrand and the centrifugal change at each of six temperatures.
**All twelve met that prediction.** The polar correction increased the
absolute ground-state errors by 0.56–2.11% and reduced the centrifugal
errors by 2.48–3.54%. Substituting just the twelve-direction direct means
removed 93.7–99.9% of the corrected errors. This diagnostic prompted the
cheaper test below.

## Can five directions recover the mean?

**In a retrospective test, five directions halved the combined error in
35 of 35 comparisons.** They require 17 displaced configurations per
distance instead of 30, given the rigid energies. The [rule](sparse_mean.py)
uses only the geometry to choose directions. All energies were already
exposed when we specified the method and targets in #2005.

On the nine original directions with weights w, choose positive weights
v on a subset so that the five degree-two angular products retain their
weighted means. No subset of four or fewer works. Of the 15 five-point
rules, minimize Σ(v−w)²/w with missing weights set to zero. Its square
root bounds the error in the mean per unit weighted RMS of any residual
by Cauchy–Schwarz. Break ties at twelve decimals by index order. This
gives zero-based indices 0, 1, 3, 5 and 8. Add the v-weighted mean of
the five direct minus interpolated responses to the original prediction.

Omit one entire interior distance at a time before interpolating r⁶ times
the mixed basis difference. At 3.15 Å use all six earlier distances.
Score against the direct nine-direction mean. The [archive](diagnostics/H2.sparse-mean.json)
retains signed errors for all 105 cases. The target was at least 28 of
35 combined errors halved. The increment also reached 35. MP2 reached
28, missing the six thermal changes at 2.70 Å and J = 0 at 4.12 Å.
No error increased. These seven laws use the same underlying pairs.

| Local signed error at 3.15 Å (cm³ mol⁻¹ Å⁻¹) | Polar correction alone | Add five-pose mean shift | Add nine-pose mean shift |
|---|---:|---:|---:|
| J = 0 at 100 K | −1.7183 × 10⁻³ | −6.8259 × 10⁻⁵ | −3.7278 × 10⁻⁵ |
| Centrifugal change at 100 K | +4.7179 × 10⁻⁵ | −5.3464 × 10⁻⁶ | −3.7646 × 10⁻⁶ |
| J = 0 at 400 K | −3.7430 × 10⁻⁴ | −9.0732 × 10⁻⁶ | −2.2155 × 10⁻⁶ |
| Centrifugal change at 400 K | +3.1893 × 10⁻⁵ | −9.1903 × 10⁻⁷ | +9.1517 × 10⁻⁸ |

Both shifts more than halved all twelve local errors against the direct
twelve-direction rule, exceeding the target of ten. The two grids differ,
so even the full shift leaves a residual. These are estimated local
contributions at one distance. No radial integral, quantum path, phase
boundary or experimental score was updated.

## Did five directions predict the mean at 3.48 Å?

**Yes for this nine-direction mean.** With five of the nine directions,
the predicted centrifugal change at 400 K was −0.11629727 K. The full
calculation gave −0.11629812 K. The absolute error fell from 0.00007224
to 0.00000084 K. Applying the same shift to each unseen direction
increased three of four individual errors at every temperature.

The [design](diagnostics/H2.sparse-trial-lock.json) in #2008 fixed the
original interpolation from the six earlier distances, the five weights,
the order of calculation and the score. Rigid energies and TZ bond motion
at this distance were already known. The [solver](sparse_trial.py)
finished 17 displaced pairs in both larger bases. It wrote, flushed
and reread the [prediction](diagnostics/H2.sparse-trial.prediction.json)
before starting either basis on the other 13 displaced pairs. Its SHA-256
in #2009 was `b26876bf56af92cf1386cc5b6ee11ab7b586a42650ef10e3a6267a8f30198301`.
The [scorer](sparse_trial_check.py) reconstructs the same bytes using only
those 17 rows. It checks every row against the design.

| Combined response (K) | Original | Five directions | Direct nine | Predicted remaining four | Direct remaining four |
|---|---:|---:|---:|---:|---:|
| J = 0 | −0.264714 | −0.268302 | −0.268382 | −0.186357 | −0.186570 |
| 400 K change | −0.11622588 | −0.11629727 | −0.11629812 | −0.09950962 | −0.09951187 |

Subtract the known contribution of the five poses at their original
weights, then divide by the remaining weight to get the four-direction
prediction. Its error is the full mean error divided by that same weight.
The two columns for the remaining four show what was genuinely unseen.
They supply no extra independent successes.

All [21 errors](diagnostics/H2.sparse-trial-score.json) fell by at least
half and met the absolute limits used at 3.15 Å. The targets were six of
seven combined and fourteen of twenty-one overall. The mixed pair
reproduced exactly, the two rigid controls differed by at most 0.0000384 K
and the largest discrepancy in three tighter repeats was 0.00000956 K.
All six passed. The [36 pairs](diagnostics/H2.sparse-trial.json) took
189.2 s of the 900 s allowance on six single-thread workers with a peak
of 1,570 MiB per worker rounded up. The 43% saving concerns the number
of displaced pairs needed for a mean estimate. This test paid for the
other 13 pairs and all controls as well.

**Sensitivity check.** Keep the older inputs fixed. Suppose every new
counterpoise component changes by at most ε K. Let Q be the outer product
of the two bond probabilities, subtracting the J = 0 product for a thermal
change. The original error can change by at most B = ε times the sum of
absolute entries of Q, multiplied by one for MP2, two for the increment
or three for the sum. The five-pose error can change by at most
B Σ|v−w| because the selected pairs enter both estimate and target.
The [arithmetic check](test_sparse_trial.py) finds that all 21 halving
comparisons survive ε = 0.000012 K and all seven combined comparisons
survive ε = 0.000299 K. Even ε = 0.000010 K could move the 400 K
combined error by up to 0.00000069 K. The three repeats do not establish
a bound for every pair. Precision here concerns a finite quadrature and
fixed electronic methods. The experimental phase failures remain.

## Do the new means change the hydrogen discrepancy?

**Very little.** At 100 K the two corrections together lowered normal hydrogen B₂ by
0.000616 cm³/mol. The signed error against the already exposed comparison fell from
+2.75666 to +2.75605 cm³/mol. Over six temperatures the mean absolute error fell from
1.52468 to 1.52441. Even perfect estimates of these two angular means would leave a
substantial error elsewhere. The centrifugal effect at 400 K moved from −0.002440
to −0.002453 ± 0.000030 cm³/mol.

The [design](diagnostics/H2.radial-mean-lock.json) in #2021 fixed this retrospective
comparison after both electronic calculations and before integrating the changes.
For each new distance take the direct minus interpolated response of the bond motion
on the same nine orientations. Use the 5Z MP2 term plus the QZ CCSD(T) increment
and the rigid reference of each experiment. The J = 0 means shift by +0.003818 K
at 3.15 Å and −0.003668 K at 3.48 Å. Apply those shifts to both potentials. Apply
the additional thermal shift only to the potential with centrifugal extension.

The [calculation](radial_mean.py) adds each scalar correction after evaluating
the original cubic. Its value rises from zero to the observed change and back to
zero using 3x² − 2x³ on each side, with x going from zero at the shoulder to one
at the peak. The shoulders are 2.70 and 3.32 Å for the first peak, 3.32 and 4.12 Å
for the second. Repeat with both widths halved, try the five-direction estimate
at both widths and isolate each full-width peak. All six variants preserve every
angular contrast. This tests only the mean component of the interpolation error.

The [results](diagnostics/H2.radial-mean.json) use cm³/mol. ΔB₂ compares rotating
gas models. Δrotation compares their centrifugal effects, each measured relative
to its own J = 0 bond average. The last column gives the signed error of the
updated quantum gas for both peaks at full width. The [local scorer](score.py)
also reports the classical errors and the other five variants.

| K | Classical ΔB₂ | Quantum ΔB₂ ± paired SE | Quantum Δrotation | Signed error |
|---:|---:|---:|---:|---:|
| 100 | −0.000597 | −0.00061593 ± 0.00000243 | −0.00001705 | +2.75605 |
| 150 | −0.000336 | −0.00035072 ± 0.00000081 | −0.00001334 | +2.10170 |
| 200 | −0.000232 | −0.00024020 ± 0.00000016 | −0.00001238 | +1.53154 |
| 250 | −0.000177 | −0.00018279 ± 0.00000009 | −0.00001223 | +1.23832 |
| 300 | −0.000144 | −0.00014746 ± 0.00000007 | −0.00001235 | +0.94457 |
| 400 | −0.000106 | −0.00010748 ± 0.00000003 | −0.00001267 | +0.57429 |

At 100 K the inner peak alone added 0.00032809 and the outer removed 0.00094403.
Their sum differed from the joint result by 2.41 × 10⁻⁹. Halving the widths moved
the result by +0.00034372. Replacing nine directions by five at full width moved
it by +0.00001383. The paired uncertainty on each shift comes from differencing
the same eight blocks before estimating one SE. The absolute updated estimate
is 0.20295 ± 0.02908, much less precise than the difference.

All 96 comparisons passed. For each temperature, both the absolute classical shift
and the absolute quantum shift plus three paired SE had to stay below 0.005 for
B₂ and 0.0002 for the centrifugal effect. Five minus nine at each width had
tighter limits of 0.00025 and 0.00002. All six variants preserved positive B₂
at 100 K and a negative centrifugal effect at 400 K by three SE. The final slice
changes including three SE stayed within 0.05. The 26.1 s run used 8,192 paths
per block, 16/32/64 linked slices, 75% odd rotors and the same 19 Å cutoff.
Both original controls replayed within 10⁻¹⁰ across all blocks and slices.
Independent quadrature of the classical shifts agreed within 10⁻⁹.

## Could a different local shape reverse the signs?

**Both signs survive a conditional test.** Assume an unknown ground correction g
is shared by both potentials and an additional thermal correction h enters only
the rotating one. Either may depend on orientation and change sign. Both must
vanish outside 2.70–4.12 Å. Suppose |g| ≤ G and |h| ≤ H everywhere.
The [first comparison](diagnostics/H2.radial-envelope.json) uses the largest
absolute mean shifts across both radii and both quadratures. **Those limits fail
for individual directions.** Nine of 18 ground shifts and six of 18 thermal
shifts at every temperature exceed them. The [second comparison](diagnostics/H2.radial-points.json)
uses the largest individual discrepancies instead. The 18 observations cannot
establish global limits on the unsampled interaction.

| Conditional energy scale | Limit on absolute ΔB₂ at 100 K | Limit on absolute Δrotation at 400 K |
|---|---:|---:|
| Angular means | 0.023697 | 0.00035794 |
| Individual directions | 0.042479 | 0.00076182 |
| Original distance from zero less three SE | 0.116322 | 0.00235069 |

All entries are cm³/mol. The larger caps are G = 0.0067643 K, H = 0.00029163 K
at 100 K and H = 0.00083189 K at 400 K. Multiplying G and H together by 2.74
or 3.09, respectively, would exhaust the corresponding margin. Those multipliers
describe where this test stops deciding a sign. They do not predict a sign reversal.

The [estimate](radial_envelope.py) bounds the change in the expectation of
the finite estimator under its sampling law. It assumes exact arithmetic.
Write F for a common energy floor and D for a ceiling on the original absolute
contrast. Bernstein control values enclose each radial cubic and its difference
from the other cubic within each angular cell. Include zero in the tail. In
the common hard core both Boltzmann weights vanish. F is −50 K here.
For a path spending fraction f in the shell, convexity gives
exp(fx) − 1 ≤ f(exp(x) − 1) for x ≥ 0. The change in its Boltzmann weight
is bounded by f exp(−F/T) times exp((G+H)/T) − 1. For the change of the
centrifugal difference, factor out the shared ground shift. Replace the
last factor by

    (1 − exp(−D/T)) (exp(G/T) − 1) + exp(G/T) (exp(H/T) − 1).

For each free bridge displacement the integral of shell occupancy over all
anchor positions is the shell volume by translation. Restricting anchors
can only reduce it. The radial sampler has isotropic displacements and
integrates the anchor measure in expectation. Averaging the slices therefore
gives at most 2π(4.12³ − 2.70³)/(3 MOLAR) in the B₂ convention. The positive
classical quadrature integrates this same r² weight exactly at the shell knots.

For one rotor let m be the odd/even partition ratio. A sign s = ±1 has
probability (1+sm)/2 and weight 0.25 + 0.75s/m. Its mean absolute weight M
is 1.543 at 100 K. The two independent rotors contribute M². The central
control cancels between variants. Count the classical term once and the
signed single-slice and whole-path terms separately, giving a conservative
multiplier 1 + 2M². The comparison with the three-SE margins is a sampling
diagnostic. It cannot exclude integration bias, errors in the rigid surface,
larger corrections elsewhere or deficiencies in the molecular model.
Both experimental phase screens still fail.

## Can basis extrapolation change the sign of the hydrogen gas correction?

**Yes for B₂ in the 100 K calculation.** With the matched long-range interaction,
the finite-basis estimate is +0.07127 ± 0.02908 cm³/mol. Its three-SE interval
includes zero. The primary extrapolation gives **−0.62551 ± 0.03005**. Its sign
agrees with the earlier experimental comparison, but its value is still too high
by 1.92759 cm³/mol. All three extrapolations leave positive signed errors at
all six temperatures. Neither original phase forecast changes.

The [design](diagnostics/H2.basis-limit-lock.json) in #2032 fixed the powers,
comparisons and sign calls before the [integration](basis_limit.py). The earlier
electronic surfaces, paths and references were all exposed. This is a sensitivity
test. It assumes that an energy term at basis cardinal number n behaves as
E∞ + c/nᵖ. Add the latest change E(n) − E(n−1) multiplied by
1/((n/(n−1))ᵖ − 1) to E(n). Apply this separately at each of 234 rigid poses.

* Hold the 5Z Hartree–Fock interaction fixed. Continue MP2 correlation from
  QZ and 5Z and the CCSD(T) minus MP2 increment from TZ and QZ. For p = 3
  their multipliers are 64/61 and 27/37. Also try p = 2.5 and 3.5.
* Keep the finite-basis bond response, centrifugal extension, effective inertia
  and nine orientations. Interpolate the resulting energy knots. The local
  mean perturbations above are separate tests.
* Couple normal hydrogen rotors and relative motion on the original eight
  blocks of 8,192 paths with 16/32/64 slices. Reproduce every finite cutoff
  block and classical control within 10⁻¹⁰. For the finite curve and all three
  powers, smoothly replace each inner potential by the earlier rigid TZ exterior
  from 11 to 19 Å. This assumes the same distant interaction for each model.
  Recompute every crossing path with all its inner slices. Pair the changes
  within a separate set of eight exterior blocks. Add inner and outer
  variances for the combined change because those streams are independent.

The [matched results](diagnostics/H2.basis-limit.json) use cm³/mol. The change
compares the primary power to the finite model. The last column is the primary
signed error. The ± values are one sampling SE. The spread over powers measures
sensitivity to that choice and cannot establish convergence.

| K | Finite | p = 2.5 | p = 3 | p = 3.5 | Change ± paired SE | Error |
|---:|---:|---:|---:|---:|---:|---:|
| 100 | 0.07127 | −0.81764 | −0.62551 ± 0.03005 | −0.49019 | −0.69678 ± 0.00153 | +1.92759 |
| 150 | 8.50909 | 7.89759 | 8.02953 ± 0.01768 | 8.12252 | −0.47956 ± 0.00031 | +1.53433 |
| 200 | 12.21414 | 11.73827 | 11.84083 ± 0.00939 | 11.91314 | −0.37331 ± 0.00015 | +1.09241 |
| 250 | 14.21417 | 13.81940 | 13.90441 ± 0.00760 | 13.96436 | −0.30975 ± 0.00008 | +0.87595 |
| 300 | 15.31703 | 14.97615 | 15.04951 ± 0.00642 | 15.10125 | −0.26752 ± 0.00006 | +0.63325 |
| 400 | 16.41779 | 16.14563 | 16.20414 ± 0.00306 | 16.24541 | −0.21366 ± 0.00004 | +0.32786 |

Quantum mean absolute error fell from 1.45533 to 1.06523, a 26.8% reduction.
The other powers give 0.95798 and 1.14083. **Classical error increased**
from 0.38907 to 0.74978 at p = 3. The same electronic change worsens the
classical comparison and improves the quantum one. The [local scorer](score.py)
reports the signed deviations of every combination under `basis_limit/`,
including both classical and quantum results.

At the 19 Å cutoff, B₂ at 100 K goes from +0.20356 to −0.49004.
Continuing MP2 correlation by itself changes B₂ by −0.75539. Continuing
only the higher correlation increment adds +0.06080. Their effects need
not add exactly because the gas integral is nonlinear. Continuing the total
MP2 interaction, including Hartree–Fock, together with the increment gives
−0.56452. The isolated MP2 decrease exceeded the magnitude of the increment
change at all temperatures, even allowing three SE on each.

All eight checks passed in a single 112 s run. At 100 K the finite cutoff
result was positive, the primary cutoff and all three continued matched
results negative by three SE. Every matched result at higher temperatures
was positive by that margin. The primary matched change at 100 K including
three SE fell inside [−1.5, −0.2]. The largest final slice change with three
SE was 0.02416 or less. Moving the join start to 14 or 16 Å changed B₂ by
at most 0.01179 with three SE. Both limits were 0.05. Quantum and classical
join shifts differed by at most 2.8 × 10⁻⁷ with three SE against 0.001 allowed.
The [tests](test_basis_limit.py) independently reconstruct components, integrate
the joins directly and check the paired variances and contrary outcomes.

## Could we predict the next hydrogen correlation step?

**Yes for all 234 rigid poses under the stated tolerances.** The primary
inverse cube reduced the mean absolute error by 94.7% relative to predicting
zero. All three powers passed the pose count and angular checks. The largest
primary error was 1.057 K at the repulsive wall, where the relative allowance
matters. The [full comparison](diagnostics/H2.six-score.json) retains every
error and all the controls.

| Forecast | Hits | Signed mean (K) | Mean absolute (K) | Largest absolute (K) |
|---|---:|---:|---:|---:|
| No change | 131 | +1.14504 | 1.14505 | 10.87283 |
| p = 2.5 | 234 | −0.16781 | 0.16937 | 2.31567 |
| p = 3 | 234 | −0.03903 | 0.06019 | 1.05699 |
| p = 3.5 | 234 | +0.07748 | 0.07773 | 1.30278 |

The [forecast](diagnostics/H2.six-lock.json) in #2035 used every previous
4Z and 5Z geometry. All 234 new 6Z changes were held out. We knew the earlier
experimental comparisons. Let C(n) be the MP2 interaction minus its Hartree–Fock
part in basis n. For each pose predict C(6) − C(5) as

    [C(5) − C(4)] × (5⁻ᵖ − 6⁻ᵖ) / (4⁻ᵖ − 5⁻ᵖ).

The primary power was 3. We also tested 2.5, 3.5 and zero change. Error means
forecast minus direct. We required at least 211 of 234 errors within 0.15 K
or 30% of the absolute step, whichever is larger. The weighted mean error had
to lie within 0.10 K at each of 3.15, 3.32 and 3.48 Å. The unweighted mean
absolute error had to beat half the error of predicting no change.

The [solver](six_zeta.py) used both electrons on each molecule and the original
0.7549331144586128 Å bond. Each [calculation](diagnostics/H2.six.json) gives
reference, correlation and total energies in hartree for the dimer and both
ghost-basis fragments. The [scorer](six_check.py) checks the subtractions and
computes signed errors by angle and radial interval. The [tests](test_six_zeta.py)
independently reconstruct the correlation using decimal subtraction of total
and reference energies.

We used hydrogen from [Basis Set Exchange 0.12](https://pypi.org/project/basis-set-exchange/0.12/),
aug-cc-pV6Z revision 1 from ccRepo and aug-cc-pV6Z-RIFIT revision 1 from
Turbomole. The reader verifies the entire wheel digest and reads only the required
tables. The source check compares all 127 spherical orbital and 189 auxiliary
functions per H against the separate original formats in the same wheel. The
5Z JK fit is shared across fragments at fixed centres. Nine controls at 2.70,
3.32 and 5.50 Å recheck poses 1, 5 and 9. They rotate and reorder the 6Z
calculation with tighter tolerances and separate JK builds, replay 5Z, then
enlarge the JK and common 6Z correlation fits at both orbital levels by adding
geometric midpoints between adjacent radial exponents of each angular momentum.
This measures sensitivity to the fitting basis. A bias shared by both fits
would escape detection.

The maximum rotated difference was 0.000148 K against 0.002 K allowed.
The nine 5Z replays recovered the earlier reference and total exactly.
The largest change from enlarging both fits was 0.01744 K against 0.05 K
allowed. At 3.15, 3.32 and 3.48 Å the primary weighted errors were
+0.02576, +0.00324 and −0.00652 K. The unweighted errors by distance
show why the overall mean alone can mislead.

| Distance (Å), left edge included | Poses | Signed mean (K) | Mean absolute (K) |
|---|---:|---:|---:|
| 1.80 to 2.95 | 45 | −0.22859 | 0.27599 |
| 2.95 to 3.64 | 36 | +0.02061 | 0.03001 |
| 3.64 to 5.50 | 72 | +0.00481 | 0.00718 |
| 5.50 through 19 | 81 | +0.00082 | 0.00082 |

The first attempt stopped in the controls without writing an energy archive.
An isolated rotated repeat reached 3,695 MiB against a 3,456 MiB worker limit.
We reduced the memory for the fitting batches and released the independent
tensors after each fragment. We charged 800 s for the failed run and probes
before repeating all 270 calculations with the original tolerances. The
four single-thread workers took 813.3 s. The highest worker peak was
3,452.7 MiB rounded up. This leaves little margin for replay on other hosts.
The replay command below starts a fresh budget. Use `--spent-s` to charge
earlier attempts against the same 2,500 s electronic allowance.

### Does the new step matter to the gas?

**It resolves the sign of the 100 K estimate within sampling uncertainty.**
The direct 6Z calculation includes both reference and correlation changes.
Keep the CCSD(T) minus MP2 increment at QZ and the same bond response as
before. The [paired calculation](six_gas.py) uses the same paths, slice counts
and exterior joins as the earlier extrapolation. The [archive](diagnostics/H2.six-gas.json)
contains all blocks, radial contributions and decisions. All nine fitting
controls had to pass before any gas integration. The run took 91.9 s.

First isolate the prediction of correlation by retaining the 5Z reference
and the 19 Å cutoff. The primary forecast missed B₂ at 100 K by +0.021253
classically and +0.019884 ± 0.000059 with coupled paths, in cm³/mol.
The maximum over all six temperatures and both methods with three paired
SE was 0.021254 or less. For p = 2.5 and 3.5 the corresponding maxima
were 0.015610 and 0.054583 or less. All met the 0.10 limit. No change
failed at all six temperatures. At 100 K the primary signed classical
contributions in the four distance bands above were +0.001955, +0.003193,
+0.009684 and +0.006422. The largest electronic error occurs at the wall,
but three quarters of this gas error comes from 3.64 Å and beyond.

Now use the 6Z reference and the matched exterior. The table shows quantum
B₂ ± one sampling SE and signed deviations from the previously exposed
comparison in cm³/mol. The 5/6 column extends MP2 correlation alone using
p = 3. The sign forecast for direct 6Z holds by three SE at every temperature.
The join and final slice checks passed. The [scorer](score.py) exposes every
signed deviation under `six/` when supplied the local reference file.

| K | Direct 6Z | Error | 5/6 extrapolation | Error |
|---:|---:|---:|---:|---:|
| 100 | −0.26929 ± 0.02951 | +2.28381 | −0.73451 ± 0.03013 | +1.81859 |
| 150 | 8.27287 ± 0.01763 | +1.77767 | 7.95069 ± 0.01772 | +1.45549 |
| 200 | 12.02929 ± 0.00933 | +1.28087 | 11.77745 ± 0.00942 | +1.02903 |
| 250 | 14.06021 ± 0.00759 | +1.03175 | 13.85060 ± 0.00763 | +0.82214 |
| 300 | 15.18367 ± 0.00640 | +0.76741 | 15.00222 ± 0.00643 | +0.58596 |
| 400 | 16.31085 ± 0.00305 | +0.43457 | 16.16548 ± 0.00306 | +0.28920 |

### How stable is the extrapolation itself?

The separate btdro test was recorded during the rerun, before any new energies
were read. Compare the 4/5 and 5/6 inverse-cube limits keeping the 5Z reference,
QZ increment and cutoff fixed. The old control here is `basis_limit/mp2`.
The earlier primary calculation also continued the higher-order increment.
An exact inverse cube would make the two MP2 limits coincide. At each pose
the old limit minus the new one is 216/91 times the predicted minus direct
step. Both the old finite and the old MP2-only blocks replayed exactly.

At 100 K, changing the basis pair moved the classical estimate by −0.050631
and the quantum estimate by −0.047321 ± 0.000142. Replacing the reference
after extrapolation added −0.003676 and −0.003277 ± 0.000013 respectively.
The quantum sum was −0.050597 ± 0.000153 using paired differences before
rounding. The four signed classical contributions from the change of basis
pair were −0.004725, −0.007664, −0.022998 and −0.015244. All six temperatures
met the separate 0.10 pair and 0.02 reference limits, including three paired
SE for the quantum results. The 0.02 check also passed at finite 6Z.

Matched quantum mean absolute error fell from 1.45533 at 5Z to 1.26268 at
6Z and 1.00007 after continuation. Classical error **rose** from 0.38907
to 0.54533 and 0.81727. All six quantum estimates remain too high. The
small difference between successive extrapolations cannot bound errors
shared across them. A useful next test is the higher-order correlation
increment at reserved distances with an independent electronic treatment.
Both original experimental phase forecasts still fail.

## What changes when all four electrons can excite?

**Full CI gives appreciably more attraction in the well.** At 3.32 Å the
angular mean changed by −1.76248 K from conventional CCSD(T), compared with
−0.05204 K from removing density fitting. Both signed forecasts anticipated
more attraction. **Both missed the pose target.** The full CI change at this
distance was about 2.85 times the predicted magnitude.

| Change (K) | 3.15 Å | 3.32 Å | 3.48 Å | Poses within tolerance |
|---|---:|---:|---:|---:|
| Remove fitting, forecast | −0.08271 | −0.06179 | −0.04713 | |
| Remove fitting, calculated | −0.08265 | −0.05204 | −0.03099 | 181/234 |
| Full CI, forecast | −0.82705 | −0.61786 | −0.47135 | |
| Full CI, calculated | −2.34653 | −1.76248 | −1.35062 | 87/234 |

The [forecast](diagnostics/H2.excitation-lock.json) in #2041 fixed the signed
changes before the conventional and full configuration interaction (CI)
calculations. The fitted double-zeta (DZ) grid and the earlier gas errors were
known. All three methods use the same rigid molecules with a bond length of
0.7549331144586128 Å and the same 36 spatial orbitals in aug-cc-pVDZ.

1. Replace the density-fitted reference and correlation integrals in CCSD(T)
   with conventional integrals. This tests the net effect of fitting, including
   changes to the reference orbitals.
2. Keep the conventional integrals and solve for all excitation ranks in the
   finite orbital space. Subtract conventional CCSD(T) from full CI. This tests
   the remaining excitation error with the orbital basis fixed.

For each geometry let τ be the previously fitted CCSD(T) minus CCSD interaction.
The signed forecasts were 0.01τ and 0.10τ respectively. Predict at least 211
of 234 within half the absolute prediction or a floor of 0.05 and 0.10 K
respectively, whichever is larger. Predict negative weighted means at each
of 3.15, 3.32 and 3.48 Å. Require absolute errors in these means no greater
than 0.05 and 0.25 K respectively. Errors are forecast minus calculated change.
The [scorer](excitation_check.py) retains all positions and reports these
decisions independently of the controls on the calculations.

The fitted-to-conventional forecast met the angular mean limits. The full
CI forecast missed all three. Unweighted mean absolute errors across the
grid were 0.11771 and 1.91297 K respectively. The table groups the signed
errors by distance, with a boundary knot counted in the interval to its right.

| Region (Å) | Fitting hits | Mean error (K) | Full CI hits | Mean error (K) |
|---|---:|---:|---:|---:|
| 1.80 to 2.95 | 11/45 | −0.47300 | 0/45 | +8.14222 |
| 2.95 to 3.64 | 20/36 | −0.02186 | 0/36 | +1.53871 |
| 3.64 to 5.50 | 69/72 | −0.01721 | 6/72 | +0.34431 |
| 5.50 through 19 | 81/81 | −0.00068 | 81/81 | +0.01289 |

### How the determinant calculation works

Two electrons of each spin give 630 choices per pair, hence 396,900
determinants. A dense matrix of the Hamiltonian would need over a terabyte.
The [four-electron operator](four_electron.py) stores a 630 × 630 matrix of
coefficients C. For a spin pair with p > q use the order of occupied bit
strings. The one-body and same-spin terms act on the rows and columns as
H₂C + CH₂ᵀ, where H₂ is the two-electron same-spin operator.

For opposite spins expand C into a tensor antisymmetric in both pairs. With
spatial indices p, q for one spin and r, s for the other, compute

    U[p,q,r,s] = Σᵢₖ (pi|rk) C[i,q,k,s].

Group (p,r) and (i,k) to turn this into one matrix multiplication. The other
three choices of electron pair follow by antisymmetry. Add
U[p,q,r,s] − U[q,p,r,s] − U[p,q,s,r] + U[q,p,s,r] on the ordered pairs.
The Davidson iteration starts from the restricted Hartree–Fock determinant.
The [tests](test_excitation.py) check the action on nonsymmetric vectors
by summing all four labelled one-electron and six two-electron operators.
An optional cross-check compares with PySCF on generated integrals at 5, 8
and 36 orbitals, including a dense diagonalization of the smallest example.

The [calculation](excitation.py) treats both ghost monomers independently at
each geometry and keeps all electrons. Every four-electron vector gets an
independent PySCF determinant contraction. The two-electron results get
an independent spatial product contraction. The solver targets residuals
of 10⁻⁸ hartree or 10⁻⁹ on tighter repeats. The check allows 5% for the
independent arithmetic. A small residual checks an eigenpair. It cannot
guarantee the global ground state or eliminate orbital basis error.

The [ledger](diagnostics/H2.excitation.json) holds the raw fragment energies,
residuals and reference weights. The [comparison](diagnostics/H2.excitation-score.json)
uses full counterpoise subtraction at 26 distances and nine orientations.
At 2.70, 3.32 and 5.50 Å we also swap the molecules, cycle the Cartesian axes
and tighten the solver thresholds on poses 1, 5 and 9. All four numerical
controls must pass before carrying changes to B₂.

All four passed. The largest fitted replay error was 0.000647 K against
0.01 K allowed. Two-electron full CI and CCSD agreed within 0.000170 K.
That check and equivalent-ghost symmetry both had a 0.001 K limit.
The maximum residual divided by its target was 0.995 against 1.05 allowed.
The largest interaction difference under the nine tighter repeats was
0.000717 K against 0.002 K allowed. Each dimer used 12–17 Davidson matrix
applications before the final checks. The squared weight of the reference
determinant was at least 0.9619. Four single-thread workers completed 243
calculations in 528.8 s with a maximum worker peak of 407.5 MiB. Tiny
changes at the largest separations can be comparable to numerical differences.

### Does the excitation error matter to B₂?

**Yes in the finite DZ calculation.** At 100 K the quantum change on
replacing conventional CCSD(T) by full CI was −1.18549 ± 0.00164 cm³/mol.
This is about 42 times the change from removing fitting. These two steps
compare rigid surfaces at the same 19 Å cutoff. With the small basis the
full CI gas estimate still misses the known comparison by +13.51264 cm³/mol.
Including every determinant does little to repair an inadequate orbital basis.

The [gas calculation](excitation_gas.py) also tests a conditional transfer.
Start with the full 6Z MP2 interaction, QZ CCSD(T) minus MP2 increment and
the same vibrational and centrifugal response as before. Add the DZ change
in the **increment** on removing fitting. This subtracts the change of MP2
to avoid correcting the larger-basis reference twice. Separately add the
DZ difference between full CI and conventional CCSD(T). Recompute with both
changes together since B₂ is nonlinear. There was no fit to gas measurements.
The calculation assumes both DZ differences carry over unchanged. No direct
larger-basis CI result establishes that assumption.

The [archive](diagnostics/H2.excitation-gas.json) reports classical and
coupled results and paired differences in cm³/mol. At 19 Å the table compares
the direct rigid DZ steps to each change applied separately to the 6Z model.
Each ± is one paired sampling SE. The tiny transfer of fitting error results
partly from cancellation. At 100 K the first three classical distance bands
sum to +0.01137, offset by −0.00842 from the outer band.

| K | DZ fitting | DZ full CI | Transfer fitting | Transfer full CI |
|---|---:|---:|---:|---:|
| 100 | −0.028320 ± 0.000076 | −1.18549 ± 0.00164 | +0.002114 ± 0.000026 | −1.37652 ± 0.00242 |
| 150 | −0.020664 ± 0.000016 | −0.82650 ± 0.00041 | +0.001768 ± 0.000007 | −0.93235 ± 0.00054 |
| 200 | −0.016600 ± 0.000008 | −0.64490 ± 0.00018 | +0.001623 ± 0.000003 | −0.71561 ± 0.00025 |
| 250 | −0.014014 ± 0.000005 | −0.53425 ± 0.00013 | +0.001535 ± 0.000002 | −0.58641 ± 0.00015 |
| 300 | −0.012231 ± 0.000004 | −0.45963 ± 0.00006 | +0.001476 ± 0.000001 | −0.50055 ± 0.00008 |
| 400 | −0.009845 ± 0.000002 | −0.36394 ± 0.00005 | +0.001379 ± 0.000001 | −0.39197 ± 0.00006 |

All 24 gas checks passed. For both comparisons the fitting changes stayed
within 0.05. Full CI changes were negative at every temperature and below
−0.10 at 100 K. Both classical and quantum results had to pass, with three
paired SE on the latter. All earlier 5Z and 6Z control blocks replayed
exactly, including the matched exterior. The checks on the final slice
change, the join positions and the quantum exterior correction passed
at their original limits. The run took 88.6 s.

With the matched exterior the following are the quantum results for the
combined sensitivity test. Subtract within each set of eight blocks before
combining the independent inner and exterior variances. Error is relative
to the previously exposed comparison. The [scorer](score.py) reports all
variants under `excitation/`.

| K | Change ± paired SE | Combined B₂ ± SE | Signed error |
|---|---:|---:|---:|
| 100 | −1.37506 ± 0.00240 | −1.64434 ± 0.03087 | +0.90876 |
| 150 | −0.93104 ± 0.00054 | 7.34183 ± 0.01792 | +0.84663 |
| 200 | −0.71434 ± 0.00024 | 11.31496 ± 0.00952 | +0.56654 |
| 250 | −0.58516 ± 0.00015 | 13.47505 ± 0.00770 | +0.44659 |
| 300 | −0.49931 ± 0.00008 | 14.68436 ± 0.00646 | +0.26810 |
| 400 | −0.39077 ± 0.00006 | 15.92008 ± 0.00308 | +0.04380 |

The matched quantum mean absolute error fell from 1.26268 to 0.51340,
but every signed error remained positive. Classical mean absolute error
rose from 0.54533 to 1.31844. These results make a direct test of the
excitation correction in a larger orbital space particularly valuable.
Neither experimental phase forecast has changed.

## Does the correction survive in 92 orbitals?

**The sign survived. The forecast missed its accuracy target.** Full CI
lowered the interaction energy relative to CCSD(T) at all 15 geometries.
Only 13 met the pointwise tolerance. Both misses occurred for pose 2,
with both bonds tilted 70.1° from the line of centers and a 90° twist.
The two rows below use unrounded values for the decisions.

| Separation (Å) | 36-orbital prediction (K) | 92-orbital change (K) | Error (K) | Limit (K) |
|---:|---:|---:|---:|---:|
| 2.70 | −3.97747 | −4.72168 | +0.74422 | 0.59662 |
| 3.32 | −1.40788 | −1.62030 | +0.21242 | 0.21118 |

The [forecast](diagnostics/H2.triple-lock.json) and scoring rule were recorded
in Beads #2070 before evaluating the 92-orbital energies. The earlier energies,
gas comparisons and both experimental targets were already exposed. We kept
the 0.754933 Å bond and changed the basis from aug-cc-pVDZ to aug-cc-pVTZ.
At each geometry the prediction was the signed double-zeta difference between
full CI and conventional CCSD(T). We required all 15 changes to be negative,
at least 14 errors within the larger of 0.020 K and 15% of the forecast
magnitude, and a weighted change at 3.32 Å within 0.15 K of the prediction.

### How did the larger calculation fit?

The [solver](spin_pairs.py) keeps all four electrons and all 92 spatial orbitals.
Each spin population has 4,186 two-electron determinants. The closed-shell
starting vector is unchanged by exchanging the two spin populations. The
Hamiltonian preserves that symmetry, so a symmetric coefficient matrix needs
8,763,391 numbers in place of 17,522,596. Multiplying off-diagonal entries by
√2 keeps dot products unchanged. For the interaction between opposite spins
we regroup the indices into pairs, multiply in both symmetric and antisymmetric
sectors and restore the determinant signs. No virtual orbitals were dropped.

We checked the converged vector in the full determinant space by applying
the Hamiltonian again with explicit electron indices. A small residual tests
the eigenpair. It does not establish a rigorous lower bound or exclude a
lower root. [Operator tests](test_spin_pairs.py) compare with explicit
diagonalization at five orbitals and PySCF contractions through 36 orbitals.
The [run](triple.py) used separate ghost calculations for both monomers,
subtracting their energies from the dimer at each level before differencing
methods. [Reconstruction tests](test_triple.py) use decimal arithmetic for
the subtraction and perturb each numerical control to check that a failure
withholds the comparison.

The [19 calculations](diagnostics/H2.triple.json) took 604.25 s and peaked at
10,667 MiB in one worker with five BLAS threads. All five numerical controls
passed. The largest residual was 0.993 times its target. The largest differences
between full CI and CCSD on a monomer and between equivalent ghosts were
0.000124 K and 0.000110 K. The three double-zeta checks reproduced the old
interactions within 0.00000020 K. Swapping and rotating pose 5 at 3.32 Å with
tighter settings changed the interactions by at most 0.000211 K.

### What does that tell us about the gas?

The [score](diagnostics/H2.triple-score.json) gives a weighted change at
3.32 Å of **−1.91174 K** against −1.76248 K predicted. The mean passed by
only 0.00074 K. A repeat at one orientation cannot bound numerical errors
at every geometry. The direct correction is more negative in 14 of 15 cases.
The error at 3.32 Å varies from +0.03352 K to +0.21242 K across orientations.

At that one radius, hold the triple-zeta CCSD(T) interaction U fixed. For
each correction Δ, average exp(−U/T) × expm1(−Δ/T) with the nine angular
weights and multiply by −2πr² × 0.602214076. At 100 K the change in the
classical B₂ integrand is −0.96565 cm³/(mol·Å) using the smaller basis for Δ
and −1.04742 using the larger. This is a local comparison. Poses 2, 5 and 8
at 2.70 and 4.55 Å cannot give angular means at those radii. A gas integral
needs the correction between radii and over the remaining orientations.
The earlier quantum improvement remains conditional. Neither experimental
phase prediction has been revised.

### Could we use three expensive poses per radius?

**At 3.32 Å this looks promising.** The [angular comparison](twist.py)
uses the three right-angle twists, poses 2, 5 and 8. For each, subtract the
36-orbital change from the direct 92-orbital change. Add that offset to
the smaller calculation for the other twists with the same two polar tilts.
For comparison, pool the three offsets using the polar weights and apply
that one number to every pose. The results below are retrospective.
All nine answers were visible when we chose this comparison.

| Correction to the 36-orbital prediction | Mean absolute error on six other poses (K) | Largest absolute error on six (K) | Signed error of nine-pose mean (K) |
|---|---:|---:|---:|
| None | 0.12115 | 0.19804 | +0.14926 |
| One common offset | 0.06099 | 0.12190 | −0.00615 |
| Match both tilts | 0.00926 | 0.01945 | −0.00615 |

The two adjusted means agree by construction. Averaging the three offsets
before adding them preserves the weighted mean. It loses information about
individual geometries. Of the weighted variance in the direct minus predicted
change, 98.55% lies between the three tilt pairs. Only 1.45% lies between
twists **within** a pair. These fractions describe this angular grid alone.

The exponential in the classical gas calculation also distinguishes the two
adjustments. At 100 K the local changes are −1.05128 with one offset and
−1.05049 with separate offsets, against −1.04742 cm³/(mol·Å) directly.
[Tests](test_twist.py) perturb the six comparison answers, check that neither
prediction moves, and recheck the integrands at six temperatures. This saving
would need a prospective test at other radii. The failed forecast above stands.

## Can three tilt pairs predict the other twists?

**Yes at both tested distances.** With three fresh right-angle inputs per
distance, matching the two tilts reduced the mean absolute error on the six
other twists by 94.9% at 2.95 Å and 90.7% at 3.96 Å against the unchanged
prediction. Interpolating the earlier grid also passed its separate test.
At 2.95 Å this second method underestimated the magnitude of the change at
all nine poses. Small errors can still add up in a gas calculation.

We tested two separations on opposite sides of the 3.32 Å comparison.
The [plan](diagnostics/H2.tilt-lock.json) was recorded in Beads #2072 before
running the [calculation](tilt.py). Previous double-zeta energies, earlier
triple-zeta results at 2.70, 3.32 and 4.55 Å, gas comparisons and experimental
targets were exposed. We found no previous triple-zeta full CI results at
2.95 or 3.96 Å. The quantity to predict is still the interaction energy
change from conventional CCSD(T) to full CI in 92 orbitals, in kelvin.

1. Repeat two known 36-orbital calculations. Compute the 92-orbital changes
   at a 90° twist for each pair of tilts at both distances. These are poses
   2, 5 and 8. For each pose take the difference from its 36-orbital change.
2. Apply each offset to the two other twists with the same tilts and distance.
   A simpler prediction gives every pose at a distance the same weighted
   average offset. A second reference keeps the 36-orbital values unchanged.
3. Write the [predictions](diagnostics/H2.tilt-predictions.json) before
   starting any of the twelve remaining twists. The digest in #2074 was
   recorded after job 8 and before job 9 finished. The program checks it
   again before every subsequent job. The [scorer](tilt_check.py) reconstructs
   the prediction bytes from the six inputs.
4. Compute all twelve targets and a tighter rotated repeat of pose 1 at
   2.95 Å with the two molecules exchanged. Subtract both ghost monomers
   separately at each electronic level. The five numerical controls from
   the earlier test apply before either comparison can be reported.

Each distance must pass separately. The six direct changes must be negative.
Their predictions must have mean absolute error at most 0.025 K and at most
half the error of each reference. The largest absolute error must be at most
0.060 K. The weighted mean over all nine poses must be within 0.020 K.
At each of 100, 150, 200, 250, 300 and 400 K the relative error in the local
classical B₂ integrand change must be at most 2%. As above, we hold the
92-orbital CCSD(T) energies fixed in this last comparison.

### Could the older grid have predicted the same changes?

The [supplementary prediction](diagnostics/H2.tilt-radial.json) was recorded
in #2073 while the right-angle calculations were running. We had seen
timings, no new energies. None of the twelve target jobs had begun. It uses
the 15 older 92-orbital changes and the existing 36-orbital grid.

Let D be the 92-orbital change minus the 36-orbital change. At a 90° twist,
[interpolate](tilt_radial.py) r⁶D linearly in 1/r between the two adjacent
old distances for the same tilts. For any other twist, add the difference
between its r⁶D and the right-angle r⁶D at 3.32 Å. Divide by r⁶ and add the
36-orbital prediction at the requested pose. The scaling is a hypothesis
about a smooth residual. It does not establish the long-range law.

Apply the same absolute, sign, weighted mean and local gas tests. Require
at least a factor of two improvement over the unchanged prediction. This
method uses no fresh angles, so we report its errors on the six right-angle
inputs separately. Its comparison to the two methods using fresh inputs is
descriptive. The two verdicts use the same direct energies.

### How large were the errors?

All five controls passed on the [21 calculations](diagnostics/H2.tilt.json).
One worker with five BLAS threads took 748.7 s and peaked at 10,595 MiB.
The largest residual was 0.918 times its target. Monomer disagreement was
at most 0.000118 K and equivalent ghosts agreed within 0.000005 K. The
36-orbital calculations reproduced the earlier results within 0.00000008 K.
The tighter repeat changed the interaction energies by at most 0.000178 K.

The [scores](diagnostics/H2.tilt-score.json) below use kelvin. The first two
errors in each row use only poses 1, 3, 4, 6, 7 and 9. The last column uses
all nine poses at that radius. Signed error is estimate minus direct.

| Å | Prediction | Mean absolute error | Largest absolute error | Weighted mean error |
|---:|---|---:|---:|---:|
| 2.95 | Unchanged | 0.30779 | 0.42287 | +0.35084 |
| 2.95 | Common offset | 0.09202 | 0.18928 | −0.01019 |
| 2.95 | Match tilts | 0.01568 | 0.02931 | −0.01019 |
| 2.95 | Older grid | 0.01453 | 0.02025 | +0.01375 |
| 3.96 | Unchanged | 0.03249 | 0.06341 | +0.04282 |
| 3.96 | Common offset | 0.02462 | 0.04735 | −0.00213 |
| 3.96 | Match tilts | 0.00302 | 0.00749 | −0.00213 |
| 3.96 | Older grid | 0.00307 | 0.00691 | −0.00201 |

The direct weighted changes were −3.64373 K and −0.66980 K. For right-angle
poses 2, 5 and 8, the older grid gave signed errors +0.010035, +0.011996 and
+0.014321 K at 2.95 Å, then −0.000007, −0.002815 and −0.006040 K at 3.96 Å.
The smallest difference is below the scale of the control variations.

At 100 K, the direct changes to the classical integrand were −0.81401 and
−0.49789 cm³/(mol·Å). Matching tilts gave −0.81609 and −0.49940, and the
older grid gave −0.81094 and −0.49941. Across all twelve distance and
temperature combinations, the largest relative errors were 0.315% for
matching tilts and 0.378% for the older grid.

This supports using the cheaper rule for these two interior distances in
this finite basis. The test does not bound errors between samples, at
other bond lengths, in the core or beyond 4.55 Å. The next physical
question is how much those regions contribute to the integrated result.
Both original experimental misses and the failed 13-of-15 test stand.

## How much of the gas change lies outside the test?

**About a quarter on the smaller calculation.** At 100 K, 23.6% of the
classical B₂ change lies outside 2.70–4.55 Å. The greatest missing contribution
comes from distances **above** 4.55 Å. Near 400 K the shorter distances
also matter. The missing share for the 92-orbital correction remains unknown.

This is a [reanalysis](gas_support.py) of exposed results. Beads #2076
recorded the expectation that at 100 K the outer contribution would exceed
the inner one in magnitude. The [data](diagnostics/H2.support.json) include
both original gas curves, their digests, each radial contribution and the
paired path differences. Open **What lies outside?** in the offline explorer
to switch temperatures and compare starting surfaces.

### What can we measure on a complete grid?

We know the conventional CCSD(T) and full CI interactions at 26 distances
and nine orientations for rigid H₂ in 36 orbitals. Interpolate each
interaction separately with shape-preserving cubic polynomials (PCHIP).
Integrate the difference of Boltzmann factors over each interval with 32
Gauss–Legendre nodes and the same nine angular weights. The impenetrable
core below 1.80 Å and zero potential beyond 19 Å cancel in this comparison.
The table gives signed classical changes in cm³/mol. Share uses the signed
sum of both exterior regions divided by the signed total.

| K | 1.80–2.70 Å | 2.70–4.55 Å | 4.55–19 Å | Total | Outside |
|---:|---:|---:|---:|---:|---:|
| 100 | −0.00566 | −0.94837 | −0.28669 | −1.24072 | 23.6% |
| 150 | −0.01331 | −0.64507 | −0.18874 | −0.84712 | 23.9% |
| 200 | −0.02010 | −0.49481 | −0.14067 | −0.65559 | 24.5% |
| 250 | −0.02545 | −0.40333 | −0.11212 | −0.54090 | 25.4% |
| 300 | −0.02952 | −0.34119 | −0.09320 | −0.46391 | 26.5% |
| 400 | −0.03489 | −0.26157 | −0.06969 | −0.36614 | 28.6% |

At 100 K the absolute tail contributions sum to 0.29960. The signed
contributions from 4.55–5.50, 5.50–7.70 and 7.70–19 Å are −0.14240,
−0.10732 and −0.03696. At 400 K the band from 2.40 to 2.70 Å alone
contributes −0.03094.

Apply the same electronic difference to the larger composite surface with
bond motion. The outside share ranges from 20.7% to 29.3%. All twelve
classical totals reproduce the earlier changes within 10⁻⁸ cm³/mol.
The earlier quantum shifts at 100 K are −1.18549 ± 0.00164 on the native
surface and −1.37652 ± 0.00242 on the composite. We subtracted paths within
each of eight groups before calculating the sampling SE. Those whole-range
quantum comparisons cannot assign contributions to classical distance bands.

### How much could the larger basis add inside the window?

First hide all but the same 33 points on the known grid. Retain the three
90° twists at 2.70 and 4.55 Å and all nine poses at 2.95, 3.32 and 3.96 Å.
Fill the missing endpoint twists with their contrasts to 90° at 3.32 Å,
scaled by the inverse sixth power of distance. Interpolate the correction
times r⁶ linearly in inverse distance. At 100 K this changes the known
window integral by +0.00441 cm³/mol. The integral of absolute errors is
0.00965. Both include errors from angular completion and interpolation.

Now repeat on the **additional** energy D, the 92-orbital full CI correction
minus the 36-orbital one. Apply D to the already corrected surface only
between 2.70 and 4.55 Å. This keeps the underlying reference fixed.
It does not construct a complete triple-zeta surface. All entries are
classical sensitivities in cm³/mol at 100 K.

| Reconstruction | Rigid 36-orbital surface | Larger composite |
|---|---:|---:|
| All five distances | −0.07817 | −0.09859 |
| Original three distances | −0.07848 | −0.09864 |
| Nearest complete set of twists for each endpoint | −0.07819 | −0.09862 |
| Linear in D and r | −0.08615 | −0.10804 |
| All five, integrate only 2.95–3.96 Å | −0.05744 | −0.07103 |

Leaving out each complete distance before reconstructing either endpoint
gave mean absolute errors of 0.01373, 0.00517 and 0.00303 K in order of
increasing distance. When 3.32 Å was absent we used the closest remaining
complete set to 3.32 Å. This is sensitivity to removing observations after
seeing the answers. The interpolation choice moves the integral more than
adding the two new distances. Neither comparison bounds unseen angular errors.

### Can we limit the missing contribution?

Only under extra assumptions. Suppose |D| is at most its largest observed
value A = 0.74422 K in the core and at most C/r⁶ beyond R = 4.55 Å,
where C = max r⁶|D| = 293.19 K·Å⁶. Keep the same hard core and a zero
reference beyond 19 Å. On each interval [a,b] use the lesser endpoint
reference energy for each angle to upper-bound its Boltzmann weight.
Multiply the angular average by 2π × 0.602214076 and the following factors.

* Inside 2.70 Å use expm1(A/T) × (b³ − a³)/3.
* Outside R use R⁶ expm1(C/(TR⁶)) × (a⁻³ − b⁻³)/3. Convexity gives
  expm1(zx) ≤ x expm1(z) for x = (R/r)⁶ in [0,1]. Beyond 19 Å take
  b to infinity with unit reference weight.

On the rigid surface at 100 K the resulting conditional absolute limits
are 0.00355, 0.04034 and 0.00054 cm³/mol for the core, tail through 19 Å
and remaining tail. Doubling A and C gives a combined 0.08890 cm³/mol.
These assumptions have **no general guarantee**. Repeating the scale
selection on the smaller correction using only the 33 retained points,
even doubled limits miss 18 of 36 core and 9 of 99 outer grid values.
That test concerns pointwise energies. It cannot establish a violation
of the integrated limits for D.

This identified 5.10 and 6.70 Å as useful tests of the tail, with a check
near 2.40 Å for the warmer gas. The following study uses its own forecast
and numerical controls for those small differences.

## What did the expanded hydrogen grid change?

**Estimated.** The energy forecast **missed**. Four of five distance
groups passed every check. At 6.70 Å, the extra attraction was smaller
than predicted. A separate prediction about where the gas changes most
**passed**. At 100 K the newly sampled tail matters more than the inner
flank. At 400 K the order reverses. Both results concern a rigid hydrogen
pair and a finite range of separations.

### What was new?

The [forecast](diagnostics/H2.exterior-lock.json) was recorded in Beads #2081 before
the [new calculation](exterior.py). Its SHA-256 starts with `9b7906890b83`.
The 26-distance double-zeta (DZ, 36 spatial orbitals) comparison, the earlier
33 triple-zeta (TZ, 92 spatial orbitals) points, and the two experimental
comparisons were already visible. The targets were new **paired numerical
differences** on an already studied molecule.

For each method and basis, subtract the two isolated-molecule energies in
the full dimer basis from the dimer energy. For a given orientation and
distance let δ be this counterpoise-corrected full CI interaction minus the
corresponding conventional CCSD(T) interaction. The target D = δ(TZ) − δ(DZ)
asks how much the full CI correction changes with the basis. D alone cannot
convert a DZ interaction into a TZ interaction.

We computed all nine orientations at 5.10, 6.70 and 2.40 Å. At 2.70 and 4.55 Å
we computed the six missing twists per distance. Together with the old points,
this makes 72 distinct positions, nine at each of eight distances. The three
known right-angle pivots at each old edge count in the full angular mean.
They never count as new predictions.

For a pose i let j be its 90° pivot at the same two tilts, e the nearest old
boundary, and m = 3.32 Å. The fixed rule predicted

```text
D_pred(i,r) = [e⁶ D(j,e) + m⁶ (D(i,m) − D(j,m))] / r⁶ .
```

The [score](diagnostics/H2.exterior-score.json) compares against predicting
zero. Each group had to halve the zero predictor's mean absolute error (MAE).
After multiplication by r⁶, the limits in K·Å⁶ were 45 for MAE, 100 for
worst absolute error and 30 for absolute error of the nine-pose weighted
mean. The mean had to be negative after allowing for numerical sensitivity.
**Every group had to pass every check.** This is a test of the prediction,
separate from whether the direct calculations were usable.

| Distance (Å) | New poses | MAE (K) | Zero MAE (K) | Scaled MAE | Scaled maximum | Scaled signed mean error | Result |
|---:|---:|---:|---:|---:|---:|---:|:---|
| 2.40 | 9 | 0.061162 | 1.102252 | 11.688 | 30.854 | −14.231 | Pass |
| 2.70 | 6 | 0.011560 | 0.574312 | 4.479 | 12.365 | +3.087 | Pass |
| 4.55 | 6 | 0.000498 | 0.013409 | 4.423 | 10.080 | +0.757 | Pass |
| 5.10 | 9 | 0.000534 | 0.006606 | 9.390 | 24.770 | −5.209 | Pass |
| 6.70 | 9 | 0.000397 | 0.001023 | 35.933 | 58.852 | **−38.131** | **Miss** |

The scaled columns are in K·Å⁶. The signed error is forecast minus direct
calculation. Every angular mean was negative. At 6.70 Å the predicted
mean was −0.00171027 K. The calculation gave −0.00128874 K. Scaling their
difference puts the magnitude 8.131 K·Å⁶ above the limit. A small error
in kelvin matters here because a shell at large separation occupies
more volume. The sixth-power factor tests the assumed energy scaling.
The volume element in the gas integral grows only as r².

### What can be resolved numerically?

The [fragment ledger](diagnostics/H2.exterior.json) contains 39 matched pairs of
basis calculations plus seven tighter paired checks with the molecules exchanged
and the Cartesian axes cycled. Those repeats cover all three right-angle tilt
pairs at 5.10 and 6.70 Å and pose 5 at 2.40 Å. Each of 92 jobs includes both
ghost-monomer calculations and the dimer. The [reader](triple_check.py)
checks the residuals, agreement between the two-electron solutions, equal-tilt
symmetry, recovery of the older DZ grid and the largest discrepancy over
**all** repeats. A bad early repeat can no longer be hidden by a later one.

The largest residual divided by its tolerance was 0.98601. The largest
monomer and symmetry differences were 1.4242 and 0.2284 µK. Recovering
the earlier DZ interactions gave a maximum discrepancy of 0.00071670 K.
The largest change among the repeated interaction energies was 3.2558 µK.
The largest change in the paired difference D was 0.3591 µK. All five
numerical controls passed.

The single run used one worker and five BLAS threads. The solver recorded
1,862.51 seconds with a further 20 seconds charged against its 3,100 second
budget. Sampled peak memory was 10,846.52 MiB against a limit of 13,000 MiB.
These are cooperative and sampled checks. No OS hard-limit claim is made.

For each new D the [scorer](exterior_check.py) takes the largest of 20 µK,
twice the largest change in D on a paired repeat, and eight times the larger
of the two monomer and symmetry discrepancies. The 33 old values retain
a separate 1 mK sensitivity. Equality with a threshold leaves the sign
unresolved. The raw signed estimate remains in the record. These are
empirical numerical checks. They cannot bound the error in the physics.

The 20 µK floor determined all 39 new sign tests. Of these, 36 were
negative and three positive. The positives were poses 7 and 9 at 4.55 Å
and pose 7 at 6.70 Å. The **old** 4.55 Å pivot at pose 8 is +0.00047067 K.
Its sign remains unresolved at the original 1 mK scale.

After scoring we asked in #2090 whether the older inputs could explain
the 6.70 Å miss. The [input calculation](exterior_inputs.py) collects
the coefficients of each shared pivot before taking absolute values.
It also cancels the terms of the three already known poses when they
appear on both sides of an angular comparison. At 6.70 Å the old and
new inputs contribute ±10.658 and ±1.809 K·Å⁶ to the signed mean error.
The [resulting range](diagnostics/H2.exterior-inputs.json) from −50.599
to −25.663 straddles the cutoff. Raising the three old 4.55 Å pivots
by 1 mK together would give −29.258 K·Å⁶. This is a sensitivity example.
**The forecast remains a miss.** Five of 39 predicted signs are
unresolved under the same perturbations. Two others, both pose 9 at
5.10 and 6.70 Å, disagree with the direct signs.

### Can we carry the 5.10 Å correction out to 6.70 Å?

After scoring, we compared the two new outer distances directly (#2101).
At each pose let X = 5.10⁶ D(5.10) and Y = 6.70⁶ D(6.70). The original
forecast used the same scaled coefficient C for both. Subtracting its two
scaled errors gives (C − Y) − (C − X) = X − Y. This removes the older
pivots, including their uncertainty, from this particular question.

The [direct comparison](diagnostics/H2.exterior-contrast.json) gives an
angular mean X − Y of **−32.92221 K·Å⁶**. Moving each of the 18 new inputs
by up to 20 µK gives [−35.08330, −30.76112]. Seven poses have a negative
difference, pose 8 is unresolved and pose 9 is positive. Only pose 7
changes the sign of D itself between the two distances.

Carrying X to the second shell misses the −30 limit even at the nearest
end of this range. An equal allowance of 27.0438 µK per input would first
reach the limit. Could *some* constant still pass both angular means?
Yes. The two ±30 bands overlap whenever the gap is at most 60. The smallest
possible worst error on these two means is half the gap, 16.46110 K·Å⁶
with a range of [15.38056, 17.54165]. This observation gives no guarantee
for individual poses. We did not refit or rescore the forecast.

The [gas calculation](exterior_contrast.py) compares carrying X throughout
5.10–6.70 Å with interpolating the scaled coefficient from X to Y in 1/r.
Carrying X makes the estimated classical change more negative at all six
temperatures on both references. On the native reference the changes in
cm³/mol for this band alone are

| T (K) | Carry X | Interpolate | Carry minus interpolate | Paired range |
|---:|---:|---:|---:|---:|
| 100 | −0.00815395 | −0.00734105 | −0.00081291 | [−0.00086622, −0.00075959] |
| 400 | −0.00199921 | −0.00179912 | −0.00020009 | [−0.00021322, −0.00018696] |

The same X enters both estimates. At interpolation weight
u = (1/5.10 − 1/r)/(1/5.10 − 1/6.70), the derivative of the difference
with respect to X has the sign of 1 − (1 − u) exp[u(X − Y)/(T r⁶)].
Since log(1 − u) ≤ −u for 0 ≤ u < 1, checking max(X − Y) < T × 5.10⁶
over the allowed inputs suffices for a nonnegative derivative. At u = 1
the factor is one. The difference decreases with Y, so opposite endpoints
give the paired limits. They cover the specified numerical perturbations
only. This comparison says nothing about the unsampled gas beyond 6.70 Å
or the quantum response.

### How much does each region contribute?

For each orientation with weight w use the already corrected energy U in
kelvin. Compute the [change in the classical second virial coefficient](exterior_gas.py)
on the indicated bands, in cm³/mol, with r in Å.

```text
ΔB₂ = −2π × 0.602214076 × Σ w ∫ r² exp(−U/T) expm1(−D/T) dr .
```

The native reference is the rigid 36-orbital full CI interaction. The
alternative adds the DZ full CI correction to the existing larger composite.
The rigid D is held fixed on transfer. Applying D to a reference that already
contains the DZ correction avoids counting that correction twice.

We preserve all 26 knots in the shape-preserving cubic interpolation of U.
For D we connect r⁶ D linearly in 1/r, then repeat with D linear in r.
The [band results](diagnostics/H2.exterior-gas.json) stop at 2.40 and 6.70 Å.
On each original interval 32 and 64 Gauss nodes check numerical convergence.
The sign test moves all inputs to their lower and upper thresholds. The
weights in either interpolation rule are nonnegative. Under these assumed
perturbations the gas response is monotone in each input. A band whose range
includes zero has an unresolved sign. These limits omit the interpolation and
angular errors.

| T (K) | Inner | Window | Near tail | Far tail | Total | Linear total | Composite total |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 | −0.00081 | −0.07823 | −0.00635 | −0.00734 | −0.09273 | −0.10366 | −0.11457 |
| 150 | −0.00186 | −0.05461 | −0.00414 | −0.00485 | −0.06546 | −0.07269 | −0.07750 |
| 200 | −0.00274 | −0.04255 | −0.00307 | −0.00362 | −0.05198 | −0.05744 | −0.06008 |
| 250 | −0.00338 | −0.03504 | −0.00244 | −0.00289 | −0.04374 | −0.04817 | −0.04973 |
| 300 | −0.00381 | −0.02985 | −0.00202 | −0.00240 | −0.03808 | −0.04182 | −0.04275 |
| 400 | −0.00424 | −0.02310 | −0.00151 | −0.00180 | −0.03064 | −0.03351 | −0.03375 |

Each row gives estimated changes in cm³/mol. The first five values use
the native reference and scaled interpolation. The four intervals are
2.40–2.70, 2.70–4.55, 4.55–5.10 and 5.10–6.70 Å. The last columns
change only the interpolation or only the reference. The totals use
unrounded values.

At 100 K the two outer bands sum to −0.01369 cm³/mol on the native
reference. The inner region contributes −0.00081. At 400 K these become
−0.00331 and −0.00424. In the warmer gas, close approaches carry more
weight despite the steep repulsive wall. The predicted change of order
survives opposing numerical perturbations under **both** rules. Even the
linear comparison at 400 K places the inner region below −0.00440
and the outer bands above −0.00406 cm³/mol. The temperature of the
crossover was never a target.

### Could different orientation weights change the result?

We asked this after seeing the energy and gas results (#2110). Keep the same
nine poses and allow any nonnegative weights that preserve the [five angular
moments](sparse_mean.py) used in the earlier bond study. The moments are the
constant, the symmetric degree-two term and three products of degree two
with azimuthal orders 0, 1 and 2. The constant fixes the sum of the weights.

The [calculation](exterior_angles.py) finds all 15 extreme choices. To see why
this works, put the five moments for each pose in a column. Any six columns
are dependent, so a rule with six or more positive weights can move a little
in two opposite directions while preserving every moment. It cannot be an
extreme point. The earlier enumeration found no rule on four or fewer poses.
We solved the five equations on each independent set of five columns and
kept every positive solution. Every allowed rule is a mixture of these 15.
The earlier choice of poses 1, 2, 4, 6 and 9 is one of them.

Here are the signed mean errors in K·Å⁶. Each range in the last column
allows the weights and the electronic inputs to change together. The
[archive](diagnostics/H2.exterior-angles.json) identifies the weights
that attain each endpoint.

| Comparison | Original nine | Earlier five | Vary weights only | Vary both |
|---|---:|---:|---:|---:|
| Forecast at 6.70 Å | −38.13097 | −37.09244 | [−39.53624, −36.82296] | [−52.01012, −24.23929] |
| Carry 5.10 Å to 6.70 Å | −32.92221 | −33.53373 | [−33.53373, −32.23046] | [−35.69482, −30.06937] |

The original forecast misses at every nominal weighting. Allowing the
older inputs to move by 1 mK still leaves its interpretation uncertain.
For the direct comparison we predicted that some choice would reach −30.
**That prediction failed.** Poses 2, 3, 4, 5 and 7 come closest, with weights
of 8.17%, 34.36%, 8.52%, 36.85% and 12.10%. Raising every near input and
lowering every far input by 20 µK still leaves a gap of 0.06937 K·Å⁶.
An allowance of 20.642 µK would just reach the cutoff. This narrow margin
depends on the assumed numerical threshold.

For each pose we subtract the inner contribution from the tail contribution
before varying the weights. The two bands use disjoint energies, so the
smallest difference uses the lower tail and upper inner endpoints. The
original forecast uses shared inputs with the same coefficient sign wherever
they recur. The direct comparison cancels those inputs. Consequently each
extreme is attainable with one common perturbation across poses.

| T (K) | Native tail minus inner | Composite tail minus inner |
|---:|---:|---:|
| 100 | [−0.013154, −0.012573] | [−0.011965, −0.011495] |
| 250 | [−0.002032, −0.001861] | [−0.000365, −0.000137] |
| 300 | [−0.000689, −0.000543] | [+0.000846, +0.001047] |
| 400 | [+0.000872, +0.000994] | [+0.002123, +0.002283] |

These ranges use scaled interpolation and have units of cm³/mol. Both
contributions remain negative. At 300 K the tail matters more on the
native reference and the inner region matters more on the composite.
The same division holds for straight lines. Both references retain the
100 and 400 K ordering. Carrying the near coefficient instead of interpolating
to the far one makes the gas change more negative in all 12 comparisons.
None of these checks constrains the energies of orientations outside the
nine sampled poses.

### How much is due to the grid?

Before reading the new energies we registered a secondary test in #2082.
The [smaller-basis control](exterior_grid.py) hides all but the chosen
orientations and distances, then compares the result with the full 26-knot
calculation over **the same restricted interval**. Absolute errors are taken
before either angular or radial summation. We split panels where the
reconstructed change crosses the reference so quadrature can resolve the
corners of the absolute value. An independent calculation uses 96 uniform
subdivisions per knot interval and subtracts Boltzmann factors directly.

At 100 K on the native reference the integrated absolute errors are 0.009686
and 0.105898 cm³/mol, respectively, for the scaled and linear rules. Scaled
interpolation gives the smaller error at all six temperatures on both surfaces.
Completing the twelve endpoint twists reduces the native 100 K window error
from 0.009655 to 0.009310 cm³/mol. The earlier unsplit 32-node estimate for
the first of these was 0.00965432. Splitting at the crossings gives 0.00965457.
The earlier archive is unchanged.

At 100 K, completing both end distances in the original window shifts
the D estimate from −0.078166 to −0.078229 cm³/mol on the native surface
and from −0.098587 to −0.098681 on the composite. These shifts are much
smaller than the effect of changing the interpolation rule. The
[grid results](diagnostics/H2.exterior-grid.json) include the signed and
absolute contributions and both surface choices at all six temperatures.

All nine new 2.40 Å values exceed the old core assumption |D| ≤ 0.74422 K,
even after allowing for numerical sensitivity. All 18 new tail values
fit the old 293.19/r⁶ assumption. Doubling both scales covers all 27 new
points. The earlier counterexamples on the smaller grid still stand.
Neither outcome establishes a bound at an untested geometry.

### Which distances matter most?

The second [sensitivity test](exterior_omit.py), registered in #2084 during the
electronic run before inspecting the new energies, drops one whole interior
distance. Use only the two adjacent distances to predict it. The endpoints
and the integration interval never change. Six tests include previously
exposed values. We separately score just the six new twists at 2.70 Å and
the nine new poses at 5.10 Å. Both comparisons share data with the primary
study and cannot serve as independent replication.

The scaled rule had the lower MAE at all six interior distances.
For the new 2.70 Å twists the errors were 0.04378 K with the scaled rule
and 0.09187 K with straight lines. At 5.10 Å they were 0.000426 and
0.004107 K. Both pairs remain separated after allowing the two neighbors
and target to vary by their numerical thresholds.

The [omission record](diagnostics/H2.exterior-omit.json) reports each
signed change as the reduced grid minus the full grid. In the native
scaled calculation at 100 K, omitting 3.96 Å moved the estimate by
−0.00104026 cm³/mol. Its magnitude just exceeds the full grid’s
0.00099091 cm³/mol numerical sensitivity. This satisfied the forecast.
It leaves the direction uncertain if the two grids are allowed to move
independently. On the central estimates the largest movement comes
from 3.96 Å at 100–250 K and 2.70 Å at 300–400 K. Straight lines favor
3.32 Å at all six temperatures.

### Can the same energies change that ranking?

We asked this **after** scoring the omissions. The original calculation
allowed two different values for a shared energy. The [paired comparison](exterior_paired.py)
instead moves each energy once and uses that value in both grids. Only
the panels touching the omitted knot can change.

For one pose write F for the full interpolation of D and F + h e for
the reduced interpolation. Here h is the weight of the omitted knot in
the full grid and e is its prediction error. Let c be the coefficient
of one neighbor in that prediction and w its weight in F. The derivative
of the signed gas change with respect to that neighbor has the sign of

```text
h c − w expm1(h e / T).
```

For a given three-knot span [a,b], both h and w are bounded by L = 1
for straight lines and L = (b/a)⁶ for the scaled rule. Let z = L times
the largest possible positive e/T, or zero if e is always negative.
Since expm1(u) ≤ u exp(u) for u ≥ 0, c > z exp(z) is sufficient for the
neighbor derivative to be positive wherever h is positive. We check
this for both neighbors on every span. The omitted value enters only
the full grid, with the opposite sign. The upper change therefore uses
both neighbors high and the omitted knot low. Reverse all three for
the lower change. The code refuses this shortcut when the condition fails.

The [paired ranges](diagnostics/H2.exterior-paired.json) resolve 120 of
144 signs across six omissions, two surfaces, two interpolation rules
and six temperatures. The original independent comparison resolves 69.
The check in #2092 kept a 10⁻¹⁰ cm³/mol margin around zero. The native
scaled change for 3.96 Å at 100 K stays between −0.001821 and −0.000260
cm³/mol. The 2.70 Å change at 400 K stays between +0.000306 and
+0.000330 cm³/mol. Both direction predictions held.

An overlap in possible magnitudes alone cannot prove that the order
changes. In #2093 we specified a [direct check](exterior_rank.py) after
seeing these ranges. For each comparison we tried six shared grids.
One moves the central leader to the endpoint closest to zero. Each
other grid moves one rival to its endpoint farthest from zero.
We then recompute **all six** changes on each grid.
The [examples](diagnostics/H2.exterior-rank.json) show a different
leader for all twelve scaled comparisons. At 100 K, raise every D at
3.32 and 4.55 Å by its own threshold, and lower each D at 3.96 Å by
its threshold. On that single native grid the magnitude of the 3.32 Å
change is 0.00088106 cm³/mol, ahead of 0.00025958 for 3.96 Å. At
400 K the opposite perturbation lets 3.96 Å overtake 2.70 Å. For
straight lines the 3.32 Å lead survives the entire numerical range
on both surfaces. Its stability does not make the interpolation more
accurate.

On the exposed DZ control we can also check what the expanded interval
still omits. The native net fraction outside falls from 23.6–28.6% with
the earlier window to **5.2–5.7%** across the same six temperatures.
At 100 K the omitted signed changes below 2.40 and above 6.70 Å are
−0.00000485 and −0.06810 cm³/mol. At 400 K they are −0.00395 and
−0.01697 cm³/mol. The composite reference leaves 4.7–5.8% outside.
These fractions use the signed net sum divided by the full signed change
on the 1.80–19 Å DZ grid. They do not determine the missing fraction of D.

### Which old inputs should we check first?

**Poses 2 and 5 at 4.55 Å.** Their right-angle energies enter predictions
for six of the nine poses at 6.70 Å. The [precision calculation](exterior_precision.py)
keeps every central value fixed and replaces the 1 mK numerical threshold
by 20 µK on any subset of the three old right-angle inputs. Each row shows
the resulting range of the signed mean error times r⁶ at 6.70 Å. The lower
edge of the allowed band is −30 K·Å⁶.

| Poses checked at 4.55 Å | Low (K·Å⁶) | High (K·Å⁶) | Entire range misses? |
|---|---:|---:|---|
| None | −50.599 | −25.663 | No |
| 2 | −46.900 | −29.361 | No |
| 5 | −46.653 | −29.608 | No |
| 8 | −49.546 | −26.715 | No |
| 2, 5 | −42.955 | −33.307 | Yes |
| 2, 8 | −45.848 | −30.414 | Yes |
| 5, 8 | −45.601 | −30.661 | Yes |
| 2, 5, 8 | −41.903 | −34.359 | Yes |

With the original nine weights no single repeat settles the question.
Checking any pair would put the whole range below the cutoff. **Only poses
2 and 5 together do so for every allowed angular weighting.**

This second comparison uses the already exposed [angular limits](diagnostics/H2.exterior-angles.json)
and [repeat design](diagnostics/H2.exterior-precision.json) (#2113). The
three tilt pairs have total weights of 0.42529, 0.45370 and 0.12100. The
constant, symmetric P₂ term and P₂ product fix these totals. In fact, with
two distinct P₂ values a and b, the three rows (1, 2a, a²), (1, a+b, ab)
and (1, 2b, b²) have determinant (b−a)³. The weights can move between
twists without changing these totals.

Each pivot enters all three twists of its tilt pair with coefficient
4.55⁶. If M is the sum of the selected tilt-pair weights, tightening those
pivots moves each endpoint inward by 4.55⁶ M × 0.00098 K·Å⁶. The same
shift applies at every angular extreme. The [independent test](test_exterior_precision.py)
enumerates all 4,096 corners of the 12 old inputs for every subset of repeats
and all 15 angular extremes. It moves the nine new values in the opposing
direction for each endpoint.

| Repeated poses | Low over all weights (K·Å⁶) | High over all weights (K·Å⁶) |
|---|---:|---:|
| None | −52.010 | −24.239 |
| 2, 5 | −44.367 | −31.883 |
| 2, 8 | −47.260 | −28.990 |
| 5, 8 | −47.013 | −29.237 |
| 2, 5, 8 | −43.315 | −32.935 |

The earlier five-pose rule attains every upper endpoint. Even for poses
2 and 5, raising both central D values by 241.4 µK would bring that endpoint
to the cutoff. Repeating all three raises this tolerance to 330.8 µK and
also checks the unresolved sign at pose 8. Actual repeats could move the
central values or show a larger noise floor. Record both effects and the
old 1 mK consistency check before interpreting them. The original forecast
still missed.

The [proposed test](diagnostics/H2.exterior-precision.json) separates the three
previously seen values from 18 new forecasts. At 3.64 Å, interpolate r⁶D
in 1/r between 3.32 and 3.96 Å. At 7.70 Å carry forward r⁶D from 6.70 Å.
Each nine-pose group must meet all five original criteria against zero.
At 3.64 Å the mean absolute error must also beat a straight line in D and r.
Repeat poses 2, 5 and 8 at each distance with both bases, tighter tolerances,
rotation and fragment exchange. An incomplete schedule or a failed control
withholds the scores. Beads #2095–2097 record the design and forecast digest.

**This is a cost estimate. No additional solver jobs ran.** Resample whole
DZ/TZ timing pairs independently within each profile, drawing 21 ordinary
and 9 tighter pairs from the 39 and 7 recorded pairs. The 10,000 trials
include startup, observed overhead and a 100 s reserve. For 60 jobs and 180
fragments the median is 1,360.59 s and the 90th percentile is 1,371.94 s.
Using the slowest observed pair for every job of its kind gives 1,455.26 s.
These times leave room under a proposed 1,600 s limit with one worker,
five BLAS threads and a 13,000 MiB stop. They neither guarantee performance
on a new host nor authorize a chained run.

The earlier 13 hits out of 15 still fail the requirement of 14. Both original
experimental screens remain failures. The classical analysis leaves the
quantum response and the liquid–vapor boundary open.

## Does motion change which distances matter?

**It changes how much each region contributes.** On the 36-orbital reference
at 100 K, the inner contribution grows in magnitude from 0.000810 to
0.002672 cm³/mol when the molecules translate and rotate quantum mechanically.
The tail still contributes more. At 400 K the inner contribution is larger.
The signs of the mean tail-minus-inner differences agree with the classical
calculation in all 24 comparisons.

At **300 K the reference surface decides the ranking**. With r⁶ scaling,
changing to the larger composite moves the tail from −0.004427 to −0.004440
cm³/mol. The inner contribution moves much further, from −0.003971 to
−0.005394. This reverses the order. Straight lines give the same split
between references. The same rigid correction D enters both calculations.
The different interactions change the statistical weight of close approaches.

The table gives estimates in cm³/mol at 64 slices using r⁶ scaling.
The three regional contributions, total and its paired sampling SE use the
36-orbital reference. The last two columns compare tail minus inner on each
reference. A negative difference favors the tail.

| K | Inner | Window | Tail | Total | SE | Difference | Composite difference |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 | −0.002672 | −0.072445 | −0.013735 | −0.088852 | 0.000184 | −0.011063 | −0.009036 |
| 150 | −0.003036 | −0.051740 | −0.009002 | −0.063778 | 0.000043 | −0.005966 | −0.004147 |
| 200 | −0.003385 | −0.040809 | −0.006695 | −0.050889 | 0.000027 | −0.003310 | −0.001631 |
| 250 | −0.003727 | −0.033839 | −0.005330 | −0.042896 | 0.000015 | −0.001603 | −0.000064 ? |
| 300 | −0.003971 | −0.029049 | −0.004427 | −0.037448 | 0.000013 | −0.000456 | +0.000954 |
| 400 | −0.004211 | −0.022667 | −0.003307 | −0.030185 | 0.000006 | +0.000904 | +0.002058 |

The question mark matters. At 250 K the composite difference is −0.0000645
with SE 0.0000239. It falls within three sampling SE of zero. The six
temperatures do not locate a crossover.

### How can a single path contribute at several distances?

The [protocol](diagnostics/H2.window-lock.json) was fixed in #2127–2128
after the classical results, all 72 paired energy differences and the
original quantum paths were exposed. It tests the response to adding D on
**each slice** in [2.40, 6.70) Å. The reference U keeps its full 19 Å
cutoff and repulsive core. Outside the interval the perturbation is zero by
design. We have no evidence that the physical correction vanishes there.
The underlying fields are `ci` and `post`. The latter adds the 36-orbital
full CI correction to the larger composite once, keeping the fitting
correction fixed. Both use the same effective inertia, normal hydrogen
spin mixture and original nine angular cells.

Let a = U/T, x = D/T and let angle brackets average over **all** slices in
the path. Let Iⱼ indicate one of the four distance bands. Changing all
energies at once along U + λD and integrating the derivative for each
band from λ = 0 to 1 gives

```text
M  = ⟨x⟩
f(M) = (1 − exp(−M)) / M,   f(0) = 1
Pⱼ = exp(−⟨a⟩) ⟨Iⱼ x⟩ f(M)
Sⱼ = ⟨Iⱼ exp(−a) (1 − exp(−x))⟩
ΔB₂ⱼ = classical change in band j + weighted sum of (Pⱼ − Sⱼ).
```

The sum of Pⱼ recovers the direct path change, including when positive
and negative energies cancel. Switching each band alone would miss the
interaction between their exponentials. A path hitting the hard core has
zero Pⱼ while its other slices can still contribute to Sⱼ. The
[calculation](window_paths.py) retains the signed rotor weights in the
paired subtraction. Each classical band is the [earlier integral](diagnostics/H2.exterior-gas.json).
The control reduces sampling noise.

Each of eight groups reuses 8,192 paths with nested 16, 32 and 64 slices.
The [blocks](diagnostics/H2.window-blocks.json) reproduce all 288 original
unshifted values exactly on the recorded host. The largest discrepancy
between the partition and the direct difference of the two original gap
calculations in any batch was below 7.30 × 10⁻¹⁴ cm³/mol.

The [score](diagnostics/H2.window-score.json) uses strict three-SE
margins. Each tested quantity also requires the absolute mean 64-minus-32
step plus three paired SE to stay at or below 0.001 cm³/mol. All 24 totals
were negative. At 100 K the two scaled quantum totals were less negative
than their classical controls by **0.003877 ± 0.000184** and
**0.007061 ± 0.000264** cm³/mol, both above the required 0.001.
All 16 endpoint signs and eight endpoint orderings passed. These are 50
related numerical checks on shared paths. The 6.70 Å miss and both
experimental forecast failures stand.

### What if each energy moves independently?

The spin weights can be negative. Moving all inputs in the same direction
need not cover their joint effect. In #2130 we let the 33 earlier D values
move independently by up to 1 mK and the other 39 by up to 20 µK. Each
value moves consistently wherever it appears. The [sensitivity calculation](window_noise.py)
keeps the same sampled paths and classical quadrature.

For tail minus inner, let c be +1 in the tail, −1 in the inner region and
zero elsewhere. The path term contains B f(M) with B = ⟨c x⟩.
If e bounds the absolute change on each slice, let u = ⟨e⟩ and v = ⟨|c|e⟩.
The first-order remainder in B f(M) is at most
exp(max(0, −M + u)) (|B| u²/6 + vu/2). Integrating λ and λ² against
exp(−λM) gives the factors 1/2 and 1/3 in the derivative bounds.
For each single-slice exponential the remainder is at most
exp(−x + e) e²/2 before weighting. Use absolute weights for remainders
and collect signed coefficients for each shared node before taking absolute values.

For the eight block values z, SE is the length of z after subtracting its
mean, divided by √56. Apply the triangle inequality to the centered
coefficient of each node, and use the length of the block remainder vector
for the nonlinear part. Subtract the possible losses in the signed mean
and three SE, plus 10⁻¹² cm³/mol for numerical comparisons.
The [results](diagnostics/H2.window-noise.json) keep positive clearance
in 23 of 24 controlled comparisons. Only the 250 K result marked above
was unresolved at the center. This is a floating-point sensitivity test on
fixed paths. It omits errors from interpolation, orientation coverage,
basis extrapolation, omitted distances and the nuclear model.

### Why does the starting position give a different answer?

The raw calculation can assign the entire change to the starting distance
or assign each part locally. The [origin comparison](window_anchor.py)
also treats all 64 positions in turn as the start. These are correlated
views of each path. In the cyclic average, ⟨c x⟩ becomes ⟨c⟩⟨x⟩.
Their difference is minus the within-path covariance of c and x.
Thus even averaging over starting points can misassign the energy.

| Reference and interpolation | K | Local | Start only | All starts |
|---|---:|---:|---:|---:|
| Composite, r⁶ | 300 | +0.000905 | −0.000204 | −0.000169 |
| Composite, linear | 300 | +0.000159 | −0.001000 | −0.000964 |
| 36 orbitals, linear | 400 | +0.000379 | −0.000383 | −0.000368 |

The three rows show all reversals of the mean tail-minus-inner order in
cm³/mol. They use raw paths without the classical noise reduction. At
400 K the shift of −0.000747 comes mainly from reassignments between
the inner region and the window (−0.000441) and from path positions
below 2.40 Å (−0.000284). Both raw directions at 400 K survive the
independent input test for the local and single-start methods.

At 300 K [direct substitution](diagnostics/H2.window-anchor.json) of
two allowed input combinations takes the scaled start-only and linear
local estimates within three sampling SE of zero. Their means keep their
signs. The estimates using the classical control keep their original
rankings at 300 K. None of these tests supplies the missing whole-range
92-orbital response or an experimental validation.

### Is the split at 300 K an artifact of angular cells?

The split survives when both energies vary smoothly with orientation.
At each distance, replace a cell value by a function through the same nine
calculated poses. Do this separately for the base interaction U and the
increment D. Keep the same radial rules, 48 groups of paths, effective
bond length and spin mixture. The [angular comparison](diagnostics/H2.window-orient.json)
is conditional on the central energies. The independent input variations
above apply to the cell model alone.

| Reference and radial rule at 300 K | Both in cells | Smooth D | Smooth U | Smooth both ± SE |
|---|---:|---:|---:|---:|
| 36 orbitals, r⁶ | −0.000456 | −0.000453 | −0.000443 | −0.000438 ± 0.000019 |
| 36 orbitals, linear | −0.001255 | −0.001251 | −0.001242 | −0.001236 ± 0.000020 |
| Composite, r⁶ | +0.000954 | +0.000960 | +0.000977 | +0.000986 ± 0.000024 |
| Composite, linear | +0.000210 | +0.000216 | +0.000234 | +0.000244 ± 0.000025 |

All entries are tail minus inner in cm³/mol. For the scaled composite,
smoothing D alone moves the difference by +5.50 nL/mol, smoothing U by
+22.98 and smoothing both by +32.43. The extra +3.95 comes from changing
the statistical weight and the correction together. One nL is 10⁻⁶ cm³.
The composite r⁶ comparison at 250 K stays unresolved in every variant.

The [interpolant](window_mesh.py) uses three tilt pairs at each of three
twist angles. Let a and b be the signed projections of the two molecular
axes on the line between centers, and φ their relative twist. Fit a symmetric
bilinear function of a² and b² to each of three components. The constant
component uses that function directly. Multiply the first cosine harmonic
by ab√[(1−a²)(1−b²)] and the second by (1−a²)(1−b²). The resulting expansion
respects exchange, reversal of either molecule and the limit at the poles.
It preserves both the original nine values and their weighted angular mean.
The five-term projection used for comparison preserves the mean but moves
some D values by up to 0.01124 K. It was excluded from the primary counts.

**The initial numerical test failed.** The integration in #2136 split each
tilt cosine and twist at the cell boundaries. Increasing the Gauss order
from 8 to 12 changed a band by up to 3.97 × 10⁻⁸ cm³/mol against a limit of
10⁻⁸. Of 24 cases per representation, ten failed when smoothing D alone
and nine when smoothing U alone. The remaining three representations had
no misses. A discontinuous factor can weight the twist regions differently.
Then the first harmonic leaves a square root at the end of the tilt interval.
An independent check multiplies that harmonic by +1, 0 and −1 in the
three twist regions. The exact mean is √3/(9π).

In #2137 we integrated over polar angles with the sine weight. The order
8 to 12 difference fell below 3.5 × 10⁻¹⁵ cm³/mol. A full product rule in
latitude at order 16 agreed to 1.3 × 10⁻¹⁶. The original failure remains
recorded separately. For the [paired replay](window_orient.py) each
representation uses its own classical trace plus the path correction.
As a check, add the difference between raw path estimates to the original
cell estimate. The two approaches agreed within three paired sampling
errors for both the total and the ordering in every case.

All 72 totals were negative. All 36 ordering tests at 100, 300 and 400 K
met the declared sign and slice criteria. With both fields smooth the
largest absolute ordering change plus three paired SE among 24 cases was
0.00006317 cm³/mol, below 0.00025. These are related numerical tests.
Many angular functions can agree on the nine poses. Independently calculated
directions between them would test this interpolation.

### Why does the larger model favor the inner flank at 300 K?

The main difference comes from **how the reference weights short separations**.
We held the extra correction D fixed. On the scaled rule, changing the reference
moved its inner contribution by −1,422.81 nL/mol and its tail contribution by
only −12.96 nL/mol. Tail minus inner went from −455.83 to +954.02 nL/mol.
One nL is 10⁻⁶ cm³. All results here use the nine original angular cells.

In [the paired comparison](diagnostics/H2.window-drivers.json) we replaced
five parts of the reference independently. The 36-orbital full CI minus
conventional CCSD(T) remainder stayed in every reference. The three electronic
changes replace the conventional double-zeta quantities. The last two terms add
bond motion. Each entry below gives the shift in tail minus inner at 300 K
in nL/mol, with one paired sampling SE.

| Change to the reference | Scale by r⁶ | Straight lines |
| --- | ---: | ---: |
| Restricted Hartree–Fock (RHF) to 6Z | +150.91 ± 0.56 | +156.86 ± 0.58 |
| MP2 correlation to 6Z | +1,390.65 ± 4.59 | +1,445.69 ± 4.80 |
| CCSD(T) minus MP2 to fitted QZ | +91.28 ± 0.30 | +94.84 ± 0.32 |
| Ground state bond average | −198.95 ± 0.52 | −207.24 ± 0.55 |
| Centrifugal shift | −24.04 ± 0.06 | −25.04 ± 0.07 |
| All five together | +1,409.85 ± 4.86 | +1,465.11 ± 5.07 |

The [replay](window_drivers.py) constructs all 32 sets of knot values and
recomputes the cubic slopes after each substitution. It reuses the same 48
streams and recomputes the classical control for each surface. For each paired
block the [attribution](window_share.py) averages the change made by a term
over all 120 orders of substitution. This is the Shapley value for this
particular grouping. A term can be preceded by any subset of the other four.
Each specific subset of size k receives weight k! (4−k)! / 120.
The five contributions sum to the total shift before rounding. Their sampling
errors are correlated. Turning on the electronic terms after the bond terms
reduced their combined effect by 84.29 ± 0.16 nL/mol on the scaled rule.

The endpoint rankings were known when we registered the tests in #2139.
All 50 numerical comparisons passed. With all three electronic changes
off or all on, the corresponding tail or inner ordering at 300 K held for
all four choices of bond terms and both interpolation rules (16 cases).
The MP2 correlation contribution was positive and exceeded each of the
other four at 300 K (10 cases). Across six temperatures and two rules the
electronic contribution exceeded 75% of the net shift (12 cases) and the
absolute centrifugal contribution stayed below 10% (12 cases). Both
sides of the last inequality had to pass. Each comparison required a
strict three-SE margin and a final slice step plus three SE no larger
than 0.001 cm³/mol. The largest such step was 0.00000794 cm³/mol.

**Can the MP2 change by itself decide the ranking?** Its effect had the
same positive sign in all 192 combinations of temperature, rule and other
terms, but where it starts matters. In an exploratory check, keep the
smaller RHF and CCSD(T) minus MP2 terms and use both bond changes and
the 6Z MP2 correlation. At 300 K this gives +679.56 ± 22.23 nL/mol
with the scaled rule and −74.78 ± 23.23 with straight lines. The explorer
starts on this example. The mixed fields isolate model choices. They
cannot establish a unique physical cause or validate either interpolation.

### Which gap between calculated distances matters most?

**The 5.10–6.70 Å gap has the most leverage.** Start with the r⁶ rule
throughout and switch to a straight line in one interval. Switching
the last interval pushes tail minus inner further down than the size
of any other single change. This held for all six temperatures and both
references. The size of that shift still led us to a wrong prediction.

At 300 K we expected this one switch to put the tail ahead on the larger
composite. The mean stayed positive. The inner flank led by 100.66 nL/mol,
more than three sampling errors. An extra allowance of 39.82 nL/mol for
the input energies leaves the order unresolved. Using straight lines in
both tail intervals also leaves it unresolved, even at the central energies.

The [comparison](diagnostics/H2.window-blend.json) below gives tail minus
inner ± one paired sampling error on the composite, in nL/mol. Each row
uses r⁶ scaling in the other intervals. A negative difference favors the tail.

| Where D is linear in r | 250 K | 300 K |
|---|---:|---:|
| Nowhere | −64.46 ± 23.91 | +954.02 ± 23.08 |
| 2.40–2.70 Å | +143.96 ± 24.96 | +1,167.67 ± 24.12 |
| 4.55–5.10 Å | −189.85 ± 23.91 | +850.13 ± 23.08 |
| 5.10–6.70 Å | −1,090.30 ± 23.92 | +100.66 ± 23.08 |
| 4.55–6.70 Å | −1,215.69 ± 23.92 | −3.23 ± 23.08 |
| Everywhere in the tested range | −1,007.20 ± 24.96 | +210.47 ± 24.12 |

At 250 K the first and last gaps give **opposite rankings** even with
the input allowances. Of 128 ways to choose a rule for each gap, 80
favor the tail, 16 favor the inner flank and 32 remain unresolved. At
300 K the counts are 0, 96 and 32. With fixed inputs they are 0, 112 and
16 at 300 K. These are counts of choices, with no probability assigned.
In the other ten combinations of temperature and reference the ranking
survives every continuous blend of the two rules and the input allowances.
The inner flank leads at 400 K. The tail leads in the other eight cases.

The two uniform rules, previous failures and original paths were already
known when we recorded #2141. The [replay](window_blend.py) checks
the nine predicted uniform rankings and 72 comparisons of the last gap
against each other gap. Each comparison requires both the sum and the
difference of the two shifts to be negative. All 81 passed at the central
inputs. The failed 300 K sign prediction makes the result **81 of 82**.
We made no sign prediction at 250 K. Each decision requires a strict
three-SE margin and a 64 minus 32 slice change within 0.001 cm³/mol after
adding three SE. Neither of the original experimental misses changes.

#### How do the 128 choices constrain the curves in between?

In each interval take a fraction from zero to one of the change from
interpolating r⁶D in 1/r to interpolating D in r. Use that same fraction
for all poses and paths in the interval. The [path calculation](window_panels.py)
keeps the nine angular cells and the same 48 random streams. It evaluates
the 128 combinations of zeros and ones directly. Bit zero selects the
first interval and bit six selects the last. At a slice let c be −1 on
the inner flank, +1 in the tail and zero elsewhere. The path contribution
before weighting is B f(M), with B = ⟨c D/T⟩ and M = ⟨D/T⟩. Both are
affine in the seven fractions. The common switch f(M) still couples them.

For a change ΔMᵢ across interval choice i, B changes by cᵢ ΔMᵢ. From the
integral of exp(−λM) over 0 ≤ λ ≤ 1, the absolute second derivative
of B f(M) along that coordinate is at most

```text
exp(max(0, −min M)) (ΔMᵢ)² (|cᵢ| + max |B| / 3).
```

Linear interpolation in each coordinate costs at most one eighth of
its bound. Add those losses using absolute path weights. Apply the
same argument to the classical control and slice subtractions using
the second derivative of 1 − exp(−x). For the 72 shared node errors
we differentiate at the midpoint of all seven blends, retaining the
affine change in the node weights. Combine signed coefficients of each
node before charging absolute values. A second derivative allowance
covers the mixed change in interpolation and energy, including the
quadratic energy term. The same node error applies on both sides of a
knot and to every path and slice count.

The paired SE is a norm of the centered eight block values divided by
√56. Convexity bounds the interpolated SE by the weighted vertex SEs.
For absolute block remainders r, charge mean(r) + 3 ‖r‖₂ / √56 and add
10⁻¹² cm³/mol for rounding. Repeat on the paired step. The largest
interpolation allowance was below 10⁻⁷ cm³/mol. The largest final step
including both allowances was below 0.000077 cm³/mol. Direct checks of
the first and last switches, a fractional blend and a signed perturbation
agreed with independent coupling integration within 3.5 × 10⁻¹⁵ cm³/mol.
The order 32 and 64 classical results differed by at most 1.4 × 10⁻¹⁷.

These estimates concern the sampled paths and this family of curves.
They leave other angular models, unsampled distances, sampling bias and
physical accuracy open. A new electronic difference inside the last gap
would check the curve where the two choices matter most.

### Where could one new distance distinguish the curves?

**Try 5.74 Å to challenge a straight line.** If the question is which
of two scaled curves to use, energy precision matters more than this
choice of distance. All three curves go through the same nine pairs
of values at 5.10 and 6.70 Å. They differ only between the endpoints.

| Rule | Quantity interpolated | Coordinate | Pose 1 prediction at 5.74 Å (µK) | Half-width (µK) |
|---|---|---|---:|---:|
| L | D | r | −8,293.13 | 40.00 |
| S | r⁶D | 1/r | −5,592.44 | 48.86 |
| P | r⁶D | 1/r² | −5,551.51 | 50.24 |

For S and P divide by r⁶ after interpolating. P represents a sum of
terms proportional to r⁻⁶ and r⁻⁸. We use it as a shape comparison.
The [design](diagnostics/H2.tail-design.json) gives the other eight
predictions, all three conditional ranges and the full search.
**No new energy calculation ran.**

The [selection rule](tail_design.py) was recorded in #2145 after the
earlier results were known. Write a prediction as u D(5.10) + v D(6.70).
Both coefficients are positive. If the reported inputs and one new result
can each move by ε = 20 µK, a reported value up to (u + v + 1) ε away
from that prediction is compatible with the curve. These allowances
describe numerical perturbations only. A shape error can be larger.

For each pair of rules subtract both half-widths from the absolute gap
between their predictions. This compares two possible explanations of the
same reports. Each explanation can have its own true endpoint values.
Touching intervals count as unresolved. For angular means, use the same
weights for both curves. Compute the signed difference at all 15 extreme
weightings with the original five moments. If they span zero, an intermediate
weighting can cancel the difference. For a full column, a single pose with
disjoint intervals suffices to separate the two explanations.

We maximized the smaller of the two worst angular margins L versus S and
L versus P at 159 distances, every 0.01 Å strictly inside the gap. Require
more than 10⁻¹² K of separation and take the earlier distance for ties within
that tolerance. At 5.74 Å the margins are +1,748.33 and +1,777.37 µK.
At 5.75 Å the smaller margin falls by just 0.14 µK. Each of poses 1–7
alone separates L from both scaled curves at 5.74 Å.

**The scaled curves are harder to separate.** At 5.74 Å their angular
margin is −68.69 µK. Even an exact new angular mean cannot guarantee
separation anywhere on this grid while the endpoints retain their 20 µK
allowances. With equal allowances at all three distances, the best grid
point for this pair is 5.52 Å. The intervals first touch at 6.76 µK for
the least favorable angular weighting and 9.17 µK for the most informative
pose. At 5.74 Å, tightening all three allowances to 5 µK would let any
one of poses 1–6 separate all three curves.

**Allow all three to fail.** We hid each of the six interior columns of
the existing eight-distance grid and used only its two neighbors. These
data were already exposed. We allowed the original 1 mK or 20 µK for
each input and the hidden value, according to its source. Each entry is
the number of incompatible poses out of nine.

| Hidden distance (Å) | L | S | P |
|---:|---:|---:|---:|
| 2.70 | 9 | 9 | 9 |
| 2.95 | 9 | 9 | 9 |
| 3.32 | 9 | 7 | 5 |
| 3.96 | 9 | 6 | 5 |
| 4.55 | 7 | 4 | 4 |
| 5.10 | 8 | 8 | 9 |

All nine predictions about resolution and historical failures held.
Every curve failed the all-pose comparison at all six hidden distances.
For a future test, compare every reported pose to all three intervals,
retain every compatible curve and report an empty set if all fail.
Do not choose a winner by its relative error after a failure. The
6.70 Å miss and the earlier proposal at 3.64 and 7.70 Å remain unchanged.

A separate full column would need both bases at nine poses plus tighter
checks at poses 2, 5 and 8 with rotation and fragment exchange. Those 24 jobs
would require 72 fragments. Using the slowest observed pair in each profile,
recorded overhead and 120 s for startup and dispatch gives 651.58 s. The
observed peak was 10,846.52 MiB. These estimates grant no authority to
extend the earlier run. Any future calculation needs its own budget and
the original controls. Withhold scores on missing rows or failed controls.

### Can more distances resolve the two scaled curves?

**At the current 20 µK numerical allowance, even every distance
between 5.10 and 6.70 Å could leave S and P indistinguishable.** This
holds for all nine poses at once. There are two possible pairs of
true endpoint values for each pose, one pair per curve, consistent with
the same endpoint reports. Hold those pairs fixed. At every distance
a report halfway between the curves is consistent with both.

We tested whether tighter **new** values could help, keeping the endpoint
allowance at 20 µK. The table shows the error per new value where the
two explanations first become compatible. Smaller errors separate them,
subject to the 10⁻¹² K guard on the gap. Zero means even an exact new
value can leave the question open.

| New distances (Å) | Least favorable mean (µK) | Pose 4 (µK) |
|---|---:|---:|
| 5.52 alone | 0 | 0 |
| 5.11, 5.52, 6.69 | 6.28532 | 8.68512 |
| 5.20, 5.52, 6.60 | 4.78008 | 6.60516 |
| Every interior distance | 6.45326 | 8.91719 |

**One of nine predictions in #2148 failed.** With a 5 µK allowance on
new results, the first triplet separates every mean. For the second
triplet, at least one admissible mean can give the same observations
for both curves. We expected both triplets to work. Moving the outer
points inward lets more endpoint uncertainty survive. Pose 4 still
distinguishes both triplets. At pose 8 a common constant value of r⁶D
is possible, so even measuring the entire interior exactly could fail.

These are [tests of resolution](diagnostics/H2.tail-resolution.json)
on exposed numerical inputs. We used each original pose and mixtures
of the fifteen [angular rules](diagnostics/H2.exterior-angles.json)
that preserve the five moments to numerical precision. The same weights
apply to both curves and every distance. A full column can distinguish
the curves when any one pose does. A guarantee for the mean must hold
even with the least favorable weights. The calculation makes no
probability assumption. It leaves unsampled angles, shape error and
the experimental phase failures open.

#### Why the continuous limit is attainable

Let a = 5.10, b = 6.70 and K = a⁶ D(a) − b⁶ D(b). For a mean, average K
with the fixed weights. The signed contrasts at all fifteen extremes
are negative, so the smallest absolute mean occurs at a vertex. It is
the tenth in the archive. Pose 4 has the largest absolute contrast.
The [calculation](tail_resolution.py) takes each stored decimal value
as a rational number and normalizes each weight vector to unit mass.

Set C = a⁶ + b⁶, c = ab/(b² − a²), n = (r − a)(b − r), k = cn/r⁸.
Write α for the coefficient of D(a) in P and β for the coefficient
of D(b) in S. Direct subtraction gives S − P = Kk. If each model can
shift its hidden endpoints by at most e, the residual becomes

```text
R = (K + a⁶ sₐ − b⁶ pᵦ) k + α(sₐ − pₐ) + β(sᵦ − pᵦ).
```

Consider K ≥ 0, reversing all signs otherwise. To allow a common
report with error h we need |R| ≤ 2h. Approaching either endpoint
forces the two shifts there to differ by at most 2h. Hence

```text
x = max k / [2(1 + α + β)]
h ≥ max(0, K − Ce) x.
```

When e = h this gives h ≥ Kx/(1 + Cx). The [bound](tail_bounds.py)
uses F = r⁸(1 + α + β), a positive increasing convex polynomial.
The derivative of n/F has the sign of n′F − nF′, whose derivative is
−2F − nF″ < 0. The unique maximum lies at 5.5174711824 Å to the
digits shown. At 5.52 Å the relative loss in the equal-error
threshold is at most 0.001605%. The thresholds at the maximum are
6.76029 µK for the hardest mean and 9.16837 µK for pose 4.

For either case in the calculation take t = min(e, K/C) and
h = (K − Ct)x. Here h ≤ t. Choose the shifts for S as (−t, t − 2h)
and for P as (−t + 2h, t). Then R = (K − Ct)k − 2h(α + β), so R ≤ 2h.
For the opposite sign, r⁸(1 − α − β) is zero at both ends and its
second derivative is at most 56b⁶. Subtract the parabola −28b⁶n
to obtain a concave function with zero endpoints. Thus
r⁸(α + β − 1) ≤ 28b⁶n. The rational check 56b⁶x ≤ c now gives
R ≥ −2h. The archive brackets x and each contact. The upper endpoints
give feasible shifts with the same inequalities.

#### How to check each triplet

Let z contain the three unshifted differences and M the three rows
of four signed endpoint coefficients. For any vector λ with
sum of absolute values one, a shared explanation requires

```text
2h ≥ λ·z − e ‖λᵀ M‖₁.
```

For each triplet the archive gives a λ that cancels the P coefficient
at a and the S coefficient at b. The four endpoint shifts in the
same record give |z + M shifts| = 2h at all three distances, matching
the lower bound exactly. No extra electronic job ran. The strongest
practical distinction is between testing the straight line at 5.74 Å
and trying to resolve a much smaller difference between two scaled
shapes. All three can still be wrong.

### How many new distances are necessary?

**Two if you keep the pose information. Three to guarantee a result
for every angular mean.** Both statements concern the same three fixed
shapes L, S and P. They assume numerical errors of at most 20 µK for
the old endpoint reports and **5 µK** for each new report. The latter
is a target for a future calculation. Its feasibility is untested.

| What the test keeps | New distances (Å) | Where S and P first touch (µK) | Smallest gap from L at the indicated point (µK) |
|---|---|---:|---:|
| Pose 4 | 5.74 and 6.69 | 6.67955 | 1,584.11 at 5.74 Å |
| Every allowed mean | 5.11, 5.52 and 6.69 | 6.28532 | 1,608.01 at 5.52 Å |

The last column subtracts both numerical half-widths. Pose 4 has
tilts of about 70.1° and 30.6° to the line of centers and a 30° twist.
Poses 1, 2 and 5 also suffice individually for the specified pair.
Testing an orientation this way does not estimate the angular mean.
The count measures distinct separations. The number of solver jobs
depends on the poses, basis sets, controls and precision required.

The [minimum-distance study](diagnostics/H2.tail-minimum.json) used
all previously exposed results. The pair in the table was specified
in #2151 before the pair search. All six predictions about this design
held, including the expected failure to resolve every mean with two
points. The separate inset triplet prediction in #2148 remains a miss.

#### What a grid search would tell us

We checked all 12,561 unordered pairs of the 159 strictly interior
distances spaced 0.01 Å apart. This search compared S and P alone.
At 5 µK, 1,316 pairs separate them at pose 4. The best grid pair
for this pose is 5.62 and 6.69 Å, with first contact at 6.92184 µK.
For the hardest angular mean even the best pair, 5.69 and 6.69 Å,
reaches contact at just 4.24153 µK. The two maxima are unique on the
grid. Neither grid optimum was substituted for the proposed pair.

#### Why moving off the grid cannot reduce either count

At one distance the two predictions can agree exactly whenever

```text
|K| k ≤ e (S_left + S_right + P_left + P_right).
```

Use the positive coefficients of each interpolant here. After multiplying
by r⁸ the slack is a quadratic. Even for the largest |K| its minimum,
near 5.39612 Å, is positive. Thus at any one distance all nine poses can
agree with both shapes, even for exact new reports.

For a pair r < s, let z and M be the two-row versions of the signal and
endpoint matrix above. The allowed shifts form a polygon in the plane
of the two reports. It is the sum of four line segments along the columns
of M, plus the square of half-width 2h for new reports. The two shapes
can agree with the same reports if and only if z lies in that polygon.
Every edge follows one of those six directions. Checking the projection
inequality for a normal to each direction therefore suffices. The two
axes are covered by the single-distance result. The [pair calculation](tail_pairs.py)
also recovers feasible endpoint shifts at contact for the preset pair and
both grid optima.

To rule out a guarantee over angular means, find one allowed
weighting that defeats every pair. Use vertex ten. For each endpoint
coefficient f take the normal λ = (f(s), −f(r)). We need

```text
|λ·z| ≤ e ‖λᵀ M‖₁ + 2h ‖λ‖₁ .
```

The [continuous check](tail_cover.py) multiplies by r⁸s⁸. Each projected
difference now has degree at most four. The last term has degree at most
ten. Split the closed triangle a ≤ r ≤ s ≤ b at its edge midpoints.
In each of the four triangles, use three nonnegative barycentric
coordinates that sum to one. Multiply lower-degree terms by powers
of this sum to make them all homogeneous of degree ten.

For each component of λᵀ M take its sign at the centroid. The signed
sum bounds the absolute penalty from below everywhere, including
where a sign changes. Bound the signal from above by taking absolute
values of its coefficients. Each of the 66 monomial coefficients
then gives a lower bound on the h needed for this sufficient test.
For zero coefficients of the norm, check the inequality directly.
The largest sufficient h across all four directions and all four
triangles is **below 4.483 µK**. This is an upper bound on the actual
contact. The exact continuous optimum remains unknown. It covers arbitrarily close pairs and
points arbitrarily near either endpoint. No fixed pair can guarantee
separation of every mean at 5 µK.

The table supplies matching examples at two and three distances.
The bounds apply to fixed choices of distances with the same angular
weights throughout. Neither the proof nor the examples establish
which shape describes the molecule. The energy at 6.70 Å still
missed its forecast. All three shapes remain open to rejection.

## Can exchange of whole molecules explain the discrepancy?

**No for these hydrogen models.** The [exchange calculation](diagnostics/H2.exchange.json)
covers 36 angular-cell potentials over 100–400 K. Using just a common
well floor of −50 K and the impenetrable core gives an upper estimate
of 2.59 × 10⁻⁶ cm³/mol. Using radial intervals reduces it to
1.71 × 10⁻¹¹ cm³/mol. With a hypothetical finite core the estimate
is below 0.000606 cm³/mol over the interval and 6.30 × 10⁻⁸ cm³/mol
at 100 K. All three passed the proposed limits of 10⁻⁵, 10⁻⁸ and 0.001.
These estimates concern each fixed surface, including each of the six
rotational distributions. They do not cover other angular or core
models, dense fluids or measured hydrogen.

There are two exchanges to distinguish. The rotor parity accounts for
exchanging nuclei within one molecule. Two molecules can also trade
places. We left the second contribution out of the gas calculations.
We can bound its magnitude in the angular cell models without sampling
rare permutation paths.

### Why only one radial integral is needed

In the relative coordinate a swap takes **r** to −**r**. Divide the free
translation kernel by its diagonal value to get exp(−2r²/σ²), where
σ² = ℏ²/(μ kᵦ T) and μ is [half the molecular mass](nuclear.py). Integrating this
weight with the virial factor of one half gives the magnitude of the
spinless ideal exchange term, Nₐ λ³ / 2⁵ᐟ², where λ is the single-molecule
thermal wavelength. At 100 K this would be 0.19811 cm³/mol for the
proton-mass calculation. A repulsive core strongly suppresses the swap.

For a path with P slices let K be the positive free two-rotor propagator
over one slice, S the unitary swap, and Dᵢ the diagonal Boltzmann factor
at the i-th position. In a fixed parity sector, the trace inequality
for products of operators gives

```text
|Tr(S K D₁ … K Dₚ)| ≤ ‖S‖∞ ‖K‖ₚᴾ ∏ᵢ ‖Dᵢ‖∞
                    ≤ Tr(Kᴾ) exp[−Σᵢ L(rᵢ)/(P T)].
```

Here L is a lower bound in kelvin on the interaction over all angles.
The norm of order P is the Schatten norm. Its P-th power cancels the
free rotor partition function. This step allows signed parity projection.
Summing over identical species cannot increase the bound since the
squared mixture fractions sum to at most one. By convexity the exponential
is bounded above by the arithmetic mean of exp(−L(rᵢ)/T) over the path.
Every term integrates to the same answer. Move the start of the free
path to that slice and reverse the sign of the wrapped portion. The
free kernel is unchanged by simultaneous reflection, and the endpoints
are again opposites. Thus, in Å and cm³/mol, for every slice count,

```text
|B₂(exchange)| ≤ 2π (Nₐ / 10²⁴) ∫₀^∞ r² exp[−2Tr²/(σ²T) − L(r)/T] dr.
```

The [calculator](exchange.py) rounds σ²T upward to 49 K Å² for both
hydrogen masses. A shape-preserving radial cubic stays between its
endpoint values in each cell. Round the smallest of all endpoint
energies down to the nearest whole kelvin on each interval and use
zero beyond the cutoff. For a shell starting at a > 0 we can extend the
integral with that constant energy floor to infinity. Integration by parts
then bounds the Gaussian contribution by
(a + 1/(2ca)) exp(−ca²)/(2c) with c = 2T/49.
Maximize the prefactor at the cold end. Minimize ca² + L/T over the
whole temperature interval, including the stationary point when present.
Summing over these enlarged shells is conservative.

For a separate sensitivity check replace the impenetrable core below
1.8 Å with an assumed energy floor of 1,500 K. Add the free ideal
magnitude times exp(−1500/T), allowing that term at every radius.
Its maximum on 100–400 K is at 400 K. This alternative assumes the core
floor. A value at the first knot alone cannot prove it inside the core.
The [tests](test_exchange.py) check the normalization, an analytic hard
sphere, a step well at one and two slices, explicit traces with a swap,
and direct quadrature of the cell envelopes.

## Can 21 poses predict the nitrogen correction?

**All six reserved electronic poses passed the declared test. Both basis checks failed.**
The [sparse correction](increment.py) changes the predicted normal boiling point of N₂ from
109.05 to 77.75 K. The latter is 0.50% above the previously viewed
[WebBook comparison](https://webbook.nist.gov/cgi/cbook.cgi?ID=C7727379&Mask=4#Thermo-Phase).
It gives Tc = 116.49 K (−7.69%), Pc = 3.126 MPa (−8.00%) and heat of vaporization
7.76 kJ/mol (+38.6%). The three phase errors fall within the original tolerances retrospectively.
The original nitrogen score stays 0/3. The direct sampling above used the original short-cutoff
model, so the sampled energy difference cannot be applied as a correction to this result.

The original three nitrogen coupled-cluster samples cost about 389 seconds on one worker.
Doing all 504 would take roughly 65,000 CPU-seconds at that rate. [nitrogen.py](nitrogen.py)
instead computed [24 additional poses](diagnostics/N2.sparse.json) with both ghost fragments.
The run took 744 s on six single-thread workers. The largest individual worker peak was 650 MiB
rounded up. At the 18 new training poses the MP2 calculation matched the frozen DZ surface within
0.000002 K. Together with the original three points they determine eight coefficients.
All six reserved orientations and distances used the other angular grid. The poses, criteria
and functional form are recorded in fc-bd-001-jsik2 #1886 and #1887.

For axis projections a and b onto the line between the centers, axis dot product c, center
distance R and four interatomic distances d, use distances in Å and x = 4/R. Fit only the
counterpoise-corrected electronic energy difference CCSD(T) − MP2 at DZ, in kelvin.

1. The [quadrupole term](https://ntrs.nasa.gov/api/citations/19720017989/downloads/19720017989.pdf#page=5)
   is `x⁵ [1 − 5(a²+b²) + 35a²b² + 2c² − 20abc]`.
2. Three dispersion terms multiply x⁶ by 1, a²+b² and (3ab−c)². Add the site average of (4/d)⁸.
3. The short-range terms are the site means of exp[−λ(d−3.5)] for λ of 3 and 4.5, and
   the first such mean times a²+b². Divide each least-squares row and its target by the
   sum of x⁶ and the first exponential mean. These scales and functional choices are assumptions.

This form respects molecule exchange and reversal of either axis. The [checks](test_increment.py)
verify those symmetries, explicit Cartesian site distances, angular moments, far-field powers,
rank and independence from all six reserved outcomes. The correction is evaluated at the
TZ geometry and added to the original MP2 TZ grid before interpolation. Transferring the DZ
difference to TZ is itself an approximation. The fluid integral still stops at the stated cutoff.

| Reserved distance (Å) | Direct correction (K) | Predicted − direct (K) | Allowed magnitude (K) |
|---:|---:|---:|---:|
| 3.32 | 119.872 | +7.776 | 11.987 |
| 3.64 | 96.456 | −2.235 | 9.646 |
| 3.96 | 45.198 | −2.980 | 4.520 |
| 4.55 | 30.873 | −1.508 | 3.087 |
| 5.50 | 7.317 | +0.034 | 0.732 |
| 7.70 | 1.302 | −0.018 | 0.200 |

The [integrated results](diagnostics/increment.json) use the same six temperatures and
[previous nitrogen reference](https://srd.nist.gov/JPCRD/jpcrd249.pdf#page=6).
All entries below are signed B₂ errors in cm³/mol apart from the last column.

| N₂ with correction | 100 K | 150 K | 200 K | 250 K | 300 K | 400 K | MAE |
|---|---:|---:|---:|---:|---:|---:|---:|
| TZ, 24 angles | +30.03 | +16.70 | +11.53 | +9.29 | +7.64 | +6.33 | 13.59 |
| TZ, 9 angles | +29.94 | +16.65 | +11.49 | +9.26 | +7.62 | +6.31 | 13.55 |
| DZ at TZ bond | +67.07 | +37.15 | +25.86 | +20.49 | +16.93 | +13.41 | 30.15 |
| DZ at DZ bond | +55.81 | +30.76 | +21.42 | +17.09 | +14.18 | +11.43 | 25.12 |
| End at 19 Å | +28.08 | +15.41 | +10.56 | +8.51 | +6.99 | +5.84 | 12.57 |
| End at 9 Å | +37.49 | +21.67 | +15.25 | +12.27 | +10.12 | +8.19 | 17.50 |
| With translation | +30.95 | +17.07 | +11.74 | +9.44 | +7.75 | +6.40 | 13.89 |

At each temperature the allowed change from the corrected TZ result was the larger of
1 cm³/mol and 5% of its magnitude. Switching angular grid, doubling radial quadrature,
extending to 19 Å, adding the translation control and all 21 individual point omissions passed.
The 9 Å truncation was descriptive only. Changing the basis at fixed bond moved B₂ by as much
as 37.04 cm³/mol and reversed its sign at 250 K. This uncertainty precludes a convergence claim.
There is also a sign change against the original MP2 **error** at all six temperatures.

In a separate retrospective stress test, fitting the same eight terms to 18 H₂ poses left
486 other poses with 12.18 K mean absolute error and 446.67 K maximum error. At 100 K on
the 2.4–14 Å domain, B₂ changed from +0.451 to −0.424 cm³/mol. This meets the magnitude
tolerance but reverses the sign. The diagram uses the fully evaluated H₂ grid.

## What did six reserved poses miss?

**128 of 483 other molecular arrangements failed the same error test.** In this separate study
we predicted the MP2 change from aug-cc-pVTZ to aug-cc-pVQZ at the original TZ bond length.
[basis.py](basis.py) computed [27 poses](diagnostics/N2.qz.json) including six withheld angles.
As in the previous study, the fixed eight-term expansion fitted 21 poses and passed all six
withheld increments within the larger of 0.2 K or 10% of the direct increment.
The cost allowed a stronger test. [basis_grid.py](basis_grid.py) independently computed
[all 504 geometries](diagnostics/N2.grid.json). The original selection and limits stand
as recorded in fc-bd-001-jsik2 #1892 and #1894. The two calculations agreed within
0.000002 K on both electronic channels at every repeated pose.

Of the 128 misses, 108 were at or below 3.64 Å. The largest absolute error was 6,307 K at
2.4 Å, deep in the repulsive region. A large local error can have little influence when both
Boltzmann factors are tiny. Errors can also cancel. At 100 K with MP2 the absolute difference
integrated over orientations and distances was 1.069 cm³/mol, yet the signed change in B₂ was
only +0.0035 cm³/mol. Across all six temperatures the largest absolute signed change from
the sparse approximation was 0.033 cm³/mol for MP2 and 0.030 for the composite. Both passed
all 21 omission tests. [The analysis](diagnostics/basis.json) includes every residual and
each radial interval's contribution. Agreement after integration provides weak evidence for
individual molecular forces.

| Direct basis change | Tc (K) | Pc (MPa) | Tb (K) | Heat at Tb (kJ/mol) | B₂ MAE (cm³/mol) |
|---|---:|---:|---:|---:|---:|
| MP2 TZ | 171.06 | 5.055 | 109.05 | 11.75 | 33.20 |
| MP2 QZ | 180.62 | 5.453 | 114.49 | 12.53 | 41.26 |
| TZ + prior DZ correlation correction | 116.49 | 3.126 | 77.75 | 7.76 | 13.59 |
| QZ + same DZ correction | 123.38 | 3.383 | 81.83 | 8.31 | 8.19 |

Against the same previously viewed references the corrected QZ errors are −2.24% for Tc,
−0.42% for Pc, +5.76% for Tb and +48.39% for heat. Signed B₂ errors at 100, 150, 200, 250,
300 and 400 K are +17.78, +10.09, +6.91, +5.68, +4.63 and +4.02 cm³/mol.
Uncorrected QZ errors are −103.64, −50.91, −33.75, −25.00, −20.15 and −14.11 cm³/mol.
The direct basis changes still fail the stability rule with maximum shifts of 20.95 and
12.25 cm³/mol respectively. The corrected boiling estimate moves by 4.07 K.

## Does the bond length matter?

**Yes. The old correction failed at two of six reserved orientations when applied at the
bond length used for the fluid.** The earlier six successes tested the correction at its
training bond of 1.131709 Å. The fluid used 1.114215 Å. To isolate this difference we
recomputed [all 27 electronic samples](diagnostics/N2.fixed.json) at the latter bond,
retaining the original DZ basis, two ghost-fragment calculations and frozen cores.
The 42 repeated RHF and MP2 energies agreed to within 0.000004 K. The CCSD(T) minus MP2
increment decreased at every pose, by 0.027 to 16.510 K.

[bond_check.py](bond_check.py) used the same eight terms and 21 training poses.
The six signed errors below are estimated minus direct increment at 1.114215 Å, in K.
The transferred fit uses the original coefficients. The matched fit uses the new energies.
The limits are those in fc-bd-001-jsik2 #1899.

| Separation (Å) | Transferred | Matched | Absolute limit |
|---|---:|---:|---:|
| 3.32 | +19.044 | +7.576 | 10.863 |
| 3.64 | +7.373 | −1.835 | 8.652 |
| 3.96 | +1.954 | −2.830 | 4.024 |
| 4.55 | +2.321 | −1.222 | 2.705 |
| 5.50 | +0.826 | +0.014 | 0.652 |
| 7.70 | +0.133 | −0.015 | 0.200 |

| Matched correction added to | Tc (K) | Pc (MPa) | Tb (K) | Heat at Tb (kJ/mol) | B₂ MAE (cm³/mol) |
|---|---:|---:|---:|---:|---:|
| MP2 TZ | 121.51 | 3.294 | 80.68 | 8.12 | 9.40 |
| MP2 QZ | 128.63 | 3.564 | 84.87 | 8.69 | 3.80 |

At 100, 150, 200, 250, 300 and 400 K, the retrospective B₂ errors in cm³/mol are
+20.47, +11.50, +7.93, +6.52, +5.37 and +4.64 at TZ, then +7.60, +4.64, +3.17,
+2.81, +2.29 and +2.28 at QZ. All 21 single omissions passed the B₂ screen in
each case. Nevertheless, matching the bond moved B₂ by up to 9.56 and 10.18 cm³/mol
respectively. Changing the MP2 basis at the matched bond moved it by up to 12.87.
All three comparisons failed the stability screen. At 300 K both changing the bond at
QZ and changing the basis with matched bonds reverse the predicted sign.
[Full results](diagnostics/bond.json) include both fits and every omission.

The smaller gas errors coexist with **larger errors in boiling point and heat of
vaporization**. For the matched TZ model, signed errors in Tc, Pc, Tb and heat are
−3.72%, −3.05%, +4.28% and +45.05%. For matched QZ they are +1.93%, +4.88%,
+9.70% and +55.18%. The two calculations use the same approximate fluid closure.
The matched bond removes one inconsistency. The correlation increment still uses a
small basis and only six reserved points test the fit. fc-bd-001-jsik2 remains open.

The prospective transfer candidate in fc-bd-001-jsik2 #1884 is CO. It requires the two distinct
ends of the molecule to be resolved. The graph parser accepts `[C-]#[O+]`. This pilot does
not yet calculate its potential. Before lookup, an independent custodian must check for prior
exposure and seal the reference set. Freeze one model, all predictions and refusals, score all
six B₂ temperatures without extrapolation and retain the three original phase thresholds.
No independent CO holdout has been scored.

## Replay

These are off-graph Python and JavaScript research programs. They issue no grant and write nothing to the measured
corpus. The run used Python 3.13.9, NumPy 2.5.5, SciPy 1.18.1, PySCF 2.15.0 and Bun 1.4.0. Only
NumPy and SciPy are needed to replay the stored energies. Use an environment with those versions
and run from the checkout root in zsh. Set `FCHEM_QM_PYTHON` to its interpreter if needed.
From a full checkout, `rch exec -- "${FCHEM_QM_PYTHON:-python3}" -IB -Werror planning/tools/check_research_suite.py --with-phase`
runs the core and molecular tests together. The phase tests require Node on PATH. The commands below
also work from the extracted phase package and additionally reproduce individual diagnostic files.

```zsh
set -eo pipefail
p=docs/delivery/BD-554/origin
py=${FCHEM_QM_PYTHON:-python3}
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
export VECLIB_MAXIMUM_THREADS=1 BLIS_NUM_THREADS=1 NUMEXPR_NUM_THREADS=1
TMPDIR="$(mktemp -d "$BUILD_SSD/scratch/phase-replay.XXXXXXXX")"
export TMPDIR
export PYSCF_TMPDIR="$TMPDIR" PYSCF_MAX_MEMORY=1100
rch exec -- "$py" -IB -Werror "$p/check_review.py"
rch exec -- "$py" -IB -Werror "$p/test_cli.py"
rch exec -- "$py" -IB -Werror "$p/test_pressure.py"
rch exec -- "$py" -IB -Werror "$p/test_increment.py"
rch exec -- "$py" -IB -Werror "$p/test_basis.py"
rch exec -- "$py" -IB -Werror "$p/test_populations.py"
rch exec -- "$py" -IB -Werror "$p/test_response.py"
rch exec -- "$py" -IB -Werror "$p/test_coupled.py"
rch exec -- "$py" -IB -Werror "$p/test_transfer.py"
rch exec -- "$py" -IB -Werror "$p/test_basis_fluid.py"
rch exec -- "$py" -IB -Werror "$p/test_isobar.py"
rch exec -- "$py" -IB -Werror "$p/test_size.py"
rch exec -- "$py" -IB -Werror "$p/test_crossing.py"
rch exec -- "$py" -IB -Werror "$p/test_dilute.py"
rch exec -- "$py" -IB -Werror "$p/test_anchor.py"
rch exec -- "$py" -IB -Werror "$p/test_vapor.py"
rch exec -- "$py" -IB -Werror "$p/test_bridge.py"
rch exec -- "$py" -IB -Werror "$p/test_blocking.py"
rch exec -- "$py" -IB -Werror "$p/test_drift.py"
rch exec -- "$py" -IB -Werror "$p/test_rounding.py"
rch exec -- "$py" -IB -Werror "$p/test_shape.py"
rch exec -- "$py" -IB -Werror "$p/test_allocation.py"
rch exec -- "$py" -IB -Werror "$p/test_correlation.py"
rch exec -- "$py" -IB -Werror "$p/test_five_zeta.py"
rch exec -- "$py" -IB -Werror "$p/test_long_range.py"
rch exec -- "$py" -IB -Werror "$p/test_asymptote.py"
rch exec -- "$py" -IB -Werror "$p/test_matched_tail.py"
rch exec -- "$py" -IB -Werror "$p/test_ri_pairs.py"
rch exec -- "$py" -IB -Werror "$p/test_well.py"
rch exec -- "$py" -IB -Werror "$p/test_stretch.py"
rch exec -- "$py" -IB -Werror "$p/test_stretch_basis.py"
rch exec -- "$py" -IB -Werror "$p/test_stretch_angles.py"
rch exec -- "$py" -IB -Werror "$p/test_offgrid.py"
rch exec -- "$py" -IB -Werror "$p/test_polar.py"
rch exec -- "$py" -IB -Werror "$p/test_polar_radius.py"
rch exec -- "$py" -IB -Werror "$p/test_sparse_mean.py"
rch exec -- "$py" -IB -Werror "$p/test_sparse_trial.py"
rch exec -- "$py" -IB -Werror "$p/test_radial_mean.py"
rch exec -- "$py" -IB -Werror "$p/test_radial_envelope.py"
rch exec -- "$py" -IB -Werror "$p/test_basis_limit.py"
rch exec -- "$py" -IB -Werror "$p/test_six_zeta.py"
rch exec -- "$py" -IB -Werror "$p/test_excitation.py"
rch exec -- "$py" -IB -Werror "$p/test_spin_pairs.py"
rch exec -- "$py" -IB -Werror "$p/test_triple.py"
rch exec -- "$py" -IB -Werror "$p/test_twist.py"
rch exec -- "$py" -IB -Werror "$p/test_tilt.py"
rch exec -- "$py" -IB -Werror "$p/test_gas_support.py"
rch exec -- "$py" -IB -Werror "$p/test_exterior.py"
rch exec -- "$py" -IB -Werror "$p/test_exterior_grid.py"
rch exec -- "$py" -IB -Werror "$p/test_exterior_ledger.py"
rch exec -- "$py" -IB -Werror "$p/test_exterior_omit.py"
rch exec -- "$py" -IB -Werror "$p/test_exterior_paired.py"
rch exec -- "$py" -IB -Werror "$p/test_exterior_precision.py"
rch exec -- "$py" -IB -Werror "$p/test_exterior_contrast.py"
rch exec -- "$py" -IB -Werror "$p/test_exterior_angles.py"
rch exec -- "$py" -IB -Werror "$p/test_window_paths.py"
rch exec -- "$py" -IB -Werror "$p/test_window_check.py"
rch exec -- "$py" -IB -Werror "$p/test_window_noise.py"
rch exec -- "$py" -IB -Werror "$p/test_window_anchor.py"
rch exec -- "$py" -IB -Werror "$p/test_window_mesh.py"
rch exec -- "$py" -IB -Werror "$p/test_window_orient.py"
rch exec -- "$py" -IB -Werror "$p/test_window_share.py"
rch exec -- "$py" -IB -Werror "$p/test_window_drivers.py"
rch exec -- "$py" -IB -Werror "$p/test_window_panels.py"
rch exec -- "$py" -IB -Werror "$p/test_window_blend.py"
rch exec -- "$py" -IB -Werror "$p/test_tail_design.py"
rch exec -- "$py" -IB -Werror "$p/test_tail_resolution.py"
rch exec -- "$py" -IB -Werror "$p/test_tail_minimum.py"
rch exec -- "$py" -IB -Werror "$p/test_exchange.py"
for species in N2 H2; do
  d="$p/frozen/$species"
  (cd "$d" && shasum -a 256 -c files.sha256)
  inputs=("$d"/{primary,angular,basis}.cp.json)
  rch exec -- "$py" -IB -Werror "$p/check.py" "${inputs[@]}"
  rch exec -- "$py" -IB -Werror "$p/forecast.py" "${inputs[@]}" | cmp - "$d/forecast.json"
done
rch exec -- "$py" -IB -Werror "$p/check_diagnostics.py"
d="$p/diagnostics"
rch exec -- "$py" -IB -Werror "$p/bond_check.py" "$d/N2.fixed.json" | cmp - "$d/bond.json"
rch exec -- "$py" -IB -Werror "$p/basis_fluid.py" "$d/N2.pair.windows.json" | cmp - "$d/basis-fluid.json"
rch exec -- "$py" -IB -Werror "$p/isobar.py" | cmp - "$d/isobar.json"
rch exec -- "$py" -IB -Werror "$p/isobar_check.py" "$d/N2.isobar.windows.json" | cmp - "$d/isobar-test.json"
rch exec -- "$py" -IB -Werror "$p/size_check.py" "$d/N2.size.windows.json" "$d/N2.grand.json" | cmp - "$d/size.json"
rch exec -- "$py" -IB -Werror "$p/repeat_check.py" "$d/N2.grand-repeat.json" | cmp - "$d/grand-repeat.json"
rch exec -- "$py" -IB -Werror "$p/dense_check.py" "$d/N2.dense.json" | cmp - "$d/dense.json"
rch exec -- "$py" -IB -Werror "$p/crossing_check.py" "$d/N2.crossing.json" | cmp - "$d/crossing.json"
rch exec -- "$py" -IB -Werror "$p/crossing_response.py" | cmp - "$d/crossing-response.json"
rch exec -- "$py" -IB -Werror "$p/dilute.py" | cmp - "$d/dilute.json"
rch exec -- "$py" -IB -Werror "$p/anchor.py" | cmp - "$d/anchor.json"
rch exec -- "$py" -IB -Werror "$p/vapor_lock.py" | cmp - "$d/vapor-lock.json"
rch exec -- "$py" -IB -Werror "$p/vapor_check.py" | cmp - "$d/vapor-score.json"
rch exec -- "$py" -IB -Werror "$p/bridge_lock.py" | cmp - "$d/bridge-lock.json"
rch exec -- "$py" -IB -Werror "$p/bridge_check.py" | cmp - "$d/bridge-score.json"
rch exec -- "$py" -IB -Werror "$p/blocking.py" | cmp - "$d/blocking.json"
rch exec -- "$py" -IB -Werror "$p/drift_lock.py" | cmp - "$d/drift-lock.json"
rch exec -- "$py" -IB -Werror "$p/drift_check.py" | cmp - "$d/drift-score.json"
rch exec -- "$py" -IB -Werror "$p/rounding.py" | cmp - "$d/rounding.json"
rch exec -- "$py" -IB -Werror "$p/shape.py" | cmp - "$d/shape.json"
rch exec -- "$py" -IB -Werror "$p/allocation.py" | cmp - "$d/allocation.json"
rch exec -- "$py" -IB -Werror "$p/correlation_check.py" "$d/H2.cc-tz.json" | cmp - "$d/H2.correlation.json"
rch exec -- "$py" -IB -Werror "$p/quintet_lock.py" | cmp - "$d/H2.5z-lock.json"
rch exec -- "$py" -IB -Werror "$p/five_zeta_check.py" "$d/H2.5z.json" | cmp - "$d/H2.5z-score.json"
rch exec -- "$py" -IB -Werror "$p/five_zeta_check.py" --anchors "$d/H2.anchors.json" | cmp - "$d/H2.reduced.json"
rch exec -- "$py" -IB -Werror "$p/spin_range.py" | cmp - "$d/H2.spin.json"
rch exec -- "$py" -IB -Werror "$p/long_range.py" | cmp - "$d/H2.tail-lock.json"
rch exec -- "$py" -IB -Werror "$p/long_range_check.py" "$d/H2.tail.json" | cmp - "$d/H2.tail-score.json"
rch exec -- "$py" -IB -Werror "$p/tail_precision_check.py" "$d/H2.precision.json" | cmp - "$d/H2.precision-score.json"
rch exec -- "$py" -IB -Werror "$p/asymptote.py" | cmp - "$d/H2.asymptote-lock.json"
rch exec -- "$py" -IB -Werror "$p/dissociation_check.py" --predict "$d/H2.direct.json" | cmp - "$d/H2.asymptote-prediction.json"
rch exec -- "$py" -IB -Werror "$p/dissociation_check.py" "$d/H2.direct.json" | cmp - "$d/H2.asymptote-score.json"
rch exec -- "$py" -IB -Werror "$p/charge_check.py" "$d/H2.charge.json" | cmp - "$d/H2.charge-score.json"
rch exec -- "$py" -IB -Werror "$p/composite_tail_check.py" --predict "$d/H2.constrained-5z.json" | cmp - "$d/H2.constrained-prediction.json"
rch exec -- "$py" -IB -Werror "$p/composite_tail_check.py" "$d/H2.constrained-5z.json" | cmp - "$d/H2.constrained-score.json"
rch exec -- "$py" -IB -Werror "$p/matched_tail.py" | cmp - "$d/H2.matched-tail.json"
rch exec -- "$py" -IB -Werror "$p/hydrogen_phase.py" | cmp - "$d/H2.phase-tail.json"
rch exec -- "$py" -IB -Werror "$p/well_lock.py" | cmp - "$d/H2.well-lock.json"
jq '.rows[:27]' "$d/H2.well.json" > "$TMPDIR/H2.well-training.json"
rch exec -- "$py" -IB -Werror "$p/well_predict.py" "$TMPDIR/H2.well-training.json" | cmp - "$d/H2.well-prediction.json"
rch exec -- "$py" -IB -Werror "$p/angular_transfer.py" "$TMPDIR/H2.well-training.json" | cmp - "$d/H2.angular-transfer.json"
rch exec -- "$py" -IB -Werror "$p/well_check.py" "$d/H2.well.json" | cmp - "$d/H2.well-score.json"
rch exec -- "$py" -IB -Werror "$p/well_paths.py" | cmp - "$d/H2.well-paths.json"
rch exec -- "$py" -IB -Werror "$p/stretch_lock.py" | cmp - "$d/H2.stretch-lock.json"
jq '{isolated,pairs:.pairs[:1248]}' "$d/H2.stretch.json" > "$TMPDIR/H2.stretch-training.json"
rch exec -- "$py" -IB -Werror "$p/stretch_check.py" --predict "$TMPDIR/H2.stretch-training.json" | cmp - "$d/H2.stretch-prediction.json"
rch exec -- "$py" -IB -Werror "$p/stretch_check.py" "$d/H2.stretch.json" | cmp - "$d/H2.stretch-score.json"
rch exec -- "$py" -IB -Werror "$p/stretch_relax.py" | cmp - "$d/H2.stretch-relax.json"
rch exec -- "$py" -IB -Werror "$p/stretch_paths.py" | cmp - "$d/H2.stretch-paths.json"
rch exec -- "$py" -IB -Werror "$p/stretch_basis.py" --design | cmp - "$d/H2.stretch-basis-lock.json"
jq '.rows[:180]' "$d/H2.stretch-basis.json" > "$TMPDIR/response-training.json"
rch exec -- "$py" -IB -Werror "$p/stretch_basis_check.py" --predict "$TMPDIR/response-training.json" | cmp - "$d/H2.stretch-basis-prediction.json"
rch exec -- "$py" -IB -Werror "$p/stretch_basis_check.py" "$d/H2.stretch-basis.json" | cmp - "$d/H2.stretch-basis-score.json"
rch exec -- "$py" -IB -Werror "$p/stretch_basis_paths.py" | cmp - "$d/H2.stretch-basis-paths.json"
rch exec -- "$py" -IB -Werror "$p/stretch_basis_paths.py" --split | cmp - "$d/H2.stretch-basis-split.json"
rch exec -- "$py" -IB -Werror "$p/stretch_angles.py" | cmp - "$d/H2.stretch-angles.json"
rch exec -- "$py" -IB -Werror "$p/stretch_mesh.py" | cmp - "$d/H2.stretch-mesh.json"
rch exec -- "$py" -IB -Werror "$p/stretch_witness.py" | cmp - "$d/H2.stretch-witness.json"
rch exec -- "$py" -IB -Werror "$p/offgrid.py" --design | cmp - "$d/H2.offgrid-lock.json"
rch exec -- "$py" -IB -Werror "$p/offgrid_check.py" "$d/H2.offgrid.json" | cmp - "$d/H2.offgrid-score.json"
rch exec -- "$py" -IB -Werror "$p/polar.py" | cmp - "$d/H2.polar.json"
rch exec -- "$py" -IB -Werror "$p/polar_radius.py" --design | cmp - "$d/H2.polar-radius-lock.json"
rch exec -- "$py" -IB -Werror "$p/polar_radius_check.py" "$d/H2.polar-radius.json" | cmp - "$d/H2.polar-radius-score.json"
rch exec -- "$py" -IB -Werror "$p/sparse_mean.py" | cmp - "$d/H2.sparse-mean.json"
rch exec -- "$py" -IB -Werror "$p/sparse_trial.py" --design | cmp - "$d/H2.sparse-trial-lock.json"
rch exec -- "$py" -IB -Werror "$p/sparse_trial_check.py" "$d/H2.sparse-trial.json" "$d/H2.sparse-trial.prediction.json" | cmp - "$d/H2.sparse-trial-score.json"
rch exec -- "$py" -IB -Werror "$p/radial_mean.py" --design | cmp - "$d/H2.radial-mean-lock.json"
rch exec -- "$py" -IB -Werror "$p/radial_mean.py" | cmp - "$d/H2.radial-mean.json"
rch exec -- "$py" -IB -Werror "$p/radial_envelope.py" | cmp - "$d/H2.radial-envelope.json"
rch exec -- "$py" -IB -Werror "$p/radial_envelope.py" --pointwise | cmp - "$d/H2.radial-points.json"
rch exec -- "$py" -IB -Werror "$p/basis_limit.py" --design | cmp - "$d/H2.basis-limit-lock.json"
rch exec -- "$py" -IB -Werror "$p/basis_limit.py" | cmp - "$d/H2.basis-limit.json"
rch exec -- "$py" -IB -Werror "$p/six_zeta.py" | cmp - "$d/H2.six-lock.json"
rch exec -- "$py" -IB -Werror "$p/six_check.py" "$d/H2.six.json" | cmp - "$d/H2.six-score.json"
rch exec -- "$py" -IB -Werror "$p/six_gas.py" | cmp - "$d/H2.six-gas.json"
rch exec -- "$py" -IB -Werror "$p/excitation.py" | cmp - "$d/H2.excitation-lock.json"
rch exec -- "$py" -IB -Werror "$p/excitation_check.py" "$d/H2.excitation.json" | cmp - "$d/H2.excitation-score.json"
rch exec -- "$py" -IB -Werror "$p/excitation_gas.py" | cmp - "$d/H2.excitation-gas.json"
rch exec -- "$py" -IB -Werror "$p/triple.py" | cmp - "$d/H2.triple-lock.json"
rch exec -- "$py" -IB -Werror "$p/triple_check.py" "$d/H2.triple.json" | cmp - "$d/H2.triple-score.json"
rch exec -- "$py" -IB -Werror "$p/twist.py"
rch exec -- "$py" -IB -Werror "$p/tilt.py" | cmp - "$d/H2.tilt-lock.json"
rch exec -- "$py" -IB -Werror "$p/tilt_radial.py" | cmp - "$d/H2.tilt-radial.json"
rch exec -- "$py" -IB -Werror "$p/tilt_check.py" "$d/H2.tilt.json" "$d/H2.tilt-predictions.json" | cmp - "$d/H2.tilt-score.json"
rch exec -- "$py" -IB -Werror "$p/gas_support.py" | cmp - "$d/H2.support.json"
rch exec -- "$py" -IB -Werror "$p/exterior.py" | cmp - "$d/H2.exterior-lock.json"
rch exec -- "$py" -IB -Werror "$p/exterior_check.py" "$d/H2.exterior.json" | cmp - "$d/H2.exterior-score.json"
rch exec -- "$py" -IB -Werror "$p/exterior_gas.py" | cmp - "$d/H2.exterior-gas.json"
rch exec -- "$py" -IB -Werror "$p/exterior_grid.py" | cmp - "$d/H2.exterior-grid.json"
rch exec -- "$py" -IB -Werror "$p/exterior_omit.py" | cmp - "$d/H2.exterior-omit.json"
rch exec -- "$py" -IB -Werror "$p/exterior_inputs.py" | cmp - "$d/H2.exterior-inputs.json"
rch exec -- "$py" -IB -Werror "$p/exterior_paired.py" | cmp - "$d/H2.exterior-paired.json"
rch exec -- "$py" -IB -Werror "$p/exterior_rank.py" | cmp - "$d/H2.exterior-rank.json"
rch exec -- "$py" -IB -Werror "$p/exterior_precision.py" | cmp - "$d/H2.exterior-precision.json"
rch exec -- "$py" -IB -Werror "$p/exterior_contrast.py" | cmp - "$d/H2.exterior-contrast.json"
rch exec -- "$py" -IB -Werror "$p/exterior_angles.py" | cmp - "$d/H2.exterior-angles.json"
rch exec -- "$py" -IB -Werror "$p/window_paths.py" | cmp - "$d/H2.window-lock.json"
rch exec -- "$py" -IB -Werror "$p/window_check.py" | cmp - "$d/H2.window-score.json"
rch exec -- "$py" -IB -Werror "$p/exchange.py" | cmp - "$d/H2.exchange.json"
rch exec -- "$py" -IB -Werror "$p/coupled.py" | cmp - "$d/rotors.json"
rch exec -- "$py" -IB -Werror "$p/hydrogen_check.py" "$d/H2.qz.json" | cmp - "$d/H2.basis.json"
rch exec -- "$py" -IB -Werror "$p/basis_check.py" "$d/N2.qz.json" "$d/N2.grid.json" | cmp - "$d/basis.json"
rch exec -- "$py" -IB -Werror "$p/populations.py" "$d/N2.windows.json" | cmp - "$d/populations.json"
rch exec -- "$py" -IB -Werror "$p/response.py" | cmp - "$d/response.json"
rch exec -- "$py" -IB -Werror "$p/test_response.py" --score "$d/N2.neighbors.json" | cmp - "$d/thermal.json"
rch exec -- "$py" -IB -Werror "$p/increment.py" "$d/N2.sparse.json" | cmp - "$d/increment.json"
rch exec -- "$py" -IB -Werror "$p/virial.py" "$d/H2.matched.json" | cmp - "$d/virial.json"
rch exec -- "$py" -IB -Werror "$p/probes.py" --compare "$d/H2.matched.json" \
  "$d/probes.json" "$d/N2.geometry.json" | cmp - "$d/comparison.json"
rch exec -- "$py" -IB -Werror "$p/explore.py" "$TMPDIR/phase.html"
echo "$TMPDIR/phase.html"
```

Open the resulting HTML file locally to compare density branches and latent heat at 61 temperatures
per curve, including both the one-atmosphere point and the critical limit. The menu includes
post-reveal corrections for both molecules alongside the original forecasts and two larger-basis
nitrogen curves. On either corrected nitrogen curve, toggle the bond setting to see how
matching the geometry moves both branches. In the hydrogen panel, change the temperature
and ortho fraction to compare B₂ with and without molecular rotation. The molecular spin
setting affects only the gas calculation. Use the two nitrogen buttons to see the simulations for the matching
9 Å model. The count panel compares volumes at 135 K and electronic bases at 100 K.
The temperature panel reveals the two independent simulations at 131 and 139 K.
Choose a pressure to see the prediction from 100 K and reveal the numerical check.
In the larger-box panel compare volumes or test the forecast. Open the particle exchange
details at 103.91 K to see the failed liquid check and its follow-ups.
In the phase probability panel choose a box, switch between raw and corrected weights
and vary activity. Switching boxes restores that box's own imposed activity. With the
checkout's web dependencies and Chromium installed, run
`rch exec -- node "$p/test_bridge_ui.mjs" "$TMPDIR/phase.html"` to check the larger box.
The following custom-target command applies to the 18.5 Å box.
For a custom target from 0.10 to 0.90, use
`rch exec -- "$py" -IB -Werror "$p/crossing_response.py" --liquid-probability 0.35`.
Select normal hydrogen to view the nine-angle comparison of electronic approximations.
The expandable tables separate cancellation across distances and solver sensitivity
at long range. Run `rch exec -- node "$p/test_five_zeta_ui.mjs" "$TMPDIR/phase.html"`
from the checkout to check all 101 slider positions at each temperature and viewport.
Choose H₂ in the phase selector to compare the 5Z cutoff and matched curves.
Run `rch exec -- node "$p/test_hydrogen_tail_ui.mjs" "$TMPDIR/phase.html"` to check
the phase slider, normal-mixture estimates and charge controls at three widths.
Run `rch exec -- node "$p/test_well_ui.mjs" "$TMPDIR/phase.html"` to check
the QZ phase curves, the signed error of each prediction and the angular comparisons.
Run `rch exec -- node "$p/test_stretch_ui.mjs" "$TMPDIR/phase.html"` to check the
bond distribution, interaction changes and all three rotation settings.
Run `rch exec -- node "$p/test_response_ui.mjs" "$TMPDIR/phase.html"` to compare
all 18 reserved poses for both interpolation methods and the direct TZ transfer,
both energy components and their sum, the seven bond laws and the exchange estimates.
At widths of 320, 390 and 1024 pixels it also compares the 42 new means,
pointwise errors, local pole amplitudes and hidden-mode changes with the archives.
It also checks both baselines at 3.15 Å, all five sparse mean comparisons
for each term and bond law, the two local integrand tables and the
prospective nine-direction and four-direction means. Under the nine-orientation
gas table, try all six radial corrections and expand the sign comparison.
The same check covers 108 paired views and 18 conditional sensitivity tables.
The basis extrapolation section compares the cutoff and matched results
at six temperatures. The browser test checks 198 estimates and 33 intervals.
The direct 6Z test checks 2,808 pose errors and 72 paired gas comparisons over the same three widths.

For the four-electron comparison, `rch exec -- node "$p/test_excitation_ui.mjs" "$TMPDIR/phase.html"`
checks the predictions and point positions at each distance and orientation.
It also checks 36 temperature and model views and both quantum endpoints.
The numerical scorer needs only the archived energies. The following optional
checks use PySCF. Run the electronic calculation only with a fresh output path
and the resource settings above. Charge previous attempts with `--spent-s` in
the same 2,100 s electronic budget. Compare energy components by job since
timings and memory readings differ.

```zsh
rch exec -- "$py" -IB -Werror "$p/test_excitation.py" --solver
rch exec -- "$py" -IB -Werror "$p/excitation.py" --output "$TMPDIR/H2.excitation.json"
rch exec -- "$py" -IB -Werror "$p/excitation_check.py" "$TMPDIR/H2.excitation.json"
```

The 92-orbital test has a separate budget. Replay its archived results with
the two commands above for `triple.py` and `triple_check.py`. Check the
explorer with `rch exec -- node "$p/test_triple_ui.mjs" "$TMPDIR/phase.html"`.
For a separate electronic reproduction, start with an unused output path and
the stated PySCF version. Use one worker and one OpenMP thread. Set the four
BLAS limits only for this command. Charge any earlier attempt to the same
2,480 s allowance with `--spent-s`. Compare energies by job and inspect all
five controls. Peak memory and elapsed time will differ.

```zsh
rch exec -- "$py" -IB -Werror "$p/test_spin_pairs.py" --solver
OPENBLAS_NUM_THREADS=5 VECLIB_MAXIMUM_THREADS=5 MKL_NUM_THREADS=5 BLIS_NUM_THREADS=5 OMP_NUM_THREADS=1 \
  rch exec -- "$py" -IB -Werror "$p/triple.py" --output "$TMPDIR/H2.triple.json"
rch exec -- "$py" -IB -Werror "$p/triple_check.py" "$TMPDIR/H2.triple.json"
```

For the eight-distance study the commands above replay the recorded energies.
Run `rch exec -- node "$p/test_exterior_ui.mjs" "$TMPDIR/phase.html"` from the
repository root with the web dependencies installed. The [ledger checks](test_exterior_ledger.py)
recompute all paired corrections with decimal arithmetic. The
[grid checks](test_exterior_grid.py) use independent quadrature and interpolation
weights. The [omission checks](test_exterior_omit.py) remove the held-out column
entirely before recomputing each change. The [paired checks](test_exterior_paired.py)
try all eight corners of each three-node input box and reconstruct every
ranking example after physically leaving out one column of the input grid.
The [precision checks](test_exterior_precision.py) enumerate all 32,768 corners
of the eight repeat scenarios, recompute the cost estimate and verify the
18 forecasts without reading any future target energies. The
[outer comparison checks](test_exterior_contrast.py) enumerate the 262,144
corners of the two direct columns and independently subtract Boltzmann
factors for 432 endpoint combinations across poses, temperatures and
references. The [angular checks](test_exterior_angles.py) reconstruct
the moments independently from the three tilt classes and two twist
harmonics. For each extreme they solve the dual equations on the reported
support and check all nine inequalities. This gives an independent bound
with the same value as the proposed weights. The archive stores the original bytes.
Floating-point replays on other math libraries may require the stated numerical
comparisons instead of byte equality.

To regenerate the quantum distance analysis, use the same single-thread
environment and a fresh scratch directory. Set `prior` to the seconds used
by any earlier attempts. Each path replay stops after 900 seconds or when
the cumulative 3,600 seconds are spent. The replay uses the stored energies
and the original random streams. Check the blocks before scoring because
the [scorer](window_check.py) reads the pinned copy.

```zsh
prior=0  # increase for retries
started=$SECONDS
rch exec -- "$py" -IB -Werror "$p/window_paths.py" --spent-s "$prior" --output "$TMPDIR/H2.window-blocks.json"
cmp "$TMPDIR/H2.window-blocks.json" "$d/H2.window-blocks.json"
rch exec -- "$py" -IB -Werror "$p/window_check.py" | cmp - "$d/H2.window-score.json"
rch exec -- "$py" -IB -Werror "$p/window_noise.py" --spent-s "$((prior+SECONDS-started+1))" | cmp - "$d/H2.window-noise.json"
rch exec -- "$py" -IB -Werror "$p/window_anchor.py" --spent-s "$((prior+SECONDS-started+1))" | cmp - "$d/H2.window-anchor.json"
rch exec -- "$py" -IB -Werror "$p/window_orient.py" --spent-s "$((prior+SECONDS-started+1))" --polar | cmp - "$d/H2.window-orient.json"
rch exec -- "$py" -IB -Werror "$p/window_drivers.py" --spent-s "$((prior+SECONDS-started+1))" | cmp - "$d/H2.window-drivers.json"
rch exec -- "$py" -IB -Werror "$p/window_blend.py" --spent-s "$((prior+SECONDS-started+1))" | cmp - "$d/H2.window-blend.json"
rch exec -- "$py" -IB -Werror "$p/tail_design.py" --spent-s "$((prior+SECONDS-started+1))" | cmp - "$d/H2.tail-design.json"
rch exec -- "$py" -IB -Werror "$p/tail_resolution.py" --spent-s "$((prior+SECONDS-started+1))" | cmp - "$d/H2.tail-resolution.json"
rch exec -- "$py" -IB -Werror "$p/tail_minimum.py" --spent-s "$((prior+SECONDS-started+1))" | cmp - "$d/H2.tail-minimum.json"
rch exec -- node "$p/test_window_ui.mjs" "$TMPDIR/phase.html"
rch exec -- node "$p/test_tail_ui.mjs" "$TMPDIR/phase.html"
```

The [path checks](test_window_paths.py) compare the switch integral to
scalar quadrature, including signed weights and band boundaries. The
[scoring checks](test_window_check.py) recompute paired errors from the
blocks. The [sensitivity checks](test_window_noise.py) exercise the
derivatives and nonlinear remainder. The [starting-point checks](test_window_anchor.py)
compare all cyclic origins against explicit rotations and substitute
the numerical extremes directly. The [browser test](test_window_ui.mjs)
checks the plot, keyboard controls and tables at three screen widths.
The [angular tests](test_window_mesh.py) check an independent interpolation
formula, the signed twist example and an analytic gas integral. The
[paired tests](test_window_orient.py) reconstruct all 132 comparisons and
the original integration misses. Omitting `--polar` from the angular
replay reproduces the original refusal before path sampling, with exit 2.
The [substitution tests](test_window_drivers.py) check the two reference
surfaces, every marginal effect, the 50 decisions and the joint switch
against direct integration. [Known interactions](test_window_share.py)
check the attribution independently of the hydrogen inputs.
The [interval tests](test_window_panels.py) check all 128 vertices and
fractional blends against direct evaluation. The [ranking tests](test_window_blend.py)
rebuild the 82 decisions from the blocks and check the energy allowances,
opposite rankings and refusal of changed results. The browser checks each
interval combination on both surfaces at all six temperatures.
The [distance design tests](test_tail_design.py) reconstruct all 159
candidates with independent interpolation formulas and angular rules.
They test all eight error corners for each hidden value and both neighbors.
The [shared-endpoint tests](test_tail_resolution.py) differentiate
the original inverse coordinates and check the derivative on both sides
of the maximum. They verify both residual inequalities over the entire
interval using exact Bernstein coefficients on three subintervals.
Each triplet also has an independent minimum from enumerating vertices
of the five-variable linear program. The [minimum-distance tests](test_tail_minimum.py)
minimize the two residuals directly for all 12,561 pairs and both
projections. They check the degree-ten polynomial identities at the
66 lattice points that determine each polynomial, then test the coefficient
inequalities over each full triangle. The [offline check](test_tail_ui.mjs)
compares the nine poses, six hidden distances and every slider position
to the three archives at three screen widths. All three design scripts
take cumulative seconds with `--spent-s` and have no solver mode.

The optional `exterior.py --output` mode runs the electronic solver and writes
a fresh progress ledger beside the requested file. It is a separate calculation
with a 3,100 s total limit. The accounting includes prior attempts via
`--spent-s`. It needs a fresh work directory on the build SSD, PySCF 2.15.0,
one OpenMP thread, five BLAS threads and sufficient memory for the full
determinant calculation. The recorded replay above requires no new electronic run.

For the two new distances, use the archive replay commands above. The
[tests](test_tilt.py) also recompute the interaction differences using decimal
arithmetic, check the split by orientation, and perturb the controls.
`rch exec -- node "$p/test_tilt_ui.mjs" "$TMPDIR/phase.html"` checks the
four methods and both verdicts. An electronic reproduction is a separate
experiment with the same worker, memory and cumulative time limits as the
earlier 92-orbital run. Use a fresh directory, charging prior attempts with
`--spent-s`. The prediction digest includes the timing of the six inputs,
so compare energies and errors by geometry across runs.

```zsh
run=$(mktemp -d "$TMPDIR/tilt.XXXXXXXX")
OPENBLAS_NUM_THREADS=5 VECLIB_MAXIMUM_THREADS=5 MKL_NUM_THREADS=5 BLIS_NUM_THREADS=5 OMP_NUM_THREADS=1 \
  rch exec -- "$py" -IB -Werror "$p/tilt.py" --output-dir "$run"
rch exec -- "$py" -IB -Werror "$p/tilt_check.py" "$run/H2.tilt.json" "$run/H2.tilt-predictions.json"
```

Replaying the 6Z score from stored fragment energies needs no external basis
files. To check the source tables or repeat the electronic calculation, use a
fresh scratch directory on the build drive and the single-thread settings above.
The wheel stays outside the package. The raw run contains timing and peak memory,
so compare energies by job and rescore a repeat separately.

```zsh
python3 -m pip download --no-deps --only-binary=:all: --dest "$TMPDIR" basis-set-exchange==0.12
wheel="$TMPDIR/basis_set_exchange-0.12-py3-none-any.whl"
rch exec -- "$py" -IB -Werror "$p/test_six_zeta.py" --wheel "$wheel"
rch exec -- "$py" -IB -Werror "$p/six_zeta.py" --wheel "$wheel" --output "$TMPDIR/H2.six.json"
rch exec -- "$py" -IB -Werror "$p/six_check.py" "$TMPDIR/H2.six.json"
```

The offline diagram
and `pressure.py --balance` read the archived samples. The sampler tests and fresh Monte Carlo
runs also need Node.js (tested with 26.8.1). To replay these checks use

```zsh
rch exec -- "$py" -IB -Werror "$p/pressure.py" --balance | cmp - "$p/diagnostics/balance.json"
rch exec -- "$py" -IB -Werror "$p/pressure.py" | cmp - "$p/diagnostics/pressure.json"
rch exec -- "$py" -IB -Werror "$p/pressure.py" --energy | cmp - "$p/diagnostics/energy.json"
```

For fresh samples at 135 K, at the two neighboring temperatures, at 100 K or at the
temperatures predicted from 100 K, run the corresponding
command. Each output requires a fresh path. The first command uses three numerical workers, the
next two use five each and the last uses two. Use the corresponding analysis command above
with the new sample path. Exact trajectory
replay depends on the Node.js and math library environment.

```zsh
rch exec -- "$py" -IB -Werror "$p/windows.py" "$TMPDIR/N2.windows.json"
rch exec -- "$py" -IB -Werror "$p/windows.py" --neighbors "$TMPDIR/N2.neighbors.json"
rch exec -- "$py" -IB -Werror "$p/matched_fluid.py" "$TMPDIR/N2.pair.windows.json"
rch exec -- "$py" -IB -Werror "$p/isobar_windows.py" "$TMPDIR/N2.isobar.windows.json"
```

The larger-volume study has four separate sampling commands. Use a fresh destination for
each. The original windows took 429 s with seven workers. The first exchange check used
one worker for 163 s and the replication used four for 98 s. The dense control used seven for 343 s.
The analysis commands above use the archived raw files. To check a new sample, substitute
its path in the corresponding analysis command. The follow-ups retain the archived first
test for comparison.

```zsh
rch exec -- "$py" -IB -Werror "$p/size_windows.py" "$TMPDIR/N2.size.windows.json"
rch exec -- "$py" -IB -Werror "$p/grand.py" "$TMPDIR/N2.grand.json"
rch exec -- "$py" -IB -Werror "$p/repeat_grand.py" "$TMPDIR/N2.grand-repeat.json"
rch exec -- "$py" -IB -Werror "$p/dense.py" "$TMPDIR/N2.dense.json"
```

To reproduce the confined gas draws with the identical seeds, choose a fresh output
path and run `rch exec -- "$py" -IB -Werror "$p/vapor.py" "$TMPDIR/N2.vapor.json"`.
Compare that file with `$d/N2.vapor.json`. Replaying the same seeds is a reproducibility
check. It does not add an independent test. [Tests](test_vapor.py) cover the truncated
ideal law, sphere normalization, changed ledgers and paired uncertainty.

To replay the 21.5 Å unconfined run with six workers, use a fresh path and the same
Node.js build. The following check repeats the same seeds without adding evidence.

```zsh
rch exec -- "$py" -IB -Werror "$p/bridge.py" "$TMPDIR/N2.bridge.json"
cmp "$TMPDIR/N2.bridge.json" "$d/N2.bridge.json"
```

For the separate longer warmup trial, use `rch exec -- "$py" -IB -Werror "$p/drift.py" "$TMPDIR/N2.drift.json"`
with Node v26.8.1 and a fresh path. Compare the output to `$d/N2.drift.json`. Each sampling
command is an individual reproducibility check. Use the archived inputs to score without sampling.

The 18.5 Å crossing test took 264 s with six single-thread numerical workers.
To regenerate it, use `rch exec -- "$py" -IB -Werror "$p/crossing.py" "$TMPDIR/N2.crossing.json"`
and run the analysis with that fresh path. [Tests](test_crossing.py) exercise the known
finite sums, a deliberately shifted phase, biased ideal-gas sampling, the response derivative,
archived input mutations and a direct trajectory replay.

For a post-reveal virial calculation run
`rch exec -- "$py" -IB "$p/triangle.py" "$p/frozen/N2/primary.cp.json"` or substitute H2 or the angular grid.
For the matched electronic check with PySCF use `rch exec -- "$py" -IB "$p/correlation.py" H2` or
substitute N2. Recomputing the entire quantum surface from the graph requires the existing
`web/wasm/pkg/engine.wasm`, Bun and PySCF. Use `zsh "$p/run.zsh" 'N#N'` or
`zsh "$p/run.zsh" '[H][H]'`. Each invocation creates fresh SSD scratch. The successful primary,
coarse and smaller-basis surfaces took 170.3, 55.7 and 45.5 s for N₂ and 20.5, 8.5 and 9.2 s for H₂
with three workers. These are observed wall times. RCH classified the numerical commands as local
non-compilation work. Resource limits here are cooperative. Fresh surface hashes include timing.
The byte comparison above is for the archived inputs in the original numerical environment.

The original graph exports used the WASM digest beginning `e1d22e34`. Setting `FCHEM_GRAPH_WASM`
to a trusted, separately built module selects that file without replacing the repository module.
The reviewed website build beginning `a5fe94dd` gave identical graph objects for these two inputs.
The digest still changes and the predictor refuses to mix grid sources. The offline replay needs
neither module. Its hash checks apply to the supplied files and cannot authenticate their producer.

For fresh electronic controls use one of these commands with the same thread and scratch settings.
The first run took about 371 seconds on three workers. The probe output uses pose-major order
and lists the radii in evaluation order. To recompute their comparisons, substitute the resulting
paths in the commands above. Allow for floating-point differences and changed input digests.

```zsh
setopt noclobber
rch exec -- "$py" -IB "$p/hydrogen.py" "$TMPDIR/H2.matched.json" --workers 3
rch exec -- "$py" -IB "$p/probes.py" --compute --workers 2 > "$TMPDIR/probes.json"
rch exec -- "$py" -IB "$p/probes.py" --geometry --workers 3 > "$TMPDIR/N2.geometry.json"
rch exec -- "$py" -IB "$p/nitrogen.py" "$TMPDIR/N2.sparse.json" --workers 6
rch exec -- "$py" -IB "$p/basis.py" "$TMPDIR/N2.qz.json"
rch exec -- "$py" -IB "$p/basis_grid.py" "$TMPDIR/N2.grid.json"
rch exec -- "$py" -IB -Werror "$p/hydrogen_basis.py" "$TMPDIR/H2.qz.json"
rch exec -- "$py" -IB -Werror "$p/nitrogen.py" --fixed-bond "$TMPDIR/N2.fixed.json" --workers 6
rch exec -- "$py" -IB -Werror "$p/hydrogen_cc.py" "$TMPDIR/H2.cc-tz.json"
```

To calculate the nine additional 5Z energies and predict the full grid from the
archived lower levels, use a fresh output filename. This route never needs the
234-point 5Z grid, the comparison scores or a private reference.

```sh
rch exec -- "$py" -IB -Werror "$p/five_zeta.py" --anchors "$TMPDIR/H2.anchors.json"
rch exec -- "$py" -IB -Werror "$p/five_zeta_check.py" --anchors "$TMPDIR/H2.anchors.json"
```

For an independent recalculation of a specific electronic record choose its command
below. Pass the new file to its corresponding check above. Run times and memory
measurements change each record's digest. Compare energies and estimates separately.

```sh
rch exec -- "$py" -IB -Werror "$p/five_zeta.py" "$TMPDIR/H2.5z.json"
rch exec -- "$py" -IB -Werror "$p/long_range.py" --compute "$TMPDIR/H2.tail.json"
rch exec -- "$py" -IB -Werror "$p/tail_precision.py" "$TMPDIR/H2.precision.json"
rch exec -- "$py" -IB -Werror "$p/dissociation.py" "$TMPDIR/H2.direct.json"
rch exec -- "$py" -IB -Werror "$p/charge.py" "$TMPDIR/H2.charge.json"
rch exec -- "$py" -IB -Werror "$p/check_charge_integrals.py"
rch exec -- "$py" -IB -Werror "$p/composite_tail.py" "$TMPDIR/H2.constrained-5z.json"
rch exec -- "$py" -IB -Werror "$p/check_ri_pairs.py"
rch exec -- "$py" -IB -Werror "$p/well.py" "$TMPDIR/H2.well.json"
```

For a separate bond-motion run, use
`rch exec -- "$py" -IB -Werror "$p/stretch.py" "$TMPDIR/H2.stretch.json"`
with six single-thread workers, a fresh output and a fresh adjacent
`H2.stretch.progress.jsonl`. Count earlier attempts with `--spent-seconds`
against the same 2,550 s limit. Compare energies by job. Timing, peak memory
and completion order can differ between runs.

For a single fresh calculation of the larger-basis response, run
`rch exec -- "$py" -IB -Werror "$p/stretch_basis.py" --output "$TMPDIR/H2.stretch-basis.json"`.
Use a fresh destination and fresh sibling logs ending in `.five.jsonl` and
`.progress.jsonl`. Use at most six single-thread workers. The program
keeps the two basis calculations in separate process pools within the
same 2,850 s budget. Compare the stored energies by job. A fresh run
will have different timing, memory and recovery metadata. For a retry
within that same budget, supply `--spent-seconds` rounded up across prior
attempts. To recover finished pairs from the same locked calculation,
also supply `--resume` with its progress log and `--sha256` with the log's
previously recorded digest. Only complete two-basis rows bound to the
same design digest are reusable. The original recovered calculation
predates per-row design digests. It remains replayable as a pinned whole
archive. New runs reject untagged progress logs.

For a fresh independent angular run use
`rch exec -- "$py" -IB -Werror "$p/offgrid.py" --incore-cc --output "$TMPDIR/H2.offgrid.json"`.
The same limits and log conventions apply. The memory option keeps the
RI integral file, coupled-cluster iterations and triples in RAM. Both
drivers accept `--resume-five` and `--five-sha256` for a verified first-stage
log with unfinished pairs. The first-stage energies must agree exactly
with any overlapping complete rows. Charge the total prior time once.
For a numerical replay compare the energies by job. The archive digest
also covers the host timing and memory measurements.

The [test suite](test_offgrid.py) reconstructs all responses from fragment
energies, independently integrates the proposed angular disturbance, and
checks that invalid budgets, controls and recovery logs block reuse.

Use a fresh output path for the third separation with
`rch exec -- "$py" -IB -Werror "$p/polar_radius.py" --incore-cc --output "$TMPDIR/H2.polar-radius.json"`.
The 96 pairs took 434.5 s of the 1,800 s allowance with six single-thread
workers and a peak of 1,659 MiB per worker rounded up. The [radius tests](test_polar_radius.py)
reconstruct the responses from fragment energies and check the projection
and scalar Boltzmann sums. The [sparse tests](test_sparse_mean.py) verify
the minimum support, the effect of changing omitted energies and the
mean shift by factoring its exponential out of the angular average.

For the 3.48 Å trial use a fresh directory and run
`rch exec -- "$py" -IB -Werror "$p/sparse_trial.py" --incore-cc --output "$TMPDIR/H2.sparse-trial.json"`.
It requires a single fresh attempt. Supply that output and its sibling
`H2.sparse-trial.prediction.json` to the scorer above. Compare the values
by job. The prediction digest includes the timing of the first 17 pairs
and will change on replay. Repeating these geometries cannot create
another independent test.

The well run uses six single-thread workers. Use fresh paths for the output
and its adjacent progress log. Charge prior attempts with `--spent-seconds`
against the same 2,700 s budget. The stored results and the first 27 rows
used for prediction follow the planned order. Progress rows follow completion
order. The replay above uses `jq` to isolate the calibration set.

The sparse and direct QZ runs took 66.4 and 540.2 seconds on two and four single-thread
workers respectively. The largest reported peak was 1,712 MiB per worker rounded up.
Use the two fresh files together with `basis_check.py`. Both use the original N₂ bond.
The H₂ QZ run took 153 s. The fixed-bond N₂ run took 851 s on six single-thread
workers and reported a largest peak of 657 MiB per worker rounded up.

### Comparing to experimental tables

[score.py](score.py) checks the forecast digest and reads a separate private transcription. Run
`rch exec -- "$py" -IB "$p/score.py" "$p/frozen/N2/forecast.json" "$records"` with a local JSON path.
Set `species` to `N2` or `H2`. The `phase` object has keys `Tc_K`, `Pc_bar` and `Tb_K`, each mapping
a publication identifier to a list of eligible positive central values. Use an empty object for missing
data. Optional `supplemental_Tb_K` and `heat_J_mol` have the same grouping. Optional `B2_cm3_mol`
is a strictly increasing array of temperature and coefficient pairs. Source selection, units and
eligibility require manual review. The scorer returns ranges, signed errors and counts for every
control. Add `--diagnostics` to compare the post-reveal phase estimates and B₂ variants
against the same private tables, including direct and sparse QZ and both bond settings for N₂,
and the coupled quantum, electronic basis, direct correlation, 5Z and matched-tail controls for H₂.
The `well/rigid` and `well/matched/rigid` entries apply the QZ correction
to the same 5Z interaction at the original cutoff and with the outer join respectively.
The `stretch/` entries use proton masses and the 19 Å cutoff. The `high_` prefix
indicates the 5Z + QZ interaction with a TZ estimate of the bond response.
`post_reveal_spin_sensitivity_cm3_mol` reports the signed range of the padded spin
comparison at each bracketed temperature. The failed outer-shell estimates stay separate.
The extra H₂ phase comparisons under `post_reveal_classical` use the approximate classical fluid.
Those results appear separately
and never contribute to a pass. The restricted source
tables stay outside version control.

### Scope and chronology

The baseline was `99f68c26e653cb54bb40d6f90bae64fa0bdce04a` plus the study files. Before table
lookup, a preliminary nitrogen implementation froze one orbital per molecule, splitting the core
manifold. A large discontinuity exposed this error. All three invalid surfaces were discarded from
analysis and recomputed with one orbital per real N atom. A synthetic Clapeyron check caught an
inverted molar-density conversion. Both checks remain. The hydrogen extension reproduced the earlier
nitrogen primary output byte for byte. [Source manifest](frozen/source.sha256) and forecast hashes
were recorded on 2026-12-19 UTC in Beads fc-bd-001-h3bhz #1793 and fc-bd-001-v3wic #1794 before
retrieving the comparison tables. Later diagnostics are fc-bd-001-djrcq and fc-bd-001-ii8y0.

The subsequent review in fc-bd-001-pqbkm corrected a missed pressure interval between
0.9999 Tc and Tc. The limiting critical pressure now closes the bracket. It also tightened
graph and surface checks, rejected ambiguous JSON and made the inclusive scoring boundaries
exact for the parsed decimal values. [check_review.py](check_review.py) checks the original
manifest against the [archived sources](frozen/source/) for changed files and the live files for
unchanged ones. It verifies that formatting preserved the original test syntax tree.
The command tests use POSIX `/dev/stdin` for malformed records and check the process exit,
empty standard output on failure and the structured refusal.
It compares the repaired solver with every original forecast field, independently
differentiates the coexistence enthalpy, reintegrates the H₂ Mayer function and checks a harmonic
oscillator with a known finite-slice partition function. No measured values enter those tests.

Fresh runs of the full graph-to-forecast command reproduced both electronic channels at all
2,394 poses and all seven prediction blocks per gas exactly in this environment. The H₂ run
used the original module and N₂ used the reviewed build. Timing and input digests differ.
The held-out radial checks are new calculations of electronic energy. The experimental
comparisons reuse the public sources viewed during the original study.

The same analyst ran the calculations and read the public references. Familiar compounds, possible
prior knowledge and shared experimental sources limit what this test establishes. Future predictive
tests need a separate custodian and sealed, previously unseen systems. No claim about synthesis,
novelty, melting or phase behavior of complex materials follows from these runs.
