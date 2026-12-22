# G-DATA-05 Gate Evidence Record — Red Disposition (BD-127.10)

- **Candidate revision:** `2901282c2f01b6b798b73376ea6c473232b7a7e0`
- **Date:** `2026-12-20`
- **Execution-input digest:** `b3:d31eebb70200c97d87f1f7b3b1761f8c96c27dd789b663e3d2b4eb88c8b5dfa4`
- **Machine-readable candidate-bound record (BD-063 form):** `docs/delivery/BD-127/g_data_05_evidence.json` (`b3:9a1761c2068de850e034b1a475d95f2a16a58de050eadb890955e9ff6f909c2f`)
- **RCH run (`rch-worker`, RULE 1.1):** `j-30162036042236320-rch-worker`
- **Ledger status:** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)
- **Gate status:** **`RED` (`parity-unverified`; NEVER `PASS` under `OPEN-DATA-10` / `ADR-127`)**
- **Red disposition (§56.0 rule 4):**
  - **Owner:** `engineering`
  - **Date:** `2026-12-20`
  - **Acquisition:** `week-1 xtask build in .deps/frankensim (BD-181 / ADR-127); multi-family parity verification against pinned xtask binary`
- **Planted arms (live & failing, CGR-06):**
  - Re-ordered claims: `crates/fchem-packs/tests/g_data_16_05.rs::g_data_05_planted_reordered_claims_fails`
  - Dropped normalization receipt: `crates/fchem-packs/tests/g_data_16_05.rs::g_data_05_planted_dropped_normalization_receipt_fails`
