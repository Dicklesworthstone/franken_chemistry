# Fresh-Eyes Plan Review R2 — `agy_1`

**Plan reviewed:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (10,083 lines, byte-identical to `planning/reviews/snapshots/PLAN_R1.md`).
**Focus:** Part IX (Milestones, Work Packages, Beads `BD-001`–`BD-191`) against Parts V–VII and the real code (`frankensim`, `asupersync`, and sibling `franken_*` repositories, read-only via `git show` / `git grep`).
**Code revisions inspected (read-only; no `cargo` builds run, compile behavior on `nightly-2026-08-31` stays **[U]**):**

| Repository | Inspected commit(s) | Notes |
|---|---|---|
| `frankensim` | `93cb0d8678` (R1 baseline) and `40fe38f418` (HEAD, 151 dirty paths ignored via `git show`) | `rust-toolchain.toml` = `nightly-2026-07-06`; 175 workspace members |
| `asupersync` | `9c64d5d890` (HEAD, clean) | `0.7.0`, `rust-toolchain.toml` = `nightly-2026-08-31` |
| `franken_networkx` | `16d42659c9` (HEAD) & `ab73033517` (`constellation.lock`) | `0.4.1` on `nightly-2026-08-31` vs `0.2.0` |
| `frankensqlite` | `9433883bb3` (HEAD) & `d5c68ea3ab` (`constellation.lock`) | `0.5.1` (`asupersync 0.7.0`) vs `0.3.15` (`asupersync >=0.4.3,<0.5`) |
| `frankenscipy` | `f2545c6b0f` (HEAD) & `44c93c16bd` (`constellation.lock`) | `0.5.1` vs `0.4.0` (required by 9 `=0.4.0` FrankenSim dev-deps) |
| `franken_numpy` | `9e586244c7` (HEAD) & `9b6b582831` (`constellation.lock`) | `0.6.0` (`asupersync =0.7.0`) vs `0.2.0` (`asupersync =0.3.9`) |
| `frankentorch` | `f1acdad7fb` (HEAD) & `74df606bd5` (`constellation.lock`) | `0.1.0`/`0.1.1` (`asupersync 0.7.0`) vs `0.1.0` (`asupersync 0.3.9`) |
| `fastmcp_rust` | `83e9186372` (HEAD) | `0.14.0`, `asupersync =0.6.2`, `nightly-2026-08-25` |

---

## 1. Verdict

**Is the plan sound in this focus?** **Conditionally sound — converging, not structurally unstable, with nine concrete implementation-blocking defects at the Part IX ↔ Parts V–VII ↔ real-code seam.**

The core architecture (Tier A git-rev leaf + Tier B `workers/fsim-worker/` airlock over a 2-crate wire closure, `asupersync` 0.7.0 in `fchem-runtime`, ADR-016 dependency-closed schedule with ADR-016.13 thin M0 slices) **does** map onto the actual FrankenSim (`40fe38f418`) and `asupersync` (`9c64d5d890`) codebases. Every major FrankenSim trait and API cited in Parts V–VII and Part IX (`PcmComposite` implementing `ThermalLaw`, `PreparedPcmConductivity`, `ConductivityLaw`, `CrystallizationCaloric`/`CrystallizationLaw`/`CrystallizationMaterial`, `SmallStrainLaw`, `ResolvedCoating::law()`, `TemperatureShift::shift_modified_zener`, `LoweredModel::modulus_checked`, `thermal_effusivity`/`effusivity_partition`, `Normalized*Pack` constructors, `AdmittedColor`, `PartitionLedger`, `CorpusDataset`, `BettingEProcess`, `fs-exec`'s `asupersync` calls) is present and compatible at the inspected commits.

However, executing the Week-1, M0, and M1 beads literally as written in §56 will hit immediate failures in four places:
1. **Week-1 `.deps/` sibling resolution (`BD-004`, `BD-181`, §32.5):** R1's fix put the five non-`asupersync` sibling clones at FrankenSim's `constellation.lock` heads beside `.deps/asupersync` at FD-16 (`0.7.0`). Real-code inspection shows `frankensqlite` at `constellation.lock` (`d5c68ea3ab`) requires `asupersync >=0.4.3,<0.5`, which is semver-incompatible with `.deps/asupersync` (`0.7.0`), so Cargo's `[patch.crates-io]` cannot redirect it; meanwhile `OPEN-DATA-10`'s fallback leaves M0 `BD-055` (`G-ID-02`) with no TSV compiler for `seed-v1` Tg packs.
2. **Unbuildable M0/M1 DAG edges (`BD-057`, `BD-067`, `BD-094`/`BD-113`/`BD-115`, `BD-088`):** `BD-094` (`fchem-gym` row) runs 34 lines before its own §44.2 M1 dependencies `BD-113`/`BD-115`; `BD-057` (`fchem-vv` row) omits `BD-028`/`BD-049`; `BD-067` (`J0-touch` M0) mints `Verified` and reads sealed cards without depending on `BD-050` (`K-VER`) or `BD-056`; and `BD-088` (`fchem-protocol`) claims to pass worker-backed `G-GYM-01` and `G-PROT-01` (`LoweredModel::modulus_checked`) without depending on `BD-081` (and `KILL-WK-03` still deadlocks M1 at `BD-088`, `BD-130`, `BD-132`, `BD-186`).
3. **Unpinned M0 foundations and worker/Tier-A mismatches:** Week-1 `BD-004`/`BD-005` never pin or compile M0's `FD-05` (`fs-vvreg`), `FD-15` (`fs-mms`/`fs-casebook`/`fs-detaudit`), or `FD-20` (`franken_networkx`); the worker workspace (`BD-078`, §43.1) does not reconcile `fs-exec`/`fs-fft`'s path `asupersync` with FD-16's `git+` source; and `BD-161` erroneously forces Tier A `fs-voi` (6 in-repo crates, 0 `asupersync`) into the worker, contradicting §41.4, §44.2, and X003.
4. **ADR-016.13 thin-M0-slice & runtime leaks:** `BD-052` omits `fchem-packs`'s M0 `import-upstream` and `material-tsv-v1` emit/round-trip, while M1 `BD-126`/`BD-127` lack `BD-075` and can run during M0; and `BD-030`'s `fchem_runtime::enter` re-exec breaks `cargo test` (every M0 caller).

**Single most important change:** Fix `R2-agy_1-01` (pin `.deps/` `frankensqlite`, `franken_networkx`, `franken_numpy`, `frankentorch` to `asupersync 0.7.0`-compatible heads and only `frankenscipy` to `0.4.0`, and close `OPEN-DATA-10`'s fallback hole for `BD-055`) together with `R2-agy_1-02`/`R2-agy_1-03` (missing M0/M1 DAG edges and `KILL-WK-03` forms) before importing §56 into `br`.

**Convergence assessment:** **Converging.** No architectural paradigm, crate boundary, gate semantics, or kill criterion needs to be redesigned; every finding below is a surgical wiring, manifest, or bead-DAG repair.

---

## 2. Findings table

| ID | Severity | Section(s) | Problem | Fix |
|---|---|---|---|---|
| `R2-agy_1-01` | critical | §32.5, §32.10, §53.1, §56.2 (`BD-004`, `BD-181`) | `.deps/` siblings at `constellation.lock` heads (`frankensqlite` `d5c68ea3ab` needs `asupersync >=0.4.3,<0.5`) fail to patch onto `.deps/asupersync` (`0.7.0`), breaking `BD-181`; and `OPEN-DATA-10`'s fallback leaves M0 `BD-055` (`G-ID-02`) unable to compile TSV-only `seed-v1` Tg packs. | Pin `.deps/` `frankensqlite`, `franken_networkx`, `franken_numpy`, `frankentorch` to `asupersync 0.7.0`-compatible revs and only `frankenscipy` to `0.4.0` (`44c93c16bd`); define a `material-tsv-v1` seed-pack fallback or hard dependency for `BD-055`. |
| `R2-agy_1-02` | critical | §55.1, §56.3 (`BD-057`, `BD-064`, `BD-067`), §56.4 (`BD-094`, `BD-113`, `BD-115`) | Row and journey beads lack required §44.2/implementation ancestors: `BD-094` (`fchem-gym`) omits `BD-113`/`BD-115` (placed 34 rows later); `BD-057` (`fchem-vv`) omits `BD-028`/`BD-049` (and `BD-064` cites `row 27` instead of `row 26`); `BD-067` (`J0-touch` M0) requires `Verified` and sealed cards without depending on `BD-050` or `BD-056`. | Move `BD-113`/`BD-115` above `BD-094` and add them to `BD-094`; add `BD-028, BD-049` to `BD-057` and fix `BD-064`'s row ref; add `BD-050, BD-056` to `BD-067`; update §55.1 `Draws on` for `WP-20` and `WP-32`. |
| `R2-agy_1-03` | high | §55.1 (`WP-18`), §56.4 (`BD-079`, `BD-088`, `BD-130`, `BD-132`, `BD-186`) | `BD-088` (`fchem-protocol`, `INV-PROT-01` law-free) claims to close worker-backed `G-GYM-01` and `G-PROT-01` (`LoweredModel::modulus_checked`) without depending on `BD-081`; `BD-079` omits `visco` testing; and `KILL-WK-03` still deadlocks M1 at `BD-088`, `BD-130`, `BD-132`, `BD-186`. | Add `BD-081` to `BD-088` (acyclic; `WP-18` +`WP-26`); add `visco` (`GeneralizedMaxwell`, `LoweredModel::modulus_checked`, recovery) to `BD-079`; add explicit `KILL-WK-03` forms to `BD-088`, `BD-130`, `BD-132`, `BD-186`. |
| `R2-agy_1-04` | high | §56.2 (`BD-004`, `BD-005`) | M0 crates depend on `FD-05` (`fs-vvreg`), `FD-15` (`fs-mms`, `fs-casebook`, `fs-detaudit`), and `FD-20` (`franken_networkx` `fnx-algorithms`), yet Week-1 `BD-004`/`BD-005`/`BD-007` neither pin nor compile-check them, blocking `BD-020` (`check-stack-lock`), `BD-035`, and `BD-057`. | Pin `FD-04, -05, -08, -09, -15, -20` in `BD-004`'s `franken-stack.lock` v1; extend `BD-005` (`G-SUB-01`) to compile `FD-05`, `FD-15` (dev), and `FD-20` (`fnx-algorithms` with `fnx-runtime` default features) alongside `V0+V1`. |
| `R2-agy_1-05` | high | §41.5, §42.7, §43.1, §56.2 (`BD-008`), §56.3 (`BD-020`), §56.4 (`BD-078`) | `fs-exec`/`fs-fft` depend on `asupersync` by `path = "../../../asupersync"`, whereas FD-16 declares `git+...` for `workspaces = ["main", "worker"]` and the worker patches only `[patch.crates-io]`. A git `asupersync` dep in the worker would duplicate `asupersync`; a path dep needs explicit `check-stack-lock` admission; `patch_git` URL matching and `OPEN-SUB-01` fallback interaction on `BD-078`'s planted split are unspecified. | Specify worker `asupersync` resolution via `path = "../../.deps/asupersync"` (with `[patch.crates-io]` for registry transitives and `check-stack-lock` admitting `path:.deps/asupersync` for worker FD-16); lock the exact canonical git URL (no `.git`) and make `BD-078`'s planted split work under `OPEN-SUB-01`. |
| `R2-agy_1-06` | high | §56.5 (`BD-161`, `BD-162`) | `BD-161` puts `fs-voi` (FD-06) in the worker ("never linked in the main workspace"), contradicting `fs-voi`'s actual 6-crate Tier A closure (`fs-evidence` + `fs-math`, 0 `asupersync`), §41.4 FD-06, §44.2 row 25 (`fchem-gym`), Appendix F, and X003. | Keep `BD-161` (`WP-26`) for Tier B `fs-bo` (FD-12) in the worker; move Tier A `fs-voi` (FD-06) admission in `fchem-gym` to `BD-162` (`WP-20`). |
| `R2-agy_1-07` | high | §55.1 (`WP-01`), §56.3 (`BD-052`), §56.4 (`BD-126`, `BD-127`) | ADR-016.13 thin-M0-slice leaks in Part IX: `BD-052` omits `fchem-packs`'s M0 `import-upstream` and `material-tsv-v1` emit/round-trip (§44.2 row 11); M1 `BD-126` and `BD-127` lack `BD-075` so ready-work agents can execute them in M0 and blow `fchem-packs`'s `2–4k` LOC slice; `WP-01` phases still omit M1 (`BD-182`). | Add `import-upstream` and `material-tsv-v1` emit/round-trip to `BD-052`; add `BD-075` to `BD-126` and `BD-127`; update `WP-01` phases to `M0–M1 (parity M3)`. |
| `R2-agy_1-08` | medium | §41.3, §46.3, §56.3 (`BD-030`) | Re-execing inside `fchem_runtime::enter` breaks in-process `cargo test` binaries (all M0 callers) and `Command::spawn().wait()` duplicates PIDs; meanwhile full callee audit of `fnx-algorithms` at `16d42659c9` confirms `is_isomorphic` and `minimum_cycle_basis` never touch `rayon`. | Separate `fchem_runtime::ensure_thread_env(max_cores)` (binary `main()` preamble using safe `CommandExt::exec` on Unix, tested via a dedicated subprocess fixture) from `enter` (fail-closed check, no re-exec inside `cargo test`); resolve `[U]` in §41.3. |
| `R2-agy_1-09` | medium | §55.1 (`WP-37`), §56.2 (`BD-010`), §56.3 (`BD-070`), §56.4 (`BD-116`) | Three small W1/M0/M1 execution paper cuts: `BD-010` omits `-Z unstable-options` for `rustdoc --output-format json`; `BD-070` edits `AGENTS.md` (created by `BD-003`) without depending on `BD-003`; `BD-116` omits the M1 `G-RUNG-03` (closed-forms clause) gate record required by §54.3. | Add `-Z unstable-options` to `BD-010`; add `BD-003` to `BD-070` (and `WP-23` to `WP-37` `Draws on`); record `G-RUNG-03` (closed-forms clause) in `BD-116`. |

---

## 3. Each revision in full

### `R2-agy_1-01` (critical): Fix `.deps/` sibling revisions (`asupersync` semver conflict) and `OPEN-DATA-10` fallback gap for M0 `G-ID-02`

**Rationale & new evidence against R1-agy_1-02's adaptation.**
In R1, integrator I2 rightly rejected pinning `.deps/frankenscipy` to FD-19 (`0.5.1`) because 9 FrankenSim dev-dependencies pin `=0.4.0`, and instead prescribed putting all five non-`asupersync` `.deps/` siblings at FrankenSim's `constellation.lock` heads while keeping `.deps/asupersync` at FD-16 (`0.7.0`, `§32.5:4017-4020`, `BD-004`, `BD-181`).

Inspecting the actual `constellation.lock` commits in the sibling repositories provides new evidence that I2's `constellation.lock` prescription breaks workspace loading in `.deps/frankensim`:
- `frankensim/Cargo.toml` (at both `93cb0d8678` and `40fe38f418`) has `[patch.crates-io] asupersync = { path = "../asupersync" }`, and three workspace members (`fs-ledger`, `fs-matdb-store`, `fs-vskeleton`) unconditionally depend on `fsqlite = { path = "../../../frankensqlite/crates/fsqlite", features = ["async-api"] }`.
- At `frankensim/constellation.lock`'s `frankensqlite` head `d5c68ea3ab4a938e4d6b38fdfbba86872c65e82f`, `frankensqlite/Cargo.toml` requires `asupersync = { version = ">=0.4.3,<0.5", default-features = false }`, and `crates/fsqlite/Cargo.toml` enables `native` by default, which activates `dep:asupersync` in `fsqlite-types` and `fsqlite`.
- Cargo's `[patch.crates-io]` matches only semver-compatible versions. A path package at `asupersync = "0.7.0"` (FD-16, `9c64d5d890`) **cannot** satisfy `>=0.4.3,<0.5`. Re-resolving `Cargo.lock` in `.deps/frankensim` will therefore ignore `.deps/asupersync` for `fsqlite` and try to fetch `asupersync 0.4.x` from crates.io — failing offline or resolving a conflicting second `asupersync` package.
- Similarly, at their `constellation.lock` heads, `franken_numpy` (`9b6b582831`) declares `asupersync = "=0.3.9"`, `frankentorch` (`74df606bd5`) declares `asupersync = "0.3.9"`, and `franken_networkx` (`ab73033517`) declares optional `asupersync = ">=0.3.4, <0.5"`.
- Conversely, at their current `0.7.0`-compatible heads (`frankensqlite` `9433883bb3`: `asupersync = "0.7.0"`; `franken_networkx` `16d42659c9`: `>=0.3.4, <0.8`; `franken_numpy` `9e586244c7`: `=0.7.0`; `frankentorch` `f1acdad7fb`: `0.7.0`), all four satisfy both FrankenSim's unversioned path edges (`fs-ledger`, `fs-matdb-store`, `fs-vskeleton`, `fs-truss`, `fs-rep-voxel`, `fs-sparse`, `fs-ad`) and `.deps/asupersync 0.7.0`.
- **Only `frankenscipy`** cannot use its `0.5.1` HEAD (`f2545c6b0f`), because 9 FrankenSim dev-deps pin `=0.4.0` (`fs-ascent`, `fs-math`, `fs-la`, `fs-cheb`, `fs-fft`, `fs-duct`, `fs-aeroac`). At `constellation.lock` head `44c93c16bd` (`0.4.0`), none of the 7 `fsci-*` crates referenced by FrankenSim (`fsci-opt`, `fsci-integrate`, `fsci-special`, `fsci-linalg`, `fsci-sparse`, `fsci-fft`, `fsci-runtime`) depends on `asupersync` (verified by reading all 7 manifests at `44c93c16bd`; only unreferenced `fsci-conformance` depends on `asupersync`).

Second, inspecting `frankensim/data/matdb/` at `40fe38f418` confirms it contains 1,989 `.tsv` files and zero precompiled pack binaries, and `crates/fs-matdb/src/` contains zero TSV parsers (only in-memory `Normalized*Pack` constructors; TSV compilation lives in the 8,951-line `xtask/src/matdb_pack.rs`). Therefore, if `BD-181` closes on `OPEN-DATA-10`'s current fallback (`"fchem-pack alone, packs parity-unverified, none staged upstream"`), `fchem-pack import-upstream` has no way to compile the four `seed-v1` Tg packs needed by M0 `BD-055` (`G-ID-02`) unless the fallback explicitly requires `fchem-pack` to parse the small `material-tsv-v1` subset used by those seed packs (and compile via `NormalizedPack::new`, flagged `parity-unverified`).

**Proposed diff:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -4017,8 +4017,12 @@
 **DESIGN.** Once per FrankenSim pin, `fchem-pack` builds xtask in the owned clone `.deps/frankensim` with the sibling
-clones beside it (§44.1) at revisions satisfying FrankenSim's own requirements (its `constellation.lock` heads, except
-asupersync, which stays at FD-16 and carries no version requirement there). The other five clones serve only this
-workspace load; they are not the FD-17/19/20/21/22 pins, which stay git revs. If `--locked` refuses (the asupersync
-skew above), the build re-resolves the lock: that cannot change xtask's sibling-free closure, and the clone's tracked
-files are restored and re-hashed afterwards (`check-stack-lock`). The binary's BLAKE3 and the sibling revisions go in
-`upstream.lock`; `import-upstream` and G-DATA-05 run that binary with absolute paths. The week-1 smoke test decides
-the procedure (OPEN-DATA-10), because G-ID-02 (M0) reads seed-v1 Tg packs, which enter only by `UpstreamPackRef`.
+clones beside it (§44.1) at revisions that satisfy BOTH FrankenSim's versioned path edges and `.deps/asupersync` at
+FD-16 (`0.7.0`): `frankensqlite`, `franken_networkx`, `franken_numpy` and `frankentorch` at `asupersync 0.7.0`-compatible
+revisions (their `constellation.lock` heads, e.g. `frankensqlite` `d5c68ea3ab` requiring `asupersync >=0.4.3,<0.5`, are
+semver-incompatible with `0.7.0` and fail `[patch.crates-io]`), and `frankenscipy` at `0.4.0` (`constellation.lock`
+`44c93c16bd`, where none of the seven referenced `fsci-*` crates depends on `asupersync`, satisfying FrankenSim's `=0.4.0`
+dev edges). These five clones serve only workspace load (and `OPEN-SUB-01` offline fallback where versions match); the
+FD-17/19/20/21/22 pins remain git revs in `franken-stack.lock`. If `--locked` refuses (the asupersync skew above), the
+build re-resolves the lock: that cannot change xtask's sibling-free closure, and the clone's tracked files are restored
+and re-hashed afterwards (`check-stack-lock`). The binary's BLAKE3 and the sibling revisions go in `upstream.lock`;
+`import-upstream` and G-DATA-05 run that binary with absolute paths. The week-1 smoke test decides the procedure
+(OPEN-DATA-10), because G-ID-02 (M0) reads seed-v1 Tg packs, which enter only by `UpstreamPackRef`.
@@ -4126,1 +4130,1 @@
-| OPEN-DATA-10 | Does the pinned xtask compile manifests outside its root, and does its closure build in the pinned clone? **Partly decided by inspection (R1 review, §32.5):** external absolute manifests and outputs are admitted; the closure is 12 in-repo crates; the build needs the sibling clones beside `.deps/frankensim`. Open: the week-1 xtask build itself. | Until the week-1 build passes: `fchem-pack` compiles alone; packs flagged `parity-unverified`; none staged upstream |
+| OPEN-DATA-10 | Does the pinned xtask compile manifests outside its root, and does its closure build in the pinned clone? **Partly decided by inspection (R1 review, §32.5):** external absolute manifests and outputs are admitted; the closure is 12 in-repo crates; the build needs the sibling clones beside `.deps/frankensim` (four at `asupersync 0.7.0`-compatible revs, `frankenscipy` at `0.4.0`). Open: the week-1 xtask build itself. | Until the week-1 build passes: `fchem-pack` compiles emitted packs and the minimal `material-tsv-v1` subset needed to import the four `seed-v1` Tg packs (BD-055) directly via `NormalizedPack::new`; all packs flagged `parity-unverified`; none staged upstream |
@@ -7267,1 +7271,1 @@
-| OPEN-DATA-10† | Does the pinned xtask compile manifests outside its root, and does its closure build in the pinned clone? (§32.10) **Partly decided (R1 review, §32.5):** external manifests are admitted and the closure is 12 in-repo crates; the build needs the `.deps/` sibling clones | engineering | `fchem-pack` compiles alone; packs flagged `parity-unverified`; none staged upstream | The week-1 xtask build in `.deps/frankensim` with its siblings | Week 1; G-DATA-05, G-ID-02 |
+| OPEN-DATA-10† | Does the pinned xtask compile manifests outside its root, and does its closure build in the pinned clone? (§32.10) **Partly decided (R1 review, §32.5):** external manifests are admitted and the closure is 12 in-repo crates; the build needs the `.deps/` sibling clones (four at `asupersync 0.7.0`-compatible revs, `frankenscipy` at `0.4.0`) | engineering | `fchem-pack` compiles emitted packs and the minimal `material-tsv-v1` subset for `seed-v1` Tg imports directly via `NormalizedPack::new`; packs flagged `parity-unverified`; none staged upstream | The week-1 xtask build in `.deps/frankensim` with its siblings | Week 1; G-DATA-05, G-ID-02 |
@@ -7842,1 +7846,1 @@
-| BD-004 | `franken-stack.lock` v1 and `.deps/` owned clones | WP-23 | BD-003 | FD-01, -02, -03 and FD-16 rows at 40-hex week-1 revs with `normal_build_inputs_blake3`; `.deps/frankensim` and `.deps/asupersync` (a full, non-sparse checkout) at the lock revs with matching hashes (OPEN-SUB-01 fallback ready); the sibling clones frankensqlite, franken_networkx, frankenscipy, franken_numpy and frankentorch beside `.deps/frankensim` at FrankenSim's own requirements (not the FD pins), needed only to load its workspace (§32.5) |
+| BD-004 | `franken-stack.lock` v1 and `.deps/` owned clones | WP-23 | BD-003 | FD-01…05, -08, -09, -15, -16 and -20 rows at 40-hex week-1 revs with `normal_build_inputs_blake3` (covering every M0 crate plus V1; see `R2-agy_1-04`); `.deps/frankensim` and `.deps/asupersync` (a full, non-sparse checkout) at the lock revs with matching hashes (OPEN-SUB-01 fallback ready); beside `.deps/frankensim`, the sibling clones `frankensqlite`, `franken_networkx`, `franken_numpy` and `frankentorch` at `asupersync 0.7.0`-compatible revs and `frankenscipy` at `0.4.0` (`constellation.lock` `44c93c16bd`), satisfying both FrankenSim's workspace edges and `.deps/asupersync` (§32.5) |
@@ -7854,1 +7858,1 @@
-| BD-181 | Week-1 xtask smoke test in `.deps/frankensim` (OPEN-DATA-10) | WP-23 | BD-004 | FrankenSim's pinned xtask builds in `.deps/frankensim` with its sibling clones through rch (re-resolving if `--locked` refuses, then restoring the clone's tracked files and re-hashing them, §32.5); the binary's BLAKE3 and the sibling revisions written to `upstream.lock`; it compiles one manifest outside its root with absolute paths; planted: a sibling at the wrong revision fails the re-hash; JSON-lines build log; OPEN-DATA-10 closed by ADR, or its default recorded (`fchem-pack` alone, packs `parity-unverified`, none staged upstream) (R1 review) |
+| BD-181 | Week-1 xtask smoke test in `.deps/frankensim` (OPEN-DATA-10) | WP-23 | BD-004 | FrankenSim's pinned xtask builds in `.deps/frankensim` with its `.deps/` sibling clones (four at `asupersync 0.7.0`-compatible revs, `frankenscipy` at `0.4.0`) through rch (re-resolving if `--locked` refuses, then restoring the clone's tracked files and re-hashing them, §32.5); the binary's BLAKE3 and the sibling revisions written to `upstream.lock`; it compiles one manifest outside its root with absolute paths; planted: a sibling at the wrong revision fails the re-hash; JSON-lines build log; OPEN-DATA-10 closed by ADR, or its default recorded (`fchem-pack` compiles emitted packs and the minimal `material-tsv-v1` subset for `seed-v1` Tg imports directly, packs `parity-unverified`, none staged upstream) (R1 review) |
```

---

### `R2-agy_1-02` (critical): Fix unbuildable M0/M1 row-bead and journey-bead DAG edges (`BD-057`, `BD-064`, `BD-067`, `BD-094`)

**Rationale.**
Cross-checking §44.2's `fchem deps` column against the transitive ancestors of every row bead in §56.3–§56.4 (via Python graph parse over `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`) reveals three build-blocking DAG omissions and one stale row number:
1. **`BD-094` (`fchem-gym` row bead, line 7983):** §44.2 row 25 (line 5950) lists `fchem-gym`'s M1 `fchem deps` as `arena, ir, protocol, fsim-client, ledger, admit, runtime, packs, rung-gc, rung-network`. `BD-094` depends on `BD-092, BD-084, BD-080, BD-050`, which does **not** include `BD-113` (`fchem-rung-gc` row, line 8017) or `BD-115` (`fchem-rung-network` row, line 8020) — in fact both sit 34 rows *below* `BD-094`. Because §56.0 rule 2 requires every row bead's empty crate to compile `--locked` through `rch`, `BD-094` cannot declare its §44.2 dependencies in `crates/fchem-gym/Cargo.toml`. Moving `BD-113` and `BD-115` immediately above `BD-094` (explicitly allowed by §56.0's non-monotone table-order rule; verified 0 table-order violations and acyclic) and adding `BD-113, BD-115` to `BD-094` fixes the build graph without renumbering any bead ID.
2. **`BD-057` (`fchem-vv` row bead, line 7928) and `BD-064` (line 7940):** §44.2 row 26 (line 5951) gives `fchem-vv`'s normal dependencies as `formulation, specimen, claim, admit, packs, runtime`. `BD-057` depends only on `BD-051` (`fchem-packs` row), omitting `BD-028` (`fchem-runtime` row) and `BD-049` (`fchem-admit` row). R1 added `BD-049` and `BD-029` to `BD-064`, but `fchem-vv/Cargo.toml` is created and compiled at `BD-057`. Also `BD-064` erroneously cites `§44.2 row 27` (which is `fchem-cli`) instead of `row 26` (`fchem-vv`).
3. **`BD-067` (`J0-touch` M0 identity and recipe stages, line 7943):** `BD-067`'s `Done when` requires `w_pcm = 3/10 exact and Verified` and resolving its cards under the corpus seal (§38.8 stages 2–4; `BD-052`'s own e2e check). Yet `BD-067` depends only on `BD-064, BD-041, BD-047`, omitting both `BD-050` (`fchem-admit` K-VER, the sole minter of `Verified` — contrast `BD-065`, which rightly depends on `BD-050`) and `BD-056` (`data/chemdb` sealed / `fchem-packs` active).

Adding these edges keeps the 191-bead graph acyclic with zero table-order violations and updates §55.1 `Draws on` for `WP-20` (`+WP-11, WP-12`) and `WP-32` (`+WP-06, WP-08`).

**Proposed diff:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -7727,1 +7727,1 @@
-| WP-20 | Bench | Study IR, study admission and execution, Five Explicits, gap ladder, DOE, passport, VOI pilot, mechanism discrimination | `fchem-ir`, `fchem-gym` | M1–M2 | WP-19, WP-21 | G-GYM-05, -08, -15; G-WK-03 | WP-02, WP-06, WP-17, WP-18, WP-19, WP-21, WP-25, WP-26 |
+| WP-20 | Bench | Study IR, study admission and execution, Five Explicits, gap ladder, DOE, passport, VOI pilot, mechanism discrimination | `fchem-ir`, `fchem-gym` | M1–M2 | WP-19, WP-21 | G-GYM-05, -08, -15; G-WK-03 | WP-02, WP-06, WP-11, WP-12, WP-17, WP-18, WP-19, WP-21, WP-25, WP-26 |
@@ -7739,1 +7739,1 @@
-| WP-32 | Journeys | J-A-01…05: `J0-touch`, recharge, foam body, compression set (J-A-04 keyed to `compression_set_iso1856`, or `_astm_d3574_d` declared before any data, via PROT-CS-04), cycling retention | `data/journeys/j-a-*` | M0–M6 | WP-31 | G-WEDGE-01 rows 1, 2, 5, 6; G-WEDGE-02 rows 1–2; G-WEDGE-03 row 4 | WP-02, WP-05, WP-13, WP-18, WP-19, WP-20, WP-26, WP-31, WP-35 |
+| WP-32 | Journeys | J-A-01…05: `J0-touch`, recharge, foam body, compression set (J-A-04 keyed to `compression_set_iso1856`, or `_astm_d3574_d` declared before any data, via PROT-CS-04), cycling retention | `data/journeys/j-a-*` | M0–M6 | WP-31 | G-WEDGE-01 rows 1, 2, 5, 6; G-WEDGE-02 rows 1–2; G-WEDGE-03 row 4 | WP-02, WP-05, WP-06, WP-08, WP-13, WP-18, WP-19, WP-20, WP-26, WP-31, WP-35 |
@@ -7928,1 +7928,1 @@
-| BD-057 | `fchem-vv`: row, `CONTRACT.md` | WP-28 | BD-051 | Row rule; exempt from receipts (CGR-06) |
+| BD-057 | `fchem-vv`: row, `CONTRACT.md` | WP-28 | BD-051, BD-049, BD-028 | Row rule (§44.2 row 26: formulation, specimen, claim, admit, packs, runtime); exempt from receipts (CGR-06) |
@@ -7940,1 +7940,1 @@
-| BD-064 | `xtask journey` runner and the `fchem-vv` journey target | WP-31 | BD-018, BD-058, BD-029, BD-049 | The `fchem-vv` journey target's normal dependencies are exactly formulation, specimen, claim, admit, packs and runtime (§44.2 row 27), checked by `check-layers`; `spec_hash` over the canonical encoding (a one-byte edit changes it); receipts as canonical JSON under `ledger/journeys/`; `crates_exercised` from trace spans; `Absent` stages neither green nor red; INV-WEDGE-02 no-stub check fails a planted stub |
+| BD-064 | `xtask journey` runner and the `fchem-vv` journey target | WP-31 | BD-018, BD-058, BD-029, BD-049 | The `fchem-vv` journey target's normal dependencies are exactly formulation, specimen, claim, admit, packs and runtime (§44.2 row 26), checked by `check-layers`; `spec_hash` over the canonical encoding (a one-byte edit changes it); receipts as canonical JSON under `ledger/journeys/`; `crates_exercised` from trace spans; `Absent` stages neither green nor red; INV-WEDGE-02 no-stub check fails a planted stub |
@@ -7943,1 +7943,1 @@
-| BD-067 | `J0-touch` (J-A-01) identity and recipe stages | WP-32 | BD-064, BD-041, BD-047 | Two `IngredientRef`s; `w_pcm = 3/10` exact and `Verified`; latent budget Prior with `EstimatedDeclaration`; an `unstated` input makes it NoClaim (weakest wins); worker stages `Absent`; fresh receipt on every merge |
+| BD-067 | `J0-touch` (J-A-01) identity and recipe stages | WP-32 | BD-064, BD-041, BD-047, BD-050, BD-056 | Two `IngredientRef`s resolved under the corpus seal (§38.8); `w_pcm = 3/10` exact and `Verified` via K-VER (BD-050); latent budget Prior with `EstimatedDeclaration`; real-anchor profile with `fsri-memory-foam-pad-unconditioned-2022` (`unstated` uncertainty) makes it NoClaim (weakest wins); worker stages `Absent`; fresh receipt on every merge |
@@ -7983,1 +7983,3 @@
-| BD-094 | `fchem-gym`: row, `CONTRACT.md` | WP-20 | BD-092, BD-084, BD-080, BD-050 | Row rule; first receipt: all journeys |
+| BD-113 | `fchem-rung-gc`: row, `CONTRACT.md` | WP-11 | BD-075, BD-048 | Row rule; first receipt: wedge-1A Tg coupon |
+| BD-115 | `fchem-rung-network`: row, `CONTRACT.md` (ADR-016.3) | WP-12 | BD-075, BD-048 | Row rule; first receipt: `J0-network` network stage |
+| BD-094 | `fchem-gym`: row, `CONTRACT.md` | WP-20 | BD-092, BD-084, BD-080, BD-050, BD-113, BD-115 | Row rule (§44.2 row 25 M1 deps complete); first receipt: all journeys |
@@ -8017,4 +8019,2 @@
-| BD-113 | `fchem-rung-gc`: row, `CONTRACT.md` | WP-11 | BD-075, BD-048 | Row rule; first receipt: wedge-1A Tg coupon |
 | BD-182 | `fchem-molgraph` M1 slice: SMARTS subset and canonical SMILES output (ADR-016.13) | WP-01 | BD-075, BD-036 | The SMARTS subset that group-contribution cards match against (atoms, bonds, ring membership, recursive environments as declared in the subset grammar), with an unsupported construct refused as a typed `FCHEM-IO-*` code; canonical SMILES output invariant under atom permutation (property test, CG3-01); unit tests per primitive; fuzzing of the SMARTS parser with zero panics; metamorphic: a SMARTS match count is invariant under atom renumbering; e2e: wedge-1A coupon group matching with matches logged (R1 review) |
 | BD-114 | Group-contribution method cards and screens | WP-11 | BD-113, BD-055, BD-182 | Tg, ρ, c_p and δ screens as SeedPrior; G-VV-CG2-06 per card; CG3-07 limits (pure endpoint; χ = 0 gives ideal); printed tables quarantined (OPEN-RUNG-11 default); a candidate with groups outside the card's domain refuses `FCHEM-RUNG-OUT-OF-DOMAIN` [301]; ≤ 10 µs per candidate; e2e: wedge-1A coupon screen |
-| BD-115 | `fchem-rung-network`: row, `CONTRACT.md` (ADR-016.3) | WP-12 | BD-075, BD-048 | Row rule; first receipt: `J0-network` network stage |
```

*(Note: Update the §56.1 graph-facts non-monotone adjacency list and edge count once all R2 edits are integrated.)*

---

### `R2-agy_1-03` (high): Wire `BD-088` to the worker (`BD-081`), test `visco` in `BD-079`, and finish M1 `KILL-WK-03` fallback forms

**Rationale.**
Three connected gaps sit at the M1 protocol ↔ worker boundary:
1. **`BD-088` (`M1 instrument cards and known answers`, line 7977) cannot run `G-GYM-01` or `G-PROT-01` without the worker.**
   - `G-PROT-01` (§23.5 line 2815, §50.2 line 6931) requires Hongda Prony evaluator parity and GF-01's out-of-band negative control refusing through `LoweredModel::modulus_checked` (`frankensim/crates/fs-material/src/visco.rs:826`).
   - `G-GYM-01` (§23.5 line 2813) runs GF-01 (Prony DMA), GF-02a (`PcmComposite`), GF-02b & GF-11 (`fs-thermal` finite-slab enthalpy conduction), and GF-03 (Prony recovery).
   - Every one of those constitutive laws lives in Tier B (`fs-material`, `fs-thermal`), which is confined strictly to `workers/fsim-worker/`. `fchem-protocol` lives in the main workspace and is barred from holding constitutive laws (`INV-PROT-01`, `BD-087`). Yet `BD-088` depends only on `BD-087`, with no ancestor in `BD-078..BD-082`! Adding `BD-081` to `BD-088` is acyclic (verified: `BD-081` precedes `BD-088` in §56.4 and none of `BD-076..BD-081` depends on `BD-085..BD-088`) and adds `WP-26` to `WP-18`'s `Draws on`.
2. **`BD-079` (`fchem-fsim-worker`, line 7962) omits `visco` testing.** Its `Done when` exercises `PcmComposite`, `fs-thermal`, and `fs-system`, but never tests `visco` (`GeneralizedMaxwell`, `LoweredModel::modulus_checked`, `PronyReferenceCoupon::advance_strain` / `StressControl`), even though M1 `BD-088`, `BD-132`, and `BD-186` all invoke the worker's `visco` law.
3. **`KILL-WK-03` still deadlocks M1.** R1-cc_1-04 gave `BD-081` and `BD-082` `KILL-WK-03` forms so M1 could exit on §37.5 `G-WEDGE-01` row 1's fallback (`"tooling proven"`, synthetic oracles, continuum protocols refusing `FCHEM-WK-UNAVAILABLE`). However, `BD-088`, `BD-130` (`J0-touch`), `BD-132` (`J-B-03` DMA), and `BD-186` (`J-A-04` physical stage) still require live worker evaluation (and `BD-130`/`BD-186` mention only `FCHEM-WK-NOT-ADMITTED` before `G-WK-01`, not `FCHEM-WK-UNAVAILABLE` under `KILL-WK-03`), so `BD-135` and `BD-142` cannot close if `G-WK-00` fails in week 1.

**Proposed diff:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -7725,1 +7725,1 @@
-| WP-18 | Bench | Protocol cards, stage algebra, seven kernels (four at M1, two at M2, one at M3), extraction, instrument library (the BET-20 `Realistic` card), measured-only cards | `fchem-protocol` | M1–M3 | G-WEDGE-00; `fchem-wire` row | G-PROT-01…03; G-GYM-01 (with GF-11), -02; G-VV-CG2-01, CG3-05, -10; KILL-GYM-04 record | WP-06, WP-25, WP-27, WP-34 |
+| WP-18 | Bench | Protocol cards, stage algebra, seven kernels (four at M1, two at M2, one at M3), extraction, instrument library (the BET-20 `Realistic` card), measured-only cards | `fchem-protocol` | M1–M3 | G-WEDGE-00; `fchem-wire` row | G-PROT-01…03; G-GYM-01 (with GF-11), -02; G-VV-CG2-01, CG3-05, -10; KILL-GYM-04 record | WP-06, WP-25, WP-26, WP-27, WP-34 |
@@ -7962,1 +7962,1 @@
-| BD-079 | `fchem-fsim-worker` with the §43.1 law set | WP-26 | BD-078 | Hello, Describe, Ingest, EvaluateBatch, Cancel, Ping, Shutdown; seal and stack lock checked before evaluation (INV-WK-05); `PcmComposite` on fs-thermal's enthalpy timeline; fs-system's `thermal_effusivity` and `effusivity_partition` for the contact stage; G-DATA-07 fails a one-byte tamper; G-VV-CG1-03: the enthalpy-method front position at p = 1 and T away from the front at p = 2 against the Neumann similarity solution, with PD-04 (1.008) reported as a mis-declared gate; G-VV-CG1-01: the worker composition MMS rows declared as data with gaps explicit; every refusal carries an `FCHEM-WK-*` code; e2e: `J0-touch`/worker evaluation |
+| BD-079 | `fchem-fsim-worker` with the §43.1 law set | WP-26 | BD-078 | Hello, Describe, Ingest, EvaluateBatch, Cancel, Ping, Shutdown; seal and stack lock checked before evaluation (INV-WK-05); `PcmComposite` on fs-thermal's enthalpy timeline; fs-system's `thermal_effusivity` and `effusivity_partition` for the contact stage; `fs-material::visco` (`GeneralizedMaxwell`, `LoweredModel::modulus_checked` with `ViscoError::OutOfBand` mapped to `FCHEM-PROT-OUT-OF-BAND`, and Prony strain/stress recovery for `load_unload`) for M1 DMA and compression-set protocols; G-DATA-07 fails a one-byte tamper; G-VV-CG1-03: the enthalpy-method front position at p = 1 and T away from the front at p = 2 against the Neumann similarity solution, with PD-04 (1.008) reported as a mis-declared gate; G-VV-CG1-01: the worker composition MMS rows declared as data with gaps explicit; every refusal carries an `FCHEM-WK-*` code; e2e: `J0-touch`/worker evaluation |
@@ -7977,1 +7977,1 @@
-| BD-088 | M1 instrument cards and known answers | WP-18 | BD-087 | PROT-TOUCH-01/02, -DSC-01/02, -DMA-01/02, -CS-04 (J-A-04's card: `compression_set_iso1856` or `_astm_d3574_d`, declared before any data, both keys registered in §30.5 with their mandatory axes; GF-03 × ε on the original-thickness basis), -CS-01/02 (kept as foils) and -TACK-01 pass `protocol.check`; G-GYM-01 (GF-01, GF-02a, GF-02b, GF-03 and GF-11 on C1; the GF-11 fixture also under G-VV-CG2-02) and G-VV-CG2-01; G-GYM-02 on synthetic raw traces (PO-GYM-05); G-PROT-01 (Hongda parity; a 32–34 °C shear query refuses `FCHEM-PROT-OUT-OF-BAND`); e2e: `J0-touch`/initial touch on GF-02b |
+| BD-088 | M1 instrument cards and known answers | WP-18 | BD-087, BD-081 | PROT-TOUCH-01/02, -DSC-01/02, -DMA-01/02, -CS-04 (J-A-04's card: `compression_set_iso1856` or `_astm_d3574_d`, declared before any data, both keys registered in §30.5 with their mandatory axes; GF-03 × ε on the original-thickness basis), -CS-01/02 (kept as foils) and -TACK-01 pass `protocol.check`; through the worker (BD-081), G-GYM-01 (GF-01, GF-02a, GF-02b, GF-03 and GF-11 on C1; the GF-11 fixture also under G-VV-CG2-02), G-VV-CG2-01, and G-PROT-01 (Hongda parity and `LoweredModel::modulus_checked` out-of-band refusal; a 32–34 °C shear query refuses `FCHEM-PROT-OUT-OF-BAND`); G-GYM-02 on synthetic raw traces (PO-GYM-05); e2e: `J0-touch`/initial touch on GF-02b. **KILL-WK-03 form:** cards pass `protocol.check`, G-GYM-02 extraction parity passes on synthetic raw traces, GF-01/02a/02b/03/11 extraction checks run against recorded analytic/synthetic trace fixtures (no private constitutive law in `fchem-protocol`, INV-PROT-01), and live worker-backed G-PROT-01/G-GYM-01 arms are recorded `UNMEASURED-KILLED` with `FCHEM-WK-UNAVAILABLE` |
@@ -8045,1 +8045,1 @@
-| BD-130 | `J0-touch` worker stages | WP-32 | BD-067, BD-082, BD-088, BD-096, BD-100 | Before G-WK-01 the stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` and the journey is green; after it, initial touch and sustained absorption are scored separately against NULL-0 and NULL-1, sustained absorption reported per flux with the time at which the surface would have to exceed the skin-analog temperature (GF-11; OPEN-WEDGE-03 default); GF-02b within 1 %; recharge refuses `FCHEM-PROT-SUPERCOOL-UNMODELLED`; same-ISA bit replay; KILL-WEDGE-11 status recorded |
+| BD-130 | `J0-touch` worker stages | WP-32 | BD-067, BD-082, BD-088, BD-096, BD-100 | Before G-WK-01 the stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` and the journey is green; after it, initial touch and sustained absorption are scored separately against NULL-0 and NULL-1, sustained absorption reported per flux with the time at which the surface would have to exceed the skin-analog temperature (GF-11; OPEN-WEDGE-03 default); GF-02b within 1 %; recharge refuses `FCHEM-PROT-SUPERCOOL-UNMODELLED`; same-ISA bit replay; KILL-WEDGE-11 status recorded. **KILL-WK-03 form:** continuum stages return `Refused(FCHEM-WK-UNAVAILABLE)`, the thermal half runs on synthetic-oracle fixtures labelled as such (§37.5 G-WEDGE-01 row 1 fallback), and KILL-WEDGE-11 is recorded `UNMEASURED-KILLED` |
@@ -8047,1 +8047,1 @@
-| BD-132 | J-B-03 coating DMA stage | WP-33 | BD-089, BD-096 | PROT-DMA-01 near 1 Hz at skin temperature from a measured master curve; E-to-G without ν refuses `FCHEM-ID-MISSING-AXIS`; out-of-band and through-Tg refusals on the receipt |
+| BD-132 | J-B-03 coating DMA stage | WP-33 | BD-089, BD-096 | PROT-DMA-01 near 1 Hz at skin temperature from a measured master curve; E-to-G without ν refuses `FCHEM-ID-MISSING-AXIS`; out-of-band and through-Tg refusals on the receipt. **KILL-WK-03 form:** continuum evaluation returns `Refused(FCHEM-WK-UNAVAILABLE)`; pre-worker axis, out-of-band and through-Tg refusal checks still pass on the receipt |
@@ -8050,1 +8050,1 @@
-| BD-186 | J-A-04 compression-set physical stage (M1) | WP-32 | BD-088, BD-096, BD-082, BD-100 | `data/journeys/j-a-04/` keyed to `compression_set_iso1856` (or `_astm_d3574_d`, declared before any data) via PROT-CS-04; `load_unload` after a strain hold with the worker's `visco` law gives the Prony recovery, and GF-03 × ε on the original-thickness basis holds on synthetic cards; before G-WK-01 the stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` and the journey stays green; the chemical part refuses `FCHEM-PROT-NO-ADMITTED-RUNG`, naming the coupon test; passport present; JSON-lines journey log; fresh receipt on every merge (R1 review) |
+| BD-186 | J-A-04 compression-set physical stage (M1) | WP-32 | BD-088, BD-096, BD-082, BD-100 | `data/journeys/j-a-04/` keyed to `compression_set_iso1856` (or `_astm_d3574_d`, declared before any data) via PROT-CS-04; `load_unload` after a strain hold with the worker's `visco` law gives the Prony recovery, and GF-03 × ε on the original-thickness basis holds on synthetic cards; before G-WK-01 the stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` and the journey stays green; the chemical part refuses `FCHEM-PROT-NO-ADMITTED-RUNG`, naming the coupon test; passport present; JSON-lines journey log; fresh receipt on every merge. **KILL-WK-03 form:** physical stage returns `Refused(FCHEM-WK-UNAVAILABLE)` (basis conversion tested on synthetic trace fixtures); chemical refusal and receipt schema unchanged (R1 review) |
```

---

### `R2-agy_1-04` (high): Pin and compile-admit M0 foundations `FD-05`, `FD-15`, and `FD-20` in Week 1 (`BD-004`, `BD-005`)

**Rationale.**
§44.2 assigns these foundation dependencies to M0 crates:
- `fchem-molgraph` (row 3, line 5928): `FD-01, 20` (`franken_networkx` `fnx-algorithms`, whose admission gates in §41.3 line 5426 are `G-SUB-01, G-SUB-02`).
- `fchem-vv` (row 26, line 5951): `FD-05` (`fs-vvreg`), `FD-08` (`fs-eproc`), `FD-09` (`fs-package`, `fs-checker`, `fs-crosswalk`), `FD-15` (`fs-mms`, `fs-casebook`, `fs-detaudit`, whose admission gate in §41.3 line 5423 is `G-SUB-01`).

§44.3 (line 5962) mandates *"a crate uses a suite crate only after that FD row is admitted"*, and §41.5 / `BD-020` (`xtask check-stack-lock`) requires every `Cargo.lock` dependency to match a pinned row in `franken-stack.lock`. Yet in §56.2:
- `BD-004` pins only `FD-01, -02, -03 and FD-16` (omitting `FD-04, -05, -08, -09, -15, -20`).
- `BD-005` (`G-SUB-01`) compiles only a `"V0+V1 consumer"` (`FD-01..04`), omitting `FD-05`, `FD-15`, and `FD-20`.
- `BD-007` checks metadata only for `FD-08, -09, -10, -18`.

Inspecting the actual manifests confirms all three are clean today (`fs-vvreg`: 5 in-repo crates, 0 external; `fs-mms`/`fs-casebook`/`fs-detaudit`: 2/1/1 in-repo crates, 0 external; `franken_networkx/crates/fnx-algorithms` at `16d42659c9`: `nightly-2026-08-31`, `fnx-runtime` with `asupersync-integration` off), so pinning and compiling them in Week 1 (`BD-004`, `BD-005`) unblocks M0 `BD-020`, `BD-035`, `BD-057`, and `BD-061` with zero extra risk. *(The `BD-004` hunk is combined with `R2-agy_1-01` above.)*

**Proposed diff:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -7843,1 +7843,1 @@
-| BD-005 | G-SUB-01 compile receipt | WP-23 | BD-004 | A V0+V1 consumer compiles through rch on `nightly-2026-08-31` inside `franken_chemistry/`; command and output in `DEPENDENCY_ADMISSION.md`; gate record PASS, or the KILL-SUB-01 path opened after two failing clean pins |
+| BD-005 | G-SUB-01 compile receipt | WP-23 | BD-004 | A compile probe exercising every M0 foundation plus V1 — V0+V1 (`FD-01…04`), `fs-vvreg` (`FD-05`), `fs-mms`/`fs-casebook`/`fs-detaudit` as dev-deps (`FD-15`), and `fnx-algorithms` with `fnx-runtime` default features (`FD-20`, confirming zero `asupersync` via `BD-006`) — compiles through rch on `nightly-2026-08-31` inside `franken_chemistry/`; command and output in `DEPENDENCY_ADMISSION.md`; gate record PASS, or the KILL-SUB-01 path opened after two failing clean pins (FD-20 falls back to in-house ring perception per §41.3) |
```

---

### `R2-agy_1-05` (high): Resolve worker `asupersync` path-vs-git source and `patch_git` / `OPEN-SUB-01` behavior

**Rationale.**
In `frankensim` (`40fe38f418`), `crates/fs-exec/Cargo.toml` and `crates/fs-fft/Cargo.toml` pull `asupersync` by **path**, not from crates.io:
```toml
[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
asupersync = { path = "../../../asupersync" }
```
In the plan, §41.5 (lines 5484–5491) gives `FD-16` a single `source = "git+https://github.com/Dicklesworthstone/asupersync"` for `workspaces = ["main", "worker"]`, while §43.1 (line 5725) and `BD-078` (line 7961) put only `[patch.crates-io] asupersync` and `[patch."https://github.com/Dicklesworthstone/frankensim"]` in `workers/fsim-worker/Cargo.toml`.

Two concrete failures follow if implemented literally:
1. If `fchem-fsim-worker` declares `asupersync` via FD-16's git URL, Cargo's `[patch.crates-io]` does **not** rewrite git dependencies, so Cargo will link two `asupersync` packages (git + `../../.deps/asupersync`), failing `G-SUB-02`. Conversely, if `fchem-fsim-worker` declares `asupersync = { path = "../../.deps/asupersync" }` (or crates.io `"0.7.0"` rewritten by `[patch.crates-io]`), `xtask check-stack-lock` (`BD-020`) will reject it unless FD-16 explicitly allows `worker_source = "path:.deps/asupersync"` (matching FD-11's pattern).
2. Cargo matches `[patch."<url>"]` by exact string equality (`https://github.com/Dicklesworthstone/frankensim` ≠ `...frankensim.git`, and note `frankensim/constellation.lock` uses `.git`). Furthermore, if `OPEN-SUB-01` falls back to `.deps/frankensim` path dependencies in the main workspace, `fchem-wire` no longer uses a git source, so `BD-078`'s planted-defect test ("manifest lacking the git-URL patch splits `fs-evidence`") must explicitly plant a git-sourced `fs-evidence` dependency in the test fixture rather than assuming the main workspace uses git URLs.

**Proposed diff:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -5488,5 +5488,6 @@
 source = "git+https://github.com/Dicklesworthstone/asupersync"
+worker_source = "path:.deps/asupersync"     # fs-exec/fs-fft use path = "../../../asupersync"; same FD-16 rev
 rev = "<40-hex>"                            # HEAD observed at drafting: 9c64d5d89 (not a pin)
 version = "0.7.0"
 workspaces = ["main", "worker"]             # the MCP workspace keeps fastmcp's own id (FD-28)
 confined_to = ["fchem-runtime", "fchem-fsim-client", "fchem-ledger", "fchem-gym", "fchem-cli"]
@@ -5677,4 +5678,6 @@
-- **Worker.** One asupersync, reached by fs-exec and fs-fft through `.deps/asupersync`; the root patch points there.
+- **Worker.** One asupersync, reached by fs-exec and fs-fft through `path = "../../../asupersync"` (`.deps/asupersync`);
+  `fchem-fsim-worker` likewise consumes it by path (`../../.deps/asupersync`, never a git URL), and `[patch.crates-io]
+  asupersync` points there for any crates.io transitive dependency (`check-stack-lock` checks FD-16's `worker_source`).
   One package per fs-\* name as well: `fchem-wire` names FD-01…03 by git URL while fs-material names them by path,
   and Cargo treats the two sources as distinct packages, so a second root patch sends the git URL to the same paths
   (§43.1).
@@ -5725,6 +5728,8 @@
   The worker's root `Cargo.toml` carries two patches: `[patch.crates-io] asupersync` points at `../../.deps/asupersync`,
-  and `[patch."https://github.com/Dicklesworthstone/frankensim"]` sends fs-qty, fs-blake3, fs-obs, fs-ivl, fs-math,
-  fs-evidence and fs-matdb to `../../.deps/frankensim/crates/<name>`. Without the second, `fchem-wire`'s git
-  FD-01…03 and fs-material's path copies are distinct packages, and wire values cannot reach fs-material or fs-thermal
-  (R1 review). The clone sits at the FD-01 rev, so both sides compile the same sources; G-SUB-02 proves one package
-  per fs-\* name.
+  (with `fchem-fsim-worker` naming `asupersync` by path, matching `fs-exec`/`fs-fft`, never by git URL), and
+  `[patch."https://github.com/Dicklesworthstone/frankensim"]` (canonical URL with no `.git` suffix, matching `fchem-wire`'s
+  `git =` URL verbatim) sends fs-qty, fs-blake3, fs-obs, fs-ivl, fs-math, fs-evidence and fs-matdb to
+  `../../.deps/frankensim/crates/<name>`. Without the second (whenever the main workspace uses git URLs rather than the
+  OPEN-SUB-01 `.deps/` path fallback), `fchem-wire`'s git FD-01…03 and fs-material's path copies are distinct packages,
+  and wire values cannot reach fs-material or fs-thermal (R1 review). The clone sits at the FD-01 rev, so both sides
+  compile the same sources; G-SUB-02 proves one package per fs-\* name.
@@ -7846,1 +7851,1 @@
-| BD-008 | G-WK-00 R002 probe `probes/r002-tierb/` | WP-23 | BD-004 | `cargo tree` and `cargo check` through rch with salt and root patch exit 0 for fs-material, then fs-bo, with one asupersync id, on `-08-31` first (OPEN-SUB-02); probe receipt with cost; or the KILL-WK-03 record and its fallback |
+| BD-008 | G-WK-00 R002 probe `probes/r002-tierb/` | WP-23 | BD-004 | `cargo tree` and `cargo check` through rch with salt, `asupersync` via `../../.deps/asupersync` (plus `[patch.crates-io]`), and the canonical-URL FrankenSim patch exit 0 for fs-material, then fs-bo, with one asupersync id and no fs-\* name twice, on `-08-31` first (OPEN-SUB-02); probe receipt with cost; or the KILL-WK-03 record and its fallback |
@@ -7866,1 +7871,1 @@
-| BD-020 | `xtask check-stack-lock` | WP-27 | BD-017, BD-010 | Lock ↔ `Cargo.lock` ↔ `.deps/` heads; `confined_to` via `cargo tree -i`; the sibling revisions recorded in `upstream.lock` (BD-181) match the `.deps/` sibling clones, and the restored `.deps/frankensim` tracked files re-hash to the lock; a planted rev mismatch, a planted sibling drift and a planted confinement breach fail |
+| BD-020 | `xtask check-stack-lock` | WP-27 | BD-017, BD-010 | Lock ↔ `Cargo.lock` ↔ `.deps/` heads (including FD-16's `worker_source = path:.deps/asupersync` in the worker workspace); `confined_to` via `cargo tree -i`; the sibling revisions recorded in `upstream.lock` (BD-181) match the `.deps/` sibling clones, and the restored `.deps/frankensim` tracked files re-hash to the lock; a planted rev mismatch, a planted sibling drift and a planted confinement breach fail |
@@ -7961,1 +7966,1 @@
-| BD-078 | Worker workspace `workers/fsim-worker/` | WP-26 | BD-077, BD-008 | Opens only on BD-008's G-WK-00 PASS record; if BD-008 closed on the KILL-WK-03 record, this bead and BD-079 stay open as gated, never closed as dropped (ADR-015), BD-081 and BD-082 close in their KILL-WK-03 forms, and BD-142 records the one sanctioned edge change (BD-081 → BD-079 released). Own `Cargo.lock`, toolchain and salt; two root patches, `[patch.crates-io] asupersync` and `[patch."https://github.com/Dicklesworthstone/frankensim"]` (§43.1); path dependency on the 2-crate wire closure (`fchem-wire`, `fchem-elements`, over FD-01…03); G-SUB-02 one asupersync and no fs-\* name twice, with the planted manifest lacking the git-URL patch (fs-evidence split into a git and a path package) failing; `cargo tree` shows no fsqlite or fs-matdb-store (INV-WK-09); G-WK-04 builds the wire closure in both workspaces |
+| BD-078 | Worker workspace `workers/fsim-worker/` | WP-26 | BD-077, BD-008 | Opens only on BD-008's G-WK-00 PASS record; if BD-008 closed on the KILL-WK-03 record, this bead and BD-079 stay open as gated, never closed as dropped (ADR-015), BD-081 and BD-082 close in their KILL-WK-03 forms, and BD-142 records the one sanctioned edge change (BD-081 → BD-079 released). Own `Cargo.lock`, toolchain and salt; `asupersync` consumed by path `../../.deps/asupersync` (matching `fs-exec`/`fs-fft`) plus `[patch.crates-io] asupersync` and (when main uses git URLs) `[patch."https://github.com/Dicklesworthstone/frankensim"]` (canonical URL without `.git`, §43.1); path dependency on the 2-crate wire closure (`fchem-wire`, `fchem-elements`, over FD-01…03); G-SUB-02 one asupersync and no fs-\* name twice, with a planted manifest containing an unpatched git `fs-evidence` alongside path `fs-material` failing (exercised even if OPEN-SUB-01 uses `.deps/` paths in main); `cargo tree` shows no fsqlite or fs-matdb-store (INV-WK-09); G-WK-04 builds the wire closure in both workspaces |
```

---

### `R2-agy_1-06` (high): Keep Tier A `fs-voi` (FD-06) in `fchem-gym` (`BD-162`), not in the worker (`BD-161`)

**Rationale.**
Inspecting `frankensim/crates/fs-voi/Cargo.toml` at both `93cb0d8678` and `40fe38f418` confirms `fs-voi` depends only on `fs-evidence` and `fs-math`: 6 in-repo crates (`fs-blake3`, `fs-evidence`, `fs-math`, `fs-obs`, `fs-qty`, `fs-voi`), zero `asupersync`, zero external crates. That is why §41.4 FD-06 (line 5453), §44.2 row 25 (`fchem-gym`, line 5950), §50.2 `G-GYM-08` (line 6939), Appendix F FD-06 (line 8758), and Appendix H X003 (line 8995, which explicitly refuted "fs-voi belongs with Tier B") all place `fs-voi` in Tier A inside `fchem-gym`.

By contrast, `BD-161` (line 8107, `WP-26`) states: `fs-bo and fs-voi through the worker | Admitted under the G-WK-01 rules, never linked in the main workspace`. That contradicts §41.4/§44.2 (where `check-stack-lock` confines FD-06 to `fchem-gym`) and forces VOI ranking across FCHEMWK (burning one of the 5 reserved request kinds). Only `fs-bo` (FD-12, 36 in-repo crates + `asupersync`) belongs in the worker (`BD-161`); `fs-voi` (FD-06) belongs in `fchem-gym` under `BD-162` (`WP-20`).

**Proposed diff:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -8107,2 +8107,2 @@
-| BD-161 | fs-bo and fs-voi through the worker | WP-26 | BD-143, BD-082 | Admitted under the G-WK-01 rules, never linked in the main workspace; CG1-06 fails PD-24 on every rung exposing gradients; the fs-bo reply mapped into `fchem-gym::SurrogateView` (prediction, band, training-support set; BD-105), with CGX-05 rerun on the real surrogate: PD-48 fails and an in-support optimum passes |
-| BD-162 | VOI against the heuristic: G-GYM-08 | WP-20 | BD-161, BD-098 | ≤ 0.7× `heuristic_choice` cost over ten paired seeds with 95 % paired lower bound > 0, or KILL-GYM-02 recorded and the gap ladder stays default |
+| BD-161 | fs-bo through the worker (FD-12) | WP-26 | BD-143, BD-082 | Tier B `fs-bo` admitted in the worker under the G-WK-01 rules, never linked in the main workspace (`fs-voi`, FD-06, is Tier A in `fchem-gym`, BD-162); CG1-06 fails PD-24 on every rung exposing gradients; the fs-bo reply mapped into `fchem-gym::SurrogateView` (prediction, band, training-support set; BD-105), with CGX-05 rerun on the real surrogate: PD-48 fails and an in-support optimum passes |
+| BD-162 | `fs-voi` (FD-06) in `fchem-gym` and VOI against the heuristic: G-GYM-08 | WP-20 | BD-161, BD-098 | Tier A `fs-voi` (`recommend_unknown_resolutions`, 6 in-repo crates) linked in `fchem-gym` behind `G-GYM-08` (§41.4 FD-06, §44.2 row 25, X003); ≤ 0.7× `heuristic_choice` cost over ten paired seeds with 95 % paired lower bound > 0, or KILL-GYM-02 recorded and the gap ladder stays default |
```

---

### `R2-agy_1-07` (high): Close ADR-016.13 thin-M0-slice leaks in `BD-052`, `BD-126`, `BD-127`, and `WP-01`

**Rationale.**
Reviewing all three ADR-016.13 thin M0 slices (`fchem-molgraph`, `fchem-packs`, `fchem-runtime`) against §56.3–§56.4:
- **`fchem-molgraph` (3–6k M0 slice):** Cleanly split between `BD-036` (M0) and `BD-182` (M1, depends on `BD-075, BD-036`), except §55.1 `WP-01` (line 7708) still lists phases `M0 (parity M3)` instead of `M0–M1 (parity M3)`.
- **`fchem-runtime` (1.5–3k M0 slice):** Cleanly split between `BD-029`/`BD-030` (M0) and `BD-183` (M1, depends on `BD-075, BD-030`).
- **`fchem-packs` (2–4k M0 slice):** Two defects:
  1. §44.2 row 11 (line 5936) and ADR-016.13 (line 5992) place `import-upstream` and a `material-tsv-v1` emit and round trip in the M0 slice, deferring `interface-tsv-v1`, `constitutive-v1`, and full `G-DATA-05` parity to M1 (`BD-127`). Yet `BD-052` (M0, line 7918) never mentions `import-upstream` or `material-tsv-v1` emit/round-trip — leaving `BD-055`/`BD-056` without a bead that implements `import-upstream`.
  2. `BD-126` (M1, line 8036) depends only on `BD-053` and `BD-127` (M1, line 8037) depends only on `BD-052` — **neither depends on `BD-075` (`G-WEDGE-00`)!** Under §56.7 rule 3 ("Agents take only ready beads"), an agent can pull `BD-126` and `BD-127` during M0 as soon as `BD-052`/`BD-053` close, writing the M1 emitters into `fchem-packs` before M0 exits and violating ADR-016.13's `2–4k` `slice_by_row` LOC cap (`G-SUB-07`).

**Proposed diff:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -7708,1 +7708,1 @@
-| WP-01 | Alembic | SR0 core identity: elements, atomic-weight intervals, canonical encoding, formula grammar, molecular graphs, SMILES subset | `fchem-elements`, `-formula`, `-molgraph` | M0 (parity M3) | M0 row open (week-1 record) | G-RUNG-01; G-VV-CG0-01, CG3-01, -02, -04, -11; CGX-04; G-ID-07 (M3) | WP-27 |
+| WP-01 | Alembic | SR0 core identity: elements, atomic-weight intervals, canonical encoding, formula grammar, molecular graphs, SMILES subset (M0) and SMARTS/canonical SMILES (M1, BD-182) | `fchem-elements`, `-formula`, `-molgraph` | M0–M1 (parity M3) | M0 row open (week-1 record) | G-RUNG-01; G-VV-CG0-01, CG3-01, -02, -04, -11; CGX-04; G-ID-07 (M3) | WP-27 |
@@ -7918,1 +7918,1 @@
-| BD-052 | Tiers, quarantine, corpus seal, MVC manifests, bin `fchem-pack` | WP-08 | BD-051, BD-047 | Four tiers with the T-FACTS ≤ 32-claim cap; a one-byte tamper and a re-tier each change the seal; seal recompute ≤ 1 s; property test: the seal is independent of file order; e2e: `J0-touch`/identity cards resolve under the seal |
+| BD-052 | Tiers, quarantine, corpus seal, MVC manifests, bin `fchem-pack` (M0 slice, ADR-016.13) | WP-08 | BD-051, BD-047 | The ADR-016.13 M0 slice (2–4k LOC): four tiers with `licence-map.toml` and the T-FACTS ≤ 32-claim cap, quarantine, `CorpusSeal` (a one-byte tamper and a re-tier each change the seal; recompute ≤ 1 s; property test: independent of file order), MVC manifests, `fchem-pack import-upstream` (invoking BD-181's pinned xtask binary, or the OPEN-DATA-10 fallback), and a `material-tsv-v1` emit and `NormalizedPack` round trip; e2e: `J0-touch`/identity cards resolve under the seal |
@@ -8036,2 +8036,2 @@
-| BD-126 | Durability-card axes and σ_R lint | WP-08 | BD-053 | G-ID-03 refuses a card missing `recovery_time`; G-DATA-13 refuses a card missing its mandatory endpoint axes; G-ID-04 refuses ER-V without a σ_R source |
-| BD-127 | Destination-agnostic emitter | WP-09 | BD-052 | Emission to all three destinations gives identical per-file BLAKE3 (G-DATA-16); the `interface-tsv-v1` and `constitutive-v1` emitters (the `fchem-packs` M1 slice, ADR-016.13) beside `material-tsv-v1`; `fchem-pack` and the pinned xtask give the same compiled hash on every emitted family (G-DATA-05; the BD-181 binary, or the OPEN-DATA-10 default with packs flagged `parity-unverified`) |
+| BD-126 | Durability-card axes and σ_R lint | WP-08 | BD-075, BD-053 | G-ID-03 refuses a card missing `recovery_time`; G-DATA-13 refuses a card missing its mandatory endpoint axes; G-ID-04 refuses ER-V without a σ_R source |
+| BD-127 | Destination-agnostic emitter | WP-09 | BD-075, BD-052 | Emission to all three destinations gives identical per-file BLAKE3 (G-DATA-16); the `interface-tsv-v1` and `constitutive-v1` emitters (the `fchem-packs` M1 slice, ADR-016.13) beside `material-tsv-v1`; `fchem-pack` and the pinned xtask give the same compiled hash on every emitted family (G-DATA-05; the BD-181 binary, or the OPEN-DATA-10 default with packs flagged `parity-unverified`) |
```

---

### `R2-agy_1-08` (medium): Decouple `RAYON_NUM_THREADS` re-exec from `fchem_runtime::enter` (safe under `cargo test`) and resolve `[U]` on `fnx-algorithms`

**Rationale.**
1. **Callee audit of `fnx-algorithms` (`16d42659c9`):** Inspecting `crates/fnx-algorithms/src/lib.rs:22120-22800` (`minimum_cycle_basis`, `minimum_cycle_basis_with_chord_order`, `minimum_cycle_basis_core_with_chord_order` and all 14 internal helpers) and `:34111-34400` (`is_isomorphic`, `is_isomorphic_with_adjacency`, `backtrack`) against all 25 `parallel_pool` / `rayon` sites in the file confirms that **neither function nor any of its callees invokes `parallel_pool()` or `rayon`**. That closes the `[U]` in §41.3 while keeping the `RAYON_NUM_THREADS` cap as defense-in-depth.
2. **Re-exec inside `enter()` breaks M0 `cargo test` and duplicates PIDs:** §46.3 (line 6163) and `BD-030` (line 7881) have `fchem_runtime::enter` re-execute `std::env::current_exe()` when `RAYON_NUM_THREADS` is unset or above the grant. In M0, `fchem-cli` does not exist; every caller of `fchem_runtime::enter` runs inside a `cargo test` harness binary (`BD-029`, `BD-030`, `BD-064`). Calling `CommandExt::exec` from inside a unit test replaces the entire test runner process (aborting parallel tests), while `Command::spawn().wait()` re-runs the whole test harness recursively and in production (`fchemd`) leaves a duplicate parent PID breaking signal delivery and watchdog `Child::kill`.
3. **Clean Rust design (zero `unsafe`, compliant with `INV-SUB-08`):** Put the one-shot re-exec in a dedicated `main()`-only preamble (`fchem_runtime::ensure_thread_env(max_cores)` using safe `std::os::unix::process::CommandExt::exec` on Unix, tested via a small subprocess test binary in `BD-030`), make `fchem_runtime::enter` fail closed when `RAYON_NUM_THREADS` is above the grant (or unset in production mode) without execing inside `cargo test`, and have `xtask journey` pass `RAYON_NUM_THREADS` via `Command::env` at M0.

**Proposed diff:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -5426,1 +5426,1 @@
-| franken_networkx (FD-20) | Consume in `fchem-molgraph` + Oracle (CG3-02) | `fnx-algorithms`: `is_isomorphic`, `minimum_cycle_basis` (X-B1-8); `asupersync-integration` off. `fnx-algorithms` links rayon unconditionally; its private pool is sized from `RAYON_NUM_THREADS`, else `RAYON_RS_NUM_CPUS`, else `available_parallelism()` (`src/lib.rs:107-131`), so §46.3 caps the variable. The bodies of the two functions used do not call that pool at `16d42659c9`; their callees were not audited [U]. Observed 0.4.1 on `nightly-2026-08-31`, asupersync optional `>=0.3.4, <0.8` | git rev + feature ceiling | G-SUB-01, G-SUB-02 | In-house ring perception; permutation oracle n ≤ 9 |
+| franken_networkx (FD-20) | Consume in `fchem-molgraph` + Oracle (CG3-02) | `fnx-algorithms`: `is_isomorphic`, `minimum_cycle_basis` (X-B1-8); `asupersync-integration` off. `fnx-algorithms` links rayon unconditionally; its private pool is sized from `RAYON_NUM_THREADS`, else `RAYON_RS_NUM_CPUS`, else `available_parallelism()` (`src/lib.rs:107-131`), so §46.3 caps the variable as defense-in-depth. Neither function nor any of its callees calls `parallel_pool()` or `rayon` at `16d42659c9` (`src/lib.rs:22120-22800`, `:34111-34400`). Observed 0.4.1 on `nightly-2026-08-31`, asupersync optional `>=0.3.4, <0.8` | git rev + feature ceiling | G-SUB-01, G-SUB-02 | In-house ring perception; permutation oracle n ≤ 9 |
@@ -6163,1 +6163,1 @@
-| Threads | Pools sized to granted cores; the worker's from `WireBudget.threads`; grants across a job ≤ 8. Rayon-backed dependencies (franken_networkx's `fnx-algorithms`, FD-20) read `RAYON_NUM_THREADS`: `fchem_runtime::enter` checks at startup that it is set at or below the grant and otherwise re-executes the binary once with it set, and every child spawn sets it through `Command::env` (`std::env::set_var` is `unsafe` from edition 2024 and barred by INV-SUB-08) | Oversubscription by our code and by Rayon pools | Non-Rayon threads spawned inside a foreign crate [U] |
+| Threads | Pools sized to granted cores; the worker's from `WireBudget.threads`; grants across a job ≤ 8. Rayon-backed dependencies (franken_networkx's `fnx-algorithms`, FD-20) read `RAYON_NUM_THREADS`: binary entrypoints (`fchem`, `fchemd`) call `fchem_runtime::ensure_thread_env(max_cores)` before spawning threads (using safe `std::os::unix::process::CommandExt::exec` to re-exec once in-place with `RAYON_NUM_THREADS` set when unset or above the grant), `fchem_runtime::enter` verifies the bound without re-execing (so `cargo test` harnesses never exec themselves), and every child spawn (`xtask journey`, worker, heavy kernels) sets it via `Command::env` (`std::env::set_var` is `unsafe` from edition 2024 and barred by INV-SUB-08) | Oversubscription by our code and by Rayon pools | Non-Rayon threads spawned inside a foreign crate [U] |
@@ -7881,1 +7881,1 @@
-| BD-030 | Envelope enforcement (in-process half) and lineage charging | WP-24 | BD-029 | The ADR-016.13 M0 slice: admission against the lineage envelope, `KernelBudget` at every `Checkpoint`, ≤ 8-core grants, retries and resumes charged to a `LineageId`; `fchem_runtime::enter` checks `RAYON_NUM_THREADS` at startup and re-executes once with it set (§46.3), and a planted unset or too-large value triggers exactly one re-exec; G-SUB-08's in-process half both ways (9-thread pool, retry storm past 3600 s, resumed chain; honest controls untouched); G-VV-CG4-05; PD-38 fails; e2e: a `J0-network` stage charged to its lineage with grants logged. The child-process watchdog, the 20 GiB and non-checkpointing arms and KILL-SUB-03 are BD-183 (M1) |
+| BD-030 | Envelope enforcement (in-process half) and lineage charging | WP-24 | BD-029 | The ADR-016.13 M0 slice: admission against the lineage envelope, `KernelBudget` at every `Checkpoint`, ≤ 8-core grants, retries and resumes charged to a `LineageId`; `fchem_runtime::ensure_thread_env` re-execs a standalone binary once in-place via safe `CommandExt::exec` when `RAYON_NUM_THREADS` is unset or above the grant (tested via a dedicated subprocess test binary, not inside `cargo test`), while `enter` refuses an over-grant value without re-execing (§46.3); G-SUB-08's in-process half both ways (9-thread pool, retry storm past 3600 s, resumed chain; honest controls untouched); G-VV-CG4-05; PD-38 fails; e2e: a `J0-network` stage charged to its lineage with grants logged. The child-process watchdog, the 20 GiB and non-checkpointing arms and KILL-SUB-03 are BD-183 (M1) |
```

---

### `R2-agy_1-09` (medium): Fix three small W1/M0/M1 bead paper cuts (`BD-010`, `BD-070`, `BD-116`)

**Rationale.**
1. **`BD-010` (`G-SUB-03 drift baseline`, line 7848):** Running `rustdoc +nightly-2026-08-31 --help` shows `-w, --output-format [html]`; generating rustdoc JSON on `nightly-2026-08-31` requires `-Z unstable-options --output-format json`.
2. **`BD-070` (`OPEN-OWN-02 ruling or default`, line 7946):** `Done when` updates `AGENTS.md`'s RULE 1.1 section created in `BD-003`, yet `BD-070` depends only on `BD-001` (not `BD-003`). Adding `BD-003` prevents an agent from closing `BD-070` before `AGENTS.md` exists (and adds `WP-23` to `WP-37`'s `Draws on`).
3. **`BD-116` (`Network closed forms`, line 8021):** §54.3 M1 Acceptance (line 7457) and §50.2 (line 6949) require `G-RUNG-03` (closed-forms clause) at M1, yet `BD-116` never names `G-RUNG-03` (only M2 `BD-153` mentions `G-RUNG-03`'s kinetic-MC clause).

**Proposed diff:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -7744,1 +7744,1 @@
-| WP-37 | Owner/Governance | Owner packet, OPEN-OWN rulings and defaults, ADRs, month-3 branch, phase reviews and gate records | operator, owner | Week 1–M6 | none | Packet sent; each OPEN-OWN closed or default recorded; G-WEDGE-00…06 records | WP-34 |
+| WP-37 | Owner/Governance | Owner packet, OPEN-OWN rulings and defaults, ADRs, month-3 branch, phase reviews and gate records | operator, owner | Week 1–M6 | none | Packet sent; each OPEN-OWN closed or default recorded; G-WEDGE-00…06 records | WP-23, WP-34 |
@@ -7848,1 +7848,1 @@
-| BD-010 | G-SUB-03 drift baseline | WP-23 | BD-007 | V0 closure recomputed (0 asupersync, 0 registry packages); per-crate source hashes stored; weekly tripwire scheduled; the tripwire diffs a rustdoc-JSON public-item digest per V0 crate (nightly `--output-format json`) against the stored baseline, and a planted public-item change makes it run `br create` with the crate, the item and both revisions |
+| BD-010 | G-SUB-03 drift baseline | WP-23 | BD-007 | V0 closure recomputed (0 asupersync, 0 registry packages); per-crate source hashes stored; weekly tripwire scheduled; the tripwire diffs a rustdoc-JSON public-item digest per V0 crate (nightly `-Z unstable-options --output-format json`) against the stored baseline, and a planted public-item change makes it run `br create` with the crate, the item and both revisions |
@@ -7946,1 +7946,1 @@
-| BD-070 | OPEN-OWN-02 ruling or default | WP-37 | BD-001 | ADR or recorded default (binding; cumulative charging; no chains); `AGENTS.md`'s RULE 1.1 section (BD-003) updated to the ruling, or marked "default governs" |
+| BD-070 | OPEN-OWN-02 ruling or default | WP-37 | BD-001, BD-003 | ADR or recorded default (binding; cumulative charging; no chains); `AGENTS.md`'s RULE 1.1 section (BD-003) updated to the ruling, or marked "default governs" |
@@ -8021,1 +8021,1 @@
-| BD-116 | Network closed forms | WP-12 | BD-115, BD-041 | Gel point as an exact radicand p_c² with an fs-ivl enclosure of the root, on group-fraction-weighted f_w and PU-CONV-1 constants only; Macosko–Miller w_sol, ν_e and μ_e, with 0 ≤ μ_e ≤ (2/3)ν_e; the three-member plateau bracket (affine, phantom (ν_e − μ_e)RT, trapped-entanglement); GF-05; G-VV-CG0-11 fails PD-20, PD-64 and PD-65, with rational and irrational gel-point fixtures each carrying its root enclosure; metamorphic: w_sol = 1 below p_c and continuous at p_c; ≤ 10 µs per candidate; e2e: `J0-network`/network |
+| BD-116 | Network closed forms | WP-12 | BD-115, BD-041 | Gel point as an exact radicand p_c² with an fs-ivl enclosure of the root, on group-fraction-weighted f_w and PU-CONV-1 constants only; Macosko–Miller w_sol, ν_e and μ_e, with 0 ≤ μ_e ≤ (2/3)ν_e; the three-member plateau bracket (affine, phantom (ν_e − μ_e)RT, trapped-entanglement); GF-05; G-RUNG-03 (closed-forms clause) and G-VV-CG0-11 fail PD-20, PD-64 and PD-65, with rational and irrational gel-point fixtures each carrying its root enclosure; metamorphic: w_sol = 1 below p_c and continuous at p_c; ≤ 10 µs per candidate; e2e: `J0-network`/network |
```

---

## 4. Checked and sound

Every item below was independently verified against the real repositories (`git show` / `git grep` at `frankensim` `93cb0d8678` & `40fe38f418`, `asupersync` `9c64d5d890`, `franken_networkx` `16d42659c9`, and sibling HEADs) and against the plan text:

- **FrankenSim Tier A, Tier A\*, dev, and `xtask` closures are intact at HEAD `40fe38f418` (identical to `93cb0d8678`):**
  - `fs-qty` (2 in-repo: `fs-blake3`, `fs-qty`), `fs-evidence` (4), `fs-matdb` (7: `fs-blake3`, `fs-evidence`, `fs-ivl`, `fs-matdb`, `fs-math`, `fs-obs`, `fs-qty` — exact match to §43.1's 7 patched crates), `fs-thermochem` (8), `fs-vvreg` (5), `fs-voi` (6), `fs-surrogate` (1 with default features), `fs-eproc` (2; `conformal-hardening = []` adds no deps), `fs-package` (6), `fs-checker` (7), `fs-crosswalk` (1), `fs-govern` (7), `fs-rand` (2: `fs-math`, `fs-rand`), `fs-mms` (2), `fs-casebook` (1), `fs-detaudit` (1), `xtask` (12 in-repo, 0 external).
  - Only one nightly `#![feature(...)]` exists across `crates/` and `xtask/`: `crates/fs-qty/src/lib.rs:20` (`#![feature(generic_const_exprs)]`). Actual compilation of `fs-qty` and Tier B under `nightly-2026-08-31` was not run (**[U]**, gated by Week-1 `BD-005` and `BD-008`).
- **FrankenSim Tier B closures and `fs-la/build.rs` layout match Part VII:**
  - At `40fe38f418`: `fs-material` = 39 in-repo + `asupersync`; `fs-thermal` = 35 + `asupersync`; `fs-system` = 10 + `asupersync` (all 9 deps inside `fs-material`, zero fsqlite); `fs-porous` = 34 + `asupersync`; `fs-conduction` = 45 + `asupersync` (zero fsqlite); `fs-bo` = 36 + `asupersync` (zero fsqlite); `fs-uq` = 38 + `asupersync`.
  - `crates/fs-la/build.rs:230-286, 309-356, 487-503` and `build_identity_support.rs:20` read `../../Cargo.toml`, `../../Cargo.lock`, `../../constellation.lock`, `../asupersync/{src,asupersync-macros/src,franken_decision/src,franken_evidence/src,franken_kernel/src,assets/dashboard.html}` (verified zero symlinks in those `asupersync` trees at `9c64d5d890`), and admit `[env] FRANKENSIM_DEPGRAPH_SALT` from `.cargo/config.toml`.
- **FrankenSim public APIs cited by Parts V–VII and M0/M1/M2 beads all exist with the cited signatures:**
  - **V0/A\*:** `fs-qty/src/chemistry.rs:90,131` (`SpeciesId`, `ElementId`); `fs-qty/src/json.rs:1-35`; `fs-math/src/lib.rs:31` & `det.rs:1-55`; `fs-ivl/src/lib.rs:1-45`; `fs-blake3` `ContentHash`; `fs-evidence/src/admitted.rs:133-136,221-282` (`AdmissionVerifier`, `AdmittedColor`, `from_receipt`); `fs-matdb/src/cards.rs:428,631` (`MaterialStateId`, `MaterialCard::supersede`), `lib.rs:581` (`PropertyKey`), `pack.rs:462` (`NormalizedPack::new`), `material_pack.rs:66` (`NormalizedMaterialCardPack::new`), `interface_pack.rs:45` (`NormalizedInterfacePack::new`), `model_pack.rs:178` (`NormalizedModelPack::new`), `query.rs:1990-1992` (`provenance_prefix`); `fs-vvreg/src/corpus.rs:646,806` (`CorpusDataset`, `admit_dataset`) & `partition.rs:716,1104` (`PartitionLedger`, `ModelTaint`); `fs-eproc/src/lib.rs:60` (`BettingEProcess`) & `hardening.rs:173,246,300` (`DriftMonitor`, `CoverageClaim`, `fcr_flag`); `fs-govern/src/certificate_regimes.rs:224-230` (`CR-07`); `fs-rand/src/lib.rs:1-15` (Philox); `fs-voi/src/lib.rs:390,517` (`ActionKind`, `recommend_unknown_resolutions`).
  - **Worker / Tier B:** `fs-material/src/phase/composite.rs:95-134,669` (`PcmComposite::try_new`, `impl ThermalLaw for PcmComposite<'_>`); `fs-material/src/thermal/conduction/composite.rs:49-115` (`PreparedPcmConductivity`, `PcmConductionMorphology::{Parallel, Series}`); `fs-thermal/src/enthalpy/conduction.rs:41-95` (`ConductivityLaw`, `ConductiveLink`, `ConductiveReservoir`, `ConductiveAmbient`); `fs-system/src/system.rs:4404-4449` (`thermal_effusivity`, `effusivity_partition`); `fs-material/src/visco.rs:391,805,826` (`GeneralizedMaxwell`, `LoweredModel::modulus_checked`, `ViscoError::OutOfBand`), `visco/source.rs:430` (`PronyReferenceCoupon::advance_strain`), `visco/stress_control.rs:77` (`StressControl`), `visco/temperature/scalar.rs:91` (`TemperatureShift::shift_modified_zener`); `fs-material/src/lib.rs:195` (`SmallStrainLaw`); `fs-material/src/coating.rs:34,113` (`ResolvedCoating::law()`); `fs-material/src/phase/crystallization.rs:219` (`CrystallizationCaloricPair`) & `kinetics.rs:18` (`PreparedCrystallizationRate`); `fs-thermal/src/crystallization.rs:61,94,229` (`EquivalentAgeRemelting`, `CrystallizationCaloric`, `CrystallizationLaw`) & `enthalpy/crystallization.rs:61` (`CrystallizationMaterial`).
  - **`seed-v1` packs & `xtask`:** All 873 `seed-v1` manifests exist at `40fe38f418`, including all 4 Tg packs in §30.6, `fsri-memory-foam-pad-unconditioned-2022` (§38.8), `hongda-pu65-deng2025-prony-reference` (`BD-088`), and `zotefoams-plastazote-ld33-2026`; `xtask/src/main.rs:212-223` matches §44.5's ten `CONTRACT.md` headings verbatim; `xtask/src/matdb_pack.rs:905-945,1027-1034` admits absolute `--manifest`/`--out` and `--material-state` revision 0.
- **`asupersync` `9c64d5d890` (`0.7.0`) APIs match both `fchem-runtime` (§42) and `fs-exec`/`fs-fft`:**
  - Verified `RuntimeBuilder` (`src/runtime/builder.rs:2786`), `blocking_threads` (`:3199`), `block_on`/`block_on_with_budget` installing ambient `Cx::set_current` (`:4871-4906`), `Cx<Caps = cap::All>` (`src/cx/cx.rs:470`), `Cx::current` (`:972`), `Cx::checkpoint` (`:3023`), `Cx::spawn` (`:5507`), `Cx::spawn_blocking` (`:6004`), `Cx::for_testing*` (`:7046`), `Cx::scoped_cpu`/`CpuCx`/`ScopedCpuError` (`src/cx/scoped_cpu.rs:152,195,362`), `Budget { deadline, poll_quota, cost_quota, priority }` & `Budget::meet`/`INFINITE` (`src/types/budget.rs:177,222,592`), `Outcome<T, E>` (`src/types/outcome.rs:221`), `SendPermit::send -> Outcome` / `try_send -> Result` (`src/channel/mpsc.rs:1630-1639`), `LabRuntime`/`LabConfig`/`OracleSuite` (`src/lab/runtime.rs:2416,2473`, `src/lab/oracle/mod.rs:343-1509`), `#[asupersync::main]` (`asupersync-macros/src/entry.rs:118`), and binary-only `frankenlab` (`frankenlab/Cargo.toml`, `frankenlab/src/main.rs:64-91`).
  - `fastmcp_rust` (`83e9186372`) genuinely pins `asupersync = "=0.6.2"` on `nightly-2026-08-25`, confirming the separate `adapters/mcp/` workspace design (§29.1, §41.3).
- **LOC budget sums in §44.2 and ADR-016.13 are arithmetically exact:**
  - Verified by script: 27 main-workspace crates sum to `127.5–256.5k`; M0 12 crates full = `42.0–85.5k` (`45.0–91.5k` with `xtask`), M0 12 crates sliced (ADR-016.1, .2, .13) = `28.0–57.5k` (`31.0–63.5k` with `xtask`), matching §44.2 line 5919 and ADR-016.13 line 5992.
- **Items that remain [U] (cannot verify read-only without executing builds/network/hardware):**
  - Actual compilation of FrankenSim V0/V1/A\*/Tier B crates under `nightly-2026-08-31` (`BD-005`, `BD-008`, `OPEN-SUB-02`).
  - `rch` worker remote GitHub reachability (`OPEN-SUB-01`) and `aarch64` worker availability (`BD-009`, `BD-027`, `BD-062`).
  - Exact `br` import CLI flags (§56.7).
