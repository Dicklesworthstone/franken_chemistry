# Q21 · can the same withdrawal curve hide two different release outcomes?

24 December 2026 UTC, fc-bd-001-w55pw. The Q15 adhesive trajectory and Q16 equilibrium threshold
at 20 µm (0.298 µJ) are exposed. The Rust probe-tack example and its linear interpolation convention
are known. This is an inverse-problem test on authored curves. No observation of any real film.

Use Q15's separation shape and loss law on withdrawal at constant speed v. Two candidate surfaces have
(W, L) in µJ equal to A (0.5, 0.5) and B (0.25, 1.0). Both have speed scale τ = 1 mm/s. The effective
20 µm range is fixed and the nominal area is 10 mm². Generate 40 equal intervals on the tensile branch
at 0.25, 1 and 4 mm/s. Use rational inputs to the native fchem tack trace tool, recording any refusal.
Correct for analytically known sampling bias only when inverting this particular curve generator.

1. By construction A and B produce identical tensile traces at 1 mm/s. Predict identical Rust peaks
   and areas there, and an area ratio 1 − 1/1600 to the continuous integral (one arithmetic control).
2. Predict B has left the attractive zone at 100 ms on the second pulse at 2 N s/m while A is trapped.
3. With the two outer speeds only, predict an exactly matching, nonnegative alternative (W,L) on the
   opposite side of the threshold for each surface, allowing the speed scale to change (two checks).
   Test τ = 0.25 mm/s for A and 4 mm/s for B.
4. Use all three speeds. Allow the effective area integral at each speed its own ±1% error. Predict
   that the conservative interval inversion confines W to the correct side of threshold on both A
   and B, despite not knowing the positive τ (one combined check).

Five checks. For the last, bound the ratio of consecutive differences by plain interval division, solve
for the monotone inverse τ, then isolate W from the low and middle point with interval bounds. If
positivity fails report unresolved. Check larger errors and a withheld speed. No inference of product
tack, wear, lifetime, chemical mechanism, adhesion law or real contact from the instrumental curve.
