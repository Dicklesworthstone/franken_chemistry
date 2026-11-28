# Plan Review — Round R4 (`agy_1`)

- **Reviewer:** `agy_1` (Phase 7 fresh-eyes review, Round R4 — convergence confirmation)
- **Target:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (14,476 lines; verified byte-identical to `planning/reviews/snapshots/PLAN_R3.md`; R2→R3/R3X diff grew from 10,456 lines across 401 hunks)
- **Focus:** R2→R3/R3X diff, Part IX week-1 / M0 / M1 (and newly added M2) beads against real FrankenSim and `asupersync` code at pinned revisions; `fchem-process` and §20A; R3X architecture changes (OS execution boundary, durable receipts, runtime identity per workspace, build qualification attestation); fresh-agent build and wiring walk-through of §56 in order.
- **Repositories inspected (read-only):**
  - `frankensim` at `819d36bd96` (pinned citation) and `HEAD` (`1db0c116997d`; verified `fs-material`, `fs-thermal`, `fs-system`, `fs-la`, `xtask/src/depgraph.rs`, `xtask/src/main.rs`, `xtask/src/matdb_pack.rs` are byte-identical between `819d36bd96` and `HEAD`; only `fs-thermochem/src/eos/peng_robinson/{flash,stability}.rs` changed)
  - `asupersync` at `9c64d5d890577de8d5ae414adf8250c14bc196bd`
  - `franken_networkx` at `ab73033517` and `16d42659c9`
  - `frankenscipy` at `f16c708bc`
  - `fastmcp_rust` at `83e918637`, `franken_manim` at `81001ba65b`, `franken_threed` at `49387e1bee`, `frankensqlite` at `2fd94f0f7`, `doodlestein_self_releaser` at `e58169f330`
  - Local Rust toolchain stdlib (`rustc --print sysroot`, `lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs`)

---

## 1. Verdict & Steady-State Call

**Verdict: `NOT STEADY`**

**Structural reason:** The R3 integration (I7) cleanly fixed R3's bootstrap, `visco`, `confined_to`, `check-licenses`, and composed-branch defects, and the R3X architectural additions (ADR-100…ADR-119, ADR-040) are substantively strong and mostly grounded in real code. However, **seven High-severity build, wiring, confinement, and DAG defects** were introduced during R3X integration or left behind where R3X updated normative sections without updating the beads that implement them. A fresh agent executing §56 in order from commit 1 would hit concrete failures in:

1. **Week 1 (`BD-007`, `BD-010`)**: neither bead has a legal Cargo workspace host (`members = []`, two-probe cap full, `BD-005` not an ancestor and lacking A\* crates), and `BD-010` still schedules the broken immutable-pin weekly tripwire that ADR-109 (`§41.6` rule 3, `BD-605`) explicitly replaced.
2. **M0 bootstrap (`BD-017`, `BD-020`)**: `BD-017` invokes `check-stack-lock` (which does not exist until `BD-020`) and forbids any merge changing `Cargo.lock` without an undefined "lock-bump record", which blocks the very first crate row bead (`BD-028`) when it adds `fchem-runtime` and its pinned `asupersync` closure to `Cargo.lock`.
3. **M0 contracts & breadth controls (`§44.5` vs `§45.5` vs `§56.0`, `BD-021`, `BD-022`, `BD-064`, `BD-068`, `BD-019`)**: a required `CONTRACT.md` heading collision (`## Determinism class` vs `## Numerical and replay properties`), stale `§56.0` rule 2(c) (`#![deny(unsafe_code)]` + crate-level single determinism class, both now rejected), `BD-021`/`BD-064`/`BD-068` missing ADR-118's `DEBT-nnn` escape hatch and capability-based coverage, and `BD-019` checking `worker` before `workers/fsim-worker/` exists.
4. **M1 worker qualification (`§41.7`, `BD-079`, `G-WK-101`)**: `xtask depgraph-receipt` rejects `--package` without `--` (`frankensim/xtask/src/depgraph.rs:145-157`), and its `fs_la_closure` (`depgraph.rs:26,1821-1918`) hashes **only** `fchem-fsim-worker` + the `fs-la` subtree — omitting `fs-material`, `fs-thermal`, `fs-system`, `fchem-wire`, `fchem-laws`, `OUT_DIR`, flags, and executable digest — so the plan's "preferred / fallback with the same closure semantics" design directly breaks **G-WK-101**.
5. **M1/M2 R3X DAG edges (`BD-559`/`BD-560`, `BD-505`/`BD-402`, `BD-303`)**: `BD-559` and `BD-560` implement types in `fchem-vv` beside `MeasurementModel` before `fchem-vv` (`BD-057`) or `MeasurementModel` (`BD-453`) exists; `BD-505` requires an e2e run on off-graph W7 probe `BD-402` (not an ancestor, illegal crate→probe edge); `BD-303` emits to `pcm_population::as_made_intact_fraction` before `BD-400` exists.
6. **M2 `fchem-process` (`§20A`, `§41.4`, `§44.2`, `§44.3`, `§54.11`, `BD-302`)**: `FD-02` omits `process` (`check-stack-lock` fails commit 1), `FD-19` (`fsci-integrate`) dev-oracle has no dev-only confinement, no `19 (dev)` row entry, and no G-SUB-01 pin-bump admission in `BD-302` (`FD-19` is rev-less in `BD-004`), and `BD-302` omits `BD-306` (`OPEN-DATA-40` search) required by `§44.3`/`§54.11`.

None of these requires redesigning the architecture or reopening rejected points; all eight can be fixed cleanly in one consolidation pass, after which the plan should reach `STEADY`.

---

## 2. Findings Table

| ID | Severity | Section(s) | Problem | Fix |
|---|---|---|---|---|
| `R4-agy_1-01` | **High** | §41.5, §41.7, §50.1 (`G-WK-101`), §56.4 (`BD-079`), App. F (`UA-100`) | `xtask depgraph-receipt` fails without `--` before `--package`, takes `CARGO_WORKSPACE_DIR` directly (needs absolute path; foreign-workspace support is FACT, not `[U]`), and `fs_la_closure` hashes only the `fs-la` subtree, omitting `fs-material`, `fs-thermal`, `fchem-wire`, `fchem-laws`, `OUT_DIR`, flags, and executable digest — so using it alone or copying its closure in `worker-attest` breaks G-WK-101. | Make `xtask worker-attest` always emit the stored §41.7 item-3 artifact over the **full** normal+build closure rooted at `fchem-fsim-worker`, while invoking `depgraph-receipt -- --package fchem-fsim-worker` with absolute `CARGO_WORKSPACE_DIR` to supply `FRANKENSIM_DEPGRAPH_RECEIPT` to `fs-la/build.rs`. Update UA-100 to reflect verified FACT. |
| `R4-agy_1-02` | **High** | §54.12, §56.1, §56.2 (`BD-005`, `BD-007`, `BD-010`), §56.3 (`BD-605`) | Week-1 `BD-007` and `BD-010` have no buildable Cargo workspace host (`members = []`, probes capped at 2, `BD-005` not an ancestor and omitting M0 A\* crates FD-08/09); and `BD-010` still schedules the broken immutable-pin weekly tripwire that ADR-109 (`§41.6` rule 3, `BD-605`) replaced. | Host `BD-007`'s X-R1-8 metadata checks in an excluded sub-workspace `tests/admission-smoke/a-star-check/` (never mutating `BD-005`'s lock); add `BD-010 → BD-005` so `BD-010` runs `cargo rustdoc --locked` inside `tests/admission-smoke/` to store the V0 baseline; move the weekly upstream diff + `br create` trigger cleanly to `BD-605`. |
| `R4-agy_1-03` | **High** | §56.3 (`BD-017`, `BD-020`) | R3X AR05 text in `BD-017` invokes `check-stack-lock` (created in `BD-020`) and forbids any merge changing `Cargo.lock` without an undefined "lock-bump record", blocking `BD-028` and every subsequent crate-creation bead that legitimately adds workspace members and pinned FD deps to `Cargo.lock`. | Have `BD-017` record the initial `Cargo.lock` BLAKE3 and verify `--locked` invariance; specify in `BD-020` that `check-stack-lock` rejects silent `--locked` mutation and any `Cargo.lock` change introducing an unpinned/mismatched external source while permitting intentional member additions whose external sources match pinned `franken-stack.lock` rows. |
| `R4-agy_1-04` | **High** | §20A.3, §41.3 (`FD-19`), §41.4 (`FD-02`, DESIGN), §44.2 (row 28), §44.3, §54.11, §56.5 (`BD-302`), §56.6 | `fchem-process` fails `check-stack-lock` on commit 1 (`FD-02` omits `process`); `FD-19` (`fsci-integrate`) dev-oracle lacks `19 (dev)` in §44.2 row 28, lacks dev-kind enforcement in §41.4 DESIGN / `BD-020` for PD-143, and lacks G-SUB-01 pin-bump admission in `BD-302` (rev-less in `BD-004`; also `frankenscipy@f16c708bc` `Cargo.toml:29` `MIT` vs `LICENSE:1` rider); `BD-302` omits `BD-306` (`OPEN-DATA-40`); §44.3/§56.6 omit `process` from `fchem-gym`'s M2 downward edges; §20A.3 `[U]` on irreversible channels is verified FACT. | Add `process` to `FD-02`, `19 (dev)` to §44.2 row 28, and dev-only kind confinement for `FD-19` on `fchem-process`; note the `frankenscipy` `Cargo.toml` vs `LICENSE` mismatch in §41.3; require FD-19's pin-bump + G-SUB-01 admission and add `BD-302 → BD-306` (moving `BD-306` above `BD-302`); add `process` to `fchem-gym` M2 edges in §44.3/§56.6; upgrade §20A.3 `[U]` to FACT (`kinetics.rs:268`). |
| `R4-agy_1-05` | **High** | §55.1, §56.1, §56.4 (`BD-505`, `BD-402`, `BD-126`, `BD-453`, `BD-559`, `BD-560`), §56.5 (`BD-303`) | `BD-559`/`BD-560` add types to `fchem-vv` beside `MeasurementModel` without `BD-057`, `BD-453`, or `BD-075` as ancestors (and `BD-453`/`BD-126` sit below `BD-559`); `BD-505` requires `e2e: CG2-61 harmonic-sampler` from off-graph W7 probe `BD-402` (not an ancestor, illegal crate→probe edge, and `BD-505` lacks `BD-075`); `BD-303` emits to `pcm_population::as_made_intact_fraction` without `BD-400`. | Move `BD-126` and `BD-453` directly above `BD-559` and add `BD-559 → BD-057, BD-453`; add `BD-505 → BD-075` and give `BD-505` an in-crate synthetic harmonic-sampler fixture while adding `BD-402 → BD-505`; add `BD-303 → BD-400`; update §55.1 (`WP-15`, `WP-34`) and §56.1 edge count (657→664). |
| `R4-agy_1-06` | **High** | §44.5, §45.5, §56.0 (rule 2(c)), §56.3 (`BD-022`, `BD-604`), App. A | `§44.5`/`BD-022` keep FrankenSim's `## Determinism class` heading while `§45.5` renames it to `## Numerical and replay properties` (breaking `check-contracts`); and `§56.0` rule 2(c) still demands `#![deny(unsafe_code)]` and a single crate-level determinism class, contradicting `§44.5` (`#![forbid(unsafe_code)]`) and `§45.5`/`BD-604` (which rejects a crate-level single class). | Standardize on FrankenSim's `## Determinism class` heading everywhere (keeping UA-20 graduation compatibility with `frankensim/xtask/src/main.rs:217`) populated with §45.5's five-property per-operation table, and update `§56.0` rule 2(c) to `#![forbid(unsafe_code)]` (documented `deny` fallback only) and per-operation §45.5 properties. |
| `R4-agy_1-07` | **High** | §42.7, §50.1 (`G-SUB-106`), §54.1 (row 1), §56.2 (`BD-001`), §56.3 (`BD-019`, `BD-021`, `BD-064`, `BD-068`), §56.4 (`BD-081`) | R3X normative changes were not propagated to implementing beads: `BD-021` omits ADR-118's `DEBT-nnn` correctness escape hatch; `BD-064`/`BD-068` still count `crates_exercised` from trace spans instead of exercised capabilities; `BD-019` assumes `worker` exists at M0 while `BD-081`/`G-SUB-106` omit the worker pipe arm of `G-SUB-106`; `BD-001`/`§54.1` row 1 omit `OPEN-OWN-40…43` and `OPEN-OWN-100`. | Propagate ADR-118 (`DEBT-nnn`, capability-based `crates_exercised` + no-op-span planted defect) into `BD-021`, `BD-064`, `BD-068`; scope `BD-019` to present workspaces and wire `G-SUB-106`'s worker pipe arm into `BD-081` and `§50.1`; include `OPEN-OWN-40…43, -100` in `BD-001` and `§54.1` row 1. |
| `R4-agy_1-08` | **Medium** | §42.8, §44.1, §44.5, §56.3 (`BD-026`), §56.4 (`BD-084`, `BD-606`) | `registries/storage.toml` (§42.8) and `registries/trusted-boundary.toml` (§44.5) have no owning/creating bead in §56 even though `BD-084` refuses `FCHEM-SUB-STORE-UNQUALIFIED` without `storage.toml` and `BD-606` asserts `systemd-run` is listed in `trusted-boundary.toml`; §44.1 also omits all new R3X `registries/` files and `plan/spec/`. | Assign `registries/trusted-boundary.toml` creation and validation to `BD-026` (extended by `BD-606` for host-boundary tools) and `registries/storage.toml` creation and qualification enforcement to `BD-084`; list all active `registries/*` files and `plan/spec/` in §44.1. |

---

## 3. Detailed Findings and Proposed Diffs

### `R4-agy_1-01` (High) — §41.7 / `BD-079` / `G-WK-101` build qualification attestation miswires FrankenSim's `xtask depgraph-receipt` and fails `G-WK-101`

**Evidence (verified directly in `/Users/jemanuel/projects/frankensim` at `819d36bd96` and `HEAD` `1db0c116997d`):**

1. **Missing `--` causes an immediate CLI error:** `frankensim/xtask/src/depgraph.rs:145-157` (`parse_command_args`) parses options only before `--` (`--verify` and `--`) and rejects `--package` before `--` with:
   `unsupported receipt command option "--package"; put exactly one typed Cargo selection after \`--\` (for example \`-- --package fs-roofline\`)`.
   While §41.7 FACT (L7966) correctly shows `depgraph-receipt -- --package <ROOT>`, §41.7 DESIGN item 2(a) (L7989–7990) and `BD-079` (L11478) drop `--` and invoke `CARGO_WORKSPACE_DIR=workers/fsim-worker` with `--package fchem-fsim-worker`.
2. **Relative `CARGO_WORKSPACE_DIR` hazard & foreign-workspace status is FACT, not `[U]`:** `frankensim/xtask/src/main.rs:8386-8397` reads `CARGO_WORKSPACE_DIR` verbatim as `root: PathBuf`, and `xtask/src/depgraph.rs:1521,1542` executes `cargo metadata --format-version 1 --locked` and `cargo tree --locked -e normal,build --no-dedupe ...` with `.current_dir(root)`. There is no FrankenSim-root assertion anywhere in `depgraph.rs`, so foreign-workspace execution is supported as **FACT** — provided `CARGO_WORKSPACE_DIR` is passed as an **absolute** path (`<repo-root>/workers/fsim-worker`), because running the binary from `.deps/frankensim` with relative `CARGO_WORKSPACE_DIR=workers/fsim-worker` fails `current_dir` with `ENOENT`.
3. **Closure scope mismatch breaks `G-WK-101`:** `frankensim/xtask/src/depgraph.rs:26` defines `const CLOSURE_ROOT: &str = "fs-la";` and `fn fs_la_closure` (`depgraph.rs:1821-1918`, especially `:1861-1880`) collects **only** the depth-0 root (`fchem-fsim-worker`) and the subtree rooted at `fs-la` (`scope: single-root-normal-build-fs-la-closure-v2`). Every crate in `workers/fsim-worker/` outside `fs-la`'s subtree — including `fs-material`, `fs-thermal`, `fs-system`, `fs-porous`, `fs-qty`, `fs-evidence`, `fs-matdb`, `fchem-wire`, `fchem-elements`, and (at M2) `fchem-laws` — is **excluded** from `FRANKENSIM_DEPGRAPH_RECEIPT`. Moreover, `depgraph-receipt` emits none of the non-tree fields required by §41.7 item 3 (`OUT_DIR` digests, rustc/cargo/linker versions, profile/codegen flags, environment allow-list, `Cargo.lock` and `franken-stack.lock` hashes, `GEMM_BUILD_FINGERPRINT`, or executable digest).
   - Consequently, calling `xtask worker-attest` a "(b) fallback" (L7992) is wrong: **`xtask worker-attest` is always required** to produce the stored §41.7 item 3 qualification artifact, while FrankenSim's `depgraph-receipt -- --package fchem-fsim-worker` is the upstream step that feeds `FRANKENSIM_DEPGRAPH_RECEIPT` into `fs-la/build.rs` so `fs-la` compiles with `GEMM_GRAPH_EVIDENCE_KIND = "operator-observed-receipt"` (`crates/fs-la/build.rs:319-324`, `crates/fs-la/src/gemm.rs:101`).
   - Worse, §41.7 item 2(b) (L7992–7993) specifying `xtask worker-attest` *"with the same closure semantics"* (i.e., `fs_la_closure`) directly violates **G-WK-101** (L8011, L9990): a transitive feature toggle, source edit, or included asset in `fs-material`, `fs-thermal`, `fchem-wire`, or `fchem-laws` outside `fs-la`'s subtree would not change the qualification identity! `xtask worker-attest` must hash the **entire** resolved normal+build closure rooted at `fchem-fsim-worker`.

**Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -7881,8 +7881,8 @@
 patch_git = "https://github.com/Dicklesworthstone/frankensim"   # the worker's [patch] sends FD-01…03 git deps here
 depgraph_salt = "franken-chemistry-worker-dev-v1"   # an equivalence-class name, not evidence (C017); exploratory
                                             # builds only. Qualification builds carry the attestation of §41.7
-qualification = "depgraph-receipt"         # §41.7: FRANKENSIM_DEPGRAPH_RECEIPT over the worker root, else the
-                                            # first-party whole-build attestation; bound to the executable digest
+qualification = "worker-attest"            # §41.7: first-party whole-closure attestation over fchem-fsim-worker,
+                                            # feeding FRANKENSIM_DEPGRAPH_RECEIPT into fs-la/build.rs; bound to binary
 admission_gate = "G-WK-00, G-WK-01"
 fallback = "KILL-WK-03"
 
@@ -7974,25 +7974,31 @@
 - *The receipt tool.* `xtask/src/depgraph.rs` runs `cargo metadata --locked` and `cargo tree --locked -e normal,build
   --no-dedupe` with `current_dir(root)`, where `root` is `CARGO_WORKSPACE_DIR` or the working directory
-  (`xtask/src/main.rs:8386`). It takes one root package with an optional target and features, refuses test, dev and
-  profile selection, derives the receipt twice and emits it only if both derivations agree, and has a verify mode.
-  Schema `fs-la-depgraph-receipt-v1`; scope `single-root-normal-build-fs-la-closure-v2`.
+  (`xtask/src/main.rs:8386-8397`). It requires `--` before the Cargo selection (`depgraph.rs:145-157`), takes one root
+  package with an optional target and features, refuses test, dev and profile selection, performs no FrankenSim-root
+  check (so an absolute `CARGO_WORKSPACE_DIR` works on a foreign workspace), derives the receipt twice and emits it only
+  if both derivations agree, and has a verify mode. Schema `fs-la-depgraph-receipt-v1`; scope
+  `single-root-normal-build-fs-la-closure-v2`. Crucially, `fs_la_closure` (`depgraph.rs:26,1821-1918`) collects only
+  the depth-0 root and the `fs-la` subtree, omitting `fs-material`, `fs-thermal`, `fs-system`, `fchem-wire` and
+  `fchem-laws`, and omits `OUT_DIR`, flags, locks and the executable digest.
 
 **Correction to the proposal.** A receipt minted inside FrankenSim's own workspace describes FrankenSim's resolved
 graph, not the worker's. The worker's features unify in `workers/fsim-worker/`, so its qualification evidence must be
-derived over that workspace with `fchem-fsim-worker` as the root.
+derived over that workspace with `fchem-fsim-worker` as the root, and over the **full** normal+build closure rather
+than `fs-la`'s subtree alone.
 
 **DESIGN.**
 1. **Exploratory builds** use the development salt, and their receipts say `development-equivalence-salt`.
-2. **Qualification builds**, the only ones G-WK-01 reads, carry one of two attestations. Both are derived twice and
-   emitted only on agreement, and the worker executable's BLAKE3 digest is bound to them:
-   - (a) **preferred:** `FRANKENSIM_DEPGRAPH_RECEIPT`, minted by FrankenSim's own xtask, built from `.deps/frankensim`
-     at the pin and run as a Subprocess with `CARGO_WORKSPACE_DIR=workers/fsim-worker` and
-     `--package fchem-fsim-worker`. Whether it accepts a foreign workspace is [U], and BD-079's first check. If it does
-     not, the operator files UA-100, asking for a workspace option.
-   - (b) **fallback:** a first-party, versioned whole-build attestation by `xtask worker-attest`, with the same closure
-     semantics: the same two cargo commands over the worker root, path-package digests and the double derivation. It
-     is a Pattern of FrankenSim's tool, not a lift. fs-la then builds on the salt, and the attestation records the
-     graph-evidence kind fs-la reports.
+2. **Qualification builds**, the only ones G-WK-01 reads, are produced by first-party `xtask worker-attest` (a Pattern
+   of FrankenSim's tool, not a lift), which binds the worker executable's BLAKE3 digest to the stored item-3 artifact:
+   - (a) **whole-worker closure:** runs `cargo metadata --format-version 1 --locked` and `cargo tree --locked -e
+     normal,build --no-dedupe --package fchem-fsim-worker` inside `workers/fsim-worker/` twice and emits only on
+     agreement, hashing **every** resolved package, unified feature set and path-package source in the full
+     normal+build closure (not only `fs-la`'s subtree), plus all item-3 inputs and outputs below.
+   - (b) **fs-la build evidence:** invokes FrankenSim's pinned xtask binary (BD-181) with an absolute
+     `CARGO_WORKSPACE_DIR=<repo-root>/workers/fsim-worker` and `depgraph-receipt -- --package fchem-fsim-worker` to
+     export `FRANKENSIM_DEPGRAPH_RECEIPT` during the worker build, so `fs-la` compiles with
+     `GEMM_GRAPH_EVIDENCE_KIND = "operator-observed-receipt"`. If a pinned FrankenSim revision refuses the foreign
+     workspace, `fs-la` builds on the salt, `worker-attest` records that graph-evidence kind while still hashing the
+     full worker closure, and the operator files UA-100.
 3. **What the stored artifact holds.** It is stored in the durable store (§42.8) and is not just a salt string. It
@@ -11478,7 +11478,7 @@
-| BD-079 | `fchem-fsim-worker` with the §43.1 law set | WP-26 | BD-078 | ... **Build attestation (§41.7; ADR-109; R3X review, AR12).** The first check is whether FrankenSim's `xtask depgraph-receipt`, built from `.deps/frankensim` at the pin, accepts `CARGO_WORKSPACE_DIR=workers/fsim-worker` with `--package fchem-fsim-worker` [U]. If it does, `FRANKENSIM_DEPGRAPH_RECEIPT` is minted over the worker root; if not, `xtask worker-attest` derives the fallback attestation and UA-100 is filed. `Hello` reports fs-la's `GEMM_BUILD_FINGERPRINT` and graph-evidence kind. Unit tests on the attestation writer. e2e: `J0-touch`/worker evaluation |
+| BD-079 | `fchem-fsim-worker` with the §43.1 law set | WP-26 | BD-078 | ... **Build attestation (§41.7; ADR-109; R3X review, AR12).** `xtask worker-attest` always derives the stored §41.7 item-3 qualification artifact over the **full** normal+build closure rooted at `fchem-fsim-worker` (double-derived, binding `OUT_DIR`, flags, locks, `GEMM_BUILD_FINGERPRINT` and the executable digest), and invokes BD-181's pinned FrankenSim xtask with an absolute `CARGO_WORKSPACE_DIR=<repo-root>/workers/fsim-worker` and `depgraph-receipt -- --package fchem-fsim-worker` to export `FRANKENSIM_DEPGRAPH_RECEIPT` for `fs-la/build.rs` (falling back to the salt + UA-100 only if a pinned FrankenSim revision refuses foreign-workspace invocation). `Hello` reports fs-la's `GEMM_BUILD_FINGERPRINT` and graph-evidence kind. Unit tests on the attestation writer (including a planted feature or source change in `fs-material` outside `fs-la`'s subtree changing the attestation digest, G-WK-101). e2e: `J0-touch`/worker evaluation |
@@ -12500,1 +12500,1 @@
-| UA-100 | frankensim (`xtask depgraph-receipt`) | Accept a foreign workspace root, so that a consumer such as `workers/fsim-worker/` can mint `FRANKENSIM_DEPGRAPH_RECEIPT` over its own resolved graph with its own root package. FACT: the tool resolves from `CARGO_WORKSPACE_DIR` or the working directory (`xtask/src/main.rs:8386`); whether it accepts another workspace is [U] (§41.7) | R3X review, AR12 | P1 | M1 (filed only if BD-079 finds the tool refuses) | The first-party `xtask worker-attest` with the same closure semantics; fs-la builds on the salt and the attestation records its graph-evidence kind |
+| UA-100 | frankensim (`xtask depgraph-receipt`) | Preserve foreign-workspace `CARGO_WORKSPACE_DIR` support with `-- --package <ROOT>`, and optionally support full-root closure scope beyond `fs_la_closure` (§41.7). FACT at `819d36bd96`: `xtask/src/main.rs:8386-8397` and `depgraph.rs:145-157,1521,1542` already accept an absolute foreign `CARGO_WORKSPACE_DIR` with `-- --package`, but `depgraph.rs:26,1821-1918` hashes only the `fs-la` subtree | R3X review, AR12 | P2 | M1 (only if a pin breaks foreign-workspace invocation, or to share full-closure code) | First-party `xtask worker-attest` always produces the full-closure §41.7 item-3 artifact; fs-la falls back to the salt only if foreign-workspace `depgraph-receipt` fails |
```

---

### `R4-agy_1-02` (High) — Week-1 `BD-007` and `BD-010` lack a buildable Cargo host (`members = []`), omit M0 A\* crates from `BD-005`, and `BD-010` contradicts ADR-109 (`BD-605`)

**Evidence & rationale:**

1. **`BD-007` (`Depends on: BD-004`, L11348):** requires running `cargo metadata` against `rev =` for `fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern and fs-rand` (X-R1-8). When `BD-007` becomes ready after `BD-004`:
   - The main root `Cargo.toml` is a virtual workspace with `members = []` (resolving `cargo metadata` exits 101, verified in `R3_agy_1_INTEGRATION.md:97-102` and `R3X_I-AR_INTEGRATION.md:38-39`).
   - `probes/` is capped at two live probes (`probes/r002-tierb/` and `probes/w7-md-pilot/`, ADR-016.8), so `BD-007` cannot create a third probe.
   - `tests/admission-smoke/` (`BD-005`) is **not** an ancestor of `BD-007`, and even after `BD-005` runs, `tier-a-smoke` links only `FD-01…05`, `FD-15` (dev), and `FD-20` — omitting `FD-08` (`fs-eproc`), `FD-09` (`fs-package`, `fs-checker`, `fs-crosswalk`), `FD-10` (`fs-govern`), and `FD-18` (`fs-rand`). Notice also that `BD-005` claims `tier-a-smoke` *"links every foundation an M0 crate uses"*, even though `fchem-vv` (M0 crate 26, §44.2 row 26) consumes `FD-08` and `FD-09` once X-R1-8 admits them (ADR-016.11).
   - Moreover, `BD-007` must **not** edit `tests/admission-smoke/Cargo.lock` directly: if an un-admitted A\* crate dragged in `asupersync`, it would poison `BD-005`/`BD-006`'s lock and violate `BD-016`'s week-1 rehearsal invariant. Hosting `BD-007`'s metadata check in an excluded sub-workspace `tests/admission-smoke/a-star-check/` (outside the two-probe cap, with its own one-shot `cargo generate-lockfile` + `cargo metadata --format-version 1 --locked`) solves this cleanly without touching `tests/admission-smoke/Cargo.lock`, and admitted M0 A\* rows (FD-08, FD-09) can then compile through `tests/admission-smoke/` on admission.
2. **`BD-010` (`Depends on: BD-007`, L11351):** requires `cargo rustdoc -p <crate> -- -Z unstable-options --output-format json` through rch on `nightly-2026-08-31` for every V0 crate. Because `BD-005` is **not** an ancestor of `BD-010`, there is **no** workspace containing V0 crates on `nightly-2026-08-31` when `BD-010` is ready (root has `members = []`; `.deps/frankensim` pins `nightly-2026-07-06`, requires sibling clones checked only in `BD-181`, and running Cargo there mutates `.deps/frankensim/Cargo.lock`, breaking `BD-020`/`BD-605`). Adding `BD-010 → BD-005` lets `BD-010` run `cargo rustdoc -p <crate> --locked -- -Z unstable-options --output-format json` inside `tests/admission-smoke/` (whose `Cargo.lock` already resolves every V0 crate on `nightly-2026-08-31`), preserving the 7-vertex week-1 longest chain (`BD-001→002→003→004→005→010→016`), topological row order (`BD-005` L11346 < `BD-010` L11351), and §55.1 `WP-23` Draws-on.
3. **`BD-010` contradicts R3X ADR-109 (`§41.6` rule 3, `G-SUB-03` L9957, `BD-605` L11377):** ADR-109 explicitly replaced the single lock-rev tripwire because *"a correct immutable pin does not change when upstream HEAD does"*, splitting it into `(a)` immutable-input integrity on every CI run and `(b)` weekly read-only `xtask upstream-audit` against a fetched candidate (`BD-605`). Yet `BD-010` (and §54.12 L10932) were never updated: `BD-010` still schedules a week-1 weekly tripwire diffing `cargo rustdoc` at the lock rev and calling `br create`. `BD-010` should establish the stored V0 baseline (closure report, normal-build source hashes, and rustdoc-JSON public-item digests at the pin) and leave the weekly candidate fetch, diff, and bead creation to `BD-605`.

**Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -10932,1 +10932,1 @@
-| Nightly; weekly; every 4 weeks | G-SUB-08, -09, G-WK-06 and the CG batteries; the G-SUB-03 drift tripwire; the pin-bump window (TARGET, §41.6) | BD-010, BD-030, BD-081, BD-110 |
+| Nightly; weekly; every 4 weeks | G-SUB-08, -09, G-WK-06 and the CG batteries; the G-SUB-03 / G-SUB-105 weekly read-only upstream audit; the pin-bump window (TARGET, §41.6) | BD-605, BD-030, BD-081, BD-110 |
@@ -11346,6 +11346,6 @@
-| BD-005 | G-SUB-01 compile receipt | WP-23 | BD-004 | ... `tier-a-smoke` links every foundation an M0 crate uses: V0+V1 (FD-01…04), fs-vvreg (FD-05), fs-mms, fs-casebook and fs-detaudit as dev-dependencies (FD-15), and `fnx-algorithms` with `fnx-runtime` at default features (FD-20); `runtime-smoke` links asupersync at FD-16's rev, whose week-1 gate §41.3 names as G-SUB-01 (R2, R3 review). ... |
+| BD-005 | G-SUB-01 compile receipt | WP-23 | BD-004 | ... `tier-a-smoke` links every Tier A / dev M0 foundation: V0+V1 (FD-01…04), fs-vvreg (FD-05), fs-mms, fs-casebook and fs-detaudit as dev-dependencies (FD-15), and `fnx-algorithms` with `fnx-runtime` at default features (FD-20) (A\* rows FD-08 and FD-09 wait on BD-007's X-R1-8 metadata check, ADR-016.11); `runtime-smoke` links asupersync at FD-16's rev, whose week-1 gate §41.3 names as G-SUB-01 (R2, R3 review). ... |
 | BD-006 | ... |
-| BD-007 | X-R1-8 metadata check for the A\* crates and fs-rand | WP-23 | BD-004 | Closure report for fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern and fs-rand against `rev =`; each FD row admitted or its feature off (ADR-016.11); OPEN-SUB-03 closed by ADR or its default recorded |
+| BD-007 | X-R1-8 metadata check for the A\* crates and fs-rand | WP-23 | BD-004 | Excluded sub-workspace `tests/admission-smoke/a-star-check/` (outside ADR-016.8's probe cap and isolated from BD-005's lock) generates its own lock once and runs `cargo metadata --format-version 1 --locked` against `rev =` for fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern and fs-rand; closure report per crate; each FD row admitted (and its M0 compile arm run in `tests/admission-smoke/` if FD-08/FD-09 pass) or its consuming feature kept off (ADR-016.11); OPEN-SUB-03 closed by ADR or its default recorded |
 | BD-008 | ... |
 | BD-009 | ... |
-| BD-010 | G-SUB-03 drift baseline | WP-23 | BD-007 | V0 closure recomputed (0 asupersync, 0 registry packages); per-crate source hashes stored; weekly tripwire scheduled; the tripwire diffs a rustdoc-JSON public-item digest per V0 crate (`cargo rustdoc -p <crate> -- -Z unstable-options --output-format json` through rch on the pinned nightly, so Cargo supplies each crate's `--extern` dependencies, which a bare `rustdoc` call would lack; R2, R3 review) against the stored baseline, and a planted public-item change makes it run `br create` with the crate, the item and both revisions |
+| BD-010 | G-SUB-03 drift baseline | WP-23 | BD-005, BD-007 | Run inside `tests/admission-smoke/` (BD-005's committed lock, on `nightly-2026-08-31` through rch, leaving `Cargo.lock` and `.deps/frankensim` untouched): V0 closure recomputed (0 asupersync, 0 registry packages); per-crate normal-build source hashes stored in `franken-stack.lock`; per-V0-crate rustdoc-JSON public-item digest baseline generated (`cargo rustdoc -p <crate> --locked -- -Z unstable-options --output-format json`, so Cargo supplies each crate's `--extern` dependencies) and stored as the baseline that BD-605's weekly read-only `xtask upstream-audit` diffs fetched upstream candidates against (ADR-109, §41.6 rule 3) |
@@ -11377,1 +11377,1 @@
-| BD-605 | Pin integrity and the read-only upstream audit (§41.6 rules 3 and 5; ADR-109; R3X review, AR13) | WP-23 | BD-020, BD-010 | `check-stack-lock` gains the integrity arm: hashes of each consumed crate's normal-build inputs at the lock rev and of each `.deps/` clone, checked against `franken-stack.lock` on every run, plus the shared-rev rule (a PR moving one project's rev in one workspace only fails). `xtask upstream-audit` fetches read-only, records each newly observed full 40-hex commit with its fetched blob hashes, classifies the diff (API, schema, numerical, licence, performance) and opens a qualification-candidate bead; it never edits a lock. Unit tests on the classifier; property test: an audit run leaves every lock byte-identical; planted: a one-byte edit in a `.deps/` clone fails, and a shared-rev bump in the worker workspace alone fails; e2e: one audit against the BD-010 baseline, logged (G-SUB-105) |
+| BD-605 | Pin integrity and the read-only upstream audit (§41.6 rules 3 and 5; ADR-109; R3X review, AR13) | WP-23 | BD-020, BD-010 | `check-stack-lock` gains the integrity arm: hashes of each consumed crate's normal-build inputs at the lock rev and of each `.deps/` clone, checked against `franken-stack.lock` on every run, plus the shared-rev rule (a PR moving one project's rev in one workspace only fails). `xtask upstream-audit` runs weekly, fetches read-only into a candidate checkout, records each newly observed full 40-hex commit with its fetched blob hashes, diffs V0 rustdoc-JSON public-item digests against BD-010's stored baseline, classifies the diff (API, schema, numerical, licence, performance) and runs `br create` to open a qualification-candidate bead (within 10 working days on a V0 public-item change, naming crate, item and both revisions); it never edits a lock. Unit tests on the classifier; property test: an audit run leaves every lock byte-identical; planted: a one-byte edit in a `.deps/` clone fails, a shared-rev bump in the worker workspace alone fails, and a planted V0 public-item change in a candidate revision triggers `br create`; e2e: one audit against the BD-010 baseline, logged (G-SUB-105) |
```

---

### `R4-agy_1-03` (High) — `BD-017` AR05 edit invokes `check-stack-lock` prematurely and deadlocks M0/M1/M2 workspace growth

**Evidence & rationale:**

In `BD-017` (L11366), R3X AR05 added:
> *"`check-stack-lock` records the lock's BLAKE3 and fails any later `--locked` invocation or merge that changes it without a lock-bump record (R3X review, AR05)"*

This creates two immediate fresh-agent failures:
1. **Unmet dependency:** `check-stack-lock` does not exist in `BD-017` — it is created in `BD-020` (L11370, which depends on `BD-017`). `BD-017` therefore cannot pass a criterion requiring `check-stack-lock` to run, and `BD-020` itself never mentions "lock-bump record" (grep for `lock-bump` across the entire 14,476-line plan returns **1 hit**: `BD-017` L11366 alone).
2. **Deadlocks `BD-028` and every subsequent crate row bead:** At `BD-017`, root `Cargo.lock` contains **only** the std-only `xtask` package (zero external dependencies). When `BD-028` adds `fchem-runtime` (pulling `asupersync` and its transitive closure), `BD-031` adds `fchem-elements` (`FD-01`, `FD-02`), `BD-035` adds `fchem-molgraph` (`FD-20`), etc., Cargo **must** update `Cargo.lock` to include each new workspace member and its already-pinned FD dependencies. Rejecting any merge that changes `Cargo.lock` without an undefined "lock-bump record" breaks every crate creation bead in M0, M1, and M2. What AR05 actually wants enforced is: (a) a `--locked` command never mutates `Cargo.lock`, and (b) `Cargo.lock` changes on a merge are permitted **only** when every external package source in the new lock matches a pinned row of `franken-stack.lock` (e.g., adding a scheduled row crate) or as part of a §41.6 pin-bump PR (no silent re-resolution or unpinned source drift).

**Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -11366,1 +11366,1 @@
-| BD-017 | `xtask`, `registries/schedule.toml`, `xtask check-schedule` | WP-27 | BD-016 | Std-only xtask, the main workspace's first member: the main `Cargo.lock` is generated intentionally with it (`cargo generate-lockfile`, never by a `--locked` command) and committed, and `cargo check --locked` through rch is green, so BD-006's main arm starts here (R3 review). `check-stack-lock` records the lock's BLAKE3 and fails any later `--locked` invocation or merge that changes it without a lock-bump record (R3X review, AR05); the §44.3 rows encoded, with `tests/admission-smoke/` recorded as the excluded admission harness, neither a probe nor a row crate; a PR adding a crate off-row, an edge to a later or unopened row, a probe or harness dependency or a third probe fails; a downward edge to a row once open passes, as does the honest skeleton (G-SUB-05) |
+| BD-017 | `xtask`, `registries/schedule.toml`, `xtask check-schedule` | WP-27 | BD-016 | Std-only xtask, the main workspace's first member: the main `Cargo.lock` is generated intentionally with it (`cargo generate-lockfile`, never by a `--locked` command), committed with its initial BLAKE3 recorded, and `cargo check --locked` through rch is green and leaves `Cargo.lock`'s BLAKE3 unchanged, so BD-006's main arm starts here (R3 review; R3X review, AR05); the §44.3 rows encoded, with `tests/admission-smoke/` recorded as the excluded admission harness, neither a probe nor a row crate; a PR adding a crate off-row, an edge to a later or unopened row, a probe or harness dependency or a third probe fails; a downward edge to a row once open passes, as does the honest skeleton (G-SUB-05) |
@@ -11370,1 +11370,1 @@
-| BD-020 | `xtask check-stack-lock` | WP-27 | BD-017, BD-010 | Lock ↔ `Cargo.lock` ↔ `.deps/` heads, with FD-16's `worker_source = "path:.deps/asupersync"` as the worker workspace's asupersync source (§41.5; R2 review); `confined_to` (and `worker_confined_to` in the worker) checked on direct dependencies from `cargo metadata --format-version 1 --locked`, `resolve.nodes[].deps` with `dep_kinds`, over every `fchem-*` package in each workspace's graph, so chains through an allowed crate pass (§41.4 DESIGN; R3 review); a `Cargo.lock` source on a rev-less row fails; the sibling revisions recorded in `upstream.lock` (BD-181) match the `.deps/` sibling clones, and the restored `.deps/frankensim` tracked files re-hash to the lock; a planted rev mismatch, a planted sibling drift, a planted direct confinement breach (`fchem-admit` naming fs-qty), a planted dev-kind breach of FD-15, a planted source on a rev-less row and a planted git-sourced asupersync in the worker fail, while the honest transitive chains (`fchem-polymer` → `fchem-molgraph` → `fnx-algorithms`; `fchem-vv` → `fchem-runtime` → asupersync) pass (R3 review) |
+| BD-020 | `xtask check-stack-lock` | WP-27 | BD-017, BD-010 | Lock ↔ `Cargo.lock` ↔ `.deps/` heads, with FD-16's `worker_source = "path:.deps/asupersync"` as the worker workspace's asupersync source (§41.5; R2 review); verifies that `--locked` invocations never change any committed `Cargo.lock`'s BLAKE3 (R3X review, AR05), while allowing committed `Cargo.lock` updates when scheduled row crates enter only if every external package source matches a pinned row in `franken-stack.lock` (and no existing pinned source shifts outside a §41.6 pin-bump PR); `confined_to` (and `worker_confined_to` in the worker) checked on direct dependencies from `cargo metadata --format-version 1 --locked`, `resolve.nodes[].deps` with `dep_kinds`, over every `fchem-*` package in each workspace's graph, so chains through an allowed crate pass (§41.4 DESIGN; R3 review); a `Cargo.lock` source on a rev-less row fails; the sibling revisions recorded in `upstream.lock` (BD-181) match the `.deps/` sibling clones, and the restored `.deps/frankensim` tracked files re-hash to the lock; a planted rev mismatch, a planted sibling drift, a planted direct confinement breach (`fchem-admit` naming fs-qty), a planted dev-kind breach of FD-15 or FD-19 (normal dep on `fsci-integrate` from `fchem-process`), a planted source on a rev-less row and a planted git-sourced asupersync in the worker fail, while the honest transitive chains (`fchem-polymer` → `fchem-molgraph` → `fnx-algorithms`; `fchem-vv` → `fchem-runtime` → asupersync) pass (R3 review) |
```

---

### `R4-agy_1-04` (High) — `fchem-process` (§20A, §41.3, §41.4, §44.2, §44.3, §54.11, `BD-302`) has confinement, dev-oracle admission, opening-condition, and `[U]`-fact defects

**Evidence & rationale (verified against `frankensim@819d36bd96` and `frankenscipy@f16c708bc`):**

1. **`FD-02` confinement failure (`xtask check-stack-lock` fails `fchem-process` on commit 1):** §44.2 row 28 (`fchem-process`, L8621) declares `FD = 01, 02`, and `§41.4` row `FD-01` (L7805) was updated to add `; process from M2`. However, `§41.4` row `FD-02` (`fs-evidence`, L7806) lists `Confined to: elements, polymer, claim, admit, packs, rungs, durability, protocol, arena, wire` — **`process` is missing** (and `fchem-process` is not named `fchem-rung-*`). `xtask check-stack-lock` (`BD-020`) will fail `fchem-process` immediately.
2. **`FD-19` (`fsci-integrate`) dev-oracle confinement, kind enforcement, G-SUB-01 admission, and license discrepancy:**
   - §20A.3 (L3626), §41.3 `FD-19` (L7781), and `BD-302` (L11710) make `fsci-integrate` (BDF/Radau) a dev-only oracle for `fchem-process`, with planted defect `PD-143` requiring a runtime dependency on `fsci-integrate` to fail.
   - Yet: (a) §44.2 row 28 (L8621) omits `19 (dev)` in its `FD` column; (b) §41.4 DESIGN (L7828) restricts dev-only kind to `FD-15` alone — `FD-19` on `fchem-process` also needs dev-only kind confinement in `franken-stack.lock` so `check-stack-lock` mechanically enforces `PD-143`; (c) `BD-004` leaves `FD-19` **rev-less**, and §41.3 `FD-19` requires `Admission gate: G-SUB-01 per crate`, yet `BD-302` never mentions the pin-bump PR adding `fsci-integrate` to `tests/admission-smoke/` and pinning `FD-19` in `franken-stack.lock` — so a fresh agent working `BD-302` hits `check-stack-lock`'s "source on a rev-less row" refusal!
   - **Verified FACT (`frankenscipy@f16c708bc`):** `frankenscipy/Cargo.toml:28-29` declares `version = "0.5.2"` (vs "Observed 0.5.1" at §41.3 L7781) and `license = "MIT"`, while `frankenscipy/LICENSE:1` states `"MIT License (with OpenAI/Anthropic Rider)"` — a manifest-vs-`LICENSE` discrepancy that `check-licenses` (`BD-026`) and counsel (`OPEN-OWN-13`) must treat under the rider rather than plain MIT when `FD-19` is admitted. (`crates/fsci-integrate/Cargo.toml:31-36` depends on `fsci-opt`, `fsci-runtime`, `fsci-sparse`, `nalgebra = "0.35"`, optional `sha2` — zero `asupersync`.)
3. **Opening condition vs `BD-302` DAG mismatch, and missing `process` in `fchem-gym`'s M2 edge prose:**
   - §44.3 M2 row (L8651) and §54.11 `fchem-process` row (L10893) state that `fchem-process` opens on *"the bridge row open, a measured cure-trajectory card admitted, **and OPEN-DATA-40's search record** (ADR-040)"*.
   - Yet `BD-302` (L11710, which opens `fchem-process`) depends ONLY on `BD-143, BD-144, BD-300` — **not** on `BD-306` (`OPEN-DATA-40 search and the frozen G-RUNG-40 design`, L11714, which sits four rows below `BD-302`). Moving `BD-306` directly above `BD-302` and adding `BD-302 → BD-306` aligns the DAG with the stated opening condition (simulated over all 257 beads and all 6 branch projections: 0 cycles, 0 forward references, longest chains unchanged at 7/27/41/50, WP-40 already draws on WP-40, and under D-003 freeze `BD-306` stays live while `BD-302` stays gated via `BD-144` with zero dangling edges or orphans).
   - Also, §44.3 (L8644) and §56.6 (L11727) list `fchem-gym`'s M2 downward edges as `rung-meso, durability and io`, omitting `process` and contradicting §44.2 row 25 (`from M2 rung-meso, durability, io, process (ADR-040)`).
4. **Verified FACT upgrading §20A.3 `[U]`:** §20A.3 (L3620) marks `[U: an irreversible-channel option is inferred from the contract's "reversible-channel" wording]`. Verified directly in `frankensim@819d36bd96`: `ElementaryReactionV1::irreversible` exists at `crates/fs-thermochem/src/kinetics.rs:268` (documented at `crates/fs-thermochem/CONTRACT.md:3691`, disabling reverse progress and reverse derivatives), while `IdealGasKineticsV1::new` still binds every species to `IdealGasEquilibriumV1`'s NASA-9 bank.

**Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -3620,1 +3620,1 @@
-| K0 | The bridge, integer-order irreversible channels over `PseudoCondensed` species: forward rates and Jacobians only. The bridge refuses every thermodynamics-derived query for those species (affinity, equilibrium constant, adiabatic temperature rate), and a planted query fails (PD-144); heat comes from measured reaction heats [U: an irreversible-channel option is inferred from the contract's "reversible-channel" wording] | Route edits outside the box, for expressible mechanisms | On OPEN-OWN-40 (a) |
+| K0 | The bridge, integer-order irreversible channels over `PseudoCondensed` species: forward rates and Jacobians only. The bridge refuses every thermodynamics-derived query for those species (affinity, equilibrium constant, adiabatic temperature rate), and a planted query fails (PD-144); heat comes from measured reaction heats (FACT at FrankenSim `819d36bd96`: `ElementaryReactionV1::irreversible` exists at `crates/fs-thermochem/src/kinetics.rs:268`, `CONTRACT.md:3691`, disabling reverse progress and derivatives, while `IdealGasKineticsV1::new` still requires every species in the NASA-9 bank) | Route edits outside the box, for expressible mechanisms | On OPEN-OWN-40 (a) |
@@ -7781,1 +7781,1 @@
-| frankenscipy (FD-19) | Consume (`fchem-rung-md`, M3) + Oracle (dev: `fsci-integrate`, `fsci-special`, `fsci-opt`, `fsci-constants`; `fsci-integrate`'s BDF and Radau also as the dev-only oracle for `fchem-process`'s stiff integrator, never its runtime path, ADR-040) | Never `fsci-conformance`, its only member naming asupersync (B1 X-B1-7). Observed 0.5.1 | git rev | G-SUB-01 per crate | In-house kernels on `fs_math::det` |
+| frankenscipy (FD-19) | Consume (`fchem-rung-md`, M3) + Oracle (dev: `fsci-integrate`, `fsci-special`, `fsci-opt`, `fsci-constants`; `fsci-integrate`'s BDF and Radau also as the dev-only oracle for `fchem-process`'s stiff integrator, never its runtime path, ADR-040) | Never `fsci-conformance`, its only member naming asupersync (B1 X-B1-7). Observed 0.5.2 at `f16c708bc` (note: `Cargo.toml:29` declares `license = "MIT"` while `LICENSE:1` carries the OpenAI/Anthropic rider; `check-licenses` and OPEN-OWN-13 treat it under the rider) | git rev | G-SUB-01 per crate | In-house kernels on `fs_math::det` |
@@ -7806,1 +7806,1 @@
-| FD-02 | fs-evidence | A | in-repo | elements, polymer, claim, admit, packs, rungs, durability, protocol, arena, wire | M0 | C005 |
+| FD-02 | fs-evidence | A | in-repo | elements, polymer, claim, admit, packs, rungs, durability, process (from M2; ADR-040), protocol, arena, wire | M0 | C005 |
@@ -7827,2 +7827,3 @@
 "Confined to" lists the `fchem-*` crates that may name the row's crates as a **direct** dependency (normal, dev or
-build; FD-15's row allows the dev kind only). A crate that reaches them only through an allowed crate, such as
+build; FD-15's row, and FD-19's `fsci-integrate` entry for `fchem-process` (PD-143), allow the dev kind only). A crate
+that reaches them only through an allowed crate, such as
@@ -8621,1 +8621,1 @@
-| 28 | `fchem-process` | L3 | SRP `ProcessModel` family (§20A): 0-D cure, energy, gas, rheology, vitrification, cell-moment, solvent and capsule balances; local stiff integrator; process ledger; Cx-free. SR1b inputs arrive as `SlotClaim`s, so no edge to rung-network (ADR-040; R3X review, S01) | formulation, specimen, claim, thermo-bridge | 01, 02 | 6–12 | M2, after the bridge row, on its own data condition (ADR-040) | `J0-rise`; J-B film cure |
+| 28 | `fchem-process` | L3 | SRP `ProcessModel` family (§20A): 0-D cure, energy, gas, rheology, vitrification, cell-moment, solvent and capsule balances; local stiff integrator; process ledger; Cx-free. SR1b inputs arrive as `SlotClaim`s, so no edge to rung-network (ADR-040; R3X review, S01) | formulation, specimen, claim, thermo-bridge | 01, 02, 19 (dev) | 6–12 | M2, after the bridge row, on its own data condition (ADR-040) | `J0-rise`; J-B film cure |
@@ -8644,1 +8644,1 @@
-downward in L: this is how `fchem-gym`, the composition root, wires `rung-meso`, `durability` and `io` at M2 and
+downward in L: this is how `fchem-gym`, the composition root, wires `rung-meso`, `durability`, `io` and `process` at M2 and
@@ -11710,5 +11710,5 @@
-| BD-302 | `fchem-process`: row, `CONTRACT.md`, 0-D cure and energy balances, local stiff integrator, ledger (ADR-040) | WP-40 | BD-143, BD-144, BD-300 | Row rule on the M2 row after the bridge (§56.0 rule 2); `CureTrajectory` cards evaluated inside their box, and outside it `FCHEM-RUNG-PROCESS-RATE-FORM`; unit tests per balance; GF-40 against the closed-form bilinear second order and Robertson at rtol 1e-8, both also checked against the fsci-integrate BDF and Radau dev oracle (CGO), with a planted runtime dependency on that oracle failing (PD-143; PD-60's rule); GF-41 as a property test over seeded random routes; GF-43; G-RUNG-41's element and energy arms, the planted double-counted PCM sink failing (PD-141); the bridge's `PseudoCondensed` guard and its planted thermodynamic query (PD-144) only if OPEN-OWN-40 rules (a); metamorphic: scaling every mass scales extents and heat and leaves T(t) unchanged; e2e: the J-B film-cure stage with JSON-lines logs per §56.0 |
+| BD-306 | OPEN-DATA-40 search and the frozen G-RUNG-40 design | WP-40 | BD-166, BD-154 | Eligibility reports (§34) on the Part VII process leads and a route-varied search, recorded by month 9; if a set exists, the pre-analysis plan (≥ 5 route clusters, route- and formulation-grouped splits, the formulation-only baseline, observables, CRPS losses, power) sealed before outcome access; if none, the shortfall and KILL-RUNG-40's `UNMEASURED-KILLED` date recorded |
+| BD-302 | `fchem-process`: row, `CONTRACT.md`, 0-D cure and energy balances, local stiff integrator, ledger (ADR-040) | WP-40 | BD-143, BD-144, BD-300, BD-306 | Row rule on the M2 row after the bridge and OPEN-DATA-40's search record (§56.0 rule 2, §44.3, §54.11); opens with the §41.6 pin-bump PR that pins FD-19 (`fsci-integrate` as dev-only for `fchem-process`) in `franken-stack.lock` and passes G-SUB-01 in `tests/admission-smoke/`; `CureTrajectory` cards evaluated inside their box, and outside it `FCHEM-RUNG-PROCESS-RATE-FORM`; unit tests per balance; GF-40 against the closed-form bilinear second order and Robertson at rtol 1e-8, both also checked against the fsci-integrate BDF and Radau dev oracle (CGO), with a planted runtime dependency on that oracle failing `check-stack-lock` (PD-143; PD-60's rule); GF-41 as a property test over seeded random routes; GF-43; G-RUNG-41's element and energy arms, the planted double-counted PCM sink failing (PD-141); the bridge's `PseudoCondensed` guard and its planted thermodynamic query (PD-144) only if OPEN-OWN-40 rules (a); metamorphic: scaling every mass scales extents and heat and leaves T(t) unchanged; e2e: the J-B film-cure stage with JSON-lines logs per §56.0 |
 | BD-303 | ... |
 | BD-304 | ... |
 | BD-305 | ... |
-| BD-306 | OPEN-DATA-40 search and the frozen G-RUNG-40 design | WP-40 | BD-166, BD-154 | Eligibility reports (§34) on the Part VII process leads and a route-varied search, recorded by month 9; if a set exists, the pre-analysis plan (≥ 5 route clusters, route- and formulation-grouped splits, the formulation-only baseline, observables, CRPS losses, power) sealed before outcome access; if none, the shortfall and KILL-RUNG-40's `UNMEASURED-KILLED` date recorded |
@@ -11727,1 +11727,1 @@
-opens it also adds `fchem-gym`'s downward edge to that crate (rung-meso, durability and io at M2, rung-md at M3;
+opens it also adds `fchem-gym`'s downward edge to that crate (rung-meso, durability, io and process at M2, rung-md at M3;
```

---

### `R4-agy_1-05` (High) — Missing R3X DAG edges and row-order defects in `BD-559`/`BD-560`, `BD-505`/`BD-402`, and `BD-303`

**Evidence & rationale (verified via Python graph parser and 6-branch projection simulator over §56):**

1. **`BD-559` (L11565) and `BD-560` (L11566) build inside `fchem-vv` beside `MeasurementModel`, without `BD-057`, `BD-453`, or `BD-075` as ancestors:**
   - `BD-559` (`Deps: BD-121, BD-045`) implements `BetweenSourceSpread`, `ModelResidual`, and `UnresolvedDiscrepancy` *"beside the §8.4 `MeasurementModel` in `fchem-vv`"*. `BD-560` (`Deps: BD-555, BD-559`) implements `TargetAudit` *"in `fchem-vv`"*.
   - Because `BD-121` depends only on `BD-052`, neither `BD-057` (`fchem-vv`: row, `CONTRACT.md`, L11440), `BD-453` (`MeasurementModel`, L11573), nor `BD-075` (G-WEDGE-00, L11467) is an ancestor of `BD-559` or `BD-560`! A fresh agent following §56 in order finds `BD-559` ready during M0 **before `fchem-vv` or `MeasurementModel` exists**.
   - `BD-453` currently sits at L11573 (below `BD-559` at L11565) and depends on `BD-045, BD-452, BD-126` (`BD-126` is at L11568, depending on `BD-075, BD-053`). Moving `BD-126` and `BD-453` directly above `BD-559` and adding `BD-559 → BD-057, BD-453` keeps §56 strictly topological, guarantees `fchem-vv`, `MeasurementModel`, and `BD-075` precede `BD-559`/`BD-560`, and updates §55.1 `WP-34` Draws-on (`+ WP-28`).
2. **`BD-505` (L11517) requires an e2e run on off-graph W7 probe `BD-402` (L11549), and lacks `BD-075`:**
   - `BD-505` (`Gate kinds and operating-characteristic envelopes`, M1, `Deps: BD-058, BD-059`) requires *"e2e: the CG2-61 harmonic-sampler envelope run in CI with JSON-lines per-seed logs"*.
   - The CG2-61 harmonic-sampler exists only in `BD-402` (L11549, inside off-graph `probes/w7-md-pilot/`), which is not an ancestor of `BD-505` and **cannot** be depended on by `fchem-vv` (`G-SUB-05` / ADR-016.8 forbids any crate from depending on a probe, and `BD-505` is on the critical path of `BD-101, BD-136, BD-147, BD-153, BD-159, BD-501`). Moreover, `BD-505` lacks `BD-075` (ready in M0 despite being an M1 bead), and `BD-402` lacks `BD-505` even though `BD-402` runs stochastic sampler arms under CGR-80.
   - Fix: add `BD-505 → BD-075`, have `BD-505`'s e2e run a self-contained synthetic harmonic-oscillator / Bernoulli-stream sampler fixture inside `fchem-vv` (testing the CGR-80 driver without touching `probes/w7-md-pilot/`), and add `BD-402 → BD-505` so the W7 pilot's CG2-61 arms actually run under `BD-505`'s OC-envelope driver (updating §55.1 `WP-15` Draws-on `+ WP-28`).
3. **`BD-303` (L11711) emits to `pcm_population::as_made_intact_fraction` without `BD-400` (`pcm_population`, L11686):**
   - `BD-303` (`Deps: BD-302, BD-145`) states *"the capsules' peak-temperature and mixing-energy exposure emitted to `pcm_population::as_made_intact_fraction` as a prior"*. `BD-400` (L11686) creates `fchem-rung-meso::pcm_population`. Without `BD-303 → BD-400`, `BD-303` can run before the consumer slot exists, failing `G-RUNG-09` (`BD-048`). Both `BD-303` and `BD-400` are in the D-003 gated set and neither is in WK0/WK1 gated sets, so adding `BD-303 → BD-400` preserves all 6 branch projections and §55.1 `WP-40` Draws-on.

**Simulated graph verification (all proposed edges across Findings 02, 04, and 05 combined):** `257/257` visited by Kahn's algorithm (0 cycles), `664` edges (`657 + 7`), `0` forward references, longest chains unchanged at `7 / 27 / 41 / 50`, all 6 branch projections (`ordinary`, `WK0`, `WK1`, `D3`, `D3+WK0`, `D3+WK1`) pass with `0` dangling edges, `0` orphans, and valid recorder ancestry, and only `WP-15` (`+WP-28`) and `WP-34` (`+WP-28`) change in §55.1.

**Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -11142,1 +11142,1 @@
-| WP-15 | Ladder | SR3 campaign lane: timing receipt, W7 pilot probe, the G-RUNG-15 all-atom timing case, K2 decision, `fchem-rung-md` (united-atom scope if BET-09 passed), per-slot admission | `probes/w7-md-pilot/`, `fchem-rung-md` | Week 1–M4 | OPEN-RUNG-17 ruling | G-RUNG-07, -15, -05, -06 (SR3); G-WEDGE-03 row 1 | WP-23, WP-24, WP-37 |
+| WP-15 | Ladder | SR3 campaign lane: timing receipt, W7 pilot probe, the G-RUNG-15 all-atom timing case, K2 decision, `fchem-rung-md` (united-atom scope if BET-09 passed), per-slot admission | `probes/w7-md-pilot/`, `fchem-rung-md` | Week 1–M4 | OPEN-RUNG-17 ruling | G-RUNG-07, -15, -05, -06 (SR3); G-WEDGE-03 row 1 | WP-23, WP-24, WP-28, WP-37 |
@@ -11161,1 +11161,1 @@
-| WP-34 | Data | Licence survey, PU-series and PCM-DOI searches, two-key curation, lineage audit, month-4 tripwire, MVC-0 | data lead; `licence-map.toml`; MVC-0 manifest | Week 1–M1 | none | G-DATA-03, -09, -14, -17, -18; G-VV-CG2-02 | WP-02, WP-03, WP-08 |
+| WP-34 | Data | Licence survey, PU-series and PCM-DOI searches, two-key curation, lineage audit, month-4 tripwire, MVC-0 | data lead; `licence-map.toml`; MVC-0 manifest | Week 1–M1 | none | G-DATA-03, -09, -14, -17, -18; G-VV-CG2-02 | WP-02, WP-03, WP-08, WP-28 |
@@ -11235,1 +11235,1 @@
-graph [U]) finds 257 beads (week 1: 17; M0: 72; M1: 94; M2 outline: 74) and 657 dependency edges. At R3 it found 193
+graph [U]) finds 257 beads (week 1: 17; M0: 72; M1: 94; M2 outline: 74) and 664 dependency edges (7 R4 wiring edges added: BD-010 → BD-005, BD-505 → BD-075, BD-402 → BD-505, BD-559 → BD-057 and BD-453, BD-302 → BD-306, BD-303 → BD-400; BD-126/BD-453 moved above BD-559 and BD-306 above BD-302; longest chains unchanged at 7, 27, 41, 50). At R3 it found 193
@@ -11517,1 +11517,1 @@
-| BD-505 | Gate kinds and operating-characteristic envelopes (G-VV-CGR-80; R3X review, EP-20) | WP-28 | BD-058, BD-059 | `GateKind` on every register gate (INV-VV-80) and the OC-envelope driver in `fchem-vv`; unit tests: the exact binomial acceptance counts (0.01 over 500 honest seeds accepts ≤ 11 failures; power 0.90 over 200 seeds accepts ≥ 170 detections); property test: an honest gate at exactly its registered rate fails its envelope with probability ≤ the registered gate error over random seeds; PD-185b (a stochastic gate written as "every honest run passes") refused at registration; `check-chem-claims` rule 7 refuses green on one seeded run; e2e: the CG2-61 harmonic-sampler envelope run in CI with JSON-lines per-seed logs |
+| BD-505 | Gate kinds and operating-characteristic envelopes (G-VV-CGR-80; R3X review, EP-20) | WP-28 | BD-075, BD-058, BD-059 | `GateKind` on every register gate (INV-VV-80) and the OC-envelope driver in `fchem-vv`; unit tests: the exact binomial acceptance counts (0.01 over 500 honest seeds accepts ≤ 11 failures; power 0.90 over 200 seeds accepts ≥ 170 detections); property test: an honest gate at exactly its registered rate fails its envelope with probability ≤ the registered gate error over random seeds; PD-185b (a stochastic gate written as "every honest run passes") refused at registration; `check-chem-claims` rule 7 refuses green on one seeded run; e2e: a self-contained synthetic harmonic-oscillator / Bernoulli-stream sampler fixture inside `fchem-vv` run through the OC-envelope driver in CI with JSON-lines per-seed logs (the W7 probe's CG2-61 harmonic-sampler arms consume this driver in BD-402) |
@@ -11549,1 +11549,1 @@
-| BD-402 | Ensemble-sampler arms for the W7 pilot (`probes/w7-md-pilot/`; §17.3; R3X review, S18) | WP-15 | BD-119 | Harmonic-oscillator and ideal-gas known-answer arms ... |
+| BD-402 | Ensemble-sampler arms for the W7 pilot (`probes/w7-md-pilot/`; §17.3; R3X review, S18) | WP-15 | BD-119, BD-505 | Harmonic-oscillator and ideal-gas known-answer arms judged under BD-505's CGR-80 operating-characteristic envelopes ... |
@@ -11564,10 +11564,10 @@
 | BD-124 | Month-4 tripwire | WP-34 | BD-121, BD-122, BD-073 | ... |
-| BD-559 | Separate uncertainty fields and the hierarchical pooling model (§34.7; R3X review, D13) | WP-34 | BD-121, BD-045 | `BetweenSourceSpread`, `ModelResidual` and `UnresolvedDiscrepancy` beside the §8.4 `MeasurementModel` in `fchem-vv`; ... |
+| BD-126 | Durability-card axes and σ_R lint | WP-08 | BD-075, BD-053 | ... |
+| BD-453 | Target-scoped `MeasurementModel` (`fchem-specimen`; §8.4; R3X review, EP-11) | WP-03 | BD-045, BD-452, BD-126 | ... |
+| BD-559 | Separate uncertainty fields and the hierarchical pooling model (§34.7; R3X review, D13) | WP-34 | BD-121, BD-045, BD-057, BD-453 | `BetweenSourceSpread`, `ModelResidual` and `UnresolvedDiscrepancy` beside the §8.4 `MeasurementModel` (BD-453) in `fchem-vv` (BD-057); ... |
 | BD-560 | Measurement-model audit of validation targets (§34.7; R3X review, D14) | WP-34 | BD-555, BD-559 | ... |
 | BD-125 | MVC-0 curation and seal | WP-34 | BD-124, BD-056, BD-039, BD-559, BD-560 | ... |
-| BD-126 | Durability-card axes and σ_R lint | WP-08 | BD-075, BD-053 | ... |
 | BD-557 | Transformation roles and role-based destinations (§36.8, §32.7 item 4; R3X review, D11) | WP-08 | BD-053, BD-045 | ... |
 | BD-127 | Destination-agnostic emitter | WP-09 | BD-075, BD-052 | ... |
 | BD-556 | Composite scientific object, downgraded views and the compatibility matrix (§32.11; R3X review, D03) | WP-09 | BD-127, BD-052, BD-557 | ... |
 | BD-128 | First analysis workflows | WP-36 | BD-088, BD-052, BD-557 | ... |
-| BD-453 | Target-scoped `MeasurementModel` (`fchem-specimen`; §8.4; R3X review, EP-11) | WP-03 | BD-045, BD-452, BD-126 | ... |
@@ -11711,1 +11711,1 @@
-| BD-303 | Gas, density, cell moments, open-cell closure and capsule exposure | WP-40 | BD-302, BD-145 | ... |
+| BD-303 | Gas, density, cell moments, open-cell closure and capsule exposure | WP-40 | BD-302, BD-145, BD-400 | ... |
```

---

### `R4-agy_1-06` (High) — `CONTRACT.md` heading collision (`§44.5` vs `§45.5`) and stale `§56.0` rule 2(c) breaking `check-contracts`, `check-substrate`, and `BD-604`

**Evidence & rationale:**

1. **Heading collision in `xtask check-contracts`:**
   - `§44.5` (L8726–8727) keeps FrankenSim's verbatim heading (`frankensim/xtask/src/main.rs:212-223`, `:217` `"## Determinism class"`): **`Determinism class (FrankenSim's heading, filled with the per-operation numerical and replay properties of §45.5)`**, and `BD-022` (L11372) enforces `"Ten FrankenSim headings plus the journey step served; a missing heading fails"`.
   - `§45.5` (L8854) explicitly **renames** that heading: `"(the \"Determinism class\" heading becomes \"Numerical and replay properties\")"`, and Appendix A (L11892) repeats `"Numerical and replay properties"`.
   - A fresh agent implementing `BD-022` (`check-contracts`) and `BD-604` (`check-contracts reads them`) receives two mutually exclusive required heading strings; if `BD-022` checks FrankenSim's `## Determinism class` and crate authors follow §45.5, every crate fails CI. Keeping FrankenSim's `## Determinism class` heading verbatim (populated with §45.5's five-property per-operation table) preserves UA-20 graduation parity with `frankensim/xtask/src/main.rs:217`.
2. **Stale `§56.0` rule 2(c) (L11206):** still states `"(c) #![deny(unsafe_code)], its determinism class and its loc_budget.toml row exist"`. That contradicts both:
   - `§44.5` (L8730–8733, R3X Consistency Correction 3): **`#![forbid(unsafe_code)]`** at every first-party crate root, with `#![deny(unsafe_code)]` allowed only with a documented pinned-dependency macro exception in `CONTRACT.md`'s "Unsafe boundary" section.
   - `§45.5` (L8853) and `BD-604` (L11446, R3X AR10): per-operation five-property declarations — **`BD-604` explicitly rejects a crate-level single determinism class** (`"a crate-level single class is rejected by the CG5-01 map"`).

**Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -8853,3 +8853,3 @@
 **DESIGN (R3X review, AR10, AR25).** Every operation and mode declares a product of five properties in its crate's
-`CONTRACT.md` (the "Determinism class" heading becomes "Numerical and replay properties"). Each property composes by
-its own conservative rule.
+`CONTRACT.md` under FrankenSim's `## Determinism class` heading (§44.5, kept verbatim for graduation compatibility with
+`frankensim/xtask/src/main.rs:217`). Each property composes by its own conservative rule.
@@ -11205,2 +11205,3 @@
-   `check-contracts`; (c) `#![deny(unsafe_code)]`, its determinism class and its `loc_budget.toml` row exist; (d) the
+   `check-contracts`; (c) `#![forbid(unsafe_code)]` (or `#![deny(unsafe_code)]` only with a documented pinned-dependency
+   macro exception in `CONTRACT.md`, §44.5), its per-operation §45.5 numerical and replay properties under `## Determinism class` (BD-604) and its `loc_budget.toml` row exist; (d) the
@@ -11372,1 +11372,1 @@
-| BD-022 | `CONTRACT.md` template, `check-contracts`, `check-layers` | WP-27 | BD-017, BD-018 | Ten FrankenSim headings plus the journey step served; a missing heading fails; a cut below 80 % without moved text fails (CGR-07); an upward layer edge fails |
+| BD-022 | `CONTRACT.md` template, `check-contracts`, `check-layers` | WP-27 | BD-017, BD-018 | Ten FrankenSim headings verbatim (`frankensim/xtask/src/main.rs:212-223`, with `## Determinism class` hosting §45.5's per-operation numerical and replay properties, §44.5) plus the journey step served; a missing heading fails; a cut below 80 % without moved text fails (CGR-07); an upward layer edge fails |
@@ -11446,1 +11446,1 @@
-| BD-604 | The numerical property product and bound provenance (§45.5; ADR-107; R3X review, AR10, AR25) | WP-28 | BD-032, BD-058 | The §45.5 property types live in `fchem-elements`' canonical-encoding module: numerical semantics, bound provenance, replay scope, stochastic estimand and portability. Each is declared per public operation in `CONTRACT.md`, and `check-contracts` reads them. ... |
+| BD-604 | The numerical property product and bound provenance (§45.5; ADR-107; R3X review, AR10, AR25) | WP-28 | BD-032, BD-058 | The §45.5 property types live in `fchem-elements`' canonical-encoding module: numerical semantics, bound provenance, replay scope, stochastic estimand and portability. Each is declared per public operation in `CONTRACT.md` under FrankenSim's `## Determinism class` heading (§44.5), and `check-contracts` reads them. ... |
@@ -11892,1 +11892,1 @@
-| **Determinism class** | The declared reproducibility scope of a result; the weakest owner wins (§45). Since ADR-107 it is the replay-scope property of a crate's "Numerical and replay properties", declared separately from numerical semantics and bound provenance (§45.5). |
+| **Determinism class** | The declared reproducibility scope of a result; the weakest owner wins (§45). Since ADR-107 it is the replay-scope property inside the per-operation numerical and replay properties table carried under FrankenSim's `## Determinism class` heading, declared separately from numerical semantics and bound provenance (§44.5, §45.5). |
```

---

### `R4-agy_1-07` (High) — R3X ADR-118, ADR-110, and week-1 packet rules were not propagated into M0/M1 beads (`BD-001`, `BD-019`, `BD-021`, `BD-064`, `BD-068`, `BD-081`)

**Evidence & rationale:**

Four normative R3X updates in the body conflict directly with the §56 beads a fresh agent actually executes:
1. **`BD-021` (L11371) contradicts ADR-118 (`§44.4` L8702–8708, `G-SUB-07` L9974):** `BD-021` still states *"the ceiling admits only net-negative changes; a synthetic overrun blocks a merge"*, omitting ADR-118's `DEBT-nnn` escape hatch for correctness, security, and data-integrity fixes and measured maintenance telemetry (build time, test time, churn per crate). Implementing `BD-021` literally reintroduces the exact positive-LOC deadlock AR23 was created to remove.
2. **`BD-064` (L11454) and `BD-068` (L11458) contradict ADR-118 (`§44.4` L8692–8695, `G-SUB-06` L9973):** `BD-064` still specifies *"`crates_exercised` from trace spans"* and `BD-068` omits ADR-118's planted defect (*"a no-op public call that emits a span and feeds nothing must not satisfy coverage"*). Implementing `BD-064`/`BD-068` builds the exact span-only proxy ADR-118 forbade.
3. **`BD-019` (L11368), `BD-081` (L11482), and `G-SUB-106` (§50.1 L9988) drop workspace-presence scoping and the worker-pipe arm of ADR-110 (`§42.7` L8166–8175):**
   - `BD-019` (M0) states `check-runtime-identity` checks *"main, worker, the harness and, from BD-168, mcp"*. At `BD-019`, `workers/fsim-worker/` does not exist yet (created in `BD-078` at M1, or gated permanently on the G-WK-00 failure branch), and `main` has zero `asupersync` packages until `BD-029`. Without scoping to present workspaces (as §42.7 L8171–8173 specifies), `BD-019` fails at M0 and on KILL-WK-03.
   - `§42.7` (L8166–8168) defines `G-SUB-106` with **two** live IPC arms: MCP over the `fchemd` socket (`BD-168`) **and** the worker's `Hello`/`Describe` exchange over the actual FCHEMWK pipe. Yet `§50.1` `G-SUB-106` (L9988) and `BD-081` (L11482) omit the worker-pipe arm completely.
4. **`BD-001` (L11342) and `§54.1` row 1 (L10704) omit `OPEN-OWN-40…43` and `OPEN-OWN-100`:** `§53.2` (L10522, L10527–10530) explicitly adds all five R3X owner rulings to the week-1 packet (with `OPEN-OWN-100` due month 6 for `BD-608`). A fresh agent following `BD-001` (`OPEN-OWN-01…14`) would omit all five from the week-1 packet.

**Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -9988,1 +9988,1 @@
-| G-SUB-106† | Runtime identity per workspace and boundary compatibility (§42.7; ADR-110; R3X review, AR14) | `xtask`; `fchem-mcp` | Every CI run; the socket arm from M2 (BD-168) | Each workspace's single asupersync id equals its approved id in `registries/runtime-identity.toml`; a planted second id in one workspace fails, as does a `Cx`-typed item in any cross-workspace interface; the MCP adapter on its own approved id completes the `fchemd` socket protocol suite (versions, schemas, cancellation and errors) | CI log; socket suite | Block merge |
+| G-SUB-106† | Runtime identity per workspace and boundary compatibility (§42.7; ADR-110; R3X review, AR14) | `xtask`; `fchem-fsim-client` + worker; `fchem-mcp` | Every CI run; the pipe arm from M1 (BD-081); the socket arm from M2 (BD-168) | Each present workspace's single asupersync id equals its approved id in `registries/runtime-identity.toml`; a planted second id in one workspace fails, as does a `Cx`-typed item in any cross-workspace interface; the worker completes the `Hello`/`Describe` exchange through the actual FCHEMWK pipe (deferred under KILL-WK-03), and the MCP adapter on its own approved id completes the `fchemd` socket protocol suite (versions, schemas, cancellation and errors) | CI log; pipe and socket suites | Block merge |
@@ -10704,1 +10704,1 @@
-| 1 | Send the owner-ruling packet: OPEN-OWN-01…14 in meta §6 order, each with its fail-closed default, deadline and what each answer changes; OPEN-OWN-04 carries the D-001 arithmetic | OPEN-OWN-01…14; C152; ADR-018 | Packet hash and send date in the OPEN register (§53.2) | Nothing waits on the reply; defaults govern |
+| 1 | Send the owner-ruling packet: OPEN-OWN-01…14, -40…43 and -100 in meta §6 order (§53.2), each with its fail-closed default, deadline and what each answer changes; OPEN-OWN-04 carries the D-001 arithmetic | OPEN-OWN-01…14, -40…43, -100; C152; ADR-018 | Packet hash and send date in the OPEN register (§53.2) | Nothing waits on the reply; defaults govern |
@@ -11342,1 +11342,1 @@
-| BD-001 | Owner-ruling packet OPEN-OWN-01…14 sent | WP-37 | — | Packet in meta §6 order with each default, deadline, "what changes" column and the D-001 arithmetic committed; its BLAKE3 hash and send date in the OPEN register; every OPEN-OWN row cites it |
+| BD-001 | Owner-ruling packet OPEN-OWN-01…14, -40…43 and -100 sent | WP-37 | — | Packet in meta §6 order (§53.2) covering OPEN-OWN-01…14, -40…43 and -100 with each default, deadline, "what changes" column and the D-001 arithmetic committed; its BLAKE3 hash and send date in the OPEN register; every OPEN-OWN row cites it |
@@ -11368,1 +11368,1 @@
-| BD-019 | `xtask check-substrate` | WP-27 | BD-017, BD-006 | ... `check-runtime-identity` reads `registries/runtime-identity.toml`, with one approved id per workspace: main, worker, the harness and, from BD-168, mcp. It fails a workspace whose single id differs from its approved one and a `Cx`-typed item in a cross-workspace interface (G-SUB-02, G-SUB-106; ADR-110; R3X review, AR14) |
+| BD-019 | `xtask check-substrate` | WP-27 | BD-017, BD-006 | ... `check-runtime-identity` reads `registries/runtime-identity.toml`, with one approved id per workspace: the harness from BD-006, main (at most one until BD-029 adds `fchem-runtime`, exactly one after), worker once present from BD-078 (skipped when gated under KILL-WK-03) and mcp once present from BD-168. It fails any present workspace whose single id differs from its approved one and any `Cx`-typed item in a cross-workspace interface (G-SUB-02, G-SUB-106 static arm; ADR-110; R3X review, AR14) |
@@ -11371,1 +11371,1 @@
-| BD-021 | `xtask loc`, `loc_budget.toml`, `check-scope`, budget automation | WP-27 | BD-017 | Rows for all 28 crates (`fchem-process` included; the reserved `fchem-viz` gets a row only when OPEN-SUB-40 admits it) plus worker and MCP with slices by row; 80 % warns, 100 % needs `BUDGET-AMEND-nnn`, the ceiling admits only net-negative changes; a synthetic overrun blocks a merge; a smuggled module family fails `check-scope` (G-SUB-07) |
+| BD-021 | `xtask loc`, `loc_budget.toml`, `check-scope`, budget automation | WP-27 | BD-017 | Rows for all 28 crates (`fchem-process` included; the reserved `fchem-viz` gets a row only when OPEN-SUB-40 admits it) plus worker and MCP with slices by row; reports LOC beside build time, test time and churn per crate (§44.4); 80 % warns, 100 % needs `BUDGET-AMEND-nnn`, the ceiling admits deletions, test fixes, net-negative refactors and correctness, security or data-integrity fixes carrying a 30-day `DEBT-nnn` record (ADR-118; R3X review, AR23); a synthetic unapproved overrun blocks a merge while a `DEBT-nnn`-recorded correctness fix at the ceiling passes; a smuggled module family fails `check-scope` (G-SUB-07) |
@@ -11454,1 +11454,1 @@
-| BD-064 | `xtask journey` runner and the `fchem-vv` journey target | WP-31 | BD-018, BD-058, BD-029, BD-049 | ... `crates_exercised` from trace spans; `Absent` stages neither green nor red; INV-WEDGE-02 no-stub check fails a planted stub |
+| BD-064 | `xtask journey` runner and the `fchem-vv` journey target | WP-31 | BD-018, BD-058, BD-029, BD-049 | ... `crates_exercised` records only crates whose public operation output a stage consumes into a journey quantity or a recorded typed refusal, never a trace span alone (ADR-118, §44.4); `Absent` stages neither green nor red; INV-WEDGE-02 no-stub check fails a planted stub |
@@ -11458,1 +11458,1 @@
-| BD-068 | Journeys on every merge; the 14-day freeze; the crate census | WP-31 | BD-065, BD-066, BD-067, BD-027 | `check-journey-coverage` freezes a planted crate absent 14 days (G-SUB-06; KILL-WEDGE-10), and a planted crate that is linked but never called (present in `crates_linked`, absent from `crates_exercised`) is frozen too; receipts carry both sets; ... |
+| BD-068 | Journeys on every merge; the 14-day freeze; the crate census | WP-31 | BD-065, BD-066, BD-067, BD-027 | `check-journey-coverage` freezes a planted crate absent 14 days (G-SUB-06; KILL-WEDGE-10), a planted crate that is linked but never called (present in `crates_linked`, absent from `crates_exercised`), and a planted no-op public call that emits a span and feeds no journey quantity or recorded typed refusal (ADR-118, §44.4); receipts carry both sets; ... |
@@ -11482,1 +11482,1 @@
-| BD-081 | Sessions, batching, streaming, cancel → drain → finalize | WP-26 | BD-080, BD-079, BD-030, BD-183 | ... G-WK-100 over the process and lab replay transports (ADR-106; R3X review, AR09), including stale results refused `FCHEM-WK-SESSION-STALE`; e2e: `J0-touch` batch with a cancel, completed items kept. **KILL-WK-03 form:** ... |
+| BD-081 | Sessions, batching, streaming, cancel → drain → finalize | WP-26 | BD-080, BD-079, BD-030, BD-183 | ... G-WK-100 over the process and lab replay transports (ADR-106; R3X review, AR09), including stale results refused `FCHEM-WK-SESSION-STALE`; G-SUB-106's worker-pipe arm (`Hello` and `Describe` through the actual FCHEMWK pipe at both sides' declared schema versions, §42.7); e2e: `J0-touch` batch with a cancel, completed items kept. **KILL-WK-03 form:** with no worker, the same session, cancel and framing tests run against `fchem-wire` golden frames, every continuum request returns `FCHEM-WK-NOT-ADMITTED` (§43.4 fail-closed; R2 ruling), and G-SUB-106's live worker-pipe arm is listed deferred with BD-079 in the branch manifest; it runs only on BD-016's recorded G-WK-00 failure branch, which released its edge to BD-079 (R2 review) |
```

---

### `R4-agy_1-08` (Medium) — Unowned R3X registries (`registries/storage.toml`, `registries/trusted-boundary.toml`) and stale `§44.1` tree

**Evidence & rationale:**

Automated audit of every `registries/*.{toml,json}` path in `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` shows two R3X registries that are normatively required at runtime/CI yet created by **zero** beads in §56:
1. **`registries/storage.toml`** (§42.8 L8215 — sole mention in the entire plan): *"records the qualified filesystems, APFS on the macOS host and the Linux runners' filesystems, each with its G-SUB-104 receipt. On an unqualified store the writer refuses `FCHEM-SUB-STORE-UNQUALIFIED`"*. Neither `BD-084` (`ReceiptStore`, L11490) nor any other bead creates or reads `registries/storage.toml`!
2. **`registries/trusted-boundary.toml`** (§44.5 L8736 — sole mention in the entire plan): explicitly lists the trusted boundary (`std`, asupersync closure, FrankenSim crates, transitive registry packages from G-SUB-10, and external OS tools `systemd-run`, `kill`, `git`, `dsr`). `BD-606` (L11481) explicitly asserts *"`systemd-run --scope` (or the delegated filesystem interface) is the only external tool, and it is listed in the trusted boundary"*, yet no bead (`BD-019`, `BD-026`, `BD-606`) creates or verifies `registries/trusted-boundary.toml`.
3. **`§44.1` `registries/` tree (L8571–8572):** still lists only the R2 registries (`schedule.toml, loc_budget.toml, licences.toml, lifts.toml, fchem-enumeration-ratchet.json, capability-maturity.json`), omitting every R3X registry (`runtime-identity.toml`, `host-classes.toml`, `storage.toml`, `trusted-boundary.toml`, `permission_policy.toml`, `pack-compat.toml`, `capacity.toml`) as well as `plan/spec/` (`BD-600`).

**Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -8571,2 +8571,5 @@
-├── registries/                 schedule.toml, loc_budget.toml, licences.toml, lifts.toml (empty),
-│                               fchem-enumeration-ratchet.json, capability-maturity.json
+├── plan/spec/                  typed plan specification for xtask plan check/render/schedule (BD-600; ADR-117)
+├── registries/                 schedule.toml, loc_budget.toml, licences.toml, trusted-boundary.toml,
+│                               runtime-identity.toml, host-classes.toml, storage.toml, permission_policy.toml,
+│                               pack-compat.toml, capacity.toml, lifts.toml (empty),
+│                               fchem-enumeration-ratchet.json, capability-maturity.json
@@ -11376,1 +11376,1 @@
-| BD-026 | `xtask check-licenses` and the clean-room lint | WP-27 | BD-020 | ... an FFI or process link to an external chemistry tool outside `tests/oracles/` fails (G-SUB-10, G-SUB-11) |
+| BD-026 | `xtask check-licenses` and the clean-room lint | WP-27 | BD-020 | ... creates and checks `registries/trusted-boundary.toml` (§44.5: `std`, asupersync closure, FrankenSim crates, G-SUB-10 transitive registry packages and the declared OS tools `git`, `dsr`, `kill` and, from BD-606, `systemd-run`); an FFI or process link to an external chemistry tool outside `tests/oracles/`, or an undeclared external tool, fails (G-SUB-10, G-SUB-11) |
@@ -11481,1 +11481,1 @@
-| BD-606 | The execution boundary by host class (§46.6; ADR-100; R3X review, AR01) | WP-24 | BD-183, BD-602 | ... `systemd-run --scope` (or the delegated filesystem interface) is the only external tool, and it is listed in the trusted boundary. ... |
+| BD-606 | The execution boundary by host class (§46.6; ADR-100; R3X review, AR01) | WP-24 | BD-183, BD-602 | ... `systemd-run --scope` (or the delegated filesystem interface) is the only external tool, registered in `registries/trusted-boundary.toml` (BD-026; §44.5). ... |
@@ -11490,1 +11490,1 @@
-| BD-084 | Receipts-only `ReceiptStore` | WP-21 | BD-083 | ... G-SUB-104 fault injection after each persistence boundary, plus disk-full, short-write, permission and I/O errors, on APFS and on the rch workers' filesystem (OPEN-SUB-101), never only an in-memory fake; ... |
+| BD-084 | Receipts-only `ReceiptStore` | WP-21 | BD-083 | ... creates and enforces `registries/storage.toml` (§42.8: records each qualified filesystem with its G-SUB-104 receipt; an unqualified store refuses `FCHEM-SUB-STORE-UNQUALIFIED`); G-SUB-104 fault injection after each persistence boundary, plus disk-full, short-write, permission and I/O errors, on APFS and on the rch workers' filesystem (OPEN-SUB-101), never only an in-memory fake; ... |
```

---

## 4. Checked and Sound

Every item below was independently verified against the plan text, the R2→R3/R3X diff, and the real source code at the cited revisions and found sound:

1. **§56 Graph Integrity & All 6 Branch Projections (baseline):**
   - Parsed all 257 beads (`17` Week 1, `72` M0, `94` M1, `74` M2) and `657` edges directly from `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: zero duplicate IDs, zero dangling dependency targets, zero cycles (`257/257` visited by Kahn's algorithm), zero forward references (strict topological row order), and zero drift across all 41 rows of §55.1's `Draws on` column.
   - Verified all 6 branch projections (`ordinary`: 257 live; `G-WK-00 failure`: 252 live / 5 gated; `G-WK-01 miss`: 254 live / 3 gated; `D-003 freeze`: 228 live / 29 gated; `D-003 + WK0`: 225 live / 32 gated; `D-003 + WK1`: 227 live / 30 gated): every released edge is a real edge, no live bead depends on a gated bead, every live bead reaches `BD-180` and its phase exit, `BD-178` stays descended from `BD-143` on both composed branches, and every recorder (`BD-016`, `BD-082`, `BD-143`) is an ancestor of every bead whose edges or form its branch alters on both the ordinary and projected graphs.
   - Longest chains match §56.1 verbatim (`7`, `27`, `41`, `50`).
2. **FrankenSim Tier A / A\* / Tier B Manifests & APIs (`819d36bd96` and `HEAD` `1db0c116997d`):**
   - Verified `fs-material`, `fs-thermal`, `fs-system`, `fs-porous`, `fs-bo`, `fs-thermochem`, `fs-eproc`, `fs-package`, `fs-checker`, `fs-crosswalk`, `fs-govern`, `fs-rand`, and `fs-la` manifests are identical between `819d36bd96` and `HEAD` (`1db0c116997d`), with zero `fsqlite` edges in Tier B worker crates (`INV-WK-09` holds).
   - Verified R3's `BD-079` `fs-material` `visco` APIs (`GeneralizedMaxwell`, `LoweredModel`, `modulus_checked`, `ResolvedPronyReference::resolve`, `TemperatureShift`, `shift_lowered`, `shift_maxwell`, `StressControlledMaxwell`, `PronyReferenceCoupon`), `fs-thermal`'s `CrystallizationCaloric`/`CrystallizationLaw`/`CrystallizationMaterial`, `fs-system`'s `thermal_effusivity`/`effusivity_partition`, `fs-la/build.rs:300-352` salt/receipt enforcement, `fs-la/src/gemm.rs:65-101` constants, `fs-math/src/det.rs` vs `fs-ivl/src/lib.rs` bound provenance (ADR-107), and `xtask/src/matdb_pack.rs` (8,951 lines, unchanged at `HEAD`).
3. **Sibling Repositories & License Hashes:**
   - `asupersync@9c64d5d890`: version `0.7.0`, edition `2024`, `license = "LicenseRef-MIT-OpenAI-Anthropic-Rider"`, exports `Cx`, `Scope`, `LabRuntime`, `LabConfig`, `frankenlab` binary-only, `SendPermit::send` returning `Outcome<(), SendError<T>>`.
   - `franken_networkx` `LICENSE` SHA-256 `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509` verified identical at both `ab73033517` and `16d42659c9` (matching `asupersync` and `frankensim`).
   - `fastmcp_rust@83e918637`: `asupersync = { version = "=0.6.2" }` confirmed, validating ADR-110's per-workspace runtime-identity split (`BD-006`, `BD-019`, `BD-168`).
   - `franken_manim@81001ba65b`: confirmed 24 crates (`crates/fmn-*`, plus 2 spikes) and git-rev `asupersync` pin `a5d23e8d…`, validating ADR-042's offline-CLI default / isolated `adapters/viz/` option.
   - `franken_threed@49387e1bee`: confirmed `crates/f3d-runtime/Cargo.toml` pins `asupersync = "=0.5.0"`, validating §41.3 FD-35.
   - `doodlestein_self_releaser@e58169f330`: confirmed pure-Bash CLI (`src/*.sh`) with no `ci` subcommand, validating ADR-103's first-party `xtask dsr-qualify` + `xtask integrate` design (`BD-603`).
4. **R3X Architecture Foundations (`§42.8`, `§43.6`, `§46.6`–`§46.8`, `§47.6`–`§47.7`):**
   - Verified locally in Rust stdlib (`$(rustc --print sysroot)/lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs:1276-1297`) that `File::sync_all` (`fsync`) and `File::sync_data` (`datasync`) invoke `libc::fcntl(fd, libc::F_FULLFSYNC)` on `target_vendor = "apple"`, confirming ADR-104's std-only macOS durability claim.
   - Verified `BD-003` (`members = []`, `cargo metadata --no-deps`, `RAYON_NUM_THREADS = "8"`), `BD-004` (`franken-stack.lock` with all FD rows, FrankenSim shared rev, rev-less suite rows), `BD-006 → BD-005`, `BD-028/031 → BD-021`, `BD-129 → BD-100`, `BD-132 → BD-082`, `BD-178 → BD-143`, `BD-602`/`BD-606`/`BD-607`/`BD-608`/`BD-609`/`BD-600`/`BD-601`/`BD-603`/`BD-610` wire cleanly into M0/M1 exits with valid producer ancestry.
   - Note (cosmetic, non-blocking): §54.16 numbered list at L11035–11057 orders items `1, 2, 4, 3`.
