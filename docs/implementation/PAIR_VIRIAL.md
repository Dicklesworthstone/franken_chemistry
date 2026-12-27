# What can a pair of molecules tell us about a gas?

For nitrogen at 400 K the frozen calculation gives **−2.30 cm³/mol** for the second virial coefficient,
B₂. Reducing the electronic basis changes it to **+3.94 cm³/mol**. Even the sign depends on the calculation.

```sh
fchem screen virial 'N#N' --kelvin 400
fchem screen virial '[H][H]' --kelvin 30 --format json
```

At low molar density ρ, `P/(ρRT) = 1 + B₂(T) ρ + O(ρ²)`. Use mol/cm³ with the reported cm³/mol.
A negative B₂ means the first correction lowers the pressure at fixed density and temperature. The model
Boyle temperature is where that correction changes sign. Higher powers of density can still matter there.

| Input | Primary B₂ (cm³/mol) | Energy averaged first | Smaller basis | Model Boyle temperature |
|---|---:|---:|---:|---:|
| Nitrogen, 400 K | −2.29536 | +7.01300 | +3.93884 | 418.713 K |
| Hydrogen, 30 K | −55.22062 | −51.09989 | −32.63046 | 72.187 K |

**Estimated.** These figures reproduce a particular structure-only calculation. No measured fluid property
enters it. Familiarity with the gases cannot be excluded. The [original fluid screen](../delivery/FW-73/CHARTER.md)
failed for both gases. Nitrogen missed all three targets. Hydrogen met two and lacked an eligible boiling
reference. Replaying the calculation or changing a control does not change those results.

## What goes in

The staged command reads one SMILES with the native molecular graph library. It accepts another spelling
of the same molecule, such as `[N]#[N]`. The canonical molecule ID must match the graph on **each** table.
An isotope label, charge, change of bond order or extra fragment needs a different calculation.

The command uses the original [nitrogen](../delivery/BD-554/origin/frozen/N2/) and
[hydrogen](../delivery/BD-554/origin/frozen/H2/) counterpoise calculations. It checks their BLAKE3 digests
before reading the compiled grids. Each grid gives the calculated bond length and interaction energy
for rigid pairs at 21 separations. The main column is density-fitted MP2 with the aug-cc-pVTZ basis
and frozen nitrogen 1s cores. The primary angular rule uses 24 symmetry-weighted orientations.
The [surface calculation](../delivery/BD-554/origin/surface.py) describes the monomer optimization,
ghost basis and rotational quadrature. The native command runs without Python, PySCF or network access.

Use a plain decimal temperature from **20 to 5000 K for N₂**, **8 to 5000 K for H₂**. These are
calculation limits. The model cannot decide if the assumed molecule or gas is stable. It omits bond
flexibility, nuclear quantum effects and many-body interactions. Low-temperature hydrogen in particular
needs a separate treatment of its nuclear motion and spin populations.

## How to read the numbers

With `u = U/k_B` in kelvin and distance r in angstroms the integral is

```text
B₂ / (cm³/mol) = 0.602214076 × 2π ∫ r² ⟨1 − exp(−u(r,Ω)/T)⟩Ω dr
```

The factor converts cubic angstroms per molecule to cm³/mol using the SI Avogadro constant. The core
below 2.4 Å is closed. It contributes `0.602214076 × 2π × 2.4³/3`. Beyond 14 Å the potential is set to
zero. Each orientation has its own shape-preserving cubic interpolant. The radial integral uses
Gauss–Legendre nodes separately between adjacent knots. The weights include the radial Jacobian.

* `primary` uses the issued 16 nodes per interval. Subtract `attraction_magnitude_cm3_mol` from
  `repulsion_cm3_mol` to get `B2_cm3_mol`. Repulsion includes the core. Both terms are nonnegative.
* `quadrature_32` doubles the radial order. At 150 K in nitrogen, repulsion falls from 53.151373 to
  53.150858 cm³/mol and the attraction magnitude falls from 165.821870 to 165.821355.
  The changes cancel in B₂ to the precision shown. They still affect the fluid study below.
* `angular` reduces the angular rule to nine orientations. `basis` uses aug-cc-pVDZ including a new
  optimized bond. `hf` uses Hartree–Fock on the primary geometry. A null `Boyle_K` means the model had
  no crossing inside the search range.
* `sensitivity.mean_energy_first_B2_cm3_mol` takes the angular mean of the interpolated energy before
  applying the exponential. Convexity of the exponential makes this B₂ at least as large as the primary.
  In the nitrogen example the shortcut alone changes the sign.
* `sensitivity.sign` first checks radial agreement. A difference no larger than 10⁻¹⁰ of the sum of
  the magnitudes counts as a numerical tie. An unresolved sign on either radial rule or disagreement
  between them leaves the answer unresolved. A different sign or tie with either other MP2 control flags
  sensitivity. The HF and angular-mean diagnostics do not vote. Agreement cannot bound model error.

For inverse temperature b, the positive core contributes C/b to B₂/b. Each other term is a positive
weight times `(1 − exp(−bu))/b`, which cannot increase with b because `exp(x) ≥ 1 + x` for every real x.
The core makes the decrease strict. There is at most one positive Boyle root for the fixed quadrature.
The program bisects a sign change. It reports a floating-point estimate with same-ISA replay.

## A separate vapor–liquid question

The off-graph [research query](../delivery/BD-554/origin/query_fluid.py) requires a trusted staged
executable, NumPy and SciPy. Run it from the repository root. Here `fchem` is on the search path.

```sh
origin=docs/delivery/BD-554/origin
python3 -IB "$origin/query_fluid.py" --fchem "$(command -v fchem)" 'N#N' --kelvin 155
python3 -IB "$origin/query_fluid.py" --fchem "$(command -v fchem)" '[H][H]' --kelvin 25
```

At 155 K the primary nitrogen calculation gives liquid and vapor at **2.748 MPa**. The smaller basis
gives a single fluid at that temperature. The same disagreement occurs for hydrogen at 25 K, where
the primary saturation pressure is **0.509 MPa**. The result sets `MP2_controls_disagree` in both cases.
The `state` field says whether coexistence is possible at this temperature. To ask about a particular
sample, add one of the following conditions. There is no solid phase in this study.

```sh
python3 -IB "$origin/query_fluid.py" --fchem "$(command -v fchem)" 'N#N' --kelvin 155 --pressure-pa 1000000
python3 -IB "$origin/query_fluid.py" --fchem "$(command -v fchem)" 'N#N' --kelvin 155 --pressure-pa 6000000
python3 -IB "$origin/query_fluid.py" --fchem "$(command -v fchem)" 'N#N' --kelvin 155 --density-mol-l 10
```

* At 1 MPa the primary calculation gives vapor at 0.85150 mol/L. At 6 MPa it gives liquid at
  21.03629 mol/L. The solver selects the stable branch on the appropriate side of saturation and
  checks the pressure residual and positive stiffness. At saturation, temperature and pressure
  alone cannot decide the amounts. The query then asks for a density.
* A rigid vessel containing 10 mol per liter separates in this model. Vapor holds **17.765% of
  the molecules** and occupies **57.676% of the volume**. The vapor volume fraction is
  `(n_liquid − n_total) / (n_liquid − n_vapor)`. Multiplying by `n_vapor / n_total` gives the mole
  fraction. Both volume and mole balances must close. The liquid and vapor densities are those
  at the common pressure. Evaluating the homogeneous equation at the overall density inside
  this interval would give the wrong pressure.
* Read `primary.sample` alongside `controls` and `MP2_sample_disagreement`. The smaller basis
  gives a single fluid for all three samples, with both fractions null. Fractions describe
  this model's fluid phases only. A pressure within the larger of 10⁻⁸ relative or twice the
  pressure residual of saturation, or a density within 10⁻⁸ relative of either endpoint, refuses
  to assign a phase. These thresholds guard numerical resolution.

The CLI input digest stays the same when only the pressure or density changes. The research
query's `request_sha256` also binds the grid digests and the mechanical constraint including units.

The query checks the command envelope, molecule, temperature, grid digests, two virial terms and zero
against a fresh calculation with the original SciPy interpolator. It gives the native split to the
[issued fluid solver](../delivery/BD-554/origin/fluid.py) at the requested temperature. That additional
model assumes hard spheres with volume equal to a quarter of the repulsive contribution and an attraction
chosen to reproduce B₂. Many dense-fluid models can have the same B₂. The critical point and boiling
point at 101325 Pa use the original temperature search. The heat calculation differentiates at fixed
number density. The output includes both pressure and chemical-potential residuals at coexistence.
A degenerate or numerically unresolved split refuses.

## Boiling at a chosen pressure

Use `--boil-pa` by itself to solve for the saturation temperature. This calculation cannot determine
how much of either phase is present.

```sh
python3 -IB "$origin/query_fluid.py" --fchem "$(command -v fchem)" 'N#N' --boil-pa 1000000
python3 -IB "$origin/query_fluid.py" --fchem "$(command -v fchem)" '[H][H]' --boil-pa 1000000
```

At 1 MPa these are estimates from the frozen dimer calculations.

| Gas | Primary temperature (K) | Heat of vaporization (J/mol) | dT/d ln P (K) | Smaller basis at 1 MPa |
|---|---:|---:|---:|---|
| N₂ | 135.389 | 7810.2 | 16.102 | 121.498 K |
| H₂ | 27.762 | 494.5 | 4.663 | Above critical pressure |

The smaller basis for hydrogen puts its critical pressure at about 0.811 MPa. The expectation
that it would also give a lower boiling temperature at 1 MPa failed. Its `saturation` is null.
Hartree–Fock has no critical point in the search for either gas. If the primary calculation lacks
a distinct boiling point, the query refuses. A control never fills in the answer.

The program resolves the graph at 300 K, a common point in both supported ranges. It then solves
each pressure equation on its own surface. At each root it runs the native CLI again, checks the
input identity and requires the returned pressure to agree within 10⁻⁸ relative. The control inputs
therefore have their own digests. The local slope is `P T (V_vapor − V_liquid) / ΔH` with molar
volumes in m³/mol. For a small fractional pressure increase, multiply the slope by that fraction
to estimate the temperature increase. Both this derivative and the heat depend on the fluid model.

To challenge the model, measure the low-density pressure slope independently at controlled temperatures.
A comparison at finite density also needs separate saturation and heat measurements. No result here
authorizes a material card, a design choice, a change to a frozen score or a write to the measured corpus.

```sh
python3 -IB "$origin/test_query_fluid.py" --fchem "$(command -v fchem)"
python3 -IB "$origin/test_frozen.py"
```
