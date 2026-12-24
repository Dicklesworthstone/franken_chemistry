# Will the cage crystal keep its polarity?

**The unsupported polar arrangement has a much lower-energy competitor in
this search.** Giving the second molecule the opposite orientation initially
costs at least 7.48 kBT per molecule. Let the lattice vectors and relative
position change and the sign reverses. Both charge assignments find a
dipole-canceling arrangement more than 5 kBT below the sampled polar cells.
The difference is much larger than the maximum field preference of the
rigid molecules. A spontaneous, bulk polar crystal of the proposed CN
molecule is a poor default assumption.

This is a **local search of potential energy** in a rigid force model at
zero external pressure. The first polar search has one independent site.
The inverted search has two. An equal search budget for more general polar
packings is needed before interpreting the size of the gap. No entropy,
synthesis, measured packing, switching pathway or room-temperature phase
can be inferred. Opposite dipoles could even serve a device if the two
sites respond with opposite mechanical signs, as in [PAIRS.md](PAIRS.md).
That would require a physical symmetry-breaking connection to the load.

[Supported material](NEIGHBORS.md) · [Compensation](CENTER.md) ·
[Q180–183 forecast](FREE_CELL_FORECAST.md) · [Q184–187 forecast](DOMAINS_CN_FORECAST.md)

## The cost of finding a natural spacing

First change only q in diag(exp(−q), 1, exp(q)) at the original volume.
Keep the six local supports. Relax the molecule at each q and locate the
first stable zero of the force conjugate to q. Then change the charge
assignment and re-relax the molecule **at that same spacing**.

| Interior | q with MMFF94 charges | q with Gasteiger | Stress after change, MPa¹ | Tilt of CN at own zero¹ |
|---|---:|---:|---:|---:|
| A43 | .008235 | .010855 | −12.12 / +11.71 | .614° / .666° |
| A42 | .019789 | .021602 | −11.80 / +11.46 | .337° / .372° |

¹ First start from MMFF94, then from Gasteiger. Stress is for the Q156
whole-volume weighting. The largest shear allowed by the earlier model,
.10, only takes q to .004975. The four zeros therefore require changes to
the mounted geometry. None leaves the other charge model within .5 MPa.

## Remove the support as well

Hold the molecule fixed in space and relax all nine components of a
homogeneous deformation F acting on the row lattice A as A Fᵀ. This
includes relative orientation as well as volume and shape. The derivative
contains the real-space pair moment with respect to image translations
and the reciprocal derivative of phase, wavevector and inverse volume.
Check rotation balance against the torque on the molecule. Differentiate
the analytic gradient at two spacings and require a positive Hessian.

The four A starts converge. The B starts stop at stationary points with
negative curvature. They remain failures in Q181. Values below use the
19–24 Å switch and the [buffered pair law](NEIGHBORS.md). The molecular
energy zero is the separated rigid molecule, and one thermal unit is kBT
at 298.15 K throughout.

| A start and charges | Energy | Volume (Å³) | Density (kg/m³) | First translation to axis | q curvature in GPa² |
|---|---:|---:|---:|---:|---:|
| A43 MMFF94 | −19.009 | 413.94 | 936.0 | 12.80° | 8.03 / 7.46 / 7.03 |
| A43 Gasteiger | −18.540 | 413.77 | 936.4 | 13.19° | 8.86 / 8.19 / 7.65 |
| A42 MMFF94 | −19.009 | 413.94 | 936.0 | 12.80° | 12.56 / 12.08 / 11.02 |
| A42 Gasteiger | −18.540 | 413.77 | 936.4 | 13.19° | 13.29 / 12.66 / 12.01 |

² Per interior volume, with the orientation clamped, the rotations
released, then all other strains and rotations released at fixed
(εzz − εxx)/2. These are directional curvatures of the same prescribed
loading in the original molecular frame. Energy equality does not imply
equal curvature in that frame. For d = vec diag(−1, 0, 1) and the lattice
Hessian H, the last column's final value is 4/(dᵀH⁻¹d) times the energy
density unit. It includes volume relaxation.

The four stationary cells stay positive on N = 2, 4 and 6 wave grids,
omitting the three rigid translations at the origin. The smallest sampled
curvatures on N = 6 are 3.11 and 3.27 kBT/Å². Acoustic modes approach zero
at long wavelengths. A positive grid value supplies no uniform lower bound.
The density permits a nominal population fraction of at most .731–.732
before edge costs, versus the .70 goal. The relaxed crystal has turned
and changed its lattice. The original strip arrangement no longer follows
from this density comparison.

[Cell force and stiffness code](free_crystal.py) · [Q180–183 search](free_cell.py) ·
[Receipt including failures](free_cell.json)

## Follow the rejected searches

Each B saddle has a nearly degenerate pair of negative directions.
The most negative curvatures are −5.85 and −10.27 thermal units per
squared amplitude in F. A numerical eigenvector in this subspace is
arbitrary. Before restarting, project the first materially coupled
coordinate onto the pair and normalize that projection. The gap within
each pair is below 10⁻⁵. Apply ±.02 in Frobenius norm. All eight steps
lower the energy. All eight restarts reach the earlier A energies to
within 5 × 10⁻¹¹ thermal units after relaxing by another 1.57 or 1.85.
The forecast of an energetically distinct polar solution missed.

## Give the molecule an opposing neighbor

The simpler [1-cyanoadamantane crystal](https://doi.org/10.1088/0022-3719/17/24/005)
has documented antiparallel order at low temperature. The present compound
also has three ethynyl arms. The earlier crystal is motivation for an
alternative structure, with no transfer of its transition temperature.

For the chosen CN coordinates, inversion about the mean atomic position
is equivalent to a proper rotation and an atom permutation within
3.65 × 10⁻¹¹ Å. The map preserves the elements, all 35 bonds, bond orders
and both charge vectors. Double the A43 lattice for each nonempty subset
of the three lattice indices. For example, 011 reverses the molecules
when the sum of the second and third indices is odd. The same-orientation
two-site calculations reproduce the one-site energy to 2.49 × 10⁻¹⁴.
Reverse the second molecule at its centroid. Here are the **per molecule**
energy differences for fixed positions and the resulting absolute energies
after a new 12-coordinate minimization.

| Alternation | Fixed cost, MMFF94 / Gasteiger | Relaxed energy, MMFF94 / Gasteiger |
|---|---:|---:|
| 001 | 194.70 / 200.96 | −22.53 / −22.64 |
| 010 | 201.79 / 208.17 | −21.45 / −23.08 |
| 011 | 8.13 / 7.48 | **−24.21 / −23.84** |
| 100 | 60.28 / 60.68 | −21.33 / −20.23 |
| 101 | 220.69 / 218.17 | search bound / −23.15 |
| 110 | 227.85 / 225.30 | −23.88 / −22.39 |
| 111 | 68.25 / 68.10 | −21.50 / −22.92 |

The largest initial costs include severe overlaps. They do not measure
a reversal barrier. The second minimization varies the three components
of the separation between sublattices in addition to F. Inversion forces
the other three relative rotation coordinates to be stationary. Check the
Hessian in this additional subspace separately. Thirteen searches reach
positive curvature in both blocks. One leaves the allowed cell search
and remains in the receipt. An independent energy sum recomputes all 13.
A control changing both the real-space cutoff and Ewald splitting and
relaxing again shifts the winning energies by about +.117 thermal units.
It changes the closest ratio by less than .00017.

### The field comparison

| Charges | Best one-site polar | Best inverted | Difference | Maximum bias at 10 MV/m | Absolute difference / bias |
|---|---:|---:|---:|---:|---:|
| MMFF94 | −19.0087 | −24.2085 | −5.1998 | .03251 | 160 |
| Gasteiger | −18.5400 | −23.8445 | −5.3045 | .01632 | 325 |

Use the projected permanent moments, 4.011 and 2.014 D, from Q149.
Give the polar lattice the full favorable μE, and the inverted lattice
zero. The quotients are scales for **model sensitivity**. They omit
induction, boundaries and free energy. They are neither field settings
nor evidence for a measured poling requirement. The winning inverse has
a density of 1,068–1,070 kg/m³ and reaches .888–.890 of an old radius
sum. The simple contact convention would have excluded it. Both charge
assignments favor inversion here, contrary to the forecast.

[Restart and graph checks](inversion.py) · [Q184–185 receipt](inversion.json) ·
[Two-site solver](doubled.py) · [Competitor comparison](competition.py) ·
[Q186–187 receipt](competition.json)

Q180–187 met 26 of 40 conditions (4, 1, 2, 3, 4, 5, 3, 4).
The dominant unresolved issues are search asymmetry, dependence on the
short-range force law, entropic selection, molecular flexibility and
whether surfaces or covalent attachment would impose a different order.

[Give both packings the same freedom and add lattice motion](COMPETITION.md).
