# Where melting predictions transfer

> Forecast order is asserted for series, mixture.
> Git history cannot establish that these predictions preceded access to the outcomes.

**Estimated · 14 December 2026 · No admission or operation grants**

[Scores and hashes](transfer-checks.json) · [Earlier experiments](CRYSTAL.md) ·
[Calculator](#calculator) · [Replay](#replay)

**Choose references in the same chemical family and with the same odd or even carbon count.**
Bracketing is preferable when possible. The new comparison supports exploratory use on straight
alkanes and odd primary alcohols. The calculator now declines odd-acid predictions. Use measured
melting temperatures for those crystals. The fragment and fusion-heat models retain their old domains.

## Which predictions survived?

We held out 19 structures simultaneously. Only 14 reference medians from
[Bradley v2](https://doi.org/10.6084/m9.figshare.1031637.v2) reached the prediction process.
For odd acids and primary alcohols the references were C9, C13 and C17 per family. Targets
were C7, C11, C15 and C19. For unbranched alkanes, references were C8/12/16/20 and C9/13/17/21.
All 11 other lengths in C6–C24 were targets. The two nearest references of matching parity
determine both the straight line and the [damped curve](CRYSTAL.md#why-extrapolation-failed-and-what-changed).
One-reference estimates use the nearer one, breaking ties toward the shorter chain.

The [forecast](series_trial.py) was locked before reading the target values. We scored the median
of unflagged Bradley records per molecule (70 entries for 19 targets). A second comparison uses
the [WebBook](https://webbook.nist.gov/chemistry/) average fusion temperature, or median of listed
fusion temperatures if no average is present. Both compilations may draw on the same experiments.
Each family had to cover every target, beat nearest-copy and straight-line mean absolute error (MAE),
stay at or below 3 K MAE and put at least 75% within 3 K. Error columns below are in kelvin.

| Target family and source | Copy | Line | One reference | Unrestricted slope | Damped | Damped within 3 K | Screen |
|---|---:|---:|---:|---:|---:|---:|---|
| n-alkanes, Bradley | 19.37 | 4.11 | 1.44 | 0.64 | 0.78 | 11/11 | Pass |
| n-alkanes, WebBook | 18.76 | 4.36 | 1.42 | 0.54 | 0.63 | 11/11 | Pass |
| Odd alcohols, Bradley | 17.39 | 3.92 | 2.25 | 1.26 | 0.91 | 4/4 | Pass |
| Odd alcohols, WebBook | 16.70 | 4.52 | 2.35 | 1.77 | 1.59 | 4/4 | Pass |
| Odd acids, Bradley | 13.08 | 1.08 | 1.39 | 2.88 | 2.26 | 3/4 | Fail |
| Odd acids, WebBook | 15.04 | 2.79 | 3.23 | 4.74 | 4.12 | 2/4 | Fail |

* Alkane interpolation was easier than extrapolation. The six bracketed errors averaged
  0.24 K on Bradley, the five outside averaged 1.42 K. The unrestricted slope did better
  overall. [Broadhurst (1962)](https://nvlpubs.nist.gov/nistpubs/jres/066/3/V66.N03.A05.pdf)
  described `414.3(n − 1.5)/(n + 5)` for n-alkanes **above C44**. Our unanchored C6–C24
  extrapolation gave 4.97 K and 4.34 K MAE. This leaves the original long-chain claim untested.
  The accurate short-chain estimates depend on nearby measurements.
* With only two extrapolations per polar family, each failure matters. C7 acid missed on both
  sources despite a C9 reference. C19 acid missed by 9.36 K on the [WebBook aggregate](https://webbook.nist.gov/cgi/cbook.cgi?ID=C646300&Mask=4),
  which differs from Bradley by 7.65 K. After reveal, the [six individual entries](https://webbook.nist.gov/cgi/cbook.cgi?ID=C646300&Type=TFREEZE&Units=CAL)
  put the median within 0.75 K of the forecast, with 4/6 entries within 3 K. The original failure
  stands. Even on Bradley the straight line wins for acids.

## What caused the two earlier misses?

We replayed the unchanged [earlier predictions](crystal_transfer.py). [C6 acid](https://webbook.nist.gov/cgi/cbook.cgi?ID=C142621&Mask=4)
missed Bradley by 5.03 K and the WebBook median by 4.08 K. All five individual entries miss.
[C22 acid](https://webbook.nist.gov/cgi/cbook.cgi?ID=C112856&Mask=4) missed Bradley by 4.88 K
and WebBook by 0.83 K. The sources differ by 4.05 K. [Wilson and Chickos](https://doi.org/10.1021/je300902c)
separate fusion from a solid transition and give a 1.73 K fusion error. Retain both Bradley misses.
Matched calorimetry with known purity, phase, thermal history and onset definition would resolve the comparison.
The [phase equilibrium audit](ACIDS.md) tests both extrapolators, checks C6 against a binary
liquidus and traces the C22 supplier record. It preserves both scores.

For an **exposed sensitivity test**, use Bradley references at n+4 and n+6, then move both two
carbons nearer. Against WebBook for even C6–C14 alcohols and acids, MAE falls from 3.16 to 1.61 K
and hits rise from 5/10 to 8/10. Only 6/10 individual predictions improve. C6 acid improves from
4.77 to 1.29 K. C6 and C12 alcohols still miss. For C6 acid the frozen study used C10/C12
temperatures from the original reference library. Using Bradley for the same two lengths shifts
the prediction down 0.69 K. The distance test compares C10/C12 with C8/C10 within Bradley.
A nearby measurement reduces some risks without guaranteeing 3 K accuracy.

## Did the mixture improvement survive a new paper?

A separate process chose [Boudouh et al.](https://doi.org/10.1016/j.fluid.2017.03.012) by metadata and
projected the [ThermoML record](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2017.03.012.json)
to identities, pure melting temperatures and fusion heats, composition and row identifiers.
The [predictor](mixture_trial.py) received no measured binary temperatures. All 58 interior liquid
mole fractions at 100 kPa across six pairs were retained. No parameters were fit. The primary
comparison holds measured pure properties fixed and changes the ideal liquid to
[original UNIFAC](https://www.ddbst.com/published-parameters-unifac.html). The screen required
at least 15% lower row MAE, lower equally weighted pair MAE, MAE ≤3 K and at least 44/58 within 3 K.

| Pure temperatures | Ideal MAE, K | UNIFAC MAE, K | UNIFAC within 3 K |
|---|---:|---:|---:|
| **Measured, primary** | **3.649** | **1.448** | **50/58** |
| Nearest copy | 12.393 | 8.158 | 12/58 |
| Straight line | 4.000 | 4.320 | 27/58 |
| One reference | 2.808 | 1.308 | 51/58 |
| Damped | 2.785 | 1.322 | 51/58 |

The 60.3% reduction survives removing any one pair (52.5–69.4%). Equal pair weighting gives
3.659 to 1.423 K, a 61.1% reduction that also clears the 15% screen. On the four alkane
pairs MAE falls from 3.420 to 1.741 K, on the two
biphenyl pairs from 4.118 to 0.848 K. Five pairs improve. All eight remaining misses involve
eicosane. Its mixture with 1-eicosanol gets worse, from 2.298 to 2.635 K.

Controls replace four melting temperatures using Bradley references C16/C18 for alkanes and
C14/C16 for alcohols. Tetracosane requires extrapolation six carbons beyond the nearer reference.
The damped pure predictions average 1.81 K absolute error, with 3/4 within 3 K.
Biphenyl temperature and all heats remain measured. Removing eicosane with 1-eicosanol
puts damping narrowly ahead of one reference. Removing eicosane with 1-octadecanol puts
measured inputs ahead of both estimates. Errors can
cancel. This experiment supports an activity correction here, with no general preference for a
pure-temperature method. All rows share a publication. The source and forecasts were on shared
storage. Group boundaries can hint at phase branches. This is a retrospective masked test.
Independent custody and prospective experimental validation remain open.

### A diagnostic after reveal

Only tetracosane and 1-octadecanol have separate solid-transition temperatures and heats in this
record (groups 4/6 and 10/12). These four groups were excluded from fusion inputs. For a second
solid with transition at `Tt` and heating enthalpy `Ht`, add `Ht/R × max(0, 1/T − 1/Tt)` to the
solid drive at constant heats. See the [transition terms in the equilibrium relation](https://pmc.ncbi.nlm.nih.gov/articles/PMC5034896/).
The calculator compares the original branch with one of slope `(Hf + Ht)/R` in reciprocal
temperature and intercept `−(Hf/Tm + Ht/Tt)/R`. The scorer checks the piecewise equation directly.

Six UNIFAC predictions change. Eicosane with 1-octadecanol improves from 7/10 to 10/10 within
3 K. Neither component of eicosane with 1-eicosanol has such an input, leaving 5/10 within 3 K.
Overall MAE is 1.347 K with 53/58 hits. **This diagnostic used revealed outcomes.** Keep the
50/58 frozen score. The [two-alkane-pair trial](PARAFFINS.md) later tested competing pure
phases on masked response values under an ideal liquid assumption.
The calculation assumes one homogeneous liquid and pure solids, neglecting heat-capacity changes,
mixed crystals, liquid separation and kinetics.

## Calculator

From the project root, the following synthetic input uses an odd alcohol with bracketing references.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"melting","inputs":{"exploratory":true,"smiles":"CCCCCCCCCCCO",
 "references_K":{"CCCCCCCCCO":270,"CCCCCCCCCCCCCO":300},
 "reference_error_K":1,"max_reference_shift_K":3}}
JSON
```

The default reference stress is ±0.5 K. Choose a perturbation from 0 to 10 K reflecting
reference quality. The optional limit refuses a result if **either** extreme is farther than
the limit from the prediction. This interval describes input sensitivity only. Crystal form and
model error can dominate it. The default domain stays even C6–C24 straight acids and primary
alcohols. `exploratory` accepts straight alkanes and odd alcohols in this length range.
Only C7, C11, C15 and C19 were tested as odd alcohol targets. C21 and C23 are untested.

For `operation="crystal_curve"`, pass two canonical structures in `pair` (biphenyl uses
`c1ccccc1-c2ccccc2`), two `temperatures` entries, two `fusion_J_mol` values and a list of
first-component liquid mole fractions `target_x`. Each temperature entry uses `{"tm_K":300}`
or `{"references_K":{...}}` with optional reference stress and limit. Exclude both targets.
Odd acids require a supplied temperature and exploratory mode. In `parameters` provide
`subgroups` mapping each subgroup name to `[main group string, R, Q]` and `interaction_K`
mapping each main group to the directed coefficients for all other groups. Include both
directions. Optional `solid_transitions` has one entry per component, either `null` or
`{"transition_K":310,"transition_J_mol":12000}` with the transition below fusion.
Use a separate positive heating enthalpy. The [tests](../../../delivery/BD-554/test_thermal_crystal.py)
give synthetic examples. All outputs are Estimated.

## Replay

Project Beads fc-bd-001-njkug comments 1142/1144 and fc-bd-001-52oha comments 1143/1145/1146
record the splits, screens and hashes before reveal. The trial now calls the preserved research
function directly so the calculator can refuse odd acids. Both predictors check the input file
hash before decoding it with the calculator's strict JSON parser. Numerical hashes must match.
Use the [previous replay](CRYSTAL.md#replay) for local quarantined inputs. Stay in that scratch
directory with `E` pointing to this extension. No raw pages, copied parameters or reference
workbooks belong in Git.

```sh
python3 -IB - "$E" <<'PY'
import subprocess, sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from series_trial import CAS
urls = {"cust-j.fluid.2017.03.012.json": "https://trc.nist.gov/ThermoML/10.1016/j.fluid.2017.03.012.json",
        "C646300-individual.html": "https://webbook.nist.gov/cgi/cbook.cgi?ID=C646300&Type=TFREEZE&Units=CAL"}
for series in CAS.values():
    for cas in series.values():
        urls[f"C{cas}.html"] = f"https://webbook.nist.gov/cgi/cbook.cgi?ID=C{cas}&Mask=4"
for name, url in urls.items():
    path = Path("quarantine", name)
    if not path.exists():
        data = subprocess.check_output(["curl", "-fsSL", "--max-time", "30", url])
        with path.open("xb") as f:
            f.write(data)
        time.sleep(.5)
PY
python3 -IB -Werror "$E/transfer_score.py" --audit
python3 -IB -Werror "$E/transfer_score.py"
```

The [scorer](transfer_score.py) reconstructs the design, verifies the source and prediction hashes,
then checks 348 values through the JSON CLI. The audit blanks all 58 mixture outcomes and tests
reference contamination, a changed component, a reversed fraction, a missing row and an altered
prediction. For each measured-input root with and without solid transitions, the scorer
samples 256 higher temperatures up to 500 K to check for a second crossing. Narrow reversals
could still escape detection. Source changes require investigation before any new comparison.
