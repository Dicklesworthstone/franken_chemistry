# Do the coating's original bonds still connect it?

**Estimated, off the native graph, no grants.** A connected body after a heat pulse can contain almost
no surviving network from before the pulse. I would drop the earlier design as a strength-retention
lead. It remains a useful test of repeated gel transitions. No novel substance, recovery of mechanical
strength, peel performance or experimental validation was established.

## What changed

The reference now follows the first break of each bond
population in every cell and channel. The original and replacement populations share the same
thermal and chemical history. The network model is an ideal, randomly branching tree. It counts
junctions and effective and phantom strands. The lowest relative count compares each cell with
its own state at a chosen plate knot. Re-formation can restore current strands. It cannot restore the
subset that never broke. Surviving bonds need not make a spanning network. This is a diagnostic,
not a constitutive model of memory, force recovery or fracture.

The optional frozen shear calculation needs a matching homogeneous dry scope, independently supplied
density, measured Tg band, method, declared conversion coverage and a positive margin. The candidate
lacks those measurements. No candidate modulus was calculated. The implementation checks input
declarations and cannot establish their provenance.

## Same 110 g inventory, different interpretation

I replayed the [earlier hypothetical DPBM–FD400 split](../reversible-coating/RESULTS.md) with
[Safaei et al., Table A1](https://www.mdpi.com/2073-4360/13/15/2522) kinetic parameters, assumed
equivalent masses and thermal properties. The chemistry is spatially confined, heat is conducted and
plates follow ideal temperature programs. No measured transport, migration or contact model was added.

For the 20% skin with 0.520 maleimide/furan site ratio, one day of aging and zero ineffective bonds,
the 30-cell solve under the original long program gave the following. Times run from heating start.
The loss ranges span the earliest lower grid time and latest upper grid time across the layer at
0.5 s maximum step. The step study is in [proof.txt](proof.txt).

| Layer | Loss of network made of unbroken bonds | Current transitions over full program | Current strands at 2,952 s | Continuous strands at 2,952 s |
|---|---:|---:|---:|---:|
| Skin | 300.0–301.5 s | 3 | 0.0281 mol/kg | 0 |
| Body | 393.0–395.5 s | 0 | 0.2383 mol/kg | 0 |

The body therefore loses its continuously connected subnetwork while staying above the ordinary
connectivity threshold. The local intervals indicate numerical resolution only. The absence of
percolation of old bonds does not imply all old bonds have broken or all stress has relaxed.

## Short pulse and recovery

After reviewing the original simulations I tried ending the 88 °C dwell at 358 s, followed by a
10 s plate ramp to 25 °C. The count below requires all cells initially connected, no active skin
strands at 358 s, a reconnected skin at observation, and surviving strands in every body cell.
Each set of 20 combines four ineffective fractions (0, 5, 6 and 7%) with the nominal masses and four
coherent ratio extremes at ±0.25 g. The witnesses cover the ratio extrema only. The results share
parameters and are neither independent experiments nor estimated probabilities.

| Skin ratio | Age | After 5 min | After 2 h | After 8 h |
|---|---:|---:|---:|---:|
| 0.474 | 1 day | 1/20 | 13/20 | 5/20 |
| 0.520 | 1 day | 0/20 | 11/20 | 1/20 |
| 0.474 | 7 days | 0/20 | 14/20 | 16/20 |
| 0.520 | 7 days | 0/20 | 13/20 | 13/20 |

The pooled controls never met the joint criterion. At one day, the five-minute counts agree for
15, 30 and 45 cells. The longer recovery counts agree for 15 and 30. For the 13 apparent successes
at 0.474, one day and two hours, even the strongest retained just 1.13% of initial effective strands
in its weakest body cell. Counts arbitrarily close to zero make a poor design target.
[Pulse runs](pulse.json) · [Recovery runs](rest.json) · [Full histories summarized](comparison.json)

## Follow-up with stronger requirements

I chose illustrative thresholds after the pulse comparison. After two hours the weakest body cell
must retain at least 10% of its original effective strands through unbroken bonds, and the weakest
skin cell must recover at least 50% of its starting amount including new bonds. These are relative
topology thresholds with no validated relation to load. Initial connectivity and skin interruption
remain required. All formulations use the same inventory. No kinetic parameters were fitted.

| Nominal screen | Layered cases | Interrupted | Also kept 10% | Best skin recovery among those | Passed both |
|---|---:|---:|---:|---:|---:|
| 36 mass split, ratio and timing combinations × 4 fractions | 144 | 132 | 54 | 16.0% | 0 |
| 48 follow-up recovery programs × 4 fractions | 192 | 180 | 31 | 46.1% | 0 |

The second search used four selected starting programs and a mix of warm and asymmetric boundary
temperatures for three durations. Its best skin percentage uses a different subset of designs.
Neither screen produced a winner. The first tie-break chose the best worst-case body retention at
30% skin, 0.435 and 280 s even though some skins stayed connected. The follow-up ranked the joint
shortfall, selecting 30%, 0.450 and 300 s, with 55/5 °C front/rear plates for one hour. Including
the four weighing witnesses, both selected settings failed all 20 scenarios at each of the 20- and
40-cell one-day checks and the 20-cell seven-day check. Nominal screens used 10 cells. Matching
pooled runs are retained. These failures do not rule out other chemistry or other histories.
[Split screen](redistribute.json) · [Split follow-up](checksplit.json) · [Warm screen](warm.json) · [Warm follow-up](checkwarm.json)

## Published tensile results as a retrospective check

I used [Terryn et al., Tables 2–7](https://doi.org/10.1021/acs.macromol.2c00434). The eight
formulations and labels had been seen. This is a ranking diagnostic using their reported Young's
modulus at 25 °C. It is separate from the earlier masked gel-temperature study. I excluded FD400
from the comparison because it failed a 20 K margin above the upper reported glass transition.
The second blend has conflicting glass transitions in Tables 3 and 5. Using the higher value leaves
it eligible either way. The simulation uses reported initial site concentrations, simplified dry binary
mixtures, transferred kinetics, and an assumed age. Solvent casting, residual inhibitor, density variation,
actual conversion during testing, finite rate and viscoelasticity are unresolved. No measured Tg was
assigned across an unsupported conversion range. No shear-to-tensile conversion was used.

| Seven systems, seven assumed days | Spearman rank correlation | Correct / tied / reversed pairs |
|---|---:|---:|
| Limiting site concentration | 0.955 | 19 / 1 / 1 |
| Modeled adducts | 0.883 | 18 / 1 / 2 |
| Gel mass fraction | 0.143 | 13 / 0 / 8 |
| Effective strands | 0.750 | 17 / 0 / 4 |
| Phantom strands | 0.464 | 14 / 0 / 7 |

At one assumed day the effective-strand rank correlation falls to 0.536. Keep the simple inventory
baseline. The [scores](ranks.txt) show no advantage over it here. The 21 pairs share
seven formulations. They cannot support 21 independent inferences.

**Most useful physical test.** Compare the split and mixed materials with the same history. Record
through-thickness temperature, time-resolved conversion, small-strain relaxation under a fixed strain
and recovery after unloading. Use matched Tg and rate sweeps. A renewed gel signal with little stress
retention would distinguish the two accounts. Peel and tack require their own direct endpoints.

## Evidence

The local review revision is `c8b38562d0807a6b0e4b7e591e7226239bc2de6f`. Its test log
has 99 passes including 29 reversible tests. All 1,712 scenario rows including paired controls
replayed byte for byte, with a maximum energy residual under 1.3 × 10⁻⁹ J/m². Ranks and the earlier
post-review temperature predictions also matched exactly. The original masked digest was checked
separately. The [earlier report](../reversible-coating/RESULTS.md) explains why it differs in the last
bits from the reviewed output. No new masking is claimed.

Edge sweep used seed 55413. One near-saturated hot ramp of 48 refused at a 5 s step
because the apparent surviving inventory exceeded the total by 1.32 × 10⁻⁸ mol/kg. With 0.10 and
0.05 s steps it converged. A separate check of 225 functionality pairs caught two false critical
positives. Both were corrected.

Reference implementation and examples

[Lab notebook guide](../README.md) · [Original file hashes](../sources.tsv)
