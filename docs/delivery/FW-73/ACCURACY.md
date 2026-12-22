# How accurate does a melting point need to be?

FW-73.01. These are model results (Estimated) under assumed conditions. They set a research target. They do not
qualify a material.

## Answer

| Decision | Melting point error that cannot change it | Fusion heat error that cannot change it |
|---|---|---|
| Which of two PCMs absorbs more heat in **30 minutes** | 0.8 K if their fusion heats differ by 10 J/g, 1.8 K for 25 J/g, 3.0 K for 50 J/g | 13 J/g if their melting points differ by 1 K, 29 J/g for 2 K, 50 J/g for 3 K |
| The same, in the **first minute** | 0.5 K for 10 J/g, 1.1 K for 25 J/g, 1.9 K for 50 J/g | 22 J/g for 1 K, 57 J/g for 2 K, 132 J/g for 3 K |
| The same, over **8 hours** | Any error that keeps both between 24 and 32 °C, because both melt fully | Any error smaller than the difference between them |
| Whether a PCM gives back 90% of its heat overnight | The melting point, minus supercooling, minus room temperature, minus 1.1 K | Up to 50 J/g moves the limit by less than 0.1 K |

The first three rows compare a rival with the PCM of the foam study: 25.7 °C and 103.4 J/g, both per gram of PCM. The
rival melts higher and has the larger fusion heat. If both values are uncertain, their errors share the budget.

For 80% or 95% recharge, replace 1.1 K with 0.8 K or 1.2 K.

![Heat absorbed in 30 minutes against melting point](accuracy.svg)

## What it means

- **A lower melting point absorbs more heat until it stops recharging.** In a 22 °C room without supercooling, the best
  melting point is about 24 °C and the recharge limit is 23.1 °C. A choice made for heat alone lands about 1 K from failure.
- **A safety margin costs little.** At 100 J/g, moving from 26 to 29 °C loses 7% of the 30-minute heat.
- **Supercooling counts kelvin for kelvin.** A PCM that freezes 4 K below its melting point needs a melting point 4 K
  higher. The PCM of the foam study has 2.6 K to spare in this room, for supercooling and error together. The study's
  rows give no supercooling.

## Are current predictions good enough?

| Prediction | Error seen so far | Good enough? |
|---|---|---|
| Neighbour rule, n-alkanes | 0.63 and 0.78 K on average, 11 of 11 within 3 K in each of two compilations | For recharge with 3 K to spare, yes. For a 30-minute ranking, only when fusion heats differ by at least 10 J/g at the typical error, or 50 J/g at 3 K |
| Neighbour rule, even fatty acids and alcohols | 1.45 K on average, 18 of 20 within 3 K | For recharge with 3 K to spare, usually. For a 30-minute ranking, not between similar PCMs |
| Fusion heat | One estimate, 14.7% too high | 14.7% of 103 J/g is worth about 1.2 K of melting point. One case says little about the next |
| Supercooling | No prediction | No. This is the largest gap for the recharge decision |

The definition matters as much as the model. For one C22 acid grade, switching from onset to peak moved the reported
melting point by 5.87 K. State which one a prediction means before scoring it.

Sources: [CRYSTAL.md](../../lab-notebook/thermal-memory/extension/CRYSTAL.md),
[TRANSFER.md](../../lab-notebook/thermal-memory/extension/TRANSFER.md),
[RESULTS.md](../../lab-notebook/thermal-memory/RESULTS.md) and
[ACID_COMPARISON.md](../../rigor/ACID_COMPARISON.md).

## What the answer depends on

[scenario.toml](scenario.toml) gives each value with its source or marks it as an assumption. The foam properties are
measured (PMC6212961). The skin, cover, room, layer thickness and times are assumed. One change at a time:

| Change | Fusion heat worth 1 K, 30 minutes (J/g) | Recharge margin above room (K) |
|---|---:|---:|
| As fixed | 17 | 1.1 |
| Layer 15 mm | 3 | 1.1 |
| Layer 50 mm | 16 | 2.1 |
| Skin 32 °C | 28 | 1.1 |
| Skin 36 °C | 12 | 1.1 |
| Contact resistance 0.01 m²K/W | 15 | 1.1 |
| Contact resistance 0.10 m²K/W | 26 | 1.1 |
| PCM fraction 0.30 | 18 | 1.4 |
| Melting range 1 K | 17 | 0.6 |
| Melting range 5 K | 17 | 2.0 |
| Recharge 4 h | 17 | 1.4 |
| Covered during recharge | 17 | 1.2 |

The middle column averages over the first 3 K above the reference. Room temperatures of 20 and 24 °C and a 12-hour
recharge change neither column at this precision.

- The **30-minute ranking depends mainly on assumed values**: layer thickness, skin temperature and contact resistance.
  A measurement of heat flow and surface temperature with a person or a warm plate on the real layer would replace them.
- The **recharge margin depends mainly on the melting range**. A slow heating and cooling scan of the actual capsules
  would give that range and the supercooling together.

## Limits

- The bead names the staged Rust commands as inputs. None of them melts a PCM during contact: `thermal contact` covers
  sensible heat, and `coupled_recharge` treats the specimen as one temperature. The sweep uses the BD-554 slab solver
  instead, whose own tests compare it with exact melting solutions.
- Heat flows through the thickness only. The skin stays at one temperature. Properties do not change on melting.
- Freezing follows the melting curve shifted down by the supercooling. Real capsules freeze at random times, so a slow
  freezer could miss the limit even above it.
- The foam starts in equilibrium with the room on warming. All 841 points were evaluated and none was refused.

## Replay

```sh
python3 -IB docs/delivery/FW-73/accuracy.py --check   # recomputes and compares with result.json, about 20 s
python3 -IB docs/delivery/FW-73/test_accuracy.py      # 12 tests, about 15 s
```

Both need NumPy and SciPy, and `--check` needs `b3sum`. The stated resolution is 0.1 K and 3 J/g. Halving the grid
moves every boundary by less than that.
