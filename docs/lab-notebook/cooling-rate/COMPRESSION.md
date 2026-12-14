# Does the filled face still win under pressure?

**Measure probe contact on each surface before picking a layout.** The simulated 5 mm PUF-PCM5.0
face on 5 mm PUF beat the uniform control in all 32 comparisons with equal probe resistance.
In a follow-up at 50 kPa, changing only the resistance at the layered article's exposed face
made it win on the first contact and lose on the next two.

These are **Estimated** heat transfers. The study predicts the behavior of proposed articles.
No paired article outcomes were held out or measured. There is no validation, comfort or durability
claim. The [earlier comparison](LAYERS.md) used relaxed geometry throughout.

## What the experiment held fixed

Each square metre starts with 459.5 g of filled polyurethane foam and 219 g of plain foam.
The uniform control contains equal relaxed volumes of both throughout its depth. We compared
[six redistributions](../../delivery/BD-554/foam_layout.json) of those same quantities. A 303.15 K
probe touches the initially 293.15 K article for 300 s, three times, with 300 s rests. Only the probe
resets. The article unloads between contacts and carries its temperature and latent heat forward.

For each layout and use we subtracted the uniform control's heat uptake from the layout's. The
**score** is the smallest difference across the three uses, two local conductivity mixing rules,
freezing times of 60, 600 and 1,200 s and internal join resistances of 0 and 0.01 m² K/W.
The uniform control has no joins. Both probe resistances were initially 0.005 m² K/W.
Positive scores mean the design won every paired comparison in that run.

The [publication inputs](https://doi.org/10.3390/ma11101896) come from Gama et al. (2018),
CC BY 4.0. Their Table 3 supplies stress at 10% compression and compressive modulus for each
grade. The sealed input rows, identifiers, units, uncertainties and attribution travel with each
result. We used nominal values. Interpreting the modulus as the initial slope is an assumption.

| Grade | Stress at 10% | Modulus | Estimated strain at 50 kPa with the rational curve |
|---|---:|---:|---:|
| PUF-PCM5.0 | 167 kPa | 2,079 kPa | 2.56% |
| PUF | 55 kPa | 643 kPa | 8.95% |

Under that curve the two pure layers together compress from 10 mm to 9.425 mm at 50 kPa.
They retain their respective masses. We crossed two stress curves, two ways of sharing load in
mixed regions and two assumptions about conductivity during compression. The
[solver guide](../../delivery/BD-554/README.md#load-the-published-pu-foams) defines all eight
combinations. They carry no probability weights. The model assumes reversible compression at
fixed area and omits mechanical heating, creep, leakage, bonding material and permanent set.

## Pressure reduced the advantage

Each range spans the eight models on the finer grid. All entries are minimum paired gains in J/m².
The zero-strain column uses [the previous PU run](layouts.jsonl), line 13.

| Filled foam distribution | Zero strain | 1 kPa | 50 kPa |
|---|---:|---:|---:|
| Front half | +237.6 | +235.6 to +237.1 | +142.9 to +205.8 |
| Back half | −1,402.6 | −1,400.2 to −1,395.7 | −1,255.0 to −1,045.8 |
| Decreasing gradient | +192.4 | +190.6 to +191.9 | +108.9 to +164.4 |
| Increasing gradient | −1,395.0 | −1,393.1 to −1,390.3 | −1,279.0 to −1,148.1 |
| Outer quarters | −126.4 | −126.5 to −125.3 | −128.2 to −64.9 |
| Middle half | −577.3 | −576.9 to −575.3 | −557.5 to −484.6 |

The front half ranked first within every matched model. Doubling both cell counts and halving both
time steps changed its score by at most 0.33 J/m². At 50 kPa with the rational curve and equal stress,
switching from fixed conductivity to fixed sensible diffusivity changed the finer score from +188.0
to +145.7 J/m². In the latter case the limiting contact was use two, against a control taking up
8,106 J/m². That leaves a margin of about 1.8%. The front-loaded foam sometimes had **less** latent
capacity available after rest, by as much as 44.2 J/m² in the 50 kPa comparisons.

## Two different places for heat to meet resistance

We chose the front-loaded design for two follow-ups after seeing the first results.

1. **Between the layers.** We expanded the join grid to 0, 0.01, 0.02, 0.03 and 0.05 m² K/W,
   leaving both probe contacts alone. With the rational curve and equal stress, the minimum
   gain stayed positive at both pressures under both transport assumptions. The smallest
   finer-grid gain was +115.7 J/m².
2. **At the probe.** We restored the original two join values and held the uniform control's probe
   resistance at 0.005 m² K/W. At 50 kPa with the rational curve, equal stress and fixed diffusivity,
   we varied only the probe resistance on the filled face. We extended the range after the first
   three additional values stayed positive.

| Filled face to probe (m² K/W) | Base score (J/m²) | Finer score (J/m²) |
|---:|---:|---:|
| 0.005 | +146.0 | +145.7 |
| 0.006 | +142.7 | +142.4 |
| 0.010 | +128.3 | +128.2 |
| 0.020 | +82.9 | +83.2 |
| 0.030 | +21.8 | +22.5 |
| 0.040 | −62.0 | −60.4 |
| 0.050 | −197.5 | −195.7 |

At 0.040 on the finer grid, the weakest case used a 60 s freezing time, parallel local conductivity
and a 0.01 m² K/W join. The three heat differences were **+68, −58 and −60 J/m²**. The limiting
case changes across the sweep. These assumed resistances establish neither a measured range nor
an exact crossover.

**Deciding experiment.** Compare equal-inventory uniform, filled-face and reversed coupons at matched
nominal pressure. Measure each surface's probe resistance separately from the buried join, loaded
thickness, conductivity, phase curves and recovery after release. Record integrated heat on all
three contacts. A first-use test alone would miss the reversal above.

## Replay

[All 52 records](compression.jsonl) contain 2,688 paired cases and 8,064 use differences derivable
from the heat histories. Unmixed layers share one simulation across the two uniform mixing controls.
The comparisons share inputs and include grid refinements. Odd lines use 24 article cells, 12 probe
cells and 1 s contact and 2 s rest steps. Even lines use twice the cells and half the step sizes.

| Lines | Inputs in order, last choice varying fastest before grid refinement |
|---|---|
| 1–16 | 1 kPa, rational then secant, equal stress then equal strain, fixed conductivity then fixed diffusivity |
| 17–32 | Same order at 50 kPa |
| 33–40 | Expanded join grid, 1 then 50 kPa, fixed conductivity then fixed diffusivity |
| 41–52 | Filled-face probe resistance 0.006, 0.01, 0.02, 0.03, 0.04 and 0.05 m² K/W |

Run from the repository root. Change 50 to the line of interest. The simulator reloads the sealed
publications and uses only the selected inputs before comparing with the archived result.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
python3 -IB -W error - 50 <<'PY'
import json, runpy, sys
from pathlib import Path

rows = Path("docs/lab-notebook/cooling-rate/compression.jsonl").read_text().splitlines()
line = int(sys.argv[1])
if not 1 <= line <= len(rows):
    raise SystemExit("choose a line in the table")
row = json.loads(rows[line-1])
foam = runpy.run_path("docs/delivery/BD-554/foam_contact.py")
actual = foam["layouts"](foam["inventory"](), row["specimen"], row["base_test"], row["layout"],
                         [60., 600., 1200.], row["compression"]["assumptions"])
print(actual["choice_by_minimum_paired_heat"], actual["designs"]["loaded-front"]["worst_contact"])
if actual != row:
    raise SystemExit("different output, check source identity and numerical differences")
PY
```
