# G-DATA-95 — Part VII Acquisition Lead Eligibility (BD-561.01-.04/.06/.07)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `3 sealed lead reports (0 counted before pass); BD-561.05 emails honestly QUEUED`
- **Artefact:** `docs/delivery/BD-561/gate_evidence.json`
- **Artefact Digest:** `b3:9d6ec7c63a58cceb84dffeb4dfe9ae89bba7bf3a9503003df7920227b743d7a1`
- **Commit:** `bb7196b732adb72d0ad4bbfaa8cbee4185856fa1`
- **Date:** `2026-12-10`

## Notes

Palle 2023, Serrano 2021, Vevere 2025 eligibility reports; emails remain QUEUED pending owner send.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
