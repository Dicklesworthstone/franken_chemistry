# G-DATA-95 — Part VII Acquisition Lead Eligibility (BD-561.01-.04/.06/.07)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `3 sealed lead reports (0 counted before pass); BD-561.05 emails honestly QUEUED`
- **Artefact:** `docs/delivery/BD-561/gate_evidence.json`
- **Artefact Digest:** `b3:e538e5468b25901dcbde0b708d239746768215f6fbdaeb1a286923f4ba3868c8`
- **Commit:** `6d029021c4901d9a26ac8a67d93860405972db92`
- **Date:** `2026-12-10`

## Notes

Palle 2023, Serrano 2021, Vevere 2025 eligibility reports; emails remain QUEUED pending owner send.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
