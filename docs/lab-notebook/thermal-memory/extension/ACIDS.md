# Why did hexanoic and docosanoic acid miss?

**Estimated, exploratory.** Both [original Bradley failures](TRANSFER.md#what-caused-the-two-earlier-misses)
stand. We can locate the C6 error in the extrapolation and show that the C22 verdict depends on which
records represent pure fusion. We lack the phase free energies needed to predict either temperature
from molecular physics. [Computed checks](acid-checks.json) · [Replay code](acid_equilibrium.py)

## Hexanoic acid (C6)

Both parts of the forecast extrapolate from the long-chain side. The fixed-offset model transfers a
[long n-alkane relation](https://nvlpubs.nist.gov/nistpubs/jres/066/3/V66.N03.A05.pdf) to an acid and uses C10.
The second model extrapolates the reciprocal gap to the same 414.3 K limit from C10 and C12.
Against the [WebBook median](https://webbook.nist.gov/cgi/cbook.cgi?ID=C142621&Mask=4), the two errors are
−3.65 K and −5.82 K. **Every convex combination misses by more than 3 K.** The frozen 80/20 combination
gives 265.12 K, low by 4.08 K. Its Bradley error stays at −5.03 K when any one of five records is omitted.

At fixed pressure, write ΔG = G(liquid) − G(stable solid). Fusion requires ΔG = 0. Locally,
dΔG/dT = −ΔS, so a positive perturbation to ΔG raises an ordinary fusion temperature by approximately
δΔG/ΔS. Neighboring molecules' melting points tell us where *their* free energies cross. They leave
the target's relative entropy and energy undetermined. Even a constant shift in one target phase's
energy changes its crossing while preserving heat capacity and every neighbor's crossing.
An [analytic test](../../../delivery/BD-554/test_thermal_equilibrium.py) keeps even the target's
phase enthalpies fixed. With one energy level per phase and one solid state, increasing the liquid
multiplicity from two to four doubles the entropy difference kᴮ ln(d) and halves the crossing
temperature. This proves the ambiguity without assigning either spectrum to a real acid.
A closer reference can reduce a numerical error without identifying the cause. Assigning the miss
to a particular hydrogen bond or a change of crystal form would require new evidence.
[Bond's crystal study](https://pubs.rsc.org/en/content/articlelanding/2004/nj/b307208h) reports the
same C modification for even C6–C14 acids crystallized from the melt.

### An independent physical check

For stable equilibrium of a **pure** crystal i with a mixed liquid, μᵢ(s) = μᵢ(mix) ≤ μᵢ(pure liquid).
Otherwise separating an infinitesimal amount of pure liquid would decrease total Gibbs energy.
For ordinary fusion without reentrance this requires Tₘ(P) ≥ T(liquidus, P). No activity model is needed.
This argument fails for a mixed crystal, an unidentified solid, or a metastable observation.

We tested this inequality on [Tadie et al.](https://trc.nist.gov/ThermoML/10.1016/j.jct.2012.09.019.html).
The replay uses 110 interior points on all 14 assigned binary branches at 101 kPa. Blanking the pure
measurements and all binary endpoints leaves the inputs unchanged. Branch 40 has ten C6 points.
The highest temperature exceeds the frozen prediction by 2.48 K. Subtracting the reported 2 K expanded
uncertainty still leaves a 0.48 K gap. The calculator refuses that point when tested at the study pressure.
The original reference perturbation range overlaps the lower edge. The evidence gives a conditional
lower limit, without a simultaneous confidence guarantee, upper limit or replacement prediction.

Separately, all 14 maxima lie below the corresponding seven normal melting controls. The C6 control
exceeds the forecast by 5.58 K. This is a consistency check across slightly different pressures
(101 kPa versus one atmosphere). No pressure correction was inferred. The old predictor has no pressure
term. This retrospective check supplies no blind accuracy score for the new solver.

## Docosanoic acid (C22)

The locked forecast of 354.03 K is 4.88 K above the [Bradley v2](https://doi.org/10.6084/m9.figshare.1031637.v2)
median and 0.83 K above [WebBook](https://webbook.nist.gov/cgi/cbook.cgi?ID=C112856&Mask=4).
Three usable Bradley records contain two distinct values separated by 5 K. Records 6406 and 15763
share the lower value. Record 20339 is higher. Omitting one at a time changes the absolute error from
2.38 to 4.88 K across the three trials. No omission changes the published score.

The original [Bradley data book, PDF page 505](https://www.nature.com/articles/npre.2011.6229.1.pdf#page=505)
matches all three entries for CSID 7923. It identifies 15763's source as Oxford University MSDS
and 20339's as PHYSPROP. The book reports a mean. Against that printed value the miss is 3.21 K.
The frozen test uses the workbook median. The [book's methods](https://www.nature.com/articles/npre.2011.6229.1.pdf#page=2)
warn that identical values can share an origin. We lack independent lot records.

The supplier link in record 6406 identifies [Alfa Aesar A12850](https://www.thermofisher.com/order/catalog/product/A12850.0I).
The [older catalog, PDF page 132](https://documents.thermofisher.com/TFS-Assets/LCD/brochures/alfa-aesar-biochemicals-brochure.pdf#page=132)
lists a technical grade and a melting range whose midpoint matches 6406. The catalog file dates
from 2012, after the 2011 compilation. This match cannot establish how the entry was extracted.
The [current specification](https://assets.thermofisher.com/chem-specs-pdf/retrievePdf?rootSku=A12850&sku=A12850.0B)
uses a different clear-melt range. Neither identifies the historical lot or mole fractions. A mixture's last
crystal disappears where μᵢ(s) = μᵢ(mix). A pure substance melts where μᵢ(s) = μᵢ(pure liquid).
Treating the two observables as interchangeable can introduce a systematic difference.
[Wilson and Chickos](https://hero.epa.gov/reference/4891587/) resolved separate solid and fusion events
by DSC. The Bradley median lies between them. The forecast is 1.73 K above their fusion event.
Neither a mistaken solid transition nor impurity depression of exactly 4.05 K is established.
A decisive test needs a traceable lot, composition, crystal assignment and separate equilibrium,
onset and clear-melt measurements with pressure and thermal history.

### What would those temperatures require?

At equilibrium, the activity relative to pure liquid must satisfy
ln(a) = (Gₛ−Gₗ)/(RT) for the stable solid. Stable equilibrium requires a ≤ 1.
Using the [Wilson and Chickos record](https://trc.nist.gov/ThermoML/10.1021/je300902c.json)
at one atmosphere with constant phase enthalpies, both low entries require a = 0.815.
Varying the fusion and transition temperatures and heats across all 16 corners of the ThermoML
expanded uncertainty ranges gives 0.791–0.840. The high entry requires 1.126 (1.095–1.158).
Thus the high reading conflicts with this equilibrium interpretation. All readings select the
higher-temperature solid phase. The activity of the low entries is compatible with a depressed
transition, but cannot establish the composition, cause or actual measurement event.

These are **inverse diagnostics** from measured pure data. They hold the reported compilation
temperatures fixed and assume the same pressure, pure solid phases and negligible changes in
fusion heat. The ranges exclude errors in those assumptions and have no joint confidence level.
Use `operation="phase_activity"` with `smiles`, `phase_data` and an array `temperatures_K` for
the underlying natural log activity intervals. A positive lower endpoint is flagged and preserved.
With liquid compositions at a common pressure, a [separate ordering test](LATTICES.md#removing-the-pure-inputs)
can check ideality even without a measured pure melting point.

## Fixed-pressure calculator

The [solver](../../../delivery/BD-554/thermal_equilibrium.py) accepts spectra or molar phase functions.
The [binary example](PARAFFINS.md#calculator) uses the same data to calculate full curves.
The following synthetic example exercises the finite-cell calculation. Here `smiles` only identifies
the specimen. It generates no phase information.

```sh
B=docs/delivery/BD-554
python3 -IB "$B/thermal.py" - <<'JSON'
{"operation":"melting","inputs":{"smiles":"synthetic","phase_data":{
 "pressure_Pa":100000,"grid_K":[200,500],"molecules_per_cell":2,
 "liquid":[{"energy_eV":0.02,"volume_A3":210,"degeneracy":2}],
 "crystals":{"alpha":[{"energy_eV":0,"volume_A3":200,"degeneracy":1}]}}}}
JSON
python3 -IB -Werror "$B/test_thermal_equilibrium.py"
```

* For [discrete states at fixed pressure](https://www.mit.edu/%7Ejgt/Content-Web/Teaching/8333/8333%202025%20Recitation%207.pdf#page=4),
  supply whole-cell energies E, volumes V and multiplicities d on the same energy zero and counting
  measure, with N molecules in each cell. For each phase, Z = Σ d exp[−(E+pV)/(kᴮT)],
  G = −RT ln(Z)/N and H = Nₐ ⟨E+pV⟩/N per mole of molecules. The crossing compares restricted phase
  sums. Floating-point evaluation, incomplete state sampling and finite-size effects are outside the
  interval. Real use requires independent convergence evidence.
* For molar phase functions, omit `molecules_per_cell`. Replace the liquid and each named crystal's
  state list with `{"g_ref_J_mol":[lo,hi],"h_J_mol":[[lo,hi],[lo,hi]]}`. Use one Gibbs interval
  at the first temperature and one enthalpy interval at each grid node. All must share pressure,
  energy and entropy references. Never derive the inputs from the temperature being predicted.

For each solid s the [Gibbs–Helmholtz identity](https://manolopoulos.chem.ox.ac.uk/downloads/thermo2.pdf#page=8)
gives d[(Gₗ−Gₛ)/T]/dT = −(Hₗ−Hₛ)/T². On each interval [a,b], nonnegative heat capacity bounds the
enthalpy difference between Hₗ,low(a)−Hₛ,high(b) and Hₗ,high(b)−Hₛ,low(a). Integrate these limits
using 1/a−1/b. The calculation uses rational arithmetic on decoded molar inputs, rounding the
final bounds outward. The lowest-G solid gives the largest liquid-minus-solid difference. With
positive fusion heat the last crossing therefore controls melting. `tm_interval_K` and
`possible_last_solids` are conditional on complete phase coverage. Unresolved stability, heat sign
or crossing returns a refusal. There is no fitted offset, midpoint forecast or homolog fallback.

To check a result, add `liquidus_evidence` beside `phase_data`. Supply `pressure_Pa` and an
`observations` array with `pure_crystal` equal to the specimen identifier, `pressure_Pa`, `T_K` and
`uncertainty_K` in each row. The pressure must match exactly. The check rejects an entire interval
below max(T−uncertainty) and leaves overlapping intervals intact. The same evidence plus `smiles`
can be passed directly to `operation="liquidus_constraint"`. Explicit `references_K` requests retain
the historical empirical comparison. These require `reference_pressure_Pa` for an evidence check.
The two calculation routes cannot be combined.

### Thermodynamic integration

For a phase lacking a target Gibbs energy at the first grid point, replace `g_ref_J_mol` with
`"linear_coupling":{"g0_J_mol":[lo,hi],"lambda":[0,0.5,1],"mean_delta_u_J_mol":[[lo,hi],[lo,hi],[lo,hi]]}`.
Use the same pressure, temperature, phase restriction, degrees of freedom and counting measure
throughout. Supply the normalized reference Gibbs energy and bounds on **ensemble means** of
U₁−U₀ in J/mol at increasing couplings including both endpoints. Enthalpy bounds at each grid
temperature still refer to the target phase at λ = 1.

For the classical path Uλ = U₀+λ(U₁−U₀), [thermodynamic integration](https://cersonsky-lab.github.io/cbe710-notes/lecture_files/Lecture15.html)
gives dG/dλ = ⟨U₁−U₀⟩. For the whole cell, differentiating the normalized weights gives
d²G/dλ² = −Var(U₁−U₀)/(kᴮT) ≤ 0. The solver bounds each integral using the right and left
endpoint means and propagates the resulting interval through phase competition. A synthetic
two-level partition function checks the integral independently. Raw frame extrema, biased
sampling, nonlinear coupling and unknown reference normalizations do not satisfy this contract.
The caller must establish ensemble uncertainty, bulk convergence and the underlying Hamiltonian.

## Replay

Follow the [scratch setup](CRYSTAL.md#replay) for the Bradley workbook, the two WebBook pages
(`C142621.html`, `C112856.html`) and the 2014 and 2019 Fluid Phase Equilibria references.
In the same local `quarantine/` directory place the
[ThermoML JSON](https://trc.nist.gov/ThermoML/10.1016/j.jct.2012.09.019.json) as `j.jct.2012.09.019.json`
and the linked supplier specification as `A12850.pdf`. With `pdftotext` available, run
`python3 -IB -Werror "$E/acid_equilibrium.py"` from scratch with `E` absolute.
The script checks the frozen forecast, study hash, specimen identifiers, pressure, phase assignments,
uncertainty fields and supplier metadata. The supplier PDF may be regenerated. Review changed
content before comparing results. Keep all downloaded files outside Git.

For the additional C22 check, also place the linked catalog, data book and Wilson and Chickos
ThermoML JSON under `quarantine/` as `alfa-biochemicals.pdf`, `onsmp029.pdf` and `je300902c.json`.
Run `python3 -IB -Werror "$E/acid_equilibrium.py" --sources`. This verifies all three input hashes
and compares the phase calculation to the analytic equilibrium equation for each corner.
