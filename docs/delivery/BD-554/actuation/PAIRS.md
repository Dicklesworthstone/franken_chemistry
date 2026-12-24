# Opposite dipoles that drive shear in the same direction

[Decisions](README.md) · [Timed contacts](workbench.html#pair) · [Packing](PACKING.md) ·
[Power comparison](POWER.md) · [Molecular geometry](GUIDES.md) · [Replay](REPLAY.md)

**There are two signs to control.** Turn a polar molecule around and its electric
coupling reverses. Change the way it is attached and its mechanical coupling can
reverse too. Change both, and the two derivatives can reinforce even at zero
net permanent polarization. If every attachment is equivalent, opposite domains
just cancel. If the assignment of chemical role to electrical sign is itself
random, the proposed benefit also vanishes.

Everything below is **Estimated**. The mechanical hypothesis in Q88–92 is a
two-angle material law. The molecular comparison in Q93 is a separate test of
the signs. The [loaded Near calculation](NEAR.md) uses a third, explicitly
atomistic representation of one component. No demonstrated material connects
all three.

## Two coupled angles · Q88

Use equal shares of the same total site count, modulus and mass budget as the
[Q53 host](COUPON.md). One population has elongated chain statistics r₁ = 1.5,
the other flattened r₂ = 2/3. The distinction is motivated by work on
[liquid crystal elastomers](https://www.mdpi.com/2073-4352/3/2/363).
Give them equal, opposite resting moments along x. With γ the shear and u
the applied voltage per active thickness, use the Q44 energy at each angle
and average it once. Add `λ [1−cos(θ₁−θ₂)]/4` per volume as a penalty for
counterrotation. The unknown λ is a sensitivity.

To second order each population contributes a shear term, a tilt penalty and
a mixed term −Bᵢ γ θᵢ, with `Bᵢ = G (rᵢ−1)/rᵢ`. Thus B₁ = G/3 and B₂ = −G/2.
The signed electric torques are opposite. In the mean and difference coordinates
the electric field acts only on the difference. The difference shear coupling
is 5G/12. Relative to G/3 this predicts a 25% increase before any locking.
The two angular curvatures are the same at λ = 0. The direct three-variable
solve for both angles and active field agrees with this decomposition at
0, 1, 10, 100 and 1,000 Hz. The passive layers remain common.

| Lock λ, MPa | Terminal charge slope at 10 Hz, mC/m² | Free response, pm/V | Fraction of angular loss left after optimal cancellation |
|---:|---:|---:|---:|
| 0 | 20.25 | 5,832 | 4.06% |
| 0.5 | 17.29 | 4,781 | 5.49% |
| 1 | 15.07 | 4,043 | 7.11% |
| 2 | 11.98 | 3,084 | 10.80% |
| 5 | 7.40 | 1,795 | 24.08% |
| 100 | 0.56 | 125 | 98.21% |

The charge and free-response columns are magnitudes. Even when λ = 0 the
free response is **23.05% lower** than in the original single population
because the laminate is stiffer. Giving different attachments the *same*
electrical sign drops the 10 Hz charge slope to 4.05 mC/m². Giving identical
attachments opposite signs makes it vanish. This distinction also affects
the [loss-cancellation experiment](COUPON.md). [Code](pair.py) · [Data](pair.json)

## A sample must choose between two equivalent assignments · Q89

Reverse both moments. The energy and diagonal responses are the same, while
the mixed coefficient reverses. A 50–50 frozen blend of both assignments at
equal strain and field gives zero first-order response. This material needs
a persistent correlation between orientation and attachment.

Motivated by [combined stress and electric selection](https://doi.org/10.1103/PhysRevLett.86.5799),
consider independent equilibrating regions of N sites each. After the two
angles relax, the orientation-dependent energy density is −σeγu for assignment
σ = ±1. If v is volume per site, average sign is `tanh(Nveγu/kBT)`.
Neither bias alone selects a sign in this calculation.

At imposed γ = 0.05 and u = 10 MV/m the first even N giving 90% net sign
is 490 at λ = 0 and 842 at 2 MPa. Those numbers require the strain boundary.
If shear is free, the zero-shear state at the same voltage and zero lock
already loses stability above 273.1 sites. Eliminating the assignment subtracts
`Nv(eu)²/kBT` from its tangent modulus there. A freely equilibrating population
also forgets the sign when one bias is removed. With 512 sites and a sinusoidal
voltage at fixed shear, the equilibrium stress has negligible first harmonic
and a 92.8 kPa second harmonic in the unlocked example. No kinetics or retention
time can be inferred. Test retention *after* removing the selecting biases.

## Can one frozen assignment provide two distinct contacts? · Q90–92

At 50 V use the same zero-voltage mounting, contact, return, load and 4.20 cm³
active volume as [Q67](DOMAINS.md). Follow a locally stable finite-angle solution
and then the timed contact protocol with a 5 ms angular lag, six alternating
100 ms slots, 60 ms pulses and 200 ms of idle. For the timed test use 28.125
and 50 V. The surface is the weak B example at 10% of full strength, except
where indicated. Both angular modes are independently charged for dissipation.

| Conditional example | Static firm, mm | Timed firm / soft, mm | Strict contact test |
|---|---:|---:|---|
| 11.8 D, no lock | 1.830 | 1.749 / 0.888 | Pass |
| 0.5 MPa lock | 1.455 | 1.413 / 0.695 | Miss |
| 9.946 D per site | 1.531 | 1.459 / 0.722 | Miss |
| Site density × 9/16 | 0.968 | 0.916 / 0.416 | Miss |
| Identical, opposite prolate populations | Below 0.05 | 0 / 0 | Miss |
| Full B attraction, original pair | Separate static fixture | 1.750 / 0.888 | Miss |

The identical opposite control draws 305 mW at 95% recovery without engaging
the receiver. The identical same-sign control reproduces the earlier single-angle
solution. The full-strength B surface leaves a 19.16 µm residual-motion measure
against the 10 µm criterion. A good peak can still make a poor contact.
[Static forecast](PAIR_FORECAST.md) · [Static paths](pair_pad.json) ·
[Dynamic forecast](TWIN_FORECAST.md) · [Timed solutions](twin.json)

**Charge the pair for matched work.** Matching the ordinary dielectric's two travel
peaks on 10% B requires 26.181 and 48.030 V. The largest peak difference is 0.063 µm.
Bare and 10% A also pass strict contact and idle on that command. Net receiver work
differs by 4.67% from the ordinary control. The drive supplies 789.60 mW and gets
396.81 mW back at the electrical port. At 95% usable return, the source provides
**412.63 mW**, of which 388.46 mW is angular dissipation. The ordinary dielectric
wins above 28.69% common recovery. The single prolate case costs less than the
paired case throughout the common recovery interval. There is no result here
showing that the pair wins on electrical work.

## A different mechanical sign already occurs in the graph calculations · Q93

Use [Q64's J3](JUNCTIONS.md) in a distinct parallel region with the remaining
volume occupied by a prolate RFM-5 host. Recompute the polarization density and
include the charge compliance of the supported junction once. Assume 1,200 kg/m³
for each part. Apply the passive films outside the pair. Matching the resting
polarization requires junction volume fractions of 43.85–49.81% across the
two conformations and charge estimates. Reversing the junction always increases
the terminal charge slope in this set because the proper mechanical signs differ.

At the primary balanced fraction and k₀, seed 8191 reaches 13.06 mC/m² and
7,931 pm/V. Its softer tilt has rms 0.955 rad, far outside the small-angle screen.
At 100 k₀ the rms falls to 0.264 rad but free response collapses to 293 pm/V.
None of the 16 comparisons passes the thermal and two response requirements at
once. I also overestimated the series penalty at k₀. [Results](balance_roles.json)

The sign survived the test. The geometry did not. That motivated a search over
[all passive support laws with a stiffness ceiling](GUIDES.md), then a comparison
of [equal-formula molecular graphs](SHAPES.md) that can sometimes produce the
motion with independent springs alone.
