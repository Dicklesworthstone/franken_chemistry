# A mechanical joint and a molecular interface · Q137–148

[Decisions](README.md) · [Perpendicular strips](SUPPORTS.md) · [Shortening the head](AXIAL.md) · [Replay](REPLAY.md)

**The long polar head fails the ordered-strip test.** A design that passed when averaged
over orientations can have too much local field once it is packed. This page follows the
attempt to connect, fill and bias a single repeating cell. All results are **Estimated**.
The dimensions below define an elastic model. There is no identified material for the pivot.

## Q137–138 · pay for the joint

First demand that the [52 finite-load candidates](SUPPORTS.md) pass the thermal bounds
and rms field test at **each** of 17, 33, 65 and 129 cells per side. At pitches 2, 4, 8,
16 and 32 nm the counts are 0, 0, 3, 27 and 36 respectively. I expected at least 30 at 16 nm.
This guards against one observed dependence on sample size. It does not show convergence.

Let the pitch be a. Stack two orthogonal strips, width w, thickness t = a/2 − h, and two
gaps of height h along y. The two intersections per period carry shear through disks
of radius r and shear modulus Gp. Equate the work of relative twist on both disks
and of transverse translation through both in series to the required continuum work.

    G = π Gp r⁴/(h a³)       B/2 = π Gp r²/(2 h a)
    r = a √(G/B)             Gp = B² h/(π a G)
    axial modulus of each strip = B a²/(w t)
    polar fraction inside a strip φ = v a²/(2 w t)

The last two equations charge the strain energy and the supply of molecules to the
actual strip volume. The molecules must share load. There is no independent full-volume
support hidden in this calculation. The construction assumes specific other motions are
rigid. It is a budget for a desired mode, without proof that other modes are stiffer.

Initially w = 0.95a. At h = 0.5, 1 and 2 nm, 32 of the 198 choices clear dimensions
and stiffness. Fourteen also clear the two load tests. The disk limits are 20% peak local
shear and 100 MPa stress. They are research screens. For a = 16 nm, v = 0.60, G = 0.5 MPa,
B = 100 MPa and h = 1 nm, the disk radius is 1.13 nm, Gp = 398 MPa and the strip modulus
241 MPa. The peak local stress reaches 31.2 MPa. The load needs 23.49 or 48.88 V in the
two charge models. Explicit disk kinematics change the simple hinge voltages by at most
0.067 V among dimensionally eligible cases.

## Q139–140 · the gap closes one problem and opens another

A lateral gap in A terminates the x polarization. Conserve normal displacement through a
planar solid and dielectric gap at zero mean x field. For gap fraction g, strip polarization
P and permittivities εₛ and εg, the gap field is (1−g)P/[g εₛ+(1−g)εg]. All 14 candidates
fail at both g = 5% and 0.5%. At 5% the gap field spans **547–1,424 MV/m**, with energy
density 0.209–1.419 MJ/m³ of this laminate. Reducing the residual field to 10 MV/m in
the linear model would require canceling 98.2–99.3% of the bound charge. The magnitudes
are warnings that the constitutive approximation has been taken outside its range.

Try w = a. Neighboring A strips now meet with the same polarization on either side.
To avoid interpenetration during shear, the A strip extends by λ = √(1+γ²) along its
axis, compresses to 1/λ of the transverse width and slides by δ = aγ/λ. Count interface
area a t per a³ once. With side stiffness per area Kₛ (Pa/m), the mechanical energy per
total volume in SI units is

    B[(λ−1)² + (1−1/λ)²]/2 + G[γ² + (γ/λ)²]/4 + Kₛ t (γ/λ)²/2 .

The disk term integrates the actual difference of the two strip displacements.
Sliding on B is free in this test. Re-equilibrate the mounting preload separately.

| Kₛ (Pa/m) | 0 | 10¹² | 10¹³ | 10¹⁴ | 10¹⁵ |
|---|---:|---:|---:|---:|---:|
| Joint passes | 10 | 10 | 12 | 0 | 0 |

Some stiffness limits preload deflection. Too much makes the stroke expensive.
The least φ among passes is **0.64**, rising to **0.80** among the 16 nm cases.
This immediately poses a packing problem. [Forecast](PIVOT_FORECAST.md) ·
[Mechanics](pivot.py) · [Cases](pivot.json)

## Q141–144 · count atoms before assuming density

Use each of the 48 A3 geometries separately. Align the attachment normal with x,
retain hydrogen, use [Q81 contact radii](PACKING.md) and assume the same reference
density of 1,200 kg/m³. The fraction is the number of molecules per strip volume
times the molecular volume at that density. It is different from a hard-sphere
volume fraction.

**A restricted exclusion argument.** Suppose all columns start at the same x and
repeat one orientation on a planar Bravais lattice. Each atom pair excludes a disk
of relative translations in yz. Take a radius R for which their union covers all
directions continuously from zero. The shortest allowed planar vector is at least R.
A reduced basis then needs area at least √3 R²/2. Multiply that area by the full
molecular x extent, the smallest permitted axial repeat in this family. Even granting
that choice, the best upper estimate among the 48 is **0.467**. Different orientations,
multisite bases and interdigitating faces escape the argument.

The [sector calculation](room.py) pads the angular projections in the conservative
direction and connects overlapping radial intervals from the origin. A single-sphere
test exposed a missing final closure check after the last interval was consumed.
Allowing that check left the molecular results unchanged. This is a floating-point
exclusion calculation, without interval certification.

**Constructive counterexample to the need for flat rows.** Keep one molecule per
lattice site. Give adjacent columns offsets in x of halves, thirds or quarters
of the repeat P. Charge enough extra length for the compression at |γ| = 0.10.
Independently enumerate periodic contacts using the inverse basis to bound images.

| Allowed structure | Lowest φ | Median φ | Highest φ | Reaching 0.64 |
|---|---:|---:|---:|---:|
| Flat, upper estimate | 0.459 | 0.462 | 0.467 | 0 |
| Flat, constructed | 0.444 | 0.446 | 0.452 | 0 |
| Half-period option | 0.577 | 0.599 | 0.619 | 0 |
| Best shifted arrangement | 0.648 | 0.686 | 0.696 | 48 |
| With 16 nm x edge | 0.522 | 0.554 | 0.557 | 0 |
| With 32 nm x edge | 0.574 | 0.609 | 0.613 | 0 |

The flat solution came closer to its upper estimate than forecast. The upper
estimates varied by less than 0.01. None of the shifted constructions fit 0.80.
For the finite edge let s be the shortest fractional span of all the offsets.
Only m = floor(a/P − s) complete x repeats fit. Multiply the bulk result by mP/a.
The 32 nm survivor I expected is absent, and the preferred offset did not change
at 16 nm. A negative search here describes these constructions only.

[Forecast](ROOM_FORECAST.md) · [Search](room_scan.py) · [Independent checks](room.py) ·
[All 48](room.json)

## Q145–148 · give each strip its real dipole

Set a = (m+s)P to stop wasting a partial repeat. Set h = a/32, v = 0.60, G = 0.25 MPa,
B = 50 MPa and φ = 0.64, keeping the y and z edges periodic. At m = 12, 34 shapes now
fit and clear the earlier averaged screens even at Kₛ = 10¹³ Pa/m. At m = 64 all 48
fit but the averaged screen passes only at zero side stiffness of the two tested.

An ordered molecule carries three dipole components. A half-turn about y to obtain A
from B reverses x and z but leaves y unchanged. The gap between strips sees this
residual. Use each shape's full susceptibility tensor. For regions A, B and the two
gaps combined, require the same Dᵧ and zero mean Eᵧ. In each region i,

    Eᵧᵢ = (Dᵧ − Pᵧᵢ − εᵧ𝓏ᵢ E𝓏)/εᵧᵧᵢ .

Eliminate Dᵧ by weighting Eᵧᵢ by thickness. Include the resulting shear dependence
in stress and tangent. Limit the vector field magnitude in *every* region at every
step. The uniform side-gap failure above and this y gap are distinct.

- At rest 34 shapes have some acceptable roll under both charge descriptions,
  more than the minority I expected. Only 1.01% of the 720 × 48 sampled roll
  and shape pairs pass. Nulling just the MMFF94 normal projection fails the
  other assignment for every shape.
- With both opposite rolls of each rest optimum, the two side stiffnesses
  and every fitting pitch, **820 of 1,056** paired paths clear 50 V. **Zero**
  pass the complete test. The lowest worst field is **13.02 MV/m**.
- Repeating the search under load on a 1,440-angle grid at m = 12, 24 and 64
  still finds no pass. Angles were pruned only when even the largest allowed
  induced-field correction cannot rescue them. I expected a survivor.
  This is a discrete search, without a continuous no-go claim.

[Forecast](REGISTER_FORECAST.md) · [Tensor equations](register.py) · [Results](register.json) ·
[Loaded search forecast](AXIAL_FORECAST.md) · [Angle bound](loaded_roll.py) · [Q148](loaded_roll.json)

**Decision.** Remove the asymmetric long head. Trade some dipole per molecule for many
more molecules per volume and a permanent moment constrained by symmetry.
[Seven new molecules test that trade](AXIAL.md).
