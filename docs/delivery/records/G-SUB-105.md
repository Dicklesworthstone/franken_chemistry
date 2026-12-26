# G-SUB-105 — Pin Integrity & Read-Only Upstream Audit (BD-605)

- **Outcome:** `Historical(2026-12-10)`
- **Method:** `measured`
- **Value:** `xtask upstream-audit exit=0 (frankensim pinned dca8bbb8 -> observed 66f0476a, 91 added / 0 removed / 562 changed, 653 scratch qual beads, 0 lock violations, sbh ok 73.1 GiB free)`
- **Artefact:** `docs/delivery/upstream-audit/2026-12-10.json`
- **Artefact Digest:** `b3:ece53af31cc24a47e9b2101c1a8447d9724bb1a25d020b18fa557066cd135586`
- **Commit:** `6d029021c4901d9a26ac8a67d93860405972db92`
- **Date:** `2026-12-10`

## Notes

The plan makes the upstream audit a weekly, dated report. This is the audit of 10 December at its own commit, and it is never restamped
as `PASS` at the M0 candidate. The integrity half, G-SUB-105 (a) and (c), runs on every candidate in the merge lane (`check-stack-lock`).

Live read-only BD-605.07 e2e audit against BD-010 V0 baseline exited 0 with all repo locks byte-identical; BD-605/gate_evidence.json verifies all G-SUB-105 planted and honest arms.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
