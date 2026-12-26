# G-SUB-03 — Stack Lock Integrity (BD-020)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `xtask check-stack-lock: 9 workspaces, 20 rows, 0 findings; the merge lane's check and its planted and honest arms pass at the same revision`
- **Artefact:** `docs/delivery/BD-020/stack_lock_report.json`
- **Artefact Digest:** `b3:20425063ff53a2526d5689facf572a94e941ed92136e44ce427211ac8f1bb920`
- **Commit:** `30adb7000d441d10922b702347518be064d109d1`
- **Date:** `2026-12-26`

## Notes

Live BD-020.08 run exited 0 across all 9 active workspaces with 0 findings after exempting off-graph probe/smoke members from main/worker confinement; BD-020/gate_evidence.json verifies all planted and honest arms.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
