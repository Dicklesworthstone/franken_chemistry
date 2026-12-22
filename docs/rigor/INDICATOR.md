# A four-acid indicator can lose its separation even at matched carbon content

**Estimated · fc-bd-001-shtx1 · 21 December 2026.** Use the same physical A and B stocks for all three
pools in each preparation. Measure the C12 fraction of B independently. Keep the direct preparations
and the equal pool, even if the mirror gives a much larger signal. No licensed measurements of the
new fills were available here. The [original search](../delivery/BD-554/isomer/RESULTS.md) still has
**zero joint passes in 6,039 recipes**. None of these calculations establishes visible contrast, thermal
memory, cycling performance, independent custody or a validation grant.

## One error in the original calculation

Stock A contains C8 and C14 acids with C8 mole fraction a = 64/300. B contains C12 and C18 with C12
fraction b = 0.88. Their mean carbon counts are 14−6a and 18−6b. At nominal values both equal 12.72.
Their mean molar masses coincide under the same atomic weights. This identity holds on the original
search grid, and can fail under independent assay errors.

For mass share w of A, the mole share is `w M_B / (w M_B + (1−w) M_A)`. The earlier corner test
substituted w directly. [candidate.py](../delivery/BD-554/isomer/candidate.py) now uses the actual stock
masses at all eight ±0.005 corners. The largest change is **0.045098 K**, more than my 0.04 K forecast.
The affine model's pool corner span changes from 32.17248–32.62291 to 32.21747–32.65370 °C. The
neighbor span remains 31.52441–32.67509 °C despite changes at individual corners. Nominal scores,
selection, paper predictions and the 50% and 65% controls are unchanged.

[check.py](../delivery/BD-554/isomer/check.py) recomputes the preparation from grams divided by molar
mass. It recognizes the original artifact only by its pinned digest `689a95842153…` and reports it as
historical. It replays those old corners separately. The weighed artifact has digest `8971b600249a…`.
All four generated score files are compared to their exact serialized outputs, so a zero substituted
for a Boolean or a duplicate key cannot pass through ordinary JSON equality.

## Test the same material twice

The [ideal calculation](../delivery/BD-554/isomer/indicator.py) uses constant fusion heats, one liquid
and separate pure crystals. The five exposed pure-property sets from the original report share that
physics. At 35 °C all five predict the 35% pool clears and the 65% mirror retains crystals throughout
the stock error box. The donor set puts the equal control at **34.634–35.260 °C** (rounded outward).
All five assign C14 to the equal control throughout. My equal-control branch-switch forecast failed.

For the donor set the last competing species are C14 at 50% and C18 at 35%. Both of the following
preparation effects occur even in this ideal model. The sign refers to equal minus 35%.

* Use separate matched pairs. Take a and b high by .005 for the 49.5% pool and low by .005 for the
  34.5% pool. Each pair has matching mean carbon number internally. Across pairs the means differ by
  0.06 carbons. The gap reverses to **−0.01460 K**. This is a concrete allowed perturbation.
* Use the same A and B for both. The minimum gap lies between **+0.03987 and +0.04164 K**. The lower
  endpoint comes from 32 × 32 stock subintervals. The upper endpoint comes from one shared preparation
  with a high, b low and both mass shares low. Both results are far below the required 3 K.

At fixed other inputs each component fraction is a ratio of affine functions with positive denominator.
Each branch increases with its component fraction. Taking branch extrema at corners therefore encloses
the whole box. The maximum of branch minima bounds the clearing temperature from below. Simply taking
the lowest *corner clearing temperature* can miss an interior branch switch. For the shared comparison,
C14 decreases with a and b and increases with w. C18 decreases with all three. Only the low end of each
w interval is needed to minimize the gap.

## Can nonideality change the 35 °C decision?

[indicator_activity.py](../delivery/BD-554/isomer/indicator_activity.py) uses the pinned
[Original](https://www.ddbst.com/published-parameters-unifac.html) and
[Dortmund](https://www.ddbst.com/PublishedParametersUNIFACDO.html) UNIFAC tables, with both directions
between main groups 1 and 20 and each model's own subgroup areas, volumes and coefficients. Each acid
has one CH3, n−2 CH2 and one COOH. No binary parameter was fitted to the control. Matching mean carbon
number fixes all three mean subgroup counts. Original UNIFAC then gives the **same** log activity
coefficient for a given component across the nominal fills. Dortmund's average of R to the power 3/4
retains information about the distribution. The solute fractions still differ in both models.

The largest ideal pool temperature under the declared errors is 34.89772 °C with Costa melting points
and available donor heats. That corner would require only 0.007952 more log activity of C18 to reach
saturation. In the nominal 35% pool, Original gives ln γ₁₈ = 0.004912 and Dortmund gives 0.023094.
I expected both to exceed the corner threshold and at least one nominal failure. **All ten nominal
pool predictions clear.** With the original tolerance only Dortmund yields a counterexample. Two of
its 40 pool corners retain C18, both at b = .875, w = .345 with the same Costa/donor set. Original
has zero such corners, and its upper bound over the full box remains negative.

The table gives the largest half-width of b with clearance for all five sets and both liquid models on
a post-reveal grid of 0 to .005 in steps of .0005. The other two widths remain .005. The criterion is
strictly negative log supersaturation for every accessible pure crystal. The challenge sets all three
inputs and temperature at their lower bounds. Positive values give a realizable model counterexample.

| Bath | Largest demonstrated half-width | Next grid point | First counterexample |
| --- | ---: | --- | ---: |
| Exactly 35 °C | .0025 | .0030 unresolved | .0035 |
| 35 ± .1 °C | .0020 | .0025 retains C18 | .0025 |

At ±.0020 with the wider bath, the worst log supersaturation upper bound is −0.0001057. At ±.0025
the all-low witness exceeds +0.002827. These small margins omit pure-data, model and kinetic errors.
The grid is a sensitivity study. It does not change the original experimental criterion.

### Checks behind the estimates

For each component the tested drive is `ln(x γ) + H_fus/R (1/T − 1/Tm)`. Directed bounds use rational
arithmetic on decoded coefficients, outward log and exponential limits, and an integer root bound for
Dortmund volumes. The surface fraction and shape ratios are linear fractional in each weighing variable.
The residual contribution is a tangent excess of `−y ln(p+(1−p)y)` at bulk area fraction y, evaluated at
the pure area fraction. Its minimum occurs at equality and it increases with interaction loss for the
nonnegative losses checked here. Numerical crossing estimates separately check decreasing drives on a
2 K grid from 280 to 350 K. This grid does not prove uniqueness.

The stability check uses a feature of homologs. Apart from a nonnegative volume term the nonideal
curvature depends only on s, the mean of (n−8)/10. In a tangent direction u, Cauchy–Schwarz bounds
`(ds)² ≤ s(1−s) Σ uᵢ²/xᵢ`. On each of 32 s intervals the code bounds the negative shape and residual
curvatures using the C8 and C18 end-member totals. Over 280–350 K the liquid curvature is at least
0.813 and 0.825 times ideal in Original and Dortmund respectively. This only rules out a split in these
two liquid models. The checks include 120 independent bulk finite differences, 2,160 activity interval
comparisons, 320 full-matrix directions and 1,089 shared-stock checks.

## Before independent measurements

Agree a protocol and codebook with a custodian before reveal. Freeze the concentrations, tolerances,
pressure, number of preparations and cycles, optical and calorimetric criteria, exclusions and calibration.
Retain all raw warming curves, microscopy images, purity, water, solid assignments and thermal histories.
Record digests of the private protocol and codebook independently before taking results. Record the
blinded outcome digest before releasing the codebook. Hashes alone cannot demonstrate this chronology.

[The scorer](../delivery/BD-554/isomer/indicator_readout.py) compares the final crystal and DSC completion
intervals separately, retaining DSC onset. For every cycle and preparation use eight codes, one each
for A, B and direct and pooled 35%, 50% and 65% fills. The two files in the example below show the exact
field names. Each evidence locator identifies a distinct section or trace within a hashed source. Include
purity and water in the assay record and history in the calibration or protocol record. Keep payloads
outside git. This reader checks the two file digests, references and denominators. It does not verify
the referenced source contents, legal rights, independent preparation, endpoints or custody.

Both methods and both preparation routes must support the 35 °C call, at least 3 K to equal parts and
at least 5 K each to B and then A after uncertainty. Touching 35 °C is unresolved. Score the 65% mirror
separately. A mirror success cannot repair a primary miss. Read `stop` even when both numerical tests
meet their targets. Conflicting methods, mixed solids, a second liquid, unresolved states or changes of
order stop interpretation. Missing, duplicate or unexpected specimens and reused traces refuse. No
endpoint comparison here authorizes an optical claim.

## Replay

Use the [isomer source layout](../delivery/BD-554/isomer/REPLAY.md) and local group pages named
`unifac.html` and `dortmund.html`. Inputs are pinned by full SHA-256. The example writes only two new
synthetic files to a fresh SSD folder. Its digests illustrate the CLI. Do not generate custody receipts
from a delivered study itself.

```sh
I=docs/delivery/BD-554/isomer
rch exec -- python3 -IB -Werror "$I/indicator.py" --sources "$PURE"
rch exec -- python3 -IB -Werror "$I/indicator_activity.py" --sources "$PURE" --groups "$GROUPS_DIR"
rch exec -- python3 -IB -Werror "$I/test_indicator.py" --sources "$PURE" --groups "$GROUPS_DIR"
rch exec -- python3 -IB -Werror "$I/test_indicator_readout.py"
demo="$(mktemp -d "$BUILD_SSD/scratch/indicator.XXXXXXXX")"
rch exec -- python3 -IB -Werror "$I/test_indicator_readout.py" --example "$demo"
rch exec -- python3 -IB -Werror "$I/indicator_readout.py" "$demo/synthetic-plan.json" \
  "$demo/synthetic-readings.json" \
  --plan-sha256 4f657b7c89d5c8faa80944933420fad914deded279f89a5de8c9bdf78c6ec6da \
  --observations-sha256 4350808efb34f03babedddf8a7cdbd9fc3bee21cd66ac2d9553d1fc8be0586a1
```

Base `bb1f5d7cd324d79de227794ea8480dc9d1228b70` with local changes. Ideal and group report digest
prefixes `764cc8de4a5c` and `8ade2f3639f9`. The 15 calculator and 13 scorer tests passed. The public
[suite entry](../delivery/BD-554/test_isomer_controls.py) runs the 20 input-free tests and 20 other
isomer controls. No archived observation is represented as a newly measured sample.
