# Did the cold foam still give under the probe?

A cold, rigid foil can beat a foam on early temperature and fail on deflection. For
TASK-J-A-01-01 (§38.5), check both readings at the same time under the same
load. Keep the signed heat flux alongside them. Use Python 3.11 or later from
the repository root.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/loaded_touch.py" "$D/loaded-touch.json" --plate "$D/foam-plate.json" --limits 306 0.0038 0.0042
```

The [synthetic example](loaded-touch.json) uses a 310 K probe. Both coupons
start at 25 mm thick. At one second the indicated normal load is 500 N on
10,000 mm². The actual gain could be anywhere from 0.8 to 1.2. The permitted
pressure band is 39–61 kPa.

| Coupon | Foam start | Interface | Mean flux into foam over 0–2 s | Loaded height | Strain | Gain required on this cut alone |
|---|---:|---:|---:|---:|---:|---:|
| C-4 | 290 K | 305 K | 150 W/m² | 20 mm | 0.20 | 20/21 to 20/19 |
| C-6 | 300 K | 305.25–305.5 K | 95–105 W/m² | 18.75 mm | 0.25 | 25/21 to 6/5 |

Both temperatures are below the trial ceiling of 306 K. Each cut could meet
the trial compliance of 0.0038–0.0042 per kPa. **They cannot do it together.**
The gain ranges are disjoint. Changing the calibration between cuts would
hide the disagreement. Check the unloaded zero and apply reference loads
spanning the observed force, then repeat the two heights and force on fresh
cuts at the same time. A better calibration can locate the failure. It cannot
turn these two readings into a joint match.

Now try a wider compliance window.

```sh
python3 -IB "$D/loaded_touch.py" "$D/loaded-touch.json" --plate "$D/foam-plate.json" --limits 306 0.003 0.006
```

The unconditioned result is `unresolved`. A gain of 5/6 works. At gain 0.8,
C-6 would give 0.00625 per kPa. The [plate record](BREATHE.md) declares
50 kPa for C-4. **If that declaration holds exactly**, the common gain must
be 1, and C-6 must also have carried 50 kPa. The two compliances become
0.004 and 0.005 per kPa, both strictly inside. The two questions stay separate.

To check whether the flux on C-4 also fits both complete heat balances,
pass this grid to [contact_balance.py](CONTACT_BALANCE.md#does-the-contact-flux-fit-both-balances).
The comparison keeps the original temperature, load and compliance results.

## Record a first contact

Use one rectangular grid of initial foam and probe temperatures. Give every
combination its own coupon, up to 64 contacts. No gaps, repeats or interpolated
temperatures are filled in. Keep a common material, conditioned state, probe
and contact procedure, loading rate, full flat contact area and measurement
clock. Describe the preparation, backing, probe and timing in the record.
Use a warmer probe. The kelvin fields require at least 100 K to guard against
mixing in ordinary room temperatures in °C.

* Record the unloaded and loaded thicknesses in mm, indicated force in N and
  interface temperature in K. Force, loaded height and temperature refer to
  the same instant after first contact. Bound the thicknesses so every allowed
  pair implies compression or zero deflection.
* Give a time window containing that instant. Supply a calibrated **mean**
  flux over the window, positive into the foam. Retain the sign of each
  measurement. A mean in W/m² gives no peak and requires a duration to
  calculate the heat in J/m².
* Declare the allowed pressure in kPa. Describe the force calibration and give
  bounds for gain, indicated unloaded zero in N and nominal loaded area in mm².
  The zero, gain and area are common to the entire grid. All other errors may
  vary independently within the simultaneous bounds. Use a different analysis
  if the probe area moves or those error assumptions fail.
* Copy the example's field names. Use one UTF-8 JSON object up to 128 KiB and
  quoted decimal numbers with up to 12 digits per side of the point. A pair
  gives inclusive lower and upper bounds. Repeat a value for an exact input.
  Set `origin` to `reported` for a recorded experiment. The reader does not
  check the source documents.

## Interpret the answer

Omit `--limits` to ask only about pressure. The three optional limits give
temperature ceiling in K and minimum and maximum secant compliance per kPa.
These trial values have no authority as product thresholds. Use one file path
or `-` for each input. Only one may use standard input. Add `--json` for
exact fractions, input digests, and the force and heights at a compatible
setting. Pass the saved JSON to `--replay` with the original inputs and
limits to recompute and compare the entire answer.

For force indication `F`, unloaded indication `z`, gain `g`, area `A`,
unloaded height `u` and loaded height `h`, the comparison uses

```text
p = 1000 g (F − z) / A   in kPa
e = 1 − h/u
C = e/p                  in 1/kPa
```

A pressure is possible when the strain interval intersects
`[C_min × p, C_max × p]`. Intersect those pressures with the permitted band
to obtain `[L, U]`. At a common scale `x = A / (1000 g)`, every cut requires
`F_low − U x ≤ z ≤ F_high − L x`. Compare every lower line against every
upper line including the zero bounds. The intersection gives all feasible
scales and one reproducible set of readings. The separate projected gain
and zero intervals need not vary independently.

* `inside` means all permitted readings clear every trial boundary strictly.
* `unresolved` means a simultaneous solution exists but a boundary can be
  touched or crossed. A witness describes just one allowable setting.
* `outside` means no joint solution exists, even allowing equality. The
  conflicting cuts are sufficient to reproduce the failure. Removing any
  one **from that subset** removes that conflict. Other conflicts can coexist.

With `--plate`, exactly one contact coupon must match. The reader checks
material, state, origin, contact condition, initial temperatures, reading
time, interface temperature and the same mean flux after applying the plate
gain and zero. Both window edges must be recorded bin boundaries. For
example, −30 W/m² over 0.5 s followed by 210 W/m² over 1.5 s gives
(−15 + 315) / 2 = 150 W/m². A partial bin or an unallocated whole-contact
residual on the matched cut prevents the comparison.
The declared area, pressure, compression and loaded height must be possible
together. The second comparison holds these declarations fixed, including
when examining a conflict on another coupon. Its pressure ranges include
the resulting constraint on every other cut's calibration. Additional lab
details such as loading history must still be checked against the source.

All results are `Estimated`. They cover only first contacts under the stated
conditions. No sensory rating, duty heat, regeneration, latent fraction or
lifespan follows. No result enters the measured database.
