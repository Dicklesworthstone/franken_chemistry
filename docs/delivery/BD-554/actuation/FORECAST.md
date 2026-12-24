# Quiet muscles · predictions before computation

Recorded in FrankenChemistry for fc-bd-001-w55pw (BD-554). Base 557de92f, shared checkout, 24 Dec 2026 UTC.
The first prediction is in EE mem_01MAKB4JGXEFTA311GNA027MNY. This file fixes the details and adds the next
three predictions **before** computing their results. Score only the declared contrasts. Show every miss.
Failed convergence, ambiguous identity, unresolved geometry and refused cases stay in the denominator as unresolved.

## Exposure

These are new **model forecasts**, conditional on chosen inputs. They are neither blind material predictions nor a
new test of data already read. All quiet-muscles design briefs, prior numerical examples, precedents, D-002 and the
follow-up audit were visible when choosing these tests. Reproduction of that arithmetic is a control. Literature
and additional sensitivity calculations are exploratory. No reported number will furnish a measured input or grant.

## Q1 · can a neutral slide supply an electrical handle?

Use two copies of one neutral molecule. Fix the heavy-atom centroid at the origin, put its RHF/6-31G* dipole
along +z and the normal to its heavy-atom plane along +y after projection. Use a methyl H to fix the azimuth
of acetonitrile. Freeze one ETKDGv3/MMFF94 minimum from 12 starts, seed 81523. Place the second at (x,y,0) Å,
with y = 4,5 and x = −5,0,2.5,5. Include a separate +90° rotation about x through its own centroid at x = 5.
Use gas-phase RHF/6-31G* with density fitting. Exclude closest contacts <1.2 Å. No fitting of positions to field.
Use ethane as a zero-dipole control, dummy equal-and-opposite point charges as an exact geometry control, a
diffuse basis sensitivity and a field derivative check. Only the primary basis determines the score.

* For acetonitrile, benzonitrile and N-methylacetamide, predict |Δμz| < 1.20 D for 0 to +5 Å parallel in all
  six molecule × separation comparisons. Count /6 and give maximum. This is the rounded scale of a 4 mC/m²
  polarization increment at one pair per nm³.
* Predict |Δμz| > 1.20 D in at least four of six when comparing +5 Å with its +90° version at the same position.
  Report also the combined slide and rotation relative to 0. These are prescribed geometries, no path or barrier.
  Reversing x alone at fixed positive y is a diagnostic, not a symmetry requirement. Inverting both x and y
  exchanges identical parallel partners and must leave the result unchanged.

## Q2 · when does stronger order hurt a loaded cycle?

Replace one ideal 125 nm³ domain with eight binary sites. Compare a ring, an open chain (one missing bond)
and independent sites, same polarization, volume and strain. Use pair energy −J sᵢsⱼ with s = ±1, j = J/kBT.
Single-site heat-bath updates with attempt time 0.5 ms, 298.15 K. Alternate 50 ms at +20 MV/m, 200 kPa
and 50 ms at −10 MV/m, unloaded. ΔP = 4 mC/m², step = 0.10, midpoint = 5 MV/m, series modulus = 15 MPa.
Use periodic populations and the signed delivery score σ[a Δu − σ/Y] with unrecovered load engagement.
Samples with negative scores cannot drive that protocol. The reversible load-switch idealization is separate.

* On j = 0, 0.5, 1, 1.5, 2, 2.5, 3, 4, predict that the peak periodic score of each topology is strictly
  interior and that the j = 4 ring has <10% of the equilibrium population swing at the same coupling.
* Predict the open chain beats the ring at j = 2 by >1 kJ/m³, yet loses to it in equilibrium at j = 1.
  Count each inequality separately (five checks including the two interior maxima). No tuning of the seam.

## Q3 · signed order and return

Reproduce the D-002 paired-rod calculation at fixed 13.34086 mm, 5 cm³ and the original −10 MV/m, 5 kPa
mount. Use a common axial load per path and number-weighted mean length (series mixture), no remount.
Reverse the moment of 5% of the pairs while retaining each pair's one-sided tilt potential. Evaluate at 10 Hz
and 0 and 5 ms scalar field-filter times with both contact-retained and released return. The reference length
is that of each mixture at its own initial −10 MV/m, 5 kPa, with the same macroscopic length and area.
Predict 95% forward fails 1.5 mm even at zero lag after release, and 99% forward fails it at 5 ms retained.
Report 2 binary scores and the forward fraction required wherever bracketed. This is an equilibrium projection
with one filtered input, no assumption of instantaneous real molecular response.

## Q4 · can a compliant dry lap hold?

Use 176.58 N, 40 mm moment arm, 2° allowance, 20 mm length, 20 mm width, **separate** 200 kN/m strap and
two elastic 7129 N axial rigidities. Use linear viscoelastic transfer with instantaneous z = 1.6,
relaxed/interfacial stiffness ratio 0.5 and single relaxation time 10 s. Impose a step load, free tails.
Predict that total travel passes at t = 0+ and exceeds the allowance at t = 60 s, even though maximum
edge shear has fallen. Score these three signs. Compare a constant-stiffness control and stiffer seams.
Relief, real contact, wear and erasure are independent tests. No inference of lifting from holding.
