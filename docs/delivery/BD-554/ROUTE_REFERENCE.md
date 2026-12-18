# Absolute heat from an independent isothermal reference

For the 100 g isolated charge at 101 kPa, define positive heat as energy absorbed by
the fill and positive non-PV work as work done on it. The returned quantity is the
constant-pressure enthalpy change between the separate and pooled states.

```text
ΔH(T) = ΔHmix(ref) + ΔHseparate(T→ref) − ΔHpooled(T→ref)
q(T)  = ΔH(T) / 100 g
corrected device uptake = [ΔH(T) − work into fill at T] / 130 g
```

The sign on the pooled scan comes from traversing it backwards. Scan records always run
from colder to warmer. Differencing their cumulative integrals gives either orientation.
A reversed sign in the state sum does not imply that an irreversible process runs in
reverse. The two paths must join the same independently established endpoint states.
The device quantity is conditional on the matched blank and declared work. It concerns
terminal heat only. It cannot decide first-minute performance or uncorrected bath load.

## Reproduce the synthetic example

Run `python3 -IB -Werror docs/delivery/BD-554/test_route_reference.py` from checkout.
The tests create independent state functions, latent steps and a held pulse. The CLI
`route_reference.py` reads one private JSON object from standard input.

1. Use `test_route_reference.cycle()` for the request schema. The three baths plus one
   distinct reference temperature partition the scans. Keep the same component masses,
   formulation, complete recovery, equilibrated states and unique observation IDs.
   The pooled state at each knot must be a single liquid. Register a separate control
   and blank at one specified bath and a common terminal cutoff before opening it.
2. For each scan supply the **total** sensible heat per K of the charge, in J/K.
   One pair of endpoint readings defines each linear span between transitions.
   Provide a separately identified heat in J at every interior transition, with the
   phase on each side. Fusion and solid conversion both require solid material at entry.
   Only fusion can end in a single liquid. This model has no freezing step on heating.
   Transition peaks are excluded from the sensible baseline.
   Integrate by trapezoids and add the signed heat of each transition and the measured
   non-PV work once. Baseline tilt and response lag must already be corrected.
   Activity averages, unresolved peaks and unbounded tails cannot substitute.
3. Each scalar has a central value and signed coefficients of named errors bounded by
   ±1. Reuse a name only for the same error. Each effect propagates through the signed
   sum before taking absolute bounds. The [reference trace](ROUTE_TRACE.md) contributes
   one shared interval to all baths, cancelling exactly in temperature differences.
   Timing, phase identification, mass and the piecewise-linear model are assumptions
   outside these bounds. A request may describe observations or synthetic fixtures.
   Never mix their origins or store restricted records in Git.
4. Save the response before comparison. It includes the forecast, signed path terms,
   work, uncertainty, state IDs, source hashes, commitment and a pending direct control.
   To compare, send the same `request`, saved `commitment` and independent `release`.
   Require zero inside the direct-minus-predicted interval with width at most 0.05 J/g
   active. A digest cannot establish the timing of the release or authenticate a study.

With 300 ± 1 J of reference enthalpy at 303.15 K, the separate scan from 281.15 K adds
180 × 22 + 160 J and the pooled scan adds 200 × 22 J. The predicted enthalpy is 19–21 J.
With no differential work this is 19/130–21/130 J per gram of device. Work of 20 J
makes the sign unresolved. A synthetic 20 J direct pulse closes the cycle while a 10 J
pulse fails. The independent physical comparison remains pending.
