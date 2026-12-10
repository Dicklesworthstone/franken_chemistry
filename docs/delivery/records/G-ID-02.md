# G-ID-02 — Method-Keyed Tg & Seed-v1 Rekey (BD-055)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `5 seed-v1 rekey.v1 records injective/idempotent; KILL-ID-01 caught`
- **Artefact:** `docs/delivery/BD-055/gate_evidence.json`
- **Artefact Digest:** `b3:dff441a4a2f81c53b8d22edc755064a0bb65e981f3b8159a72d4eb6dd267fcff`
- **Commit:** `6d029021c4901d9a26ac8a67d93860405972db92`
- **Date:** `2026-12-10`

## Notes

Method-keyed Tg key family preserving mandatory *_known axes.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
