# G-ID-02 — Method-Keyed Tg & Seed-v1 Rekey (BD-055)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `fchem-packs g_id_02: 5 passed, 0 failed, 0 ignored`
- **Artefact:** `docs/delivery/BD-055/gate_evidence.json`
- **Artefact Digest:** `b3:58b23da50c905a7460cb0440f1791886e1d396f15d0c0abab0c15caed859312e`
- **Commit:** `30adb7000d441d10922b702347518be064d109d1`
- **Date:** `2026-12-26`

## Notes

Method-keyed Tg key family preserving mandatory *_known axes.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
