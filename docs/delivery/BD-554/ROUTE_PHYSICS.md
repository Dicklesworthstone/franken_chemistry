# Reproduce the cooling-route checks

From the repository root with Python and `b3sum` available, run

```sh
python3 -IB -Werror docs/delivery/BD-554/check_route_physics.py
```

This runs the [decision check](ROUTE_SELECTION.md) and the three additional comparisons
below without a network connection, simulator or study files. It verifies the original
recipe hashes. Standard output is a JSON report. Standard error records elapsed time,
peak process memory and exit status. Use the following optional inputs.

* `--ledger PATH` exclusively creates a new JSONL file on the build SSD.
  Each row contains bath K, milligrams of carrier in the M, T and separate cells,
  rational lever result, solver result and absolute residual. Heat units are J/g active.
  The same digest is computed in memory when the option is absent.
* `--study-dir DIR` also replays both [exposed studies](CLEARING.md#replay) from
  the local private workspace and checks the full archived report hashes. An explicit
  replay failure exits nonzero. With no directory the report marks this evidence absent.
* `--commands` reads the original command and arm list from standard input. For example,
  the following reversed slot order in grams must reproduce the default milligram ledger.
  A missing arm exits 2. Only the issued command is supported.

```json
{"unit":"g","slots":{"B_carrier":"11.358","A_carrier":"1.588","B_thymol":"35.642","A_menthol":"51.412"},"arms":["isolated","all_T","all_M","issued"]}
```

The offline material cards are synthetic. For each bath, compute saturation by a
46-digit decimal exponential. Verify the full-liquid final state and excess initial
crystals. For each bed the lever rule dissolves x/(1−x) moles of solute per mole of
carrier. After rounding saturation, use rational arithmetic throughout that calculation.
Compare the resulting affine heat to the general equilibrium solver on 12,947 edge
commands and two three-cell commands per bath. Require an absolute discrepancy below
10⁻⁹ J/g. The separate comparisons test [reciprocal-temperature integration](ROUTE_WINDOW.md)
with a change of slope and a [reference cycle](ROUTE_REFERENCE.md) in both directions.
The latter includes a shared baseline and a latent step.

The embedded `decision_receipt` preserves the independent early commitment and each scenario's
submitted devices, timing and split counts, release digest, scored contrasts and refusal. A refused
input supplies zero scored comparisons. Reordering and unit conversion repeat a single scenario.

Eight mutations check the typed refusals for a persistent crystal, changed pooled
phase, omitted transition, censored vapor, truncated signal, timing error, hardware
heat and a stronger simple competitor. The calculations supply no physical heat
observations. Experimental validation and independent release remain open.
