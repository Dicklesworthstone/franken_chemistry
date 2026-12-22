# G-DATA-92 Gate Evidence Record (`BD-556.08`)

- **Gate:** `G-DATA-92` (Composite scientific object, mandatory extension detection, downgraded views, compatibility matrix; §32.10, §32.11, §50.1, `INV-DATA-92`, `INV-CLM-03`, `L22`)
- **Owner:** `fchem-pack` (`crates/fchem-packs`; parent bead `BD-556`)
- **Candidate revision:** `2901282c2f01b6b798b73376ea6c473232b7a7e0`
- **Execution-input digest:** `b3:eb1bc4f547a3881a9cc850171800bdf4570de2585f09706b52e14203fe9f0a3a`
- **Date:** `2026-12-21`
- **RCH job:** `j-30162036042237092-rch-worker`
- **Machine-readable record:** `docs/delivery/BD-556/gate_evidence.json` (`b3:e2d6ce0518cd9e82b30dc81fd4549238bd3d884afd01da1a8d0d7a0c0411962f`)
- **Status:** `PASS` (all arms live; candidate-bound BD-063 form; stale copies report `PENDING`)
- **Fallback (§50.1):** Gate stays red; export waits (OPEN-DATA-91) (§50.1).
- **Ledger ingestion:** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)

## Arms

| Arm | Planted defect (must FAIL) | Planted test / outcome | Honest test / outcome | Artefact (`test_file_blake3`) | Commit & Date | Value |
|---|---|---|---|---|---|---|
| `strip-extension` (`uncertainty_ext`, `protocol_ext`, `rights_ext` / L22) | Permission-keeping consumer drops extension and retains claim's permission | `crates/fchem-packs/tests/g_data_92.rs::g_data_92_arm1_strip_extension_planted_permission_keeping_fails` (`FAIL`) | `crates/fchem-packs/tests/g_data_92.rs::g_data_92_arm1_strip_extension_honest_refuses_and_downgrades` (`PASS`) | `crates/fchem-packs/tests/g_data_92.rs` (`b3:7d4bf10914d1c38edb0e1801073efc0598ea00a4821076076029cb9ca9be481f`) | `2901282c2f01b6b798b73376ea6c473232b7a7e0` / `2026-12-21` | All 3 extensions refuse `FCHEM-DATA-EXTENSION-MISSING` and emit `Downgraded` + `LossReport` withdrawing permissions |
| `covariance-only-change` | Compiled-bytes-only (`pack.bin`) seal ignoring covariance edit | `crates/fchem-packs/tests/g_data_92.rs::g_data_92_arm2_covariance_only_change_planted_compiled_only_seal_fails` (`FAIL`) | `crates/fchem-packs/tests/g_data_92.rs::g_data_92_arm2_covariance_only_change_honest_moves_composite_and_seal` (`PASS`) | `crates/fchem-packs/tests/g_data_92.rs` (`b3:7d4bf10914d1c38edb0e1801073efc0598ea00a4821076076029cb9ca9be481f`) | `2901282c2f01b6b798b73376ea6c473232b7a7e0` / `2026-12-21` | `pack.bin` unchanged while `composite_digest` and `CorpusSeal` both move |
| `old-schema-round-trip` | None (§32.10 names no planted defect for this arm) | — | `crates/fchem-packs/tests/g_data_92.rs::g_data_92_arm3_old_schema_round_trip_honest_full_loss_report` (`PASS`) | `crates/fchem-packs/tests/g_data_92.rs` (`b3:7d4bf10914d1c38edb0e1801073efc0598ea00a4821076076029cb9ca9be481f`) | `2901282c2f01b6b798b73376ea6c473232b7a7e0` / `2026-12-21` | Oldest schema `fchem.composite-manifest.v0-legacy` emits full `LossReport` and refuses lossy reverse |

## E2E Evidence (`BD-556.07`)

- `crates/fchem-packs/tests/e2e_prony_strip.rs::e2e_prony_strip_emit_downgrade_reread_and_deterministic_replay` (`b3:7348db902897462bb9b6294eb5567b5043a4728aa38946aa82e116cf009d706c`): Prony `constitutive-v1` card emitted via `BD-127.03`, stripped via `fchem-pack downgrade --strip uncertainty_ext`, re-read refusing `FCHEM-DATA-EXTENSION-MISSING`, deterministic JSON-lines replay verified.

## Stale-Binding Verification

Verified via `python3 -I docs/delivery/BD-556/verify_g_data_92.py docs/delivery/BD-556/gate_evidence.json 2901282c2f01b6b798b73376ea6c473232b7a7e0`: candidate-matching record returns `PASS`, while mutating either the top-level commit or a single arm commit returns `PENDING` (never `PASS`).
