# Dependency Admission and Week-1 G-SUB-01 / G-SUB-03 Baseline

> Beads: `BD-005` (`BD-005.01`, `BD-005.02`), `BD-007` (`BD-007.01`, `BD-007.02`), `BD-010` (`BD-010.01`).
> Plan references: §41.2, §41.4, §41.5, §41.6, §42.7, §44.1, §46.1, §50.1 (`G-SUB-01`, `G-SUB-02`, `G-SUB-03`).
> Recorded date: `2026-12-04`
> Build containment label: `build-containment: cooperative-exception` (under `ADR-120` / `OPEN-OWN-01`; see `docs/delivery/BUILD_PATH.md` and `docs/delivery/BD-003.07/g_sub_100_build_arm.toml`).
> Authority: `NoClaim` (substrate admission and dependency-closure record; mints no physical claim).

## 1. Build-Path and Source-Pin Binding (§41.5, §46.1)

- **Build-path disposition (`BD-003.08`):** `docs/delivery/BUILD_PATH.md` — `OPEN-OWN-01`'s cooperative exception (`ADR-120`, revocable; builds and tests through `rch` only; cooperative caps `jobs = 8`, `RAYON_NUM_THREADS = 8`, `RUST_TEST_THREADS = 8`, timeout ≤ 3600 s; no hard OS boundary qualified — `BD-003.06` `no-qualified-boundary`, `BD-003.07` `Unavailable`).
- **Toolchain (`ADR-013`):** `nightly-2026-08-31` (`rust-toolchain.toml`).
- **Foundation pin table (`franken-stack.lock`):**
  - `FD-01..05`, `FD-08..10`, `FD-15`, `FD-18`: `git+https://github.com/Dicklesworthstone/frankensim` @ `dca8bbb841e4f1303660983800cd6b8f6343fa16`
  - `FD-16`: `git+https://github.com/Dicklesworthstone/asupersync` @ `9c64d5d890577de8d5ae414adf8250c14bc196bd` (`version = "0.7.0"` via `[patch.crates-io]`)
  - `FD-20`: `git+https://github.com/Dicklesworthstone/franken_networkx` @ `ab73033517f47250ac9477148fc055f148e838b0` (`fnx-runtime` at default features only)
- **Harness workspaces (excluded from root `Cargo.toml`, not probes, zero logic):**
  - `tests/admission-smoke/` (`members = ["tier-a-smoke", "runtime-smoke"]`, `exclude = ["a-star-check"]`)
  - `tests/admission-smoke/a-star-check/` (standalone `[workspace]` for `BD-007` X-R1-8 metadata closure; see `docs/delivery/BD-007_X_R1_8_CLOSURE_REPORT.md`)

## 2. Committed Lockfiles and Lock-Discipline Verification (`BD-005.02`, AR05)

| Lockfile | BLAKE3 before | BLAKE3 after `--locked` checks | Unchanged |
|---|---|---|---|
| `Cargo.lock` | `b3:250221a65b6b566888414a041495dca95f3ef88b4e4e165b1683ea1bb855118d` | `b3:250221a65b6b566888414a041495dca95f3ef88b4e4e165b1683ea1bb855118d` | Yes |
| `tests/admission-smoke/Cargo.lock` | `b3:21b67a56db1233d53b691b01e01f00587fa367563e8ded90415bf6dc9661b81d` | `b3:21b67a56db1233d53b691b01e01f00587fa367563e8ded90415bf6dc9661b81d` | Yes |
| `tests/admission-smoke/a-star-check/Cargo.lock` | `b3:13dc8f870949b55c8d6900dc07c35008161c6ba74f6f4d305d1f4c9e5caa2577` | `b3:13dc8f870949b55c8d6900dc07c35008161c6ba74f6f4d305d1f4c9e5caa2577` | Yes |

- **Planted lock-discipline control (`g-sub-01/lock-planted-fails`):** PASS — in a scratch copy of `tests/admission-smoke/` with member version bumped `0.1.0 -> 0.1.1`, `cargo metadata --format-version 1 --locked` failed non-zero (`lock file ... needs to be updated`), leaving committed locks untouched.

## 3. G-SUB-01 Compile Receipt (`BD-005.02`, `build-containment: cooperative-exception`)

- **Command (through plain `cargo` / `rch` shim):**
  ```bash
  cargo check -j 1 --tests --locked --manifest-path tests/admission-smoke/Cargo.toml
  ```
- **Observed receipt:**
  - `rch` job: `j-30138198403319226` on worker `vmi1264463` (`nightly-2026-08-31`)
  - Outcome: **PASS** (exit `0`, 70 crates checked including `tier-a-smoke`, `runtime-smoke`, `fs-qty`..`fs-vvreg`, `fs-mms`, `fs-casebook`, `fs-detaudit`, `fnx-algorithms`, `asupersync`; wall time `122.5 s`, well inside RULE 1.1 `<= 3600 s`)
  - Post-check `tests/admission-smoke/Cargo.lock` BLAKE3: `b3:21b67a56db1233d53b691b01e01f00587fa367563e8ded90415bf6dc9661b81d` (unchanged)

## 4. Workspace Substrate, Runtime-Identity, Stack-Lock, and Licence Gates

All four `xtask` admission checks pass live with `tests/admission-smoke/` and `tests/admission-smoke/a-star-check/` present:

- `cargo xtask check-stack-lock`: `PASS check-stack-lock: 5 workspace(s), 20 row(s), 0 finding(s)`
- `cargo xtask check-runtime-identity`: `PASS` on both `harness` (`tests/admission-smoke`) and `main` (`.`) — single approved `asupersync 0.7.0` at FD-16 rev `9c64d5d890577de8d5ae414adf8250c14bc196bd`
- `cargo xtask check-substrate`: `PASS` on both `harness` (90 packages; `tier-a-smoke` verified `asupersync_free`) and `main`
- `cargo xtask check-licenses`: `PASS check-licenses: 224 reachable package(s), 571 source(s), 0 finding(s)` (including `mt19937@3.3.0` BSD-3-Clause `b3:b82467daee70d575938f0d5c39f7269ceb62496b5ffdb7412840d68fe249a727` registered in `registries/licences.toml`)

## 5. G-SUB-03 V0 Closure, Source-Hash, and Rustdoc-JSON Baselines (`BD-010.01`, `.02`, `.03`)

### 5.1 V0 Closure (`BD-010.01`)

Computed from inside `tests/admission-smoke/` via `planning/tools/verify_bd_005_010_closure.py --out docs/delivery/BD-005_BD-010` (`log.jsonl` BLAKE3 `b3:6b1e105236d276a4adf472bc07042ee7f5ed1a9619b3771309e5b2edd0d9850a`, verified by `check-log`: 13 lines, 0 findings):

| FD Row | Crate | Group | Transitive Normal+Build Deps | `asupersync` | External Registry Crates |
|---|---|---|---:|---:|---:|
| FD-01 | `fs-qty` | V0 | 1 | 0 | 0 |
| FD-01 | `fs-blake3` | V0 | 0 | 0 | 0 |
| FD-01 | `fs-obs` | V0 | 0 | 0 | 0 |
| FD-01 | `fs-ivl` | V0 | 5 | 0 | 0 |
| FD-01 | `fs-math` | V0 | 0 | 0 | 0 |
| FD-02 | `fs-evidence` | V0 | 3 | 0 | 0 |
| FD-03 | `fs-matdb` | V0 | 6 | 0 | 0 |
| FD-04 | `fs-thermochem` | V1 | 7 | 0 | 0 |
| FD-05 | `fs-vvreg` | Tier A | 4 | 0 | 0 |
| — | `tier-a-smoke` | Harness | 56 | 0 | 43 (from `fnx-algorithms` FD-20, all licence-verified) |

- **Planted closure arm (`g-sub-03/closure/planted-registry-in-v0`):** PASS — synthetic registry package injected into `fs-qty`'s scratch closure was detected immediately.
- **Tier A\* & `fs-rand` separation (`BD-007`):** Verified separately in `docs/delivery/BD-007_X_R1_8_CLOSURE_REPORT.md` (all 6 crates: 0 `asupersync`, 0 registry crates).

### 5.2 Per-Crate Source Hashes (`BD-010.02`, §41.5 `normal_build_inputs_blake3`)

Computed via `xtask check-stack-lock --hash-normal-inputs` (`fchem-normal-build-inputs-v1`, tags `0x00/0x10/0x01/0x02/0x11`, canonical TOML of `[dependencies]`/`[features]`) through `planning/tools/verify_bd_010_02_source_hashes.py`:

- **Baseline file:** `docs/delivery/v0_source_hashes.toml` (`b3:ff4d1f80a206414472433a9663aa542242350b1d4cff3587e282896482c27df3`) covering all 7 V0 crates individually plus all 10 FrankenSim FD rows (`FD-01..05`, `FD-08..10`, `FD-15`, `FD-18`), with the 10 row hashes armed directly in `franken-stack.lock`.
- **Verification log:** `docs/delivery/BD-010.02/log.jsonl` (`b3:6aff4e5c1b50bae673bdf78bbc7abd08e249578a8dcd81c4aac1e3cb270f3248`, `check-log` 10/10 PASS): recompute equality (`run1 == run2`), planted 1-byte tamper arm (`fs-qty`), §41.5 boundary-separation arm (`src/a`+`bc` vs `src/ab`+`c`), and §41.5 canonical-TOML reordering/table-form equivalence arm all PASS.

### 5.3 Twice-Generated V0 Rustdoc-JSON Public-Item Baseline (`BD-010.03`, wired to `BD-605`)

Generated twice cleanly from `tests/admission-smoke/` via `cargo rustdoc -j 1 -p <crate> --locked -- -Z unstable-options --output-format json` (through `rch`, `build-containment: cooperative-exception`) via `planning/tools/verify_bd_010_03_rustdoc_baseline.py`:

- **Canonical BD-605 baseline TSV:** `docs/delivery/v0_rustdoc_baseline.tsv` (`b3:94fbe9f66629504861f9cefa51de337eff5ea820d63013f016790db9fede24a5`, **3,880 public items** across all 7 V0 crates: `fs-blake3` 371, `fs-evidence` 1,846, `fs-ivl` 244, `fs-matdb` 527, `fs-math` 180, `fs-obs` 355, `fs-qty` 357). Auto-loaded by `xtask upstream-audit` (`DEFAULT_V0_BASELINE`).
- **Determinism receipt & log:** `docs/delivery/BD-010.03/rustdoc_digests.toml` (`b3:bf82d21b4f5298e34db9e7831d70f481285b78b697a6f6dae5c3350547da880b`) and `docs/delivery/BD-010.03/log.jsonl` (`b3:ff463df378ebf1edb16eb68194e5d814d06f30189fbe187250a38f367b93457f`, `check-log` 15/15 PASS): all 7 extracted public-item TSVs are 100% byte-identical across separate clean `--target-dir` runs, all 7 raw rustdoc JSON files are 100% byte-identical modulo `--target-dir` embedded in `external_crates.*.path` (exact raw byte-identity on zero-dep `fs-blake3`, `fs-obs`, `fs-math`), planted 1-byte mismatch arm PASS, lock unchanged.
- **Live `BD-605` audit against pinned rev:** `xtask upstream-audit --project frankensim=<pinned-checkout> --json` auto-loaded `docs/delivery/v0_rustdoc_baseline.tsv` and reported `ok: true, v0_added: 0, v0_removed: 0, v0_changed: 0, lock_violations: [], errors: []`.

## 6. §41.7 Source-Admission Compile Controls (`BD-005.03`, D1P-017)

Executed in isolated scratch workspaces via `planning/tools/verify_bd_005_03_source_admission.py` (`docs/delivery/BD-005.03/log.jsonl`, `check-log` 6/6 PASS, `refusal: null` on all arms per D1P-017, all committed locks unchanged):

- `source-admission/missing-revision/planted`: gate outcome **`Unavailable`** before compiling (absent rev never falls back to usable branch HEAD); honest arm restored, verified §41.5 bytes, and compiled via `rch` (`PASS`).
- `source-admission/wrong-blob/planted`: gate outcome **`FAIL`** before compiling on 1-byte mismatch; honest arm `PASS`.
- `source-admission/changed-input/planted`: new source **compiled cleanly via `rch`**, yet old-receipt reuse returned **`FAIL`**; unchanged honest arm `PASS`.

## 6.5 `BD-007.03`: `OPEN-SUB-03` Closure (`ADR-121`)

Recorded in `plan/spec/adrs.toml`, `plan/spec/open_items.toml`, `plan/rendered/`, `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (§53.1, App. J, App. K), and `docs/delivery/BD-007_X_R1_8_CLOSURE_REPORT.md` on the executed `tests/admission-smoke/a-star-check/` `cargo metadata --locked` receipt:

- **`FD-08` (`fs-eproc`)**, **`FD-09` (`fs-package`, `fs-checker`, `fs-crosswalk`)**, **`FD-10` (`fs-govern`)**, and **`FD-18` (`fs-rand`)**: **admitted as Tier A** under `ADR-016.11` (all six crates resolve strictly in-repo at FrankenSim rev `dca8bbb841e4f1303660983800cd6b8f6343fa16`, zero `asupersync`, zero external crates.io registry dependencies).
- Verified via `planning/tools/verify_bd_007_03.py` (`docs/delivery/BD-007.03/log.jsonl`, `check-log` 6/6 PASS, including planted unclosed-OPEN-SUB-03 arm caught) + `xtask plan check --rendered --require-scope` + `check_plan_ids.py` + `check_beads_dag.py` + `import_beads.py verify`.

## 6.6 `BD-006`: Live `G-SUB-02` Singleton, Closure, and `fs-*` Harness Verification

Executed live against BD-005's actual locked harness (`tests/admission-smoke/Cargo.lock`, `b3:21b67a56...`, byte-identical before/after `--locked`) via `planning/tools/verify_bd_006_singleton.py` (`docs/delivery/BD-006/log.jsonl`, `b3:e9c5beb5...`, `xtask check-log` **8/8 PASS, 0 findings**):

- `BD-006.02` (`g-sub-02/runtime-identity/*`): honest `xtask check-runtime-identity` PASS on `harness` + `main` (`asupersync 0.7.0` at FD-16 rev); planted `asupersync@0.6.2` registry id caught (`runtime-identity/id`).
- `BD-006.03` (`g-sub-02/asupersync-count/*`): honest FULL `xtask check-substrate` (with rustdoc JSON + `cargo tree -i`) PASS (0 findings, 1x `asupersync 0.7.0`); planted `^0.6` (`0.6.2` alongside `0.7.0`) caught (`singleton/asupersync-count`).
- `BD-006.04` (`g-sub-02/tier-a-closure/*`): honest `tier-a-smoke` transitive closure = 60 packages, 0 `asupersync`; planted `asupersync` dep on `tier-a-smoke` caught (`singleton/closure`).
- `BD-006.05` (`g-sub-02/fs-split/*`): honest 12 `fs-*` crates all unique; planted git-vs-path `fs-blake3` split caught (`singleton/fs-duplicate`).

## 7. Remaining Open Items (Honest Status)

- `BD-005`, `BD-006`, `BD-007`, and `BD-010` remain **open** in `br` because their ancestor `BD-004` (`BD-003`) is blocked on the owner's `BD-003.01` ruling; no `--force` close was performed.
- Remaining sub-tasks not yet run: `BD-004` local `.deps/` mirror population (`BD-008` Tier B probe depends on it) and final parent close-outs (`BD-005.04`, `BD-006.05`, `BD-007.04`, `BD-010.04`) once `BD-003` / `BD-004` unblock.
