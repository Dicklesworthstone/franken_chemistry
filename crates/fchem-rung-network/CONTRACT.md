# Ideal step-growth network calculations

This crate implements the first network statistics in plan §15 and BD-116.
Inputs describe two distinct families of reactive groups on molecular populations.
Each population has a unique name, an integer functionality, a declared amount in moles
of molecules, and a precursor mass in grams. These counts and masses share a batch scale.
The chemical model assumes equal independent reactivity within each family, random A–B
bonding, and a tree-like infinite-system network with intramolecular loops excluded.

The calculated outputs describe that model under the supplied inputs. They carry
Estimated meaning with unadmitted authority. Neither exact arithmetic nor numerical
enclosure establishes empirical agreement or issues a scientific grant.

## Counted input basis

NetworkInput::new takes the A populations, B populations, and a sourced conversion interval
for family A. The group ratio is r = N_A/N_B, and family B conversion is r p_A.
The full support must keep both conversions in [0, 1]. The definition of family A stays
fixed when A is in excess. Conversion is a declared input and has no cure-time interpretation.

The number fraction on functionality f is N_f / Σ N_f. The group fraction is
f N_f / Σ f N_f. The number average is f_n = Σ f N_f / Σ N_f, and the group average is
f_w = Σ f² N_f / Σ f N_f. Gram masses enter the species sol inventory. Both distributions
are derived from the same counts, so callers cannot substitute mass fractions into branching
statistics. Populations are sorted by name before accumulation, with duplicate names refused.
Counts and masses must vanish together. Zero-functionality populations contribute precursor
mass while carrying no reactive groups.

The supported envelope is 128 populations across both families and functionality at most 64.
All rational arithmetic is checked and can return FCHEM-NUM-OVERFLOW.
Invalid supports and unsupported input domains return FCHEM-RUNG-OUT-OF-DOMAIN.

## Gel threshold

gel_point returns the exact squared threshold

p_A,c² = 1 / [r (f_w − 1)(g_w − 1)].

The square root is enclosed with the pinned FrankenSim fs-ivl. Integer-to-floating-point
conversion brackets both integer casts before interval division. When numerator and
denominator are integer squares, the exact rational root is also retained. No branching
gives an absent threshold. A threshold above the maximum attainable A conversion remains
visible with reachable = false. Exactly reaching the threshold does not establish a
positive gel fraction.

The plan's §31.5 control includes 0.06 g water as a declared ideal bifunctional linker, with
its two equivalents per molecule from PU-CONV-1. On that control the diol, triol, and water
give group-weighted f_w ≈ 2.28661453. At index 105 the ideal gel thresholds are approximately
0.638786 for a trifunctional B population and 0.903380 for a difunctional B population.
The network mass basis is the declared precursor inventory.

## Verification

tests/inputs.rs checks group and number weighting, mass shares, canonical population order,
excess-A conversion limits, zero and inert populations, and malformed inputs.
tests/gel.rs covers rational and irrational roots, the §31.5 controls, inaccessible thresholds,
and 1,000 seeded rational cases whose floating-point enclosure endpoints are converted back
to exact rationals before the squared-root containment check.

## Determinism class

| Calculation | Class and basis |
|---|---|
| Population counts, functionality moments, squared threshold | C0, reduced checked rationals and canonical name order |
| Root enclosure | Pinned fs-ivl outward binary64 arithmetic and its documented strict-math requirements |

The full BD-116 gates, model admission, benchmark qualification, and cross-host determinism
receipts remain separate work. This contract records the implemented numerical scope.
