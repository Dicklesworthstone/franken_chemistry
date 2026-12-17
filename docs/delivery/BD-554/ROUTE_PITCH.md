# Can a faster pulse distinguish diffusion from liquid penetration?

This is a synthetic test of five limiting laws at 281.15 K. It uses the [stack geometry](ROUTE_STACK.md)
and separate device IDs for the mechanism experiment. It does not open any future performance
trial's specimens. No mechanism or material property is validated by this exercise.

## Freeze the comparison

Hold charge, area, through-thickness distance, total mass and commanded work fixed. Cross 8 and
4 mm pitches with conductance ratios g = 1 and 2. Hold back two different 2 mm devices, one at
each conductance. Only synthetic input is accepted. The `pitch36-` identifiers are reserved for
this experiment. Keep these devices out of later performance claims. The identifier convention
does not guarantee independent custody or physically distinct units.

Measure seconds from the trigger. In this exercise all valves open at 5 s. Use the first time
the cumulative corrected heat reaches half the 240 s total. The [trace reader](ROUTE_TRACE.md)
subtracts the baseline and matched blank. Here require an exact start, nonnegative corrected
power, no pre-opening heat, a closed pulse, zero additive corrections, zero unresolved tail
and compatible terminal heat. A constant positive gain cancels from the half-time and remains
in the 60 s and 240 s heat intervals. Use linear power interpolation and rational bisection to
bracket the crossing to 1 ms, then widen by 0.1 s for timing readout. The recorded heat windows
use the instrument clock. A real uncertain integration origin needs a separate timing analysis.

For r = pitch / 8 mm, write t₅₀ = 5 s + A f(r,g) with one nonnegative time scale per law.
Invert the four training intervals for A and intersect them. Empty intersections rule out
the law under its assumptions. Forecast both held intervals from the same intersection.
After release test all pairs of timing bounds by cross multiplication. A collection of
individual overlaps can fail because it would require different scales for the two devices.

| Limiting law | f | Additional assumption |
|---|---:|---|
| Lateral diffusion | r² | The independently calibrated nonmelting tracer relaxes on the same time scale. |
| Capillary wetting | r² | The imaged liquid front reaches half its target distance on the same time scale. |
| Heat flow across the wall | 1/g | Effective heat capacity is fixed. |
| Partition storage | 1/(rg) | Participating wall capacity scales with partition count and dominates the external ballast. |
| Fixed delay | 1 | A pitch-independent actuator or instrument delay dominates. |

The front and tracer assumptions are explicit challenge hypotheses. Neither follows from
quadratic timing alone. Supply ordered pairs of time and fractional progress from 0 through
240 s. Bracket the first crossing of 0.5 between frames and apply the timing allowance.
A null or censored channel gives no positive evidence. Use independent calibrations of these
relationships before testing real data. Coupled transport could defeat every limiting law.

## Rehearse

Run from this directory. Each CLI call accepts one private JSON object on stdin, at most 2 MiB.
The protocol takes a `nonce`. The lock adds `training` keyed by its four assigned device IDs.
Keep the resulting commitment independently before supplying `release`, which contains the two
held records. Each record contains `opened_s`, `trace`, `front` and `tracer`. Summaries such as
the held half-time are forbidden inputs. The score replays the original lock before using the
release. This local calculator cannot witness chronology or prevent another analysis of known data.

```sh
python3 -IB -Werror test_route_pitch.py
python3 -IB -Werror route_pitch.py < protocol-request.json
python3 -IB -Werror route_pitch.py < training-request.json
python3 -IB -Werror route_pitch.py < reveal-request.json
```

A full synthetic example in Python follows.

```python
import route_pitch as pitch
import test_route_pitch as fixture
training = fixture.panel("train", "both")
lock = pitch.freeze(fixture.NONCE, training)
release = fixture.panel("held", "both")
out = pitch.score(fixture.NONCE, training, lock["commitment"], release)
print(out["heat_only"], out["compatible"], out["unresolved"])
```

The quadratic tent pulses have 120 J total heat and half-times of 69, 21 and 9 s including
opening delay. The coarsest delivers about 44.31 J in 60 s. The finest delivers all 120 J.
Heat alone gives the same forecast for diffusion and wetting. When both independent timings
coincide, the answer remains unresolved. In the partition-storage case, halving pitch doubles
the post-opening delay and doubling conductance cancels that penalty. These are consequences
of the constructed examples. The real magnitude and even direction of the effect remain open.
