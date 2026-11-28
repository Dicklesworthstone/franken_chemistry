# PLAN SPINE — binding brief for drafting COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md

Lead operator: Claude Code session, 2026-11-27. This file is **binding** on every drafter. If a source contradicts it,
follow this file and record the conflict in your `DRAFTER NOTES` block (§9).

## 1. Deliverable and voice

- **Target.** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, written as a
  sibling of the FrankenSim, FrankenMining and FrankenAccounting plans.
- **Audience.** A fresh implementing agent, or an expert human, who has read none of the planning artifacts. The
  plan must be **self-contained**:
  - explain every concept the first time it appears;
  - give the reason for every architectural choice;
  - never say "see B3" in place of content.
- **Provenance.** Cite in brackets after the claim, for example "(DR-X1-3; C121; E019)". These are pointers, not
  substitutes for content. In-text codes:
  - DR-*: disagreement and adjudication rows;
  - C###: audited MOR claims;
  - E###: MOR_CASE evidence;
  - IW-##: idea-wizard ideas;
  - D-###: meta disagreement register;
  - ADR-###: decision records.
- **Labels.** Bold, at the start of a claim or row:
  - **FACT**: verified, cited;
  - **DESIGN**: decided here;
  - **HYPOTHESIS**: testable, not yet tested;
  - **TARGET**: a measurable goal, calibrated later;
  - **OPEN**: unresolved; always with a fail-closed default;
  - **[U]**: unverified external statement.
- **Style.**
  - Use FrankenSim house style: dense, concrete, tables where they carry structure, short declarative sentences.
  - No marketing, no filler, no restating of the brief.
  - Wrap prose at about 118 characters.
  - Use `code` for crate, type and file names.
  - Write times as "month n" or "week n". **M0–M6 are phases, never months** (ADR-014).
  - Numbers carry units and a source.

## 2. The thesis in five sentences (all parts must be consistent with this)

1. FrankenChemistry is a bottom-up virtual chemistry and materials-design system, and a **gym** for virtual
   experiments. It is built in pure Rust on asupersync, the franken suite and FrankenSim, and it extends FrankenSim's
   materials database rather than forking it.
2. **Bottom-up is the architecture; middle-out is the build order; evidence decides authority.** The full scale ladder
   is designed and on the roadmap:
   - SR0: identity of elements, formulas, molecules, polymers and formulations;
   - SR1a: group contribution and QSPR;
   - SR1b: network statistics;
   - SR2: mesoscale, cellular and composite;
   - SR3: classical MD;
   - SRM: QM/tight-binding, coarse-grained/DPD, ML potentials and phase-field;
   - FrankenSim continuum (through the worker);
   - product-level virtual experiments.

   The critical path starts at the rungs whose physics decides both flagships (network, cellular and composite,
   continuum). Each molecular rung earns authority **per parameter slot**, against a cheaper null.
3. Every number the system emits is a typed claim:
   - FrankenSim's `Verified` for model-free enclosures only;
   - `Estimated` sealed in an `EstimatedDeclaration` for every model output;
   - `Validated(regime)` only through a deny-all `AdmissionVerifier` that requires independent, anchored
     measurements;
   - or a typed refusal that names the measurement that would decide the question.
4. The gym's atom is a **protocol run**: a virtual standard test on an identified specimen with an exposure history,
   producing an observation record symmetric with a real lab record. Studies, tasks and design campaigns are built
   from protocol runs. They are scored against requirements, mandatory null comparators and foil materials, with
   discovery and confirmation lanes separated.
5. Durability is expressed as forecasts, comparisons, mechanism discrimination and refusals, never as service life
   (FrankenSim MR47). The binding constraint is data and owner rulings, not code.

## 3. Owner intent vs session defaults (critical framing)

- **FACT.** The owner asked for "a complete bottoms up simulation system and gym" for virtual chemistry experiments,
  materials-science analysis and new-material design (E002).
- **FACT.** The session found that, under RULE 1.1 (≤16 GiB, ≤8 cores, ≤1 h per run), all-atom MD delivers no
  flagship quantity at decision grade. Only a W7 density/timing pilot fits one run (C114, D-001).
- **DESIGN (ADR-015).** The plan therefore builds the **complete ladder** as first-class roadmap work:
  - SR3 and the SRM lanes are designed in full: crates, data models, gates and work packages;
  - they are built in phases M2–M6;
  - each lane runs as a campaign lane with an explicit budget envelope;
  - none sits on the flagship critical path until its admission gate passes.

  The owner may promote molecular rungs onto the critical path (OPEN-OWN-04). The plan must show the arithmetic
  (D-001) and say what changes if the owner does so.
- Do not describe the molecular rungs as dropped, deferred indefinitely or out of scope. They are **gated**.

## 4. Fixed structure (section numbers are fixed so cross-references work)

| Part | Sections | Drafter |
|---|---|---|
| Header + PART 0 DOCUMENT CONTROL | 0.1 labels · 0.2 what "implemented" means · 0.3 ID prefixes · 0.4 the most important sentences · 0.5 subsystem codenames · 0.6 how this plan was produced · 0.7 plan hygiene | D1 |
| PART I THESIS | §1 What virtual chemistry gets wrong and what FrankenChemistry is · §2 Bets with falsifiers · §3 Readers and their questions · §4 Goals, non-goals, anti-goals · §5 North-Star scenarios | D1 |
| PART II THE EPISTEMIC CORE (Assayer) | §6 Claim model: origin × form × permission, ER rungs, colours · §7 Admission and the no-laundering rules · §8 Property identity: method-keyed, state-qualified · §9 Durability evidence doctrine (Patina's epistemics; DUR0–DUR4) · §10 Forecasts, calibration and scoring · §11 Known knowns / known unknowns / unknown unknowns | D2 |
| PART III THE SCALE LADDER (Ladder) | §12 Ladder architecture: rungs, parameter slots W1–W7, handoff contracts · §13 SR0 identity: elements, formulas, molecular graphs, polymers, formulations · §14 SR1a group contribution and QSPR · §15 SR1b network statistics · §16 SR2 mesoscale, cellular and composite · §17 SR3 classical MD (campaign lane) · §18 SRM lanes: tight-binding/QM, CG/DPD, ML potentials, phase-field · §19 Condensed-phase thermodynamics and kinetics via fs-thermochem · §20 Continuum through FrankenSim (the worker's law set) · §21 Compute budgets and fidelity limits | D3 |
| PART IV THE GYM (Bench) | §22 The protocol run as the atom · §23 Protocol cards, kernels and virtual instruments · §24 Specimens, exposure histories and state checkpoints in the gym · §25 Tasks, requirements, verdicts and null comparators (Arena) · §26 Studies, the Study IR and design campaigns · §27 Discovery and confirmation lanes, prediction seals, gap ladder then VOI · §28 Integrity: foil audit, anti-exploitation, detectors · §29 The agent surface (Hood): CLI, daemon, MCP, refusals, Five Explicits | D4 |
| PART V MATERIALS DATA (Stockroom) | §30 Identities and the key schema · §31 Formulator-native representation · §32 Extending FrankenSim's matdb: pack families, namespaces, dual-destination emitter, re-keying, upstream asks · §33 Licence tiers and the clean-room firewall · §34 Data acquisition and the minimum validation corpus (MVC) · §35 The lab round-trip kit · §36 Materials-science analysis workflows (fitting, master curves, card generation) | D5 |
| PART VI FLAGSHIP JOURNEYS | §37 Journey method: journeys as data, receipts, wedge exits · §38 J-A cooling viscoelastic foam · §39 J-B soft-touch coating that does not turn sticky · §40 What each journey may claim, month by month | D6 |
| PART VII SUBSTRATE, SUITE AND ENGINEERING (Airlock) | §41 Suite consumption: postures, Tier A/B, FD ledger · §42 asupersync: Cx ownership, regions, budgets, cancellation, lab runtime · §43 The worker airlock (FCHEMWK, batching, RECONV) · §44 Workspace, crate map, creation schedule, LOC budgets · §45 Numerics posture and determinism classes · §46 Performance and resource envelopes (RULE 1.1 machine law) · §47 Security, licences and supply chain | D7 |
| PART VIII VERIFICATION, GATES, RISKS AND OPEN QUESTIONS (Titration) | §48 The chemistry gauntlet: CG0–CG5, CGX, CGR, CGO · §49 The claims registry (`fchem-claims.json`) · §50 Gate register · §51 Kill criteria · §52 Risks and the pre-mortem · §53 Open questions and the owner-ruling packet | D8 |
| PART IX DELIVERY | §54 Milestones M0–M6 · §55 Work packages · §56 The first beads (BD-001…) | D9a |
| APPENDICES | A Glossary · B Brenner verdict register · C Idea-wizard 30→5→15 · D EV matrix · E Mathematics compendium · F Upstream asks and the foundation dependency ledger · G Evidence register index · H MOR fold-in · I Prior art: adopt / adapt / reject | D9b |

## 5. Codenames (use them; define them in §0.5)

| Codename | What it is | Crates |
|---|---|---|
| **Alembic** | identity layer | fchem-elements, -formula, -molgraph, -polymer, -formulation, -registry, -specimen, -io |
| **Assayer** | claim authority | fchem-claim, fchem-admit |
| **Stockroom** | data, packs, licence firewall, sealed chemdb | fchem-packs, `data/chemdb`, `data/chemreg` |
| **Ladder** | scale rungs | fchem-rung-gc, -network, -meso, -md, [M] -qm/-cg/-mlip/-phasefield, fchem-thermo-bridge |
| **Patina** | durability and aging | fchem-durability |
| **Bench** | the gym | fchem-protocol, -arena, -gym, -ir, -ledger |
| **Airlock** | runtime and worker boundary | fchem-runtime, -wire, -fsim-client, workers/fsim-worker (fchem-fsim-worker, fchem-laws) |
| **Titration** | verification | fchem-vv, xtask |
| **Hood** | agent surface | fchem-cli (bins `fchem`, `fchemd`), adapters/mcp/fchem-mcp |

## 6. Binding decisions

- **Canonical sources.**
  - Crate map, ID scheme, key schema, upstream asks, glossary and ADR-001 to ADR-014: `planning/brenner/analyses/R1_unified_crate_map_and_schema.md`.
  - Verdicts, bets, build order, owner packet and residual risks: `planning/brenner/distillations/meta_synthesis.md`.
  - Settled disagreements: `planning/brenner/distillations/disagreement_register.md` (D-001 to D-015).
  - Audited claims: `MOR_CLAIMS.jsonl` and `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`.
- **Additional ADRs (lead operator):**
  - **ADR-015.** Full ladder as roadmap with campaign lanes (§3 above).
  - **ADR-016.** The creation schedule must be **dependency-closed**. A crate may not depend on a crate scheduled
    later. Where R1's schedule breaks this, move minimal versions earlier (for example a minimal `fchem-arena` and a
    receipts-only `fchem-ledger` at M1) or defer the dependent feature. Record every move. Keep R1's separate crates
    and do **not** take the X-R1-6 merges by default. Enforce KILL-PORT-02 (a crate created ahead of its row) and the
    14-day journey-receipt freeze. The owner may choose the merges (OPEN-OWN-09).
  - **ADR-017.** Times use "month n". M0 = months 0–2, M1 = 2–6, M2 = 6–12, M3 = 12–18, M4 = 18–24, M5 = 24–30,
    M6 = 30–36. The plan covers 36 months. DUR4 needs ≥59 units observed through the full horizon. If the owner caps
    at 24 months, no DUR4 claim is made (OPEN-OWN-08).
  - **ADR-018.** The default for every owner question is the meta §6 default, except "bottom-up" (OPEN-OWN-04).
    Its default is: full ladder designed and on the roadmap; middle-out critical path; SR3 and SRM as gated campaign
    lanes; MD/QM compute only inside RULE 1.1 envelopes until the owner rules on restart chains (OPEN-OWN-02).
  - **ADR-019.** "Consume, never fork." FrankenSim and every sibling are read-only to this program. Every change
    there is an upstream ask (UA-*), routed through the owner. Data that should live in FrankenSim's corpus is
    emitted by a destination-agnostic emitter, so it can be submitted upstream as pack PRs (OPEN-OWN-03).
- **Owner-ruling IDs.** OPEN-OWN-01 to OPEN-OWN-14 follow meta §6 items 1 to 14, in that order.
- **Bets.**
  - BET-01 to BET-13 are meta §5 BET-1 to BET-13, in order.
  - BET-14: the bottom-up bet. At least one SR3 or SRM slot passes per-slot admission (beats its cheaper null on a
    frozen paired test) by M4.
  - BET-15: the gym-integrity bet. The foil audit and null arms catch every planted spec loophole in the M1 hostile
    qualification set.
  - BET-16 to BET-19 come from B6 (β-B6-1 to β-B6-4, as mapped in R1 §3.3).
- **Journeys.** J-A is the **cooling viscoelastic foam**; J-B is the **soft-touch coating**. The first public
  journeys are:
  - `J0-touch`: a PCM coupon through the worker's `PcmComposite` and fs-thermal; the contact transient and latent
    capacity are scored separately;
  - `J0-network`: PU stoichiometry → gel point, sol fraction and plateau modulus, Rank-capped beside R∅;
  - the coating refusal journey, on the same contract.

  Both flagships are parameterised as data in `data/journeys/`. No crate is named after a flagship (INV-SUB-05).
- **Verification.** B6's tiers, renamed G-VV-CG*-nn per R1. Two-directional liveness: a planted defect must fail and
  the honest version must pass. A fooled gate is Sev-0.
- **Envelopes.** RULE 1.1 (≤16 GiB, ≤8 cores, ≤3600 s) is the machine law, enforced by `fchem-runtime` as a hard
  cap. Retries and resumes are charged cumulatively.
- **Toolchain.** `nightly-2026-08-31`, with a week-1 compile receipt. One asupersync package id per workspace
  (0.7.0), proven on every CI run.

## 7. What "complete" must cover beyond the two flagships

The owner asked for a general system: virtual experiments, materials analysis and new-material design. Parts III–V
must make the general capability explicit, not only the flagships. Cover at least:

- the virtual instrument library: DSC, DMA, TGA, rheometer, probe tack, contact temperature/effusivity, compression
  set, humidity/thermal aging chamber, sorption, solubility/Hansen, and later calorimetry and spectroscopy as [M];
- analysis workflows: DMA master curves, WLF/TTS fitting, DSC Tg/latent-heat extraction, card generation, mechanism
  discrimination;
- the design loop: formulation space, constraints, campaigns, VOI;
- how a third flagship is added as data, without new crates.

## 8. Required elements every part must carry, where relevant

- A verdict or summary table at the top of each major section.
- The data model, as Rust-like type sketches where useful (sketches, not code).
- Invariants (INV-*), gates (G-*) and kill criteria (KILL-*) using R1's IDs.
- OPEN items, each with a fail-closed default.
- Failure modes.
- How the part serves J-A and J-B.

## 9. Drafter rules

- Write only your output file under the scratchpad `plan_parts/` directory given in your prompt.
- Never edit sources. Never delete files. All repositories are read-only.
- Read the sources named in your prompt. Read large files in parts; never read a file over 1 MiB whole.
- Do not invent facts, numbers, citations or licence terms. Unverified statements get **[U]**.
- Keep IDs exactly as in R1 §3. Never renumber an ID that R1 or the meta synthesis assigns.
- End your file with a fenced block headed `DRAFTER NOTES`. List contradictions you found between sources, places
  where you departed from this spine and why, and cross-references to other parts that you assumed. The lead strips
  this block at integration.
