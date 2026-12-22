# G-DATA-16 Gate Evidence Record (BD-127.10)

- **Candidate revision:** `2901282c2f01b6b798b73376ea6c473232b7a7e0`
- **Date:** `2026-12-20`
- **Execution-input digest:** `b3:d31eebb70200c97d87f1f7b3b1761f8c96c27dd789b663e3d2b4eb88c8b5dfa4`
- **Machine-readable candidate-bound record (BD-063 form):** `docs/delivery/BD-127/g_data_16_evidence.json` (`b3:96e0332b959a21792e72e2787f41034e45b79302336053db2f7dbb5dfaeb8d3b`)
- **RCH run (`rch-worker`, RULE 1.1):** `j-30162036042236320-rch-worker`
- **Ledger status:** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)
- **Status:** `PASS` (all admitting destinations receive identical per-file BLAKE3; `UpstreamStaging` remains unexercised for `parity-unverified` packs under `OPEN-DATA-10` and verified byte-identical on parity-pinned fixtures in `BD-127.05`).
- **Arms (CGR-06):**
  - Planted (`FAIL`): `crates/fchem-packs/tests/g_data_16_05.rs::g_data_16_planted_destination_header_field_fails`
  - Honest (`PASS`): `crates/fchem-packs/tests/g_data_16_05.rs::g_data_16_honest_identical_blake3_across_destinations_passes`
