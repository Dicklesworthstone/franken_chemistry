# G-DATA-01-02 — NL-01..08 Corpus Integrity & Provenance Lineage (BD-053)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `fchem-packs cg0_09_lint: 5 passed, 0 failed, 0 ignored; fchem-packs g_data_02: 4 passed, 0 failed, 0 ignored`
- **Artefact:** `docs/delivery/BD-053/gate_evidence.json`
- **Artefact Digest:** `b3:36e2927f7cbef26361197d51bbb97ed177223c83886e681329b5ef49d0435ac4`
- **Commit:** `30adb7000d441d10922b702347518be064d109d1`
- **Date:** `2026-12-26`

## Notes

Measured corpus hygiene: no computed values, lab-acquisition lineage roots.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
