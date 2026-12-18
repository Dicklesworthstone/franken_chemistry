# What fixed the diacid temperature errors?

**The best improvement came from transferring the shape of a crystal's saturation curve across
partners.** The earlier [failed study](../RESULTS.md) is still a failure. On exactly its 66
scored temperatures, mean absolute error fell from 4.07 to 1.47 K. Reading structures by full
InChIKey plus formula recovered 30 additional rows. Across the complete 96, the new calculation
got 84 within 3 K and identified all 96 reported crystals. It missed one of six eutectic
temperatures. Keep the original 55 °C formulation on hold.

All outputs are **Estimated**. This is the BD-554 Python reference implementation. There is
no laboratory result for the proposed formulation, mechanism finding, or validation grant.
[Try the calculator and reproduce the work](REPLAY.md).

## Two changes with different evidence

1. The previous constant-heat diagram calculation omitted changes of heat capacity and solid
   transitions. [phase.py](phase.py) connects the existing `Solid.fusion` integral to
   `thermal_crystal.solid_shift`. In the pure-input arm, estimate ΔCp = Hm/Tm as in
   [Hyttinen and colleagues, equations 9–10](https://acp.copernicus.org/articles/20/13131/2020/acp-20-13131-2020.html).
   This makes ln(x_sat) = (Hm/RTm) ln(T/Tm) minus the crystal transition contributions.
   Use separate II-to-I events from the Cingolani and Berchiesi series for
   [glutaric](https://webbook.nist.gov/cgi/cbook.cgi?ID=C110941&Mask=4),
   [pimelic](https://webbook.nist.gov/cgi/cbook.cgi?ID=C111160&Mask=4) and
   [suberic](https://webbook.nist.gov/cgi/cbook.cgi?ID=C505486&Mask=4) acids.
   Other steps are omitted. Matching specimen forms and separability of latent heats remain assumptions.
2. The transfer arm estimates one **effective** saturation slope per molecule. For each
   other binary partner, anchor at the pure endpoint and minimize absolute error in
   −R(ln x + solid shift) versus ln(Tm/T) through the origin. Use the median slope across
   partners. A densely sampled partner cannot dominate the result. This is empirical
   calibration. The slope can absorb liquid interactions, reference errors, impurities
   and experimental effects. It does not measure a new fusion enthalpy.

Both arms compute a single saturation condition for each crystal. The last solid disappears
when all component mole fractions are below their individual saturation ceilings. A simple
eutectic occurs when those ceilings sum to one. The solver uses no observed branch choice
for the mixture being predicted. A correct branch cannot by itself validate the temperature.

## Reanalysis of six exposed papers

Each fit excludes the target paper and every pair in that paper. No pair is shared across
the 33 diagrams. The first row uses the original external pure inputs including the G card
for 3-methylglutaric acid. The other five use that paper's pure inputs, including endpoints
for je500684w. Pure material identities overlap by design. Papers share researchers and
the 513 rows are correlated. Model choices followed inspection of the original errors.

| Study | Interior rows | Original MAE, K | Pure path MAE, K | Transfer MAE, K | Transfer within 3 K | Eutectics within 3 K |
|---|---:|---:|---:|---:|---:|---:|
| [Original target](https://doi.org/10.1021/je200800f) | 96 | 4.28 | 4.01 | 1.73 | 84 | 5/6 |
| [Branched acids](https://doi.org/10.1021/je400686f) | 96 | 3.50 | 2.90 | 1.77 | 80 | 3/6 |
| [Benzoic mixtures](https://doi.org/10.1021/je200681k) | 50 | 2.07 | 1.82 | 1.57 | 43 | 1/3 |
| [Longer diacids](https://doi.org/10.1021/je500684w) | 99 | 2.88 | 2.63 | 2.38 | 74 | 3/6 |
| [Adipic, benzoic and glutaric](https://doi.org/10.1021/je100749m) | 51 | 1.58 | 1.63 | 1.74 | 41 | 1/3 |
| [Straight diacids](https://doi.org/10.1021/acs.jced.6b00628) | 121 | 1.24 | 1.29 | 0.97 | 117 | 6/9 |
| All | 513 | 2.66 | 2.44 | 1.67 | 439 | 19/33 |

The aggregate hit counts were 354 original, 302 with a common 30 kJ/mol heat, 374 with
heat capacity alone, 360 with crystal steps alone and 379 with both. The transfer result
still has a 12.49 K worst miss. Its eutectic hit count matches the pure path, with individual
regressions. The 66-row subset is descriptive. The full 96 rows determine the original question.

[Structured record](https://trc.nist.gov/ThermoML/10.1021/je200800f.json) and
[paper abstract](https://pubs.acs.org/doi/10.1021/je200800f) also disagree. Two archived
composition assignments, adipic/pimelic and glutaric/pimelic, fall outside the gap between
reported last-crystal branches. The archive tags the compositions as crystal properties.
The abstract's assignments are inside the gaps. [diagnose.py](diagnose.py) retains both
readings, with no automatic reversal. Against the structured temperatures, DG misses by
−3.42 K. Against the abstract, PS misses by −3.70 K. Each reading therefore fails.

## Two forecast locks, then two misses

These publications came from the same research group. A search tool retrieved snippets,
but a title-only filter exposed titles and links to the analyst. Forecasts and source hashes
were recorded locally and announced before opening the target results in this session.
There was no independent custodian. Prior exposure cannot be ruled out. Both studies are
exposed now. Never pool overlapping endpoints as independent successes.

| Target | Frozen primary | Reported | Error | Largest mole-fraction error |
|---|---:|---:|---:|---:|
| [Glutaric, azelaic, sebacic](https://ichbe.sgu.ru/en/node/756) | Transfer 67.21 °C | 70.5 °C | −3.29 K | 0.04475 |
| [Adipic added](https://doi.org/10.1134/S0036024418050199) | Pure path 66.79 °C | 63.1 °C | +3.69 K | 0.07230 |

[First lock](PROTOCOL.md) at 23:25:24 UTC, 2026-12-18. The transfer model passed
2/4 temperatures and 3/4 compositions including the three binaries in
[Table 2](https://ichbe.sgu.ru/sites/ichbe.sgu.ru/files/text-pdf/2022/04/3-2016_himiya.28-31.pdf#page=2).
The pure path was frozen as a comparator. It missed the ternary temperature by −0.55 K.

[Second lock](FOUR.md) at 23:26:56 UTC. The pure path became primary after that first
failure. The thesis page was unavailable. The [authors' 2018 abstract](https://www.pleiades.online/cgi-perl/search.pl?name=physcha&number=5&page=896&type=abstract&year=18)
supplied the four-acid observation. The original constant-heat control missed by +5.82 K.
The 175.66 J/g heat prediction remains unscored. Across the 9/11 systems with observations
the pure path passed 8 temperature and 5 composition comparisons. This includes four
already exposed outcomes. No usable tables for ALN or ALT were recovered.

For the six binary references use the experimental table in the
[2020 paper](https://sciencejournals.ru/view-article/?a=FizKhim2002002Alenova&j=fizkhim&n=3&v=94&y=2020).
The [2015 paper](https://ctj-isuct.ru/public/journals/2/2015/v58_n12_2015_full.pdf#page=20)
gives another adipic/azelaic composition. Scored separately, its composition error is
0.143 versus 0.0014 on the 2020 basis. Its ANT temperature error is +2.84 K and composition
error 0.05011, just outside 0.05 at the precision reported. Both available ternary heat
predictions missed the quoted uncertainty, by signed errors of +92.02 J/g for LNT and
−17.22 J/g for ANT. The LNT heat calculation came after reading LNT. A melting temperature
hit cannot establish cooling capacity.

## Why fitting another constant cannot settle this

At a common pure reference with positive fusion heat, saturation increases with temperature.
The reported mass compositions imply sebacic mole fractions of 0.12339 at 63.1 °C in the
four-acid system and 0.09914 at 70.5 °C in the ternary. This ordering contradicts any
single ideal saturation function at the nominal observations. Under the same solid,
equilibrium and pressure assumptions, the cold-to-warm sebacic activity coefficient ratio
must be **below 0.804**. This is conditional on the reported compositions and phase identities.
It is not an uncertainty bound. Check sample purity, phase topology and endpoint interpretation.

As a post-reveal test, [excess.py](excess.py) reconstructs the six binary eutectics with a
[Redlich–Kister excess Gibbs energy](https://arxiv.org/pdf/2201.01932#page=25) divided by RT.
For each pair use xᵢxⱼ[a + b(xᵢ−xⱼ)]. Two partial molar constraints determine a and b.
Assume temperature-independent dimensionless coefficients. Sum the six pair contributions
and check positive tangent curvature over a subdivision of the simplex before accepting
a numerical solution. No ternary or quaternary points enter this fit.

The four-acid mole-fraction error falls to 0.0484 but the temperature error grows to +4.92 K.
The alternate binary source still gives +4.63 K. The residual chemical potential correction
for sebacic acid is about −1.73 kJ/mol under the first parameterization. Even adding one
coefficient times the product of all four mole fractions cannot match the four nominal
chemical potentials together. Each component requires a different coefficient, including
opposite signs. This diagnostic does not distinguish liquid effects from bad pure references
or a different observed phase.

## What measurement would change the decision?

* **fc-bd-001-8igr0** compares 2,2-dimethylsuccinic acid (D) and 3-methylglutaric acid (G).
  At xD = 0.22915 the pure path predicts D last at 361.62 K. The calibrated model predicts
  G last at 348.95 K. This composition is midway between the two predicted switches.
  The abstract's inferred switch favors D. Directly identify the last crystal and measure
  disappearance under controlled thermal histories. Retain disagreements and mixed solids.
* **fc-bd-001-t1jkw** repeats the ternary and four-acid measurements on matched pure lots.
  Measure liquid composition at coexistence, solid identities, onset, final disappearance
  and heat separately. No device or formulation recommendation follows from this study.

Project records are linked through the EE research hub `mem_01MA5PE2B2E52VBB4C6F1SE0SJ`.
Bead `fc-bd-001-xwx4g` tracks the code and retrospective evaluation.
