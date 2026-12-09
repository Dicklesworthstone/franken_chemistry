# FW-50 Close-Out Receipt — Week-1 Owner Unblock, Sealed CC-BY-4.0 Corpus & Rule-0 ADRs

> **Epic:** `FW-50` (`fc-fw-50-unblock-chemdb-adr-5uflt`, `track:barbell-4w`) — **COMPLETE (`7/7` children)**
> **Anchor commit:** `ac4612180a41def1b3e0403b757bae8fefb7c033` (`main == master == origin/main == origin/master`; `0` deleted files)
> **Delegation custody:** `custody: cooperative` (`AGENTS.md` Rule-0 written owner delegation dated `2026-12-08T23:17:14-05:00` / `2026-12-09T04:17:14Z`, revocable by owner at any time; zero forged human signatures; zero file deletions; zero external emails sent)

---

## 1. Sibling Closure Matrix (`FW-50.01`–`FW-50.07`)

| Bead | ID | Status | Key Verification & Receipt |
|---|---|---|---|
| `FW-50.01` | `fc-fw-50-unblock-chemdb-adr-5uflt.1` | `closed` | `ADR-124` & `ADR-126` ratified (`custody: cooperative`); `plan/rendered/` 14/14 byte-identical (`j-30145091876159629`, `plan_compiler` 5/5); unblocked `BD-003`..`BD-010`, `BD-070`, `BD-139`, `BD-071.01`–`.06`, `BD-550.11`. |
| `FW-50.02` | `fc-fw-50-unblock-chemdb-adr-5uflt.2` | `closed` | `ADR-125` ratified (`max_live 2 -> 5`, off-graph Barbell probes); `check-schedule` PASS (`12/12` crates, `5/5` probes). |
| `FW-50.03` | `fc-fw-50-unblock-chemdb-adr-5uflt.3` | `closed` | Staged `fchem-pcm-ma11101896` & `fchem-pcm-polym13121987` (`verify_fw50_02_03_04.py` 3/3 planted negatives rejected; Elsevier `10.1016/j.est.2024.110675` excluded). |
| `FW-50.04` | `fc-fw-50-unblock-chemdb-adr-5uflt.4` | `closed` | Staged `fchem-pu-polym13081255` & `fchem-pu-ijms23147904` (`verify_fw50_02_03_04.py` 3/3 planted negatives rejected; `D1` `n.d.` preserved). |
| `FW-50.05` | `fc-fw-50-unblock-chemdb-adr-5uflt.5` | `closed` | Independent second curator (`2b91487a`) verified `345/345` claims against PMC JATS XML, excluded `D1` `PUF-PCM5.0.cp_apparent` prose unit typo (`ANOMALIES.md`, `FCHEM-CLM-ANOMALY-OPEN`), and sealed **4** `T-OPEN` packs (`344` verified claims, `121` observations, `0` quarantined bytes) into `data/chemdb/` (`j-30145091876159655`, `j-30145091876159661`, `j-30145091876159707`, `j-30145091876159750`, `j-30145091876159778`). |
| `FW-50.06` | `fc-fw-50-unblock-chemdb-adr-5uflt.6` | `closed` | `probes/r002-tierb` post-Stage-0b `clippy -D warnings` `exit=0` (`j-30145091876159688`, `vmi1167313`, `192` crates), `BD-008.02` 7/7 arms PASS on committed `ac461218` (`j-30145091876159778`, `vmi1264463`, bit-exact closure `b3:a4b8ece9…`), `Cargo.lock` unchanged `b3:14d0ea63…`, `BD-008.01`–`.05` & `BD-008` closed cleanly over closed `BD-004`. |
| `FW-50.07` | `fc-fw-50-unblock-chemdb-adr-5uflt.7` | `closed` | This close-out receipt, `verify_fw50_closeout.py` (100% BLAKE3 + planted corrupt-digest negative + monotonic log timestamps), `xtask` sweep (`j-30145091876159787`), and `import_beads.py verify`/`lint`. |

---

## 2. Sealed Corpus Summary (`data/chemdb/` & `data/chemreg/`)

- **Before `FW-50.05`:** `data/chemdb/` contained **0** packs (`SEAL` empty store).
- **After `FW-50.05`:** **4** two-curator verified `CC-BY-4.0` (`T-OPEN`) literature packs, **344** verified claims, **121** observations, **0** computed rows (`NL-01`), **0** quarantined bytes (`rg -a 10.1016 data/chemdb` = 0 hits):
  - `data/chemdb/SEAL` inner seal: `b3:38207b744708c50bb2d7ca91d62a990358c1b0b54126fe2c4c6aa88f10206703`
  - `data/chemreg/SEAL` inner seal: `b3:2bb1444985c0e670f238efb4662b30cb88ae14a5cc88e760b356f00c65cfdbc3` (`5` records, `63` files)
- **Live corpus checks on committed `ac461218`:**
  - `xtask check-corpus-licenses --tracked-list` (`j-30145091876159778`): **13/13 PASS**, `not live: []`, `0` findings across `2,428` artefacts.
  - `fchem-pack seal --root .` & `fchem-pack lint --root .` (`j-30145091876159750`): `4/4` pass, `0` findings.
  - `cargo test -p fchem-packs --test fw50_emit_ccby_packs` (`j-30145091876159707`, `j-30145091876159750`): unconditional committed byte-identity + planted negatives PASS.
  - `cargo test -p fchem-packs --test g_data_93 --test sealed_corpus` (`j-30145091876159661`): `10/10` + `4/4` PASS.

---

## 3. Verified Artifact Digest Table (BLAKE3)

Every row below is verified byte-for-byte by `docs/delivery/FW-50/verify_fw50_closeout.py`.

| Artifact | BLAKE3 | Purpose |
|---|---|---|
| `docs/adr/ADR-124-bd-003-01-canonical-branch.md` | `b3:1a0ccaf1610652e5d4fc9b517082f4641d86f2ec4bdb5c67518f171e2cfeb59f` | ADR-124 ACCEPTED (BD-003.01 Option A, Rule-6 Option A, M0 OPEN-OWN defaults; custody: cooperative) |
| `docs/adr/ADR-125-rule0-offgraph-abinitio-probes.md` | `b3:e765a0557a12bcaca1fa051c5eda7c02492c3a9318d5217c3ba900c3d3ebed6c` | ADR-125 ACCEPTED (Rule-0 off-graph Barbell probes, max_live 2->5) |
| `docs/adr/ADR-126-month6-open-own-defaults.md` | `b3:000f8dd85f359d757a06dc50cc5a3ec94f4439b3c546ca1a6ab5cb3b055faf32` | ADR-126 ACCEPTED (Month-3 OPEN-OWN-06 & Month-6 OPEN-OWN defaults; OPEN-OWN-13(a)/40..43 open) |
| `plan/spec/adrs.toml` | `b3:b16c24f8a19408fde03fa31e7f1d932223ff04bd87cfd48cb11b1aef13a23a78` | 80 registered ADRs (ADR-124..126 added) |
| `plan/spec/open_items.toml` | `b3:a803cc1f3b5ad01237f3405d753eb546449fed21246fa73632324dbd6746f5ca` | 134 OPEN items (13 full OPEN-OWN-* rows + OPEN-OWN-13(b–f) closed by ADR-124/126; OPEN-OWN-01 earlier by ADR-120; 5 remain open) |
| `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | `b3:7c4f200d2ac73b73d63c2ae77573709a4614057874a35f7875fc898bcc4eea41` | Specification synchronized (App. J/K, §53.2; check_plan_ids + check_beads_dag ALL OK) |
| `registries/schedule.toml` | `b3:0aede4d4d030ab9426a214b1b17d718802410610ee5fdb7c725ee548d3059ce5` | live_probes = 5/5 (max_live = 5 per ADR-125) |
| `docs/delivery/CI.md` | `b3:d5fbb2cd2436637a9ac29742b75af332317f9f12d87c162865ef64ef2e83e4e0` | Option-A integration, CAS merge rule, and ac461218 merge log |
| `data/chemdb/SEAL` | `b3:414a219dff434cf4cf3aca5c6c65f282c1d644753c3d1b652d96dc8b20cc01e2` | Sealed data/chemdb/ (4 T-OPEN packs, 344 verified claims, 121 obs; inner seal b3:38207b744708...) |
| `data/chemreg/SEAL` | `b3:8bd95b46f35faee18c2e97423d9d02a66ad01eb57bef91435e92407bb817d83a` | Sealed data/chemreg/ (5 records, 63 files; inner seal b3:2bb1444985c0...) |
| `data/chemreg/rights/fchem-pcm-ma11101896.toml` | `b3:6d3e582093ffee85f012aaebeb483ded84bef5b65dfe6c9007c46f1f4d2ff405` | Two-curator RightsRecord T-OPEN (10.3390/ma11101896, PMC6212961, 87 claims, 30 obs) |
| `data/chemreg/rights/fchem-pcm-polym13121987.toml` | `b3:6691d11f9363cca19b50dcb3345e766335bf4413554be9e3dd867df193207a5d` | Two-curator RightsRecord T-OPEN (10.3390/polym13121987, PMC8235355, 75 claims, 17 obs) |
| `data/chemreg/rights/fchem-pu-polym13081255.toml` | `b3:3f3f7cdcdc32e6b6ff2d0c9d6a24f15f0e4b3a21ce8161da8c9442b6d3984bed` | Two-curator RightsRecord T-OPEN (10.3390/polym13081255, PMC8069015, 77 claims, 36 obs) |
| `data/chemreg/rights/fchem-pu-ijms23147904.toml` | `b3:60e9d28b676145672a6a85e065897231ec96716ddfad4bd7dac87deb51dffcde` | Two-curator RightsRecord T-OPEN (10.3390/ijms23147904, PMC9318307, 105 claims, 38 obs) |
| `data/chemdb/fchem-pcm-ma11101896/pack.bin` | `b3:9218b0028b70f7c7a7f4edb8305f9f832d18b5823619492c5f57113436da9d84` | Sealed binary pack fchem-pcm-ma11101896 (87 verified claims) |
| `data/chemdb/fchem-pcm-polym13121987/pack.bin` | `b3:5e2ed03bde977be12ff1cd0d9cbc7787ebfb7e8f59783823cfe346fa737d19f2` | Sealed binary pack fchem-pcm-polym13121987 (75 verified claims) |
| `data/chemdb/fchem-pu-polym13081255/pack.bin` | `b3:ff13c200eb556b5840ee55d305b6b9118a009e197ce7f3a1e9cc817d29e12cfe` | Sealed binary pack fchem-pu-polym13081255 (77 verified claims) |
| `data/chemdb/fchem-pu-ijms23147904/pack.bin` | `b3:6acd82f5e1ed0a57884bfd0ad3a9e991032c7bde78ffa1571aa42f93629db52a` | Sealed binary pack fchem-pu-ijms23147904 (105 verified claims) |
| `data/journeys/j-a-01-touch/anchors_ccby.toml` | `b3:e33816f8adbed9f489ddf013ffd50ddbce0d02da411197af6496a1d7e55b7ef4` | Additive J-A CC-BY-4.0 literature anchor manifest |
| `data/journeys/j-b-01-network/anchors_ccby.toml` | `b3:a33ea1274b9c2f06a01c24c55dbbbf8d4c8e914e7a9e0982c8fa8163aaa0920e` | Additive J-B CC-BY-4.0 literature anchor manifest |
| `docs/delivery/BD-056/corpus-licences.receipt` | `b3:03b3fe3e4e6667ddfad7d34b34052f8867182fdc7dc3dc1dce875983bc5b407f` | G-DATA-06/G-DATA-93 check-corpus-licenses PASS receipt (13/13 live, 0 findings) |
| `docs/delivery/BD-056/seal_record.toml` | `b3:aeaeb4bbc6b85a4c2478aef1192dc8b5bd217bc05e1f38ec672828a64d7517a2` | Corpus seal record indexing 4 packs & two-curator provenance |
| `docs/delivery/FW-50/ANOMALIES.md` | `b3:6d801eaaf9e358e468fd3dc817ea4876d6cf85fc98f3a1bb216a72978692c18a` | D1 anomaly exclusion (PUF-PCM5.0.cp_apparent 5242 J/kg/K prose typo -> FCHEM-CLM-ANOMALY-OPEN) |
| `crates/fchem-packs/tests/fw50_emit_ccby_packs.rs` | `b3:af7c5762b848b5d5ac5ae3c3f9f1a02c57ba4b3a6f899da61b46b05b2fa3c092` | Unconditional byte-identity + NL-01/T-QUARANTINE negative test suite |
| `docs/delivery/BD-008/G-WK-00_PROBE_RECEIPT.md` | `b3:8819a5fb3cf2f35c54e6c9db92f59b8bb7084b346ef0903d10f269cc13475331` | BD-008 / G-WK-00 CLOSED PASS receipt on committed ac461218 |
| `docs/delivery/BD-008/bd_008_02_log.jsonl` | `b3:89afa2f1ac0b2351e551d25a9b7fb4b652564bfb2d18f565c516a8b9920a9005` | BD-008.02 7/7 arms PASS on committed ac461218 (j-30145091876159778) |
| `docs/delivery/BD-008/log.jsonl` | `b3:5a67ce9c3b3cdd9b7b1a708ab0858e6926fbf5ab99c43ad8bed2ef2e3e650c6d` | BD-008 16-row log including j-30145091876159688 clippy & close-out |
| `probes/r002-tierb/Cargo.lock` | `b3:14d0ea63e7a9a6c0848ee3a1400e33e67314ef938225b80f640e961ccaad2d89` | Immutable G-WK-00 lockfile (unchanged across all --locked commands) |
| `probes/r002-tierb/examples/ja_cyclic_hysteresis_experiment.rs` | `b3:bff25fd41b73a673f79a3453d21cbc785ff1b1b7385dbdccedacf6e9cf13d097` | Stage-0b equilibrated J-A experiment verified clippy -D warnings exit=0 |
| `docs/delivery/BD-014_CROSSLINKED_PU_SERIES.md` | `b3:a2ef76dd2889f3bdd7e99c189c01d374e8b46ac9c79c8d246d4a32de0acd43f0` | Immutable BD-014 baseline (unmodified) |
| `docs/delivery/BD-015_PCM_COMPOSITE_DOIS.md` | `b3:2ee05fe8f6a5ddcb00363fefb74dd28f889013e7dcdc9e6a12786ca0a39e2e7e` | Immutable BD-015 baseline (unmodified) |
| `Cargo.lock` | `b3:250221a65b6b566888414a041495dca95f3ef88b4e4e165b1683ea1bb855118d` | Root workspace Cargo.lock (immutable baseline) |
| `franken-stack.lock` | `b3:30a95a3250504502afd1308aba5663971530d89fe22f273a1a6caaaec1367c66` | Pinned FrankenSuite stack lock (BD-004) |
| `upstream.lock` | `b3:0524d39c8eef528627280b3c0bf1837781d26f7d02dd2db4bda317b9d4d85d54` | Upstream lock (immutable baseline) |

---

## 4. Epistemic, Non-Deletion & Integrity Checks

- **Epistemic discipline (`§6.0`, `NL-01`, `NL-05`):** Zero computed outputs entered `data/chemdb/`; all probe outputs remain strictly `Estimated` (`admitted: false`, `grants: []`); `xtask check-color` (`j-30145091876159750`, full 12-crate rustdoc) passed with `0` findings and verified single `AdmissionVerifier` (`INV-CLM-02`).
- **Rule 1 non-deletion:** `deleted_files == 0` across all commits (`BD-111.05`, `BD-119.02`, `crates/.ee` untouched).
- **Bead DAG & parity:** `check_plan_ids.py` (`dup_in_K=0, cycles=0, topo_order_violations=0`), `check_beads_dag.py` (`ALL OK`), `import_beads.py verify` (`258` plan beads, `694` edges, `3,107` issues), `import_beads.py lint --decomposed` (`258/258` pass, `2,753` children, `0` problems), `br dep cycles` (`0`). Zero `--force` closures.
- **Still open by design:** `OPEN-OWN-13(a)` (TraPPE, Month 12), `OPEN-OWN-40` (Month 9), `OPEN-OWN-41..43` (Month 18); `BD-561.05` author emails & `UPSTREAM_ASKS.toml` remain `QUEUED`; `BD-181` is the sole remaining Week-1 bead ahead of `BD-016` (Week-1 exit).
