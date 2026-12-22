# FW-68 close-out

2026-12-21, bead FW-68.05. All four child beads (`FW-68.01`, `FW-68.02`, `FW-68.03`, `FW-68.04`) were verified
against the current repository tree (`ff23c7b9a45520ae45f2a479a20ca12d35a5123a` + working-tree `FW-68.04`
integration tests), and all 40 rows of `docs/delivery/FW-68/log.jsonl` passed `xtask check-log --json`.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-68.01 | Every gate has a witness and the runner is in CI | Native CI registry and 108 named witnesses across 33 xtask subcommands + 45 CI tests verified on RCH `j-30155592936988839` (153/153 pass) and `j-30155592936988862` (9/9 units); web gates re-verified live via `bun run test:gates` (`check_web_gates.py`, 4/4 planted violations caught: `claims`, `language`, `priority`, `module`, site `b3:48c83be8...`) and `planning/tools/test_check_web_gates.py` (4/4 pass). | closed |
| FW-68.02 | Every gate is shown binding on CI and deploy | Deploy wrapper verifies complete merge ledger and fresh publication build before Wrangler (`docs/delivery/CI.md`); `web/src/build-checks.test.ts` (4/4 pass) proves omitting `checkEvidence`, `checkClaims`, or `checkUses` stops publication; `test_check_web_gates.py` (4/4 pass). | closed |
| FW-68.03 | Every surface is classified | `planning/tools/check_surfaces.py` classifies all 3,258 shipped surfaces (12 WASM exports, 3 binaries, 29 statement fns, 3,214 pub fns) into `docs/rigor/SURFACES.md`; `planning/tools/test_check_surfaces.py` (5/5 pass, including planted uncalled surfaces and code after `#[cfg(test)]`). | closed |
| FW-68.04 | No unexercised surface remains without a recorded reason | Wired all 5 unexercised public functions with honest + planted-wrong-output integration tests (`e_value` and `max_e_value` in `crates/fchem-claim/tests/sequential_eprocess.rs`, `GrantMacaroon::mint_from_grant_set` and `SelectionGrantOutcome::exploratory_label` in `crates/fchem-claim/tests/bd_451_a12_grant.rs`, `ExposureSignature::levy_l1_distance` in `crates/fchem-specimen/tests/exposure_signature.rs`). All 11 dormant surfaces in `docs/rigor/SURFACES.md` record explicit reasons and owners; `check_surfaces.py` exits 0 with 0 unexercised and 0 stale dormant. | closed |

## Reruns

| Command | Exit | Result |
| --- | ---: | --- |
| `python3 -IB planning/tools/check_surfaces.py` | 0 | 3,258 surfaces (12 WASM exports, 3 binaries, 29 statement fns, 3,214 pub fns); 0 unexercised, 11 dormant with reason+owner, 0 stale dormant |
| `python3 -IB -m unittest discover -s planning/tools -p 'test_check_surfaces.py' -v` | 0 | 5 passed, 0 failed |
| `python3 -IB -m unittest discover -s planning/tools -p 'test_check_web_gates.py' -v` | 0 | 4 passed, 0 failed |
| `cd web && bun test src/build-checks.test.ts` | 0 | 4 passed, 0 failed |
| `cd web && OUT_DIR=<fresh> bun run build && OUT_DIR=<fresh> bun run test:gates` | 0 | Site `b3:48c83be86ebd77d47ae7946e7c91efc45d1cebb124a7786fb640b9b260ed1dc0` clean; 4/4 planted web violations caught (`claims`, `language`, `priority`, `module`) |
| RCH `j-30162926291649468` (`rch-worker`, clean-overlay base `ff23c7b9a455`, overlay `6b8c8f12bf74`, tree `ca64a92b42ff`, 40.4s): `cargo test --locked --no-fail-fast -p fchem-claim --test sequential_eprocess --test bd_451_a12_grant -j 1` | 0 | 9 passed, 0 failed, 0 ignored (`bd_451_a12_grant` 4/4, `sequential_eprocess` 5/5) |
| RCH `j-30162926291649478` (`rch-worker`, clean-overlay base `ff23c7b9a455`, overlay `d35561b39117`, tree `ca64a92b42ff`, 3.3s): `cargo test --locked --no-fail-fast -p fchem-specimen --test exposure_signature -j 1` | 0 | 5 passed, 0 failed, 0 ignored (`fw_68_04_levy_l1_distance_honest_and_planted_mismatch` + 4 existing tests) |
| RCH `j-30162926291649446` (`rch-worker`, clean-overlay base `7192a9d25b42`, overlay `8f0a6a2e1323`, tree `a6687141a59a`, 47.9s): `cargo test --locked -p xtask --test g_inv_wedge_01_journeys` | 0 | 10 passed, 0 failed; `xtask check-log --json docs/delivery/FW-68/log.jsonl` passed over all 40 rows |

## Limits

- A kill witness shows a gate catches the planted violation, not every possible violation (`FW-68.01` No-claim).
- Release binding shows a failing gate stops release, not that the gate's scientific premise is complete (`FW-68.02` No-claim).
- Surface inventory classifies by name with comments removed; connected code is exercised, not proven (`FW-68.03` / `FW-68.04` No-claim).
- The 153-test native CI registry sweep (`FW-68.01`) was verified at `254810cc` (`j-30155592936988839`) and not re-run in full here; `xtask` integration tests and all web/surface/claim/specimen gates ran on the current tree.

## Hashes

Verify tracked evidence files from the repository root with `b3sum --check docs/delivery/FW-68/CLOSEOUT.b3`.
Check the 40 validated rows of `docs/delivery/FW-68/log.jsonl` (`b3:309b2fff7d1854e3e5d0408f8dfc851e5c31f585066407f65b17d9ff1443dcb2`).
