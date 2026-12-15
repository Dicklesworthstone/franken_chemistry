# Finite contact and repeated cooling

> Forecast order is asserted for robot, acids.
> Git history cannot establish that these predictions preceded access to the outcomes.

13 December 2026. Estimates only. These are research calculations beside the Rust workspace.
There is no validation grant, new measured card, comfort score, new substance or verified manufacturing route.
[Ten-use input](ten-PB.json) · [Predicted sessions](ten-PB-replay.json)

**The chemistry check failed on 42 masked mixtures.** Read the calorimetry result below before interpreting the order comparison. The sensor test is separate.

## What to test next

The strongest prediction to challenge is an **order effect**. At 22 °C take two 5 mm layers with equal mass,
both loaded with 15% active material. P contains decanoic acid. B contains decanoic, dodecanoic and
octadecanoic acids in the mass ratio 57.141 to 1.840 to 6.219. Use P facing the probe and reverse the same article.
The numerical comparison assumes isolated layers. Controls include the same active mass dispersed separately
and pooled together, as well as P and B alone. Single-material controls change the composition.

With a 4 K assumed shift, a 300 s contact and a 300 s rest, the finer grid predicts second-use heat in kJ/m².

| Order or preparation | Use 2 |
|---|---:|
| P facing the probe | 14.149 |
| Pooled acids | 14.002 |
| Dispersed separately | 13.507 |
| P only | 13.175 |
| B only | 12.835 |
| B facing the probe | 12.275 |

The predicted 1.87 kJ/m² order effect is a better experiment than trying to resolve a 0.15 kJ/m² advantage
over pooling. Adding 0.01 m² K/W interlayer resistance reduces the latter margin to 0.025 kJ/m².
On the 40-cell grid, pooling leads on first use and cumulatively through use five. P facing the probe leads
cumulatively from use six, finishing at 139.99 vs 138.64 kJ/m² after ten uses. The finer grid gives 140.21
vs 138.96, or 139.15 vs 138.96 with that added resistance. Merely raising the assumed shift in B to 4.5 K
on the 40-cell grid cuts its total to 137.54. The pooled control at its original 4 K now wins.
These sensitivity checks are exploratory. None of the shifts, contact properties, kinetics or durability is known.

- [ ] Measure heating and cooling enthalpy separately for P, B and pooled acids at the relevant rates, with repeat cycles and conditioning recorded. Resolve freezing shifts to better than the margin that changed the ranking.
- [ ] Measure strain, effective compressed conductivity, recovery, contact area, interlayer and fixture resistances. Mechanical work, leakage, lateral spreading, migration and ageing are omitted here.
- [ ] Freeze new predictions with those inputs. Hold out matched coupons for both orders, pooled and dispersed controls. Keep full sample histories. Compare second contact and cumulative heat at 5 and 30 minutes rest, and the rest interval around 5.4 minutes for B versus P alone. Measure heat independently of the sensor. Check repeatability and uncertainty before interpreting small differences.
## Completed work and checks

- [x] Separate article construction from forcing. Connect blend, layer order, activity model, measured-feed selection and matched sensible control. Carry every cell's mass, temperature, inventory and energy through compression, probe replacement and return to ambient.
- [x] Separate heat delivered by the probe from sensible heat, phase change, losses, remaining chart capacity and supply. Reserve pressure as an input label. Use supplied strain and conductivities. Mark unresolved short contacts.
- [x] Exercise insulating, fixed and resistive back boundaries. The first version ignored a positive back resistance. The new two-body test failed with a 1.143 K drop versus 1.455 K expected, then passed after ce83fce added the missing series term. Four original insulated series reproduced byte for byte. Fixture checks
- [x] Compare a finite-volume slab with the analytic two-body solution and with a sensor beneath the surface. Exercise contact jumps, state transfer, unsupported data, partial recharge and reversal. Final suite ran 12 contact, 15 slab, 7 melting and 13 coexistence tests, 47/47 passed. SHA-256 1faa26c9dcbfe57f4b75840e44aa58946671dcb9ce13509f5fd4d419b9afb524.
- [x] Run the documented sensor and protocol examples. Check the earlier panel prediction byte for byte. [Panel replay](newmeter.json) remains a failure on three of four cases. A sensor hit does not repair a panel miss.
- [x] Exercise five complete issued weighing selections in each of two arrangements. These illustrative draws refer to a different recipe than P and B. No empirical law or joint enclosure is inferred. [Separate](variant.json) · [Pooled](pooled.json)
- [x] Compare 92 scenarios including 8 refinements, rest intervals, ambient conditions, layering and ideal versus Dortmund mixing. Runs SHA-256 405b716af1eed117ee6e9aad0c98a0c007ebde033cd43699a8ee3cdfe86e8718.
- [x] Vary the rest interval for the pure versus B ranking at 4 K. The crossover changed from around 325 to 324 s with grid refinement. At 30 minutes rest the ordering changes around a common 5.9 K shift. These are scenario boundaries. Brackets
- [x] Screen two controls and six new layer arrangements over three common shifts and two rest times on both grids. P over B in equal layers had the smallest maximum loss relative to the better uniform control on both grids. The finer grid gave 1.61 kJ/m² vs 3.66 and 5.05 for the two uniform choices. Pooled material was tested separately and is outside this ranking. Screen
- [x] Follow up the 4 K, 5 min result with matched mass, pooled, dispersed, reversed, resistance and grid checks. Run six ten-use histories and eight sensitivities. Check the reusable command's ten heat values against the calculation. Code · Sensitivity code
- [x] Check 12 interactive plot states and 984 numerical table cells against the saved results with Node, including 15 initial groups, 12 layer screens and 10 use selections. The test harness initially lacked the change text element, then checked all referenced IDs against the HTML. Also checked both calorimetry views with readings grouped by family. No visual browser review. Check · Report SHA-256 f703e0ee3da6bda9d98c46868a91cbe40fed86443ddeec75c63dedad4ca38307.

## Calorimetry result that limits the design

[Kant et al., Energy Reports 2 (2016)](https://doi.org/10.1016/j.egyr.2016.10.002) ·
[Tables 1–3](https://pure.tue.nl/ws/portalfiles/portal/106457116/1_s2.0_S235248471630049X_main.pdf#page=4)
· Protocol and solver inputs · [Hashes](original/acids.sha256) · [Scores](acid-score.json)
· Post-reveal calculation

- [x] Check prior art. Kant et al. measured the three acids of B at other ratios. The earlier [Zhou reference](https://www.mdpi.com/1996-1944/19/2/356) calculates that ternary and reports measurements on a different one. Correct the citation. No assertion about novelty of the architecture.
- [x] Extract identity and weight percentages separately. The published ranges, partial peak-count information and one result from a search snippet were visible. Exclude CLS-361 from the masked subset. The table was handled programmatically with numeric labels hidden from the analyst. This is a retrospective check with local hashes, no independent custodian.
- [x] Freeze all 43 predictions before scoring. No use of this paper's pure inputs for the primary result. Retain the first-melt and equilibrium functions, older illustrative cards and zero heat-capacity difference. Compare first DSC onset and summed reported peak areas. SHA-256 84c3f350bb898d37ca60d2c3db097860a87650c27f205b694d623cb054db7a64.
- [x] Require errors at most 2 K and 20 J/g and at least 25% improvement over the lowest pure melting point and unweighted mean pure fusion heat in each family. Both endpoints failed for both families. 0/42 within 2 K, 5/42 within 20 J/g, 0/42 within both. Heat high on every row. The controls scored 13.35 K and 54.39 J/g against 5.75 K and 47.69 J/g for the model. Including the exposed row gives 5.68 K and 46.69 J/g.
- [x] Report the limitation of a single predicted onset for each ternary family. All 5% thresholds sit inside the same initial jump. The model cannot discriminate onset within a family. Masked heat rank correlations were −0.22 for CLS and +0.53 for CPS. Equilibrium fusion heat and finite-rate peak areas may differ. The failure alone does not identify a mechanism.
- [x] After reveal only, substitute the paper's pure-component data. MAEs decline to 3.27 K and 32.15 J/g, with 40/42 heat overestimates. Keep the primary scores unchanged.
- [x] Independently rederive all 43 predictions with Newton iteration on saturation and direct mass-weighted pure fusion heat. Verify the masked aggregate errors and sign of the misses. Run `node acid-check.cjs` in this directory to repeat. Independent check
- [ ] Before using a modeled phase chart to choose a material, test independent lot-specific calorimetry. Compare the ideal pure-crystal model against a model that allows mixed solids and against the measured fraction that actually crystallizes between uses. Hold out a distinct series. Do not fit these 42 and report them as fresh predictions.

## Masked robot test

[Paper](https://arxiv.org/abs/2012.02176) · [Pinned robot records](https://github.com/Healthcare-Robotics/thermal-ambiguity-ToH/tree/70dbe35c6096b3793ed0565656d6ff2a30fdcf5a/robot_study/test)
· [Protocol](precontact.md) · [Forecast hashes](original/frozen.sha256) · [Replay](robot.json) · Grid comparison

- [x] Use all 270 robot contacts, excluding human records. Verify files without executing pickle content. Keep the raw material and aggregates outside Git. Locate contact by force above 2 N, then use pre-contact readings as temperature proxies.
- [x] Fit one sensor model on 30 aluminum trials. Freeze predictions for 60 other aluminum, 90 ambient pine and 90 cold pine trials before scoring. The published apparatus, qualitative result and fitted effusivities were known. Public retrospective, same session, analyst masking, no independent custodian.
- [x] Score 1,000 readings per held-out contact. Reproduce all scores and the forecast SHA-256 4bfd91eb59fa38e0b01ee123343195611dad70a253206ba719539027f1c315c7. The calibrated fit met the predeclared 0.5 K limit per condition and both required improvements on wood. Overall MAE 0.1501 K, unchanged sensor 1.0348 K, nominal 1.8239 K and rough properties 1.8594 K. The latter forecasts failed to improve on doing nothing.
- [x] Check the finite-volume solver against the calibrated analytic temperature response. Peak discrepancy 0.00167 K or less over 240,000 correlated readings. This is numerical agreement. The fitted resistance reached its lower limit, with a Jacobian condition number around 17 million. This cannot identify a physical resistance or establish first-principles prediction.
- [ ] Transfer without refitting to an independent sensor, apparatus or session. Keep the first trial labels unavailable until prediction. A separate calibrated calorimetric experiment is needed for contact heat.


[Lab notebook guide](../README.md) · [Original file hashes](../sources.tsv)
