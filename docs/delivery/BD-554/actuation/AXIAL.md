# Put the dipole on the axis · Q149–156

[Decisions](README.md) · [Why the long head failed](PIVOT.md) · [Will the strips slide?](SURFACE.md) · [Replay](REPLAY.md)

**A direct nitrile on the three-legged cage is the most informative next probe.** Its
calculated transverse dipole is negligible in the isolated symmetric geometry. The model
can fit enough copies into both strip cross sections for a 1.5 mm static receiver stroke
within 50 V in two very different charge assignments. The small clearance, assumed
orientation, assigned stiffness and completely unspecified supporting chemistry make
this a useful target for disproof. It is a long way from a working muscle.

All calculations are **Estimated**. The proposed CN graph, C₁₇H₁₅N, has one cyano
and three ethynyl substituents on the four bridgeheads of adamantane. It is distinct from
the simpler [1-cyanoadamantane](https://pubmed.ncbi.nlm.nih.gov/19044871/), whose relaxation
behavior is reason to examine orientational dynamics. [Tripodal binding on gold](https://www.mdpi.com/1420-3049/23/11/2893)
uses other end groups. No binding, orientational lifetime, insulating phase or synthesis
has been established here. All three terminal C≡C bonds are still intact in the model.

## Q149–152 · seven heads on the same cage

Use 24 embedding attempts per graph with seed 524287. All 168 resolved. Select the
minimum MMFF94 energy on each graph before comparing polar moments or loading. Count
each start even if several return the same minimum. Reconcile the native and WASM
chemistry identities with the molecular graphs, coordinates, charges and three terminal
bond pairs. Calculate an independent moment on each fixed geometry with isolated,
density-fitted RHF/6-31G*. The measure of local angular motion follows the bond into
the bridgehead. It differs from the longer core axis used on [A3](CAGE.md).

| Code and head | MMFF94 D | Gasteiger D | RHF D | RHF mC/m²¹ | φ at m = 24² | Best V, weaker estimate³ |
|---|---:|---:|---:|---:|---:|---:|
| F · fluorine | 1.706 | 1.735 | 1.429 | 15.22 | 0.764 | 60.60 |
| CF3 · trifluoromethyl | 1.895 | 2.011 | 2.142 | 18.68 | 0.796 | 66.59 |
| CN · cyano | 4.011 | 2.014 | 4.139 | 42.76 | 0.774 | **52.92** |
| YCN · cyanoethynyl | 4.015 | 2.017 | 5.126 | **48.02** | 0.669 | 58.26 |
| TC · tricyanomethyl | 3.985 | 2.058 | 4.975 | 40.33 | 0.760 | 65.98 |
| PhCN · 4-cyanophenyl | 4.109 | 1.978 | 5.017 | 39.09 | 0.664 | 71.59 |
| ArF · tetrafluoro-4-cyanophenyl | 4.217 | 2.095 | 5.042 | 31.87 | 0.783 | 83.35 |

¹ Axial projection times the number density at 1,200 kg/m³, before multiplying by polar
volume fraction or dividing between A and B. The long-head A3 electronic comparison is
44.11 mC/m². Only YCN exceeds it. I had forecast two or more. No head reaches 22 mC/m²
in **both** classical assignments. For direct CN these estimates are 41.44 and 20.80.

² Inside the strip after charging the x edge only. Use the [staggered search](PIVOT.md)
at 24 repeats, with full atom radii and the same shear margin. All seven reach 0.64.
None reach that value in the flat search. A compact head does not remove the need to stagger.

³ Larger of the lowest required voltages under the two atom-charge models in the v = 0.60
sweep. It is a lower estimate of the voltage needed to accommodate both. Each case still
has to meet local field, stability, space and width limits at one common setting.

The first five selected poses have transverse moments below 10⁻⁹ D in all three
calculations. Both aromatic controls exceed 0.13 D. Local widths are about 0.115 rad
and 0.532 Å. These latter numbers assume [1.5 Å shells in a 500 MPa local support](SUPPORTS.md).
I expected multiple motion passes when space was ignored. **None** made it. In the
weaker CN estimate even the best field is 10.58 MV/m. The shortage is in the charge
per total volume now that the side field has been suppressed.

[Forecast](AXIAL_FORECAST.md) · [Molecular graphs](axial_identities.json) ·
[Atomic response](axial_scan.json) · [Electronic moments](axial_charges.jsonl) ·
[Layouts](axial_room.jsonl) · [Calculations](axial.py) · [Results](axial.json)

## Q153–155 · how many polar groups are needed?

Scan v = 0.60 through 0.80 by 0.025. Keep the original G = 0.25 MPa and B = 50 MPa,
eight repeat counts, zero or 10¹³ Pa/m side stiffness and the four structural sizes.
Within each strip φ = v/0.9375. This tests a new load-bearing composition with fixed
moduli. No evidence says those moduli stay fixed as occupation rises.

- **CN alone** has any paired pass using the two atomic charge sets. It clears
  24 of 144 settings, first at v = 0.65. The edge cost here still covers only x.
- Replace the permanent vector with the RHF moment while retaining the two classical
  displacement susceptibilities. This separate sensitivity allows six heads including
  CF3, an unexpected pass. CN has the lowest paired voltage on that grid, 21.31 V,
  followed by YCN at 22.01 V. The permanent moment alone did not rank them correctly.
  These are hybrid calculations. They do not give electronic charge derivatives.
- For CN orient a primitive row along z. Search small integer combinations of the
  retained basis with coefficients up to three. A is finite across x and y,
  B across y and z. Charge the full atom envelopes on the cut faces. Use the
  smaller capacity of the two strips, expressed as v for the whole cell.

| x repeats m | Pitch, nm | Limiting v | Settings still possible¹ |
|---:|---:|---:|---:|
| 12 | 11.54 | 0.591 | 0 |
| 16 | 15.18 | 0.615 | 0 |
| 20 | 18.83 | 0.650² | 0 |
| 24 | 22.47 | 0.674 | 0 |
| 32 | 29.76 | 0.679 | 4 |
| 48 | 44.34 | 0.698 | 4 |
| 64 | 58.91 | 0.711 | 6 |
| 96 | 88.06 | 0.727 | Reference only |

¹ Of the original 24, accounting for this additional space and the two RHF sensitivities.
A capacity test permits lowering the occupancy. It does not give a lattice at that exact
occupancy. ² The unrounded value is 0.64988. [Forecast](FILL_FORECAST.md) ·
[Finite counting](fill.py) · [Tables](fill.json)

## Q156 · an explicit arrangement at v = 0.70

Use CN seed 524287 index 0 and the second basis vector along z. The same orientation
works for the four charge cases. The pitch is **58.912 nm** with a 1.841 nm interlayer gap,
27.615 nm strip thickness, 4.166 nm pivot radius and φ = 0.74667. The model requires
99.47 MPa disk shear modulus and 106.67 MPa strip axial modulus. It allocates 93.75%
of the cube to the strips and 0.098% to disks. Molecular material takes 70% of the
cube on the density convention above. What fills the remaining space and how it grips
the molecules without blocking rotation remain unknown.

The y spacing is 6.21173 Å. Adjacent y rows shift half a z spacing. The two lateral
generators have axial phases 1/3 and 2/3 of the x repeat. A has 64 molecules across x
per column, with three columns per sliding repeat per y row. B has 43 y rows and a
finite count across z. Adjust the A sliding period or B axial period so each construction
contains exactly the target number density. The two choices per strip let the adjacent
faces have slightly different periods at *equal* occupation.

| Strip | Groups per sliding repeat | Repeat | Min ratio at rest | At maximum stretch | Spare normal width¹ |
|---|---:|---:|---:|---:|---:|
| A43 | 8,256 | 21.9445 Å | 1.00861 | 1.00301 | 0.00001 Å |
| A42 | 8,064 | 21.4342 Å | 1.00245 | 1.01072 | 0.00001 Å |
| B81 | 3,483 | 9.25784 Å | 1.01245 | 1.01245 | 0.892 Å |
| B80 | 3,440 | 9.14355 Å | 1.01132 | 1.01132 | 8.065 Å |

¹ The ratio compares atom distance with the sum of radii on the periodic parent lattice.
The last column gives width left after subtracting the complete projected envelopes
at |γ| = 0.10. The extremely small A result comes directly from the construction margin.
It is **not a measured clearance** or a measured closest pair across a face. The side
check permits arbitrary slip, and the remaining periodic images are checked separately.

| Assumed side stiffness | MMFF94 | Gasteiger | Larger RHF sensitivity | Peak field, atomic models |
|---|---:|---:|---:|---:|
| 0 | 22.95 V | 45.78 V | 22.24 V | 4.62 / 9.16 MV/m |
| 10¹³ Pa/m | 23.05 V | 45.83 V | 22.34 V | 4.63 / 9.16 MV/m |

Each voltage is per active film at 1.5 mm receiver travel, including the mounting preload,
return and contact in [the common fixture](NEAR.md). The electrode, pivot and mechanical
laws come from the same prescribed [cell model](PIVOT.md). The near equality of the
two stiffness cases partly reflects their different preloaded starting positions.
The calculation checks a static motion along one path with assigned polar order. It
cannot establish that the crystal is stable or that the interfaces slide past one another.

[Forecast](SURFACE_FORECAST.md) · [Explicit positions](strips.py) · [Q156](strips.json) ·
[The force at the facing surfaces](SURFACE.md)

**Update.** [Thermal contacts and crystal stress](CRYSTAL.md) contradict the assumed
independence and negligible initial stress. Keep the voltage table as a conditional target.
