# D-cc — Claude family distillation

| Field | Value |
|---|---|
| Pass | **D-cc** (Phase 6 family distillation), written by pane cc_1. Session `RS-20261127-how-should-frankenchemistry-be`. Marching order `intake/MO-06-distill-reconcile.md`. |
| Family artifacts | B1 (cc_1, PQ-1), B2 (cc_2, PQ-2), B3 (cc_3, PQ-3), B6 (cc_1, verification). X1 (cc_1 on B4), X2 (cc_2 on B5), X3 (cc_3 on B2). ADJ_cc2_X1_X4_X5, ADJ_cc3_X2. |
| Other inputs | B4, X4 and ADJ_cod1_X3 (Codex); B5, B7 and X5 (Gemini). These were read at their verdict tables, recommended designs and DR registers. MOR report `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` (claims cited as C###). Idea wizard `planning/idea_wizard/IDEA_WIZARD_30_5_15.md` (IW-##). |
| Stance | This is the Claude family's own considered position after cross-exam and adjudication. It is not a summary written for consensus. Where a Claude pane lost a dispute, including to another Claude pane (X3 against B2), the loss is accepted and stated. Where this file departs from an adjudication or from the MOR report, it says so and names the decisive premise. |
| Labels | **FACT**: verified by a cited file, adjudication or command. **DESIGN**: proposed. **HYPOTHESIS**: testable. **OPEN**: unresolved, with a fail-closed default. **[U]**: unverified literature, or a premise not checked locally. |

---

## 0. The family's answer to Q-001

**Resolving the paradox.** Q-001 offers three readings. We hold reading (iii), narrowed by (ii).

- **What "bottom-up" means.** It means *mechanism-first and middle-out*, not *atoms-first*. The decisive physics of both flagships is mesoscale:
  - for the coating: network strand density, sol fraction and gel statistics;
  - for the foam: PCM composite calorics, cellular scaling and contact effusivity.

  Each has a published closed-form or recursive model that costs microseconds per candidate (B2 §5.1). Molecular rungs earn their place **per parameter slot**, and only by beating a matched data-only null (B2 H-B2-E; ADJ_cod1 DR-X3-19).
- **How computed claims are carried.** They are carried without laundering:
  - positive authority exists only as `AdmittedColor`, minted by a FrankenChemistry admission verifier that is deny-all until it exists;
  - every computed or virtual record carries an `EstimatedDeclaration` (ADJ_cc2 DR-X1-3; IW-02).
- **Durability.** Durability outputs are forecasts, comparisons or refusals, never lifetimes. This follows MR47, B4's R0–R4 durability ladder, the floor of ≥59 units observed over roughly 36 months before any "years" claim (DR-X1-8), and MOR C141–C144.

**The architecture in one breath (DESIGN):**
- Consume FrankenSim's asupersync-free vocabulary leaf in-process.
- Own all chemistry in `fchem-*` crates.
- Run every continuum law (fs-material, fs-thermal, `PcmComposite`, `visco`, `thermovisco`) in a separate-workspace worker until RECONV.
- Make the gym's execution atom a standard-test protocol run whose record has the same shape as a measurement.
- Score every claim against a data-only null arm.
- Gate every claim row through a verification gauntlet whose gates must keep killing planted defects.

**Malformed falsifier: not malformed** for either flagship (B1 §6, B2 §6, B6 §6; DR-X3-21 RESOLVED-for-target). Verifiable published models exist for E′, Tg, Arrhenius kinetics, Fick migration, contact effusivity, latent heat and physical compression set. Tack beyond a Dahlquist screen and chemical compression set have none, so the system's job there is a refusal that fires. A model existing does not prove uplift over the null (DR-X3-20, OPEN).

### 0.1 Errors the family made and now carries corrected

| Pass | Errors (found by) | Carried as |
|---|---|---|
| B1 | Closure tolerance (X1); "218 registry packages" (X5); `--json` count and `:52` locator (X5); clean-tree preflight (X5); computed values as chemdb claims (X5, B2) | DR-X1-10; DR-X5-2/4/5/6/11 |
| B2 | Raw `Color`, `subject: CandidateId`, `Cx` in `fchem-md`, private crate names (X3, a Claude pane; X1); barrier errors assumed independent (cod_1); lexical "no DMA" (X3) | DR-X3-05/06/07/14/12/01; DR-X5-12 |
| B3 | "No coating modulus", "none citation-only", contrast → ClaimClass, GF-1 out-of-band path, GF-5 k_B, Hongda parity, F at SURVIVE (all X4) | DR-X4-1/2/3/4/12/8/6 |
| X1 | fs-eproc closure left OPEN; literal "never `Color`" | DR-X1-7; DR-X1-3 |
| X2 | PolyMetriX licence; "40 of 47" not found | DR-X2-13; DR-X2-20 |
| X3 | Direct fs-exec edge on fs-material | ADJ_cc3 P1 erratum |
| X1, X2, X3 | E011 called "stale" with no timing (true until 2026-11-27 03:33) | DR-X5-1 |

---

## 1. Pivotal questions

### 1.1 PQ-1 — Substrate and consumption (B1; X5; ADJ_cc2)

**Verdict.**
- D (closure split) and E (worker airlock, the third alternative) **survive**. Together they are the core posture.
- A (lift-only) is **downgraded** to a fallback, used for K-B1-1.
- B (full path consumption in the main graph) is **downgraded** to a later posture, admitted only through G-B1-4 RECONV.
- C (upstream-first) is **killed** as the first-quarter posture and kept as the graduation path.

No verdict was reversed in adjudication (ADJ_cc2 §0).

**Design (DESIGN):**
- **V0 leaf, in-process.**
  - B1's 8 crates plus fs-vvreg, fs-voi, fs-eproc, fs-package, fs-checker, fs-crosswalk and fs-govern (DR-X5-7).
  - Consumed by **exact `git` + `rev`** (MOR R001; C005 VERIFIED resolution at rev 6383b27). This updates B1's path posture (§1.1 disagreements).
  - Fallback: a path dependency plus a preflight that hashes the normal-build inputs (`src/`, `build.rs`, `[dependencies]`, `[features]`) against `franken-stack.lock` (DR-X5-6).
- **fs-thermochem** is consumed only through `fchem-thermo-bridge` (B1 amendment 1; 208–211 commits in 30 days).
- **One `Cx` owner.** `fchem-runtime` is the only crate that holds asupersync 0.7.0. One `[patch.crates-io]` applies. CI asserts a single `asupersync` package id in each workspace after every sibling bump (G-B1-1; ADJ_cc2 A-10).
- **Worker.** `fchem-fsim-worker` has its own workspace (FrankenSim's pin, patch and salt) and no fsqlite (DR-X5-10).
  - Requests carry specimen, history, checkpoint, seed, determinism class and input `SlotClaim` refs.
  - Responses are a typed `ProtocolTrace` with fs-evidence codecs, `DetectorFlags` and `RunOutcome`, never a corpus pack (DR-X5-9).
  - `fchem-laws` holds adapters on the owners' traits (e.g. `ThermalLaw`), not new `LawNode`s (DR-X5-8).
- **Ratchet.** Zero edits to fs-material and fs-couple. Chemistry enters FrankenSim as **data**: law parameters and constitutive-v1 cards (B1 §5.3).
- **`MaterialStateId`.** Formulation hash in `.chemistry`, achieved phase in `.phase`, process digest in `.process`; specimen history stays in `fchem-specimen` (DR-X5-13).
- **Toolchain.** At M0 week 1, `cargo +nightly-2026-08-31 check` of a V0+V1 consumer inside `franken_chemistry/`. Fall back to -07-06 only on a receipt; else UA-9, fs-qty's stable fallback (DR-X5-3).

**Strongest evidence (FACT):**
- fs-material's closure (41 crates) is Cx-bearing through fs-fft (`Cargo.toml:19`) and fs-thermal (`:27`); the L1 leaf is not (ADJ_cc2 fact 2; ADJ_cc3 P1).
- Unpatched resolution gives two asupersync 0.7.0 ids; patched gives one (X-B1-3).
- frankensqlite pinned 0.6.2 until `2fd94f0f7` (DR-X5-1).

**Disagreements:**

| With | Their position | Ours | Decisive premise |
|---|---|---|---|
| **MOR R001 / C045** | Exact git-rev or a pinned clone; never a bare path into the shared tree | **We concede.** B1's path posture and ADJ_cc2's hash preflight were second-best. C005 shows git-rev resolution verified at 6383b27, and our P-2 was OPEN only because it was not run. | Does rch build a consumer whose deps sit in `~/.cargo/git`? [U]; the clone is 784 MiB (ADJ_cc2 P-2). Cheapest test: the G-B1-0 probe with a git dep. |
| **MOR R002** | If the Tier B probe compiles, go in-process behind one airlock | **Worker by default even then.** Compile health is one RECONV condition of five; the others are fs-material churn (≈1,350 commits per 30 days), `COMPONENT_CONTRACT_VERSION = 0`, the toolchain split, and suite-wide asupersync agreement. | Is churn a recurring cost in-process? Test: G-B1-4 quarterly. |
| **MOR R009 / C076** | Missing coating physics in new domain-general crates via LawNode, or in fs-thermochem | **Agree with E006**: condensed-phase kinetics algebra and polymer–solvent mixing are upstream asks to fs-thermochem (UA-B6-4). **Disagree on LawNode and new fs-* crates in M0–M12**: LawNode has no consumer in the flagship modules (DR-X5-8), and new crates are off FrankenSim's menu. Interim evaluation lives in `fchem-durability` / `fchem-rung-meso` on fs-thermochem types, with a graduation bead. | Maintainer acceptance (C004). Default: local, labelled for graduation, no fork. |
| B5 §3.5 FACT 1 (Gemini) | fs-material is asupersync-free | Settled against B5 (DR-X2-01) | `Cargo.toml:27`, `:19` |
| X5 (Gemini) | The lock FACT is "WRONG"; CI "breaks several times per hour" | Both narrowed; the second claim is [U] (DR-X5-1, -6) | Timing of `2fd94f0f7` |

**OPEN, with fail-closed defaults:**
- **G-B1-0 compile health.** Default: no crate beyond the probe until green.
- **git-rev under rch.** Default: path plus hash preflight.
- **RECONV.** Default: the worker stays.
- **C044 dependency policy.** Default: Franken-only for runtime deps (B7 rule 1).
- **Workspace approval under `~/projects`.** This comes first in the owner packet (MOR C059, S003).

### 1.2 PQ-2 — Scale ladder (B2; X3; ADJ_cod1)

**Verdict:**
- **E (middle-out parameter-slot ladder) survives amended.** The architecture stands; its value over matched nulls is OPEN (DR-X3-19, -20).
- **A** is killed as the architecture and kept as the mandatory comparator R∅.
- **B** is killed as the ladder order. MD survives as bounded per-slot experiments.
- **C** is downgraded. Homopolymer Tg QSPR is reopened as a cheap competitor to group contribution (DR-X3-03).
- **D** is downgraded to an optional linkage prior (DR-X3-12).

**Design (DESIGN):**

| Rung | Content | When |
|---|---|---|
| R0 identity | Elements, formula, graph, polymer repeat unit plus MWD | M0–M2 |
| R1a group contribution | Tg, Vm, δ, c_p; refuses unknown groups | M2–M6 |
| R1b network and gel | Exact Flory–Stockmayer; Macosko–Miller bracketed by kinetic MC; DiBenedetto and Fox Tg | M2–M7 |
| R2 meso adapters | Cellular; PCM composite; film migration with partition | M3–M9 |
| Continuum | Consumed through the worker | — |
| R3 MD | Per slot | W7 small-liquid timing and density pilot at M0–M6 (DR-X2-06, DR-X3-08); W3 or W1 only when matched |
| R4–R7 | Moonshot lanes | Not before M12 (K4), under a **program-owned** cap, not FrankenSim's moonshot slots (DR-X3-16) |

- **`SlotClaim`.** `subject: (CandidateDesign, Option<StateCheckpointRef>)`. A state-sensitive slot refuses without the state ref (DR-X1-5). It carries no authority-bearing colour; the display class is derived in `fchem-claim` (DR-X3-05).
- **Admission (RAG).** One comparable protocol: locked cohorts, paired losses, coverage and power per intended use, with no retrospective rescoring (DR-X3-11).
- **Kill K1 (M9).** If β1 fails (meso does not beat R∅ on a ≥8-member measured PU series), middle-out is abandoned as a *predictive* ladder.
- **Kernels are Cx-free.** `fchem-md` depends on `fchem_runtime::{Checkpoint, KernelBudget}` (DR-X5-12).

**Strongest evidence:** MD falls ≥3×10⁶ short in simulated time for E′(1 Hz) even at target speed (B2 §2.3; DR-X3-02); one naive core gives 1.09–2.17 ns/day at 2,000 atoms (ADJ_cc3 P4); MOR C114–C115 independently put MD off the default path.

**Disagreements:**

| With | Their position | Ours | Decisive premise |
|---|---|---|---|
| **MOR R011 / C114** | Tight-binding barriers are earned now, to rank linkages within a calibrated family | **Off the critical path until a within-family test passes.** Our 28–154× overstated the error (errors correlate within a family), but a barrier still misses water uptake, autocatalysis and catalyst residue [U]. | Within-family barrier error vs the candidate k-ratio. Test: a pinned homologous reference set (DR-X3-12). |
| **MOR item 6** | No flagship quantity reaches decision grade by MD | Agree for decision grade. Still run a W7 pilot early, as **verification** (B6 CG2-05: TraPPE implementation reproduction) and to retire the A2 throughput premise on the owner's M5 Ultra. Never for value. | Whether a pure-Rust MD with an admitted FF release reproduces declared reference densities within budget |
| B5 KILL-B5-03 (Gemini) | 0.2 ns/day throughput kill | Delete it. It cannot fire on a correct implementation, since binding needs ≥244 ns per listed pair. Density moves to B6 (DR-X2-05). | Pair-loop cost arithmetic |
| ADJ_cod1 (Codex) | Middle-out's value "remains open"; retain the minimum evidence-enabled architecture | Agree that it is untested. We build it anyway, because it is cheap (µs per candidate), K1 can kill it at M9, and the alternative architectures were killed on cost or authority, not on value. | Whether the architecture must wait for the value test (§4 row 6) |

**OPEN, with fail-closed defaults:**
- **DR-X3-20, value of computed rungs.** Default: computed rung outputs are Rank-capped ordinals, always beside an R∅ arm.
- **DR-X2-04, a crosslinked-PU series.** Default: network rungs carry no value claim.
- **C041, the meaning of "bottom-up".** Default: middle-out, with molecular lanes per slot. If the owner rules molecules-first, the R3 and R5 timing moves and C113/C116 must be answered.
- **C113/C116, MD campaign and lane.** Default: a research lane under the program cap, never on the default path.

### 1.3 PQ-3 — The gym (B3; X4; ADJ_cc2)

**Verdict:**
- **C (protocol run on a virtual specimen) survives.** It is the execution atom.
- **D (typed study IR) survives.** `fchem-ir` is a canonical JSON AST plus schema, with no fs-ir link, lowered to a bounded worker opcode set; unknown operations refuse (DR-X4-13).
- **F (evidence purchase) is downgraded.** M1 ships a deterministic gap ladder bound to named unknowns. Value-based scheduling unlocks only after GATE-VOI-01 beats `heuristic_choice` on a sealed pilot (DR-X4-6).
- **E (anchored contrast)** is downgraded to a claim form with a local outcome tag and no `ClaimClass` mapping (DR-X4-3).
- **A** is killed as the gym and kept as the null arm.
- **B** is killed as the unit; the `fchem-gymnasium` annex is gated by KILL-RLPROC.

**Design (DESIGN):**
- **Nesting.** A campaign runs over a frozen requirement set. It holds committed studies with the Five Explicits. Each study holds protocol runs whose `ObservationRecord`s have the same shape as measured ones. Each run is scored by a tri-state requirement verdict with a margin, under a declared claim form.
- **Kernels.** Seven kernels: `oscillatory_sweep`, `thermal_scan`, `contact_transient`, `isothermal_hold`, `load_unload`, `mass_tracking` and `diffusion_cell`. The first wedge ships the first three with an ideal instrument (B3 §6.4, `:215`). A realistic instrument must earn its place (BET-G1).
- **Action space.** Formulator-native variables: NCO:OH index (including water), polyol choice, OH number, functionality, catalyst, pphp and cure schedule. Crosslink density and MW are predicted outputs or constraints, never edits (DR-X1-6; IW-05).
- **Null arms.** Null-0/1/2 plus **Null-R**, the rule-of-thumb null. The coating screen is scored only on pairs the rule cannot decide (DR-X2-08).
- **Qualification.** An independent acquisition commitment, not ledger order (DR-X4-9, A-1); a planted positive control plus batch clustering (DR-X4-10, A-7); hard envelopes in `fchem-runtime`, retries charged (DR-X4-11).
- **Tack.** Acceptance requires a probe-tack endpoint (pull-off, work per area, residue, failure mode). G′ against the Dahlquist line is a Rank screen and covariate only (DR-X4-7, DR-X3-13; test A-5).
- **Known answers.** GF-1 to GF-7 (GF-5 as G = νRT). GF-1's negative control runs through `LoweredModel::modulus_checked` (DR-X4-4, -12; test A-8).

**Strongest evidence:** the robotics box-cone exploit (+41% traction, B3 §1); 18 of 579 stated uncertainty rows (B3 §3.5); X4's VOI counterexample (DR-X4-6); fs-ir's 34-crate closure with asupersync and fsqlite (DR-X4-13).

**Disagreements:**
- **MOR R013 and H002** (an experiment request answered with Evidence plus a receipt). We agree. Our protocol run is the concrete form, and we add the measured/virtual record symmetry (B3 H-B3-C).
- **MOR R013: "fs-bo through the Tier B airlock".** fs-bo is Tier B, so it lives only in the worker. M1 needs no fs-bo, because the gap ladder is the default.
- **IW-04, spec audit with foil materials.** Adopted: foils are scored before any campaign. This is the honest-control half of B6 CGX.

**OPEN, with fail-closed defaults:**
- **Owner thresholds and duty definitions.** Default: verdicts are bounds-only and Indeterminate (B4 OPEN; IW-04).
- **GATE-VOI-01.** Default: the gap ladder.
- **C070, tack readout validity.** Default: probe-tack required.

### 1.4 PQ-4 — Representation and durability (B4 by Codex; X1 by cc_1; ADJ_cc2)

**Verdict.** As adjudicated, and held by us since X1:
- B4 **D (specimen histories plus mechanism comparisons) survives amended**.
- **A** (card sufficiency) is killed, on the coverage refuter alone (DR-X1-1).
- **B** (structure suffices for absolute durability) is killed, on doctrine: a citation-only claim "can never be Validated-class downstream", and fs-tribo excludes normal adhesion (DR-X1-2).
- **C** (one equivalent-age clock) is downgraded to an endpoint-specific null challenger.

**Design (DESIGN):**
- **Identity keys, one owner each** (X1 I-6; IW §8 item 1):
  - `CandidateDesign` (a formulator-native recipe);
  - `SpecimenRef`, an ordered `ExposureHistory`, `StateCheckpoint` and `ObservationRef`, all in `fchem-specimen`;
  - endpoint contracts in `fchem-durability`.
- **Wet→hot ≠ hot→wet.** Two different exposure orders under one protocol hash yield distinct cache keys and readout bindings (test A-4).
- **Authority split** (DR-X1-3). `Option<AdmittedColor>` for positive claims; an `EstimatedDeclaration` newtype for computed and virtual records; an xtask gate on positive `Color` literals; an `AdmissionVerifier` in `fchem-ledger`, deny-all until it exists (correct for M0–M12).
- **Required axes on cards.** Durability cards declare their endpoint's required axes, such as `skin_oil_exposure`, `sebum_condition_known`, `recovery_time` and `counterface_class`. `fchem-packs lint` refuses a card that lacks them (DR-X1-4).
- **Method-keyed properties.** One `PropertyKey` per method convention, so values from different methods never pool. This covers compression set (DR-X1-11) and Tg (MOR C122/C124: `Tg_DSC_mid(q_h, q_c, history)` as the anchor quantity, DMA variants as separate quantities).
- **Varnish carrier.** Never store PU spectra under `varnish_*` keys (DR-X1-9).
- **Calendar floor** (DR-X1-8). No R4 "years" claim before about 36 months of real-time or field exposure on ≥59 representative units (ln 0.05 / ln 0.95 = 58.4). Earlier claims are R2/R3 at most.

**Strongest evidence:** `MaterialStateId` fields (`fs-matdb/src/cards.rs:428-437`); citation-only never Validated (`fs-matdb/CONTRACT.md:118-124`); adhesion excluded (`fs-tribo/CONTRACT.md:2016-2020`); MR47 (`:1461`); MOR C141 (hot-window aging overstates life 1–3 orders of magnitude).

**Disagreements:**
- **With B4's own refuter choice.** We dropped its second refuter and re-based B's kill on doctrine. ADJ_cc2 upheld both.
- **With MOR R009's order** (water plasticization → ester hydrolysis → migrant uptake). We agree with it as the build order for *mechanism models*. None of the three yields a tack verdict, though, because acceptance needs a probe-tack endpoint. The coating's durability lane cannot exceed R2/R3 before the calendar floor.
- **With MOR C042** (extrapolation below the lowest tested temperature is an owner choice). Our default is **no-claim** until the owner rules otherwise.

**OPEN, with fail-closed defaults:**
- **C092, polyol and crosslinker class.** Default: ester and ether PU as separate families; no pooling across classes.
- **C083, capsule damage under compression cycling.** Default: no capsule-damage variable until DSC and SEM before and after cycling confirm it.
- **The PU-foam compression-set basis.** It stays [U] (DR-X1-11).

### 1.5 PQ-5 — Wedge, data and pre-mortem (B5 by Gemini; X2 by cc_2; ADJ_cc3)

**Verdict:**
- **E (coupon-first split horizon) survives amended, at medium confidence**, lowered from B5's high (DR-X2-18).
- **A** is killed and becomes Null-0.
- **B** (foam first) is downgraded and split at its seam.
- **C** (coating first) is killed. A no-aging coating network coupon is admitted as a *candidate* for M3–M6 if DR-X2-04 resolves (DR-X2-16).
- **D** (informatics first) is downgraded.

**Design (DESIGN):**
- **Wedge 1A, M0–M6.** Its claim is "tooling and the PCM thermal handoff proven" (relabelled G-FC-1; DR-X2-03).
  - The L1 leaf is consumed by pin.
  - `PcmComposite`, `visco` and fs-thermal enthalpy conduction run through the worker, with no private 1-D solver (DR-X2-15).
  - MVC-0 item 4's planted-truth oracles and the seed-v1 anchors are included.
- **Licence tiers** T-OPEN / T-SHAREALIKE / T-FACTS / T-QUARANTINE. NIST SRD is out of T-OPEN by rule (DR-X2-12); PolyMetriX is pinned by DOI `10.5281/zenodo.15210035` plus md5 (DR-X2-13); RadonPy PI1070 serves ρ, c_p and k only, tagged `Computed-MD`, never Tg (DR-X2-14).
- **Corpus controls** (MOR R007): canonical identity, a lineage key, splits grouped by family and source, and a holdout frozen before model work.
- **Maturity.** L1–L5 verbatim. Rank skill is a claim attribute; "L3-RANK" and "L4-COUPON" are dropped (DR-X2-10).
- **Pre-mortem.** Add PM-6, proxy transfer (DR-X2-21); PM-4 fires on more than one asupersync id (DR-X2-02); at most 10 crates in M0–M6 (DR-X2-19).

**Strongest evidence:** PolyMetriX's 123 `Polyurethanes` are all linear repeat units, so nothing in MVC-0 varies M_c, index or functionality (ADJ_cc3 P5); BET-B5-5's own rule decides every cross-class MVC-1 pair (DR-X2-08).

**Disagreements:**

| With | Their position | Ours | Decisive premise |
|---|---|---|---|
| **B7 §1.1 (Gemini)** | PolyMetriX in T-QUARANTINE pending audit | **T-OPEN dataset** (CC-BY-4.0 verified); evidence use only after MOR R007's lineage audit [U upstream terms] | Does a CC-BY compilation inherit its sources' terms? [U, counsel] |
| **MOR S002** | If C095 = "sustained absorption", the first journey is PCM-foam latent-capacity exhaustion | Agree the PCM chain goes first. With C095 unanswered, Wedge 1A runs **both** contact transient and latent capacity, labelling neither "cooling". | C095 ruling |
| **MOR X005** | "Data and code in parallel", narrowed from "data is the critical path" | Agree. Data is on the critical path for any *value* claim, but not for tooling. | — |
| B5 (Gemini) | `ClaimOriginClass`; maturity labels L3-RANK / L4-COUPON; 0.2 ns/day kill; a private solver | All replaced, as listed above (DR-X2-05/10/11/15) | — |

**OPEN, with fail-closed defaults:**
- **DR-X2-04, the PU series.** A two-engineer-day curation search by M2. Default: no network-level value claim.
- **DR-X2-17, six CC-BY PCM-composite DOIs.** Default: F-E2 is unscored. PM-3's tripwire (fewer than 5 benchmarks by M4) is tracked from M0.
- **OPEN-B5-LAB.** Decided by M3.
- **C030, the matdb destination.** Default: a sealed `data/chemdb/` in this repo holding measured and reference packs only, with a destination-agnostic emitter (MOR C030).
- **C149, data source.** Default: accept the Estimated ceiling and say so.

---

## 2. B6 — Verification gauntlet (cc_1)

**Verdict:**
- **E survives amended.** Claim rows select a gate battery by `ClaimClass` and rung, and a gate counts only while its planted defect keeps failing in CI.
- **A** (inherit G0–G5 verbatim) is killed as sufficient; its skeleton and harnesses are reused.
- **B** (oracle-first) is downgraded to the offline CGO lane.
- **C** (construction-first) is downgraded to "construct, then gate the residue".
- **D** (metamorphic-first) is downgraded to tier CG3, with per-law domains.

**Design (DESIGN):**
- **Tiers.** CG0–CG5 mirror G0–G5, plus CGX (anti-exploitation), CGR (registry) and CGO (oracles): 64 gate IDs, each with owner, criterion, planted defect, honest control and due month.
- **Harnesses.** fs-mms, fs-casebook, fs-detaudit, fs-vvreg and fs-eproc as dev-dependencies (asupersync-free, near-zero churn).
- **Registry.** `fchem-claims.json` checked by `xtask check-chem-claims` (FrankenSim already owns `check-claims`). Liveness (CGR-06) runs both ways. Ratchet, non-deletion and golden-bump rules stop coding agents gaming the gates.
- **Determinism.** B3's C0–C4 mapped to FrankenSim classes per rung. Fixed-partition MD replay has no FrankenSim class (UA-B6-2). fs-thermochem rows are capped at `one-host`.

**Strongest evidence** (executed probes): a Wegscheider-violating cycle passes `verify_conservation` yet sits 16.2% off equilibrium; Robertson goes negative under BDF, Radau and LSODA at rtol 1e-3 while mass holds to ≤6.6e-12; honest closed-cell Gibson–Ashby gives 0.84 at ρ*/ρ_s = 1; f64 sums take 29 values over 200 permutations. Registry precedent cuts both ways: kitchen 19/19 ungated, instrument 23/61 green.

**Disagreements:**
- **With B7 §1.1 rule 2 (Gemini).** B7 says offline oracles "validate pure-Rust reimplementations". We hold that agreement certifies a convention match: LJ tail terms differ by 0.32 ε per particle between r_c = 2.5σ and 4σ. So each oracle fixture carries a convention vector (CGO-02), and oracle agreement is **verification only**. fs-vvreg caps a benchmark at numerical Verified.
- **With B7 on PME.** B7's "SPME via fsci-fft" is fine at runtime, but the PME oracle must then be a direct Ewald or direct sum (CG2-03).
- **With MOR R005 / C131.** Consistent. Promotion statistics (one-sided lower bounds over held-out clusters; e-BH) belong in `fchem-vv` over fs-eproc and fs-vvreg. Monitoring stays separate from promotion.

**OPEN, with fail-closed defaults:**
- **Crate map.** Gates belong to the crate under test.
- **Symbolic forcing.** Forcing is hand-derived with a discrete-residual self-check (frankensympy is pre-certification).
- **fs-vvreg seeding.** CG2 rows are lint-only.
- **Fixed-partition class.** `one-host`, with the worker count stated.
- **Holdout.** At least 25%.
- **Tolerances.** Calibrated at M0 between the honest and planted residuals.

---

## 3. B7 — Prior art (Gemini), as the Claude family reads it

**Verdict.** We adopt B7's four constitutional rules:
1. zero foreign runtime dependencies;
2. an offline oracle is not a runtime dependency;
3. a clean-room boundary by licence class;
4. a four-tier licence firewall aligned with B5.

We also adopt its adopt/reimplement/oracle/reject table. Five amendments follow.

**Amendments (DESIGN):**
1. **PolyMetriX** is T-OPEN at the dataset level, with use as evidence gated by the lineage audit (§1.5).
2. **Oracles verify, never validate** (§2). An oracle's output is never an `ObservationRecord`, and never enters `fs-matdb`. B7 rule 2 already says the second part.
3. **Crates.** B7 §1.2 folds specimen and durability into `fchem-registry` and adds `fchem-io`. We keep `fchem-specimen` separate (its keys feed slot subjects, cache keys and test A-4) and make `fchem-io` a module while the ≤10-crate cap holds. R1 decides.
4. **Canonicalisation oracle.** RDKit offline, plus exhaustive permutation for n ≤ 9 (CG3-02), because `fchem-molgraph` links franken_networkx at runtime.
5. **Dependency policy.** "Franken-only" is our default, not a settled rule; MOR C044 leaves it to the owner.

**Strongest evidence.**
- B7's licence findings: OpenMM CPU is MIT; LAMMPS is GPL-2.0; MACE-OFF23 is non-commercial ASL; ORCA has an academic EULA; NIST SRD is under the SRD Act.
- They agree with ADJ_cc3 P6 on SRD.

**OPEN:**
- **The licence status of a data file shipped under a code licence** (PI1070). Default: a counsel note, use restricted to ρ, c_p and k.
- **TraPPE parameter redistribution** [U]. Default: transcribe from primary tables under the two-source rule (B6 CGO-03), with no bundled MCCCS files.

---

## 4. Where I expect the other families to disagree

| # | Topic | Expected other position | Claude position | Decisive premise | Cheapest test |
|---|---|---|---|---|---|
| 1 | B5 confidence and labels (Gemini) | E at high; L3-RANK / L4-COUPON; `ClaimOriginClass` | Medium; L1–L5 verbatim; origin and form split | Did DR-X2-01/03/05/08 remove E's supports? | Re-derive E without them |
| 2 | PolyMetriX tier (Gemini B7) | T-QUARANTINE until audited | T-OPEN dataset; evidence use after the lineage audit | Does CC-BY on a compilation settle the redistribution of extracted facts? [U] | Lineage audit on 50 "Gold" polymers (MOR R007) plus a counsel note |
| 3 | Pin mechanics (Gemini X5) | A read-only pinned checkout under `franken_chemistry/.deps/frankensim` | Exact git+rev first; a hash-preflighted path as fallback | Does rch accept git deps in `~/.cargo/git`, and at what cost? [U] | G-B1-0 probe in both modes |
| 4 | Specimen crate (Gemini B7 §1.2) | Specimen and durability are modules of `fchem-registry` | Separate `fchem-specimen` | Does specimen lineage have consumers outside the registry? (Yes: slot subject, cache keys, A-4.) | Count the call sites in the R1 atlas |
| 5 | MD early (Gemini B5) | An MD pilot in M1 with a throughput kill | A W7 liquid pilot as verification and timing receipt only, with no throughput kill | Can 0.2 ns/day bind a correct kernel? (No: ≥244 ns per pair needed.) | M5 Ultra timing receipt |
| 6 | Build middle-out before its value test? (Codex, DR-X3-19/20) | Keep the minimum; add rungs after evidence | Build R0–R2 now (µs per candidate); K1 kills predictive use at M9 | Cost of building then abandoning R1b/R2 vs delay to the first journey | DR-X3-20 sealed cohort |
| 7 | Dahlquist screen (Codex X4) | Remove G′ from tack logic entirely | Keep it as a Rank screen and mechanism covariate, never acceptance | Does G′ against the Dahlquist line rank oil-contaminated soft-touch films at all? [U] | Paired DMA plus probe-tack on ≥8 films (MOR C070) |
| 8 | QSPR reopening (Codex) | Homopolymer Tg QSPR is a live competitor in Wedge 1A | Agree, but only as a competitor to R1a GC on homopolymers. Linear PU repeat units cannot inform networks. | Do 7,367 linear labels transfer to crosslinked PU? (No mechanism says so.) | Blind slice QSPR vs GC vs R∅ (DR-X3-04) |
| 9 | Gate count (both) | 64 gates is ceremony | ~15 at M0 (CG0-01/04/12, CG3-01/02/04, CG5-01/03, CGR-01..07); K-B6-1 at month 6 | Do gates catch real defects? (β-B6-1) | Bug beads citing a CG gate by month 6 |
| 10 | Worker vs in-process (MOR R002) | Pass the Tier B probe, then go in-process behind an airlock | Worker until RECONV, whatever the probe result | Is fs-material churn a recurring cost to an in-process consumer? | G-B1-4 quarterly |
| 11 | Missing coating physics (MOR R009 / C076) | New domain-general crates via LawNode, or fs-thermochem | Upstream asks to fs-thermochem; a local `fchem-*` interim with a graduation bead; no LawNode without a consumer | Maintainer acceptance (C004) and LawNode consumers (DR-X5-8) | File the asks at M0 and watch the 7sga6 items |
| 12 | Tight-binding timing (MOR R011) | Earned now, for within-family ranking | Off the path until the relative-error test passes | Within-family barrier error vs the candidate k-ratio | DR-X3-12 test |
| 13 | ID collision (all) | Keep each pass's R-numbers | B2 scale R0–R7 and B4 durability R0–R4 collide; rename, e.g. `S0–S7` and `D0–D4` (R1 decides) | One meaning per prefix | R1 ID table |

---

## 5. Top 10 plan requirements

The plan fails without each of these.

1. **One frozen atlas, key schema and ID scheme before any crate.**
   - At most 10 crates are created in M0–M6, all on the journey spine (DR-X5-14, DR-X2-19, IW-01).
   - One meaning per ID prefix (§4 row 13).
   - One owner crate per key: `CandidateDesign`, `SpecimenRef`, `StateCheckpoint`, `ObservationRef`, `ProtocolId`, `StudyId`, `RunReceipt` (IW §8 item 1).
2. **Substrate by closure tier.**
   - The V0 leaf in-process by exact git+rev, with a hash-preflighted path as fallback.
   - fs-thermochem only through `fchem-thermo-bridge`.
   - fs-material and fs-thermal only in the worker until RECONV.
   - One `Cx` owner, with a single-id CI check after every sibling bump (A-10).
   - G-B1-0 compile and toolchain receipt at M0 week 1.
3. **Authority by admission only.**
   - `Option<AdmittedColor>` plus `EstimatedDeclaration`.
   - The xtask colour gate (CGR-03).
   - Deny-all until `fchem-ledger` owns an `AdmissionVerifier`.
   - No L4 claim in M0–M12 (DR-X1-3, A-2).
4. **State-qualified identity.**
   - Formulator-native recipes; achieved state is never an edit.
   - Slot subjects include `StateCheckpointRef`.
   - Exposure order is part of identity (A-4).
   - Method-keyed property keys for Tg and compression set (MOR C122/C124, DR-X1-11).
   - Card-declared required axes (DR-X1-4).
5. **Computed values never enter the measured corpus.**
   - chemdb holds measured or reference packs only.
   - Computed values reach laws only as worker inputs bound to a run record.
   - Lint I-M5 (DR-X5-11, A-9).
   - B2 K3 stop-ship.
6. **Protocol-run gym with teeth.**
   - Record symmetry between virtual and measured runs; tri-state verdicts.
   - Null-0/1/2 and Null-R on every claim.
   - The gap ladder before VOI.
   - A probe-tack endpoint for tack acceptance.
   - An independent acquisition commitment, plus planted positive controls, for qualification (A-1, A-5, A-7).
   - Hard budget envelopes.
7. **Verification gauntlet with liveness.**
   - CG0 exact invariants on every run and every gym record.
   - `fchem-claims.json` with `check-chem-claims`.
   - Green only with every battery gate live in both directions.
   - Kill criteria K-B6-1 (ceremony), K-B6-2 (a fooled gate is Sev-0) and K-B6-3 (cost; CG0 never dropped).
8. **Durability as forecasts and refusals.**
   - MR47 typing of every coating output.
   - No "years" claim before ≥59 units × about 36 months.
   - No-claim below the lowest tested temperature (the C042 default).
   - Detector power reported against a stated competing channel (MOR C142).
   - Field and retained samples are capped at Estimated.
9. **Dated data tasks with fail-closed defaults.**
   - The PU-series search by M2 (DR-X2-04).
   - Six CC-BY PCM-composite DOIs (DR-X2-17).
   - OPEN-B5-LAB by M3.
   - Licence tiers, with SRD excluded by rule, PolyMetriX pinned by DOI and md5, and PI1070 never used for Tg.
   - The lineage audit before any Tg corpus counts as evidence (MOR R007).
10. **An owner-ruling packet in week 1, each item with its stated default** (MOR S003), in critical-path order:
    1. workspace approval under `~/projects`;
    2. C030 matdb destination (local sealed chemdb, destination-agnostic emitter);
    3. C041 "bottom-up", with C113/C116 (middle-out; MD as a research lane);
    4. C095 "cooling" (score both observables separately);
    5. C042 extrapolation (no-claim); C044 dependencies (Franken-only); C001 loss order; thresholds and duties (bounds-only).
