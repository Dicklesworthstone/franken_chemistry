# Heat contrast without preparing the final mixture

Use the [four-reading feasibility test](ROUTE_HEADSPACE.md) first. This calculator
uses the [fixed-inventory derivation](../../../planning/idea_wizard/COOLING_ROUTE_PHYSICS.md)
on two equilibrium paths at the same pressure. Let u = 1/T. For a pair A,B of starting
beds, define r as carrier fugacity over A divided by carrier fugacity over B.

```text
mean(q_B − q_A) = n_C R ln(r_cold/r_warm) / [m (u_cold − u_warm)]
```

Positive q means heat absorbed per gram of active charge. M and T denote all the
carrier in the menthol and thymol beds respectively. C denotes isolated liquid carrier.
The initial enthalpy enters heat with a minus sign. Reversing the pair reverses the
answer. Use **the whole equilibrium bed at fixed total inventory**. Its saturated
liquid composition and crystal fraction can change. Averaging is uniform in reciprocal
kelvin. The result cannot supply a point heat, device rate or an absolute anchor.

Run `python3 -IB -Werror route_window.py` in this directory. Supply private JSON
on standard input as in `test_route_window.nonideal()`. Save the forecast before
submitting `request`, `commitment` and the separate thermal `release`.

* The charged grams must match the issued formulation. Each event requires its own
  independent assay matching the specimen, arm, phase, form, K and P_Pa for that event.
  Require closed inventory, bounded vapor corrections,
  identical dry forms and no reaction. The upper solute mole fraction must leave
  excess crystal even if all the carrier enters that bed. Pure C has a separate
  liquid-state check only when used. The supplied path declarations remain assumptions.
* The final enthalpy cancels if both routes would reach the same final state with
  differential work corrected. No pooled specimen is required for this contrast.
  Reject histories that splice different branches. A kink in continuous G/T permits
  a jump in enthalpy. Record it in decreasing K order. Use separate one-sided limits
  in the adjacent intervals. No additional latent peak enters this average.
* Compare independent calorimetry using one thermal segment per interval, signed
  endpoint bands in J/g active and a nonnegative bound on the difference from linear
  interpolation in u. The segment means are weighted by their reciprocal-temperature
  spans. Require both overlap and a residual strictly inside the frozen error budget.
  Missing observations or unresolved gas precision send the experiment to matched
  preparation calorimetry. The physical comparison is pending.

## Check the arithmetic

Run `python3 -IB -Werror test_route_window.py` without study data. A synthetic
nonideal log ratio is quadratic in normalized u with a kink at 285.15 K. Integrating
its piecewise linear heat closes the endpoint prediction within 10⁻⁸ J/g.
With the [private fusion inputs](CLEARING.md#replay), run the script by absolute
path with `--ideal` from the private input directory. For the exposed ideal example
the endpoint formula gives +4.90054023 J/g. Simpson integration of dissolution heat
with 2,048 intervals gives the same value. Neither exercise tests the ideal model
against an independent experiment.
