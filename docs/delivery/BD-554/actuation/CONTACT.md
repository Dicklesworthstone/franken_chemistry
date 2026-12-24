# A pad can stop pushing and still be attached

[Decisions](README.md) · [Workbench](workbench.html) · [Inputs and score register](REPLAY.md)

**Estimated, conditional on explicit contact and material laws.** The observations below are numerical.
The pad is the independent electrical reference of [D-003](CAMPAIGN.md#load-paths).
[Q28](pad.json) and [the later shear studies](POLAR.md) couple this contact model directly to a polar
director. The elbow has a separate load path. I would keep all three fixtures separate until a
measured constitutive law joins them.

## T-015 · tell compression, attraction and escape apart

A prescribed charge Q pulls a 9 g pad toward a 1 g receiver with force Q²/(2εA). Each body has
a return spring, 355.556 and 829.231 N/m respectively. The load has 0.1 N s/m damping. The pad
has 1 or 2 N s/m. Initially the gap g is 100 µm. For positions x and y, let δ = x − y − g.
Compression uses 5 N × (max(δ,0)/250 µm)³ᐟ². For a cohesive range w let s = clip(1+δ/w,0,1).
The potential is −W s²(3−2s). On opening at speed v an additional tensile force of magnitude
6s(1−s)Lv/[w(v+v₀)] dissipates energy. Here v₀ = 1 mm/s. [Equations](contact.py)

The effective 20 µm range could stand for deforming surface features in a lumped model. It is
not a molecular interaction distance. W = 0.5 µJ over 10 mm² corresponds to 50 mJ/m². The
range and area are independent hypotheses. Holding W fixed while decreasing the range raises
the peak force. No rate law, contact area, persistence or effective range is known for a real pad.

**What to record** on each pulse, starting from the previous pulse's actual ending state

- Force and displacement of each body, gap relative to the effective interaction range and real area.
- Time of every compressive engagement, departure and exit from the attractive range. Check the entire
  interval after cutoff and the initial state of the next pulse. A force crossing alone is ambiguous.
- Actual charge, current, voltage and temperature on the same clock. Report gross input, returned energy,
  storage change, receiver work, damping and opening loss. A second touch has no acoustic calibration here.

### Read a command through shutdown

[contact_trace.py](contact_trace.py) follows one mounting through the last command, drive removal and idle.
It reads a local file or standard input. These two examples rerun the final three slots of the
[Q51 and Q52 models](POLAR.md) with NumPy and SciPy. The reader itself uses the Python standard library.

```sh
D=docs/delivery/BD-554/actuation
python3 -IB -Werror "$D/contact_trace.py" --example biased
python3 -IB -Werror "$D/contact_trace.py" --example neutral --show-input |
  python3 -IB -Werror "$D/contact_trace.py" -
```

On the biased example there is a confirmed opening by **60.5 ms**. Compressive force has fallen below
the 1 mN floor, yet the gap is still inside the assumed 20 µm interaction range. Full escape is visible
by 61.5 ms. A new compression is visible by **109.5 ms**, after the shutdown request at 100 ms and
before the rail reaches zero at 120 ms. Compression persists into idle. The neutral example has a
minimum idle gap between 167.0355 and 245.759 µm. The mountings differ. This comparison cannot
isolate the effect of the waveform. All results are **Estimated** under illustrative error budgets.

For your own record start with the exported input. Set `source` to `external` and supply positive
simultaneous absolute bounds in the indicated units. Keep sensitive records outside the repository.

- Use one aligned clock and one zero. Both positions increase toward the receiver. The open gap is
  `mount_nm + receiver_nm - pad_nm`. The reader checks this against an independent gap signal with the
  **same** mounting offset at every time. Bound relative speed independently. Keep the true command end,
  shutdown request and zero-rail boundary as samples. The last two may coincide. Bound timing error
  relative to these marks and include the effects of timing on other channels in their respective errors.
- Mark signed force positive in compression. Use `compressive_only` for a channel missing the attractive
  component, as in both examples. Give the detectable force floor and the range of possible outer
  interaction distances in nm. A zero force reading alone establishes neither departure nor escape.
- Supply the endpoint velocity independently in µm/s. Bound receiver mass in mg and linear stiffness
  in mN/m. The energy limit applies to ½(ky² + mv²) relative to the unloaded receiver. Equivalent free
  amplitude is √(y² + mv²/k). Continuing contact can supply more energy after this sample.
  Terminal charge in nC can persist at zero rail voltage. It does not measure trapped charge directly.

The [gap calculation](RELEASE_WINDOW.md) uses the full trace to tighten each sample interval. Between
adjacent readings the highest feasible gap is the lesser of the two upward speed cones. The lowest
is the greater of the downward cones. `forced_us` gives the intervals where even the highest gap is
negative. `possible_us` gives those where the lowest is negative. Endpoints are exact fractions of µs.
Use the interiors for strict compression. Several forced intervals may belong to one engagement.
The separate hit count requires a confirmed positive opening between witnesses. A null witness
means the samples did not establish that event. It cannot rule out a missed event.

These examples exercise the reader for `fc-bd-001-gzynv`. Physical conclusions still require a fresh
and a withheld sequence on the same mounting, with bare and adhesive controls at several rates, dwells
and ages. Record thermal drift and wear alongside the normal history.

### Why one withdrawal curve is insufficient

At fixed speed the entire tensile curve depends on W and L through **W + L v/(v+v₀)**.
Take two synthetic laws in µJ, A = (0.50, 0.50) and B = (0.25, 1.00). In [Q21](tack.json)
the native FrankenChemistry tool integrated [six authored traces](pulls.json) at 40 intervals each.

| Speed in mm/s | A continuous work in µJ | B continuous work in µJ |
|---:|---:|---:|
| 0.25 | 0.600 | 0.450 |
| 0.50, withheld arithmetic check | 0.667 | 0.583 |
| 1 | 0.750 | 0.750 |
| 4 | 0.900 | 1.050 |

At 1 mm/s the traces are identical at **every** position. The peak is 5,625 Pa and the
piecewise-linear integral is exactly 4797/64000 J/m². For this quadratic only, the sampling
factor is 1−1/1600. Product admission was refused with `FCHEM-GYM-THRESHOLD-UNSET`.

Two rates still leave a free speed scale. At the outer two speeds A matches (0.26, 0.68, 0.25)
and B matches (0.37, 1.36, 4), where the third entry is v₀ in mm/s. Both alternatives reverse
the predicted existence of a static well at 20 µm. Their middle predictions are 0.804 and
0.642 µJ. With all three speeds and independent ±1% errors, [interval inversion](tack.py)
places W in 0.463–0.528 µJ and 0.218–0.277 µJ respectively. At ±2% the conservative interval
for B becomes inconclusive. This procedure presupposes the shape and fixed area. Use the
withheld speed, both directions, several dwells and an independent gap measurement to challenge them.

### A threshold for permanent capture in the passive model

With the source off, minimize spring energy over common displacement at fixed x−y.
The effective stiffness is K = KₚKₗ/(Kₚ+Kₗ). In the attractive range the reduced potential is

    U(s) = K(g−w+ws)²/2 − W s²(3−2s)
    Wcrit = K w (√g + √(g−w))² / 6

The second formula follows by minimizing K w (g−w+ws)/[6s(1−s)] for 0 < s < 1.
Above Wcrit a maximum separates the free and attached minima. Every escape must go over that
maximum, even in the full two-coordinate system. Compare the actual total energy, including both
kinetic terms, with this barrier. Dissipation cannot increase it. At or above the barrier a trajectory
is needed. Degeneracy or unresolved numerical clearance does not admit a classification.

[Q15–16](challenge.json) give Wcrit = 0.29770 µJ. Law A has a saddle at 827.04 nJ and an attached
minimum at 698.71 nJ. With 75 and 100 µC pulses separated by 100 ms, the original 20 ms rise,
5 ms plateau and 20 ms fall leave the system 123 or 128 nJ below the saddle on the attached side
at the two damping settings. With the same W but L = 0 the lightly damped case ends on the
outside. The existence of a well does not establish capture. Thermal fluctuations, aging, externally
applied work, charge trapping and evolving contact area fall outside this argument.

I expected stronger secondary compression from A. At 1 N s/m the main peak barely changes from
1.847 to 1.848 mm, while the late peak falls from 53.61 to 21.36 mN. At 2 N s/m I also expected B
to be clear at 100 ms. It was still inside. Continuing with zero charge to 500 ms in [Q22](dwell.json)
puts the final exit at **209.049 ms after the second onset**, 164.049 ms after cutoff. Two integrators
agree. B's final energy is below the 796.33 nJ required to get back to the edge. A stays inside.
Reducing only B's loss to 0.75 µJ moves its last exit to 167.94 ms.

### The control fix and the chemical counterexample

[Q29](shoulder.json) reuses the [new command](CAMPAIGN.md#release).
Instead of holding at peak, reduce charge to 7/8 over 7.5 ms and finish at the original 45 ms.
The scaled hold has equal ∫Q² dt. Its timing stays the same as the original hold. Both pulses
are run continuously, so the first pulse can alter the initial clearance of the second.

| Surface | Discharge | Second peak, mm | Peak compression after cutoff, mN | New engagements after cutoff | Inside range at 100 ms |
|---|---|---:|---:|---:|---|
| Bare | Hold | 1.847 | 53.61 | 1 | No |
| Bare | Two-stage | 1.758 | 0 | 0 | No |
| Bare | Scaled hold | 1.785 | 50.14 | 1 | No |
| A | Hold | 1.848 | 21.36 | 2 | Yes |
| A | Two-stage | 1.773 | 3.94 | 1 | Yes |
| A | Scaled hold | 1.787 | 115.89 | 2 | No |
| B | Hold | 1.860 | 254.83 | 1 | No |
| B | Two-stage | 1.771 | 4.57 | 2 | Yes |
| B | Scaled hold | 1.798 | 250.19 | 1 | No |

I missed both the late compression on A and the delayed exit on B. The bare two-stage command
clears by 22.25 µm, reproducing the independent reference. Both adhesive laws are already inside
range after pulse one. At 2 N s/m there is no post-cutoff compression with the two-stage command
for either adhesive law. Both remain inside at 100 ms. Lowering the range to 10 µm can even give B
a stable attached state. The most useful comparison now is a matched surface and drive test with a
direct gap readout, including both pulses. A smaller force peak and a successful reset are separate goals.

## T-003, T-012, T-017 · what has to carry 176.58 N?

A horizontal arm with a 2 kg load at 0.30 m and uniform 0.8 kg forearm needs 7.0632 N m.
A 40 mm radius converts that into 176.58 N. A 90° lift against gravity from vertical down
costs at least 7.0632 J in this geometry. Insisting on the final torque over that entire travel
costs 11.095 J. A catch does neither job. Picking up, parking, steering and setting down need
separate force histories, including a safe means of taking the load back.

### Force from a shorted polarized sheet

Consider a uniform unscreened residual charge σ at depth d inside a dielectric of thickness t,
relative permittivity εᵣ, under an air gap g to the opposite shorted conductor. The normal field
at that conductor is σ/ε₀ times (t−d)/(t+εᵣg). For a periodic charge pattern of wavenumber k
the multiplier from the two Laplace solutions is

    [sinh(k(t−d))/sinh(kt)] / [cosh(kg) + εᵣ coth(kt) sinh(kg)].

[Q25](clutch.py) sums squared amplitudes using the odd harmonics of alternating stripes.
It checks the uniform limit, truncation and an independent finite-volume solution.
For t = 5 µm, εᵣ = 10, σ = 1 mC/m² RMS and a constant friction factor of 0.3, the comparison gives

| Pattern | Gap, µm | Equivalent shear, kPa | Ideal area at full arm force, cm² |
|---|---:|---:|---:|
| Uniform at surface | 0.250 | 7.53 | 235 |
| Uniform at half-depth | 0.250 | 1.88 | 938 |
| 2 µm pitch | 0.250 | 0.137 | 12,844 |
| 20 µm pitch | 0.250 | 4.13 | 428 |
| 20 µm pitch | 0.125 | 7.14 | 247 |

The chosen dry overlap below has just 4 cm². Its required mean traction of 441 kPa dwarfs
this residual-charge illustration. Measure the remaining charge and gap distribution after
shorting. Intrinsic polarization, surface source, pressure, friction capacity and actual
transferred shear are five different quantities. Compare against [a published ionoelastomer
clutch](https://advanced.onlinelibrary.wiley.com/doi/10.1002/adma.202304455) on its own operating
conditions. Strong roughness dependence makes blanket transfer of a headline stress unreliable.

### What even a fully engaged overlap loses

[Q4](hold.py) takes equal axial rigidities of 7,129 N, a 20 × 20 mm fully bonded overlap,
a separate 200 N/mm series member, and a 2° angular limit. A linear interface has instantaneous
shear-lag parameter z = 1.6, a relaxed stiffness fraction 0.5 and 10 s relaxation time. Under
constant load the elastic end slip is TL/(2EA) times coth(z)/z. The edge shear factor is z coth(z).
Substituting the transformed standard-linear-solid stiffness into both expressions produces
the mode sum. A separate conservative spatial grid checks the result.

| Elapsed | End slip | Total travel | Edge shear | Remaining allowance |
|---|---:|---:|---:|---:|
| 0 s | 0.1680 mm | 1.2986 mm | 0.766 MPa | 97.7 µm |
| 60 s | 0.2650 mm | 1.3955 mm | 0.616 MPa | 0.7205 µm |
| 600 s | 0.2698 mm | 1.4004 mm | 0.615 MPa | −4.12 µm |

I expected a miss at 60 s. The first crossing is 63.21 s. The 1,024-interval, 1,024-step
calculation leaves 0.7206 µm at 60 s. Unmeasured creep, tolerances, shear strength and peel could
erase that margin. The calculation presupposes traction everywhere. It supplies no evidence that
the residual field above can provide it. If force instead tracks q² and q decays exponentially,
retaining 90% over 60 s requires a charge time constant ≥1,138.95 s. Erasing to 5% of the held
force in 50 ms requires ≤33.38 ms. That ratio of 34,120 demands different electrical states or
a separate mechanism.

**Watch both faces.** H-004 and H-007 assume signed relief hᵢ = 4−323 Nᵢ/(EA) µm. Equal slopes
cancel load partition in h₁+h₂ only if the heights can pass through zero and reverse. With exact
7,129.4175 N rigidity the cancellation is tuned to this very load. With the rounded value above
it leaves −0.00047 µm. Clipping negative heights at zero can leave 4 µm. Even with the right signed
sum the prior fixed-separation example retains a 0.867 µm gap. Measure normal approach separately.

For the H-008 witness, use *two* adjacent tracks with complex readouts h₁ ± i h₂ exp(iφ).
Their average recovers h₁ if both see the same drift φ and local heights. At 90/10 force partition
and 5% pitch drift, the single-track error is 21.83 N. With independent ±0.1 µm component errors
the paired worst case is 2.21 N. A 2% pitch mismatch raises that to 6.33 N. A 0.25 µm common
height shift raises it to 7.73 N. At the balanced zero of h₂, phase is unobservable. Blind the
inversion to independent force readings and compare registered, offset, one-sided and smooth
samples at the same normal load, humidity and dwell. [Q15 witness results](challenge.json)

## T-016 · a deadline for giving the load back

Use the [campaign transfer model](CAMPAIGN.md#handoff).
Only a 10 N **shortfall** in preloaded support is left to transfer at 40 mm, hence 0.4 N m.
The small-angle joint has I = 0.204 kg m², stiffness 160 N m/rad and damping ratio 0.2.
The equilibrium offset is 0.14324°. Take 0.2° peak as an illustrative limit. The separate 2°
criterion above is for static hold. [Q19 calculation](handoff.py) · [Q20 calculation](taper.py)

| Fraction of that shortfall still carried by the restraint | Peak deflection |
|---|---:|
| Drops instantly to zero | 0.21867° |
| Single exponential leaving 5% at 50 ms | 0.21074° |
| Any nonnegative mixture of exponentials leaving at most 5% at 50 ms | ≥0.20554° in the numerical bound |
| Linear decline to zero over 50 ms | 0.21268° |
| Best monotone complete handoff by 50 ms, instantaneous steps allowed | 0.20101° |
| Linear decline to zero over 150 ms | 0.17574° |
| Finite charge ramps ending at 50 ms | 0.20256° |
| Finite charge ramps leaving 4.8% at 50 ms and zero at 100 ms | 0.19708° |

**Why positive relaxation spectra fail here.** Let S be the normalized step response and h = S′.
For a single exponential use z = exp(−rate × 50 ms). At t = 120 ms the normalized response is

    y(z) = S(t) − ∫₀ᵗ h(u) z^((t−u)/50 ms) du.

h changes sign at about 114.49 ms. For each cell in z use the right edge in the positive lobe and
the left edge in the negative lobe to get a lower bound. Put one affine function a−bz, b ≥ 0,
below all these cells. A positive mixture with weights summing to one and mean z ≤ 0.05 then has
response ≥ a−0.05 b at the **same time**, even if component peaks differ. With 16,384 cells the
estimate is 0.205538°. With 65,536 it is 0.205548°. The integral and numerical support use ordinary
floating point. The argument covers an instantaneous step and a constant residual as limiting cases.
It excludes sign-changing inputs, changing feedback and changing stiffness. If a nonnegative
exponential mixture describes charge, squaring it still gives a positive mixture of exponentials.

**A wider class can still miss.** Every monotone load transfer completed by T is an average of
steps delayed within [0,T]. Choose t after the first maximum with S(t) = S(t−T). Every intermediate
step has at least that value. Split the transfer between the endpoints so their derivatives cancel
at t. The first peak of that two-step response attains the bound. Subsequent extrema decay, and
before the second step the partial response is smaller. At T = 50 ms the initial fraction is
0.54966. I predicted a pass. Even this ideal case needs about 51.48 ms or a smaller shortfall.

**Leaving a controlled tail is a different requirement.** In the synthetic q² illustration, ramp
normalized charge to √0.48 over 0–2 ms, to √0.048 over 47–49 ms, and to zero over 98–100 ms.
Compare with the variant that finishes by 50 ms. The independent [FrankenSim arm runs](arm.json)
at 8 and 16 samples/ms bracket the decision on the same sides. The fine grid differs by at most
0.000000542° from the continuous angular histories. The joint receives a prescribed torque.
Neither a clutch's electrical capacity nor its friction law guarantees that torque trajectory.

The nominal pass allows just **0.148 N** more shortfall, or 1.48 µm at 100 N/mm. The 60 s lap
model adds 96.99 µm of end slip. If that appears uncompensated on a 100 N/mm line, the 9.70 N
error overwhelms the margin. A practical study should independently measure transferred force and
deformation before detachment, qualify maximum residual at both deadlines, and compare against
simply reducing the initial shortfall or taking longer. This is a supported test requirement.
Nothing in the simulation establishes a safe unattended hold.

## Test both directions of transfer

**Playing the 100 ms release backwards misses the halfway deadline.** In the model
the release leaves 4.8% on the outgoing support at 50 ms. Reversal leaves **95.2%**.
It can satisfy the angle criterion while missing the force requirement.

For pickup, try a different charge history. In the model, raise normalized charge
from zero to √0.52 over 0–4 ms, to √0.952 over 47–49 ms and to one over 98–100 ms.
Hold between ramps. The receiving share is q² for pickup and 1−q² for release.
The maximum normalized charge rate on pickup is 180.28/s versus 236.87/s on release.
Each leg starts from its own supported equilibrium. The signed angles below are
changes from those equilibria for a 10 N shortfall at 40 mm.

| Assumed load exchange | Out | Back | Fraction still outgoing at 50 ms, out / back |
|---|---:|---:|---:|
| Finish by 50 ms and reverse | +0.20256° | −0.20283° | 0 / 0 |
| Finish by 100 ms and reverse | +0.19708° | −0.19978° | 0.048 / 0.952 |
| Separate 100 ms return | +0.19708° | −0.19804° | 0.048 / 0.048 |

All three end with zero outgoing share by 100 ms. The last pair leaves only
**0.09875 N** of angular margin in the limiting direction. The example 0.1 µm
quadrature uncertainty alone overwhelms it. With 60 s of uncompensated lap creep
the nominal shortfall grows to 19.70 N and the original 100 ms release reaches
0.38822°. At 30 mm, the 200 N/mm strap alone takes 1.1772 mm against 1.0472 mm
allowed. Even a perfect overlap cannot recover the difference.

### Use the measurements

[overlap.py](overlap.py) reads a JSON file or `-`. Export one of its synthetic cases
to see the fields. All results are **Estimated**. The angular response uses the Q19
oscillator and Q20 integration. A separate test integrates the equations of motion
directly for the six combinations above. Neither calculation supplies the needed
shear force or measures a real load exchange.

```sh
D=docs/delivery/BD-554/actuation
python3 -IB "$D/overlap.py" --example long
python3 -IB "$D/overlap.py" --example short
python3 -IB "$D/overlap.py" --example balanced
python3 -IB "$D/overlap.py" --example creep
python3 -IB "$D/overlap.py" --example paired --show-input | python3 -IB "$D/overlap.py" -
```

Use `external` with simultaneous positive-width integer intervals. State specimen,
temperature, humidity, normal load, mounting, protocol and uncertainty sources.
Use a fixed torque, equal bar axial rigidities EA, and a separate linear strap.
Take all signed end slips in one frame and set `steering` to 1 or −1. Subtract
the unladen value at each edge. For equal bars, their axial forces sum to the
applied force T at every section. Averaging the two end-to-end paths therefore
gives overlap travel TL/(2EA) plus the mean of the two relative slips. The reader
checks a measured span against this sum and adds only the separate strap.
Use `null` when the span is unavailable. The two loaded states alone cannot
exclude an intermediate excursion.

For a load witness, supply the two complex quadratures in pm as [real, imaginary].
Use a signed height baseline, positive slope magnitude in pm/N, independently
measured swelling and signed mismatch in millionths of a pitch. With
Z₊ = h₁ + i h₂ exp(iφ) and Z₋ = h₁ − i h₂ exp(iφ + 2πiδ), set
S = (Z₊ + Z₋)/2 and H = (Z₊ − Z₋)/2. Then

```text
h₁ = S + i tan(πδ) H.
```

The imaginary part must include zero. Subtract common swelling before converting
height to force. At half a pitch the inverse is singular. When H can be zero,
phase is unresolved even if h₁ is well determined. The cell reading enters only
after this inference. Check the inferred force against a blind cell and repeat
under pitch offsets and reverse steering. The additional margin with track error
asks what would happen if the full observed discrepancy could recur at transfer.
It is conditional on that error bound and a calibrated link to the support force.

Supply local clearances from registered opposing surfaces before normal approach,
then approach separately. A nonpositive geometric gap at every mapped point says
nothing about shear strength. Use `null` for both channels if absent. The whole
`tracks` or `preload` block can also be `null`.

For `before_hold`, uncompensated motion is the change in mean slip less takeup.
The assumed support line loses its spring rate times that motion. For a force
reading `at_transfer` the motion has already occurred. Leave both correction
fields null. `angular_preload_window_mN` includes both directions and the stated
force bounds. A null interval means no such window was resolved. Check the
50 ms deadline and the two-degree hold separately. A window alone establishes
neither one. No command here supplies a powered lift.
