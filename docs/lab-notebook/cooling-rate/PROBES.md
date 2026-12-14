# Can a thermometer predict the third contact?

**Measure both foam surfaces at the end of the first rest.** In a simulated comparison of 132
cases, that extra pair of temperatures increased the number of correct, unambiguous forecasts
from 60 to 88. A second contact provided no further increase once the rest reading was included.
There were still 44 ambiguous cases. Independent heat measurements on the third use remain essential.

This is a numerical experiment with **Estimated** outputs. Both the readings and the answers came
from the same physical model at different resolutions. No independent experimental outcomes were
available for these articles. The observations below do not validate the model or qualify a product.

## Why a first contact can be misleading

We reused the [50 kPa PU comparison](COMPRESSION.md). A nominal 5 mm PUF-PCM5.0 face over
5 mm PUF competes with a uniform control containing the same masses. The 2 mm probe starts
each contact at 303.15 K. The foam starts at 293.15 K and retains its energy and phase state
between three 300 s contacts separated by 300 s rests. We used the rational compression curve,
equal stress and fixed sensible diffusivity. The [publication inputs and assumptions](COMPRESSION.md#what-the-experiment-held-fixed)
are unchanged.

Two cases have **identical first-contact traces** on both articles. They differ only in the
assumed freezing time. Here the probe resistance on the filled face is 0.034 m² K/W, the
uniform contact resistance is 0.005 m² K/W and the buried join has 0.01 m² K/W resistance.
The control uses series thermal mixing. Case indices start at zero in [record 5](probe.jsonl).

| Quantity | Case 49, 60 s freezing | Case 51, 600 s freezing |
|---|---:|---:|
| Filled-face probe midpoint at 60 s | 302.454 K | 302.454 K |
| First-use gain | +151.39 J/m² | +151.39 J/m² |
| Filled face after first rest | 293.573 K | 293.449 K |
| Latent capacity available after first rest | 2,326 J/m² | 754 J/m² |
| Second-use gain | +14.00 J/m² | −7.23 J/m² |
| Third-use gain | +11.92 J/m² | −5.96 J/m² |

Both articles started solid. The different freezing rates became visible on cooling.
The slower case retained more inventory through the rest and lost on reuse. One more
grid refinement gave third-use differences of +12.46 and −5.65 J/m².

## What the sensors can distinguish

The outcome is the sign of **third-use heat into the candidate minus heat into the uniform control**.
Zero counts as nonpositive. At each possible resistance we crossed three freezing times (60, 600,
1,200 s), two join resistances (0 and 0.01 m² K/W) and two thermal mixing laws. The probe midpoint
is sampled at 10, 60 and 300 s. The 1 s prediction is flagged as unresolved and excluded.

We assumed an absolute error of ±0.01 K on each temperature. Cases with opposite signs are
indistinguishable if a single set of readings could fit both cases. The count below is over
**pairs of cases**, without probability weights.

| Resistance grid, finer mesh | Opposite pairs | First probe trace | First probe trace and rest face | Both earlier probes and rests |
|---|---:|---:|---:|---:|
| Seven original values, 0.005–0.05 | 1,440 | 0 | 0 | 0 |
| Eleven values, 0.030–0.040 by 0.001 | 4,352 | 1,040 | 312 | 312 |

The first grid suggested that just one pair of probe readings at 60 s could resolve the sign.
Its smallest separation was 0.055 K. We added the second grid after noticing the unsampled
interval around the reversal. It contains the exact first-contact tie above. Even with all
earlier probe and rest samples, the closest opposing pair differed by at most 0.0044 K.

### Which readings can we leave out?

**Two of the eight paired observations kept every distinction available in the full schedule**
on the eleven closely spaced resistances. Read both probe midpoints 60 s into the first contact,
then both exposed foam surfaces at the end of the first 300 s rest. This takes four temperatures.
None of the eight observations sufficed alone. The comparison still needs a third contact to test
the prediction against independent heat measurements.

Here we keep both heat predictions for each case across the two numerical grids. A case that
changes sign appears on both sides of the comparison. For each positive versus nonpositive pair
we check all four combinations of grids, keeping each temperature history on one grid throughout.
If even one combination fits the same error intervals on every reading, the pair remains ambiguous.
That leaves **384 of 4,608** opposing pairs ambiguous, including four cases that disagree with
themselves on refinement. Both the full and reduced schedules separate the same 4,224 pairs.

The result depends on which resistances we sample. With only the seven original values, one
pair of probe midpoint readings 10 s into the first contact separates all 1,440 opposing pairs
on both grids. The [replay](#replay) prints the schedule for the selected inputs. Choose
line 4 for the closely spaced resistances or line 1 for the original seven values.

### What should we measure next?

Suppose we observe only the 60 s probe readings from finer-grid case 49 at 50 kPa.
With ±0.01 K error, 42 cases still fit on at least one grid. Of 448 opposing pairs,
136 would overlap even with all six remaining observations. The paired surface reading
at the end of the first rest separates the other 312 by itself.

After that reading, 14 cases remain. The two additional probe samples archived on line 7
leave the same set. **None of the 28 opposing pairs can be separated by the four remaining
observations at this precision.** Two pairs come from the same cases (61 and 67) with
opposite predictions across grids. More precise readings cannot resolve that disagreement.
For the other 26, the smallest positive gap is about 0.000148 K, between cases 61 and 67
on the finer grid at the second rest. Distinguishing all 26 would require future errors
strictly below half this gap in the simulation. These synthetic temperatures give no
assurance of that precision in a real experiment. Measure third-use heat directly.

### Cross-grid predictions

We treated each finer simulation's earlier readings as synthetic input to the base grid. One
case had to match every supplied temperature of both articles within the stated error.
We scored the sign only after matching. All 132 cases had at least one match.

| Paired observations | Correct sign | Incorrect sign | Ambiguous | Heat outside sampled range |
|---|---:|---:|---:|---:|
| First probe trace | 60 | 0 | 72 | 2 |
| First probe trace and first rest face | 88 | 0 | 44 | 6 |
| First probe at 60 s and first rest face | 88 | 0 | 44 | 6 |
| Both earlier probe traces | 84 | 0 | 48 | 6 |
| Both earlier probe traces and rest faces | 88 | 0 | 44 | 6 |

The last column compares the finer value with the extrema among compatible base-grid cases.
It overlaps the other columns. Those extrema do not bound the true heat transfer. For case 49
the first trace left 42 possible histories. Adding the rest reading left 14. Together the
two grids still allowed −1.42 to +39.76 J/m².

At 0.035 m² K/W four cases changed sign between base and finer grids. Their absolute gains
on both grids were below 1.42 J/m². The finest check kept the finer signs for these cases.
Treat such small margins as numerically sensitive. The range of possible contact resistances,
sensor accuracy, phase kinetics and reversible compression all need experimental checks.

## Replay

The [solver guide](../../delivery/BD-554/README.md#predict-the-last-use-from-earlier-temperatures)
describes the probe channels, observation file and optional grid check. The [archive](probe.jsonl)
contains six simulations and a seventh run matching the first rest and probe readings from case 49.
Every line includes inputs, publication evidence and the control and candidate trajectories.

| Lines | Inputs |
|---|---|
| 1–3 | Seven original resistances on base, finer, finest grids |
| 4–5 | Eleven closely spaced resistances on base and finer grids |
| 6 | Finest check at 0.034, 0.035 and 0.036 m² K/W |
| 7 | Line 4 with synthetic paired readings from line 5, case 49 |

The base uses 24 article cells and 12 probe cells, with 1 s contact and 2 s rest steps.
Each refinement doubles the cells and halves the time steps. Lines 1, 2, 4 and 7 include
the additional `--refine` result. Only temperatures before use three enter the matcher.
Run from the repository root and replace 4 with the desired line. The reading plan is calculated
from the full set of scenarios before comparing the original report to the archive.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
python3 -IB -Werror - 4 <<'PY'
import json, runpy, sys
from pathlib import Path

rows = Path("docs/lab-notebook/cooling-rate/probe.jsonl").read_text().splitlines()
line = int(sys.argv[1])
if not 1 <= line <= len(rows):
    raise SystemExit("choose a line in the table")
row = json.loads(rows[line-1])
probe = runpy.run_path("docs/delivery/BD-554/probe_study.py")
actual = probe["run"](probe["foam"]["inventory"](), row["specimen"], row["base_test"], row["layout"],
                      row["study"], row["compression"]["assumptions"], row["readings"],
                      refine="refinement" in row, plan_readings=True, plan_next=row["readings"] is not None)
print(actual.pop("reading_plan"))
if "next_plan" in actual:
    print(actual.pop("next_plan"))
print(actual["refinement"]["combined"] if "refinement" in actual else actual["compatible"])
if actual != row:
    raise SystemExit("replay differs, check source identity and numerical differences")
PY
```

To reproduce the cross-grid table directly from the archived histories, run the following
from the same directory. Each row selects the number of earlier uses, whether to include
the surface temperatures after rest and whether to keep only the 60 s probe sample.

```sh
python3 -IB -Werror - <<'PY'
import json, runpy
from collections import Counter
from pathlib import Path

probe = runpy.run_path("docs/delivery/BD-554/probe_study.py")
rows = Path("docs/lab-notebook/cooling-rate/probe.jsonl").read_text().splitlines()
base, fine = map(json.loads, rows[3:5])
def channels(run):
    return probe["signals"](run["cases"], run["uniform"])
predicted, readings = channels(base), channels(fine)
gains = [c["gain_J_m2"][-1] for c in base["cases"]]
for uses, rest, single in [(1, False, False), (1, True, False), (1, True, True), (2, False, False), (2, True, False)]:
    counts = Counter()
    for i, case in enumerate(fine["cases"]):
        samples = [dict(use=u, channel=c, time_s=t, candidate_K=v[i][0], uniform_K=v[i][1])
                   for (u,c,t),v in readings.items() if u <= uses and
                   (rest if c == "rest_face" else not single or t == 60)]
        result = probe["compatible"](gains, predicted, base["study"]["error_K"], samples)
        actual = case["gain_J_m2"][-1]
        answer = "positive" if actual > 0 else "nonpositive"
        said = result["last_use"]
        counts["ambiguous" if said == "ambiguous" else "correct" if said == answer else "wrong"] += 1
        counts["outside"] += int(not result["minimum_gain_J_m2"] <= actual <= result["maximum_gain_J_m2"])
    print(uses, rest, single, counts)
PY
```
