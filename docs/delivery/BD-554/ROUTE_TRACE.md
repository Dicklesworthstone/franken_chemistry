# Which part of an activation pulse comes from the fill?

Measure calibrated watts entering the device at the bath boundary, positive inward. Keep the directly
observed device signal alongside the inferred fill heat. These are conditional research calculations
with no grant. The CLI accepts one private JSON object on stdin.

```sh
python3 -IB -Werror route_trace.py < trace.json
python3 -IB -Werror test_route_trace.py
```

The following synthetic example has a baseline offset of 7 W on the device channel and 4 W on the
matched blank. After subtracting those baselines the activation plateau is 4 W and 1 W respectively.
The first 60 s give 240 J from the bath, 180 J after blank subtraction, 177 J of corrected fill heat
and 180 J of enthalpy change including differential work. The terminal example has no independent check.

```json
{
  "origin": "synthetic", "device": "D", "blank": "B", "hardware": "frame", "blank_hardware": "frame",
  "active_g": ["100","100"], "dead_g": ["10","10"], "baseline_s": ["-10","-5"],
  "activation_s": ["0","0"], "terminal_s": "120", "max_gap_s": "60", "interpolation": "linear",
  "samples_s_W_W": [
    ["-10","7","4"], ["-5","7","4"], ["0","11","5"], ["17","11","5"],
    ["64","11","5"], ["120","11","5"], ["130","11","5"]
  ],
  "calibration": {
    "common_gain": "0", "common_drift_W_s": "0", "device_drift_W_s": "0", "blank_drift_W_s": "0"
  },
  "budgets": {
    "60": {
      "work_in_J": ["3","3"], "leak_in_J": ["-1","-1"], "wall_storage_J": ["2","2"],
      "response_device_J":"0", "response_blank_J":"0", "tail_device_J":"0", "tail_blank_J":"0",
      "independent_delta_H_J":["180","180"]
    },
    "terminal": {
      "work_in_J": ["3","3"], "leak_in_J": ["-1","-1"], "wall_storage_J": ["2","2"],
      "response_device_J":"0", "response_blank_J":"0", "tail_device_J":"0", "tail_blank_J":"0",
      "independent_delta_H_J":null
    }
  }
}
```

## Timing and errors

Supply one common time coordinate and both powers, with at most 512 strictly increasing rows. Use
`observed` only for actual records. Justify linear interpolation and a maximum sampling gap from the
instrument bandwidth. A censored or missing row, unsupported gap or uncovered integration window
invalidates the comparison. The baseline window ends before or at the earliest possible activation.
`activation_s` is the simultaneous start interval including shared timing uncertainty. The second
window ends `terminal_s` seconds after activation. The 60 s budget contains no tail extrapolation.

Subtract the time-averaged pretrigger power on each channel. A constant offset cancels. A bounded
fractional common gain multiplies the resulting integrals. Add bounded linear power drift in W/s
with shared and individual terms. The common drift cancels from the matched contrast. At each
start t, a unit drift contributes duration × (t + duration/2 − baseline midpoint). For either
gain extreme the area is piecewise quadratic in t. Test all knots of both moving limits and
every interior stationary point. A triangular test attains its maximum at a 5 s delay even though
both 0 and 10 s give the same smaller area.

## Energy accounting

Use simultaneous bounds throughout. The matched hardware blank includes its actuator pulse.
Only **differences** left after blank subtraction enter the signed budgets. Add other incoming heat
leaks and subtract extra wall storage to obtain corrected heat. Add residual non-PV work into the
system to obtain ΔH at constant pressure. Never also subtract the same actuator energy separately.
Response and unrecorded terminal tail magnitudes widen the areas. A zero asserts adequate support
and requires instrument evidence in any real application. An independent ΔH interval disjoint from
the energy balance refuses the panel. Overlap is only a compatibility check. Null leaves closure untested.

Normalize the actual bath signal by whole-device mass, and the corrected heat by both active and
whole-device mass. Bounds use all quotient corners even for heat release. In the synthetic controls
a 4 W actuator-only pulse vanishes after matched subtraction. A genuine 3 W signal with 100 g dead
mass loses per device gram to 2 W with 10 g dead mass for the same 100 g fill.

The [endpoint comparison](ROUTE_ENDPOINT.md) can consume a full set of these traces directly.
