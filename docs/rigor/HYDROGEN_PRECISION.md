# Checking the proposed hydrogen precision study

**Estimated · BD-554 · `fc-bd-001-v4llz` · dry design.** The original 6.70 Å prediction missed by
−38.131 K Å⁶ against an absolute limit of 30. That result stands. The
[proposal](../delivery/BD-554/origin/diagnostics/H2.exterior-precision.json) contains 18 predictions and
three previously exposed points. This [checker](../delivery/BD-554/origin/exterior_precision_check.py)
can replay old controls or read a complete ledger. It has no solver, continuation or output-file option.
There are no new triple-zeta measurements here.

## Replay without new energies

```sh
P=docs/delivery/BD-554/origin
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
rch exec -- python3 -IB -Werror "$P/exterior_precision_check.py"
rch exec -- python3 -IB -Werror "$P/test_exterior_precision_check.py" -v
rch exec -- python3 -IB -Werror "$P/exterior_precision_run.py"
rch exec -- python3 -IB -Werror "$P/test_exterior_precision_run.py" -v
```

The first command emits the proposed order, profile, thresholds and forecasts. It also recovers all 21
available double-zeta (DZ) controls and the three older triple-zeta (TZ) pivots by differencing energies
inside each fragment before the counterpoise subtraction. In the archived controls the maximum difference
from the earlier order of subtraction was 3.11 × 10⁻¹⁵ K for DZ and 2.78 × 10⁻¹⁶ K for the three pivot
differences. The tests construct **synthetic** states in memory to exercise the separate ledger path.
Neither the replay nor the fixtures can answer the pending physical question.

The [runner](../delivery/BD-554/origin/exterior_precision_run.py) with no arguments checks the exact
schedule and all 180 fragment geometries without loading PySCF. The [tests](../delivery/BD-554/origin/test_exterior_precision_run.py)
reconstruct the coordinates from the orientation angles. They also check the treatment of prior time,
repeated options and thread limits. None of these four commands starts the calculation.

The execution path requires a fresh directory, the schedule digest and the cumulative time already spent.
It has no resume mode. It uses PySCF 2.15.0, one worker, one OpenMP thread and five BLAS threads.
Each fragment records the coordinates and labels passed to the solver. The independent residual uses
[all four electron labels](../delivery/BD-554/origin/spin_pairs.py) without folding the spin populations.
For a like-spin term it stores one ordering of the spectator pair. Both summed orbital labels still run
over the entire basis. [Separate tests](../delivery/BD-554/origin/test_spin_pairs.py) compare the action
with direct contractions, including nonsymmetric coefficient matrices.

| Identity | SHA-256 |
| --- | --- |
| Proposal recorded in Bead comments 2095–2097 | `c4e7e8f0f6ff36d9b1c3baa0d22de0453aaea26500c8667fa5d27c4d040e9c2a` |
| Expanded schedule and scoring parameters | `29f18294153fde21f1b60f76aeae64b691b5745711455f087a01ac410eafaff0` |
| Original exterior score | `16c4f7aae3d8512f6a9773c1d6559eabe88b1d937cf6edcf431221c8420d5f0c` |

## Reading a ledger

If a separately authorized investigation provides all the evidence, use the independently recorded digest.

```sh
rch exec -- python3 -IB -Werror "$P/exterior_precision_check.py" \
  --ledger "${RECEIPT:?}" --sha256 "${RECEIPT_SHA256:?}"
```

The UTF-8 JSON receipt is limited to 2 MiB and follows the existing exterior ledger format, with fixed fields.
The schedule digest identifies the JSON bytes of `plan` as encoded by `tilt.encode`. The file digest covers
the exact supplied bytes. They cannot establish provenance, execution, independent custody or host limits.

* Use schema `fchem.h2.exterior-precision-ledger.v1`, `input_kind` of `synthetic` or `unverified`, `lock`
  equal to the proposal digest and `schedule_sha256` equal to the expanded digest. The other header fields
  are `colour="Estimated"`, `admitted=false`, `grants=[]`, `numerical_only=true`, `post_reveal=true`,
  `writes_to_chemdb=false`, `pyscf`, `workers`, `blas_threads`, `prior_charge_s`, `elapsed_s` and `rows`.
* Each row has `job` as [mode, zero-based pose index, distance in Å], `wall_s`, cumulative `peak_MiB` and
  `hartree` as three fragments. Process 4.55 Å first for poses 2, 5 and 8, then 3.64 and 7.70 Å for all
  nine poses in order. The pose numbers in this paragraph and the output are one-based. Each geometry uses
  `dz`, `tz`, followed on poses 2, 5 and 8 by `dz_tight`, `tight`. This gives 60 jobs and 180 fragments.
* Each fragment carries `electrons`, `orbitals`, `calls`, `reference`, `residual`, `independent`, `energies`
  in RHF, CCSD, CCSD(T), FCI order and `atoms_A` as four [label, x, y, z] rows. The first fragment has
  two H then two ghost-H, the second the reverse, and the dimer four H. For tight jobs exchange the two
  molecular blocks with their labels and rotate (x, y, z) to (z, x, y). The checker compares reported
  coordinates with the prescribed geometry to 5 × 10⁻¹² Å per component. An old ledger lacks this evidence.
  The primary residual must meet the solver tolerance for that job. Only the independently recomputed
  residual may reach 1.05 times the tolerance. Failure on any fragment withholds both radius groups.
* One worker and five BLAS threads are specified. The peak must remain below 13,000 MiB. The timing check
  charges the 20 s startup and 100 s dispatch reserve separately from solver elapsed time and nonnegative
  whole seconds of prior charges, including any earlier attempt. Their sum must be below 1,600 s. Report
  excess overhead as prior charges rounded up. The runner requires prior charges below 1,300 s.
  Prior charges plus solver elapsed time must stay below 1,480 s. No geometry can start at or after
  1,380 s on that same clock. The ledger gives durations but no start times. With a single worker,
  subtracting the last job's duration from the total elapsed time bounds how late it could have started.
  The checker adds prior charges to that bound and withholds a score if it reaches 1,380 s. It also rejects
  durations whose sum exceeds elapsed time, summing the parsed durations exactly to avoid a rounding error
  at the boundary. Monitor actual wall time, resident memory and CPU use separately.
  Nothing here authorizes a retry or a chained campaign.

## Interpreting the result

Exit 2 carries a typed refusal for malformed, incomplete, misidentified or over-budget evidence. Exit 0
means a report is available. Inspect `usable`, `passed` and `input_kind`. Failure of any numerical control
withholds both groups, returns `passed=null` and reports the failed controls. A usable group can still fail.

The difference D is the FCI minus CCSD(T) correction in TZ minus that in DZ, after subtracting both ghost
fragments at each level. The sign floor is the largest of 20 µK, twice the maximum paired repeat change in D
and eight times the largest monomer or symmetry discrepancy. Individual signs at or inside that floor stay
unresolved. Only a resolved negative weighted mean clears the group sign test.

At **each** new distance require unweighted mean absolute error (MAE) at most half the zero forecast’s MAE,
scaled MAE at most 45, scaled maximum absolute error at most 100 and absolute scaled weighted mean error at
most 30 K Å⁶. Scale by distance to the sixth power and use prediction minus observation. At 3.64 Å also
require strictly lower MAE than direct linear interpolation. Keep the 7.70 Å comparison against the frozen
6.70 Å coefficient. Neither group may compensate for the other.

The 4.55 Å repeats enter neither new score. Report each change from the older center against 1 mK and
separately whether the uncertainty intervals overlap. The conditional 6.70 Å calculation moves each shared
pivot once across its three twists. It uses the new sign floor on those pivots, keeps 1 mK on the original
3.32 Å inputs and retains the earlier floor on the 6.70 Å values. The alternative angular range covers the
15 archived vertices. This is a sensitivity calculation. The original score, both failed phase screens and
the limits on gas and materials claims are unchanged.
