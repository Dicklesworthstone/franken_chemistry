# Can a coating lose connectivity twice during a heating cycle?

> Forecast order is asserted for transfer.
> Git history cannot establish that these predictions preceded access to the outcomes.

**Estimated, off-graph, no grants.** The best result is a falsifiable processing hypothesis for a known chemistry.
Neither material novelty, patentability, adhesion, actual separation, recovery of strength nor reuse was established.
No material was synthesized. No raw measurements were added to the project's data stores.

## Candidate

Use the DPBM / furan-functionalized diamine family as a *model*. Split the dry mass 20/80.
The ratio of maleimide to furan sites is 0.520 in the interfacial region and 0.882546 in the body.
The pooled ratio stays 0.80 using assumed site equivalents of 179 and 269 g/mol. The 110 g computational
inventory spans 0.1 m² at 1 mm nominal thickness. The system starts from zero adduct, with 24 h isothermal
aging at 25 °C. The model drives two plates to 88 °C at 15 K/min, holds 45 min, then ramps at 0.75 K/min
to 111 °C and holds 10 min. Heat can flow across the internal interface. Species cannot diffuse across it.

At the first interface cell, estimated time in minutes relative to reaching 88 °C on the 30-cell mesh:

| Fraction ineffective | Loss | Regain | Second loss | Skin gel mass fraction at hold end | Minimum body index |
|---|---:|---:|---:|---:|---:|
| 0 | 2.10 | 9.82 | 74.53 | 0.610 | 1.107 |
| 0.05 | 0.94 | 20.71 | 65.32 | 0.362 | 1.052 |
| 0.06 | 0.79 | 23.89 | 62.87 | 0.297 | 1.041 |
| 0.07 | 0.64 | 27.70 | 59.96 | 0.227 | 1.030 |

The sequence requires continuous contact. Two reversible channels compete for the same free groups.
A temporary drop in adduct inventory can reverse during the dwell. Test this on the isolated skin
first. Measure conversion independently alongside multi-frequency rheometry, with the no-dwell and
same-inventory homogeneous controls. Abandon the proposed mechanism if the depression and recovery
do not appear. Even if they do, conditioning, interdiffusion, tack, damage and peel require separate tests.

The design search screened four ratio choices and four final temperatures. The objective required
loss in every skin cell with an overlapping low interval, return by the dwell end, another loss later,
and a body index above one throughout the sampled run. Among equal counts, prefer the highest minimum
skin gel fraction at dwell end then lower finish temperature. Each set of 20 combines four thinning
assumptions with the command and four attainable whole-batch witnesses. Each uses a common scale between
0.999 and 1.001 and a common offset within ±0.002 g. Individual indications vary by the listed half-width.

| Design | ±0.10 g | Wider stress ±0.25 g |
|---|---:|---:|
| Earlier 0.474 interface, 115 °C | 14/20 | 13/20 |
| Selected 0.520 interface, 111 °C | 20/20 | 19/20 |
| Pooled controls for either | 0/20 | 0/20 |

The larger positive interface ratio at zero thinning lost the second transition at ±0.25 g.
Both verification meshes (15 and 30 cells) agreed. These counts are correlated design scenarios.
The mass ratio endpoints bound neither reaction time nor failure probability. [All cases](robust.json)
include controls and failures. [Earlier sensitivity](sensitivity.json) shows why the composition matters.

## Historical transfer, experimental results masked during prediction

[Terryn et al.](https://doi.org/10.1021/acs.macromol.2c00434) supplied group inputs in Tables 2, 4 and 6.
I used eight distinct combinations. The same tables also show authors' calculated adduct concentrations.
Those calculated values were visible but unused. I masked target temperatures by filtering search results
and paper text before opening the figures. The published rate constants from
[Safaei et al., Table A1](https://www.mdpi.com/2073-4360/13/15/2522) already informed earlier studies.
Their independence from the experimental program is uncertain. A stale Cass index timed out and cannot
exclude prior exposure. Local files and hashes establish a reproducible sequence, without an independent
custodian or proof against model pretraining. These results are now exposed.

[Prespecified criteria](criteria.md) · [Prior predictions](sealed.json) ·
[Hashes](original/freeze.sha256) · [Aggregate scores](scores.txt)

Eight of eight primary predictions crossed in range. The 2 K staircase met the prespecified MAE, worst-error
and rank criteria. **The more elaborate time-dependent model lost to equilibrium on this endpoint.**

| Model | In range | Mean absolute error | Worst error |
|---|---:|---:|---:|
| Coupled primary | 8/8 | 2.10 K | 3.30 K |
| Equilibrium from the same rates | 8/8 | 1.92 K | 3.29 K |
| Continuous ramp | 8/8 | 2.31 K | 3.60 K |
| Supplement staircase | 6/8 | 1.77 K on six only | 3.30 K on six only |
| Constant 105 °C | 8/8 | 8.80 K | 18.40 K |

Primary mean signed error was +0.34 K. The 20% improvement test passed against the constant and failed
against equilibrium. The [paper](https://smartitn.wordpress.com/wp-content/uploads/2024/09/terryn-et-al-2022-structure-property-relationships-of-self-healing-polymer-networks-based-on-reversible-diels-alder.pdf)
describes a 2 K step, a 0.2 K/min ramp and a sweep to 130 °C. [Supplement section 5](https://doi.org/10.1021/acs.macromol.2c00434.s001)
describes 1 K steps ending at 115 °C. This last scenario misses two crossings. The frozen choice
used the main step and range with the supplement's preparation and interstep rate.
Experimental targets were read from figures 9A, 12C and 14B with the numerical 98 and 118 °C assignments
from the text, cross-checked against 9D. Using 9A's conflicting color assignments for the two intermediate
blends gives MAE 2.96 K and worst 4.94 K. The near-tied pair around 111 °C makes exact ordering
unreliable. Rounding all targets to whole kelvin gives Spearman 0.994.

## Reproduction history

[Reviewed predictions](rerun/sealed.json) · [Original solver predictions](sealed.json)

Verification uses frozen-src for the original solver hashes. The initial manifest omitted
the illustrative template and transitively imported liquidus.py. The template matches the earlier CLI output.
The saved pre-reveal solver replayed the entire forecast and scores byte for byte. Post-review knot handling
changed some last bits. Its separate forecast failed the original exact hash as intended. The largest
temperature difference was 1.43 × 10⁻¹⁴ K. The reviewed solver retained all 960 scenario outcomes.
Archive tests passed 86/86. Balance checks covered 69 prior reports.
The earlier 100 cases had 223 matched transitions. That checks arithmetic and wiring.
The physical reversal sequence still needs a real experiment.

[Lab notebook guide](../README.md) · [Original file hashes](../sources.tsv)
