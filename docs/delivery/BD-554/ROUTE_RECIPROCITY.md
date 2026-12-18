# One liquid, two crystallizing components

**A four-liquid test gives opposite calorimetry predictions.** At an assumed ±0.001 error in each
mole fraction, a simple correction that reconciles the clearing brackets requires a particular
combination of four equimolar excess enthalpies to be at least **+1,319.88 J/mol** at 333.15 K.
The original group model gives **−751.55 J/mol**. This warm-bath comparison assumes that the
correction has constant enthalpy and entropy coefficients up through that temperature.

**Check the phase first.** The [liquid split test](ROUTE_LIQUID_SPLIT.md) leaves the four-liquid
comparison open. Extending the clearing constraints to all eight binaries at ±0.001 makes two of the
assumed warm homogeneous liquids unstable under that model at zero extra allowance. A single
equilibrated phase there would itself challenge the wider explanation.

At ±0.01 the constraint disappears. Both errors are sensitivity settings. The [study](CLEARING.md#replay)
was already revealed. The predictions below are Estimated and the proposed calorimetry has no
independent observations. The earlier failed forecast and its parameters remain frozen.

## What happens when the two branches share a liquid?

Use the same [brackets and sampling grid](ROUTE_OFFSETS.md#numerical-scope-and-replay), including the
nominal 101 kPa pressure, increasing saturation branches, expanded temperature uncertainties and
strict two-sided support. A liquid can be observed next to different crystals at different
compositions. Its molar excess Gibbs energy must still describe both components. The
[previous solvent test](ROUTE_OFFSETS.md) gave each crystallizing component separate offsets.

For a binary with mole fractions x and 1−x, test an additional molar excess Gibbs energy
x(1−x)A(T) on top of Original UNIFAC. The corresponding extensive term is
A n₁ n₂/(n₁+n₂). Differentiating in each amount gives

    δμ₁ = (1−x)² A(T)          δμ₂ = x² A(T).

Both corrections vanish in the respective pure limits. At fixed T and pressure their derivatives
satisfy x dδμ₁ + (1−x) dδμ₂ = 0. A single coefficient per unordered pair enforces both identities.
The symmetric composition dependence is a modeling restriction. More general excess energies
are possible.

For a given crystal and bath, let xₐ be its lower saturation bracket in solvent a and xᵦ its
upper bracket in solvent b. Write Lₐ and Uᵦ for the corresponding uncorrected RT ln(xγ).
Assume the **corrected** partial potential increases across each bracket. The unknown common
solid reference cancels, leaving one necessary comparison for each ordered pair

    Lₐ − Uᵦ + (1−xₐ)² Aₐ(T) − (1−xᵦ)² Aᵦ(T) ≤ 2r.

Here r is a nonnegative allowance per endpoint in J/mol. Include a = b to check that each
interval retains its order. Zero only establishes feasibility of these inequalities. It leaves
interior curvature, global phase stability, the common fusion curve and experimental accuracy
open. A positive r excludes the specified model at zero extra allowance under these assumptions.

### Results at ±0.001

The core liquids pair L-menthol (1) or thymol (2) with 1-decanol (3) or benzyl alcohol (4).
Each of the four binaries has data on both crystallizing components. Every subset uses the same
bath grid. Minimum r values below are in J/mol.

| Liquid constraints | Comparisons including self | A = H | A = −TS | A = H−TS |
|---|---:|---:|---:|---:|
| Four liquids, coefficients allowed to differ by crystallizing component | 2,290 | 0 | 0 | 0 |
| Four liquids, shared coefficients | 2,290 | 21.105 | 26.445 | 0 |
| Add both n-decane binaries | 4,400 | 23.187 | 28.071 | 0 |
| Add both 2-cyclohexylethanol binaries too | 7,168 | 24.836 | 28.419 | 0 |

Removing **any one** of the four core liquids eliminates both contradictions within that panel.
It is inclusion-minimal. The original study's 32 floor-only points and their later subgroup
assignment are unnecessary for this finding. With all 190 rows at ±0.01 there are 7,166
inequalities. Two additional windows reach the pure limit and are skipped. All three families
survive at that stress.

The entropy-only contradiction uses five comparisons. Locate the anchor readings by ThermoML
group and one-based rank in increasing fraction of the indicated **crystal**. The baths are
calculation temperatures. The displayed weights are rounded. Replay uses exact fractions.

| Bath K | Crystal | Lower group/rank | Upper group/rank | Weight |
|---:|---|---|---|---:|
| 275.15 | L-menthol | 11/2 | 13/8 | 0.11385121 |
| 273.85 | Thymol | 19/4 | 17/3 | 0.00022322 |
| 279.05 | Thymol | 19/6 | 17/5 | 0.05567101 |
| 269.00 | 1-decanol | 18/5 | 12/2 | 0.13786763 |
| 246.90 | Benzyl alcohol | 14/1 | 20/2 | 0.69238692 |

Remeasure these ten anchors with liquid composition, crystal form, pressure, equilibration
from both directions and shared calibration information. They were chosen after reveal.

## What follows even if A varies with temperature?

The five positive weights λ sum to one. Let c be the signed coefficient of a given liquid
in a comparison and D = Σλ(L−U) ≈ 52.890689 J/mol. The weights cancel ΣλcT separately for
each liquid. Any correction satisfying the original brackets at r = 0 therefore needs

    −Σ λ c T [A(T)/T] ≥ D,

summing over comparisons and liquids. For each liquid, sort its temperatures from cold to
hot. Let B be the running sum of λcT through the cold endpoint of each successive interval.
The last running sum vanishes. Subtract neighboring A/T values to eliminate arbitrary integration
constants. With u = 1/T, Gibbs–Helmholtz at fixed composition gives

    d(A/T)/du = A − T dA/dT = 4 δHᴱ(x=½, T).

Each interval thus contributes −4 B (1/Tcold − 1/Thot) times the **mean equimolar excess
enthalpy correction in inverse temperature**. Divide the signed coefficients by their total
absolute magnitude. The weighted mean correction must then reach **2,071.43 J/mol**.
At least one absolute correction must reach that magnitude somewhere in these intervals.

| Liquid | Interval K | Normalized weight |
|---|---|---:|
| 1/3 | 269–275.15 | +0.087073 |
| 1/4 | 246.90–275.15 | −0.485989 |
| 2/3 | 269–273.85 | −0.040403 |
| 2/3 | 273.85–279.05 | −0.041567 |
| 2/4 | 246.90–273.85 | +0.294855 |
| 2/4 | 273.85–279.05 | +0.050113 |

This requires a differentiable liquid reference over each interval and the stated composition
dependence. The enthalpy is a property of that reference. **All four thymol windows have a
crystal warning.** Even at the warm edge a strictly warmer anchor lies below x = ½ after
the assigned composition error. A stable equimolar liquid throughout those windows would be
inconsistent with the rising branch assumption. Absence of a warning for the other two windows
gives no assurance of a homogeneous liquid. Heat collected through a phase transition cannot
stand in for the required excess enthalpy.

### Sensitivity to other sources of disagreement

Keep the five comparisons and weights fixed at ±0.001. If the endpoint energies have an
additional allowance r J/mol, replace D by D−2r because Σλ = 1. The lower limit for the
weighted excess enthalpy correction becomes

    2,071.433 − 78.328834 r    J/mol.

Here the allowance applies to the saturation constraints alone. For example, a phase error
that changes the meaning of the calorimetry could break the assumptions entirely. The calculation
supplies no experimental estimate of r.

## A warmer test for the constant H and S model

A [smaller heat panel](ROUTE_HEAT_PANEL.md) can cancel an unknown common zero exactly. Its
signed combination and assumptions differ from those of the original four-liquid test below.

If A(T) = H−TS holds up to 333.15 K, the enthalpy correction is H/4 at x = ½. Combine
weights for each liquid. At this higher bath require single liquid phases in all binaries
and pure reference states, matched composition, pressure and temperature, blank correction
and a simultaneous error budget. Use positive enthalpy for endothermic mixing. The contrast
is per mole of mixture. It does not predict heat uptake by the cooling insert.

| Liquid | Weight | Original excess enthalpy at 333.15 K, J/mol |
|---|---:|---:|
| L-menthol and 1-decanol | +0.087073 | 1.293 |
| L-menthol and benzyl alcohol | −0.485989 | 289.428 |
| Thymol and 1-decanol | −0.081969 | −2,425.471 |
| Thymol and benzyl alcohol | +0.344969 | −2,347.519 |

Compare the weighted sum of measured excess enthalpies with the unrounded lower threshold.
An upper limit strictly below it would rule out this constant H and S explanation, conditional
on the original premises. Reaching the threshold satisfies only this one comparison. The original
model makes four separate point predictions. Reproducing them at this bath would leave the original
clearing failures unexplained.

The sign test is sensitive to endpoint uncertainty. An additional 10 J/mol per endpoint
reduces the warm-bath lower limit to +536.59 J/mol. At about **16.85 J/mol** the bound
crosses zero. Beyond that point this certificate alone cannot determine the sign. These
allowances are separate from measurement error in the proposed calorimetry.

### Reproduce and exercise the calculator

From checkout, run `python3 -IB -Werror docs/delivery/BD-554/test_route_reciprocity.py` for
synthetic controls. For the full calculation use the [private archive](CLEARING.md#replay)
with `B` set to the absolute path of this directory. Keep archive results outside Git.

```sh
python3 -IB -Werror "$B/route_reciprocity.py" --exposed
python3 -IB -Werror "$B/route_reciprocity.py" --exposed --calorimetry <<'JSON'
{
  "origin":"synthetic", "support":"simultaneous_box", "single_liquid":true,
  "bath_K":"333.15", "pressure_kPa":"101", "x":"0.5",
  "zero_J_mol":"10", "gain":"0.01",
  "readings_J_mol":{
    "1/3":["1.3","20"], "1/4":["289.4","20"],
    "2/3":["-2425.5","20"], "2/4":["-2347.5","20"]
  }
}
JSON
```

Each pair contains a synthetic center and an independent additive radius. Model each true
reading as center × (1 + common gain error) + common zero error + individual error. Inputs
are symmetric bounds, with gain a fraction. Sum signed effects before taking absolute values.
The example spans approximately −780.40 to −722.65 J/mol. The model value lies inside and the
corrected threshold lies above it. The command accepts synthetic inputs only.

### Read the panel as a whole

The calculator reports separate results for the signed sum and for the four underlying heats.
It uses the original unrounded model values throughout. With center c, original value b, common
zero z, common gain error g and individual radius e, the original model requires

    b − c − e − cg ≤ z ≤ b − c + e − cg.

Intersect all four bands and the zero bounds by comparing each lower limit with every upper
limit. The resulting allowed gains must intersect the gain bounds. For the corrected model
replace b by b + H/4 for the corresponding liquid. The solver enforces all four bands, both
shared calibration bounds, the strongest of [4,096 trial splits per liquid](ROUTE_LIQUID_SPLIT.md#closer-and-asymmetric-splits), and the 2,290
clearing inequalities for the core panel at ±0.001. Only the clearing endpoints get extra
allowance. The report gives it in `joint.radius_J_mol`. A zero leaves the finite tests unresolved.

| Field | What a true result means |
|---|---|
| `original_contrast_in_interval` | The original signed sum lies in the projected interval. |
| `original_in_box` | A single calibration can reproduce all four original heats. |
| `below_contrast_floor` | The upper end of the signed sum falls below the one-sided corrected floor. |
| `constant_H_S_excluded` | The corrected model fails the joint inequalities at zero extra clearing allowance. |

In the example, change the first two centers to 1001.3 and 468.57 J/mol. The original weighted
sum still lies inside the interval, but the original four heats cannot share a calibration.
Instead use centers 2500, −2000, −4525 and −245 J/mol in table order, keeping all error bounds.
That panel clears the corrected contrast floor, yet it requires about 32.77 J/mol of extra
allowance per clearing endpoint. Neither synthetic panel is evidence about a specimen.

The [audit](ROUTE_AUDIT.md#reproduce) checks the entire `clearing-reciprocity` report.
Energy endpoints use the prior outward μJ/mol rounding of floating-point activities.
The finite comparisons use rational arithmetic, including feasibility witnesses and
nonnegative weights cancelling every free term. A separate calculation used reversed
component order, numerical derivatives of extensive energy and an explicit unknown crystal
potential per bath. All 48 minimum radii agreed within 0.00000035 J/mol. Differentiating the
activity-based Gibbs energy in inverse temperature also reproduced all four warm-bath
enthalpies within 0.0000005 J/mol. Both checks reuse the original model parameters.
