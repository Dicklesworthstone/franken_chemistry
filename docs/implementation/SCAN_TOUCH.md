# How much of a heating peak can a touch reach?

Two heating scans can have the same total area and give different answers in a short contact. A peak above skin
temperature stays out of reach. A peak below the starting temperature has already been used in this calculation.
Even in the intervening range, the heat has to get through the cover and into the foam.

Use `fchem meso touch --instantaneous-scan` to ask a **conditional** question. Suppose every part of the layer
responds immediately, following the shape of one supplied heating curve. How much heat would flow into it?
A programmed ramp in a calorimeter and the transient temperature of a loaded foam can differ substantially.
The calculation is Estimated. It gives no admission, evidence of phase identity, comfort rating or product verdict.

## Try two visits on one coupon

Use the [staged CLI](../../annex/README.md#try-it) at the repository root. The
[example](../delivery/FW-82/return-scan.toml) contains two **synthetic** scans at 6 K/min on a 10 mg coupon.
One precedes cycling. The other follows a melt, cooling and a timed rest. Assume the same mass on return for
this example. Only the initial weighing is in the record.

```sh
fchem meso touch --instantaneous-scan docs/delivery/FW-82/return-scan.toml \
  --cycle 0 --scan-gain 1 --scan-mass-mg 10 --thickness-mm 20 \
  --conductivity 0.04 --density 100 --heat-capacity 1.5 \
  --start 25.85 --skin 27.85 --resistance 0.03 --seconds 1 60 1800 \
  --source "Synthetic layer with the reference conditioning"
```

Run it again with `--cycle 1` and `--source "Synthetic return, assuming unchanged mass and layer properties"`.
Use `--format json` to retain the inputs and numerical errors. For the two measured areas alone, use
`fchem durability retention docs/delivery/FW-82/return-scan.toml --through-k 301`.

| Heating signal | Initial scan | Return scan |
|---|---:|---:|
| Whole scan at unit gain | 100 mJ | 80 mJ |
| Area through 301 K | 75 mJ | 20 mJ |
| Share of this scan through 301 K | 75% | 25% |
| Excess heat accessible in a layer of 2 kg/m² | 15 kJ/m² | 4 kJ/m² |
| Limit including sensible heating by 2 K | 21 kJ/m² | 10 kJ/m² |

Only a quarter of the return signal lies below 301 K. The full return still contains 80% of the initial heat.
Spreading each scan evenly from 299 to 303 K would give limits of 16 and 14 kJ/m². Neither limit is the heat
flowing in one minute. The [operating window](../delivery/FW-82/OPERATING_WINDOW.md) asks what remains possible
when thermometer offsets and the preceding cooling onset are uncertain.

For these inputs the estimated heat entering at the front is as follows. The third column of results uses
the same thickness, density and sensible capacity with the excess heating signal removed.

| Contact time | Initial scan (kJ/m²) | Return scan (kJ/m²) | No excess heat (kJ/m²) |
|---:|---:|---:|---:|
| 1 s | 0.0535 | 0.0514 | 0.0500 |
| 60 s | 1.5901 | 1.2653 | 1.0525 |
| 1,800 s | 12.6177 | 8.4047 | 5.6337 |

At 60 s, 1.0124 kJ/m² of the initial calculation is uptake in the excess heating signal. Removing that signal
reduces the front heat by only **0.5376 kJ/m²**. The two layers warm differently, so they also differ in sensible
storage. The estimates of front heat flow over the last six seconds are 19.20 W/m² initially and 14.08 W/m²
on return. These are calculated scenarios. With a recorded duty, [check surface heat against independent
storage and rear readings](../delivery/FW-82/CONTACT_BALANCE.md).

## Read the result

- `heat_kj_m2` counts all heat crossing the surface since contact began. `most_kj_m2` is its limit if the entire
  layer warms to the skin temperature.
- `scan.start_share` and `scan.skin_share` are fractions of the selected signal at the two temperatures.
  `scan.available_kj_m2` counts just the excess between them in the entire layer.
- Each `scan_heat_share` is a mass-weighted mean across the foam including the starting share.
  `scan_uptake_kj_m2` counts only the increase since the touch. It is already included in `heat_kj_m2`.
  A fraction of a calorimeter signal does not measure the fraction of a phase.
- `if_no_scan_kj_m2` runs the same layer with the excess removed. Subtract this from `heat_kj_m2` to compare
  designs. Removing the excess changes temperatures, so the difference can be much smaller than `scan_uptake_kj_m2`.
- `heat_flow_w_m2` and `surface_c` describe the last tenth of each contact, averaged over solver steps.
  Reported numerical errors estimate discretization of total and comparison heat, flow and surface temperature.
  They do not enclose the signal shares, the calibration, the choice of mass, or the physics of the model.

## Use a heating curve of your own

Start with a [whole-composite cycling record](PCM_RETENTION.md#use-a-record-of-your-own). Supply a path, or
`--instantaneous-scan -` for standard input. The command reads the same captured bytes for the calculation and
their digest. Keep the file to replay a saved result. In the JSON, `scan` identifies the power sign, baseline,
reduction, calibration and source of the recorded masses. When `mass_basis` is `assumed`, the recorded source
covers only the weighing in the input file. It does not establish the current mass.

1. Select an actual visit with `--cycle N` as in `[scans.N]`. Check specimen, history and capsule state. The
   starting temperature alone cannot establish the state after a previous touch or a rest.
2. Give a point in `correction_gain` with `--scan-gain`. This is true power divided by indicated power.
   If the gain is shared, keep the same value when comparing visits. Repeat the calculation at plausible inputs
   to study sensitivity. A collection of scenarios does not establish extrema.
3. Give the **current** net mass in mg with `--scan-mass-mg`. At cycle zero use the original mass bounds. At
   later visits use the remaining mass bounds if present. With no later weighing, the output says `assumed`
   and permits a retained mass from 0.01 mg to the original upper bound. Record a fresh weighing for a heavier
   specimen. The layer density, thickness, conductivity and heat capacity must describe this same state under load.
4. Give only the sensible heat capacity in J/(g K). The scan already includes the loading and shell. Omit
   `--pcm-share`, `--melting` and `--fusion-heat`. Provide a source for the properties and any assumptions.
5. Isolate a positive event over its full range. The solver needs nonnegative excess power at every knot,
   zero whole-window correction and zero omitted heat. A net correction alone cannot locate heat in temperature.
   Repeat the scan with a resolved baseline and extend its range if necessary. For a true zero-signal scenario
   use a plain layer without any melting or scan options.

The distinction between masses matters in [the cycling example](../examples/pcm-retention.toml). At unit gain
100 mJ on 10 mg before cycling and 80 mJ on 8 mg afterward both give 10 J/g of the remaining composite.
With identical layer properties they give identical contact calculations. The coupon has nevertheless lost
20% of its total melting heat. If mass per unit area has changed, change the layer inputs as well.

## From power to heat

Let `P` be baseline-subtracted power in mW with endotherms positive, `G` the correction gain, `m` current mass
in mg and `b` the heating rate in K/s. At each recorded time `t` the programmed temperature in °C is
`window_start_K − 273.15 + b t`. The excess heat capacity in J/(kg K) is `1000 G P / (m b)`. The calculation
joins these values by straight lines, integrates the trapezoids and uses zero excess outside the scan. The full
area is checked against the exact time integral. A scan that loses area at working precision is refused.

Each cell stores sensible heat plus this integrated excess. On each linear segment, total heat capacity squared
varies linearly with enthalpy. Interpolating its square recovers the current heat capacity. Dividing the change in
enthalpy by the average of the two endpoint capacities then gives the temperature change within that segment.
This works on both sides of a peak and on flat segments. The uniform and scanned calculations share the same
[conduction solver](../../annex/fchem-rung-meso/src/touch.rs) and work limits.

To test the assumption, measure the loaded construction's surface temperature and heat flow under matched contact,
conditioning, moisture and cover conditions. Vary the heating rate and repeat after the intended cooling interval.
A displaced peak or slow return calls for a rate-dependent model and separate evidence about the state at contact.
