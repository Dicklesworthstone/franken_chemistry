# A crystal starting point for hexanoic acid

**Estimated · fc-bd-001-acpag · 21 December 2026.** The smallest C6 starting box under the face-spacing
and shape rules below holds **128 molecules**. The earlier 432, 436 and 440 molecule boxes remain useful
near the comparison size. All preserve the periodic inversion dimers. These geometries come from diffraction.
They do not supply the free energy of a phase, a bulk limit, the structure of a particular lot or a correction
to [either missed forecast](../lab-notebook/thermal-memory/extension/ACIDS.md). Both misses stand.

## What the evidence supplies

A bounded search (29 web queries plus DOI, crystallographic and archive lookups) found **0 of 2** targets
with independent, converged solid and liquid free energies on a common reference. This agrees with the
pre-search forecast. It does not establish that such data do not exist. Searches covered both acid names
and aliases, CIFs, polymorphs, trajectories, bulk melting, absolute Gibbs energies, Einstein crystals and
thermodynamic integration. Some publisher and database requests failed or returned only metadata.

* [Bond 2004](https://doi.org/10.1039/b307208h) and
  [COD 7050146](https://www.crystallography.net/cod/7050146.html) give the expected ordered C6 starting
  structure at 240(2) K in the C modification. It has four molecules per primitive cell, space group
  P2₁/c, and mixed hydrogen refinement. No pressure value occurs in the COD catalogue entry. The CIF
  contains a melting point. The geometry calculation omits it and gives identical inputs with that
  line removed for all five files. The study and prior scores were already visible.
* For C22, [form C](https://doi.org/10.1016/j.molstruc.2025.143392) links to
  [CCDC 2388013](https://doi.org/10.5517/ccdc.csd.cc2l4xpc) and
  [form Bₘ](https://doi.org/10.1016/j.molstruc.2025.145044) to
  [CCDC 2388012](https://doi.org/10.5517/ccdc.csd.cc2l4xnb). The DataCite records link each deposit
  to one paper. I found no single source resolving their competition. The [download
  procedure](https://support.ccdc.cam.ac.uk/support/solutions/articles/103000306188) asks for acceptance
  of conditions. No terms were accepted and no C22 coordinates were verified. Match the diffraction
  pattern at the actual pressure and temperature before assigning either form to a calorimetric event.
* The [Alexandria C6 card](https://www.virtualchemistry.org/molecule.php?filename=hexanoic-acid.sdf)
  groups formation free energies under gas properties. The [earlier coarse-grained
  study](https://pmc.ncbi.nlm.nih.gov/articles/PMC2859081/) uses C16, C24 and C26. The
  [Salman et al. benchmark](https://www.nature.com/articles/s41598-026-80735-3_reference.pdf)
  simulates C4, C8, C10, C12, C16 and C18. Neither target is in that set. Its 437-molecule liquid
  setup motivates the size comparison below. A cooling trajectory through a transition cannot by itself
  fix the relative entropy normalization of two restricted partition functions.

## Periodic checks

[The reader](../delivery/BD-554/acid_crystal.py) accepts only the five pinned COD inputs. It checks both
formulas, occupancies, setting, orbit, topology from the bonds and angle triples, covalent distances and
periodic contacts. For each pair it enumerates every image within 3 Å. If the fractional separation along
an axis is `u` and the distance between opposite cell faces is `h`, an image within radius `r` requires
`|u + n| h ≤ r` on that axis. This also catches two nearby images across a short cell dimension.
Each molecular donor must reach exactly one carbonyl oxygen on an inversion partner within 2.80 Å
and above 150° at H, and the return contact must give the opposite lattice shift.

| COD | Chain | T (K) | Recomputed volume (Å³) | O···O (Å) | O–H···O (°) |
|---|---|---:|---:|---:|---:|
| 7050146 | C6 | 240 | 719.041 | 2.644 | 178.1 |
| 7050148 | C8 | 170 | 884.589 | 2.631 | 174.8 |
| 7050150 | C10 | 170 | 1,063.022 | 2.629 | 168.1 |
| 7050152 | C12 | 270 | 1,290.413 | 2.629 | 170.4 |
| 7050154 | C14 | 270 | 1,472.607 | 2.627 | 178.4 |

All five give two reciprocal dimers per cell. The largest covalent length discrepancy is below 0.005 Å.
All calculated volumes agree within 0.5%. In C6 the shortest intermolecular contact is 1.769 Å and the
longest covalent bond 1.512 Å. The cell mass divided by volume gives 1.0730 g/cm³. The CIF's diffraction
density is also calculated, so this check has no independent measurement weight. Values use nominal
coordinates. Rounding, thermal motion, disorder and the hydrogen model limit their physical interpretation.

## Which C6 boxes fit?

Every perfect periodic supercell contains a multiple of four molecules. A liquid can still contain 437.
For matched fixed-N simulations the crystal would need a defect or a different count. As a design screen
use a 12 Å real-space cutoff, 2 Å skin, all face spacings strictly above 28 Å and a maximum to minimum
spacing ratio at most 1.25. The spacing test is sufficient and conservative. It is specific to the
starting cell. It cannot guarantee the cutoff remains safe under a fluctuating cell.

**First forecast missed.** Of 243 diagonal triples within 5% of 437 molecules, 17 satisfy the spacing test.
Only 3 × 9 × 4 satisfies both criteria. I had expected at least three. At 436 the cell count is the prime
109, so the best diagonal choice has aspect 57.45. The earlier screen is unchanged.

**Separate exposed follow-up.** Set A = 3a + b, B = 9b + c, C = ka + 4c in the measured basis. The determinant
is 108 + k. Modulo the three box translations, b ≡ −3a and c ≡ 27a, so copies at 0 through 107 + k steps
along a tile the box. A primitive partner offset (x,y,z) adds x − 3y + 27z steps modulo 108 + k.

| Box | Molecules | Dimers | Face spacings (Å) | Aspect |
|---|---:|---:|---|---:|
| diagonal | 432 | 216 | 43.19, 45.21, 38.12 | 1.186 |
| k = 0 | 432 | 216 | 43.19, 44.91, 37.05 | 1.212 |
| k = 1 | 436 | 218 | 45.11, 45.35, 37.39 | 1.213 |
| k = 2 | 440 | 220 | 40.75, 45.70, 37.73 | 1.211 |

The 436 prediction held. The predicted 440 shape failure did not. Gemmi and NumPy independently expanded
8,640, 8,720 and 8,800 sites in the three tilted boxes and recovered the same reciprocal dimers. The two
432 shapes provide a same-size control. Nearby counts cannot resolve a bulk trend. Before running the
[phase solver](../delivery/BD-554/thermal_equilibrium.py), independently specify the Hamiltonian and nuclear
treatment, common pressure, normalized references for every solid and the liquid, independent starts,
phase restrictions, long-range corrections, and a size series with uncertainty and convergence bounds.
No such run was made. Do not assign an entropy of fusion by counting the two dimers.

## How small can a starting box be?

The [compact box search](../delivery/BD-554/acid_supercell.py) drops the requirement to stay near 437.
It keeps the 12 Å cutoff, 2 Å skin, strictly greater than 28 Å between opposite faces and aspect at most
1.25. For the contraction columns, multiply all three face spacings by the specified length factor before
applying the same screen. The molecules and hydrogen bonds are checked at the measured geometry, without
contracting their bonds. The factors are design margins. No pressure or response to strain is inferred.

| Linear factor | Predicted minimum | Minimum found | Fewest diagonal | Shortest face spacing after scaling (Å) | Aspect | Dimers |
|---:|---:|---:|---:|---:|---:|---:|
| 1.00 | 144 | 128 | 144 | 28.2521 | 1.0191 | 64 |
| 0.95 | 172–196 | 160 | >240 | 28.0842 | 1.0079 | 80 |
| 0.90 | 196–240 | 184 | >240 | 28.5730 | 1.0242 | 92 |

**All three predictions missed high** (Bead comment 2216). The first basis is
`(4b − 2c, 4b + 2c, 2a + c)`. Its index is 32, so the box contains 128 molecules and 2,560 atoms.
This uses 70.4% fewer molecules than 432. The saving in computation depends on the solver. The spare
0.2521 Å would disappear under a uniform contraction of about 0.9%. Recheck the actual box at every
cell change. A simulation with a variable cell cannot rely on the initial clearance.

### Scope of the minimum

Let H be 28 Å divided by the chosen factor. For a feasible box with volume V, every edge length L
lies strictly between H and V/H². Project the other two edges onto a plane perpendicular to that edge.
The projected parallelogram has area V/L and both altitudes exceed H. Hence V/L exceeds H². This also
gives V > H³. The absolute value of each integer coefficient of the edge is bounded by its length
divided by the corresponding primitive face spacing. These bounds make enumeration finite.

The search covers integer bases of index 1 through 60, stopping after the first successful size and
its ties. Changing signs or permuting edges preserves the test. Other bases of the same lattice can
change the face spacings, so they must be tested. At equal size maximize the shortest spacing, then
minimize aspect and break remaining ties by row order. The calculation uses integer arithmetic after
rounding the nominal Gram entries to multiples of 10⁻¹² Å². An independent search uses the unrounded
Gemmi cell and NumPy inverses, both signs, and no pairwise area pruning. Even allowing 10⁻⁸ Å extra
clearance and 10⁻⁸ extra aspect in that search found no smaller box. The selected spacings agree within
10⁻⁸ Å. The minimum applies only to the specified face test. A different image algorithm could allow
smaller boxes.

For a row matrix M with positive determinant d, an integer translation t has box coordinates
`t adj(M) / d`. The three unit translations generate all d residues modulo the box. The in-memory
`dimers` iterator uses these origins and applies the primitive partner shift to the **entire** second
molecule. Its Cartesian coordinates in Å can extend outside the box. Move whole pairs by box translations
if needed. The CLI emits only the summary and integer bases. Keep the private coordinates outside Git.

Doubling all lengths at fixed shape gives **1,024, 1,280 and 1,472** molecules. Across the six boxes,
the independent check recovered all 84,960 sites, the covalent lengths and the reciprocal donor pairs.
Each O1 has exactly two O2 sites within 2.80 Å, its own carboxyl oxygen and the oxygen of its partner.
The inversion pairs also pass the original angle test. Repeating an identical geometry supplies a size
control. It gives no independent samples. Compare equilibrated phases at equal molecule counts and use the earlier
two 432-molecule shapes to check sensitivity to shape. The liquid, competing forms and common free-energy
reference are still missing.

## Reproduce

From the checkout set `B="$PWD/docs/delivery/BD-554"`. Use an SSD scratch directory containing
`quarantine/7050146.cif` and, for the controls, 7050148, 7050150, 7050152 and 7050154 with the same extension.
Use COD revision 297177. The reader checks each file's SHA-256 before parsing. Run from scratch.

```sh
rch exec -- python3 -IB -Werror "$B/acid_crystal.py" --controls
rch exec -- python3 -IB -Werror "$B/test_acid_crystal.py" --archive
rch exec -- python3 -IB -Werror "$B/test_acid_crystal.py" --gemmi
rch exec -- python3 -IB -Werror "$B/acid_supercell.py"
rch exec -- python3 -IB -Werror "$B/test_acid_supercell.py"
rch exec -- python3 -IB -Werror "$B/test_acid_supercell.py" --gemmi
```

The compact search needs only COD 7050146. Its five public tests run without that file. The independent
mode adds three tests against the archive using Gemmi and NumPy. Python 3.11 through 3.15 reproduced the
same summary bytes (SHA-256 `9b57a53c10853f09ac7bd36c7d1ccb0ba02a0227a0da42597879f3b6a21b0827`).

[Tests](../delivery/BD-554/test_acid_crystal.py) without flags require no downloads. The independent
mode includes the archive tests and needs Gemmi 0.7.5 and NumPy 2.5.5. Public, archive and independent
runs passed 6/6, 11/11 and 13/13 respectively. The last two counts include preceding tests.
Pre-search, diagonal and tilted plans in workspace EE are `mem_01MABEE0FYE5YAWB27QXWNVZNV`,
`mem_01MABEPB8QEJT9XN125VAKMBVP` and `mem_01MABEWTGVE8DB298B4PKG6HZ4`.
