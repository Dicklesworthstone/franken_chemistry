# FrankenChemistry — Audited Multi-Mode Analysis

**Primary question:** What architecture, scope boundaries, consumption posture toward FrankenSim and the franken suite, and build order should FrankenChemistry adopt so that it delivers a bottom-up virtual chemistry and materials-science simulation system and "gym" (virtual chemistry experiments, materials analysis, and the design of new materials) that leverages and extends FrankenSim's materials database, while keeping FrankenSim's evidence discipline intact?

**Scope:** Architecture, physical scales and methods, data model, matdb extension, the gym, suite consumption, verification, flagship journeys and build order. Excluded: implementation code, wet-lab procurement, regulatory/toxicological/safety certification, commercial partners, pricing and business model.

**Decision horizon:** A 24–36 month build. The choices that cost most to reverse fall in the first quarter: consumption posture, core data model, crate boundaries, and the gym's unit of work.

**Project revision / evidence cutoff:** The target directory is greenfield (E001). Sibling repos were read at frankensim `6383b27a`, asupersync `f7ef0be3`, franken_mining `5f6659c3`, franken_accounting `13469530` and franken_robotics `5cc48c94`. Case cutoff: 2026-11-27 18:55 UTC. Audits finished 21:06–21:20 UTC. During the run frankensim HEAD moved to `0b3e0644`, with manifests, lock, toolchain, build scripts and `data/matdb` reported unchanged (C005, C012, C118); franken_robotics HEAD moved to `d3187709` (C036).

**Run ID:** 20261127T185330Z

---

## Bottom Line

**What appears true**

1. **FrankenSim's typed evidence core can be used today without taking on the suite's version churn.**
   - fs-qty, fs-evidence, fs-matdb and fs-thermochem resolve from an external workspace to an 8-crate closure inside the frankensim repo, or 11 crates with fs-voi, fs-vvreg and fs-surrogate.
   - The closure has no asupersync, fsqlite, registry or sibling packages, even as a git dependency pinned to a rev (C005, C006, C055, C057).
   - The only toolchain cost is a nightly that accepts `generic_const_exprs`. It need not match frankensim's exact nightly pin (C007, C008).
2. **Everything beyond that core is expensive, tied to a directory layout, and has not been compiled from outside.**
   - fs-material's LawNode seam, fs-bo, fs-porous, fs-ledger and fs-matdb-store need a pinned side-by-side checkout, a FrankenSim build salt, the `../asupersync` checkout, and a root `[patch]` for the fsqlite-backed crates.
   - Their closures run to about 175–250 packages. Pinning them to a git rev fails, and nobody has compiled them from an outside workspace (C015, C016, C046, C048, C050, C052, C061, C002).
3. **The case file's "two asupersync versions are linked today" came from a stale, uncommitted lock file.** The real hazard is semver skew across live sibling checkouts, and the suite is split today across `=0.5.0`, `=0.6.x`, `^0.6.2` and 0.7.0 (C010, C011, C018, C019).
4. **FrankenSim's materials database cannot calibrate any flagship polymer, foam or coating property.**
   - None of those packs has a stated uncertainty row, and every glass-transition (Tg) row is `unstated` (C025, C026, C118).
   - Tg values from different measurement methods share one property key (C122).
5. **The two flagship tasks stand at different points of readiness.**
   - **Soft-touch coating:** FrankenSim has the half that reads out properties of a fixed material state. It lacks the chain linking chemistry to stiffness: condensed-phase hydrolysis kinetics, network state to modulus, Tg as a function of water, migrant and network, and small-molecule uptake (C073, C075).
   - **Cooling foam:** the latent-capacity chain is the one most representable with existing FrankenSim modules (C079). Supercooling needs a new composite variant (C082).
6. **Within FrankenSim's per-run compute limit, only a few bottom-up methods earn their place.**
   - RULE 1.1 caps each run at 16 GiB, 8 cores and 1 hour (C096). Read as a per-run limit, it leaves no flagship quantity that all-atom MD can deliver at decision grade.
   - The affordable methods are tight-binding reaction barriers (for ranking only), network theory (only for formulations on the rubbery plateau) and continuum two-scale homogenisation (C114, C115, C105, C106, C109, C110).
7. **No claim can be called "validated" at the pinned commit.**
   - Literature compilations cap at "Estimated" however many rows they hold (C120, C121).
   - Accelerated aging in a hot temperature window can overstate life by one to three orders of magnitude, with near-chance power to detect the change of mechanism (C141, C142).
   - Within the horizon, durability outputs are early-checkpoint forecasts, not lifetimes (C144).

**What governs**

- **The owner's stated requirements (E002):** bottom-up simulation, a gym, materials analysis, and new-material design with two named tasks. The system is built on asupersync and the franken suite, and leverages and expands FrankenSim and its materials database.
- **FrankenSim's own rules, wherever its types and corpus are used:** RULE 1.1's per-run budget (C096); MR47's ban on predicting service life from one formula or one accelerated test (C042); and the maturity ladder, under which nothing may yet be called validated (C120).
- **Not owner rulings:** the five-item loss ordering is the lead agent's proposal (C001, HYPOTHESIS). No inspected artifact records an owner ruling on where expanded material data should live (C029 REJECTED, C030).

**What to do**

- **Commit now only to moves that hold under every plausible owner answer:**
  - use the Tier-A-like FrankenSim crates as exact git-rev dependencies (C038, C055);
  - reuse FrankenSim's evidence semantics and build only the missing pieces (C148, C147);
  - adopt the two-rung claim ladder, method-specific Tg identity and the durability evidence rules (C121, C124, C142);
  - write the pack emitter (the code that produces matdb data packs) so it works for either matdb destination (C030).
- **Gate in-process use of Tier B** on one probe crate (C002, C038).
- **Get owner rulings** on the open questions in the first quarter (Conditions and Pivotal Unknowns).

**What could reverse it**

- **The owner's reading of "bottom-up"** (C041), together with the RULE 1.1 ruling on chains of runs (C113) and the value choice on an MD lane (C116). If bottom-up means molecules-first in v1 and run campaigns are approved, molecular methods move onto the critical path.
- **The Tier B probe.** If it fails, fs-material and fs-bo go behind a process boundary or are lifted, that is, copied in with provenance (C038, C061).

### Recommended posture

**Action class:** EXPERIMENT_FIRST, with a ROBUST first leg.

- **Robust now:** the Tier-A-like consumption leg, reuse of FrankenSim's evidence semantics, and the claim-ladder and data-model rules. They rest on executed dependency resolutions and contract reads, and none depends on the open owner questions (C005, C057, C120, C124, C148).
- **Gated:** the rest of the architecture (Tier B use, which bottom-up methods get built, the first flagship, the matdb destination) turns on one cheap probe and a few owner rulings, all resolvable in the first quarter (C002, C030, C041, C113).

### Confidence basis

- **Consumption: High for dependency resolution, Moderate for compilation.** Two generation passes and an independent auditor re-ran `cargo tree`/`cargo metadata` from scratch consumers, from HEAD archives with no siblings, and through git-rev dependencies, and the counts reconcile (C005, C015, C048). Compile evidence for Tier A comes from recorded runs on Linux rch workers and franken_robotics' cold check; Apple Silicon, tests, clippy and any Tier B consumer build were not run (C007, C057, C002).
- **Physics gaps: Moderate.** Source and contract reads at a pinned commit plus bounded keyword sweeps; an absence claim can miss differently named code (C075, C078).
- **Compute budgets: Moderate for fit/no-fit verdicts, Low for magnitudes.** Re-measured on the same heavily loaded host, agreeing within 10–20%; cost on an unloaded host and extrapolation to other hardware are unmeasured (C099, C100). Every verdict clears its threshold by at least an order of magnitude except the single fast-quench Tg descriptor (C101, C114).
- **Statistical and durability arithmetic: High.** Independently recomputed. Inputs such as replicate scatter and whether polypropylene activation energies transfer to polyurethane are stated assumptions (C130, C141).
- **Owner values: Low.** No auditor could inspect the owner's session text (E002), so every owner-value item is a question, not a finding (C001, C041).

---

## Decision Contract

- **Decision owner / authority:** The project owner ratifies and the plan proposes (E002). Treating sibling repos as belonging to their maintainers is a case-file convention borrowed from franken_mining, not an owner statement (C029).
- **Success criterion:** A plan a fresh agent can implement without asking what something means, with load-bearing choices grounded in cited evidence and explicit no-claim boundaries (MOR_CASE).
- **Most costly errors** (lead-proposed and awaiting ratification, C001): (1) a substrate or posture that forces a rewrite; (2) claiming more predictive authority than the evidence supports; (3) scope explosion ("breadth death") with no end-to-end journey; (4) duplicating FrankenSim; (5) missing the molecular or mesoscale upside. The audit found that loss 4 is incurred through first-quarter choices about data architecture and crate boundaries, so it is not cheaply recoverable (C001).
- **Attributed values / obligations:** the E002 owner requirements; RULE 1.1 (C096); MR47 (E007, C042); FrankenSim's maturity and evidence contracts where its types are used (C120); and the owner's sole authority to approve bigger runs (C096, C113).
- **Project identity / non-negotiables:** pure memory-safe Rust; determinism classes; explicit budgets; provenance-complete ledgers; agent-first typed interfaces with structured refusals (E004, E030, E032). The rule "dependencies limited to the owner's Franken projects" is applied unevenly across siblings and is an open owner policy question (C043, C044).
- **Deployment / use context:** AI agents first, human experts equally (E004). Builds offload through rch, which refuses projects outside `~/projects` (C059).
- **Reversible choices:** git-rev pins and pinned clones (C014); the pack emitter's destination, if built to support both (C030); build order within each flagship (C089); MD as an optional lane (C116).

---

## Verified Material Findings and Decision Inputs

Load-bearing claims get full blocks; supporting claims are cited inline.

### C005 / C006 / C057 — The Tier A core can be used from outside with no coupling to sibling repos

**Status:** VERIFIED · **Type:** observation (C005), deductive (C006, C057) · **Novelty:** NOVEL · **Relevance:** Critical

**Supported statement:**

- From an external workspace at 6383b27, the normal+build closure of fs-qty, fs-evidence, fs-matdb and fs-thermochem is exactly 8 crates from the frankensim repo: no registry, git or sibling packages, no build scripts, no proc-macros.
- It resolves against a HEAD archive with no siblings present, against the live tree, and as a git dependency pinned to rev 6383b27. Adding fs-voi, fs-vvreg and fs-surrogate keeps it inside the repo at 11 packages (C005).
- So the case file's limitation L1 (a dual asupersync link) does not apply to such a consumer. It inherits only the nightly and, with bare path dependencies, drift in which source it compiles (C006).
- Cargo never resolves frankensim's dev-dependencies or root `[patch]` for an outside consumer, which is why the same archive that fails to resolve inside frankensim resolves from outside (C057).

- **Evidence:** E047, E074, E080, E017, E011.
- **Independent paths:** the P00 and P01 scratch resolutions; the auditor's re-resolution, including a no-sibling archive and a git-rev dependency (C005); franken_robotics' cold check, which included fs-qty (E050, via C007).
- **Scope:** dependency-resolution facts at 6383b27. Compile success comes from recorded executions (E048, E078, E079), not from the auditor (C057).
- **Defeater check:** a future commit could add a normal dependency edge into fs-exec or a sibling path (C006, C061).
- **Reversal condition:** a closure check at a rev bump shows packages outside the in-repo set (C061).
- **Action implication:** adopt git-rev consumption of the Tier-A-like set now (R001).

### C007 / C008 — The toolchain requirement is any nightly that accepts `generic_const_exprs`

**Status:** VERIFIED · **Type:** observation, deductive · **Novelty:** NOVEL · **Relevance:** High

**Supported statement:**

- fs-qty declares `#![feature(generic_const_exprs)]`, the only crate-level feature gate, so the core cannot build on stable. Recorded checks pass on nightly-2026-07-06 and nightly-2026-08-31 (C007).
- FrankenChemistry may therefore pin the suite nightly rather than frankensim's exact pin, and mining's toolchain reason for lifting does not hold for the Tier A core (C008).
- Matching frankensim's exact pin can shrink the pool of rch workers eligible to build (C060).

- **Evidence:** E049, E050, E062, E057, E079.
- **Scope:** two nightlies sampled; Apple Silicon, tests and clippy not run.
- **Defeater check:** a future nightly may stop accepting this incomplete feature. fs-qty's documented macro fallback has not landed (C009, HYPOTHESIS).
- **Action implication:** pin a suite nightly; treat stable as excluded while the feature gate remains (C007).

### C010 / C011 / C018 / C019 — The dual asupersync link is stale; the hazard is sibling version skew

**Status:** VERIFIED · **Type:** observation, causal, observation, deductive · **Novelty:** NOVEL · **Relevance:** Critical

**Supported statement:**

- The 0.6.2-plus-0.7.0 dual link in E011 exists only in frankensim's uncommitted working-tree lock. A fresh resolution of HEAD against the cutoff siblings yields one asupersync, 0.7.0 (C010).
- It arose because asupersync moved to 0.7.0 on 2026-11-21 while frankensqlite still required 0.6.2 until 2026-11-27, so unification depends on siblings staying semver-compatible with the patched path (C011).
- Across the suite, requirements are split today (C018): `=0.5.0`: franken_accounting; `=0.6.0`: frankengraphdb; `=0.6.2`: fastmcp_rust; `^0.6.2`: frankensearch; 0.7.0: frankensim, frankentorch, frankenscipy, frankentui, franken_robotics.
- A workspace that links frankensim Tier B with crates from fastmcp_rust, frankengraphdb or franken_accounting gets at least two asupersync packages. This was demonstrated for fs-material plus fastmcp-core (C019).

- **Evidence:** E011, E051, E052, E054, E059, E077.
- **Independent paths:** lock inspection at HEAD and in the working tree; a fresh resolution; a commit trace of the sibling version bump (C010, C011).
- **Defeater check:** another agent may refresh the working-tree lock at any time (C010).
- **Reversal condition:** any sibling requiring ^0.6 or ^0.8 reopens the split (C011).
- **Action implication:** pin frankensim and its siblings as a set for any posture that touches Tier B (C013). Keep a fastmcp_rust MCP server in its own workspace or process while it stays on 0.6.x (C019, R003).

### C015 / C048 / C016 / C046 / C050 / C052 — Tier B is costly, needs the side-by-side layout, and is uncompiled

**Status:** VERIFIED · **Type:** observation, deductive, forecast · **Novelty:** NOVEL · **Relevance:** Critical

**Supported statement:**

- **Closures are large and pull in asupersync through fs-exec** (C015, C048):

  | Crate | Packages |
  |---|---|
  | fs-material | 177 (in-workspace, normal edges) / 183 (external consumer, normal+build) |
  | fs-bo | 174 |
  | fs-uq | 176 |
  | fs-ledger | 202–216 |
  | fs-matdb-store | 232–246 |

- **fs-la's build script imposes a salt and a layout.** It panics unless a depgraph salt or receipt is set, and it reads frankensim's Cargo.toml, Cargo.lock, constellation.lock and the `../asupersync` sources. Every consumer of fs-material, fs-porous, fs-matdb-store, fs-bo, fs-uq or fs-gas must supply its own salt and keep the side-by-side layout (C016, C052).
- **Git-rev pinning fails** for crates that reach siblings by relative path (C046).
- **fsqlite-backed crates need the root patch copied in.** Without the root `[patch.crates-io]` they resolve two asupersync package IDs; with it, one (C048, C049, C050). Unpatched, they are forecast to link both copies silently rather than fail (C051, PARTIALLY_SUPPORTED).

- **Evidence:** E055, E056, E057, E072, E075, E080, E050.
- **Independent paths:** P00's in-workspace resolution; P01's external-consumer resolution; the auditor's reconciliation of both (C015, C048); franken_robotics' independent salt control (E050, E057).
- **Scope:** default features, dependency resolution only. No consumer compile was run, because rch refused a consumer outside `~/projects` (C002, C059).
- **Defeater check:** fs-voi is a counterexample to "every Tier B entry pulls in fs-exec": its closure is 6 in-repo packages (C017, C036).
- **Reversal condition:** the C002 probe (one consumer under `~/projects/franken_chemistry`, salt set, one asupersync ID) passes or fails.
- **Action implication:** do not make fs-material, fs-bo, fs-ledger or fs-matdb-store a hard first-quarter dependency before the probe (R002).

**Related build-state findings:**

- frankensim HEAD does not resolve as its own workspace against today's siblings, because of `=0.4.0` fsci dev-dependency pins (C012).
- Its committed lock is missing two members (C056).
- Its constellation.lock matches none of the revisions actually built, and the build does not enforce it (C058).
- The shared checkout is continuously dirty, so bare path dependencies compile whatever is uncommitted at that moment (C014, C045).
- The only path-consumption precedent, franken_robotics, has a development build but no recorded formal admission pass (C020).

### C021 / C022 — Three technical routes to "extend matdb"; only one enforces licence policy

**Status:** VERIFIED (C021), PARTIALLY_SUPPORTED (C022) · **Type:** observation, design_option · **Novelty:** NOVEL · **Relevance:** High

**Supported statement:**

- fs-matdb exposes public constructors and canonical wire codecs, so an external crate depending only on fs-matdb can in principle emit and verify packs.
- fs-matdb-store ingests any pack whose licence fields are non-empty. The xtask TSV compiler, which is not a library, is the one place that requires `redistribution` to equal `permitted` (C021).
- The three routes are: (1) upstream TSV through xtask; (2) an external emitter using the public API; (3) a re-implemented format with its own seal, as mining did. The external emitter bypasses xtask's licence and normalization policy unless replicated (C022).

- **Evidence:** E061, E062, E142, E023.
- **Scope:** no pack round-trip was executed (C021).
- **Action implication:** if route 2 is chosen, replicate xtask's checks (C022). Until the owner answers C030, write the emitter so either destination works (C030).

### C025 / C026 / C118 / C122 — The corpus cannot calibrate flagship properties, and "Tg" is not one quantity

**Status:** VERIFIED (C025, C118, C122), PARTIALLY_SUPPORTED (C026) · **Type:** observation, deductive · **Novelty:** ELABORATED_KNOWN (C025, C026, C118), NOVEL (C122) · **Relevance:** Critical

**Supported statement:**

- **No stated uncertainty in the relevant packs.** No polymer, foam, urethane, TPU, silicone, elastomer, rubber, coating, varnish, adhesive, sealant, potting or epoxy pack in seed-v1 has a stated uncertainty row (C025). Corpus-wide, 6,218 of 6,397 uncertainty rows are `unstated`, reproduced exactly three times (C032).
- **That gap cannot be coded around.** An `Unstated` uncertainty is a numerical no-claim that cannot be promoted toward Validated. Data with stated uncertainty is therefore a necessary input that simulator code cannot replace, needed alongside model code rather than instead of it (C026).
- **All five matdb Tg scalars are `unstated`** (C118).
- **Tg depends on how it is measured, but matdb stores it under one key.** Tg varies with method and specimen by up to about 20 K generally and about 41 K across techniques for one thermoset, yet a DMA value and a method-unstated value share the key `glass_transition_temperature`, because the key is (name, dims) (C122, C123).

- **Evidence:** E013, E064, E065, E144, E124, E132, E147.
- **Action implication:** acquire data with stated uncertainty in parallel with model code (C026). Make method, rate, frequency and specimen geometry part of a quantity's identity or mandatory axes (C124, R006).

### C073 / C075 — For the soft-touch coating, the readout exists and the causal middle does not

**Status:** VERIFIED · **Type:** observation · **Novelty:** ELABORATED_KNOWN · **Relevance:** Critical

**Supported statement:**

- **What FrankenSim has: the readout half for a fixed material state** (C073): fractional Zener and Prony viscoelastic laws that refuse out-of-band evaluation; a source-bound viscoelastic film law; a WLF/Arrhenius temperature shift; moisture sorption and diffusion; a scalar diffusion operator with a source term; JKR and Maugis-Dugdale adhesive contact; cohesive damage.
- **What is absent: every link from chemistry to modulus that task (a) needs** (C075): condensed-phase autocatalytic hydrolysis; a law mapping network state to modulus; Tg as a function of water content, migrant and network state; small-molecule uptake in a crosslinked network; a film law whose state can change; rate-dependent adhesion; any soft-touch PU pack or aging series.
- **One reusable piece:** a public binary Gordon-Taylor function in fs-porous covers the water-only Tg term (C075).

- **Evidence:** E101–E105, E019, E026.
- **Scope:** module docs, signatures and bounded keyword sweeps; nothing executed.
- **Defeater check:** a keyword sweep can miss differently named code (C075).
- **Action implication:** the causal middle is new physics FrankenChemistry must supply. Where it lives is a crate-boundary decision (C076, R009).

**Readout caveats:**

- The film law has a fixed state and refuses out-of-band frequencies, so a 1 Hz, 32 °C readout needs either a soft-touch fit at skin temperature or a new seam that attaches a temperature/moisture shift (C074).
- The law takes Young's modulus, so a Dahlquist tack readout must convert the 0.1 MPa shear threshold explicitly or misplace onset by about 3x (C069).
- Whether tack felt on skin follows a modulus threshold at all is untested (C070).

### C064 / C065 / C066 / C067 — Which degradation chains are sourced, and what state they require

**Status:** VERIFIED · **Type:** causal (C064–C066), deductive (C067) · **Novelty:** ELABORATED_KNOWN (C064), NOVEL (C065–C067) · **Relevance:** High

**Supported statement:**

- **Hydrolysis chain (C064).** For polyester-polyol polyurethanes, a sourced chain runs from water uptake through autocatalytic ester hydrolysis and chain scission to higher chain mobility and only partial recovery. Under severe exposure the result is "a viscous, tacky substance". The step to tack felt on a film is inferred, and all the evidence is bulk Estane or 70–95 °C exposure.
- **Organics chain (C065).** User-applied organics (suntan lotion, DEET, creams) soften soft-feel films, and one patent links sebum and skin-cream components to tack in PU-urea parts.
- **Water's two effects (C066).** Absorbed water lowers modulus partly reversibly, while chain scission leaves an irreversible remainder.
- **Required model state (C067).** A tack simulation must carry water content, network state and non-volatile migrant as separate state variables, or it cannot tell degradation from plasticization.
- **Case-file correction (C066).** The characterised soft-feel film has Tg values of −39 °C and 57 °C; the case file's 37 °C is a transcription error.

- **Evidence:** E083–E088, E095, E096, E092.
- **Independent paths:** the Estane sources share one material lineage and are not independent of each other. The Bayer patent is an independent lineage, and the auditor re-fetched separately (C064).
- **Reversal condition:** for a formulation, humidity-only, contaminant-free exposure produces no irreversible change while tack still appears in service (C064).
- **Action implication:** ester hydrolysis is the natural candidate for MR47's "one bounded sourced mechanism", and it still licenses no service-life claim (C064, C089). Polyol class gates the chain and is unknown (C092).

### C077 / C079 / C082 / C090 — For the cooling foam, latent capacity is representable and supercooling is new code

**Status:** VERIFIED · **Type:** causal, deductive, question (answered), design_option · **Novelty:** ELABORATED_KNOWN (C077), NOVEL (C079, C082, C090) · **Relevance:** High

**Supported statement:**

- **Latent capacity is a capacity limit, not aging (C077).** A PCM (phase-change material) foam absorbs latent heat only until the PCM in the contact zone has melted, then falls back to sensible storage and conduction until it refreezes. This is separate from supercooling and from capsule loss, and initial cool touch (Qmax) is a different quantity again.
- **It is the most representable chain (C078, C079).** Given authored data, latent-capacity exhaustion is best covered by existing modules: PcmComposite calorics, PCM-composite conduction bounds and the effusivity partition. The gaps are a skin-contact protocol, a PCM pack and a foam conductivity law.
- **Supercooling needs new code (C081, C082).** PcmComposite takes an equilibrium enthalpy curve and has no slot for an internal variable, so supercooling needs a new composite variant.
- **Minimal model set (C090).** Reuse: PCM calorics, contact effusivity and visco-hyperelasticity; Add: a finite-rate crystal fraction, cellular-solid conduction and a moisture shift; Add conditionally: a chemical-set law.

- **Evidence:** E090, E091, E105, E106, E107.
- **Scope:** representability judged from interfaces; nothing compiled.
- **Defeater check:** the dual-network chemical-set law in C090 is only partly supported, because E094 attributes compression set to cell-structure collapse instead (C086).
- **Action implication:** latent-capacity exhaustion is a candidate first end-to-end journey (C079), depending on what "cooling" means to the owner (C095).

### C096 / C114 / C115 — What bottom-up methods buy under RULE 1.1

**Status:** VERIFIED (C096), PARTIALLY_SUPPORTED (C114, C115) · **Type:** observation, design_option, deductive · **Novelty:** ELABORATED_KNOWN (C096), NOVEL (C114, C115) · **Relevance:** Critical

**Supported statement:**

- **The rule (C096).** RULE 1.1 caps every run, builds and tests included, at 16 GiB, 8 cores and 1 hour. Bigger runs need the owner's written approval, and "when a check would need more ..., the answer is a cheaper method ..., not a bigger run".
- **What fits within one run** (C114):

  | Quantity | Method | Verdict | Source |
  |---|---|---|---|
  | Tg | All-atom stepwise cooling | Does not fit | C101 |
  | Tg | Single fast quench | Fits only at GROMACS-class efficiency; descriptor needs per-family calibration | C101, C102 |
  | Migrant diffusivity, 300–340 K | All-atom MD | Does not fit | C103, C104 |
  | Reaction barriers | GFN2-class tight-binding, per pathway | Fits; error (median 2.67 kcal/mol, 88x in rate at 300 K) limits it to ranking within a calibrated family | C105, C106 |
  | Storage modulus at 1 Hz | MD stress relaxation | Structurally out of reach, about 7.5–8.2 decades beyond one run | C107 |
  | Storage modulus at 1 Hz | Network theory | Rubbery plateau only, which the one sourced soft-feel film does not satisfy | C108, C109 |
  | Storage modulus at 1 Hz | DMA fits with fs-material laws | The authority inside the measured band | C114 |
  | Conductivity and effusivity | Two-scale voxel homogenisation | Fits | C110, C112 |

- **MD's role (C115, C100, C097).** Under the per-run reading, all-atom MD delivers no flagship quantity at decision grade. Part of its gap to GROMACS-class speed is mixed precision and cutoff choice, which a pure-Rust kernel could adopt.

- **Evidence:** E108, E113–E123, E109, E110.
- **Independent paths:** the auditor re-implemented and re-measured the benchmarks on the same host, agreeing within about 10–20% (C099); external throughput anchors re-fetched (C100).
- **Scope:** loaded host; cross-hardware extrapolation; long-range-electrostatics (PME) cost multiplier unmeasured (C100). Whether "8 cores" covers GPU use is unaddressed (C097).
- **Defeater check:** Odegard et al. report accurate thermoset Tg from MD without a cooling-rate correction (C102).
- **Reversal condition:** the owner's rulings on chains of runs (C113) and on an MD lane (C116). MD Tg may also graduate to a within-family estimator if its residual SD is at most 10 K (C102).
- **Action implication:** keep MD engine work off the default path. If it is kept as a lane, build a mixed-precision kernel first (C115, R011).

### C120 / C121 / C149 — No "validated" claim is reachable at the pinned commit

**Status:** VERIFIED · **Type:** deductive, design_option, question · **Novelty:** ELABORATED_KNOWN (C120, C149), NOVEL (C121) · **Relevance:** Critical

**Supported statement:**

- **Literature caps at Estimated (C120).** A property benchmark built from literature compilations cannot carry a physical cap above Estimated, because fs-vvreg requires retained original raw data and complete controlled-experiment metadata for anything higher. At the pin, nothing mints Validated for any data: there is no authenticated anchor type, and the default admission verifier denies everything.
- **Two rungs are needed (C121):** "Estimated, benchmark-scored", scored on a preregistered literature blind set and never called validated; "Validated(regime, dataset)", declared but unreachable unless upstream builds the admission path.
- **Raw data alone is not enough (C149).** Even with raw-retained data, maturity level L4 also needs FrankenSim's corpus registry, an admission verifier and quantified model-form discrepancy.

- **Evidence:** E138, E139, E065, E067.
- **Scope:** a contract reading; upstream may add an admission path during the horizon (C120).
- **Defeater check:** a curated set of primary papers with deposited raw files could satisfy the raw-retention rule, but that is a raw-data corpus, not a compilation (C120). On what already exists upstream, see the e04 row under Conditions and Pivotal Unknowns (C031, C033).
- **Action implication:** "Validated Tg prediction" cannot appear in any first-year milestone (C120). Adopt both rungs, with rung (b)'s upstream dependency recorded as a breakpoint (C121, R005).

### C140 / C141 / C142 / C144 — Accelerated aging misleads in the unsafe direction

**Status:** VERIFIED · **Type:** observation, deductive, recommendation, deductive · **Novelty:** ELABORATED_KNOWN (C140), NOVEL (C141, C142, C144) · **Relevance:** Critical

**Supported statement:**

- **The literature (C140).** Celina, Gillen & Assink document non-Arrhenius curvature from two competing reactions. In polypropylene the crossover is near 83 °C, and the low-temperature process has an activation energy of 35–50 kJ/mol. IEC 60216-1 requires that no transition occur in the range studied.
- **The consequence (C141).** With two channels crossing at 83 °C, a single-Arrhenius fit over 110/125/140 °C extrapolated to 25 °C overstates life by 50–332x, while the curvature test has power of only 0.053–0.068. Cooler windows shrink both the bias and the blind spot.
- **The rule (C142).** A passed in-window linearity test is not evidence of a single mechanism unless its power against a stated competing-channel alternative is reported.
- **The horizon (C144).** Within 24–36 months, lifetime endpoints resolve only for modest temperature steps, so early-checkpoint forecasts are the main scorable output.
- **What FrankenSim's rules allow (C042).** The strongest durability statement is a comparison bounded to the tested regime and conditional on the mechanism. An extrapolated life is at most Estimated.

- **Evidence:** E129, E130, E131, E146, E007.
- **Scope:** replicate scatter is assumed; whether polypropylene values transfer to PU coatings is unverified (C141).
- **Action implication:** adopt C142 as an evidence rule. Durability deliverables within the horizon are early-checkpoint forecasts (C144, R008).

### Additional decision inputs

- **Evidence semantics already exist upstream** (C147, C119, C126, C134, C145). **Present:** calibration splits, preregistered metrics, confidence colours with automatic demotion, a typed repeatability summary, partition ledgers, exact-identity taint checks, betting e-processes, and a Bernoulli mixture confidence sequence. **Absent:** reproducibility and between-lab random-effect uncertainty; population-level model discrepancy; CRPS, interval and Brier scoring; an authenticated "registered-before" time witness; de-duplication by source lineage across compilations.
- **fs-vvreg can be a direct dependency.** It has a Tier-A-like footprint and contains a generic dataset boundary and a purpose-typed partition ledger, not only instrument schemas (C034).
- **Reference error has structure.** Within-lab scatter understates single-lab reference error by about 2–6x, depending on calibration control. The noise floor should be stated per calibration regime: about 1.9 K for controlled DMA on an amorphous thermoplastic, versus 4.4–8.4 K for composites (C125, C127). A 5 K tolerance stays feasible for amorphous DSC/DMA anchors (C129).
- **Sample sizes.** Zero-failure promotion needs 14, 29 or 59 independent clusters for a target success rate of 0.80, 0.90 or 0.95 at γ 0.05. Exact-binomial power does not rise monotonically with n, and anytime-valid promotion through fs-eproc needs about twice the fixed-n count (C130).
- **Open compilations are neither independent nor cleared for use.** Four of PolyMetriX's nine sources derive from the Bicerano handbook, polyurethanes are 1.7% of its classes, and the Open Polymer Challenge labels are all MD-derived (C133, C136). PoLyInfo forbids bulk acquisition and redistribution without NIMS permission, and PolyMetriX's CC BY 4.0 licence does not certify its upstream sources (C138, C139).
- **Upstream overlap on foam data.** Open FrankenSim item 7sga6.4.11 covers flexible-PU-foam compression, relaxation and thermal data, so foam data built on the FrankenChemistry side would duplicate it unless coordinated. A model predicting foam properties from formulation lies outside that item (C027, C028). The 7sga6 items have been idle since 2026-10-16, and maintainer intent is unrecorded (C004).
- **fs-material's LawNode seam is a real external extension point.** It is public and unsealed, fs-couple's tests already build graphs of externally defined nodes, and the enumeration ratchet counts only fs-material's and fs-couple's own surfaces. Using it carries Tier B costs, and maintainers have not endorsed it (C023, C024).
- **No gym code exists to reuse.** franken_robotics has no frob-learn crate, its VecEnv API is a design sketch, and its design records note errors in the suite's only PPO update. fs-bo (Tier B) and fs-voi (direct) are the available campaign substrate (C036, C037).
- **How kinetics can be encoded.** kinetics-v1 holds exactly one first-order reaction per artifact, so a competing-channel aging law needs constitutive-v1 or a new family plus an evaluator on the consumer side (C146).
- **Foam conduction fits the budget at two scales.** Two-scale voxel homogenisation needs about 1 GiB and minutes, while a 3 mm capsule-resolved RVE (representative volume element) does not fit (C110); fs-conduction's assembled sparse-matrix route caps near 5e7 nodes in 16 GiB (C110). Homogenised contact predictions near 1 s are unestablished, because heat penetration depth is comparable to cell size (C111, C112).

---

## Conditions and Pivotal Unknowns

The first five rows are owner questions that no agent can answer. The `e04` row is a semantic ambiguity between two audited claims; the conflict screen classified it as not genuine.

| Claim ID | Unknown or condition | Why pivotal | Current evidence | Cheapest resolving step | Decision under each branch |
|---|---|---|---|---|---|
| C041 | **"Bottom-up" meaning.** Does it mean (i) atoms and molecules upward, with a molecular layer mandatory in v1, or (ii) mechanism- and physics-first rather than data-fit-first, with molecular methods as later or parameter-source lanes? | Decides whether molecular crates are on the v1 critical path | MOR_CASE records only "bottom-up simulation", and E002 was not inspectable (C041). The budgets give MD no single-run flagship role (C115) | One owner question, asked with C030 and C044 (C041) | (i) MD and tight-binding enter v1, so the C113/C116 rulings and a mixed-precision kernel (C115) become prerequisites. (ii) Continuum chains plus tight-binding ranking and network theory come first, with molecular methods as parameter-source lanes (C114) |
| C030 | **"Expand matdb" meaning.** Which reading of "leverage and expand FrankenSim's materials database" governs: (a) data lands in frankensim's corpus through upstream asks or PRs; (b) FrankenChemistry holds its own sealed matdb-format corpus; or (c) a hybrid staging corpus emitted through the public fs-matdb API, then upstreamed? | Losses 1 and 4; first-quarter data architecture | No owner ruling exists; the 7sga6 guidance was written by an agent and applies to frankensim (C029, C030). Route (c) is open but bypasses xtask's licence gate unless replicated (C022) | One owner question (C030) | (a) Route through xtask and coordinate with 7sga6 (C028). (b) Own seal plus a replicated licence gate (C022). (c) Emitter with xtask-equivalent checks. Until answered, build the emitter so either destination works (C030) |
| C113 | **RULE 1.1 restart-chain ruling.** Does a campaign of sequential runs, each within 1 h, 8 cores and 16 GiB, count as one "bigger run" needing written approval, or does "a cheaper method, not a bigger run" rule it out as a default path? | Decides whether an MD engine has any consumer within the default budget | The rule limits each run and says nothing about campaigns. Stepwise Tg needs 8–74 runs per replica; a Bujok-type diffusion study needs 234 or more (C113) | Owner ruling; no agent can grant it (C113) | Allowed: MD descriptors become schedulable lanes. Disallowed: MD stays off the default path (C115) |
| C116 | **MD lane.** Should an MD method be carried regardless of budget, for example as a research lane under FrankenSim's cap of five moonshot lanes? | Sets whether MD engine work enters the plan at all | A value choice under E002; the budget arithmetic constrains only default-path use (C116) | Owner ruling, together with C041 (C116) | Yes: a research lane under the moonshot cap. No: MD is excluded from v1 |
| C001 | **Loss ordering.** Does the owner ratify the five-item loss ordering? | Sets how posture choices are weighed against scope choices | Constructed by the lead agent; loss 4 is not cheaply recoverable (C001, HYPOTHESIS) | Owner ratification or amendment (C001) | Ratified: the weighting in this report stands. Amended: re-rank R001–R013 |
| C044 | **Dependency policy.** Are non-Franken crates admissible under a pinned, owner-approved allowlist (as in franken_textiles), or does "Franken-only" bind for direct dependencies? | Low to medium impact, unless a molecular method lands in v1 | Textiles admits an approved allowlist; frankensim's work items say Franken-only; 182 registry packages already arrive indirectly through asupersync and fsqlite (C043, C044) | Owner question (C044) | Allowlist: numeric crates are available for molecular methods. Franken-only: molecular numerics are built natively |
| C095 | **"Cooling" meaning.** Does it mean the initial cool touch (effusivity, Qmax) or sustained heat absorption (latent capacity)? | Decides which observable task (b) is scored on, and whether the homogenised contact model is fit for purpose | These are different observables with different chains (C077, C095). Homogenised contact near 1 s is unestablished (C111, C112) | One owner question (C095) | Sustained absorption: the latent-capacity journey runs on existing modules (C079). Initial touch: a measured contact transient must come before the homogenised model is used (C112) |
| C092, C094 | **Material specifications.** What polyol and crosslinker class does the coating use? What PCM type, capsule size and nucleating agent does the foam use, and does compression cycling damage capsules? | Polyol class gates the hydrolysis chain. The PCM specification decides whether the capacity, supercooling or capsule chain dominates | Polyester-PUD binders turned tacky, while a crosslinked ether-PU showed negligible cleavage within a year (C092). Capsule diameter and nucleating agent matter (C094) | Owner specification, plus DSC and SEM before and after cycling (C094) | Ester polyol: hydrolysis is a first-class chain (C064). Ether or carbonate: plasticization and organics uptake dominate (C065, C066) |
| C149, C003 | **Data source.** Which partner, open raw-data repository or owner-run lab will supply enough independent, method-matched, raw-retained measurements in one regime? Do licensed data with stated uncertainty exist for the flagship observables at all? | Decides whether any milestone can exceed Estimated, and sizes the corpus | Needs 14–29 independent clusters at minimum depending on the target success rate, and about twice that for anytime-valid promotion (C149). No survey for the flagship observables exists (C003). Wet lab is excluded | The owner names a source or accepts the Estimated ceiling (C149); a licence-aware dataset survey (C003) | Source named: plan a raw-retained corpus. None: the highest honest rung is "Estimated, benchmark-scored" (C121) |
| C042 | **Extrapolation policy.** Should extrapolating below the lowest tested temperature be an explicit no-claim, or allowed as an Estimated life? | Loss 2 | FrankenSim's rules cap an extrapolated life at Estimated but do not forbid it; a no-claim is an owner policy choice (C042) | Owner decision (C042) | No-claim: regime-bounded comparisons only. Allowed: label the life Estimated and apply C142's power reporting |
| C002 | **Tier B compile health.** Do an fs-material/fs-bo consumer and a patched wide consumer compile under `~/projects/franken_chemistry` with the salt set and one asupersync ID, and at what cost? | Decides in-process use versus an airlock or process boundary (loss 1) | Evidence is at the dependency-resolution level only; rch refuses consumers outside `~/projects` (C002, C059) | A two-file probe crate under `~/projects/franken_chemistry`, after workspace approval, running `cargo tree` and `cargo check` through rch (C002) | Pass: Tier B in-process behind one airlock crate (C038). Fail: process boundary or lift (C038, C061) |
| C004 | **Maintainer acceptance.** Will FrankenSim maintainers accept chemistry packs and crates, and when will the 7sga6 items move? | Where hydrolysis kinetics and mixing thermodynamics live (C076); risk of duplicating foam data (C028) | Items are open and have been idle since 2026-10-16 (C004, C027) | Ask the maintainers before building foam or elastomer data (C004) | Accepted: upstream placement. Refused or stalled: FrankenChemistry-local crates attached through LawNode (C024, C076) |
| C039 | **Molecular payoff.** Does any molecular or electronic-structure method beat a data-plus-continuum baseline on a named flagship observable in the first journey? | Decides whether molecular crates earn their place | No per-flagship requirement trace exists (C039); C040 is a HYPOTHESIS | Write the trace: observable, then parameters, then data, then gap (C039) | Beats the baseline: commit the method. Does not: keep it as a parameter-source lane (C040) |
| C070, C093 | **Tack readout validity.** Does tack felt on skin follow G′ at about 1 Hz and 32–37 °C? Has a calibrated scission-to-network-to-G′ relation been established for soft-feel films? | Whether the tack readout is valid | The Dahlquist criterion is defined for pressure-sensitive adhesives against rigid probes, and in one study instrument haptics did not correlate with human subjects (C070). No calibrated relation was found (C093) | Paired DMA, human tack panels and probe-tack tests (C070) | Holds: the modulus-margin observable stands. Fails: the readout needs a surface-liquid-layer or migrant term (C068) |
| C031 vs C120 | **`e04` registry ambiguity.** Is fs-vvreg's corpus module "the e04 registry"? | Decides what upstream work the Validated rung waits on | fs-vvreg contains a dataset boundary and partition ledger, and 7 of 9 f85xj.4 work items are closed (C031, C033). MATURITY_LEVELS.md still says the registry does not exist, and nothing mints Validated (C120, C147) | Synthesizer's suggestion: ask the frankensim maintainers, and check whether the capability-maturity corpus references resolve to `fs_vvreg::corpus` | Under either reading, reuse the dataset schema (C033, C035), and record the admission verifier and the open Level D/E protocol items as the upstream breakpoints (C031, C121) |

---

## Recommended Actions and Experiments

Every block below rests on an audited claim, and its status is stated. Where a block connects two audited claims, the connection is marked.

### R001 — Use the Tier-A-like crates as exact git-rev dependencies (ROBUST)

- **Canonical claim:** C038 leg 1 (design_option, PARTIALLY_SUPPORTED), bounded by C061 posture (A) (PARTIALLY_SUPPORTED) and C055 (VERIFIED).
- **Supporting claims:** C005, C006, C007, C008, C014, C045, C057 (VERIFIED); C054 (PARTIALLY_SUPPORTED).
- **What to do:** Depend on fs-qty, fs-evidence, fs-matdb and fs-thermochem, plus fs-voi, fs-vvreg and fs-surrogate as needed, by exact git rev or by path into a pinned clone. Never use a bare path into the shared `~/projects/frankensim` tree (C014, C038, C045).
- **Why:** The closure is in-repo and sibling-free, which limits loss-1 exposure to a nightly (C005, C006). Bare paths compile a continuously dirty tree (C045). Git consumption also caps frankensim's lint warnings (C054).
- **Prerequisite:** Pin a suite nightly that accepts `generic_const_exprs` (C007, C008).
- **Cost and reversibility:** Low, and reversible by switching to lifting. One recorded Tier A check took 14.04 s (E048).
- **Alternatives considered:** Lifting with provenance (mining, textiles); path consumption (robotics) (C020).
- **Reversal conditions:** The owner rules out nightly or pinned clones, or Tier A gains async or storage dependencies (C038), or the closure grows beyond the in-repo set (C061).
- **Acceptance test:** A closure check at every rev bump shows only the in-repo set (C061).
- **Next action:** Get owner approval for the workspace location under `~/projects`, which rch requires (C059).

### R002 — Gate Tier B on one probe crate (EXPERIMENT_FIRST)

- **Canonical claim:** C002 (question, PARTIALLY_SUPPORTED); C038 leg 2 and C061 postures (C)/(D) (PARTIALLY_SUPPORTED).
- **Supporting claims:** C015, C016, C023, C046, C048, C049, C050, C052 (VERIFIED); C024, C051 (PARTIALLY_SUPPORTED).
- **What to do:** Build a probe consumer of fs-material, then fs-bo, in a pinned side-by-side layout. Give it: its own `FRANKENSIM_DEPGRAPH_SALT`; the root `[patch.crates-io] asupersync`, if fsqlite-backed crates are included; a check that asserts exactly one asupersync package ID (C002, C050, C051, C052).
- **Why:** The LawNode seam is the obvious attachment point for laws derived from chemistry (C023, C024), but its cost of use has not been measured at compile level (C002).
- **Effect:** Pass: in-process use behind one airlock crate. Fail: a process boundary or lifting (C038).
- **Prerequisite:** R001's workspace under `~/projects` (C059).
- **Cost and reversibility:** Unmeasured. The only anchor is robotics' 649 s cold check of a different 45-crate set (C017). Reported, not audit-reproduced: 2.49 GB uploaded over 7 roots and 868.6 s, for an in-repo clean-overlay check of 8 crates (C059, E078). The probe is throwaway.
- **Alternatives considered:** A process boundary; lifting (C038, C061).
- **Reversal condition:** If formal admission passes cheaply, single-workspace consumption becomes viable (C038).
- **Acceptance test:** `cargo check` exits 0 with one asupersync package ID (C002).

### R003 — Keep any fastmcp_rust MCP server in its own workspace or process (CONDITIONAL)

- **Canonical claim:** C038 leg 3 (PARTIALLY_SUPPORTED); C019 (deductive, VERIFIED).
- **Why:** Linking Tier B with fastmcp-core resolves two asupersync packages even with the root patch (C019).
- **Holds while:** fastmcp_rust stays on asupersync 0.6.x. Moving it to 0.7 reverses this (C019).
- **Acceptance test:** Each workspace resolves a single asupersync package ID (C051).

### R004 — Reuse FrankenSim's evidence semantics and build only the missing pieces (ROBUST)

- **Canonical claim:** C148 (recommendation, PARTIALLY_SUPPORTED); C033 (PARTIALLY_SUPPORTED).
- **Supporting claims:** C119, C126, C134, C145 (VERIFIED); C034, C035, C147 (PARTIALLY_SUPPORTED).
- **What to do:** Carry claims in fs-evidence types, with no parallel confidence colour or ladder type. Add only the missing pieces and send the generic ones upstream as asks (C148): reproducibility and lab random-effect uncertainty; population-level model discrepancy; CRPS, interval and Brier scoring; a registered-before time witness; de-duplication by source lineage.
- **Why:** A parallel ladder duplicates existing code (loss 4) (C033, C148).
- **Linking note (synthesizer):** C148 says a Cargo dependency inherits the dual asupersync link (case-file rows L1/F6). For fs-evidence and fs-vvreg that premise is superseded: both are Tier-A-like and carry no asupersync (C006, C010, C034). fs-uq is Tier B (C015).
- **Cost:** Not estimated in the ledger. The set of missing pieces is bounded (C147).
- **Alternatives considered:** A lift or pattern posture that reuses the semantics with provenance (C148).
- **Reversal conditions:** An "absent" piece turns out to exist, or upstream refuses the asks (C148).
- **Acceptance test:** Claims carry fs-evidence types, with no parallel colour or ladder type (C148).
- **Next action:** Admit one chemistry dataset through fs-vvreg's corpus and partition layer (C035).

### R005 — Adopt the two-rung claim ladder, and separate promotion from monitoring (ROBUST)

- **Canonical claims:** C121 (design_option, VERIFIED); C131 (design_option, PARTIALLY_SUPPORTED); C132 (recommendation, VERIFIED).
- **Supporting claims:** C120, C130 (VERIFIED); C129 (PARTIALLY_SUPPORTED).
- **What to do:** **Rungs.** Name "Estimated, benchmark-scored" and "Validated(regime, dataset)" separately, and record rung (b)'s upstream dependency as a breakpoint (C121). **Promotion.** Promote within a regime by a one-sided lower confidence bound on per-unit success over independent held-out clusters. For joint control across regimes, use e-BH over e-values pointing in the promotion direction (C131). **Monitoring.** Use CoverageClaim/fcr_flag and DriftMonitor only for monitoring and demotion after promotion (C131). **Targets.** State first-year targets as a 0.8 success rate at n = 30, or n ≥ 37, independent clusters (C132).
- **Why:** Loss 2. Validated is unreachable at the pin (C120), and CoverageClaim tests the opposite null hypothesis from the one promotion needs (C131).
- **Cost:** Low for the ladder; the data cost is set by C149.
- **Alternatives considered:** A single count threshold, ruled out by C120 (C121).
- **Reversal conditions:** Upstream adds an equivalent rung (C121); FrankenSim adopts a different statistic, or a cluster ICC is measured (C132).
- **Acceptance test:** The registered lower bound meets the target on the frozen holdout (C132).

### R006 — Make method, rate and frequency part of property identity; carry repeatability and reproducibility (ROBUST, first-quarter)

- **Canonical claims:** C124 (design_option, VERIFIED); C128 (design_option, PARTIALLY_SUPPORTED).
- **Supporting claims:** C122, C123, C126 (VERIFIED); C125, C127 (PARTIALLY_SUPPORTED).
- **What to do:** Define `Tg_DSC_mid(q_h, q_c, history)` as the anchor quantity for linear amorphous bulk homopolymers. Keep the DMA Tg variants as separate quantities, with no pooling across methods without a registered transfer model. Take the default heating rate from the retrieved standard text (C124). Give every reference observation a method ID, a lab identity or independence group, a source for repeatability (σ_r) and a source for reproducibility (σ_R/σ_L). Reuse fs-evidence's RepeatabilitySummary for σ_r (C128).
- **Why:** Rate and method effects are the same order as 5–15 K tolerances (C123). Assuming zero reference error makes models look worse than they are (C127).
- **Cost and reversibility:** Representable today through method-named keys and validity axes. Re-keying existing matdb rows is an upstream corpus change, and the choice becomes costly to reverse once data accumulates (C124).
- **Reversal condition:** The interlab condition stated in C124 (C124).
- **Acceptance test:** The key and validity-axis change lands, and existing Tg rows re-key without loss (C124).

### R007 — Corpus controls and a licence audit before committing to any Tg corpus (ROBUST)

- **Canonical claims:** C137 (recommendation, VERIFIED); C139 (PARTIALLY_SUPPORTED).
- **Supporting claims:** C133, C134, C136, C138 (VERIFIED).
- **What to do:** Require four controls (C137): (1) a canonical polymer identity, which is new code; (2) a lineage key back to the primary reference; (3) splits grouped by family and source; (4) a CalibrationSplit blind holdout frozen before model work starts. Treat comparisons against Open Polymer Challenge labels as agreement between codes, not experiment (C136). Audit PolyMetriX's upstream licences and the legality of per-paper extraction before committing (C139).
- **Why:** Compilations re-introduce the same measurements, and exact-identity taint checks cannot certify independence (C134, C136).
- **Cost:** Lineage reconstruction is a task in its own right, of unknown effort, not a metadata join (C137).
- **Alternatives considered:** Random k-fold cross-validation on pooled compilations, which is optimistic for new chemistry (C136).
- **Acceptance test:** A lineage audit runs on a sample, for example 50 "Gold" polymers (C137).

### R008 — Durability evidence rules (ROBUST; C143 is CONDITIONAL on data)

- **Canonical claims:** C142 (recommendation, VERIFIED); C091 (design_option, VERIFIED); C143 (design_option, PARTIALLY_SUPPORTED).
- **Supporting claims:** C119, C140, C141, C144, C145 (VERIFIED); C042 (PARTIALLY_SUPPORTED).
- **What to do:** **Power reporting.** Report detector power against a stated competing-channel alternative whenever an in-window linearity test is cited (C142). **Forecast objects.** Register "durability forecast" objects, never "service life". Score them with proper per-regime scores, and hold out the lowest temperature as a flag for a change of mechanism. Registered-before timing needs a new external time witness (C143, C145). **Discriminating observations.** Use the cheapest ones as gym protocol candidates and ladder rungs, never as lifetimes (C091): **Coating:** dry-and-retest with a dry-control arm; a humidity/contaminant/light factorial; solvent extraction; DMA G′ at about 1 Hz and 32–37 °C. **Foam:** a session heat-flux trace; slow-rate DSC; DSC before and after compression cycling; a compression-set recovery series.
- **Why:** Loss 2 (C141; MR47 via C042).
- **Cost:** The scoring code is new (C119, C143).
- **Alternatives considered:** Field returns or retained-sample monitoring, capped at Estimated, which complement the protocol but cannot replace it (C143).
- **Reversal condition:** If no partner or public multi-temperature aging dataset exists, the durability lane is a declared no-claim (C143).
- **Acceptance test:** Every durability claim reports detector power against the registered alternative (C142).

### R009 — Soft-touch task physics: placement, state and order (CONDITIONAL)

- **Canonical claims:** C076, C089 (recommendations, PARTIALLY_SUPPORTED); C088 (design_option, PARTIALLY_SUPPORTED).
- **Supporting claims:** C064, C066, C067, C069, C073, C075, C146 (VERIFIED); C024, C074 (PARTIALLY_SUPPORTED).
- **Conditional on:** maintainer placement (C004) and the owner's priority for the build order (C089).
- **What to do:** **Placement (C076).** Supply the missing physics outside fs-material's ratcheted surface, attached through LawNode. Condensed-phase hydrolysis rate laws and polymer-solvent mixing free energy extend fs-thermochem, or get an explicit maintainer decision. Coupled transport, state and mechanics laws go into new domain-general crates. **State (C067, C088).** Carry water content, migrant and network state as separate variables. **Order (C089).** (1) Water plasticization, citing MR46; (2) Ester hydrolysis, MR47's first bounded mechanism; (3) Migrant uptake. If the owner wants MR47's acceptance early, hydrolysis goes first. **Data and seams (C074, C088).** Budget a soft-touch DMA pack at 32–37 °C and a temperature/moisture seam on the film law. **Encoding (C146).** Encode competing-channel aging laws as constitutive-v1 cards with a consumer-side evaluator.
- **Why:** Losses 1 and 4; the causal middle is absent (C075).
- **Cost:** The ordering is uncosted, and the seam cost is not estimated (C088, C089).
- **Alternatives considered:** Uniform new crates, which conflict with E006's ownership rule; hydrolysis first (C076, C089).
- **Reversal conditions:** Maintainers direct placement into existing modules (C076); owner priorities or data favour hydrolysis first (C089).
- **Acceptance test:** New crates land without ratchet increases and pass fs-material's admission gates (C076). Each step reproduces its discriminating observation on held-out exposures before the next starts (C089).

### R010 — Cooling-foam model set and conduction route (CONDITIONAL on C095 and C094)

- **Canonical claims:** C090 (design_option, VERIFIED); C112 (design_option, PARTIALLY_SUPPORTED).
- **Supporting claims:** C077, C078, C079, C081, C082, C085, C087, C098, C110 (VERIFIED); C084, C086, C111 (PARTIALLY_SUPPORTED).
- **What to do:** **Model set (C090).** Reuse PcmComposite calorics, contact effusivity and visco-hyperelasticity. Add a finite-rate crystal fraction as a new composite variant, plus cellular-solid conduction and a moisture shift. Add the chemical-set law only after a discriminating test against cell collapse (C086), and the capsule-damage variable only if the capsule chain is confirmed (C083). **Conduction (C112).** Compute effective conductivity and effusivity by two-scale voxel homogenisation, and use a homogenised 1-D or 2-D enthalpy transient for sustained absorption. Validate against a measured contact transient before using it at about 1 s. **Data (C098, C112).** Add cell and strut statistics as data.
- **Why:** This is the chain most representable with existing modules, and its conduction route fits the budget (C079, C110).
- **Cost:** About 1 GiB within one run, assuming unmeasured bandwidth and iteration counts (C110).
- **Alternatives considered:** A capsule-resolved single-scale RVE, which fits only up to about 2 mm with a matrix-free operator (C110, C112).
- **Reversal conditions:** A FrankenSim module proves missing beyond the listed gaps (C079). If the matrix-free operator is not built, retire the single-scale route (C112).
- **Acceptance test:** Each component reproduces its chain's discriminating observation (C090), and a measured RVE solve runs on the host (C112).

### R011 — Assign the bottom-up methods (CONDITIONAL on C041, C113, C116)

- **Canonical claims:** C114, C109 (design_options, PARTIALLY_SUPPORTED); C115 (deductive, PARTIALLY_SUPPORTED).
- **Supporting claims:** C096, C099, C101, C104, C106, C110 (VERIFIED); C100, C102, C103, C105, C107, C108 (PARTIALLY_SUPPORTED).
- **What to do, under the per-run reading of RULE 1.1:** **Tight-binding barriers,** per pathway, to rank linkages within a calibrated family. **Network theory** for formulations on the rubbery plateau. Use it only after confirming a measured Tg well below use temperature, and pair it with a Tg-shift law. **DMA fits** with existing fs-material laws as the authority inside the measured band. **Two-scale homogenisation** for conduction. **MD** only for calibrated descriptors, off the default path, with a mixed-precision kernel first if it is kept as a lane (C109, C114, C115). Do not count a LAPACK eigensolver as a 3–6x workflow gain (C105). Drop migrant diffusivity at service temperature and the 1 Hz storage modulus from MD's job list (C103, C107).
- **Why:** Weighs loss 3 against loss 5 under the RULE 1.1 budget (C096, C115).
- **Reversibility:** High. Methods can be added later as lanes (C116).
- **Alternatives considered:** MD on the default path, which does not fit a single run (C114).
- **Reversal conditions:** The owner approves campaigns or an MD lane (C113, C116), or MD Tg reaches a within-family residual SD of at most 10 K (C102).
- **Acceptance test:** Each assigned method delivers its quantity within one RULE 1.1 run (C114).

### R012 — Coordinate foam data upstream (ROBUST)

- **Canonical claim:** C028 (deductive, PARTIALLY_SUPPORTED), supported by C027 (VERIFIED) and C004 (VERIFIED question).
- **What to do:** Coordinate flexible-foam data with frankensim item 7sga6.4.11. Keep any model that predicts foam properties from formulation as a FrankenChemistry item or an fs-material extension. Ask the maintainers before building foam or elastomer data. Do not read the 7sga6 guidance as an owner ruling (C004, C027, C028).
- **Why:** Avoids loss 4 (C028).
- **Reversal condition:** The item's scope is revised upstream (C028).

### R013 — Gym: native agent surface, no RL dependency in v1, fs-vvreg partitions (ROBUST / EXPERIMENT_FIRST)

- **Canonical claims:** C037 (deductive, VERIFIED); C035 (design_option, PARTIALLY_SUPPORTED).
- **Supporting claims:** C034, C036 (PARTIALLY_SUPPORTED).
- **What to do:** Adopt robotics' gym semantics as design, but build the agent surface natively, with no RL dependency planned for v1 (C037). Use fs-vvreg's generic CorpusDataset and PartitionLedger for the split between discovery and confirmation. Prototype by admitting one chemistry dataset, for example a DSC Tg series, and querying it by purpose (C035). Use fs-voi directly and fs-bo through the Tier B airlock (C036). The proposed unit of work, an experiment request answered with Evidence plus a usage receipt, stays a HYPOTHESIS (C047; H002).
- **Why:** No gym code exists to reuse (C036, C037), and a parallel V&V ledger would be loss 4 (C035).
- **Reversal conditions:** If mandatory fields such as the sensor roster or geometry cannot represent chemistry protocols, reuse the discipline only (C035). If robotics adds frob-learn, revisit (C037).
- **Acceptance test:** The context-of-use box expresses the observable's regime (C035).

---

## Synthesized recommendations (independently audited)

They connect audited claims into actions that no single audited claim states. Each now has its own claim ID and an independent audit (AUD04). All three came back PARTIALLY_SUPPORTED, so the plan uses the corrected statements, not the original proposals.

### S001 — A first-quarter sequence across the whole programme

1. The owner-ruling packet (S003).
2. Workspace approval, then the Tier-A-like git-rev dependencies (R001).
3. The Tier B probe (R002).
4. The fs-vvreg chemistry dataset prototype (C035), together with the method-keyed Tg data model (R006).
5. The per-flagship requirement trace (C039).
6. In parallel, the dataset and licence survey (C003, C139).

- **Supporting claims:** C001, C002, C003, C030, C035, C039, C041, C124, C139.
- **Audited outcome:** PARTIALLY_SUPPORTED, as C150 (audit AUD04-C150). The steps hold individually; the strict serial order does not.
- **Corrected statement:** Organise the first quarter as a dependency-ordered set, not a strict serial sequence. Send the owner-ruling packet first (C152), with the workspace approval folded into it (C059), but do not hold the robust moves for its answers. The ledger supports these edges. (1) Workspace approval gates both the Tier-A-like git-rev dependencies (R001) and the Tier B probe (C002, C059). The probe needs the workspace, not the Tier A dependencies, so the two can run in either order. (2) The method-keyed Tg data model (C124, with C128's fields) comes early, because re-keying gets costlier as data accumulates. The one-dataset fs-vvreg prototype (C035) runs alongside it. That prototype must record licence and redistribution terms (E138); prefer a source whose redistribution is already clear, since C139's licence audit is pending. (3) The per-flagship requirement trace (C039) follows the C095, C092 and C094 answers, or is written per branch, and comes before any molecular crate is committed. (4) The flagship-observable dataset and licence survey (C003, C139) runs from the start, in parallel with code rather than before it (C026). The original sequence leaves out two first-quarter items: the gym unit-of-work prototype (C047, HYPOTHESIS; the case file names the gym's unit of work as a costliest-to-reverse first-quarter decision) and the pack emitter built for either matdb destination (C030). The priority weighting rests on the lead agent's unratified loss ordering (C001, HYPOTHESIS). Whether the set fits in one quarter has not been estimated; only the Tier A check (14.04 s, E048) has been measured.

### S002 — A conditional first end-to-end journey

- **The proposal:** If the owner answers C095 with "sustained absorption", make PCM-foam latent-capacity exhaustion under a session heat-flux protocol the first end-to-end journey.
- **The case for it:** It is the most representable chain (C079), its conduction route fits the budget (C110, C112), and its discriminating observation is cheap (C091).
- **Supporting claims:** C077, C079, C091, C095, C110, C112.
- **Audited outcome:** PARTIALLY_SUPPORTED, as C151 (audit AUD04-C151). The conditional ranking holds; "cheap" is not established, and the data and specification conditions were missing.
- **Corrected statement:** This is a conditional candidate, not yet a choice. If the owner answers C095 with 'sustained absorption', PCM-foam latent-capacity exhaustion under a session heat-flux protocol is the best-supported candidate for the first end-to-end journey. Two supports are audited: it is the chain most representable with existing FrankenSim modules (C079), and two-scale conduction fits the budget (C110, conditional on unmeasured bandwidth and iteration counts; C112 supports the homogenised transient for sustained absorption, not for contact near 1 s). Choosing it first also needs four things the original leaves out. (a) The C094 specification: PCM type, capsule size, nucleating agent, and latent capacity per contact area. Supercooling (C080, C082) or capsule loss (C083, HYPOTHESIS) could dominate the capacity chain. (b) A licensed source for a PCM pack and for at least one measured session heat-flux trace. Seed-v1 has no PCM pack (E105), no in-use cooling duration has been measured (C077), the wet lab is excluded, and the survey has not been done (C003). (c) The owner's C041 answer, or explicit acceptance of a first journey that uses no molecular method. (d) Ratification of the weight given to loss 3 (C001, HYPOTHESIS). 'Its discriminating observation is cheap' is not established: C091 did not benchmark cost, and the observation needs partner or public data. New work includes a skin-contact protocol, an authored PCM pack, a foam conductivity law or data, and cell and strut statistics (none in matdb, C098). It also needs a 3-D voxel conduction homogenisation driver. None exists; fs-lattice's periodic-cell homogenisation is 2-D elasticity. Effort is unestimated.
- **Caveat:** It exercises no molecular method, so under branch (i) of C041 it would not satisfy "bottom-up" by itself.

### S003 — One owner-ruling packet in the first quarter

- **The packet:** C041, C030, C044, C113, C116, C095, C092, C094, C149, the C042 extrapolation policy, and ratification of the C001 loss ordering.
- **Audited outcome:** PARTIALLY_SUPPORTED, as C152 (audit AUD04-C152). The grouping holds; the workspace approval was missing, and part of C094 needs a measurement, not a ruling.
- **Corrected statement:** Send one first-quarter owner-ruling packet, ordered by what each answer unblocks, so that a partial reply still clears the critical path. Critical path first: (1) approval of the FrankenChemistry Cargo workspace and probe crate under ~/projects. The original packet omits this approval although R001 and the Tier B probe wait on it (C002, C059). (2) C030, the matdb destination. (3) C041, the meaning of 'bottom-up', asked together with C113 (RULE 1.1 campaigns), C116 (the MD lane) and C044 (dependency policy). (4) C095, the meaning of 'cooling'. Next, C149 (a data source, or acceptance of the Estimated ceiling) and ratification or amendment of the C001 loss ordering. Then the specifications. C092 (polyol and crosslinker class) can be answered from a target-product spec. C094 is limited to PCM type, capsule size, nucleating agent and contact-layer latent capacity; whether compression cycling damages capsules is a measurement question (DSC and SEM before and after cycling; C083, H005), not a ruling. Last, the C042 extrapolation policy. Every item is an owner decision under the case file's rule that the plan proposes and the owner ratifies (E002). C113 is one that no agent can grant (E108). Maintainer questions (C004, and the e04 registry reading) go to the FrankenSim maintainers in parallel, not in this packet. Grouping beyond C041, C030 and C044 is the synthesizer's. It is low-cost and reversible.

---

## Rejected Tempting Claims

### X001 — "An owner directive puts expanded material data in frankensim's seed-v1, with no second database"

- **Why plausible:** The frankensim-7sga6 parent record opens with "Explicit owner request on 2026-09-08", and its child text says "Do not invent a second database".
- **Audit result:** REJECTED (C029).
- **Why it failed:** The owner attribution covers only the request to turn the expansion plan into tasks. The data-location guidance was written by an agent for frankensim's own work, and "sibling repos are read-only" is a case-file convention. No owner ruling governs FrankenChemistry's data location (C029, C030; E066).
- **Lesson:** An owner quote at the top of a tracker record does not make every line beneath it an owner ruling.

### X002 — "Any Cargo dependency on FrankenSim inherits a dual asupersync link and frankensim's exact nightly"

- **Why plausible:** The case file states it (E011, F6, L1). Mining's plan gives it as a reason to lift rather than depend (E062). C148's posture clause repeats it.
- **Audit result:** SUPERSEDED for those case-file rows (C006, C008, C010).
- **Why it failed:** The dual link came from a stale uncommitted lock; a fresh resolution yields one asupersync (C010). The Tier-A-like crates carry no asupersync at all (C006). Tier A checks pass on the suite nightly as well as frankensim's pin (C008). Evidence: E051, E052, E074, E077, E080.
- **Lesson:** A working-tree lock is not the resolved state. Check closure membership crate by crate.

### X003 — "fs-voi belongs with the costly Tier B crates"

- **Why plausible:** It sits beside fs-bo as campaign infrastructure.
- **Audit result:** The original framing was narrowed to PARTIALLY_SUPPORTED (C017, C036).
- **Why it failed:** fs-voi's closure is 6 in-repo packages, with no asupersync, fs-exec or fs-la. The auditor confirmed this with an external-consumer resolution (C017).
- **Lesson:** Assign tiers by resolved closure, not by functional role.

### X004 — "A LAPACK-class eigensolver gives a 3–6x tight-binding workflow speed-up"

- **Why plausible:** The measured diagonalisation ratio is 1.7–6.1x.
- **Audit result:** Narrowed to PARTIALLY_SUPPORTED (C105).
- **Why it failed:** Under the same operation-count assumptions, total energy-plus-gradient time improves only about 1.2–2.0x, per the auditor's recomputation (C105).
- **Lesson:** Speeding up one step is not the same as speeding up the workflow.

### X005 — "Data acquisition, not simulator code, is on the critical path"

- **Why plausible:** Every flagship-relevant pack has `unstated` uncertainty (C025).
- **Audit result:** Narrowed to PARTIALLY_SUPPORTED (C026).
- **Why it failed:** Data with stated uncertainty is necessary, but an honest quantitative claim needs both data and model code (C026).
- **Lesson:** Necessary is not sufficient. Schedule data and code in parallel.

---

## Tail Hypotheses Worth Bounded Investigation

All six are HYPOTHESIS status and are not part of the main conclusion.

### H001 — A future nightly drops `generic_const_exprs` for fs-qty

- **Claim:** C009 (forecast).
- **Mechanism:** The feature is incomplete, and nightly-2026-08-31 already reverts fs-qty to an older solver mode. A later nightly may refuse it (C009).
- **Depends on:** C007, C008 (VERIFIED).
- **Why it matters:** If this fires, it forces a toolchain freeze or an upstream fs-qty change within the horizon (C009).
- **Uncertainty:** High; there is no timeline evidence.
- **Disconfirmer:** fs-qty lands its documented macro fallback (C009).
- **Test and cost:** Periodically probe the newest nightly and the rch workers' toolchains against the pinned rev. Cheap (C009).
- **Promote when:** the first nightly on which fs-qty fails to compile.
- **Retire when:** the macro fallback lands.

### H002 — The gym's unit of work is an experiment request answered with Evidence plus a receipt

- **Claim:** C047 (design_option).
- **Mechanism:** A formulation or specimen as a matdb-shaped datum, plus a protocol as data, plus a requested observable, is answered with `Evidence<T>` and a usage receipt. Campaigns run ask/tell over these requests through fs-voi and fs-bo. VecEnv applies only where a sequential process is the design variable (C047).
- **Depends on:** C037 (VERIFIED); C034, C036 (PARTIALLY_SUPPORTED); E017.
- **Uncertainty:** High. Whether the named tasks are "evaluate a candidate" rather than control problems is unverified.
- **Disconfirmer:** The flagships need closed-loop process control, such as a cure profile, as the design variable (C047).
- **Test:** Prototype one virtual experiment request end to end.
- **Thresholds:** None stated in the ledger; C047 notes the option lacks them.

### H003 — The flagships are governed first-order by continuum, mesoscale and kinetic mechanisms

- **Claim:** C040 (causal).
- **Mechanism:** If each observable's governing mechanism is continuum or kinetic, molecular simulation enters only through parameters that lack measured values (C040).
- **Depends on:** C073, C075, C077, C079 (VERIFIED).
- **Why it matters:** It decides loss 3 against loss 5.
- **Uncertainty:** High. The sources point both ways, because soft feel trades off quantities at network scale (C040).
- **Test:** The per-flagship requirement trace (C039). Promote if no parameter is obtainable only by molecular methods; retire if one is found for a flagship (C040).

### H004 — Unconfirmed tack chains: photo-oxidation and migration of unreacted material

- **Claims:** C071, C072 (causal).
- **Mechanisms:** Light oxidizes soft segments at the surface (C071). Unreacted polyol, sol fraction or low-MW additives migrate to the surface after off-ratio or incomplete cure (C072).
- **Uncertainty:** No direct evidence after two bounded searches (C063).
- **Why it matters:** Leaving them out would wrongly narrow the model set; asserting them would overreach (C071).
- **Discriminators:** For C071, a dark-versus-light pair at equal temperature and humidity; the light-only arm of the C091 factorial is the cheapest version. For C072, sol-fraction extraction across NCO/OH ratios.
- **Promote when:** a fetched source or a measured correlation appears (C071, C072).
- **Retire:** no threshold is stated in the ledger.

### H005 — Compression cycling degrades PCM capsules in the foam

- **Claim:** C083 (causal).
- **Mechanism:** Repeated compression ruptures microcapsules or lets PCM leak, lowering latent enthalpy per gram.
- **Why it matters:** If real, this is the true durability chain for cooling, and FrankenSim has no damage law coupled to calorics for it (C083).
- **Uncertainty:** No study measures enthalpy before and after compression cycling (C083).
- **Disconfirmer:** Thermal cycling alone explains the loss.
- **Test:** DSC and SEM before and after mechanical versus thermal cycling (C083, C094).
- **Promote when:** a measured enthalpy decline is attributable to mechanical cycling.
- **Retire when:** the chain is not confirmed; the capsule-damage variable is then retired (C090).

### H006 — Compilation selection biases held-out error for novel candidates

- **Claims:** C135 (causal; related: C117).
- **Mechanism:** Compilations contain only polymers that were synthesised and gave a reported Tg, so held-out error on compiled data may understate error on unscreened candidates (C135).
- **Depends on:** C133, C136 (VERIFIED).
- **Disconfirmer:** The effect is near zero for chemistries close to the compiled frame (C135).
- **Test:** Compare model error on compiled data with error on a prospectively synthesized, unscreened set (C135).
- **Thresholds:** None stated beyond that comparison.

---

## Evidence and Provenance

### Evidence index (load-bearing subset)

| Evidence ID | Class | Source / execution / authority | What it establishes | Limitations |
|---|---|---|---|---|
| E002 | OWNER_FACT | Owner request, 2026-11-27 | Requirements and the two design tasks | Session text not inspectable by auditors (C041) |
| E007 | ARTIFACT | frankensim MR47 | "One bounded sourced mechanism first"; no service-life claim from one formula or test | Plan text, not code |
| E013, E064, E147 | DERIVATION / EXECUTION | seed-v1 `find`/`grep` tallies | 874 packs; 6,218 of 6,397 uncertainty rows `unstated` | Directory names are a proxy for class (C025) |
| E047, E074, E080 | EXECUTION | External scratch, no-sibling and git-rev consumers | 8-crate Tier A closure, sibling-free | Resolution only |
| E048, E078, E079 | EXECUTION | rch `cargo check`, two nightlies | Tier A library targets check on Linux workers | No Apple Silicon, tests or clippy |
| E050, E057, E058 | ARTIFACT | franken_robotics ledger, stack lock, admission doc | Path-consumption precedent; salt control; no admission pass | Different crate set |
| E051, E052, E077 | EXECUTION | Lock inspection and fresh resolutions of HEAD | Dual link only in the stale working-tree lock | Tree changes minute to minute |
| E055, E075 | EXECUTION | Per-crate `cargo tree`, in-workspace and external | Tier B closure sizes; duplicate asupersync IDs without the patch | Default features; not compiled |
| E056 | ARTIFACT | fs-la `build.rs` | Salt and layout requirement | Consumer error text not observed |
| E059 | EXECUTION | Lock and manifest greps, nine suite repos | asupersync requirement split | Snapshot |
| E061, E142 | ARTIFACT | fs-matdb pack APIs; xtask `matdb_pack.rs` | External-emitter route; xtask-only `permitted` gate; one reaction per kinetics-v1 artifact | Signatures read, not exercised |
| E063 | ARTIFACT | fs-material `graph.rs` | Public, unsealed LawNode seam | External end-to-end use not executed |
| E066 | EXECUTION | frankensim tracker export | 7sga6 open; owner attribution limited to task conversion | Export may lag the tracker DB |
| E083–E088, E095 | EXTERNAL | Estane papers; Bayer patent; PCI Magazine; Zhou & Koltisko | Hydrolysis and organics-softening chains | Bulk, 70–95 °C; one lineage |
| E089 | EXTERNAL | Abbott, Dahlquist criterion | 0.1 MPa is a shear G′ threshold at about 1 Hz | Pressure-sensitive adhesives, not skin |
| E090, E091 | EXTERNAL | NCSU Qmax; microencapsulated octadecane | Initial-touch metric; supercooling up to 26 °C at 10 °C/min | E091 is an abstract only |
| E101–E107 | ARTIFACT | fs-material, fs-thermal, fs-contact, fs-porous, fs-system sources | What is present and absent for both flagships | Docs and signatures; nothing run |
| E108 | ARTIFACT | frankensim AGENTS.md RULE 1.1 | Per-run budget; owner-only approval | Silent on campaigns (C113) |
| E113, E114 | EXECUTION | std-only Rust MD and eigensolver benchmarks | Naive per-step and diagonalisation costs | Heavily loaded host |
| E116–E122 | EXTERNAL | LAMMPS, Kutzner, Gudla & Zhang, Bujok, GPU4PySCF, Darouich | Throughput anchors; MD Tg bias; diffusion protocol; tight-binding barrier error | Cross-hardware extrapolation |
| E124 | EXTERNAL | FAA DOT/FAA/TC-15/28 | Tg method spread; repeatability and reproducibility by calibration regime | Composites, plus one amorphous thermoplastic |
| E125–E128 | EXTERNAL | PolyMetriX, Zenodo, PoLyInfo, Open Polymer Challenge | Compilation dependence, class skew, licences | Upstream licence chain unknown |
| E129–E131 | EXTERNAL | Celina et al. 2005; IEC 60216-1/-3 | Competing-channel curvature; no-transition condition | Abstract and table of contents only |
| E138–E141 | ARTIFACT | fs-vvreg, fs-evidence, fs-eproc, fs-assimilate, fs-uq contracts | Validated unreachable; existing evidence machinery | Contracts may lag code (C147) |
| E146 | DERIVATION | P04 scratch scripts | Sample sizes; Arrhenius bias and power | Assumed scatter |

### Canonical claim index

Legend: obs = observation, ded = deductive, cau = causal, q = question, opt = design option, fc = forecast, rec = recommendation, val = value. V = VERIFIED, PS = PARTIALLY_SUPPORTED, H = HYPOTHESIS, REJ = REJECTED, DUP = DUPLICATE. A VERIFIED question means the question has been confirmed as pivotal and is still open.

| Theme | Claims (type / status) | Decision use |
|---|---|---|
| Consumption and build substrate | C002 q/PS, C005 obs/V, C006 ded/V, C007 obs/V, C008 ded/V, C009 fc/H, C010 obs/V, C011 cau/V, C012 obs/V, C013 cau/V, C014 ded/V, C015 obs/V, C016 obs/V, C017 ded/PS, C018 obs/V, C019 ded/V, C020 obs/V, C023 obs/V, C024 ded/PS, C038 opt/PS, C043 obs/V, C044 q/V, C045 obs/V, C046 obs/V, C048 obs/V, C049 cau/V, C050 ded/V, C051 fc/PS, C052 fc/V, C053 obs/V, C054 fc/PS, C055 ded/V, C056 obs/V, C057 ded/V, C058 obs/V, C059 obs/PS, C060 ded/V, C061 opt/PS, C062 q/DUP (of C009) | R001–R003; C002 and C044 rows |
| matdb extension, data and licences | C003 q/V, C004 q/V, C021 obs/V, C022 opt/PS, C025 obs/V, C026 ded/PS, C027 obs/V, C028 ded/PS, C029 val/REJ, C030 q/V, C032 obs/V, C118 obs/V, C122 obs/V, C123 ded/V, C124 opt/V, C125 obs/PS, C126 obs/V, C127 ded/PS, C128 opt/PS, C133 obs/V, C136 ded/V, C137 rec/V, C138 obs/V, C139 ded/PS, C146 ded/V | R006, R007, R012; C030, C003 and C004 rows; X001 |
| Soft-touch coating physics | C063 obs/PS, C064 cau/V, C065 cau/V, C066 cau/V, C067 ded/V, C068 cau/PS, C069 ded/V, C070 q/V, C071 cau/H, C072 cau/H, C073 obs/V, C074 ded/PS, C075 obs/V, C076 rec/PS, C088 opt/PS, C089 rec/PS, C092 q/V, C093 q/V | R009; H004 |
| Cooling foam physics | C077 cau/V, C078 obs/V, C079 ded/V, C080 cau/PS, C081 obs/V, C082 q/V, C083 cau/H, C084 cau/PS, C085 obs/V, C086 cau/PS, C087 obs/V, C090 opt/V, C094 q/V, C095 q/V, C098 obs/V, C110 fc/V, C111 ded/PS, C112 opt/PS | R010; H005; S002 |
| Bottom-up methods and budgets | C039 q/V, C040 cau/H, C041 q/V, C096 obs/V, C097 obs/PS, C099 obs/V, C100 fc/PS, C101 fc/V, C102 ded/PS, C103 fc/PS, C104 ded/V, C105 fc/PS, C106 ded/V, C107 ded/PS, C108 ded/PS, C109 opt/PS, C113 q/V, C114 opt/PS, C115 ded/PS, C116 val/V, C117 cau/H | R011; C041, C113 and C116 rows; H003 |
| Evidence ladder, calibration and durability | C031 obs/PS, C033 ded/PS, C034 obs/PS, C035 opt/PS, C042 ded/PS, C091 opt/V, C119 obs/V, C120 ded/V, C121 opt/V, C129 ded/PS, C130 ded/V, C131 opt/PS, C132 rec/V, C134 obs/V, C135 cau/H, C140 obs/V, C141 ded/V, C142 rec/V, C143 opt/PS, C144 ded/V, C145 obs/V, C147 obs/PS, C148 rec/PS, C149 q/V | R004, R005, R008; C149 row; H006 |
| Gym substrate | C036 obs/PS, C037 ded/V, C047 opt/H | R013; H002 |
| Governing values | C001 val/H | C001 row |

### Known versus novel

These follow the ledger's novelty classes, for VERIFIED and PARTIALLY_SUPPORTED claims.

- **Confirmed known:** the reproduced matdb and maturity tallies (C032).
- **Elaborated known:** C003, C020, C023, C025, C026, C031, C036, C039, C042, C058, C064, C068, C073, C075, C076, C077, C078, C080, C081, C085, C096, C097, C106, C118, C120, C139, C140, C146, C149. These cover: consumption precedents and the LawNode seam; the matdb uncertainty gaps; the coating readout versus causal-middle split, and the hydrolysis chain; PCM capacity and phase-model limits; RULE 1.1 and the MR47 bounds; the Validated cap and Arrhenius curvature.
- **Novel:** all other surviving claims. The decision-relevant ones: the clean Tier A closure and nightly decoupling (C005–C008, C057); the stale-lock correction (C010); the Tier B layout and salt obligations (C016, C050, C052); the licence gap in the external-emitter route (C021, C022); the separate state variables tack modelling needs (C067); the supercooling composite gap (C082); the bottom-up budget verdicts (C101–C115); the two-rung ladder (C121); sample sizing by independent cluster (C130, C132); method-keyed Tg identity (C124); the quantified non-conservative bias of accelerated aging (C141, C142).

### Audit provenance

- **Canonical ledger:** `MOR_CLAIMS.jsonl`.
- **Raw proposals and audit records:** `.mor/run-20261127T185330Z/raw/` and `.mor/run-20261127T185330Z/audit/AUD01-C001-C062.jsonl`, `AUD02-C063-C116.jsonl`, `AUD03-C117-C149.jsonl`.
- **Final snapshot:** `.mor/run-20261127T185330Z/final/`, to be written by the lead.
- **Author/auditor separation:** Five generation passes (P00-BASELINE, P01-SD, P02-FM, P03-FQ, P04-SB) ran as isolated subagents. Three fresh auditors (AUD01–AUD03), none of whom authored the claims they audited, re-executed resolutions, re-fetched sources and recomputed derivations. This report was synthesized from the audited ledger and audit records, not from raw prose.

---

## Limits of This Analysis

- **Correlated generation and audit.** All generation passes and auditors were subagents of the same model family. Method independence is real where they re-executed or re-fetched, but their reasoning habits are correlated, so claimant–auditor agreement is not independent confirmation.
- **The case file was built by the lead agent.** It was built before any design argument, and the lead extended its evidence index during the run (E047–E147). Most of those later rows name the generation pass whose execution, read or fetch they record. The loss ordering (C001), the scope framing and the "sibling repos are read-only" convention (C029) are the lead's constructions. Several case-file rows were corrected by audit, and the plan must not inherit their original wording: E011, F6 and L1 (C006, C010); assumption A1, resolved for Tier A only (C057); assumption A3, only partly supported (C139); the E087 Tg of 37 °C, which should be 57 °C (C066); the E106 line references (C078); the E061 omission of `NormalizedModelPack::new` (C021); E062's attribution of the git-dependency obstacle to frankensqlite, where mining's plan names `../../../asupersync` (C046).
- **Source currency.** frankensim HEAD moved from `6383b27` to `0b3e0644` during the run. Manifests, lock, toolchain, build scripts and `data/matdb` were reported unchanged (C005, C012, C118), but source changes between the two commits were not audited. The frankensim working tree was continuously dirty (C045). The rch fleet's toolchain state is time-varying (C059, C060).
- **Not executed:** any consumer-side compile of Tier B (C002); Apple Silicon builds, tests or clippy (C007); a matdb pack round-trip (C021); an fs-vvreg dataset admission (C035); a LawNode extension outside fs-material, beyond reading fs-couple's tests (C024).
- **Measurement conditions.** Benchmarks ran on a heavily loaded host (load average 105–373), and throughput comparisons extrapolate across hardware (C099, C100).
- **Ratios computed against the uncorrected band.** C101, C103 and C114 express MD costs against a GROMACS-class band of 1.6e10–3.6e10 atom-steps per run. C100's audit corrected that band to 1.1e10–4.0e10. Synthesizer arithmetic on the corrected band gives: about 7.5–105x for stepwise Tg; about 0.38–2.6x for the single fast quench; about 210–740x for the Bujok-type diffusion protocol. No fit/no-fit verdict changes, but the fast-quench descriptor's fit is more marginal than C101 states.
- **Owner values were not inspectable.** E002 survives only as a summary, so the meanings of "bottom-up", "expand matdb" and "cooling" are questions, not findings (C041, C030, C095).
- **Bounded absences.** Code and literature absences rest on bounded keyword sweeps and bounded searches (C063, C075, C119, C145).
- **What is not claimed:** that any architecture beyond the audited recommendations is correct; that the Tier B leg will compile; that any flagship property can be predicted to a stated accuracy; that a service-life prediction is possible within the horizon.

---

## Minimal Method Note

- **Case construction:** The lead built `MOR_CASE.md` before any design argument and extended its evidence index during the run (147 rows).
- **Operators and pivotal questions:** Baseline mapper: the minimum load-bearing claims and unknowns. Systems/dependency with execution: can the fs-* crates be consumed today, and at what cost (U1)? Failure-mode/causal: which mechanism chains make the coating sticky and the foam lose function (U5)? Fermi/quantitative: what do the bottom-up methods cost against RULE 1.1 (U2)? Statistical/Bayesian: what makes computed-property claims calibratable (U5, U6)?
- **Independent audit:** Each claim went to a fresh auditor with contracts specific to its claim type. Auditors re-ran `cargo tree`/`cargo metadata`, re-measured benchmarks, re-fetched sources and recomputed statistics. They did not run cargo inside the frankensim checkout, to avoid rewriting its lock (C056).
- **Value-authority checks:** The owner attributions in the tracker and the case file were traced. C029 was rejected and C001 downgraded to HYPOTHESIS on attribution grounds.
- **Conflict screen:** Every candidate tension was compared on proposition, type, definitions, scope, horizon, assumptions, value authority and audit status. None survived as a genuine factual, causal or action conflict, so no conflict records were created.

| Apparent tension | Classification | Resolution |
|---|---|---|
| fs-material closure: 177 (P00) vs 186 (P01). Similarly fs-ledger 202 vs 217, fs-matdb-store 232 vs 249 | DIFFERENT_SCOPE (a counting definition, not a factual conflict) | 177 counts normal edges inside the workspace on a relaxed HEAD copy. 183 counts normal+build edges from an external consumer at HEAD. 186 adds the uncommitted fs-ports edit in the live tree. The auditor reproduced every step: edge kinds add 10/10/5, missing-patch duplicates add 4 for fsqlite-backed crates, and the fs-ports edit adds 1–3 (C015, C048, C017, C061) |
| One asupersync in a fresh resolution (C010) vs two asupersync IDs from an external consumer (C048) | DIFFERENT_SCOPE | In-workspace with the root patch, versus external without it. Copying the patch collapses the external case to one ID (C049, C050) |
| C148's "a Cargo dependency inherits the dual link" vs C006/C010 | ONE_UNSUPPORTED (superseded premise) | The clause rests on case-file rows F6 and L1, which the execution-verified C006 and C010 correct |
| "The e04 registry does not exist" (C120, C121, C149) vs "fs-vvreg already contains the E04 corpus schema" (C031, C033) | SEMANTIC_AMBIGUITY | The dataset schema exists, and no admission path mints Validated; both hold. Moved to the unknowns table |
| GROMACS-class band 1.1e10–4.0e10 (C100) vs ratios computed on 1.6e10–3.6e10 (C101, C103, C114) | SEMANTIC_AMBIGUITY (one label, two ranges) | Recomputed under Limits; no verdict changes |
| Task (a) order: water plasticization first (C089) vs hydrolysis first (C064, MR47) | FACT_VS_VALUE | Conditional on owner priority, as C089 states. C067 requires the water state variable in either order |
| MD off the default path (C115) vs an MD lane regardless (C116) | FACT_VS_VALUE | Budget arithmetic versus an owner value choice |
| "Never service life" (C088, C143) vs "extrapolated life allowed at Estimated" (C042) | FACT_VS_VALUE | The rules permit an Estimated life; a no-claim is an owner policy choice |
| Network theory for tack modulus (C108) vs a glassy soft-feel film at skin temperature (C066, C109) | DIFFERENT_SCOPE | Plateau versus glass-transition regime; C109 gates network theory on a measured Tg well below use temperature |
| Dual-network law in the foam model set (C090) vs "candidate pending test" (C086) | COMPLEMENTARY | C090's own uncertainty cites C086; the law is conditional (R010) |
| Kinetics evaluator in fs-thermochem (C076) vs a consumer-side evaluator for constitutive-v1 cards (C146) | DIFFERENT_QUESTION | Code placement versus data encoding; both await the maintainer ruling (C004) |
| Mining's toolchain reason for lifting (E062) vs Tier A passing on the suite nightly (C008) | DIFFERENT_TIME_HORIZON | Mining's reason predates the evidence in C008 |
| Linear amorphous Tg anchor (C124) vs "include crosslinked PU in MD Tg calibration" (C102 decision impact) | DIFFERENT_SCOPE | Anchor quantity versus per-family descriptor calibration |
| Latent-capacity first journey (C079) vs initial-touch cooling (C095) | DIFFERENT_QUESTION | Settled by the owner's answer to C095 |
| Data location: upstream-only vs a sealed local corpus (C029, C030) | FACT_VS_VALUE | Unresolved owner preference, not a documented conflict (C029) |

- **Dynamic checks behind load-bearing claims:** `cargo tree`/`cargo metadata` across scratch, no-sibling, git-rev and patched consumers; rch `cargo check` on two nightlies; MD and eigensolver micro-benchmarks; Python recomputation of the sample-size, Arrhenius-bias and budget arithmetic (E047–E080, E113–E115, E146).
- **Model correlation caveat:** See Limits.

