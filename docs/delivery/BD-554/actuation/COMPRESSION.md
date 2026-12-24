# One compression measurement can decide the static touch

**Estimated · BD-554 · fc-bd-001-w55pw · Q215–218 · 24 December 2026**

Two hypothetical films agree on an entire tensile curve and the same ideal free
expansion. Installed in identical pads, one moves the receiver **1.644 mm** and
the other **1.376 mm**. The target is 1.5 mm. Both satisfy a separate centered
static squeeze. The useful missing number is the nominal compressive stress at
the thickness the pad would need to reach.

[Try the geometry](compression.html) · [Forecast](COMPRESSION_FORECAST.md) ·
[Results](compression_study.json) · [Model](compression.py) · [Calculation](compression_study.py)
· [Pulse and release](PULSE.md) · [Replay](REPLAY.md)

## What information do the films share?

[Adeli et al., Tables 2–3](https://pmc.ncbi.nlm.nih.gov/articles/PMC10141291/pdf/#page=6)
give local tensile slopes and an electrically driven expansion for exo-E62′.
The [frame calculation](FRAME.md) explains why the mounting matters. Here we
deliberately give the inverse problem extra information. Interpret the central
tensile numbers as exact nominal tangents. Pretend the reported lateral strain
is a homogeneous **free** expansion. Fix permittivity and assume an incompressible
isotropic solid, no prestretch and no mechanical loss. Each is an assumption.
A real fitted interval would need the actual fixture and uncertainties.

**Q215.** The earlier Q211 addition to the energy passed an axial slope test.
At thickness ratio c with equal lateral stretches c⁻¹ᐟ², let
x = (1 − c)³(1 + c)/c². Add an in-plane simple shear γ while holding area and
thickness fixed. The normalized coefficient of γ², relative to the unmodified
solid, becomes 1 − 4 b x (1 − c²). It crosses zero at **10.823%** lateral
expansion for b = 42.271, and reaches −0.498 at 12.1%. Direct energy differences
under shear and under opposite logarithmic changes of the two in-plane stretches
agree. The electrical term stays fixed. We therefore set this fit aside.

## Q216 · A family with positive shear stiffness

Take a neo-Hookean base with G = 5 kPa. For uniaxial tensile stretch t take the
nominal tangent to be piecewise linear through the following points, then flat.

| t | 1 | 1.1 | 1.5 | 2 |
|---|---:|---:|---:|---:|
| Tangent, kPa | 15 assumed | 19 | 20 | 21 |

Subtract the base tangent G(1 + 2/t³). The remaining nonnegative curvature R″
can be divided between U″ and V″ in any proportions, independently over stretch.
Both functions and their slopes start at zero and vanish below one. With
principal stretches λᵢ and singular values μᵢ of the cofactor matrix, use the
mechanical energy per original volume

    W = G (Σ λᵢ² − 3)/2 + Σ U(λᵢ) + (1/2) Σ V(μᵢ²).

In uniaxial tension the stretches are t, t⁻¹ᐟ², t⁻¹ᐟ². Only U(t) and twice
V(t)/2 contribute to the addition. Their sum is R(t) for every split. Under
compression the two extra terms are 2 U(c⁻¹ᐟ²) and V(c⁻²)/2. These evaluate
the functions at **different** stretches.

The added spectral sums are convex in the deformation gradient and the cofactor
matrix respectively, since their scalar functions of singular values are convex
and nondecreasing. Along simple shear the gradient and its cofactor are affine
in shear. The base gives strictly positive shear stiffness. The three test laws
also pass direct three-dimensional energy and stress checks. This argument does
not establish unrestricted device stability.

With a = c⁻¹ᐟ², b = c⁻² and positive nominal resisting stress P = −dW/dc,

    c³ P(c) = G (c − c⁴) + c³ᐟ² U′(a) + V′(b).

Use c₀ = 1/1.121² = 0.795772 and S = ε(1,000 V / 66 µm)² = 6.13859 kPa.
The free **voltage** comparison imposes c₀³ P(c₀) = S. A constant fraction
V″/R″ = 0.787404 works. For all allowed splits the slope of c³ P is at most
G(1 − 4c₀³) + 1.5 R′(c₀⁻¹ᐟ²) = −4.37 kPa on [c₀, 1]. This follows by dropping
the nonpositive derivative terms from the two increasing functions of a and b.
Thus the required squared voltage increases with compression up to the endpoint.

## Q217 · The measurement and its units

For the loaded calculation switch to the [campaign's charge convention](CAMPAIGN.md#stack-sizing).
Hold total charge per original electrode area per layer fixed. The available
electrical stress is now **S c**. Total charge changes with active volume.
One volume unit is 2.24775 cm³. With initial height H = layers × 66 µm, total
active volume V per pad and original loaded area A = V/H, compute

    x = gap + F/k + (0.25 mm)(F/5 N)^(2/3)
    c = 1 − x/H                 pass exactly when P(c) ≤ S c − F/A.

P increases with compression, the electrical stress decreases and the receiver
force increases. The sign at target decides which side of equilibrium we reach.
The full contact root provides an independent numerical check.

| At 200 layers, 24.725 cm³ per pad and 100 µm initial clearance | Touch | Centered grip per pad |
|---|---:|---:|
| Receiver stiffness | 829.23123 N/m | 100 N/mm |
| Force target | 1.244 N | 8.175 N |
| Required thickness reduction | **12.8704%** | 4.0054% |
| Fitted nominal resistance range | 3.642–5.529 kPa | 0.642–0.901 kPa |
| Largest nominal resistance that meets target | **4.68448 kPa** | 1.52835 kPa |
| Decision across fitted laws | Both outcomes | All pass |

Measure mechanical compression with free lateral edges, under the same strain
history, temperature and relaxation convention. Divide force by the **original**
area. A bounded interval entirely at or below 4.68448 kPa clears this static touch
test conditional on the electrical and contact assumptions. An interval entirely
above it misses. An interval crossing the threshold leaves the decision open.
A contradiction with the model warrants checking the assumptions and the fixture.

The two extreme touch laws also yield 37.42 and 36.60 N on four identical
grip contacts. This is a centered static force calculation. A supported handoff,
eccentric load, lift and 60 s hold remain separate questions.

## Q218 · Why the range is sharp within the family

At every target and observation place cuts at a and b, including those from c₀.
Between two cuts a single variable ΔV′ can take any value in [0, ΔR′]. A constant
fraction within that interval realizes it. All the required stresses are linear
in these increments. The free endpoint fixes one weighted sum. This reduces
the problem exactly to small linear programs within the chosen class of laws.
The solver checks each marginal bound by greedy allocation for the unobserved
case. The [tests](../test_actuation_mechanics.py) also enumerate vertices.
For joint possibility the **same** increments must clear both loads. Maximizing
reciprocal volume under both inequalities gives the least feasible volume.
For all-split passage use each target's worst resistance.

| 130–360 layers × 1–20 whole volume units | Count |
|---|---:|
| No common law passes both | 3,057 |
| Some pass and some fail | 436 |
| Every fitted split passes both | 1,127 |

The minimum whole size with any common law is **9 units** at 184–196 layers.
The minimum covering every split is **11 units** at 220–239 layers. The continuous
volume minima on that integer layer grid occur at 185 and 221 layers, respectively.
The earlier 141 × 8 geometry misses a target across the family. The 274 × 15
geometry clears both. The modeled volumes exclude electrodes, support and packaging.

At 200 × 11, synthetic ±100 Pa readings from the two opposite witnesses resolve
both decisions when taken at the required compression. At 10% compression one
case stays open. At 5% both stay open. These are tests of information under
assumed errors and exposed models. They do not justify that precision on a sample.

All **20/20** coded predictions held. Static adequacy alone leaves [contact timing,
dissipation and recovery](PULSE.md) unresolved. No computed value enters the measured corpus.

## Try an interval

Run the [conditional calculator](compression_query.py) from the repository root.
The following bounds are synthetic examples in Pa. They describe a single relaxed
mechanical state with the Q216 conventions.

```sh
D=docs/delivery/BD-554/actuation
python3 -IB -Werror "$D/compression_query.py"
python3 -IB -Werror "$D/compression_query.py" --bound touch 3500 3800
python3 -IB -Werror "$D/compression_query.py" --bound touch 5400 5650
python3 -IB -Werror "$D/compression_query.py" --bound 5 1100 1300
python3 -IB -Werror "$D/compression_query.py" --layers 221 --units 11 --gap-um 120
```

The joint results in order are `mixed`, `all`, `none`, `mixed` and `mixed`. They
describe how many allowed laws meet **both** loads. Use `touch` or `grip` to specify
the exact installed target without rounding it, or give percent compression as a
number. Repeat `--bound` to impose more intervals on the same law. Do not pool
specimens, mounting states or rates. A null volume threshold means no finite
volume suffices for that question at that height. The JSON includes the force
thresholds and a next test. It refuses contradictory constraints, missing fields
and numerically unresolved joint decisions with exit 2. For example,
`--bound 0 4700 4800` contradicts the stress-free starting condition.
