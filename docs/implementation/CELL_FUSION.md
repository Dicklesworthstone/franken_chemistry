# Melting from a finite set of states

Use this calculation when you can list the states of a liquid and each competing crystal
at a given pressure. The same inputs work for [pure melting](FUSION.md) and for the pure
components of an [ideal mixture](LIQUIDUS.md). The molecular graph identifies the substance.
You supply the phases and the states. A missing phase can change every answer below.

## The same melting temperature can hide different heats

From the repository root, run the [two-level liquid](../../annex/fchem-cli/examples/inputs/levels.json).

```bash
fchem screen fusion annex/fchem-cli/examples/inputs/levels.json --origin synthetic --source 'invented cells'
```

All cells have volume 100 Å³ and contain one molecule. The crystal has one state with zero
energy. The liquid has one state at 0.02 eV and two at 0.04 eV. These are invented numbers.
Write `x = exp(−0.02 eV / kT)`. The common pressure factor cancels. Equal Gibbs energies
require equal partition sums, so `x + 2x² = 1`. The physical solution is `x = 1/2`.

| Liquid states per cell | Condition for melting | Temperature (K) | Heat (J/mol) |
|---|---|---:|---:|
| One at 0.02 eV and two at 0.04 eV | x + 2x² = 1 | 334.835615 | 2894.56 |
| Four at 0.04 eV | 4x² = 1 | 334.835615 | 3859.41 |

In the first liquid each level has half the total probability at melting. The mean energy
is 0.03 eV per molecule. In the second it is 0.04 eV. A melting temperature by itself
cannot determine the energy available for cooling. To try the second case, replace the
liquid with one row.

```bash
jq '.inputs.phase_data.liquid = [{"energy_eV":0.04, "volume_A3":100, "degeneracy":4}]' \
  annex/fchem-cli/examples/inputs/levels.json |
  fchem screen fusion - --origin synthetic --source 'one invented liquid level' --format json
```

Holding the *whole-cell* energies and counts fixed while declaring **two** molecules in
every cell leaves the crossing unchanged and halves the molar heat. This describes a
different model. To represent two independent copies of a cell, multiply the partition
sums, which includes the ways of distributing the two molecules over the levels.

## Pressure can move the crossing

Each state contributes `d exp(−h/kT)` to its phase sum Z. Here d is its degeneracy and
`h = E + pV` for the entire cell. Use 1 eV = 1.602176634 × 10⁻¹⁹ J and 1 Pa Å³ = 10⁻³⁰ J.
A phase containing m molecules per cell has molar Gibbs energy `−RT ln(Z)/m`. Its molar
enthalpy and volume are the probability-weighted means of h and V times the Avogadro
constant divided by m. Use the liquid minus the crystal for each difference.

In the second case above, change only the liquid volume to 110 Å³ and set the pressure
to 160217663.4 Pa. The pressure work adds 0.01 eV to the gap, so melting moves from
334.836 to 418.545 K. At that crossing ΔV is about 6.022 cm³/mol and the local slope
`T ΔV / ΔH` is about +0.522 K/MPa. One MPa cm³ equals one joule. Reducing the liquid
volume below the crystal volume gives a negative slope if the heat stays positive.

`fchem.screen-cell-fusion.v1` gives a temperature and heat interval over all possible
last crystals. For each such crystal, use its own `tm_K`, `fusion_J_mol`,
`delta_V_cm3_mol` and `dTm_dP_K_MPa`. The slopes assume fixed energies, volumes and
counts. Tied forms can have different slopes. Do not average them or use a local
derivative to extrapolate across a change of crystal.

## Mole amounts and cell counts are different

```bash
fchem screen liquidus annex/fchem-cli/examples/inputs/level-mixture.json --origin synthetic --source 'invented cells'
```

The [mixture](../../annex/fchem-cli/examples/inputs/level-mixture.json) uses the second
spectrum above for both components at equal volume. The first has one molecule per cell
and the second has two. Both pure substances melt at 334.836 K. In an ideal liquid with
mole fraction y, the liquid gains the mixing term `RT ln(y)` per mole of molecules.
A crystal cannot lower the free energy when `yᵐ ≤ Z_liquid / Z_crystal`.

For a first-component mole fraction y the two left sides are y and (1 − y)². Both right
sides equal `4 exp(−0.04 eV / kT)`. Minimizing the larger left side puts the continuous
solution at `(3 − √5)/2`. Compare the adjacent integer allocations out of 100 portions.
At 38/62 the larger side is 0.3844, set by the second component. At 39/61 it is 0.39.
Moving farther in either direction only increases it. The best integer liquidus lies
between **198.167464 and 198.167465 K**. Only the second crystal melts last.

At 199 K the caps are 38 and 62. At 197 K they total only 98, so no allocation works.
If you instead set both cell sizes to one, the minimum is at 50/50. In
`fchem.screen-cell-liquidus.v1`, `cells` identifies the components described by finite
states. Other components may use molar functions. `recipe` always counts equal mole portions.

## Combining cell energies with molar functions

Keep the second component of the mixture above. Replace the first one's cell spectrum by
molar functions with liquid minus crystal free energy `12000 − 40T` J/mol. The two substances
share a pressure and a temperature range. Their absolute energy zeros need not agree.

```bash
jq '.inputs.target_K = 235 | .inputs.components[0].phase_data = {
  pressure_Pa:100000, grid_K:[100,480],
  liquid:{g_ref_J_mol:[8000,8000], h_J_mol:[[12000,12000],[12000,12000]]},
  crystals:{gamma:{g_ref_J_mol:[0,0], h_J_mol:[[0,0],[0,0]]}}
}' annex/fchem-cli/examples/inputs/level-mixture.json |
  fchem screen liquidus - --origin synthetic --source 'invented cells' --format json
```

The caps at 235 K are 26 and 74. Only **26/74** works. The last crystal is now gamma,
at about 234.374 K. At 234 K the caps sum to 99. If the starting molar Gibbs energy is
instead anywhere in [7800, 8200] J/mol, the first cap at 235 K ranges from 20 to 33.
Eight allocations remain possible and none works for the whole range. The model reports
`unresolved`. The 24/76 recipe has the smallest upper bound, about 240.646 K. Its own
lower bound is about 239.866 K. The much lower 228.206 K bound on the optimum belongs
to a different allocation. Keep the two intervals separate when choosing a recipe.

## What to supply and what can fail

* Use the same wrapper, source declaration and graph checks as for molar data. Each
  `phase_data` uses **one** convention throughout a substance. Give `molecules_per_cell`
  as an integer from 1 to 1000000, a `liquid` array and a `crystals` object with 1–32
  named arrays. Use the same molecule count and counting measure for every phase.
* Give 1–1024 rows per array. Use plain JSON numbers. Each row has `energy_eV` (magnitude
  at most 10⁷, up to 20 decimal places), positive `volume_A3` and integer `degeneracy`
  from 1 to 10¹². Give energy before pressure work. Count each distinct state once.
  A common shift of all energies or a common replication of all states cancels. An
  independent replication of only the liquid changes its entropy.
* Use positive absolute `pressure_Pa`. Both pressure and volume have at most six decimal
  places and magnitude at most 10¹². Their product must not exceed 10¹⁸ Pa Å³.
  Give 2–256 strictly increasing positive temperatures in `grid_K`, at most 10⁶ K with
  at most six decimal places. The outer temperatures define the interval to check.
  The calculation evaluates the sums between nodes. No interpolation of levels is needed.
* The program combines levels of equal h while keeping the mean volume at that h.
  It subtracts each phase's lowest h before summing and retains the difference of the
  two minima. Logarithms and exponentials use directed bounds. Even a very small
  Boltzmann weight has an upper bound. The reported rounding covers the supplied model.
* Within each phase the enthalpy increases or stays constant with temperature because
  its derivative is proportional to the variance of h. This need not hold for a
  difference of enthalpies. The calculation bounds the liquid and solid separately,
  subdividing until positive fusion heat is established throughout the range. If the
  excitation levels and relative counts match, their common contribution cancels exactly.
  A changing sign, inadequate resolution or a missing bracket can cause refusal.
* The request has a shared budget of 2097152 level visits, including an allowance for
  temperature searches. A large set of phases can exceed this limit even when each
  phase fits. Combine genuinely identical states or choose a narrower justified range.
  Never drop a competing phase to get an answer.

The calculation gives an **Estimated** result conditional on the supplied inventory and
its normalization. It cannot check completeness, sampling, the identity of a phase or
convergence to the bulk limit. No measurement, validation or write to the measured
corpus follows. To compare the first example with the original research calculation, run
`python3 -IB docs/delivery/BD-554/thermal.py - < annex/fchem-cli/examples/inputs/levels.json`.
