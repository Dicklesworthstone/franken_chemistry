# Does the same final state support a heat comparison?

Use the private [clearing inputs](CLEARING.md#replay). Set CALC to the absolute path of this directory.
The holder keeps the key and all records private. This comparison uses the existing specimen design
`fc-bd-001-jpuut`. No real experiments or independent unmasking occurred. All results are Estimated.

```sh
python3 -IB -Werror "$CALC/test_route_endpoint.py"
python3 -IB -Werror "$CALC/route_endpoint.py" --example 281.15 0.01
python3 -IB -Werror "$CALC/route_endpoint.py" --lock 281.15 0.01 < holder.json
python3 -IB -Werror "$CALC/route_endpoint.py" --assess 281.15 0.01 < assay.json
python3 -IB -Werror "$CALC/route_endpoint.py" --heat 281.15 0.01 < assay-and-heat.json
```

The holder uses the same private nonce as the [schedule](ROUTE_HISTORY.md). Save the lock before
observations. It binds the binary support digest, schedule, sensitivity, limits and analysis source.
This is a local reproducibility check. It cannot witness timing or authenticate a release.

Supply `nonce` and `panel` to assess. A panel contains the lock, the complete history panel and
`initial` keyed by the very same units. The Python function `example(packet, plan, dx)` shows the
input layout using fabricated readings. Each starting assay supplies total M, T and C intervals in grams,
carrier liquid identity, the pure crystal identity and polymorph per bed and a saturation mole fraction
interval in each wet bed. A dry bed requires a null liquid assay. The illustration fixes charge and
saturation difference limits at 0.01 g and 0.001 mole fraction before analysis. It assumes exact carrier
fractions and applies each upper seed debit to the base feed. Replace the protocol prospectively if
these assumptions or tolerances do not describe the apparatus.

The program independently rebuilds the [binary support](ROUTE_SUPPORT.md), checks excess reserves,
matches wet assays and dry forms, compares recovery to charged mass and bounds first-liquid composition
by stoichiometric closure. An identified crystal removes its own species in the stated proportions.
For undetected solid and second liquid, the upper masses can be distributed arbitrarily among M, T
and C. Bound every dry mole fraction over zero removal and the three pure-component removals.
These vertices suffice because both numerator and positive denominator are affine in the masses.
If the trace could exhaust a species, require a separate assay. Two resolved liquids require both
compositions. Each discrepancy identifies the affected unit or set of histories.
Overlapping intervals alone cannot establish equivalence. The full worst difference must meet the
predeclared margin. Agreement at finite holds leaves slow metastability possible.

The heat and device decisions differ. A persistent common 3:2 crystal rejects the single-liquid
requirement yet may allow the common endpoint enthalpy to cancel. The `--heat` mode also takes
`controls`, a [terminal panel](ROUTE_ALLOCATION.md) on all three vertices. It checks cohort class,
bath, stress and forms, and refuses the issued interpolation if the endpoint comparison failed.
The supplied control values still need independent work-corrected calorimetry. Use the seed challenges
to test phase history, never as substitute heat readings from the original unseeded preparations.

## Predict from matched power traces

Use `--traces` in place of `--heat` with an additional `traces` object keyed by the 18 unseeded
vertex units. Supply one [trace](ROUTE_TRACE.md) per device ID, including its own unique matched blank.
Require the same apparatus identity and terminal cutoff across the controls and held device.
The combined inactive-mass interval must span at most 0.01 g in this rehearsal. Preserve the
exact integrated fractions through interpolation, including long numerator and denominator pairs.
Align the integral from activation to
the final fixed assay, with activation at or before the first hold. The cutoff must cover at least
3600 s. Use a common heat origin and the same residual work correction for the two readings.
The integrated corrected heat, work and active mass must each intersect their assay intervals.
These are necessary consistency checks. Instrument synchronization and common calibration remain
external assumptions. Use the same control template, omitting
`q_J_g` and `error_J_g` on all three anchors and setting `gain_bound` to "0" because calibration is
already bounded at integration. Any remaining surface or work allowance must cover separate residual
effects only. The trace combination takes the hull of all six terminal ΔH/g intervals for each
vertex, then applies the same common-state test and predicts the issued split. This conservative
envelope contains the observed combinations under the input bounds. It gives no population coverage.
The history screen includes issued specimens, so the comparison is post-selection even though the
integrator rejects issued power traces. A blind test requires a separate cohort and independent custody.
