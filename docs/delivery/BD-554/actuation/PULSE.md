# The same 10 Hz stiffness can give one contact or four

**Estimated · BD-554 · fc-bd-001-w55pw · Q219–222 · 24 December 2026**

Both models at K = 4.5 kPa pass 1.5 mm on the first strong command. One is
still touching when the command ends and strikes three more times. The other
clears by **2.73 µm** at its closest approach after cutoff. A test of mechanical
loss at the nominal repetition frequency cannot decide release by itself.

[Explore the traces](compression.html) · [Forecast](PULSE_FORECAST.md) ·
[Full results](pulse_study.json) · [Repeated commands](TRAIN.md) · [Replay](REPLAY.md)

## Q219 · Keep the static laws fixed

Use the [free-area comparison](COMPRESSION.md), including its assumptions about
[exo-E62′](https://doi.org/10.1021/acsami.2c23026). Use the two-mass load from
[T-020](CAMPAIGN.md#stack-sizing).
We apply prescribed charge per original area. Each 100 ms slot has a 20 ms linear
rise, 5 ms plateau, 20 ms fall and 55 ms at zero. First use 75% and then 100%
of the comparison charge. Keep positions, velocities and internal variables
throughout. This is an alternating pair at ten commands per second.

For a clean pair require one connected contact per slot, a positive gap from
45 ms through the end of each slot and at least 1.5 mm receiver travel on the
strong command. Clearance is signed. Below zero, the surfaces compress each
other. The calculation assumes no attraction.

| Elastic law | Layers | Static touch, mm | Strong peak, mm | Min. gap after strong cutoff, µm | Pair |
|---|---:|---:|---:|---:|---|
| Constant split | 200 | 1.469 | 1.597 | 19.04 | Pass |
| Low resistance | 200 | 1.644 | 1.734 | 11.77 | Pass |
| High resistance | 200 | 1.376 | 1.486 | 17.04 | Miss |
| Constant split | 221 | 1.610 | 1.753 | 18.49 | Pass |
| Low resistance | 221 | 1.807 | 1.908 | 17.51 | Pass |
| High resistance | 221 | 1.510 | 1.649 | 21.88 | Pass |

These use the **same three laws** at both lengths and 24.725 cm³ per pad.
The 200-layer extrema are carried over without refitting. Under the earlier
141-layer, eight-volume neo-Hookean control with E = 19 kPa the peaks are
1.0601 and 1.6560 mm, reproducing the earlier [numerical comparison](CAMPAIGN.md#two-mass-model).
No 10 Hz pad measurement was used.

## Q220 · Hold the full complex modulus fixed at one frequency

Take the 221-layer constant split. Add relaxing axial stress to this equilibrium
law. For engineering compression e = x/H a branch carries k(e − z), evolves
as dz/dt = (e − z)/τ and produces heat k(e − z)²/τ per reference volume per
second. This is a hypothesis about large motions. Its small-signal modulus uses
the [FW-82 response](../../FW-82/dma.py). With u = 2π f τ a branch adds
k u²/(1 + u²) to storage and k u/(1 + u²) to loss.

- One branch has k = K and u = 1 at 10 Hz.
- Two branches have k = 101K/22 and 101K/220 with u = 0.1 and 10 at 10 Hz.

Both give **15 + K/2 kPa storage and K/2 kPa loss**, with K expressed in kPa.
Their unrelaxed moduli differ. This example isolates the information missing
from the single frequency. It makes no assertion that either spectrum belongs
to the reported film.

| K, kPa | Strong peak, mm¹ | Strong contacts¹ | Minimum strong rest gap, µm¹ | Pair decision¹ | Source at 95%, mJ¹ |
|---|---:|---:|---:|---|---:|
| 1.5 | 1.733 / 1.720 | 1 / 1 | +0.94 / +30.07 | Pass / pass | 7.37 / 7.70 |
| 4.5 | 1.692 / 1.659 | **4 / 1** | **−18.70 / +2.73** | **Miss / pass** | 7.85 / 8.76 |
| 12 | 1.589 / 1.518 | 1 / 1 | −21.08 / −15.24 | Miss / miss | 8.75 / 10.71 |
| 30 | 1.369 / 1.273 | 1 / 1 | −33.30 / −28.70 | Miss / miss | 9.79 / 12.59 |

¹ One branch / two branches. Costs cover **both** slots.

The 4.5 kPa one-branch case disengages at 46.065 ms in the strong slot,
then touches again at 51.297, 54.554 and 58.884 ms. The two-branch case
disengages at 44.748 ms. The largest paired peak difference is 0.096 mm and
the largest internal heat ratio is 1.93. Both fall short of the forecasts.
At 30 kPa the one-branch model remains engaged even at 200 ms, with 5.46 µm
of indentation. The first solver run treated this as an invalid endpoint.
The recorded calculation checks crossing order and carries the contact state,
counting that result as a **failed release** under the original rule.

## Q221 · The fixture can spoil release without a large change in travel

The [model](compression_pulse.py) uses a 9 g pad plus one third of the active
mass at 1,000 kg/m³, a 3 N s/m damper and the same receiver as in the static test,
with 1 g inertia and 0.1 N s/m damping. Initial clearance is 100 µm. Contact
force is 5 N times positive indentation in units of 250 µm raised to 3/2.

Make the full active mass move and the elastic pad touches twice on the strong
pulse. Reducing the original pad damping to 1 N s/m also produces two contacts.
The one-branch law at 4.5 kPa fails in both fixtures. The two-branch law at the
same K clears both pairs with minimum strong rest gaps of 9.03 and 21.18 µm.
The largest strong peak gain from reducing damping is 4.65%, below the predicted 5%.

## Q222 · What to read next

At K = 4.5 kPa, **20 Hz** separates the loss predictions by 2.276 kPa.
Even at K = 1.5 kPa it separates them by 759 Pa, above two assumed 100 Pa
half widths. At all four weights the 100 Hz point has the greatest single-channel
separation of the five frequencies tested. A second frequency can discriminate
these two spectra. Other spectra could match both observations. Also measure the
unloaded return, full contact force, charge and signed gap on the same mounting
through repeated commands. A sensor that cannot resolve a few micrometers of
clearance would leave this example unsettled.
[Check what the sampled gaps alone can establish](RELEASE_WINDOW.md).

| Work ledger, mJ over the 4.5 kPa pair | One mode | Two modes |
|---|---:|---:|
| Positive terminal work | 105.220 | 105.784 |
| Returned at terminal | 102.491 | 102.127 |
| Net into system | 2.729 | 3.657 |
| Pad damping | 1.637 | 1.600 |
| Receiver damping | 0.052 | 0.050 |
| Internal mechanical heat | 1.040 | 2.002 |
| Final stored energy | 0.00056 | 0.00510 |

For charge fraction q and thickness ratio c the electrical energy is V S q² c²/2
for reference volume V. Terminal power is V S q c² dq/dt. The source debit is
positive work less the assumed recovered fraction of the return. The difference
includes unrecovered energy outside the mechanical model. Leakage, driver losses
beyond this debit, thermal feedback and adhesive work remain open.

The [21 paired simulations](pulse_study.py) use 100 and 50 µs maximum steps with
event localization. Refinement preserved the decisions and counts. Maximum peak or
gap change was below 0.000001 mm. Absolute work residuals were below 2 × 10⁻¹² J.
A separate [fixed-step solution](../test_actuation_mechanics.py) integrates branch
stress directly and checks both 4.5 kPa contact histories at 10 µs intervals.
These are numerical checks. Q219–222 met **17/20** forecast conditions (5, 3, 4, 5).
See [Q223–225](TRAIN.md) for what happens when the next pair starts.
