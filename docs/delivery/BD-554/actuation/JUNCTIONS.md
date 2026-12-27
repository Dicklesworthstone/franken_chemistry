# Can the junction supply both polarization and stiffness?

[Decisions](README.md) · [Rotate the structures in Film](workbench.html#film) · [Original network](POLAR.md) ·
[Collective rotation](DOMAINS.md) · [Replay](REPLAY.md)

**The three-arm probe wins an ideal mass comparison and then runs into a mechanical problem.**
A network junction carrying its own polar core would leave more room for field coupling at
a specified stiffness. The same attachments can hold that core almost still. At equal ideal
stiffness I would compare it first with a lighter ordinary triacrylate. The useful decision is
whether the moving, aligned share of the added moment pays for the extra mass and restraint.

All outputs are **Estimated**. J2 and J3 are proposed molecular graphs. There is no assertion
that either is novel, synthesizable, miscible, phase-stable or useful in a cured network.
The [3 wt% electrical loop](https://arxiv.org/pdf/2608.07942#page=47) gives no measurements for
these candidates. The mechanical and electrical calculations below test distinct assumptions.

## The molecular change · Q55

Keep the cyano, fluorinated rings, ester groups and benzylic ether of the parent RFM-5 graph.
Replace its linear tail by a branch with two acrylate arms on a common carbon. Call this J2.
Replace the remaining H on that branch carbon by a third equivalent arm for J3.
[Structures and connectivity](junction_identities.json) · [Forecast](JUNCTION_FORECAST.md)

The neutral graphs pass the same Rust identity and independent formula checks as the parent.
I retained both sets of 24 starts per candidate. All 96 MMFF94 minimizations converged.
The selected conformation has the lowest sampled energy across both sets for its own graph.
Each [electronic calculation](junction_scan.jsonl) converged in 15 iterations at density-fitted
RHF/6-31G* with the same auxiliary basis as [Q32](POLAR.md). The electron count closed and
shifting the origin changed neither neutral moment by more than 6 × 10⁻¹¹ D.

| Probe | Upper mass endpoint, g/mol | MMFF94 axial D | Gasteiger axial D | Electronic axial D | Electronic norm D |
|---|---:|---:|---:|---:|---:|
| RFM-5 | 585.53 | 10.99 | 5.73 | 9.946 | 10.965 |
| J2 | 641.56 | 10.29 | 5.41 | 9.667 | 10.001 |
| J3 | 725.64 | 11.87 | 5.69 | 10.624 | 11.900 |

The electronic ordering of J2 and J3 went against my forecast. The two best-in-batch J3
axial MMFF94 values differ by just 0.46 D, also a miss. Across all 48 starts they span
7.98–16.57 D. The calculation gives an isolated neutral dipole at a selected geometry.
The spread is a warning against treating any one value as a thermal average. [Q55](junction.json)

## Compare at equal model stiffness · Q56

As ordinary junction controls use HDDA and a single pure
[pentaerythritol triacrylate graph](https://pubchem.ncbi.nlm.nih.gov/compound/Pentaerythritol-triacrylate)
(PETA). Assign them zero *aligned* contribution. Let ν be the number of vinyl groups and
give each group independent probability q of participating on a distinct load-bearing strand.
Assign a junction with k participating arms max(k−1, 0) elastic equivalents. The expectation
is `νq − 1 + (1−q)^ν`. The [calculation](junction_budget.py) enumerates the alternatives as
a check. Multiply this count by a separate efficiency to get b. This is hypothetical
accounting motivated by [effective junction counts](https://www.nature.com/articles/s41428-025-01089-7)
and [loop corrections](https://doi.org/10.1021/acs.macromol.9b00996). Neither paper establishes b
for a chain-growth network of these precursors.

Use density 1,200 kg/m³, temperature 298.15 K and the 32 wt% HDDA reference G = 4.207 MPa.
Set junction amount c = G/(bRT) in mol/m³. Keep the remainder of the mass as RFM-5.
Add aligned moment per volume with unit parent alignment and a factor pⱼ on the junction.
Use the **electronic axial** values for all three polar species. These differ from the
optimistic 11.8 D drive in the original [Q44 calculation](POLAR.md).

| Ideal participation | Required junction mass | P at pⱼ = 1 | P at pⱼ = ½ | Minimum static active volume at pⱼ = 1 |
|---|---:|---:|---:|---:|
| HDDA | 32.00% | 27.84 mC/m² | 27.84 mC/m² | 0.292 cm³ |
| PETA | 21.09% | 32.31 | 32.31 | 0.223 cm³ |
| J2 | 90.73% | 36.75 | 20.27 | 0.178 cm³ |
| J3 | 51.31% | 38.04 | 28.99 | 0.168 cm³ |

The final column uses the static shear sizing of Q44 at r = 1.5 with the electrical equivalent
of 50 nm/30 passive layers. It assumes the indicated dipoles turn together. It allows both
area and thickness to change and does not include a contact trajectory. [Q56](junction_budget.json)

- J3 needs **68.32%** of its ideal projected contribution to match PETA and 43.66% to match
  HDDA. J2 needs 86.52% and 72.97%, respectively. Both beat PETA at full alignment and J3
  still beats HDDA at half alignment. Both results surprised me. Changing both mass endpoints
  moves the J3 threshold against PETA by less than 0.001 percentage point.
- At q = 0.90 and efficiency 0.80, J2 alone needs 140.0% of the available mass. That row has
  no polarization result. J3 requires 75.41%, PETA 31.00% and HDDA 49.38%. A positive residual
  mass still says nothing about phase coexistence, defects, cure or relaxation time.

## How hard is it to turn each core? · Q61–62

For each batch minimum, hold the three carbons of C=C–C(=O) fixed on each selected arm.
Compare all arms together with each arm separately. The [interactive structure view](workbench.html#film)
uses those same atom indices and coordinates. These are unreacted molecules under prescribed
displacements. A chemical crosslink changes the bonding, geometry and neighborhood.

Let H be the free-coordinate energy curvature, B the two transverse displacement gradients of
the unit core axis and Q the fixed charges along the same transverse directions. Form
`[B Q]ᵀ H⁻¹ [B Q]`. The angular block gives the reciprocal principal springs, the cross block
the tilt per field, and the charge block the dipole change from moving atoms. The reported
slope is half the transverse trace. For isotropic azimuth this is the signed mean. There is
no electronic polarizability from charge redistribution.

| Both batch winners, all arms restrained | Softer spring, kJ/(mol rad²) | One-mode rms at 298 K, rad | MMFF94 mean tilt, mrad/(MV/m) |
|---|---:|---:|---:|
| RFM-4 | 15.86 / 12.19 | 0.395 / 0.451 | 1.159 / 1.298 |
| RFM-5 | 30.22 / 26.35 | 0.286 / 0.307 | 0.540 / 0.660 |
| RFM-6 | 13.92 / 13.32 | 0.422 / 0.431 | 1.450 / 1.687 |
| Matched aryl ether | 14.52 / 11.38 | 0.413 / 0.467 | 1.463 / 1.456 |
| Nitrile replaced by H | 11.34 / 13.35 | 0.468 / 0.431 | 0.787 / 0.977 |
| J2 | 17.67 / 40.31 | 0.375 / 0.248 | 0.655 / 0.419 |
| J3 | 45.13 / 41.67 | 0.234 / 0.244 | 0.381 / 0.400 |

[Q61–62](pinned.json) give J3 a softer principal spring 4.58 and 3.78 times that of the
loosest one-arm choice on the same geometry. Holding all arms removes 73.45% and 66.11%
of the largest one-arm transverse charge relaxation. The held J3 slopes fall to 0.167 and
0.176 mrad/(MV/m) with Gasteiger charges. A simple rigid-torque estimate using the actual
axial MMFF94 moment misses by at most 28.8% among the fully restrained cases. I expected a
miss over 30%. J3 also failed to exceed twice RFM-5's softer spring. Its anisotropy stayed
below 3 and none of the three linear homologues crossed J3 in the second batch.

**Numerical checks.** The first pass returned a small energy increase on a control.
Evaluating energy with the coordinates supplied explicitly differed from the immediate
post-minimization return on three geometries. I recorded both and tightened every geometry
again in the internal subspace by Newton steps. All final explicit energies are below their
starting values, the largest atom movement is 0.00966 Å and the largest gradient component
is below 3 × 10⁻⁹ kcal/(mol Å). All 24 restrained systems had positive curvature. Halving the
gradient-difference step from 0.0002 to 0.0001 Å changed principal compliances by at most
0.051%. Direct symmetric energy changes in 288 checks agreed within 0.27%. A joint compliance
test checks that holding more coordinates cannot increase mechanical or charge compliance.
[Forecast](PIN_FORECAST.md) · [Acquisition](pinned_scan.py) · [Raw projections](pins.json)

## Let the supports move · Q63–64

A chemical junction need not be an immovable fixture. As a separate test, put a three-dimensional
spring at the midpoint of each J3 vinyl pair. Use the same equilibrium geometry and let each
spring target move with the host. A lone point leaves three rigid rotations. Two points leave
one. All three points together restrain all six rigid motions in both samples. The local
response is now finite without an arbitrary penalty on the molecular coordinates.

For k₀ = 3RT/(1 nm)² a displaced center pays k₀ times the squared displacement divided by two.
This only supplies an illustrative elastic scale. The spring is isotropic and permits translation
of the contacts. The 848.49 mol/m³ junction concentration is taken from the ideal inventory.
There is no contribution from the surrounding matrix to the numbers below.

| Spring per point | Primary mean tilt, mrad/(MV/m) | Soft rms, rad | Contact shear modulus, MPa | Signed charge slope, mC/m² |
|---|---:|---:|---:|---:|
| 0.1 k₀ | 67.92 / 51.52 | 2.97 / 2.63 | 0.055 / 0.040 | −5.22 / −2.43 |
| k₀ | 7.17 / 5.55 | 0.955 / 0.866 | 0.547 / 0.398 | −5.21 / −2.43 |
| 10 k₀ | 1.10 / 0.95 | 0.368 / 0.361 | 5.385 / 3.709 | −5.08 / −2.34 |
| 100 k₀ | 0.489 / 0.481 | 0.264 / 0.261 | 47.28 / 23.41 | −4.03 / −1.62 |

These are infinitesimal derivatives at individual minima. A harmonic spread around a radian,
let alone three, rules out using that local approximation for the thermal distribution.
**No sampled spring has both** rms ≤0.30 rad and mean tilt ≥5 mrad/(MV/m).
The junction modulus on its own can exceed the earlier total modulus. Adding these values
to the assumed phantom modulus would count part of the load path twice. [Results](support.json)

### One sign that could be easy to misread

Take x along the initial core and z transverse. The shear in [Q44](POLAR.md) moves support
targets in x in proportion to their z positions. Its two mean charge slopes at k₀ are
−5.211 and −2.427 mC/m². One missed the 3 mC/m² forecast. The sign opposes the positive
convention of the collective model. These two contributions could partially cancel if
they occurred in the same material. Gasteiger gives −2.782 and −1.163 mC/m² instead.
Replacing the full dipole derivative by axial moment times core rotation differed by
at most 18.16% at k₀ and 10 k₀, under the predeclared 20% threshold.

For the transpose shear the **raw** z dipole derivative is +15.014 and +17.018 mC/m².
The two shears differ by a rigid rotation. At an electrode convected with the sample, the
charge flux uses the material displacement `det(F) F⁻¹D`. For the transpose shear subtract
the initial x polarization, 20.224 or 19.444 mC/m², respectively. The two answers then agree.
The sign change disappears. This is an elementary instance of the
[proper response distinction](https://arxiv.org/abs/cond-mat/9903137). Reversing actual
polar order is a different test from rotating a sample or an instrument axis.

### Two independent ways to solve the springs

1. Project the intramolecular Hessian off an orthonormal basis R of rigid motions, obtaining
   H₀. Let C map all Cartesian displacements to three point displacements. Add `k CᵀC` to H₀
   and solve the full system for each mechanical and electrical drive. Compute energy
   curvature by summing internal and support energy. [Cartesian solve](support_scan.py)
2. Let S collect the applied force directions including Cᵀ. Keep `D = Sᵀ H₀⁺ S` with
   the six free rigid directions removed, and U = SᵀR. The condensed response to generalized
   forces f is `y = D f + U a`. Solve simultaneously for nine spring-force components and
   six rigid amplitudes a, enforcing `Uᵀ f = 0` and `f_contact = k(target − y_contact)`.
   Setting D to zero gives the rigid check. [Condensed solve](support.py)

The calculations agree for all supported cases. Direct and converse derivatives, positive
elastic energy, a 37-direction angular average and both shear frames are checked.
Halving the Cartesian spacing changed the mean field slope by under 0.004% and the
mean charge slope by under 0.000031 mC/m². The two sampled conformations and two charge
descriptions disagree much more than this numerical error.
[Forecast](SUPPORT_FORECAST.md) · [Projection data](support_scan.json)

## Can the observations clear the inventory threshold?

Use [polar_order.py](polar_order.py) for one loaded state. A perfectly aligned optical
axis permits any signed projection from −1 to +1. If every core moves and 80% point
forward, the projection is only 0.60. With 90% forward it is 0.80. These fall on
opposite sides of the ideal J3 comparison with PETA. A mean squared cosine of 0.36
already rules out that advantage even if every head points forward.

```sh
D=docs/delivery/BD-554/actuation
python3 -IB "$D/polar_order.py" --example optical
python3 -IB "$D/polar_order.py" --example signed
python3 -IB "$D/polar_order.py" --example rotation
python3 -IB "$D/polar_order.py" --example swivel --show-input
python3 -IB "$D/polar_order.py" --example signed --show-input | python3 -IB "$D/polar_order.py" -
```

Start with `--show-input` and pass a JSON file or `-`. The examples are synthetic.
For `external` records give simultaneous inclusive integer bounds of positive width.
Use `null` for missing measurements. Keep one population, state, sign convention and
time window throughout. Record the load, temperature and preparation in `state`.
Keep a fitted direction and a separately acquired challenge as different records.
The `role` label alone cannot show that a challenge was blind.

- Identify the precursor by its name and unreacted graph ID in the identity files for
  [J2, J3 and PETA](junction_identities.json), [HDDA and RFM-5](mesogen_identities.json),
  [N2-35](planar_identities.json) or [N2-45](anchor_identities.json). The last two have
  the same formula and different connectivity. Record a separate digest of the bonded
  structure evidence when available. The program cannot verify its contents.
- Use parts per million of **all tagged precursor cores**. Define the signed molecular
  end in `positive_head` and the oriented measurement axis in `axis`. For the cosine X
  between them, `cos2_ppm` is the mean of X². For a second-rank order parameter S use
  (2S + 1)/3. `forward_ppm` counts positive heads. Perpendicular cores can take either
  sign at zero. Neither measurement describes the other.
- `converted_ppm` counts reacted cores. `connected_ppm` counts those with the required
  load path and cannot exceed conversion. A vinyl conversion per arm alone cannot give
  either count. `phase_ppm` counts cores in the identified phase and `mobile_ppm` those
  that follow the specified motion. `joint_ppm` can narrow the fraction satisfying all
  three criteria. `signed_joint_ppm` can supply an independent bound on the sum of their
  signed projections divided by the total number of cores.
- Compare `modulus_Pa` and `precursor_mol_m3` on the same volume basis. The reader
  carries the latter into a range of eligible mol/m³. `conditional_Q56` compares only
  against the two archived endpoint calculations, rounded out to ppm. It reports J2's
  mass deficit under imperfect participation. Real matched stiffness, survival of the
  moment after bonding and the position of a phase boundary remain open.

### Compare two loaded populations

```sh
python3 -IB "$D/polar_order.py" control.json --against probe.json
```

Use different specimens and a common protocol, load state, phase, sign convention and axis.
Keep both roles the same, comparing fit records with fit records or held-out records with
held-out records. A rotation is a separate check. Fixed and moving supports cannot be
pooled. A free swivel is flagged as a control. Both records need the amount, shear modulus,
converted and connected core bounds. An external pair also needs separate bonded evidence.
The reader checks labels and digests but cannot establish experimental independence.

`common_modulus_Pa` gives the intersection of the reported intervals. An empty intersection
refuses the comparison. Overlap alone cannot establish equal stiffness. Read the differences
as the second record minus the first. For example, a projection of 0.80 at 400 mol/m³ gives
320 mol/m³ of signed projected cores. A projection of 0.60 at 700 mol/m³ gives 420 mol/m³.
The ranking reverses on a volume basis. This comparison leaves out the moment per molecule.
The integer volume counts use µmol/m³, so a difference of −100 mol/m³ reads −100000000.

The Q56 comparison multiplies **all** tagged precursor cores by their tabulated molar mass,
assuming retention. A lower bound over 1,200 kg/m³ exceeds that model's entire mass budget.
A smaller amount leaves other constituents to be accounted for. A connected junction with ν
arms can supply at most ν−1 elastic equivalents. Even the largest allowed count supplies no
lower bound on junction efficiency. The parent gets no junction capacity, and the two rotor
isomers have no Q56 inventory. None of these checks establishes bonded alignment or a phase.

### How the bounds work

Call the eligible fraction r and its indicator A. If the three marginal fractions
are c, p and m, the smallest possible overlap is max(0, c+p+m−2) and the largest
is min(c,p,m). For three 80% marginals, that is 40% to 80%. A product of the three
would hide most of the uncertainty.

Write q = E[X²], f for the forward fraction, and h = min(f,r). The largest possible
E[AX] is

```text
sqrt(h min(h,q)) − max(0, q−h−(1−r)).
```

Put as many forward cores as possible among the eligible ones. Distribute up to h
of the squared projection equally on those cores. This attains the Cauchy bound.
Put the rest on ineligible cores first. Any excess must be on backward eligible
cores, whose magnitude is at least its square. Use magnitudes zero and one there
to attain this last bound. For uncertain f choose its upper end. The maximum
increases with r until f and then cannot increase. With r chosen nearest f, take
q nearest h. Reverse the poles and negate for the lower end. The returned bounds
round outwards. A separate signed observation is checked before this rounding.

### Keep the electrode attached

For an initially +z material face, the oriented area per original area is the
cross product of the first two columns of F. Give `F_ppm` by rows, with identity
diagonal 1000000. Supply both lab-frame displacement vectors in µC/m², bounds on
each component, and the initial area in mm². The dot product with the final vector
less the initial z component gives flux change per original area. Multiplying by
the initial area in these units gives pC. Compare with a separately measured
`delta_pC` under the same outward convention. Include registration, leakage and
baseline uncertainties in the bounds. Use `null` for the whole electrode block
if this comparison is unavailable.

In the signed example the raw z change is **+1,500 µC/m²** and the moving-face
change is **−500 µC/m²**. In the rigid control they are **+20,000** and **zero**.
An interval overlap establishes compatibility only. Keep the signed electrical
control separate from the structural measurement and from any claim of actuation.

## Decision

Look for signed current and optical motion under a calibrated shear while changing the
orientation of the load and the polar preparation independently. Compare with the parent
and the ordinary triacrylate control at the same measured modulus, temperature and phase
fraction. Resolve how much of the junction moves with its neighbors. If the order falls
below the matched inventory threshold or the signed slope cancels, the ideal J3 advantage
has lost its premise. [The next model](DOMAINS.md) quantifies how much directional
cooperation the original bulk response would require under explicit thermal assumptions.
