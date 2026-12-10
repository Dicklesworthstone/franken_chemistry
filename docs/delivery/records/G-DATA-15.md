# G-DATA-15 — Exact Formulation Simplex & PU-CONV-1 (BD-041)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `fchem-formulation 179/179 PASS; 32-slot closure p50=10.710us <= 20us`
- **Artefact:** `docs/delivery/BD-041/gate_evidence.json`
- **Artefact Digest:** `b3:0e4b52a1f779f8fbcd47296f5e52cfd6f21cf8dd805309fbb969daa0242a74db`
- **Commit:** `6d029021c4901d9a26ac8a67d93860405972db92`
- **Date:** `2026-12-10`

## Notes

Exact rational simplex, water-aware PU-CONV-1, CG0-03/04, CG3-07.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
