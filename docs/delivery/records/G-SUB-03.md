# G-SUB-03 — Stack Lock Integrity (BD-020)

- **Outcome:** `Pending`
- **Method:** `measured`
- **Value:** `OPEN/FAIL (exit 1): fchem-oed-probe confinement (4 findings) + .deps/ git repos absent on rch worker`
- **Artefact:** `docs/delivery/BD-020/stack_lock_report.json`
- **Artefact Digest:** `b3:a9828f772a82a2dc1db54dbdc548655888f1435670edaad7dd2da4e7f145867b`
- **Commit:** `bb7196b732adb72d0ad4bbfaa8cbee4185856fa1`
- **Date:** `2026-12-10`

## Notes

BD-020.08/.18/BD-020 honestly reopened pending live-repo exit-0 run; unit/arm tests pass in xtask.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
