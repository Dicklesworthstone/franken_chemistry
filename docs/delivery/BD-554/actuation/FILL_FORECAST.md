# Q153–155 · use the remaining space and trim all exposed faces

BD-554 fc-bd-001-w55pw, 7e0f2ade, 24 December 2026 UTC. Exposed to the
lower charge shortage at .60, axial.json and its complete graph and
electronic comparisons. The v dependence and finite strip counts below
have not been read. Estimated only.

## Q153 · increase the polar share

Keep the exact Q152 poses, orientation choice, material parameters,
slide stiffness, m, fields and pressure. Vary v from .60 to .80 in
steps of .025. Recompute the internal fraction φ = v/(2t/a), electrical
tensor and populations. Require both charge models, all thermal and
dimension checks and the x edge already charged in Q152. No change to
the 10 MV/m or 50 V tests. Include the .60 controls.

1. Predict at least one pass for the direct CN head.
2. Predict none besides CN.
3. Predict the first success of CN occurs at .65 or .675.
4. Predict CN with m = 48, v = .70 passes at both Kₛ choices.
5. Predict fewer than half of the tested (m,v,Kₛ) choices pass for CN.

## Q154 · what turns on the electrical estimate?

Separately replace each shape's permanent moment by its same-geometry
RHF vector in the same frame. Retain both MMFF and Gasteiger
displacement susceptibility estimates as a sensitivity, without calling
either a quantum derivative. Same v grid, poses and paired conditions.
Use the original thermal and scatter limits to isolate the permanent term.

1. Predict at least three heads now have a pass.
2. Predict the cyanoethynyl head has the lowest feasible voltage on
   this grid, measured by the larger of its two values at a common setting.
3. Predict no pass for F or CF₃.
4. Predict at least one pass at v = .60.
5. Predict at least one case that passes across both charge models in
   Q153 and both sensitivities here, at identical settings.

## Q155 · two finite cross sections

On the preselected direct CN crystal only, take 12, 16, 20, 24,
32, 48, 64 repeats plus 96 as a large reference. The m = 96 control
does not enter Q153. Keep the Q151 lattice at its original spacing for
capacity. Rotate the first, second or difference vector to run along z,
and include all primitive vectors with integer coefficients of magnitude
≤ 3. The other generator may be changed by integer row operations with
unit determinant. Restrict both strips to the available width along y
using all atomic supports at unit radius. A has m x repeats, the earlier
x boundaries, and continuous z. B has continuous x and finite z of
width a with enough space for free sliding along x. Use a common row
orientation. Count complete rows and explicit z positions, allowing a
translation of the whole lattice up to one period in z. Do not add atoms
to the unallocated support. Use the lesser of the two achievable fractions
for the same pitch. This tests capacity, not mechanical admission.

1. Predict at least one capacity ≥ .70 in v.
2. Predict none at .70 before m = 24.
3. Predict both m = 48 and 64 reach at least .675.
4. Predict at least one Q153 CN pass loses to this extra edge charge.
5. Predict at least one Q153 setting with enough space and all four
   charge sensitivities still passing.

Fifteen tests. A successful count needs a *matching* occupancy witness
and an independent sliding-force test. The interfacial force is not
implied by geometric continuity. Ordered placements do not establish
a stable bulk state.
