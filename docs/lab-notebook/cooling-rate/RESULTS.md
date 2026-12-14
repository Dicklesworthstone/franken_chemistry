# Finite-rate contact and recovery · 2026-12-13

The published data are inputs. All contact results below are conditional **estimates**. No instrument measured these
three-use outcomes. A pressure-matched experiment with measured rates and independent recovery data would test them.

## Does the foam still help on reuse?

The probe contacts each 10 mm sample for 300 seconds. Between contacts it returns to its original temperature.
The foam keeps its temperature and phase history. A positive difference means more energy entered the foam than its unfilled counterpart.
The first comparison uses illustrative 30 s melting and 600 s freezing times and 300 s rests. Units are kJ/m² per contact.

| Foam vs unfilled comparison | Use 1 | Use 2 | Use 3 | Use 3, finer grid | Use 3, 60 s freezing | Use 3, 1,800 s rest |
|---|---:|---:|---:|---:|---:|---:|
| PW05 vs P05 | +2.54 | −0.44 | −1.08 | −1.08 | +2.15 | +2.27 |
| PW1 vs P1 | +8.08 | +5.15 | +4.31 | +4.32 | +6.01 | +7.94 |
| PUF-PCM5.0 vs PUF | +9.55 | +7.53 | +7.27 | +7.28 | +8.23 | +9.41 |

Use 3 in PW05 still gains 2.20 kJ/m² against the same foam with the transition disabled. P05 has different bulk and thermal
properties. A real unfilled comparison answers a different question from isolating the contribution of latent storage.
The PE and PU protocols have different temperatures and should not be ranked across studies. PE uses 300.15 to 323.15 K,
PU uses 293.15 to 303.15 K with an assumed 2 K cooling shift. The PE peaks stand in for full transition curves.
A shorter freezing time or longer rest separately reverses the sign for PW05. These results motivate measuring
recovery before attempting a material selection.

Run from the repository with Python 3.11+, NumPy, SciPy and b3sum available.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PW05 "$D/foam_contact.json"
python3 -IB -W error -m unittest discover -s "$D" -p 'test_*.py' -v
python3 -IB "$D/../FW-50/test_inspect_anchors.py"
```

The [published example](published.json) includes the reviewed claim rows and rights attribution.
Inputs are from [Sobolciak et al.](https://doi.org/10.3390/polym13121987) and
[Gama et al.](https://doi.org/10.3390/ma11101896), CC BY 4.0. The source reader checks the
FW-50 seals. These paper extracts have no independent scientific grant.

## Completed checklist

- [x] Claimed BD-554.01 for the complete-weighing path. Returned it to open with test evidence. Beads export matched 3,130 records,
  dependency cycles were zero and plan lint passed 258/258 with zero hierarchy problems.
- [x] Solved phase relaxation using the new local temperature, preserving sharp jumps. Tested unequal rates, partial
  reversals, state carry, insulated storage, ramp convergence and the zero-delay limit.
- [x] Found three cases requiring subdivision in an initial 2,400-step experiment. Reproduced one as a
  failing two-plateau regression. Backtracking the energy correction fixed it without changing the tolerance.
  The temperature bisection check solved all 2,400 on the requested grid with
  maximum temperature discrepancy 1.37 × 10⁻¹² K. This is a separate calculation by the same author.
- [x] Added matched sensible and immediate-transition controls with separate histories. Preserved the commanded formulation,
  complete masses and point identities through each weighing and across cycles.
- [x] Ran two sets of five complete joint draws, two uses each. The rate effect on cumulative heat
  was −475.02 to −465.74 J/m² in the isolated blend and −11.38 to −10.19 J/m² in the pooled case. The correction to the
  nonlinear solver changed the first set by up to 0.106 J/m². [Doubling the grids and halving the time steps](variant-fine.json)
  changed the first set's paired rate effect by up to 0.939 J/m². Finite draws do not establish a probability law.
- [x] Reused the FW-50 reader. Tested mismatched specimen, journey and units, missing or duplicate rows, unsupported
  compression, absent cooling information and wrong assumptions. The reader tests passed 10/10.
- [x] Ran [12 foam cases](study3.jsonl) with six published labels and four scenarios for each pair. All completed
  without splitting a step. Maximum absolute energy residual was 1.35 × 10⁻¹⁰ J/m². A first exact comparison with
  the earlier reader and solver stopped on PW05's fine grid. The full comparison retained
  the observed differences across all cases, at most 7.28 × 10⁻¹¹ J/m² in the reported heat or inventory.
- [x] Compared the same assumed 30 s and 600 s rates with the original model on [four previously seen panels](panel-rate.json).
  All 1,040 time points were retained. Pooled core MAE was 0.96813 → 0.96309 K. Upper and lower flux magnitude
  MAEs were 7.981 → 7.976 and 7.935 → 7.981 W/m². This mixed result does not justify changing defaults.
- [x] Replayed the original four panels, robot experiment and ten-use case byte for byte.
  All 43 archived mixture forecasts still reproduced, including the failed 42-row masked calorimetry comparison.
  No new blind trial was conducted.
- [x] Simulation tests passed 70/70 with warnings fatal, up from 60. These comprise 26 slab,
  20 contact, 3 published foam, 8 melting and 13 coexistence tests. Log SHA-256
  `52aa827016561025099ce727f8b9be7abb0635012e9b2cd5eff06dd04856d133`.
  UBS checked all seven changed Python files, with no critical findings, 27 division warnings and five
  parameter-count warnings. Post-commit checks reproduced the panel, foam and bisection results.
- [ ] Native Rust types, receipt construction and qualification for BD-554.01 remain open. The 20 GiB internal disk preflight
  failed. No Rust build or release ran. No files were deleted to reclaim space.

[Lab notebook guide](../README.md) · [Original file hashes](../sources.tsv)
