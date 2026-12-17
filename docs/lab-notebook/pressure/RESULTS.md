# Can two ester blends distinguish three pressures?

> Forecast order is asserted for primary, extra.
> Git history cannot establish that these predictions preceded access to the outcomes.

**Estimated · 13 December 2026 · fc-bd-001-wv2oh**

[Explore the predictions](indicator.html) · [Replay](REPLAY.md) · [Original protocol](PROTOCOL.md) · [Second prediction](extra.md)

A model using only pure-component properties chose two compositions that gave the intended six equilibrium
states when compared with published melting boundaries. Only 7 of 154 eligible pairs cleared our 1 K margin.
The selected pair ranked first by nominal measured margin. Its lead over the runner-up was only 0.40 K,
equal to the reported expanded temperature uncertainty.

**Proposed use.** Read two separate transparent cells while under pressure at 20 °C. Look for crystals in
neither cell, A alone or both. The paper measured melting boundaries by high-pressure microscopy. We
inferred states by comparing those temperatures to the bath. No device, optical contrast, kinetics or
memory after release was tested. Public work already describes
[phase-change pressure indicators](https://patents.google.com/patent/EP3849817A1/en), and
[Carareto et al.](https://doi.org/10.1016/j.fluid.2014.09.007) measured and modelled these mixtures.
We propose a formulation and a test. The esters are known. Priority for the formulation or route is unestablished.

## A common stock for two cells

All compositions below give ethyl myristate, with ethyl palmitate making up the balance. Margin means
the smallest signed distance from the bath to a wrong state over the six targets.

| Selection | A, B in mol% | A, B in mass % | Estimated margin | Experimental comparison |
|---|---|---|---:|---|
| 154 pairs on the published grid | 50.06, 74.89 | 47.467, 72.888 | 3.38 K | 2.35 K, 6/6 correct |
| 28,910 pairs excluding measured compositions | 48, 73 | 45.416, 70.906 | 3.76 K | Untested |

For the second pair, keep one portion of A separate. The mass balance for B is **53.302 parts A and
46.698 parts neat ethyl myristate** per 100 parts B. Compare B against a blend made directly from both pure
components. Both routes have the same predicted equilibrium. A reproducible difference would expose an
effect of preparation history missing from the model. This route involves blending, with no synthesis reaction.

| Pressure at 20 °C | A, B target | Published pair, predicted liquidus °C | New pair, predicted liquidus °C |
|---|---|---|---|
| 0.1 MPa | Liquid, liquid | 15.53, 8.56 | 16.03, 8.20 |
| 40 MPa | Crystals present, liquid | 23.80, 16.62 | 24.34, 16.24 |
| 80 MPa | Crystals present in both | 31.22, 24.19 | 31.78, 23.79 |

Liquidus is the temperature where the last solid disappears on equilibrium heating. The closest measured
boundary was B at 40 MPa. Subtracting 0.4 K for temperature uncertainty leaves 1.95 K. This sensitivity
check leaves out pressure, composition, equilibration and visibility errors. At the two additional pressures
we got 3/4 signs right. For A at 20 MPa the predicted boundary was 0.33 K below the bath and the measured
one was 0.15 K above, inside the uncertainty. In the new pair the estimated crystal mass fractions at
40 MPa are 24.6% and 0%. No fraction measurements were available for this comparison.

### Controls and sensitivity

- The frozen rule maximized the worst signed margin, then the sum. Five pairs still cleared 1 K after
  subtracting 0.4 K. A repeated blend cannot give opposite middle states. The best pure pair missed by
  4.45 K. Allowing different binary systems chose the same pair.
- Applying the rule to alternative forecasts after reveal, weighted pure melting points chose a pair
  ranked 49th with 4/6 correct. The first-order log approximation chose the sixth-ranked pair with 6/6
  and 1.05 K margin. Ignoring pressure dependence chose the 73rd-ranked pair with 4/6.
- **Do not assume the new pair is better.** Post-reveal interpolation between measured neighbors gives
  only 1.87 K margin versus 3.76 K predicted. Interpolation near a branch change can itself fail.
  The disagreement identifies B at 40 MPa as the critical measurement.
- In the model the new pair retained 2.74 K over 16 corners of ±0.1 mass part on each of the four stock
  and enrichment inputs plus ±1 K bath error. An independent ±1 mole percentage point grid in each cell
  at 0.1 point spacing plus ±1 K retained 2.56 K. Both are post-reveal scenarios excluding model error.

## What did the predicting?

We ran the Python [liquidus](../../delivery/BD-554/liquidus.py) and
[phase-fraction](../../delivery/BD-554/melt_window.py) references outside the Rust execution graph.
For an ideal liquid with pure mutually insoluble crystals and constant molar fusion enthalpy,

    1 / T_i = 1 / Tm_i(P) − R ln(x_i) / ΔHfus_i
    liquidus = max_i T_i

The most restrictive saturation condition determines the first solid. At an ideal eutectic the saturation
fractions sum to one. We checked bisection against the closed form. No mixture parameters were fitted.
The model uses **measured** pure melting temperatures and fusion enthalpies. The pressure paper supplied
pure melting points at each pressure. The ambient ternary study borrowed pure inputs from the pressure
study by molecular identifier. The decane study borrowed one missing pure fusion enthalpy the same way.

## Six retrospective temperature holdouts

The [frozen rule](PROTOCOL.md) required mean absolute error (MAE) ≤3 K and at least 25% lower MAE
than a mole-weighted average of pure melting points, separately for each paper. The log control
is the first-order expansion of each solid branch in ln(x). All errors are in K.

| ThermoML experiment | Rows | Model | Weighted pure | Log control | Within 3 K | Rule |
|---|---:|---:|---:|---:|---:|---|
| [Esters under pressure](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.09.007.html) | 115 | 1.38 | 4.07 | 1.76 | 102 | Pass |
| [Ambient esters](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2013.10.024.html) | 63 | 0.96 | 3.41 | 0.84 | 58 | Pass |
| [Decane and esters](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2016.01.044.html) | 29 | 2.01 | 10.38 | 2.62 | 24 | Pass |
| [Dodecylcyclohexane and esters](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2015.09.038.html) | 36 | 1.32 | 3.09 | 1.51 | 33 | Pass |
| [Sugar alcohols](https://trc.nist.gov/ThermoML/10.1016/j.tca.2015.12.010.html) | 286 | 3.14 | 13.73 | 3.35 | 168 | Fail |
| [Octadecane and fatty acids](https://trc.nist.gov/ThermoML/10.1016/j.jct.2016.05.008.html) | 26 | 3.02 | 3.41 | 3.76 | 14 | Fail |
| Interior liquidus rows | 555 | 2.34 | 9.21 | 2.60 | 399 | 4/6 papers |

The other 20 targets were eutectic temperatures. MAE was 2.01 K versus 4.39 K for the lower pure melting
point, with 14/20 within 3 K. Sugar alcohols failed at 3.024 K. Three other papers passed. We excluded
63 pure endpoints and one triple point as planned. Methods, repeated temperatures and systems overlap.

- The 36 true ternary rows had MAE 1.36 K with a worst miss of 7.21 K. The log control did better at
  1.11 K. The sugar study had a 17.10 K error. Simple crystals cannot express all the
  [reported ester polymorphism and peritectic behavior](https://doi.org/10.1016/j.fluid.2013.10.024).
- For shifts from 0.1 MPa the model got 92/92 signs right and MAE 0.70 K versus 10.36 K assuming no
  change. Weighted pure points did **better** on shifts at 0.51 K. Using ambient pure inputs throughout
  gave absolute temperature MAE 9.02 K on the 115 rows. The pure measurements supply much of the effect.
- Some phase identifiers were visible during schema inspection. The 499/509 agreement with available
  single-crystal labels is a diagnostic only.

## A harder test before looking up the paper

The [second protocol](extra.md) singled out erythritol and xylitol, missing as a binary from the six-paper
trial. We froze ten sugar-alcohol curves before searching for this pair and scored the named pair against
the first eligible experimental study. Other curves are unscored. The model predicted a eutectic at
**84.92 °C and 29.86 mol% erythritol**. [Gunasekara et al.](https://doi.org/10.1016/j.solmat.2017.08.005)
reported **77 °C and 25–30 mol%**. The composition falls inside the range. The **+7.92 K** error fails
the 3 K rule despite improving on the lower pure melting point by more than 25%.

The same curve gave approximately **1.35 K MAE** against all 15 interior liquidus markers in
[Figure 8](https://www.diva-portal.org/smash/get/diva2:1135689/FULLTEXT01.pdf#page=23).
We read marker centers from the authors' selected averages over melt cycles 2–4. At 0.22 K/pixel,
the largest apparent miss of about 3 K is too close to classify confidently. A model can predict when
melting *finishes* yet miss when eutectic melting *begins*. The study reports partial solid miscibility
and cycle dependence. This test cannot identify a unique cause.

## Limits and next experiment

A separate program read full files and masked the mixture temperatures. The analyst could access both
directories. Pure measurements, identifiers, pressure, sampling grid, method, grouping and some phase
metadata were visible. No target temperatures were used to select or tune the model. Prior exposure to
public literature, common investigators and shared inputs limit independence. The second search began
after freezing the curves. Local hashes establish byte identity. There was no independent custodian.
All seven sources are now exposed.

Have an independent laboratory code the samples and hold readings until the predictions, observation
times, optical thresholds and treatment of ambiguous readings are frozen. Include pure and identical-cell
controls, the earlier pair and directly mixed B. Compare independent batches and both directions of pressure
change at 20 °C. Record the full temperature history. Measure last-solid boundaries separately from the optical
readout. Reject the new phase design for any wrong sign or margin ≤1 K. Reject the indicator if blinded
readers cannot distinguish the three states reproducibly even if equilibrium passes. Count ambiguous
and noncrystallizing runs. Preserve failures without substituting new ratios.

No scientific admission, priority claim or measured-corpus update follows from this run.

## Independent replication

A separate agent recomputed the primary scored test from the frozen protocol and the six source documents,
without the original programs or these results (FW-61.05, 17 December 2026). All 57 compared values agree:
row counts, errors, controls and verdicts for every paper, the eutectics, the 0.1 MPa ablation and the
pressure shift. [Replication and comparison](replication/README.md)
