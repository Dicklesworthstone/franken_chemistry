# G-ID-05 — Content-Addressed Registry & fs-matdb Round-Trip (BD-043)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `fchem-registry g_id_05: 4 passed, 0 failed, 0 ignored; fchem-registry matdb_pack_round_trip: 2 passed, 0 failed, 0 ignored`
- **Artefact:** `docs/delivery/BD-043/gate_evidence.json`
- **Artefact Digest:** `b3:22753f3f920016087bf45a0ab0871f9dfab3dd3fc2333a1698e8e9d6f2dc8038`
- **Commit:** `30adb7000d441d10922b702347518be064d109d1`
- **Date:** `2026-12-26`

## Notes

Full 32-byte Id<K> joins, phase vocabulary, and fs-matdb round-trip.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
