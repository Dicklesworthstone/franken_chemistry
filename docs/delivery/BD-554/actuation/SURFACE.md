# Can the two sides slide? · Q157–163

[Decisions](README.md) · [The CN geometry](AXIAL.md) · [Replay](REPLAY.md)

**Equal periods give large forces.** Changing one row out of 43 lets forces cancel almost
exactly in a rigid, perfectly aligned repeating contact. Ending the contact, moving cells
out of line or making a shallow surface layer flexible brings the forces back. This is a
reason to investigate finite edges and slip in the same specimen as the shear response.
It does not establish low friction.

## Q157–158 · cancel the force without canceling the polarization

Take the [four explicit CN strips](AXIAL.md) at zero strain. A slides along z and B
along x. Keep the true finite y width, fixed normal separation, an infinite left side
and N complete periods on the right. Use the two charge assignments divided by a common
relative permittivity of 3. Add an illustrative pair interaction in kcal/mol,

    0.05 [(R/r)¹² − 2(R/r)⁶] ,

where R is the sum of the two [contact radii](PACKING.md). Both combinations are
**Estimated**. The neutral atomic charges, well depth and dielectric rule do not specify
an actual intermolecular force field. This choice makes both repulsion and attraction
visible. The question of finite edges is motivated by [work on graphitic contacts](https://pubmed.ncbi.nlm.nih.gov/33016762/).
No measured friction or material coefficient is imported from that system.

Expand the left potential along the sliding line. At wavenumber k and perpendicular
distance ρ use 2K₀(kρ) for 1/r and the analytic transforms of the two inverse powers.
Sum phases for shared offsets before summing over atoms. A constant potential makes no
contribution to sliding. Check the transforms against real-axis integrals. Use 4,096
slip samples with a second 2,048-point check. Differentiate the coefficients once to
get traction, twice for stiffness per area. The diagnostics are peak absolute traction
≤0.01 MPa and peak absolute stiffness ≤10¹³ Pa/m. The second is a proxy for the local
slope in the [device model](PIVOT.md). A periodic force has a changing sign and slope.

When A43 faces A42 the right to left period ratio is 42/43. When B81 faces B80 it is
80/81. If M is 43 or 81, the normalized multiplier on harmonic ℓ is

    Sℓ(N) = Σⱼ exp(−2πi ℓj/M)/N,  j = 0, …, N−1.

For N a multiple of M it vanishes unless ℓ is divisible by M. This follows from summing
a geometric series. No repulsive forces have disappeared at individual sites.

| Pair and length | N | Peak shear, MPa¹ | Peak absolute stiffness, Pa/m¹ |
|---|---:|---:|---:|
| A43 on A43 | 1 | 10.17 / 4.91 | 8.95 × 10¹⁶ / 3.73 × 10¹⁶ |
| B81 on B81 | 1 | 0.270 / 0.188 | 1.91 × 10¹⁵ / 1.28 × 10¹⁵ |
| A43 on A42 | 7 | 2.37 / 1.61 | 2.07 × 10¹⁶ / 1.25 × 10¹⁶ |
| B81 on B80 | 7 | 0.00651 / 0.00239 | 4.32 × 10¹³ / 1.68 × 10¹³ |
| A43 on A42, one pitch | 27 | 0.592 / 0.338 | 5.15 × 10¹⁵ / 2.36 × 10¹⁵ |
| B81 on B80, one pitch | 64 | 0.00161 / 0.00059 | 1.07 × 10¹³ / 4.12 × 10¹² |
| A43 on A42, 5 µm | 2,333 | 0.00634 / 0.00443 | **4.08 × 10¹³ / 3.37 × 10¹³** |
| B81 on B80, 5 µm | 5,468 | 0.000029 / 0.000011 | 1.99 × 10¹¹ / 7.27 × 10¹⁰ |

¹ MMFF94 charges then Gasteiger charges, each with the same 12–6 term. The length is
rounded to the nearest whole right period. The 5 µm example is illustrative. A real
side need not terminate exactly there or at a complete molecular unit.

**Correction to the tiny residuals.** The original kρ cutoffs 34 and 50 answer the coarse
pass/fail question. They exclude all of the first surviving B harmonic and understate A.
The stored [Q158](surface.json) zero for B is truncation. I repeated that harmonic at
155 and 240 for A, 620 and 695 for B. The two deeper values agree to relative 10⁻⁸.
At N = M the first surviving terms have formal peak scales around 4 × 10⁻²⁴ and
3 × 10⁻¹⁸⁷ MPa respectively. Only the strong suppression is meaningful. The database
retains both results, with no extra forecast credit. [Deeper calculation](elastic_scan.py) ·
[First terms](elastic_repeat.json)

## Q159–160 · edges and broken registration

I expected both 5 µm examples to pass. The A traction is small enough but changes too
quickly with position. B already passes at 80 periods, contrary to my prediction that
both lose at a single missing period. At 8M+1 periods the remaining peak tracks the
inverse length scaling of the one excess period.

Give each right period a common longitudinal offset, drawn independently with Gaussian
width σ. The expected squared magnitude of its averaged phase is

    exp(−k²σ²) |Sℓ|² + [1 − exp(−k²σ²)]/N .

Summing the harmonic powers gives rms traction averaged over slip and disorder. At N = M,
0.01 Å noise gives 3.70 and 1.59 kPa on A. At **0.1 Å** these become **36.9 and 15.8 kPa**.
The 4,096 seeded trials give 36.9 and 15.8 kPa to similar precision. Increasing the
contact to 8M reduces the rms by √8. B is much less sensitive for this termination.
A Gaussian whole-period displacement is distinct from independent movement of each atom.

[Forecast](SURFACE_FORECAST.md) · [Fourier calculation](surface_scan.py) ·
[Coefficients](surface_scan.json) · [End and noise tests](surface.py) · [Results](surface.json)

## Q161–163 · let the right surface relax

Take exactly M periods. Give the right cells longitudinal displacements uⱼ with zero
mean and periodic boundaries. Follow one local minimum while advancing and reversing
mean slip δ by one left period. The energy per area is the average over j of

    V(δ + jb + uⱼ) + Yd (uⱼ₊₁−uⱼ)²/(2b²).

Here b is the right period, Y = 106.67 MPa the assumed strip modulus and d the depth
that moves. This one-dimensional elastic chain omits edge relaxation, normal motion,
defect creation, temperature and activation. The smallest nontranslation elastic
curvature is 4Yd sin²(π/M)/b². If it exceeds the sum of all absolute potential
curvature amplitudes, the modeled energy is strictly convex at fixed mean. B clears
this sufficient test at every d. A fails it even at full depth. Failing this bound
does not itself prove multiple minima.

| Depth d | Peak A traction, MPa | Maximum local A axial strain | Interpretation |
|---:|---:|---:|---|
| 1 nm | 0.313 / 0.00562 | **12.75%** / 8.26% | First estimate outside the 10% strain screen |
| 3 nm | 0.00778 / 0.000015 | 5.57% / 3.66% | Both below the traction diagnostic |
| 10 nm | 0.0000063 / <10⁻⁷ | 2.25% / 1.25% | Weak residuals |
| 58.91 nm | <10⁻⁸ / <10⁻⁸ | 0.41% / 0.22% | Small relative distortion |

The worst first-order forced shift was 15.17 Å, less than the whole right period
I predicted. At 1 nm in the first law the relaxed path jumps and the finer work
integral less final stored-energy change is 0.492 mJ/m². That example exceeds the
local strain limit. The second law gives 0.0020 mJ/m² after accounting for its
different end energy. These values describe a particular quasistatic minimization.

Separate the work evaluated by trapezoids from the energy released on each finite
relaxation step. At 1 nm on A the latter falls from 1.097 to 0.799 mJ/m² on halving
the step for the first law. The second falls nearly by half. Neither met my forecast
of a reduction below 25%. Some small peaks change by over 5%, but no 0.01 MPa or
0.10 strain classification flips on refinement. All sufficient-convexity cases
recover stored energy to within 10⁻⁶ mJ/m². No value here measures sliding loss
in a physical film.

A translation symmetry test exposed rounding in the two archived periods. Rebuilding
the right period directly from the left and the integer ratio changes peaks by at most
8.05 × 10⁻¹⁰ MPa over both grids. The 15 Boolean outcomes are unchanged. Treat the
very small computed forces as numerical residuals.

[Forecast](ELASTIC_FORECAST.md) · [Solver](elastic_scan.py) · [Original paths](elastic_scan.jsonl) ·
[Analysis](elastic.json) · [Integer-ratio paths](elastic_exact.jsonl) · [Comparison](elastic_repeat.json)

**Decision.** An infinite or exactly repeated lattice is an optimistic control. A useful
film must retain both low traction and low differential stiffness through finite ends,
strain, defects and local relaxation. The separate calculations above do not yet couple
these effects. The small internal contact margins of the [CN lattice](AXIAL.md) also
require a direct thermal and mechanical test.

[That calculation](CRYSTAL.md) finds two independent failures of the proposed lattice.
