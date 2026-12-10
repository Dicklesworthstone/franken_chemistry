# G-SUB-105 — Pin Integrity & Read-Only Upstream Audit (BD-605)

- **Outcome:** `Pending`
- **Method:** `measured`
- **Value:** `OPEN/FAIL (exit 1): upstream-audit cargo rustdoc crashed missing .rch-tmp/frankenscipy sibling`
- **Artefact:** `docs/delivery/BD-605/upstream_audit_report.json`
- **Artefact Digest:** `b3:1a86f5c55d4fbaa9c73165d07dc2a19b3863871355942f4a4a255e64191b29f6`
- **Commit:** `bb7196b732adb72d0ad4bbfaa8cbee4185856fa1`
- **Date:** `2026-12-10`

## Notes

BD-605.07/.08/BD-605 honestly reopened pending live-repo exit-0 audit; unit/arm tests pass in xtask.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
