# The polar shear bet

[Decisions](README.md) · [Workbench](workbench.html#touch) · [Junctions](JUNCTIONS.md) · [Collective motion](DOMAINS.md) ·
[One-film tests](COUPON.md) · [Matched power comparison](POWER.md) · [Surface and hold](CONTACT.md)

**Try to turn a pre-existing polarization through a small angle.** In a network with an in-plane
preferred direction a small rotation can move one face laterally relative to the other. Load
the two faces in shear. Install them to return at zero terminal voltage. Multiple layers can add
mechanical travel directly. This is a dry, solid-state proposal with an electrical port and
two loaded faces. Motion needs neither a pressure supply nor a tension cord.

All computed outputs are **Estimated**. Tilt, angular viscosity, transferred strain and
orientation order are free hypotheses. No material in the literature below has been shown
here to combine them. I would test a *single loaded film* before considering a stack.

## What would change my mind?

Use the same restrained area, thickness, thermal history, surface treatment and load. Compare
forward and reverse polar preparations, equal opposing populations, and a matched ordinary
dielectric. Repeat with the load parallel and transverse to the intended displacement. Change
the field sign without remounting. Measure gap, loaded vector displacement, optical angle,
stress, temperature, current and voltage at both film and driver together.

- The proposed shear changes sign with the initial polar direction for the same applied
  field and load convention. Under symmetric conditions opposite populations cancel the
  first harmonic. A dielectric contribution can remain at twice the frequency.
- Permanent reversal, ionic drift, charge injection, pyroelectricity, electrode flexure,
  an asymmetric contact or a dc offset can confuse a polarity test. Compare open and short
  boundaries, reverse the wiring independently, resolve phase, wait for relaxation and
  close the charge and mechanical loops. Measure the unforced angular and mechanical return.
- Require a shear displacement consistent with the observed rotation under resistance. A
  180° reversal of a headless axis leaves its squared projections unchanged. Current alone
  cannot buy mechanical motion. A positive endpoint result would still leave its mechanism open.

### What has actually been reported?

[Reactive fluid ferroelectrics](https://pubmed.ncbi.nlm.nih.gov/40190156/) motivate the choice
of chemical family. The [PolyRFM preprint](https://arxiv.org/pdf/2608.07942#page=8) gives structures
and a calculated 11.8 D total moment for RFM-5 in Fig. 2. It reports polarization around 5 µC/cm²
in a polar phase of the polymer. Page 13 prints 45 V/mm for a coercive field, while calling
that higher than approximately 0.6 V/µm. Those units do not support that comparison.
[Figure S17](https://arxiv.org/pdf/2608.07942#page=46) plots tens of V/µm. I did not silently
choose a unit or fit a switching threshold. The lightly crosslinked, 3 wt% diacrylate
[example in Fig. S18](https://arxiv.org/pdf/2608.07942#page=47) shows a polarization loop
at **55 °C and 2 Hz**. A glass transition near room temperature is a further reason to test
the intended operating range. Neither switching loop measures small-angle loaded shear.

Field-induced shear has precedents in [chiral smectic elastomers](https://doi.org/10.1103/PhysRevE.96.032701)
and [electroclinic polymer research](https://pubs.acs.org/doi/10.1021/ma1005028). They are distinct
from the proposed polar mechanism. In a [different electrically driven liquid crystal elastomer](https://www.mdpi.com/2073-4352/16/1/16),
the largest contraction of 15% occurred at the smallest 2.70 g load. Even the reported faster
recovery at the heaviest load took about 20 seconds. A single large strain can conceal an
unusable return time. None of those times were assigned to the hypothetical network.

## Can the proposed molecules supply the field response?

### Same graph, different conformers · Q30

The [Rust identities](mesogen_identities.json) transcribe the aromatic spacer series in Fig. 2a,
including the benzylic methylene before the ether. [Two independent batches](mesogens.json) of
24 starts per graph give 240 numerical MMFF94 minimizations, all converged. No ensemble weights
are assigned. Project the neutral dipole from the nitrile-bearing aromatic carbon toward
the tail's substituted aromatic carbon. The independently parsed formula and two charge
sums are checked before scoring. All quantities below are calculated in debye.

| Isolated candidate | Axial MMFF94 at best sampled energy | Axial Gasteiger, same coordinates | MMFF94 norm | Axial range across starts |
|---|---:|---:|---:|---:|
| RFM-4 | 14.76 | 7.29 | 14.96 | 9.33–15.29 |
| RFM-5 | 10.99 | 5.73 | 12.03 | 9.83–16.23 |
| RFM-6 | 13.10 | 6.96 | 14.03 | 9.41–15.12 |
| Move one ether, same formula as RFM-5 | 12.46 | 5.21 | 13.47 | 9.88–14.16 |
| Replace nitrile with H, independently minimized | 9.58 | 5.02 | 10.40 | 5.32–11.21 |

[Q30](inventory.json) gives an odd-minus-adjacent-even difference of −1.82 and −0.75 D in
the two batches. This tiny comparison cannot establish a spacer rule. The predicted >2 D
axial nitrile effect missed at 1.41 D. There is a conformational confound. RFM-5's two
best-in-batch axial moments differ by 2.18 D before any change of chemistry.

### Remove the nitrile twice · Q32

I kept the selected RFM-5 coordinates fixed and replaced only the nitrile with H along
the same bond direction. I then repeated the comparison with the independently minimized
hydrogen control. [All three neutral molecules](dipoles.jsonl) converged in 14–15 iterations
of density-fitted RHF/6-31G*. Integrated electron counts and translation invariance are
checked. The largest origin residual is 5.41 × 10⁻¹¹ D. No energy is compared across formulae.

| Same electronic method | Axial, D | Total, D |
|---|---:|---:|
| RFM-5 | 9.946 | 10.965 |
| Replace nitrile by H at fixed geometry | 4.875 | 6.568 |
| H control at its own minimum among starts | 7.444 | 8.076 |

The [matched change](dipoles.json) is **5.071 D**. Letting the comparison geometry
change restores 2.570 D, leaving a 2.501 D difference at this level of theory. Changing
the charge description also matters. Never assign the original 1.41 D difference to
the nitrile alone. The frozen H control lacks local relaxation, the separate controls
are no more than sampled minima and none represents a thermally averaged polymer.
The 11.8 D scale remains the predeclared input to the following study. Molecular norms
cannot stand in for a measured projection in the solid.

### Make polarization and elasticity share one inventory · Q31, Q33

In a deliberately favorable bookkeeping model, the molecular projection μ and orientational
factor p supply `P = ρ(1−f)Nₐ μp/M`. A mass fraction f of hexanediol diacrylate (HDDA)
supplies `Y = 3ρfRT/Mₓ`. This assumes one active four-arm junction per HDDA, unit phantom
network count per junction and incompressible small-strain rubber elasticity. Loops, conversion,
induced dipoles, local fields, polymer packing, crystalline reinforcement, physical entanglements
and changes to the phase or mobility are omitted. This is one source of stiffness. It cannot
establish an upper bound on the total.

At 1,200 kg/m³, 298.15 K, p = 1, 11.8 D and f = 0.03 the [inventory calculation](inventory.json)
gives 0.04712 C/m² and **1.183 MPa**. At 10 wt% it gives 0.04372 C/m² and 3.944 MPa. The
earlier 10.742 MPa requires 27.24 wt% on that basis. Simultaneously supplying 0.05 C/m²
requires about 1,235 kg/m³ of mesogen in addition to 327 kg/m³ of junction material. Even
the favorable molecular mass endpoints need about 1,562 kg/m³. This test interrogates a
combination of assumptions. It cannot invalidate a measured polarization.

I then carried the two predictions **together** through a discrete 1–50 wt% axial calculation.
The [Q33 sweep](coupled.json) rewards different mixtures depending on the fixture.

| Weight fraction | Assumed P, C/m² | Y, MPa | Fixed 50 mm, 5 cm³ | Least active volume for 1.5 mm | Length there |
|---|---:|---:|---:|---:|---:|
| 3% | 0.0471 | 1.18 | 1.015 mm | 8.51 cm³ | 108.5 mm |
| 12% | 0.0427 | 4.73 | 1.302 mm | 2.29 cm³ | 104.2 mm |
| 32% | 0.0330 | 12.62 | 1.097 mm | 1.45 cm³ | 131.2 mm |
| 32% with p = 0.8 | 0.0264 | 12.62 | 0.875 mm | 2.29 cm³ | 164.4 mm |

The first maximum for fixed dimensions is at 12%. Minimizing active volume gives 32%.
**There is no evidence here that the polar phase survives at 32%.** Adding other stiffness
at 3% to reach the original modulus instead gives a static 1.56 mm in the fixed strip.
Useful reinforcement must preserve orientation, rotation and return under load.

## From dipole to motion

### Keep track of which angle actually moves · Q24, Q27–28

Let θ be the angle from the film plane in the section of interest and θ₀ its preferred value.
The model has potential density ½K sin²(θ−θ₀), K = 2 MPa, rotational viscosity Kτ and
relative permittivity 3 + 5 sin²θ in the transverse field direction. At a specified
internal field E, the two electrical terms in potential at fixed voltage are −PE sin θ
and −½ ε₀ εᵣ E². A resisting stress σ adds σ times the transformation strain. Elastic
compliance and geometry are included separately. Differentiate at the instantaneous state.
An axial reference strip uses θ₀ = 45° and shortening 0.1(sin²θ−½).

In [Q24](alternatives.json), 10 Hz, ±10 MV/m, τ = 5 ms, Y = 15 MPa, 250 kPa tensile
preload and a common viscous load Y/ω give these closed orbits. The two polar populations
share stress but can have different angles.

| Polar assumption | Useful J/m³ per cycle | Angular heat J/m³ per cycle | Efficiency at 95% return recovery |
|---|---:|---:|---:|
| One orientation, 0.05 C/m² | 6,399 | 56,076 | 9.94% |
| Equal opposite populations | 45.15 | 61,187 | 0.071% |
| Dielectric term alone | 0.074 | 1.55 | 0.031% |
| One orientation, 0.005 C/m² | 62.79 | 527 | 7.44% |

The [static comparison](comparison.json) uses 50 kPa preload, Y = 10.742 MPa and a rising
spring load. With two insulating layers of thickness d and relative permittivity 3 around
5 µm active thickness h, the controlled quantity is `V/h = E + 2dD/(3h ε₀)`, with
`D = ε₀ εᵣ E + P sin θ`. Solve it with torque balance. At d = 50 nm the axial reference
remains at **negative internal field at both endpoints**. A
[fluid interfacial study](https://doi.org/10.1103/PhysRevResearch.6.013195) motivates the control.
A large measured capacitance need not be a bulk susceptibility.

The [dynamic comparison](pad.json) integrates the angle, two masses, contact and a reciprocal
100 kN/m series spring. [The earlier axial examples](README.md) use a nominal 0.05 C/m².
Using the joint 32% arithmetic from Q33, the 65 mm axial case reaches 1.178 mm. At 131.2 mm
it reaches 2.040 mm, releases in each tested later period against my forecast and dissipates
1.23 W in rotation alone. With the [A surface](CONTACT.md) there is no escape. No measured
return, cooling or package claim follows.

## Spend the rotation on shear · Q36–43

Set θ₀ = 0, replace axial shortening with engineering shear `γ* = 0.1 sin(2θ)` and use
G = Y/3. The zero-load starting normal polarization can now be small, while the local
slope of the transformation is twice the maximum axial slope. In a layered stack the
increment is the sum of γ times active thickness. Alternating the field without alternating
the in-plane polar orientation cancels the modeled signed response. The trivial 50/50
incorrect registration is an important negative control. The shear prestress can have
either sign. It is distinct from a tension-only transmission.

### Why the interlayer can set the limit

[Q36](shear.json) uses the Q33 32% inventory, 50 mm active height or strip length
and the same 5 cm³ static fixture. Electric field inside the passive layers is |D|/(3ε₀).
The largest field among the two endpoints is shown. None is a breakdown limit.

| Interlayer per face | Axial travel | Shear travel | Peak interlayer field, axial | Peak interlayer field, shear |
|---|---:|---:|---:|---:|
| None | 1.097 mm | 2.705 mm | Absent | Absent |
| 5 nm | 1.107 mm | 2.596 mm | 966 MV/m | 213 MV/m |
| 20 nm | 1.116 mm | 2.317 mm | 909 MV/m | 189 MV/m |
| 50 nm | 1.047 mm | 1.907 mm | 799 MV/m | 155 MV/m |

Even the 0.605 cm³ static minimum without interlayers requires **9,862 active films** at
5 µm. The 50 mm case needs 10,000, one square metre in aggregate. Even 99.99% independent
yield per layer gives 36.8% for an all-good stack. This arithmetic ignores common faults,
redundancy, edges, routing, inactive volume and the mechanics of the electrodes.

### The same surface can stick, rebound or clear

- [Q37](shear.json) reaches 2.389 mm on the bare 50 mm stack. In period four compression
  begins at 8.65 and 10.85 ms. The broad peak conceals a second engagement. Rotational loss
  is 241 mJ against **0.0297 mJ** net into the receiver. Given the angular excursion,
  Cauchy–Schwarz gives a 196 mJ lower bound `η V (2Δθ−|θend−θstart|)² / T` from total angular
  variation. The assumed τ and volume make this expensive even with perfect electrical return.
- [Q38](clearance.json) uses a 35 mm, 5 cm³ stack. A clean modeled touch needs 1.5 mm,
  one compressive interval, one passage through the interaction range and at least 5 ms
  continuously outside it until the next approach. Test periods 2–4 of five. No combination
  of 100, 175, 250, 325 µm initial clearance and 2 or 4 N s/m mount damping passed on all
  three surfaces. At 250 µm the static low-field spring alone excludes a permanent well on
  either adhesive law, yet the bare pad rebounds after 0.683 ms and A recovers compression
  without ever leaving the cohesive zone between the two contacts.
- [Q39](impact.json) adds an approach-only force `α max(δ̇,0) F_Hertz` at 250 µm and
  2 N s/m. Its power loss is nonnegative. The 20 s/m setting still bounces on the bare pad.
  At **80 s/m** all three pass, with 1.610 mm peaks and 14.0–20.7 ms outside. The compression
  loss of 9.32–11.28 µJ per period is small next to the 243 mJ angular cost. The largest
  force on bare contact actually fell slightly, contrary to my forecast. This law is a trial
  description of a dissipative cover. It needs independently measured loading and unloading.
- [Q41](tolerance.json) challenges that setting. Both 235 µm triplets lose the clean touch
  and both 265 µm triplets retain it. A 5 nm interlayer alone leaves 1.538 mm and still
  clears despite the predicted failure. Reducing polarization 10% leaves 1.427 mm. Increasing
  τ to 7.5 ms brings back a double hit on the adhesive covers. Combining those three
  changes with 40 mm height restores 1.532 mm but the extra engagement remains.

### Play softly and firmly on the same mounting

[Q42](graded.json) alternates two field excursions over six 100 ms slots, starting from
the low-field resting state. During d ms of each slot the applied field divided by 10 MV/m is
`−1 + a(1−cos(2πt/d))`, a = 9/16 or 1. The balance of the slot holds the negative endpoint.
All positions, velocities and angles carry forward. The ratio is borrowed from the *squared*
charge commands on the independent reference. The force law is different here.

The central four slots must each meet the predeclared [timing, repeatability, reset and
amplitude conditions](GRADED_FORECAST.md). The soft target is 0.70–1.15 mm and the firm
target at least 1.5 mm. Require ≤10 µm receiver residual at each boundary. With the **80 ms**
command, peak values below are the fourth and fifth slots. The last column requires all four
scored slots on the stated surface.

| Material and cover | Firm | Soft | Mean angular loss | Q42 |
|---|---:|---:|---:|---|
| Nominal, bare | 1.590 mm | 0.783 mm | 1.94 W | Pass |
| Nominal, A | 1.590 mm | 0.783 mm | 1.94 W | Pass |
| Nominal, B | 1.590 mm | 0.783 mm | 1.94 W | Two soft hits and residual |
| 5 nm, bare or B | 1.520 mm | 0.744 mm | 1.79 W | Pass |
| 5 nm, A | 1.520 mm | 0.744 mm | 1.79 W | Residual |
| Combined weak 40 mm, bare | 1.496 mm | 0.731 mm | 1.95 W | Firm travel |

Neither duration passes all three surfaces on any of the three materials. Nominal bare
requires 2.002 W at 95% electrical return recovery for just 0.122 mW net into the receiver.
At d = 100 ms its heat is lower, but the residual fails. Peak current is based on the
largest sampled charge increment on parallel 5 µm voltage rails. Solver steps now stop at
drive knots. An initial continuous integration crossed a knot and left 16.85 nJ of energy
error against a 10 nJ tolerance. The refined run keeps the original limit and checks the
electrical integral independently using charge differences.

**Position can cross zero at speed.** In [Q43](skin.json), once outside the attractive
region with no renewed contact, the residual oscillator displacement is bounded by
`R = √(y² + m v²/k)` from its remaining energy. This is a sufficient test until the next
interaction. The stricter requirement R ≤ 10 µm fails even on the nominal bare case
(12.24 µm), and nominal A reaches 39.52 µm despite its Q42 pass. Scaling both cohesive and
opening energies to 1/2, 1/4, 1/10 or 1/50 never clears the stricter test across the two
stacks. At 1/10 on the 5 nm version, both A and B meet the old position test but R still
reaches 13.27 and 13.64 µm. I expected the two values to differ by more than 2 µm.
Changing active area alone cannot be counted on to solve the receiver dynamics.

## Can a real network supply the assumed shear?

### Let the chains resist the rotation · Q44

The earlier strain law specifies what the network would do for a given rotation. As a
separate hypothesis, use the [nematic rubber trace energy](https://doi.org/10.1140/epje/s10189-021-00012-1)
with the [director coupled to shear](https://doi.org/10.1103/PhysRevE.64.041803).
The reference chain axis is x. Set n = (cos θ, 0, sin θ), F = I + γ x⊗z and
ℓ = I + (r−1) n⊗n, where r is a step-length ratio. With a = (r−1)/r the elastic part is

`W = G tr(F ℓ₀ Fᵀ ℓ⁻¹ − I)/2 = G [(1−a cos²θ) γ² − 2a sin θ cos θ γ + a(r−1) sin²θ]/2`.

Apply the same polar, dielectric and separate angular anchoring terms. Solve both
`∂W/∂γ = −σ` and the total torque equation. This is constrained simple shear with
fixed normal dimensions. Other allowed deformations, director textures and loss of
the polar phase could all change the answer. The [solver](network_shear.py) compares
the expansion and both derivatives with direct 3D matrix evaluation, checks local
stability, and repeats its stationary search with double the angular resolution.

| HDDA by mass | r | Initial shear | Unloaded increment at preload | 50 mm, 5 cm³ under load | Minimum active volume |
|---|---:|---:|---:|---:|---:|
| 32% | 1.0 | −1.19% | 0 | 0 | No solution |
| 32% | 1.2 | −4.74% | 6.46% | 2.60 mm | 0.735 cm³ |
| 3% | 1.2 | −19.65% | 9.05% | 1.35 mm | 6.145 cm³ |
| 3% | 1.5 | −29.98% | 22.07% | 2.78 mm | 1.457 cm³ |
| 32% | 1.5 | −10.09% | 15.68% | 5.74 mm | 0.200 cm³ |

[Q44](network_shear.json) uses ideal interfaces for these rows. Even at 3 wt% the
r = 1.5 hypothesis cleared the static target, against my forecast, but it starts
at nearly 30% shear. At r = 1.5 the 32% case retained the smallest active volume
among the seven tested fractions up to 32%. At 10% it was 0.360 cm³. No inference
about an optimum chemistry follows. This comparison holds r and mobility fixed
as f changes. Neither is known in any of the proposed films.

### Restore the dynamics and shrink the active body · Q45–47

Use the same energy in the time integrator. Eliminate the series spring from
shear force balance at each angle and pad position. Keep its stored energy.
Try 20 mm active height, 0.60 cm³, 4,000 films in mechanical series and electrical
parallel, 5 nm/3 interlayers and the r = 1.5, 32% hypothesis. Keep 250 µm clearance,
9 g pad, 1 g receiver, 80 s/m compression damping and the Q43 strict reset test.
The surface fraction scales only the two adhesive energies, independently of the
compression law. The fraction is hypothetical. No true contact area was measured.

| Active pulse | Firm on 10% B | Soft on 10% B | Worst R on 10% B | R on full B | Angular loss on 10% B | Source at 95% recovery |
|---|---:|---:|---:|---:|---:|---:|
| 80 ms | 1.689 mm | 0.830 mm | 14.08 µm | 45.67 µm | 183 mW | 193 mW |
| 70 ms | 1.678 mm | 0.823 mm | 9.29 µm | 29.85 µm | 203 mW | 214 mW |
| 60 ms | 1.661 mm | 0.814 mm | 6.89 µm | 18.30 µm | 228 mW | 239 mW |
| 50 ms | 1.637 mm | 0.800 mm | 4.55 µm | 12.12 µm | 258 mW | 268 mW |

[Q45](microstack.json) fails even on bare at 80 ms. The smaller 0.40 cm³ variant
just meets firm travel at 1.503 mm but also misses reset. In [Q46](cadence.json)
the three shorter pulses each pass on bare, 10% A and 10% B. Even 50 ms preserved
both strokes. Full A and B fail on every duration. The longest successful one
on the primary group, 70 ms, costs 214 mW for **0.155 mW net to the receiver**
on 10% B. Most of the spring energy comes back. Net work, recoverable peak
spring energy and heat should be reported separately for a touch task.

[Q47](margin.json) perturbs the 70 ms design. Using the calculated molecular
norm to scale polarization leaves 1.558/0.760 mm on 10% B. Using the axial
projection leaves only 1.409/0.680 mm. Lowering r to 1.45, slowing τ from
5 to 6 ms, or adding 0.252 g effective mass separately passed. Combining
the three changes with the norm scale gave **1.397/0.673 mm**, both short.
Doubling the adhesive energies to 20% B took R to 10.59 µm. The margins do
not justify the original independent assumptions.

### Charge, field and temperature are different constraints · Q48

For the same ideal series loading, hold d/εᵣ fixed. [Q48](stack.json) reconstructs
the rail voltage and work from charge and layer fields for the Q46 pair. In
the lossless model the angular and mechanical motion are identical. The
interlayer field and pressure are very different.

| Passive layer on each side | Peak passive field | Peak D²/(2ε₀εᵣ) | Frozen-field loss at 10⁻⁹ S/m |
|---|---:|---:|---:|
| 5 nm, εᵣ = 3 | 215.43 MV/m | 616.4 kPa | 30.63 mW |
| 20 nm, εᵣ = 12 | 53.86 MV/m | 154.1 kPa | 7.66 mW |
| 50 nm, εᵣ = 30 | 21.54 MV/m | 61.6 kPa | 3.06 mW |

At 5 nm the normal pressure scale is 4.28 times the peak absolute shear stress.
The calculation constrains normal motion. It does not resolve the distortion
or delamination this load could cause. The first estimated leakage penalty
exceeds the forecast. Its dielectric relaxation time is only 26.6 ms, shorter
than the pulse. Q50 therefore evolves free charge explicitly.

The 5 nm body is 20.44 × 5.48 × 5.48 mm including the assumed electrodes. With
0.203 W uniformly distributed, effective conductivity 0.27 W/(m K), and only
one opposing pair of faces held at the sink temperature, the steady midplane
rise is `PL/(8kA)`. Cooling the two ends gives **64.15 K**. Cooling two long sides
gives **4.61 K**. A 10 K total rise through those long sides requires a boundary
coefficient of about 168 W/(m² K). A spatial finite-volume check recovers both
profiles. These are idealized heat paths. Local loss, attachment, convection,
reaction to temperature and cooling hardware remain open.

The independent voltage integral also caught a reporting mistake during
development. A plotting variable had been reused for electric displacement
per unit area. The saved curves separate port charge in mC and displacement
in mC/m². Integrated source power already used port charge.

### A larger design can tolerate the dipole error · Q49

Use 4,500 films of 46.67 mm² and 5 µm active thickness each. The [design](package.json)
has 22.5 mm active height and 1.05 cm³ active volume. Including 100 nm conductors
and two 50 nm/30 layers per film brings height to 23.40 mm. The assumed active,
conducting and passive densities are 1,200, 2,700 and 2,000 kg/m³. A uniform ramp
in velocity from fixed end to pad adds one third of 1.359 g to the moving mass.
No interconnect or casing is included. Use the 60 ms pulse and the same adhesive
fraction. The row entries are for 10% B. Each row also passed on bare and 10% A.

| Polar scale, r, τ | Firm | Soft | Worst R | Source at 95% recovery |
|---|---:|---:|---:|---:|
| 11.8 D, 1.50, 5 ms | 2.035 mm | 1.013 mm | 7.40 µm | 424 mW |
| Calculated norm, 1.45, 6 ms | 1.684 mm | 0.826 mm | 6.15 µm | 425 mW |
| Calculated projection, 1.45, 6 ms | 1.522 mm | 0.739 mm | 6.11 µm | 354 mW |
| 11.8 D, 1.55, 4 ms | 2.246 mm | 1.124 mm | 7.93 µm | 354 mW |

I expected a firm miss on the weak example and a soft overshoot on the strongest.
Both passed by narrow margins. At nominal settings the peak current is 102 mA
and net power into the receiver is 0.256 mW. Full A and B still fail with worst
R of 16.68 and 19.15 µm. These cases are sensitivity tests chosen after seeing
the earlier results. They do not estimate yield.

### Allow charge to accumulate · Q50

For the simpler Q46 geometry define interfacial free charge per area
`q = Dᵢ − Dₐ`. The two equal passive layers are represented together.
Require `V = h Eₐ + 2d Eᵢ`, `dq/dt = σₐ Eₐ − σᵢ Eᵢ` and terminal current
density `J = dDₐ/dt + σₐ Eₐ = dDᵢ/dt + σᵢ Eᵢ`. Include both contributions
to Joule heat and the electric field energy in each medium. A separate
quadrature checks charge on both sides. Begin with q = 0 and retain
its history for all six slots. No periodic boundary is imposed.

[Q50](leakage.json) at 10⁻⁹ S/m in the 5 nm layers alone dissipates
**11.04 mW**, well below the 30.63 mW frozen-field estimate. With both
media conducting at this value, source power goes from 214 to 260 mW,
with 34.42 mW active and 11.26 mW passive Joule heat. Increasing only the
passive conductivity to 10⁻⁸ S/m with the active medium insulating leaves
R = 10.17 µm and loses strict reset. Lower dissipation on a redistributed
field can coincide with a worse mechanical outcome. At 50 nm/30 and
10⁻⁹ S/m in both media, passive loss is 2.08 mW. Scaling d, permittivity
*and* conductivity by ten recovers the original curves.

## Does the receiver stay free at zero voltage?

### An extra hit on shutdown · Q51

All the successful bipolar commands so far **rest at −50 V**. The film
is installed under 50 kPa prestress with a 250 µm gap at that voltage.
After six Q49 slots, taper the command to zero in 20 ms with half a
cosine, then hold both rails at the same potential for 180 ms.
Compare retaining the negative command. The receiver had already
separated. [Q51](off.json) follows the same two bodies without resetting
their states. Every taper produced one unintended new engagement.

| Film and electrical model | Cover | First new hit after taper begins | Final deflection | Final compression |
|---|---|---:|---:|---:|
| Nominal, lossless | Bare | 9.48 ms | 0.913 mm | 0.757 N |
| Axial, lossless | Bare | 10.83 ms | 0.683 mm | 0.566 N |
| Nominal, both conducting | 10% B | 9.73 ms | 0.900 mm | 0.747 N |
| Axial, both conducting | 10% B | 10.96 ms | 0.677 mm | 0.562 N |
| Nominal, continued −50 V | Bare | None | <0.001 mm | 0 |

An independent static force balance on the bare lossless cases reproduces
both final deflections. The active film's rest angle changed. Waiting for
a bounce to decay cannot remove that static load. The test imposes an
electrical boundary. An uncontrolled disconnection could leave charge
and behave differently.

### Move the installed rest position · Q52

Instead install at zero command with q = 0 and the same prestress and
gap. Scale each excursion by half from its old minimum. The new soft
and firm peaks are **28.125 and 50 V**. After slot six hold zero for
200 ms. The [compact body](zero.json) reaches only 0.924 and 0.432 mm
on 10% B. Doubling height and quadrupling active volume keeps A/L fixed
and approximately restores the incremental travel.

The larger case has **9,000 active layers**, 45 mm active height,
46.80 mm total modeled height, 4.20 cm³ active volume, 0.84 m² aggregate
area and 5.435 g before connections and mounting. At independent 99.99%
good layers only 40.7% of these stacks would have no defective layer.
This is a conditional illustration of why yield matters. There is no
measured per-layer defect rate.

| 10% B at zero-voltage rest | Firm | Soft | Worst R | Min idle gap | Peak current | Source at 95% | Net to receiver |
|---|---:|---:|---:|---:|---:|---:|---:|
| Nominal, lossless | 2.086 mm | 1.087 mm | 7.39 µm | 243.8 µm | 206 mA | 444 mW | 0.268 mW |
| Nominal, conducting | 2.088 mm | 1.090 mm | 7.29 µm | 239.6 µm | 211 mA | 505 mW | 0.268 mW |
| Axial, lossless | 1.552 mm | 0.779 mm | 5.94 µm | 244.9 µm | 147 mA | 366 mW | 0.150 mW |
| Axial, conducting | 1.551 mm | 0.779 mm | 5.93 µm | 245.0 µm | 153 mA | 426 mW | 0.150 mW |

All twelve primary cases across bare, 10% A and 10% B meet both the
four scored contacts and the 200 ms idle test. I expected the axial
case to miss. Full B fails reset at 20.04 µm. The conducting cases use
10⁻⁹ S/m in each medium and still carry interfacial charge after idle,
0.125 mC/m² on nominal B. With a shorted port the electrical work
during idle is zero but stored energy continues to dissipate.

**What survived is a question for a single film.** On nominal lossless
10% B, peak forces are 1.718 N firm and 0.895 N soft. About 416 mW goes
into director friction. Moving a spring that returns most of that motion
demands little net work here. The much larger rotational cost and the
uncertain polar phase matter more than another small change in timing.
Test loaded shear, phase and loss on the same constrained area, then
measure idle under both short and open conditions before any layer-count
decision. This result gives no continuous propulsion or shutdown guarantee.

For the next comparison, [Q59](POWER.md) lowers the two rail peaks to match an
ordinary dielectric. The [finite-temperature calculation](DOMAINS.md) tests the
assumed ability of many dipoles to turn together. The [one-film test](COUPON.md)
can interrogate that assumption before stacking any layers.
