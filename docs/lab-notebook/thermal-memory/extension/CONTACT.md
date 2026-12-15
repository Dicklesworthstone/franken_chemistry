# Can both cells clear before the contact ends?

**Estimated · Exposed comparison · No validation or operation grant**

**Measure the phase boundary before changing the recipe.** Redistributing the two stocks lowers the
calculated exchange threshold by 29% in one limiting scenario. Its temperature margin is only 0.059 K.
The same scenario misses a published interpolation by 4.45 K at one of the five compositions.
Keep the original split as a control. Neither the new load nor the exchange rate has been measured.

[Replay](#replay) · [Calculator](#calculator) · [Earlier challenge](CHALLENGE.md) · [Physical test](../RESULTS.md)

## What changed

The [issued baseline](split-report.json) has two cells with lauric acid and 1-tetradecanol. At 42 °C
the stocks can exchange liquid for up to 60 s. Read at 32 °C. The last crystals in each intact stock must
disappear at or above 33 °C. The directly pooled control and **both** partially mixed cells must clear
by 31 °C, with a gap of at least 4 K from the cooler intact stock. Numerical ties are unresolved.

I used the [2019 pure measurements](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2019.05.020.html),
constant fusion heats, negligible pressure shifts to 94.6 kPa and an ideal liquid. The cases are
separate pure crystals or a common lattice with a constant interaction Ωₛ = z R × 305.15 K,
z in {0, 1, 2, 3, 4, 6, 10}. These are assumptions. No interaction was fitted.

For the design calculation I required the load to work throughout z = 2 to 10 and inside the earlier
[interpolated window](CHALLENGE.md). This choice leaves two important counterexamples. At z = 0 and 1,
a solid of the same composition beats **every** liquid blend at 31 °C. At z = 0 the 42 °C path also
fails. Changing the loading cannot fix that. Nothing establishes which z applies to the real mixture.

| 100 g load | A acid / alcohol (g) | B acid / alcohol (g) | 60 s threshold at z = 2 |
|---|---:|---:|---:|
| Issued baseline | 3.796 / 45.651 | 40.201 / 10.352 | >1.34385 g/s |
| Proposed, rounded | 4.055 / 48.763 | 37.520 / 9.662 | >0.95219 g/s |

The proposal uses 41.575 g of acid instead of 43.997 g. It needs a new recipe. At 1 g/s the permitted
opening delay is **less than 2.869 s**. With only 40 s available the threshold rises to 1.42828 g/s.
The conservative interval is 0.381510 to 0.454084 acid mass fraction. At 60 s, only two of the 199
half-gram allocations inside 0 to 100 g reach it at 1 g/s. At 40 s none do. The continuous solution
sets the high-acid stock to 47.18218 g. The grid only checks the result.

All four load choices were compared with all eight scenarios, including one refusal per row and time.
Each entry below counts **thermal passes / passes also within 2 K** of the published curve interpolated at
all five compositions. Each denominator is eight. The comparison uses the already seen
[2014 liquidus branches](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.01.004.html).
The two counts answer different questions. The proposed load sacrifices agreement in some scenarios.

| Load | 60 s | 40 s |
|---|---:|---:|
| Original | 5 / 5 | 5 / 4 |
| Centered on earlier window | 5 / 3 | 5 / 3 |
| Simultaneous entry into earlier window | 5 / 4 | 4 / 4 |
| Proposed | 6 / 3 | 5 / 4 |

At z = 2, varying the two pure melting temperatures and two fusion heats independently to the ends of
their reported uncertainty ranges gives 7/16 passes at 60 s and 1/16 at 40 s. Four corners exclude
all blends at the guard. Separate crystals give 16/16 and 12/16. These are stress cases without
probability weights. A separate 0.7 K adverse shift in the clearance requirement to 30.3 °C makes
even the best same-composition solid comparison unfavorable by at least 15.55 J/mol at z = 2.
This shift uses the reported temperature uncertainty as a scale. It is not a model error bound.

At 60 s and z = 2 a simulated B assay at the predicted concentration with ±0.003 absolute error,
exact total acid and up to 0.1 g missing from B puts the proposed bulk means inside the joint window.
The original lies outside under the same simulated protocol. Measure both cells, the actual delay,
last crystals and optical contrast on coded intact, pooled, partial and pure controls. Bulk recovery
cannot establish local mixing, nucleation timing, hysteresis or readability.

## Shared pure properties

The 2014 study reports 13 interior rows in groups 19 and 20 including both assignments at the shared
composition. The nominal ideal-liquid pure-crystal floor exceeds the upper reported temperature on
five rows. At favorable pure bounds it exceeds none. That one-sided comparison misses a conflict.

A single calibration must also explain the lower temperature limits. For component i, put Sᵢ = Hᵢ/Tmᵢ.
The chemical potential difference between a regular liquid and a pure crystal is

    Dᵢ = Hᵢ − T Sᵢ + R T ln(xᵢ) + Ω (1−xᵢ)².

At the warm limit both differences must be nonpositive. At the cold limit the assigned crystal's
difference must be nonnegative. For uncertain composition, convexity at the crossing permits using
the lean endpoint at warm and the rich endpoint at cold. The calculator intersects these necessary
inequalities with the pure bounds, ordinary fusion and a convex liquid. It eliminates S and H by
pairing every lower bound with every upper bound, retaining the source rows. Logarithms are bounded
outward. The replay checks both interaction endpoints and the ideal case with a separate five-variable
linear program for each of 15 comparisons.

* At ±0.7 K and reported mole fractions, neither an ideal liquid nor any single symmetric regular
  interaction with pure crystals works across all rows. Group 19 **rows 4 and 8** suffice to reproduce
  the contradiction (one-based positions in the original group). Group 20 alone excludes ideality.
* At ±0.001 absolute mole fraction the joint contradiction remains, now requiring both branches in
  the reported witness (19/4, 19/8, 20/6). At ±0.01 the test still excludes ideality but cannot
  exclude a common regular interaction. The composition widths are hypothetical.
* With ±2 K or ±3 K instead of the reported ±0.7 K, neither model is excluded. These wider checks
  leave the reported tolerance and all historical scores unchanged.

This excludes a conjunction of assumptions. It cannot assign cause to the liquid, the pure references,
the phase labels or the measurements. A nonempty interval does not prove coexistence. A useful follow-up
would independently measure pure transitions, liquid composition and the identity of the final crystal
in the same pressure series, especially around the conflicting rows.

## Calculator

Use `thermal.py` with a JSON object containing `operation` and `inputs`. The replay emits a complete
request. All endpoints are conditional on the supplied phase data and common pressure.

* `phase_window` takes the [phase curve inputs](LATTICES.md#calculator) with `temperature_K` and
  `x_first` in place of `target_x`. It returns conservative and optimistic open mole fraction intervals
  connected to the anchor. A null interval is local. A `blocking_lattice` excludes every composition.
* `phase_witness` uses the same pair, phases and interactions, plus `molar_masses_g_mol` keyed by ID,
  `grams` (two rows in pair order) or `recipe` and `packages`, `hot_K`, `read_K`, `guard_K`,
  `separation_K`, `hot_s`, `exchange_g_s`, `source` and optional `delay_s`. Optional `recovery` takes
  the `assays`, `inventory_error_g` and `source` of [assay_window](REPLAY.md#additional-challenge-operations).
  The first ingredient is the assayed one. Inspect intact, pooled, partial and hot-path results separately.
* `phase_design` adds `increment_g` and optional `additional_window` with `first_mass_window` and
  `source`. Recovery belongs only to an actual load. The proposal rechecks the rounded masses.
  `meets_design_screen` requires thermal and conservative contact passes, including any extra window.
  A false result includes unresolved cases. `delay_limit_s` is a strict contact limit at the specified
  positive rate. The command identity applies only to the original.
* `branch_consistency` takes `pair`, `pressure_Pa`, `pure` keyed by species with positive
  `tm_K` and `fusion_J_mol` ranges, and 1–24 `observations`. Each gives `pressure_Pa`, `crystal`,
  `temperature_K` range and `x_first` as an interior mole fraction or range. Conflict indices are
  zero-based within that input list. They identify sufficient rows and need not be minimal.

### Why the path and the optimum can be checked directly

For a fixed solid composition y, the tangent to a convex liquid at x is highest at x = y or the
nearest endpoint of the traversed interval. At the endpoints use the full crystal support calculation.
In the interior the ideal mixing terms cancel at x = y. Only the stationary maximum of a quadratic
can add a worse point. This catches crystals between two clear endpoints. When both pure differences
ΔGᵢ = G_liquid − G_solid are positive, clearing at any composition requires
Ωₛ ≥ Ω_liquid + (√ΔG₁ + √ΔG₂)². A crystal of different composition can impose a stronger condition.

For two well-mixed cells of total mass M, stock fractions a < L < U < b, time t, and mass share f of
the richer stock, let A = (L−a)/(b−a) and B = (b−U)/(b−a). Solving constant exchange gives

    k > (M/t) f(1−f) max{ln[f/(f−A)], ln[(1−f)/(1−f−B)]},    A < f < 1−B.

Including the prefactor, the first bound decreases strictly because ln(1+v) < v for v > 0. The
second increases by symmetry. They meet at f = A/(A+B). This optimizes continuous loads in the
chosen connected interval. Rounding can lose the result.

## Replay

From the project root with Python, SciPy and the dependencies of the [original replay](../REPLAY.md),
keep downloaded inputs and generated results outside the checkout. The original source hashes must match.

```sh
set -eC
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
E="$PWD/docs/lab-notebook/thermal-memory/extension"
B="$PWD/docs/delivery/BD-554"
D=$(mktemp -d "${BUILD_SSD:?}/scratch/fchem-phase.XXXXXXXX")
mkdir "$D/quarantine"
cd "$D"
python3 -IB "$E/../../pressure/intake.py" 10.1016/j.fluid.2014.01.004 10.1016/j.fluid.2019.05.020
python3 -IB -Werror "$E/phase_witness.py" --request > quarantine/request.json
python3 -IB -Werror "$B/thermal.py" quarantine/request.json
python3 -IB -Werror "$E/phase_witness.py" > quarantine/comparison.json
```

[Replay code](phase_witness.py) checks 63 archived temperatures within 10⁻⁷ K. The comparison contains
64 load scenarios, 64 pure-input stress cases and the shared-property tests. It uses the archived
compiler output and does not issue the proposed loading.
