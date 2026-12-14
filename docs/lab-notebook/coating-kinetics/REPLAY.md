# Reversible coating research, 13 December 2026

[Open the interactive study](coating-study.html). Everything here is an estimate. Nothing has been admitted as experimental validation. All target data used in this directory are now exposed. Raw articles and paired outcomes stay under quarantine on the build SSD. Do not include them in version control or publish them with the study.

## Before and after access to experimental outcomes

| Local UTC record | Action | Receipt |
|---|---|---|
| 16:08:09 | Locked six thermal forecasts, seven conversion forecasts and the original 40 design choices before opening the measurement columns | [Plan](protocol.md), [predictions](forecast.json), [hashes](original/freeze.sha256) |
| After first lock | Read the experimental columns and calculated scores | [First scores](scores.json) |
| 16:11:39 | Locked predictions for the second laboratory after the initial studies, before displaying the paired temperatures | [Plan](transfer-plan.md), [predictions](transfer.json), [hashes](original/transfer.sha256) |
| After second lock | Compared paired readings, retained the no-gel outcome and explored failure modes | [Second scores](transfer-score.json) |
| After all reveals | Searched for reversible switching during heating, then added an isothermal hold and two-way heat transport | [Staged calculations](hold.json), [coupled final scenarios](dwell.json) |

Local hashes make the exact files checkable. They do not prove when a human or model first saw anything. Article headings, reagent properties, group ratios, protocol inputs and kinetic constants were used before scoring. Search results were filtered to withhold outcomes. A temperature snippet about higher-functionality systems appeared when checking the protocol in the transfer study. These systems are outside its scored paired series. The same articles could have influenced prior training, and kinetic parameter provenance is not fully independent. Independent testing would require another custodian to withhold outcomes and publish a timestamped commitment or run new experiments after accepting a signed prediction set.

## Data map

- [Belmonte et al. 2024](https://doi.org/10.1016/j.eurpolymj.2024.113045), Table 1, Eq. 20. Apparent epoxy conversion is the first-stage calorimetric fraction at the rheological gel point multiplied by the nominal thiol-to-epoxy group ratio. The paired protocols are 30 °C isothermal and 0.5 °C/min dynamic. The seven formulation means are the scoring units. No purity-corrected or modelled outcomes enter the score.
- [Safaei et al. 2021](https://doi.org/10.3390/polym13152522), Table 1 initial concentrations and Table A1 two-isomer Arrhenius constants as inputs. Table 4 experimental rheometry temperature is the target. The reference instrument used a 1 mm sample, a five-minute 80 °C soak, then 1 K/min to 140 °C. The initial equilibrium at 25 °C is an assumption and the day-old state gives ambiguous threshold crossings. Tables 2–3 were inspected only after scoring, for mechanical context. Nearby inner compositions soften substantially. No modulus, tack or peel result is predicted.
- [Strachota et al. 2019](https://doi.org/10.3390/polym11060930), Table 1 paired thermal sweeps. The F4D2000 functionality estimate, starting group concentrations, mass assumptions and rate choices are in the transfer plan. Ten cooling/heating pairs, plus one qualitative failure. The three equilibrium entries are diagnostic. Matched sample pairs and sweep rates are not independent replicates.
- Earlier literature on [reversible bonding](https://doi.org/10.1039/D0GC02938F) and [coating recovery](https://doi.org/10.3390/coatings9010013) makes a broad novelty claim inappropriate. No patentability determination was made.

## Scientific limits and the specific falsifier

Loss of percolation is solely a network criterion. In the ideal A2/B4 case the threshold is 3 times the product of the two group conversions equal to one. Fractions in sol and gel come from the smallest finite-path probability roots. Mechanical connectivity is represented by independently thinning reacted edges. The loss parameter does not reproduce the structure of real loops or chain ends. Real bonding requires a separate interface model. In particular, the calculated reconnection presupposes continuous contact.

The hold search used 81 nominal inner ratios and 11 temperatures. The 243 sensitivity variants combine three choices each for group ratio, pre-age, two reaction speeds and temperature. Both directions of each reaction change together, leaving equilibrium fixed. These are grid checks and do not give a success probability. The first design search had an 80% equilibrium network-fraction constraint at 40 °C. The later switch search instead sought a delayed reconnection and did not impose a minimum mechanical strength. Its nominal initially connected mass is only 79.7% after a day. The same curve at 5% ineffective links recovers just 12% connected mass by the end of the hold.

A decisive next experiment would use a separately conditioned inner film, multi-frequency rheology and a simultaneous independent conversion probe under the proposed history. Require loss then recovery of connectivity during the hold and subsequent loss on heating. Test the uniform, no-hold and aged controls, and record failures and measurement uncertainty. If isolated specimens fail, stop before trying to manufacture the bilayer. If they pass, compare interfacial shear, tack, recovery and clean release with the same-inventory uniform film.


[Lab notebook guide](../README.md) · [Original file hashes](../sources.tsv)
