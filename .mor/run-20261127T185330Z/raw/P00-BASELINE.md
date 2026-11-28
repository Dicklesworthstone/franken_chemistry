RESULT_STATUS: MATERIAL_INCREMENT

# P00-BASELINE — decision map for FrankenChemistry (run 20261127T185330Z)

Mode: baseline mapping (neither critic nor advocate). Inputs: MOR_CASE.md plus my own read-only inspection of
the cited repos and four uncited ones (franken_textiles, frankengraphdb, fastmcp_rust, frankensearch manifests),
and scratch-only reproductions. Repos at the MOR_CASE commits (verified: frankensim `6383b27`, asupersync
`f7ef0be`, franken_mining `5f6659c`, franken_accounting `1346953`, franken_robotics `5cc48c9`). Own checks ran
2026-11-27 19:00–19:25 UTC. frankensim was under concurrent edits by other agents throughout (190, then 167
dirty paths). The target checkouts were not modified. Every command and scratch edit is listed under
REPRODUCTION RECORD.

Short version: the MOR_CASE frames consumption risk as "a dual asupersync link plus a nightly toolchain"
(L1, F6). The repos show something more specific. FrankenSim's crates fall into dependency tiers with very
different exposure. The data/evidence/thermochemistry core (Tier A) has zero external dependencies and
compiled from an outside workspace on two nightlies. The dual link exists only in an uncommitted, stale lock.
The structural risks are elsewhere:
- sibling drift through live path dependencies (frankensim HEAD does not resolve against today's siblings);
- a suite-wide asupersync version split (0.5.0, 0.6.0, 0.6.2 and 0.7.0 all in use);
- polymer/foam/coating data whose uncertainty is 100% `Unstated`, which FrankenSim's own algebra turns into
  numerical NoClaim;
- open, stalled upstream FrankenSim work items that overlap the foam flagship. Their text tells agents not
  to create a second materials database.

---

## DECISION MODEL

### Load-bearing factual propositions

The answer to the primary question turns on these. The claim IDs that establish or qualify each are in brackets.

1. **Exposure is per crate tier, not per repo.** Tier A (fs-qty, fs-evidence, fs-matdb, fs-thermochem; also
   fs-vvreg and fs-surrogate by direct deps) is a sealed leaf set. Tier B (fs-material, fs-opt, fs-bo, fs-uq)
   pulls asupersync through fs-exec, and fs-la's build-environment requirement. Tier C (fs-ledger,
   fs-matdb-store) adds fsqlite. [P00-1, P00-2, P00-5]
2. **The real build-health hazard is drift in live sibling checkouts**, not a fixed dual link. [P00-3, P00-4,
   P00-21]
3. **asupersync is not unified across the suite today.** A single-`Cx` workspace that spans frankensim
   Tier B and some other suite repos is not available. [P00-6]
4. **Extension seams exist that make "extend, not duplicate" technically possible:**
   - fs-matdb public pack constructors and serializers;
   - the public `LawNode`/`LawRegistry`/`ConstitutiveGraph` seam in fs-material;
   - the fs-vvreg held-out registry.
   [P00-8, P00-9, P00-14]
5. **The existing polymer-side data cannot anchor quantitative claims under FrankenSim's evidence algebra.**
   [P00-10]
6. **No validated (L4) path exists upstream yet.** The V&V corpus registry is the stated blocker, and an
   upstream epic is building it. [P00-13]
7. **Upstream FrankenSim already owns open, dormant work that overlaps the flagship materials.** [P00-11]
8. **There are four consumption precedents, not two.** Only one of them (robotics) has tried path
   consumption, and it has a development-build compile but no admission record. [P00-7]
9. **Nothing molecular exists in the suite (E026, re-checked).** No gym substrate is implemented anywhere
   (robotics is a design sketch). [P00-15]

### Attributed values, constraints, and loss asymmetries

- **Loss ordering** (MOR_CASE Decision Contract, authored by the lead agent, to be ratified by the owner):
  1. rewrite-forcing substrate;
  2. over-claimed predictive authority;
  3. breadth death;
  4. duplicating FrankenSim;
  5. missing the molecular upside.

  Asymmetry: items 1–2 are costly to reverse and first-quarter-bound. Items 3–5 are mostly recoverable by
  re-sequencing.
- **Owner (E002, as recorded by the lead agent; I could not inspect the owner's words):**
  - "bottom-up" simulation;
  - a gym;
  - leverage and *expand* FrankenSim and its materials database;
  - build on asupersync and the franken suite.
- **Owner, via a FrankenSim tracker item** (`frankensim-7sga6`, "Explicit owner request on 2026-09-08"):
  material data goes under `frankensim/data/matdb/seed-v1`. Agents should reuse the xtask/fs-matdb
  machinery and "Do not invent a second database, general validator, schema platform". [P00-11, P00-12]
- **Convention** (MOR_CASE Owner Facts; E030 App. F): sibling repos are read-only to this program, and
  changes to them are upstream asks. Mining "never edits frankensim's corpus". This sits in tension with the
  previous bullet. [P00-12]
- **Inherited evidence discipline** (E017, E022, E007):
  - Unstated uncertainty leads to numerical NoClaim;
  - citation-only claims are never Validated;
  - colour demotes outside its regime;
  - no service-life claim from a formula or one accelerated test.
  [P00-10, P00-19]
- **Dependency policy is not uniform across siblings.** frankensim says "Franken-only". franken_textiles runs
  a maintainer-approved pinned allowlist of non-Franken crates. [P00-20]

### Unknowns capable of reversing the answer

- **UR-1 — What "bottom-up" means to the owner.** Atoms-up (molecular rungs in v1) or mechanisms-up
  (continuum/mesoscale-kinetic first, molecular as parameter sources). This reverses the scale scope (U2) and
  the loss-3 vs loss-5 balance. [P00-17, P00-18]
- **UR-2 — What "expand matdb" means.** Packs contributed into frankensim's corpus (upstream asks or PRs), or
  a sealed matdb-format corpus owned by FrankenChemistry. This reverses the data architecture and the sibling
  write posture. [P00-12]
- **UR-3 — Whether Tier B can be consumed from a pinned clone with one asupersync and acceptable build
  cost.** Robotics has one development build. No formal admission exists, and I compiled Tier A only. This
  reverses whether the `LawNode` seam and fs-bo/fs-voi are used in-process or across an airlock or process
  boundary. [P00-5, P00-7, P00-9]
- **UR-4 — Whether licensed measurements with stated uncertainty exist** for the flagship observables:
  foam compression and relaxation, PCM latent heat and effusivity, and coating modulus or tack versus
  aging. This reverses whether any Validated(regime) claim is reachable inside 24–36 months (A3/U6).
  [P00-10, P00-13]
- **UR-5 — Whether a molecular rung beats a data-plus-continuum baseline** on a flagship observable. No
  benchmark or requirement trace exists (A2/U2). [P00-17]
- **UR-6 — Upstream timing and acceptance.** Will FrankenSim maintainers take chemistry packs or crates, and
  when will the dormant 7sga6 polymer/foam items move? This reverses build order: wait, contribute, or
  build locally and reconcile later. [P00-11]

---

## CANDIDATE CLAIMS

### P00-1 — observation
**Statement.** At frankensim `6383b27`, resolved from an external consumer workspace, the normal (non-dev)
dependency closure of fs-qty, fs-evidence, fs-matdb and fs-thermochem has exactly 8 in-repo crates:
fs-blake3, fs-evidence, fs-ivl, fs-matdb, fs-math, fs-obs, fs-qty and fs-thermochem. It has zero registry
crates and no asupersync, fsqlite or fsci package.

**Scope.** These four crates, default features, normal dependencies, at that commit. The set does not depend
on features: these manifests declare no optional deps, and fs-matdb's only feature, `fixture-packs = []`, is
empty.

**Evidence.**
- R1/R2 (`cargo tree -e normal` from the scratch probe, against both the live crates dir and a HEAD
  git-archive copy).
- R4 per-crate totals: fs-qty 2, fs-evidence 4, fs-matdb 7, fs-thermochem 8 (each count includes the crate
  itself).
- `[dependencies]` tables in `frankensim/crates/{fs-qty,fs-evidence,fs-matdb,fs-thermochem}/Cargo.toml`.
- Consistent with E017 (fs-matdb deps) and E020 (fs-thermochem deps).

**Bridge.** A package that is absent from the closure cannot be linked. So a consumer of only these crates
cannot inherit the asupersync or fsqlite skew described in E011/L1.

**Assumptions.** Future commits do not add async or storage deps to these crates.

**Alternative check.** Hidden coupling through features or build scripts: no optional deps, and none of the
four has a build.rs. Dev-deps exist (fs-propcheck, fs-casebook, fsci-special via fs-math), but Cargo ignores
them for a non-member path dependency. No defeater found.

**Reversal.** A later commit or feature that adds asupersync, fsqlite or fsci to the normal closure.

**Materiality.** HIGH (loss 1). MOR_CASE L1 applies to Tier B/C, not to the matdb/evidence/thermochem core.

**Uncertainty.** Low. Direct tool output.

### P00-2 — observation
**Statement.** The Tier A crates compile (`cargo check`, lib targets, exit 0) from an external workspace on
both rustc 1.99.0-nightly (3659db0d3, 2026-07-05, i.e. `nightly-2026-07-06`) and rustc 1.100.0-nightly
(908501772, 2026-08-30, i.e. `nightly-2026-08-31`). A nightly is still required: `fs-qty/src/lib.rs:20` has
`#![feature(generic_const_exprs)]`. But the requirement is "a nightly that accepts generic_const_exprs", not
frankensim's exact pin.

**Scope.**
- `cargo check` only (no codegen, tests, or clippy).
- Linux rch workers ovh-b and hz4, not Apple Silicon.
- HEAD source, with one scratch-only edit: the fs-math dev-dep `fsci-special` line removed so rch would
  materialize (R5).
- Time horizon: these two toolchains at this commit.

**Evidence.** R5–R7 (probe `build.rs` printed `PROBE_RUSTC=...` on each run; both runs `exit=0`).
`frankensim/rust-toolchain.toml` (nightly needed only for fs-qty const generics and optional fs-simd).
Corroborated: franken_robotics `docs/delivery/kill-fsim/ledger.toml:8` records a cold check of a 5-path-dep
frankensim airlock (which includes fs-qty through `frob-core`) exiting 0 on nightly-2026-08-31.

**Bridge.** Mining's second refutation reason (franken_mining plan :6195, "frankensim needs
`nightly-2026-07-06` … against the suite's `nightly-2026-08-31`") does not hold for Tier A at this commit.

**Assumptions.**
- The workers honoured the probe's `rust-toolchain.toml`; the printed rustc versions confirm this.
- The second run on each worker was a fingerprint-valid cache hit from the same toolchain. Cargo
  fingerprints include the rustc version.

**Alternative check.** `generic_const_exprs` is an incomplete feature, so it may break on a future nightly.
That is a forecast risk, not a current defeater. Tests could fail where `check` passes; tests were not run.

**Reversal.** A failing check or test on aarch64-apple-darwin, or on the toolchain FrankenChemistry pins.

**Materiality.** MEDIUM-HIGH (loss 1). It removes one stated reason for lift-only and keeps nightly as a hard
constraint for anything typed in fs-qty.

**Uncertainty.** Low for the observation. Moderate for generalizing it to Apple Silicon or test targets.

### P00-3 — observation
**Statement.** The dual asupersync link in E011 belongs to frankensim's uncommitted working-tree
`Cargo.lock`. HEAD and a fresh resolution do not have it.
- HEAD's committed lock has one asupersync entry: 0.6.2, path, with no `source`.
- The working-tree lock has 0.6.2 (registry) for the fsqlite crates and 0.7.0 (path) for 24 fs-* crates.
- A fresh offline resolution of HEAD against today's sibling checkouts yields a single asupersync 0.7.0.
  For that resolution the dev-dep fsci pins were relaxed exactly as the uncommitted working-tree diff does.

**Scope.** Dependency resolution only. Siblings as checked out at the cutoff: asupersync 0.7.0
(`asupersync/Cargo.toml:24`), frankensqlite requiring `asupersync = "0.7.0"` (`frankensqlite/Cargo.toml:216`).

**Evidence.** R3 (`git show HEAD:Cargo.lock`, working-tree lock grep, dependents listing) and R8 (fresh
resolve: `Updating asupersync v0.6.2 -> v0.7.0`, one `name = "asupersync"` entry, direct dependents fs-exec,
fs-fft and the fsqlite crates).

**Bridge.** The working-tree lock was produced against an older frankensqlite requirement of ^0.6. Today's
frankensqlite requires 0.7.0, so the `[patch.crates-io] asupersync = { path = "../asupersync" }`
(`frankensim/Cargo.toml:201`) unifies again.

**Assumptions.** The sibling checkouts stay where they are. Any sibling bump re-opens the question.

**Alternative check.** Whether E011 meant "today's committed state": the committed lock disagrees with E011's
description, so E011 describes the working tree. No other defeater found.

**Reversal.** A fresh resolution at a later pin showing two asupersync package IDs.

**Materiality.** HIGH (loss 1). It changes "a dual link exists" into "unification depends on keeping sibling
versions in lockstep" (P00-4, P00-6).

**Uncertainty.** Low.

### P00-4 — observation
**Statement.** frankensim HEAD `6383b27` does not resolve as a workspace against today's local siblings.
`cargo tree --offline` (with or without `--locked`) fails with ``failed to select a version for the
requirement `fsci-special = "=0.4.0"` … found 0.5.1``. The `=0.4.0` pins are dev-dependencies in seven
manifests (fs-la, fs-fft, fs-math, fs-ascent, fs-aeroac, fs-cheb, fs-duct; e.g. HEAD
`crates/fs-math/Cargo.toml:19`). frankenscipy is at 0.5.1 (`frankenscipy/Cargo.toml:28`). The uncommitted
working tree is relaxing these pins to `>=0.4.0, <0.6.0`.

**Scope.**
- frankensim's own workspace builds and tests (its Gauntlet).
- Not an external consumer's normal-dependency resolution: dev-deps of non-member path deps are ignored.
  Note that the rch remote materializer did insist that dev-dep paths exist (R5).

**Evidence.** R2b (the error text), R8 (the pin classification shows all seven are `[dev-dependencies]`),
and the working-tree manifest diff in R8.

**Bridge.** frankensim tracks live sibling HEADs through relative path deps. Any sibling version bump can
break frankensim's own build until someone edits its manifests. That is the "unconverged sibling" mechanism
in loss item 1.

**Assumptions.** The local sibling layout under `~/projects` is the one consumers will use.

**Alternative check.** Maybe frankensim intends siblings at the `constellation.lock` pins (E010:
frankenscipy 0.4.0), and the drift is local only. That supports the reading: building correctly needs
siblings checked out at pinned revs, not live HEADs.

**Reversal.** The working-tree fix lands, and a pinned-clone check stays green across one sibling bump.

**Materiality.** HIGH (loss 1). It argues that any consumption posture needs pinned revs or a separate
clone, whatever the tier.

**Uncertainty.** Low.

### P00-5 — observation
**Statement.** Beyond Tier A the exposure jumps.

| Crate(s) | Normal closure (packages) | Of which non-fs-* | Brings in |
|---|---|---|---|
| fs-material | 177 | 138 | asupersync via fs-exec (fs-fft, fs-la, fs-geom, fs-solver paths) |
| fs-opt / fs-bo / fs-uq | 146 / 174 / 176 | 138 | asupersync |
| fs-ledger / fs-matdb-store | 202 / 232 | 192 | asupersync and fsqlite |

`crates/fs-la/build.rs:300-350` panics at build time unless `FRANKENSIM_DEPGRAPH_SALT` or
`FRANKENSIM_DEPGRAPH_RECEIPT` is set. The workspace normally supplies the salt from its own
`.cargo/config.toml`, which an external consumer does not inherit. fs-la is in fs-material's closure.

**Scope.** Fresh resolution of HEAD in a scratch copy (R8/R9). Default features. Not compiled.

**Evidence.**
- R9 (per-crate tallies and the inverse tree).
- `fs-la/build.rs:300-350`.
- franken_robotics `franken-stack.lock:12-19` sets `build_env = { FRANKENSIM_DEPGRAPH_SALT =
  "franken-robotics-dev-v1" }`.
- Robotics' kill-fsim ledger (:8) records "fail-closed salt control caught (exit 101)" and a cold check that
  took 649 s for 45 fsim crates (1,734,377 lib LOC).

**Bridge.** Consuming the `LawNode` seam (P00-9) or fs-bo/fs-voi means taking on:
- asupersync identity coupling;
- a build-env obligation, where the salt marks a "development equivalence class, never verified graph
  evidence";
- a large compile mass.

**Assumptions.** fs-material's optional `fs-exec` and `fs-ports` features stay off. The asupersync path
comes through fs-fft/fs-la anyway, so fs-exec is pulled in regardless.

**Alternative check.** I looked for a lighter Tier-B entry point and found none in this pass. `fs-surrogate`
is a 1-package closure, but it is not a constitutive seam.

**Reversal.** An upstream split of fs-material's graph protocol (`graph.rs`) into a Tier-A-like crate.

**Materiality.** HIGH (loss 1, loss 4).

**Uncertainty.** Low for the resolution facts. Compile health of Tier B from an external workspace is
UNVERIFIED by me.

### P00-6 — observation
**Statement.** asupersync requirements across the suite are split today:

| Requirement | Where |
|---|---|
| `=0.5.0` at git rev `78b64636` | franken_accounting (`Cargo.toml:64`) |
| `=0.6.0` at git rev `3d0151ae` | frankengraphdb (e.g. `crates/fgdb-calibrate/Cargo.toml:12`) |
| `=0.6.2` | fastmcp_rust (`Cargo.toml:44`) |
| `^0.6.2` | frankensearch (`Cargo.toml:72`) |
| 0.7.0 | frankensim fresh resolve, frankentorch, frankenscipy, franken_networkx, frankentui, franken_robotics (`Cargo.lock`) |

frankensympy uses a sibling path (now 0.7.0), but its lock still records 0.6.0.

**Scope.** Committed manifests and locks at the cutoff.

**Evidence.** R10 (manifest greps and lock greps).

**Bridge.** With 0.x semver, `^0.6`/`=0.6.x` and 0.7.0 are incompatible, so `[patch]` cannot unify them. A
workspace that links frankensim Tier B and fastmcp_rust (a natural agent/MCP surface), frankengraphdb, or
accounting crates gets at least two asupersync packages, and so two `Cx`/`Budget` identities. This is the
mechanism mining cites (plan :6193). It is observed empirically in frankensim's own stale working-tree lock
(P00-3).

**Assumptions.** Standard Cargo semver and patch semantics.

**Alternative check.** Those repos may bump soon. FrankenChemistry could also avoid linking them in-process:
robotics' fallback moves "a surface that still brings a second package … to its own workspace"
(`franken-stack.lock:28-38`, FD-ASUP fallback). That mitigates the problem but does not refute it.

**Reversal.** All suite crates FrankenChemistry intends to link in-process resolve to one asupersync version
at pinned revs.

**Materiality.** HIGH (loss 1). It bears directly on "built on asupersync and the franken suite" as one
process.

**Uncertainty.** Low for the observation. Moderate for how long it lasts.

### P00-7 — observation
**Statement.** There are four consumption precedents for frankensim:

| Sibling | Posture | Evidence |
|---|---|---|
| franken_mining | Lift-only, plus a format-compatible private corpus | E030/E031 |
| franken_textiles | Lift file by file with provenance; "not depended on as a workspace" | `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENTEXTILES.md:651`, `:845-846`; its `Cargo.lock` has no suite crates |
| franken_accounting | Exact git-rev pins | E032 |
| franken_robotics | `consume-path` behind an airlock crate `frob-fsim` with recorded `git_rev 08e9195c` | `franken-stack.lock:12-25`; plan :956, BET-04 at :1012 |

Robotics compiled in a development build (kill-fsim ledger :8, 2026-11-24). Its formal admission
`INT-FSIM-01` is "not run" (`DEPENDENCY_ADMISSION.md:17`), and its effort clock has `passed_on = ""`.

**Scope.** Postures as recorded in committed files at the cutoff.

**Evidence.** As cited.

**Bridge.** Path consumption from outside frankensim has exactly one data point: a development build, not an
admission. BET-04 is still an open bet, with kill criteria of more than 20% of working days lost to upstream
breakage.

**Assumptions.** None beyond file accuracy.

**Alternative check.** Robotics may have newer uncommitted results. Its tree had 19 dirty paths, which I did
not read.

**Reversal.** A recorded INT-FSIM-01 PASS, or a KILL-FSIM trigger.

**Materiality.** MEDIUM-HIGH (loss 1). It widens the evidence base for U1, and the cleanest data point on
path consumption is still pending.

**Uncertainty.** Low.

### P00-8 — observation
**Statement.** fs-matdb (Tier A) exposes public constructors and canonical wire codecs for its pack formats:
- `NormalizedPack::new` (`fs-matdb/src/pack.rs:462`), `to_bytes` (:646) and `from_bytes_verified` (:718);
- `NormalizedMaterialCardPack::new/to_bytes/from_bytes_verified` (`src/material_pack.rs:66,168,195`);
- `NormalizedModelPack` (`src/model_pack.rs:316,351`);
- the interface pack (`src/interface_pack.rs:45,111,131`).

An external crate that depends only on fs-matdb can therefore emit and verify FSMATPK/FSMCDPK/FSMODPK/FSINTPK
bytes. The TSV-to-pack compiler lives in frankensim's `xtask` (`xtask/src/matdb_pack/`; E018), which is not
a library. Mining took a third route: it re-implemented a `frankensim.matdb-manifest.v1` corpus with its own
seal (`franken_mining/crates/fmine-materials/CONTRACT.md:5,20`).

**Scope.** API surface by signature, not exercised.

**Evidence.** As cited. `fs-matdb/CONTRACT.md:140-148` ("emitted by an offline compiler"; `to_bytes`/
`from_bytes` own the wire format; `from_bytes_verified` requires the externally pinned identity).

**Bridge.** "Extend matdb" has three technical routes:
1. upstream TSV through xtask;
2. emitting via the fs-matdb API;
3. a re-implemented compatible format.

Each has different duplication and ownership costs.

**Assumptions.** The pack constructors are usable without crate-private helpers. I did not trace that.

**Alternative check.** Licence and provenance gating sits in fs-matdb-store (E023, Tier C). Out-of-tree
packs might still need that store's admission to be queryable through the canonical path. Not checked.

**Reversal.** The constructors turn out to require xtask-only inputs, or the store refuses externally
emitted packs.

**Materiality.** MEDIUM-HIGH (loss 4; UR-2).

**Uncertainty.** Moderate. Signatures were read, but nothing was exercised.

### P00-9 — observation
**Statement.** fs-material's ConstitutiveGraph has a public, unsealed extension seam:
- `pub trait LawNode` (`fs-material/src/graph.rs:178`) with `declaration`, `evaluate`, optional `tangent`
  and `free_energy`;
- `pub type NodeFactory = fn(&ConstitutiveModelCard) -> Result<Box<dyn LawNode>, GraphError>` (:986);
- `LawRegistry::register(law, version, factory)` (:1006);
- `ConstitutiveGraph::add_node(&str, Box<dyn LawNode>)` (:1098);
- admission and consistency gates: `admit_node` (:461), `check_free_energy_consistency` (:561),
  `check_psd_symmetric_part` (:634), `check_onsager_casimir` (:687), `check_consistent_tangent` (:816).

A downstream crate can therefore add chemistry-derived constitutive laws, such as a crosslink-density-
dependent modulus or an aging-state-dependent relaxation, without editing fs-material. That keeps it clear of
the E009 enumeration ratchet. There are currently three production impls: Hyperelastic, Ohmic and Seebeck
(re-confirmed).

**Scope.** API surface. I did not verify that downstream solvers (fs-couple, fs-solid) accept externally
registered laws end to end. fs-material is Tier B (P00-5).

**Evidence.** As cited, plus an `rg 'impl LawNode for'` count. `thermovisco.rs:20` ("No glass-transition
plateau …") confirms the E019 limits.

**Bridge.** This is the natural coupling point between a molecular/mesoscale layer and FrankenSim's
continuum layer. It is relevant to loss items 4 and 5 at once.

**Assumptions.** "Compose, do not enumerate" (extension plan status header, line 3) permits external law
nodes. That fits the rule's wording ("new coupled physics must land as Components, interface laws, …"), but
it is not confirmed by a FrankenSim maintainer.

**Alternative check.** The graph may be intended only for in-repo laws; a sealed trait would show that, and
the trait is not sealed. Reliance on unstable internal APIs is a forecast risk.

**Reversal.** An upstream statement or code change that restricts LawRegistry to in-tree laws, or an
end-to-end test showing external nodes are refused by consumers.

**Materiality.** HIGH (loss 4, loss 5).

**Uncertainty.** Moderate. The surface was read; no end-to-end path was exercised.

### P00-10 — observation (with a deductive consequence)
**Statement.** In the 54 `data/matdb/seed-v1` packs whose directory names match polymer, foam, urethane, TPU,
silicone, elastomer, rubber, coating, varnish, adhesive, sealant, potting or epoxy patterns, **0 of 346**
uncertainty rows are stated. The only foam-adjacent stated row I found is the EPS NIST SRM 1453
conductivity fit (relative 0.015 at 0.95). Across seed-v1, stated rows cluster in woods, vocal-fold tissue
and instrument strings. Under fs-matdb's contract, `Unstated` gives a numerical no-claim that is "PROVEN
never to certify" (`fs-matdb/CONTRACT.md:130`, `:818`), and composition is weakest-wins (E022).

**Deductive consequence.** Any quantitative output anchored on these packs carries a NoClaim numerical kind,
so none can be promoted toward Validated without new data that has stated uncertainty.

**Scope.** seed-v1 at the cutoff, with packs selected by directory name. The regex can miss packs (for
example, EPS was missed). kitchen-v1 and textile-examples were not tallied.

**Evidence.** R11 (loop tally), R12 (sample rows confirming the parse: `absolute 17 kg/m3 0.68` versus
`unstated - - -`), E013 and E015.

**Bridge.** E013's 97.2% overall unstated becomes 100% in the flagship-relevant classes. The loss-2 guardrail
then binds hard: the existing corpus can seed Estimated/no-claim priors but cannot calibrate quantitative
claims.

**Assumptions.** Directory-name classification is adequate for a lower bound. The pattern also matched
`VIOLIN_VARNISHES.md` (a file, not a pack); it was skipped.

**Alternative check.** Dispersion information may live elsewhere. 169 seed-v1 uncertainty rows belong to
separate dispersion-type properties (for example `*-standard-deviation`, recorded as their own claims with
`unstated` uncertainty). Some reported scatter is therefore recoverable by curation. This narrows the claim
but does not defeat it for the target properties.

**Reversal.** A pack-by-pack audit finds stated uncertainty on flagship-relevant properties that the regex
missed.

**Materiality.** HIGH (loss 2; U6/UR-4). Data acquisition, not simulator code, is on the critical path to any
honest quantitative claim.

**Uncertainty.** Low for the count. Moderate for completeness of the selection.

### P00-11 — observation
**Statement.** FrankenSim's tracker holds open, owner-requested material-expansion work that overlaps the
named flagships:

| Item | Title | Status |
|---|---|---|
| `frankensim-7sga6.4.11` | "B11: Add flexible polyurethane foam cushioning response" | Asks for compressive stress–strain/relaxation and thermal profile, keeping hysteresis, densification and open/closed-cell limits |
| `frankensim-7sga6.3` | Polymers and elastomers, including named silicone and TPU compounds | Open |
| `frankensim-7sga6.5.3` | Cured epoxy adhesives and silicone sealant systems, with mix ratio, cure, aging and moisture state | Open |

Progress by subtree: 7sga6.3 has 4 closed / 12 open, 7sga6.4 has 1 / 18, and 7sga6.5 has 0 closed / 10 open
/ 1 deferred. The last activity was 2026-10-16. The parent `frankensim-7sga6` records "Explicit owner request
on 2026-09-08". The child text says to store data under `data/matdb/seed-v1/...`, reuse
`xtask/src/matdb_pack.rs, fs-matdb, fs-matdb-store, fs-material`, and "Do not invent a second database,
general validator, schema platform".

**Scope.** `frankensim/.beads/issues.jsonl` at the cutoff (4,513 rows; title regex plus direct ID reads).

**Evidence.** R13.

**Bridge.** A FrankenChemistry-side flexible-foam data/mechanics model would duplicate an open upstream item
unless the two are coordinated (loss 4). The owner's own upstream wording bears on UR-2.

**Assumptions.** The JSONL export reflects tracker state; the DB could be newer.

**Alternative check.** These items may be de-prioritized or superseded by convergence epic
`frankensim-rc-1109-root-3gc12`, as the extension plan is. The status fields say open, not superseded. The
6-week dormancy suggests they are not being actively pursued.

**Reversal.** The items are closed or superseded upstream, or their scope is shown not to cover the
FrankenChemistry flagship observables (coolness or tack).

**Materiality.** HIGH (loss 4; UR-6; build order).

**Uncertainty.** Low for existence. Moderate for current priority.

### P00-12 — question (values conflict needing owner authority)
**Statement.** Which governs the reading of "leverage and expand FrankenSim's materials database"?
- (a) Data lands in frankensim's corpus, through upstream asks or PRs. This is consistent with the owner's
  FrankenSim instruction: "Do not invent a second database" (P00-11).
- (b) FrankenChemistry holds a sealed matdb-format corpus, consistent with "sibling repos are read-only" and
  with mining's "never edits frankensim's corpus" (MOR_CASE Owner Facts; E030).

**Scope.** Data architecture for the whole horizon. This is decided in the first quarter.

**Evidence.** E002, E030, MOR_CASE "Owner Facts", P00-8, P00-11.

**Bridge.** (a) and (b) imply different crate boundaries, different licence and provenance pipelines (xtask
plus fs-matdb-store, or own), and different exposure to frankensim drift.

**Assumptions.** Both statements are attributed correctly. E002 is a lead-agent record of a session that I
could not inspect.

**Alternative check.** A hybrid in which chemistry emits packs via the fs-matdb API (P00-8) into a staging
corpus and upstreams them may satisfy both. That is a design option, but it does not dissolve the authority
question about whether staging-then-upstream is acceptable.

**Resolution.** An owner ruling. Cheapest step: one owner question naming (a), (b) or the hybrid.

**Materiality.** HIGH (losses 1 and 4).

**Uncertainty.** The conflict is documented. The owner's preference is unknown.

### P00-13 — observation
**Statement.** FrankenSim's maturity registry (`capability-maturity.json`, 27 rows: 17 at L2, 10 at L1,
re-tallied) has no capability row for the materials database, thermochemistry or constitutive material laws.
`docs/MATURITY_LEVELS.md:126-128` says the V&V corpus registry (`e04`) "does not exist yet — that gap is the
honest reason no capability here is L4". An upstream epic `frankensim-extreal-program-f85xj.4` ("E04 External
V&V corpus for the thermal vertical") is open. Its schema bead `.4.1` ("extend fs-vvreg: datasets as
evidence-bearing artifacts") is closed.

**Scope.** As of the cutoff.

**Evidence.** R14 (registry dump), the cited doc lines, and R13 (bead rows).

**Bridge.** Any FrankenChemistry "validated" claim needs a V&V corpus mechanism. Upstream is building one
(extending fs-vvreg), thermal-first. Building a parallel one risks loss 4. Depending on the upstream one
couples the validation timeline to it.

**Assumptions.** "Not registered" means no maturity claim, not "implicitly L1".

**Alternative check.** The registry is defined over "product-meaningful capabilities", not crates
(MATURITY_LEVELS.md, "What a capability is"). The matdb/thermochem crates may be counted under other rows
such as `evidence.packaging`. No row's name suggests that.

**Reversal.** A registry row covering matdb, thermochem or material laws, or e04 landing.

**Materiality.** MEDIUM-HIGH (losses 2 and 4).

**Uncertainty.** Low.

### P00-14 — observation
**Statement.** `fs-vvreg` has a Tier-A-like footprint: its normal deps are fs-blake3, fs-evidence and fs-qty
(`crates/fs-vvreg/Cargo.toml`). It already implements a fail-closed V&V ledger with `tuned` versus
`held_out` splits, refuses multi-note families "holding out fewer than 25% of notes", and recomputes verdicts
from raw numbers (`fs-vvreg/CONTRACT.md:9-20`). MOR_CASE does not cite it.

**Scope.** Current schemas are instrument-specific (grade-ledger, `data/instruments/*`). Their generality for
chemistry is UNVERIFIED.

**Evidence.** As cited.

**Bridge.** This is a candidate substrate for the gym's discovery/confirmation split (E033's pattern) that
extends FrankenSim rather than duplicating it.

**Assumptions.** Upstream's e04 work keeps extending fs-vvreg (bead .4.1 says so).

**Alternative check.** It may be too instrument-shaped to reuse. In that case the reusable part is the
discipline, not the code.

**Reversal.** Inspection shows that the schema cannot represent a chemistry observable with its regime.

**Materiality.** MEDIUM (losses 2 and 4).

**Uncertainty.** Moderate.

### P00-15 — observation
**Statement.** There is no implemented gym substrate in the suite to consume:
- The robotics `VecEnv` owner crate `frob-learn` is not in `franken_robotics/crates/` (present: frob-cert,
  -chronicle, -cli, -conformance, -core, -fsim, -kernels, -kir, -lie, -verbs).
- The §23.3 API is labelled "DESIGN sketch" (`COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md:12414`).
- Robotics records that "the suite's only PPO has three errors in its update" and that "the exported
  checkpoint … has an all-zero policy head" (ADR-CORTEX-03/-08, §23.2).

**Scope.** Committed robotics tree at `5cc48c9`.

**Evidence.** As cited.

**Bridge.** Gym semantics (E033) can be adopted, but no code can be lifted or consumed. The ADR evidence
weakens A4 (ML maturity) for any RL-style gym.

**Assumptions.** None beyond file accuracy.

**Alternative check.** frankensim has campaign/optimization substrate: fs-bo (GP BO loops, deterministic and
ledgered per `fs-bo/CONTRACT.md`) and fs-voi ("spend where it can CHANGE A DECISION", `fs-voi/CONTRACT.md`).
These are Tier B (P00-5).

**Reversal.** A robotics commit that adds frob-learn, or a sibling gym crate.

**Materiality.** MEDIUM (loss 3; U3).

**Uncertainty.** Low.

### P00-16 — design_option (not a recommendation)
**Statement.** Option T ("tiered posture"):
1. Consume Tier A (fs-qty, fs-evidence, fs-matdb, fs-thermochem, possibly fs-vvreg) as path deps into a
   separately pinned frankensim clone.
2. Reach Tier B (the `LawNode` seam, fs-bo, fs-voi) through one airlock crate, or through a process
   boundary if admission fails.
3. Put any surface whose asupersync differs (for example a fastmcp_rust MCP server) in its own workspace.

**Scope.** First-quarter posture. It is reversible per tier.

**Evidence.** P00-1 through P00-7 and P00-9.

**Bridge.** It matches exposure to tier, as loss item 1's asymmetry requires: low-cost reversal where
coupling is high.

**Assumptions.**
- Pinned clones are acceptable to the owner.
- Tier A stays dependency-free.
- Nightly is acceptable for FrankenChemistry's typed core (fs-qty forces it).

**Alternatives** (each is attested in a sibling, not invented):
- full lift (mining, textiles);
- full consume-path (robotics);
- exact git-rev pins with a unified `Cx` (accounting);
- upstream-first (kitchen KOD1, E028).

**Reversal.**
- The option fails if the owner rules out path deps or nightly.
- It also fails if Tier A gains async/storage deps.
- It is superseded if Tier B formal admission passes cheaply, which would make single-workspace consumption
  viable.

**Materiality.** HIGH if adopted.

**Uncertainty.** The option is grounded, but its Tier B leg is unverified (UR-3).

### P00-17 — question (provisional reading marked HYPOTHESIS)
**Statement.** Do the named flagship observables require atomistic or electronic-structure rungs for a first
honest end-to-end journey?

**HYPOTHESIS.** Not obviously. The first-order mechanisms in the case file are continuum, mesoscale or
kinetic:
- cellular-solid relative-density power laws (E039);
- PCM latent heat, effusivity, supercooling and cycling (E043);
- Dahlquist modulus threshold for tack (E040);
- hydrolysis, plasticizer or oligomer migration (E041).

FrankenSim already hosts nearby continuum pieces: visco/Prony, WLF shift, Avrami/Nakamura, PCM composite,
bilinear kinetics and porous reactive transport (E019, E024). Molecular rungs would then add value mainly as
*parameter sources* where data are absent: rate constants, diffusivities, Tg, crosslink density.

**Scope.** The two named design tasks only, v1 journey.

**Evidence.** E039–E043 are EXTERNAL-UNVERIFIED, so the hypothesis cannot be load-bearing proof. E019, E024
and E026 are verified.

**Bridge.** A requirement trace from observable to parameters to available data to gap would decide U2
better than a capability survey.

**Assumptions.** The owner's "bottom-up" does not mean atoms-up (see P00-18).

**Alternative check.** The defeater is that tack onset over time depends on network-scale chemistry (chain
scission and dangling-end fraction) that continuum laws cannot parameterize without molecular or
coarse-grained input. That is plausible, which is why this is a question, not a claim.

**Resolution.** Write the per-flagship requirement trace. Any parameter that is obtainable only from
molecular simulation, with no measured or literature value, moves a molecular rung into v1.

**Materiality.** HIGH (the loss-3 versus loss-5 trade).

**Uncertainty.** High.

### P00-18 — question (owner authority)
**Statement.** What does "bottom-up" mean in the owner's requirement (E002)?
- (i) From atoms or molecules upward: a molecular layer is mandatory in v1.
- (ii) Mechanism- and physics-first rather than data-fit-first, with molecular rungs as later or
  parameter-source lanes.

**Scope.** Scale scope for the horizon (U2).

**Evidence.** E002 only. The owner's exact words were not inspectable by me.

**Bridge.** (i) and (ii) select different code volumes and first-quarter crate boundaries. Under (i), loss 3
risk rises. Under (ii), loss 5 risk rises.

**Assumptions.** None.

**Alternative check.** The owner may mean both, with a sequencing preference. That is still an owner ruling.

**Resolution.** One owner question.

**Materiality.** HIGH.

**Uncertainty.** The meaning is unknown.

### P00-19 — deductive
**Statement.** Under the inherited rules, the strongest durability statement FrankenChemistry can make for
"won't turn sticky over time" without breaching FrankenSim discipline is regime-bounded and mechanism-
conditional. It would be a comparison such as "within stress protocol P and regime R, assuming mechanism M,
formulation A's modelled tack-onset proxy is later than B's", not a service-life prediction. The inherited
rules are:
- MR47: "Do not claim service-life prediction from a constitutive formula or one accelerated test" (E007;
  re-read at `MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1461`);
- automatic Validated-to-Estimated demotion outside the regime (E022);
- citation-only claims never Validated (`fs-matdb/CONTRACT.md:122-123`).

**Scope.** Claim ceiling now. It is not permanent.

**Evidence.** As cited, plus E042 (EXTERNAL-UNVERIFIED: Arrhenius extrapolation assumes one unchanged
mechanism).

**Bridge.** Field life lies outside any accelerated regime. Extrapolating to it would require exactly the
claim MR47 forbids.

**Assumptions.** FrankenChemistry inherits FrankenSim's discipline, as the primary question requires.

**Alternative check.** The rule forbids "one accelerated test". A multi-temperature campaign with mechanism-
change detection plus field-aged data could eventually support a Validated(regime) claim. That is an upgrade
path, not a defeater.

**Reversal.** A FrankenSim rule permitting life extrapolation, or an owner override of MR47 for this program.

**Materiality.** HIGH (loss 2; U5).

**Uncertainty.** Low, given the premises.

### P00-20 — observation
**Statement.** The convention "dependencies limited to the owner's Franken projects" is not uniform across
siblings. franken_textiles admits a maintainer-approved, pinned allowlist of non-Franken crates (serde
`=1.0.229`, spade `=2.15.1`, miniz_oxide, rayon `=1.12.0` "approved by the maintainer 2026-11-24",
wasm-bindgen; `franken_textiles/Cargo.toml:42-77`; plan `:645-651`). frankensim's own expansion beads say
"Franken-only dependencies".

**Scope.** Committed manifests.

**Evidence.** As cited.

**Bridge.** Whether non-Franken numeric crates are admissible for a molecular layer is an owner policy
choice. It changes the build cost of U2.

**Assumptions.** None.

**Alternative check.** Textiles may be an owner-granted exception rather than precedent. The comment wording
("approved by the maintainer") suggests a per-case exception.

**Resolution.** An owner ruling on the FrankenChemistry dependency policy.

**Materiality.** LOW-MEDIUM.

**Uncertainty.** Low.

### P00-21 — observation
**Statement.** A `path = "../frankensim/..."` dependency compiles whatever is in the shared working tree. At
the cutoff that tree had 190 (later 167) uncommitted paths, including `Cargo.lock` (+285/−89 lines) and
manifests of fs-la, fs-fft, fs-math, fs-ports, fs-system and others. Robotics guards against this by rule: no
admission PASS is recorded "while any sibling checkout or the repository working tree is dirty"
(`franken_robotics/DEPENDENCY_ADMISSION.md`, Admission Rules item 2, line 8). Mining's spike and robotics' oracle capture
use a separate clone or pinned commit.

**Scope.** The shared multi-agent `~/projects` layout.

**Evidence.** R3 (`git status --porcelain`, `git diff --stat Cargo.lock`) and the cited files.

**Bridge.** Reproducible FrankenChemistry builds need a pinned, separate frankensim checkout, whatever the
posture.

**Assumptions.** Agents keep editing frankensim on shared main, as the 7sga6 bead text instructs.

**Alternative check.** Git-rev dependencies avoid this, but they hit the out-of-repo `../../../frankensqlite`
and `../asupersync` paths (mining plan :6197). Siblings must then also be pinned clones in the same relative
layout.

**Reversal.** frankensim publishes self-contained crates or a vendored constellation.

**Materiality.** MEDIUM-HIGH (loss 1).

**Uncertainty.** Low.

### P00-22 — design_option (low confidence)
**Statement.** Option G for U3: the gym's primary unit is an *experiment request*. That is a formulation or
specimen (a matdb-shaped datum), a protocol (data, following the instruments-as-data precedent E029 and
kitchen E028), and a requested observable. The response is an `Evidence<T>` plus usage receipt. Campaigns are
ask/tell over requests, which could reuse fs-bo/fs-voi through the Tier-B airlock. Robotics `VecEnv`
semantics (explicit reset; terminated ≠ truncated; invalid = study error with weight zero; counted
infeasibles; discovery/confirmation data rights) would apply only where a real sequential process exists,
such as cure or aging schedules under control.

**Scope.** Agent-surface design. It is reversible early, costly later.

**Evidence.** E028, E029, E033, P00-14, P00-15, and the fs-bo and fs-voi CONTRACT headers (read).

**Bridge.** Most named tasks are evaluate-a-candidate problems, not control problems. A step API would add
episode semantics that the observable does not need.

**Assumptions.** Agents mainly propose candidates rather than control processes.

**Alternatives.** An environment-step API as the primary unit (E033). A typed study IR, as MOR_CASE U3 lists.

**Reversal.** The flagship journeys turn out to need closed-loop process control as the design variable, for
example a cure profile.

**Materiality.** MEDIUM (U3; loss 3).

**Uncertainty.** High. This is an option sketch from read contracts. Nothing was exercised.

---

## NULL OR BLOCKED SUB-RESULTS

- **Tier B compile health from an external workspace was not established.** Not attempted: the rch path
  policy refuses path deps outside the canonical root. A scratch copy of the 177-package closure plus
  sibling symlinks would be needed, and robotics' 649 s cold check suggests a near-timeout build.
  Cheapest resolving step: a scratch clone at a pinned frankensim rev containing a one-crate consumer of
  fs-material, run with `FRANKENSIM_DEPGRAPH_SALT` set under rch with the canonical root set to the scratch
  parent.
- **Apple Silicon (aarch64-apple-darwin) was not tested.** rch offloads to Linux workers. Cheapest step: a
  local check. That was deliberately not done, to respect the "use the rch shim" policy.
- **The licensed-dataset survey (A3/U6/UR-4) was not performed.** It is external and out of my bounded scope.
- **The owner's exact words (E002) were not inspectable.** UR-1 and UR-2 need owner answers.

---

## REPRODUCTION RECORD

The scratch root is `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/395f2f7d-bc20-42e3-902f-30854d7a1c3c/scratchpad`,
written `$S` below. `CARGO_TARGET_DIR=/Volumes/SANDISK_SSD/fchem-mor-p00-target`. No target repo was
modified. frankensim's `Cargo.lock` diff stat was identical before and after (+285/−89).

**Consumer probes (R1–R2b, R4–R7).**
- **R1.** `$S/probe`: a consumer with path deps into the live `frankensim/crates/{fs-qty,fs-evidence,
  fs-matdb,fs-thermochem}`. Ran `cargo tree -e normal --offline --prefix none`, which locked 8 packages.
  `cargo check` was refused by rch (RCH-E413, path outside the canonical root).
- **R2.** `$S/fsim-copy` = `git -C frankensim archive HEAD crates/{fs-qty,fs-blake3,fs-evidence,fs-obs,
  fs-ivl,fs-math,fs-matdb,fs-thermochem,fs-casebook,fs-propcheck} LICENSE rust-toolchain.toml`. Added a
  minimal hand-written workspace `Cargo.toml` (members = those 10, with `[workspace.package]` and
  `[workspace.lints]` copied from HEAD). `$S/probe2` is a consumer of the four crates via `../fsim-copy`.
  `cargo tree` gave the same 8 packages.
- **R2b.** In `$S/projects/frankensim` (git-archive of HEAD `crates apps xtask examples tests tools
  Cargo.toml Cargo.lock rust-toolchain.toml LICENSE`, plus symlinks `$S/projects/{asupersync,
  franken_networkx,franken_numpy,frankenscipy,frankensqlite,frankentorch}` pointing at the real siblings):
  `cargo tree --offline [--locked] -i asupersync` failed with `fsci-special = "=0.4.0"` versus 0.5.1.
- **R4.** Per-crate normal closures from `cargo tree -e normal -p <crate>` in the relaxed `$S/projects/
  frankensim` (see R8).
- **R5 (scratch-only edit).** Removed the `fsci-special` dev-dep line from `$S/fsim-copy/crates/fs-math/
  Cargo.toml` (HEAD line 19). This was needed because rch's materializer requires dev-dep paths. Then ran
  `RCH_CANONICAL_PROJECT_ROOT=$S timeout -k 10 900 cargo check --offline` in `$S/probe2`. The first attempt
  was refused (RCH-E330, worker disk budget). The retry finished on ovh-b with `exit=0` (14.04 s).
- **R6.** Set the toolchain to `nightly-2026-08-31` and ran `cargo check -v`, then again on hz4 with
  `exit=0`.
- **R7.** Added `$S/probe2/build.rs` that prints `rustc --version` as a cargo warning. Results:
  `PROBE_RUSTC=rustc 1.100.0-nightly (908501772 2026-08-30)` (hz4, exit=0) and `PROBE_RUSTC=rustc
  1.99.0-nightly (3659db0d3 2026-07-05)` (ovh-b, exit=0).

**Lock, resolution and closure (R3, R8–R10).**
- **R3.** `git show HEAD:Cargo.lock | grep -A4 '^name = "asupersync"'` gives one 0.6.2 entry with no source.
  The working-tree lock has 0.6.2 (registry, dependents: 8 fsqlite crates) and 0.7.0 (path, 24 fs-* crates).
  Also ran `git status --porcelain | wc -l` (190, later 167) and `git diff --stat Cargo.lock`.
- **R8 (scratch-only edit).** `$S/relax_fsci.py` rewrote `version = "=0.4.0"` to `">=0.4.0, <0.6.0"` for the
  fsci-* entries in the seven manifests listed in `$S/fsci-edited-files.txt`. This mirrors the uncommitted
  frankensim working-tree diff, saved as `$S/wt-manifests.diff`. `cargo tree --offline -e normal -i asupersync
  --depth 1` then showed a single asupersync 0.7.0 (dependents: fs-exec, fs-fft and the fsqlite crates).
  Classifying the pins with `git show HEAD:crates/<c>/Cargo.toml` showed all of them are `[dev-dependencies]`.
- **R9.** Per-crate tallies were the package count, the non-`fs-*` count, and asupersync/fsqlite presence,
  for fs-qty, fs-evidence, fs-matdb, fs-thermochem, fs-material, fs-ledger, fs-matdb-store, fs-uq, fs-bo,
  fs-opt and fs-surrogate. Also ran `cargo tree -p fs-material -i asupersync --depth 3`.
- **R10.** `grep -A1 '^name = "asupersync"$' <repo>/Cargo.lock` and the `^asupersync` manifest lines in
  fastmcp_rust, frankengraphdb, frankensearch, frankentorch, frankenscipy, frankensympy, franken_networkx,
  frankentui and franken_accounting.

**Corpus and tracker (R11–R14).**
- **R11.** For each `seed-v1` directory matching
  `foam|polyurethane|urethane|tpu|silicone|elastomer|rubber|coating|varnish|paint|pcm|paraffin|dowsil|sylgard|adhesive|sealant|potting|epoxy|acrylic|nylon|polycarbonate|abs-|pvc|ptfe|peek|polyprop|polyeth`,
  counted `^uncertainty` rows with and without `unstated`. Result: 54 packs, 0 stated, 346 rows.
- **R12.** Sample rows from maple-sycamore-spycher2008, dowsil-732-seven-day-cure, eps-nist-srm1453-2013 and
  rec-tpu-easyflex. Overall seed-v1 tally: 874 packs, 6,397 uncertainty rows, 6,218 unstated (reproduces
  E013).
- **R13.** `python3 -I` over `frankensim/.beads/issues.jsonl`: a title regex for polymer, foam, coating, cure
  and similar terms; direct reads of 7sga6, 7sga6.3, 7sga6.3.11, 7sga6.4, 7sga6.4.11 and 7sga6.5.3; status
  counts per 7sga6 subtree; the V&V corpus rows f85xj.4 and f85xj.4.1.
- **R14.** `python3 -I` dump of `capability-maturity.json`: 27 rows, `Counter({'L2': 17, 'L1': 10})`
  (reproduces E008).

**Not read, per local rules:** `franken_chemistry/planning/**`, other files in `.mor/.../raw/`, and
`.mor/.../STATE.md`.
