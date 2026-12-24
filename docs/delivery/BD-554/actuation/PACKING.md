# Can the proposed molecules actually fit?

[Decisions](README.md) · [Line model](ORDER.md) · [Opposing populations](PAIRS.md) ·
[Explore the placements](workbench.html#packing) · [Replay](REPLAY.md)

**The dense two-site placement fails the declared contact test.** Giving two RFM-5
molecules more room helps opposite orientations much more than it helps equal ones.
The orientation with the best electrostatic energy at a single roomy placement depends
on the conformation. Counting how many placements are accessible changes the comparison
again. These are **Estimated** calculations on two fixed geometries.

## A freely chosen slide can reverse the result · Q79–80

Keep the square array of columns from [Q77](ORDER.md) with period 33.099 Å and
d = 6 Å. Restore the full line-charge energy, including terms even under reversal,
and slide one sublattice through the axial period.

For primary RFM-5 the best parallel shift is 9.454 Å. At this shift the two opposite
choices cost 1.879 and 0.830 kBT per site relative to the parallel pattern.
Allow the opposite pattern its own slide and it wins by **0.196 kBT**.
The other cases agree in sign. Across the two conformations and two charge sets,
parallel optima range from 8.61 to 9.45 Å. Opposite wins by 0.070–0.677 kBT
with free placement. Even at the parallel optimum, reversing just one column in
the primary example saves 0.276 kBT. Distinct competing patterns must be checked.

All four parallel optima fail the joint shear and tilt stability test, despite
positive curvature along slide. Local stability in one coordinate does not
justify a piezoelectric coefficient. [Forecast](WIDTH_FORECAST.md) · [Data](slide.json)

## Restore the molecular width · Q81–83

Use all 65 atoms of each unreacted RFM-5 monomer. The two-site cell has basis
(P,0,0), (0,d,d), (0,d,−d) and second origin (s,d,0) in Å. Rotate about x
independently on each sublattice. Reverse one molecule by a proper half turn
about y before its azimuthal rotation. Keep its chemical identity and internal
distances. For each placement find the smallest intermolecular distance divided
by the sum of the two illustrative atomic radii. Maximize that minimum over
the allowed placement. Include all periodic images except the molecule itself.

The radii in Å are H 1.20, C 1.70, N 1.55, O 1.52 and F 1.47.
[Structural contact statistics](https://doi.org/10.1002/cphc.201901083) help explain
why a unit cutoff is a sensitivity convention. There is no universal hard wall
at this value. Ratios below one indicate overlap under this convention.

| Best minimum contact ratio | Geometry 8191 | Geometry 65537 |
|---|---:|---:|
| d = 6 Å, free slide, parallel | 0.5371–0.5491 | 0.7643–0.7762 |
| Same site volume, period also free, parallel | 0.7975–0.7990 | 0.8282–0.8297 |
| d = 8 Å, original period, parallel | 1.1185–1.1302 | 1.2756–1.2874 |
| Flip in place at that parallel example | **0.1680** | **0.4964** |
| d = 8 Å, optimize opposite placement independently | 1.6069–1.6207 | 1.5970–1.6098 |

Rows show the best sampled placement and the numerical upper estimate for the
continuous optimum, rounded for display. The frozen flips have no search interval.
The volume test keeps d²P = 1,191.55 Å³ per site and varies P from 22 to 48 Å.
The first pass for 8191 straddled the 0.80 threshold. Refining the interval
to width below 0.0015 places its upper endpoint just below 0.80. The two best
periods differ sharply, about 22.48 and 37.96 Å.

### How the search works

For transverse displacement (y,z), the coordinates (y+z)/(2d), (y−z)/(2d)
locate a square grid. The nearest images have integer coordinates within a
sublattice, half-integer coordinates across sublattices. Treat the same-column
nonzero axial copies separately. In a box of azimuths, slide and optional period,
evaluate the exact nearest contact at the center. Following that same pair and
image gives an upper bound over the box by the triangle inequality. A rotation of
at most δ moves an atom at radius r by at most 2r sin(δ/2). Also account for the
translation and the changing spacing. Split boxes with the highest remaining upper
bounds. Independently enumerate images to check limiting contacts at the chosen
placements. [Fixed spacing](width.py) · [Variable spacing](cell.py) · [Data](cell.json)

These are floating-point bounds within this restricted search, with no interval
rounding guarantee. The mesh of possible molecular packings is much larger.
Nothing here rejects a disordered, flexible or differently coordinated material.
The 8 Å examples also give up **7/16 of the sites** of the original placement.
The calculation has left no explicit space for the junction material in either
case. Simply keeping the earlier polarization when widening the lattice would
double count that advantage. [Forecast](CELL_FORECAST.md)

## Roomiest placements versus many placements · Q84–86

First freeze the geometry witnesses *without looking at their energy*. Use a
neutral [Ewald calculation](https://doi.org/10.1021/acs.jctc.5c01753) in three
dimensions at d = 8 Å with conducting boundary, εᵣ = 3 and T = 298.15 K.
Subtract the intra-monomer interaction and divide by the two molecules.
Check a second splitting parameter and the independent line sum.
A spherical [surface term](https://doi.org/10.1063/1.4872019) gives a boundary
sensitivity, not a model of electrodes attached to the film.

| Geometry and charges | Opposite minus parallel, kBT per molecule | Collapsed lines | Spherical boundary | log(Z parallel / Z opposite) per cell |
|---|---:|---:|---:|---:|
| 8191, MMFF94 | +1.208 | +0.230 | +0.260 | −1.866 |
| 8191, Gasteiger | +0.931 | +0.371 | +0.674 | −1.586 |
| 65537, MMFF94 | −0.224 | +0.221 | −1.686 | −2.341 |
| 65537, Gasteiger | −0.337 | −0.090 | −0.695 | −2.630 |

In the energy columns positive favors parallel. In the final column negative favors
opposite. The final column is a *different calculation*. It includes many positions,
with the full 3D conducting-boundary energy. Collapsing transverse coordinates
even changes one energy sign in the selected placements. [Ewald results](ewald.json)

For each azimuth pair integrate the **allowed length of slide** rather than counting
random successful attempts. Each contact forbids an interval on a circle of length P.
Take the complement of their union. Average its length over 64 × 256 evenly spaced
azimuth pairs, exploiting the common quarter-turn symmetry. Check coarser grids.
At the unit contact cutoff the parallel fractions are just **1.119% and 1.189%**.
The opposite fractions are **12.121% and 14.720%**. At cutoff 0.90, the parallel
fractions rise to 2.93% and 4.28%. [Measure](clear_cells.json)

Draw uniformly from the allowed intervals, weighted by interval length. For each
of four conformation and sign choices use four blocks of 64 draws. Each of the
1,024 placements is evaluated under both charge sets. With u the energy per molecule
in thermal units, estimate Z as allowed fraction times mean exp(−2u). The factor
two is essential because a cell contains two molecules. Arithmetic mean energy
would give a different score. All four block signs agree within each comparison.
The weakest effective count is just **21.6 of 256**, slightly above the planned
cutoff of 20. The sign survives these diagnostics, but there is little margin
against a missed low-energy region. [Forecast](ENSEMBLE_FORECAST.md) · [Samples](cell_sample.json)

## Can a longitudinal bias select parallel molecules? · Q87

For an intentionally simple four-state comparison take Δ = log(Z parallel / Z opposite).
The log weights under a hypothetical field **along the molecular axis** are
`Δ+2h, 0, 0, Δ−2h`, with h the axial dipole times field divided by kBT. Use the
difference of the two parallel probabilities as average sign per site.
This field is distinct from the transverse drive in the shear calculation.

At 10 MV/m the estimated mean sign is 0.0071–0.0239. Locking many cells to the
same assignment multiplies both the field preference and the zero-field cost.
Larger groups can sharpen selection of the undesired state when the bias is too
weak. [Model](poling.py) · [Cases](poling.json)

This two-site periodic comparison neglects dispersion, induced charges, local
chemical constraints, collective fluctuations, defects and many other possible
cells. A roomier antiparallel placement does not provide a switching path, rate
or phase diagram. It does motivate asking if the opposite orientations could
**cooperate mechanically**. [Compensated pair](PAIRS.md)
