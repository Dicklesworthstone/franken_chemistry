# Q63–64 · Does a movable support transmit the molecular rotation?

24 December 2026 UTC, fc-bd-001-w55pw, 7e0f2ade. Exposed to the MMFF94 axial and
pinned results through Q62, the two J3 geometries, Q53's single-angle hypothesis
and the [proper piezoelectric response distinction](https://doi.org/10.1016/S0022-3697(99)00273-5).
The three-arm restraint gave roughly 0.0004 rad per MV/m. Moving support points
have not been solved here. Geometry below is a **hypothetical** harmonic contact,
with no claim about the geometry of reacted groups. An isolated precursor in
springs is neither a thermodynamic phase nor a molecular dynamics trajectory.

## Q63 · Can there be both orientational stability and mobility?

Keep both J3 minima in Q61. Remove the six rigid motions from the intramolecular
curvature and restore them as free degrees of freedom. Each arm gets one isotropic
spring at the midpoint of its two vinyl carbons. Use the displacement of this
midpoint, with its reference position as equilibrium. Check the one-point,
two-point and three-point support ranks. Use the latter only for predicting
response. Sample k = 3RT/(1 nm)² times 0.1, 1, 10 and 100, at 298.15 K. Use
fixed MMFF94 charges as the primary set and Gasteiger as an alternate. No charge
redistribution. Compare a fully rigid molecule with flexible arms.

1. Predict three, one and zero surviving rigid motions respectively when using
   one, two and three distinct supports on each J3 sample.
2. Predict the primary mean tilt per unit transverse field at k exceeds ten times
   the all-held Q62 value on both starts.
3. Predict the softer tilt direction at k gives local harmonic rms >0.5 rad
   on both starts. Treat such angles as warnings about the small-angle model.
4. Predict the primary mean tilt falls by a factor >5 from k to 100k on both.
5. Predict the flexible response exceeds the rigid-body tilt magnitude at 100k
   by >50% on both samples.
6. Predict no scale has both softer-direction rms ≤0.30 rad and primary mean
   tilt magnitude ≥0.005 rad per MV/m on either sample.

## Q64 · What is the sign at a moving electrode?

Use x along the original polar axis. Average over the azimuth of z transverse to x
using the half trace, and check with a separate angular sweep. Apply homogeneous
simple shear x⊗z to the **support targets** and retain the two residual spring
forces and mechanical work directions separately in the energy. Record core tilt,
the change in displacement dipole along z, and effective tangent shear stiffness
of these three contacts. Use the Q56 J3 junction concentration at ideal stiffness
to give scale to the latter two. There is no contribution here from the remaining
molecules. Compare the actual projection with a rigid dipole of equal initial axial
moment. For the transpose shear z⊗x, remove the affine transport of dipole in the
moving reference frame. Compare direct and converse responses after this correction.

1. Predict negative signed MMFF94 coupling (charge per area per shear) at k and
   at 10k on both samples for x⊗z. A negative response can be wired in reverse.
2. Predict the uncorrected transverse dipole derivative changes sign for the
   transpose shear at k on both samples.
3. Predict the magnitude at k exceeds 3 mC/m² from these junctions alone on
   both samples, assuming full alignment and equal strain.
4. Predict at least one mean coupling at k or 10k differs in magnitude from axial
   moment times the measured core-angle derivative by >20% of the latter.
5. Predict the junction-only relaxed shear modulus at k is <1 MPa for both.
6. Predict |e| at 100k is at least half of |e| at k for both, even if free
   mobility has fallen.

Six binary predictions for each. Require force balance, reciprocal derivatives,
positive curvature on the supported space, nonnegative relaxed stiffness, and
agreement under a halved Cartesian gradient step (1% for tilt, 0.02 mC/m² for
charge). Check an independent reduced solve against a full Cartesian solve and
compare two ways of computing mechanical energy. Large thermal angles or
incompatible reference states forbid a bulk conclusion even if a derivative
passes. No measured data or authorization to fabricate or operate a device.
