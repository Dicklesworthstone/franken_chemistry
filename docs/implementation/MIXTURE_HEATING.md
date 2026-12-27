# Does mixing help over a particular heating interval?

Two preparations contain exactly the same amounts of each substance. One lets them mix in a
single liquid. The other keeps each substance in its own compartment. How much equilibrium
heat does each take up at fixed pressure, from a specified start to the target temperature?

```sh
F=annex/fchem-cli/examples/inputs/partial-melt.json
fchem screen liquidus "$F" --origin synthetic --source 'invented mixture' --fractions --heat-from 210K
```

`--heat-from` needs a number followed by `K`, with no intervening space. The first temperature
of the supplied phase data is allowed. The start must be below `target_K` and inside the
common temperature range. No extrapolation is made. You can also ask for the
[first and last melting temperatures](SOLIDUS.md) with `--solidus`.

## Changing only the window can reverse the answer

The [synthetic input](../../annex/fchem-cli/examples/inputs/partial-melt.json) describes the
[four-component example](PHASE_FRACTIONS.md). The chosen charge has 10, 30, 30 and 30 mole
portions. Each pure feed melts at 300 K with a 12000 J/mol jump. Phase heat capacities are
zero in this example. In the pooled charge the first liquid appears near 232.891 K.

| Temperature interval | Pooled, J/mol | Separate, J/mol | Pooled minus separate, J/mol |
|---|---:|---:|---:|
| 210 K to 235 K | 5794.249 | 0 | +5794.249 |
| 235 K to 310 K | 6205.751 | 12000 | −5794.249 |
| 210 K to 310 K | 12000 | 12000 | 0 |

At 235 K the pooled charge is about 48.2854% liquid by mole. That much melting has already
occurred when the second interval starts. To repeat the second calculation, change only
`target_K` to 310 in the input and the start to `235K`. This command leaves the input file intact.

```sh
python3 -IB -c 'import json, sys
from pathlib import Path
d = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
d["inputs"]["target_K"] = 310
print(json.dumps(d))' annex/fchem-cli/examples/inputs/partial-melt.json |
  fchem screen liquidus - --origin synthetic --source 'invented mixture' --fractions --heat-from 235K
```

The recipe is selected to minimize the last-melt temperature subject to whole mole portions.
The heat comparison keeps that recipe fixed, even if another recipe would absorb more heat.

## Read the heating record

All heats refer to **one mole of the original feed**. `pooled_J_mol` and `separate_J_mol` give
changes in enthalpy. They include changes within a phase and transitions between forms wherever
the input represents them. `gain_J_mol` is the paired difference. `comparison` names the larger
uptake only when the gain has a strict sign throughout its bounds. An interval containing zero
gives `unresolved`, including an exact tie.

`initial_liquid_mole_fraction` and `final_liquid_mole_fraction` refer to the pooled charge.
If an endpoint permits coexistence at several amounts, all those possibilities must fit in
the answer. At exactly 300 K in the example the separate preparation can have absorbed
anything from zero to the full heat of fusion. A thermometer alone cannot resolve that tie.

`mixing_change_J_mol` is already in the pooled result. For a binary
[regular liquid](REGULAR_LIQUID.md) the molar excess Gibbs energy is W x(1−x). With W constant
at fixed pressure, the excess enthalpy has the same expression. Multiply by the fraction of
the feed actually liquid. The composition x is the composition **of that liquid**. A completely
solid charge has zero contribution. Heating from one fully liquid state to another gives zero
change in this term even for an uncertain W.

## Balance and bounds

Write nᵢ for moles of component i, sᵢ for moles still solid and N for the total moles of feed.
The [phase balance](PHASE_FRACTIONS.md) gives the pooled amounts. In a separate compartment
compare the undiluted liquid to the lowest Gibbs energy among the pure crystals. Allow the
full solid amount range when the preferred phase is uncertain. Different forms can coexist
at a transition even when their enthalpies differ.

At either endpoint the supported terms in the charge enthalpy are

```text
H = Σᵢ [(nᵢ−sᵢ) hᵢ,liquid + sᵢ hᵢ,solid] + W a b / (a+b).
```

The last term applies only to the pooled regular liquid. Here a and b are the two dissolved
amounts. The factor a b / (a+b) increases in each argument and vanishes at zero liquid.
Subtract the two endpoint factors before multiplying by the common W. The reported heat is
(H at target − H at start) / N.

* Within each component, changing the energy zero shifts the two endpoint enthalpies by
  the same amount. Use one solid inventory and its exact complement for the liquid.
* For a single candidate solid, the difference between preparations also follows from the
  difference in solid amounts times the pure fusion enthalpy. Intersect this paired bound
  with direct subtraction. Keep independent bounds if rival crystals may have different
  enthalpies.
* Molar H at a grid point uses the supplied bounds tightened by nonnegative heat capacities.
  In between use the earlier lower and later upper enthalpies. A cell uses the mean of
  E + pV with the same state weights as its Gibbs energy, relative to a fixed ground state.
  Convert a mole of cells to a mole of molecules before weighting. The additional evaluations
  count against the original cell budget.
* At fixed amounts in each phase, G is concave in temperature. Minimizing over feasible
  allocations preserves concavity. Hence H cannot decrease on equilibrium heating at
  constant pressure. Intersect each heat with that constraint. Round outwards to a
  millionth of a joule per mole.

## What this comparison leaves open

A term common to every phase of one species cancels from its melting calculation and the
paired gain. Its change with temperature can still affect **both** heat totals. For instance,
cell spectra that leave out kinetic contributions give only the change represented by the
included states. A heat total needs consistent caloric references and all relevant terms.

These are conditional **Estimated** results. To test them, compare matched compositions and
thermal histories at the same pressure. Identify the coexisting phases, measure enthalpy
changes over the chosen interval on the same molar basis and check that the endpoints have
equilibrated. A finite heating ramp or a short touch can give a different ordering. The
calculation makes no claim about cooling rate, recharge, contact time or product performance.
