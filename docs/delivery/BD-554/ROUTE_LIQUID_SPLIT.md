# Check the liquid phase before interpreting the heat

**The proposed warm bath is itself a test.** At 333.15 K and nominal 101 kPa, the constant H and S
correction that reconciles the clearing brackets for all eight binaries at ±0.001 cannot also describe a stable
equimolar liquid for either L-menthol with benzyl alcohol or L-menthol with 1-decanol. The result is
conditional on the [clearing brackets](ROUTE_RECIPROCITY.md), the extra solvent assignment made after
reveal, and extension of the same liquid model to this bath.

The [four-liquid heat contrast](ROUTE_RECIPROCITY.md#a-warmer-test-for-the-constant-h-and-s-model)
has a narrower premise. **The four-liquid panel survives the split test.** Expanding the clearing
panel changes the conclusion. At ±0.01 all panels survive. Both composition errors are sensitivity
settings. Everything here is Estimated and post-reveal. The [failed forecast](CLEARING.md) is unchanged.

## The experiment that would decide this comparison

First check phase identity for equimolar L-menthol and benzyl alcohol at the proposed bath.
Establish equilibration from both directions, check temperature, pressure, purity, liquid compositions
and possible solids, and record the detection limit for a second phase. A stable single liquid would
contradict the joint assumptions for the eight-liquid panel at zero extra allowance, even before
measuring a heat. A split would leave many possible explanations. Neither observation alone identifies
the mechanism.

If there are multiple phases, a heat measured on that sample cannot be used as the homogeneous
excess enthalpy. The four-liquid calorimetry test requires all four homogeneous mixtures and the
matched pure liquid references. Independent specimens and measurements are still missing.

## Compare two states with identical inventories

For each binary let g₀(x) denote the molar **total** Gibbs energy of mixing from the original model,

    g₀(x) = RT [x ln x + (1−x) ln(1−x)] + gᴱ_UNIFAC(x).

Add x(1−x)A with A = H − TS for that binary. One mole at x = ½ contains exactly the same amounts as
half a mole at x = ¼ plus half a mole at x = ¾. The pure-reference terms cancel. The correction is
A/4 in the first state and 3A/16 in the second. Stability therefore requires

    A ≤ C = 16 {[g₀(¼) + g₀(¾)]/2 − g₀(½)}.

The comparison uses bulk liquid free energies at the same bath with negligible interfacial terms.
The two trial compositions need not be the coexistence compositions. One lower-energy alternative
excludes a homogeneous equilibrium. Passing this single comparison leaves other splits, solids,
curvature and stability unresolved.

| Liquid | Upper limit C in J/mol | Minimum extra clearing allowance r in J/mol, eight binaries | Lower bound on homogeneous energy minus trial split energy at r = 0 in J/mol |
|---|---:|---:|---:|
| L-menthol and 1-decanol | 5,723.817 | 0.791524 | 66.035 |
| L-menthol and benzyl alcohol | 4,571.265 | 1.579155 | 85.392 |
| Thymol and 1-decanol | 10,678.651 | 0 | No positive bound |
| Thymol and benzyl alcohol | 10,465.658 | 0 | No positive bound |

The table tests each warm mixture separately at ±0.001. Imposing all four at once also needs
r ≈ 1.579155 J/mol. This small energy allowance applies to each clearing endpoint only. It has
no measured uncertainty interpretation. The split bound has **no** allowance in this calculation.

## How sensitive is the contradiction?

The program finds the minimum nonnegative r for the clearing inequalities with the specified
split limits held fixed. It checks every inequality on a witness and proves positive minima by
adding inequalities with nonnegative weights. The clearing weights sum to one and cancel all H
and S terms together with the split multipliers. For a single active split with multiplier λ
and minimum r★, the same weights on the clearing inequalities alone imply

    g_homogeneous − g_trial ≥ (r★ − r)/(8λ).

This is a lower bound, with no claim of optimality for the energy difference. At r = r★ it
ceases to force a strict preference. The proof is exact for the finite rounded system. The
group energies are floating-point model estimates. The split cap rounds up to the next μJ/mol
and the clearing energies use the earlier [outward rounding](ROUTE_OFFSETS.md).

| Clearing inputs on the same grid | Comparisons at ±0.001 | Minimum r for all available warm tests, J/mol |
|---|---:|---:|
| Original four core binaries | 2,290 | 0 |
| Core and both n-decane binaries | 4,400 | 0 |
| Core and thymol with n-decane and 2-cyclohexylethanol | 4,830 | 1.375444 |
| All eight | 7,168 | 1.579155 |

Dropping **any one** of the six binaries in the third row restores feasibility, with the corresponding
warm test omitted if present. The bath grid stays fixed. These six are an inclusion-minimal conflicting
set. The positive multiplier in this reduced calculation belongs to L-menthol with benzyl alcohol.
Its twelve comparisons use 23 distinct readings. The two highest weights account for over 58% together.
Start by checking those anchors, including the crystal identities and the later group assignment.

Count ranks from one in increasing mole fraction of the crystallizing component within each
[ThermoML group](CLEARING.md#replay). The baths are calculation points. Weights are rounded here.

| Bath K | Crystal | Lower group/rank | Upper group/rank | Weight |
|---:|---|---|---|---:|
| 275.15 | L-menthol | 11/2 | 13/8 | 0.05452716 |
| 294.15 | L-menthol | 13/13 | 11/8 | 0.03416083 |
| 273.85 | Thymol | 19/4 | 17/3 | 0.03076983 |
| 277.85 | Thymol | 17/4 | 21/2 | 0.01289237 |
| 298.15 | Thymol | 22/4 | 19/13 | 0.00967050 |
| 301.55 | Thymol | 17/13 | 19/14 | 0.00375202 |
| 301.55 | Thymol | 21/7 | 19/14 | 0.05282658 |
| 308.35 | Thymol | 21/9 | 22/14 | 0.05805355 |
| 316.55 | Thymol | 19/19 | 21/13 | 0.10904097 |
| 317.35 | Thymol | 22/20 | 21/14 | 0.28614566 |
| 269.00 | 1-decanol | 18/5 | 12/2 | 0.04876811 |
| 249.70 | Benzyl alcohol | 14/2 | 20/3 | 0.29939241 |

## Closer and asymmetric splits

The earlier replay deliberately retains the quarter–three-quarter comparison. The
[four-heat calculator](ROUTE_RECIPROCITY.md#read-the-panel-as-a-whole) now checks all 64 × 64 pairs
of grid points on opposite sides of ½ on a 1/128 grid, including pure endpoints. With distances
a and b to the left and right of ½, respectively, the mole amounts are b/(a+b) and a/(a+b).
The correction falls by abA. The maximum permitted A for that split equals the original
lever-weighted energy minus the original equimolar energy, divided by ab. The tightest cap is
rounded upward to a μJ/mol. This grid includes the earlier comparison and leaves the continuum
between grid points unresolved.

| Binary | Left fraction | Right fraction | Left mole share | Grid cap in J/mol |
|---|---:|---:|---:|---:|
| 1/3 | 63/128 | 65/128 | 1/2 | 5,466.481 |
| 1/4 | 7/16 | 65/128 | 1/9 | 4,312.267 |
| 2/3 | 57/128 | 65/128 | 1/8 | 10,313.497 |
| 2/4 | 55/128 | 65/128 | 1/10 | 10,097.098 |

For the eight clearing binaries at ±0.001, the minimum joint allowance increases to
1.878506 J/mol. It remains zero at ±0.01. The [heat-panel replay](ROUTE_HEAT_PANEL.md)
records both results and all four deciding grid pairs.

This change can affect the core calorimetry test. Use synthetic centers −2065.816, −2518.218,
2222.803 and 1778.371 J/mol in table order, independent radii of 0.01 J/mol and zero common
calibration errors. The earlier single split allowed r = 0. The grid requires about
0.16837 J/mol per clearing endpoint. This is a constructed regression case.

## Replay

Run `python3 -IB -Werror test_route_liquid_split.py` from this directory. From the same private
archive as the [original replay](CLEARING.md#replay), with B the absolute path of this directory,
run `python3 -IB -Werror "$B/route_liquid_split.py" --exposed`. Keep outputs outside Git.
The [integrated audit](ROUTE_AUDIT.md#reproduce) checks the full report hash and matches the
comparison counts and digests to the earlier paired-branch calculation.

A separate numerical check used reversed components, derivatives of extensive Gibbs energies,
an explicit solid potential per crystal and bath, and activity-based split energies. All 28
split calculations and five synthetic calorimetry panels agreed within 0.00000058 J/mol on r.
The checks reuse the same exposed measurements and group parameters.
