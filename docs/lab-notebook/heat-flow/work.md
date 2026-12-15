# FrankenChemistry thermal experiment · 13 December 2026 UTC

> Forecast order is asserted for panel.
> Git history cannot establish that these predictions preceded access to the outcomes.

[Model comparisons](replay2.json). All simulation outputs are **Estimated**, with zero admission grants.
The [protocol](trial.md) and [prediction manifest](original/freeze.sha256) predate unmasking in this local workflow.
They carry no external timestamp or independent custody claim.

## Finding

The strongest 5-minute candidate tested from 22 °C is B alone, a premix of decanoic, dodecanoic and octadecanoic acids in mass proportions 57.141, 1.840 and 6.219. This is a hypothesis drawn from an existing illustrative recipe. There is no new-compound, route-novelty, safety, manufacturing or validation claim. With the same full feed, the strongest arrangement at this starting temperature is B facing the plate. A holds 21.979 decanoic and 12.821 dodecanoic mass parts. The single-blend and pure controls change the composition at equal active loading. Their inputs use the computed constituent curves of the issued recipe. No Rust report was issued for those new hypothetical single-material controls.

| Ideal 22 °C start to 34 °C face | 60 s front kJ/m² | 300 s | 900 s |
|---|---:|---:|---:|
| A faces the plate | 5.304 | 13.595 | 16.466 |
| B faces the plate | 7.587 | 15.573 | 16.470 |
| Uniformly dispersed isolated compartments | 6.851 | 14.838 | 16.469 |
| All pooled | 7.037 | 14.223 | 14.961 |
| A alone | 5.045 | 8.700 | 9.000 |
| B alone | 7.592 | 16.985 | 20.452 |
| Pure decanoic acid | 6.609 | 14.325 | 21.183 |

At 300 s B alone stores 10.615 kJ/m² in transitions and 6.371 in sensible heat. Its sampled Dortmund result is 16.910 kJ/m² total. The equal-feed B-facing stack gains 0.550 kJ/m² over pooled at 60 s, of which 0.495 is sensible. At 18 °C start the ideal A-only control leads with 10.623 and 23.074 kJ/m² at one and five minutes. At 28 °C, pure decanoic already leads at one minute. These calculations use 15% active mass, 50 kg/m³, 0.035 W/(m K), 1,500 J/(kg K), 10 mm depth, 0.01 m² K/W front contact resistance and an insulated rear. No latent charge was inferred from a measured rest ratio. Equal transport, perfect encapsulation and reproducible phase state are assumptions.

At 22 °C, holding the pooled reference fixed and perturbing the B-facing stack alone, the 60 s advantage disappears near k = 0.0297 W/(m K), front contact resistance 0.0187 m² K/W, 74% accessible transition capacity or +1.8 K translation of its heating curve. These are one-at-a-time numerical crossings at two resolutions, conditional on this example. They are not confidence limits. Internal contact at 10 m² K/W did not reverse the comparison at 60 s. Start the physical comparison with like-density specimens, measured phase history, DSC on the heating branch after controlled rest, measured through-thickness conductivity and contact resistance. Test both layer orders, dispersed, pooled, B alone and pure decanoic with blinded front and rear fluxes and embedded sensors at 18 and 22 °C start. Compare integrated heat at 60, 300 and 900 s before using any cooling claim.

## Could sensor bias explain the discrepancy?

The original RT28HC 12 K forecast passed both error criteria. On 14 December we checked
the same records over every pair of measurement times. Under the nominal stack assumptions
one interval requires adding at least 1.033 K to the center readings and another permits
at most 0.463 K. Even the best constant correction would need a midpoint-weighted storage
limit about 13.8% higher. The other three runs each allow a range of corrections.
See the [four-panel calculation and replay](../../delivery/BD-554/README.md#could-a-constant-sensor-offset-explain-the-panel-history).
This retrospective check leaves the original one pass and three misses intact. Verify sensor
location and temperature calibration independently before interpreting the discrepancy.

## Where does the mismatch persist?

Driving the insert from the two measured interface temperatures lowers pooled core error
to 0.262 K, but the sensible-only control reaches 0.202 K. The SP26E 12 K insert still
fails the necessary storage test for every constant core offset. Separately, seven of
eight board histories fail the gypsum storage test even when each is allowed its own
constant conductivity, meter sign and offset. All seven conflicts persist after allowing
half a reporting increment of rounding on each temperature and flux reading. Instrument
accuracy needs separate evidence. These checks reuse the original observations.
They do not identify the cause or change the scores.

[Replay the measured interfaces and inspect the conflicting samples](../../delivery/BD-554/README.md#what-changes-when-we-drive-the-insert-from-measured-temperatures).
The next useful control is a gypsum board on its own with synchronized boundary temperatures
and independently signed flux readings. Start with the lower channel and the SP26E 6 K
temperature history. Even the smallest weighted storage change compatible with its
printed readings is 13.42 times the nominal allowance. The higher-precision workbook
gives 13.40 from the same experiment.

## Completed work and evidence

- [x] Implement and test layer resistance, insulation and imposed plates, inverse enthalpy jumps, hysteresis with memory, reversal, partial state, rejection of ambiguity and contact units. Fix accumulation at near equilibrium. Preserve the pre-reveal code in snapshot.
- [x] Check GF-11 and GF-54 against analytic 300 s cases. The 8 K subcool result at 0.125 s step was 21777.49 front, 11639.73 transition, 10137.76 sensible and 4167.70 passed at 10 mm in J/m². See nine mesh cases and committed similarity tests.
- [x] Verify the two publisher hashes for [Fantucci et al., Mendeley Data v1](https://data.mendeley.com/datasets/ygxk82g498/1). Use specimen properties and only plate and time forcing. The file layout and some masked signs were visible. Omit the related workbook as an independent experiment. Raw data and derived plots stay outside Git.
- [x] Freeze 4 × 260 forecasts before reading numerical labels. SHA-256 ef6704f0edc06449815f43e2d5ed742b4b0002c65a3982146ff4e3aa3ecefb64. See the [original manifest](original/freeze.sha256). Compare all 5,200 responses, including startup. [Scores](scores.txt) and [final replay](replay2.json). One of four met both targets. Sensible, equilibrium and branch core MAE 1.3524, 1.0909 and 0.9681 K. Mean signed model error +0.5600 K and peak 3.7371 K. Only magnitudes scored for flux. Mean refined-minus-primary absolute core difference 0.0044 K.
- [x] Replay the predictor after numerical correction and after integrating the case into heat_meter.py. Forecast SHA unchanged. Add separate post-reveal energy diagnostic. Compare every original result field for equality. The nominal storage limit misses the salt 6 K cycle by 0.244 K and the wax 6 K cycle by 0.023 K. Check sensor geometry, contact, lateral losses, plate histories and uncertainties. These data cannot distinguish causes.
- [x] Read existing Rust recipe, weighing and coupled recharge report outputs. Bound the thermal run to one joint point, exact article mass and melting shares. Replay 10 issued selections and 1,000 synthetic stresses using seed 5540138. Check identity, weighted depths and closure. Four hostile CLI cases returned typed refusals. No native Rust property credit.
- [x] Distinguish 0.169578 melting availability from 0.331895 crystallization heat fraction. On the 75 g synthetic article zero transition at 307.15 K and 389.182 / 432.424 J at 340 K. Heating properties are separately assumed. This example is unrelated to the candidate blend.
- [x] Run 58 thermal comparisons, 42 route and mesh cases, sensitivity checks, 14 single-premix cases and 6 pure controls. Keep unsupported data and all computed results out of measured stores.
- [x] Confirm README input blocks and example results. 35/35 Python tests passed. SHA-256 4d036a45cecc2a861af17e332ac03daad4249fb293594ce14de84d71a817d776. NumPy 2.5.4, SciPy 1.18.1, Python 3.15.0, numerical threads limited to one. No OS resource receipt claimed.
- [x] Exercise interactive comparison with node check3.cjs. All 42 temperature/time selections agree on 1,176 cells and 20 sensor views have four series of 260 time points each. Logic tested without a browser rendering claim.

[Lab notebook guide](../README.md) · [Original file hashes](../sources.tsv)
