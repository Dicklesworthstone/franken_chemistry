# From a refused lifetime question to a count of specimens

`fchem` cannot say whether a coating stays free of tack for years. It can say what recorded pull-offs showed: the peak
stress and the work of each one, and how many of the named specimens were above a limit at the named inspections. This
folder records the way from the first question to the second. **Every trace here is synthetic.**

Run it from the repository root with a built `fchem` (see `annex/README.md`):

```bash
T=annex/fchem-durability/examples/inputs/tack-panel
D=docs/delivery/FW-82
fchem durability screen data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req
fchem tack trace annex/fchem-durability/examples/inputs/withdrawal.tack
fchem tack panel $T/panel.exposure $T/a-wet.tack $T/a-dry.tack $T/b-wet.tack
fchem tack panel $D/last-inspection.exposure $T/a-wet.tack $T/a-dry.tack $T/b-wet.tack
fchem tack panel $D/last-inspection-with-b-dry.exposure $T/a-wet.tack $T/a-dry.tack $T/b-wet.tack $D/b-dry.tack
fchem tack panel $D/any-inspection-with-b-dry.exposure $T/a-wet.tack $T/a-dry.tack $T/b-wet.tack $D/b-dry.tack
fchem tack panel $T/panel.exposure $T/a-wet.tack $T/a-dry.tack $T/b-wet.tack --product
```

| Question | Answer | What it shows |
|---|---|---|
| "Won't turn sticky over time" | refused, `FCHEM-DUR-SERVICE-LIFE` | The refusal names the measurements that a lifetime claim would need. |
| One pull-off | 20,000 Pa and 30 J/m² | Peak and work above the baseline, per original contact area. |
| Above 20 J/m² at any inspection | 1 to 2 of 2 specimens | Specimen B was not measured dry, and its wet range includes the limit. |
| Above the limit at the last inspection | 0 to 1 of 2 | One visit settles it: specimen B, dry. |
| The same with that visit measured | 0 of 2 | Nothing is open. |
| Any inspection, with that visit measured | still 1 to 2 of 2 | The new trace does not settle the wet visit of B, whose range still includes the limit. |
| The first count with `--product` | refused, `FCHEM-GYM-THRESHOLD-UNSET` | Nobody has set a limit for a product (`OPEN-OWN-11`). |

`transcript.jsonl` holds each command, the digests of its inputs and the expected answer. The numbers were computed by
`planning/tools/fchem_tack_cases.py`, a separate exact calculation, before the command had run.
`annex/fchem-cli/scripts/e2e.sh` repeats all seven and stops if an input changed or a step is missing.

## Did the second pull take more work?

[Compare two withdrawals under one calibration](PAIRED_TACK.md). In the worked example peak
stress rises at every allowed force zero. The work change switches sign inside the calibration
range even though both ends suggest an increase. With `--dry-control`, compare changes
on exposed and dry films after the same drying step. The two nominal work readings
fall, yet the change on the exposed film exceeds the control change at every
allowed calibration.

## Did the illuminated film change more than its dark control?

[Compare fresh sites on both films](LIGHT_TACK.md). The example runs the same light program at
two humidities. The extra withdrawal work on the illuminated film is greater at the higher humidity
for every allowed instrument setting. The comparison requires matching specimen temperatures and
humidity throughout each exposure.

## Did the shear response return after drying?

[Compare both strips across the measured frequencies](DRY_SHEAR.md). At 1 Hz the storage
reading permits a full return, while the loss reading allows at most 40%. The command
can also show the four pull-offs beside the shear comparison.

## How much came out in the washes?

[Check the film and the collected material together](EXTRACTION.md). Dry weights alone leave a 2.45% removal
limit open. With the same blank and recovery in both washes, every allowed reading exceeds it. The optional
recipe comparison asks how much other material, or how much missed material, the ideal network would require.

## What the answers do not say

- A count of the named specimens at the named inspections is no probability and no service life. Between and after the
  inspections nothing is known.
- The limit of 20 J/m² is part of the example. It is not a limit for stickiness.
- This is an instrumental probe test (`PROT-TACK-01`) and not finger tack. Its numbers depend on the probe, the contact
  time and pressure, the speed, the temperature and the humidity, and the traces state all of them.
- The original refusal stands. No trace here changes the answer to the lifetime question, the measured corpus or any
  admission.
