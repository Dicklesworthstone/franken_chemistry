# FW-73 · From structure to phase behavior

[The owner's research goal is to derive phase behavior from molecular structures and fundamental physics.](../../../AGENTS.md#memory-ee-eidetic-engine-cli)
No current method has demonstrated the joint accuracy needed to rank close J-A cooling foams and predict recharge.
The next useful test is a cooling scan of the intended capsules.

## Keep three kinds of evidence separate

- **Measured input.** The [foam study](scenario.toml) reports density and conductivity. Its heat capacity comes
  from a different loading. Applying that value to this layer is an assumption.
- **Calibrated comparison.** The [neighbour rule](NEIGHBOUR.md) uses measured homologues. Compare it with Joback
  on the same eligible compounds in BD-114.03 and BD-133. Exclude [exposed structures](exposed_structures.tsv)
  from blind splits in BD-125. Keep the acid misses and the unavailable replays visible.
- **Structure-only prediction.** The gas studies start from molecular graphs, constants and a specified electronic
  and fluid model. No measured phase point enters the forecast. Prior familiarity cannot be excluded.

## Frozen structure-only phase forecasts

The [screen](../BD-554/origin/PROTOCOL.md) requires all three absolute relative errors within the limits below.
The [original comparison](../BD-554/origin/README.md#results-frozen-before-source-lookup) reports signed errors.
Both gases used the same primary model. Neither screen passed.

| Forecast | Critical temperature ≤15% | Critical pressure ≤35% | Boiling at 101325 Pa ≤15% | Result |
|---|---:|---:|---:|---|
| [Nitrogen](../BD-554/origin/frozen/N2/forecast.json) | +35.5% | +48.8% | +40.9% | 0/3 |
| [Hydrogen](../BD-554/origin/frozen/H2/forecast.json) | −13.3% | −5.2% | No eligible reference | 2/3, incomplete |

A later hydrogen boiling comparison cannot fill the missing reference. Heat of vaporization was also too high for
both gases. Pair energies, simulation checks and post-reveal controls cannot rescore these forecasts.

## Accuracy that changes the J-A choice

Use the [fixed scenario, decision table and reversals](ACCURACY.md) and [joint error calculator](decision.html).
The reference melts at 25.69 °C and stores 103.4 J/g on fusion. A ranking requires the entire range for **both**
candidates to stay on one side of the tie after the numerical allowance. Each example below holds the
other quantities fixed. The refined FW-77.02 table resolves a bend the original 1 K spacing missed.

| Decision | What matters in this layer |
|---|---|
| First minute | At +1 K the rival needs about +21 J/g to tie. At +10 J/g the warmer tie is about +0.5 K. |
| 30 minutes | At 26.19 °C and 113.4 J/g the nominal tie is about 0.32 K or 4.14 J/g away. Even ±0.20 K together with ±2 J/g crosses the tie. At 103.4 J/g the peak lies only about 0.24 K above the nominal 90% recharge limit without supercooling. |
| 8 hours | Equal fusion heats tie on the rounded grid from 24 to 32 °C. The ranking remains unresolved. Outside that interval check the full temperature dependence. |
| Overnight recharge | At 103.4 J/g, 90% recharge needs freezing about 1.1 K above room temperature. Include supercooling. At 23.10 °C with none, raising fusion heat from 100 to 150 J/g reverses the decision. |

The study resolves 0.1 K and 3 J/g. A narrower calculated margin calls for measurement or refinement. The recharge
threshold is illustrative. No single molecule's melting point settles the choice yet. Measure melting and freezing
on the same capsule lot, including width, fusion heat and supercooling, then test heat flow on the actual layer.

## Decisions and defaults

- **Stop new lines** once the remaining error is below the relevant decision margin, or two successive refinements
  leave every screened endpoint unchanged. Record the outcome and close the line, including any unresolved miss.
  This proposed default applies only to lines opened after this charter. Running studies finish on their own terms.
- **Keep the goal outside the plan** pending an owner decision to add it by ADR. File a child of FW-73 or a
  related study. Record exposure, prediction and scoring rule before retrieval. Retain misses. Follow
  [NONGOAL-06 and ADR-125](../../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md). All model results remain
  Estimated, off graph, without admission, grants or writes to the measured corpus.
- **Give product work priority.** The owner deferred laboratory work until M0 closes and staged `fchem` runs
  (fc-bd-001-fzq78, comment 2240). There is no reserved research share. By default, use only time left after
  ready product work while M1 remains open. The owner can change the stopping rule, plan status or allocation.
