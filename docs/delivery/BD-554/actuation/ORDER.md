# Does a large axial dipole favor polar order?

[Decisions](README.md) · [Angular populations](DOMAINS.md) · [Three-dimensional packing](PACKING.md) ·
[Opposing orientations](PAIRS.md) · [Replay](REPLAY.md)

**The charge profile and the arrangement of neighbors matter even when the dipole is
identical.** With independently chosen parallel charge profiles, electrostatic coupling
in the following line model cannot favor equal signs on average. Correlations can
reverse the sign. A favorable nearest pair can then lose to a stripe of reversed signs.
Which conclusion survives depends on the boundary, the geometry and the other neighbors.

These calculations are **Estimated**. They are motivated by work on
[longitudinal charge distributions](https://doi.org/10.1103/PhysRevE.104.014704) and
[fluorination and polar order](https://pubs.acs.org/doi/10.1021/jacs.4c16555).
They test electrostatic mechanisms in idealized geometries. No free energy of a real
polar elastomer was measured or determined.

## A sign rule · Q70–71

Project each atom onto the molecular axis through the two reference ring carbons.
Use their midpoint as origin. Compare RFM-4, RFM-5, RFM-6, aryl-ether, no-CN, J2
and J3. Use both earlier batch minima, MMFF94 and Gasteiger charges. Medium εᵣ = 3,
temperature 298.15 K. Measure all energies here in units of kBT. Keep the individual
charges. Let d be the transverse distance, s the displacement along the axis and
a,b = ±1 the orientation signs. In these units C is the Coulomb conversion factor.

    E(a,b) = C Σᵢⱼ qᵢ qⱼ [d² + (a zᵢ − b zⱼ − s)²]⁻¹ᐟ²
           = E₀ − h₁a − h₂b − J ab .

All four energies matter. J positive favors the *mean* of the two parallel states.
An individual antiparallel state can still lie below both parallel states because
of the h terms. Reversing s cancels the two fields in an arithmetic average of
energies. That is a different operation from integrating over mobile molecules.

Define S(k) = Σᵢ qᵢ sin(k zᵢ). The [cosine transform of the Coulomb kernel](https://dlmf.nist.gov/10.32#E6)
gives

    J = −(2C/π) ∫₀^∞ K₀(kd) S₁(k) S₂(k) cos(ks) dk .

At zero displacement the negative of the pair matrix is a Gram matrix. A stronger
consequence holds if the profile and its preferred axial height are drawn together,
independently from the same joint law at each site. The product with the cosine
then averages to `|mean[S(k) exp(ik height)]|²`. K₀ is positive, hence **mean J ≤ 0**.
This is a fixed-d result for independent sampling. It allows height to correlate
with the molecule at its own site. It does not include mutual registration,
excluded volume, responsive charge, or the Gibbs distribution of an interacting
system. The asymmetric 14-profile test gave −0.35036 by direct and transform sums.

### What happened in the molecular search?

At exact registration, all 28 primary graph pairs at d = 6 Å have J < 0. No pair
changed sign over the two charge descriptions, both batches and three distances at
zero displacement. For primary RFM-5, J = −0.6444 at d = 6 Å. Replacing the charges
by a point dipole gives −4.5311. Its first sampled positive value occurs at 8.25 Å.
The largest value through 20 Å is only 0.0924 and occurs at the endpoint.
No common shift through 8 Å yields positive worst-case J for any graph pair.
A 6 Å Gaussian difference in height gives −0.3002 for the primary RFM-5 pair.
[Forecast](ORDER_FORECAST.md) · [Four-state and integral checks](neighbors.py) · [Data](neighbors.json)

## A counterexample with correlated neighbors · Q72

Start with charges ±q at ±10 Å giving 10 D. Add ±x at ±2 Å and ∓2x/7 at ±7 Å.
This changes no dipole. Use x = +0.5 and −0.5 elementary charges for profiles A
and B. These mathematical profiles have no assigned molecules or valences.

| Contact at 6 Å | J at registration | J with 2 Å rms height difference |
|---|---:|---:|
| AA | −1.917 | −1.338 |
| BB | −2.016 | −1.317 |
| AB | **1.005** | 0.430 |
| Independent equimolar mix | −0.481 | −0.448 |

With equal AA and BB counts among the like pairs, the mean changes sign above
66.19% unlike neighbors at registration. I expected at least 70%. In a checkerboard
of species *restricted to nearest neighbors* every bond is AB. The
[exact square Ising result](https://www.scholarpedia.org/article/Ising_model%3A_exact_results)
then gives spontaneous sign order 0.9993 in the selected low-temperature phase.
Its threshold J = 0.44069 applies only to that uniform zero-field nearest-neighbor
model. Even the *uniform replacement* by the broadened mean falls below it.
This is no ordering prediction for a disordered polymer.

## Include the other molecules · Q73–75

Keep the chemical checkerboard and allow the orientation signs to vary. Use the
signed energy coefficient U = −J. For contrast x, call the common profile f and
its difference g so the two species are f±g. For stripes of width L transverse
rows, the fraction of opposite signs at displacement n is the distance to the
nearest multiple of 2L divided by L. Call this fraction t(n). Relative to all
equal signs the single-sheet energy per site is

    Δ = −2 Σₙ₌₁^∞ t(n) Σₘ [ Uff(n,m) + (−1)ⁿ⁺ᵐ Ugg(n,m) ] .

The mixed terms average away for this comparison. At large n the row sum is
2b/n² plus faster-decaying terms, with b = C(10/4.803204713)²/d³. The common
dipole gives this tail. On rows 1 through L the product with t(n) gives a harmonic
sum. Rows beyond L contribute only O(1/L). Thus Δ = −4b log(L)/L + O(1/L).
Sufficiently wide stripes beat uniform signs here even if unlike nearest neighbors
strongly prefer parallel alignment. At x = 0.50 the best tested width is **two**
with Δ = −4.893. At x = 0.75 and 1 the best tested widths are three and four.
[Stripe competition in other systems](https://arxiv.org/abs/2203.01249) motivated
the test. The charge calculation uses its own interaction and boundaries.

### Head-to-tail columns change the answer

Repeat the sheet axially with period P, summing axially first and then increasing
the transverse footprint. Between neutral odd profiles at lateral distance ρ the
column coefficient becomes
`(4C/P) Σₙ≥₁ K₀(2πnρ/P) S₁(2πn/P) S₂(2πn/P)`. Transverse decay is now exponential.
These boundary conditions matter. Direct axial sums over 8,193 copies check the
nearest and diagonal terms. The remaining reciprocal and transverse tails are
estimated separately. [Forecast](COLUMN_FORECAST.md) · [Sums](columns.py) · [Data](columns.json)

| P, Å at x = 0.50 | Nearest J | Best tested stripe Δ | Sufficient margin |
|---:|---:|---:|---:|
| 22 | 1.448 | +0.0218 | +0.1950 |
| 24 | 1.376 | +0.0155 | −0.0718 |
| 28 | 1.240 | −0.0556 | −0.6254 |
| 32 | 1.155 | −0.5337 | −1.2741 |
| 40 | 1.076 | −1.3664 | −2.6676 |

**Why a positive margin suffices.** A distant pair with different signs must have
at least one unlike nearest edge on a shortest horizontal-then-vertical path between
them. A distant bond can save at most twice its positive U. Charge that worst saving
to every mismatched nearest edge along the path. For a displacement (n,m), translation
across the lattice uses each horizontal edge |n| times and each vertical edge |m|
times. Count each pair once. Use the larger of AA and BB at even parity, and AB at
odd parity. By square symmetry the same bound applies in both directions. Subtract
the resulting positive cost per edge and the numerical tail from nearest J.
A positive remainder forbids a gain from any such sign pattern. A negative one
leaves the issue open. The 24 Å row illustrates the distinction.

**Why aligning the layers is a legitimate comparison for the odd profiles.**
Keep a finite common transverse footprint with charge sites at |z| ≤ 10 Å.
For layers separated by h > 20 Å, the transverse Fourier kernel is
`2π exp(−kh)/k` times the two longitudinal transforms at ±k. The transforms of
an odd profile are opposite because only the sinh term survives. For the same
transverse placement in both layers this makes the interaction matrix a negative
weighted Gram matrix. For two sign configurations a,b, their cross energy is at
least the average of their two self-copy energies, by the squared norm of the
difference. Sum this inequality for each layer separation in a periodically
repeated stack. Some repeating single pattern is no worse than the varying stack.
This also passes finite 5×6 patch checks. The argument needs odd, nonintersecting
layers with a fixed species arrangement. It does not prove a finite-temperature
phase, or cover arbitrary offsets and full atomistic charges.

## The projected molecules still have to tilt · Q76–78

Stagger adjacent columns by half a period at 32, 36, 40, 44 or 48 Å. All seven
primary graphs have a favorable nearest term at some period. None has a common
period with a positive sufficient margin across both geometries and both charge
prescriptions. Some positive nearest terms still lose to a stripe.
[Design](SHIFT_FORECAST.md) · [Column results](stagger.json)

At the site count of the earlier hypothetical 32 wt% network, d = 6 Å gives
P = 33.099 Å. For a separation (X,Y,Z) of centers and atomic coordinate difference
δ, apply shear γ and tilt θ to obtain
`(X+γZ+δ cos θ, Y, Z+δ sin θ)`. Differentiate the intermolecular energy twice.
Include the other repeats in the same column and take square transverse shells.
The constant-mode tilt curvature cancels by square symmetry in this convention.
The primary RFM-5 electrostatic additions to `(Aγ²−2Bγθ+Cθ²)/2` in MPa are

| Shift | A | B | C |
|---|---:|---:|---:|
| 0 | −38.77 | 8.18 | 9.66 |
| P/2 | −15.83 | 11.86 | 38.86 |

Adding the earlier entropic and anchoring terms leaves all eight prescribed
references locally unstable, even with an illustrative extra transverse polarization
penalty. I expected some stable half-shifted cases. [Differentiation](tilt.py) ·
[Results](tilt.json). These unstable references do not establish a real material's
stiffness. The next question is whether the molecules can even occupy the proposed
sites. [Three-dimensional test](PACKING.md)
