# One foam for two duties: a recorded decision

`fchem decide touch joint` asks whether one phase-change foam can do two things: take up more body heat than the current
foam while somebody sits on it, and freeze again overnight. This folder records five questions to it, with the answers
and the refusals. **Every value in these records is invented.** They show how the command behaves and describe no real foam.

Run them from the repository root with a built `fchem` (see `annex/README.md`):

```bash
fchem decide touch joint annex/fchem-cli/examples/inputs/duty/assumed-lots.toml
fchem decide touch joint docs/delivery/FW-81/no-supercooling.toml
fchem decide touch joint docs/delivery/FW-81/not-both.toml
fchem decide touch joint docs/delivery/FW-81/second-use.toml
fchem decide touch joint annex/fchem-cli/examples/inputs/duty/assumed-lots.toml --product
```

| Question | Answer | What it shows |
|---|---|---|
| The example | `Satisfied` | Both duties hold for every melting point, heat and supercooling within the stated errors. |
| The same without its supercooling | refused, `FCHEM-PROT-SUPERCOOL-UNMODELLED` | A missing value is never read as zero. The refusal names the measurement: cool the sample after melting it fully. |
| `not-both.toml` | `Violated` | Each duty alone is possible within the errors. No single melting point gives both. |
| `second-use.toml` | refused, `FCHEM-RUNG-OUT-OF-DOMAIN` | It asks for the recharge that follows the contact. The table starts every contact and every recharge afresh, so its answers never make a sequence. |
| The example with `--product` | refused, `FCHEM-GYM-THRESHOLD-UNSET` | Nobody has decided yet how much heat a product needs (`OPEN-OWN-11`). |

`transcript.jsonl` holds each command, the digest of its input and the expected answer. The answers were computed by
`planning/tools/fchem_joint_cases.py`, which uses exact fractions and another method, before the command had run.
`annex/fchem-cli/scripts/e2e.sh` repeats all five and stops if an input changed or a step is missing.

## What the answers do not say

- `Satisfied` holds for one slab model and one assumed scenario, and only within the errors that the record states. The
  heat and recharge values have not been compared with a measured foam. The claim class is `Estimated`.
- The product verdict is always `Indeterminate`.
- Heat taken up is not a feeling of coolness. The answer says nothing about comfort, pressure relief, wear or safety.
- The table covers melting points and heats of fusion within its own limits. Outside them the command refuses.

## What would make a real decision possible

The melting midpoint, the heat of fusion per gram of PCM and the supercooling of both lots, each with its error, from
samples prepared as in the foam. After that, the heat uptake and the recharge of the two foams themselves.
