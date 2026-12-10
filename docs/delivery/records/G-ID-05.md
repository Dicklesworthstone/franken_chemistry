# G-ID-05 — Content-Addressed Registry & fs-matdb Round-Trip (BD-043)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `fchem-registry 68/68 PASS (full 32-byte joins, G-WEDGE-00 row 3)`
- **Artefact:** `docs/delivery/BD-043/gate_evidence.json`
- **Artefact Digest:** `b3:e77149e0e70c1790bd7b2ac86fb7480f1232637f266a6fb48239f40e5e634a7c`
- **Commit:** `6d029021c4901d9a26ac8a67d93860405972db92`
- **Date:** `2026-12-10`

## Notes

Full 32-byte Id<K> joins, phase vocabulary, and fs-matdb round-trip.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
