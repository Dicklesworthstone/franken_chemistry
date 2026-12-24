# Can the samples establish separation?

**BD-554 · fc-bd-001-w55pw · A diagnostic for the exposed Q220 traces**

The simulator can localize events between plot samples. An instrument with the
same nominal sampling times would face a different question. Could any gap curve
consistent with its readings have touched the receiver during the rest?

Use the [release calculator](release_window.py) when the speed and measurement
bounds have an independent basis. The built-in examples are synthetic. This
diagnostic reuses exposed data and adds no scores to the [forecast register](REPLAY.md).
For a synchronized two-body record, [check opening, escape and recontact through shutdown](CONTACT.md#read-a-command-through-shutdown).

## What the plotted data can settle

Use only the 201 strong-slot gap samples at half-millisecond intervals from the
[two 4.5 kPa examples](PULSE.md). Round to nanometers. For illustration grant a
uniform speed bound of 200 mm/s, absolute gap error of 500 nm including rounding
and relative timing error of 5 µs. The widened nominal uncertainty is ±1,500 nm.

| Rest from 45 to 100 ms | One mode | Two modes |
|---|---:|---:|
| Minimum in the continuous simulation | −18.704 µm | +2.727 µm |
| Allowed minimum from samples, µm | −66.8535 to −17.192 | −45.7715 to +4.227 |
| Forced separate contact intervals over the full command, at least | 4 | 1 |
| What the samples establish | Fails strict clearance | Unresolved |

The one-mode readings require contact during rest. In the two-mode case, every
rest sample is positive even at the low end of its error interval. Yet the first
**45.0–45.5 ms** interval permits a dip below zero. The indicated worst time
is about 45.235 ms. Resample that interval and bound the relative cutoff timing.
This is where the present data allow the deepest dip. Other intervals may still
need work after the first new measurement.

For a uniform interval of duration h, if every nominal sample gap **after**
subtracting the error allowance is at least m > 0, v h < 2m suffices to rule
out a touch between those samples. For the smallest sampled two-mode rest gap,
m = 1,227 nm. At the assumed 200 nm/µs speed bound the sufficient spacing would
be strictly below 12.27 µs **if new samples retained that margin**. This is a
conditional calculation. A denser readout could reveal a smaller margin.
No actual speed, calibration or instrument capability has been established.

## Try it offline

From the repository root, the example commands read only the saved plot points.
The second form prints the exact JSON input and sends it back into the reader.

```sh
D=docs/delivery/BD-554/actuation
python3 -IB -Werror "$D/release_window.py" --example one
python3 -IB -Werror "$D/release_window.py" --example two --show-input |
  python3 -IB -Werror "$D/release_window.py" -
```

For an independently prepared record, replace the last `-` with the file path.
Follow the `--show-input` schema. Declare a single specimen, state, protocol,
sign convention and sources for the speed and uncertainty bounds. Keep sensitive
payloads outside the repository. The calculator reads one record, returns a digest
and a result, and has no ingestion path to the material database.

- Times are integer µs relative to the command, strictly increasing, including
  zero and the slot end. The cutoff must be interior and need not be a sample.
  Signed gaps are integer nm, positive for separation. Keep displacement zero,
  mounting and the cutoff clock consistent across the whole record.
- `speed_mm_s` bounds the absolute relative speed of both faces over the whole
  window including timing uncertainty. One mm/s equals one nm/µs. An average
  difference between successive readings cannot establish a bound between them.
- Include calibration, spatial error and rounding in `gap_error_nm`, and timing
  relative to the true cutoff in `time_error_us`. A common uncertain zero or
  clock can couple errors. The independent widened intervals conservatively
  discard these correlations.
- The parser accepts at most 4 MiB, 100,001 samples, a 1 s slot, 10⁹ nm absolute
  gap or gap error, 10⁶ mm/s speed and a timing error up to the slot length.
  Noninteger units, missing metadata, duplicate keys, reversed time or an
  impossible combination of intervals and speed produce a typed refusal, exit 2.
  No input is silently dropped.

## How it works

For nominal samples (tᵢ, gᵢ), speed limit v and errors d and s in position
and time, let E = d + v s. At any nominal time t the tight lower and upper
envelopes of the widened constraints are

    L(t) = maxᵢ [gᵢ − E − v |t − tᵢ|]
    U(t) = minᵢ [gᵢ + E + v |t − tᵢ|].

Each envelope has speed bounded by v and, for compatible intervals, is itself
an admissible history. Thus the smallest and largest possible minima are
min L and min U over the rest. A forward and backward pass tightens every
sample interval. Insert a knot at cutoff if needed. Between consecutive
knots the lower boundary is the larger of two straight lines. If the two
tightened lower values are a and b at distance h, their intersection gives
(a + b − v h)/2. The upper boundary is concave between knots so its minimum
is attained at a knot. Integer half-nanometer comparisons decide the signs.

- `clear` requires a strictly positive lower endpoint for the whole rest.
- `nonpositive` means even the largest possible minimum is zero or negative.
  A zero gap alone does not establish positive compressive force.
- `unresolved` retains both possibilities. The output identifies a worst
  interval and its minimizing time as an exact fraction of a microsecond.

Across the **full** command, forced negative samples separated by a forced
nonnegative point require distinct compression intervals. This count is a
lower bound. One observed engagement cannot exclude a second strike between
samples. Measure force and adhesion as well. A geometric gap may still lie
within the range of a surface attraction.

[Independent tests](../test_actuation_mechanics.py) optimize a free time and
height in each rest interval, check both extrema, reject conflicting inputs and
exercise a hidden dip. These are **Estimated** conditional results with no grants.
