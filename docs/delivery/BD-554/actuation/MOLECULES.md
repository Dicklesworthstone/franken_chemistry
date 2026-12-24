# From a molecular motion to a loaded strip

[Decisions](README.md) · [Polar network](POLAR.md) · [Portfolio](PORTFOLIO.md) · [Score register](REPLAY.md)

**The electrical handle is a change in polarization along the field. The mechanical handle is a
change in the distance that carries tension.** Large values of either in isolation can be useless.
The most interesting probe in this series has two actual terminal atoms off the central bond.
Its response is large only for a particular orientation of the supporting ring. The consequences
of that restriction are as important as its dipole.

All calculations are **Estimated** for the stated models. They do not establish a compound's
bulk phase, synthesis, switching rate or useful lifetime. These are conditional model comparisons
chosen in sequence. [Q1–13 results](results.json) · [Q14–16 results](challenge.json)

## Test the handle before designing the host

### Neutral translation versus rotation · Q1, H-006, T-008, T-011

Translating a rigid neutral set of fixed charges by a adds aΣq = 0 to its dipole. Relative
translation can change electron density, registry or charge transfer. A polar response in a
sliding system needs such an additional cause. [Layered boron nitride](https://pubmed.ncbi.nlm.nih.gov/34112727/)
is a pertinent precedent for a registry-dependent interfacial polarization. Its material
and geometry are very different from an organic strip.

I fixed four neutral graphs with the Rust structure parser and checked them independently in
RDKit. One monomer geometry per species came from twelve ETKDGv3 starts with MMFF94 minimization.
The [dimer calculation](quantum.py) freezes two copies, changing separation, lateral displacement
and relative rotation. It uses gas-phase density-fitted restricted Hartree–Fock (RHF) at 6-31G*
and a diffuse 6-31+G* sensitivity. The [records](dimers.jsonl) include geometry and method,
and [analysis](dimers.py) checks identity and exchange. A 4 mC/m² change at one independently
oriented pair per nm³ needs about 1.20 D in projection. A 125 nm³ domain needs about 150 D.

| Projected change for acetonitrile, benzonitrile and N-methylacetamide | 6-31G* | 6-31+G* |
|---|---:|---:|
| Largest absolute change for a 5 Å parallel slide, two separations | 0.275 D | 0.309 D |
| Range of absolute changes for a 90° turn at that displaced position | 3.959–4.710 D | 4.156–4.806 D |
| Slide cases under 1.20 D | 6/6 | 6/6 |
| Turn cases over 1.20 D | 6/6 | 6/6 |

Ethane and neutral point charges supply controls. The fixed-charge translation residual is
3.33 × 10⁻¹⁶ e Å, the exchange difference below 6 × 10⁻¹³ D and the field derivative difference
1.74 × 10⁻⁶ D. The independent direct-integral discrepancy is 0.000843 D. These are internal
numerical checks. A tempting combined slide-and-turn crossing for benzonitrile at 4 Å moves
from −9.66 to +196 MV/m with the diffuse basis. The relative energy changes from +0.085 to
−1.764 kJ/mol. Reject the crossing as a design anchor. This study prescribes endpoints. It
does not search pathways or include a condensed environment, entropy or reliable dispersion.

**Decision.** Pursue torque and orientation first. A paired length/charge signal alone cannot
identify sliding because the campaign's [hinged counterexample](CAMPAIGN.md#mechanism)
can reproduce it. Look for relative registry after removing rigid rotation and elastic strain,
or selectively constrain sliding with a matched sham. A broad clamp changes too many things.

### Is stronger collective order always useful? · Q2–3

[Eight binary sites](switching.py) share 125 nm³, switching polarization 0.004 C/m², strain
step 0.10, midpoint 5 MV/m and 15 MPa series elasticity. The heat-bath update respects detailed
balance, with an assumed attempt time of 0.5 ms. In each 10 Hz cycle a loaded half at +20 MV/m and
200 kPa follows an unloaded half at −10 MV/m. The signed score σ(aΔu−σ/Y) debits the cost of
engaging that load without recovery. An ideal rigidly switching 125 nm³ group optimized in
equilibrium elsewhere in the comparison gives 11.22 kJ/m³. That idealization hides the timescale.

| Neighbor coupling J/kBT | Equilibrium change, ring | Periodic change, ring | Delivery, ring | Delivery, open chain |
|---:|---:|---:|---:|---:|
| 1 | 0.494 | 0.478 | 6.902 kJ/m³ | 5.062 kJ/m³ |
| 2 | 0.629 | 0.025 | −2.161 kJ/m³ | 1.152 kJ/m³ |
| 4 | 0.632 | 0.0000086 | −2.666 kJ/m³ | −2.593 kJ/m³ |

At fixed strong coupling one missing bond can help a domain switch. The same change hurts at
moderate coupling. The independent-site limit has the analytic periodic factor tanh(50 ms/2τ).
There is no evidence that a specific flaw in a real film is beneficial without knowing its rates.

For the prior [paired rod](strip.py) proposal with a deliberately favorable 100 D moment, 5 cm³,
13.34 mm length and the knuckle path, orientation alone is costly. The forward population must
exceed 97.26% at zero lag to meet the example 1.5 mm load. At 5 ms the retained spring gives
1.503 mm while the model that releases the load gives 1.458 mm. The corresponding lag limits
are 5.096 and 4.017 ms. Letting the arms explore a cone reduces the zero-lag release result to
0.433 mm. These are branch equilibria. There is no contact trajectory in Q3.

## A molecular experiment with an explicit negative control

[Field-addressed molecular rotors](https://pmc.ncbi.nlm.nih.gov/articles/PMC33238/) and
[rotor crystals](https://pubmed.ncbi.nlm.nih.gov/35927433/) motivated testing a transverse
dipole. The question here is whether distance and moment vary together **at the same rate**.

For angular position φ, molecular energy U, projected moment μ, cell volume v, tensile stress σ
and positive shortening e, weights are proportional to exp[−(U−μE+σve)/kBT]. Small-signal
zero-stress response is cov(e,μ)/kBT. The polar sign of each attachment must survive averaging.
For dynamics I discretized overdamped angular diffusion with an exponential-fitting flux, using
the same energies in both directions. The 10⁴ rad²/s mobility, orientation frame and 1 nm³
per molecule are hypotheses. They are not derived from a gas-phase torsional scan.

### First use a marker · Q5–8, Q14

1. In [a rigid scan](rotors.py), select one off-axis atom on the second ring and project its
   position onto a hypothetical 45° pickup. The mirror moment contrast is 10.53 D for the 2,3
   dicyano pattern, but almost zero for the para, 2,6 and unsubstituted controls. A reversed tilt
   reverses the signed response, and the axle itself gives zero. The strongest full-circle
   equilibrium change is 0.891% over −10 to +20 MV/m, or 0.446% with alternative charges. A
   half-turn gate improves the 3-cyano response 1.51 times. I had predicted at least twice.
2. In [two-start restrained relaxations](relax.py) across nine probes, replacing the first ring
   with pyrimidine drops the **sampled energy cost of planarity** from 48.73 to 4.43 kJ/mol for
   the 2,3-dicyano case. The graph is `n1cccnc1-c1c(C#N)c(C#N)ccc1`. A neighboring amino
   substituent on the separate 3-cyano case improves contrast by 6.92%, missing 10%. Endpoints
   cannot determine the transition rate. [Biaryl force-field comparisons](https://pmc.ncbi.nlm.nih.gov/articles/PMC3707137/)
   also motivate the electronic controls.
3. The [electronic check](electronic.py) on fixed positions gives 7.522 D contrast for the
   pyrimidine, versus 7.119 D in MMFF94 and 3.552 D with Gasteiger charges. Frozen-core MP2
   gives 5.93 kJ/mol at 0° and 12.17 at 90° relative to the selected reference. MMFF94 gives
   4.43 and 4.92. The cheap model is especially optimistic around a perpendicular orientation.
4. [Q7](angular.py) uses a 20 kPa load during one field step, unloading on the other. The
   pyrimidine gives −39.78 J/m³ over the full circle. A reflecting boundary restricting it to
   cos φ > 0 gives +66.99 J/m³ while taking 37,107 J/m³ electrically. The gate is hypothetical.
   For the original 2,3 probe the equilibrium transformation is +0.008151 but the periodic
   transformation is **−0.001324**, a signed ratio of −16.2%. The coded “under 10%” comparison
   passes for signed motion and fails for absolute magnitude. Retain both readings of this
   ambiguous forecast. The negative work score fails the load task on either reading.
5. [Q8](drive.py) keeps a constant 50 kPa bias and a matched passive damper, with sinusoidal
   field 5 ± 15 MV/m at 10 Hz. The restricted pyrimidine gives 128.59 J/m³ in linear response
   and 128.47 J/m³ in a finite cycle. The latter draws 17,171 J/m³ gross and returns 16,811.
   At ideal recovery linear efficiency is 35.7%. At 95% recovery it falls to 10.7%. I expected
   restricted 3-cyano to beat it on the second metric. That control gave 2.17%.

The damper is chosen once from the complex compliance C as B = 1/(ω|C|). The calculation uses
the same conjugate stress and field terms in the two-port response. The delivered work is
π ω B |ê|². The electrical ledger integrates E dD, counting its incoming and outgoing parts
separately. At recovery r the source pays net + (1−r) × returned. A result with compressive
stress in a tension-only path fails even if the ideal bilateral damper absorbs substantial work.

### Do neighboring rotors help? · Q9–11

I put the gated pyrimidine probes in oriented open rows. [Pair energies](packing.py) are
MMFF94 dimer energies minus the two frozen monomers with no extra intramolecular strain.
A comparison disables electrostatics and another uses point dipoles. The background relative
permittivity 3 and spacings are design inputs. The fixed ring plane contains the axle and u.
The direction v is normal to that plane. These rows are imposed geometries with nearest-neighbor
interactions. They do not follow from a packing calculation in a real crystal.

| Ten Å centers | Relative equilibrium swing in an eight-site row | Trimer work, J/m³ per cycle | Minimum tensile stress, kPa |
|---|---:|---:|---:|
| Independent sites | 1 | 135.35 | 24.75 |
| Along v, atomic pairs | 2.159 | 378.35 | 7.95 |
| Along v, point dipoles | 2.717 | 521.84 | 0.69 |
| Along u, atomic pairs | 0.605 | 63.12 | 32.72 |

The [open row recursion](rows.py) gives 2.158610 and 2.158583 for the v gain at 12 and
24 angular states per molecule. In [1,728 joint states](cluster.py) the passive trimer along v
also improves recovered efficiency from 11.05% to 17.09%, contrary to my forecast. A [finite
periodic solve](periodic.py) gives 377.22 J/m³, 8.04 kPa minimum tension and 17.02% at 95%
recovery. The 8 Å sensitivity includes interatomic contacts down to 1.08 Å in some imposed
configurations, and the corresponding matched damper loses positive tension. Do not treat a
large modeled gain from tightening the packing as a stable phase or a usable preload.

### Can that row move the campaign's finger? · Q11–13

[Static sizing](tasks.py) subtracts the return stress from the available tension. It maximizes
(q−R e)e over positive incremental stress q using a decreasing stroke e(q). This product rates
a final force and travel. A spring beginning unstrained takes half of its own final force-times-
extension in energy. The fixture uses R = 250 kPa per unit shortening, preload 50 kPa, 85% force
transmission, a 100 kN/m series element and a direct or 90/15.4 displacement multiplier.
At 1.5 mm the target tip force is 1.327 N. With 10 Å spacing the minimum volumes are 10.01 and
12.92 cm³ for the trimer and 6.07 and 7.83 cm³ for eight sites. None fits the 5 cm³ example.

I then ran a [single-frequency mechanical equivalent](bridge.py) in the local FrankenSim
binary. The mass comes from the existing steel pack and reflects to 8.975 g. The harmonic
source, series compliance, damping and contact spring were combined at 10 Hz. This checks that
one mechanical reduction against a different integrator. It does not simulate electrons.

| [Native run](fixture.json) | Last 100 ms range | Maximum | Minimum |
|---|---:|---:|---:|
| 10 Å, 15 MPa, 4 kHz | 0.95649 mm | 0.94518 mm | −0.01131 mm |
| 10 Å, 15 MPa, 8 kHz | 0.95647 mm | 0.94518 mm | −0.01130 mm |
| 8 Å, 15 MPa, 4 kHz | 1.53638 mm | 1.51817 mm | −0.01821 mm |
| 8 Å, 12.23 MPa, 4 kHz | 1.38944 mm | 1.37197 mm | −0.01747 mm |

Every trough is negative under this bilateral idealization. For [a separate release challenge](release.py)
I removed the engaged spring at 1.5 mm, charged the departing spring's energy to the ledger and
rearmed at zero. The stiff 8 Å sensitivity gave 10 releases in 10 periods, contrary to my forecast,
but overshot to 4.638 mm with only 0.134 N minimum bias margin. At 25 µm clearance 9 releases
remain. At 50 µm none do. The abrupt release excites frequencies outside the mechanical fit.
This fragility motivated the two-body test in [Contact and hold](CONTACT.md).

### Replace the marker with two terminal atoms · Q17–18

[Dipolar molecular linkers](https://pubmed.ncbi.nlm.nih.gov/31293682/) are a precedent for the
chemical motif. For this screen I used two H-capped ethynyl ends as atomic landmarks. N2-45
is `n1cc(C#C)cnc1-c1c(C#N)c(C#N)cc(C#C)c1`. The fixed end is nominally axial.
The mobile end is displaced. Its scalar chord is |b−a−hv| with a and b the two outer carbons
and h an ideal extension along the normal v. Shortening is minus this distance divided by a
reference span. At h = 0, reflection preserves the distance and reverses the field projection,
so the first-order response cancels at zero field. At ±3 Å the effective derivatives are opposite.

The [48 and 96 state comparison](anchor.json) includes the full angle without reflecting walls.
With a fixed 10 Å span and h = +3 Å the phenyl version gives 499 pm/V statically, yet only
0.026 J/m³ per cycle at 10 Hz. N2-45 gives 286 pm/V and 427 J/m³. Moving to a nominally
axial second end (N2-44) gives 28.9 pm/V and 4.45 J/m³. The pyridyl core's preferred
half-turn population is 0.529, missing the forecast of more than 0.60.

[Q18](chord.json) tests twelve positive-angle positions 7.5°, 22.5°, …, 172.5° at identical
relaxed geometries, with reflected positions to complete the turn. I used RHF dipoles and
changed the angular energy separately. MP2 here means frozen-core second-order perturbation
energies at the same geometry and basis. It is **not** an MP2 force field or dipole.

| Angular weights / dipole | Zero-field derivative | Matched work at 10 Hz | 95% recovery efficiency |
|---|---:|---:|---:|
| MMFF94 / MMFF94 | 286.5 pm/V | 427.11 J/m³ | 20.4% |
| RHF / RHF | 236.7 pm/V | 292.76 J/m³ | 17.2% |
| MP2 / RHF | 224.0 pm/V | 262.57 J/m³ | 16.0% |

Changing only the moment gives 468.88 J/m³. Changing only the energies gives 239.95 J/m³.
The low perpendicular cost rises from 4.25 to 12.16 kJ/mol near 90°. The normal component's
RMS discrepancy from RHF is 0.250 D for MMFF94 and 2.825 D for Gasteiger. The full corrected
finite cycle gives 262.21 J/m³ and 14.83 kPa minimum tension. Increasing the interpolated angular
grid to 192 gives 262.65 J/m³ in linear response. It refines the dynamics without adding new
electronic points. Replacing the arbitrary 10 Å reference by the mean chord gives 212.78 J/m³.
Doubling both the reference and cell volume gives just 66.06 J/m³.

### Can the host keep the sign? · Q23

The independent Rust identity of N2-45 is C₁₆H₆N₄, molar mass 254.2263–254.2634 g/mol.
At a density of 1,000 kg/m³ one per nm³ uses 42.22% of all mass at the high endpoint.
The remaining mass, split between hypothetical balanced tetrafunctional 400 g/mol partners,
only gives an ideal phantom modulus scale of 10.742 MPa. This model uses independent
molecules and the network calculation in [reversible.py](../reversible.py). It ignores the
cost of fixing the chromophore and any extra constraint from the attachments themselves.
The smaller bare pyrimidine consumes 34.24% and gives 12.23 MPa in the same budget.

- At the [mean chord and host modulus](film.json), 100%, 90%, 75% and 50% forward
  placement give 248.86, 159.26, 62.20 and 0.00000155 J/m³ respectively with a common
  electrical polarity. Separately addressing opposite layers, reversing the bias as well
  as the alternating field, recovers the aligned result in the idealized mixture. This
  requires a macroscopic way to separate and address the orientations.
- At −10 to +20 MV/m, static direct-pad minimum volume rises from 15.30 to 23.90 cm³ with
  10% backward. The alternative charge model takes 61.28 cm³. The [symmetric field
  comparison](comparison.json) in Q27 is less favorable again.
- A separate [Rust cure sensitivity](host.json) at 95% conversion and an assumed uncured
  glass temperature of 220 K gives 265.24 or 310.48 K depending on the fully cured input.
  A seemingly minor formulation difference could put 298 K on either side. There is no
  empirical mapping here from glass temperature to angular diffusion.
- The [binary precursor control](phase.json) uses equal chain lengths 100 and composition
  0.1/0.9. At χ = 0.01 the mixing energy is convex. At 0.03 the feed still has positive
  local curvature but a remote tangent comparison already wins. Check the entire phase
  domain. Neither χ is a measurement or a prediction for these fragments.
- Two [allowed spectra](matrix.py) reproduce the high-frequency synthetic constraints and
  give **2,259 Pa versus 1,010,000 Pa** at 60 s. Short-time shear data alone cannot price
  a minute-long hold. Measure the long-time mode or the hold itself.
- At +5 ± 15 MV/m, 10⁻¹⁰ S/m conductivity costs 13,750 W/m³ versus 4,892 W/m³ of internal
  angular loss in the aligned case. It lowers 95%-recovery efficiency from 12.85% to 7.52%.
  The [slab calculation](film.py) uses isothermal faces and a separate synthetic conductivity
  interval of 0.267–0.277 W/(m K). Temperature rise scales as the **square** of distance
  between heat sinks. A thin isolated sheet and a thick packed block differ sharply.

### Remove the extra arm · Q34

A more consequential change is to move the attachment on the fixed ring. With two radial
offsets, squared distance includes a term proportional to cos φ. A dipole component **in
the plane** of the supporting ring also has an even part under reflection φ → −φ. The
covariance can survive with h = 0 and no gate. The orientation of the supporting ring is
still prescribed. This is a different constraint from making the molecule inside the strip.

Use [N2-35](planar_identities.json), `n1c(C#C)ccnc1-c1c(C#N)c(C#N)cc(C#C)c1`.
Here 35 describes the two ethynyl placements relative to the axle. [Q34](planar.json) uses the
actual terminal carbons and each probe's own mean span, with the original force-field charges.

| Probe, in-plane field | Zero-bias response | Bilateral output, J/m³ | Minimum tension, kPa |
|---|---:|---:|---:|
| N2-35 | −399.19 pm/V | 829.09 | **−11.72** |
| N2-34 | −20.96 pm/V | 2.39 | 46.62 |
| N2-45 | −0.49 pm/V | 0.00089 | 49.93 |
| N1-35 | −147.24 pm/V | 114.87 | 26.71 |
| Ph-35 | −91.45 pm/V | 44.08 | 35.55 |

**My forecast failed twice.** The first row beats the ideal extension's 346 J/m³, but loses
tension at the 50 kPa preload. In the finite run minimum stress is −11.91 kPa and output
828.20 J/m³. The sensitivity at 250 kPa gives 832.77 J/m³ and stays above 188 kPa. Reducing
the modulus to 1 MPa at the original preload leaves only 57.32 J/m³. An alternative charge
model gives 206.30 J/m³. The signed derivative remains negative and reverses with field axis.
The normal field gives zero derivative at zero bias, with a small finite-bias response. This
predicts a straightforward geometry control. Any claim of tensile work needs the recorded
minimum tension, the load and an independently registered sample.

### Change the electronic description · Q35

I expected a reduction on changing to a correlated electronic energy. The [new twelve-position
scan](planar_scan.jsonl) gave the opposite result. [Q35](registry.json) uses the same geometry
at each point, the full reflected domain, the probe's own mean span and a **250 kPa** preload.
As in Q18, the MP2 variant uses frozen-core density-fitted second-order energy corrections to
RHF and the RHF dipoles. None of these are electronic geometry optimizations or a measured
free-energy surface. Field, diffusion and passive load convention follow Q34.

| Energy and charge | Zero-bias pm/V | J/m³ per cycle | Efficiency at 95% recovery | Least tension |
|---|---:|---:|---:|---:|
| MMFF94, MMFF94 | −399.19 | 832.78 | 36.45% | 188.15 kPa |
| MMFF94, RHF | −407.59 | 868.41 | 36.67% | 186.84 kPa |
| RHF, RHF | −485.89 | 1,232.12 | 26.96% | 175.04 kPa |
| MP2, MMFF94 | −528.19 | 1,415.17 | 16.64% | 169.79 kPa |
| MP2, RHF | −538.57 | 1,471.71 | 16.66% | 168.21 kPa |
| Same with 10% reversed | −430.86 | 946.07 | 11.22% | 184.42 kPa |
| Same with 50% reversed | 0 | 0.11 | 0.0015% | 249.29 kPa |

A higher sampled near-normal energy (12.32 versus 4.66 kJ/mol relative to each minimum)
helps change the response. Energy substitution matters more than replacing just one charge
description in the first row. At finite drive the corrected aligned result is 1,468.94 J/m³
at this load. Gross input is 31,787 and 24,167 J/m³ returns electrically. The derivative
converges to −538.59 pm/V on interpolation to 192 states, with linear work 1,466.30 J/m³ and
15.32% efficiency at the same 95% recovery. Interpolation cannot resolve an omitted minimum.

Keeping the corrected surface but lowering diffusivity to 100 rad²/s gives 14.32 J/m³, down
a factor of 103. At 50 kPa preload the minimum stress is −31.64 kPa, so a purely tensile path
still fails. A reduction to 1 MPa elastic modulus at 250 kPa leaves 103.19 J/m³. These
differences make attachment, mobility and the host as important as substitution chemistry.
The opposite signs use a series mixture with common stress. Reverse elements respond to the
negative of *both* components of the field. Cancellation of the derivative at zero bias need
not remove a weak response about a 5 MV/m bias.

### Give the chord freedom to swivel · Q40

The Q35 mounting independently fixes the supporting ring and allows the tensile connection to
follow the changing chord. A simpler boundary holds just the line through the two terminal
carbons along the load. [Q40](swivel.json) lets the molecule rotate freely about that line.
For each torsion, project the neutral dipole onto the normalized directed chord to obtain
μ∥. The remaining magnitude is μ⊥. If the field makes an angle θ with the chord, multiply
the zero-field statistical weight by

`exp(E μ∥ cos θ / kT) I₀(E μ⊥ sin θ / kT)`.

The Bessel term integrates over a uniform, equilibrated azimuth before normalizing the whole
distribution. It agrees with direct azimuthal quadrature. It is even in field. At θ = 0 no
swivel kinetics are needed under the assumed uncoupled torsional diffusion. With mixed heads
the two populations normalize separately. A real network could pin both coordinates.

| N2-35 boundary | Zero-bias pm/V | Signed free change, −10 to +10 MV/m | 50 mm in 5 cm³ | Least active volume |
|---|---:|---:|---:|---:|
| Prescribed in-plane axis | −538.57 | −1.0771% | 0.497 mm | 8.04 cm³ |
| Axial load and field, free swivel | −201.20 | −0.4026% | 0.186 mm | 57.59 cm³ |
| Swivel at 45° | −142.27 | −0.2847% | 0.131 mm | 115.18 cm³ |
| Axial with 10% heads reversed | −160.96 | −0.3221% | 0.149 mm | 89.99 cm³ |
| Axial with 50% reversed or transverse | 0 | 0 | 0 | No signed sizing |

Here Q27's rising load uses 50 kPa initial tension and 10.742 MPa. A negative change means
the contracting step runs from positive to negative field. The two travel columns use
that step. The transverse row can still change length between zero and a finite field.
Across 24 to 192 states the axial volume changes by 0.01 cm³. Force-field energies and moments
give 84.20 cm³. The axial positional control N2-45 gives −0.108 pm/V in the primary model.

**The axial response survives, but does too little for the pad.** At the distinct Q35 damper
and preload, axial N2-35 gives 203.09 J/m³ per cycle against my forecast below 100. Direct
finite integration gives 203.04 with a 219.58 kPa minimum. N2-45 delivers only 0.000062 J/m³.
For a discriminating test keep the end chemistry and load constant, vary the ring restraint
and the field angle, and measure *both* heads' populations, torsional relaxation and signed
distance. Resolving these differences is more useful than screening another list by dipole alone.
