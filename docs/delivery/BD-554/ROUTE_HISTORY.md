# Did both temperature histories reach the same observable endpoint?

This is a proposed comparison for the original 100 g mixture in the existing specimen task
`fc-bd-001-jpuut`. No acquisition, calibration or physical schedule has been approved here.
The example limits and sample times are synthetic. Fix appropriate uncertainty, persistence and
power criteria independently before any real use. Every result is Estimated with no grant.

A persistent carrier crystal, solid solution or unassigned solid also vetoes the single-liquid target.
Use the [phase register](ROUTE_PHASES.md) labels with an independent pattern and microscopy.
The fixed M:T balance calculation cannot infer the composition of these phases.

## Private preparation and masked reading

From this directory use Python 3.11+ and b3sum. Keep both configuration and output private.
The first two commands take the same one-field JSON object on stdin with `nonce` set to a private
random string of 16–128 characters. The holder should retain the first commitment before any readings.
Provide only the masked sheet to the integration reader, withholding the nonce and label map.

```sh
python3 -IB -Werror route_history.py --schedule 281.15 < holder.json
python3 -IB -Werror route_history.py --masked 281.15 < holder.json
python3 -IB -Werror route_history.py --assess 281.15 < observations.json
python3 -IB -Werror route_history.py --example 281.15
python3 -IB -Werror test_route_history.py
```

Start with 281.15 K, then repeat at 285.15 and 293.15 K near 101 kPa. Each schedule contains three
independently prepared blocks of 32 units, randomized within each block. Cross the issued, all-M,
all-T and isolated allocations with both temperature directions, unseeded, sham and the two distinct
[seed challenges](ROUTE_COCRYSTAL.md). Correct the base feed for the seed once. Use the same material
lot and distinct preparation IDs. Each allocation refers to fractions of **carrier**, with the balance
held separately. Match the approach direction and collect at 0, 600, 1800 and 3600 seconds relative
to attaining the bath set point. The times describe the endpoint assay, separate from activation time.

The private `--assess` input contains `nonce` and `panel`. To see a complete synthetic panel call
`example(schedule("281.15", "example-private-key"))`. Use origin `observed` only with actual readings.
Supply the frozen commitment and a record per assigned unit. Preserve IDs, planned base masses as exact
rational strings, starting temperature interval, allocation, seed upper bound and detection bound.
Record simultaneous low and high readings as two strings, with units and difference limits in the schedule.
Use dry recovered crystal after occlusion correction and bound seed carryover by its entire delivered upper
mass. Use a conservative common phase limit covering detection and quantification. Report both phases
by mass, first liquid mole fractions, work residual, recovery, water, T, P and cumulative corrected heat.
Record the assigned carrier fractions, starting temperature bounds and polymorph ID at every hold.
Use `none` for the form only when diffraction finds no crystal. Matching formulas alone are insufficient.
A clear image cannot establish low residual mass. Powder diffraction, microscopy and the independent
liquid-split assay must agree. Keep a failed or censored unit in the panel. Omission invalidates the join.

## Interpretation

The last two fixed holds must agree within the predeclared bounds, including cumulative heat. Compare
endpoint structure and composition across units. Heat between routes may differ even at a common endpoint.
Persistent identified crystal above the seed and detection bounds or a confirmed second liquid rejects the
single-liquid requirement. Carryover alone or disagreement leaves the phase decision unresolved. Absence
within 5 mg is a detection statement only. An observed plateau of any finite length can be metastable.
Use a longer, separately fixed hold and improved sensitivity when a decision depends on that ambiguity.
The synthetic process and local hash do not supply independent custody or authenticate measurements.
