RESULT_STATUS: MATERIAL_INCREMENT

# P01-SD-fsim-buildability — Systems / Dependency (with focused execution)

Run 20261127T185330Z. Executed 2026-11-27 19:04–20:00 UTC. All repos treated read-only; frankensim
`Cargo.lock` sha256 `fc6eb643…6582502` identical before and after every run. Scratch only under
`/Volumes/SANDISK_SSD/fchem-mor-p01-*` ($BUILD_SSD).

## WHAT I CHECKED

Revisions observed (local checkouts):

| Repo | HEAD | Version | Working tree |
|---|---|---|---|
| frankensim | `6383b27a` (= MOR_CASE pin) | 0.0.1 | 190 dirty entries incl. `Cargo.lock` and 9 crate manifests (another agent is editing concurrently) |
| asupersync | `f7ef0be3` | 0.7.0 | clean |
| frankensqlite | `891d6419` (constellation.lock says `d5c68ea3`) | 0.5.1; `Cargo.toml:216` `asupersync = { version = "0.7.0", default-features = false }` (crates.io) | 2 untracked |
| frankenscipy | `67351c89` | 0.5.1 (constellation.lock says 0.4.0 @ `44c93c16`) | 3 untracked |
| frankentorch / franken_networkx / franken_numpy | `ad57e72b` / `16d42659` / `5298f1e3` | 0.1.0 / 0.4.1 / 0.6.0 | — |

Static sources read: frankensim `Cargo.toml` (whole; no `[workspace.dependencies]` exists; `[workspace.package]`
186–193; `[patch.crates-io] asupersync = { path = "../asupersync" }` 200–201; `[workspace.lints]` 207–232;
`[profile.dev.package.fsqlite*] opt-level = 1` 240–298); `rust-toolchain.toml`; `.cargo/config.toml`
(`[env] FRANKENSIM_DEPGRAPH_SALT`, `[build] rustflags = ["-Z","threads=4"]`); `constellation.lock`; all eight target
`crates/*/Cargo.toml`; `fs-qty/src/lib.rs:14-21`; `fs-la/build.rs:290-349, 482-497, 225-262`; `fs-exec/src/cx.rs:579`;
fs-ledger / fs-matdb-store `src` greps for `asupersync`/`Cx`/`.await`; HEAD vs working-tree `Cargo.lock`;
`git log` for `Cargo.lock` and `crates/fs-porous/Cargo.toml`; franken_robotics `Cargo.toml:25-30`,
`.cargo/config.toml`, `Cargo.lock`, `rust-toolchain.toml` (independent outside-workspace precedent).

Executions (all bounded with `timeout -k`; exact exit codes):

| # | Where / command | Exit | Decisive output |
|---|---|---|---|
| X1 | frankensim: `cargo metadata --format-version 1 --frozen` | 101 | `cannot update the lock file …/frankensim/Cargo.lock because --frozen was passed` |
| X2 | scratch `consumer-narrow` (path deps → live `~/projects/frankensim/crates/{fs-qty,fs-evidence,fs-matdb,fs-thermochem}`, toolchain nightly-2026-07-06): `cargo tree -e normal,build --prefix depth --offline`; `cargo metadata --offline --filter-platform aarch64-apple-darwin` | 0 / 0 | `Locking 8 packages`; closure in P01-1 |
| X3 | scratch `consumer-wide` (narrow + fs-ledger, fs-matdb-store, fs-material, fs-porous): same two commands | 0 / 0 | `Locking 292 packages`; closure in P01-3 |
| X4 | `consumer-narrow`: `CARGO_TARGET_DIR=$BUILD_SSD/fchem-mor-p01-target timeout -k 10 900 cargo check` | 103 (rch) | `project … is outside canonical root /Users/jemanuel/projects` |
| X5 | same with `RCH_CANONICAL_PROJECT_ROOT=<scratch>` | 103 (rch) | `RCH-E413 … materialization dependency path policy violation: /Users/jemanuel/projects/frankensim/crates/fs-evidence` |
| X6 | frankensim: `CARGO_TARGET_DIR=… timeout -k 10 900 cargo check --locked -p fs-qty -p fs-evidence -p fs-matdb -p fs-thermochem` (rch → ovh-b) | 101 | `error: cannot update the lock file /data/projects/frankensim/Cargo.lock because --locked was passed` |
| X7 | `git archive 6383b27` → scratch, current siblings symlinked beside it: `cargo metadata --offline` | 101 | `failed to select a version for the requirement fsci-special = "=0.4.0"; candidate versions found which didn't match: 0.5.1 … required by package fs-math` |
| X8 | X7 tree + the 9 working-tree manifests + WT `Cargo.lock`: `cargo metadata --offline --locked` / without `--locked` | 101 / 0 | locked: lock needs update; unlocked: resolves, re-resolved lock 483 pkgs (WT lock 488) |
| X9 | `rch exec --base 6383b27 --clean-overlay --no-overlay -- cargo check -p <narrow>` | 103 (rch) | E413: clean overlay must bind every sibling: asupersync, frankentorch, frankenscipy, frankensqlite, franken_networkx, franken_numpy |
| X10 | `rch exec --base 6383b27 --clean-overlay --overlay-path <9 WT manifests> --dependency-base ../{asupersync,frankentorch,frankenscipy,frankensqlite,franken_networkx,franken_numpy}=<HEADs above> -- cargo check --keep-going -p fs-qty -p fs-evidence -p fs-matdb -p fs-thermochem -p fs-ledger -p fs-matdb-store -p fs-material -p fs-porous` (toolchain from rust-toolchain.toml = nightly-2026-07-06; rch job 30128051526304428, ovh-b) | **0** | `Finished dev profile … in 5m 34s`; 0 `error` lines; ~13k warnings, all but ~16 are `missing_docs`; 2.49 GB uploaded over 7 roots; 868.6 s wall |
| X11 | same overlay, `cargo +nightly-2026-08-31 check --keep-going -p <narrow 4>` (job 30128051526304459, hz4) | **0** | `Finished … in 7.49s`; fs-qty: `warning: feature(generic_const_exprs) is not supported with the next-generation trait solver … -Znext-solver=globally is currently enabled by default for testing … reverted the setting to -Znext-solver=coherence for this crate` |
| X12 | scratch `consumer-git-narrow` (`git = "file:///…/frankensim", rev = "6383b27…"`, scratch `CARGO_HOME`): `cargo tree` with libgit2 / with `CARGO_NET_GIT_FETCH_WITH_CLI=true` | 124 / 0 | first: libgit2 clone of the 812 MB repo exceeded 500 s (tooling, not structural); second: `Locking 8 packages`, same 8-crate closure |
| X13 | scratch `consumer-git-wide`, same git source: `cargo tree --offline` | 101 | `no matching package named fsqlite found; location searched: Git repository file:///…/frankensim?rev=6383b27…; required by package fs-ledger` |
| X14 | second `git archive 6383b27` with **no** sibling repos beside it; `consumer-narrow-nosib` path deps into it: `cargo tree --offline` | 0 | `Locking 8 packages` |
| X15 | `rch diagnose -- cargo check` | 0 | 4 workers excluded: `toolchain 'nightly-2026-07-06-x86_64-unknown-linux-gnu' is not installed` (hz3, omarchy, hz4, vmi1293453) |

Disclosed discard: an earlier X10-like run (no WT manifest overlay) was cut by the tool's 10-minute cap; its orphaned
remote job 30128051526304413 finished with exit 1 and no retrievable log. It is not used as evidence.

Not executed: a compile of the **consumer-side** wide set (X4/X5: rch refuses out-of-root scratch; AGENTS.md
forbids local compilation around the shim). Claims about consumer-only wide failures are therefore code-read
predictions with independent corroboration, marked as such.

## CANDIDATE CLAIMS

### P01-1 — observation: the narrow set's closure is eight FrankenSim crates and nothing else
- **Statement.** Path-depending on {fs-qty, fs-evidence, fs-matdb, fs-thermochem} from an outside workspace
  pulls exactly 8 packages: those four plus fs-blake3, fs-obs, fs-ivl and fs-math. There are zero registry, git or
  other-sibling crates, no asupersync, no build scripts and no proc-macros (normal and build edges, aarch64-apple-darwin).
  The same closure resolves (a) against the live working tree (X2), (b) against a HEAD archive with no sibling repos
  beside it (X14), and (c) as git dependencies pinned to rev 6383b27 (X12).
- **Scope.** frankensim HEAD 6383b27 and the 2026-11-27 working tree; normal and build deps only. Dev-deps of non-members
  are never resolved by Cargo.
- **Evidence.** X2, X12, X14; manifests: fs-qty→fs-blake3; fs-evidence→fs-blake3, fs-obs, fs-qty;
  fs-matdb→fs-blake3, fs-evidence, fs-ivl, fs-qty; fs-thermochem→fs-math, fs-matdb, fs-qty; fs-ivl→fs-evidence, fs-math.
- **Inference.** For the narrow set, MOR_CASE L1 ("building against FrankenSim as a Cargo dependency today means
  inheriting a dual asupersync link") does not hold. No asupersync version, `[patch]` or sibling layout is
  inherited. Only the toolchain (P01-2) is.
- **Assumptions.** Target aarch64-apple-darwin. No cfg-gated target deps exist in these 8 manifests (checked), so the
  result should carry to x86_64.
- **Alternative/defeater check.** Could hidden coupling arrive through `[lints]`/`[workspace.package]` inheritance or
  through frankensim's root `[patch]` pointing at a missing `../asupersync`? Tested by X14 (no siblings present):
  it resolves. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK.
- **Reversal condition.** Any future frankensim commit adding a normal edge from one of the 8 crates into
  fs-exec, a sibling path, or a registry crate. Detectable mechanically by `cargo tree -e normal,build` on the pinned rev.
- **Materiality.** High: it decides whether the L1 foundation can be consumed directly.
- **Uncertainty.** Low for graph facts. The closure is version-specific and was checked at one rev plus one working-tree state.

### P01-2 — observation and causal: both sets require nightly via fs-qty; two specific nightlies work, with a drift signal
- **Statement.** `fs-qty/src/lib.rs:20` declares `#![feature(generic_const_exprs)]` unconditionally, with
  `#![allow(incomplete_features)]`. It is the only crate-level `#![feature]` among `crates/*/src/lib.rs`, and fs-qty
  sits at the root of both closures, so no consumer of either set can build on stable. The narrow four checked with
  exit 0 on **nightly-2026-07-06** (X10) and **nightly-2026-08-31** (X11). On 2026-08-31 rustc warns that
  `generic_const_exprs` "is not supported with the next-generation trait solver", which is "enabled by default for
  testing", and falls back to the stable solver for fs-qty only.
- **Scope.** HEAD 6383b27 sources (identical to the working tree for all 8 narrow crates' non-test code: only
  `fs-math/Cargo.toml` dev-deps and a `fs-thermochem` test file differ).
- **Evidence.** fs-qty/src/lib.rs:14-21; X10; X11 log line 132-141. Also robotics `rust-toolchain.toml` pins
  nightly-2026-08-31 and its `frob-core/Cargo.toml:17` path-depends on fs-qty.
- **Inference.** FrankenChemistry need not use frankensim's exact pin. A different nightly works today, so the coupling
  is "a nightly that still accepts generic_const_exprs under a solver fallback," not lockstep. The fallback note
  suggests that window may close on a later nightly. Stable is excluded by the `#![feature]` gate (language rule, error
  E0554; not executed).
- **Alternative/defeater check.** Did X11 really run on 2026-08-31? Yes: the rch log records
  `Executing command remotely: cargo +nightly-2026-08-31 check …`. Is the second nightly only a cache artifact? No:
  it was a fresh clean-overlay root.
- **Reversal condition.** A future nightly erroring on fs-qty (the window closes), or fs-qty landing the
  macro-generated fallback its lib.rs:16-18 describes (the nightly requirement disappears).
- **Materiality.** High: it sets FrankenChemistry's toolchain posture.
- **Uncertainty.** Medium on the future window. Only two nightlies were sampled.

### P01-3 — observation: the wide set's closure, and the duplicate asupersync without a root patch
- **Statement.** With the four wide-only crates added, the outside-workspace closure is 252 packages: 45 FrankenSim
  crates, 5 asupersync-repo path packages (asupersync, asupersync-macros, franken-kernel, franken-decision and
  franken-evidence, all 0.7.0), 20 frankensqlite path packages (fsqlite* 0.5.1) and 182 registry packages. It
  includes 36 build scripts (one is fs-la) and 12 proc-macros. **asupersync 0.7.0 resolves twice**: once as the path
  checkout `/Users/jemanuel/projects/asupersync` (edges from fs-exec and fs-fft) and once from crates.io (edges
  from fsqlite, fsqlite-core, -mvcc, -pager, -types, -vdbe, -vfs and -wal). franken-kernel, franken-decision and
  franken-evidence 0.7.0 are likewise duplicated.
- **Per-crate attribution (X3 metadata).**
  - fs-ledger alone (217 packages) brings both asupersync copies.
  - fs-matdb-store (249) brings both copies plus fs-la.
  - fs-material (186) and fs-porous (181) bring only the path asupersync plus fs-la; neither pulls fsqlite.
- **Cause.** Frankensim's crates name asupersync by path, while frankensqlite names it by crates.io version.
  frankensim's `[patch.crates-io]` (Cargo.toml:200-201) merges the two only when frankensim is the root, because
  Cargo ignores `[patch]` in non-root manifests. This is independently corroborated: franken_robotics `Cargo.toml:25-30`
  repeats the patch, noting "Cargo does not propagate `[patch]` tables from path dependencies", and its `Cargo.lock`
  holds one asupersync 0.7.0.
- **Inference.** A consumer that includes fs-ledger or fs-matdb-store must copy
  `[patch.crates-io] asupersync = { path = "../asupersync" }` into its own root to keep one runtime identity.
  - fs-ledger/fs-matdb-store never name asupersync or `.await`, and `fs_exec::Cx` is fs-exec's own struct
    (fs-exec/src/cx.rs:579). So without the patch the likely result is a **silent second asupersync compiled and
    linked**, not a type error. HYPOTHESIS: the consumer-side compile was not executed (X4/X5).
  - That is the exact state frankensim's patch comment calls "a silent second runtime identity".
- **Alternative/defeater check.** Could crates.io asupersync 0.7.0 be deduplicated with the path copy because the
  versions match? No: Cargo identifies packages by source, and the metadata lists them as two package ids.
- **Reversal condition.** frankensqlite switching to a path dep, or both resolving to one registry source.
- **Materiality.** High for any plan that consumes the FrankenSQLite-backed crates (ledger, matdb-store).
- **Uncertainty.** Low for the graph; medium for the "compiles but double-links" consequence.

### P01-4 — causal (code-read, corroborated; not executed consumer-side): fs-la's build script fails closed outside frankensim's config
- **Statement.** `fs-la/build.rs:304-349` panics ("GEMM build identity requires dependency-graph evidence (bead fz2.6)
  … or build inside the workspace whose .cargo/config.toml supplies the explicit FRANKENSIM_DEPGRAPH_SALT") unless
  `FRANKENSIM_DEPGRAPH_SALT` or `FRANKENSIM_DEPGRAPH_RECEIPT` is set. The salt is set only by
  `frankensim/.cargo/config.toml [env]`, which Cargo reads from the invoking directory's ancestors and `CARGO_HOME`,
  never from a dependency's repo.
- **Layout coupling.** build.rs:482-497 also sets `workspace_root = CARGO_MANIFEST_DIR/../..` and requires
  `<frankensim>/constellation.lock` and the sibling `<frankensim>/../asupersync` source tree.
- **Scope.** fs-la is reached by fs-material, fs-porous and fs-matdb-store (P01-3), never by the narrow set.
- **Evidence.** Code lines above. Corroboration: franken_robotics `.cargo/config.toml` sets
  `FRANKENSIM_DEPGRAPH_SALT = "franken-robotics-dev-v1"`, and its `frob-core/build.rs` reads the same variables.
  In-repo, X10 passed, consistent with the salt being present there.
- **Inference.** A FrankenChemistry workspace consuming any of those three crates must provide its own salt, or a
  receipt minted by frankensim's xtask, and must keep the side-by-side `~/projects` layout. Prediction (not
  executed): without them, `cargo check` fails with `failed to run custom build command for fs-la`.
- **Alternative/defeater check.** Could the variable reach the build script another way? Only through the shell
  environment or the consumer's own config chain, both under FrankenChemistry's control. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK.
- **Reversal condition.** frankensim making the fail-closed path conditional on being inside its workspace.
- **Materiality.** Medium-high: it decides whether L3 crates can be consumed without extra configuration.
- **Uncertainty.** Low on the code path; the consumer execution itself is unverified.

### P01-5 — observation: workspace inheritance does not block outside use; profiles and config do not carry over
- **Statement.**
  - frankensim has no `[workspace.dependencies]`.
  - The inherited `[workspace.package]` fields and `[lints] workspace = true` resolve correctly from an outside
    workspace for path deps (X2 metadata: version 0.0.1, edition 2024, `license_file` `../../LICENSE`, non-members)
    and for git deps (X12).
  - What does **not** carry over: `[patch.crates-io]` (P01-3), `[profile.dev.package.fsqlite*] opt-level = 1` (profiles
    apply only at the root; robotics repeats them verbatim), and `.cargo/config.toml`, meaning the salt (P01-4) and
    `rustflags = ["-Z","threads=4"]` (speed only).
- **Inference.** Inheritance is not the blocker. The non-inherited root state is what a consumer must reproduce.
  Because path deps are not lint-capped, frankensim's `missing_docs = "warn"` output (~13k warnings across the wide
  set in X10; 931 in fs-thermochem alone) will appear in consumer builds of path deps (inference from Cargo's lint-cap
  rules; not executed consumer-side).
- **Alternative/defeater check.** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK. The `fs-g1-train` exclusion does not touch either set.
- **Materiality.** Medium. **Uncertainty.** Low.

### P01-6 — observation: git-rev pinning works for the narrow set only
- **Statement.** A `git = …, rev = 6383b27` dependency resolves the narrow set (X12) but cannot resolve the wide set
  (X13). frankensim crates reach sibling repos by relative path (fs-ledger → `../../../frankensqlite/…`), and Cargo
  looks up path deps inside a git source within that same repository, hence `no matching package named fsqlite found`.
  fs-la's `../asupersync` read (P01-4) would also miss in a git checkout (inference).
- **Inference.** The exact-git-rev posture franken_accounting uses (E032) is available to FrankenChemistry for the
  narrow L1 set. For the wide set, today, only path deps in a side-by-side `~/projects` layout work.
- **Alternative/defeater check.** Did `--offline` cause the failure? The missing package is looked up in the git
  source, not the registry, so it should not (bounded reasoning; not re-run online).
- **Reversal condition.** frankensim moving sibling references to git or registry form.
- **Materiality.** High: it bounds which postures are mechanically available. **Uncertainty.** Low.

### P01-7 — observation: frankensim's own in-repo build of even the narrow set is not reproducible from committed state today; an outside consumer avoids that
- **Statement.**
  1. HEAD 6383b27 cannot resolve against today's sibling checkouts. fs-math (in the narrow closure) has dev-dep
     `fsci-special = "=0.4.0"`, while frankenscipy is 0.5.1 (X7). Workspace resolution includes every member's
     dev-deps, so even `cargo check -p fs-qty` inside frankensim fails.
  2. HEAD's committed `Cargo.lock` has no entry for workspace members fs-porous and fs-multiphase. The lock was last
     touched at `d2a44387` (2026-11-22), before `0c0b7c32` (2026-11-26) added them.
  3. The uncommitted working-tree lock is also stale against the working-tree manifests and today's siblings (X1, X6,
     X8-locked).
  4. Only HEAD plus another agent's uncommitted manifest edits (widening `=0.4.0` to `>=0.4.0, <0.6.0`) plus today's
     siblings resolves, and then all 8 target crates check clean (X10).
- **Inference.** Inside frankensim, every crate is coupled to all six sibling checkouts at once (X9 lists them), and
  that coupling is currently drifting. A narrow outside consumer is structurally decoupled from it, because non-member
  dev-deps and the frankensim `[patch]` are never resolved (X14). This resolves MOR_CASE A1 for the narrow set
  ("buildable in isolation from a consumer workspace": resolution verified; code compiles in-repo on two nightlies).
- **Alternative/defeater check.** Is the X7 failure an `--offline` artifact? No: the requirement is a path package
  whose version is 0.5.1.
- **Reversal condition.** frankensim committing the widened pins and a refreshed lock.
- **Materiality.** High for the plan's "foundation-dependency" section. **Uncertainty.** Low.

### P01-8 — observation (refines MOR_CASE E011 / F6 / L1): the dual asupersync 0.6.2 + 0.7.0 is a stale uncommitted lockfile, not today's resolution
- **Statement.** The three locks disagree:

  | Lock | asupersync |
  |---|---|
  | HEAD `Cargo.lock` | a single path asupersync **0.6.2** |
  | Uncommitted working-tree lock (what E011 read) | **0.6.2 registry + 0.7.0 path**, plus franken-* 0.6.0 registry |
  | Fresh resolution of working-tree manifests against today's siblings (X8) | a **single 0.7.0 path** |

  The fresh resolution drops asupersync 0.6.2, franken-{decision,evidence,kernel} 0.6.0 and sysinfo 0.39.6
  (488 → 483 packages). The dual state arose while frankensqlite still required 0.6.x after the checkout moved to
  0.7.0. frankensqlite now requires 0.7.0, so frankensim's patch unifies them again.
- **constellation.lock.** It records asupersync 0.5.0 @ `7a0f2f55` and frankensqlite @ `d5c68ea3`, matching none of
  these. X10 passed with asupersync at `f7ef0be3`, so the build does not enforce constellation.lock; per the comment at
  `Cargo.toml:198-199`, only `xtask check-constellation` does.
- **Inference.** The "two asupersync versions" condition is a symptom of version skew across sibling checkouts that
  comes and goes, not a fixed property. For consumers it appears only as P01-3, and only when the root patch is omitted.
- **Materiality.** High: it corrects a load-bearing case-file limitation. **Uncertainty.** Low.

### P01-9 — observation: path deps into the shared working tree inherit other agents' uncommitted edits
- **Statement.** The wide consumer's closure contains fs-mms and fs-propcheck **only** because of an uncommitted edit
  to `fs-ports/Cargo.toml`. HEAD's fs-ports depends only on fs-exec, fs-iface and fs-qty. frankensim had 190 dirty
  entries during this run, including source edits in fs-ledger, fs-la, fs-ports, fs-solver and fs-sparse.
- **Inference.** A plain path dep on `~/projects/frankensim` builds whatever another agent has half-written at that
  moment. Rev-pinned consumption (git dep, narrow set) or rch `--clean-overlay --dependency-base ../frankensim=<REV>`
  (a session building franken_robotics was observed invoking exactly this, binding all seven roots) restores a
  defined source identity.
- **Materiality.** Medium-high (reproducibility, ledger provenance). **Uncertainty.** Low.

### P01-10 — observation: build-operations cost of consuming through frankensim's workspace
- **Statement.**
  - rch refuses consumers outside `/Users/jemanuel/projects` (X4, X5).
  - A clean-overlay build that touches frankensim's workspace must bind all six siblings, and uploaded 2.49 GB over
    7 roots per attempt (X9, X10: 868.6 s end-to-end for a 5m34s check).
  - Four fleet workers lacked nightly-2026-07-06 and were excluded (X15).
- **Inference.** Lockstep with frankensim's exact nightly shrinks the eligible fleet. Whether a FrankenChemistry
  consumer at `~/projects/franken_chemistry` that uses only the narrow set would also be asked by rch to bind all six
  siblings is not established (see Q1).
- **Materiality.** Medium. **Uncertainty.** Medium (fleet state is time-varying).

### P01-11 — design_option: consumption postures and their breakpoints (from P01-1…P01-10)
- **A. Narrow L1 set as exact git-rev deps.**
  - Inherits: a nightly (P01-2) and nothing else. No asupersync, no `[patch]`, no salt, no siblings; immune to
    working-tree drift and sibling skew.
  - Breakpoints: (i) frankensim adds a normal edge from the 8 into fs-exec or any sibling path, which breaks git
    resolution (P01-6); (ii) a nightly stops accepting `generic_const_exprs` (P01-2).
  - Gate: `cargo tree` closure equals the 8 crates at each rev bump.
- **B. Narrow set as path deps.** Same graph as A, but it tracks the live working tree (P01-9) and needs a freeze or
  clean-overlay discipline to get a defined source identity.
- **C. Adding fs-material and/or fs-porous (path only).**
  - Adds: the sibling asupersync checkout at `../asupersync`, FRANKENSIM_DEPGRAPH_SALT (P01-4), roughly 150–180
    registry crates (asupersync's crypto, async and serialization stack), and a side-by-side layout including
    `frankensim/constellation.lock`.
  - Does not need: `[patch]`, since there is no fsqlite.
- **D. Adding fs-ledger and/or fs-matdb-store (path only).**
  - Needs everything in C, plus a root `[patch.crates-io] asupersync` (P01-3), plus the `[profile.dev.package.fsqlite*]`
    overrides if debug performance matters.
  - Pulls 20 frankensqlite crates. Git pinning is impossible today (P01-6).
- None of these needs a fork. The C/D configuration burden is what franken_robotics already carries (patch, salt,
  profiles, its own nightly).
- **Reversal condition.** Any of the cited breakpoints firing.

### P01-12 — question
- **Q1.** Does the wide consumer actually `cargo check` once it carries the root patch and salt, and does rch admit a
  narrow-only consumer at `~/projects/franken_chemistry` without binding all six frankensim siblings? Cheapest
  resolution: once the owner approves creating the workspace, put a two-file probe crate under
  `~/projects/franken_chemistry` and run `cargo tree` and `cargo check` via rch (normal mode and
  `--clean-overlay --dependency-base ../frankensim=<rev>`). Not done here because of the write boundary.
- **Q2.** How long will nightlies keep accepting fs-qty's `generic_const_exprs` under the next-solver fallback? This
  needs either a periodic probe on newer nightlies or frankensim's stated macro fallback.

## NULL OR BLOCKED RESULT

Not a null. Partially blocked:
- **Blocked:** the consumer-side compile of either set (rch canonical-root policy plus the scratch location rule). For
  the narrow set this gap is small. Its closure has no build scripts, features, env reads or patches, and the same
  sources compiled in-repo on two nightlies (X10, X11).
- **Untested by execution (code-read plus independent corroboration):** the consumer-only wide-set failure modes (P01-3
  double-link, P01-4 salt panic).
