# Which molecular shapes let a junction turn?

[Decisions](README.md) · [Harmonic bound](GUIDES.md) · [Finite loaded motion](NEAR.md) ·
[Examine the shapes](workbench.html#near) · [Replay](REPLAY.md)

The strongest lead in this search is a specific geometry. **Place the three points that
carry load nearly in a plane perpendicular to the molecular axis.** Shear can then turn
the whole molecule while hardly changing the distances among those points. Moving
attachments farther apart along the axis stabilized the orientation in many geometries,
yet raised the resistance to the same shear.

All results are **Estimated**. These are proposed neutral, unreacted graphs. Curing would
change the very groups used to define the supports. The calculations give no evidence of
synthetic accessibility, chemical lifetime, alignment or a stable phase. A minimized
conformer is a local stationary structure. The number of starts finding it is not a
probability in a material.

## Screening conditions

Use the same surrounding prolate material and junction roles as [Q93](PAIRS.md). Keep
a single junction volume fraction of 0.43845016. Each region is assumed to have density
1,200 kg/m³. Use the high mass endpoint from the native chemistry tool for every graph
and the same seed 8191 host. Count a motion pass when all four conditions hold.

1. Worst local harmonic core fluctuation ≤0.30 rad.
2. Worst one-dimensional contact fluctuation, including translation, ≤1 Å.
3. Absolute short-circuit charge per area per unit shear ≥10 mC/m².
4. Absolute free shear per unit nominal field ≥5,000 pm/V at the terminals.

For a fifth condition require resting axial imbalance ≤5% of the sum of the absolute
weighted contributions. Apply the charge conditions to MMFF94 and Gasteiger separately.
A joint pass requires the exact same geometry under both charge descriptions.
The stiffness itself always comes from MMFF94. Give each of three vinyl midpoints
one spring. Where specified, replace their nine independent coordinates by a coupled
positive semidefinite spring, as described in [Guides](GUIDES.md).

## The first two examples were misleading · Q99–100

The [J3 probe](JUNCTIONS.md) puts all three reactive groups in a branched tail.
The first two low-energy examples could both be made to pass with individually
adjusted mechanical guidance and individually chosen composition. In two **new**
batches of 24 attempts, the strongest allowed support already exceeded the angular
cutoff in 31 of 48. Thus even ideal directional weakening cannot rescue those starts
under the spring ceiling. Of 17 remaining, 12 had theoretical mean gain above one.
Only five had mean gain over twice the scalar maximum.

| Rule on the 48 fresh J3 starts | Four conditions, primary | Four, both charges | Five, both charges |
|---|---:|---:|---:|
| Individual matrix from each Hessian at 70% of available gain | 17 | 14 | 2 |
| Scalar gain 0.70 | 8 | 5 | 0 |
| Gain from positions only | 6 | 5 | 1 |
| Shape borrowed from the original 8191 example | 2 | 2 | 0 |
| Three independent springs at 500 k₀ | 0 | 0 | 0 |

The position rule uses `A = 0.27 (PᵀP)¹ᐟ²` for the centered 3×2 transverse contact
matrix P in Å. It sees neither the molecular stiffness nor charge. It missed the
prediction of at least 16 primary passes. The one five-condition joint pass was
seed 104729, start 16. The lowest-energy example of the second batch, 130363 start 5,
recovered the earlier projected ratio of 58 and ceiling of 0.928. A new seed need
not yield a new shape. [Forecast](TRANSFER_FORECAST.md) · [Acquisition](transfer_scan.py) ·
[Calculations](transfer.py) · [Results](transfer.json)

## Move the attachment points without changing mass · Q101–104

Start with the same three-ring, fluorinated cyano core as [RFM-5](POLAR.md).
Shorten its linear spacer from five to two carbons and retain one terminal acrylate.
Add two aryl acrylates at positions flanking a substituent on one ring.

- **Near** places the two new branches next to the benzylic attachment at the tail end.
- **Middle** places them next to the bridging oxygen on the central ring.
- **Far** places them next to the bridging oxygen on the ring bearing the nitrile.

The three [Rust graphs](isomer_identities.json) have the same formula C₃₃H₂₁F₄NO₁₁
and molar mass interval 683.4708–683.5515 g/mol. The native parser and an independent
RDKit comparison check formula, connectivity and charge. Use the two Q99 seeds,
104729 and 130363. Keep every attempt including failed ones. Indices start at zero.

| Graph | Median rms at exactly fixed points | Median rms at 500 k₀ | At or below 0.30 rad at 500 k₀ | Position rule, four primary | Scalar 0.70, four primary |
|---|---:|---:|---:|---:|---:|
| J3 | 0.326 | 0.340 | 17/48 | 6/48 | 8/48 |
| Near | 0.233 | 0.255 | 36/48 | 3/48 | **23/48** |
| Middle | **0.151** | **0.166** | 44/48 | 0/48 | 4/48 |
| Far | 0.182 | 0.185 | **46/48** | 0/48 | 0/48 |

The exactly fixed limit constrains only the three midpoint positions. I obtained
it by solving for reaction forces and by conditioning the finite-spring covariance
on zero contact movement. Even with infinitely stiff points, 30 J3 starts exceed
the angular limit. Internal flexibility alone suffices. No pair in any of the four
sets passed both the 0.0001 kcal/mol energy window and 0.05 Å proper-rotation
heavy-atom fit with identical labels. Symmetry-related permutations could still repeat.

The [isomer calculation](isomers.json) preserved one failed curvature check for Middle
104729 start 5. Two Far scalar controls, 104729 starts 2 and 18, failed the absolute
spacing tolerance on contact movement. None is counted as a success. Median angular
widths use resolved states. The four-criterion count of 23 for Near falls to **zero**
when both charge models and the rest test are required. A personalized guide gives
only three primary four-condition passes for Near, two for Middle and none for Far.
Maximizing tilt alone can allow very large movements of the contacts.

### The biggest electronic dipole belongs to Far

On each lowest-energy geometry across the two batches, use the same isolated
density-fitted RHF/6-31G* comparison as [Q55](JUNCTIONS.md).

| Isomer | MMFF94 axial D | Gasteiger axial D | Electronic axial D | Balancing junction volume | Imbalance at 43.845% |
|---|---:|---:|---:|---:|---:|
| Near | 13.83 | 6.92 | 11.79 | 40.10% | 7.67% |
| Middle | 12.31 | 6.03 | 10.70 | 42.47% | 2.81% |
| Far | 16.58 | 7.26 | **14.39** | 35.43% | 17.46% |

All three 728-function calculations converged in 15 iterations. The electronic ordering
of Far and Near reversed the forecast. I used the independent Q32 electronic RFM-5
moment for the last two columns. These values only assess cancellation of the
initial axial moments. [Electronic comparison](projection.json)

### The cost of a guide that resists motion

For scalar gain a, let x be the three centered axial positions and P the transverse
positions. Write K for the common spring k₀ and c for the molar density. If the
shared plane acquires stiffness tK, then the derivative of the junction shear modulus
at t = 0 is

    c K [(1−a)² ‖P‖² / 2 + a² ‖x‖²] .

Use consistent length units. This is the squared residual of the zero-cost rigid
rotation, averaged over two directions. The envelope theorem permits the relaxed
coordinates to be held fixed when differentiating at equilibrium. The same trial
motion bounds the added modulus from above for finite t.

At a = 0.70, the median slopes are **0.916, 5.683 and 13.211 MPa** per unit t for
Near, Middle and Far among the eligible structures. Directly differencing nearly
equal large energies lost precision in a very soft Far example. For a stable check
write the residual as QR with Q orthonormal, H the zero-cost contact compliance.
The exact additional quadratic form is
`tK Rᵀ [I + tK QᵀH Q]⁻¹ R`. Difference that form near zero and check it against
the full relaxed solves at 0.1 and 1. The primary four-condition counts at all
three settings remain 23, 4 and 0. I expected a larger loss in pass count.
[Forecast](ISOMER_FORECAST.md) · [Screen](isomers.py) · [Residual costs](penalty.json)

## Can ordinary isotropic attachments do it? · Q105–107

Yes in a few calculated geometries. With γ shear and a rotation of −γ, every
point gets its exact requested axial movement plus an unwanted transverse
movement −γxᵢ. Thus the relaxed junction modulus is at most `c k ‖x‖²`, for
*every* in-plane direction. This trial bound requires no assumption that the
molecule actually stays rigid. A small ‖x‖ helps both charge transfer and
stiffness. The bound alone says nothing about the thermal width.

Near 104729 starts 3 and 4 were the two smallest axial norms, 0.330 and
0.300 Å. At 500 k₀ both had primary four-condition passes and mean tilt
near −1 per shear. Only start 3 passed all five under both charge models.
Its original MMFF94 energy was 2.61 kcal/mol above the sampled low.

I froze the 0.50 Å cutoff, the composition, and a fresh two-batch comparison.
Keep the aryl arms and shorten the connection of the third acrylate from
`OCCOC` to `OC` (Benzyl) or `O` (Direct). Seeds 196613 and 262147 give the
next 48 attempts per molecule, with independent isotropic springs throughout.
[Graphs](cap_identities.json) · [Predictions](CAP_FORECAST.md) · [Results](caps.json)

| New attempts | Median ‖x‖, Å | Below 0.50 Å | Four primary at 50 k₀ | At 100 k₀ | At 500 k₀ | Five, both charges at any one of six settings |
|---|---:|---:|---:|---:|---:|---:|
| Near | 4.60 | 1/48 | 0 | 2 | 2 | 0 |
| Benzyl | 2.14 | 0/48 | 5 | 3 | 0 | 0 |
| Direct | 2.41 | 0/48 | 0 | 0 | 0 | 0 |

Direct 262147 starts 3 and 22 have unresolved curvature and remain in the
denominator. Of the 142 resolved cases, only one was below 0.50 Å, Near
196613 start 4 at 0.054 Å. It passed the four primary conditions. One of the
other 141 passed them too. The favorable rate comparison rests on **one** new
flat geometry. The shorter arms did not reliably reproduce it. I selected
this repeat and original start 3 for the [finite loaded paths](NEAR.md).
