# G-ID-05 — Content-Addressed Registry & fs-matdb Round-Trip (BD-043)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `fchem-registry 68/68 PASS (full 32-byte joins, G-WEDGE-00 row 3)`
- **Artefact:** `docs/delivery/BD-043/gate_evidence.json`
- **Artefact Digest:** `b3:6aed6e036606f82b108ccf7245f7ca9667a51be16a743c32621a675f50b28677`
- **Commit:** `bb7196b732adb72d0ad4bbfaa8cbee4185856fa1`
- **Date:** `2026-12-10`

## Notes

Full 32-byte Id<K> joins, phase vocabulary, and fs-matdb round-trip.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
