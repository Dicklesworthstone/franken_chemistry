# G-DATA-93 — Purpose-Specific Rights Records (BD-550)

- **Outcome:** `PASS`
- **Method:** `measured`
- **Value:** `fchem-packs g_data_93: 10 passed, 0 failed, 0 ignored`
- **Artefact:** `docs/delivery/BD-550/gate_evidence.json`
- **Artefact Digest:** `b3:c119541c6d1283fbcc0ad3d4f6b458beb334adab239037e560b9f6e31a533890`
- **Commit:** `30adb7000d441d10922b702347518be064d109d1`
- **Date:** `2026-12-26`

## Notes

Default-deny purpose evaluation, evidence/ Validate path, checks 9-10.

Per plan §50.0 (BD-059 / BD-074.01), M0 claim-row `gate_evidence` lives in `fchem-claims.json`;
this delivery record indexes the underlying measured delivery artefact without replacing `fchem-claims.json`.
