# Could a mixed crystal defeat the single-liquid endpoint?

The [binary diffraction lead](https://doi.org/10.1021/acs.cgd.1c00306) motivates two challenges,
3 L-menthol to 2 thymol and 1 to 3. The [earlier clearing study](CLEARING.md) is exposed history.
The two selected liquidus predictions passed, but the wider ideal model missed its gate. No ternary
phase, nucleation rate or usable cooling follows from either result. Forecast locks stay unchanged.

Run from the checkout with Python 3.11+ and `b3sum`. The first command checks the archived recipe hashes,
then prints the design, a synthetic energy comparison and the refusal for the physical endpoint.

```sh
python3 -IB -Werror docs/delivery/BD-554/route_cocrystal.py
python3 -IB -Werror docs/delivery/BD-554/test_route_cocrystal.py
```

## Dose and resolve the arms

Use M, T and C for L-menthol, thymol and 1-decanol. Divide grams by 156.269, 150.221 and
158.285 g/mol, respectively. Normalize the moles to obtain the bulk ternary coordinates
`(x_M,x_T,z)`, with `z=x_C` and `r=x_M/(x_M+x_T)`. For each designed arm set
`x=((1−z)r,(1−z)(1−r),z)` at z = 0.12620818. Multiply each mole fraction by its formula mass,
then scale to 100 g. The original keeps the issued milligrams, including 1.588 g C with M and
11.358 g C with T before pooling. Its actual command gives z ≈ 0.12620817994.

| Arm | M g | T g | C g |
|---|---:|---:|---:|
| Original low arm, r ≈ 0.580999 | 51.4120 | 35.6420 | 12.9460 |
| Optional 0.58 | 51.3254 | 35.7282 | 12.9464 |
| 0.60 | 53.0589 | 34.0036 | 12.9376 |
| 0.62 | 54.7900 | 32.2813 | 12.9287 |
| Separate 0.25 sentinel | 22.3759 | 64.5297 | 13.0944 |

The displayed 0.60 row adds to 100.0001 g. Use the exact rational `total_g` for design. For a seeded arm,
`seeded_feed_g` subtracts the M and T masses in an illustrative 0.010 g of dry stoichiometric seed.
The seed contributes one shared extent `s/(aM+bT)` in moles of formula units for seed mass s and
molar masses M,T. Add it back exactly once. The 1:3 sentinel remains in the design. If infeasible,
record the exclusion reason and retain 1:3 as unresolved.

Pass one private JSON object to `route_cocrystal.py --weighed` on stdin. This synthetic example
shows the format before and after accounting for a dry 3:2 seed.

```json
{
  "origin": "synthetic",
  "support": "simultaneous_box",
  "arms": {
    "original": {
      "menthol": "L-menthol",
      "control": {"formula":"3:2","menthol":"L-menthol","dry_pxrd_confirmed":true},
      "feed_g": [
        ["51.406","0.001","0.9999","1"],
        ["35.638","0.001","0.9999","1"],
        ["12.946","0.001","0.9999","1"],
        ["0.010","0.0001","0.9999","1"]
      ]
    }
  }
}
```

Use `origin` of `weighed` for corrected weighing records. Supply one or more of `original`, `0.58`,
`0.60`, `0.62`, `0.25` per panel. For `"control":"unseeded"` or `"control":"sham"`, omit the
fourth reading. Each M,T,C,seed entry contains grams, absolute error radius in grams and low and
high active mass fractions as decimal or rational strings. Bound all errors simultaneously.
The dry seed declaration requires powder diffraction and a separate solvent check. Exclude trapped
liquid, unidentified enantiomers or impurities contributing other active components until resolved.

The report preserves each input, gross mass interval and assay-corrected active mass and mole fraction
bounds. Each coordinate is a ratio of affine expressions with positive denominator in the active masses.
Extrema occur at corners of the box, including the **same** seed mass in M and T. A screen for the exact
design also requires one realization to match all active doses and 100 g gross together. Since the active
targets add to 100 g, every positive feed must allow unit assay. Intersect the allowed seed masses with
the ranges required by the M and T deficits and check C separately. A mismatch preserves the measured
bounds and rules out an exact match under the supplied box. A possible match still requires independent
checks of assay and calibration. Bulk coordinates cannot substitute for measured liquid compositions.

Keep the original as the low arm. Without resolved support, coalesce the optional 0.58 design with it.
Preserve every weighing separately. For like controls, `separate_r_only` means the extra arm's upper
r lies strictly below the original's lower r. Equality counts as overlap. With exact C, unit assays,
no seed and common absolute error radius d on each solute, first contact occurs when
`(M_h−d)/(T_h+d) = (M_l+d)/(T_l−d)`. The molar mass factors cancel. Using the higher original
and lower 0.58 masses in grams gives `d=(M_h T_l−M_l T_h)/(M_h+T_h+M_l+T_l)` ≈ 0.04318969 g.
At ±43 mg the arms resolve. At ±44 mg they overlap. This says nothing about phase resolution.

## Discriminants for the phase register (.30)

Under the ideal liquid assumption, the product `x_M^a x_T^b` at fixed z peaks at r = a/(a+b).
Look for distinct powder patterns and changes in liquid assay around 0.60 and at 0.25. Activity
coefficients, solid solutions or liquid splitting can invalidate the simple pattern.

For each formula, `margin` compares `g_s − a μ_M − b μ_T` in J per mol formula. Both cards require
the same temperature, 101 kPa, L-menthol identity and pure-liquid component zeros at that state.
Multiply J per mol constituent by a+b once. Subtract upper liquid bounds from lower solid bounds
for the lower margin, and conversely for the upper margin. A wholly negative margin favors precipitation.
In the synthetic witness both pure margins are [8,12], while 3:2 gives [−16,−4] and 1:3 gives [−5,5].
Keep both forms, pure polymorphs, solid solutions, carrier phases and possible liquid splits under review.
A missing energy or an interval touching zero leaves the sign unresolved.

## Masked history request (.10)

Ask the independent custodian of `fc-bd-001-jpuut` for fresh randomized blocks approaching
281.15 K (8 °C) from above and below near 101 kPa, then the same comparisons at 285.15 and
293.15 K. Match inventory, lot, hardware, handling and fixed observation times. Mask the reader to
composition, history and treatment. Compare unseeded, sham (identical transfer without crystals),
and separately diffraction-confirmed 3:2 and 1:3 seeds. Keep the allocation key private.

Before reveal, fix hold times, replicate and persistence criteria, matrix-specific detection and
quantification limits using blanks and spike recovery. Track powder diffraction, microscopy, liquid
composition, water, dry solid mass, recovery and calorimetry together. Positive q denotes heat absorbed
in J/g active fill. Correct for occluded liquid and bound maximum surviving seed including weighing,
assay and recovery error. Require the lower bound on recovered dry crystal to exceed this upper bound
and the quantification limit for net growth.

At 8 °C a reproducible persistent second phase independently resolved above detection and seed carryover
rejects the single-liquid endpoint for that arm and history, even if heat plateaus agree. A seed-only
signal, censored growth, inconsistent histories or insufficient recovery leaves equilibrium unresolved.
Retain both candidates, improve detection and recovery and repeat with longer predeclared holds.

Keep inputs, output, refusal and source hashes, private specimen links and elapsed time and peak memory
from `/usr/bin/time -l` (macOS) together outside Git. Only a design, conditional calculations and synthetic
checks are provided here. All results are Estimated with `admitted=false` and `grants=[]`.
