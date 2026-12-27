# Water uptake after a humidity step

A balance shows how much mass a film has gained. Can one diffusivity explain the early rise **and** the late
approach to equilibrium? Start with the weighings. Add the model only if you can justify its assumptions.

From the repository root with the [staged CLI](../../annex/README.md#try-it) on your path, run

```bash
F=annex/fchem-cli/examples/inputs/humidity-step.mass
fchem polymer uptake "$F" --format table
fchem polymer uptake "$F" --fit --format json
```

The [file](../../annex/fchem-cli/examples/inputs/humidity-step.mass) is synthetic. A film on an impermeable
support starts at 0% RH and steps to 75% RH at 298.15 K. Over 56,000 s its mass increases by 3.992997 to
4.006997 mg. The largest absolute rate allowed by the last two pairs is 0.004049 mg per 6,000 s. That
passes the specified limit of 0.000002 mg/s. A slow drift could also pass. The final reading alone cannot
tell you the mass after an infinite hold.

The second call uses an independently stipulated equilibrium mass of 103.995 to 104.005 mg. With the
declared slab model, the compatible diffusivities are near 1 × 10⁻¹² m²/s. The reported interval encloses
all possibilities, including the value used to generate the file. It may include gaps. The endpoints in
`fit.slow` and `fit.fast` give two feasible rates with their associated initial and equilibrium masses.
The reported diffusivity also accounts for the full thickness range.

## Prepare a record

Use one UTF-8 document of at most 64 KiB, starting with `water-vapour-step v1`. Copy the keys and units from
the example. Give each field once, one per line, before the exact header `time_s mass_lo_mg mass_hi_mg`.
Use integers, decimals such as `0.75` or integer ratios such as `3/4`. The reader keeps these quantities
exact and refuses arithmetic it cannot represent. Only `temperature_k` accepts a unit suffix.
Blank lines inside the record are errors. Extra white space after the last reading, including blank lines,
does not change the result. The input fingerprint covers all the original bytes.

| Field | What to supply |
|---|---|
| `origin`, `specimen`, `source` | `synthetic` or `user-supplied`, one film identifier and where the corrected record came from. Keep each value to 1–1,024 bytes. |
| `temperature_k` | A fixed positive temperature in kelvin. Below 200 K, append `K` to confirm, as in `25K`. For 25 °C enter `298.15` or `298.15K`. The reader never converts automatically. |
| `humidity_fraction` | The initial and final RH, in that order. The RH must increase, with both fractions in [0, 1]. |
| `thickness_um`, `exposed_faces` | Lower and upper full thickness in micrometres. Use 1 for an impermeable backing or 2 for equal exposure on both sides. |
| `late_start_s`, `max_abs_rate_mg_s` | A positive observation time starting a window of at least two intervals, and the nonnegative maximum allowed absolute rate. Set these before interpreting the trace. |
| `equilibrium_mg`, `equilibrium_source` | Both or neither. The fit requires a separate equilibrium range strictly above the initial range, and its basis. For example, use an independent long hold with a justified bound on remaining uptake. |
| `model` | Required for the fit. Use the exact declaration below only when the conditions hold. |

```text
model fixed-slab uniform-start constant-surface fick-mutual polymer mass-per-current-volume
```

Supply 4–64 readings in strictly increasing time order, beginning at 0 s. Use positive mass ranges for
the film including water, corrected for holder, blank and balance effects. Include uncertainty in these
ranges, even at time zero. The calculation allows each reading to vary independently within its bounds.
With a common calibration error, this can overstate uncertainty. It cannot enforce that particular
correlation. Times, temperature and humidities are fixed. Check thickness change separately.

Use `-` in place of the file to read standard input. To replay the saved response, use a file and keep
its original bytes. Both forms bind the mass record. A success is an unadmitted `Estimated` result under
the supplied conditions. No water specificity follows from weighing alone.

## What the check means

For each consecutive pair in the late window, form the full interval of mass differences and divide
by the actual elapsed time. Compare the larger absolute endpoint to the limit. Equality passes.
`change_mg` uses the last and first readings even if the rate check fails.

Without `--fit`, the record is still useful if the film is gaining mass too quickly. With it, a failed
rate check gives `FCHEM-PROT-NOT-EQUILIBRATED`. If the record is valid and the fit fails, the JSON
keeps the readings and gives `fit: null`. Missing model or equilibrium information gives
`FCHEM-ID-MISSING-AXIS`. A contradictory trace gives `FCHEM-RUNG-OUT-OF-DOMAIN`. Unresolved slow or fast
limits or exhausted search precision give `FCHEM-CLM-BOUND-UNPROVEN`. A malformed record, incompatible
model declaration or invalid geometry stops before the fit.

For a control, set the limit to `0.00000001`. The file still has the same mass change. It now fails the
rate criterion. For a second control use the original limit and replace the first three readings with

```text
0 99.95 100.05
25 100.189 100.191
100 100.489 100.491
```

Each transient can fit the original rate by itself. They cannot both fit the same initial mass. In this
slab model the uptake by 100 s cannot exceed twice the uptake by 25 s. That would require an initial mass
of at most 2 × 100.191 − 100.489 = 99.893 mg, below the entire allowed range. Repeat the early readings,
check the step time and boundary resistance, and look for swelling or another changing mass.

## How the fit covers all rates

Assume a plane film of fixed thickness, a uniform initial state, a step to constant surface concentration
on each exposed face and no flux through the support or midplane. Only water changes the mass. D is a
positive, constant apparent Fick mutual diffusivity in the polymer frame, on a mass per current volume
basis. With L equal to full thickness divided by face count, k = D/L². For dimensionless time q = kt,
the remaining deficit is the same [finite-slab solution](../../annex/fchem-rung-meso/src/migration/slab.rs)
as for depletion into a sink.

```text
1 − F(q) = (8/π²) Σ_{j=1,3,5,…} exp(−j²π²q/4) / j²
mass(t)  = a + s F(kt)
```

Here a is the initial mass and a + s the equilibrium mass. Every observation uses the same a, s and k.
F increases from 0 toward 1. At early times the image expansion bounds the correction to 2√(q/π).
At later times the positive series includes a bound on the missing tail. The inequality F(4q) ≤ 2F(q)
also follows from the maximum principle. For the same full film, exposing both faces gives F(4q).
The sum of two one-face solutions, one from each side, has the same initial condition and at least the
imposed concentration on each boundary. Its average is 2F(q), an upper bound on the two-face uptake.

Include the initial and independent equilibrium intervals as rows with F = 0 and F = 1. Write [lᵢ, hᵢ]
for the mass interval of row i. A common intercept a requires, for every i < j,

```text
lⱼ − hᵢ ≤ s (Fⱼ − Fᵢ) ≤ hⱼ − lᵢ.
```

For exact fractions these conditions suffice. At a given s the allowed intervals for a overlap pairwise,
so their intersection is nonempty. The solver encloses the fractions across each rate interval and
discards it only when the allowable s ranges cannot intersect. It uses both uptake and the remaining
deficit to avoid losing small differences near saturation. A resolved transient below the equilibrium
range provides a finite upper cutoff only after the minimum predicted mass exceeds that reading there.
Monotonicity then excludes all faster rates. A resolved increase excludes zero.

A candidate midpoint is a witness only if its particular a and a + s lie within their original bounds
and every enclosed predicted transient lies **inside** its measured interval. A failed candidate cannot
exclude the rest of its rate interval. The solver subdivides until all unexcluded rates lie between the
two witnesses, allowing an outward relative margin of 10⁻⁵ at either end plus arithmetic rounding.
It visits at most 4,096 intervals, fewer for long records. It then multiplies by the full range of L²
to obtain D. Holding the mass trace and thickness fixed, two exposed faces divide the inferred D by four.

The [solver tests](../../annex/fchem-rung-meso/tests/uptake.rs) compare with an independent high-precision
spectral sum and two-dimensional clipping of the allowed initial and final masses. The
[CLI tests](../../annex/fchem-cli/tests/polymer_uptake.rs) check changed bytes, invalid units, a refused
joint fit, replay and the published [schema](../../annex/fchem-cli/schemas/polymer-uptake.schema.json).
For a physical check, repeat at another known thickness and test the predicted scaling of time with L².
A good fit alone cannot identify a species or mechanism, establish a sorption isotherm, or supply a
self-diffusion coefficient.
