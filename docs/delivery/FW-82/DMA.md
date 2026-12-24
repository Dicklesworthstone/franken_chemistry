# Can one coating meet both limits?

A soft coating might need a low storage modulus and a high loss modulus at the same frequency.
[This calculator](dma.py) finds the largest possible loss **among the spectra that also meet the storage
ceiling**. Each answer uses the same specimen, history, test mode, temperature, strain and relaxation times.

## Try it

Run from the repository root with Python 3.11 or later. The
[synthetic sweep](synthetic-dma.csv) follows the [GF-01 example](../../../data/mvc0-oracles/fchem-oracle-maxwell-wlf-gf01.toml)
at its reference temperature of 298.15 K. The oscillating strain amplitude, linear limit and reporting intervals
are illustrative. The equilibrium spring has modulus 1 MPa and a mode at 1 s contributes 9 MPa. We allow extra
modes at 0.1 and 10 s to see what else the readings permit.

Start with just the readings at 0.5 and 2 rad/s. Ask about a storage ceiling of 5.30 MPa and a loss floor of
4.70 MPa between them, at **1 rad/s**. The command takes pascals.

```sh
head -n 3 docs/delivery/FW-82/synthetic-dma.csv |
  python3 -IB docs/delivery/FW-82/dma.py - --omega 1 --tau 0.1 1 10 --target 5300000 4700000
```

| Question at 1 rad/s | What the two readings permit |
|---|---|
| Storage ≤ 5.30 MPa | Possible. Storage runs from about 5.287 to 5.713 MPa. |
| Loss ≥ 4.70 MPa | Possible. Loss runs from about 4.214 to 4.750 MPa. |
| Both together | Impossible on this grid. Under the storage ceiling the maximum loss is about 4.634 MPa. |

Try a different pair of limits. With only the outer readings, **some** spectra meet both. The last row adds
a more precise reading at 1 rad/s. Now **all** compatible spectra meet both. Storage is between 5.48 and
5.52 MPa and loss is between 4.48 and 4.52 MPa.

```sh
head -n 3 docs/delivery/FW-82/synthetic-dma.csv |
  python3 -IB docs/delivery/FW-82/dma.py - --omega 1 --tau 0.1 1 10 --target 5600000 4400000

python3 -IB docs/delivery/FW-82/dma.py docs/delivery/FW-82/synthetic-dma.csv \
  --omega 1 --tau 0.1 1 10 --target 5600000 4400000
```

## How long can the coating hold a specified modulus?

Take a small, sudden strain step at the same temperature and hold the strain fixed. The response is
the **relaxation modulus**, stress divided by that strain. The [hold calculator](hold.py) accepts the
same CSV format as the frequency calculation. Its bounds apply to all compatible nonnegative generalized
Maxwell spectra, including relaxation times absent from the example grid.

```sh
python3 -IB docs/delivery/FW-82/hold.py docs/delivery/FW-82/x05-dma.csv \
  --seconds 10 4000 20000 --floor 1250000 --tau 1 10000
```

The [three synthetic readings](x05-dma.csv) allow a concrete comparison at a 0.001 tensile strain.
The floor of 1.25 MPa corresponds to 1,250 Pa of stress. Each row in the output asks whether the floor
holds **through** the requested time. With nonnegative weights the modulus can only stay level or fall.

| Hold | Conditional answer for these readings |
|---|---|
| 10 s | All compatible spectra meet the floor. A bound from 0.1 rad/s alone gives at least 1.320766 MPa. |
| 4,000 s | Two compatible examples give about 1.169 and 1.500 MPa. One fails and the other meets the floor. |
| 20,000 s | Two examples give about 0.631 and 1.500 MPa. The ambiguity persists. |

The lower bound clears the floor through at least 13.55 s. Its expiry says nothing about when the
material would actually cross. Try `--tau 1» alone. The two long holds now say **unresolved**.
A fit that agrees with the floor cannot exclude a missing slow mode. A grid without a fit leaves
the question open too. `--tau» chooses where to seek examples and never limits the outer bounds.

Use `--seconds» for up to eight positive durations, `--floor» for a nonnegative minimum modulus in Pa
and `--tau» for one to eight positive example times in seconds. Use `--temperature» to require an exact
match in K. The same strain amplitude is used for the step. For shear the modulus and stress are shear
quantities. A reciprocal time outside the measured angular-frequency band is flagged as extrapolation.
No temperature shift, creep inversion, tack or product acceptance is inferred.

For an unresolved hold, measure the relaxation modulus at that time under the same conditions.
When two fits give opposite answers, the reported half-error limit is half their minimum separation.
A measurement with smaller absolute error cannot agree with both. Other spectra could still straddle
the floor. The limit applies only to that pair. `--json» includes the exact intervals, frequencies
supporting the bounds, step stress, input SHA-256 and each fit's spring and weights in sorted time order.
Each duration may use a different pair. Each individual fit must match **every** CSV row.

### Why an unlisted time cannot defeat the bound

Write `S» for storage, `L» for loss and `M(t)» for relaxation modulus. At one frequency `ω», set `s = ωt».
For a mode with time `τ» write `x = ωτ» and `y = t/τ». Its unit response at time `t» is `exp(−y)».
Subtracting storage and dividing by loss gives `(x + 1/x) exp(−y) − x».

* This difference in loss units is at least `−s», since `1 − exp(−y) ≤ y».
* It is at most `(1 − s²)y exp(−y)/s», since `exp(y) ≥ 1 + y²» for `y ≥ 0» by the first four
  Taylor terms. Also `1 + y² ≥ 2y». Thus `max(0, 1 − s²)/(2s)» is an upper bound.

Multiply back by positive loss. The equilibrium spring has identical storage and relaxation modulus
and zero loss. Add or integrate the inequalities with nonnegative weights of finite total mass.
Every compatible spectrum therefore obeys the following interval at every supplied frequency.

```text
S_low − s L_high  ≤  M(t)  ≤  S_high + max(0, 1 − s²) L_high / (2s)
```

Intersect the intervals and the nonnegative half-line. A lower end at the floor suffices to pass.
An upper end strictly below the floor suffices to fail. Both require a compatible example to avoid
a conclusion on an empty set. Finite examples can establish **disagreement**. The solver maximizes
a lower estimate and minimizes an upper estimate with the same 1,500-pivot budget across all durations.
For the exponentials, alternating Taylor sums at `y/128» bracket the response for `0 ≤ y < 128».
Seven outward-rounded squarings recover the requested time. For larger `y», `0 ≤ exp(−y) ≤ 2⁻¹²⁸».

### What carries over to the full X05 frequency band?

The CSV rounds outwards to whole Pa at three frequencies from the plan's §26.6 X05 example.
It uses Model A, a 1.5 MPa spring plus a 2 MPa mode at 1 s, with relative storage error `10⁻⁵»
and absolute loss error 1,000 Pa. Temperature and strain are illustrative. The short-time bound
still applies when the constraints extend over 0.1 to 100 rad/s. The numerical fits above have only
been checked at the three rows.

For the full band there is a separate counterexample. Move 0.5 or 0.9 MPa of the spring to a 10,000 s
mode to form Models B and C. Throughout the band `x ≥ 1000» for this mode. Per Pa moved, storage
changes by `1/(1+x²)» and loss by `x/(1+x²)». Both decrease there. Even the larger move changes
storage by under 1 Pa and loss by under 900 Pa. Both models therefore fit across the entire band.
At 4,000 s A and B exceed the floor while C gives about 1.203 MPa. At 20,000 s B gives about 1.068 MPa
while A still passes. The [tests](test_hold.py) check these cases against separate high-precision
calculations. These are synthetic comparisons. They establish no statistical coverage for a real coating.

## Which frequencies are worth measuring next?

Suppose the instrument offers 0.8 and 1.25 rad/s. Each new reading gives both moduli to within ±20,000 Pa.
How many such readings would bring the remaining **full width** of each range at 1 rad/s down to 50,000 Pa
or less, whatever the new values turn out to be?

```sh
head -n 3 docs/delivery/FW-82/synthetic-dma.csv |
  python3 -IB docs/delivery/FW-82/dma.py - --omega 1 --tau 0.1 1 10 \
    --resolution 50000 50000 --probe 0.8 20000 20000 --probe 1.25 20000 20000
```

| New frequencies in rad/s | Worst storage width in Pa | Worst loss width in Pa |
|---|---:|---:|
| None | 425,133.29 | 535,940.60 |
| 0.8 | 117,362.85 | 119,905.17 |
| 1.25 | 126,192.65 | 135,185.81 |
| Both | 41,782.18 | 49,152.38 |

Both are needed. Tighten the request to `--resolution 40000 40000` and even the pair can fall short.
If the instrument can instead measure directly at 1 rad/s, replace both offers with `--probe 1 20000 20000`.
That one reading suffices for the tighter request. The table rounds widths up. The comparisons use exact values.

Each `--probe` takes an in-band angular frequency and the absolute half-errors in storage and loss in Pa.
Offer one to four distinct frequencies. `--resolution` sets maximum full widths in the same order. Zero is
allowed for widths and errors. Use the same specimen and conditions throughout. Errors may vary freely
within each box. The result covers compatible readings, with no probability assigned to any one of them.

For each proposed set the solver fits two spectra to the original data. They can give the same new reading
exactly when their predictions differ by at most twice each half-error. The midpoint works for both.
Maximizing the difference at the query frequency gives the worst remaining width. Storage and loss can
have different worst cases. This procedure minimizes the number of offered readings. It says nothing
about instrument time or cost. Even a narrow interval can cross a pass threshold.

With `--json`, `resolution.choices_rad_s` gives all shortest choices. `minimum_count` is zero if the original
sweep suffices and null if all offers together can still leave too wide a range. For each channel in
`resolution.trials` inspect `lower`, `upper` and `common_readings` to see a pair that attains the width.
Those shared readings are examples of ambiguity. Never enter them as observations. After measuring, append
the actual intervals to the CSV and rerun the calculation. Check that the new data still fit the chosen grid.

## Use a sweep

Keep the CSV header and units. Give 2 to 32 readings at two or more distinct angular frequencies. Order does
not matter. Repeated readings constrain the same response. A file may contain up to 64 KiB of UTF-8.
Pass a path or use `-` to read standard input.

- Use one specimen and one state key. Include the preparation, exposure and recovery history in that identity.
  Keys start with a letter or digit and use up to 80 ASCII letters, digits, dots, underscores or hyphens.
- Use `tension` for E′ and E″ or `shear` for G′ and G″. The calculator performs no conversion between them.
- Both `dma.py` and `hold.py` require at least 100 K in every CSV row and in `--temperature`. Enter
  25 °C as 298.15 K. Check the source units even when the number passes this screen. Use the same strain
  amplitude and upper limit of the linear regime on every row, both as fractions. Establish this limit
  separately by an amplitude sweep.
- Supply angular frequency in rad/s. Convert cycles per second by multiplying by 2π before entry.
  Treat the supplied angular frequencies as fixed. Both moduli use Pa and the positive loss convention.
  Each pair of columns gives inclusive lower and upper limits. Supply bounds that can hold simultaneously.
  Using a rectangular region can admit extra spectra if errors share a calibration.
- Give one to eight distinct positive relaxation times with `--tau`, in seconds. Choose the grid before
  inspecting the result. Numbers use unsigned decimal notation with up to 13 integer and 12 fractional digits.
- `--omega` selects one angular frequency in the observed band. Optional `--temperature` must match the sweep.
  `--target` takes the maximum storage and minimum loss in Pa, in that order. Omit it for the two ranges alone.

## Read the answer

For each mode write x = ωτ. Its weight in Pa contributes x²/(1 + x²) times that weight to storage and
x/(1 + x²) times it to loss. Add a nonnegative equilibrium spring to storage. These are the generalized Maxwell
equations in Appendix E.8. The same nonnegative weights apply to every row.
The [existing rational solver](../BD-554/melt_window.py) checks the maximizing and minimizing weights against
the original bounds and checks a matching set of inequality multipliers. To assess a pair of targets it adds
the storage ceiling and maximizes loss again. The storage and loss endpoints can come from different spectra.

Add `--json` for the SHA-256 of the input bytes, rational values in strings and witnesses at each endpoint.
The weights correspond to the sorted times. A separate field gives the equilibrium spring. Check
`target.satisfying_spectra` for `none`, `some` or `all`. Equality at either limit counts as a pass.
If no spectrum meets the storage ceiling, `best_loss_under_ceiling` is null.

A completed calculation exits 0. `incompatible_on_grid` means no spectrum on this grid fits the readings.
Check the raw data, measurement limits and choice of times. Other relaxation times could fit. A refusal exits
2 with the reason and a next action. All solves, including follow-ups, share 1,500 pivots. On exhaustion the
calculator withholds the whole result.

All conclusions are **Estimated**, conditional on the stated linear model and grid. There is no confidence
level, free-time identification, temperature shift, master curve, fitted database card or admission. A material
can have a different response outside the band. A stiffness measurement alone cannot establish adhesion,
probe tack or service life. For a panel of withdrawal measurements use the [inspection calculation](INSPECTIONS.md).

The [offline research suite](../../../planning/tools/check_research_suite.py) runs the inspection, frequency
and hold tests by default. To check just the three calculators, run
`python3 -IB -Werror -m unittest discover -s docs/delivery/FW-82 -p 'test_*.py'` from the repository root.
