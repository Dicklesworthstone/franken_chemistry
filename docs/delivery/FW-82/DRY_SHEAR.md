# Did the shear response return after drying?

A storage reading alone can suggest a nearly complete return. Check whether **the same fraction**
of the exposure change went away in loss and at the other measured frequencies. The dry-control
strip goes through the same drying step so that a change common to both strips cancels.

## Try the synthetic measurements

Run from the repository root with Python 3.11 or later. The [CSV](dry-shear.csv) contains three
visits on each of two free strips at 33 °C. The names `reference` and `return` mark the visits
immediately before and after the shared drying step.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/dry_shear.py" "$D/dry-shear.csv" \
  --exposed strip-B --dry-control strip-A --visits initial reference return \
  --origin synthetic --support "Free strips" \
  --drying-plan "B damp and A held dry. Both then one hour dry at 306.15 K."
```

Each row below compares B with A. The exposure change and the residual at retest are relative
to their initial difference. A fraction of 0 retains the whole exposure change. A fraction of
1 brings the difference back to its initial value.

| Frequency | Channel | Exposure change (MPa) | Residual (MPa) | Fraction back toward baseline |
|---|---|---:|---:|---:|
| 1 Hz | Storage | −1 | [−1/20, 1/20] | [19/20, 1] |
| 1 Hz | Loss | 1/2 | [3/10, 7/20] | [3/10, 2/5] |
| 2 Hz | Storage | −3/5 | [−3/20, −1/20] | [3/4, 11/12] |
| 2 Hz | Loss | 1/5 | [0, 1/10] | [1/2, 1] |

**No common fraction fits.** At 1 Hz, storage allows 95–100% return, loss only 30–40%.
Recheck those two readings and their dry controls first. Even the closest compromise,
23/30, puts both predicted differences 11/60 MPa below the retest intervals. The gap
quantifies disagreement with this particular description. The reader leaves every interval intact.

## Compare pull-offs at the same visits

The [paired pull-off example](PAIRED_TACK.md) uses two supported films made alongside the
free strips. Include its four withdrawals on the same command.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/dry_shear.py" "$D/dry-shear.csv" \
  --exposed strip-B --dry-control strip-A --visits initial reference return \
  --origin synthetic --support "Free strips" \
  --drying-plan "B damp and A held dry. Both then one hour dry at 306.15 K." \
  --exposed-pulls film-B "$D/humid-reference.tack" "$D/humid-return.tack" \
  --dry-pulls film-A "$D/paired-reference.tack" "$D/paired-return.tack" \
  --matched-by "A and B films cast with the respective strips. Same exposures." \
  --shared-calibration "One punch, sensor and common calibration."
```

The work change on film B exceeds that on film A by 114/2525 to 119/150 J/m². Both
peak stresses change by the same amount. Neither result enters the shear fit.
The comparison requires the last two visit labels, origin, test temperature and film
thickness to agree with the strip measurements. Give four distinct specimens across
the two tests. Confirm the pairing and common calibration from the experiment.

## Use your own strips

* Supply one CSV with the [instrument columns](instrument-shear.csv) in the same order.
  Give the exposed and dry specimen keys and the three state keys in time order.
  Use the same state keys for the visits on each arm. Describe the support, prior
  histories, and the drying conditions and duration. Use `--origin instrument` for
  declared measurements.
* Measure shear on both strips at all three visits. Match the frequency set in Hz,
  temperature in °C, dimensions in mm, strain and linear limit in percent. Record
  simultaneous lower and upper bounds for both moduli in MPa. Repeated readings at
  the same frequency constrain the same value. The reader intersects their bounds.
  A single measured frequency works. The calculation never interpolates.
* Supply 1 through 32 readings per strip per visit, up to 64 KiB for the CSV.
  With the optional pulls the four `.tack` files have a separate combined limit of 1 MiB.
  Use `-` for at most one input. A missing visit, a changed method, or contradictory
  repeats produce a refusal. A valid panel with incompatible fractions gives the
  conflicting readings.
* Add `--json` for exact fractions. The three entries of each reading array follow
  `visits` in order. `common_fraction` is null for incompatible data. Each of the
  `witnesses` gives six allowed readings for each row at an endpoint of the best
  interval. For a conflict, compare `target_contrast_MPa` with the actual retest
  difference. The signed residual is `retest_gap_MPa`.

## How the check works

For one frequency and channel, subtract dry from exposed at each visit. Call the three
resulting intervals B (baseline), W (after exposure) and D (retest). For a fraction r
between 0 and 1 the predicted difference is `(1 − r) W + r B`. It meets D exactly when

```text
(1 − r) W.low  + r B.low  ≤ D.high
(1 − r) W.high + r B.high ≥ D.low
```

Intersect both conditions across all rows. This uses a single baseline in the calculation.
It remains meaningful when W and B overlap. If one fixed difference can explain all three
visits on every row, there may be no exposure effect to recover from.

When the conditions conflict, ask how far the predicted differences must miss their retest
intervals in the worst row. Each violation is a line in r. The smallest possible maximum
is bounded below by the minimum of any one line on [0, 1] and by any weighted average
of a rising and a falling line that cancels their slopes. The strongest such bound and
a matching set of readings give the exact gap. In the example the limiting lines are
`19/20 − r` and `r/2 − 1/5`. Weights 1/3 and 2/3 give 11/60 for every r.
At 23/30 both lines attain it.

The result is conditional on the declared histories and on all combinations within the
measurement bounds being possible. Correlated errors can make some reconstructed readings
unattainable. No viscoelastic spectrum is assumed. These checks establish neither water
removal nor a chemical mechanism. Measure retained moisture separately and repeat with
independent specimens. See [§39.6–8](../../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md)
for the other assays. The product verdict remains indeterminate.
