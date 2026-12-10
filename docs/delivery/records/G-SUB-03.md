# G-SUB-03 — Stack Lock Integrity (BD-020)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `xtask check-stack-lock exit=0 (9 workspaces, 20 rows, 0 findings on pinned .deps/ clones; all planted/honest arms PASS)`
- **Artefact:** `docs/delivery/BD-020/stack_lock_report.json`
- **Artefact Digest:** `b3:20425063ff53a2526d5689facf572a94e941ed92136e44ce427211ac8f1bb920`
- **Commit:** `6d029021c4901d9a26ac8a67d93860405972db92`
- **Date:** `2026-12-10`

## Notes

Live BD-020.08 run (j-30145446194185272-hz3) exited 0 across all 9 active workspaces with 0 findings after exempting off-graph probe/smoke members from main/worker confinement; BD-020/gate_evidence.json verifies all planted and honest arms.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
