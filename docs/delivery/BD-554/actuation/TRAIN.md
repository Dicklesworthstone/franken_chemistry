# The first pair can give the wrong answer

**Estimated · BD-554 · fc-bd-001-w55pw · Q223–225 · 24 December 2026**

On its first strong pulse, the two-mode pad releases **0.252 ms before cutoff**.
On its second it releases **0.023 ms after cutoff**. The peak travel changes by
only 2.2 µm. Increasing the initial gap can restore release. Increasing it further
can make the receiver bounce on approach.

[Inspect the twelve commands](compression.html) · [Forecast](TRAIN_FORECAST.md) ·
[Results](train_study.json) · [Solver](compression_pulse.py) · [Scoring](train_study.py) ·
[Replay](REPLAY.md)

## Q223 · Carry the state forward

These are the [Q220 comparison and its elastic control](PULSE.md) at the same
installed height, active volume and command. All three have the constant allocation
of [Q216](COMPRESSION.md). The two lossy hypotheses both have small-signal storage
17.25 kPa and loss 2.25 kPa at 10 Hz. The slower branch in the two-mode case has
a 159 ms relaxation time. Each slot lasts 100 ms, including 55 ms at zero charge.

At 221 layers and 24.725 cm³ per pad, keep both masses, velocities and all internal
strains through six weak–strong pairs. Require ≥1.5 mm on every strong pulse,
one connected contact per command and a positive gap over each entire rest,
including the instant the charge reaches zero.

| Two-mode pad at 100 µm starting gap | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Pair 5 | Pair 6 |
|---|---:|---:|---:|---:|---:|---:|
| Strong peak, mm | 1.6590 | 1.6612 | 1.6615 | 1.6616 | 1.6616 | 1.6616 |
| Min. strong rest gap, µm | +2.727 | −0.083 | −1.451 | −1.891 | −2.030 | −2.075 |
| Contacts in strong slot | 1 | 1 | 1 | 1 | 1 | 1 |

A negative gap indicates indentation. **The first miss corresponds to just 83 nm.**
The sign is reproducible in the model. Without comparable displacement precision,
timing, fixture compliance and surface information, a physical experiment might
leave that event unresolved. [Check a sampled trace with bounded errors](RELEASE_WINDOW.md).
The last two pairs agree to 0.05 µm in their peak
and minimum-gap metrics. This short observation cannot establish endurance.

## Q224 · More clearance can create an earlier collision

| Initial gap | Elastic pairs passed | One-mode pairs passed | Two-mode pairs passed | Worst gap during any rest | Smallest strong peak |
|---|---:|---:|---:|---:|---:|
| 100 µm | 6/6 | 0/6 | 1/6 | −18.70 µm | 1.659 mm |
| 120 µm | 6/6 | 0/6 | 6/6 | −15.16 µm | 1.639 mm |
| 150 µm | 0/6 | 0/6 | 4/6 | −9.59 µm | 1.611 mm |
| 200 µm | 0/6 | 0/6 | 0/6 | **+18.95 µm** | **1.577 mm** |

At 120 µm the two-mode pad clears all 12 slots, though its minimum clearance is
only 1.57 µm. At 150 µm the same pad misses the first two pairs before clearing
the last four. Initialization matters in both directions.

The **200 µm adverse example** passes every peak and post-cutoff clearance test.
All three solutions touch twice on every approach. In the first weak slot the
two-mode pad makes contact at 8.644 ms, separates at 10.076 ms and hits again at
10.568 ms. A release-only record would miss the problem. The one-mode law at
100 µm shows the opposite failure with repeated strikes during the rest.

The modeled source debit for 1.2 s at 95% recovery is 42.55, 47.04 and 52.14 mJ
at 100 µm, in column order. At 200 µm it is 42.63, 47.11 and 52.13 mJ.
Neither energy nor stroke alone orders the failures.

## Q225 · The same gap also costs static force

At the installed height each additional micrometer of clearance consumes a
micrometer of pad travel at a fixed load. For each target solve for the gap
where the available force margin reaches zero. Independently solve the contact
equilibrium and check the sign on both sides. The all-split calculation takes
the most resistant allowed law at the **new** target compression each time.

| Largest starting gap | 1.5 mm static touch | 8.175 N static squeeze per pad |
|---|---:|---:|
| Constant split used in all pulse tests | 225.90 µm | 246.65 µm |
| Every fitted equilibrium law | **111.59 µm** | 219.26 µm |

All sampled gaps clear the constant-split static tests. Only 100 µm clears both for
every split. None of the four clear all three dynamic histories. This finite comparison
leaves intermediate gaps, other waveforms, other material spectra and other contact
laws open. The all-split static bounds cannot be applied to the dynamic results.

**A useful next test** would record the first approach, every engagement, force,
signed gap, charge and load motion through the second strong cutoff and later
pairs on the same mounted film. Include both initial gaps of 100 and 120 µm and
the wide-gap approach control. Check the mechanical relaxation after a step and
the actual surface force on separation. The reversal here required **no attraction**
at all. Unmeasured adhesion, electrical relaxation, heat, tolerances and installed
mass can all change it. No physical drive limit is inferred.

Q223–225 met **12/15** conditions (5, 3, 4). I expected a common passing gap,
a common 10 µm buffer and a joint pass with the constant-split statics. All three
predictions missed. Across the 12 histories, halving the step cap preserved counts
and decisions. Maximum gap or peak change was below 0.000001 mm and work residuals
were below 8 × 10⁻¹² J. An [independent fixed-step test](../test_actuation_mechanics.py)
checks the first reversal, early double contact and static thresholds. All quantities
are model results. No specimen or material is certified.
