# Can a first-minute gain survive all the controls?

This calculator designs a fixed comparison of corrected heat per gram of **whole device**. Every
result is Estimated. A real application load, independent pilot and real confirmation are pending.
With no load the output gives a sample-size sensitivity curve and refuses allocation and analysis.

## Rehearse with synthetic inputs

Run in this directory. The last command prints only the opaque operator sheet. In an actual run
keep the request, the normal output (including the key) and the release under separate custody.
Only the masked order and a previously witnessed commitment belong with a blinded reader.

```sh
python3 -IB -Werror test_route_power.py
# Use a previously prepared private JSON request based on fixture.pilot().
python3 -IB route_power.py --masked < power-pilot.json
```

For a complete synthetic demonstration in Python use

```python
import test_route_power as fixture
import route_power as p
request = fixture.pilot()
frozen = p.plan(request)
for gain in ("0.31", "0.60"):
    result = p.analyze(request, frozen["commitment"], fixture.release(frozen, gain))
    print(gain, result["all_clear"], result["comparisons"]["281.15/issued"])
```

Here the linear 1 to 3 W load integrates to 120 J. Requiring 10% of that load on a 120 g reference
sets the *example* gain at 0.1 J/g. For 32 pilot blocks, risk 0.05, target power 0.8 and alternative
headroom 0.5 J/g, the result is 12 required complete blocks and 14 scheduled at 10% attrition.
At most one whole block can be lost under the separate attrition cap. With all 14 complete, a
0.31 J/g difference clears a single comparison under the same bound but misses the simultaneous
threshold. A 0.60 J/g difference clears all 24 tests. Neither value comes from an experiment.

The [three-bath decision](ROUTE_SELECTION.md) also tests the robust milligram allocation
as a seventh competitor. Its pilot requires the extra readings. Its 27 tests form a new
family with their own variance bounds, multiplicity adjustment and locked assignments.

## Freeze the design

Use the fixture as the JSON schema. The CLI accepts a request, or an object containing `request`,
`commitment` and `release` for analysis. Use exact numeric strings with at most 32 characters, at most
256 pilot and 512 reserved blocks, and at most 4 MiB on stdin. Set origin to `synthetic` for exercises.
For a real pilot, use `pilot` and bind `protocol_sha256` to the independent protocol for the chosen
candidate, controls, loads, sensors, blank corrections, masses, timing and exclusion rules. Use an
unpredictable private nonce. A digest alone cannot establish custody, randomness or independence.

* Integrate the nonnegative piecewise linear load on 0–60 s. Give the source, reference device grams
  and minimum required fraction of that load. The headroom is the design alternative above **each**
  applicable minimum. It is separate from the minimum gain. A null load leaves utility unresolved.
* Use one preparation, lot and instrument per complete block, unique lots and preparations across
  pilot and confirmation. Do not count repeated readings as new blocks. Reserve the actual identities
  before starting. Follow the sorted code order within each block, randomized by hashing the nonce,
  block and assignment. Keep every scheduled ID through the single final analysis.
* For each bath and arm supply `[corrected_60s_J, whole_device_g]` after independent matched blank
  correction. Do not use terminal enthalpy, raw pulse area, or active grams. Do not collapse unresolved
  [trace intervals](ROUTE_TRACE.md) to midpoints. This model requires resolved observations with
  residual random error covered by the pilot and no remaining shared systematic error.
* Compare with issued, all M, all T, isolated carrier, dry binary and premixed devices at 281.15,
  285.15 and 293.15 K. Require the load margin on all six comparisons. Also require strictly positive
  absolute corrected uptake and a strictly positive contrast to the actuation-only negative control
  at each bath. Blank subtraction is separate. Retain all baths even when a competitor wins.
* A release maps block codes to their reserved identities and a `readings` map by assignment code,
  or to `lost_before_measurement` for a whole independent loss. Missing arms, censoring and changes
  to reserved identities invalidate the release. Informative loss invalidates the model.

## Bounds and assumptions

Assume independent identically distributed normal block contrasts for each outcome, unchanged from
pilot to confirmation, with arbitrary dependence **within** a block. Compute paired differences before
estimating sample variance. This preserves shared fluctuations. For each of m = 24 outcomes let
U = 4 S² and ν = pilot count − 1. The normal variance identity gives ν S² / σ² distributed as χ²(ν).
Applying Markov's inequality to exp(−χ²) gives

```text
P(U < σ²) ≤ (exp(1/4) / sqrt(3))^ν < (3/4)^ν.
```

Require this bound to be at most min(α, 1−power)/(2m). Zero observed variance leaves precision
unresolved. For the confirmatory sample take k(p) = ceil(log2(1/p)), A = k(α/(2m)) and
B = k((1−power)/(2m)). A normal upper tail at sqrt(2k) is at most exp(−k) ≤ p. For each mean use
a lower bound of mean − sqrt(2 A U / n). The strict decision uses the signed surplus and its exact
square. The displayed lower bound rounds outward to within 10⁻¹² J/g of the exact bound.

Since (sqrt(2A) + sqrt(2B))² ≤ 4(A+B), require at least 4(A+B) max(U) / headroom² complete blocks,
rounded up with a floor of three. Schedule enough to cover the specified losses. Union bounds across
outcomes and variance estimation give conservative error budgets over repetitions of the entire
pilot and confirmation procedure. Power presumes adequate capacity and retention. Selecting pilots
that pass a capacity screen, changing candidates after the pilot, or optional stopping does not carry
a conditional guarantee. No evidence here establishes normality or physical performance.
