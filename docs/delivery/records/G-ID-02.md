# G-ID-02 — Method-Keyed Tg & Seed-v1 Rekey (BD-055)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `5 seed-v1 rekey.v1 records injective/idempotent; KILL-ID-01 caught`
- **Artefact:** `docs/delivery/BD-055/gate_evidence.json`
- **Artefact Digest:** `b3:8c5d4445b81475397a5080e470692cb2edd048f69b4116ca64adb70252f2fbcf`
- **Commit:** `bb7196b732adb72d0ad4bbfaa8cbee4185856fa1`
- **Date:** `2026-12-10`

## Notes

Method-keyed Tg key family preserving mandatory *_known axes.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
