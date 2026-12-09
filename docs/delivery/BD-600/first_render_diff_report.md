# BD-600.10 / BD-600.13 First-Render Difference Report

- **Schema:** `fchem.bd600-first-render-diff.v1`
- **Plan source:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (with `ADR-127` / `OPEN-DATA-10` integrated at `3c3c9e4` / `e13d272`)
- **Typed spec directory:** `plan/spec/` (18 normative record kinds; `1,226` total records; `spec_blake3 = b3:9ccc17aa...`)
- **Rendered directory:** `plan/rendered/` (14 deterministic §56.7 item 6 registers; `xtask plan check --rendered --require-scope` = `PASS G-VV-102: 0 compiler findings`, `0` register drift findings)

## 1. Rendered Registers Inventory (14 of 14)

| # | Rendered File | Lines | Bytes | BLAKE3 | Record Count / Summary |
|---|---|---:|---:|---|---|
| 1 | `plan/rendered/sec29_6_refusal_catalogue.md` | 259 | 110,676 | `b3:fbd5851795d0f8a...` | 254 canonical `FCHEM-*` refusal codes (+ aliases) |
| 2 | `plan/rendered/sec41_4_fd_ledger.md` | 24 | 3,638 | `b3:4281d679eb013e7...` | 19 §41.4 rows (`FD-01`..`FD-18` + grouped `FD-19…35`) |
| 3 | `plan/rendered/sec44_crates.md` | 42 | 6,714 | `b3:8f10a20e97d138f...` | 37 §44 / §54.11 crate rows |
| 4 | `plan/rendered/sec46_6_host_classes.toml` | 28 | 540 | `b3:04d71b0cd38fac2...` | §46.6 host classes (`hard-os` vs `cooperative`) |
| 5 | `plan/rendered/sec48_cg_rows.md` | 79 | 32,164 | `b3:77b12ea0909b587...` | 74 §48 CG rows (`M0=29, M1=18, M2=17, M3=10`) |
| 6 | `plan/rendered/sec50_gate_register.md` | 269 | 55,406 | `b3:61378fb2f6de830...` | 264 defining gate records (`190` §50 + `74` §48 CG) |
| 7 | `plan/rendered/sec51_kill_register.md` | 87 | 33,874 | `b3:b6a7fe1ffe62544...` | 82 §51 kills (`81` active, `1` superseded tombstone `KILL-WEDGE-03`) |
| 8 | `plan/rendered/sec53_open_register.md` | 139 | 33,487 | `b3:fda49b7f0ac2008...` | 134 §53.1 + §53.2 OPEN items (incl. `OPEN-DATA-10` `closed_by: ADR-127`) |
| 9 | `plan/rendered/sec54_phase_tables.md` | 12 | 10,320 | `b3:da2b12dcd40b899...` | 7 phase tables (`M0`..`M6`) synced to defining §37.5 wedge exits |
| 10 | `plan/rendered/sec55_1_work_packages.md` | 46 | 9,089 | `b3:f935db511c45c65...` | 41 work packages (`Draws on` derived purely from §56 bead edges) |
| 11 | `plan/rendered/sec56_beads.md` | 263 | 37,177 | `b3:40392522d4b0919...` | 258 §56 beads, `694` typed edges (`548` science, `146` policy/resource) |
| 12 | `plan/rendered/import_beads.tsv` | 260 | 28,651 | `b3:7cbb22bf866c9ef...` | 258 deterministic bead import rows (`import_beads.py verify` = `VERIFY OK`) |
| 13 | `plan/rendered/branch_manifests.toml` | 36 | 1,321 | `b3:93980a1d5d0d56a...` | Branch condition manifests (single-ISA, dual-ISA, KILL-WK-03) |
| 14 | `plan/rendered/appendix_k_index.md` | 1,241 | 65,765 | `b3:88018f07cd3e520...` | 1,236 derived Appendix K index entries across all 18 normative kinds |

## 2. First-Render Parity Audit vs `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`

| Family | Spec Count | Missing in Plan MD | Differences & Dispositions |
|---|---:|---:|---|
| Gates (§50 + §48 CG) | 264 | 0 | Exact 100% ID parity (264/264 present in plan; 29 M0 CG rows match `g_vv_staging.toml` 29/29) |
| Kills (§51.1) | 82 | 0 | Exact 100% ID parity (`KILL-WEDGE-03` tombstone preserved with `superseded_by`) |
| OPEN items (§53.1 + §53.2) | 134 | 0 | Exact 100% ID parity (`OPEN-DATA-10` closed by `ADR-127` synced in both plan and spec) |
| ADRs (App. J) | 81 | 1 (`ADR-004-AMENDED`) | **Reproduced & accounted for:** `plan/spec/adrs.toml` normalizes the plan's `ADR-004 (amended)` row to identifier `ADR-004-AMENDED` so every TOML record has a unique primary key (`ADR-004` + `ADR-004-AMENDED`). All other 80 ADRs (`ADR-001..ADR-127`) match verbatim. |
| Beads (§56) | 258 | 0 | Exact 100% ID & edge parity (`258` beads, `694` edges; `check_beads_dag.py` `ALL OK`, `cycles=0`, `topo_order_violations=0`) |
| Refusal codes (§29.6) | 254 | 0 | Exact 100% ID parity (`254/254` present in plan) |

## 3. Recorded Hand-Offs (BD-600.13)

- `xtask plan schedule`, `registries/capacity.toml`, and `G-PORT-102` → **BD-601**
- Evidence-dependency consequence query (`--consequences`) and `G-VV-101` → **BD-610**
- Activation of the 29 M0 gates and publication of all 74 CG rows → **BD-063**
- Completed M0 exit record (`G-WEDGE-00`) → **BD-075**
- §56.1 graph predicates (`check_beads_dag.py`, `import_beads.py`) → **BD-003**
- Replay capsules and §29.7 → **M3 / ADR-119**
- Human prose in `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` remains human-authored; only the 14 §56.7 item 6 registers under `plan/rendered/` are generated.
