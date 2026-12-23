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

## What the answers do not say

- A count of the named specimens at the named inspections is no probability and no service life. Between and after the
  inspections nothing is known.
- The limit of 20 J/m² is part of the example. It is not a limit for stickiness.
- This is an instrumental probe test (`PROT-TACK-01`) and not finger tack. Its numbers depend on the probe, the contact
  time and pressure, the speed, the temperature and the humidity, and the traces state all of them.
- The original refusal stands. No trace here changes the answer to the lifetime question, the measured corpus or any
  admission.
