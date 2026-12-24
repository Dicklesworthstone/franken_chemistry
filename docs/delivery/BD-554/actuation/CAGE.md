# Three legs, six carbon atoms and a supported polar head · Q117–126

[Decisions](README.md) · [Why a plane matters](FACES.md) · [What the support costs](SUPPORTS.md) · [Replay](REPLAY.md)

**A3 is the best of these long-head probes at keeping its orientation while allowing motion.**
The six independent restraints that make it look good are the weakest assumption in the result.
The [next experiment](SUPPORTS.md) tries to supply those restraints and fails with a homogeneous solid.

**Estimated.** All five molecules below are hypothetical neutral graphs. The two chemistry
implementations check elemental counts and connectivity. Neither certifies preparation, cure,
bulk packing, stable polar order or the formation of any supporting bond. A3 here denotes a
molecule, separate from the actuator identifiers in the original campaign.

## Why choose a cage?

[Adamantane tripods with sulfur contacts](https://doi.org/10.1021/jo051863j) give a precedent
for a constrained base on gold. [Triethynyladamantane](https://pubmed.ncbi.nlm.nih.gov/14961648/)
appears in work on molecular building blocks. [A different family of molecular tripods](https://doi.org/10.1002/chem.201602019)
shows why the location of each connection matters. None supplies a modulus, arrangement or
restraint law for this proposal.

Retain the three-ring, fluorinated nitrile head of Near. Substitute a carbon center or an
adamantane cage with one bridgehead for this head and three for the legs. Hold the outer two
carbons of each leg. Ethyl is a sensitivity to saturation. It is not a model of a network after
polymerization. [Graphs](tripod_identities.json) · [Native and molecular checks](tripod_scan.py)

## One point versus a whole bond · Q117–120

Two batches of 24 starts per graph, seeds 327673 and 393241. The weights below count starts,
including repeated minima. The C3 run at seed 327673 index 5 moved to a different stationary
point. A2 at 393241 index 19 had unresolved internal curvature. Both remain in the denominator.
There were five repeat pairs for C3 and two for A3. The reference Near column uses all 96 starts.

| Code | Base, legs | Solved | Median core tilt | Median core width¹ | Four motion tests¹ | Split M² | Four tests² |
|---|---|---:|---:|---:|---:|---:|---:|
| C3 | Carbon, ethynyl | 47/48 | 9.43° | 0.331 rad | 11 | 11.06 MPa | 0 |
| A3 | Cage, ethynyl | 48/48 | 9.09° | 0.193 rad | 48 | 8.30 MPa | 0 |
| A2 | Cage, vinyl | 47/48 | 9.24° | 0.196 rad | 47 | 21.78 MPa | 0 |
| A1 | Cage, ethyl | 48/48 | 9.72° | 0.194 rad | 48 | 38.61 MPa | 0 |
| AA | Cage, O-acrylate | 48/48 | 9.46° | 0.192 rad | 48 | 25.48 MPa | 0 |
| Near | Previous triacrylate | 96/96 | 57.27° | 0.253 rad | 52 | 23.38 MPa | 2 |

¹ One midpoint spring per leg, strength k = 500 k₀, where k₀ = 3kBT/(1 nm)² ≈ 0.01235 N/m
at 298.15 K. The [four cutoffs](FACES.md) must hold for **both** charge assignments at 43.845%
junction volume. No A3 start passes the extra 5% rest test under both assignments at that fraction.
² Two springs of k/2 on the same bond. M is the median junction modulus before volume weighting.
The earlier midpoint fluctuation test is retained for comparison. Q121 below tests the individual atoms.

For vector errors u and v at the two carbon atoms, the shared midpoint costs
k‖(u+v)/2‖²/2. The two half springs add **k‖u−v‖²/8**. A rigid translation costs the same in
both descriptions. A rigid turn changes the relative displacement. A3's median primary terminal
charge slope falls only from 29.21 to 29.06 mC/m² while its response falls from 23,722 to
5,968 pm/V. The alternate charge estimate also has to work. A large charge signal alone
would have missed the failure.

Some anticipated geometry advantages failed. Only 10 A3 attempts have core-axis contact spread
below 0.50 Å, the median support-axis spread is 0.169 Å, and AA has neither the largest median
tilt nor a smaller midpoint pass count than A3. In a mixture of all width-eligible A3 starts at
exact alignment the midpoint test admits 39.0–41.7% by volume. With a 2° cone it admits
39.0–41.8%. No tested fraction survives full grips on A3 at this high stiffness. C3 has only
11 eligible starts for a required 12. That leaves the universal extra-stiffness prediction
unconfirmed and scored as a miss. [Predictions](TRIPOD_FORECAST.md) · [Calculations](tripods.py) ·
[All starts and mixtures](tripods.json)

## Can a weaker attachment hold the molecule? · Q121–123

Keep all six carbon springs. For each use s k₀/2. At **s = 50** each is approximately 0.309 N/m.
Include every resolved start and test the two carbon positions individually. Set the A3
fraction at 40.0% and retain the long polar host. The table uses the 2° cone and the
[1.5 mm receiver](NEAR.md). Each voltage pair is MMFF94 then Gasteiger, linearized about rest.

| s | A3 starts within both widths | Required V | With 0.5 MPa extra | Further modulus available from baseline |
|---:|---:|---:|---:|---:|
| 20 | 0 | 16.41 / 32.16 | 20.13 / 39.61 | 1.197 MPa |
| 40 | 0 | 17.55 / 34.46 | 21.27 / 41.91 | 1.042 MPa |
| 50 | 48 | 18.12 / 35.61 | 21.85 / 43.06 | 0.965 MPa |
| 75 | 48 | 19.55 / 38.48 | 23.27 / 45.93 | 0.773 MPa |
| 100 | 48 | 20.98 / 41.33 | 24.70 / 48.79 | 0.581 MPa |
| 150 | 48 | 23.81 / 47.02 | 27.53 / 54.47 | 0.200 MPa |

The first two rows illustrate the cost of ignoring thermal motion. At 50 the worst core
width is 0.2675 rad and worst atomic grip width 0.900 Å. The median isolated split modulus
is 0.852 MPa. Rest imbalances are 1.27% and 2.90%. The extra half megapascal still fits,
contrary to my forecast. The ethyl probe also did better than expected with 20 individual
motion passes at 50, though its mixed response fails. Only A3 clears the combined 2° plus
0.5 MPa screen at any tested strength with complete thermal coverage.

A separate sweep multiplies the relative-motion penalty by α, from 0 to 1. At s = 500
the largest tested α passing at exact alignment is 0.25 for A3 and 0.03 for AA. At s = 50
it is 1.00 and 0.75. If a future film clamps strongly across each bond, an ideal pivot at
the midpoint will give the wrong design. [Forecast](GRIP_FORECAST.md) · [Reduction](grip.py) ·
[Table of all grips](grip.json)

## Electronic cross-check · Q124

Pick one resolved minimum per graph by lowest MMFF94 energy. Calculate the neutral isolated
density with density-fitted RHF/6-31G*. Project the permanent moment on the same signed plane
normal. The host's corresponding axial projection is 9.946 D. Account for the different molar
masses when comparing number densities at 1,200 kg/m³.

| Graph | MMFF94 | Gasteiger | RHF | Exact balance fraction | Imbalance at 40% |
|---|---:|---:|---:|---:|---:|
| A3 | 12.069 D | 5.840 D | 11.374 D | 38.70% | 2.73% |
| A2 | 12.411 D | 6.084 D | 11.957 D | 37.75% | 4.74% |
| A1 | 11.934 D | 5.968 D | 11.832 D | 38.22% | 3.74% |

I expected a failure at 40%. The shared electronic 5% interval is 36.4–40.1%. This small
check favors the larger permanent moments on these geometries. Charge derivatives, the
condensed phase and other geometries remain unknown. [Electronic output](tripod_dipoles.jsonl) ·
[Independent balance](tripod_moments.json)

## Finite equilibrium on all 48 A3 starts · Q125–126

Carry s = 50, α = 1, the 2° cone, 40% A3 and the extra 0.5 MPa through both mounting and load.
Solve the [atomistic equations](NEAR.md) with each of the six carbon springs. At a given shear
and active field each orientation relaxes separately. The common stress and terminal voltage
close the two remaining equations. The primary quadrature has 16 orientations per start, or 768
molecular problems per common state. At zero applied voltage first allow the 50 kPa preload to
settle, then increase shear by 0.04150887.

| Charge | Mounted shear | Loaded shear | Active field at target | Linear | Finite |
|---|---:|---:|---:|---:|---:|
| MMFF94 | −0.02267 | 0.01884 | 4.273 MV/m | 21.85 V | **21.97 V** |
| Gasteiger | −0.02314 | 0.01837 | 8.585 MV/m | 43.06 V | **43.30 V** |

Both voltages rise by about 0.56%. All sampled equilibria retain positive local curvature.
The largest core width is 0.2678 rad and the largest grip width 0.9002 Å. The change in
maximum core width is 0.00026 rad against my prediction of at least 0.002. The mounted
moduli change by 1.80% and 1.92%, short of 2%. Doubling the quadrature to 32 on all 48
changes target voltages by at most 1.1 × 10⁻⁸ V. That agreement tests the smooth modeled
response. It says little about defects. A [separate force check](verify_cage.py) evaluates
64 saved Cartesian solutions, including the four-start resolution control.

[Forecast](CAGE_FORECAST.md) · [Solver](cage_scan.py) · [Control](cage_control.jsonl) ·
[Primary](cage_primary.jsonl) · [Refined](cage_refined.jsonl) · [Results](cage.json)

**Decision.** Keep the base and the attachment comparison. Withhold the voltage prediction
for a material until the *same* structure can supply local grip stiffness and leave bulk
shear soft. The complete modeled budget at s = 50 and 2° is less than 1 MPa extra.
No kinetics, recovery, electrical endurance or cyclic survival is established by these equilibria.
