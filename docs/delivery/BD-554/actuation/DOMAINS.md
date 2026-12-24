# How many dipoles would have to turn together?

[Decisions](README.md) · [Interactive size sweep](workbench.html#order) · [Molecular supports](JUNCTIONS.md) ·
[Coupon](COUPON.md) · [Replay](REPLAY.md)

**At 90% alignment, a clamped polar film with the proposed response needs at least 11
correlated sites in its largest group** if the groups are independent, the transverse
directions are equivalent and each site carries a fixed axial moment. At 99% alignment
the same calculation needs 126. The result comes from fluctuations. If every site always
points along x, none can fluctuate along z to give the assumed equilibrium derivative.

In a specific model of jointly turning groups, the first sampled size to produce 1.5 mm of
static travel was **32 sites** at the original 50 V peak, and **64** with either the smaller
electronic moment or the lower firm command in the [power comparison](POWER.md). This is
a way to expose an assumption. It supplies no evidence that those groups exist. The
[three-arm junction](JUNCTIONS.md) and [two-ended rotor](MOLECULES.md) are separate probes.

All calculations are **Estimated**. The model prescribes cooperativity, a polar preference,
local field, mass density and chain mechanics. The chemical question of whether a compatible
solid orders, resists flow and returns quickly enough remains open. The 32 wt% HDDA
inventory is a deliberately challenging hypothetical case.

## A bound that does not require picking the angular potential · Q65

Let nᵢ be a unit vector and let every permanent moment be μ nᵢ. Denote its x and z
components in units of μ by xᵢ and zᵢ. Use M sites in volume V, p = mean x and zero
transverse mean. At fixed internal field the only field-dependent orientational energy
is `−μE Σzᵢ`. Differentiate the normalized Boltzmann weights at E = 0. The permanent
contribution to the transverse polarization slope is

`χ = μ² Var(Σzᵢ)/(V kBT)`.

This is a derivative with respect to electric field, in F/m. The background response
is excluded. The boundary convention matters in
[fluctuation calculations](https://doi.org/10.1088/2515-7655/ab9d8c). This argument assumes
a thermal equilibrium model with a specified field coupling. It would need revision
for field-induced changes of μ, free charge, coupled local fields or a frozen population.

Let groups be independent with sizes at most m. Within each group, Cauchy–Schwarz bounds
the variance of the sum by its size times the sum of individual variances. Add over groups
and use `mean(x²) ≥ p²`. Then

`Var(Σzᵢ) ≤ m Σ Var(zᵢ) ≤ m M (1−p²)/d`,

where d = 2 for equivalent transverse directions and d = 1 otherwise. The bound allows for
unequal group sizes and different mean orientations. For the equal-average target
`χ_target = (p P_sat)²/C` with `P_sat = νNₐμ` and ν moles of sites per m³,

**`m ≥ d ν RT p² / [C(1−p²)]`**.

Round up for a finite group. Use the [coupon coefficients](COUPON.md) with C = 2.701 MPa
at fixed strain for 32% junction mass. Releasing shear at zero stress replaces C with
`C − B²/A = K = 2 MPa`. This second comparison assumes independent groups in the free
ensemble as well. A common mechanical coordinate can itself introduce correlations.

| Mean order p | Clamped, 32% | Free, 32% | Clamped, 3% |
|---|---:|---:|---:|
| 0.50 | 1 | 1 | 2 |
| 0.80 | 5 | 7 | 9 |
| 0.90 | 11 | 15 | 21 |
| 0.95 | 24 | 32 | 45 |
| 0.99 | 126 | 171 | 235 |
| 1 exactly | No finite size | No finite size | No finite size |

At p = 0.90 and 32%, the clamped orientational target is 36.96 ε₀, while an independent
site allows 3.39 ε₀. Eleven sites occupy on average 13.11 nm³ at that site density.
This ratio gives no spatial shape or scattering length. Changing μ cancels from the
bound only if both the target and the site response are rescaled. For a measured
absolute target keep the measured number fixed and use the first two equations.

**Sharpness.** Keep x = p at every site. Put all sites in one group at the same randomly
selected azimuth on that cone, independently for each group. Use four equally spaced azimuths
for d = 2 or the two opposite transverse directions for d = 1. For equal group sizes this
attains the variance bound. For unequal sizes replace m in the construction by
`Σmᵢ²/Σmᵢ`. [The calculation](domains.py) checks the derivative using explicit reweighting.
This example gives no law connecting the angle to useful strain.
[Forecast and physical assumptions](DOMAIN_FORECAST.md) · [Q65](domains.json)

## Put a thermal population into the shear model · Q66

Assume a common orientation for N sites and independent regions at imposed strain and field.
The volume represented by each group is N/(νNₐ), so its Boltzmann energy scale per volume
is t = νRT/N. In this section N is a hypothesis chosen before the calculation.
Let x and z now denote the direction cosines of a region, not a displacement.
Set a = (r−1)/r and use r = 1.5. The potential density is

`W = G[(1−a x²)γ²−2a xzγ+a(r−1)(1−x²)]/2 + U(x) − P_sat E z − ε₀(3+5z²)E²/2`.

Use three anchoring assumptions with the same local curvature at +x.

- **Polar** uses U = K(1−x) on the sphere. This explicitly favors +x.
- **Headless** uses K(1−x²)/2 on the sphere, so +x and −x have equal weight.
- **Restricted** uses the headless energy on just the positive hemisphere. This assumes
  the selected population stays in that sector.

Average with weights proportional to exp(−W/t) over solid angle. For T = ∂W/∂γ and
D = −∂W/∂E at a given direction, the active tangent coefficients are

- `M = ⟨G(1−a x²)⟩ − Var(T)/t`,
- `e = −Cov(T,D)/t`,
- `ε = ⟨ε₀(3+5z²)⟩ + Var(D)/t`.

At zero bias e is proportional to ⟨xz²⟩. This odd moment cancels in the headless case.
For the two 50 nm passive layers, let Z = 2d/(h εᵢ), b = 1/(1+Zε). At the rails the
three coefficients become `M+Zbe², be, bε`. Static population derivatives agree with
direct differences in strain and field. I doubled the angular rule from 64 × 64 to
128 × 128. [Q66](domains.json)

| Sites | Polar p | Polar static e, mC/m² | Polar clamped εᵣ | Headless e | Headless clamped εᵣ |
|---:|---:|---:|---:|---:|---:|
| 1 | 0.194 | 0.500 | 15.90 | 0 | 15.66 |
| 4 | 0.625 | 5.324 | 36.66 | 0 | 39.81 |
| 8 | 0.823 | 10.106 | 43.43 | 0 | 53.68 |
| 16 | 0.916 | 13.317 | 45.61 | 0 | 53.77 |
| 32 | 0.959 | 14.965 | 46.41 | 0 | 49.53 |
| 64 | 0.980 | 15.789 | 46.77 | 0 | 48.15 |
| 256 | 0.995 | 16.405 | 47.02 | 0 | 47.34 |

The deterministic static slope is 16.610 mC/m². Order above 0.90 by itself does not
get within 10%. The first sampled size within 5% is 64. Restricting the orientation
at N = 4 gives 6.238 mC/m², an advantage of 17.2%, short of the 20% forecast. A large
capacitance can coexist with no linear signed response at all.

## Put the population under load · Q67

Keep each chosen N fixed throughout a quasi-static voltage sweep. Begin at the mounted
zero-voltage equilibrium under 50 kPa shear preload. At each voltage solve
`E + Z⟨D⟩ = V/h` and the shear equation including preload, the incremental return stress and
the [bare contact and two springs](POWER.md). The pad must cross the 250 µm gap before
the receiver moves. Use 45 mm active height and 4.20 cm³. The electronic alternative
changes only the magnitude of the permanent moment. It leaves the polar potential, density,
coupling to strain and electrical background unchanged.

| N | Polar 50 V, 11.8 D | Restricted 50 V, 11.8 D | Polar 40.85 V, 11.8 D | Polar 50 V, 9.946 D |
|---:|---:|---:|---:|---:|
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0.092 | 0 | 0 |
| 4 | 0.317 | 0.399 | 0.220 | 0.237 |
| 8 | 0.916 | 0.950 | 0.711 | 0.748 |
| 16 | 1.434 | **1.575** | 1.138 | 1.193 |
| 32 | **1.762** | 1.897 | 1.409 | 1.477 |
| 64 | 1.947 | 2.033 | **1.564** | **1.638** |
| 128 | 2.046 | 2.100 | 1.646 | 1.724 |
| 256 | 2.097 | 2.133 | 1.689 | 1.768 |

Entries are receiver travel in millimetres. Bold marks the first sampled group size above
1.5 mm. At N = 4 the restricted advantage is only 0.081 mm. At N = 256 the original
deterministic angle gives 2.167 mm, 0.069 mm more than the nominal polar model. I expected
a difference under 0.05 mm. The primary linear-in-x anchor differs at finite angles from
the deterministic quadratic-in-x anchor. The restricted case uses that quadratic anchor
and comes within 0.034 mm. Increasing group size cannot remove a difference of potentials.

[The solver](domain_pad.py) inverts contact through first touch and checks positive local
incremental stiffness on the computed path. Doubling the voltage intervals and angular
quadrature changed all sampled travel values by less than 0.001 µm. This is a local
continuation. Equilibrium in this homogeneous model cannot rule out an alternative
phase, textured state, instability at another wavelength or a slow return.
[Q67 paths](domain_pad.json)

## Do the sites keep up? · Q68–69

Return to the **unloaded coupon** and keep the polar or symmetric potential on the full
sphere. Use [overdamped rotational diffusion](https://doi.org/10.1103/PhysRevE.49.3976) as
a distinct kinetic hypothesis. With drag proportional to region volume the diffusion
rate is t/η, with η = 2 MPa × 5 ms. A second case increases that drag by N^(1/3). Both have
the same equilibrium. The parameters have no kinetic fit.

The two small drives couple to Bxz and P_sat z. Project the reversible diffusion equation
onto functions z p(x), where p is a polynomial orthogonalized in the equilibrium measure.
In this basis the dissipation operator is the matrix of surface gradient inner products
times the diffusion rate. For f = z p(x) and g = z q(x), the azimuthal mean of the surface
gradient product is

`[( (1−x²)p′ − xp )( (1−x²)q′ − xq ) + pq]/2`.

Each mode of rate λ multiplies its equilibrium susceptibility by `λ/(λ+iω)`. Use the
same complex series-layer elimination as in Q66. The cross coefficient is reciprocal.
The calculation checks the free rotor rates ℓ(ℓ+1) times the diffusion rate, the independent
static results, nonnegative dissipated work, and the [two-drive loss minimum](COUPON.md)
by integrating real harmonic signals. Doubling polynomial count from 36 to 72 and angular
order from 176 to 352 changed the three responses by less than 10⁻⁸ on their reference
scales of 1 MPa, 0.01 C/m² and 50 ε₀.
[Forecast](DISPERSION_FORECAST.md) · [Solver](dispersion.py) · [Data](dispersion.json)

| Sites | Primary magnitude at 10 Hz | Extra drag at 10 Hz | Loss left at 1 Hz | 10 Hz | 1 kHz |
|---:|---:|---:|---:|---:|---:|
| 1 | 0.499 | 0.499 | 88.1% | 88.2% | 94.9% |
| 2 | 1.806 | 1.795 | 65.3% | 65.6% | 81.4% |
| 4 | 5.204 | 5.039 | 30.8% | 31.5% | 49.6% |
| 8 | 9.822 | 9.104 | 6.83% | 7.06% | 17.66% |
| 16 | 12.961 | 11.451 | 0.90% | 0.93% | 4.49% |
| 32 | 14.582 | **12.074** | 0.16% | 0.16% | 1.05% |
| 64 | 15.393 | 11.662 | 0.033% | 0.034% | 0.251% |
| 256 | 16.000 | 9.369 | 0.0018% | 0.0019% | 0.0150% |

The two magnitude columns are |e| in mC/m². Loss fractions use the primary drag. The primary
10 Hz slope first comes within 5% of the deterministic magnitude at N = 64. Extra drag peaks
at 32, and at 256 retains 58.6% of the primary magnitude. I predicted less than half.
The symmetric control has positive mechanical and dielectric losses but zero cross response
throughout. It cannot cancel any of the mechanical loss with an electrical drive.

**Why thermal spread matters to the experiment.** A four-site region leaves 31.5% at 10 Hz
with no reversed patches and no conduction. In the one-angle model 10% reversed patches
leave 36% at every frequency. The four-site example rises to 49.6% at 1 kHz. Here xz and z
probe different functions of angle. The mechanical and electrical losses need not cancel
even with one kind of polar region. The earlier [nonunique three-mode example](COUPON.md)
still prevents a general structural diagnosis from a frequency sweep alone.

## What would advance this line?

Measure polar order, local angular distributions, active mass density and the clamped
permittivity on the same specimen. Separate background, passive capacitance, mobile charge
and electrode motion before applying a fluctuation argument. Keep optical or structural
observations independent of the electrical fit. Compare regions of opposite preparation,
then change the mechanical boundary. A region scale inferred from a fit should predict at
least one held-out frequency and the change with load. Neither a 10 Hz derivative at zero
bias nor a static loaded equilibrium demonstrates two timed contacts or release.
