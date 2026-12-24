# Q127–129 · can one isotropic solid supply the six springs?

24 December 2026 UTC. BD-554 fc-bd-001-w55pw, 7e0f2ade. Q121–125 exposed.
The isolated-sphere stiffness 6πGa already suggests a scale problem, of
order 10² MPa for a one-ångström support at the Q121 stiffness. The 18 by
18 coupled displacement calculation and thermal checks have not been run.
This is an Estimated sensitivity test of a boundary condition. No continuum
prediction at the scale of an atom is admitted.

Use all 48 A3 geometries, the original Hessian spacings and the Q122
f = .400, 2° static test with both charges. Use positive shear moduli G in
{.1, .25, .5, 1, 2, 5, 10, 20, 50, 100, 200, 500, 1000} MPa and shell
radii a ∈ {.5, 1, 1.5, 2.5, 4} Å on the six grip carbons. Replace the
six independent springs by the inverse shell-averaged displacement
Green function for a single molecule in an infinite incompressible elastic
solid. Use the coefficients of [Eq. 9 here](https://arxiv.org/pdf/1602.02170#page=13)
in the static elastic problem with shear modulus in place of viscosity.
The shells can overlap. They represent distributed forces. The matrix
is a separate parallel load with modulus G referred to the whole film,
as in Q122. Also report the deliberately optimistic case where that load
is waived. Keep the chemical occupations, density and ideal alignment
fixed. This omits interactions with other inclusions and double counts
available space. It is a test of costs, not a new material property.

## Q127 · compliance and thermal cost

Transform the projected response into six absolute displacements,
downdate the midpoint springs and update the full coupled stiffness.
Reproduce the 25 k₀ independent-contact law before using the shell law.
Bound harmonic widths from below by restricting motion to rigid motion
of the molecule. Include absolute grip fluctuations and those relative
to their common centroid. Check both spacings.

1. Predict no case at G ≤ 1 MPa retains even one of the 48 starts under
   both Q121 width conditions.
2. Even after removing translation, predict no such start at G ≤ 1 MPa
   passes core ≤ .30 rad and grip ≤ 1 Å relative to the centroid.
3. Predict for at least one radius all 48 pass the original width conditions
   by 200 MPa.
4. Predict that the smallest sampled G retaining all starts at .5 Å
   is at least double the corresponding minimum at 4 Å, both defined.
5. Predict the *rigid* estimate of worst absolute contact drift alone
   rules out 1 MPa at all radii and in all 48 starts.

## Q128 · is local support cheap in the bulk?

1. Predict zero cells pass the joint Q122 motion, charge, field and
   absolute width screens after paying G.
2. Predict at least one passes with G waived but the coupled contact law kept.
3. Predict at least one cell at G ≤ 1 MPa passes voltage and rest
   imbalance with the full load if both width conditions are ignored.
4. Predict that paying G adds at least 200 V under each charge in
   every cell where all absolute widths pass.
5. Predict at least one radius with a ≥ 1 Å for which the contact
   contribution to M exceeds 1.5 MPa at its first all-eligible G, before
   multiplying by .4.

## Q129 · compare equal self-compliances

Set G for each radius to give exactly the Q121 self stiffness in isolation.
Repeat the calculation on both spacings and compare against independent
springs without the parallel cost. Use the 2° A3 contribution for modulus,
the mixed terminal coefficient for slope and Q121 for zero-field widths.

1. Predict a larger worst absolute drift at every radius.
2. Predict smaller worst core width at a = 4 Å.
3. Predict that at least one radius loses absolute eligibility for
   at least 24 starts.
4. Predict the contact contribution to M at 4 Å exceeds the independent
   value by at least a factor two.
5. Predict all ten mixed charge slopes stay within 10% of the respective
   independent values.

Fifteen checks. Retain numerical disagreements across derivative spacings
and refuse an unresolved classification. Do not infer a general bound
for structured supports, a proof of phase or a physically realizable
solution from these tests.
