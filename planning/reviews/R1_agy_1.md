# Phase 7 Fresh-Eyes Plan Review — Round R1 (`agy_1`)

**Reviewer pane:** `agy_1`
**Focus:** Part V (Materials Data / Stockroom), Part VI (Flagship Journeys), Part VII (Substrate, Suite and Engineering / Airlock)
**Special lens:** Buildability on the real FrankenSim (`/Users/jemanuel/projects/frankensim`, observed at `f2cc89fb85`) and `asupersync` (`/Users/jemanuel/projects/asupersync`, observed at `9c64d5d89`) codebases, plus sibling suite repositories in `/Users/jemanuel/projects/`, and whether the flagship journeys are achievable in their scheduled months.
**Plan reviewed:** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (8,799 lines; Part IX placeholder out of scope).

---

## 1. Verdict

Parts V, VI, and VII are remarkably well grounded in the real FrankenSim and `asupersync` codebases—almost every cited corpus statistic, `seed-v1`/`kitchen-v1` pack name, recipe stoichiometry derivation, Tier A/Tier B closure boundary, and `fs-evidence`/`fs-matdb`/`asupersync` invariant checks out verbatim against disk—**but the plan is not yet buildable as written without fixing two critical Cargo/workspace breaks and several high-severity wiring and schedule defects**. The single most important change is **fixing the worker/airlock and `.deps/` Cargo graph (`R1-agy_1-01` and `R1-agy_1-02`)**: as specified, `workers/fsim-worker/` links `fchem-wire` (inheriting `git` Tier-A `fs-*` crates from the main workspace) alongside `.deps/frankensim` (`path` `fs-*` crates), guaranteeing duplicate `fs-evidence`/`fs-matdb`/`fs-qty` package IDs and a compile failure unless `[patch."https://github.com/Dicklesworthstone/frankensim"]` is added and `fchem-wire` drops its unnecessary 9-crate + `franken_networkx` (`rayon`) closure; simultaneously, running FrankenSim's pinned `xtask` inside `.deps/frankensim` (for `import-upstream` and `G-DATA-05`) fails Cargo workspace resolution unless `.deps/` also provides the sibling repos (`frankensqlite`, `franken_networkx`, `frankenscipy`) referenced by non-optional path edges in FrankenSim's workspace members. Beyond those two build blockers, a fresh agent would be blocked by missing composition-root edges in §44.2 (leaving 7 product crates unreachable from `fchem-cli` and triggering an immediate M0 14-day freeze on `fchem-admit`/`fchem-runtime`), missing `fs-system`/`fs-conduction` entries in the FD ledger and `franken-stack.lock`, a trait mismatch for finite-rate PCM crystallization (`ThermalLaw` is strictly stateless; FrankenSim's real stateful seam is `CrystallizationCaloric` + `CrystallizationMaterial`), an M1/M2 scheduling contradiction on `GF-03`, a foolable static-link definition of `G-SUB-06`, and an overstuffed M0 slice (~40–80k non-test LOC in 8 weeks).

---

## 2. Findings Table

| id | severity | section | one-line problem | one-line fix |
|---|---|---|---|---|
| `R1-agy_1-01` | critical | §41.5, §42.7, §43.1, §44.1, §44.2 | Worker workspace links git `fs-*` (via `fchem-wire`) alongside path `fs-*` (`.deps/frankensim`), causing duplicate `fs-*` crate IDs, and drags 9 crates + `franken_networkx` across the airlock. | Add `[patch."https://github.com/Dicklesworthstone/frankensim"]` in `workers/fsim-worker/Cargo.toml`, assert singleton `fs-*` in `G-SUB-02`, add workspace `exclude`, and sever `fchem-wire` from `fchem-specimen`/`fchem-claim` via L0 IDs. |
| `R1-agy_1-02` | critical | §32.5, §32.10, §43.1, §44.1 | Running FrankenSim's `xtask` inside `.deps/frankensim` fails Cargo workspace resolution because FrankenSim's members have non-optional path deps on `frankensqlite` and `franken_networkx` (plus `frankenscipy` dev-deps) absent from `.deps/`. | Close `OPEN-DATA-10` with verified `xtask` facts and populate `.deps/` with pinned clones of `frankensqlite`, `franken_networkx`, and `frankenscipy` (already FD-17/19/20) alongside `frankensim` and `asupersync`. |
| `R1-agy_1-03` | high | §44.2, §44.4 | §44.2 leaves 7 product crates unreachable from `fchem-cli`, omits `runtime` and `FD-16` from `fchem-gym`/`fchem-cli`/`fchem-fsim-client`/`fchem-ledger`, and leaves `fchem-admit`/`fchem-runtime` unreached by `fchem-vv` at M0 (instant 14-day freeze). | Wire `fchem-vv` to all M0 journey crates, make `fchem-gym` the explicit row-gated composition root for packs/rungs/durability/io, add missing `runtime`/`FD-16` entries, and scope `G-SUB-05` to the current open row. |
| `R1-agy_1-04` | high | §41.3, §41.4, §41.5, §43.1 | `fs-system` (called by J-A-01 at M1 for `thermal_effusivity`/`effusivity_partition`) and `fs-conduction` (SR2(f) fallback) are missing from FD-11/FD-12, `franken-stack.lock`, and §43.1, so `xtask check-stack-lock` rejects them. | Add `fs-system` to FD-11 (`franken-stack.lock` and §43.1) and `fs-conduction` to FD-12 (named-consumer gated). |
| `R1-agy_1-05` | high | §38.2, §43, §43.1 | Plan puts `fchem-laws`'s finite-rate supercooling PCM composite on `ThermalLaw`, which is strictly stateless/immutable; FrankenSim's actual stateful seam is `CrystallizationCaloric` + `CrystallizationLaw` + `CrystallizationMaterial`. | Retarget the `fchem-laws` crystallization composite adapter to `fs_thermal::crystallization::{CrystallizationCaloric, CrystallizationLaw}` + `CrystallizationMaterial` (with `EquivalentAgeRemelting`) and cite real coating/cellular traits. |
| `R1-agy_1-06` | high | §37.4, §38.2 | Blocking M1 exit gate `G-WEDGE-01` (month 6) requires compression-set known answer `GF-03` (`CS = 0.3894`), but §38.2 row 8 and §37.4 `J-A-04` schedule physical compression set at M2 under `fchem-durability` (which does not exist at M1). | Assign physical Prony recovery (`GF-03`, `PROT-CS-01/-02`) to `worker (visco)` + `fchem-protocol` at M1, with `fchem-durability` adding aging exposure (`PROT-CS-03`) and discrimination at M2–M3. |
| `R1-agy_1-07` | high | §37.3, §44.4 | `G-SUB-06` / `KILL-WEDGE-10` defines `crates_exercised` as runtime trace spans in §37.3 but as statically linked crates from a build manifest in §44.4, making the 14-day dead-crate freeze trivially foolable once `fchem-cli` links all crates. | Split `JourneyReceipt` into `crates_linked` (build manifest provenance) and `crates_exercised` (runtime trace spans), and make `G-SUB-06` enforce the freeze strictly on `crates_exercised` with a linked-but-uncalled planted defect. |
| `R1-agy_1-08` | high | §37.5, §44.2, §44.3 | Months 0–2 (M0) require 39.5–80.5k non-test LOC across 13 crates plus 2 lit searches, R002 probe, xtask parity, and 100% PolyMetriX PSMILES parsing (~76% of crates in months 0–6), making M0 unachievable on schedule without thin M0 slices. | Define thin M0 slices for `fchem-molgraph` (1.5–3k: canonical graph + OpenSMILES/PSMILES), `fchem-packs` (2–4k: tiers/lints/seal + minimal `material-tsv-v1`), and `fchem-runtime` (1–2k), moving full SMARTS/5k-RDKit/xtask-parity to M1. |
| `R1-agy_1-09` | medium | §41.3, §42.1, §46.3 | `frankenlab` is binary-only (not a dev-dep lib), `frankensympy` has a relative `../asupersync` path dep (breaks `git rev`), `fnx-algorithms` unconditionally links `rayon` (unbounded thread pool under RULE 1.1), and `SendPermit::send` returns `Outcome`. | Mark `frankenlab` as a Subprocess CLI (using `asupersync::LabRuntime` in dev tests), mark `frankensympy` as pinned binary/clone, enforce `RAYON_NUM_THREADS` in `fchem-runtime`, and note `SendPermit::send -> Outcome`. |
| `R1-agy_1-10` | medium | §32.7, §38.8 | `PcmComposite::try_new` takes 4 args (`lower_specific_enthalpy_j_kg`), `fsri-memory-foam-pad-unconditioned-2022` has 100% `unstated` uncertainty (forcing `NoClaim` on every real `J0-touch` run), and §32.7 omits `NormalizedInterfacePack`/`NormalizedModelPack`/`NormalizedMaterialCardPack` constructors. | Fix `PcmComposite::try_new` to 4 args, separate `J0-touch`'s GF-02a/b synthetic path from the real-anchor `NoClaim` demo (with actual compiled key names), and list all four `fs-matdb` pack constructors in §32.7. |
| `R1-agy_1-11` | low | §32.3, §33.3, §41.3, §41.4, §43.1 | 42 `seed-v1` packs across 18 unlisted licence strings silently quarantine; `fs-la/build.rs` needs a non-sparse `.deps/asupersync` clone (`assets/dashboard.html`, `franken_*`); minor count/feature drift (`varnish-*` = 7, `fs-surrogate` optional `asupersync`, `franken_numpy` 0.6.0). | Document the 42 unlisted `seed-v1` strings in §33.3, require full non-sparse `.deps/asupersync` in §43.1, note `fs-surrogate`'s `abstraction-ladder` exclusion in §41.4, and align the minor counts/versions. |

---

## 3. Each Revision in Full

### `R1-agy_1-01` (Critical) — Unify worker `fs-*` crate identities via `[patch]` and sever `fchem-wire` from the 9-crate + `franken_networkx` closure

**Analysis and rationale:**
1. **Guaranteed duplicate-crate compile failure in `workers/fsim-worker/`:**
   - In §41.5 (`franken-stack.lock`, lines 5166–5176), the main workspace links Tier-A FrankenSim crates (`fs-qty`, `fs-blake3`, `fs-obs`, `fs-ivl`, `fs-math`, `fs-evidence`, `fs-matdb`) from `git+https://github.com/Dicklesworthstone/frankensim`.
   - In §43.1 (lines 5373–5383), `workers/fsim-worker/` is a separate Cargo workspace that depends by path on `../../crates/fchem-wire` (a member of the main workspace) AND by path on `.deps/frankensim/crates/fs-material` and `fs-thermal`.
   - Verified in `/Users/jemanuel/projects/frankensim/crates/fs-material/Cargo.toml:14-27` and `/Users/jemanuel/projects/frankensim/crates/fs-thermal/Cargo.toml:11-18`: `fs-material` and `fs-thermal` depend on `fs-blake3`, `fs-evidence`, `fs-matdb`, `fs-math`, `fs-qty` via relative `path = "../fs-*"`.
   - Meanwhile, when `workers/fsim-worker/` depends on `../../crates/fchem-wire`, Cargo resolves `crates/fchem-wire`'s `fs-evidence`/`fs-matdb`/`fs-qty` dependencies (whether written inline or inherited via `workspace = true` from `franken_chemistry/Cargo.toml`) from the `git+https://github.com/Dicklesworthstone/frankensim` source.
   - In Cargo, a `git` source and a `path` source for `fs-evidence 0.0.1` (and `fs-matdb`, `fs-qty`, `fs-blake3`, `fs-obs`, `fs-ivl`, `fs-math`) are **two distinct package IDs**. §43.1 line 5379 only specifies `[patch.crates-io] asupersync = { path = ... }` and omits `[patch."https://github.com/Dicklesworthstone/frankensim"]`. Without patching the git URL to `../../.deps/frankensim/crates/<crate>` in `workers/fsim-worker/Cargo.toml`, Cargo compiles two incompatible copies of `fs-evidence`, `fs-matdb`, and `fs-qty`, so `fchem-fsim-worker` cannot pass `fchem-wire`'s `fs_evidence::*` / `fs_matdb::*` / `fs_qty::*` values to `fs-material` or `fs-thermal`.
   - Additionally, `G-SUB-02` (§42.7 lines 5343–5344) only enforces singleton `asupersync`, not singleton `fs-*` package IDs in the worker workspace.
   - Two layout details compound this: (a) in §41.5 line 5184, `path:.deps/frankensim` is repo-root-relative, whereas `workers/fsim-worker/Cargo.toml` sits two directories down (`../../.deps/frankensim`); (b) §44.1 (`franken_chemistry/Cargo.toml`) does not list `exclude = ["workers/fsim-worker", "adapters/mcp", "probes/*", ".deps", "annex/fchem-gymnasium"]`, which is required so root Cargo commands do not attempt to discover nested manifests (cf. `asupersync/Cargo.toml:15-22`).
2. **Unnecessary 9-crate + `franken_networkx` (`rayon`) drag across the airlock:**
   - §43.1 lines 5381–5383 notes that `fchem-wire` pulls 9 `fchem-*` crates plus `franken_networkx` (via `fchem-molgraph`) into the worker workspace.
   - Verified in `/Users/jemanuel/projects/franken_networkx/rust-toolchain.toml:1` (`channel = "nightly-2026-08-31"`) and `/Users/jemanuel/projects/franken_networkx/crates/fnx-algorithms/Cargo.toml:23` (`rayon = "1.10.0"`): dragging `franken_networkx` into the continuum worker forces a graph-isomorphism library pinned to `nightly-2026-08-31` (and its `rayon` threadpool) to build on FrankenSim's `nightly-2026-07-06` fallback toolchain (`OPEN-SUB-02`)—even though `EvalItem` (§43.2 lines 5416–5427) never parses SMILES or computes ring bases! It only transmits 32-byte `Id<K>` handles (`SpecimenRef`, `ExposureHistoryId`, `StateCheckpointRef`, `ProtocolId`, `ContentHash`, `SlotClaimRef`), `Seed`, `DeterminismClass`, and `fs-qty`/`fs-evidence`/`fs-matdb` codecs.
   - Putting the thin 32-byte `Id<K>` newtypes and `DeterminismClass` in `fchem-elements` (which already owns canonical encoding per §44.2 row 1 / `OPEN-SUB-07` and has zero `fchem-*` deps) lets `fchem-wire` depend ONLY on `fchem-elements` + `fs-qty`/`fs-evidence`/`fs-matdb` (2 `fchem-*` crates, zero `franken_networkx`), while `fchem-specimen` and `fchem-claim` re-export those same ID types.

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -5178,19 +5178,21 @@
 [[foundation]]
 id = "FD-11"
 name = "frankensim"
 crates = ["fs-material", "fs-thermal"]
 tier = "B"
 workspaces = ["worker"]
-source = "path:.deps/frankensim"            # owned clone at the FD-01 rev; .deps/asupersync beside it
+source = "path:.deps/frankensim"            # repo-root relative (../../.deps/frankensim from workers/fsim-worker/)
+git_patch_url = "https://github.com/Dicklesworthstone/frankensim" # worker patches FD-01..03 git deps to path
 depgraph_salt = "franken-chemistry-worker-dev-v1"   # an equivalence-class name, not evidence (C017)
 admission_gate = "G-WK-00, G-WK-01"
 fallback = "KILL-WK-03"
 
 [production_gate]
-required_singletons = ["asupersync"]
+required_singletons = ["asupersync", "fs-qty", "fs-evidence", "fs-matdb", "fs-blake3", "fs-obs", "fs-ivl", "fs-math"]
 forbidden_packages = ["tokio", "asupersync-tokio-compat", "async-std", "smol", "rusqlite", "sqlx",
                       "fs-matdb-store", "fs-ledger", "fs-ir", "fs-session", "fs-exec@main"]
 feature_ceilings = { "fnx-runtime" = ["default"] }   # asupersync-integration is not admitted
 ```
 
@@ -5340,7 +5342,9 @@
 - **Worker.** One asupersync, reached by fs-exec and fs-fft through `.deps/asupersync`; the root patch points there.
 - **MCP.** fastmcp's `=0.6.2` is that workspace's only id; it links no `fchem-*` crate that names `Cx`.
 - **Proof.** Every CI run executes `cargo metadata --format-version 1 --locked` per workspace and fails unless exactly
-  one package is named `asupersync`. Liveness: a planted dependency requiring `^0.6` must fail it.
+  one package is named `asupersync`, and—in any workspace containing `fs-*` crates—at most one package exists per
+  `fs-*` name (catching git-vs-path splits across `fchem-wire` and `.deps/frankensim`). Liveness: a planted dependency
+  requiring `^0.6` and an unpatched git-vs-path `fs-evidence` split must each fail it.
 - **No tokio.** No production closure may contain tokio, `asupersync-tokio-compat`, async-std or smol (`cargo tree -i`
   in G-SUB-04). asupersync publishes a `default-production-no-tokio` evidence bundle; blocking work uses
   `cx.spawn_blocking`, never a second executor.
@@ -5376,12 +5380,15 @@
 - **Salt and patch.** `.cargo/config.toml` sets `FRANKENSIM_DEPGRAPH_SALT` to a FrankenChemistry name, recorded in
   every worker receipt; it marks a development equivalence class and is never graph evidence (C017).
-  `[patch.crates-io] asupersync` points at `.deps/asupersync`.
+  `workers/fsim-worker/Cargo.toml` carries both `[patch.crates-io] asupersync = { path = "../../.deps/asupersync" }`
+  and `[patch."https://github.com/Dicklesworthstone/frankensim"]` redirecting every `fchem-wire` Tier-A crate
+  (`fs-qty`, `fs-blake3`, `fs-obs`, `fs-ivl`, `fs-math`, `fs-evidence`, `fs-matdb`) to `../../.deps/frankensim/crates/<name>`,
+  preventing duplicate git-vs-path `fs-*` package IDs.
 - **No storage.** fs-material's closure has no fsqlite (ADJ_cc2 fact 2); fs-matdb-store would add it and is not linked.
-- **Shared crates.** The worker depends by path on `../../crates/fchem-wire`, whose closure over R1's edges is **9**
-  `fchem-*` crates (wire, specimen, claim, registry, formulation, polymer, molgraph, formula, elements) plus fs-qty,
-  fs-evidence, fs-matdb and franken_networkx (via molgraph). All must build on the worker toolchain.
+- **Shared crates.** The worker depends by path on `../../crates/fchem-wire`. Because the 32-byte `Id<K>` newtypes
+  (`SpecimenRef`, `ExposureHistoryId`, `StateCheckpointRef`, `ProtocolId`, `SlotClaimRef`, `CorpusSeal`) and
+  `DeterminismClass` live in `fchem-elements` (re-exported by `fchem-specimen`/`fchem-claim`), `fchem-wire`'s closure
+  is only **2** `fchem-*` crates (`fchem-wire`, `fchem-elements`) plus `fs-qty`, `fs-evidence` and `fs-matdb`—zero
+  `fchem-molgraph` and zero `franken_networkx` on the worker side.
 - **Toolchain (OPEN-SUB-02).** `nightly-2026-08-31` if G-WK-00 passes on it; otherwise FrankenSim's
-  `nightly-2026-07-06`, with G-WK-04 running dual-toolchain CI over the whole wire closure. X-R1-4 lists only 4 crates.
+  `nightly-2026-07-06`, with G-WK-04 running dual-toolchain CI over the 2-crate wire closure.
@@ -5519,7 +5526,7 @@
 ```
 franken_chemistry/
-├── Cargo.toml  Cargo.lock      main workspace; one [patch.crates-io] asupersync (G-SUB-02); --locked
+├── Cargo.toml  Cargo.lock      main workspace; exclude = ["workers/fsim-worker","adapters/mcp","probes/*",".deps","annex/fchem-gymnasium"]; one [patch.crates-io] asupersync; --locked
 ├── rust-toolchain.toml         nightly-2026-08-31, rustfmt, clippy (ADR-013)
 ├── .cargo/config.toml          [build] jobs = 8 (RULE 1.1); no salt (no fs-la in the main graph)
@@ -5566,7 +5573,7 @@
 | 19 | `fchem-arena` | L4 | Tasks, requirements, tri-state verdicts, scorecards, NULL-0/1/2/R | claim, protocol | 02 | 5–10 (2–4 by mo 6) | **M1** | J0-network beside R∅ |
 | 20 | `fchem-ir` | L4 | Canonical JSON AST + schema (`StudyId`); lowering to bounded worker opcodes | protocol, arena, wire | — | 6–12 (2–4 by mo 6) | **M1** | J0-touch; G-WK-03 |
-| 21 | `fchem-wire` | L1 | FCHEMWK v1 frames and codecs; `RunOutcome` | specimen, claim | 02, 03 | 1.5–3 | M1 | J0-touch |
+| 21 | `fchem-wire` | L1 | FCHEMWK v1 frames and codecs; `RunOutcome`; wire DTOs over `fchem-elements` IDs | elements | 01, 02, 03 | 1.5–3 | M1 | J0-touch |
```

---

### `R1-agy_1-02` (Critical) — Resolve `OPEN-DATA-10` and fix `.deps/` so FrankenSim's `xtask` can actually compile and run

**Analysis and rationale:**
- §32.5 (lines 3763–3767) requires `fchem-pack import-upstream` to run the pinned `.deps/frankensim` clone's `xtask` (`xtask matdb-pack --manifest P --out P`), and §32.7 step 3 (line 3801, `G-DATA-05`) requires compiling every emitted FrankenChemistry TSV pack with that pinned `xtask` to prove hash parity. §32.5 marks `xtask`'s transitive closure `[U]`, and §32.10 opens `OPEN-DATA-10`: *"Does the pinned xtask compile manifests outside its root, and does its closure build in the pinned clone?"*
- Direct inspection of `/Users/jemanuel/projects/frankensim` resolves **both** questions—and uncovers a hard workspace-resolution failure under the plan's current `.deps/` layout:
  1. **External manifests work:** In `frankensim/xtask/src/matdb_pack.rs:1027-1034`, `resolve_cli_path(root, raw)` returns absolute paths verbatim without restricting them to FrankenSim's repo root. `compile_manifest` (`matdb_pack.rs:1528-1610`) validates source file paths relative to `manifest_path.parent()`, and `write_new_verified` (`matdb_pack.rs:5824-5853`) only requires `output.parent()` to be an existing non-symlink directory.
  2. **`xtask`'s own closure is pure Tier A (12 in-repo crates):** Parsing `frankensim/xtask/Cargo.toml:12-20` and all transitive `[dependencies]`/`[build-dependencies]` shows exactly 12 in-repo crates (`fs-blake3`, `fs-evidence`, `fs-govern`, `fs-ivl`, `fs-matdb`, `fs-math`, `fs-obs`, `fs-qty`, `fs-tropical`, `fs-vvreg`, `fs-wedge`, `xtask`), with **zero** external crates, zero `asupersync`, and zero `fs-la`.
  3. **Hard blocker in `.deps/frankensim`:** `frankensim/Cargo.toml:8-184` declares 175+ workspace members, including members with **non-optional** relative path dependencies on sibling repos outside `frankensim`:
     - `crates/fs-matdb-store/Cargo.toml:17` → `fsqlite = { path = "../../../frankensqlite/crates/fsqlite" }`
     - `crates/fs-ledger/Cargo.toml:19-20,23` → `fsqlite`, `fsqlite-ext-json`, `fsqlite-types` under `../../../frankensqlite/`
     - `crates/fs-vskeleton/Cargo.toml` → `../../../frankensqlite/crates/fsqlite`
     - `crates/fs-truss/Cargo.toml:14-15` & `crates/fs-rep-voxel/Cargo.toml:14-15` → `fnx-classes`, `fnx-runtime` under `../../../franken_networkx/`
     - Plus 36 non-optional `[dev-dependencies]` pointing into `../../../frankenscipy/` (e.g., `crates/fs-la/Cargo.toml:26` → `fsci-linalg`), `../../../frankensqlite/`, and `../../../asupersync/`.
     - When `cargo run --manifest-path .deps/frankensim/Cargo.toml -p xtask` executes (and even `--manifest-path .deps/frankensim/xtask/Cargo.toml`, because `xtask` inherits `[lints] workspace = true` and is a workspace member), Cargo parses every workspace member manifest and **immediately errors out on missing path dependencies** if `.deps/` holds only `frankensim` and `asupersync` (§41.5 line 5184, §43.1 line 5374, §44.1 line 5535).
  4. **Additional lockfile caveat observed:** `/Users/jemanuel/projects/frankensim/Cargo.lock:117-173` currently contains **two** `asupersync` entries (`0.6.2` from crates.io via `fsqlite 0.5.1`, and `0.7.0` from path), while `constellation.lock` still records `asupersync 0.5.0`. Because `xtask` itself does not depend on `asupersync` or `fsqlite`, building `-p xtask` from `.deps/frankensim` only requires the sibling directories (`asupersync`, `frankensqlite`, `franken_networkx`, `frankenscipy`) to exist at `.deps/<sibling>` (all four of which FrankenChemistry already pins in FD-16, FD-17, FD-19, FD-20!). Also verify this build in week 1 alongside `G-WK-00` rather than discovering it at M0 exit.

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -3762,10 +3762,15 @@
 ### 32.5 Consuming upstream packs without a fork
 **DESIGN.** `upstream.lock` lists the FrankenSim rev (FrankenChemistry-owned pinned clone, ADR-012) and, per consumed
 pack, `(pack_id, compiled content hash)`. `fchem-pack import-upstream` runs the pinned clone's xtask with `--out` into
-`cache/upstream/<rev>/` and refuses on a hash mismatch. xtask's direct dependencies are in-repo crates (fs-blake3,
-fs-evidence, fs-govern, fs-matdb, fs-obs, fs-qty, fs-tropical, fs-vvreg; `xtask/Cargo.toml`); its full closure was not
-parsed here [U]. A rev bump re-imports every pack and diffs content hashes (G-SUB-03 pattern).
+`cache/upstream/<rev>/` using absolute `--manifest` and `--out` paths (`matdb_pack.rs:1027-1034, 1528-1610, 5824-5853`
+admit absolute paths outside FrankenSim's repo root) and refuses on a hash mismatch. **FACT.** `xtask`'s full normal
+and build closure is 12 in-repo Tier-A crates (`fs-blake3`, `fs-evidence`, `fs-govern`, `fs-ivl`, `fs-matdb`, `fs-math`,
+`fs-obs`, `fs-qty`, `fs-tropical`, `fs-vvreg`, `fs-wedge`, `xtask`; zero external crates, zero `asupersync`). However,
+because FrankenSim's root `Cargo.toml` includes members with non-optional relative path edges to `../../../frankensqlite`,
+`../../../franken_networkx`, and `../../../asupersync` (plus dev-dep edges to `../../../frankenscipy`), running
+`cargo run -p xtask` inside `.deps/frankensim` requires `.deps/` to hold pinned clones of those siblings (§44.1). A rev
+bump re-imports every pack and diffs content hashes (G-SUB-03 pattern).
 
@@ -3862,7 +3867,7 @@
 | G-DATA-07 | Worker in-memory seal check passes on the sealed corpus and fails on a one-byte tamper | Unsealed pack accepted |
 | OPEN-OWN-03 | Matdb destination | Local sealed `data/chemdb`; emitter dual-capable |
 | OPEN-DATA-06 | Will FrankenSim accept `fchem-` packs in a namespaced directory (UA-28)? | No staging PRs; eligibility computed only |
-| OPEN-DATA-10 | Does the pinned xtask compile manifests outside its root, and does its closure build in the pinned clone? | `fchem-pack` compiles alone; packs flagged `parity-unverified`; none staged upstream |
+| OPEN-DATA-10 | *(Resolved by inspection, verify build in week 1)* `xtask` accepts absolute external `--manifest`/`--out` paths (`matdb_pack.rs:1027-1034`) and closes over 12 Tier-A crates, but `.deps/frankensim`'s workspace requires `.deps/{asupersync,frankensqlite,franken_networkx,frankenscipy}` to resolve. | Until week-1 `xtask` smoke test passes: `fchem-pack` compiles alone; packs flagged `parity-unverified`; none staged upstream |
 
@@ -5371,9 +5376,10 @@
 ### 43.1 The worker workspace
 
 - **Layout.** Its own `[workspace]`, `Cargo.lock`, `rust-toolchain.toml` and `.cargo/config.toml`. Tier B crates come
-  by path from `.deps/frankensim` (owned clone at the lock rev, `.deps/asupersync` beside it), because git revs fail
-  on Tier B's sibling paths (C046) and fs-la's build script reads FrankenSim's root files and `../asupersync` (C016).
-  `.deps/` sits inside the project, so rch admits it (C059).
+  by path from `../../.deps/frankensim` (owned clone at the lock rev, with `.deps/asupersync` beside it—and
+  `.deps/{frankensqlite,franken_networkx,frankenscipy}` pinned beside them so `cargo run -p xtask` inside
+  `.deps/frankensim` resolves for `import-upstream` and G-DATA-05, §32.5), because git revs fail on Tier B's sibling
+  paths (C046) and fs-la's build script reads FrankenSim's root files and `../asupersync` (C016). `.deps/` sits inside
+  the project, so rch admits it (C059).
@@ -5533,7 +5539,7 @@
 ├── adapters/mcp/               separate workspace: fchem-mcp (fastmcp's asupersync)
 ├── probes/                     off-graph expiring probes (ADR-016.8); never a dependency
-├── .deps/                      owned pinned clones (frankensim, asupersync); gitignored
+├── .deps/                      owned pinned clones (frankensim, asupersync, frankensqlite, franken_networkx, frankenscipy); gitignored
 └── annex/fchem-gymnasium/      off the default graph (B3 §6.13)
 ```
```

---

### `R1-agy_1-03` (High) — Fix §44.2 crate-graph reachability, `fchem-runtime`/`FD-16` contradictions, and M0 dead-crate freeze

**Analysis and rationale:**
A direct graph traversal of §44.2 (lines 5546–5579) reveals three defects that would immediately block a fresh agent implementing M0 and M1:
1. **Seven product crates have zero dependents in the entire production graph:** Running reachability from `fchem-cli` (`deps = [gym]`) reaches only 18 of 27 main-workspace crates. Unreachable from `fchem-cli`: `fchem-packs`, `fchem-rung-gc`, `fchem-rung-network`, `fchem-rung-meso`, `fchem-rung-md`, `fchem-durability`, `fchem-thermo-bridge`, and `fchem-io` (plus test crate `fchem-vv`). None of the rung, pack, durability, or IO crates has a composition root wiring it into `fchem-gym` or `fchem-cli`, so `fchem journey run J0-network` (M1) and `J0-touch` (M1) cannot execute `fchem-rung-network` or `fchem-packs` under §44.2's edges. Moreover, `G-SUB-05` (§44.4 line 5621) says *"fails a PR that adds ... an edge to a later-row crate"*; if interpreted against a crate's creation row rather than the currently open phase row, M1's `fchem-gym` could never legally add edges to M2's `rung-meso`/`durability`/`io` or M3's `rung-md` when M2/M3 open!
2. **M0 dead-crate freeze on `fchem-admit` and `fchem-runtime`:** At M0, `fchem-vv` runs the M0 journeys (`J-B-01` stoichiometry, `J-B-02` coating refusal, `J-A-01` recipe). Yet §44.2 row 26 lists `fchem-vv`'s deps as only `claim, packs`, leaving `fchem-admit` (whose only listed dependent is `fchem-gym` at M1) and `fchem-runtime` (whose only listed dependents are `fchem-fsim-client` and `fchem-ledger` at M1) completely unreachable at M0. Under `KILL-WEDGE-10` / `G-SUB-06` (14-day receipt freeze), both `fchem-admit` and `fchem-runtime` would freeze 14 days into M0, AND `fchem-vv` could not even run `J-B-01`'s K-VER `Verified` enclosure or `J-B-02`'s `fchem-admit` refusal!
3. **Internal contradiction on `fchem-runtime` and `asupersync` (`FD-16`):** §41.4 (line 5133), §41.5 `confined_to` (line 5162), and §42.2 (lines 5260–5261) all explicitly name five crates allowed to depend on `asupersync::Cx` (`fchem-runtime`, `fchem-fsim-client`, `fchem-ledger`, `fchem-gym`, `fchem-cli`) and require `fchem-cli` to call `fchem_runtime::enter`. Yet §44.2 omits `FD-16` from rows 22 (`fsim-client`), 23 (`ledger`), 25 (`gym`), and 27 (`cli`), and omits `runtime` from `fchem deps` on rows 25 (`gym`) and 27 (`cli`).

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -5569,12 +5569,12 @@
-| 22 | `fchem-fsim-client` | L4 | Main side of the worker protocol; cancel → drain → finalize | wire, runtime | — | 2–4 | M1 | J0-touch |
-| 23 | `fchem-ledger` | L4 | `ReceiptStore`; receipt log (M1); fsqlite study ledger and computed namespace (M2) | claim, specimen, runtime | 17 | 5–10 (1.5–3 by mo 6) | **M1** | all |
+| 22 | `fchem-fsim-client` | L4 | Main side of the worker protocol; cancel → drain → finalize | wire, runtime | 16 | 2–4 | M1 | J0-touch |
+| 23 | `fchem-ledger` | L4 | `ReceiptStore`; receipt log (M1); fsqlite study ledger and computed namespace (M2) | claim, specimen, runtime | 16, 17 | 5–10 (1.5–3 by mo 6) | **M1** | all |
 | 24 | `fchem-runtime` | L5 | Sole `Cx` constructor; envelopes; lineage charging; replay; lab entry | — | 16 | 2–5 | M0 | all |
-| 25 | `fchem-gym` | L5 | Study admission and execution; prediction registry; gap ladder → gated VOI; detectors; journey harness | arena, ir, protocol, fsim-client, ledger, admit | 05, 06, 08, 18 | 10–20 | M1 | all |
-| 26 | `fchem-vv` | UTIL | Gauntlet drivers, planted fixtures, `fchem-claims.json`, fs-vvreg wrapper; M0 journey harness | claim, packs | 05, 08, 09, 15 | 4–8 | M0 | exempt (CGR-06) |
-| 27 | `fchem-cli` | L6 | Bins `fchem` (JSON-lines robot CLI) and `fchemd` (daemon, single ledger writer) | gym | — | 4–8 | M1 | all |
+| 25 | `fchem-gym` | L5 | Study admission and execution; prediction registry; gap ladder → gated VOI; detectors; journey harness (composition root: wires M2 `io`/`rung-meso`/`durability` and M3 `rung-md` when those rows open) | packs, rung-gc, rung-network, arena, ir, protocol, fsim-client, ledger, admit, runtime (+ row-gated M2/M3 rungs & durability) | 05, 06, 08, 16, 18 | 10–20 | M1 | all |
+| 26 | `fchem-vv` | UTIL | Gauntlet drivers, planted fixtures, `fchem-claims.json`, fs-vvreg wrapper; M0 journey harness | formulation, specimen, claim, admit, packs, runtime | 05, 08, 09, 15 | 4–8 | M0 | exempt (CGR-06) |
+| 27 | `fchem-cli` | L6 | Bins `fchem` (JSON-lines robot CLI) and `fchemd` (daemon, single ledger writer) | gym, runtime | 16 | 4–8 | M1 | all |
@@ -5618,6 +5618,8 @@
 - **KILL-PORT-01 (B2 K4)** bars an [M] lane crate before its gate. **KILL-PORT-02 (restated, ADR-016.9)** freezes new
   crates until the operator rules. G-SUB-05 (`xtask check-schedule`) reads `registries/schedule.toml` and fails a PR
-  that adds a crate off-row, an edge to a later-row crate, a dependency on a probe, or a third live probe.
+  that adds a crate off-row, an edge to a crate whose row has not yet opened (once row Mk opens, an earlier-row
+  composition root such as `fchem-gym` may add downward edges to Mk crates), a dependency on a probe, or a third live
+  probe.
```

---

### `R1-agy_1-04` (High) — Add `fs-system` and `fs-conduction` to FD-11/FD-12, `franken-stack.lock`, and §43.1

**Analysis and rationale:**
- §38.2 row 6 (line 4527) explicitly specifies that `J-A-01` (`J0-touch`, M1) calls `fs-system`'s `thermal_effusivity` and `effusivity_partition` inside the worker. §38.2 row 4 (line 4524) and §20 (line 2282) likewise assign the 3-D RVE conduction fallback to `fs-conduction` inside the worker.
- Verified directly in `/Users/jemanuel/projects/frankensim`:
  - `fs-system/src/system.rs:5058-5106` exports `pub fn thermal_effusivity(...)` and `pub fn effusivity_partition(...)`.
  - `fs-system/Cargo.toml` is a 43-crate Tier-B crate (`fs-exec`, `fs-la`, `fs-orbit`, `fs-adjoint`, `fs-scenario`, etc.). **Neither `fs-material` nor `fs-thermal` depends on `fs-system`** (`fs-material/Cargo.toml:34` lists `fs-system` only under `[dev-dependencies]`; `fs-thermal/Cargo.toml` does not mention it).
  - `fs-conduction/Cargo.toml` is a 47-crate Tier-B crate (`fs-material`, `fs-thermal`, `fs-feec`, `fs-rep-mesh`, `fs-sparse`, etc.), likewise absent from `fs-material`/`fs-thermal`'s normal dependencies.
- Yet §41.3 (line 5091), §41.4 (lines 5128–5129), §41.5 (`franken-stack.lock`, line 5181: `crates = ["fs-material", "fs-thermal"]`), and §43.1 (lines 5386–5388) omit both `fs-system` and `fs-conduction`. Because `xtask check-stack-lock` (§41.5 line 5196) rejects any `Cargo.lock` dependency missing from an FD row, the M1 worker would be blocked from linking `fs-system` (and later `fs-conduction`).
- Note also that `fs-system/src/system.rs:5058-5106` is 25 lines of elementary algebra (`(k*rho*cp).sqrt()` and `e_a/(e_a+e_b)`), whereas `fs-system` also provides the `SystemBuilder` composition kernel. Adding `fs-system` to FD-11 (or keeping it optional until composition is needed) and `fs-conduction` to FD-12 (named-consumer gated, matching `fs-bo`/`fs-uq`) keeps ADR-019 intact and unblocks `check-stack-lock`. (Appendix F lines 7501–7502 should mirror this update.)

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -5089,7 +5089,7 @@
 | frankensim V1 (FD-04) | Consume, Tier A volatile | fs-thermochem, named only in `fchem-thermo-bridge` (ADR-010) | same rev | G-SUB-03 + CG0-05/07 | No local rate-law algebra; UA-07/08 |
 | frankensim V0+ (FD-05–10, FD-18) | Consume, Tier A\* | fs-vvreg, fs-voi (behind G-GYM-08), fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern, fs-surrogate, fs-rand | same rev | X-R1-8 `cargo metadata`, week 1 | The consuming feature stays off (ADR-016.11) |
-| frankensim Tier B (FD-11–12) | Consume, **worker workspace only** | fs-material (`visco`, `thermovisco`, `visco_hyper`, `PcmComposite`, crystallization, `coating`), fs-thermal, fs-porous; fs-gas, fs-bo, fs-uq only for a named consumer | path into `.deps/frankensim` at the lock rev; own salt; root patch | G-WK-00, G-WK-01 | KILL-WK-03 |
+| frankensim Tier B (FD-11–12) | Consume, **worker workspace only** | fs-material (`visco`, `thermovisco`, `visco_hyper`, `PcmComposite`, crystallization, `coating`), fs-thermal, fs-system (`thermal_effusivity`, `effusivity_partition`), fs-porous; fs-conduction, fs-gas, fs-bo, fs-uq only for a named consumer | path into `.deps/frankensim` at the lock rev; own salt; root patches | G-WK-00, G-WK-01 | KILL-WK-03 |
@@ -5126,8 +5126,8 @@
 | FD-09 | fs-package, fs-checker, fs-crosswalk | A\* | 6 / 7 / 1 | vv | M0 after X-R1-8 | DR-X5-7 |
 | FD-10 | fs-govern | A\* | 7 | durability | M2 after X-R1-8 | DR-X1-7 |
-| FD-11 | fs-material (+fs-thermal, fs-la, …) | B | 41 crates; asupersync via fs-exec, fs-fft | worker only | M1 after G-WK-00 | C015, C016, C046; DR-X5-2 |
-| FD-12 | fs-porous, fs-gas, fs-bo, fs-uq | B | 174–176 packages (fs-bo, fs-uq) | worker only, named consumer | M2+ | C015, C016 |
+| FD-11 | fs-material, fs-thermal, fs-system (+fs-la, …) | B | 41–43 in-repo crates; asupersync via fs-exec, fs-fft | worker only | M1 after G-WK-00 | C015, C016, C046; DR-X5-2 |
+| FD-12 | fs-porous, fs-conduction, fs-gas, fs-bo, fs-uq | B | 35–47 in-repo crates (174–176 packages for fs-bo/fs-uq) | worker only, named consumer | M2+ | C015, C016 |
@@ -5178,7 +5178,7 @@
 [[foundation]]
 id = "FD-11"
 name = "frankensim"
-crates = ["fs-material", "fs-thermal"]
+crates = ["fs-material", "fs-thermal", "fs-system"]
 tier = "B"
 workspaces = ["worker"]
@@ -5385,7 +5385,7 @@
 - **Law set.** `visco`, `thermovisco`, `visco_hyper`, `PcmComposite`, crystallization, `coating`, fs-thermal enthalpy
-  conduction (no private solver, DR-X2-15) and fs-porous. From M2, `fchem-laws` adds a cellular-solid law, a
+  conduction (no private solver, DR-X2-15), fs-system (`thermal_effusivity`, `effusivity_partition`), and fs-porous
+  (plus fs-conduction only if the SR2(f) 3-D fallback fires). From M2, `fchem-laws` adds a cellular-solid law, a
   finite-rate crystal-fraction composite (C082) and a T/moisture seam on the film law (C074). §20 owns the physics.
```

---

### `R1-agy_1-05` (High) — Retarget `fchem-laws`'s finite-rate PCM composite from stateless `ThermalLaw` to FrankenSim's real `CrystallizationCaloric` / `CrystallizationMaterial` seam

**Analysis and rationale:**
- §43 (line 5368) describes `fchem-laws` as `"adapters on owners' traits (for example ThermalLaw), not new LawNodes"`, §38.2 row 5b (line 4526) cites `phase/crystallization` for the M2 finite-rate crystal-fraction composite, and §20.1 (line 2288) states: `"PCM constituent as a CrystallizationCaloricPair with its own kinetic state, on the existing ThermalLaw and thermal timeline"`.
- Direct inspection of FrankenSim shows why implementing a finite-rate crystal-fraction composite directly on `ThermalLaw` cannot work:
  1. In `frankensim/crates/fs-thermal/src/enthalpy.rs:95-115`, `pub trait ThermalLaw` defines `fn temperature_k(&self, specific_h_j_kg: f64) -> Result<f64, DepositionError>` with **no internal kinetic state (crystal fraction) parameter and no `&mut self`**, and its doc contract mandates: *"the law must remain immutable throughout an advance and checkpoint/restart."* `PcmComposite` implements `ThermalLaw` (`fs-material/src/phase/composite.rs:669-684`) precisely because equilibrium melting is a single-valued function of `h`.
  2. FrankenSim already has the exact stateful crystallization seam in `fs-thermal`:
     - `fs-thermal/src/crystallization.rs:94-135, 229-242`: `pub trait CrystallizationCaloric` (for amorphous and crystalline enthalpy branches `h(T)`), `pub trait CrystallizationRate` (Nakamura `K(T)`), `pub struct CrystallizationLaw<'a>`, and opt-in `EquivalentAgeRemelting` (`crystallization.rs:61`) for melt/freeze cycles.
     - `fs-thermal/src/enthalpy/crystallization.rs:64-78`: `pub struct CrystallizationMaterial<'a>` binds `amorphous: &'a dyn ThermalLaw` (the all-amorphous branch on the enthalpy timeline) together with `law: &'a CrystallizationLaw<'a>` (which carries the per-cell private crystal-fraction exposure coordinate on the conservative thermal timeline, including `implicit` backward Euler!).
     - `fs-material/src/phase/crystallization.rs:162, 219` (`CrystallizationCaloricPair`) and `kinetics.rs:18, 123` (`PreparedCrystallizationRate`) implement `CrystallizationCaloric` and `CrystallizationRate` for a single constituent.
  3. Therefore, `fchem-laws`'s finite-rate PCM-in-matrix composite must implement `CrystallizationCaloric` for its two composite branches (`H_amorph(T) = (1-w)h_m(T) + w h_pcm_liq(T)` and `H_cryst(T) = (1-w)h_m(T) + w h_pcm_cryst(T)`), implement `ThermalLaw` ONLY for the all-amorphous composite branch, and register both through `CrystallizationLaw` + `CrystallizationMaterial` (with `EquivalentAgeRemelting` for recharge cycles).
  4. For completeness, we also verified the exact real FrankenSim traits for the other two `fchem-laws` M2 adapters:
     - Cellular-solid law: `fs_material::SmallStrainLaw` (`fs-material/src/lib.rs:195`, unsealed) + `fs_thermal::enthalpy::conduction::ConductivityLaw` (`fs-thermal/src/enthalpy/conduction.rs:41`, unsealed).
     - Coating T/moisture seam: `ResolvedCoating::law(&self) -> &ModifiedFractionalZener` IS public (`fs-material/src/coating.rs:113`), and `TemperatureShift::shift_modified_zener` ALREADY exists (`fs-material/src/visco/temperature/scalar.rs:91-106`)! Naming those exact traits and helpers prevents wasted reverse-engineering at M2. (Note: §20.1 line 2288 in Part III should also be aligned to match.)

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -4524,7 +4524,7 @@
 | 4 | Composite thermal properties | Parallel/series layers (not a foam rule); Hashin–Shtrikman and Maxwell–Eucken bounds; radiation flagged | `fchem-rung-meso`; worker | `thermal/conduction/composite` | Bounds at M1–M2; 3-D fallback via fs-conduction only if bounds fail (meta §2) | Computed · AnchoredContrast or NoUsefulBound · Rank · ER-E0 |
 | 5 | PCM calorics and latent budget | Fixed-mass, local-thermal-equilibrium composite enthalpy; equilibrium melting chart; budget w·Δh | worker; `fchem-claim` | `phase/composite` (`PcmComposite`) | Reuse at M1 | Computed · Prior · SeedPrior · ER-E0 |
-| 5b | Supercooling | Finite-rate crystal fraction per PCM population; source-bound Nakamura rates | `fchem-laws` adapter | `phase/crystallization` (cannot drive `PcmComposite`; C082) | New composite variant at M2 | Computed (from M2) · Prior sensitivity bracket · SeedPrior · ER-N before M2 |
+| 5b | Supercooling | Finite-rate crystal fraction per PCM population; source-bound Nakamura rates | `fchem-laws` adapter | `fs-material::phase::crystallization` (`CrystallizationCaloricPair`, `PreparedCrystallizationRate`) + `fs-thermal::crystallization::{CrystallizationCaloric, CrystallizationLaw, EquivalentAgeRemelting}` + `fs-thermal::enthalpy::crystallization::CrystallizationMaterial` (C082) | New two-branch composite adapter at M2 | Computed (from M2) · Prior sensitivity bracket · SeedPrior · ER-N before M2 |
@@ -5365,7 +5365,7 @@
 | Response | `ProtocolTrace` + per-observable evidence + `DetectorFlags` + `RunOutcome` + receipt; **never a pack** | DR-X5-9, DR-X5-11; INV-WK-08 |
 | Storage | None in the worker: no fsqlite, no fs-matdb-store; seal checked in memory via fs-matdb | DR-X5-10; INV-WK-09 |
-| New laws | `fchem-laws` adapters on owners' traits (for example `ThermalLaw`), not new `LawNode`s | DR-X5-8; ADR-011 |
+| New laws | `fchem-laws` adapters on owners' traits (`SmallStrainLaw`, `ConductivityLaw`, `CrystallizationCaloric` + `CrystallizationMaterial`, `TemperatureShift::shift_modified_zener`), not new `LawNode`s | DR-X5-8; ADR-011 |
@@ -5385,7 +5385,10 @@
 - **Law set.** `visco`, `thermovisco`, `visco_hyper`, `PcmComposite`, crystallization, `coating`, fs-thermal enthalpy
   conduction (no private solver, DR-X2-15) and fs-porous. From M2, `fchem-laws` adds a cellular-solid law, a
-  finite-rate crystal-fraction composite (C082) and a T/moisture seam on the film law (C074). §20 owns the physics.
+  finite-rate crystal-fraction composite (C082: two composite `CrystallizationCaloric` branches + all-amorphous
+  `ThermalLaw` bound into `fs_thermal::enthalpy::crystallization::CrystallizationMaterial` with `EquivalentAgeRemelting`,
+  since `ThermalLaw` itself is strictly stateless) and a T/moisture seam on the film law (C074: calling
+  `TemperatureShift::shift_modified_zener` on `ResolvedCoating::law()`). §20 owns the physics.
```

---

### `R1-agy_1-06` (High) — Resolve M1/M2 ownership contradiction for physical compression set (`GF-03`, `PROT-CS-01/-02`)

**Analysis and rationale:**
- §37.5 `G-WEDGE-01` item 2 (month 6, end of M1, line 4383) makes `GF-03: CS = 0.3894` a hard blocking exit criterion (`Fallback if unmet: none`, citing `G-GYM-01`).
- §38.6 (line 4603) and §23.3 (lines 2622–2623) likewise place `PROT-CS-01/-02` (physical Prony recovery, `GF-03`) in **M1**.
- However, §38.2 row 8 (line 4529) assigns `Compression set, physical: Prony recovery after a strain hold (GF-03)` to Owner `worker + fchem-durability` with Status **`M2`**, and §37.4 row `J-A-04` (line 4352) schedules `PROT-CS-01…03` at **`M2 physical, M3 discrimination (fchem-durability)`**.
- Because `fchem-durability` is an M2 crate (§44.2 row 17, §44.3), a fresh agent cannot satisfy `G-WEDGE-01` at M1 without violating `KILL-PORT-02` unless physical Prony recovery (`GF-03`, `PROT-CS-01/-02`) is owned by `worker (visco)` + `fchem-protocol` (`load_unload` kernel) at M1, leaving `fchem-durability` to add aging-exposure composition (`PROT-CS-03`) and dry-vs-humid discrimination at M2–M3.

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -4350,7 +4350,7 @@
 | J-A-02 PCM recharge | PROT-DSC-02 (melt and slow-rate cooling segments); finite-rate crystal-fraction composite (C082); recharge observable | M2 (`fchem-laws`) | Recharge refused until the variant exists | G-WEDGE-02 |
 | J-A-03 Foam body | Cellular scaling, composite k bounds, foam-layer effusivity, Prony comfort at skin temperature | M2 (`fchem-rung-meso`) | Endpoint or refusal | G-WEDGE-02 |
-| J-A-04 Compression set | PROT-CS-01…03; physical part by Prony recovery; chemical part refused | M2 physical, M3 discrimination (`fchem-durability`) | Chemical part `Refused(FCHEM-DUR-CHEMICAL-SET)` | G-WEDGE-03 |
+| J-A-04 Compression set | PROT-CS-01/-02 physical Prony recovery (GF-03) at M1; PROT-CS-03 humid/dry series at M2; discrimination at M3; chemical part refused | M1 physical (`fchem-protocol`, worker `visco`), M2–M3 aging/discrimination (`fchem-durability`) | Chemical part `Refused(FCHEM-DUR-CHEMICAL-SET)` | G-WEDGE-01 (GF-03), G-WEDGE-03 |
@@ -4527,7 +4527,7 @@
 | 6 | Contact transient | Two-layer 1-D enthalpy conduction (skin analog + composite layer); effusivity partition | worker | fs-thermal `enthalpy/conduction`; fs-system `thermal_effusivity`, `effusivity_partition` | Reuse at M1 (DR-X2-15: no new solver) | Computed (worker) · Prior → Ordinal · Rank · ER-E0; ER-E1 only if F-E2 is scored |
 | 7 | Viscoelastic comfort | Prony/WLF in band; finite-strain visco-hyperelasticity | worker | `visco`, `visco/temperature`, `visco_hyper` | Reuse; no moisture shift (C085) | Calibrated from a measured card in band · AnchoredContrast for in-family edits · AnchoredDelta · ER-E0 |
-| 8 | Compression set, physical | Prony recovery after a strain hold (GF-03) | worker + `fchem-durability` | `visco` | M2 | Computed · Prior, flagged `mechanism-incomplete` · Rank · ER-E0 |
+| 8 | Compression set, physical | Prony recovery after a strain hold (GF-03; PROT-CS-01/-02) | worker + `fchem-protocol` (M1); `fchem-durability` adds PROT-CS-03 exposure series at M2 | `visco` | M1 (physical); M2 (exposure series) | Computed · Prior, flagged `mechanism-incomplete` · Rank · ER-E0 |
```

---

### `R1-agy_1-07` (High) — Fix contradictory and foolable `G-SUB-06` (`crates_exercised`) definition for the 14-day dead-crate freeze

**Analysis and rationale:**
- §37.1 (line 4253) and §37.3 (line 4322) define `JourneyReceipt.crates_exercised` as runtime reachability:
  `crates_exercised: BTreeSet<CrateName>, // from trace spans, not declared`
- §44.4 (lines 5622–5624) defines `G-SUB-06` oppositely as static linking:
  `"A journey receipt lists every fchem-* crate linked into the binary that ran it (name, version, source hash) from an xtask-generated build manifest; journeys run on every merge (D-002). A product crate absent from every receipt for 14 days is frozen..."`
- Once `fchem-cli` runs journeys at M1+ (linking all active product crates through `fchem-gym`), a build-manifest list of linked crates marks **every linked crate as "exercised" on every single journey run**, even if a crate has zero live callers in any journey! That makes `KILL-WEDGE-10` / `G-SUB-06` trivially foolable (a Sev-0 gate failure under §47.5's own rule).
- Splitting `JourneyReceipt` into `crates_linked` (static provenance from the build manifest) and `crates_exercised` (runtime spans emitted on public-API entry during the journey run) keeps both provenance and genuine dead-crate detection, and lets `G-SUB-06` ship a real planted defect (a linked-but-uncalled crate must fail coverage and freeze).

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -4319,7 +4319,8 @@
 struct JourneyReceipt {
     journey: JourneyId, spec_hash: ContentHash, git_rev: Rev, toolchain: ToolchainId,
     stages: Vec<(StageName, StageOutcome, Option<RunReceiptId>)>,
-    crates_exercised: BTreeSet<CrateName>,      // from trace spans, not declared
+    crates_linked: BTreeSet<(CrateName, Version, ContentHash)>, // build-manifest binary provenance
+    crates_exercised: BTreeSet<CrateName>,      // runtime trace spans emitted by executed stages; feeds KILL-WEDGE-10
     determinism: DeterminismClass,              // weakest owner wins (§45)
@@ -5621,10 +5622,12 @@
   that adds a crate off-row, an edge to a later-row crate, a dependency on a probe, or a third live probe.
-- **The 14-day freeze (G-SUB-06).** A journey receipt lists every `fchem-*` crate linked into the binary that ran it
-  (name, version, source hash) from an xtask-generated build manifest; journeys run on every merge (D-002). A product
-  crate absent from every receipt for 14 days is frozen: only deletions, test fixes and net-LOC ≤ 0 refactors merge
-  until it reappears or its row is merged or deleted (by_agy §5 item 3). `fchem-vv` and `xtask` are exempt (CGR-06).
+- **The 14-day freeze (G-SUB-06).** A journey receipt records `crates_linked` (name, version, source hash from an
+  xtask-generated build manifest, for provenance) and `crates_exercised` (crates whose public API emitted a runtime
+  `fs-obs` trace span during the run; §37.3); journeys run on every merge (D-002). Only `crates_exercised` counts
+  toward G-SUB-06 (planted defect: a crate linked into `fchem-cli` but uncalled by any journey must not appear in
+  `crates_exercised`). A product crate absent from `crates_exercised` across all receipts for 14 days is frozen: only
+  deletions, test fixes and net-LOC ≤ 0 refactors merge until it reappears or its row is merged or deleted (by_agy §5
+  item 3). `fchem-vv` and `xtask` are exempt (CGR-06).
   **BET-03:** journey-first holds the crate count; falsifier: KILL-PORT-02 fires, or a crate sits off receipts 14 days.
```

---

### `R1-agy_1-08` (High) — Carve explicit thin M0 slices so the months 0–2 and 2–6 journeys are achievable on schedule

**Analysis and rationale:**
Summing the non-test LOC targets in §44.2 (lines 5546–5579) by creation-schedule row shows an extreme front-loading that puts M0 (`G-WEDGE-00`, month 2) at high risk of slipping or cutting quality corners:
- **M0 (months 0–2, 8 weeks):** 12 main crates + `xtask` = **36.5k–74.5k** (early-slice sum) + `xtask` 3–6k = **39.5k–80.5k non-test Rust LOC**, plus tests, 12 ten-heading `CONTRACT.md` files, 11 `xtask` CI gates (each with planted defect + honest control), the week-1 `R002` Tier-B probe, two bounded literature searches (PU series + PCM DOIs), and 100% deterministic parsing of 7,367 PolyMetriX repeat-unit strings!
- **M1 (months 2–6, 16 weeks):** 10 more main crates + `fchem-fsim-worker` = **38.0k–74.0k** + worker 4–8k = **42.0k–82.0k non-test Rust LOC**, plus full MVC-0 curation (≥25 pure substances with stated uncertainty + PolyMetriX lineage-audited split + ≥10 coupon benchmarks + 4 synthetic oracles + PU series), plus the W7 MD pilot probe!
- **M2 (months 6–12, 26 weeks):** Only 4 main crates + `fchem-laws` + `fchem-mcp` = **24.5k–52.0k LOC**.
- **M3 (months 12–18, 26 weeks):** Only 1 main crate (`fchem-rung-md`) = **15.0k–30.0k LOC**.
- In other words, **months 0–6 carry 22 of 27 main crates (81%) and ~65% of the entire program's early-slice LOC**—before the month-3 data branch (`D-003`) even decides whether a PU series or lab exists.
- Meanwhile, the actual M0 journeys (`J-B-01` stoichiometry, `J-B-02` coating refusal, `J-A-01` recipe) and `G-WEDGE-00` do **not** require full M0 implementations of three large crates that currently have no M0 slice cap in §44.2:
  1. `fchem-molgraph` (8–15k full): at M0 it only needs canonical graph + BLAKE3 identity + OpenSMILES + **PSMILES** (`*` attachment-site markers—note that PolyMetriX `CuratedGlassTempDataset` encodes polymer repeat units in PSMILES with `*` attachment points, not bare small-molecule SMILES, so `G-WEDGE-00` item 4 exercises `fchem-molgraph` + `fchem-polymer` together!). SMARTS matching, full aromaticity/ring perception, and the 5,000-molecule RDKit parity fixture belong at M1 (when `fchem-rung-gc` actually consumes SMARTS!).
  2. `fchem-packs` (5–10k full): at M0 it only needs licence tiers (`licence-map.toml`), quarantine, `check-corpus-licenses`, `CorpusSeal`, and a single `material-tsv-v1` round trip (`G-WEDGE-00` item 3). Full `interface-tsv-v1`/`constitutive-v1` emitters, two-key curation diff tooling, and full `xtask` parity (`G-DATA-05`) belong at M1 when MVC-0 curation and worker cards begin.
  3. `fchem-runtime` (2–5k full): at M0 it only needs `enter`, `Checkpoint`, `Envelope`, and `LineageId` stubs/types exercised by `fchem-vv`. The full `LabRuntime` cancel-storm battery (`G-SUB-09`) and child-process RSS watchdog (`G-SUB-08`) belong at M1 when `fchem-fsim-client`, `fchem-ledger`, and `fchem-gym` exist to exercise them.
- Carving explicit thin M0 slices for those three crates cuts M0's mandatory build from **39.5–80.5k LOC** down to **~24.5–48.5k LOC** without dropping a single crate from the dependency-closed M0 set or weakening a single `G-WEDGE-00` epistemic gate!

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -4372,8 +4372,9 @@
 | | 2 | `xtask check-corpus-licenses` rejects 100% of planted NC-ND, quarantine-tier and unlicensed packs | none | KILL-WEDGE-04 |
 | | 3 | An fs-matdb pack round trip compiles and replays bit-identically | none | B5 G-FC-0 |
-| | 4 | Structure parsing over the PolyMetriX set pinned to DOI `10.5281/zenodo.15210035` is deterministic over two runs with zero panics. **TARGET:** 100% parsed; each non-parse is a typed `FCHEM-IO-*` refusal and counts against the target. | target miss recorded | DR-X2-13 |
+| | 4 | Structure parsing over the PolyMetriX PSMILES repeat-unit set pinned to DOI `10.5281/zenodo.15210035` (via `fchem-molgraph` + `fchem-polymer` attachment-site markers) is deterministic over two runs with zero panics. **TARGET:** 100% parsed; each non-parse is a typed `FCHEM-IO-*` refusal and counts against the target. (SMARTS and 5k-molecule RDKit parity complete in M1 before `fchem-rung-gc` consumes them.) | target miss recorded | DR-X2-13 |
@@ -5548,14 +5549,14 @@
 | 1 | `fchem-elements` | L0 | Periodic table, atomic-weight intervals, isotopes; canonical-encoding module (OPEN-SUB-07) | — | 01, 02 | 1–3 | M0 | J0-network stoichiometry stage |
 | 2 | `fchem-formula` | L1 | Formula grammar → `ElementalMatrix`; charge; hydrates; `SpeciesId` | elements | 01 | 2–4 | M0 | same |
-| 3 | `fchem-molgraph` | L1 | Graph, canonical BLAKE3 identity, valence, rings, explicit stereo/tautomer indeterminacy, SMILES subset | formula | 01, 20 | 8–15 | M0 | same |
+| 3 | `fchem-molgraph` | L1 | Graph, canonical BLAKE3 identity, valence, rings, explicit stereo/tautomer indeterminacy, SMILES/PSMILES subset (SMARTS + 5k RDKit parity in M1) | formula | 01, 20 | 8–15 (2.5–5 by mo 2) | M0 | same |
 | 4 | `fchem-io` | L1 | mol/SDF, CIF, XYZ/extXYZ, OPTIMADE; `FCHEM-IO-*` refusals | molgraph, polymer | — | 6–12 | M2, at a named consumer (D-009) | that consumer |
 | 5 | `fchem-polymer` | L1 | `PolymerSpec`, MWD with basis, architecture, network records; BigSMILES subset (D-009) | molgraph | 01, 02 | 5–10 (2–4 by mo 2) | **M0** | J0-network |
 | 6 | `fchem-formulation` | L1 | Exact simplex `FormulationSpec`, `ProcessRoute`, `CandidateDesign`, formulator-native kinds | molgraph, polymer | 01 | 4–8 | M0 | J0-network |
 | 7 | `fchem-registry` | L1 | Content-addressed records; `StructureRef`; `MaterialStateId` mapping | molgraph, polymer, formulation | 01, 03 | 2–4 | M0 | J0-network |
 | 8 | `fchem-specimen` | L1 | `SpecimenRef`, `ExposureHistory`, `StateCheckpoint`, `ObservationRef` | registry | 01, 03 | 4–8 (1.5–3 by mo 2) | **M0** | coating refusal; A-4 |
 | 9 | `fchem-claim` | L1 | Origin × form × permission; `SlotClaim`; `EstimatedDeclaration` | registry, specimen | 02, 03 | 4–8 | M0 | all |
 | 10 | `fchem-admit` | L1 | The only `AdmissionVerifier`: `Verified` for model-free enclosures from M0; deny-all for `Validated` until a `ReceiptStore` and an independent acquisition commitment exist (ADR-004 as amended, §7.1) | claim | 02 | 1–2.5 | M0 | all |
-| 11 | `fchem-packs` | L1 | Licence tiers, quarantine, NL lints, corpus seal, MVC manifests; bin `fchem-pack` | registry, claim | 02, 03 | 5–10 | M0 | all |
+| 11 | `fchem-packs` | L1 | Licence tiers, quarantine, NL lints, corpus seal, MVC manifests; bin `fchem-pack` (M0: tiers, lints, seal, `material-tsv-v1` round trip; M1: `interface-tsv-v1`/`constitutive-v1`, curation diff, full parity) | registry, claim | 02, 03 | 5–10 (2–4 by mo 2) | M0 | all |
@@ -5570,7 +5571,7 @@
-| 24 | `fchem-runtime` | L5 | Sole `Cx` constructor; envelopes; lineage charging; replay; lab entry | — | 16 | 2–5 | M0 | all |
+| 24 | `fchem-runtime` | L5 | Sole `Cx` constructor; envelopes; lineage charging; replay; lab entry (M0: `enter`, `Checkpoint`, `Envelope`; M1: cancel-storm lab battery & child RSS watchdog) | — | 16 | 2–5 (1–2 by mo 2) | M0 | all |
@@ -5612,6 +5613,9 @@
+| .13 | Thin M0 slices for `molgraph`, `packs`, `runtime` | Full M0 table sums to ~40–80k non-test LOC across 13 crates in 8 weeks, while M0 journeys only exercise canonical graph/PSMILES, licence/seal/material-tsv round trip, and basic `enter`/`Envelope` | Defer SMARTS/5k-RDKit parity (`molgraph`), `interface-tsv-v1`/`constitutive-v1` + full `G-DATA-05` parity (`packs`), and lab cancel-storm + child RSS watchdog (`runtime`) to M1; keeps M0 slice at ~25–49k LOC without changing M0 crate closure or gates |
```

---

### `R1-agy_1-09` (Medium) — Fix `asupersync`/`frankenlab`, `frankensympy`, and `fnx-algorithms`/`rayon` inaccuracies

**Analysis and rationale:**
Spot-checking `/Users/jemanuel/projects/asupersync` and the sibling repos in §41.3 uncovered four concrete build/runtime inaccuracies:
1. **`frankenlab` is binary-only, not a dev-dependency library:** Verified in `/Users/jemanuel/projects/asupersync/frankenlab/Cargo.toml:10-12` (`[[bin]] name = "frankenlab"`, `path = "src/main.rs"`, no `src/lib.rs`). §41.3 line 5087 lists `` `frankenlab` dev-only `` under `Posture: Consume, runtime` / `Pin form: git rev`. Programmatic lab tests import `asupersync::LabRuntime` and `asupersync::LabConfig` directly from `asupersync` (`asupersync/src/lib.rs:502`, exported by default without `test-internals`), whereas `frankenlab` is invoked only as a Subprocess CLI binary.
2. **`frankensympy` (`FD-24`) cannot be pinned via `git rev`:** Verified in `/Users/jemanuel/projects/frankensympy/Cargo.toml` (`workspace.dependencies.asupersync = { path = "../asupersync" }`, toolchain `nightly-2026-08-20`). Just like FrankenSim Tier B (C046), Cargo `git rev` fails on relative sibling path dependencies; §41.3 line 5100 must specify `pinned binary / offline clone` (Subprocess/Oracle), not `git rev`.
3. **`fnx-algorithms` (`FD-20`) unconditionally links `rayon = "1.10.0"`:** Verified in `/Users/jemanuel/projects/franken_networkx/crates/fnx-algorithms/Cargo.toml:23` and `crates/fnx-algorithms/src/lib.rs:27-41, 107-130`. While `is_isomorphic` (`:34111`) and `minimum_cycle_basis` (`:22727`) do not currently invoke `parallel_pool()`, any call into `fnx-algorithms` that touches `parallel_pool()` spawns a global Rayon pool sized to `std::thread::available_parallelism()` unless `RAYON_NUM_THREADS` is set—breaking RULE 1.1 (`≤ 8 cores`) on >8-core hosts (§46.3 line 5776 marks foreign-crate threads `[U]`). `fchem-runtime` / `fchemd` should set `RAYON_NUM_THREADS` to the job's granted core count (≤ 8) for all child processes and verify `RAYON_NUM_THREADS` at startup.
4. **Minor `asupersync` MPSC API precision (§42.1 line 5249):** Verified in `/Users/jemanuel/projects/asupersync/src/channel/mpsc.rs:691, 1630-1639`: `tx.reserve(&cx)` returns `Reserve<'a, T>`, and `SendPermit::send(self, val)` returns `Outcome<(), SendError<T>>` (whereas `SendPermit::try_send(self, val)` returns `Result<(), SendError<T>>`). Noting `Outcome` prevents a surprise when writing the ledger writer.

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -5086,15 +5086,15 @@
-| asupersync (FD-16) | Consume, runtime | `Cx`, regions, `Budget`, cancellation, obligations, lab runtime; `frankenlab` dev-only. Never `franken_kernel::Cx` or `asupersync-tokio-compat`. Observed 0.7.0 on `nightly-2026-08-31` | git rev + one `[patch.crates-io]` per workspace | G-SUB-01 (week 1), G-SUB-02 (every CI run) | Hold the pin; KILL-SUB-02 |
+| asupersync (FD-16) | Consume, runtime (`frankenlab`: Subprocess CLI, dev-only) | `Cx`, regions, `Budget`, cancellation, obligations, `LabRuntime`/`LabConfig`; `frankenlab` bin for offline replay/minimize. Never `franken_kernel::Cx` or `asupersync-tokio-compat`. Observed 0.7.0 on `nightly-2026-08-31` | git rev + one `[patch.crates-io]` per workspace (`frankenlab` built from `.deps/asupersync`) | G-SUB-01 (week 1), G-SUB-02 (every CI run) | Hold the pin; KILL-SUB-02 |
@@ -5095,6 +5095,6 @@
-| franken_networkx (FD-20) | Consume in `fchem-molgraph` + Oracle (CG3-02) | `is_isomorphic`, `minimum_cycle_basis` (X-B1-8); `asupersync-integration` off. Observed 0.4.1, asupersync optional `>=0.3.4, <0.8` | git rev + feature ceiling | G-SUB-01, G-SUB-02 | In-house ring perception; permutation oracle n ≤ 9 |
+| franken_networkx (FD-20) | Consume in `fchem-molgraph` + Oracle (CG3-02) | `fnx-algorithms`: `is_isomorphic`, `minimum_cycle_basis` (X-B1-8); `asupersync-integration` off. Note: `fnx-algorithms` links `rayon` unconditionally (`RAYON_NUM_THREADS` capped ≤ granted cores, §46.3). Observed 0.4.1, asupersync optional `>=0.3.4, <0.8` | git rev + feature ceiling | G-SUB-01, G-SUB-02 | In-house ring perception; permutation oracle n ≤ 9 |
@@ -5099,4 +5099,4 @@
-| frankensympy (FD-24) | Oracle, offline | Symbolic checks of closed-form gel-point and stoichiometry formulas | git rev | CGO lane | Golden formulas; bigints only by OPEN-SUB-06 |
+| frankensympy (FD-24) | Oracle, offline (Subprocess) | Symbolic checks of closed-form gel-point and stoichiometry formulas (observed 0.1.0, `nightly-2026-08-20`, relative `../asupersync` path dep) | pinned binary / offline clone | CGO lane | Golden formulas; bigints only by OPEN-SUB-06 |
@@ -5247,5 +5247,5 @@
 - **Two-phase sends.** `tx.reserve(&cx).await?.send(val)`; reserve is cancel-safe. The README adds that this "is not a
-  blanket claim for every effect".
+  blanket claim for every effect". (`SendPermit::send` returns `Outcome<(), SendError<T>>`; `try_send` returns `Result`.)
@@ -5774,5 +5774,5 @@
-| Threads | Pools sized to granted cores; the worker's from `WireBudget.threads`; grants across a job ≤ 8 | Oversubscription by our code | Threads spawned inside a foreign crate [U] |
+| Threads | Pools sized to granted cores; the worker's from `WireBudget.threads`; `RAYON_NUM_THREADS` set ≤ granted cores on child spawns and verified at startup (guards `fnx-algorithms`'s `rayon` pool); grants across a job ≤ 8 | Oversubscription by our code and Rayon-backed dependencies | Unconfigured non-Rayon threads spawned inside a foreign crate [U] |
```

---

### `R1-agy_1-10` (Medium) — Align `PcmComposite::try_new`, `J0-touch`'s real vs synthetic matrix pack, and `fs-matdb` pack constructors with the real FrankenSim code

**Analysis and rationale:**
1. **`PcmComposite::try_new` takes 4 arguments, not 3:** §38.8 row 6 (line 4637) writes `PcmComposite::try_new(matrix, pcm, w)`. Verified in `/Users/jemanuel/projects/frankensim/crates/fs-material/src/phase/composite.rs:129-135`, the actual signature is:
   ```rust
   pub fn try_new(
       matrix: &'a EquilibriumEnthalpyPhaseCurve,
       pcm: &'a EquilibriumEnthalpyPhaseCurve,
       pcm_mass_fraction: f64,
       lower_specific_enthalpy_j_kg: f64,
   ) -> Result<Self, PhaseStateError>
   ```
   The 4th argument `lower_specific_enthalpy_j_kg` (the explicit composite enthalpy datum) is mandatory, and both `matrix` and `pcm` must be prepared `&EquilibriumEnthalpyPhaseCurve` values (with the matrix covering the full PCM temperature range as a unique sensible solid, lines 148–165).
2. **`fsri-memory-foam-pad-unconditioned-2022` forces `NoClaim` on every real `J0-touch` run:** Verified in `/Users/jemanuel/projects/frankensim/data/matdb/seed-v1/fsri-memory-foam-pad-unconditioned-2022/{manifest.tsv,properties.tsv}`:
   - Every single claim (`mean-volume-capacity`, `published-specific-heat`, `apparent-conductivity`, `local-conductivity`, `normalization-density`, plus the `*_sd` curves) has `uncertainty ... unstated`.
   - Its compiled property keys are `thermal-conductivity` (mapped from `local_conductivity`), `apparent-thermal-conductivity`, `specific-heat-capacity` (mapped from `specific_heat`), `volumetric-heat-capacity`, and `reference-normalization-density` (not bare `k`, `c_p`).
   - While §38.8 row 4 correctly notes that an `unstated` input collapses numerical authority to `NoClaim`, row 2 loads `fsri-memory-foam-pad-unconditioned-2022` alongside the GF-02a synthetic card and then expects rows 7–8 (`initial_touch` `Prior / Rank`, `sustained_absorption`) without separating the two run profiles: (a) the **known-answer GF-02a/b profile** (both matrix and PCM synthetic with stated uncertainty, verifying the kernel at M1) vs (b) the **real-anchor `fsri-memory-foam-pad-unconditioned-2022` profile** (demonstrating honest `NoClaim` propagation from `unstated` upstream uncertainty). Separating the two in §38.8 eliminates ambiguity for the implementer.
3. **`fs-matdb` pack constructors for all three emitted families (§32.7 line 3800):** `EmitRequest.family` admits `MaterialTsvV1 | InterfaceTsvV1 | ConstitutiveV1`, but step 2 only cites `NormalizedPack::new`. Verified in `/Users/jemanuel/projects/frankensim/crates/fs-matdb/src/{pack,material_pack,interface_pack,model_pack}.rs`: `MaterialTsvV1` uses `NormalizedPack::new` (or `NormalizedMaterialCardPack::new` when binding `MaterialStateId`), `InterfaceTsvV1` uses `NormalizedInterfacePack::new` (`interface_pack.rs:45`), and `ConstitutiveV1` uses `NormalizedModelPack::new` (`model_pack.rs:178`); all four expose `to_bytes()` and `from_bytes_verified(expected, bytes)`.

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -3798,4 +3798,5 @@
 2. **Write TSV** in FrankenSim's grammar at the lowest manifest version that carries the content. **Compile** with
-   fs-matdb's public constructors (`NormalizedPack::new`, `to_bytes`, `from_bytes_verified`; C021).
+   fs-matdb's public constructors (`NormalizedPack::new` / `NormalizedMaterialCardPack::new` for `MaterialTsvV1`,
+   `NormalizedInterfacePack::new` for `InterfaceTsvV1`, `NormalizedModelPack::new` for `ConstitutiveV1`; each exposes
+   `to_bytes` and `from_bytes_verified`; C021).
@@ -4631,10 +4632,10 @@
 | 1 | Load | `fchem-gym` | Read `data/journeys/j-a-01-touch/`, hash to `spec_hash`, check the stage schedule against the phase | `Absent` rows for stages whose crates are not yet created |
-| 2 | Identity | `fchem-formulation`, `fchem-registry` | Two `IngredientRef`s. PCM: an n-octadecane MVC-0 card, or the GF-02a synthetic card (c_p 2 kJ/(kg·K), L = 200 kJ/kg over 26–30 °C) until its licence clears. Matrix: `fsri-memory-foam-pad-unconditioned-2022` (k, c_p; facts-only licence). | `FormulationId`; licence tier and uncertainty status per card |
+| 2 | Identity | `fchem-formulation`, `fchem-registry` | Two `IngredientRef`s across two profiles: (a) **known-answer profile** uses synthetic GF-02a/b cards (stated uncertainty; PCM c_p 2 kJ/(kg·K), L = 200 kJ/kg over 26–30 °C) to test the kernel; (b) **real-anchor profile** pairs an n-octadecane MVC-0 card with `fsri-memory-foam-pad-unconditioned-2022` (compiled keys `thermal-conductivity`, `specific-heat-capacity`, `reference-normalization-density`; T-FACTS; all rows `unstated`). | `FormulationId`; licence tier and uncertainty status per card |
 | 3 | Recipe | `fchem-formulation` | Exact rational mass fraction, e.g. w_pcm = 3/10, on a declared basis | `Verified` (exact simplex) |
-| 4 | Latent budget | `fchem-claim` | w_pcm·Δh = 60 kJ/kg of composite (synthetic). Per area for a declared layer: w·Δh·ρ·thickness. | Prior, `EstimatedDeclaration`. If any input row is `unstated` (97.2% of seed-v1 uncertainty rows; E013), weakest-wins makes the numerical kind NoClaim and the passport names that input as the flipping unknown. |
+| 4 | Latent budget | `fchem-claim` | w_pcm·Δh = 60 kJ/kg of composite (synthetic). Per area for a declared layer: w·Δh·ρ·thickness. | Known-answer profile: Prior, `EstimatedDeclaration`. Real-anchor profile: because every row of `fsri-memory-foam-pad-unconditioned-2022` is `unstated` (97.2% of seed-v1; E013), weakest-wins forces numerical kind `NoClaim` and the passport names that pack as the flipping unknown. |
 | 5 | Worker request | `fchem-fsim-client`, `fchem-wire` | `FCHEMWK` v1 request: specimen, checkpoint, PROT-TOUCH-01/-02, inputs by hash, seed, determinism class, budget | Before G-WK-01: `Refused(FCHEM-WK-NOT-ADMITTED)`, verdict Indeterminate, journey green |
-| 6 | Worker evaluation | `fchem-fsim-worker` | `PcmComposite::try_new(matrix, pcm, w)`; two-layer 1-D enthalpy conduction (skin analog per OPEN-WEDGE-02, plus composite layer) on fs-thermal's timeline | `ProtocolTrace`, per-observable evidence, `DetectorFlags`, `RunOutcome`, receipt. Never a pack (NL-08). |
+| 6 | Worker evaluation | `fchem-fsim-worker` | `PcmComposite::try_new(&matrix_curve, &pcm_curve, w, lower_specific_enthalpy_j_kg)` (explicit composite datum; `fs-material/src/phase/composite.rs:129-135`); two-layer 1-D enthalpy conduction (skin analog per OPEN-WEDGE-02, plus composite layer) on fs-thermal's timeline | `ProtocolTrace`, per-observable evidence, `DetectorFlags`, `RunOutcome`, receipt. Never a pack (NL-08). |
```

---

### `R1-agy_1-11` (Low) — Close minor `seed-v1` licence-map gap (42 packs), `.deps/asupersync` non-sparse requirement, and `fs-surrogate`/`varnish-*`/`franken_numpy` polish

**Analysis and rationale:**
1. **42 `seed-v1` packs across 18 unlisted licence strings (§33.3):** Auditing all 873 `seed-v1/*/manifest.tsv` files confirmed §33.3's 10 listed counts verbatim (sum = 831), leaving **42 packs across 18 distinct strings** unlisted: 11 packs with the verbatim NIST software public-service notice (`NIST-developed software is provided by NIST as a public service...`), 6 `NTRS 19660028516 ... GOV_PUBLIC_USE_PERMITTED`, 6 `Public-Use-Permitted`, 4 `NTRS 20260008001 ... PUBLIC_USE_PERMITTED`, 2 spelled-out `Creative Commons Attribution 4.0 International (CC BY 4.0)`, and 13 singletons (mostly US Gov/NTRS/NBS/patent strings). Under INV-DATA-09, those 42 packs silently quarantine unless §33.3 reminds M0 curators to map all 28 strings in `licence-map.toml`.
2. **Non-sparse `.deps/asupersync` checkout required by `fs-la/build.rs` (§43.1):** Verified in `/Users/jemanuel/projects/frankensim/crates/fs-la/build.rs:225-281` and `crates/fs-la/build_identity_support.rs:19`: `fs-la/build.rs` reads `../asupersync/{src,Cargo.toml,assets/dashboard.html}` plus `asupersync-macros`, `franken_decision`, `franken_evidence`, and `franken_kernel`. A sparse checkout of `.deps/asupersync` panics `fs-la`'s build script; worth one explicit warning in §43.1.
3. **Minor factual polish:**
   - `FD-07` (`fs-surrogate`, §41.4 line 5124): `frankensim/crates/fs-surrogate/Cargo.toml:14-31` has `asupersync = { path = "../../../asupersync", optional = true }` activated by feature `abstraction-ladder`; explicitly note `default-features = false` / `abstraction-ladder` off keeps it Tier A.
   - `FD-22` (`franken_numpy`, §41.3 line 5098): observed workspace version is `0.6.0` (`franken_numpy/Cargo.toml`), `asupersync = "=0.7.0"` optional in `fnp-runtime` (required in `fnp-conformance`).
   - §32.3 line 3738: `seed-v1` contains 7 `varnish-*` packs (6 `lammlein2021-s{1,2}` + `varnish-stradivari-echard2010-stratigraphy`).

**Proposed diff against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -3737,3 +3737,3 @@
-| Varnishes, coatings (8) | `varnish-*-lammlein2021-s{1,2}`: five-parameter fractional fits of tensile DMA/TTS at 293.15 K | The only executable film spectra (`coating.rs:18-26`) | Uniaxial, one reference temperature; PU spectra may not use `varnish_*` (DR-X1-9) |
+| Varnishes, coatings (8; 7 `varnish-*` packs) | `varnish-*-lammlein2021-s{1,2}` (6 packs): five-parameter fractional fits of tensile DMA/TTS at 293.15 K | The only executable film spectra (`coating.rs:18-26`) | Uniaxial, one reference temperature; PU spectra may not use `varnish_*` (DR-X1-9) |
@@ -3925,3 +3925,4 @@
 | `CC BY-NC-ND 4.0` (2) | T-QUARANTINE: consumed in process by `UpstreamPackRef`; no derived pack is ever emitted |
 | `FrankenSim-Original-Work` (7) | T-OPEN under FrankenSim's licence, with the rider recorded [U] |
+| Remaining 18 strings in `seed-v1` (42 packs: 11 NIST-developed software notice, 16 NTRS/`Public-Use-Permitted` variants, 2 spelled-out `CC BY 4.0`, 13 US-Gov/NBS/patent/IAPWS singletons) | Curated into `licence-map.toml` at M0 (fail-closed to T-QUARANTINE until two-key signed) |
@@ -5097,3 +5098,3 @@
-| franken_numpy (FD-22) | Oracle, if a named test needs it | Array interchange checks; observed asupersync `=0.7.0` optional | git rev | Named consumer | — |
+| franken_numpy (FD-22) | Oracle, if a named test needs it | Array interchange checks; observed 0.6.0, asupersync `=0.7.0` optional in `fnp-runtime` (required in `fnp-conformance`) | git rev | Named consumer | — |
@@ -5123,3 +5124,3 @@
-| FD-07 | fs-surrogate | A | deps optional | none named | — | C005 |
+| FD-07 | fs-surrogate | A (`abstraction-ladder` off) | 1 crate with default features off (`abstraction-ladder` pulls `asupersync` + `fs-exec`) | none named | — | C005 |
@@ -5374,4 +5375,5 @@
   by path from `.deps/frankensim` (owned clone at the lock rev, `.deps/asupersync` beside it), because git revs fail
   on Tier B's sibling paths (C046) and fs-la's build script reads FrankenSim's root files and `../asupersync` (C016).
+  `.deps/asupersync` must be a full non-sparse checkout (`fs-la/build.rs:225-281` reads `asupersync-macros`, `franken_{decision,evidence,kernel}` and `assets/dashboard.html`).
   `.deps/` sits inside the project, so rch admits it (C059).
```

---

## 4. Checked and Sound

The following sections and claims were verified directly against `/Users/jemanuel/projects/frankensim`, `/Users/jemanuel/projects/asupersync`, the sibling repos in `/Users/jemanuel/projects/`, and Python calculations, and found **sound**:

- **§30.1–30.6 (Identities, `MaterialStateId`, `PropertyKey`, lossless `seed-v1` Tg re-key):**
  - `fs_blake3::ContentHash(pub [u8; 32])` (`fs-blake3/src/lib.rs:459`), `MaterialStateId` 4 public fields (`fs-matdb/src/cards.rs:428-437`), `MaterialCard::supersede` (`cards.rs:631`), `PropertyKey` fields and `MissingHardnessContext` (`fs-matdb/src/lib.rs:581-588`, `CONTRACT.md:485`), `ObservationDataset.method: String` (`lib.rs:779-785`), `provenance_prefix: [u8; 8]` (`query.rs:1990-1992`), `Unstated` → `NumericalCertificate::no_claim()` (`query.rs:1474-1484`), and `ValidityDomain::contains_typed` refusing omitted declared axes (`fs-evidence/src/lib.rs:555-576`) all match the plan verbatim.
  - `xtask/src/matdb_pack.rs:915-927` (`--material-state` refusing `revision != 0`), `:1179-1190` (manifest v2+ property mapping), and `:1773-1792` (ASCII `[A-Za-z0-9._-]` 1..=128 bytes) match verbatim.
  - All 5 `seed-v1` Tg rows in §30.6 (`glass-borosilicate-duran-ntrs-19860021558` 803.15 K, `henkel-loctite-ea9466-seven-day-film-2025` 335.15 K, `rosin-glass-transition-woodhouse-euphonics-9-6` 322.15 K & 289.15 K, `rosin-violin-glass-transition-woodhouse-galluzzo-2025` 323.15 K) and their `unstated` uncertainty / `*_known [0,0]` axes verified verbatim in `frankensim/data/matdb/seed-v1/`.
- **§31.1–31.7 (Formulator-native representation & worked examples):**
  - Recomputed every exact rational in §31.5 (2K PU coating: eq OH 0.139738 / 0.058818, eq water 0.006661, EW_NCO 192.739, B mass 41.53 g vs 40.18 g / true index 101.6, mix ratio 2.89 : 1) and §31.6 (PCM foam: eq active H 0.069869 / 0.090901 / 0.199822 / 0.014267, water share 53%, pMDI 45.73 vs 21.35 pphp = 2.14×, CO₂ lost 4.40 pphp, final mass 159.93, capsule fraction 0.0938, core nominal 0.0797, interval `[0.0750, 0.0844]`) in exact `fractions.Fraction` arithmetic: **100% exact match**.
- **§32.1–32.3, §33.1–33.6, §34–36 (Matdb census, licences, MVC, lab round-trip, analysis workflows):**
  - `seed-v1` census verified: 874 top-level dirs, 873 `manifest.tsv` files, all 873 `redistribution permitted`, 6,397 uncertainty rows with 6,218 `unstated` (97.2%), 3,805 `*_known [0,0]` claims, 7 `compression_set` packs (0 PU/PCM), 2 `latent_heat` packs (both solders), `zotefoams-plastazote-ld33-2026` recovery curve `1800:0.09,86400:0.04`, `hongda-pu65-deng2025-prony-reference` `source_test_temperature_known 0`. All 17 named example packs in §32.3 exist on disk.
  - `kitchen-v1` census verified: 118 manifests; `gab-sorption-isotherm` (68), `kitchen-gordon-taylor-tg` (3), `kitchen-oil-degradation-v1` (2) match verbatim.
  - `data/vv-corpus/level-c/acquisition-log-v1.tsv` verified: 8 entries, 3 `admit` (Estimated only), 5 `reject` (missing quantitative uncertainty / calibration certificates / raw archive).
  - `fs-vvreg/src/corpus.rs:646-662` verified: `CorpusDataset` has all 15 private fields as described.
  - `fs-matdb/CONTRACT.md:1334` ("does not decide whether terms permit redistribution") and `frankensim/LICENSE` / `asupersync/LICENSE` (MIT with OpenAI/Anthropic rider) verified verbatim.
- **§37–40 (Flagship journeys structure, J-A / J-B physics reuse & claim schedule):**
  - `fs-material` APIs verified present and matching contracts: `GeneralizedMaxwell`, `FractionalZener`, `lower_to_prony` (`visco.rs`), `FS-MAT-VISCO-OUT-OF-BAND` (`visco.rs:28`), `TemperatureShift`, `shift_modified_zener`, `shift_hyperelastic` (`visco/temperature/`), `ThermoMaxwell` (`thermovisco.rs:91`), `ViscoHyperelastic` (`visco_hyper.rs:231`), `change_reference_from` (`visco_hyper/reference.rs:103`), `ResolvedCoating` & `COATING_PROPERTIES` (`varnish_*`, `coating.rs:19-40`), `PcmComposite` (`phase/composite.rs`), `fs-porous::gordon_taylor_tg_k` (`fs-porous/src/kinetics.rs:901`), and exactly 3 `impl LawNode` in `fs-material` (none in visco, phase, or coating).
  - Beyond `R1-agy_1-06` (`GF-03` M1/M2 split), `R1-agy_1-07` (`G-SUB-06`), `R1-agy_1-08` (M0 slice carving), and `R1-agy_1-10` (`J0-touch` signatures/anchor), the month-by-month claim ceilings (M0–M6), tripwires, and kill criteria in §37.5 and §40 are internally coherent and realistic once M0 slices are bounded.
- **§41.1–41.4 (Tier A / A\* / B closures & sibling suite versions):**
  - Parsed every FrankenSim `Cargo.toml` for FD-01…FD-15 and FD-18: Tier A (`fs-qty` 2, `fs-evidence` 4, `fs-matdb` 7, `fs-thermochem` 8, `fs-vvreg` 5, `fs-voi` 6) and Tier A\* (`fs-eproc` 2, `fs-package` 6, `fs-checker` 7, `fs-crosswalk` 1, `fs-govern` 7, `fs-rand` 2, `fs-mms` 2, `fs-casebook` 1, `fs-detaudit` 1) ALL close strictly over in-repo FrankenSim crates with **zero** `asupersync`, `fsqlite`, `build.rs`, or proc-macros!
  - Tier B facts verified: `fs-material` (41 in-repo crates, `fs-la` `build.rs`, `fs-exec`/`fs-fft` → `../../../asupersync`), `fs-matdb-store` (42 in-repo + `fsqlite`), `fs-ledger` (10 in-repo + `fsqlite`), `fs-ir` (34 in-repo), `fs-ports/src/component.rs:97` (`COMPONENT_CONTRACT_VERSION: u16 = 0`).
  - Sibling repo versions, toolchains, and `asupersync` requirements verified across all 18 repos in §41.3: `asupersync` 0.7.0 (`nightly-2026-08-31`, `default` includes `proc-macros`), `frankensqlite` (`asupersync 0.7.0`, `nightly-2026-08-31`), `frankenscipy` 0.5.1 (only `fsci-conformance` names `asupersync 0.7.0`), `franken_networkx` 0.4.1 (`fnx-runtime` `default = []`, `asupersync-integration` optional `>=0.3.4, <0.8`), `frankentorch` (`asupersync 0.7.0`), `frankenjax` (`fj-runtime` `0.5.0`), `frankenpandas` 0.7.1, `frankensearch` (`0.6.2`), `frankengraphdb` (`=0.6.0` git rev), `fastmcp_rust` 0.14.0 (`=0.6.2`, `nightly-2026-08-25`), `frankentui` 0.11.1, `franken_ocr` (`0.5.0`), `franken_markdown`, `frankenmermaid`.
- **§42 (asupersync APIs & lab runtime):**
  - Verified `Runtime`, `RuntimeBuilder`, `Runtime::block_on` (`src/runtime/builder.rs:2786, 4520, 4871`), `#[asupersync::main]` (`asupersync-macros/src/lib.rs:111`), `Cx::current()` (`src/cx/cx.rs:972`), `Cx::checkpoint()` (`:3023`), `Cx::spawn_blocking` (`:6004`), `Budget { deadline, poll_quota, cost_quota, priority }` (`src/types/budget.rs:177-185`), `Outcome { Ok, Err, Cancelled, Panicked }` (`src/types/outcome.rs:221-229`), `franken_kernel::Cx` (`franken_kernel/src/lib.rs:528`), `LabRuntime` checking 12 of 24 built-in oracles (`README.md:358-364`).
- **§44.5, §45, §46, §47 (Per-crate rules, numerics/determinism, envelopes, supply chain):**
  - `frankensim/xtask/src/main.rs:212-223` confirms all 10 `CONTRACT.md` headings verbatim.
  - `frankensim/docs/DETERMINISM_CLASSES.md` confirms the three upstream determinism classes (`Deterministic`, `DeterministicPerIsa`, `Fast`) and `fs_math::det` (`fs-math/src/lib.rs:31`) libm doctrine verbatim.
  - `fs-rand/Cargo.toml` confirms counter-based Philox streams with only `fs-math` dependency.
  - §44.2 LOC sums verified arithmetically (127.5–256.5k main; 140.0–283.5k with xtask/worker/MCP), and all 27 main-workspace crates satisfy `dep.row <= crate.row` closure for their currently listed edges (modulo the missing composition-root and M0 edges flagged in `R1-agy_1-03`).
