# BD-192-WEEK2-DRAG — KILL-WEDGE-01 Week-2 Drag Check (BD-192)

- **Outcome:** `Historical(Week-2)`
- **Method:** `measured`
- **Value:** `Historical Week-2 record (6d029021, 2026-12-10): 8.13% FrankenSim drag (<20%), 0 wd open conflicts (<10), build-time 41.686 s, KILL-WEDGE-01 PASS`
- **Artefact:** `docs/delivery/BD-192/week2_record.json`
- **Artefact Digest:** `b3:0efa25b411c5e2e70bfb3f97c40eb4d0a525a470c2061861b6ede75b0b24b64a`
- **Commit:** `6d029021c4901d9a26ac8a67d93860405972db92`
- **Date:** `2026-12-10`

## Notes

The plan makes this check its own dated record, due once in week 2 (§56, BD-192). It stays at its true commit and is never
restamped as `PASS` at the M0 candidate. The monthly re-checks continue on BD-069's measurement (`BD-069-BUILD-TIME.md`).

Week-2 engineering drag check (hours.log.md, conflicts.toml, RISK-04, §54.0 rule 7 scope, week2_record.json).

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
