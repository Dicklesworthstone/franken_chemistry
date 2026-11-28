# B1 — Substrate and consumption (PQ-1)

| Field | Value |
|---|---|
| Pass | **B1**, pane cc_1, session `RS-20261127-how-should-frankenchemistry-be`, parent Q-001 (`bb-uqo`) |
| Pivotal question | PQ-1. How should FrankenChemistry build on asupersync, the franken suite and FrankenSim, given E010–E012 and the sibling precedents E030–E032? Settle the crate map (what lives here and what lives upstream), how the fs-material enumeration ratchet is honoured (E009, E028), how matdb is extended (species and molecules, polymers, formulations, kinetics beyond two-parameter Arrhenius, corpus ownership), and how a single asupersync `Cx` is reached. |
| Beads | H-B1-A `bb-9iz`, H-B1-B `bb-w2k`, H-B1-C `bb-iyg`, H-B1-D `bb-mpy`, H-B1-E `bb-c8i` (third alternative) |
| Inputs read | `intake/question_of_record.md`; `MOR_CASE.md` (E001–E046). FrankenSim: `Cargo.toml`, `Cargo.lock`, `constellation.lock`, `rust-toolchain.toml`, `enumeration-ratchet.json`, `AGENTS.md` §1 and the layer, contract and branch rules, `xtask/src/enumeration.rs`, `xtask/src/matdb_pack.rs` and `matdb_pack/{catalog,constitutive}.rs`, `crates/fs-matdb/{CONTRACT.md,src/lib.rs,src/cards.rs,src/query.rs}`, `crates/fs-matdb-store/{Cargo.toml,src/lib.rs,CONTRACT.md}`, `crates/fs-evidence/src/color.rs`, `crates/fs-qty/{src/lib.rs,src/chemistry.rs,CONTRACT.md}`, `crates/fs-thermochem/CONTRACT.md`, `crates/fs-material/{Cargo.toml,src/graph.rs}`, `crates/fs-{porous,multiphase,exec,fft,la,cli}` manifests and sources, `COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md` (§1, §11 KOD1), `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md` (status, §5.8, §5.10, ownership atlas), `docs/MATERIAL_DATA_EXPANSION_PLAN.md`, `docs/MATURITY_LEVELS.md`, `data/matdb/{seed-v1,kitchen-v1}`. Siblings: franken_mining plan §13.9–13.10, §27, App. F, `franken-stack.lock`, `registries/lifts.toml`, `Cargo.{toml,lock}`; franken_accounting `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md` (the path in the marching order, `…FOR_FRANKEN_ACCOUNTING.md`, does not exist) §2 and App. H, `Cargo.toml`, `franken-stack.lock`; franken_robotics plan §33, `franken-stack.lock`, `DEPENDENCY_ADMISSION.md`. Suite: asupersync `README.md`, `Cargo.toml`, `CHANGELOG.md` headings, `src/cx/cx.rs`, `franken_kernel/src/lib.rs`; root manifests and toolchain files of frankenscipy, frankentorch, frankenjax, franken_numpy, frankenpandas, franken_networkx, frankensqlite, frankensympy, frankengraphdb, frankensearch, fastmcp_rust, franken_lean. |
| Commits checked (`git -C <repo> log -1 --format=%h`) | frankensim `6383b27aa3`; asupersync `f7ef0be32`; franken_mining `5f6659c3`; franken_accounting `13469530`; franken_robotics `5cc48c94`; frankenscipy `67351c891`; frankentorch `ad57e72b`; frankenjax `fa93fb77`; franken_numpy `5298f1e3`; frankenpandas `2a7395a35`; franken_networkx `16d42659c`; frankensqlite `891d64197`; frankensympy `d0b505e8`; frankengraphdb `2be9e1312`; frankensearch `17bf5286`; fastmcp_rust `83e91863`; franken_lean `c01a838c8` |
| Label legend | **FACT**: verified and cited (path:line, or an execution X-B1-n below). **DESIGN**: proposed. **HYPOTHESIS**: testable, with the test named. **TARGET**: a measurable goal. **OPEN**: unresolved, always with a fail-closed default. **[U]**: literature not verified locally. **†**: the citation comes from a bounded sub-reader sweep and I did not reopen that line myself. Every untagged path:line was opened in this pass. |

---

## 0. Verdict table

| ID | Hypothesis (one line) | Verdict | Confidence | Role in final design |
|---|---|---|---|---|
| H-B1-A | Lift-only baseline: copy fs-* code with provenance and couple only through matdb-format packs (mining posture) | **DOWNGRADE** | low | **Fallback only**. Two of mining's four lift reasons do not apply to the L1 leaf: it links no asupersync and uses only in-repo paths (X-B1-2). Lifting it means about 202k lines (X-B1-5) and creates second copies of the evidence types. Lift stays as kill-criterion fallback K-B1-1 (fs-qty via its pre-designed macro fallback) and for tiny numerics only. Never for physics laws. |
| H-B1-B | Full path consumption of L1 **and** L3 (fs-material, fs-ledger, fs-matdb-store) behind one airlock crate in the main graph (robotics posture) | **DOWNGRADE** | low (now) / medium (after RECONV) | **Later posture for L3**, admitted only through gate G-B1-4 RECONV. Resolution works with the patch: one asupersync package id (X-B1-3). Without the patch there are two ids for the same version (X-B1-3). Against it today: fs-material had 1,370 commits in 30 days (X-B1-6), FrankenSim's lock is dirty and unresolvable under `--frozen` (X-B1-1), fs-la's build script needs a salt, there are 218 registry packages, and the robotics admission gates are all "not run". |
| H-B1-C | Upstream-first: chemistry rungs become new domain-general fs-* crates inside FrankenSim; franken_chemistry stays thin | **KILL** (as first-quarter posture) | — | **Graduation path only.** FrankenSim's accepted-work menu excludes new crates of this kind until the Component contract is frozen (`frankensim/AGENTS.md:262-265`). This program is read-only on FrankenSim. Domain-general pieces graduate later as upstream asks (§5.9). |
| H-B1-D | Closure-split mix: consume the asupersync-free L1 leaf by pinned path now, own chemistry in fchem-* crates, keep Cx-bearing L3 off the main graph until RECONV | **SURVIVE (amended)** | medium | **Core posture.** Amendments: (1) the leaf splits into stable vocabulary (fs-qty, fs-evidence, fs-matdb: 2, 0 and 11 commits in 30 days) and volatile fs-thermochem (211 commits), which sits behind a single bridge crate; (2) fs-matdb-store counts as L3, because it depends on fs-material (`fs-matdb-store/Cargo.toml:16`); (3) "pinned path" is enforced by a sibling-HEAD preflight, since a path dependency pins nothing by itself. |
| H-B1-E (`origin: third_alternative`) | Process airlock: FrankenSim L3 runs in a FrankenChemistry-owned worker binary in a separate Cargo workspace; the main graph links no Cx-bearing fs-* crate and couples through content-addressed artifacts | **SURVIVE (amended)** | medium | **The L3 lane until RECONV.** Amendments: the worker is persistent and takes batched requests; the boundary carries only existing FrankenSim codecs (FSMATPK, FSMODPK, the fs-evidence uncertainty codec) plus one fchem request envelope, never free JSON; gradients cross as arrays. Abandon it, and promote B early, if adjoint coupling across the boundary is needed at M3 (§4). |

**Net answer (DESIGN):**
- **Posture.** Choose per dependency closure, not per repository: Consume the vocabulary leaf; Own the chemistry; run L3 through a Worker; file Upstream asks for new pack families and for graduation. One runtime crate owns asupersync 0.7.0, patched once by path, and a CI check proves the main graph has a single `asupersync` package id.
- **Ratchet.** Zero edits to fs-material and fs-couple. Chemistry-derived continuum behaviour enters FrankenSim as **data**: parameters for existing laws, and constitutive-v1 cards. New `LawNode` implementations live in the worker workspace, where the ratchet does not reach (`xtask/src/enumeration.rs:32-35`).
- **matdb now.** Use existing families. A FrankenChemistry-owned structure registry is joined to packs through `MaterialStateId.chemistry`. Computed values are exported only as observation-free claims, which fs-matdb structurally bars from Validated (`fs-matdb/CONTRACT.md:122-124`).
- **matdb later.** Six upstream family asks, the first of which closes a laundering hole: `ObservationDataset.method` is a free `String` (`fs-matdb/src/lib.rs:785`).

---

## 1. Executions (X-B1-n)

All executions were read-only with respect to sibling repositories. Probe crates and their lockfiles live in the session scratchpad (`/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/148a5240-9f3f-440f-bc93-57124a106ff5/scratchpad/consumer-{l1,l3,l3p}`). No FrankenSim target directory was touched.

- **X-B1-1 — FrankenSim's working lock state.**
  - Command: `cargo tree -p fs-thermochem --frozen` in `frankensim/`.
  - Output: `error: cannot update the lock file …/frankensim/Cargo.lock because --frozen was passed`.
  - `git status --short Cargo.lock` shows `M Cargo.lock`, and `git diff --stat` shows 285 insertions and 89 deletions. The last commit touching the lock is `d2a4438708` (2026-11-22).
  - `Cargo.lock:117-120` holds asupersync `0.6.2` from the registry; `Cargo.lock:169-170` holds `0.7.0` by path. `constellation.lock` still says `0.5.0 @ 7a0f2f55`.
  - FACT: at the checked commit, FrankenSim's committed lock and its working tree disagree, and neither matches its constellation lock.
- **X-B1-2 — L1 leaf closure, out of tree.**
  - Setup: a scratch crate with path dependencies on `fs-qty`, `fs-evidence`, `fs-matdb` and `fs-thermochem`, on toolchain `nightly-2026-07-06`. Command: `cargo tree -e normal --offline`.
  - Output: "Locking 8 packages": fs-blake3, fs-evidence, fs-ivl, fs-matdb, fs-math, fs-obs, fs-qty and fs-thermochem.
  - **Zero registry packages, zero asupersync, zero fsqlite.** The manifests confirm only intra-repo `../fs-*` paths (`crates/fs-{qty,evidence,matdb,thermochem,ivl}/Cargo.toml` `[dependencies]`).
  - There is no `build.rs` in any of the eight crates.
  - The only nightly feature is `#![feature(generic_const_exprs)]` (`fs-qty/src/lib.rs:20`). Its documented fallback reads: "the fallback is macro-generated products over the alias set — the public API is designed so that swap is not a breaking change" (`fs-qty/src/lib.rs:14-18`).
- **X-B1-3 — L3 closure, with and without the patch.**
  - Setup: a scratch crate on `fs-material`, `fs-matdb-store`, `fs-ledger` and `fs-porous`.
  - **Unpatched:** 244 unique packages, and `Cargo.lock` holds **2** `asupersync` entries, both `0.7.0`. One is by path (`/Users/jemanuel/projects/asupersync`, from fs-exec and fs-fft); the other is `registry+…crates.io` (from fsqlite). Two package ids means two `Cx` types.
  - **Patched** (`[patch.crates-io] asupersync = { path = "/Users/jemanuel/projects/asupersync" }`): 240 packages and **1** asupersync entry, of which 218 packages come from the registry.
  - `cargo tree -i asupersync` shows fs-material reaching asupersync through **fs-fft**, so fs-material is not Cx-free even with its `component` feature off (`fs-material/Cargo.toml:44`; `fs-fft/Cargo.toml:48` `asupersync = { path = "../../../asupersync" }`).
- **X-B1-4 — Out-of-tree build attempt (blocked).**
  - Command: `CARGO_TARGET_DIR=/Volumes/SANDISK_SSD/fchem-brenner-target timeout -k 10 900 cargo check --offline` in `consumer-l1`.
  - rch refused: "project … is outside canonical root /Users/jemanuel/projects … refusing local fallback".
  - With `RCH_CANONICAL_PROJECT_ROOT` set to the scratchpad, it refused again with `RCH-E413`: "Path dependency topology policy failed … materialization dependency path policy violation: /Users/jemanuel/projects/frankensim/crates/fs-evidence".
  - A probe under `/Users/jemanuel/projects` would breach this pass's write rule, so **compile health is OPEN**. FACT (design-relevant): rch offloads a consumer only when the consumer and every path dependency sit under one canonical root. A FrankenChemistry workspace at `/Users/jemanuel/projects/franken_chemistry` with `../frankensim` path dependencies meets that topology.
- **X-B1-5 — Size of what would be lifted or compiled** (`find crates/<c>/src -name '*.rs' | xargs cat | wc -l`):

  | Crate | Lines |
  |---|---|
  | fs-qty | 8,950 |
  | fs-evidence | 37,120 |
  | fs-matdb | 14,678 |
  | fs-thermochem | 113,871 |
  | fs-blake3 | 7,304 |
  | fs-obs | 9,495 |
  | fs-ivl | 5,956 |
  | fs-math | 5,063 |
  | **L1 leaf total** | **≈202,437** |
  | fs-material | 633,693 (the ratchet file records 447,345, not gated) |
  | fs-exec | 33,870 |
  | fs-la | 22,942 |
  | fs-ledger | 39,440 |
  | fs-matdb-store | 2,001 |
  | fs-gas | 225,665 |
  | fs-tribo | 62,386 |

- **X-B1-6 — 30-day churn** (`git log --since=2026-10-28 -- crates/<c>`; commits / distinct days):

  | Crate | Commits / days |
  |---|---|
  | fs-qty | 2/2 |
  | fs-evidence | 0/0 |
  | fs-matdb | 11/6 |
  | fs-thermochem | 211/15 |
  | fs-blake3 | 0 |
  | fs-obs | 0 |
  | fs-ivl | 3/1 |
  | fs-math | 11/7 |
  | **fs-material** | **1,370/21** |
  | fs-matdb-store | 0 |

  Commits touching the `lib.rs` of fs-matdb, fs-evidence or fs-qty: 4.
- **X-B1-7 — Suite asupersync requirements and toolchains** (root or member manifests; reader sweep, partly re-verified):

  | Crate | Requirement | Verified here |
  |---|---|---|
  | frankenscipy | `0.7.0`, only in `fsci-conformance` | `frankenscipy/Cargo.toml:55`; `grep -l asupersync crates/*/Cargo.toml` → `fsci-conformance` only |
  | frankentorch | `0.7.0` | † |
  | franken_numpy | `=0.7.0` | † |
  | frankensqlite | `0.7.0`, bumped 2026-11-27 | † |
  | franken_networkx | `>=0.3.4, <0.8`, optional, behind `asupersync-integration` | `fnx-runtime/Cargo.toml:11,19` |
  | frankenpandas | `0.7.0`, optional in `fp-runtime` | † |
  | **fastmcp_rust** | **`=0.6.2`** | `fastmcp_rust/Cargo.toml:44`, with the comment at `:43`: "a Cx from one asupersync version is not a Cx of another" |
  | **frankensearch** | **`0.6.2`** | `frankensearch/Cargo.toml:72` |
  | **frankengraphdb** | **`=0.6.0`** at git rev `3d0151ae` | † |
  | **frankenjax** | **`0.5.0`**, optional (`fj-runtime`) | † |

  Toolchains: FrankenSim `nightly-2026-07-06` (`frankensim/rust-toolchain.toml`). asupersync and most suite repos use `nightly-2026-08-31`; frankensympy uses `-08-20` and fastmcp_rust `-08-25` (†). frankentorch documents a stable 1.95 CPU lane (`frankentorch/README.md:71-83`).
- **X-B1-8 — The suite already has graph and constants primitives a chemistry layer would otherwise rewrite.**
  - `franken_networkx/crates/fnx-algorithms/src/lib.rs` exports `pub fn is_isomorphic`, `pub fn cycle_basis` and `pub fn minimum_cycle_basis`.
  - `frankenscipy/crates/fsci-constants/src/*.rs:8`: "Matches `scipy.constants` — CODATA 2022 recommended values".
- **X-B1-9 — The fs-cli machine surface.**
  - `fs-cli/Cargo.toml:9`: "Stable command-line surface for FrankenSim project workflows".
  - Subcommands are domain-specific (`kitchen-*`, `cht`, `electrothermal`, `material-resolve` as a ledger stage). `--json` appears only in `cht_command.rs:50`.
  - FACT: there is no generic "evaluate this constitutive card under this protocol" robot command. A worker must therefore be FrankenChemistry-owned and link fs-material itself (H-B1-E); it cannot shell out to fs-cli.

---

## 2. Hypotheses (Phase 3: propose)

### H-B1-A — Lift-only baseline (`bb-9iz`, origin: proposed; status-quo baseline)
- **Claim.** Take FrankenSim code only by lifting files with provenance headers. Couple to FrankenSim only through matdb-format pack bundles. This is mining's posture (E030, E031).
- **Mechanism.** Lifted copies are re-owned as `fchem-*`, so asupersync, toolchain and build health never leak in. A lift registry with `{source, commit, sha256_at_lift, target, guard_test}` and `xtask check-lifts` catch drift (`franken_mining/…FRANKENMINING.md:6218-6225`†).
- **Falsifier.** Killed if mining's lift-only reasons do not hold for what FrankenChemistry needs, or if the lifted surface costs more to maintain than a pinned path dependency.
- **Expected evidence.** Closure, line count and churn of the L1 leaf, compared with mining's realized lifts (14 `[[lift]]` rows, `franken_mining/registries/lifts.toml:17-132`†).
- **Cheapest discriminating test.** X-B1-2 and X-B1-5.

### H-B1-B — Full path consumption behind one airlock (`bb-w2k`, origin: proposed)
- **Claim.** Consume FrankenSim crates as Cargo path dependencies at a pinned commit, including L3 physics. Confine them behind one airlock crate in the main graph (robotics ADR-SUITE-01, `franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md:22601-22602`).
- **Mechanism.** The root manifest repeats FrankenSim's `[patch.crates-io] asupersync`, its fsqlite profile overrides and the `FRANKENSIM_DEPGRAPH_SALT` build identity (`…ROBOTICS.md:22637-22645`). The workspace adopts FrankenSim's toolchain, and CI proves one asupersync package id.
- **Falsifier.** Killed if the patched closure still links two asupersync ids, if L3 churn stales any pin within a milestone, or if the closure cannot build out of tree.
- **Expected evidence.** X-B1-3, X-B1-6, the fs-la build script, and the robotics admission ledger.
- **Cheapest discriminating test.** X-B1-3.

### H-B1-C — Upstream-first (`bb-iyg`, origin: proposed)
- **Claim.** Molecular graph, force field, MD, group contribution, polymer network and formulation crates go into FrankenSim as domain-general `fs-*` crates, following the kitchen precedent (KOD1, `COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md:727`). franken_chemistry keeps only the gym, the corpus and the journeys.
- **Mechanism.** One home for the physics. Families and LawNodes land where the ConstitutiveGraph runs, and FrankenSim's gates (contracts, layers, maturity) apply directly.
- **Falsifier.** Killed for Q1 if FrankenSim's governance does not admit such crates now, or if this program cannot write to FrankenSim.
- **Cheapest discriminating test.** Read the `AGENTS.md` accepted-work menu and its branch rule.

### H-B1-D — Closure-split mix (`bb-mpy`, origin: proposed)
- **Claim.** Decide posture per dependency closure:
  - the asupersync-free L1 leaf is consumed by path at a pinned commit;
  - chemistry is owned in franken_chemistry as `fchem-*` crates with domain-general APIs and an upstream graduation contract;
  - anything whose closure carries asupersync or fsqlite (fs-material, fs-ledger, fs-matdb-store, fs-exec) is admitted to the main graph only after a reconvergence gate.
- **Mechanism.** Mining's reasons for lifting do not apply to the leaf. The expensive, churning, Cx-bearing L3 stays off the main graph.
- **Falsifier.** Killed if any of these hold:
  - the leaf pulls asupersync or registry crates;
  - the leaf churns like L3;
  - its toolchain conflicts with the suite;
  - chemistry needs fs-material types in process from M1.
- **Cheapest discriminating test.** X-B1-2 and X-B1-6.

### H-B1-E — Process airlock (`bb-c8i`, **origin: third_alternative**)
- **Claim.** This is neither consume-in-graph nor lift. FrankenChemistry builds a second, isolated Cargo workspace (`workers/fsim-worker/`) that links FrankenSim L3 by path, using FrankenSim's toolchain, patch and salt. The worker exposes a narrow artifact protocol: a pack hash plus a protocol spec go in, an evidence-bearing result pack comes out. The main workspace keeps exactly one asupersync `Cx` and its own pins.
- **Mechanism.** Process isolation removes type-identity coupling. `asupersync::Cx`, `fs_exec::Cx` and their `Budget` types never meet in one graph, and the main graph is not coupled to FrankenSim's toolchain. FrankenSim's **real** constitutive code still runs; nothing is copied.
- **Why it is outside the binary.** The obvious binary is consume or lift: either link FrankenSim's types or copy them. E links them in a process FrankenChemistry owns and shares only artifacts. Robotics names "a pinned FrankenSim worker process" only as its first **fallback** (`…ROBOTICS.md:22646-22647`). E makes it the primary L3 lane.
- **Falsifier.** Killed if gym inner loops need per-call L3 evaluation at a rate where round-trips dominate the budget, or if evidence cannot cross the boundary without losing its type.
- **Cheapest discriminating test.** X-B1-9 (does fs-cli already provide it? No). Then check whether content-addressed codecs exist for packs and evidence (FSMATPK and FSMODPK do; fs-evidence has `decode` for uncertainty, balance and action records, at `fs-evidence/src/uncertainty.rs:1896`, `balance.rs:1376` and `action.rs:673`).

---

## 3. Tests, refuter first (Phase 4)

### 3.1 H-B1-A (lift-only): attacked, DOWNGRADE

Refutation attempts, taking mining's four recorded reasons in turn (`franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6190-6197`):

1. **"it would link asupersync 0.6.0 beside the 0.5.0 of fgdb, FA and fastmcp …"**
   - FACT (X-B1-2): the L1 leaf links **no** asupersync. The reason is void for the leaf.
   - For L3 it is live but changed: X-B1-3 shows a *same-version, two-source* split (path 0.7.0 and registry 0.7.0) that a patch resolves.
2. **"frankensim needs `nightly-2026-07-06` for `generic_const_exprs`, against the suite's `nightly-2026-08-31`"**
   - FACT: still live for the leaf, through fs-qty (`fs-qty/src/lib.rs:20`).
   - Mitigation: fs-qty's own contract pre-designs a stable fallback (`:14-18`).
   - Lifting fs-qty would mean re-implementing that fallback ourselves: a fork of FrankenSim's units semantics, which hits loss function item 4 (duplication).
3. **"`cargo check --workspace --all-targets` exits 101 on 15 targets"**
   - OPEN for the leaf. X-B1-4 was blocked by rch topology policy. Workspace-wide failures do not imply leaf failures: the leaf has no `build.rs` and no external dependencies.
4. **"a git dependency hits out-of-repo `../../../asupersync` paths"**
   - FACT: the leaf's manifests use only `../fs-*` paths. The out-of-repo paths sit in fs-exec (`fs-exec/Cargo.toml:26`), fs-fft (`fs-fft/Cargo.toml:48`) and 32 other crates†.
   - Void for the leaf. Whether a git dependency on the leaf works, given workspace inheritance through FrankenSim's root manifest, is OPEN (§7).

Cost side (FACT, X-B1-5): lifting the leaf means about 202k lines, about 14 times mining's fourteen numerics files in scale. fs-thermochem alone is 114k lines with 211 commits in 30 days. A lift would go stale in weeks and need a drift bead per change.

Typed-evidence side: a lifted `Evidence<T>` or `PropertyClaim` is a **different type** from FrankenSim's. Claims could then cross only as packs. That is acceptable at the corpus boundary, but it breaks the "one vocabulary" property that makes FrankenChemistry an *extension* of FrankenSim (E002: "leverage and expand").

**Verdict: DOWNGRADE.** Lift remains:
- kill-criterion fallback K-B1-1, for fs-qty only, through its documented macro fallback;
- an option for leaf numerics under 2k lines with no FrankenSim-identity semantics.

Physics laws are **never** lifted: fs-material code runs in the worker instead (H-B1-E).

### 3.2 H-B1-B (full path consumption in the main graph): attacked, DOWNGRADE

Refutation attempts:
- **One `Cx`?** Unpatched, X-B1-3 has two asupersync package ids. Patched, it has one. FACT: the mechanism works at resolution level, so B is **not killed** on Cx grounds.
- **Build out of tree?**
  - fs-la's build script panics without `FRANKENSIM_DEPGRAPH_RECEIPT` or `FRANKENSIM_DEPGRAPH_SALT` (`fs-la/build.rs:30-33`: `panic!("{name} is required for GEMM build identity: {error}")`). fs-la is in fs-material's closure (X-B1-3 shows `fs-la` present).
  - A consumer must therefore set its own salt, as robotics plans (`…ROBOTICS.md:22664-22669`).
  - Compilation itself is OPEN (X-B1-4).
- **Pin stability?** FACT (X-B1-6): fs-material had 1,370 commits on 21 of 30 days. The robotics plan records `COMPONENT_CONTRACT_VERSION` 0 (`…ROBOTICS.md:22653`, citing `fs-ports/src/component.rs:52`). A pin on fs-material is stale within days. Every FrankenChemistry crate that names an fs-material type inherits that churn unless one airlock absorbs it.
- **Lock hygiene?** FACT (X-B1-1): FrankenSim's working lock is dirty and does not resolve under `--frozen`, and its constellation lock is two minors behind. FrankenSim's own preflight would refuse today (`…ROBOTICS.md:22655-22661`, citing FrankenSim `AGENTS.md`).
- **Supply chain?** FACT (X-B1-3): the patched L3 closure carries 218 registry packages (crypto, compression, crossbeam and others, via asupersync and fsqlite). The leaf carries 0.
- **Precedent maturity?** FACT: every robotics admission gate (`INT-TOOLCHAIN-01`, `INT-FSIM-01…18`, `INT-ASUP-01/02`) reads "not run" (`franken_robotics/DEPENDENCY_ADMISSION.md` status table). The precedent is a plan, not an observed success.

**Verdict: DOWNGRADE.** It is mechanically viable, so it is not killed. It becomes the target posture for L3 once G-B1-4 RECONV passes (§5.8). Before that, the cost of a wrong pin lands on every crate in the main graph, which is exactly loss function item 1.

### 3.3 H-B1-C (upstream-first): attacked, KILL as Q1 posture

Refutation attempts:
- **Governance.** FrankenSim's accepted work, until the Component contract is frozen at v1, is "compile repairs, Component implementations for existing physics owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws" (`frankensim/AGENTS.md:262-265`). A molecular-graph crate, a force-field crate or an MD integrator is none of these.
- **Process.** FrankenSim takes no non-main branches and no PRs from feature branches (`frankensim/AGENTS.md:188-194`†). This program is read-only on FrankenSim (question of record, Scope). The only channel is an *upstream ask* that FrankenSim maintainers implement.
- **Layer fit.** FrankenSim's L0–L6 stack is continuum-first (E004). The extension plan routes "viscoelasticity, damage …" into `fs-material` and `fs-solid` first (`COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:1037-1039`†), but the ratchet freezes fs-material (`enumeration-ratchet.json`; `xtask/src/enumeration.rs:198-207`† refusal). By FrankenSim's own rule "code wins over documents" (`frankensim/AGENTS.md:213-215`†), so the plan's routing is stale and upstream has no ready slot for polymer physics.
- **Precedent authorship.** The kitchen plan's two crates were written inside FrankenSim by its maintainers under KOD1. It is not a consumer precedent.

**Verdict: KILL** as the first-quarter posture. What survives is a **graduation path**: chemistry-adjacent but domain-general components can be offered upstream once they meet FrankenSim's crate checklist and have a demonstrated consumer (§5.9). Examples are cellular-solid scaling laws, network statistics, a reaction-source law node and sorption-aging closures.

### 3.4 H-B1-D (closure-split): attacked, SURVIVE (amended)

Refutation attempts:
- **Does the leaf pull asupersync or registry crates?** No. FACT (X-B1-2): 8 path packages, 0 registry.
- **Does the leaf churn like L3?** Partly.
  - FACT (X-B1-6): fs-qty, fs-evidence and fs-matdb together had 13 commits in 30 days, and only 4 touched their `lib.rs`.
  - **fs-thermochem had 211.** The leaf is therefore not uniformly stable.
  - *Amendment 1:* split the leaf into `V0` vocabulary (fs-qty, fs-evidence, fs-matdb with fs-blake3, fs-obs, fs-ivl, fs-math) and `V1` volatile thermochemistry (fs-thermochem). All fs-thermochem types are named in one bridge crate only, the robotics rule that "volatile FrankenSim types are named in one crate only" (`…ROBOTICS.md:22645`).
- **Is the sealed store L1?** No. FACT: `fs-matdb-store/Cargo.toml:16` depends on `fs-material`, and `fs-matdb-store/src/lib.rs:42` imports `fs_material::graph::{GraphError, LawRegistry}` for `discover`. It also depends on fsqlite with `async-api` (`:17`).
  - *Amendment 2:* the store is L3-class. The main graph queries packs **in memory** through fs-matdb L1 (`fs-matdb/src/query.rs:1729` `pub fn query`, `:1743` `query_typed`, `:506` `PropertyUsageReceipt`). It seals its corpus with its own digest, patterned on the store's (pack_id, content hash, kind) fold (`fs-matdb-store/src/lib.rs:1169-1191`†).
  - Upstream ask UA-7 (§5.9): feature-gate the store's fs-material edge.
- **Does the toolchain conflict?** OPEN.
  - fs-qty needs `generic_const_exprs` at some nightly. FrankenSim compiles asupersync 0.7.0 under `nightly-2026-07-06` inside its own closure (X-B1-3 path package), which is weak evidence that 0.7.0 builds there; X-B1-4 could not confirm it.
  - Suite crates pin `nightly-2026-08-31`. Whether fs-qty compiles on `-08-31`, or the suite crates on `-07-06`, is untested.
  - Fail-closed default: §5.6.
- **Are fs-material types needed in process from M1?** Not for the bottom-up rungs, which need units, evidence, matdb, elements, formula, graphs and numerics.
  - Continuum laws for the flagships are needed for virtual protocols: Prony/WLF viscoelasticity (`fs-material/src/visco.rs`†), the PCM phase (`phase.rs`†) and the coating film (`coating.rs`†).
  - They can be called in batch per protocol run, which is H-B1-E's lane.
  - D fails if B2 or B3 require per-step in-process coupling, such as MD-to-continuum concurrent multiscale. §4 makes that the abandonment observation.
- **Does "pinned path" pin anything?** FACT: a Cargo path dependency carries no revision.
  - *Amendment 3:* a preflight checks the sibling's `git rev-parse HEAD`, and a clean tree for the consumed crate directories, against `franken-stack.lock`. This mirrors FrankenSim's `xtask check-constellation` (`frankensim/Cargo.toml:199` comment).

**Verdict: SURVIVE (amended).** It becomes the core posture.

### 3.5 H-B1-E (process airlock, third alternative): attacked, SURVIVE (amended)

Refutation attempts:
- **Does FrankenSim already provide a generic worker?** No. FACT (X-B1-9). The worker is FrankenChemistry-owned code linking fs-material. It is a separate workspace under `franken_chemistry/workers/`, which meets the rch topology (X-B1-4).
- **Do process round-trips dominate?** A Fermi estimate (HYPOTHESIS, to be measured at M2):
  - A virtual DMA sweep of 30 frequencies × 20 temperatures is 600 evaluations of a Prony series with a WLF shift, which is microseconds of compute. One request per specimen-protocol makes the payload about 10 kB.
  - A gym round of 10³ candidates × 5 protocols is 5×10³ requests.
  - Per-request process spawn at about 20 ms costs about 100 s: unacceptable as an inner loop.
  - A persistent worker over a pipe at about 0.1–1 ms per message costs about 0.5–5 s, under 5% of any round that includes even one rung above group contribution.
  - *Amendment:* the worker is **persistent**, requests are **batched** per candidate set, and per-call spawn is forbidden.
- **Can evidence cross without losing its type?**
  - FACT: FSMATPK (`fs-matdb/src/pack.rs:38`†) and FSMODPK (`model_pack.rs:26`†) are content-addressed binary codecs that refuse trailing bytes.
  - FACT: fs-evidence has codecs for uncertainty, balance and action records (`uncertainty.rs:1896`, `balance.rs:1376`, `action.rs:673`), but **no general `Evidence<T>` codec** was found.
  - *Amendment:* the result is a **pack**, an FSMATPK of claims in which every computed claim has zero observations and carries `Provenance.artifact = hash(request)`, plus an uncertainty-codec sidecar. No free JSON. A general `Evidence<T>` codec is upstream ask UA-8, OPEN.
- **Does it conflict with gradients and adjoints?** ConstitutiveGraph has reverse-mode adjoint (E019). Design optimization over formulation parameters needs d(performance)/d(law parameters). Arrays of sensitivities can cross the boundary; *fine-grained* adjoint coupling across scales cannot cross cheaply. This is the abandonment observation in §4.

**Verdict: SURVIVE (amended)** as the L3 lane until RECONV. After RECONV, B absorbs E: the worker crate becomes the in-graph airlock with the same API.

---

## 4. Self-attack on the favoured design (D + E)

**Devil's advocate.**
1. *Two workspaces double build and CI cost and put a type wall exactly at the chemistry-to-continuum handoff, which is the core scientific value (B2).* A process wall invites stringly-typed blobs, and stringly-typed blobs are how computed values get laundered into "measured" ones.
2. *"Asupersync-free L1" is a snapshot.* One future commit adding `fs-exec` to fs-matdb or fs-evidence moves the leaf into L3, and the posture collapses into B overnight.
3. *Path dependencies tie FrankenChemistry to a sibling checkout layout* (`/Users/jemanuel/projects/{frankensim,asupersync,frankensqlite}`). That is not reproducible on a fresh machine without a bootstrap script, and FrankenSim's own lock is dirty today (X-B1-1).
4. *The toolchain pin of the main graph is hostage to fs-qty.* If fs-qty does not compile on the suite toolchain and the suite does not compile on `-07-06`, the main graph cannot hold both, and the design splits again.
5. *Owning chemistry in franken_chemistry duplicates FrankenSim's future.* If FrankenSim adds a polymer crate in 2027, ours is a fossil (loss function item 4).

**Replies, and the amendments they force.**
1. The boundary carries only existing FrankenSim codecs plus one fchem request envelope (DESIGN, §5.7, invariant I-4). The pack linter (G-B1-5) refuses any computed value encoded as an `ObservationDataset`. The type wall is drawn on purpose at the epistemic boundary between computed and measured.
2. G-B1-2 (drift) recomputes X-B1-2's closure at every pin bump. A new asupersync or registry package in the leaf **fails the bump** and opens a bead. The leaf stays pinned at the last clean commit until resolved.
3. `franken-stack.lock` records each sibling's rev. `xtask bootstrap-siblings` clones at those revs into the canonical root, and the preflight refuses dirty or off-pin siblings. This is FrankenSim's own constellation pattern, so no new mechanism is invented.
4. This is real. It is the first gate, G-B1-0 at M0. Fail-closed order (§5.6): the main graph uses FrankenSim's pin; suite crates that fail there are not admitted (subprocess or later); if fs-qty itself fails, K-B1-1 applies.
5. The graduation contract (§5.9) makes every domain-general `fchem-*` crate FrankenSim-shaped from day one: CONTRACT.md with FrankenSim's 10 headings, `#![deny(unsafe_code)]`, no external runtime dependencies, L1-only `fs-*` dependencies, oracle tests. Graduation is then a move, not a rewrite. Chemistry-specific crates (molecular graph, formula, periodic table) have no FrankenSim home in any plan (E026, E046), so they cannot fossilise against an upstream that does not exist.

**Observations that would make me abandon D + E and adopt B early:**
- **O-1.** B2 or B3 commits to *concurrent* multiscale coupling at M3 or earlier: per-time-step exchange between a molecular or mesoscale rung and an fs-material continuum law, such as MD-informed constitutive updates inside a continuum solve, or adjoint gradients flowing through both scales in one tape. The worker boundary would then sit inside the inner loop.
- **O-2.** The worker protocol needs more than about 12 request kinds by M4. A wide boundary means the airlock is the wrong shape.
- **O-3.** fs-material churn falls below about 50 commits per 30 days with `COMPONENT_CONTRACT_VERSION ≥ 1`. The reason for isolation is then gone, and RECONV should be run immediately.

**Observation that would make me abandon D for A:** the L1 leaf fails an out-of-tree build at two consecutive pins, or fs-qty's nightly feature regresses on every toolchain the suite uses (K-B1-1).

---

## 5. Recommended design

### 5.1 Posture by closure tier

| Tier | Members | Posture | Pin | Admission gate | Rationale |
|---|---|---|---|---|---|
| **V0 vocabulary leaf** | fs-qty, fs-evidence, fs-matdb (+ fs-blake3, fs-obs, fs-ivl, fs-math) | **Consume** by path in the main graph | `franken-stack.lock` rev of frankensim plus a content hash of each consumed `crates/<c>/` tree | G-B1-0 (builds out of tree), G-B1-2 (drift) | FACT: 0 registry packages and 0 asupersync (X-B1-2); 13 commits in 30 days (X-B1-6). It provides `Qty`, `SpeciesId`, `ElementalMatrix`, `Evidence<T>`, `Color`, `ValidityDomain`, `PropertyClaim`, pack codecs and in-memory `query`. |
| **V1 volatile thermo** | fs-thermochem | **Consume** by path, named only in `fchem-thermo-bridge` | same rev | G-B1-0, G-B1-2 with a tighter drift window | FACT: asupersync-free, but 211 commits in 30 days. Owns NASA-9, Peng–Robinson, NRTL/UNIQUAC, modified Arrhenius and Troe kinetics (`fs-thermochem/CONTRACT.md:3046-3066`), conservation. No duplication allowed. |
| **L3 physics and store** | fs-material, fs-matdb-store, fs-ledger, fs-porous, fs-multiphase, fs-gas (as needed) | **Worker** (H-B1-E) in `workers/fsim-worker/`, a separate Cargo workspace | same rev plus FrankenSim's toolchain, patch, fsqlite profiles and its own `FRANKENSIM_DEPGRAPH_SALT` | G-B1-3 (worker admission), then G-B1-4 RECONV to move in-graph | FACT: Cx-bearing (X-B1-3), very high churn (X-B1-6), salt-requiring build script, 218 registry packages |
| **Runtime** | asupersync 0.7.0 | **Consume**, exactly once, `[patch.crates-io]` by path | sibling rev in `franken-stack.lock` | G-B1-1 ONE-CX | Single `Cx` (§5.5) |
| **Suite numerics** | frankenscipy (`fsci-linalg`, `fsci-spatial`, `fsci-special`, `fsci-constants`, `fsci-integrate`, `fsci-opt`), franken_networkx (`fnx-classes`, `fnx-algorithms`, without `asupersync-integration`) | **Consume** by path or `=version`, default features off | rev plus version | G-B1-0 toolchain check per crate | FACT: only `fsci-conformance` and `fnx-runtime` (optional) touch asupersync (X-B1-7). CODATA 2022 and graph isomorphism are present (X-B1-8). |
| **Persistence** | frankensqlite (`fsqlite`) | **Consume**, M1+, for `fchem-ledger` | rev | G-B1-1 (it brings registry asupersync 0.7.0, unified by the patch, X-B1-3) | The Design Ledger schema is copied as a **Pattern** from fs-ledger (E023) until RECONV, so a later merge is a migration, not a redesign. |
| **ML** | frankentorch (CPU) | **Consume, [M] lane**, M6+ behind a gate | rev | G-B1-1 plus its own INT gate | asupersync `0.7.0` unifies. Its maturity (0.1.0, E035) is B2's question. |
| **Blocked today** | fastmcp_rust (`=0.6.2`), frankensearch (`0.6.2`), frankengraphdb (`=0.6.0` git), frankenjax `fj-runtime` (`0.5.0`) | **Subprocess** or not at all | — | Re-evaluated when the sibling bumps (UA-10) | FACT (X-B1-7): under Cargo semver, a 0.7.0 patch cannot satisfy `=0.6.2`, `^0.6.2`, `=0.6.0` or `^0.5.0`; linking them in-graph makes a second `Cx`. The MCP surface therefore ships as an out-of-process adapter (accounting Decision 9 fallback, `…FRANKENACCOUNTING.md:63`†). |
| **Never** | franken_kernel's `Cx`; fs-cli as a library | — | — | — | Not convertible to asupersync `Cx` (§5.5). fs-cli has no generic robot surface (X-B1-9). |

### 5.2 Crate map (DESIGN)

**Main workspace** `franken_chemistry/` (one `Cargo.lock`, one asupersync):

| Crate | Layer (FrankenSim-compatible) | Owns | Depends on | Notes |
|---|---|---|---|---|
| `fchem-elements` | L0/UTIL | Periodic table (Z, symbols, standard atomic weights with intervals, isotopes) as data with provenance | fs-qty, fs-evidence | Fills fs-qty's explicit no-claim: "Periodic-table lookup, chemical-formula parsing …" (`fs-qty/CONTRACT.md:292-296`†; `chemistry.rs:7-8`). Atomic-weight data source and licence: OPEN [U] (CIAAW/IUPAC). Fail-closed: refuse an element without a provenance row. |
| `fchem-formula` | L1 | Formula grammar → `fs_qty::ElementalMatrix` rows; charge; hydrate/adduct notation | fchem-elements, fs-qty | Emits `fs_qty::SpeciesId` labels, using the allowed charset of alphanumerics and `_+-.()[]`† ≤128 B†. Never parses inside FrankenSim types. |
| `fchem-molgraph` | L1 | Molecular graph, canonical labelling and a BLAKE3 identity hash, a SMILES subset reader/writer, ring perception, stereo flags | fchem-formula, franken_networkx (`fnx-classes`, `fnx-algorithms`), fs-blake3 | `minimum_cycle_basis` and `is_isomorphic` are consumed, not rewritten (X-B1-8). Chemistry-specific, so no upstream home. |
| `fchem-polymer` | L1 | Repeat unit (a graph with attachment points), molecular-weight distribution (Mn, Mw, Đ, distribution form), tacticity and sequence statistics, network topology (crosslink density, Mc, sol fraction) | fchem-molgraph, fs-qty, fs-evidence | The representation semantics are B4's. B1 fixes only the crate home. |
| `fchem-formulation` | L1 | Recipe over a mixture simplex (basis: mass, mole or volume; closure tolerance), component refs, process-route refs (cure schedule, foaming) | fchem-polymer, fchem-molgraph | Same caveat: B4 owns semantics. |
| `fchem-registry` | L1 | A content-addressed store of structure records (molecule, repeat unit, network, formulation, process route); `StructureRef = (kind, blake3)` | the above, fs-blake3 | The **join key** to matdb (§5.4). |
| `fchem-claim` | L1 | Chemistry claim classes mapped onto `fs_evidence::Color`. Computed claims are always `Color::Estimated { estimator, dispersion }` (`fs-evidence/src/color.rs:226-234`). Promotion to `Validated { regime, dataset }` happens only through fs-matdb observation-backed claims. | fs-evidence, fs-matdb | The claim-class taxonomy is shared with B4 and H-000. B1 fixes only that it lives here and never redefines `Color`. |
| `fchem-packs` | L1 | Export to matdb sources (`frankensim.matdb-manifest.v1`, existing families); the pack linter (G-B1-5); the fchem corpus seal | fs-matdb, fchem-registry, fchem-claim | Compiles through FrankenSim's `xtask matdb-pack --manifest <abs> --out <abs>` (`xtask/src/matdb_pack.rs:939-940`†), or through the public `Normalized*Pack::new` constructors† |
| `fchem-thermo-bridge` | L1 | The **only** crate that names fs-thermochem types; maps fchem species to NASA-9, EOS and activity models | fs-thermochem, fchem-formula | Isolates churn (amendment 1) |
| `fchem-rung-*` (B2) | L2/L3 | One crate per scale rung chosen by B2 (for example `fchem-rung-gc`, `fchem-rung-ff`, `fchem-rung-md`) | L1 fchem crates, frankenscipy numerics | Kernels are Cx-free (§5.5, I-2). B1 does not choose the rungs. |
| `fchem-protocol` (B3) | L4 | Virtual-protocol **descriptions** as data | fchem-claim, fchem-fsim-client | "An instrument is data" precedent (E029); internal enumeration ratchet (§5.3) |
| `fchem-fsim-client` | L4 | The main-graph side of the worker protocol; no fs-material types | fs-matdb (codecs), fs-evidence, fchem-runtime | |
| `fchem-ledger` | L4 | A provenance-complete study ledger on fsqlite (Pattern from fs-ledger) | frankensqlite, fchem-runtime | M1+ |
| `fchem-runtime` | L5 | **The only crate that constructs or holds `asupersync::Cx`** outside tests; regions per study, experiment and worker session; budgets; lab-runtime replay | asupersync | §5.5 |
| `fchem-gym` (B3) | L5 | Episode orchestration | fchem-runtime, fchem-protocol | |
| `fchem-cli` | L6 | Robot CLI (JSON-lines, typed refusals) | all | The MCP adapter is a separate binary (Subprocess posture) until fastmcp_rust bumps. |

**Worker workspace** `franken_chemistry/workers/fsim-worker/` (its own `Cargo.toml` `[workspace]`, `Cargo.lock`, `rust-toolchain.toml` = FrankenSim's, `.cargo/config.toml` with its own `FRANKENSIM_DEPGRAPH_SALT` naming the FrankenChemistry development equivalence class):

| Crate | Owns | Depends on |
|---|---|---|
| `fchem-fsim-worker` (bin) | Pipe protocol server; batched evaluation of protocol requests over existing fs-material laws (visco/Prony, thermovisco WLF, visco_hyper, hyper, phase/PCM, coating, healing), fs-porous diffusion and fs-thermochem kinetics; returns FSMATPK result packs | fs-material, fs-matdb, fs-evidence, fs-porous (as needed), fs-matdb-store (sealed-corpus check), shared fchem L1 crates by path (`../../crates/fchem-claim`, …) |
| `fchem-laws` | New `LawNode` implementations for chemistry-derived laws that no FrankenSim law covers, registered through `LawRegistry::register(&mut self, law: &LawId, version: u32, factory: NodeFactory)` (`fs-material/src/graph.rs:1006`) | fs-material (`pub trait LawNode`, `graph.rs:178`, not sealed†), fs-matdb |

FACT supporting the worker shape: `LawNode` is a public, unsealed trait in a public module, and `NodeFactory` is a plain `fn` pointer (`graph.rs:986`). An external crate can implement and register laws without editing fs-material.

**Upstream (FrankenSim maintainers decide; this program files asks only):** see §5.9.

### 5.3 How the enumeration ratchet is honoured

- FACT: the ratchet scans exactly `crates/fs-couple/src` and `crates/fs-material/src` (`xtask/src/enumeration.rs:32-35`). It counts `*_with_*` fns, `*Candidate` and `*Error` types and trait definitions (`enumeration-ratchet.json` `no_claim`). New crates are not gated. Implementing an existing public trait elsewhere adds nothing to any count.
- FACT: the kitchen precedent is "Zero code may be added to `crates/fs-couple/src` or `crates/fs-material/src`" (`…KITCHEN_DIGITAL_TWINS.md:66`) and "Exactly 2 domain-general L3 crates … zero kitchen-named crates" (`:727`).
- DESIGN, four rules:
  1. **R-RAT-1.** No ask, and no FrankenChemistry code, adds a declaration to fs-material or fs-couple. An upstream ask that would need one is rewritten as a new domain-general crate ask or dropped.
  2. **R-RAT-2.** Chemistry-derived continuum behaviour enters FrankenSim as **data** first: parameters for existing laws. Examples are Prony branches and WLF C1/C2 from structure-derived Tg; Ogden or Gent parameters from network statistics; PCM latent heat and melting range from composition. These are emitted as constitutive-v1 cards or material-tsv-v1 claims. Only when no existing law covers a mechanism does a `LawNode` go into worker-side `fchem-laws`.
  3. **R-RAT-3.** FrankenChemistry runs its **own** ratchet (`fchem-enumeration-ratchet.json`) over `fchem-protocol`, `fchem-laws` and `fchem-gym`. It uses the same four counts and the same refusal semantics. The point is to stop a protocol × rung × material matrix from growing as code. FrankenSim's ratchet exists because `fs-couple` "gained 822,563 lines and lost 12,841 that way" (`frankensim/AGENTS.md:253-254`). Protocols, specimens and instruments are descriptions (E029).
  4. **R-RAT-4.** Names stay domain-general for anything with graduation intent. There is no `fchem-softtouch` or `fchem-memoryfoam`, mirroring the kitchen rule "Zero kitchen-named physics crates" (`…KITCHEN_DIGITAL_TWINS.md:67`). Flagship specifics live in data (`data/journeys/`).

### 5.4 How matdb is extended

**What exists (FACT):**
- Families are closed in code. xtask profiles are fixed (`matdb_pack.rs:123-127`†, dispatch `:1506-1521`†), and the store's `PackKind` has five variants (`fs-matdb-store/src/lib.rs:56-67`).
- `species-v1` is a single ideal-gas association per pack: "Version 1 admits only gas/ideal-gas associations" (`matdb_pack.rs:44`); "exactly one complete species association record" (`:2399`).
- `kinetics-v1` is one reaction, first order: "admits only the explicit first-order rate basis" (`:2654-2658`), with law `arrhenius-first-order-rate` (`:132`). It has **zero** packs in the corpus†.
- `constitutive-v1` "carries arbitrary law identities without claiming to implement their laws" (`matdb_pack/constitutive.rs:9-11`), with caps of 128 models, 128 parameters each and 32 validity axes (`:20-22`). The kitchen corpus already routes richer kinetics through it: the Maillard card has 8 parameters and axes T, a_w and pH (`data/matdb/kitchen-v1/kinetics/maillard-browning/constitutive.tsv`†). It routes formulations the same way: R448A's `comp_0_mass_fraction`, … (`refrigerants/r448a-blend/constitutive.tsv`†).
- `ConstitutiveModelCard` has **no uncertainty field**, and parameters are `f64` with dimensions only (`fs-matdb/src/cards.rs:71-90`†). `MaterialStateId { chemistry, phase, process, revision }` is free strings (`cards.rs:428-436`).
- `ObservationDataset.method` is a free `String` (`fs-matdb/src/lib.rs:785`). A citation-only claim "is admitted but can never be Validated-class downstream" (`fs-matdb/CONTRACT.md:122-124`).
- There is no licence allow-list: the policy must be the literal `permitted` and the licence non-blank (`matdb_pack.rs:1223-1253`†). The catalog command is hard-coded to `data/matdb/seed-v1` (`matdb_pack/catalog.rs:365`).

**Phase M0–M6 carriers, with no upstream change (DESIGN):**

| Need | Carrier now | Join and identity | What is lost (recorded as no-claim) |
|---|---|---|---|
| Molecule or species identity | `fchem-registry` record (graph plus formula plus BLAKE3) | `MaterialStateId.chemistry = "fchem:<kind>:<blake3-hex32>"`, pack id `fchem-<kind>-<hash8>-<slug>` | matdb cannot itself verify the structure behind the string |
| Gas-phase species thermo | `species-v1` + `nasa9-v1` (existing) | `pack_id == SpeciesId` (`matdb_pack.rs:3316-3324`†) | none |
| Condensed species properties (density, Tg, cp, k) | `material-tsv-v1` scalars and curves with `uncertainty` and `validity` rows | registry hash in `MaterialStateId.chemistry` | no condensed-phase EOS semantics |
| Kinetics beyond 2-parameter Arrhenius (modified Arrhenius A·Tⁿ·exp(−Ea/RT), autocatalytic cure, humidity-dependent hydrolysis) | `constitutive-v1`, law ids `fchem-kinetics-<form>`, axes T, RH and others | species refs as registry hashes in the pack manifest `citation` and the fchem sidecar, not in card parameters (parameters are `f64` only) | no per-parameter uncertainty in the card; it is carried in the fchem claim ledger and marked "point estimate" |
| Polymer descriptors (Mn, Mw, Đ, Mc, crosslink density) | `constitutive-v1` parameters under law `fchem-polymer-descriptor` | registry hash | the same |
| Formulations | `constitutive-v1` with numbered component parameters (R448A precedent) | component registry hashes in the sidecar; `MaterialStateId.chemistry` = formulation hash | simplex closure is not checked by matdb; `fchem-packs` checks it |
| Computed properties (any rung) | `material-tsv-v1` claims with **zero observations**; `Provenance.artifact = ContentHash(run record)`; `uncertainty` stated or `Unstated` | registry hash | structurally never Validated (FACT, CONTRACT:122-124). That is the intended property. |
| Measured properties (new acquisitions, B5) | `material-tsv-v1` with `observation` rows | registry hash | none |

**Invariants (DESIGN):**
- **I-M1.** No FrankenChemistry-computed value is ever written as an `observation` row or `ObservationDataset`. `fchem-packs lint` refuses with `FCHEM-PACK-COMPUTED-AS-OBSERVATION`. Detection: every value carries the run-record hash from its producing rung, and an observation row whose value traces to a run record is refused.
- **I-M2.** Every fchem pack id starts with `fchem-`, because the store treats a pack-id collision across families as `DuplicatePack` (`fs-matdb-store/CONTRACT.md:35`†).
- **I-M3.** FrankenChemistry never writes under `frankensim/data/matdb/`. FrankenSim packs are consumed by content hash from a sealed set ("never edits frankensim's corpus", mining `…FRANKENMINING.md:1967-1974`†).
- **I-M4.** A stricter licence admission than matdb's: an allow-list maintained in `franken_chemistry/registries/licences.toml`; NC and ND licences are refused for any pack marked redistributable. matdb flags the two CC BY-NC-ND packs it holds as not granting commercial or adaptation rights (`fs-matdb/CONTRACT.md:1330`†). The dataset survey belongs to B5.

**Corpus ownership (DESIGN):**
- `franken_chemistry/data/chemdb/<corpus>-v<N>/` holds packs in `frankensim.matdb-manifest.v1` format, owned and versioned here.
- `franken_chemistry/data/chemreg/` holds structure records.
- The **fchem corpus seal** is BLAKE3 over the sorted `(pack_id, content_hash, kind)` of FrankenSim's consumed packs ∪ fchem packs. It is recomputed on every query surface in the main graph, a Pattern taken from `fs-matdb-store/src/lib.rs:1169-1191`†. The worker also ingests the same set into a sealed `fs-matdb-store` (`open(path)`, `ingest_bundle`, `seal_corpus`, `require_sealed`, `lib.rs:965/1033/1198/1215`†) and refuses a request whose corpus seal differs from the main graph's.
- **Promotion upstream.** An fchem pack is offered to FrankenSim only when a FrankenSim-side calculation consumes it, following "completeness by the calculation" (`docs/MATERIAL_DATA_EXPANSION_PLAN.md:325-327, 369-400`†).

**Phase M6+ family asks (upstream):** UA-1 to UA-6 in §5.9. Each touches the xtask profile constants and `SourceProfile`, a new `*_pack.rs` codec, the store's `PackKind` and `CatalogPack`, and the corpus digest kind string†. That is FrankenSim-maintainer work.

### 5.5 Reaching a single asupersync `Cx`

**FACT, three unrelated `Cx` types:**
- `asupersync::Cx<Caps>` (`asupersync/src/cx/cx.rs:470`†), re-exported at `src/lib.rs:481`†;
- `franken_kernel::Cx<'a, C>`, a plain value type (`asupersync/franken_kernel/src/lib.rs:528`†);
- `fs_exec::Cx<'s>`, which borrows asupersync's `Budget` and `TimeSource` but does not wrap `asupersync::Cx` (`frankensim/crates/fs-exec/src/cx.rs:579`†).

No conversion between them was found†. Production code cannot construct `asupersync::Cx` out of band. `Cx::for_testing*` sits behind `#[cfg(any(test, feature = "test-internals"))]` (`cx.rs:7046-7171`†), and a `Cx` is obtained from `Runtime::block_on`, `#[asupersync::main]`, `run_async_under_lab(seed, …)` (`src/lab/runtime.rs:6381`†) or `Cx::current()` inside a task.

**DESIGN:**
- **I-1 (one package).** The main workspace's `Cargo.toml` has one `[patch.crates-io] asupersync = { path = "../asupersync" }`. `franken-stack.lock` records the sibling rev. CI runs `cargo metadata --format-version 1 --locked` and refuses unless exactly one package named `asupersync` exists, mirroring accounting's singleton proof (`…FRANKENACCOUNTING.md:1205-1213`†; `franken-stack.lock` `required_singletons`†). FACT (X-B1-3): the patch is necessary, because without it the same version links twice.
- **I-2 (Cx-free kernels).** Rung kernels in `fchem-rung-*` and all L1 `fchem-*` crates never name any `Cx`. They take a `&mut dyn Checkpoint` (DESIGN trait: `fn checkpoint(&mut self) -> Result<(), Cancelled>`) and a plain `fchem_runtime::KernelBudget { wall: Duration, steps: u64, bytes: u64 }`. This follows mining's R-2: kernels take a cancellation closure to avoid a second `Cx` type (`…FRANKENMINING.md:1950-1952`†). `fchem-runtime` adapts `asupersync::Cx::checkpoint()` and its budget into these. Kernels then stay replayable under the lab runtime and testable without a runtime.
- **I-3 (who may name `asupersync::Cx`).** Only `fchem-runtime`, `fchem-gym`, `fchem-fsim-client`, `fchem-ledger` and `fchem-cli`, checked by an xtask grep gate. `franken_kernel::Cx` appears nowhere. `fs_exec::Cx` appears only inside `workers/fsim-worker/`.
- **I-4 (process boundary).** The worker has its own single asupersync (G-B1-3 runs the same singleton proof in the worker workspace). Cancellation crosses the pipe as a typed message. The main-graph region owning a worker session issues `cancel` and then drains, and the worker finalizes and answers `Cancelled{partial: PackHash?}`. This is asupersync's request→drain→finalize protocol (E034) carried over a pipe. Budgets cross as numbers; the tighter one wins (E034).
- **Version.** 0.7.0, the current sibling (`asupersync/Cargo.toml:24`†) and the version every admissible suite crate accepts (X-B1-7).
- **Bump policy.** A bump of asupersync is a bump of all consumers in the same commit ("A bump of one is a bump of all", accounting `franken-stack.lock:6`†). It follows the suite and never leads (mining GATE-PIN-06†).

### 5.6 Toolchain

- FACT: fs-qty requires `generic_const_exprs` (`fs-qty/src/lib.rs:20`). FrankenSim pins `nightly-2026-07-06`; the suite and asupersync pin `nightly-2026-08-31`† (X-B1-7). All four are installed locally (`rustup toolchain list`).
- **OPEN-T1:** whether fs-qty compiles on `-08-31`, and whether frankenscipy, franken_networkx, frankensqlite and asupersync compile on `-07-06`.
  - **Fail-closed default:** the main workspace pins **FrankenSim's** toolchain (`nightly-2026-07-06`), because the V0 leaf is load-bearing and the suite crates are replaceable. Any suite crate failing on it is not admitted, and its posture drops to Subprocess or "later".
  - The worker always pins FrankenSim's toolchain.
  - Upstream ask UA-9: take fs-qty's pre-designed stable fallback (`fs-qty/src/lib.rs:14-18`), which would remove the conflict for every consumer.

### 5.7 Interfaces (DESIGN sketches, not code to commit)

```rust
// fchem-registry
pub enum StructureKind { Molecule, RepeatUnit, Network, Formulation, ProcessRoute }
pub struct StructureRef { pub kind: StructureKind, pub id: fs_blake3::ContentHash }
impl StructureRef {
    /// The only string FrankenChemistry writes into MaterialStateId.chemistry.
    pub fn material_state_chemistry(&self) -> String; // "fchem:<kind>:<hex>"
}

// fchem-claim (exact taxonomy owned jointly with B4 / H-000)
pub enum ChemClaimOrigin {
    Computed { rung: RungId, run: fs_blake3::ContentHash },   // -> Color::Estimated only
    Calibrated { rung: RungId, run: ContentHash, calibration_set: ContentHash }, // still Estimated
    Measured { observation: fs_matdb::ObservationId },         // only path to Validated
}
// Invariant: origin != Measured  =>  exported claim has zero observations.

// fchem-fsim-client  <->  fchem-fsim-worker  (length-prefixed frames over a pipe)
pub struct WorkerRequest {
    pub protocol_version: u32,          // bumps refuse on mismatch
    pub corpus_seal: ContentHash,       // must equal worker's sealed store
    pub stack_lock: ContentHash,        // hash of franken-stack.lock rows for frankensim/asupersync
    pub batch: Vec<EvalItem>,           // batched; one request per candidate set
    pub budget: KernelBudget,
}
pub struct EvalItem {
    pub specimen: StructureRef,
    pub model_pack: ContentHash,        // FSMODPK bytes shipped alongside or already ingested
    pub protocol: ContentHash,          // fchem-protocol description (B3)
}
pub enum WorkerResponse {
    Ok { result_pack: Vec<u8> /* FSMATPK */, uncertainty: Vec<u8> /* fs-evidence codec */,
         sensitivities: Option<Vec<f64>> },
    Refused { code: &'static str, item: usize, detail: String }, // typed, never silent
    Cancelled { completed: usize, partial_pack: Option<Vec<u8>> },
}
```

**Invariants:**
- **I-W1.** The worker never returns a value without a result pack; there is no bare-float response type.
- **I-W2.** Every refusal carries a stable `FCHEM-WORKER-*` code.
- **I-W3.** Corpus-seal or stack-lock mismatch is refused before evaluation.
- **I-W4.** Request kinds are capped at 12 (O-2).
- **I-W5.** Identical requests produce byte-identical result packs, within FrankenSim's determinism class for the laws used.

### 5.8 Gates and kill criteria

| Gate | When | Pass condition | On fail |
|---|---|---|---|
| **G-B1-0 LEAF-BUILD** | M0, week 1 | `cargo check` (through rch) of the main workspace with V0+V1 at the pinned rev on the chosen toolchain is green, recorded with command and output in `DEPENDENCY_ADMISSION.md` (robotics format) | Try the next FrankenSim commit with a clean leaf. Two consecutive failures trigger **K-B1-1**. |
| **G-B1-1 ONE-CX** | every CI run | exactly one `asupersync` package id in `cargo metadata` (main workspace; separately in the worker) | block merge |
| **G-B1-2 DRIFT** | weekly, and on every pin bump | recompute the leaf closure (X-B1-2): still 0 asupersync and 0 registry packages; per-crate source hash diff; for any change in a V0 public item, a bead within 10 working days (mining GATE-FSIM-DRIFT cadence†) | keep the old pin; no automatic bump |
| **G-B1-3 WORKER-ADMIT** | M1–M2 | the worker workspace builds with FrankenSim's patch, fsqlite profiles and its own salt; one asupersync; a round-trip benchmark meets T-B1-2 | Run L3 protocols as offline batch jobs only. Gym rounds cannot use continuum protocols. Surface this to B3. |
| **G-B1-4 RECONV** (move L3 in-graph, i.e. adopt H-B1-B) | evaluated quarterly; earliest M6 | all of: FrankenSim `constellation.lock` asupersync row == its `Cargo.lock` == the suite pin; FrankenSim `Cargo.lock` committed and resolvable `--locked`; toolchain equal to the main graph's; fs-material churn < 50 commits per 30 days **or** `COMPONENT_CONTRACT_VERSION ≥ 1`; worker API stable for one quarter | stay on the worker (K-B1-3 if never) |
| **G-B1-5 LAUNDER** | every pack build | `fchem-packs lint`: I-M1…I-M4; every computed claim has zero observations and run-record provenance | block pack |

**Kill criteria:**
- **K-B1-1 (leaf unconsumable).** G-B1-0 fails at two consecutive clean pins, **or** fs-qty fails on every toolchain the suite uses. Then lift fs-qty with its macro fallback (one crate, about 9k lines, with a provenance header and guard test) and keep fs-evidence and fs-matdb consumed. If those fail too, the program falls back to H-B1-A wholesale and records that as a constellation defect.
- **K-B1-2 (worker too slow).** Measured worker overhead is above 20% of gym wall time after batching. Then G-B1-4 becomes urgent. If RECONV is not achievable within one quarter, continuum protocols stay batch-only and the gym scores on rungs that do not need L3 (a B3 consequence).
- **K-B1-3 (RECONV never).** Four consecutive quarterly RECONV failures. Then the worker becomes permanent, stated as such, mirroring mining's KILL-3 ("lift-only, permanently, and say so"†).
- **K-B1-4 (family asks refused).** UA-1 to UA-6 are not accepted within two quarters. Then FrankenChemistry defines local `FCH*` codecs for families matdb cannot carry. They are manifest-compatible, never presented as FrankenSim formats, never ingested into a FrankenSim store, and fs-matdb is never forked.

### 5.9 Upstream asks register (filed as asks; FrankenSim and sibling maintainers decide)

| ID | To | Ask | Why (evidence) | Fail-closed default while unanswered |
|---|---|---|---|---|
| UA-1 (P0) | frankensim fs-matdb | Typed observation method class `{Measured, Computed, Derived, LiteratureCompiled}` on `ObservationDataset`; only `Measured` is eligible for `Validated` | `method: String` (`fs-matdb/src/lib.rs:785`) admits a computed "observation" | I-M1 linter; never emit observations for computed values |
| UA-2 | xtask + fs-matdb | `species-v2`: condensed phases, elemental composition row, optional opaque structure reference, several associations per pack | "Version 1 admits only gas/ideal-gas associations" (`matdb_pack.rs:44`); fs-thermochem has `PureCondensed` and activity slices† | registry + material-tsv-v1 claims |
| UA-3 | xtask + fs-matdb + fs-thermochem | `kinetics-v2`: modified Arrhenius (A, n, Ea), reaction orders, multi-reaction mechanisms with species refs, validity axes, per-parameter uncertainty; aligned with fs-thermochem's runtime modified Arrhenius and Troe (`CONTRACT.md:3046-3066`), whose GRI data now lives in source (`src/kinetics/gri30/data.rs`) | kinetics-v1 is first-order only (`:2654-2658`) and unused† | constitutive-v1 `fchem-kinetics-*` laws |
| UA-4 | xtask + fs-matdb + store | `formulation-v1`: component refs (pack id / SpeciesId / opaque ref), basis, closure tolerance, process-route ref | R448A-style numbered parameters lose identity† | constitutive-v1 + sidecar |
| UA-5 | same | `polymer-v1`: repeat-unit ref, Mn, Mw, Đ, distribution form, tacticity, Mc, sol fraction | no polymer family exists (E018) | constitutive-v1 descriptor law |
| UA-6 | fs-matdb | Per-parameter uncertainty and covariance on `ConstitutiveModelCard` | no uncertainty field (`cards.rs:71-90`†) | uncertainty in the fchem ledger; card marked point estimate |
| UA-7 | fs-matdb-store | Feature-gate the `fs-material` edge (used for `discover` with `LawRegistry`) so sealing and `evaluate` work from L1-only consumers | `Cargo.toml:16`, `lib.rs:42` | fchem seal in the main graph; sealed store only in the worker |
| UA-8 | fs-evidence | Canonical codec for `Evidence<T>` envelopes (provenance plus `Color`) | partial codecs only (uncertainty, balance, action) | the result pack is the carrier |
| UA-9 | fs-qty | Adopt the pre-designed stable fallback for Mul/Div dimension arithmetic | `lib.rs:14-20`; mining FD-FSIM-06 "stable-Rust path for fs-qty"† | pin FrankenSim's nightly |
| UA-10 | fastmcp_rust, frankensearch, frankengraphdb, frankenjax | Move to asupersync 0.7.0 | X-B1-7 | MCP adapter out of process |
| UA-11 | frankensim | Commit a resolvable `Cargo.lock` and refresh `constellation.lock` | X-B1-1 | pin the last resolvable commit |
| UA-12 (graduation) | frankensim | Domain-general crates once proven: cellular-solid scaling (Gibson–Ashby class, E039 [U]), rubber-network statistics, a reaction-source law node (none exists, E019), sorption/migration aging closures | kitchen KOD1 pattern | they stay in franken_chemistry |

**Graduation contract** (a `fchem-*` crate is *eligible* only if all hold; eligibility is not acceptance):
1. depends only on V0 `fs-*` crates, std and other eligible crates;
2. no chemistry-product nouns in its public API;
3. CONTRACT.md with FrankenSim's 10 required headings (`xtask/src/main.rs:212-223`†) and real no-claims;
4. `#![deny(unsafe_code)]`, no external runtime dependencies, no casual stdout (kitchen checklist, `…KITCHEN_DIGITAL_TWINS.md:230`†);
5. oracle tests against analytic or measured references;
6. a FrankenSim-side consumer named.

### 5.10 Bets

| Bet | Claim | Falsifier | Tested at |
|---|---|---|---|
| B1-β1 | The V0 leaf stays asupersync-free and changes fewer than about 5 public items per quarter | G-B1-2 finds an asupersync or registry package in the leaf, or more than 5 public-item changes in a quarter | M0, then quarterly |
| B1-β2 | A persistent batched worker costs at most 5% of gym round wall time (TARGET T-B1-2: at most 1 ms median per item, at most 5% overhead on a 10³ × 5 round) | measured overhead above 20% (K-B1-2) | M2 (first continuum protocol) |
| B1-β3 | Existing families (constitutive-v1, material-tsv-v1, species-v1, nasa9-v1) plus the registry suffice for the first wedge journey without any family ask | a wedge claim cannot be exported without losing identity or uncertainty that the requirement verdict depends on | M3 |
| B1-β4 | FrankenSim accepts UA-1 within two quarters | not accepted (K-B1-4) | M6 |
| B1-β5 | frankenscipy and franken_networkx core crates compile on FrankenSim's toolchain in the main graph | G-B1-0 per-crate failure | M0 |
| B1-β6 | RECONV becomes passable by M12 | four quarterly failures (K-B1-3) | M6, M9, M12 |

### 5.11 What is FACT vs DESIGN vs OPEN, in one list

- **FACT:**
  - the leaf closure is 8 packages, 0 registry and 0 asupersync (X-B1-2);
  - the L3 closure needs the patch for one `Cx` (X-B1-3);
  - fs-material reaches asupersync through fs-fft (X-B1-3);
  - fs-matdb-store depends on fs-material (`Cargo.toml:16`);
  - the ratchet scope is two crates (`enumeration.rs:32-35`);
  - `LawNode` is public and externally implementable (`graph.rs:178, 986, 1006`);
  - species-v1 is gas-only and kinetics-v1 first-order-only (`matdb_pack.rs:44, 2654-2658`);
  - constitutive-v1 accepts arbitrary law ids (`constitutive.rs:9-11`);
  - computed claims without observations cannot become Validated (`fs-matdb/CONTRACT.md:122-124`);
  - `ObservationDataset.method` is free text (`lib.rs:785`);
  - fastmcp_rust requires `=0.6.2` (`Cargo.toml:44`);
  - the suite has CODATA 2022 and graph isomorphism and ring perception (X-B1-8).
- **DESIGN:** §5.1–§5.9.
- **HYPOTHESIS:** worker overhead (β2); leaf stability (β1); carrier sufficiency (β3).
- **TARGET:** T-B1-2.
- **OPEN, each with a fail-closed default:**
  - OPEN-T1 (toolchain), §5.6;
  - OPEN-B (out-of-tree compile health): G-B1-0 decides, and the default is K-B1-1;
  - OPEN-G (git dependency on the leaf under workspace inheritance): default is path plus HEAD preflight;
  - OPEN-L (atomic-weight data licence): default is refusing elements without a provenance row;
  - OPEN-C (`Evidence<T>` codec, UA-8): default is result packs.

---

## 6. Flagship check (and Q-001's "malformed" falsifier)

**How the posture serves each flagship:**
- **Cooling viscoelastic foam.**
  - The continuum pieces already exist upstream and run in the worker without new FrankenSim code: Prony and generalized-Maxwell viscoelasticity with WLF shift (`fs-material/src/visco.rs`†), finite-strain Reese–Govindjee (`visco_hyper.rs`†), PCM enthalpy and composite (`phase.rs`†), and the foam data packs (E037).
  - What is missing is (a) structure → parameter maps and (b) cellular-solid mechanics (E037: "no cellular-solid mechanics law").
  - (a) lives in `fchem-polymer` and `fchem-rung-*`, exported as parameters (R-RAT-2).
  - (b) is the first `fchem-laws` candidate and a UA-12 graduation candidate.
  - Thermal effusivity √(kρc) is algebra over matdb claims; PCM latent heat and melting range are claims.
- **Non-sticky soft-touch coating.**
  - Upstream has `coating.rs` (184-line isotropic viscoelastic film, E019) and thermovisco WLF.
  - Missing:
    - hydrolysis and oxidation kinetics with humidity axes, carried as `fchem-kinetics-*` constitutive-v1 cards now and as kinetics-v2 (UA-3) later;
    - plasticizer and oligomer migration, as a diffusion closure using fs-porous 1-D reactive transport (E024) in the worker, with D from a rung (B2);
    - a modulus-versus-time trajectory checked against a Dahlquist-type tack threshold (E040 [U]).
  - Durability claim semantics belong to B4; B1 guarantees that every such claim is Estimated unless measured (I-M1, G-B1-5).

**Decisive properties: published quantitative model or not.** These are domain facts and none were verified locally in this pass, so all are **[U]** except where a FrankenSim artifact is cited.

| Decisive property | Published quantitative model? | Where it would live in this crate map |
|---|---|---|
| Storage modulus near 1 Hz at skin temperature | **Yes, at continuum level**: generalized Maxwell/Prony with WLF/TTS (FrankenSim implements these: E019; validity limited to thermorheologically simple polymers, E042 [U]). **Partly, from structure**: rubber-elasticity plateau G ≈ ρRT/Mc (affine/phantom network [U]); Tg-anchored WLF; the transition-zone shape is weakly predicted from structure | fchem-polymer → parameters → worker visco/thermovisco |
| Tg and its drift | **Yes**: group contribution (van Krevelen class [U]), Flory–Fox Mn dependence [U], Fox / Gordon–Taylor for plasticized blends [U], DiBenedetto for cure [U]. **Drift** from physical aging or plasticizer loss: partial models | fchem-rung-gc (B2), fchem-formulation |
| Hydrolysis / oxidation rate | **Model form yes** (Arrhenius with humidity or water-activity dependence; autocatalytic ester hydrolysis [U]); **parameters are system-specific**, so calibration is required, and Arrhenius extrapolation assumes one unchanged mechanism (E042) | constitutive-v1 kinetics now, UA-3 later; fs-thermochem conservation through the bridge |
| Plasticizer migration | **Yes**: Fickian with free-volume diffusion coefficients (Vrentas–Duda class [U]); D can be estimated from MD (B2) | worker: fs-porous transport; fchem-rung-md for D |
| Thermal effusivity, latent heat | **Yes**: effusivity is exact algebra; mixture rules for k (Maxwell–Eucken class [U]); latent heat from composition is additive to first order [U]; supercooling and cycling are weakly predicted (E043 [U]) | matdb claims; worker phase.rs |
| Compression set | **Weak**: mostly empirical; two-network and scission/re-crosslinking models exist but are semi-quantitative [U] | fchem-laws candidate; claims stay Estimated or Indeterminate |
| Foam cell-gas diffusion | **Yes for closed-cell foams** (Fickian permeation through cell walls; thin-slice aging practice [U]); **largely irrelevant for open-cell viscoelastic foams**, where gas exchange is convective [U] | fs-porous / fs-gas in the worker, if the wedge needs it |

**Result for Q-001.** The "malformed" falsifier **does not fire** for B1's domain. Five of the seven decisive properties have published quantitative models whose parameters a structure layer can supply: modulus (via Tg and Mc), Tg, migration, effusivity and latent heat, and cell-gas diffusion where it applies. Hydrolysis has a model form but needs calibration. Compression set is the weak one.

FACT: FrankenSim has none of the structure → parameter maps (E026, F4). The bottom-up layer therefore adds those maps, not new continuum solvers, and B1's posture puts them in `fchem-*` and the solvers in the FrankenSim worker. That is the split H-000 predicts: bottom-up for screening and ranking, continuum for protocol response, and measurement for promotion.

---

## 7. Residuals

**What would change my mind:**
- B2 or B3 committing to concurrent multiscale or cross-scale adjoint coupling by M3 (O-1). I would then adopt H-B1-B for L3 early, accept the churn, and put a single airlock crate in the main graph.
- FrankenSim committing a resolvable lock, bumping `constellation.lock` to 0.7.0, and freezing `COMPONENT_CONTRACT_VERSION` at 1 (O-3). RECONV would then be immediate.
- A future commit adding asupersync to fs-matdb or fs-evidence (B1-β1 falsified). The V0 leaf would move to the worker or to K-B1-1.
- FrankenSim maintainers opening a polymer or chemistry slot. H-B1-C would revive for domain-general pieces, at the speed of their acceptance.

**What I could not check:**
- **Compile health** of every closure: X-B1-4 was blocked by rch topology policy, and writing a probe under `/Users/jemanuel/projects` would breach the pass's write rule. G-B1-0 is designed to close this on day one of M0, from inside `/Users/jemanuel/projects/franken_chemistry`.
- **Toolchain cross-compatibility** (OPEN-T1): fs-qty on `-08-31`, and the suite on `-07-06`.
- **A git dependency on the leaf** through FrankenSim's workspace-inherited manifests (OPEN-G).
- **Worker round-trip cost** (β2): a Fermi estimate only.
- **Line-level detail of citations marked †** (sub-reader sweep), notably the asupersync `Cx` definitions, the matdb licence and store API lines, the extension-plan ownership lines, and the accounting and mining plan lines other than §27.1 and GATE-FSIM-RECONV, which I verified.
- **All literature marked [U]**, including the decisive-property model classes in §6.
- **Whether frankentorch is fit for ML potentials** (A4). That is B2's question; B1 only fixes its posture: Consume, [M] lane, unified on 0.7.0.
