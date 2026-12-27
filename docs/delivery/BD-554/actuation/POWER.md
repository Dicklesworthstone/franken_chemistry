# Which film needs less power for two touches?

[Decisions](README.md) · [Change the recovery and leakage](workbench.html#power) · [Polar mechanism](POLAR.md) ·
[One-film test](COUPON.md) · [Replay](REPLAY.md)

**Measure how much energy comes back and where it goes.** The hypothetical polar film takes less
gross power. The ordinary dielectric returns almost everything it takes in the insulating example.
The choice reverses at 58.44% recovery. A very small leakage current can move that crossing a long
way. That puts a useful experiment ahead of a multilayer build.

These are **Estimated** calculations. The films, electrical limits, mass, loss and drive electronics
are hypotheses. All voltage and field values below are model coordinates. No dielectric strength,
safe operating point, validated material, price or quiet performance is established.

## What the receiver sees · Q59

The [comparison](match.json) uses a single mounting for each material, six alternating commands
and two idle slots with zero terminal voltage. In each 100 ms slot, drive for 60 ms.
Compare slots 2–5. Both solids have 4.20 cm³ active volume, 45 mm natural active thickness,
9,000 active films, 5 µm per film and 50 nm passive faces of relative permittivity 30. Use
the same effective pad mass of 10.812 g, 1 g receiver, 250 µm clearance, 50 kPa opposing
preload and 250 kPa incremental return stiffness per strain. The extra pad mass represents
a third of the nominal 5.435 g package. The two solids change shape differently under load.

The comparison starts with the previously selected [Q52 zero-rest shear stack](POLAR.md).
Use the ordinary case selected by the static rule below as a target. Vary only the two
polar voltage amplitudes to match firm and soft receiver travel on the 10% B surface.
The factor 0.1 multiplies the two attractive energies in [law B](CONTACT.md). It leaves
the compressive law alone. Freeze these commands on bare and 10% A as well.

| At 10% B with insulating layers | Polar shear | Ordinary dielectric, εᵣ = 3 |
|---|---:|---:|
| Soft / firm rail peak | 22.176 / 40.850 V | 183.961 / 245.281 V |
| Soft / firm travel | 0.81107 / 1.67285 mm | 0.81103 / 1.67285 mm |
| Soft / firm peak compression | 0.667 / 1.377 N | 0.666 / 1.376 N |
| Soft / firm time compressing | 43.94 / 49.59 ms | 42.71 / 46.77 ms |
| Worst residual amplitude bound | 7.03 µm | 6.10 µm |
| Peak active / passive field | 7.91 / 13.55 MV/m | 45.95 / 4.59 MV/m |
| Peak parallel current | 168.1 mA | 46.5 mA |
| Net to receiver | 0.175 mW | 0.184 mW |
| Angular or relaxing-branch heat | 274.09 mW | 2.78 mW |
| Gross electrical supply | 563.58 mW | 944.65 mW |
| Returned to electrical port | 285.13 mW | 937.23 mW |
| Net electrical input | 278.44 mW | 7.42 mW |
| Source with 95% return credit | **292.70 mW** | **54.28 mW** |

The maximum B travel difference is 0.039 µm across the four scored peaks. The two designs
pass the one-hit, release, residual and idle criteria on all three primary surfaces in
this model. They differ by 4.71% of the ordinary net work into the receiver on 10% B.
The contact times and trajectories differ too. The receiver spring gives most of its energy
back. Supplying an actual dissipative payload or releasing it at peak extension changes
the work comparison. The figures here average the four active slots, excluding startup
and shutdown. [Q51](off.json) shows why the final shutdown still matters.

### Changing the recovery assumption

For terminal power V I, integrate positive and negative parts separately over the same time
interval. Divide by duration to obtain gross G and returned R as positive numbers. Price the
source as `G − cR` where c is the fraction of returned energy that becomes useful again.
This ignores driver quiescent demand, switching losses beyond that fraction and differences
in forward conversion. At a common c, equal demand occurs at

`c = (G_ordinary − G_polar)/(R_ordinary − R_polar)`.

The crossing varies by less than 0.001 percentage point among the three weak-contact cases.
At 95%, the gap is 238.4 mW. Independent drivers with different recovery fractions need their
own costs. For example with polar recovery fixed at 95%, the insulating ordinary driver
needs about 69.6% to tie. A larger peak voltage and lower current may call for a different
driver. Measure both source and film ports. The [cycle checker](cycle.py) provides a
signed-work calculation for synchronized records.

### Compare your own matched commands

[power_trace.py](power_trace.py) reads two complete commands on the same fixture. Each includes a
[two-body record through shutdown](CONTACT.md#read-a-command-through-shutdown). Use a file path or
standard input. The examples are analytic controls for the arithmetic. They model no specific film.

```sh
D=docs/delivery/BD-554/actuation
python3 -IB -Werror "$D/power_trace.py" --example matched
python3 -IB -Werror "$D/power_trace.py" --example mismatch --show-input |
  python3 -IB -Werror "$D/power_trace.py" -
```

In the matched example both receivers move 100 µm and spend 20 ms in compression. At the film
terminals the polar control takes 30 µJ and returns 10 µJ. The ordinary control takes and returns
50 µJ. The example driver dumps the returned energy as heat. The supply meters therefore give a
20 µJ advantage to the polar control. Under a **different**, hypothetical driver with common recovery
and no overhead, the costs meet at ½. Set the polar `overhead_pJ` to `[10000000,10000000]` and
the crossing moves to ¼. The measured columns stay unchanged. In the second example doubling one
stroke suppresses the matched comparison and preserves both ledgers.

Before recording, declare peak-travel and compression-time tolerances and the maximum absolute
storage change at each stage. Use the exact exported field names and integer units. For each arm

- Supply the same sample times for motion and power. Use signed normal force on the receiver.
  A compression-only channel misses work during withdrawal. Measure initial and final velocity.
  Include timing error in the simultaneous bounds and bound any missed travel peak independently.
- Report current positive **into** the film and **into** the driver from the source. Include idle.
  Integrate heat flow positive **out** of each control volume. Use separate signed final-minus-initial
  storage intervals, including thermal storage. Specify the electrical rest condition before removal,
  any changes during the protocol and how each measurement and assumption was obtained.
- Use positive error allowances and finite-width storage intervals for external records. Include
  integration and sampling error for work, each electrical port, each heat flow and through-charge.
  The pJ electrical allowances must cover gross, returned and signed net energy separately.
  The calculation splits the product of piecewise linear voltage and current at both zero crossings.
  It integrates force against receiver displacement and heat flow against time.

The same net film energy has to fit three intervals. They come from the electrical film port,
receiver work plus pad heat and storage change, and net supply less driver heat and storage change.
An empty intersection refuses. Overlap is a consistency check. Through-charge less terminal-charge
change remains unassigned. It cannot establish a leakage mechanism.

The result gives exact rational strings for the ledger intervals. A matched comparison requires a
confirmed touch, no confirmed extra engagement, idle clearance, receiver and storage bounds within
limits, and the **entire** travel, duration and timing differences within tolerance. Compression
duration lies between the totals of the forced and possible intervals.

#### Can the electrical rest reverse the result?

Yes in this synthetic test. Each film takes and returns exactly the same energy in all three runs.
What changes is how much of the return reaches the supply. Each driver holds the returned energy
until rest and dumps the remainder as heat.

```sh
D=docs/delivery/BD-554/actuation
python3 -IB "$D/power_trace.py" --example rests |
  jq '{balanced_source_pJ, ordinary_minus_polar_pJ, ranking}'
python3 -IB "$D/power_trace.py" --rests open.json short.json biased.json
```

| Declared rest | Back to supply, polar / ordinary (µJ) | Net from supply, polar / ordinary (µJ) | Ordinary minus polar (µJ) |
|---|---:|---:|---:|
| Open circuit | 0 / 40 | 30 / 10 | −20 |
| Short circuit | 0 / 0 | 30 / 50 | +20 |
| Biased | 10 / 30 | 20 / 20 | 0 |

The difference shifts **40 µJ** between open and short. This example assigns the driver responses
by hand. The measurements alone cannot establish why they differ. These costs include the full
command through idle. Adding a recovery credit to them again would count the same energy twice.

Use three ordinary two-film records, one per condition in the order shown. One may come from
standard input (`-`). Each keeps its own byte digest in `input_sha256_by_rest`. Alternatively,
`--example rests --show-input` gives a single combined input with one digest. Both forms require
the same fixture, starting state per film, protocol, acceptance limits and timing boundaries.
Use one specimen per arm across the three conditions. Record switch positions, the rest circuit,
driver settings and temperature independently.

- **Through cutoff** each film needs the same voltage sampling times and a common possible rail
  reading at each time across rests. The two films may have different drives.
- **After cutoff and before the shutdown request** include samples clear of both timing errors.
  At these times an open circuit needs film current compatible with zero, a short needs voltage
  compatible with zero and a bias needs resolved voltage of one sign. These are sample checks.
  They cannot establish switch topology or continuous behavior between readings.
- **Through zero rail and idle** retain the full motion, power, heat and storage records. All six
  histories must admit a common mounting zero. Each pair of touches must meet the same peak, duration
  and simultaneous-contact limits. Two conditions can each match a reference and miss one another.

`runs` preserves the individual ledgers. `balanced_source_pJ` intersects signed supply readings with
gross less return and with the compatible net film energy plus driver heat and storage change.
These are conditional interval bounds. The sign of `ordinary_minus_polar_pJ` determines which
source cost is lower. An interval touching zero is unresolved unless it is exactly zero.
`reversal_resolved` requires strictly opposite rankings in two conditions.

When `ranking` is null, read `reasons` and `cross_condition_mismatches` for the offending readings
or pair of touches. A single comparison also withholds both driver prices for different rest labels
or an unresolved or contradictory rest interval. Coincident cutoff and shutdown leave no separate
rest to test in a single comparison. A three-condition comparison always needs a resolved rest.
A changed specimen, incompatible fixture or impossible balance stops the calculation.

#### Do the contacts happen together?

Two commands can each compress for 20 ms and lift the receiver 100 µm while one starts 10 ms late.
Try this synthetic control alongside `--example drivers`.

```sh
python3 -IB "$D/power_trace.py" --example shifted
```

The polar contact lasts from 10 to 30 ms and the ordinary contact from 20 to 40 ms. They compress
together for **10 ms**. Exactly one compresses for **20 ms**, split across the leading and trailing
edges. A duration-only comparison misses this difference. The first certain disagreement is polar
compression alone from 10 to 20 ms. Both meters still report their original inputs and the ordinary
source took 20 µJ more. The reader withholds both recovery comparisons for these unequal touches.

Set `timing_tolerance_us` before the trial to limit the **total time with only one arm in
compression**. A shift can count at both ends. When omitted, the reader now uses the declared
`duration_tolerance_us` for this additional check. A record that used to pass on duration can thus
become a mismatch or unresolved. A separate timing limit leaves the duration requirement in force.

`comparison.contact_timing` contains intervals for shared and unshared compression in µs. The
reader merges the four lists of forced and possible compression intervals from the
[contact reader](CONTACT.md#read-a-command-through-shutdown) on the common clock. It never slides
one record to improve the match. At each instant, disagreement is certain if one arm must compress
and the other cannot. It is possible if one arm can compress while the other need not. Even when
both arms are uncertain this instant counts at most once. Only the upper bound at or below the
limit passes. A lower bound above the limit establishes a mismatch. For an unresolved comparison,
tighten the relative clock or speed bounds and sample near each opening and closure. These are
conservative duration bounds. They cannot prove equal forces, identical paths or a single hit.

The hypothetical driver prices each command as gross film energy divided by forward efficiency
(`forward_ppm` in parts per million), plus fixed overhead, less common recovery times returned
energy. Each input may have a range. `possible_equal_cost_fraction` encloses the crossings in
[0, 1] under this model. An empty set gives `null` within `modeled`. When the comparison itself
fails, the entire `modeled` field is `null`. No duty, driver rating, lifetime or material claim follows.

### What if the two drivers recover different shares?

On the [Power plot](workbench.html#power), choose **Set polar recovery separately**. The polar
line goes horizontal. Set polar recovery to 95% and move the ordinary slider. In the insulating
example at εᵣ 3 the two costs now meet at **69.56% ordinary recovery**, compared with **58.44%**
when both change together. With 50% ordinary recovery the two source powers are 292.7 mW for polar
and 476.0 mW for ordinary. The saved JSON names the varying recovery, both inputs and the motion
mismatch. Above 2 µm of peak mismatch these are costs for unequal travel.

For your own full-cycle records, add a top-level `recovery_ppm` object to the matched input above.
Give a lower and upper fraction in integer parts per million for each driver. These are hypothetical
**useful** shares of the energy returned at the film terminals. For an exact setting use the same
number at both ends. Try the analytic control with 95% polar and 40% ordinary recovery.

```sh
python3 -IB "$D/power_trace.py" --example drivers
python3 -IB "$D/power_trace.py" --example drivers --show-input
```

This separate example uses 30 and 50 µJ of gross film input. The hypothetical prices are 20.5 and
30 µJ. They tie at 59% ordinary recovery. Changing ordinary recovery to 95% puts ordinary ahead by
18 µJ. None of these assumptions changes the source meter readings. To see the uncertainty around a
tie, replace the example's recovery field with

```json
"recovery_ppm": {"polar": [940000, 960000], "ordinary": [580000, 600000]}
```

In `comparison.drivers`, the ordinary cost minus the polar cost now spans −0.6 to +0.6 µJ.
`lower_modeled_cost` is unresolved. A driver gets the advantage only if the whole difference lies
strictly on its side of zero. `possible_equal_ordinary_fraction` spans 58.8% to 59.2%. This search
varies ordinary recovery from 0 to 1 with polar recovery in its stated interval. An empty set means
that even a different ordinary recovery cannot give a tie. A failed touch match suppresses the
whole driver comparison. The original `modeled` calculation still uses one common fraction.

**Why the net reading helps.** For gross input G and return R, require G−R to fit the same
`common_film_net_pJ` as the pad and driver balances. If gross and return are each uncertain by
1 µJ but the net is known exactly, full recovery with unit forward efficiency and no overhead
costs exactly that net. Combining the lowest gross with an incompatible highest return would
invent a saving. [The reader](power_trace.py) uses the same two feasible extremes for both
the common and separate driver comparisons. In G/η + overhead − cR the slope with respect to G at
fixed net is 1/η−c ≥ 0.
The bounds remain conditional on the input intervals and unchanged motion and voltage records.

## How little conduction matters · Q60

[Q60](power_loss.json) holds the commands fixed. Let the active conductivity of each film
be σ. For the ordinary film choose equal charge relaxation times in the passive and active
layers. Their shared strain then preserves the insulating field division with zero starting
interface charge. Add `q σ/εₐ` to the displacement current before splitting positive and
negative power. Integrating σE² in the two media agrees. For the polar stack use passive
conductivity 10σ and integrate interfacial charge and angular motion together. The initial
free charge is zero. The polarization makes the history matter.

| Equal active σ, S/m | Polar at 95% | Ordinary εᵣ 3 at 95% | Ordinary εᵣ 8 at 95% | Equal recovery for εᵣ 3 | Largest travel mismatch |
|---|---:|---:|---:|---:|---:|
| 0 | 292.7 mW | 54.3 mW | 54.3 mW | 58.44% | 0.04 µm |
| 10⁻¹¹ | 293.3 | 74.0 | 61.7 | 60.86% | 1.45 µm |
| 10⁻¹⁰ | 298.2 | 251.4 | 128.1 | 86.62% | 7.59 µm |
| 2 × 10⁻¹⁰ | 303.5 | 448.9 | 202.1 | Polar lower throughout | 8.82 µm |
| 10⁻⁹ | 345.2 | 2,041.5 | 795.4 | Polar lower throughout | 16.59 µm |

The three power columns use mW throughout. Only the insulating comparison was adjusted
to match travel. At 10⁻¹⁰ S/m and above the peak mismatch exceeds Q59's 2 µm target.
All polar cases still pass the wider task and idle tests. A higher-permittivity control
moves the reversal because its field requirement falls. All other ordinary properties
are artificially held constant. If instead only the ordinary stack conducts, it ties
the **insulating** polar stack at 95% recovery at 1.209 × 10⁻¹⁰ S/m for εᵣ 3 and
3.225 × 10⁻¹⁰ S/m for εᵣ 8.

Do not add all Joule heat a second time. At 10⁻¹⁰ S/m, ordinary εᵣ 3 produces 201.89 mW
of Joule heat. Adding that directly to 54.28 mW gives 256.17 mW. The actual 95% cost is
251.37 mW because some of the heating comes out of what would have been returned. At full
recovery the additive accounting agrees. The [implementation](power_loss.py) checks terminal
charge work independently and repeats the histories at finer resolution. Estimating from
a low-field DC resistance alone could miss strain dependence, field dependence, electrode
injection, dispersion and temperature feedback.

### Can both commands match the same touch?

Run [rematch.py](rematch.py) for a separate calculation on the hypothetical 10% B surface. The
ordinary dielectric at εᵣ = 3 keeps its original command. Both terminals start each powered slot
at zero. On the polar side, choose one soft and one firm pulse, each with a voltage, time to peak
and time back to zero. The rising and falling half cosines join with zero slope. Knots fall on
the common 20 µs grid. No measured trace is shifted.

```sh
D=docs/delivery/BD-554/actuation
python3 -IB -Werror "$D/rematch.py" --sigma 0 --amplitudes-only
python3 -IB -Werror "$D/rematch.py" --sigma 1e-10
python3 -IB -Werror "$D/rematch.py"
```

The solver uses the means of the two repetitions at each level to tune the command. It reruns
the whole history for each trial. The match test checks **every** scored slot, including both
repetitions. Require at most 2 µm error in peak travel and 0.1 ms error in each entry, departure
and compression duration, with one clean contact, release, strict reset and clean idle. Apply
these limits again with the same command on the finer grid. The two entries in
`crossover_by_grid` are separate numerical estimates on the two grids. They give no confidence
interval. A null value leaves the two ledgers available and gives the reason in `unresolved`.

With only voltage adjustment at zero conductivity, the firm pulse releases 4.37 ms late despite
matching peak travel to better than 0.04 µm. Allowing the two timing parameters to change
moves the estimated common recovery crossing from Q59's 58.44% to **54.26%**. The forecast
that at least one conductivity would miss the new match test failed. All five matched.

| Active conductivity (S/m) | Largest travel error (µm) | Largest timing error (ms) | Common recovery at equal cost | Polar minus ordinary at 95% (mW) |
|---:|---:|---:|---:|---:|
| 0 | 0.033 | 0.008 | 54.26% | +262.38 |
| 10⁻¹¹ | 0.338 | 0.021 | 56.73% | +242.93 |
| 10⁻¹⁰ | 1.437 | 0.054 | 82.54% | +68.93 |
| 2 × 10⁻¹⁰ | 1.244 | 0.048 | None | −123.74 |
| 10⁻⁹ | 0.074 | 0.006 | None | −1676.24 |

Errors are rounded maxima across both grids. In the last two cases the polar command costs less
at both ends of the common recovery range. Both linear cost functions use the four scored slots.
Startup, shutdown, conversion overhead, package temperature and rated limits still need separate
checks. Matching travel and timing leaves room for different force and work histories. An independent
test needs synchronized terminal and source measurements plus receiver motion, force and heat over
a complete return on the same fixture.

## Why the ordinary comparison matters · Q57–58

A [published stack experiment, §3.2](https://www.mdpi.com/2076-0825/13/10/381) reports roughly
2 mm travel with 200 g at 800 V. The blocked-force test is separate. No parameter below
was fitted to that point. This is a dry control with the same load path, motivated by
[ideal dielectric elastomer mechanics](https://doi.org/10.1063/1.2768641).

### A static lower bound

Take an incompressible neo-Hookean film under thickness stretch λ with equal free in-plane
stretches 1/√λ. Ignore electrode and passive mechanical stiffness. Set G = Y/3 and
ε = ε₀/(1/εᵣ + 2d/(30h)), with d = 50 nm, h = 5 µm. Let s = λ₀ − λ be positive
shortening from the prestressed state. Write u for V/h based on **natural** thickness,
p₀ for preload and k for incremental return modulus. Available force per reference area is

`ε u²/λ³ + G(λ − λ⁻²) − p₀ − ks`.

The initial stretch solves `G(λ₀ − λ₀⁻²) = p₀`. At 0.50 MPa initial Young modulus
and 50 kPa tension it is 1.11066. The 45 mm active column is **49.98 mm** installed,
before the passive layers. Equal reference volumes do not give equal installed dimensions.

To move the receiving spring 1.500 mm requires 1.244 N normal reaction, 98.89 µm contact
compression, 1.849 mm pad motion and 1.901 N actuator force F. With the series extension
the actuator travel ℓ is 1.868 mm. The required product w = Fℓ/V_active is 845.55 Pa.
This endpoint product is a sizing scale. Actual work requires integrating force.

The passive elastic stress decreases during shortening. For s ≤ 0.25, λ ≥ 0.75, hence
`ε u² ≥ 0.75³(ks + w/s) ≥ 0.75³ 2√(kw)`. Even with arbitrary active height this gives
at least 21.51 MV/m at εᵣ 3 or 13.20 MV/m at εᵣ 8. A 50 V rail across 5 µm gives
10 MV/m nominal. This explains why simply making the control softer cannot rescue it.

[Q57](ordinary.json) searches heights of 10–200 mm and checks stationary points against a
grid. At εᵣ 3 and Y = 0.50 MPa the 45 mm case needs 47.217 MV/m. The optimum needs
47.179 MV/m at 47.78 mm. I expected a saving over 10% and got 0.08%. At 0.20 MPa the
prestretch pushes the 45 mm requirement up to 53.42 MV/m. Without preload the softer
one wins. Positive incremental stiffness is a local check on this uniform mode only.

### Give the ordinary dielectric its own waveform

[Q58](ordinary_pad.json) adds a single shear-free thickness relaxation branch with 30%
of Y and 5 ms time constant. Choose the larger peak voltage for **1.65 mm static**
receiver travel before solving the dynamics. Write u₀ = sin(πt/60 ms) over the active
interval and zero thereafter. For a = 0.75 soft or 1 firm, compare the original
polar waveform (a u₀)² with a u₀. Using the square root accounts for leading
pressure proportional to V². The initial soft voltage ratio changes from 9/16 to 3/4.

| 10% B test at εᵣ 3 | Firm / soft peaks | Worst residual bound | Outcome |
|---|---:|---:|---|
| 50 V, either waveform | 0 / 0 mm | 0 µm | Misses the receiver |
| 245.28 V, original waveform | 1.714 / 0.369 mm | 4.44 µm | Soft target missed |
| 245.28 V, square root | 1.673 / 0.811 mm | 6.10 µm | Passes |
| Same, no relaxing branch | 1.719 / 0.835 mm | 6.11 µm | Passes |
| Same with full B attraction and relaxation | 1.673 / 0.811 mm | 16.34 µm | Residual exceeds 10 µm |

The square-root command passed on all three primary surfaces, contrary to the forecast.
Changing to εᵣ 8 with its own 150.45 V peak at equal mechanics gives the same motion and
insulating source cost. The [integrator](ordinary_pad.py) checks the series constraint,
signed charge work, storage and contact roots. The motion comparison has no breakdown,
fatigue or lateral buckling model. The lower-voltage polar candidate has different and
equally material uncertainties in [alignment and mobility](DOMAINS.md).

**Could thinner films remove the voltage difference?** Under perfect geometric scaling,
holding the ordinary εᵣ 3 fields and total active height fixed, a 50 V cap means 44,151
layers of 1.019 µm, about 10.2 nm passive faces and 20.4 nm electrodes. Peak current would
be 228 mA. At an illustrative independent 99.99% yield per layer, the all-good fraction
is only 1.21%. Defect tolerance, sheet resistance, volume left after wiring and common
manufacturing failures matter. This scaling is a reason to test a film and its electrodes
before paying for a stack.
