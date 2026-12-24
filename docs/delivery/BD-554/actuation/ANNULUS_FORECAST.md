# Q208–211 · can the fixture explain the stiffness discrepancy?

24 December 2026 UTC. BD-554 fc-bd-001-w55pw at 7b56c9e8. Exposure
through Q207, quiet-muscles T-018–021 and R-046–052, including
[the virtual report](CAMPAIGN.md#stack-sizing).
For the printed nominal exo-E62′ condition the previous analyst reported
19 ± 5 kPa tensile slope, 46.65 kPa from an ideal free film and a
thickness-correction inconsistency, 19.04 versus 20.9 V/µm. I have seen
the comparison endpoints in [Adeli et al.](https://doi.org/10.1021/acsami.2c23026),
Tables 2–4 and the Fig. 4 discussion. That paper describes an 8 mm electrode
inside a 25 mm opening, no prestretch, and local tensile slopes. The
calculations below have not been run. They test interpretation of exposed
figures. They are neither blind predictions nor database measurements.

## Q208 · what does the circular frame buy?

Use the stated lateral stretch as the radius ratio of the active circle.
Assume uniform in-plane equibiaxial expansion there, a flat axisymmetric
passive annulus outside, fixed outer boundary, ideal plane stress,
incompressibility, constant dielectric permittivity, no other tensions.
Use the exo-E62′ 66 µm comparison only. Take normalized neo-Hookean
mechanics. Solve the annulus using radial force balance and independently
by energy minimization with a refined mesh. Infer the uniform shear
modulus from the coupled voltage balance. Translate into nominal tensile
**tangent** at stretch 1.10. Compare against the printed 14–24 kPa range.

1. Predict a tensile slope within 14–24 kPa.
2. Predict more than a 30% reduction from the free inferred shear modulus.
3. Predict compressive radial membrane stress over at least half of the
   passive radial interval.
4. Predict voltage control stable against a small change of the common
   active radius with the passive material relaxed.
5. Predict the inferred tangent from a first-order, small-strain treatment
   of the annulus differs from the nonlinear result by over 10%, keeping
   the nonlinear active law in both.

## Q209 · transfer without changing the mechanical convention

Use the five unmodified conditions in Table 3, plus the exo-ME50′
illustration in the surrounding text. For the last use relative
permittivity 5.5, nominal thickness 32 µm, lateral strain .054 and 800 V
with the same diameter ratio as a sensitivity. Recalculate the corrected
fields in Table 3. For each of the six tests compare the inferred nominal
10% tensile tangent under the annulus calculation with the corresponding
reported central slope and its printed ± spread. No probabilistic claims.
Keep room-temperature uniaxial and device results distinct.

1. Predict exactly one of the original five recalculated fields differs
   from its printed counterpart by more than 5%.
2. Predict the frame reduces absolute log slope error for at least four
   of the six compared with the uniform free prediction, also using
   nominal tangent there.
3. Predict at most three annulus estimates within the respective ranges.
4. Predict an inferred-to-central slope ratio above 3 for exo-E50′.
5. Predict a ratio below 1 for its nitrile-modified comparator.

## Q210 · identify the missing stress before assigning a chemistry

Fit a common positive multiplying factor to required mechanical traction
relative to the model using each reported central slope. Use geometric
means. Leave out each of the five unmodified entries in turn and predict
the absolute log error on its required voltage given the reported strain.
Also compute voltage and charge slopes for the actual ring relative to
the active radius over stretch 1.001–1.25. Use diameter ratios 0 (free),
.16, .32, .50 and .75. Follow flat branches even if radially compressed.
Check first turning points analytically or with a refined root calculation.

1. Predict a worst held-out voltage factor above 1.5.
2. Predict a median held-out factor below 1.25.
3. Predict the .32 diameter ratio increases the predicted voltage at the
   .121 strain point by more than 20% over free at equal modulus.
4. Predict some ratio has a voltage turning point by stretch 1.25.
5. Predict no charge turning point up to stretch 1.25.

## Q211 · what uniaxial tension cannot tell us

Take the exo-E62′ central tensile slope as a target. Add a nonnegative
multiple of the squared positive part of I₂−I₁ to the incompressible
neo-Hookean energy. Here I₁ and I₂ are the first two invariants of
the right Cauchy–Green tensor. Try coefficients 0, 1, 10, 100, 1,000
in units of G. Compare homogeneous free motion and the T-020 charge-controlled
**direct** equilibrium grip and touch on the 141-layer, eight-volume
comparison, with no prestrain or annulus in these devices. Determine
whether one nonnegative coefficient could fit the free voltage point.
Keep this fit separate from the uniaxial comparison. Check the stress
by energy differences. No extrapolation to general deformation stability.

1. Predict the entire modeled uniaxial tensile curve through stretch 2
   remains invariant.
2. Predict the free fit needs a coefficient between 1 and 100.
3. Predict the fit changes the free loss of voltage stability, giving
   positive voltage slope everywhere from stretch 1 to 1.25.
4. Predict the original centered four-contact squeeze clears 32.7 N
   for at least one tested coefficient.
5. Predict the largest coefficient reduces static receiver motion by
   over 25% from the zero case.

Twenty conditions, Estimated. Preserve inadequate fits, instability,
compressive zones, and any failed refinements. None of the printed peak
voltage conditions are recommendations, operating limits or validation of
a 60 s hold.
