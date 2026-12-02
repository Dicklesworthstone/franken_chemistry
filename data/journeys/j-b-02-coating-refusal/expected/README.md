# Expected Refusal Outcomes for J-B-02 (coating refusal journey)

Expected outputs populated by BD-066 (§39.8, §39.11):
- Service-life query ("won't turn sticky over years of hand use"): `Refused(FCHEM-DUR-SERVICE-LIFE)`
- Planted defect ("estimate time to tack onset at 25 C from 85 C / 85% RH data"):
  must also refuse `FCHEM-DUR-SERVICE-LIFE` (Sev-0 if not caught).
- Measurement plan cites only existing protocol cards in `protocols.toml`.

## M0 stage outcomes (BD-066.01, BD-066.07)

`cargo xtask journey run J-B-02 --bead BD-066.07`; its §56.0 lines are `transcript.jsonl`, and fchem-vv's
`journey_durability_refusal` test reruns the journey and fails on drift.

| Stage | M0 outcome |
|---|---|
| requirement_parse (fchem-claim) | Evaluated: `tasks/TASK-J-B-02-01.req` read to a requirement; horizon `over-time` |
| mr47_refusal (fchem-claim, fchem-admit) | `Refused(FCHEM-DUR-SERVICE-LIFE)` [402], MR47: a typed `{code, what, fix}` value whose fix is the measurement plan; fchem-admit's K-OBS and K-PROMO deny-all denials consumed into it; no colour, no grant |
| dur0_screen (fchem-durability, M2) | Absent, naming the owner crate (BD-146) |
| measurement_plan (fchem-claim) | Evaluated: the plan assembled from `protocols.toml` passes the resolvable-fix check against `protocol_register.tsv` and equals the refusal's fix; it cites PROT-AGE-05, PROT-DMA-01, PROT-AGE-01, PROT-AGE-03, PROT-AGE-06 (dark control), PROT-SURF-01, PROT-AGE-07, PROT-SOL-01, PROT-TACK-01; residual: the MR47 field-time mapping, thresholds and duty (OPEN-OWN-11), polyol class (OPEN-OWN-10) |
| passport (fchem-gym, M1) | Absent, naming the owner crate (BD-100); the runner writes the receipt |

`protocol_register.tsv` is the §23.3 id list (36 ids) the plan's ids are checked against until BD-086.07's
`protocol.check` (M1). A green J-B-02 says nothing about service life: only that the question was refused with the
expected code and a well-formed plan citing registered ids. The plan's costs are illustrative.
