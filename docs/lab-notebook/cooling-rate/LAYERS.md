# Does a loaded surface improve cooling on reuse?

**A testable design for a long rest is a 5 mm PW05 face on a 5 mm P05 backing.** At a five-minute
rest, the uniform control won the repeated-contact comparison. At a twenty-minute rest the layered
design's smallest gain over ten contacts was about 436 J/m² on the original grid. The gain
disappeared in a separate test with more resistance between the foams.

All contact results are **Estimated**. The articles were simulated. No new material, adhesion,
comfort, manufacturing process or mechanical performance has been demonstrated.

## Holding the ingredients fixed

For each square metre we allocated 0.40 kg of PW05 and 0.64 kg of P05. All seven arrangements have
1,481.6 J/(m² K) of sensible heat capacity and 10,040 J/m² of latent capacity. The uniform control
contains equal volumes of the two foams at every depth. The counterfactual assumes additive volumes,
unchanged local properties and zero strain. It excludes adhesive mass, voids and material lost in processing.

We ran [six layouts](../../delivery/BD-554/foam_layout.json) against that control. The probe starts at
323.15 K and the foam at 300.15 K. Each 300 s contact uses a newly conditioned probe. The foam carries
its temperature and phase state across uses. We compared the two local conductivity rules, freezing
times of 60, 600 and 1,200 s, and internal boundary resistances of 0 and 0.01 m² K/W. These are alternative
assumptions. They have no assigned probabilities.

Each entry below is the **minimum paired difference** in heat entering the front face, in J/m², across
all three contacts and all these assumptions. The reference is the uniform distribution under the
same conditions. A negative value means the layout lost at least once.

| Filled foam distribution, probe side first | 300 s rest | 300 s rest, finer grid |
|---|---:|---:|
| Front half | −570 | −567 |
| Back half | −2,238 | −2,233 |
| Decreasing gradient | −948 | −946 |
| Increasing gradient | −2,595 | −2,592 |
| Outer quarters | −1,031 | −1,028 |
| Middle half | −1,694 | −1,689 |

### Where the first-use gain went

Under the parallel conductivity rule, 1,200 s freezing and 0.01 m² K/W at the join, the front-loaded
sample absorbed 860 J/m² more on the first use. It stored 1,520 J/m² more in the phase change and about
660 J/m² less as sensible heat. After five minutes of rest it had 1,207 J/m² less latent capacity
available than the control. On use three the latent contribution fell 578 J/m² below the control.
The sensible difference was only +8 J/m². The rear boundary was insulated during contact.

### What changed with a longer rest

We kept the two strongest nonuniform layouts from the first comparison for a ten-use check.
We then tried a 1,200 s rest from the [earlier recovery study](../../delivery/BD-554/README.md#compare-recovery-intervals).
These follow-ups use selected designs and previously explored conditions.

| Minimum paired gain over ten contacts (J/m²) | Front half | Decreasing gradient |
|---|---:|---:|
| 300 s rest | −570 | −948 |
| 1,200 s rest | +436 | −309 |

With the longer rest, the front-loaded sample's weakest gain occurred on use four. The finer
grid gave +434 J/m². The sample still had up to **759 J/m² less** latent capacity available after
rest on the original grid. More heat entered the sample but it did not consistently recover as much
unused capacity. The results do not establish simultaneous improvement in cooling and recovery.

We next varied only the internal boundary resistance for the front-loaded design over three contacts
at the longer rest. The minimum paired gains were +261, +81 and −285 J/m² at 0.02, 0.03 and
0.05 m² K/W respectively. These observations do not locate an exact cutoff.

### Checks with the other published inputs

At 300 s rest, the front-loaded layout gave the largest minimum paired heat gain for both remaining
pairs. Against its own uniform mixture, PW1/P1 gained 53 J/m² (47 finer), and PUF-PCM5.0/PUF gained
238 J/m² (238 finer). Neither consistently had more available latent capacity after rest. The PU
comparison used 293.15 to 303.15 K and an assumed 2 K freezing shift. The pairs have different material
inventories and operating windows. These are sensitivity checks, with no independent outcome labels.

The original composite properties come from [Sobolciak et al.](https://doi.org/10.3390/polym13121987)
and [Gama et al.](https://doi.org/10.3390/ma11101896), both CC BY 4.0. The records retain individual
source identifiers and attribution. None of the layout predictions are measured properties.

**Decisive experiment.** Compare equal-inventory uniform, face-loaded and reversed coupons.
Measure the interface resistance separately under the applied load, loaded conductivity and phase
curves in both directions. With matched initial temperatures and probe contact resistance, record
the heat integral on every contact, especially uses three and four, and measure the residual latent
inventory after each rest. Compare mechanical response and bond durability before selecting a material.

## Replay

The [solver guide](../../delivery/BD-554/README.md#compare-layers-at-fixed-inventory) gives the first
command and input definitions. [The 13 records](layouts.jsonl) contain per-use heat and recharge,
uniform controls, inputs and source rows. Each finer grid doubles the two cell counts and halves
the contact and rest time steps.

| Lines | Cases |
|---|---|
| 1–2 | PW05/P05, all six designs, three uses, 300 s rest, base and finer |
| 3–4 | Two selected designs, ten uses, 300 s rest, base and finer |
| 5–6 | Two selected designs, three uses, 1,200 s rest, base and finer |
| 7–8 | Two designs at base resolution, then front-loaded alone at finer resolution, ten uses, 1,200 s rest |
| 9 | Seven internal contact resistances, front-loaded alone, three uses, 1,200 s rest |
| 10–11 | PW1/P1, all designs, three uses, 300 s rest, base and finer |
| 12–13 | PUF-PCM5.0/PUF, all designs, three uses, 300 s rest, base and finer |

To replay any one line, choose its number in the following example from the repository root.
The program reads the supplied inputs and the sealed publication packs. It uses the saved heat
outputs only for comparison after simulation.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
python3 -IB -W error - 7 <<'PY'
import json, runpy, sys
from pathlib import Path

path = Path("docs/lab-notebook/cooling-rate/layouts.jsonl")
rows = path.read_text().splitlines()
line = int(sys.argv[1])
if not 1 <= line <= len(rows):
    raise SystemExit("choose a line in the table")
record = json.loads(rows[line-1])
foam = runpy.run_path("docs/delivery/BD-554/foam_contact.py")
result = foam["layouts"](foam["inventory"](), record["specimen"], record["base_test"],
                         record["layout"], [60., 600., 1200.])
print(result["choice_by_minimum_paired_heat"])
for name, design in result["designs"].items():
    print(name, design["worst_contact"])
if result != record:
    raise SystemExit("different output, inspect input identity and numerical differences")
PY
```
