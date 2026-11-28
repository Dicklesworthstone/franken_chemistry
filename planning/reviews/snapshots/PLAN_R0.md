# COMPREHENSIVE PLAN FOR FRANKENCHEMISTRY

> **FrankenChemistry** (`franken_chemistry`; crates `fchem-*`; binaries `fchem` and `fchemd`; MCP adapter
> `fchem-mcp`) is a bottom-up virtual chemistry and materials-design system, and a gym for virtual experiments,
> written in pure memory-safe Rust on asupersync, the franken suite and FrankenSim. It gives elements, molecules,
> polymers, formulations and specimens exact identities, runs virtual standard tests on them through a scale ladder
> that reaches from group contribution to FrankenSim's continuum solvers, and scores every result against
> requirements, mandatory null comparators and foil materials. Every number it emits is a typed claim (`Verified`
> only for model-free enclosures, `Estimated` for every model output, `Validated(regime)` only through admission
> against independent anchored measurements) or a typed refusal that names the measurement that would decide the
> question. It extends FrankenSim's materials database with measured, licence-clean cards, and never forks it.

| Field | Value |
|---|---|
| Document | `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` |
| Version | 0.1 draft. First comprehensive pass, assembled from parallel part drafts against `planning/PLAN_SPINE.md`. Review rounds follow (§0.6.1). |
| Date | 2026-11-27 |
| Status | PLAN. The repository is greenfield: no code, workspace or README exists (FACT, E001). Every capability statement is DESIGN or TARGET unless labelled FACT. Nothing here is implemented in the §0.2 sense. |
| Sibling plans mimicked | `frankensim/COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` (FSIM: Decalogue, Bets, Gauntlet); `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` (FMINE: document control, claim discipline); `franken_accounting/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md` (FA: the "fossils" thesis); `franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md` (gym precedent, E033) |
| Process artifacts | `MOR_CASE.md` (case file, E001–E147); `MOR_CLAIMS.jsonl` (152 audited claims, C001–C152); `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` (MOR report, run `20261127T185330Z`); `planning/brenner/` (question of record, B1–B7, X1–X5, adjudications, distillations, disagreement register, meta-synthesis, R1); `planning/idea_wizard/` (30 → 5 → 15); `planning/PLAN_SPINE.md` (binding drafting brief) (§0.6) |

---

# PART 0 — DOCUMENT CONTROL

## 0.1 Normative language, labels and notation

MUST, SHOULD and MAY (and their negations) follow RFC 2119. Each load-bearing claim or row opens with a bold label.

| Label | Meaning | Who may change it |
|---|---|---|
| **FACT** | Verified in a cited file, command, execution, audited MOR claim or adjudication. Code facts cite `repo/path:line` and, where it matters, the commit. | Only new evidence |
| **DESIGN** | A decision this plan makes, with its reason. | An ADR (§0.7) |
| **HYPOTHESIS** | A testable belief that names the test that would confirm or kill it. | The named test |
| **TARGET** | A measurable goal. It is not a measurement until a gate records the measured value. | A gate result |
| **OPEN** | Unresolved, with a named decider and a **fail-closed default**, so the plan runs without the answer. | The decider |
| **[U]** | An external statement (literature, standard, licence, vendor figure) not verified in this program. | Verification |

Plan-wide rules:

1. A number without a label, a unit and a source is a defect. Provenance goes in brackets after the claim, for
   example "(DR-X1-3; C121; E019)": DR-* adjudication and disagreement rows, C### audited MOR claims, E### MOR_CASE
   evidence, IW-## idea-wizard ideas, D-### meta disagreement-register rows, ADR-### decision records. A bracket is a
   pointer, never a substitute for content.
2. FrankenSim's ambition tags are kept: **[S]** solid, **[F]** frontier, **[M]** moonshot (FSIM §0). Nothing tagged
   [M] sits on the flagship critical path until its admission gate passes (ADR-015).
3. **Time** is "month n" or "week n". **M0–M6 are phases, never months** (ADR-014, ADR-017): M0 = months 0–2,
   M1 = 2–6, M2 = 6–12, M3 = 12–18, M4 = 18–24, M5 = 24–30, M6 = 30–36; session "Mn" meaning month n is translated.
4. **Plan labels are not runtime claim classes.** The system's own vocabulary is defined in Part II: fs-evidence's
   declared `Color` (`Verified`, `Validated(regime, dataset)`, `Estimated`) and the opaque `AdmittedColor` that alone
   carries authority (§6, §7); `ClaimOrigin` × `ClaimForm` × `UsePermission` and `EstimatedDeclaration` (§6); `ER-N`,
   `ER-E0`, `ER-E1`, `ER-V` (§6, §10); `DUR0`–`DUR4` and MR47 (§9); FrankenSim maturity L1–L5, quoted verbatim and
   applied to capabilities only (§48). A plan FACT never implies a runtime `Verified` claim.

## 0.2 What "implemented" means

A capability is *implemented* only when all seven hold (after FMINE §0.2 and the suite's one-`CONTRACT.md`-per-crate
convention, E004, E030, E032):

1. **Code** in the crate the crate map assigns (§44), inside its LOC budget, created no earlier than its row in the
   dependency-closed creation schedule (ADR-016; KILL-PORT-02).
2. **CONTRACT.md** with every section §44 fixes: purpose, inputs, outputs, invariants, refusal codes, determinism
   class, claim origin/form/permission per output, validity domain, oracles, known gaps, and the journey step served.
3. **Tests** against pinned oracles never regenerated from the candidate (CGO, §48), with CG0 exact-invariant tests
   for composition, conservation, simplex closure or detailed balance, and LabRuntime cancellation tests for any `Cx`.
4. **Gates live in both directions:** every gate its claim rows obligate (§48) fails its planted defect and passes its
   honest fixture on the current commit. A fooled gate is Sev-0 (KILL-VV-02).
5. **A green claims-registry row** in `fchem-claims.json` under `check-chem-claims`, with measured values, not targets
   (§49); no naked number crosses a crate boundary.
6. **A journey receipt** no older than 14 days that exercises the public API on a live journey (`J0-network`,
   `J0-touch`, the coating refusal journey or later) and yields a quantity that was not an input (IW-01; §37).
7. **Docs:** a documented `fchem --json` schema, stable exit and refusal codes, a Claim Passport rendering (IW-03) and
   a `robot-docs` example executed in CI (§29).

Anything less is *partial*, and status documents MUST say so. "Implemented" says nothing about physical authority: an
implemented capability may still emit only `Estimated` claims, and usually will.

## 0.3 Stable identifier prefixes (never renumbered; retired IDs are tombstoned)

The scheme is R1 §3.1. IDs are never reused or deleted; a superseded row keeps `superseded_by` or `tombstone: <reason>`.

| Prefix | Meaning | Format | Absorbs |
|---|---|---|---|
| GOAL / NONGOAL | Goals / explicit non-goals (e.g. no service-life claims, MR47) | `GOAL-01` | sibling convention |
| BET | A hypothesis with a falsifier and a milestone | `BET-01` | β1–5 (B2), BET-G1–5 (B3), BET-B5-*, β-B6-* |
| INV | Code- or CI-enforced invariant | `INV-<AREA>-01` | I-*, I-M*, I-W*, R-RAT-*, INV-B6-* |
| NL | No-laundering rule | `NL-01` | mining NL-1…8 precedent |
| G | Gate | `G-<AREA>-01` | G-B1-*, GATE-*, G-FC-*; B6 rows as `G-VV-CG0-01` |
| KILL | Kill criterion with fallback (E036: unmeasured = killed) | `KILL-<AREA>-01` | K1–K4, K-B1-*, KILL-B5-*, K-B6-*, B3 KILL-* |
| ADR | Decision record | `ADR-001` | R1 §0 (ADR-001–014); spine (ADR-015–019) |
| OPEN | Open item with fail-closed default | `OPEN-<AREA>-01` | OPEN-T1/G, OPEN-GYM-*, OPEN-B5-*, O-B6-* |
| FD | Dependency-ledger row | `FD-01` | robotics FD-01…17 precedent |
| M0–M6 | Milestones (phases; months per §0.1 rule 4) | `M3` | B5 M0–M4; B3's local M1–M4 |
| BD | Build-order bead, topological | `BD-001` | robotics precedent |
| RISK | Risk row | `RISK-01` | PM-1…PM-6 |
| UA | Upstream ask | `UA-01` | R1 §4.7 |
| DR | Disagreement-register row (session artefact) | `DR-X1-01` | cited verbatim, not renumbered |
| J / TASK / PROT | Journey; task file; protocol card | `J-A-01`; `TASK-J-A-01-01`; `PROT-DSC-01` | A = cooling foam, B = soft-touch coating |
| SR | Scale rung | `SR0`, `SR1a`, `SR1b`, `SR2`, `SR3`, `SRM-QM` | B2 R0–R3, [M] |
| W | Rung work slot | `W1`…`W7` | B2 |
| DUR | Durability ladder | `DUR0`…`DUR4` | B4 R0–R4 |
| ER | Claim evidence rung | `ER-N`, `ER-E0`, `ER-E1`, `ER-V` | MOR R005 |
| GF / PD | Known-answer fixture / planted defect | `GF-01` / `PD-01` | B3 GF-1…7; B6 P1…P12 |
| MVC / NULL | Validation corpus / null comparator | `MVC-0`; `NULL-0/1/2/R` | B5; DR-X2-08 |
| P-FCHEM-* | Admission policy name | `P-FCHEM-ADMIT-1` | IW-02 |
| FCHEM-<AREA>-<CODE> | Stable refusal code | `FCHEM-IO-SMILES-SYNTAX` | B1, B7 |
| NS | North-Star scenario (added by this plan, §5) | `NS-01` | FMINE precedent |
| AN | Anomaly record opened by a monitor alarm; an open AN freezes promotion in its family (added by this plan, §11.3) | `AN-001` | — (new; OPEN-CLM-06) |

**Area codes** (R1 §3.1): SUB substrate, DATA corpus/licence, ID identity/keys, CLM claims/authority, RUNG rungs, DUR
durability, PROT protocols, GYM gym, VV verification, WK worker, WEDGE wedge exits, PORT portfolio, OWN owner
decisions. This plan adds IO (interop formats), which R1's own example and B7's format refusals already use.

**Conventions binding every part.**

- **Owner rulings.** `OPEN-OWN-01`–`14` are meta-synthesis §6 items 1–14, in order. R1's `OPEN-OWN-LAB` is an alias
  of `OPEN-OWN-06`, and R1's `OPEN-OWN-RIDER` is part of `OPEN-OWN-13`.
- **Bets.** `BET-01`–`13` are meta §5 BET-1–13 in order, `BET-14` the bottom-up bet, `BET-15` the gym-integrity bet,
  `BET-16`–`19` B6's β-B6-1–4 (§2). R1 §3.3's provisional bet mapping is superseded; local bets keep local names.
- **Local → canonical** (R1 §3.3): G-B1-0/-1/-2 → G-SUB-01/-02/-03; R002 probe → G-WK-00; G-B1-3 → G-WK-01; RECONV →
  G-WK-02; G-FC-0…4 → G-WEDGE-00…04; B2 K1/K2 → KILL-RUNG-01/-02; K-B1-1 → KILL-SUB-01; KILL-B5-01…08 →
  KILL-WEDGE-01…08; K-B6-1…3 → KILL-VV-01…03; GATE-VOI-01 → G-GYM-08; CG*-nn → G-VV-CG*-nn; PM-1…6 → RISK-01…06.
- **Refusals** are `FCHEM-<AREA>-<CODE>`; B3's numeric `FCHEM-REF-101`…`-850` stay as aliases in the §29 catalogue.
- **Tombstones on record:** `ClaimOriginClass` (ADR-003); the throughput arm of KILL-B5-03, whose density arm moved to
  the gauntlet (DR-X2-05); "L3-RANK", which is not a maturity level (DR-X2-10).
- **Keys** (`CandidateDesign`, `SpecimenRef`, `StateCheckpoint`, `ObservationRef`, `ProtocolId`, `TaskId`, `StudyId`,
  `RunReceipt`) are types with one owner crate each (§30), not ID prefixes.

## 0.4 The most important sentences

1. **FrankenChemistry is a bottom-up virtual chemistry and materials-design system, and a gym for virtual
   experiments,** in pure Rust on asupersync, the franken suite and FrankenSim. It extends FrankenSim's materials
   database and never forks it (§1.3).
2. **Bottom-up is the architecture; middle-out is the build order; evidence decides authority.** The full ladder is
   designed and on the roadmap. Molecular rungs are **gated campaign lanes**, not dropped; each earns authority per
   parameter slot against a cheaper null (ADR-015; §1.5, §12).
3. **Authority comes only from admission.** `Verified` exists only for model-free enclosures; every model output is
   `Estimated` in an `EstimatedDeclaration`; `Validated(regime)` is minted only by the `AdmissionVerifier` in
   `fchem-admit`, which is deny-all for `Validated` until a `ReceiptStore` and an independent acquisition commitment
   exist (ADR-004 as amended, §7.1). Computed values never enter the measured corpus (IW-02; NL-01, NL-05; §7).
4. **A typed refusal is an output.** Where no verifiable model exists (tack beyond a screen, chemical compression set,
   years of life), the answer names the measurement that would decide the question (§29).
5. **Every claim stands beside its nulls,** R∅ (measured cards through existing laws) and NULL-0/1/2/R; a claim that
   does not beat them is reported so (§25).
6. **The gym's atom is the protocol run,** whose record has the shape of a lab record; studies, tasks and campaigns
   are built from it, with lanes separated and predictions sealed before their measurements (§22–§28).
7. **Journey-first.** `J0-network`, `J0-touch` and the coating refusal journey run on every merge: their worker-free
   stages from M0 (as an `fchem-vv` test target, ADR-016.7), `J0-touch`'s worker stage from the later of G-WEDGE-00
   and G-WK-00 (ADR-016.10), and `J0-network`'s network stage from M1 (ADR-016.3); a product
   crate off every journey receipt for 14 days freezes; a crate created early trips KILL-PORT-02 (§37, §44).
8. **The worker airlock.** FrankenSim's continuum laws run in a separate workspace behind the `FCHEMWK` wire until
   G-WK-02 RECONV passes; the main graph consumes only FrankenSim's asupersync-free leaf by exact git rev, with
   `fchem-runtime` as sole `Cx` owner (§41–§43).
9. **RULE 1.1 is machine law:** ≤16 GiB, ≤8 cores, ≤3600 s per run, builds and tests included, enforced as a hard
   cap with retries charged cumulatively; larger runs need the owner's written approval (OPEN-OWN-02; §46).
10. **Durability is forecasts, comparisons, mechanism discrimination and refusals, never service life** (MR47). DUR4
    needs ≥59 units observed through the full horizon; nothing is claimed below the lowest tested temperature (§9).
11. **The binding constraint is data and owner rulings, not code.** The month-3 branch decides what is built if
    rights-cleared crosslinked-PU and PCM-composite data do not exist (§34, §53).
12. **Consume, never fork.** FrankenSim and every sibling are read-only; every change there is an upstream ask routed
    through the owner; fs-material and fs-couple are never edited (ADR-019, ADR-011).
13. **Identity is state-qualified and method-keyed, and designs are recipes:** wet-then-hot and hot-then-wet never
    share a state-dependent claim, `Tg_DSC_mid` is not a DMA Tg, and achieved state is predicted, never set (§8, §31).
14. **A gate counts only while live in both directions;** a fooled gate is Sev-0 (§48).
15. **No crate is named after a flagship;** J-A, J-B and later flagships are data in `data/journeys/` (INV-SUB-05).
16. **Every OPEN has a fail-closed default,** so the plan runs from week 1 without any owner answer (§53).

## 0.5 Subsystem codenames

Each bounded context has a short handle mapping to a fixed set of crates (§44); no codename is a crate name.

| Codename | What it is | Crates | Home |
|---|---|---|---|
| **Alembic** | identity layer | `fchem-elements`, `-formula`, `-molgraph`, `-polymer`, `-formulation`, `-registry`, `-specimen`, `-io` | §13, §24, §30, §31 |
| **Assayer** | claim authority | `fchem-claim`, `fchem-admit` | Part II |
| **Stockroom** | data, packs, licence firewall, sealed chemdb | `fchem-packs`, `data/chemdb`, `data/chemreg` | Part V |
| **Ladder** | scale rungs | `fchem-rung-gc`, `-network`, `-meso`, `-md`, [M] `-qm`/`-cg`/`-mlip`/`-phasefield`, `fchem-thermo-bridge` | Part III |
| **Patina** | durability and aging | `fchem-durability` | §9, §10 |
| **Bench** | the gym | `fchem-protocol`, `-arena`, `-gym`, `-ir`, `-ledger` | Part IV |
| **Airlock** | runtime and worker boundary | `fchem-runtime`, `-wire`, `-fsim-client`, `workers/fsim-worker` (`fchem-fsim-worker`, `fchem-laws`) | Part VII |
| **Titration** | verification | `fchem-vv`, `xtask` | Part VIII |
| **Hood** | agent surface | `fchem-cli` (bins `fchem`, `fchemd`), `adapters/mcp/fchem-mcp` | §29 |

- **Alembic** owns what a thing *is*: content-addressed identities for elements (atomic-weight intervals), formulas
  (exact `ElementalMatrix` rows), molecular graphs (canonical BLAKE3 identity, a SMILES subset), polymers (BigSMILES,
  molecular-weight distribution and basis), formulations (exact rational simplexes in formulator units), routes,
  specimens and ordered exposure histories. It computes no physics; `fchem-io` adds formats a journey needs (D-009).
- **Assayer** owns what a number may *mean*: origin, form and a *granted* (never declared) use permission. `fchem-admit`
  holds the only `AdmissionVerifier`: `Verified` from model-free enclosures, deny-all for `Validated` until receipts,
  an independent acquisition commitment and anchored measurements exist (ADR-004; D-005). An auditor can read it all.
- **Stockroom** owns the data: matdb-format packs, four licence tiers (T-OPEN, T-SHAREALIKE, T-FACTS, T-QUARANTINE),
  quarantine, the corpus seal and no-laundering lints; `data/chemdb` is measured or reference only. Measured cards
  arrive through the lab kit and leave through a destination-agnostic emitter as candidate upstream PRs (OPEN-OWN-03).
- **Ladder** owns the physics below the continuum: each rung fills named parameter slots of a consuming law; [M] crate
  names are reserved and not created before their gates (KILL-PORT-01); `fchem-thermo-bridge` is the only importer of
  fs-thermochem, so kinetics algebra stays upstream (ADR-010).
- **Patina** owns time and degradation: endpoint contracts, DUR0–DUR4, three separate coating state variables
  (reversible water, irreversible scission, non-volatile migrant; C067), competing-channel mechanism cards and
  registered forecast objects. It never emits a service life (MR47; C143).
- **Bench** owns the gym: protocol cards over seven kernels (`oscillatory_sweep`, `thermal_scan`, `contact_transient`,
  `isothermal_hold`, `load_unload`, `mass_tracking`, `diffusion_cell`), tasks, tri-state verdicts, nulls, the
  prediction registry, the gap ladder (VOI after G-GYM-08), detectors, the JSON study AST and the receipt ledger.
- **Airlock** owns execution: `fchem-runtime` is the only constructor of `asupersync::Cx` and enforces RULE 1.1 as a
  hard cap; `FCHEMWK` v1 frames (`fchem-wire`) build in both workspaces; `fchem-fsim-client` runs cancel → drain →
  finalize; the worker evaluates FrankenSim's law owners in batches through `fchem-laws` adapters (ADR-011).
- **Titration** owns verification: gauntlet drivers, planted defects, the `fchem-claims.json` checker, the fs-vvreg
  partition wrapper and `xtask` checks (claims, licences, substrate, maturity wording, colour construction, liveness).
- **Hood** owns the agent surface: `fchem` (JSON-lines robot CLI, typed refusals, next actions), `fchemd` (job daemon,
  single ledger writer) and `fchem-mcp`, in its own workspace while fastmcp_rust pins asupersync `=0.6.2` (ADR-008).

## 0.6 How this plan was produced (compact provenance)

1. **Sibling study.** FrankenSim's plans, crate contracts, `data/matdb/`, docs and pack compiler; the FrankenMining,
   FrankenAccounting and FrankenRobotics plans; asupersync; the suite READMEs (E004–E038). Commits read: frankensim
   `6383b27a`, asupersync `f7ef0be3`, franken_mining `5f6659c3`, franken_accounting `13469530`, franken_robotics
   `5cc48c94`.
2. **Neutral case file** `MOR_CASE.md`, built before any design argument: decision contract, a lead-proposed loss
   function awaiting ratification (C001), and an evidence index that grew to E001–E147.
3. **Modes-of-reasoning run `20261127T185330Z`.** Five isolated operator passes (P00-BASELINE baseline mapper; P01-SD
   systems and dependency, with executions; P02-FM failure modes; P03-FQ Fermi budgets against RULE 1.1; P04-SB
   statistics and calibration) were normalised to 149 claims and audited by fresh auditors who authored none of them
   (AUD01 C001–C062, AUD02 C063–C116, AUD03 C117–C149), re-running resolutions and benchmarks, re-fetching sources
   and recomputing statistics; three synthesised recommendations became C150–C152 (AUD04). **FACT**, counted by
   status from `MOR_CLAIMS.jsonl`: VERIFIED 91, PARTIALLY_SUPPORTED 50, HYPOTHESIS 9, REJECTED 1, DUPLICATE 1.
4. **Brenner NTM squad session `RS-20261127-how-should-frankenchemistry-be`** (tmux `franken_chemistry--brenner`;
   Claude cc_1–cc_3, Codex cod_1, Gemini agy_1; the lead Claude Code session as operator) on question of record Q-001
   ("already answered" did not fire, E046). Passes (propose → refuter-first test → self-attack, forced third
   alternative): B1 substrate (cc_1), B2 scale ladder (cc_2), B3 gym (cc_3), B4 representation and durability (cod_1),
   B5 wedge, data and pre-mortem (agy_1); gap passes B6 verification (cc_1) and B7 prior art (agy_1). Cross-exams X1
   (cc_1 on B4), X2 (cc_2 on B5), X3 (cc_3 on B2), X4 (cod_1 on B3), X5 (agy_1 on B1); adjudications ADJ_cc2 (X1, X4,
   X5), ADJ_cc3 (X2), ADJ_cod1 (X3) → DR-X* rows; distillations `by_cc.md`, `by_cod.md`, `by_agy.md`; D-001–D-015 and
   the meta-synthesis (cc_3); R1 crate map, ID scheme, key schema and glossary (cc_2) → ADR-001–014.
5. **Idea wizard 30 → 5 → 15** (phases 1–3). Best five: IW-01 journey-first spine, IW-02 authority by admission only,
   IW-05 formulator-native design space, IW-09 lab round-trip kit, IW-04 foil audit. Next ten: IW-12, IW-03, IW-07,
   IW-15, IW-10, IW-30, IW-17, IW-11, IW-08, IW-13 (Appendix C).
6. **Spine and drafting.** The lead wrote `planning/PLAN_SPINE.md` (structure, labels, codenames, ADR-015–019);
   parallel drafters wrote the parts against it.
7. **Review rounds:** see §0.6.1, filled at integration.

**Degraded steps, stated plainly.**

- **No Agent Mail** (`am health` timed out twice at 18:51Z): coordination ran over ntm-inbox and bead assignees.
- **Manual dispatch.** The squad pipeline needs mail acknowledgements and its no-mail variant elides every step after
  phase 3, so phases ran on hand-written marching orders (`intake/MO-*.md`); no pipeline run id exists, causality is
  reconstructed from pane captures, and phases 3 and 4 were merged per pass.
- **Same-family MOR.** All passes and auditors were one model family: independent in method, correlated in habit.
- **Owner text not inspectable** (C041), so "bottom-up", "expand matdb" and "cooling" are owner questions (C030, C095).
- **Not executed:** a consumer-side Tier B compile; Apple Silicon builds, tests or clippy (C002, C007). The idea
  wizard ran before the adjudications, B6 and B7; R1 and the meta-synthesis reconciled it.

### 0.6.1 Review rounds

Placeholder, filled at integration: each round's model, prompt, date, changed sections and IDs, and corrections.

## 0.7 Plan hygiene rules

- **IDs are never reused or renumbered;** retired IDs keep their row with `superseded_by` or a tombstone. Session IDs
  (DR-*, D-###, C###, E###, IW-##) are cited verbatim.
- **Every claim is labelled** (§0.1) with a unit and a source, and **every OPEN has a fail-closed default** and a named
  decider; either omission is a defect.
- **Code wins over documents once code exists:** the code is the fact and the plan is amended (FrankenSim's rule,
  E038). Until then this plan and its ADRs govern.
- **Amendments go through an ADR** citing the § and IDs it modifies; owner rulings become ADRs closing `OPEN-OWN-nn`.
- **No delivery log here** (it lives in `docs/delivery/`; FMINE records a sibling whose log grew to 82% of its plan),
  and no "see B3" in place of content.
- **No ceremony.** RULE 0.1 forbids "a validator for a validator"; a gate, row or document that removes no defect and
  serves no journey is deleted at review (KILL-VV-01).

---

# PART I — THESIS

## 1. What virtual chemistry gets wrong, and what FrankenChemistry is

| Summary | Position |
|---|---|
| The fossil | Each tool hands the next a number and discards what kind of number it was: computed or measured, by which method, in which state, inside which domain. |
| The answer | One identity layer, one claim authority and one protocol-run gym, composed over FrankenSim's evidence types and continuum laws, with refusal as a first-class output. |
| The paradox | "Complete bottom-up" versus "nothing computed may be called validated" resolves as reading (iii) narrowed by (ii): bottom-up models rank, screen and discriminate mechanisms; claim forms and mandatory nulls carry them without laundering (§1.5). |
| The bottleneck | Data and owner rulings, not code. |

### 1.1 The fossils

Every hard sub-problem has excellent tools; the habit that joins them is the problem: **a value leaves one tool and
enters the next as a bare number.** Field-practice rows are HYPOTHESIS (no authoritative critique of named products
was found); several rows are demonstrated on FrankenSim's own corpus, which is the honest place to look.

| Stage | Fossil | Consequence |
|---|---|---|
| Electronic structure and MD codes | **Islands.** Each code takes its own input deck and returns energies and averages at femtosecond-to-nanosecond, ångström-to-nanometre scales; the handoff to a product quantity is a person with a spreadsheet (HYPOTHESIS). | The product quantity is often out of reach. E′ at 1 Hz and 32 °C lies 7.5–8.2 decades beyond the 1–5 ns one MD run affords (FACT, C107). Under RULE 1.1 a 30,000-atom all-atom box yields 0.046–0.46 ns per one-hour, 8-core run (FACT, D-001 arithmetic). |
| Property databases and informatics | **Computed values laundered into "data":** computed and measured rows share tables and keys, methods are pooled, uncertainty is absent (HYPOTHESIS for the field). | In FrankenSim's seed corpus 97.2% of uncertainty rows are `unstated` across 874 packs at `6383b27` (FACT, E013; 873 at `fc82b4a`); no polymer, foam, elastomer or coating pack has a stated uncertainty row (FACT, C025); Tg values from different methods share one property key, although a published comparison finds loss-peak and tan δ Tg "much higher" than the others for the same material (FACT, C122). |
| QSPR and ML property predictors | **Random-split benchmarks, no applicability domain, no null** (HYPOTHESIS). | Memorised scaffolds look accurate and out-of-domain candidates silently receive numbers. Answered here by scaffold-grouped blind splits (DR-X3-03/04), a data-only arm and an out-of-domain refusal (§14, §25). |
| Formulation practice | **Trial and error in formulator units, disconnected from structure models,** with design-of-experiments in proprietary tools (HYPOTHESIS; B7). Achieved state is treated as settable. | The units error is large and silent: in a typical flexible-foam recipe (100 pphp polyol at OH number 56, 3 pphp water) water supplies about 77% of the active-hydrogen equivalents, so a recipe that forgets water under-doses isocyanate about fourfold (DERIVATION, typical values [U]; IW-05). |
| Durability testing | **One accelerated test, one Arrhenius line, a number of years.** | With two competing channels, a single-Arrhenius fit at 110/125/140 °C extrapolated to 25 °C overstates life 50–332×, and the curvature test meant to catch it has power 0.053–0.068 (FACT, C141, C142). FrankenSim already forbids this (FACT, E007, MR47). |
| Virtual experiments | **A simulation output and a lab record have different shapes,** so they cannot be scored against each other, and "predictions" are quoted after the measurement (HYPOTHESIS). | Nothing is really tested. Even fs-vvreg's preregistration hashes are "caller-supplied bindings, not proof" that a prediction predates its measurement (FACT, C145). |
| Gyms and inverse design | **Rewards paid for simulator artefacts.** | In the robotics sibling a box-cone contact exploit granted 41% more traction (FACT, robotics §23.16 via B3 §1). Chemistry's expected exploits are unsynthesisable repeat units, extrapolated Tg optima and zero-dissipation loopholes (HYPOTHESIS, B5 PM-5). |
| The word "validated" | **Used for "agrees with another code" or "converged".** | FrankenSim first permits "validated" at L4; of its 27 registered capabilities 17 are at L2 and 10 at L1, none above (FACT, E008). |

### 1.2 What is already solved, and what nobody has composed

The pieces exist separately: network statistics (Flory–Stockmayer, Macosko–Miller [U]); cellular-solid scaling
(Gibson and Ashby, E039 [U]); composite bounds (Hashin–Shtrikman, Maxwell–Eucken [U]); Prony and WLF master curves in
fs-material (FACT, E019); group contribution and Tg mixing rules (van Krevelen, Bicerano, Fox, Gordon–Taylor [U]);
thermochemistry and kinetics algebra in fs-thermochem (FACT, E020); PCM composite calorics and enthalpy conduction
(FACT, C079); classical MD, with permissive reference codes as offline oracles (B7 [U]); proper scoring, e-processes
and VOI (FACT, E027); standard tests for DSC, DMA, TGA, compression set, contact effusivity and probe tack (ISO/ASTM
[U]). **No system composes them into one record** in which every identity is exact and state-qualified; every number
carries origin, form, permission and validity domain, with authority minted in one place; every virtual test yields a
record shaped like a lab record; every computed claim stands beside a data-only comparator and a rule of thumb; every
scored prediction is sealed before its measurement; and every question without a verifiable model gets a refusal that
names the deciding measurement. **FrankenChemistry is that composition.**

### 1.3 What FrankenChemistry is

**DESIGN.** Five sentences fix the thesis; every part of this plan is consistent with them.

1. FrankenChemistry is a bottom-up virtual chemistry and materials-design system, and a **gym** for virtual
   experiments, built in pure Rust on asupersync, the franken suite and FrankenSim; it extends FrankenSim's materials
   database rather than forking it.
2. **Bottom-up is the architecture; middle-out is the build order; evidence decides authority.** The full ladder is
   designed and on the roadmap: SR0 identity of elements, formulas, molecules, polymers and formulations; SR1a group
   contribution and QSPR; SR1b network statistics; SR2 mesoscale, cellular and composite; SR3 classical MD; SRM
   QM/tight-binding, CG/DPD, ML potentials and phase-field; FrankenSim continuum through the worker; product-level
   virtual experiments. The critical path starts at the rungs whose physics decides both flagships (network, cellular
   and composite, continuum); each molecular rung earns authority per parameter slot, against a cheaper null.
3. Every number the system emits is a typed claim (FrankenSim's `Verified` for model-free enclosures only;
   `Estimated`, sealed in an `EstimatedDeclaration`, for every model output; `Validated(regime)` only through a
   deny-all `AdmissionVerifier` requiring independent, anchored measurements) or a typed refusal that names the
   measurement that would decide the question.
4. The gym's atom is a **protocol run**: a virtual standard test on an identified specimen with an exposure history,
   producing an observation record symmetric with a real lab record. Studies, tasks and design campaigns are built
   from protocol runs and scored against requirements, mandatory nulls and foil materials, with discovery and
   confirmation lanes separated.
5. Durability is expressed as forecasts, comparisons, mechanism discrimination and refusals, never as service life
   (FrankenSim MR47). The binding constraint is data and owner rulings, not code.

The capability is general, not two flagships (E002): a virtual instrument library (DSC, DMA, TGA, rheometer, probe
tack, contact effusivity, compression set, humidity and thermal aging, sorption, solubility/Hansen; calorimetry and
spectroscopy [M]; §23), analysis workflows (master curves, WLF/TTS, DSC Tg and latent heat, card generation,
mechanism discrimination; §36), and a design loop with constraints, campaigns and VOI (§26–§27); a third flagship is
added as data (NS-09). **The pitch:** a formulator today learns whether a foam feels cool or a coating turns sticky by
making it, testing it and waiting. FrankenChemistry lets a person or an agent state a candidate as the recipe it is,
run the lab's standard tests on it virtually, and get back numbers that say exactly what they are, or a refusal that
names the cheapest test that would settle the question, with its lab sheet written. When the lab result returns it is
scored against the prediction sealed before it existed, and FrankenSim's database gains a measured, licence-clean card.

### 1.4 Why this is possible only in this suite

**FACT** unless labelled. Each row is something FrankenChemistry would otherwise have to build, or would not have.

| Need | What the suite already supplies | Evidence |
|---|---|---|
| A number that carries its kind | `Evidence<T>` (value, numerical/statistical/model evidence, provenance); `NumericalKind` Exact < Enclosure < Estimate < NoClaim, weakest wins; `Color` Verified > Validated(regime, dataset) > Estimated, demoted outside its regime; `Certified<T>` only through `certified()` | E022 |
| Authority that is hard to forge | `Color` is a public declaration, "never authority". `AdmittedColor` has private fields and one constructor from receipt and verifier; the default verifier is deny-all. It is "capability-gated, not cryptographically unforgeable", hence one verifier crate. | `fs-evidence/src/admitted.rs:221,235`; `fs-evidence/CONTRACT.md:1173-1175`; IW-02 |
| Properties as named conditions | `fs-matdb`: "Real material properties are NAMED CONDITIONS with uncertainty"; `PropertyClaim` with `ValidityDomain`; `Unstated` never laundered; no implicit extrapolation; `Evidence<PropertySample>` plus a `PropertyUsageReceipt` on every query; citation-only claims never Validated | E017 |
| A corpus to extend | seed-v1: 874 packs at `6383b27` (E013; 873 at `fc82b4a`) across metals, species, thermoplastics, foams, adhesives, elastomers, coatings and more; kitchen-v1: 118 packs incl. multi-parameter kinetic cards; an offline pack compiler with five families | E013, E014, E016, E018 |
| Exact chemistry arithmetic | `fs-qty`: amount of substance as sixth base dimension; i128 `ElementalMatrix`; `verify_conservation` proves A·N = 0 and zᵀ·N = 0 exactly | E005, E021 |
| Thermochemistry and kinetics | `fs-thermochem`: NASA-9, Peng–Robinson with flash, IF97, NRTL/UNIQUAC, ≤512 elementary reactions with modified Arrhenius and Troe falloff | E020 |
| Continuum laws for both flagships | `fs-material`: generalized Maxwell/Prony, fractional Zener, WLF/Arrhenius shift, hyperelastic laws, a coating film law, `PcmComposite`; `fs-thermal` enthalpy conduction | E019, C079 |
| Validation machinery | `fs-vvreg` datasets with fifteen mandatory fields and a `PartitionLedger`; `fs-eproc`, `fs-voi`, `fs-bo`, `fs-surrogate`, `fs-uq` | `fs-vvreg/CONTRACT.md:162-169`; E027 |
| Budgets and cancellation that are real | asupersync: regions close to quiescence; request → drain → finalize; obligations; capability-scoped `Cx`; budgets compose, tighter wins; a lab runtime with virtual time, seeded scheduling and replay | E034 |
| Numerics, graphs, storage | frankenscipy (linalg, optimisation, integration, special functions, CODATA), franken_networkx, frankensqlite | E035 |
| "The domain is data" precedents | Kitchen: zero kitchen-named crates, zero fs-material edits; instruments: "an instrument is data"; robotics: requirements decide acceptance while rewards train, separate discovery/confirmation data rights | E028, E029, E033 |

Missing from the whole suite: a molecule graph, SMILES or InChI parser, force field, MD integrator, electronic-structure
method, crystallography and polymer chain statistics (FACT, E026). Everything molecular is new code.

### 1.5 The paradox of Q-001, and the reading this plan adopts

**FACT.** The owner asked for "a complete bottoms up simulation system and gym" for virtual chemistry experiments,
materials-science analysis and new-material design, naming a viscoelastic foam with cooling properties and a
soft-touch electronics coating that does not break down and turn sticky over time (E002). The system it must extend
forbids "validated" without in-regime measurements (E008, E017), forbids service-life prediction from a formula or one
accelerated test (E007), and holds almost no stated uncertainty for these materials (E013, C025).

| Reading (Q-001) | Statement | Verdict |
|---|---|---|
| (i) | "Bottom-up" must mean something narrower than first-principles prediction. | **Partly held:** mechanism-first, not atoms-first *on the critical path*. The architecture does not shrink. |
| (ii) | The discipline gains a way to carry computed, uncalibrated claims usefully without laundering. | **Held, narrowly.** No new colour: claim *forms* (Rank, AnchoredDelta, MechanismDiscrimination, refusal), a mandatory null arm beside every computed claim, and the "Estimated, benchmark-scored" rung ER-E1 (D-005; DR-X4-3; DR-X2-08; C121). |
| (iii) | A hidden mechanism makes the two compatible: bottom-up models for ranking, screening and mechanism discrimination. | **Held,** plus *refusal that fires* where no verifiable model exists. |

**DESIGN.** The plan adopts **reading (iii), narrowed by (ii)**, which all three model families reached independently
(`by_cc.md` §0, `by_cod.md` §1, `by_agy.md` §0; meta §1.1): **bottom-up is the architecture; middle-out is the build
order; evidence decides authority** (ADR-015). Every rung from SR0 to SRM is designed in full, and SR3 and the SRM
lanes are built in M2–M6 as campaign lanes with budget envelopes (§17, §18, §54). The critical path starts where the
decisive physics lives (strand density, cellular scaling, PCM calorics and contact effusivity for the foam; strand
density, sol fraction and gel statistics for the coating), each a published closed-form or recursive model at about
a microsecond per candidate (B2 §2.3). Molecular methods enter through named parameter slots of a consuming law, each
with a permitted use, a cheaper comparator and a test that can remove it, and earn authority per slot (DR-X3-19).

**Why molecular rungs are gated, not on the critical path (FACT, D-001).** RULE 1.1 caps every run at 16 GiB, 8 cores
and 1 hour, builds and tests included (C096). B2's MD planning figures (4.4 / 20 / 44 ns/day) are for 30,000 all-atom
sites on a 32-core box; scaled linearly to 8 cores, which is optimistic:

| Workload | Per one-hour, 8-core run | Requirement | Fits one run? |
|---|---|---|---|
| All-atom, 30k atoms | 0.046 / 0.21 / 0.46 ns | W1 + W2 + W3 (δ and χ; stepwise Tg; small-molecule D): 645 ns per candidate, about 1,400–14,000 runs | No |
| W7, ~10k united-atom sites (PCM liquid) | 1.4 / 6.3 / 14 ns | A density and timing check of a few ns | **Yes**, the only MD workload that fits |
| W7 melting study | — | 150 ns: about 11–110 hours | No |
| W4 E′ at 1 Hz; W5 compression set; W6 tack after 2 years | — | One week of optimised MD (308 ns) falls short by 3.2×10⁶, 2.6×10¹¹ and 2×10¹⁴ (B2 §2.3) | Never, at any envelope considered |

**If the owner promotes molecular rungs (OPEN-OWN-04). DESIGN.** If "bottom-up" is ruled to mean atoms-first *and*
restart chains or campaign envelopes are approved in writing (OPEN-OWN-02), SR3 slots W1, W2 (AnchoredDelta only)
and W3 become critical-path candidates, `fchem-rung-md` moves forward from M3 on a dependency-closed row (ADR-016),
each approval names an envelope per candidate (W1–W3 cost 1,400–14,000 one-hour runs each), and BET-14 is tested
earlier. Without approved chains only W7-class pilots fit: promotion changes the roadmap label, not the physics.
Per-slot admission, deny-all `Validated` and the impossibility of W4–W6 by MD do not change.

**The falsifiers of Q-001 (FACT, meta §1.2).** *Already answered?* No: no suite document specifies a molecule or
formulation data model or a virtual-experiment protocol model (C137, E026, E046). *Malformed?* No, for both flagships:

| Decisive property | Published quantitative model | The plan's honest output |
|---|---|---|
| Storage modulus near 1 Hz at skin temperature | Prony/WLF on measured master curves (fs-material, in the worker); network theory for plateau change (C109). No MD route (C107). | Estimated from measured spectra; Rank for formulation edits |
| Tg and its drift | Fox, DiBenedetto, group contribution; homopolymer QSPR (DR-X3-03); method-keyed `Tg_DSC_mid` (C122, C124) | Estimated/Rank beside R∅; Prior until calibrated |
| Hydrolysis or oxidation rate | Arrhenius with moisture; competing-channel cards; MR47 and C140–C144 bar life claims | Durability forecast objects (C143), comparisons, MechanismDiscrimination |
| Plasticizer migration | Fick with partition; free volume; D above Tg from MD only by owner ruling (D-001) | Rank/Prior |
| Thermal effusivity and latent heat | Hashin–Shtrikman/Maxwell–Eucken bounds; `PcmComposite` plus fs-thermal (C079) | Estimated; benchmark-scored if PCM-composite benchmarks exist (DR-X2-17) |
| Compression set | Physical part via Prony recovery; chemical part (network rearrangement, C086) has no verifiable predictive model | Physical part Estimated; chemical part refused |
| Foam cell-gas diffusion | Narrow models needing measured gas, skin, morphology and transport | Refusal unless measured inputs exist |

**HYPOTHESIS.** Perceived tack, the coating's real target, has no verified model beyond a screen (C070; D-006), and "a
model exists" does not establish uplift over the null (DR-X3-20, OPEN); BET-01, BET-08 and BET-10 test it.

**The dependency tension resolves by consuming per closure tier (FACT).** FrankenSim's L1 leaf (fs-qty, fs-evidence,
fs-matdb, fs-thermochem; an 8-crate closure) is asupersync-free and resolves externally by exact git rev (C005,
C057); fs-material's closure carries asupersync through fs-fft and fs-thermal (DR-X2-01), so it runs in the worker.
The case file's "two asupersync versions linked today" came from a stale, uncommitted lock (C010).

### 1.6 The highest honest claim, by horizon

**DESIGN**, after meta §1.3 (phases per ADR-017).

| Horizon | Highest honest claim |
|---|---|
| M0–M1 (months 0–6) | Numerical `Verified` enclosures; tooling correctness ("tooling + PCM thermal handoff proven", the relabelled G-WEDGE-01, DR-X2-03); Rank-capped `Estimated` beside R∅; typed refusals |
| M2 (months 6–12) | ER-E1 "Estimated, benchmark-scored" on a preregistered literature blind set, only where a rights-cleared set exists (C121; D-003) |
| M3–M4 (months 12–24) | Scoped `Validated(regime)` only through MVC-2: raw metrology, complete fs-vvreg metadata, blind eligible lots, quantified discrepancy and an external time witness (C145, C149). Wet-lab spend defaults to zero (OPEN-OWN-06). |
| M5–M6 (months 24–36) | DUR2/DUR3 checkpoint forecasts (C144); the earliest DUR4 claim at the stated horizon on ≥59 units (DR-X1-8; D-015). Under a 24-month cap, no DUR4 claim (OPEN-OWN-08). |

## 2. Bets, each with its falsifier

Every bet is a **HYPOTHESIS**. "Powered" means frozen cohorts, paired losses, a declared effect, cluster accounting and
power for the intended use (DR-X3-11). An unmeasured kill criterion counts as killed (E036).

| ID | Bet | Falsifier (what would prove us wrong) | Tested at | If it fails |
|---|---|---|---|---|
| BET-01 | **Middle-out has value.** SR1b/SR2 outputs beat R∅ and NULL-R on a decision-relevant ordering of crosslinked-PU formulations. | A powered paired test shows no edge; or no eligible PU series exists by month 6 (`UNMEASURED-KILLED`). | Month 9 (M2); month 6 without data | KILL-RUNG-01: rungs stay Prior/Rank tooling; no predictive value claim; no further investment in value. |
| BET-02 | **The worker airlock is affordable.** Batched calls meet the journey budget across cold and warm start, cancellation and replay. | Round trips break the budget after batching; or the worker fails the R002 probe (G-WK-00). | Months 2–6 (M1) | Batch-only execution or refusal of online continuum; in-process only through G-WK-02 (D-011). |
| BET-03 | **Journey-first holds the crate count.** Every crate sits on a live journey receipt; creation follows the dependency-closed list. | KILL-PORT-02 fires, or a crate sits off every receipt for 14 days. | Every merge | Freeze the crate; merge it or delete its row (OPEN-OWN-09 decides merges). |
| BET-04 | **The gauntlet catches real defects** in shipped claims. | No bug bead cites a CG gate by month 6; or a fooled gate escapes. | Month 6, then continuously | KILL-VV-01 freezes new crates; KILL-VV-02 (Sev-0) withdraws dependent rows until a planted defect reproducing the escape fails the gate. |
| BET-05 | **Flagship data exist:** one rights-cleared crosslinked-PU series (varying index, polyol Mn or functionality; DSC Tg and DMA plateau) and six PCM-composite DOIs with DSC and contact/effusivity data. | Both searches return zero by month 2, and the owner declines OPEN-OWN-06. | Months 2–3 | No value claim on networks; D-003 branch: no physics crate beyond the month-6 row; network outputs stay Prior. |
| BET-06 | **The PCM thermal chain is faithful.** Worker `PcmComposite` plus fs-thermal reproduce coupon DSC and contact benchmarks within declared bands. | Discrepancy beyond the band on the benchmark set. | Months 4–6 | The thermal half of G-WEDGE-01 rests on synthetic oracles only, reported so, never as formulation evidence (RISK-06). |
| BET-07 | **A cheap learner competes with group contribution:** homopolymer Tg QSPR versus GC versus R∅ on a scaffold-grouped blind split. | QSPR does not beat GC; or GC does not beat R∅. | Months 2–6 | Drop QSPR, or cap GC at Rank. Linear repeat-unit Tg never informs networks. |
| BET-08 | **Chemistry beats the rule of thumb:** rule-undecidable within-class coating pairs exist and the screen beats NULL-R on them (DR-X2-08). | Zero undecidable pairs; or no powered edge. | Months 6–12 (M2) | Drop the coating screen; J-B becomes a measurement plan plus typed refusals. |
| BET-09 | **W7 MD is correct and fits:** pure-Rust MD with admitted parameters reproduces a reference liquid density within one RULE 1.1 run. | Density outside the reference band; or the run exceeds the envelope. | Months 2–6 | KILL-RUNG-04 (§17.7; with K2, KILL-RUNG-02): SR3 stays a gated campaign lane with no slot admitted (C116). |
| BET-10 | **G′ transfers to tack:** G′ near 1 Hz at skin temperature orders probe tack on oil-exposed films (C070). | A powered paired DMA plus probe-tack test shows no ordering. | When the data exist | G′ stays a covariate; the screen never accepts or discards (D-006). |
| BET-11 | **Within-family barriers rank:** tight-binding relative barrier error within a homologous family is below the rate-ratio spread (DR-X3-12). | Relative error at or above the spread on a pinned reference. | Offline when a decision is blocked; SRM-QM admission from M3 | The SRM-QM barrier slot stays closed; the lane stays designed, with no crate beyond its test harness (D-014). |
| BET-12 | **Authority cannot leak:** no positive colour without a receipt-backed admission. | Any G-GYM-09, G-CLM-02 or G-DATA-02 failure; a raw `Color::Validated`/`Verified` built outside `fchem-admit` (G-VV-CGR-03); a run-derived anchor admitted. | Every merge | Sev-0: withdraw affected rows; audit every consumer. |
| BET-13 | **Value-based scheduling earns its place:** VOI beats `heuristic_choice` on a sealed pilot with frozen loss, effect and cost (G-GYM-08). | It does not. | After M1 | The deterministic gap ladder stays the scheduler. |
| BET-14 | **The bottom-up bet:** at least one SR3 or SRM slot passes per-slot admission, beating its cheaper null on a frozen paired test. | No SR3/SRM slot passes by the end of M4; or none ran inside its envelope (unmeasured = killed). | End of M4 (month 24) | SR3/SRM stay campaign lanes off the critical path; measured shortfalls go to the owner with OPEN-OWN-04 re-presented. Nothing is relabelled. |
| BET-15 | **The gym-integrity bet:** foil audit and null arms catch every planted specification loophole in the M1 hostile qualification set. | Any planted loophole lets a foil, an artefact exploit or an out-of-domain candidate score a pass undetected. | End of M1, then before every campaign | KILL-WEDGE-08: freeze optimisation and inverse-design release, add the exploited axis to the refusal battery, re-run the red team; a detector that missed its declared exploit is a fooled gate (KILL-VV-02). |
| BET-16 | **Gates catch real defects** (β-B6-1), the registry-level measure of BET-04. | No closed bug bead cites a CG gate as its catching evidence by month 6 (G-VV-CGR-08). | Month 6 | Drop the registry layer; keep per-crate gates (B6 §3). |
| BET-17 | **Planted sets are not self-grading** (β-B6-2). | An independent offline mutation audit leaves >20% of non-equivalent mutants alive in CG0-gated kinetics and thermo code. | Month 6, then quarterly | Redesign the planted sets, or abandon the row-driven battery design (B6 §3). |
| BET-18 | **Worker-count-invariant MD is cheap** (β-B6-3). | A thread-count-independent decomposition (C1) costs >25% throughput versus a fixed worker partition (C2) at 30k atoms. | Month 12 | MD replay stays `one-host` with the worker count stated; claims needing worker invariance are refused (OPEN-VV-04). |
| BET-19 | **The gauntlet fits CI** (β-B6-4). | Nightly CG0–CG5 exceeds 64 core-hours (TARGET), in RULE 1.1-sized runs. | Month 6 | KILL-VV-03: tier the battery; CG0 and CGR never leave every run. |
| BET-20 | **Realistic instrumentation pays** (B3 BET-G1, amended in §23.1): realistic instrument cards improve agreement with *independent raw traces* at stated tolerance and cost for at least one flagship observable (candidate: PCM onset under scan rate). | No flagship observable gains agreement with independent raw traces at stated tolerance and cost; a changed verdict alone does not count (X4 §2 C). | Month 6 (KILL-GYM-04) | KILL-GYM-04: ideal instrument only; protocol identity and extraction rules stay (§23.1). |
| BET-21 | **Reserved** for B3 BET-G2 (anchored contrast has skill). The test is carried by G-CLM-01 and KILL-GYM-03 (§25.8), so no part cites BET-21. | G-CLM-01 fails after one repair cycle. | Month 18 | KILL-GYM-03: contrasts are advisory ordinal and cannot discard candidates. |
| BET-22 | **Blind virtual confirmation stops chance promotions** (B3 BET-G4): the adversary bound holds (§27.2). | G-GYM-07 fails: more than 123 false promotions in 2,000 simulated no-signal campaigns at α = 0.05 with 500 adaptive retries each. | Months 9–12 (M2) | No virtual qualification (§27.2; §50.2). |
| BET-23 | **Sealed predictions accumulate** (B3 BET-G5): one family (PCM latent heat, or a PU foam's Prony G′) gets ≥ 10 sealed-then-scored predictions by month 24 (§27.3). It measures throughput, not reliability: ten zero-failure cases bound the failure rate only to ≈ 0.259. | Fewer than 10 sealed-then-scored predictions in every family by month 24 (no measured data arrive). | Month 24 (M4) | No L4 argument for any capability from sealed predictions; claims stay at their ER rung (§27.3). |

**Bet crosswalk (session-local labels → canonical IDs).** R1 §3.3's provisional bet rows are superseded by the spine;
local labels are cited only through this map.

| Source | Local label | Canonical ID |
|---|---|---|
| B2 | β1 meso beats atoms | BET-01 (tested by K1, KILL-RUNG-01) |
| B2 | β2 MD delta beats GC (W2 AnchoredDelta Tg) | No bet of its own; a candidate SR3 slot under BET-14 (§17.6) |
| B2 | β3 pure-Rust MD throughput | No bet of its own; restated per 8-core run as KILL-RUNG-02 (§17.7); related BET-09 |
| B2 | β4 surface-first tack | No bet of its own; a J-B mechanism HYPOTHESIS (§39.6) decided with BET-10's paired data |
| B2 | β5 foam cooling is continuum-bounded | No bet of its own; a J-A HYPOTHESIS scored by `J0-touch` (§38.1); chain fidelity is BET-06 |
| B3 | BET-G1 / G2 / G3 / G4 / G5 | BET-20 / BET-21 (reserved) / BET-13 / BET-22 / BET-23 |
| B5 | BET-B5-1 split-horizon coupon wedge | BET-03 (journey-first) with the G-WEDGE-01 exit (§37.5) |
| B5 | BET-B5-2 bottom-up beats Null-0 on novel ranking | BET-07 (homopolymer Tg) and BET-01 (networks); per-family fallback KILL-WEDGE-02 |
| B5 | BET-B5-3 the licence firewall does not starve calibration | BET-05 (flagship data exist); firewall breach KILL-WEDGE-04 |
| B5 | BET-B5-4 pure-Rust MD fast enough | BET-09 (W7 pilot) and KILL-RUNG-02 |
| B5 | BET-B5-5 MR47 mechanism ranking + `fs-voi` lab design are decision-useful | BET-13 (VOI) and BET-08 (coating screen) |
| B6 | β-B6-1 / -2 / -3 / -4 | BET-16 / BET-17 / BET-18 / BET-19 |

## 3. Readers and their questions

| Reader | The questions they bring | Where the plan answers |
|---|---|---|
| **AI design agents** (primary users, E004 P10) | What may I change? What do I get back, and what does each number permit? Why was I refused, and what is the cheapest next step? Can I replay it? | §6 claim permissions; §22–§27 protocol runs, tasks, studies, campaigns; §29 refusals, Claim Passport, Five Explicits |
| **Formulators** | Can I type my recipe in OH number, NCO %, index, pphp, mix ratio? Is the output a recipe I can mix tomorrow? Which swap moves which property, how surely? What should I measure next? | §31 formulator-native representation; §26–§27 campaigns, gap ladder, VOI; §35 lab kit; NS-01, NS-05 |
| **Materials scientists** | Is my DMA or DSC data good enough to become a card? Which Tg is this? Does TTS hold? Which mechanism explains this aging, and what discriminates it? | §8 method-keyed identity; §9 durability doctrine; §35–§36 lab kit and analysis workflows; NS-03, NS-04 |
| **Product engineers** | Will this foam or coating meet my requirement under my duty? How long will it last? What can you not tell me, and which test would? | §25 verdicts; §10 forecasts; §38–§40 flagship journeys; NS-02, NS-08 |
| **FrankenSim maintainers** | What do you consume, at which rev? Will you edit our crates or corpus? What are you asking for? Will your packs land upstream? | §41 FD ledger; §43 worker; §32 matdb extension; Appendix F upstream asks; ADR-011, ADR-019 |
| **Auditors and reviewers** | Can every claim be traced to inputs, receipts and one admission? Can a gate be fooled? Are refused cases in the denominators? Was each prediction sealed first? | §0.2; §6–§7; §27–§28 lanes, seals, integrity; §48–§50 gauntlet, registry, gates |
| **Lab partners** | What do I run, on which specimen, under which conditioning, and in what format do I return it? | §35 request bundle, templates, ingest |
| **The owner** | Is this the complete bottom-up system I asked for? What must I rule on, and what if I do not? When do I see an end-to-end result? What will compute and data cost? | §1.5 and ADR-015; §53 owner packet with defaults; §54 milestones; §21, §46 envelopes; §34 data |

## 4. Goals, non-goals and anti-goals

### 4.1 Goals

| ID | Goal | Section |
|---|---|---|
| GOAL-01 | Every number crossing a crate boundary is a typed claim (origin × form × granted permission, with an `EstimatedDeclaration` or `Option<AdmittedColor>`) or a typed refusal. | §6 |
| GOAL-02 | Positive authority is minted only by `fchem-admit`: `Verified` from model-free enclosures; `Validated(regime)` deny-all until independent anchored measurements, an acquisition commitment and a time witness exist. | §7 |
| GOAL-03 | Exact, content-addressed, state-qualified identity for elements, formulas, molecular graphs, polymers, formulations, routes, specimens, ordered exposure histories and checkpoints, with method-keyed properties (`Tg_DSC_mid(q_h, q_c, history)` is distinct from every DMA Tg). | §8, §13, §24, §30 |
| GOAL-04 | The full ladder SR0–SRM designed; each rung a parameter-slot provider with a consumer, a cost estimate and per-slot admission against a cheaper null. | §12–§18 |
| GOAL-05 | FrankenSim continuum laws (Prony/WLF, `PcmComposite`, enthalpy conduction) through the batched worker, with a measured path to in-process use (G-WK-02); thermochemistry and kinetics from fs-thermochem through `fchem-thermo-bridge` only, missing forms becoming upstream asks. | §19, §20, §43 |
| GOAL-06 | A virtual instrument library of protocol cards over a closed set of seven kernels, covering DSC, DMA, TGA, rheometry, probe tack, contact effusivity, compression set, aging, sorption and solubility; calorimetry and spectroscopy [M]. | §23 |
| GOAL-07 | A gym of protocol runs, studies, tasks and campaigns with tri-state verdicts, mandatory nulls, a foil audit, separated lanes, prediction seals, and a gap ladder before VOI. | §22–§28 |
| GOAL-08 | A design loop over a real-ingredient catalogue in formulator units, with constraints and campaigns; achieved state predicted, never set. | §26, §31 |
| GOAL-09 | Analysis workflows: DMA master curves, WLF/TTS fitting with validity tests, DSC Tg and latent heat, card generation, mechanism discrimination. | §36 |
| GOAL-10 | FrankenSim's database extended with measured, uncertainty-bearing, licence-clean cards via the lab kit and a destination-agnostic emitter. | §32, §35 |
| GOAL-11 | Durability on DUR0–DUR4 as registered forecasts, comparisons, mechanism discrimination and refusals, scored by proper rules. | §9, §10 |
| GOAL-12 | A four-tier licence firewall and clean-room boundary, enforced mechanically at build time. | §33, §47 |
| GOAL-13 | A chemistry gauntlet (CG0–CG5, CGX, CGR, CGO) with two-directional liveness and a claims registry. | §48–§50 |
| GOAL-14 | RULE 1.1 hard envelopes in the runtime; deterministic replay within each declared determinism class. | §45, §46 |
| GOAL-15 | An agent-first surface: `fchem`, `fchemd`, MCP; typed refusals with next actions; Five Explicits; Claim Passport. | §29 |
| GOAL-16 | Flagships as data: J-A and J-B journeys; any further flagship without new crates. | §37–§40 |
| GOAL-17 | Suite consumption by closure tier: Tier A by exact git rev; one asupersync id per workspace; `fchem-runtime` sole `Cx` owner. | §41, §42 |

### 4.2 Non-goals

| ID | Non-goal | Reason |
|---|---|---|
| NONGOAL-01 | Service-life claims ("years of life") from a model, a formula or accelerated tests, at any horizon. | MR47 (E007); C141–C144. DUR4 reliability bounds are a different claim, for a stated domain and horizon, on ≥59 units observed through it (DR-X1-8). |
| NONGOAL-02 | Regulatory, toxicological, REACH/RoHS or safety certification. | Excluded by the decision contract and Q-001; the system states it makes no such claim. |
| NONGOAL-03 | Wet-lab automation, procurement, instrument control, physical test execution. | Out of scope (Q-001). The lab kit writes requests and ingests results; it drives no instrument. |
| NONGOAL-04 | A foreign chemistry runtime: no FFI, PyO3 bridge or runtime subprocess to external chemistry codes. | Pure Rust, Franken-only runtime dependencies (C044 default; B7). External tools are offline oracles only (§48). |
| NONGOAL-05 | Forking or editing FrankenSim or any sibling; editing fs-material or fs-couple; writing under `frankensim/data/matdb/`. | ADR-019, ADR-011, NL-03. |
| NONGOAL-06 | A general-purpose electronic-structure or MD package as a product. | SR3 and SRM exist to fill slots of consuming laws (§17, §18). |
| NONGOAL-07 | Claims about human perception as such (perceived tack, perceived coolness). | No fetched source tests the modulus screen against skin (C070); "cooling" has two meanings (C095). Instrument endpoints are scored and named as such. |
| NONGOAL-08 | An RL environment step as the gym's unit of work. | Killed as the unit (H-B3-B); an annex for stateful subtasks only, behind KILL-GYM-05 (KILL-RLPROC, B3 local name; §51). |
| NONGOAL-09 | Business model, pricing, partners and IP; GPU kernel micro-design; UI beyond agent and CLI. | Out of scope (decision contract; Q-001). |

### 4.3 Anti-goals (things that would look like progress and make the system worse)

1. **A DFT or MD engine with no consumer,** or any rung crate before its slot and consuming law (KILL-PORT-01/-02).
2. **Crates named after flagships** (INV-SUB-05), and **crate breadth ahead of journeys** (RISK-01).
3. **A gym that pays for simulator artefacts:** rewards without foils, nulls, domains and detectors (KILL-WEDGE-08).
4. **Computed rows in the measured corpus** (NL-01, NL-05, NL-08), or **"Validated" on any surface** (CLI, MCP,
   report, README) without an admission receipt (KILL-WEDGE-05).
5. **A green wall of gates that never fail:** a gate without a live planted defect is ceremony (KILL-VV-01).
6. **Lifetimes from one Arrhenius line,** or extrapolation below the lowest tested temperature (C042 default).
7. **Proxy transfer:** citing a PCM-thermal or homopolymer-Tg gate as evidence about a crosslinked formulation
   (RISK-06).
8. **Agent-invented chemistry in the design lane:** de novo structures stay exploratory at NoClaim or Prior, and get
   no lab sheet without a sourcing record (IW-05).
9. **Uncalibrated probabilities, dodged envelopes, shrinking denominators:** a flip probability needs calibrated
   errors; RULE 1.1 is never dodged by retries, chains or p90 estimates; refused and invalid cases stay counted (E033).

### 4.4 Owner rulings that bear on the thesis

Each runs on its fail-closed default until answered (ADR-018; full packet in §53). **OPEN-OWN-02** (does RULE 1.1
bind; do restart chains count as one run): binding, retries and resumes charged cumulatively, no chained campaigns.
**OPEN-OWN-04** (meaning of "bottom-up", MD lane, dependency policy): full ladder designed and on the roadmap,
middle-out critical path, SR3/SRM as gated campaign lanes, MD/QM compute only inside RULE 1.1 envelopes, Franken-only
runtime dependencies. **OPEN-OWN-05** ("cooling" as initial touch or sustained absorption): score both, separately.
**OPEN-OWN-06** (data source, by month 3): accept the Estimated ceiling, wet-lab spend zero. **OPEN-OWN-08** (24- or
36-month horizon): no DUR4 claim within the plan. **OPEN-OWN-11** (thresholds, duties): bounds-only `Indeterminate`.

## 5. North-Star scenarios (before → after; TARGETs)

Each scenario is an acceptance narrative, a **TARGET** as a whole; the bracket gives the phase where it first becomes
demonstrable. Refusal codes are provisional DESIGN names in the `FCHEM-<AREA>-<CODE>` form; §29 holds the canonical
catalogue and B3's numeric aliases. Verdicts are fs-evidence's `Compliant`, `NonCompliant` or `Indeterminate`.

| NS | Scenario | Who | First demonstrable | Claims produced | Refusals shown |
|---|---|---|---|---|---|
| NS-01 | J-A cooling foam design loop | Agent, formulator | M1 coupon; M2 foam | Verified (exact recipe), Estimated/Rank, AnchoredContrast | FCHEM-GYM-THRESHOLD-UNSET, FCHEM-PROT-NO-ADMITTED-RUNG, FCHEM-WK-NOT-ADMITTED |
| NS-02 | J-B "will it turn sticky?" | Product engineer | M1 refusal journey; M2 screen | Forecast object, MechanismDiscrimination, Rank | FCHEM-DUR-SERVICE-LIFE, FCHEM-DUR-BELOW-TESTED-T |
| NS-03 | DMA → master curve → card → claim | Materials scientist | M1 fitters; M2 WLF/TTS | Measured card; Estimated (ER-E0) | FCHEM-PROT-TTS-INVALID, FCHEM-PROT-OUT-OF-BAND |
| NS-04 | Virtual DSC on a PCM coupon | Agent, product engineer | M1 | Verified (solver known answers), Estimated | FCHEM-PROT-RATE-EXTRAPOLATION |
| NS-05 | GC screen of many polyols | Agent | M1 | Estimated, Rank-capped beside R∅ | FCHEM-RUNG-OUT-OF-DOMAIN |
| NS-06 | Lab round trip to `Validated(regime)` | Formulator, lab, owner | M3–M4 if OPEN-OWN-06 funds it | ER-V, or ER-E1 with a blocker | FCHEM-GYM-PRESEAL-INGEST, FCHEM-CLM-NO-TIME-WITNESS |
| NS-07 | An agent games the gym and is caught | Optimiser agent, auditor | M1 | None promoted | FCHEM-GYM-SPEC-LOOPHOLE, FCHEM-GYM-FOIL-AS-CANDIDATE, FCHEM-GYM-MODEL-CONDITIONAL |
| NS-08 | "Give me years of life" for the foam | Product engineer | M2 shell; M5 scored | Forecast object; Estimated (physical set) | FCHEM-DUR-SERVICE-LIFE, FCHEM-PROT-NO-ADMITTED-RUNG, FCHEM-DUR-MECHANISM-CHANGE |
| NS-09 | A third flagship added as data | Owner or maintainer | M2 | What existing rungs grant | FCHEM-PROT-NO-ADMITTED-RUNG (names a rung gap, never a crate) |

**NS-01 J-A cooling foam design loop [M1 coupon; M2 foam].** *Who:* an agent for a formulator who wants a
viscoelastic PU foam that feels cool and stays cool. *Before:* trial batches of PCM loading; "cooling" is whatever the
last test measured; no datasheet states uncertainty. *After:* `TASK-J-A-01-02` composes `contact_transient` heat
absorbed over a dwell at skin temperature, `thermal_scan` latent capacity per area, `oscillatory_sweep` E′ near 1 Hz
and density; `task.audit` runs the foils first (NS-07); the campaign searches a real-ingredient catalogue in
formulator units; the worker evaluates `PcmComposite` with fs-thermal (from M2 also SR2 cellular scaling). *Outputs:*
recipe and index as `Verified` exact enclosures; achieved state as predicted slot claims; formulation edits
`Estimated` with Rank permission (AnchoredContrast against a measured in-family anchor where one exists) beside
NULL-0/1/2; the two cooling observables scored separately (OPEN-OWN-05); bounds-only `Indeterminate` verdicts with
`FCHEM-GYM-THRESHOLD-UNSET` while thresholds are unset (OPEN-OWN-11); a pphp sheet and Claim Passport per candidate;
the next measurement (for example capsule DSC cycling to bound supercooling, which `PcmComposite` cannot represent;
C082); chemical compression set refused with `FCHEM-PROT-NO-ADMITTED-RUNG`, naming the coupon test. *TARGETs:*
`fchem journey run j0-touch --json` in ≤120 s (IW-01); before G-WK-01 passes the worker step returns
`FCHEM-WK-NOT-ADMITTED` with an `Indeterminate` verdict naming the blocker (honest, so the journey stays green); an
evaluated worker result by the end of M1 (G-WEDGE-01).

**NS-02 J-B "will this soft-touch coating turn sticky?" [M1 refusal journey; M2 screen].** *Who:* a product engineer
specifying a 2K-PU coating for a handheld device. *Before:* one 85 °C / 85% RH exposure [U], one Arrhenius line, "will
not turn sticky for five years". *After:* three outputs. (1) The lifetime is refused with `FCHEM-DUR-SERVICE-LIFE`
(alias `FCHEM-REF-402`), citing MR47: competing mechanisms let a single-mechanism extrapolation overstate life by one
to three orders of magnitude (C141). (2) A registered durability forecast object: formulation, named exposure
protocol, named observable (probe-tack endpoint and DMA readout after exposure), predictive quantiles at stated
checkpoints, P(threshold crossing by the checkpoint), model version and calibration split (C143); water, scission and
migrant as three state variables (C067); MechanismDiscrimination between ester-linked and ether- or carbonate-linked
polyols; the G′ screen as a covariate only (D-006); the screen scored only on pairs NULL-R cannot decide (DR-X2-08).
(3) A measurement plan: a sealed lab sheet with probe tack, DMA and mass tracking at checkpoints under two
temperature–humidity regimes, with mechanism markers and detector power against a stated competing channel (C142).
Statements below the lowest tested temperature are refused with `FCHEM-DUR-BELOW-TESTED-T` (C042; OPEN-OWN-12).
*TARGETs:* the refusal journey runs from M1; if BET-08 fails, plan plus refusals is J-B's honest output (meta §7).

**NS-03 DMA data → master curve → card → Estimated claim [M1 fitters; M2 WLF/TTS].** *Who:* a materials scientist with
multi-temperature DMA sweeps on a cured elastomer. *Before:* shift factors fitted by eye, a Prony series with negative
weights, TTS assumed, and "the modulus" typed into a datasheet. *After:* `fchem` ingests the export through the DMA
template (mode, f, T, strain amplitude, E′/E″), keeps the raw payload by hash and runs the same extraction rules as
for virtual traces (IW-09). TTS validity tests run before shifting, and thermorheologically complex data (for example
a two-Tg waterborne PU) are refused with `FCHEM-PROT-TTS-INVALID`; otherwise WLF or Arrhenius shifts and a generalized
Maxwell series are fitted with non-negative weights, frozen regularisation and a Kramers–Kronig check. *Outputs:* a
measured `constitutive-v1` card in `data/chemdb` with observation rows, a band-limited validity domain and its
licence tier; E′ at 1 Hz and 33 °C evaluated from it by the worker as `Estimated` (ER-E0); outside the band,
`FCHEM-PROT-OUT-OF-BAND`, wrapping FrankenSim's `FS-MAT-VISCO-OUT-OF-BAND`; the card offered upstream once a
FrankenSim calculation consumes it (E044; OPEN-OWN-03). *TARGET:* every planted two-Tg and negative-weight fixture
refused, and the honest fixture's spectrum recovered within its declared band (§36, §48).

**NS-04 Virtual DSC on a PCM coupon [M1].** *Who:* an agent, for a product engineer who needs latent capacity per
area. *Before:* supplier latent heat times loading; supercooling ignored; no DSC check of the arithmetic. *After:* a
`thermal_scan` card (`PROT-DSC-02`, `InspiredBy` its standard, never "conformant"; OPEN-GYM-01) runs on a specimen
whose recipe is an exact rational simplex of a PCM card and a matrix card; the worker evaluates `PcmComposite` on
fs-thermal's enthalpy timeline; the extraction rule reports onset, peak and ΔH with a declared baseline. *Outputs:*
agreement with the analytic Stefan-slab and caloric-closure fixtures as a `Verified` numerical check of tooling
(MVC-0 item 4); the DSC observables `Estimated`, and ER-E1 only if rights-cleared PCM-composite benchmarks exist
(DR-X2-17); a heating rate outside the card's box without a shift card refused with `FCHEM-PROT-RATE-EXTRAPOLATION`
(alias `FCHEM-REF-303`); supercooling as a sensitivity bracket with its blocker named (C082). *TARGET:* BET-06 by
month 6; without benchmarks, the thermal half of G-WEDGE-01 is reported as resting on synthetic oracles only.

**NS-05 A group-contribution screen of many polyols, Rank-capped beside R∅ [M1].** *Who:* an agent exploring
soft-segment polyols for J-B. *Before:* a property model run over hundreds of SMILES strings, the top Tg values
returned as predictions, with no domain check and no comparator. *After:* `fchem-rung-gc` (SR1a) returns each
candidate's soft-segment Tg and solubility-parameter screen as an `Estimated` slot claim whose granted permission is
capped at Rank, with R∅ and NULL-0 beside it; candidates with groups absent from the calibration set are refused with
`FCHEM-RUNG-OUT-OF-DOMAIN` (alias `FCHEM-REF-301`) and stay in the denominator; nothing enters `data/chemdb` (NL-06).
Repeat-unit Tg never informs a network claim: for crosslinked candidates `J0-network` computes the exact equivalent
balance (`Verified`) and the gel point, sol fraction and plateau bracket (`Estimated`, Rank-capped beside R∅).
*TARGETs:* a 10,000-candidate screen in one RULE 1.1 run; BET-07 decides whether GC keeps Rank permission at all.

**NS-06 A lab round trip that turns a sealed prediction into `Validated(regime)` [M3–M4, if OPEN-OWN-06 funds it].**
*Who:* a formulator, a contract lab and the owner. *Before:* a "prediction" quoted after the result arrived; raw data
in email; no record of which specimen was which. *After:* `predict.seal` commits prediction, band and claim form
before the measurement exists; `lab.sheet` issues specimen ids with seal-derived nonces, the recipe in formulator
units, the conditioning route, the protocol card and the raw-data template; ingest validates the template, binds the
nonces, keeps the raw payload by hash and runs the same extraction rules; `predict.score` binds seal → observation →
fs-vvreg grade → `fchem-admit`. *Outputs:* `Validated(regime, dataset)` (ER-V) only if the fifteen fs-vvreg fields,
an independent acquisition commitment, blind eligible lots, enough independent clusters (at least 14 with zero
failures for p0 = 0.8 at γ = 0.05; C149) and an external time witness for the seal all exist. No witness exists today
(C145), so until one does the result is ER-E1 at most, with blocker `FCHEM-CLM-NO-TIME-WITNESS`; a measurement
ingested before its seal cannot score it (`FCHEM-GYM-PRESEAL-INGEST`, alias `FCHEM-REF-850`). Shadow Lab exercises
the path first, under synthetic provenance the verifier refuses (IW-08). *TARGET:* first ER-V attempt in M4 (R1 §3.2).

**NS-07 An agent attempting to game the gym is caught by the foil audit [M1].** *Who:* an optimiser agent with a large
budget, and an auditor. *Before:* the optimiser finds that a water bag maximises heat absorbed on touch and that a
near-liquid gel passes the soft-feel atom; both top the leaderboard. *After:* before admission, `task.audit` scores the
foil library against the task's own protocols: an aluminium block, a glassy hard coat, a liquid PCM slab, a PSA-like
gel, an ideal zero-sol network, a water bag, a near-perfect insulator, an all-Unstated card (which must yield
`Indeterminate`) and a relaxed family member of the current best (IW-04). The water bag satisfies the J-A cooling
atom, so admission is refused with `FCHEM-GYM-SPEC-LOOPHOLE` until the requirement is amended under a new `TaskId`;
offering a foil as a candidate is refused with `FCHEM-GYM-FOIL-AS-CANDIDATE`. In the campaign, detectors on the top 8
finalists check rate sensitivity, force-field coverage, applicability domain and mixture artefacts (a 0.1% additive
with an extreme card value dominating a linear mixing rule); a flagged ranking is model-conditional and can neither
be promoted nor spend lab budget (`FCHEM-GYM-MODEL-CONDITIONAL`, alias `FCHEM-REF-406`). *Outputs:* nothing promoted;
the audit, loophole finding and amended task in the ledger. *TARGET:* BET-15, every planted loophole in the M1
hostile set caught, with the CGX gates live in both directions (§28, §48).

**NS-08 "Give me years of life" for the foam [M2 forecast shell; M5 scored checkpoints].** *Who:* a product engineer
putting the J-A foam into a seat cushion. *Before:* one heat-aged compression-set result turned into "years" with an
assumed activation energy. *After:* refused as asked (`FCHEM-DUR-SERVICE-LIFE`) and answered as far as evidence
allows: the physical part of compression set (viscoelastic recovery) `Estimated` from the Prony card; the chemical
part (network breakdown and re-formation under held strain; C086) refused with `FCHEM-PROT-NO-ADMITTED-RUNG`, naming
the coupon test; a registered forecast object for PCM latent-capacity retention Q_N/Q₀ on the fixed original mass
basis, at stated cycle checkpoints, with quantiles and P(crossing a stated fraction); extrapolation across a
mechanism-change flag refused (`FCHEM-DUR-MECHANISM-CHANGE`, alias `FCHEM-REF-404`); and the arithmetic of why years
are out of reach within the build: at Ea = 100 kJ/mol a 1,000 h endpoint at 90 °C corresponds to 2.25 years at 60 °C
and 22.6 years at 40 °C, at 50 kJ/mol to 0.51 and 1.61 years (C144). *TARGETs:* DUR2/DUR3 checkpoint forecasts
scored in M5; the earliest DUR4 claim in M6 on ≥59 units through the full horizon, none under a 24-month cap.

**NS-09 Adding a third flagship as data [M2].** *Who:* the owner or a maintainer with a new target, for illustration a
vibration-damping elastomer mount. *Before:* a new product means new crates, new names and a fork of flagship code.
*After:* the flagship is a directory `data/journeys/j-c/`: requirement atoms over existing observables (a tan δ peak
band from `oscillatory_sweep`, E′ at a stated frequency and temperature, a compression-set key from `load_unload`),
ingredient cards, foil additions, null definitions, and owner thresholds or their bounds-only default; `fchem journey
lint` and `task.audit` run on it. A needed observable with no admitted rung returns `FCHEM-PROT-NO-ADMITTED-RUNG`
naming the rung gap, which becomes a BD row or an upstream ask, never a flagship-named crate (INV-SUB-05); kernel,
IR-opcode and worker request-kind counts stay closed and ratcheted (INV-SUB-06). *TARGETs:* zero new crates, zero
lines of Rust outside `data/`, and the journey green with a fresh receipt.

---

# PART II — THE EPISTEMIC CORE (Assayer)
Assayer is the claim-authority subsystem: `fchem-claim` (L1, created at M0) types every number the system emits, and
`fchem-admit` (L1, M0) holds the only `AdmissionVerifier` (ADR-003, ADR-004). Patina (`fchem-durability`) supplies §9,
Bench consumes §10's registry, and Titration (`fchem-vv`, `xtask`) enforces. For every output Part II answers: **what
may this number be used for, and on what evidence?** FrankenSim paths: `/Users/jemanuel/projects/frankensim`.

## 6. Claim model: origin × form × permission, ER rungs, colours
| Element | Decision | Why | Source |
|---|---|---|---|
| Upstream types | **DESIGN.** `Evidence<T>`, `Color`, `AdmittedColor`, `NumericalKind`, `ValidityDomain`, `ClaimClass` are used unchanged; no local colour, ladder or validity type | A parallel ladder duplicates owner code (loss 4) and forks tested semantics | R004; C148; R1 §4.3 |
| Origin | `Computed`, `Calibrated`, `Measured`; only `Measured` can back a positive colour | Where a number came from bounds what it can become | R1 §4.3; NL-06 |
| Form | `Prior`, `Ordinal`, `AnchoredContrast`, `Absolute`, `MechanismDiscrimination`, `NoUsefulBound` | Uncalibrated outputs are useful as forms, not as new colours | DR-X4-3; meta §1.1 |
| Permission | `SeedPrior < Rank < AnchoredDelta < AbsoluteThreshold`, granted by `fchem-claim`, intersected at every endpoint | A provider that declares its own use class launders by assertion | DR-X3-05 |
| Colour | Computed records carry an `EstimatedDeclaration`; positive authority is `Option<AdmittedColor>` | `Color::Validated` is publicly constructible | DR-X1-3; `fs-evidence/CONTRACT.md:1155-1162` |
| Evidence rung | ER-N, ER-E0, ER-E1, ER-V | Two rungs above "computed" must be named separately | C121 |
| Maturity | L1–L5 label capabilities, never claims | Rank skill is a permission, not a maturity level | DR-X2-10 |
| Propagation | The weakest load-bearing input wins on every axis | Chains otherwise inherit their strongest link | NL-07 |

### 6.1 Why three axes
**Origin**: a model run, a fitted model, or an instrument on a real specimen? **Form**: a value, an ordering, a
difference from a measured anchor, a preference between mechanisms, or a refusal? **Permission**: seed a search, rank,
add to an anchor, or compare with a threshold? Colour and authority are owned upstream. The commonest laundering in
computational chemistry reads a well-fitted computed absolute value as a measurement; separate axes make that a type
error (IW-02). B1 `ChemClaimOrigin`, B2 `UseClass` and B3 `ClaimForm` merge here; B5 `ClaimOriginClass` is deleted
(ADR-003; DR-X2-11).

### 6.2 FrankenSim types consumed unchanged
| Type | What it is (**FACT**) | Assayer's use (**DESIGN**) |
|---|---|---|
| `Evidence<T>` | `{value, qoi, numerical, statistical, model, sensitivity, provenance, adjoint_ref}` (`fs-evidence/CONTRACT.md:111-117`) | The payload of every `ChemClaim<T>`; never wrapped in a second envelope |
| `NumericalCertificate.kind` | `Exact \| Enclosure \| Estimate \| NoClaim`; float composition never claims Exact; NoClaim absorbs (`:119-122`). fs-matdb maps `Unstated` to NoClaim (`fs-matdb/src/query.rs:1474-1484`). | The numerical axis. An `Unstated` load-bearing input forces ER-N for absolute use. |
| `Color` | `Verified{lo,hi}`, `Validated{regime, dataset}`, `Estimated{estimator, dispersion}`; `compose` never outranks the weaker operand; `verified_from` is "the only door to a verified color"; model cards and validity boxes "cannot mint `Validated`" (`:447-466`) | Declared status only; computed records hold it inside `EstimatedDeclaration` |
| `AdmittedColor`, `AdmissionVerifier` | Opaque handle, one constructor `from_receipt(color, receipt, verifier)`; Estimated refused at local gates; default `NoAdmissionVerifier` is deny-all; "capability-gated, not cryptographically unforgeable" (`:1153-1175`) | The only positive-authority carrier; the verifier is `fchem-admit` (§7) |
| `ValidityDomain` | Named-parameter boxes; undeclared axes unconstrained; a query omitting a *declared* axis fails containment (`fs-evidence/src/lib.rs:469-473`, `:564-576`); validated-colour v2 admission refuses typed axes (`CONTRACT.md:130-142`) | The single validity type (fs-matdb forbids a second). Required context goes on the card first (DR-X1-4). |
| `ClaimClass` / `EvidenceRegime` | Closed set of eight, each with one required regime (`fs-evidence/src/claim_class.rs:9-26`, `:86-98`) | Selects the mandatory gate battery (B6 §5.3). Never extended; a contrast or rank maps to `None` (DR-X4-3; UA-14). |
| `BoundOutcome::NoUsefulBound` | One closed cause (`horizon-too-long`, `lipschitz-blowup`, `domain-exit`, `budget-exhausted`) plus a suggested reformulation; forces `Indeterminate` (`CONTRACT.md:201-214`) | The numeric half of `ClaimForm::NoUsefulBound`; FCHEM codes (§7.6) add chemistry causes |
| `CalibrationSplit`, `RepeatabilitySummary` | Disjoint calibration/validation/blind sets; blind data inadmissible before preregistration and release records (`:952-956`); within-experiment repeatability (C126) | ER-E1 blind sets (§6.5); σ_r (§8.4) |

### 6.3 Data model (sketch)
```rust
// crate fchem-claim (L1, Cx-free). Deps by exact rev: fs-evidence, fs-matdb, fs-qty, fchem-registry, fchem-specimen.
pub enum ClaimOrigin {
    Computed   { rung: RungId, run: RunReceiptRef },                     // any model output, incl. virtual runs
    Calibrated { rung: RungId, run: RunReceiptRef, calibration_set: CalibrationSplitRef },
    Measured   { observation: ObservationRef } }                         // ctor private to the ingest capability
pub enum ClaimForm {
    Prior,                                                               // seeds search or calibration; decides nothing
    Ordinal { pairs: Vec<(ClaimSubject, ClaimSubject)>, flip_prob: Option<Vec<Prob>>, edit_class: EditClassId },
    AnchoredContrast { anchor: AnchorRef, delta: Evidence<f64>, band: Interval, edit_class: EditClassId },
    Absolute,                                                            // a value in the key's units
    MechanismDiscrimination { hypotheses: Vec<MechanismId>, llr: Evidence<f64>, markers: Vec<PropertyKey> },
    NoUsefulBound { cause: RefusalCause } }                              // upstream cause or an FCHEM-* code
pub enum UsePermission { SeedPrior, Rank, AnchoredDelta, AbsoluteThreshold }    // Ord, low → high
pub struct GrantedPermission { value: UsePermission, basis: GrantBasis }         // private; only grant() builds it
pub struct EstimatedDeclaration(fs_evidence::Color); // private; new() refuses every variant except Estimated
pub enum EvidenceRung { N, E0, E1 { blind_set: CalibrationSplitRef, score: ScoreRecordRef },
                        V { regime: fs_evidence::ValidityDomain, dataset: DatasetRef } }
pub struct ChemClaim<T> {
    pub id: ClaimId, pub key: fs_matdb::PropertyKey, // fchem:claim:<hex64> (full 32-byte BLAKE3); method-keyed (§8)
    pub subject: ClaimSubject,                        // (CandidateDesign | SpecimenRef, Option<StateCheckpointRef>)
    pub evidence: fs_evidence::Evidence<T>,           // the unchanged upstream envelope
    pub origin: ClaimOrigin, pub form: ClaimForm,
    pub declared: Option<EstimatedDeclaration>,       // Some for every Computed, Calibrated or virtual record
    pub authority: Option<fs_evidence::AdmittedColor>, // None unless fchem-admit minted it
    pub permission: GrantedPermission,                // derived (§6.4); re-intersected at each endpoint
    pub rung: Option<EvidenceRung>,                   // None only for definitional quantities (§6.8, #1)
    pub claim_class: Option<fs_evidence::ClaimClass>, // None for contrasts and ranks
    pub dur: Option<DurRung>, pub determinism: DeterminismClass,     // §9 only; weakest owner wins (B6 §5.4)
    pub blockers: Vec<Blocker>, pub promote: Option<PromotionStep>, // open causes; cheapest next step (IW-03)
}
pub struct SlotClaim {                                // rung handoff contract (B2 §5.2, amended)
    pub slot: SlotId,                                 // <consumer-crate>::<law>::<parameter>
    pub subject: (CandidateDesign, Option<StateCheckpointRef>), // state-sensitive slots refuse None (DR-X1-5)
    pub claim: ChemClaim<SlotValue>, pub anchor: Option<AnchorRef>,
    pub provider: ProviderRef,                        // rung + method card + version + params hash
    pub rank_validity: Option<RankValidity>,          // held-out record: family, QoI, n_pairs, τ with CI
    pub calibration: Option<CalibrationReceipt>,      // split ids; calibration set ≠ validation set
}
```

**DESIGN, rationale.** B2's `color`, `numerical` and `model` fields move into `evidence`, `declared` and `authority`,
so no struct carries raw `Color` (DR-X1-3); `use_class` becomes `permission`, which no provider can write.
`claim_class` is optional because a contrast forced into `StatisticalObservableWithModelEvidence` borrows
`LongHorizonMeanLoad`'s doctrine (DR-X4-3); `rung` is optional because a definitional quantity has numerical authority.

### 6.4 Granting permission
`fchem_claim::grant()` computes `GrantedPermission` from records it can check, at construction and again at every
consuming endpoint, where the result is intersected with the endpoint's own requirement (DR-X3-05). R∅ is the family
nearest-neighbour data-only comparator (B2 H-B2-A); NULL-0/1/2/R are the scoring nulls (§25).

| Rule | All conditions | Highest permission |
|---|---|---|
| GR-0 | `NoUsefulBound`; an out-of-domain input; or NoClaim on a load-bearing input | none: a typed refusal |
| GR-1 | Computed or Calibrated; typed in-domain; provider at L2 for its method card (B2 §5.3) | `SeedPrior` |
| GR-2 | GR-1 plus a passed rank-agreement record for the declared family and QoI, beating R∅ and every cheaper admitted provider | `Rank`, inside that family |
| GR-3 | GR-2 plus a measured in-family anchor (INV-CLM-13) under the same rung, protocol and edit class, and a passed contrast record (G-CLM-01) | `AnchoredDelta` |
| GR-4 | ER-V for a regime containing the subject, or a `Measured` claim with `AdmittedColor`, queried inside its regime | `AbsoluteThreshold` |
| GR-5 / GR-6 | `Measured`, not admitted: with stated uncertainty / with `Unstated` uncertainty | `AnchoredDelta` (anchor use) / `SeedPrior`, ordinal only within one source and method |
| GR-7 | `Verified` enclosure of a definitional quantity | `AbsoluteThreshold` for that quantity only |

### 6.5 Evidence rungs and what moves a claim between them
ER-N is no claim (NoClaim numerics, out of domain, a cancelled partial per G-VV-CG4-03, an unstated load-bearing
input, or a refusal), printed "no claim" plus the code. ER-E0 is `Estimated`, unscored. ER-E1 is `Estimated`, scored
on a preregistered blind set (C121), printed "Estimated, benchmark-scored on `<set>`", never "validated". ER-V is
`Validated(regime, dataset)` through `fchem-admit`, printed "Validated in `<regime>` on `<dataset>`".

| Move | Trigger (all required) | Statistic | Actor | Earliest |
|---|---|---|---|---|
| → ER-N | Any GR-0 condition | — | `fchem-claim` | M0 |
| ER-N → ER-E0 | Estimated, finite dispersion, typed in-domain, provider at L2 | — | `fchem-claim` | M0 |
| ER-E0 → ER-E1 | Blind set frozen before model work; canonical identity; primary-reference lineage key; family- and source-grouped split (C137's four controls); per-regime score | A registered proper score (§10.2); no threshold implied | `fchem-vv` | M2, only where a rights-cleared set exists (D-003) |
| ER-E1 → ER-V | Regime R (polymer class, Tg range, Mn floor, method QoI) fixed before the holdout is drawn; independent held-out clusters from R's frame; C/D data with OriginalRaw (C120); P-FCHEM-ADMIT-1; model-form discrepancy quantified; capability at L4 (C149) | One-sided Clopper–Pearson lower bound on per-unit success ≥ p0, per regime (Mondrian); across regimes a p-value multiplicity procedure over the CP tests, or e-BH over promotion-direction e-values (C131 as audited) | `fchem-admit` + `fchem-vv` | M4 (R1 §3.2) |
| ER-V → ER-E1, per query | The query point leaves R | Typed containment; auto-demotion as `check_regime` | `fchem-claim` | — |
| ER-V → ER-E1, stored | A post-promotion monitor rejects "miss rate ≤ α"; a repartition stales access receipts; admission revoked | `CoverageClaim`/`fcr_flag`, `DriftMonitor` (fs-eproc `hardening`, [F], default-off `conformal-hardening`) | `fchem-vv` | — |
| ER-E1 → ER-E0 | Lineage audit or model taint shows the blind set overlaps calibration | fs-vvreg `ModelTaint` (transitive calibration taint); lineage key | `fchem-vv` | — |

**FACT.** Compilations cap at Estimated "however many rows": fs-vvreg needs OriginalRaw above Estimated (C120;
`fs-vvreg/CONTRACT.md:409-412`), so compiled benchmarks stop at ER-E1. `CoverageClaim` and `fcr_flag` test "miss rate
≤ α" and can only demote (C131 audit); demotions "are always allowed and are never blocked" (`MATURITY_LEVELS.md`).
**DESIGN.** Counts (§10.5): p0 = 0.8 on 30 clusters with ≥ 28 successes, or on ≥ 37.

### 6.6 Capability maturity applies to capabilities, not claims
**FACT.** The levels in `docs/MATURITY_LEVELS.md` are, verbatim, L1 "Experimental component", L2 "Numerically
verified" (named gauntlet tiers green against an independent oracle), L3 "Integrated workflow", L4 "Experimentally
validated" (fs-vvreg-registered corpus, stated coverage, quantified discrepancy; "the first level at which the word
'validated' may appear in user-facing prose") and L5 "Supported product". FrankenSim's e04 registry is absent
(`:125-128`). **DESIGN.** Levels label capabilities in `capability-maturity.json` (`xtask check-maturity`), never
claims; "L3-RANK" is refused (DR-X2-10). Only an L4 capability may yield ER-V, inside its corpus's regime (OPEN-CLM-04);
an L1 capability yields flagged ER-E0 and never enters a slot; L3 is required for journey receipts.

### 6.7 Weakest-input-wins through multi-rung chains (NL-07)
| Axis | Composition rule | Owner |
|---|---|---|
| Numerical kind | Weakest of Exact > Enclosure > Estimate > NoClaim; NoClaim absorbs | fs-evidence (**FACT**) |
| Colour | `compose` never exceeds the weaker; Validated regimes intersect; disjoint → demote, infinite dispersion; Estimated absorbs, additive dispersion | fs-evidence (**FACT**) |
| Authority | `None` unless the composite itself is admitted; admission is never inherited | Assayer |
| Permission | Minimum over load-bearing inputs, then minimum with the consuming law's own grant | NL-07 |
| Form | `Ordinal` survives only a declared monotone map; non-monotone or multi-input maps drop to `Prior`; `AnchoredContrast` survives only with the same protocol, rung and family at every link; `NoUsefulBound` absorbs (`compose_absorbing`) | B2 §5.2 inv. 3 |
| ER rung | Minimum over inputs and ≤ the composite's own scoring record; no own record → ≤ ER-E0 | template NL-4 analogue |
| Validity / determinism | Intersection of input domains (empty → refusal) / weakest owner's class | fs-evidence; B6 §5.4 |

**DESIGN, chain example (J-A).** Contact heat flux at 1 s for a PCM foam: SR1a GC c_p (`Rank`, ER-E0) → SR2
Hashin–Shtrikman effusivity bounds (a model's `Enclosure`, so `Estimated`) → worker `PcmComposite` + fs-thermal. The
chain is `Rank`, ER-E0, inside the GC rank record's family only; a measured k, ρ, c_p set with stated uncertainty lifts
it to `AnchoredDelta` for in-family contrasts. A Gibson–Ashby step across densities drops `Rank` to `Prior`.

### 6.8 Worked examples
| # | Claim | Origin / form | Colour / authority | ER / permission | Why |
|---|---|---|---|---|---|
| 1 | Molar mass of 1,4-butanediol, C4H10O2, from standard atomic-weight intervals [U: table not verified here; e.g. C [12.0096, 12.0116], H [1.00784, 1.00811], O [15.99903, 15.99977]] → [90.11486, 90.12704] g/mol, outward-rounded | `Computed{SR0}` / `Absolute` | `Verified{lo,hi}` via `verified_from`; admitted through K-VER (§7.1) | `rung: None` / GR-7 | Model-free enclosure (D-005). Says nothing about the purity or identity of a real lot. |
| 2 | Tg of a linear amorphous homopolymer from group contribution | `Computed{SR1a}` / `Ordinal` | `EstimatedDeclaration`; none | ER-E0 (E1 once blind-scored) / `Rank`, printed beside R∅ and NULL-R | The key is the method convention of the GC source data. A method calibrated on method-unstated compilations predicts legacy `glass_transition_temperature`, which never anchors (§8.2). Linear repeat units never inform networks (`by_cc.md` §4 row 8). |
| 3 | J-B: plateau of candidate B = A with NCO:OH index +5, same polyol; SR1b gives ΔG = Δν_e·RT (G = νRT, DR-X4-12); anchor = A's measured DMA plateau | `Computed{SR1b}` / `AnchoredContrast` | `Estimated`; band = anchor uncertainty ⊕ both runs' scatter ⊕ the edit class's contrast discrepancy | ER-E1 if scored / `AnchoredDelta` only after G-CLM-01 passes for the edit class | An `Unstated` anchor makes the absolute value NoClaim; `Rank` survives (B2 inv. 5). No `ClaimClass`. |
| 4 | J-B: which of H1 reversible water plasticization, H2 ester-hydrolysis scission, H3 non-volatile migrant explains a tack rise after humid exposure | `Measured` markers + `Computed` signatures / `MechanismDiscrimination` | `Estimated` | ER-E0 / `Rank` over hypotheses | Markers: dry-and-retest with a dry-control arm, gravimetric uptake, FTIR ester band, extractables (C091; D-008). An absent marker is censored at its detection limit, never "no scission". No rate or lifetime asserted. |
| 5 | J-B: "probe-tack work after 3 years at 32 °C, 80% RH with sebum" | — / `NoUsefulBound{horizon-too-long}` + FCHEM-DUR-OUT-OF-HORIZON | none | ER-N / none | No DUR4 evidence exists (§9). `fix`: probe-tack pull-off, work and failure mode after a registered exposure factorial over the observed horizon (DUR2). J-A analogue: chemical compression set from formulation is refused; `fix`: a recovery series under one method key. |

### 6.9 IDs, failure modes and flagship use
| ID | Rule or test | Enforcement / default |
|---|---|---|
| INV-CLM-01 | No `fchem-*` public type has a field of type `fs_evidence::Color`; positive authority is `Option<AdmittedColor>`; declared status is `EstimatedDeclaration` | Type + G-VV-CGR-03 (IW-02; DR-X1-3) |
| INV-CLM-03 | `UsePermission` is granted by `grant()`, never declared | Private fields; G-CLM-03 |
| INV-CLM-04 | Every axis of §6.7 composes weakest-input-wins | G-CLM-03 |
| INV-CLM-05 | `flip_prob` is `Some` only with a calibration receipt for the edit class (X4 §2 E) | Constructor |
| INV-CLM-06 | `Rank` crosses scales only through a declared monotone map, else `Prior` | `SlotSpec.monotone_maps` |
| INV-CLM-07 | A refusal absorbs; `NoUsefulBound` never becomes a number without a declared fallback | Type; `compose_absorbing` |
| INV-CLM-08 | `ClaimClass` is never extended; contrasts and ranks map to `None` | xtask grep |
| INV-CLM-09 | Compilation-derived scores cap at ER-E1; cross-code agreement caps at ER-E0, labelled (C136) | `fchem-vv` |
| INV-CLM-10 | Promotion statistics and demotion monitors are separate code paths; monitors can only demote | Test: a monitor cannot raise ER |
| G-CLM-03 | NL-01…NL-08 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern) | **TARGET** 100%; M0 |
| G-CLM-05 | ER-V promotion per regime: CP lower bound ≥ p0 over independent clusters (§10.5) plus P-FCHEM-ADMIT-1 | M4 |
| KILL-CLM-02 | Trigger: at the start of M4 (month 18) no independent acquisition commitment has passed G-GYM-09 | Fallback: ER-V declared unreachable in-plan; all outputs cap at ER-E1; G-WEDGE-04's "first ER-V attempts" become ER-E1 scoring |
| OPEN-CLM-02 | Joint multiplicity across regimes: Holm over CP p-values, or e-BH over e-values | **Default:** Bonferroni over CP tests (valid under any dependence) |
| OPEN-CLM-04 | Validated-colour v2 admission refuses typed axes; FrankenSim `corpus` refs do not resolve | **Default:** ER-V regimes on untyped SI box axes plus exact categorical joins (method key, protocol, state); L4 corpus refs resolve against `fchem-vv`'s fs-vvreg datasets; upstream ask if insufficient |
| OPEN-CLM-05 | p0 per regime | **Default:** 0.8 (C132) |

*Failure modes.* Strongest-link inheritance, a chain with one ER-V link printed as validated (guard: §6.7's ER rule).
Permission by naming, a rung marking its own output `Absolute` (private `GrantedPermission`). Upstream optimism:
`material_answer` sets `discrepancy_rel: 0.0`, `in_domain: true` and an 8-byte provenance prefix
(`fs-matdb/src/query.rs:1971-1992`), so Assayer re-binds the full receipt, recomputes containment and gives a computed
provider +∞ discrepancy until fitted (B2 inv. 6). Maturity read as strength (the passport prints ER rung only).

- **J-A.** `J0-touch` scores the contact transient and latent capacity as separate ER-E0 claims, so a good thermal
  handoff (G-WEDGE-01) is never read as formulation evidence (PM-6; DR-X2-03).
- **J-B.** `J0-network` emits gel point, sol fraction and plateau modulus as `Rank` beside R∅; tack outputs are
  covariates or refusals, and acceptance needs a probe-tack observation (G-DUR-01; D-006).

## 7. Admission and the no-laundering rules
| Element | Decision | Source |
|---|---|---|
| Verifier | **DESIGN.** `fchem-admit` holds the only `impl AdmissionVerifier`; its own crate keeps the authority surface small and the colour lint crate-scoped | ADR-004; IW-02 |
| Before data | Admits `Verified` from model-free enclosure certificates only; `Validated` is deny-all | D-005 |
| Validated | Requires P-FCHEM-ADMIT-1 in full, including an independent acquisition commitment | DR-X4-9; C145 |
| Laundering | Eight NL rules, each with a type, lint or CI mechanism and a planted defect | R1 §4.3; B6 CGR |
| Refusals | Stable codes, each naming the measurement that would decide | thesis 3; B4 step 5 |

### 7.1 `fchem-admit`, the only verifier
**FACT.** FrankenSim's authenticating verifier, `fs_ledger::LedgerColorAdmissionVerifier`, is HELM-side; fs-ledger is
L3 with fs-exec, asupersync and fsqlite in its closure. Nothing in the main graph reaches positive authority until
FrankenChemistry owns a verifier (ADJ_cc2 fact 4; DR-X1-3). **DESIGN.** Three decision kinds:

| Kind | Admits | Receipt checked | State |
|---|---|---|---|
| K-VER | `Verified{lo,hi}` for a definitional quantity | The verifier recomputes the enclosure from the identity hash and the pinned atomic-weight or exact-simplex input | Live at M0 (D-005) |
| K-OBS | `Validated{regime, dataset}` on a measured observation | P-FCHEM-ADMIT-1 A4–A8, A10 against a `ReceiptStore` | Deny-all until `fchem-ledger` provides a `ReceiptStore` (ADR-004) |
| K-PROMO | ER-V for a computed capability's claims in regime R | A1–A11 | Deny-all until K-OBS is live and G-CLM-05 passes |

`Verified` may be minted from molar mass over atomic-weight intervals, exact equivalent and stoichiometric ratios
(exact simplex, G-VV-CG0-04), element and charge balance (G-VV-CG0-01) and unit conversions with exact or interval
receipts (IW-05); never from a model output: an interval root of the Flory–Stockmayer gel-point equation is an
`Enclosure`, yet its colour stays `Estimated` (`color_of`). A measurement is never `Verified`; its route is K-OBS.

### 7.2 Policy P-FCHEM-ADMIT-1
The policy text is hashed; a receipt naming another fingerprint gets `PolicyMismatch` (`CONTRACT.md:1163-1166`). A
revision gets a new id (P-FCHEM-ADMIT-2): tightening re-checks and may demote; loosening never re-admits silently.

| Clause | Requirement | Applies to | Refusal (FCHEM-CLM-) |
|---|---|---|---|
| A1 Seal first | A forecast registration (§10.1) for the scored QoI exists before acquisition begins | K-PROMO; K-OBS when scoring | `SEAL-AFTER-ACQUISITION` |
| A2 Post-seal specimen IDs | Specimen nonces are minted after the seal and appear in the raw artefact's metadata | K-PROMO | `NONCE-PRESEAL` |
| A3 Independent acquisition commitment | An external timestamp, a pre-access registration, or a proven blinded holdout; ledger order alone is insufficient (DR-X4-9) | K-PROMO | `NO-ACQUISITION-COMMITMENT` |
| A4 fs-vvreg grade | `admit_dataset` passes all fifteen fields; physical cap `Validated` (C/D controlled-experimental, OriginalRaw, stated uncertainty, complete instrument, calibration, placement, geometry, environment, acquisition date, licence, replayable lineage) | K-OBS, K-PROMO | `VVREG-CAP` |
| A5 In-regime | Typed containment of the query point; every declared axis supplied; categorical joins (method key, protocol, state checkpoint) exact | K-OBS, K-PROMO | `OUT-OF-REGIME` |
| A6 Stated uncertainty | Bounded uncertainty with σ_r and σ_R/σ_L sources (§8.4) | K-OBS, K-PROMO | `UNSTATED-UNCERTAINTY` |
| A7 Raw retained | OriginalRaw payload digest retained under its licence tier (T-QUARANTINE if not redistributable) | K-OBS, K-PROMO | `NO-RAW` |
| A8 Non-synthetic | Provenance resolves to no `RunReceipt`, virtual specimen or Shadow Lab world (IW-08) | K-OBS, K-PROMO | `SYNTHETIC-PROVENANCE` |
| A9 Clusters | The promotion statistic is met over independent clusters (§10.5; C149) | K-PROMO | `INSUFFICIENT-CLUSTERS` |
| A10 Policy | The decision names exactly the receipt's policy fingerprint | all | `POLICY-MISMATCH` |
| A11 Maturity | The producing capability is L4, with quantified model-form discrepancy | K-PROMO | `MATURITY` |

**FACT.** fs-vvreg preregistration hashes are "caller-supplied bindings, not proof that either artifact exists,
predates model freeze, was independently witnessed" (`fs-vvreg/CONTRACT.md:869-871`), and no trusted timestamp or
transparency log exists in the suite (C145). A3 is new design work (OPEN-CLM-01); until it exists K-PROMO is deny-all.

### 7.3 Authority by admission only (IW-02) and the colour gate
**DESIGN.** Raw `Color::Validated`/`Verified` construction appears only in `fchem-admit` and tests; G-VV-CGR-03
(`xtask check-color`) fails CI elsewhere, mirroring FrankenSim's rule that such a literal "outside the admission
authorities is capability fabrication" (B6 §2); G-VV-CGR-04 stops rung APIs returning authority types. Authority read
from JSON, a pack or a worker reply is re-admitted. **FACT.** A lying verifier at the composition root "can admit
anything" (`fs-evidence/CONTRACT.md:1170-1175`); the mitigation is one audited impl (INV-CLM-02) and G-CLM-04.

### 7.4 The no-laundering rules and how each is enforced
| NL | Rule | Type-level | Lint / xtask | CI gate and planted defect |
|---|---|---|---|---|
| NL-01 | No computed value is written as an `observation` row | `ClaimOrigin::Measured` only via the ingest capability | `fchem-packs lint`: a computed claim has zero observations and run-record provenance | G-DATA-01 (G-B1-5); PD: a rung output encoded as `ObservationDataset` is refused. UA-01 upstream. |
| NL-02 | fchem pack ids start with `fchem-` | Pack-id newtype | `fchem-packs lint` | PD: a pack named `seed-…` refused |
| NL-03 | Nothing is written under `frankensim/data/matdb/` | The emitter has no such destination | `xtask check-substrate` path guard | PD: an emitter target inside the FrankenSim tree refused |
| NL-04 | Licence allow-list | `LicenseTier` on every pack | `xtask check-corpus-licenses` | PD: an NC/ND or NIST SRD source tagged T-OPEN refused (DR-X2-12) |
| NL-05 | `data/chemdb` holds measured or reference data only; provenance resolving to a `RunReceipt` is refused | `CorpusSeal` binds origin and role | `fchem-packs lint` lineage walk | G-DATA-02 (A-9) |
| NL-06 | A computed `SlotClaim` never takes a positive colour, never gives an Absolute verdict without a calibration receipt, never enters chemdb | `EstimatedDeclaration`; `authority` set only by `fchem-admit` | G-VV-CGR-03, -04 | G-CLM-02 (A-2) |
| NL-07 | Granted permission ≤ the weakest input's | `grant()` computes the minimum | — | G-CLM-03 property test |
| NL-08 | Computed transient packs carry a `fchem.sidecar.v1` (origin, role, wire version, input selection); refused as observations, holdout data or positive endpoints, including on worker re-import | Worker replies are `ProtocolTrace` + evidence, never a pack | `fchem-packs lint` sidecar check | PD: a worker trace re-imported as a holdout row refused (DR-X3-10) |

### 7.5 Laundering attack catalogue
| # | Attack | Construction | Stopped by | Test |
|---|---|---|---|---|
| L1 | Computed row as observation | Write a rung's Tg into a measured pack | NL-01, NL-05; UA-01 | G-DATA-01 |
| L2 | Run-derived anchor | Anchor an `AnchoredContrast` on a virtual or calibrated record | INV-CLM-13 (anchor must be `Measured`, per claim and per method, DR-X4-2); NL-05 | G-CLM-04; BET-12 |
| L3 | Late-ingested pre-seal data | Measure, seal, then ingest; ledger order looks honest | A1–A3: post-seal nonces must appear in the raw file; independent commitment | G-GYM-09 (A-1) |
| L4 | Literature compilation as Validated | Promote on PolyMetriX medians or a handbook table | fs-vvreg OriginalRaw cap (C120); INV-CLM-09; lineage dedup (§10.4) | G-CLM-04; G-DATA-03 |
| L5 | Pooled DSC/DMA Tg | Score a DMA tan δ Tg against a DSC midpoint, or pool under `glass_transition_temperature`; offsets reach about 20 K generically, about 41 K for one thermoset (C122, C123) | Method keys; no pooling without a registered transfer model; the legacy key never anchors (INV-ID-04, -06) | G-ID-02; G-CLM-04 |
| L6 | Rung mints `Color::Validated` | A protocol adapter sets the colour (X1 §3.3) | INV-CLM-01; G-VV-CGR-03 | G-CLM-02 |
| L7 | Deserialized or synthetic authority | Admitted-looking JSON; Shadow Lab or virtual-specimen traces as a lab return | Private `AdmittedColor` fields; INV-CLM-11; A8 | G-CLM-04 |
| L8 | Cross-code agreement as experiment | Score MD Tg against Open Polymer Challenge labels, all MD-derived (C133, C136) | A second implementation "cannot mint physical validation" (`fs-evidence/CONTRACT.md:1025-1029`); INV-CLM-09 | `fchem-vv` label check |
| L9 | Calibration reused as validation | Query the same dataset under a new context coordinate | fs-vvreg compares dataset content identities across contexts | G-GYM-10 (A-7) |
| L10 | Short-prefix collision; unstated as zero | Forge lineage against the 8-byte prefix (about 2³² work, X1 §3.8); read `Unstated` as a zero band | Full 32-byte hashes (R1 §4.1); `Unstated` → NoClaim, GR-6 | G-VV-CGX-04; G-CLM-03 |
| L11 | Abstention selection | Answer only easy candidates, report the hit rate | Denominators include refusals (INV-GYM-04); score all eligible cases | G-GYM-10 |

### 7.6 Refusal codes
Refusals are typed values `{code, what, fix}`; `fix` names the cheapest deciding measurement and its price in compute
or lab tests (IW-03). Codes are stable, never reused, in R1's `FCHEM-<AREA>-<CODE>` format.

| Family | Codes | B4 typed cause |
|---|---|---|
| FCHEM-CLM-* authority | `RAW-COLOR`, `NO-ADMISSION`, `VERIFIER-DENY`, `POLICY-MISMATCH`, `SEAL-AFTER-ACQUISITION`, `NONCE-PRESEAL`, `NO-ACQUISITION-COMMITMENT`, `VVREG-CAP`, `NO-RAW`, `SYNTHETIC-PROVENANCE`, `INSUFFICIENT-CLUSTERS`, `MATURITY` | — |
| FCHEM-CLM-* use | `PERMISSION-EXCEEDED`, `COMPILATION-CAP`, `FLIP-UNCALIBRATED`, `NO-MONOTONE-MAP`, `RUN-DERIVED-ANCHOR`, `MISSING-ANCHOR`, `UNSTATED-UNCERTAINTY`, `OUT-OF-REGIME`, `NO-USEFUL-BOUND` | `MissingAdmittedAnchor`, `UnstatedDecisionUncertainty`, `UnsupportedModelForm` |
| FCHEM-ID-* identity (§8) | `MISSING-AXIS`, `HISTORY-MISMATCH`, `STATE-REQUIRED`, `POOLED-METHOD`, `UNKNOWN-COMPOSITION`, `SOURCE-AMBIGUOUS`, `JOINT-SUPPORT` | `MissingRequiredContext`, `HistoryMismatch`, `UnknownIngredientComposition`, `SourceSelectionAmbiguous`, `InsufficientJointSupport` |
| FCHEM-DUR-* durability (§9) | `SERVICE-LIFE`, `OUT-OF-HORIZON`, `BELOW-TESTED-T`, `MECHANISM-CHANGE`, `UNPOWERED-DETECTOR`, `TRANSITION-IN-WINDOW`, `INSUFFICIENT-UNITS`, `POOLED-SEQUENCE` | `OutOfHorizon`, `MechanismShift`, `InsufficientPowerForEquivalence` |

### 7.7 IDs, failure modes and flagship use
| ID | Rule or test | Enforcement / default |
|---|---|---|
| INV-CLM-02 | Exactly one `impl AdmissionVerifier` in the main workspace, in `fchem-admit` | xtask grep over non-test code; ADR-004 |
| INV-CLM-11 | Deserialized authority is re-admitted; wire frames carry receipt handles only | Type; G-CLM-04 |
| INV-CLM-12 | Every refusal carries a code, a cause and a `fix` naming a deciding measurement | Type; G-CLM-06 |
| INV-CLM-13 | An anchor is `Measured`, has ≥ 1 observation and stated uncertainty, checked per claim and per method (`PropertyClaim.observations` "may be empty", `fs-matdb/src/lib.rs:1038-1041`) | `grant()` GR-3 |
| G-CLM-04 | Admission liveness: forgeries L2–L7 each refused with the right code; an honest molar-mass enclosure admits through K-VER | M0 (K-VER, refusals); M2 (K-OBS) |
| G-CLM-06 | Every refusal in the journey battery has a resolvable `fix` | **TARGET** 100%; M1 |
| KILL-CLM-01 | Trigger: any positive colour without a receipt-backed admission (BET-12) | Sev-0: withdraw rows, audit consumers, freeze K-OBS/K-PROMO until fixed and G-CLM-04 extended |
| OPEN-CLM-01 | Mechanism for the independent acquisition commitment (external timestamp, transparency log, pre-access registration, blinded holdout); UA-16 | **Default:** K-PROMO deny-all |
| OPEN-CLM-03 | ADR-004 says deny-all until a `ReceiptStore`; D-005 ships K-VER at M0 | **Default:** D-005 with in-memory recomputation receipts; a strict ADR-004 reading defers K-VER to the M1 receipts-only `fchem-ledger` (ADR-016) |

*Failure modes.* Verifier sprawl, a second `AdmissionVerifier` "for tests" (INV-CLM-02 lint). Policy drift, a loosened
clause re-admitting old claims (fingerprint binding). Gate death, a planted forgery that stops failing after a refactor
(G-VV-CGR-06 turns the row `ungated`). Refusal wall, refusals without a `fix` (INV-CLM-12, G-CLM-06).

- **J-A.** PCM-composite benchmark rows (X-R1-9) enter through K-OBS or stay `Estimated`; synthetic oracles behind
  G-WEDGE-01's thermal half are labelled synthetic and cannot be admitted (A8).
- **J-B.** IW-09 lab returns are the only route to `Validated` probe-tack or DMA rows, each checked against its seal,
  nonces and commitment (A1–A3).

## 8. Property identity: method-keyed, state-qualified
| Element | Decision | Source |
|---|---|---|
| Method | A method that changes the quantity is in the key; one that only changes uncertainty is a mandatory axis | R1 §4.2 rule 2 |
| State | Specimen state is a mandatory validity axis on the card, never in the key | R1 rule 3; DR-X1-4 |
| Unknown | `*_known [0,0]`, the corpus convention (3,805 of 6,397 claims) | R1 rule 4; X1 §3.1 |
| Pooling | Never across method keys without a registered transfer model | C124; DR-X1-11 |
| Reference error | Every observation carries method id, independence group, σ_r and σ_R/σ_L sources | C128 |
| Re-key | The seed-v1 Tg rows re-key losslessly; none becomes an anchor | C124; C150 |
| Subject | `SlotClaim.subject = (CandidateDesign, Option<StateCheckpointRef>)` | DR-X1-5 |

### 8.1 Rules
Keys are `snake_case`; a matching seed-v1 key is reused verbatim, and new keys carry no `fchem_` prefix so they can
graduate (R1 rule 1). **FACT.** `PropertyKey` is `(name, Dims)`, and hardness already carries a method context
(`hardness_test`, `fs-matdb/src/lib.rs:581-599`); the preferred upstream form is one key plus a
`ThermalTransitionTestContext` (UA-03), and §8.2's method-named keys are the fallback that re-keys into it (X-R1-7).
State axes (`cure_state`, `aging_checkpoint`, `moisture_content`, `recovery_time`, `counterface_class`) go on the card:
containment refuses a query omitting a declared axis (`fs-evidence/src/lib.rs:564-576`), which is fail-closed with no
new code; consumer-side checks remain only for legacy cards (DR-X1-4).

### 8.2 Transition temperatures
| Key | Method | Mandatory axes |
|---|---|---|
| `tg_dsc_midpoint` | DSC half-step: the **anchor** for linear amorphous bulk homopolymers | `heating_rate`, `cooling_rate`, `thermal_history`, `specimen_mass` |
| `tg_dsc_onset` | DSC extrapolated onset | as above |
| `tg_dma_tan_delta_peak` | DMA tan δ peak | `frequency`, `heating_rate`, `strain_amplitude`, `deformation_mode`, `specimen_geometry` |
| `tg_dma_loss_modulus_peak`, `tg_dma_storage_onset` | DMA E″/G″ peak; E′/G′ onset | as above |
| `tg_tma` | TMA | `heating_rate`, `load`, `specimen_geometry` |
| `glass_transition_temperature` | Legacy, method unstated, `test_method_known [0,0]`; kept so re-keying is lossless; never an anchor | — |

**FACT (why).** FAA DOT/FAA/TC-15/28 finds TgE″ and Tgtanδ "much higher than the other Tg values" for two
thermosets, a 7.8 K thin-versus-thick difference, and a seven-technique span of about 41 K for a 180F epoxy against
10 K for polycarbonate (C122). One decade of rate shifts a kinetic Tg by about Tg/m, 1.5–9 K for Tg = 300–450 K and
m = 50–200, m being an unverified input (C123): the same order as 5–15 K tolerances. **HYPOTHESIS.** Segmented,
microphase-separated PUs may show more than one transition (C117, unsourced), so PU systems are outside anchor scope.

### 8.3 Other method-keyed families (flagship keys, R1 §4.2)
| Family | Keys and axes | Rule |
|---|---|---|
| Compression set | `compression_set_iso815_1`, `compression_set_iso7214`; `method_variant`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature` | **FACT.** The corpus pools methods today: Parker E3609 is ISO 815-1 method A, Plastazote ISO 7214 / 8067 B / 8301 (DR-X1-11). Plastazote recovery is 0.09 at 1,800 s and 0.04 at 86,400 s, so `recovery_time` is load-bearing (B4). **DESIGN.** Raw heights h0, hs, hr are stored so either basis computes. |
| Probe tack | `probe_tack_max_stress`, `probe_tack_work`; `probe_material`, `contact_time`, `contact_pressure`, `debond_rate`, `contamination` | The no-tack acceptance keys (DR-X4-7); failure mode and residue are categorical fields; G′ is never acceptance (D-006) |
| Dynamic modulus | `storage_modulus`, `loss_modulus`, `loss_tangent`; `frequency`, `temperature`, `deformation_mode`, `strain_amplitude` | E′ and G′ differ; conversion records ν as an assumption (C069); PU spectra under `varnish_*` are forbidden (DR-X1-9) |
| PCM calorics | `latent_heat_fusion`, `melting_onset_temperature`, `crystallization_onset_temperature`, `supercooling_degree`; `scan_rate`, `cycle_index`, `capsule_state` | Retention is Q_N/Q_0 on a fixed original composite mass basis (B4) |
| Network | `sol_fraction`, `crosslink_density_effective`; `solvent`, `extraction_time`, `method` | Observed or predicted state, never an action (DR-X1-6) |
| Durability cards | any key above on a durability card | Required axes `skin_oil_exposure`, `sebum_condition_known`, `recovery_time`, `counterface_class`; `fchem-packs lint` refuses a card missing its endpoint contract's axes (G-ID-03) |

### 8.4 Repeatability and reproducibility per observation
**FACT.** fs-matdb's `UncertaintyModel` (`Unstated`, `HalfWidth`, `RelativeHalfWidth`) and fs-vvreg's (bounded,
covariance-diagonal, `Unstated`) have no reproducibility or between-lab component; `RepeatabilitySummary` is
within-experiment only (C126); no between-lab code exists in the evidence crates (C119).

```rust
pub struct ReferenceUncertainty {                    // fchem-specimen; on every ObservationRef used as a reference
    pub method: MethodId, pub lab: Option<LabId>,    // property key + method revision
    pub independence_group: IndependenceGroupId,     // fs-vvreg identity where it fits
    pub sigma_r: SigmaSource,                        // RepeatabilitySummary, or a cited ILS value
    pub sigma_between: Option<SigmaSource>,          // σ_R or σ_L with its ILS source; None ⇒ not an ER-V reference
    pub n_replicates: u32, pub calibration_regime: CalibrationRegime, // controlled vs uncontrolled (C127)
}
```

**DESIGN (C128).** Against one new single-lab measurement use σ_R² = σ_L² + σ_r²; against a single-lab mean of n
replicates, σ_L² + σ_r²/n; against a mean over L labs with n replicates each, σ_L²/L + σ_r²/(nL). Only lab identity
and the σ_R/σ_L source are new; the generic part is UA-17, with a local fallback in `fchem-vv`.

| FAA DOT/FAA/TC-15/28 study (C125, C127 as audited) | σ_r | σ_R | SR/Sr |
|---|---|---|---|
| ASTM D7028-07 ILS: 7 labs, 4 composites, uncontrolled calibration, TgE′ dry / wet | 1.31 / 1.32 K | 8.38 K (σ_L ≈ 8.28) / 8.18 K | 6.4 / 6.2 |
| Follow-on ILS with developed thermocouple and calibration procedure, 5 labs, average dry / wet | 1.88 / 1.47 K | 4.37 / 4.06 K | 2.3 / 2.75 |
| Follow-on, neat polycarbonate (linear amorphous), dry TgE′ | 0.99 K | 1.86 K (σ_L ≈ 1.57) | 1.87 |

**FACT.** Within-lab scatter understates single-lab reference error about 2–6×, by calibration control (C127 as
corrected: the report holds a second ILS). DSC reproducibility for amorphous thermoplastics was not retrieved (C125).
**FACT (C129).** For τ on |ŷ − y| at p0 = 0.9 (z0.95 = 1.6449), σ_total ≤ 3.04, 6.08 and 9.12 K for τ = 5, 10, 15 K.
At τ = 5 K, σ_model ≤ 2.74 K at σ_ref 1.31 K and ≤ 2.40 K at σ_R 1.86 K, where a perfect model passes |e| ≤ 5 K with
probability 0.993; against σ_R 8.38 K references a perfect model passes |e| ≤ 10 K with probability only 0.767. As
audited, σ_ref < τ/z limits feasibility only for tolerances against one new measurement; for |ŷ − θ| with σ_ref known
and deconvolved it is a sample-size cost (σ_model CI at σ_obs 6 K, σ_ref 4.37 K: [1.9, 6.8], [2.6, 5.9], [3.0, 5.3] K
at n = 30, 60, 120). **DESIGN.** Every tolerance states which reading it uses; "σ_ref up to 20 K" is a between-method
offset range, not a σ (a uniform 20 K spread has SD 5.8 K).

### 8.5 Lossless re-key of the seed-v1 Tg rows
**FACT (checked here in the pack TSVs).** The five Tg scalar rows in four seed-v1 packs, all `unstated` (C118), use
four key names:

| Row | Current key | Method facts in the pack | Re-key target (**DESIGN**) |
|---|---|---|---|
| `henkel-loctite-ea9466-seven-day-film-2025/properties.tsv:33` (335.15 K) | `glass_transition_temperature` | TDS cites ASTM E1640 (DMA); `source_thermal_scan_conditions_known [0,0]`; cure 604,800 s at 295.15 K; 1.2 mm film | Legacy key + `test_method_dma [1,1]` + `dma_convention_known [0,0]`; `tg_dma_storage_onset` only if E1640's convention is confirmed (OPEN-ID-05) |
| `glass-borosilicate-duran-ntrs-19860021558/properties.tsv:18` (803.15 K) | `glass_transition_temperature` | Method unstated (NASA-CR-174869 Table 3-9) | Legacy key + `test_method_known [0,0]`; inorganic glass, out of anchor scope |
| `rosin-glass-transition-woodhouse-euphonics-9-6/properties.tsv:3`, `:6` (322.15 K, 289.15 K) | `violin_rosin_glass_transition_temperature`, `double_bass_rosin_glass_transition_temperature` | DSC, "heating rate not stated"; midpoint or onset not stated | Legacy key + `test_method_dsc [1,1]`, `tg_convention_known [0,0]`, `heating_rate_known [0,0]`, plus a source-label axis preserving the original key name |
| `rosin-violin-glass-transition-woodhouse-galluzzo-2025/properties.tsv:3` (323.15 K) | `glass_transition_temperature_about` | Calorimetry "suggest a transition temperature about" | As above, plus `value_qualifier_approximate [1,1]` |

**DESIGN.** FrankenSim is read-only (ADR-019), so the re-key is a mapping receipt in `data/chemreg` used by local
queries and a proposed pack PR under UA-03. "Lossless" means the map `(pack, claim id, original key)` →
`(target key, added axes, source label)` is injective and its inverse reproduces each row byte for byte (G-ID-02).
No row becomes an anchor: none states uncertainty, and none is a DSC midpoint at a stated rate.

### 8.6 The state-qualified subject
**FACT.** In B4's toy state `(m, s)` with `wet(m,s) = (1,s)` and `hot(m,s) = (m, s+m/2)`, from (0,0), wet→hot gives
(1, ½) and hot→wet gives (1, 0): equal dose, different state (X1 §2.3). **DESIGN.** `ExposureHistoryId` hashes ordered
segments and `StateCheckpointRef` binds its parent, so the two give distinct subjects and cache keys (G-ID-01, A-4).
A state-sensitive slot (`SlotSpec.state_sensitive`, default `true`: WLF T_ref, M_c, sol fraction, aged Tg, latent
fraction after partial recharge) refuses `None`; history stays out of `MaterialStateId` (DR-X5-13).

### 8.7 IDs, failure modes and flagship use
| ID | Rule or test | Enforcement / default |
|---|---|---|
| INV-ID-01 | A quantity-changing method is in the key; an uncertainty-only method is a mandatory axis | Key registry review; `fchem-packs lint` |
| INV-ID-02 | State is a mandatory card axis, never in the key; state-sensitive slots refuse a subject without a checkpoint | Type; G-ID-01 |
| INV-ID-03 | Unknown context is `*_known [0,0]`, never absent or zero | Lint |
| INV-ID-04 | No pooling across method keys without a registered transfer model with its own uncertainty | Join refuses (FCHEM-ID-POOLED-METHOD) |
| INV-ID-05 | Every scoring reference carries method, independence group, σ_r and σ_R/σ_L sources; no σ_R ⇒ not an ER-V reference | Type; G-ID-04 |
| INV-ID-06 | The legacy `glass_transition_temperature` key never anchors | `grant()` GR-3 |
| G-ID-02 | All five seed-v1 Tg rows re-key; the inverse is byte-identical; zero anchors created | M0 (C124 acceptance; C150 item 2) |
| G-ID-03 | A durability card missing `recovery_time` (planted) is refused; the complete card passes | M1 |
| G-ID-04 | A reference without a σ_R source is refused for ER-V and admitted for ER-E1 with a declared bracket | M1 |
| KILL-ID-01 | Trigger: a re-key is not invertible, or creates an anchor from a method-unstated row | Fallback: block the re-key; legacy rows only through `glass_transition_temperature`; push UA-03 |
| OPEN-ID-01 | Default DSC heating rate for the anchor; a third-party summary says ISO 11357-2:2020 prefers 20 K/min [U] (C124) | **Default:** none; `heating_rate` is mandatory and a query without it refuses |
| OPEN-ID-02 | PU-foam compression-set basis: original thickness vs (h0−hr)/(h0−hs) [U] (DR-X1-11) | **Default:** separate keys; raw heights stored |
| OPEN-ID-03 | Method-named keys or one key plus a context (X-R1-7; UA-03) | **Default:** local method-named keys |
| OPEN-ID-04 | DSC σ_R for amorphous thermoplastics (C125) | **Default:** σ_R-unstated for ER-V; ER-E1 reports a declared bracket and its sensitivity |
| OPEN-ID-05 | The Tg convention ASTM E1640 prescribes [U] | **Default:** DMA family, convention unknown |

*Failure modes.* Silent pooling makes a model look 20 K wrong (INV-ID-04). An implicit zero reads a missing moisture
axis as dry (INV-ID-03). History collision gives two aged states one cache entry (G-ID-01). Reference-noise blame makes
a model scored against σ_R = 8.38 K references look miscalibrated (§8.4 formulas).

- **J-A.** Compression set, latent heat and effusivity are method- and state-keyed, so recovery time or cycle index
  cannot be dropped; partial recharge is a checkpoint, so "next touch" claims bind the true PCM state.
- **J-B.** Separating `tg_dsc_*` from `tg_dma_*` keeps 20–41 K method offsets out of coating screens; probe-tack keys
  define the acceptance atom, and required oil and counterface axes refuse incomplete queries.

## 9. Durability evidence doctrine (Patina's epistemics; DUR0–DUR4)
| Element | Decision | Source |
|---|---|---|
| Outputs | Forecast objects, exposure-bounded comparisons, mechanism discrimination, refusals; never "service life" | MR47; C143; R008 |
| Ladder | DUR0–DUR4, per endpoint and target population | B4; ADR-014 |
| Coating state | Water uptake, irreversible scission and non-volatile migrant as three state variables | C067; D-008 |
| Arrhenius | A passed in-window linearity test is no evidence of one mechanism unless its power against a stated alternative is reported | C140–C142 |
| Temperature | No claim below the lowest tested temperature | C042 default; OPEN-OWN-12 |
| DUR4 | ≥ 59 independent units through the full stated horizon; admitted under fs-govern CR-07 | DR-X1-8; D-015 |

### 9.1 MR47 and what "durability" may mean
**FACT.** MR47: "Do not claim service-life prediction from a constitutive formula or one accelerated test"
(`docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1460`). FrankenSim's rules cap, but do not forbid, a life figure beyond
the tested regime (C042). **DESIGN.** This plan forbids it: no claim below the lowest tested temperature or beyond the
observed horizon (INV-DUR-02; OPEN-OWN-12). "Will it turn sticky over years" gets "family F met endpoint limits X
under protocol P through observed horizon H, under stated uncertainty" where data allow, plus a refusal of "years".

### 9.2 The DUR0–DUR4 ladder
| Rung | Minimum evidence | Output object permitted | Advance / reject | Earliest |
|---|---|---|---|---|
| DUR0 Structure / hypothesis / computed screen | Literature, structure, grade context; bounded applicability | `MechanismHypothesis` with a suggested marker or test; `Prior` scenarios; no rank where an unknown input could reverse it | Advance needs a named observable, an excluded alternative and a planned independent anchor | M0 |
| DUR1 Measured initial or aged state | Licensed observations with specimen, process, protocol, uncertainty, time stamp; lots distinct from replicate scans | `ObservedStateReport`: the observed distribution at test conditions, with counts, censoring, covariates | No equivalence of chamber time, cycle count and field time | M1 |
| DUR2 Exposure-bounded comparison | Replicated histories under controlled exposure recipes; endpoint, polarity, comparators and rule frozen before confirmation; held-out specimens for model comparisons; sequential lots on fs-eproc Bernoulli confidence sequences (DR-X1-7) | `ExposureBoundedComparison`; checkpoint `DurabilityForecast` (C144) | One passing exposure combination leaves the others unresolved | M2–M5 |
| DUR3 Mechanism-specific acceleration in a calibrated, anchored domain | Sourced law with identified parameters and discrepancy; independent markers and endpoints at ≥ 3 stress levels (a planning floor, not an equivalence test), thicknesses or sequences where relevant, a use-near holdout; with- and without-shift models compared; detector power reported (C142) | `AccelerationMapping` with an interval, for the stated endpoint, family, passed domains and horizons | One recipe or one fitted slope fails; a changed signature, unpowered equivalence or failed holdout returns to DUR2 with the reason | M4+, data permitting |
| DUR4 Bounded service-duty reliability | Real-time or field anchors on reserved lots; defined use population, failure event, owner thresholds, protocol-to-duty coverage, censoring; ≥ 59 units through the full horizon; CR-07 admission | `DutyReliabilityBound`: a lower survival or upper tail bound for the stated domain, population and horizon | Otherwise `OutOfHorizon` with the scope that passed | M6, only if units start at month 0 (§9.6) |

**FACT.** CR-07 maps `DutyCycleReliability` to `SequentialRareEventStatistics`, scoped to "one declared duty-cycle
population, failure event, censoring/dependence model, stopping policy, and model/field evidence"; its no-claim:
"anytime validity under the stated sampling law does not validate the failure model or transfer to an undeclared
population" (`fs-govern/src/certificate_regimes.rs:224-230`; asupersync-free, DR-X1-7). DUR rungs label claims.

### 9.3 State variables the durability lane must carry
| Flagship | State variable | Why separate | Source |
|---|---|---|---|
| J-B | Water content (reversible) | Plasticizes and recovers on drying; drying itself changes creep (mechano-sorptive, E092), so it needs its own kinetics, not a subtraction | C067 |
| J-B | Network state (irreversible scission) | Persistent loss; ester hydrolysis is the best-sourced chain; polyol class gates it (C092) | C067, C089 |
| J-B | Non-volatile migrant (oligomer exudation, sebum uptake) | Mimics oil uptake in probe maxima; needs extractables or a surface profile | C067; H004 |
| J-A | PCM inventory Q_melt(N), Q_freeze(N), fixed original mass basis; recharge state | Leakage differs from intrinsic change; available capacity at the next touch is 1 vs 0 in B4's toy | B4 |
| J-A | Capsule integrity | **HYPOTHESIS** (H005, C083): compression cycling may rupture capsules; no damage law is coupled to calorics | MOR H005 |
| J-A | Compression set, physical vs chemical | The physical part via Prony recovery is Estimated; the chemical part (network rearrangement, C086) has no verifiable model and is refused | meta §1.2 |

**DESIGN (D-008, D-007).** All three coating states are in the first schema; moisture is built first (MR46 reuse) as
an engineering order only, and nothing ranks mechanisms before marker evidence. Kinetics stay in fs-thermochem behind
`fchem-thermo-bridge` (ADR-010); until UA-07/UA-08 close, claims are measured-rate `MechanismDiscrimination`/`Ordinal`.

### 9.4 Competing-channel Arrhenius failure
**FACT.** Celina, Gillen and Assink report curvature from two competing reactions; for polypropylene a crossover near
83 °C, high-T Ea 107–156 and low-T Ea 35–50 kJ/mol. IEC 60216-1 requires "no transition, in particular no first-order
transition" in the range (C140). **FACT (C141).** Two first-order channels equal at 83 °C, E1 = 130, E2 = 35–60 kJ/mol;
a single-Arrhenius fit at three temperatures, extrapolated to 25 °C; 5 replicates per T; s = 0.1–0.2 in ln t;
noncentral-F lack-of-fit test (df 1, 12) at α = 0.05:

| Fitting window | Life overstatement at 25 °C | Curvature-test power |
|---|---|---|
| 110 / 125 / 140 °C | 50–332× (107–332× for E2 35–50) | 0.053–0.068 |
| 80 / 95 / 110 °C | 10.6–40.5× | 0.12–0.73 |
| 60 / 75 / 90 °C | 2.6–3.7× | 0.17–0.93 |

At E2 = 50 kJ/mol the hot-window bias spans 18× to 747× across E1 = 107–156 kJ/mol. The failure is non-conservative:
the low-Ea channel dominates at service temperature and is invisible in a hot window. kinetics-v1 holds one reaction,
so competing channels need a constitutive-v1 card read by `fchem-durability` (C146). PP→PU transfer is [U] (C141).

### 9.5 Mechanism-change detection and its honest power statement
**DESIGN (B4; C143).** ≥ 3 elevated severities in a candidate window plus a reserved near-use anchor; RH varied at
matched T; oil isolated at matched activity; a combined condition; an order reversal; observation past initial
sorption; specimen T, RH/dew point and uptake recorded apart. One null and ≥ 1 alternative mechanism are predeclared,
each predicting an endpoint and an independent marker. The lowest-T holdout is registered before it runs.

| Detector | Observation | Fail-closed action | Power status |
|---|---|---|---|
| In-window linearity (IEC 60216-3 §6.3.2 F-test; procedure text not seen [U]) | log time-to-endpoint vs 1/T | Report power against the registered two-channel alternative | Computed (§9.4) |
| Adjacent-pair Ea trend | Ea between neighbouring temperatures | A trend beyond discrepancy refuses a common acceleration factor | Not analysed (OPEN-DUR-04) |
| Shift consistency; TTS shape | G′, G″, marker and endpoint under one shift; G′, G″ over reserved frequencies | Inconsistent shifts, or a shape or tan δ peak change, refuse TTS transfer | Not analysed; shift consistency is a **HYPOTHESIS** |
| Transition screen | Window must not cross the dry or wet Tg | FCHEM-DUR-TRANSITION-IN-WINDOW | Deterministic |
| Lowest-T holdout | Endpoint at the coolest registered level | Early arrival flags a channel change | The decisive detector |
| Order and reversibility | Wet/dry, clean/dosed, both orders at equal dose | A sequence effect refuses pooled time conversion (FCHEM-DUR-POOLED-SEQUENCE) | Deterministic given data |

**DESIGN, printed on every DUR2/DUR3 claim:** "Detectors only flag; no flag does not establish one mechanism. Above a
crossover the curvature test has near-chance power (0.05–0.07) while extrapolation errs 1–3 orders of magnitude."

### 9.6 Temperature, horizon and unit floors
**FACT.** Zero failures in n independent units gives a one-sided 95% upper failure bound of 1 − 0.05^(1/n): n = 10 →
0.258866; 30 → 0.095034; 58 → 0.050339; 59 → 0.049508 (B4; reproduced here). A ≤ 5% claim needs ≥ 59 units through the
full horizon (ln 0.05 / ln 0.95 = 58.40; DR-X1-8). **DESIGN (D-015; ADR-017).** Every DUR4 claim states its horizon
H and needs units on test for H, so a 3-year claim needs units from month 0; under a 24-month cap no DUR4 claim is
made (OPEN-OWN-08). **FACT (C144).** At Ea = 100 kJ/mol, 1,000 h at 90 °C ≈ 2.25 years at 60 °C (×19.7) and 22.6 years
at 40 °C (×198); at 50 kJ/mol, 0.51 and 1.61 years. Early-checkpoint forecasts are therefore the main scorable output.

### 9.7 The durability forecast object
```rust
pub struct DurabilityForecast {                  // fchem-durability (L3, M2); registered through §10 before any data
    pub id: ForecastId, pub subject: (CandidateDesign, SpecimenPopulationRef),
    pub protocol: ProtocolId,                    // aging protocol: T_i, RH_j, medium, dose schedule, order
    pub endpoint: EndpointContractRef,           // method, axes, units, polarity, band (e.g. probe_tack_work)
    pub checkpoints: Vec<CheckpointForecast>,    // t_k and predictive quantiles of Y(t_k)
    pub crossing: Option<CrossingForecast>,      // P(Y crosses y* by t_h), t_h ≤ registered horizon
    pub mechanism: MechanismAssumption, pub detector_power: DetectorPowerReport, // null + alternatives; power (C142)
    pub lowest_t_holdout: HoldoutRegistration,   // registered before it runs (C143 item 3)
    pub model: ModelVersionRef, pub calibration_split: CalibrationSplitRef,
    pub registration: ForecastRegistration,      // §10.1, bound to an acquisition commitment
    pub dur: DurRung, pub scoring: Vec<ScoringRule>, // DUR2 or DUR3; interval, CRPS, Brier (§10.2)
    pub no_claim: NoClaimText,                   // fixed: "not a service-life prediction (MR47)"
}
```

### 9.8 IDs, failure modes and flagship use
| ID | Rule or test | Enforcement / default |
|---|---|---|
| INV-DUR-01 | Durability outputs are `DurabilityForecast`, `ExposureBoundedComparison`, `AccelerationMapping`, `DutyReliabilityBound`, `MechanismDiscrimination` or a refusal; no `ServiceLife` type; "service life" or "lifetime" appears only in refusal text | Type; xtask renderer grep |
| INV-DUR-02 | No claim below the lowest tested temperature or beyond the observed horizon | Refusal (FCHEM-DUR-BELOW-TESTED-T, -OUT-OF-HORIZON) |
| INV-DUR-03 | A claim citing an in-window linearity test carries detector power against a registered alternative | `detector_power` is required |
| INV-DUR-04 | Coating state carries §9.3's three variables as distinct slots | Schema; G-DUR-02 fixture |
| INV-DUR-05 | DUR4 needs ≥ 59 independent units through the full horizon and CR-07 admission | G-DUR-04 |
| INV-DUR-06 | Chamber time, cycle count and field time are never equated by default; "years" is never an observable (INV-GYM-09) | Type |
| INV-DUR-07 | Every DUR claim names its endpoint contract, population and horizon | Type |
| G-DUR-02 | C141's two-channel world (110/125/140 °C): single-Arrhenius extrapolation is refused or flagged and reported power is ≤ 0.07; a one-channel control passes | M2 |
| G-DUR-03 | A forecast set whose lowest-T holdout was not registered first is refused; a window crossing the dry or wet Tg is refused | M2 |
| G-DUR-04 | DUR4 refuses 58 units or any unit censored before H; machinery: fs-eproc type-I error ≤ α at adversarial stopping times (B6 §5.3) | M2 machinery; no physical row before MVC-2 |
| KILL-DUR-01 | Trigger: by month 12 no partner, owner lab or public dataset with multi-temperature replicated aging of a relevant coating chemistry (C143 reversal; E036) | Fallback: coating durability is a declared no-claim above DUR1; outputs are a measurement plan and refusals |
| KILL-DUR-02 | Trigger: no feasible design reaches detector power ≥ **TARGET** 0.8 against the registered alternative inside the window | Fallback: no DUR3 `AccelerationMapping`; DUR2 only |
| OPEN-DUR-01 | First coating mechanism (D-008) | **Default:** all three states; moisture first as engineering order; no ranking before markers |
| OPEN-DUR-02 | Interim owner of condensed-phase kinetics (D-007; X-R1-1) | **Default:** no local rate-law algebra |
| OPEN-DUR-03 | Thresholds and duty definitions (OPEN-OWN-11) | **Default:** bounds only; Indeterminate |
| OPEN-DUR-04 | Power of the Ea-trend, shift-consistency and TTS-shape detectors (C143) | **Default:** they may add flags, never clear one |
| OPEN-DUR-05 | Transfer of polypropylene Ea values to PU (C141) | **Default:** a planted-defect fixture only, never a PU prior |

*Failure modes.* Hot-window optimism, a tight 110–140 °C fit printed as a 25 °C forecast (INV-DUR-02, -03; G-DUR-02).
A one-state coating reads humidity recovery as scission (INV-DUR-04). Calendar by default converts chamber hours to
years (INV-DUR-06). Under-counted units treat replicate scans of one lot as units (§10.4; G-DUR-04).

- **J-B.** The honest coating output in months 0–24 is DUR0–DUR2: mechanism discrimination over three states,
  exposure-bounded probe-tack comparisons and checkpoint forecasts, plus the refusal of "years".
- **J-A.** PCM retention and compression set are DUR1/DUR2 under named cycle protocols on a fixed mass basis; capsule
  damage stays a hypothesis until DSC before and after mechanical versus thermal cycling decides it (H005).

## 10. Forecasts, calibration and scoring
| Element | Decision | Source |
|---|---|---|
| Registry | Register before acquisition, not only before ingest | INV-GYM-06 amended (DR-X4-9); C145 |
| Scores | CRPS, interval (Winkler) score, Brier, per regime | C143; C147 |
| Calibration | Computed per forecast family from resolved outcomes; never hand-entered | mining NL-8 analogue |
| Independence | Counted in clusters: lineage, lab, lot, family, shared solver | C132, C137; A-7 |
| Sample sizes | 14/29/59 zero-failure; 30 or ≥ 37 for 80% power; ≈ 2× when anytime-valid | C130, C132 |

### 10.1 The forecast registry
```rust
pub struct ForecastRegistration {               // fchem-gym prediction registry; rows in fchem-ledger, hash-chained
    pub forecast: ForecastId,                   // BLAKE3 of the canonical body
    pub family: ForecastFamilyId,               // model × regime × endpoint × horizon: the scoring segment
    pub prediction: PredictiveRepr,             // Quantiles | Interval{level} | Probability{event} | Ordinal{pairs}
    pub scoring_rule: ScoringRule, pub horizon: Horizon,  // both fixed at registration
    pub resolution: ResolutionSpec,             // endpoint contract, protocol id, specimen nonces, censoring rule
    pub author: Author, pub ledger_seq: LedgerSeq, // model@version | named person | agent:model@version
    pub commitment: AcquisitionCommitment,      // ExternalTimestamp | PreAccessRegistration | BlindedHoldout
}
```

**FACT.** fs-evidence enforces preregistered metrics whose outcomes are "derived, never caller-asserted" (`:1068-1077`),
but fs-vvreg's preregistration hash proves no timing (C145); A3 closes that (OPEN-CLM-01). Rules: INV-CLM-14, -15.

### 10.2 Proper scoring
| Prediction | Proper score | Diagnostics | Caveat |
|---|---|---|---|
| Full predictive quantiles (Tg, G′, Q_N/Q_0, tack work at a checkpoint) | CRPS | PIT; coverage at 50/80/95% per regime (Mondrian) | — |
| Central interval at a stated level | Interval (Winkler) score | Coverage | — |
| Threshold crossing by t_h | Brier | Reliability diagram | Valid as is only when every unit is followed to t_h; withdrawals need censoring weights (C143 audit; OPEN-DATA-04) |
| Ordinal pairs | Sign accuracy, Kendall τ with grouped CIs, against R∅ and NULL-0/1/2/R | Flip-probability calibration | G-CLM-01 thresholds |
| Rung vs null arm | `fs_eproc::PairwiseRace` on bounded losses with a `LossSpan` fixed before observation | — | Out-of-span losses refuse |

**FACT.** Upstream has no CRPS, interval or Brier code; fs-flyer's private Gaussian log score is a pattern, not an API
(`horchestrator.rs:43-48`; C119, C143). **DESIGN.** Scores live in `fchem-vv` behind G-DATA-04, offered as UA-17.

### 10.3 The calibration ledger
**DESIGN.** Each forecast family has a computed status, `Calibrated{n, coverage}`, `Uncalibrated`, `Miscalibrated{bias,
inflation}` or `NotCalibratable{reason}`, recomputed from resolved registered forecasts at the family's own support; a
chain never inherits a component's calibration. Coverage is monitored by `BernoulliMixtureCs` on "outcome inside the
registered 80% interval" and, where enabled, `DriftMonitor`; an alarm demotes and opens an AN record (§11.3).

### 10.4 Independence clustering
**FACT.** Four of PolyMetriX's nine sources derive from the Bicerano handbook, labels are medians, and polyurethanes
are 1.7% of its classes (C133); random k-fold on pooled compilations is optimistic for new chemistry (C136); a taint
check "cannot detect unregistered copies, transformed leaks, common upstream source material" (`fs-vvreg:873-876`).
**DESIGN.** The cluster key is (primary-reference lineage, lab or independence group, lot, family, shared solver or
batch); rows sharing any element count once (A-7); holdouts are grouped by family and source. Lineage is rebuilt by
tracing citations, of unknown effort (C137). **FACT (C130, heuristic).** n_eff = 29 needs 64 rows in 13 clusters at
m = 5, ρ = 0.3, or 108 rows in 11 clusters at m = 10; ρ is illustrative (OPEN-DATA-03).

### 10.5 Sample-size derivations and their use in gates
**FACT (C130; reproduced here).** For a one-sided (1−γ) lower bound on success ≥ p0 over exchangeable independent
units, zero failures need n ≥ ln γ / ln p0.

| Statistic | p0 = 0.80 | 0.90 | 0.95 | Used by |
|---|---|---|---|---|
| Zero-failure n, γ = 0.05 | 14 | 29 | 59 | Planning floors; DUR4 as a failure bound (§9.6) |
| Zero-failure n, γ = 0.10 | 11 | 22 | 45 | Exploratory screens only |
| `BettingEProcess` consecutive successes (aggressiveness fixed at 0.5, α 0.05) | 27 | 57 | 117 | Anytime-valid promotion on sequential data |
| `BernoulliMixtureCs` consecutive successes | 24 | 53 | 116 | As above |

**FACT (C130, C132).** Exact-binomial power is non-monotone in n. At p0 = 0.8, p1 = 0.95, γ = 0.05: n = 30 needs ≥ 28
successes with power 0.81; n = 31–36 give 0.73–0.80; 80% holds for all n ≥ 37. At p0 = 0.9 with about 30 references,
30/30 is required and power is 0.74 even at p1 = 0.99. **Computed here (exact binomial):** n = 14 at p0 = 0.8 needs
14/14 with power 0.488 at p1 = 0.95; n = 37 needs ≥ 34 successes.

| Gate | Statistic | Count |
|---|---|---|
| G-CLM-05 ER-V promotion | CP lower bound ≥ 0.8 per regime | 30 clusters with ≥ 28 successes, or ≥ 37 with ≥ 34; never 31–36 |
| G-CLM-05, sequential variant | e-process rejecting H0: P(success) ≤ 0.8 | ≈ 2× the fixed-n count (C131) |
| G-DUR-04 DUR4 | Zero-failure bound ≤ 5% at 95% | 59 units through H |
| K1 (D-004) | Frozen paired test against R∅ and NULL-R | No universal n; Kendall null SD at n = 8 is 0.2887, so "≥ 8" is a search target only |

### 10.6 IDs, failure modes and flagship use
| ID | Rule or test | Enforcement / default |
|---|---|---|
| INV-CLM-14 | A forecast is scorable only if its registration precedes the resolving observation's independent acquisition commitment | Registry; G-GYM-06 (GATE-PRED-01) |
| INV-CLM-15 | Calibration status is computed from the ledger; unregistered outputs stay uncalibrated and cannot leave ER-E0 | No setter |
| INV-DATA-01 | Independence is counted in clusters, not rows | `fchem-vv` |
| INV-DATA-02 | ER-E1 scoring uses grouped splits; pooled random k-fold is inadmissible | `fchem-vv` |
| INV-DATA-03 | Cross-code agreement is verification, not experiment | INV-CLM-09 |
| G-DATA-03 | Before a Tg corpus is used for ER-E1, a lineage audit runs on a sample (e.g. 50 "Gold" polymers, C137) | M1 |
| G-DATA-04 | CRPS, interval and Brier implementations pass propriety tests (the true distribution minimises expected score on synthetic draws) and closed-form cases; a planted improper score fails | M2 |
| KILL-DATA-01 | Trigger: the lineage audit leaves fewer than 14 independent clusters in the declared regime | Fallback: the corpus backs no promotion target; ER-E1 labels print the cluster count; acquisition moves to MVC-2 |
| OPEN-DATA-03 | Cluster ICC unmeasured | **Default:** one lineage = one cluster; design effect for planning only |
| OPEN-DATA-04 | Censoring weights for Brier | **Default:** Brier only on units followed to t_h; withdrawals counted and reported |

*Failure modes.* Row inflation reports 300 compiled rows as 300 tests (INV-DATA-01). A power valley at n = 33 rarely
passes a good model (§10.5 forbids 31–36). An improper score passes a median absolute error off as CRPS (G-DATA-04).
Post-hoc registration writes a forecast after the data were seen (INV-CLM-14; A1–A3).

- **J-A.** PCM retention and contact-cooling forecasts are CRPS-scored per capsule family; clusters count capsule
  lots, not DSC scans.
- **J-B.** Coating checkpoint forecasts (C144) are the main scorable durability output inside 36 months; Brier on
  threshold crossing applies only to units followed to t_h.

## 11. Known knowns, known unknowns, unknown unknowns
| Category | Definition (**DESIGN**) | Tracked by |
|---|---|---|
| Known known (KK) | A fact whose evidence suffices at its stated support, revocably | Cited FACT rows; supersession cascades through provenance |
| Known unknown (KU) | A named gap: `Aleatory` (variability at support), `Parametric` (a named model's parameters), `Structural` (competing named models) | OPEN, BET or H rows with a fail-closed default and a deciding measurement |
| Unknown unknown (UU) | Mass outside every named model; never silently zero | Surprise monitors → AN records |
| Unknown known | Data the system holds that a claim did not use | Computed set difference (IW-10 census) |

### 11.1 Known knowns (chemistry register)
**FACT.** 6,218 of 6,397 seed uncertainty rows are `unstated` and 3,805 claims carry a `*_known [0,0]` axis, so most
imported records refuse history-sensitive queries; refusal rate per endpoint is tracked from M0 (C032; X1 §3.1). No
path mints `Validated` at the pin (C120). Tg differs by method and rate by up to about 20–41 K (C122, C123). Hot-window
Arrhenius can overstate life 50–332× at curvature power 0.053–0.068 (C141). Equal dose in another order gives another
state (B4). Within-lab scatter understates reference error 2–6× (C127); compilations are not independent, and OPC
labels are not experimental (C133, C136). Each KK is revocable: a supersession cascades through provenance.

### 11.2 Known unknowns (chemistry register)
| Unknown | Kind | ID | Fail-closed default | Deciding measurement |
|---|---|---|---|---|
| Does G′ near 1 Hz at 32–37 °C order probe tack on oil-exposed films? Perceived tack has no verified predictive model | Structural | BET-10; D-006; C070 | G′ is a covariate and "Rank screen, unvalidated" only | Paired DMA + probe tack on ≥ 8 oil-exposed films, powered per D-004 |
| Mechanism change between test window and service | Structural | INV-DUR-02; KILL-DUR-02 | No claim below the lowest tested T | Registered lowest-T holdouts |
| Which coating mechanism dominates, incl. photo-oxidation and unreacted-material migration (MOR H004); polyol class | Structural | OPEN-DUR-01; OPEN-OWN-10; C071, C072, C092 | All three states; mechanism cards, not asserted; ester and ether as separate families | Dry-retest, uptake, FTIR ester band, extractables; dark vs light pair; sol fraction across NCO:OH |
| J-A capsule damage under compression (MOR H005, C083); chemical compression set (C086) | Structural | meta §1.2 | Unmodelled state; refused | DSC and SEM before and after mechanical vs thermal cycling; recovery series per method key |
| Whether a crosslinked-PU series and PCM-composite benchmarks exist | Data | BET-05; X-R1-9, -10 | No value claim on networks; thermal half on labelled synthetic oracles | Month-2 searches |
| Meaning of "cooling" | Owner | OPEN-OWN-05; C095 | Score both, labelled | Owner ruling |
| Compilation selection bias for novel candidates; DSC σ_R; PP→PU Ea transfer | Parametric | MOR H006 (C135); OPEN-ID-04; OPEN-DUR-05 | ER-E1 labels state the frame; σ_R-unstated for ER-V; fixture only | Error on a prospectively synthesized set; a precision table; multi-T aging of a PU |
| Data lineage and licences of compilations | Data | OPEN-DATA-01, -02; C137–C139 | Quarantine on doubt; lineage audit first | G-DATA-03 |
| A registered-before witness | Mechanism | OPEN-CLM-01; C145 | K-PROMO deny-all | An A3 design passes G-GYM-09 |

### 11.3 Unknown unknowns: surprise detection and AN records
**DESIGN.** Surprise is measured, not remembered. Each alarm opens an anomaly record `AN-###` (a new prefix,
OPEN-CLM-06) holding the trigger, its evidence, competing explanations (each becomes a mechanism card or a named
hypothesis), probes ordered by the gap ladder (VOI only after G-GYM-08), an owner and a resolution. There is never a
silent retrain (INV-CLM-16). Agents may open AN records and propose probes; humans close them. Lifecycle:
`Armed → AN-open` (no promotion in the family while open) `→ HypothesisAdded | Recalibrated` (a visible correction)
`| DataDefect` (supersede inputs, cascade demotions) `| FalseAlarmLogged → Armed`.

| Monitor | Alarm condition | Source |
|---|---|---|
| Coverage / drift | `BernoulliMixtureCs` on interval coverage crosses 1/α; `DriftMonitor` rejects ([F], `conformal-hardening`) | fs-eproc |
| Null race | `PairwiseRace` shows a null arm beating a rung on bounded losses | fs-eproc; IW-11 |
| Refusal and out-of-domain rates | A per-endpoint rate leaves its control band | X1 §3.1 |
| Mechanism surprise | The coolest level's endpoint arrives before its registered quantile, or a sign signature matches no mechanism card | C143 item 3; IW-07 |
| Planted checks | A foil material passes a task (IW-04, §28); a planted defect stops failing (G-VV-CGR-06); a hidden-truth fixture's high-stress mechanism switch goes undetected | Bench; B6; IW-08 or a `fchem-vv` fixture |

**DESIGN.** No numeric probability is assigned to unknown unknowns (no reference classes exist); a decision-facing
claim states its model set and a catch-all ("other mechanism"). **Unknown knowns.** IW-10's deterministic census marks
flipping unknowns the registry could have answered: a measured card for an ingredient a claim filled by GC, an unused
in-corpus anchor, or an axis left at `_known [0,0]` where a sibling record states it.

### 11.4 IDs, failure modes and flagship use
| ID | Rule or test | Enforcement / default |
|---|---|---|
| INV-CLM-16 | Every monitor alarm opens an AN record; no silent retrain; an open AN freezes promotion in its family | `fchem-vv`; ledger |
| G-CLM-07 | Under a calibrated-null fixture the monitors' false-alarm rate is ≤ α (Ville); a planted mechanism switch raises an AN record | M2 |
| OPEN-CLM-06 | `AN-###` is not in R1 §3.1 | **Default:** use `AN-###` locally; §0.3 adds it |

*Failure modes.* Silent drift (monitors; INV-CLM-16). A fabricated residual such as "1% chance of an unknown
mechanism" (no numeric UU probability). Census theatre (each entry carries its cheapest resolving action and price).

- **J-B.** Tack is the largest named unknown (BET-01, BET-10). The coating journey may end as a measurement plan plus
  refusals; that is the honest output, not a system failure (meta §7).
- **J-A.** Capsule damage and the meaning of "cooling" are explicit KU rows; low-T and coverage monitors guard PCM
  retention forecasts.

# PART III — THE SCALE LADDER (Ladder)

**Scope.** Ladder is the scale-rung crates `fchem-rung-{gc,network,meso,md}` (SR1a, SR1b, SR2, SR3), the reserved
lane crates `fchem-rung-{qm,cg,mlip,phasefield}` (SRM-*) and `fchem-thermo-bridge`. SR0 identity crates belong to
Alembic; §13 treats them as the bottom rung. Continuum laws run in the Airlock worker (§20, §43). Claim types
(`SlotClaim`, `ClaimForm`, `UsePermission`, `EstimatedDeclaration`, `AdmittedColor`) are defined in §6–§7.

**Rule.** Bottom-up is the architecture: every computed number traces from element, graph, polymer and formulation
identity through named mechanism models into FrankenSim laws and protocol runs. Middle-out is the build order: the
microsecond rungs that decide both flagships (network, cellular and composite, continuum) come first. Evidence decides
authority, **per parameter slot**, by beating a cheaper null on a frozen paired test. SR3 and SRM are designed in full
below and built as gated campaign lanes (ADR-015): on the roadmap, not dropped.

| § | Rung or topic | Crate(s) | Created (phase) | Highest honest output, months 0–12 | Path |
|---|---|---|---|---|---|
| 12 | Architecture, slots, handoff | `fchem-claim` (slot types); every rung | M0 | — | critical |
| 13 | SR0 identity | `fchem-elements`, `-formula`, `-molgraph`, `-polymer`, `-formulation`, `-registry`, `-io` | M0 (`-io` M2) | `Verified` enclosures; exact identity; typed refusals | critical |
| 14 | SR1a group contribution, QSPR | `fchem-rung-gc` | M1 | `Estimated`, SeedPrior; Rank beside R∅ after admission | critical (cheap floor) |
| 15 | SR1b network statistics | `fchem-rung-network` | M1 minimal (ADR-016.3), M2 full | `Estimated` ModelBracket, Rank-capped | critical (J-B decisive) |
| 16 | SR2 meso, cellular, composite | `fchem-rung-meso`; worker `fchem-laws` | M2 | `Estimated` bounds, Rank, refusals | critical (J-A decisive) |
| 17 | SR3 classical MD | `fchem-rung-md` | W7 pilot in M1 as the off-graph probe `probes/w7-md-pilot/` (ADR-016.8); crate M3 | W7 reference-physics receipt only | gated campaign lane |
| 18 | SRM lanes | `fchem-rung-{qm,cg,mlip,phasefield}` (reserved) | ≥ M3, after each gate | none | gated campaign lanes |
| 19 | Thermo and kinetics | `fchem-thermo-bridge` → fs-thermochem | M2 | through fs-thermochem only | critical for DUR |
| 20 | Continuum | worker: fs-material, fs-thermal, fs-porous; `fchem-laws` | M1 (worker), M2 (laws) | `Estimated` from measured spectra and charts | critical |
| 21 | Budgets and fidelity | `fchem-runtime` envelopes | M0 | — | machine law |

## 12. Ladder architecture: rungs, parameter slots W1–W7, handoff contracts
| Decision | Content | Source |
|---|---|---|
| **DESIGN.** Index | The ladder is indexed by **consumer slots**, not by length scale. Length scale is a property of a rung. | B2 H-B2-E; DR-X3-19 |
| **DESIGN.** Unit of handoff | One `SlotClaim` for one `SlotId` of one consuming law | B2 §5.2; R1 §4.1 |
| **DESIGN.** Authority | No `Color` field in any slot record. `UsePermission` is granted by `fchem-claim`; a positive colour is `Option<AdmittedColor>` from `fchem-admit` only; `Validated` is deny-all | DR-X3-05; ADR-003, ADR-004; D-005 |
| **DESIGN.** Subject | `(CandidateDesign, Option<StateCheckpointRef>)`; a state-sensitive slot refuses `None` | DR-X3-06; DR-X1-5 |
| **DESIGN.** Admission | Per slot, by a frozen paired test against the strongest cheaper null; no universal n | DR-X3-11; D-004 |
| **DESIGN.** Consumer | Every slot names a registered consuming law; no rung output exists without one | X-B2-3; INV-RUNG-01 |
| **DESIGN.** Transport | fs-material calls run only in the worker; rung kernels are Cx-free | DR-X3-07; INV-SUB-04 |
| **DESIGN.** Molecular lanes | SR3 and SRM are fully designed, phased M2–M6, budgeted as campaign lanes, off the critical path until admitted | ADR-015; ADR-018 |

### 12.1 The ladder
```
            measured anchors and calibration (calibrate; never double as validation evidence)
                      │                                                      ▲ scored against R∅, NULL-0/1/2/R
 SR0 identity ──► SR1a GC / QSPR ─────┐                                      │
 elements           Tg_GC, ρ, c_p, δ  │                                      │
 formula      ──► SR1b network ───────┼──► SR2 meso ────────► continuum ────► protocol runs ──► product verdicts
 molgraph           p_c, w_sol, ν_e,  │    cellular, composite,  (worker:        (Bench §22–29)  (tri-state,
 polymer            G_N bracket,Tg(p) │    PCM handoff,          fs-material,                    refusals)
 formulation                          │    migration, screen     fs-thermal,
 registry                             │                          fs-porous, fchem-laws)
 ─ side lanes: each feeds NAMED slots only, each behind its own admission gate ───────────────────────────────
 SR3  fchem-rung-md   W1 ρ, CED → δ, χ ───► SR1a δ slot (competitor); SR2 partition χ slot
                      W3 D(T > Tg) ───────► SR2 film-migration diffusivity slot (SeedPrior)
                      W2 Tg_MD(q) ────────► tg_md_descriptor slot (AnchoredDelta pilot, advisory)
                      W7 liquid ρ, timing ► verification receipt only (G-VV-CG2-05); no production slot
                      W4, W5, W6 ─────────► structurally refused (E′ at 1 Hz, compression set, 2-year tack)
 SRM-QM   fchem-rung-qm  ───► durability channel relative_barrier slot (Ordinal prior); SR3 charge slot
 SRM-CG   fchem-rung-cg  ───► SR2 morphology slot (SeedPrior)
 SRM-MLIP fchem-rung-mlip ──► the SRM-QM and SR3 slots, at no more than their permission (never a new slot)
 SRM-PF   fchem-rung-phasefield ► fchem-laws crystal-composite rate slot (SeedPrior)
```

Per-rung cost, ceiling and determinism are tabulated once, in §21.

### 12.2 Parameter slots and work slots
A **parameter slot** is one named parameter of one consuming law. Its identifier is
`SlotId = "<consumer-crate>::<law>::<parameter>"` (R1 §4.1). A rung output exists only as a value for a slot. A
slot's specification is registered once, as data, in `fchem-claim`:

```rust
pub struct SlotSpec {                         // fchem-claim; registry is data, loaded at start
    pub slot: SlotId,                         // "<consumer-crate>::<law>::<parameter>"
    pub consumer: LawRef,                     // law id + version + unit semantics: a DATA identity,
                                              //   never an fs-material Rust type (X3 E-3c; DR-X3-07)
    pub kind: fs_qty::QuantityKind,
    pub state_sensitive: bool,                // true ⇒ SlotClaim.subject must carry a StateCheckpointRef
    pub mandatory_axes: Vec<AxisId>,          // method, T, ω, RH, cure_state, recovery_time … (R1 §4.2)
    pub cheaper_nulls: Vec<NullRef>,          // R∅, NULL-0/1/2, Null-R, every cheaper admitted provider
    pub admissions: Vec<Admission>,           // per provider: verdict, family, regime, evidence, tombstones
    pub monotone_maps: Vec<MonotoneMapDecl>,  // declared maps along which Rank may travel downstream
}
pub enum AdmissionVerdict { Admitted { permission: UsePermission, family: FamilyId, regime: ValidityDomain },
                            SeedPriorOnly,    // no in-family anchor exists; verdicts using it are Indeterminate
                            MeasuredMiss,     // a powered test failed; tombstone, never deleted
                            UnmeasuredKilled, // deadline passed with no test (E036); governance, not evidence
                            Pending }
```

| SlotId (**DESIGN**, illustrative) | Consuming law | Providers that may compete | State-sensitive |
|---|---|---|---|
| `fs-material::visco::TemperatureShift::reference_temperature` | WLF/Arrhenius shift | measured master curve; SR1a Tg_GC; SR1b Tg(p); SR3 W2 pilot | yes (cure, water, plasticizer) |
| `fs-material::visco::GeneralizedMaxwell::e_inf` | Prony equilibrium modulus | measured DMA; SR1b G_N bracket | yes |
| `fs-material::phase::PcmComposite::pcm_mass_fraction` | PCM calorics | formulation (exact) | no, until capsule loss (C083) is confirmed |
| `fchem-laws::fchem-cellular-<model>::relative_density` | cellular-solid law | specimen geometry (measured) | yes |
| `fchem-rung-meso::film_migration::diffusivity` | 1-D Fick with partition | measured D; free-volume SeedPrior; SR3 W3 | yes |
| `fchem-rung-meso::film_migration::source_sol_fraction` | migration source | SR1b w_sol | yes |
| `fchem-laws::crystal_composite::nakamura_rate` | finite-rate crystal composite (C082) | measured DSC cooling; SRM-PF | yes |
| `fchem-durability::<channel>::relative_barrier` | competing-channel card | measured rates; SRM-QM Ordinal prior | no |

A **work slot** (W1–W7, from B2 §2.3) is a named molecular-simulation workload. Each says which parameter slot it
could feed. Costs are per candidate formulation (B2 typical protocols [U]); run counts are DERIVATION from D-001
(0.046–0.46 ns of 30k-atom all-atom MD per one-hour, 8-core run).

| W | Workload | Simulated time | One-hour runs | Feeds slot | Ceiling | Status |
|---|---|---|---|---|---|---|
| W1 | Density + cohesive energy density → δ, χ (3 boxes × 5 ns × 3 replicas) | 45 ns | 98–980 | SR1a δ (competitor); SR2 partition χ | Rank / SeedPrior | admissible only where GC lacks groups or is beaten (DR-X3-08) |
| W2 | Tg by stepwise cooling (16 T × 5 ns × 3 replicas + network build) | 300 ns | 650–6,500 | `tg_md_descriptor` | AnchoredDelta pilot, advisory | ≤ 2 matched pairs; no edge expected over GC (X3 §2.2) |
| W3 | Small-molecule D in the matrix at T ≫ Tg (2 T × 50 ns × 3 replicas) | 300 ns | 650–6,500 | SR2 migration diffusivity | Rank; SeedPrior for extrapolation | MD's plausible distinctive slot (DR-X3-08) |
| W4 | E′ at 1 Hz directly | ≥ 1 s | — | none | refused | 7.5–8.2 decades beyond one run (C107) |
| W5 | Compression set, 22 h at 70 °C | 7.9×10⁴ s | — | none | refused | short by 2.57×10¹¹ even at 44 ns/day for a week (ADJ_cod1) |
| W6 | Tack after 2 years | 6.3×10⁷ s | — | none | refused | short by 2.05×10¹⁴ (ADJ_cod1) |
| W7 | n-alkane liquid density and timing (UA, no Coulomb) | a few ns | 1 | verification only | receipt | the only workload that fits one run (D-001; C114) |

### 12.3 The handoff contract
Everything that crosses a rung boundary is a `SlotClaim` (§6 defines its claim axes). It carries five things:

| Item | Content | Rule |
|---|---|---|
| Value | `fs_evidence::Evidence<SlotValue>`: quantity, interval or sampled distribution with numerical, statistical and model slices | Units through fs-qty; `NumericalKind` weakest-wins; `Unstated` → NoClaim (`fs-matdb/src/query.rs:1474-1484`) |
| Evidence | origin (`Computed`/`Calibrated`/`Measured`), form, `EstimatedDeclaration` for every computed or calibrated record, model cards, discrepancy | Discrepancy is `+∞` until fitted on (rung, measured) pairs (`fs-evidence/src/lib.rs:705-708`) |
| Validity domain | mandatory axes and bounds; `in_domain` is computed by the consumer, never asserted by the provider | Out of domain → typed refusal (INV-RUNG-03) |
| State | `StateCheckpointRef` for every state-sensitive slot (conversion p, scission p_s, plasticizer remaining, moisture, exposure order) | A formulation-level key is allowed only for state-independent slots (DR-X3-06) |
| Permission | derived `UsePermission` ∈ {SeedPrior, Rank, AnchoredDelta, AbsoluteThreshold} | Granted by `fchem-claim`; ≤ the weakest input (NL-07); intersected at the endpoint |

Main-side kernels receive the `SlotClaim` in process. A worker law receives the value only as a computed transient
pack (`FSMATPK`/`FSMODPK`) in `ledger/computed` with an NL-08 sidecar (origin, role, wire version, input selection),
and answers with traces and per-observable evidence, never a pack (DR-X5-11; NL-05, NL-06, NL-08).

**Uncertainty propagation (DESIGN; amends B2 §5.4 with ADJ_cod1).**

| Boundary | What crosses | Uncertainty carried | Ceiling until admitted |
|---|---|---|---|
| SR0 → SR1 | groups, functionality, MWD artefact, equivalents | exact, or the supplier-spec interval | — (identity, arithmetic enclosure) |
| SR1a → SR1b, SR2, continuum | Tg_GC, ρ, c_p, δ | method-card test-set residual; unknown group refused | SeedPrior |
| SR1b → SR2, continuum | ν_e, w_sol, G_N bracket, p_s*, Tg(p) | `ModelBracket` (ideal recursion, non-ideal kMC) plus input intervals. The spread is **not** a physical bound: shared bias is invisible to it (ADJ_cod1 §2) | Rank |
| SR2 → continuum | foam E*(ω, T), k_eff bounds, PCM inputs, migration flux, screen value | Bounds enclose the **model's** answer under its assumptions; per-family calibration posterior | AnchoredDelta in family; else SeedPrior |
| SR3 → SR1, SR2 | δ, χ, D(T), ρ, Tg_MD | ≥ 3 independent builds, block-averaged SE, finite-size and cooling-rate flags; `ClaimClass::LongHorizonMeanLoad` | Rank / AnchoredDelta; absolute Tg NoClaim |
| SRM → slots | relative barriers, morphology, rates | relative error from an offline pinned fixture; `+∞` until fitted | SeedPrior / Ordinal |
| Measurement → any rung | anchors, calibration sets | matdb receipts with σ_r/σ_R; `Unstated` stays marked (E017) | calibrates; never doubles as validation |

Anchored contrasts carry the **joint** uncertainty of both runs and the anchor. An anchor with `Unstated`
uncertainty makes the absolute value NoClaim; its Rank use survives (B2 §5.2 inv. 5). A Rank claim travels to a
downstream quantity only along a declared monotone map with the other inputs fixed or bounded (DR-X3-09); otherwise
it drops to SeedPrior (INV-RUNG-05). Gibson–Ashby across differing densities is the standard example of a map that
fails this rule.

**Refusal propagation (DESIGN).**

1. A refusal is a value, `Refused { code, rung, slot, deciding_measurement }`. The consumer refuses in turn or uses
   another registered provider; it never silently substitutes a default, zero, constant or neighbour (INV-RUNG-04).
2. Universal constants (e.g. WLF C1 = 17.44, C2 = 51.6 K [U]) are an explicit SeedPrior provider, not a fallback.
3. `deciding_measurement` names the key and axes that would fill the slot, e.g. `tg_dsc_midpoint{heating_rate, …}`.
4. Cancelled or budget-exhausted runs yield NoClaim plus a tombstone (G-VV-CG4-03); a refused slot inside a
   requirement makes the verdict Indeterminate, not Fail (§25).

### 12.4 The receiving-law rule
**DESIGN (INV-RUNG-01).** No rung computes a quantity that no registered law consumes. Every rung output type is
registered against at least one `SlotSpec` whose `consumer` resolves to a law id in the worker catalogue, in
`fchem-laws`, or in a FrankenChemistry kernel. `xtask` checks the registry on every merge (G-RUNG-09).

**Why.** B2's census (X-B2-3, verified by X3) found FrankenSim consumes Tg, WLF, Prony, rubbery modulus and PCM h(T),
but **no** law consumes a tack criterion, surface migration or cellular scaling. Each gap got an owner before any rung
may target it: cellular law as a `fchem-laws` adapter (§20), film migration as a `fchem-rung-meso` kernel (UA-23
fallback), and the tack screen as a derived predicate over `GeneralizedMaxwell` + `TemperatureShift`.

### 12.5 Per-slot admission against a cheaper null (G-RUNG-06)
Provider P is admitted for slot S at permission U only if all hold (B2 §5.3 as amended by DR-X3-11, D-004):
1. **Verification.** P is at L2 for its method card: independent oracle, closed form or exact check (§48).
2. **Paired comparison** on identical eligible specimens against the strongest cheaper baseline (R∅, NULL-0/1/2,
   Null-R, every cheaper admitted provider). Cohort, loss, effect, ties, censoring, clusters and power are sealed
   before scoring; coverage counts refusals and abstentions.
3. **Family and regime** are named; outside them the grant does not exist.
4. **Outcome** `Admitted`, `SeedPriorOnly`, `MeasuredMiss` or `UnmeasuredKilled`; misses are tombstoned. Promotion
   follows C149: ≥ 14 independent clusters with zero failures at p0 = 0.8, about 30–37 for 80% power (D-004).

Being computable is not admission: no SR3 or SRM slot gains authority by appearing on the roadmap (DR-X3-08).

### 12.6 What the ladder offers beyond the flagships
No crate is named after a flagship (INV-SUB-05); virtual instruments (§23) consume named slots. DSC uses SR1 Tg
(SeedPrior), measured h(T) and the SR2 PCM fraction; DMA and master curves use measured Prony/WLF, SR1b G_N and a Tg
for T_ref; contact and effusivity use SR2 k_eff, e and PCM inputs; compression set uses SR2 cellular plus measured
Prony (chemical part refused, C086); the aging chamber uses SR1b ν_e(p_s), w_sol(p_s) and DUR cards via the bridge;
probe tack uses no ladder slot at acceptance (no normal-adhesion owner, DR-X3-13). A third flagship adds slot
registrations, packs and journey data, not crates; a new consuming law is a `fchem-laws` adapter or UA ask (ADR-011).

### 12.7 Invariants, gates, kills, opens
| ID | Rule |
|---|---|
| **INV-RUNG-01** | Receiving-law rule (§12.4). |
| **INV-RUNG-02** | A state-sensitive slot refuses a subject without a `StateCheckpointRef` (`FCHEM-RUNG-STATE-REQUIRED`). |
| **INV-RUNG-03** | Any input with `in_domain = false` makes the consumer refuse (`FCHEM-RUNG-OUT-OF-DOMAIN`). An explicit exploratory flag runs it, and the result is NoClaim, discovery lane only (§27). |
| **INV-RUNG-04** | Refusals propagate as values; no silent default (§12.3). |
| **INV-RUNG-05** | Rank crosses scales only along declared monotone maps with other inputs fixed or bounded; otherwise SeedPrior. |
| **INV-RUNG-06** | Every rung kernel exposes `estimate_cost(slot, subject) -> Budget` and is refused when the estimate exceeds the remaining envelope (`FCHEM-RUNG-BUDGET`). |
| **G-RUNG-06** | Per-slot admission (§12.5). |
| **G-RUNG-09** | Slot-registry check in `xtask`: every rung output type maps to a `SlotSpec`; every consumer id resolves. |
| **G-RUNG-10** | Ladder cost honesty: no per-candidate cost for a worker-evaluated slot is published before a measured, batched worker round trip (cold, warm, cancel, replay) exists (DR-X3-07; BET-02). |

**Failure modes.** (1) A slot keyed by formulation only, so two cure states share a cache entry (caught by
INV-RUNG-02 and G-ID-01). (2) A provider writes a positive colour (impossible by type; caught by CGR-03). (3) A Rank
claim silently becomes a threshold verdict across a non-monotone map (INV-RUNG-05). (4) A rung is built for a
quantity no law reads (G-RUNG-09). (5) `ModelBracket` spread is quoted as an error bound (§12.3 rule).

**J-A and J-B.** J-A's decisive slots are continuum and composite: PCM mass fraction, h(T), k_eff, effusivity and the
cellular modulus. J-B's decisive slots are network statistics, w_sol as a migration source, migration D and the Tg
shift. The molecular lanes feed only named side slots of either journey.

## 13. SR0 identity: elements, formulas, molecular graphs, polymers, formulations
| Component | Crate (R1 row, phase) | What it claims | Colour / form | Typical refusal |
|---|---|---|---|---|
| Periodic table, atomic-weight intervals, isotopes | `fchem-elements` (1, M0) | sourced reference pack | reference data | element or isotope not in pack |
| Formula grammar → `ElementalMatrix` rows | `fchem-formula` (2, M0) | exact element counts, charge | exact (C0) | non-integer count; unbalanced brackets |
| Molecular graph, canonical identity | `fchem-molgraph` (3, M0) | `MoleculeId`, rings, valence, stereo state | identity | `FCHEM-IO-SMILES-{SYNTAX,VALENCE,STEREO-AMBIG}` |
| Interchange formats | `fchem-io` (4, M2) | BigSMILES, mol/SDF, CIF, XYZ/extXYZ, OPTIMADE | lossless or refused | `FCHEM-IO-BIGSMILES-DESC`, `FCHEM-IO-SDF-*` |
| Polymer specification | `fchem-polymer` (5; minimal records moved to M0) | `PolymerSpecId`, MWD artefact, architecture | identity; inherited measurement claim | MWD from moments only; Đ < 1 |
| Formulation, route, candidate | `fchem-formulation` (6, M0) | exact simplex, index, equivalents | exact or interval | f64 fractions that do not sum to 1 exactly |
| Content-addressed records | `fchem-registry` (7, M0) | `StructureRef`, `MaterialStateId` mapping | identity | hash collision on distinct content (Sev-0) |

**FACT.** fs-qty "does not claim periodic-table membership, chemical-formula parsing, or bracket-balance validation"
(`fs-qty/src/chemistry.rs:1-11`); `verify_conservation(A, N, z)` is an exact checked-`i128` proof of `A·N = 0` and
`zᵀ·N = 0` and nothing more (`chemistry.rs:885`). SR0 supplies table, parser and graph algebra; FrankenSim the proof.
**DESIGN (ADR-016 move).** `fchem-formulation` and `fchem-registry` depend on `fchem-polymer`, so a minimal
`fchem-polymer` (records only) moves from M1 to M0; the dependency-closed M0 count is 12 (meta §4; recorded in §44).

### 13.1 Elements and molar-mass enclosures
`fchem-elements` (L0, 1–3k LOC) loads sourced standard atomic weights, keeping published intervals as intervals (B6
row "r0-ciaaw-pack", X-Exact); isotopes are explicit labels. Molar mass is fs-ivl interval arithmetic over exact
counts, and `fchem-admit` mints `Verified{lo, hi}` from that model-free enclosure, the one thing `verified_from` admits
before any data (`fs-evidence/CONTRACT.md:447-466`; D-005). The pack's licence tier is a Stockroom decision (§33) [U].

### 13.2 Formula grammar
```
formula  := part ( "·" count? part )*            // "·" separates hydrate or adduct parts
part     := group+ charge?
group    := atom count? | "(" group+ ")" count? | "[" group+ "]" count?
atom     := ("[" mass_number "]")? Symbol        // isotope label explicit, e.g. [2]H
count    := positive integer                     // decimals refused: non-stoichiometric phases are not formulas
charge   := ("+" | "-") digits?
```

Outputs: `ElementalMatrix` columns with `i128` counts, a `ChargeVector` and `SpeciesId` labels in canonical order.
Polymers are balanced at functional-group level (NCO + OH → urethane), and Mn or DPn are never rounded into atom
counts (G-VV-CG0-01).

### 13.3 Molecular graph
- **Content.** Atoms (element, isotope, formal charge, explicit H count under a declared H convention), bonds (order),
  disconnected components, and an attachment-site marker type for repeat units.
- **Identity.** `MoleculeId = fchem:molecule:<hex64>`: BLAKE3 (`fs_blake3::ContentHash`) over a canonical encoding
  with sorted keys and a schema-version tag. All 32 bytes are kept; a short prefix is never a key (R1 §4.1).
  Hash equality must coincide with `is_isomorphic` on regular, strongly regular and symmetric graphs (G-VV-CG3-02)
  and be bitwise invariant over 1,000 atom permutations (G-VV-CG3-01).
- **Valence, rings, aromaticity.** Allowed valences are data; violations refuse (`FCHEM-IO-SMILES-VALENCE`), never
  repaired. Rings come from franken_networkx (`fnx-algorithms`, B7 §0.1). Aromaticity is a declared perception model
  whose id and version enter the identity domain.
- **Stereo and tautomers.** Each stereo element is tri-state: specified, unspecified-but-possible, not stereogenic.
  Undetermined state stays explicit and is never stripped (R1 §4.1; DR-X3-14). Tautomers are not canonicalized in v1;
  an explicit indeterminacy flag is carried, and InChI serves as an offline tautomer audit (B7 §0.1).
- **SMILES/SMARTS.** OpenSMILES-grammar read and write. The SMARTS subset is exactly the primitives used by admitted
  GC and force-field packs (OPEN-B7-SMARTS); unknown tokens refuse (`FCHEM-IO-SMARTS-UNSUPPORTED`).
- **TARGET.** Canonical SMILES, ring and SMARTS parity with RDKit on a ≥ 5,000-molecule offline fixture (B7
  G-B7-CHEM; BET-B7-1), RDKit never linked (CGO-02).

### 13.4 BigSMILES, polymers and formulations
- **BigSMILES** (a subset in `fchem-polymer`, created at M0; D-009, ADR-016.1, §44.3): stochastic objects `{…}` with descriptors `[$]`, `[<]`, `[>]`; omits 3-D,
  MWD, index and history by design (B7 §0.2), which come from `PolymerSpec` fields. Until the subset parser lands,
  `J0-network` builds `PolymerSpec` directly from repeat-unit graphs.
- **`PolymerSpec`.** Repeat units (molgraphs with attachment sites), architecture (linear, branched, star, network
  precursor with a functionality distribution), end groups, and an MWD artefact with its basis: number or weight
  basis, a parametric form (Flory–Schulz, Schulz–Zimm [U]) or a tabulated GPC trace with calibration basis. A
  distribution is never inferred from moments (INV-RUNG-07). Mw ≥ Mn > 0 and Đ ≥ 1 (G-VV-CG0-12).
- **Formulation.** `IngredientRef` (molecule, polymer spec, PCM subassembly, or opaque grade + spec revision; the lot
  is a separate receipt), `FormulationSpec` as an exact simplex per named basis and stage (G-VV-CG0-04: f64
  `[0.7, 0.2, 0.1]` sums to 0.9999999999999999 and is refused), `ProcessRoute` hashed separately, and
  `CandidateDesign = (FormulationId, ProcessRouteId)` (R1 §4.1).
- **Formulator-native kinds (IW-05).** OH number, NCO %, equivalent weight, isocyanate index, phr, water parts, PCM
  wt %, catalyst ppm. Conversions are exact or carry an interval; §15.1 gives the index arithmetic.

### 13.5 What SR0 may claim
| Output | Form | Colour | Condition |
|---|---|---|---|
| `MoleculeId`, `PolymerSpecId`, `FormulationId`, `ProcessRouteId` | identity | none (identity is not a property claim) | canonical encoding, full hash |
| Molar mass of a molecule or repeat unit | interval | `Verified{lo, hi}` via `fchem-admit` | every atomic weight from the sourced interval pack |
| Equivalent ratio, index | exact rational or interval | `Verified` for the arithmetic | inputs exact or with stated intervals; an `Unstated` input makes it NoClaim (weakest-wins) |
| Element and charge balance | certificate | G0 proof | `verify_conservation` returns `Ok` |
| Mn, Mw of a polymer | from the MWD artefact | inherits the supplier's or the measurement's claim | never derived from a name |

**INV-RUNG-07.** SR0 infers no property: no Tg, density or reactivity from a name or a graph. **INV-RUNG-08.**
Undetermined stereo or tautomer state is part of identity; a consumer that needs it refuses rather than guessing.
**G-RUNG-01** (B2 G-R0) bundles: graph → SMILES → graph round trip; G-VV-CG0-01, CG0-04, CG0-12, CG3-01, CG3-02.

**Failure modes.** Canonical ties broken by input order (CG3-02 planted defect); a silently kekulized aromatic
system changing identity; isotope labels dropped on export; MWD moments promoted to a distribution; water forgotten
as an isocyanate-reactive ingredient (it then reaches SR1b as a wrong index).

**J-A and J-B.** Identity only for both: J-A needs polyol, isocyanate, extender and PCM core/shell graphs plus the
PCM wt % simplex and the thermal-recharge history; J-B needs polyol class (ester, carbonate, ether, caprolactone),
isocyanate, crosslinker f ≥ 3, plasticizer and skin-oil simulant, with ordered exposure history (B7 §4.1–4.2).

## 14. SR1a group contribution and QSPR
| Item | Content | Claim ceiling | Source |
|---|---|---|---|
| Crate | `fchem-rung-gc` (L2, M1, 4–8k LOC) | — | R1 row 13 |
| Methods | van Krevelen/Bicerano-type Tg, molar volume and density, c_p, cohesive energy and δ (Fedors, Hoy, van Krevelen), Hansen δd/δp/δh, Joback for small molecules, Fox mixing | SeedPrior; Rank after G-RUNG-06 | B2 §5.1 [U methods] |
| Competitor | Homopolymer Tg QSPR on a pinned measured corpus | same | DR-X3-03/04; BET-07 |
| Licence | Method tables are licensed data packs (T-FACTS candidates), never code constants | — | ADR-005; OPEN-OWN-13 |
| Verification | Each card reproduces its source's published test-set statistics on the source's own set | L2 only | G-VV-CG2-06 |

### 14.1 Engine and method cards
The engine decomposes a repeat unit or molecule into the groups a method card defines (each group a SMARTS pattern
from the admitted subset). Coverage must be exact: every heavy atom belongs to exactly one declared group, or the
engine refuses with `FCHEM-RUNG-UNKNOWN-GROUP` and names the uncovered atoms (INV-RUNG-09). Sums run in canonical
species order (P9/P11: an unsorted f64 sum gave 29 distinct values over 200 permutations; G-VV-CG3-01).

| Method family (all model forms [U]) | Output | Notes |
|---|---|---|
| Molar glass-transition function (van Krevelen/Bicerano type): Tg = Y_g / M per repeat unit | `tg_gc(card)` | Its own descriptor key (INV-RUNG-10); never `tg_dsc_midpoint` |
| Molar volume and density (van Krevelen, Fedors) | ρ, V | competes with RadonPy `Computed-MD` ρ only as cross-code reference |
| Additive molar heat capacity | c_p | solid and liquid branches separately |
| Cohesive energy → δ (Fedors, Hoy, van Krevelen); Hansen components | δ, δd, δp, δh; Ra² = 4Δδd² + Δδp² + Δδh² | δ → χ ≈ V_s(Δδ)²/RT + 0.34 is a SeedPrior estimate [U] |
| Joback (small molecules) | T_b, T_c, ΔH_f | plasticizers, oligomers, PCM cores |
| Fox mixing: 1/Tg = Σ wᵢ/Tgᵢ | Tg of plasticized blend | GF-04: Tg 272.7 → 285.7 K when w drops 0.20 → 0.10 (B3) |

Fox is implemented here because no FrankenSim owner holds it. A water-only binary Gordon–Taylor function already
exists in fs-porous (`gordon_taylor_tg_k`, `fs-porous/src/kinetics.rs:901`; C075), so water plasticization of Tg is
evaluated by that worker owner, not duplicated (ADR-019).

**Method identity matters (C122, C124).** Tg varies by up to about 20 K across methods and about 41 K across
techniques for one thermoset. GC tables are fitted to pooled, often method-unstated Tg. A GC Tg therefore claims
only `tg_gc(card)`. It meets `tg_dsc_midpoint` anchors only through a registered transfer model with its own
uncertainty (INV-RUNG-10).

### 14.2 Licence handling of method tables
- **DESIGN.** Each method is a pack: group SMARTS, coefficients, the source's applicability statement and its
  published test-set statistics. Packs carry a licence tier (§33).
- **OPEN (OPEN-OWN-13; OPEN-RUNG-11).** Whether printed van Krevelen and Bicerano tables may be extracted under
  T-FACTS (facts only, ≤ 32 claims per source; the cap is policy [U]) is a counsel question. **Fail-closed default:**
  no scraped textbook table is bundled; users may load local packs; every transcription passes the two-source rule
  (G-VV-CGO-03). Joback table rights are [U] and take the same default.

### 14.3 The QSPR competitor (DR-X3-03, DR-X3-04; BET-07)
| Element | Setting |
|---|---|
| Corpus | PolyMetriX curated Tg, CC-BY-4.0 at dataset level, pinned to DOI 10.5281/zenodo.15210035 and file digest (DR-X2-13; ADJ_cod1 check 6: 7,367 labels; 123 PU, 660 polyester, 160 polycarbonate, 1 polyether rows by that classifier). Lineage audit before evidence use (R007). |
| Scope | Linear homopolymer Tg only. PolyMetriX's 123 PU entries are all linear (meta §7); linear repeat units never inform networks. |
| Learner (**DESIGN**) | One fully specified model: ridge regression over the same group counts the GC cards use plus a small fixed descriptor set, solved in closed form with `fsci-linalg`. No frankentorch, no hyperparameter search on the test slice. |
| Split | Preregistered source- and scaffold-grouped blind split; QSPR vs GC vs R∅ (NULL-0 class median) on the same slice, with calibration and refusal coverage reported. |
| Leakage hazard | Four of PolyMetriX's nine sources derive from the Bicerano handbook (C133). A Bicerano-type GC card scored on those rows is partly scored on its own training data. **DESIGN:** score only clusters outside Bicerano lineage, and report the lineage split. |
| Computed rows | Open Polymer Challenge labels are MD-derived; scoring against them is cross-code agreement, not experiment (C136). RadonPy PI1070 (code BSD-3; file-level grant not established [U]) has no Tg column and supplies ρ and c_p as `Computed-MD` references only (DR-X2-14). |

### 14.4 What SR1a may claim
`Estimated` with an `EstimatedDeclaration`, SeedPrior by default; Rank within a named family after G-RUNG-06, beside
R∅ in every output; at most ER-E1 "benchmark-scored" on a preregistered blind set (C121). Never AbsoluteThreshold.

| ID | Rule |
|---|---|
| **INV-RUNG-09** | Full group coverage or refusal; method tables are packs, never code constants. |
| **INV-RUNG-10** | GC or QSPR Tg is keyed to its own descriptor and never pooled with method-keyed measured Tg without a registered transfer model. |
| **G-RUNG-02** | G-VV-CG2-06 per card; G-VV-CG3-07 mixing-rule limits (pure endpoint, χ = 0 → ideal); lineage-clean blind slice for any Rank claim. |
| **KILL-RUNG-03** | BET-07 fails: QSPR does not beat GC → drop QSPR; GC does not beat R∅ → GC capped at Rank (BET-07) and, unadmitted, stays SeedPrior in that family. |

**Failure modes.** Partial group coverage silently summed; coefficients mistyped in transcription; method-pooled Tg
used as a DSC anchor; a homopolymer result quoted for a crosslinked network; a leakage-inflated benchmark.

**J-A.** Matrix Tg locates the slow-recovery window near use temperature [U]; PCM–matrix δ mismatch is a Rank signal
for leakage risk. **J-B.** Both Tg values of a two-phase soft-feel film matter (−39 °C and 57 °C for the one
characterised film, E087/C066); plasticizer and oligomer δ mismatch gives the migration driving force; Fox gives the
Tg drift with plasticizer loss.

## 15. SR1b network statistics
| Item | Content | Source |
|---|---|---|
| Crate | `fchem-rung-network` (L2, 6–12k LOC). **ADR-016.3:** a minimal version (gel point, ideal recursion, plateau bracket) at M1 for `J0-network`'s network stage (its stoichiometry stage runs at M0); full scope (kMC, scission, Tg(p)) at M2, subject to the month-3 data branch | R1 row 14; D-002; D-003 |
| Inputs | Formulation equivalents, functionality distributions, index (with water), declared conversion p | §15.1 |
| Outputs | p_c, w_sol, ν_e, M_c, dangling fraction, G_N bracket, p_s*, Tg(p) | keys `sol_fraction`, `crosslink_density_effective` (R1 §4.2) |
| Bracket | Ideal Macosko–Miller recursion against integer-count kinetic MC | B2 O4; INV-RUNG-11 |
| Ceiling | Rank (beside R∅ and Null-R) | meta §1.3 |
| Bet | BET-01: middle-out has value | meta §5 |

### 15.1 Inputs from the formulation
Standard PU arithmetic [U, standard practice], computed exactly or in intervals by `fchem-formulation`:
- EW = 56,100 / OH# (g/eq, OH# in mg KOH/g); EW = 4,202 / NCO %; water takes two NCO, EW(water) = 9.01 g/eq.
- Isocyanate index = 100 × Σ NCO equivalents / Σ (OH + NH + water) equivalents.
- Functionality as a distribution (number and weight averages), from `PolymerSpec` or the supplier spec.
- Conversion p is a **declared input** with an interval, measured where available. No cure-kinetics prediction is
  made, because cure laws are kinetics algebra (ADR-010) that fs-thermochem cannot express today (§19; OPEN-RUNG-10).

### 15.2 Models (model forms [U])
- **Flory–Stockmayer gel point.** For A_f + B_g step growth with stoichiometric ratio r = N_A/N_B ≤ 1, gelation
  occurs at p_A,c = 1 / √(r (f_w − 1)(g_w − 1)), with **weight-average** functionalities. Using number averages is
  the planted defect of G-VV-CG0-11. The arithmetic is exact rational where inputs are (C0), and the root carries an
  interval enclosure. The colour is still `Estimated`: the gel point is a model output, not an enclosure of a
  measured quantity (D-005).
- **Macosko–Miller recursion.** For each group type, P(F_out) is the probability that a path leaving that group is
  finite. For A_f + B_g: P(F_A^out) = p_A·P(F_B^out)^(g−1) + (1 − p_A) and P(F_B^out) = p_B·P(F_A^out)^(f−1) +
  (1 − p_B), with p_B = r·p_A; distributions of f and g sum over weight fractions. Then
  w_sol = Σᵢ wᵢ·P(F_out)^(fᵢ), and ν_e counts junctions with ≥ 3 paths to infinity. Roots are solved with
  `fs_math::det` and enclosed with fs-ivl (C1).
- **Scission extension.** ν_e(p_s) and w_sol(p_s) under random scission of a declared bond class, and the critical
  p_s* at which the network disappears (reverse gel point). Strand molar mass M_c = ρ / ν_e.
- **Plateau-modulus bracket.** Affine G = ν_e·R·T; phantom G = (1 − 2/f)·ν_e·R·T. E = 3G holds only under an
  incompressible, isotropic, elastic idealization; it is not a conversion for a dissipative film measured at another
  frequency (ADJ_cod1 check 4). Fixture GF-05 (corrected to νRT, DR-X4-12): G = 1 MPa at 300 K needs
  ν = 400.9 mol/m³.
- **Tg(p).** DiBenedetto: (Tg − Tg0)/(Tg∞ − Tg0) = λp / (1 − (1 − λ)p). Tg0, Tg∞ and λ are slot parameters, SeedPrior
  unless measured in the family.
- **Integer-count kinetic MC.** The non-ideal bracket. Model-form variants: unequal OH reactivity, cyclization,
  allophanate, biuret and urea side reactions, water–isocyanate reaction [U]. Counter-based RNG, so results are C1
  per seed and C3 as an ensemble; ≥ 3 seeds; mass audit in integer counts (G-VV-CG0-02). Cost is about seconds per
  10⁶ monomers (B2 estimate). An ideal kMC and the ideal recursion share their physical assumptions, so their
  agreement is an L2 check only. Only the varied-assumption kMC runs measure model-form discrepancy (ADJ_cod1 §2).

### 15.3 The plateau premise
Network theory gives a modulus only on the rubbery plateau. **FACT:** the one characterised soft-feel film has an
upper Tg of 57 °C (E087), so at 32–37 °C its modulus is governed by the glass transition, and plateau theory does
not apply to that system (C108, C109). **DESIGN (INV-RUNG-11):** SR1b emits a G_N bracket only when a method-keyed
measured Tg band for the family lies below the use-temperature band by a declared margin; otherwise it refuses with
`FCHEM-RUNG-PLATEAU-PREMISE` and names the Tg measurement that would decide it. In the transition regime, the slot is
filled by a Tg-shift model (water or migrant plasticization) through `TemperatureShift`.

Within one model, bulk softening to a 0.1 MPa shear threshold needs ν_e to fall about 6–29× (affine) or 2–10×
(phantom, f = 3), up to about 1.5 decades (C108, audited). Across declared modulus modes and thresholds the
sensitivity range is 1.41–41.84× (ADJ_cod1 check 4). These are sensitivity cases, not measured scission amounts, and
they support no ordering of surface versus bulk tack mechanisms (DR-X3-13).

### 15.4 BET-01 and the K1 test (KILL-RUNG-01)
| Element | Setting | Source |
|---|---|---|
| Cohort | ≥ 8 crosslinked-PU formulations varying index, polyol Mn and crosslinker f, with method-keyed DSC Tg and DMA plateau. "≥ 8" is a search target, not a sufficiency rule | D-004; BET-05 |
| Data status | No MVC names such a series (X-R1-10). Month-2 search; month-3 branch (D-003); OPEN-OWN-06 (lab) | DR-X2-04 |
| Comparators | R∅ (family nearest neighbour), NULL-0/1/2 and Null-R, given the same permitted observations | DR-X3-01; DR-X2-08 |
| Freeze | Cohort, paired loss, material effect, ties, censoring, lot/source clusters and power analysis sealed before scoring | DR-X3-11 |
| Statistic | Paired concordance on identical pairs; Kendall τ per arm; exact permutation tail | ADJ_cod1 check 5 |
| Power arithmetic | Null SD of τ is √(2(2n+5)/(9n(n−1))) = 0.2887 at n = 8 (0.1622 at n = 20). One-sided 5% against zero needs τ̂ ≳ 0.47 (normal) or ≥ 0.571 (exact, tail 0.031). Beating a fixed comparator at 0.30 needs τ̂ > 0.775 | D-004; ADJ_cod1 |
| Reading | n = 8 is a pilot scope. A powered miss is `MeasuredMiss` for that slot use. No eligible series by month 6 is `UnmeasuredKilled` (E036), recorded separately | D-004 |
| If killed | SR1b stays SeedPrior/Rank tooling; no predictive claim; no further rung investment. The architecture is unchanged | BET-01 (meta BET-1) |

| ID | Rule |
|---|---|
| **INV-RUNG-11** | Network outputs are a `ModelBracket` (ideal, kMC); permission ≤ Rank; plateau premise checked or refused. |
| **G-RUNG-03** | B2 G-R1 (network part): G-VV-CG0-11 (exact gel point; w_sol ∈ [0, 1], = 1 below p_c, continuous at p_c; ν_e ≥ 0; recursion within the kMC CI); CG0-02 for kMC; CG5-05 seeds. |
| **KILL-RUNG-01** | The K1 test above, at month 9 (data) or month 6 (no data, E036). |
| **KILL-RUNG-08** | If every J-B candidate family fails the plateau premise, the SR1b G_N slot is withdrawn for J-B and only the Tg-shift path remains; w_sol and p_s* stay. |
| **OPEN-RUNG-03** | Size of non-ideal corrections for PU (B2 O4). Default: report the bracket; permission never above Rank. |
| **OPEN-RUNG-10** | Source of conversion p. Default: declared input with interval; no cure-kinetics prediction. |

**Failure modes.** Number-average functionality; water omitted from the index; p assumed to be 1; plateau theory
applied in the transition region; bracket spread read as error; scission-to-tack inference without a probe endpoint.

**J-A.** The matrix plateau modulus feeds the SR2 cellular slot as SeedPrior. **J-B (decisive).** E_rubbery where the
plateau premise holds; w_sol as the endogenous migration source; ν_e(p_s), w_sol(p_s) and p_s* under declared
scission for the aging chamber; Tg(p). Outputs are Rank and SeedPrior, and they feed mechanism discrimination
without fixing its order.

## 16. SR2 mesoscale, cellular and composite
| Module | Model | Where it runs | Ceiling | Gate |
|---|---|---|---|---|
| (a) Cellular solid | Gibson–Ashby-type scaling on the matrix complex modulus [U] | `fchem-rung-meso` closed form (screen); `fchem-laws` adapter in protocol runs | SeedPrior; AnchoredDelta in family | G-VV-CG3-08 endpoint or refuse |
| (b) Composite k, effusivity | Hashin–Shtrikman and Maxwell–Eucken bounds; e = √(kρc_p); contact temperature | `fchem-rung-meso` | `Estimated` bounds | G-RUNG-04 |
| (c) PCM calorics handoff | PCM mass fraction + measured h(T) chart → `PcmComposite` | worker | `Estimated` | G-VV-CG2-02 |
| (d) Film migration | 1-D Fick with partition and surface reservoir | `fchem-rung-meso` (UA-23 fallback) | Rank / SeedPrior; surface-tack verdict Indeterminate | G-VV-CG1-01 |
| (e) Tack screen | G′(1 Hz, T_skin) against the Dahlquist line | derived predicate over worker `visco` + `TemperatureShift` | covariate; "Rank screen, unvalidated" view | D-006 |
| (f) 3-D conduction fallback | fs-conduction steady solve on a tet RVE | worker consumer | `Estimated` | §16.6 conditions |

`fchem-rung-meso` (L3 in R1, 6–12k LOC, M2) holds pure, Cx-free kernels. Every evaluation of an fs-material law
happens in the worker (DR-X3-07, DR-X3-14).

### 16.1 Cellular solids
- **Model [U].** Open cell: E*/E_s ≈ C₁(ρ*/ρ_s)², C₁ ≈ 1. Closed cell adds a face-stretching term weighted by the
  solid fraction in faces φ. The matrix complex modulus E_s*(ω, T) is carried through by the correspondence
  principle, an assumption attached to every claim (B2 R2(a)).
- **Endpoint or refuse (INV-RUNG-12; G-VV-CG3-08).** The closed-cell form with C = 1 evaluated at ρ*/ρ_s = 1 gives
  0.75 at φ = 0.5 and 0.84 at φ = 0.8 instead of recovering the solid (B6 P8). A cellular card must recover the
  solid at ρ*/ρ_s = 1 and the gas at 0, or declare ρ_max < 1 in its `ValidityDomain` and refuse beyond it
  (`FCHEM-RUNG-ENDPOINT`).
- **Calibration.** Prefactors and exponents vary with cell-wall fraction and anisotropy (E039 [U]), so the rung is
  a calibrated interpolator: SeedPrior, or AnchoredDelta within a measured family. Rank across different densities
  drops to SeedPrior under INV-RUNG-05. Pneumatic (air-flow) contributions are excluded (OPEN-RUNG-06).

### 16.2 Composite conductivity, effusivity and contact
- **Bounds [U].** For an isotropic two-phase composite with k₁ < k₂, the Hashin–Shtrikman lower bound is
  k₁ + φ₂ / (1/(k₂ − k₁) + φ₁/(3k₁)), and the upper bound swaps the roles. Maxwell–Eucken equals the lower bound when
  the continuous phase is the less conductive one. The worker's `PreparedPcmConductivity` offers only parallel and
  series layers, "not a universal foam or isotropic-composite mixing rule" (fs-material contracts part-04:1857-1900),
  so HS bounds are new SR2 closed forms and the worker layers serve as the outer (Wiener) bounds.
- **Foam conductivity.** Gas + solid + radiation; radiation is about 10% of k_eff at an extinction coefficient near
  2,000 m⁻¹ [U] and is absent from conduction-only models (C111).
- **Contact.** e = √(kρc_p); ideal semi-infinite T_c = (e_s T_s + e_f T_f)/(e_s + e_f). Sensitivity cases (B2,
  DR-X3-15), not predictions: unfilled foam e_f = 51.2, T_c = 33.6 °C; 30 wt % PCM over 4 K, e_f = 170, 32.8 °C;
  k × 5, e_f = 380, 31.6 °C. k_eff is co-decisive with PCM loading.
- **Scale separation (C111, C112).** Penetration depth 0.5–0.8 mm at 1 s, 1.6–2.6 mm at 10 s, versus cells of about
  0.2–1 mm [U]: a homogenized ~1 s contact claim needs a measured transient; ≥ 10 s absorption is better supported.

### 16.3 PCM composite calorics handoff
SR2 emits three slot values: PCM mass fraction (exact, from the formulation), a reference to a measured PCM h(T)
chart (keys `latent_heat_fusion`, `melting_onset_temperature`, axes `scan_rate`, `cycle_index`, `capsule_state`), and
the matrix branch. The worker's `PcmComposite` then holds fixed constituent masses, local thermal equilibrium,
additive enthalpy and specific volume, no heat of mixing and one melting constituent (part-04:1857-1900). Latent
capacity is a capacity limit, m_PCM × L (C077): a 1 cm layer at 50 kg/m³ with 30 wt % PCM and L = 200 kJ/kg holds
30 kJ/m², or 300–600 s at a stipulated 50–100 W/m² (DR-X3-15).

**Gap.** `PcmComposite` takes an `EquilibriumEnthalpyPhaseCurve` and has no slot for an internal variable, so
supercooling needs a new composite variant (C082) — the `fchem-laws` crystal composite (§20). Until it exists, a
claim that depends on recharge after cooling below the crystallization onset is refused
(`FCHEM-PROT-SUPERCOOL-UNMODELLED`). Capsule damage enters only if C083 is confirmed.

### 16.4 Film migration fallback (UA-23)
- **Model.** 1-D Fickian transport through the film with partition coefficients K at the interfaces and a surface
  reservoir. D(T) comes from measurement, a free-volume model (Vrentas–Duda type [U], parameters SeedPrior), or SR3
  W3 at elevated temperature (SeedPrior). The source is SR1b w_sol(p, p_s); the driving force uses SR1a δ/χ (Rank).
- **Outputs.** Surface accumulation per area and a surface-layer existence flag. Never a tack verdict: a liquid or
  extractables flag is diagnostic, with accessibility and detectability still relevant (DR-X3-13).
- **Owner.** FrankenSim has no solid-film species-diffusion owner with partitioning (X-B2-3; MR46 at [F]). fs-thermal
  does have a scalar diffusion operator for species with a source term (C073). **OPEN-RUNG-09.** Can the worker's
  operator express a partition jump and a surface reservoir? **Default:** R1's choice, a local `fchem-rung-meso`
  kernel with a graduation bead (UA-23). If the worker operator suffices, transport moves there and only the
  partition and reservoir stay local.

### 16.5 The Dahlquist tack screen (Rank only)
- **FACT (C069).** The Dahlquist line is a shear criterion: G′ < 0.1 MPa near 1 Hz; Dahlquist's 0.3 MPa is a tensile
  modulus. The fs-material film law takes Young's modulus with an authored Poisson ratio admitted only for
  −1 < ν < 0.5 (`coating.rs`), so the screen compares E′ with 2(1 + ν) × 0.1 MPa and records ν as an assumption.
- **FACT (C070).** Whether perceived skin tack follows a modulus threshold is untested; one study found no good
  correlation between instrument and subject haptics.
- **DESIGN (INV-RUNG-13; D-006).** The screen value is a covariate on every tack-relevant verdict and may appear in
  a view labelled "Rank screen, unvalidated". It never removes a candidate and never accepts one. Acceptance needs the
  probe-tack endpoint keys (`probe_tack_max_stress`, `probe_tack_work`; DR-X4-7). Transfer to tack is BET-10.

### 16.6 When the 3-D fs-conduction fallback is used
Analytic bounds come first (meta §2, R010 deferred). The fallback runs only when (1) the HS or Wiener bounds straddle
the requirement threshold, (2) cell and strut statistics exist (matdb has none, C098), and (3) the mesh fits:
fs-conduction's assembled CSR route caps near 5×10⁷ nodes (about 373³) in 16 GiB (C110). It is a worker consumer of fs-conduction (steady conduction on tet complexes, L3, Tier B), not a new solver
(register, settled table). **Not available:** two-scale voxel homogenization (about 1 GiB and minutes, C110) needs a
voxel conduction operator that does not exist (C098); a capsule-resolved RVE fits only up to about 2 mm, and only
with a matrix-free operator (C110, C112); explicit microstructure contact transients do not fit (C110).

| ID | Rule |
|---|---|
| **INV-RUNG-12** | Cellular cards recover both endpoints or declare ρ_max and refuse beyond it. |
| **INV-RUNG-13** | The tack screen never discards or accepts. |
| **G-RUNG-04** | B2 G-R2: composite enthalpy closure (reuse `PcmComposite` checks); contact temperature against the analytic semi-infinite solution; HS brackets Maxwell–Eucken; G-VV-CG3-08; CG0-10 viscoelastic causality; CG3-05 TTS identities. |
| **KILL-RUNG-06** | If no cellular card can be domained usefully for the J-A family (ρ_max below the product density range), foam modulus from scaling is refused and J-A uses measured foam data only. |
| **OPEN-RUNG-06** | Pneumatic foam contribution. Default: excluded; low-airflow foams out of domain. |
| **OPEN-RUNG-09** | Film-migration transport owner. Default: local kernel (UA-23). |

**Failure modes.** The closed-cell endpoint defect; a homogenized 1 s contact claim without a measured transient;
PCM loading omitted from effusivity (C111 audit); a screen used as acceptance; a migration flag read as tack.

**J-A (decisive).** Touch contact temperature and its sensitivity to k_eff and PCM loading; buffering minutes;
foam modulus versus density; leakage risk as Rank. `J0-touch` scores the contact transient and the latent capacity
separately (OPEN-OWN-05). **J-B (decisive).** Surface accumulation and its flag; the screen as covariate; the bulk
versus surface branch as a mechanism-discrimination input (§9), with no prior ordering.

## 17. SR3 classical MD (campaign lane)
| Item | Content | Source |
|---|---|---|
| Crate | `fchem-rung-md` (L3, 15–30k LOC TARGET, Cx-free). **ADR-016.8:** the pilot-scope engine (united atom, no Coulomb, NVT/NPT) for BET-09 runs in M1 as the off-graph probe `probes/w7-md-pilot/`, which nothing depends on and which expires at the month-12 K2 decision (folded into the crate or frozen); the crate is created at M3 (§44.3) | R1 row 16; meta §4 |
| Default-path role | None beyond the W7 pilot under RULE 1.1 | D-001; C114, C115 |
| First admissible slots | W3 (D above Tg), then W1 where GC lacks groups; W2 a ≤ 2-pair advisory pilot | DR-X3-08 |
| Never | W4–W6; absolute MD Tg; any parameter set without a licence admission | §12.2; INV-RUNG-14, -15 |
| Gates | G-RUNG-05 (verification), G-RUNG-06 (admission), G-RUNG-07 (W7 pilot), KILL-RUNG-02 | §17.7 |

### 17.1 Engine design
| Module | Design | Verification |
|---|---|---|
| System and topology | OpenMM-style split of System (topology, forces), Integrator and State (B7 §2.2). Typed particles; harmonic bonds and angles; Fourier and Ryckaert–Bellemans torsions; exclusions; 1-4 scaling as data (0.5/0.5 OPLS-style, 0.5/0.8333 OpenFF-style per B7) | G-VV-CG3-03 rigid motion; CG3-04 units |
| FF typing | SMIRNOFF-style direct SMARTS perception over the admitted subset; Class I all-atom and TraPPE-UA functional forms (B7 §2.3). Typing output is part of the run identity | offline OpenFF/OpenMM fixture (CGO-02) |
| Network builder | Realizes an SR1b `NetworkModel` in 3-D: integer-count kMC topology, embedding, then bond formation by a distance criterion in an annealed melt [U practice]. The built cell's w_sol and ν_e must fall inside the kMC CI of the model it realizes. Build cost is charged (C101 excludes it) | cross-rung consistency check |
| Integrators | Velocity Verlet; SHAKE/RATTLE for X–H bonds at 2 fs [U] | CG1-05: energy-error ratio under dt halving in [3.6, 4.4] |
| Thermostats, barostats | Bussi CSVR and Langevin; Monte Carlo barostat, stochastic cell rescaling [U], Parrinello–Rahman (B7) | NVE drift bound per ns (B2 G-R3) |
| Neighbour lists | Cell-linked Verlet lists with skin, **parallel build from day one**: the serial build was 80–88% of wall time at 64 threads (X-B2-1) and 36% at 8 threads (C099) | CG3-09 convergence relations |
| Long range | SPME through `fsci-fft` for every polar system; the oracle is direct Ewald, **not** through fsci-fft (CG2-03: ≤ 1e-8 relative). Reaction field only as a declared model-form variant, with its discrepancy against SPME measured on the same system, and never mixed within one paired contrast. UA nonpolar systems: no Coulomb; LJ tail convention declared (CG3-09, P5) | CG2-03, CG2-04 |
| Precision | **DESIGN:** mixed-precision kernel first (f32 storage of positions and forces in local frames, f64 accumulation of energy and virial), with an f64 reference path for oracles. GROMACS's default build is mixed precision, and part of naive Rust's gap to it is precision and cutoff (C100, C115). f32-only Metal kernels are not a blocker in themselves; the missing pair-force kernel is (C097) | parity on both paths |
| Checkpoint and budget | `&mut dyn Checkpoint` and `KernelBudget { wall, steps, bytes }` supplied by `fchem-runtime` (B1 I-2; INV-SUB-04). The checkpoint holds positions, velocities, box, RNG counters, thermostat and barostat state, neighbour-list epoch and integrator history | CG4-02 bitwise resume; planted: omit thermostat RNG state |
| Analysis | Block-averaged density; CED → δ; MSD → D with a declared Yeh–Hummer finite-size convention (P6: 10.2–24.9% of D, B6) and a Fickian-regime detector (log-log MSD slope near 1, else `FCHEM-RUNG-NON-FICKIAN`; Bujok's slopes were "significantly lower than 1", C104); Tg_MD(q, protocol) by bilinear fit | CG3-09; CG5-05 |

```rust
pub struct MdSystem { pub particles: Vec<Particle>, pub bonded: BondedTerms, pub exclusions: ExclusionPolicy,
                      pub nonbonded: NonbondedSpec,       // LJ 12-6, combining rule, cutoff, tail or switch
                      pub electrostatics: Electrostatics, // None | Spme { alpha, grid, order } | ReactionField { eps }
                      pub constraints: Vec<Constraint>,   // X–H, with tolerance
                      pub ff: ForceFieldRef,              // pack id + licence-tier receipt; dev fixtures flagged
                      pub convention: ConventionVector }  // cutoff, tail, thermostat, barostat, tolerances, units
pub enum MdStage { Minimize { .. }, Nvt { .. }, Npt { .. }, Quench { rate_k_per_ns: f64, .. }, Production { .. } }
pub fn estimate_cost(sys: &MdSystem, proto: &MdProtocol, host: &HostProfile) -> Budget;   // before every run
pub fn run(sys: &MdSystem, proto: &MdProtocol, ck: &mut dyn Checkpoint, budget: KernelBudget,
           resume: Option<MdCheckpoint>) -> Result<MdOutcome, MdRefusal>;            // partial ⇒ NoClaim
```

**Determinism (§21.4).** Trajectories C2 (fixed worker count); ensembles C3 (≥ 3 seeds, G-VV-CG5-05); TARGET C1 by
month 12 via a thread-count-independent decomposition (BET-18). Claim class `LongHorizonMeanLoad`.

### 17.2 Parameter licensing (posture per B7; licence terms not re-verified here [U])
| Parameter source | Posture | Source |
|---|---|---|
| TraPPE (UA alkanes) | **Dev-only test fixtures** for the W7 pilot; not a pack; not shipped. The home page states no parameter licence | D-012; OPEN-OWN-13 |
| OpenFF Sage (SMIRNOFF) | CC-BY-4.0 per B7: the shippable alternative. Suitability for n-alkane PCM liquids [U] | D-012; BET-B7-2 |
| GAFF/GAFF2 (`gaff2.dat`) | GPL-2.0+ per B7 [U]: never bundled; isolated offline CLI oracle only | B7 §2.3 |
| OPLS-AA literature tables | Licence posture [U]: not shipped until counsel answers; OPLS3e/OPLS4 proprietary, rejected | B7 §2.3 |
| COMPASS, ReaxFF | Rejected (proprietary; non-transferable and slow per B7 [U]) | B7 §2.3; KILL-B7-1 |
| MARTINI 3 | Apache-2.0 per B7: reserved for SRM-CG | §18 |
| Partial charges | Without QM: library charges or QEq-style graph charges, capped at SeedPrior with discrepancy `+∞` until benchmarked offline against RESP/AM1-BCC fixtures | B2 O2; OPEN-B7-CHG |

### 17.3 The W7 density and timing pilot (BET-09; G-RUNG-07)
- **Scope.** One PCM-relevant n-alkane liquid with an admitted reference value; united atom, no Coulomb, NVT then
  NPT, a few ns (B5's gate case is a 2,000-atom box). One RULE 1.1 run, retries charged (D-001): 1.4/6.3/14 ns of a
  ~10k-site UA liquid at the planning figures.
- **Pass (TARGET).** Density within a band declared before the run from the reference's stated uncertainty, no wider
  than KILL-B5-03's ≤ 10% density arm (moved to B6, DR-X2-05); the receipt also gives the first in-repo timing on
  sanctioned hardware (DR-X3-18).
- **Does not show** a product PCM result, a melting curve (150 ns needs 11–110 runs) or polymer capability (DR-X3-08).
  Agreement with TraPPE's own simulations is verification (CG2-05); with experiment, validation (MVC, §34).
- **Fail.** KILL-RUNG-04: SR3 stays a gated campaign lane with no slot admitted (ADR-015; K2; C116); no SR3 build
  beyond pilot scope at M3.

### 17.4 The D-001 arithmetic
B2's 4.4/20/44 ns/day (projected naive-parallel / gate target / stretch) are for 30k atoms on a 32-core box, a box
that uses four times RULE 1.1's core cap. Scaled linearly (optimistically) to 8 cores they become 1.1/5/11 ns/day.

| Workload | Simulated time | 32-core box-days | Per one-hour 8-core run | One-hour runs needed | Fits one run |
|---|---|---|---|---|---|
| 30k-atom all-atom | — | — | 0.046 / 0.21 / 0.46 ns | — | — |
| W1 | 45 ns | 1.0–10 | — | 98–980 | no |
| W2 (stepwise) | 300 ns | 6.8–68 | — | 650–6,500 | no |
| W3 | 300 ns | 6.8–68 | — | 650–6,500 | no |
| W1 + W2 + W3 | 645 ns | 14.7–147 | — | about 1,400–14,000 | no |
| W7, ~10k UA sites | a few ns | < 1 | 1.4 / 6.3 / 14 ns | 1 | **yes** |
| W7 melting (B2 scope) | 150 ns | < 1 | — | 11–110 | no |

Cross-check from C100 (DERIVATION, 30k atoms at 2 fs): one run buys 1.1–1.7×10⁹ atom-steps naive (0.07–0.11 ns) and
1.1–4.0×10¹⁰ GROMACS-class (0.73–2.7 ns; audit-corrected band); naive Rust is 1.3–1.6× slower per core than LAMMPS's
CHARMM path and about 4–8× slower than GROMACS-class. **Narrow exception (DERIVATION, linear in N, [U]):** a ~3k-atom
plasticizer liquid runs ~10× faster per step, so one 5 ns W1 CED replica might fit one run at the 8-core target.

### 17.5 What MD could feed if campaigns are approved
| Slot | MD product | Ceiling | Cheaper null it must beat | Limits |
|---|---|---|---|---|
| `tg_md_descriptor` | Tg_MD(q, protocol) from a single fast quench (3 ns at 100 K/ns on 10k atoms: 1.5–3×10¹⁰ atom-steps, fits only at GROMACS-class, C101) | AnchoredDelta, advisory until powered | SR1a Tg_GC in family | Cooling is 10.5–11.8 decades faster than DSC (C102); universal-WLF offsets of 78–107 K are a bounding scenario, and Odegard et al. report accurate thermoset Tg without correction (C102). Graduates to a within-family estimator only at residual SD ≤ 10 K (C102; OPEN-RUNG-12) |
| SR2 migration diffusivity | D(T) of plasticizer or oligomer at T ≫ Tg (W3) | Rank; SeedPrior for extrapolation | free-volume SeedPrior; measured nearest neighbour | 1 nm² Fickian MSD needs 1.7 ns at D = 10⁻¹⁰, 167 ns at 10⁻¹², 17 µs at 10⁻¹⁴ m²/s (C103). Service-temperature D does not fit: at the one anchored D (DBP in PVC) the shortfall is about 1,750–7,640× at GROMACS-class (C103, C104) |
| SR1a ρ, δ; SR2 χ | W1 density, CED | Rank where GC lacks groups | GC density and δ | Cross-code agreement with RadonPy is not experiment (C136; CG2-08) |

### 17.6 Per-slot admission for SR3
An SR3 slot opens only after: G-RUNG-05 (B2 G-R3; G-VV-CG1-05, CG2-03, CG2-04, CG2-05, CG3-03, CG3-09, CG4-02,
CG5-05; and B7's TARGET of single-point energy and force parity with an OpenMM MIT CPU fixture below 1e-6
relative); KILL-RUNG-02 passed; and G-RUNG-06 on that slot against the null in §17.5. Polar slots additionally need
OPEN-RUNG-02 resolved, or they stay SeedPrior (KILL-RUNG-07).

### 17.7 What changes under the owner's rulings (OPEN-OWN-02, OPEN-OWN-04)
| Ruling | Effect on SR3 |
|---|---|
| **Default** (RULE 1.1 per run; chains not approved; middle-out) | Only the W7 pilot runs. SR3 is a gated campaign lane with zero default-path consumers. M3 scope is built only if BET-09 and KILL-RUNG-02 pass |
| **OPEN-OWN-02 = chains approved** within a written campaign envelope | W3, then W1, become schedulable. Each run stays ≤ 1 h, 8 cores, 16 GiB; a chain is one trajectory only if every resume is bitwise (CG4-02); `fchem-runtime` enforces the campaign total and charges retries. Scale: stepwise Tg needs 8–74 runs per replica at GROMACS-class, a Bujok-type diffusion study ≥ 234 (C113); W1 + W2 + W3 at the 8-core target is about 3,100 runs per candidate (DERIVATION; about 11 candidates per fully used 32-core box-year at 20 ns/day, DR-X3-08). Authority is unchanged: G-RUNG-06 still decides each slot |
| **OPEN-OWN-04 = reading (i), atoms first** | SR3 moves onto the critical path. Prerequisites: OPEN-OWN-02 approved, the mixed-precision kernel, BET-09 and KILL-RUNG-02 passed. J-B's migration slot then takes W3 D as a scheduled input, and the critical path grows by the SR3 build. W4–W6 stay refused under any ruling: the gap is physical, not a policy |
| **(i) with chains refused** | The plan reports that atoms-first cannot deliver a flagship quantity within RULE 1.1 (C115) and returns the question to the owner |

**KILL-RUNG-02 (B2 K2, restated per 8-core run; D-001).** At month 12, if measured 30k-atom all-atom throughput is
below 0.10 ns per one-hour 8-core run (B2's < 10 ns/day kill on 32 cores, divided by four), MD is frozen to
united-atom PCM and alkyl tasks, with no all-atom polymer MD. Between 0.10 and 0.21 ns per run (the 20 ns/day gate
target), the owner decides which workloads fit a resource allocation (DR-X3-08).

**BET-14 (the bottom-up bet), as it applies here.** Under the default envelope, every SR3 slot except W7 (and the
narrow W1 exception) needs campaigns. The molecular slot most likely to pass admission by M4 without OPEN-OWN-02 is
SRM-QM's within-family relative barrier, because one tight-binding pathway fits one run (C105; §18.1).

| ID | Rule |
|---|---|
| **INV-RUNG-14** | Absolute MD Tg is NoClaim; Tg_MD(q, protocol) is its own key and is never pooled with DSC or DMA Tg. |
| **INV-RUNG-15** | No force-field, QM or MLIP parameter set or weight file runs on a shipped path without a `fchem-packs` licence admission; dev-only fixtures produce verification receipts only (`FCHEM-RUNG-LICENCE`). |
| **G-RUNG-05** | SR3 verification battery (§17.6). |
| **G-RUNG-07** | W7 pilot (§17.3). |
| **KILL-RUNG-02** | Above. |
| **KILL-RUNG-04** | BET-09 fails → SR3 stays at pilot scope; no M3 build. |
| **KILL-RUNG-07** | KILL-B7-2 restated: QM-free charges fail W3 rank parity on ≥ 8 pairs → polar all-atom MD frozen; nonpolar UA only. |
| **OPEN-RUNG-01** | W7 parameter source. Default: TraPPE dev-only fixtures; OpenFF Sage if shipping is needed. |
| **OPEN-RUNG-02** | Charges without QM. Default: SeedPrior cap, discrepancy `+∞`. |
| **OPEN-RUNG-05** | Apple-silicon MD throughput is unmeasured (RCH-E327). Default: re-measure at ≤ 8 cores, ≤ 1 h; plan on measured figures only. |
| **OPEN-RUNG-08** | Whether "8 cores" covers GPU use (C097). Default: CPU only. |
| **OPEN-RUNG-12** | MD Tg descriptor graduation. Default: descriptor only. |

**Failure modes.** A serial neighbour list capping speed-up; tail or cutoff conventions differing between paired runs;
fsci-fft used as its own PME oracle; a non-Fickian MSD reported as D; finite-size bias left uncorrected; checkpoints
missing RNG state, so a chain is not one trajectory; dev fixtures leaking into a release.

**J-A.** PCM–matrix compatibility (W1 δ/χ) and PCM leakage D through matrix or shell above Tg (W3), Rank in the
confirmation lane; PCM h(T) always from measured DSC (W7 "data wins"). **J-B.** Plasticizer and oligomer D at
elevated temperature (W3); δ where GC lacks groups; a Tg delta pilot at most.

## 18. SRM lanes: tight-binding/QM, CG/DPD, ML potentials, phase-field
| Lane | Reserved crate | Purpose | Flagship slot | Cost within one RULE 1.1 run | Admission gate | Earliest | Kill |
|---|---|---|---|---|---|---|---|
| SRM-QM | `fchem-rung-qm` | Relative barriers within a homologous linkage family; charges for SR3 | `fchem-durability::<channel>::relative_barrier` (Ordinal prior) | TB pathway 210–4,550 s: fits; ×10–100 sampling binds (C105) | G-RUNG-08 offline within-family test (BET-11) | M3, after the gate | KILL-RUNG-05 |
| SRM-CG | `fchem-rung-cg` | Hard/soft-segment and PCM–matrix morphology | SR2 morphology slot (SeedPrior) | unmeasured; timing receipt is the first deliverable | G-RUNG-11 + G-RUNG-06 on a morphology observable | M3 | measured rejection criterion at entry |
| SRM-MLIP | `fchem-rung-mlip` | Cheaper QM-level sampling; FF refinement | SRM-QM and SR3 slots only, at ≤ their permission | unmeasured; 10–100× Class I MD per step [U] | G-RUNG-12 + G-RUNG-06 | after SRM-QM admission (M4) | as entry criterion |
| SRM-PF | `fchem-rung-phasefield` | Capsule crystallization kinetics; liquid demixing | `fchem-laws::crystal_composite::nakamura_rate` (SeedPrior) | unmeasured | G-RUNG-11 + G-RUNG-06 against measured cooling-rate data | M4 (after SRM-CG per B2 order) | as entry criterion |

**Portfolio rules (DESIGN).** Names are reserved; crates are **not created** before their gate (KILL-PORT-01, B2 K4).
FrankenSim's moonshot register is its own and full (5 of 5), so SRM lanes sit in a FrankenChemistry portfolio
(DR-X3-16). Each active lane has a named owner, a **measured** rejection criterion (unmeasured counts as killed, E036)
and a displacement at cap (G-RUNG-11). **OPEN-RUNG-13:** cap value; X3's ≤ 2 active lanes before month 24 is only a
proposal (DR-X3-16); default is that stricter value. **INV-RUNG-16:** SRM output ≤ SeedPrior until admitted.

### 18.1 SRM-QM: tight-binding and DFT single points (`fchem-rung-qm`)
- **Purpose.** (1) Rank linkages within one homologous family, for example aliphatic esters differing in acid or
  diol residue [U example], where measured rates are missing (BET-11). (2) Partial charges or torsion refits for SR3
  if OPEN-RUNG-02 blocks polar slots (B7 §2.4).
- **Method (DESIGN).** A clean-room GFN-like self-consistent tight-binding kernel on `fsci-linalg::eigh`, CPU f64
  only (Apple GPUs lack native f64; the suite has no SCF GPU route, C097, C105). Phase two adds DFT single points on
  tight-binding geometries, checked first against offline PySCF fixtures (Apache-2.0 per B7, CGO-02). Native DFT
  transition-state searches, HF and CCSD(T) programs stay rejected (B7 §2.4).
- **Costs (C105, audited).** A tight-binding energy plus gradient (N_basis about 100–250) takes 0.14–0.70 s in naive
  Rust; a transition-state workflow of 1.5–6.5×10³ gradients takes 210–4,550 s per pathway and fits one run. Conformer
  and explicit-water sampling (×10–100) binds. A LAPACK-class eigensolver gains only 1.2–2.0× overall. One B3LYP SCF
  on a 50-atom compound takes about 90–510 s on 8 cores; a DFT TS optimization (4–60 h) does not fit; 3–5 single
  points (270–2,550 s) fit with modest margin at mature-code efficiency and are marginal for pure Rust [HYPOTHESIS].
  Stored ERIs (47.4 GiB at N = 475) are excluded; density fitting needs about 1–9 GiB.
- **Accuracy.** Rate error is exp(δ/RT): at 300 K, 2.67 kcal/mol (the median GFN2 barrier error on Transition1x
  reactions with DFT single points at xTB geometries) is 88×; the mean is 10.4 kcal/mol, and only 25% met
  1.58 kcal/mol (C106). Within a family, the relative-barrier variance is Var(ε_a) + Var(ε_b) − 2Cov(ε_a, ε_b), so
  cancellation is plausible and unmeasured (ADJ_cod1 §2; DR-X3-12).
- **Mechanism coverage.** Water uptake and diffusion, acid autocatalysis and catalyst residue control coating
  hydrolysis and are absent from a 30–60-atom gas-phase model (C106; ADJ_cod1 cites measured PU hydrolysis studying
  water diffusion before scission). So the slot is an Ordinal or MechanismDiscrimination input to a DUR card, never an
  absolute rate and never service life (MR47).
- **Gate (G-RUNG-08; D-014).** No QM crate in months 0–12. One offline within-family test is allowed when a named
  decision is blocked: relative method error against a pinned independent homologous reference and one
  experimentally identified mechanism, below the candidates' rate-ratio spread. Only a pass creates the crate (M3).
- **Licences (per B7 [U]).** xtb LGPL-3.0, no translation; GFN2 parameter rights [U]; DFTB+ `mio`/`3ob` CC-BY-SA-4.0
  (T-SHAREALIKE quarantine); ORCA banned even as an oracle. **KILL-RUNG-05:** BET-11 fails → the SRM-QM barrier slot stays closed;
  the lane stays designed, with no crate beyond its test harness (D-014; ADR-015).
- **J-A, J-B.** J-A: none decisive. J-B: a linkage-stability Ordinal prior inside one polyol class.

### 18.2 SRM-CG: coarse-grained, DPD, MARTINI-like (`fchem-rung-cg`)
- **Purpose.** Microphase morphology of hard and soft segments in the foam matrix, and PCM distribution in the
  matrix: domain fraction and connectivity as inputs to SR2 composite bounds.
- **Method (DESIGN).** DPD with χ mapped to repulsion parameters a_ij (Groot–Warren type [U]), χ from SR1a δ or an
  admitted SR3 W1; MARTINI 3 (Apache-2.0 per B7) as a later parameter family. Soft potentials allow large timesteps
  and about 10⁶ beads (B2 estimate).
- **Cost.** Unmeasured. DERIVATION (assuming a DPD pair ≈ one LJ r_c = 2.5σ pair [U]): 335–404 ns per particle-step
  on one thread and 3.7× on 8 (C099) give ~0.1 s per step for 10⁶ beads, ~3×10⁴ steps per run. Entry needs a receipt.
- **Gate.** G-RUNG-11 at entry; then G-RUNG-06 against the SR1b + SR2 SeedPrior on a measured morphology-sensitive
  observable in one family. Without such data the lane is SeedPrior only and its verdicts are Indeterminate.
- **J-A, J-B.** J-A: hard-segment domain morphology, qualitative. J-B: little, since 2K networks are less
  microphase-separated [U].

### 18.3 SRM-MLIP: machine-learned potentials (`fchem-rung-mlip`)
- **Purpose.** Replace SRM-QM energies and forces in the conformer and explicit-water sampling that binds SRM-QM
  (C105), or refine SR3 force fields for W3. It opens no new slot; its permission never exceeds the source it
  imitates (NL-07).
- **Method (DESIGN).** Training on `frankentorch` CPU, only on FrankenChemistry's own SRM-QM outputs or T-OPEN data
  (QCArchive, SPICE or ANI-2x terms are [U], OPEN-B7-MLIP). Committee force variance maps to a refusal through
  `DiscrepancyModel` (`FCHEM-MLIP-OOD`). That model learns an observed box and residual statistics, not out-of-sample
  coverage (ADJ_cod1 §2), so the refusal is necessary, not sufficient.
- **Gate (G-RUNG-12).** `ft-autograd`'s `create_graph` path exists (`frankentorch/crates/ft-autograd/src/lib.rs:754,
  1619`) but is untested for force matching: a finite-difference force-matching test must pass first. Then G-RUNG-06
  against SRM-QM on held-out conformers, with a cost gain shown.
- **Bans (per B7)** on `MACE-OFF23`/`MACE-OMAT-0` weights (ASL, non-commercial) and any Python runtime. Emulators of
  own SR1–SR3 outputs for fs-surrogate/fs-bo search (E027) take the same gate and never exceed their source.

### 18.4 SRM-PF: phase-field and mesoscale kinetics (`fchem-rung-phasefield`)
- **Purpose.** (1) Capsule-scale crystallization: supercooling as a function of capsule size and nucleating agent,
  feeding the Nakamura rate slot of the `fchem-laws` crystal composite. **FACT (C080):** microencapsulated
  n-octadecane can supercool by up to about 26 °C at 10 °C/min; 10 wt % 1-octadecanol reduces it; the direction of the
  size effect is not stated. (2) Liquid–liquid demixing of PCM, oils and plasticizers.
- **Reuse first (FACT).** FrankenSim already has an experimental multicomponent phase-field owner for liquid phase
  separation in fs-flux (`fs-flux/CONTRACT.md:11552-11580`) and a binary square-gradient constitutive owner in
  fs-thermochem (`CONTRACT.md:4027`). Demixing therefore runs as a worker consumer of fs-flux (a new FD row, §41);
  polymer free energies wait on UA-08. The genuinely missing piece is a nucleation and growth model for capsules:
  fs-thermochem's solution models infer no nucleation kinetics (`CONTRACT.md:629`).
- **Gate.** Measured DSC cooling at several rates and capsule sizes (R∅) beats any model until the lane beats that
  interpolation on held-out sizes (G-RUNG-06).
- **J-A.** The recharge chain: whether the PCM refreezes after a session (OPEN-OWN-05, OPEN-OWN-10). **J-B.** None.

| ID | Rule |
|---|---|
| **INV-RUNG-16** | SRM permission ≤ SeedPrior until admitted; no unregistered slots. |
| **G-RUNG-08** | SRM-QM offline within-family test (BET-11). |
| **G-RUNG-11** | Lane entry: named owner, measured rejection criterion, displacement, a timing receipt within RULE 1.1. |
| **G-RUNG-12** | SRM-MLIP autograd force-matching test. |
| **KILL-RUNG-05** | BET-11 fails → the SRM-QM barrier slot stays closed; the lane stays designed, with no crate beyond its test harness (D-014; ADR-015). |
| **KILL-PORT-01** | No SRM crate before its gate (R1). |
| **OPEN-RUNG-13** | Portfolio cap. Default ≤ 2 active SRM lanes before month 24. |

**Failure modes.** A lane created because the plan names it; absolute rates quoted from barriers; MLIP extrapolating
outside its training box with a passing committee; a second phase-field solver written instead of consuming fs-flux.

## 19. Condensed-phase thermodynamics and kinetics via fs-thermochem
| Item | Content | Source |
|---|---|---|
| Ownership | fs-thermochem owns species, elements, charge, NASA-9, mixtures, EOS and phase equilibrium, kinetics algebra and conservation checks; FrankenChemistry composes and never re-implements (E006) | INV-SUB-02; ADR-010 |
| Sole importer | `fchem-thermo-bridge` (L1, M2, 2–5k LOC) is the only crate that names fs-thermochem types. fs-thermochem is Tier A but volatile: 211 commits in 30 days (B1) | R1 row 12; FD-04 |
| Bridge duties | Map `SpeciesId` to NASA-9 entries, EOS and activity models; Cantera YAML import/export failing closed (`FCHEM-THERMO-UNSUPPORTED`; B7 G-B7-THERMO) | B7 §2.6 |
| Gates | G-VV-CG0-05 detailed balance, CG0-07 Gibbs–Duhem, CG0-09 species-thermo consistency, CG2-07 ideal-gas equilibrium; rows capped at `one-host` (CG5-01) | B6 |
| Interim | X-R1-1: no local rate-law algebra | D-007 |

### 19.1 What fs-thermochem can express today (FACT, `fs-thermochem/CONTRACT.md` at `fc82b4ab2e`)
| Capability | Detail | Lines |
|---|---|---|
| Elementary finite-rate kinetics | Up to 512 caller-authored elementary reactions, Arrhenius or electron-impact forward rates, bound to the NASA-9 bank and the exact fs-qty conservation certificate. "Separate integer reactant/product orders retain explicit catalysts." Concentrations normalized by 1 mol/m³; reversible channels use the p0/(RT) standard; analytic Jacobians | 2943–2980 |
| Pressure dependence | Third-body efficiencies, Lindemann and Troe falloff | 3042–3070 |
| Declared mass-action tree v3 | Caller-declared stoichiometric orders on activities a_i = p_i/p0, with one common kinetic multiplier; "not evidence that stoichiometric coefficients are physically valid kinetic orders" | 2386–2412, 2786–2808 |
| Solution thermodynamics | `BinaryRegularSolutionV1` with χ(T) = A + B/T, binodal and spinodal; `MulticomponentRegularSolutionV1` up to 128 components; NRTL and UNIQUAC (`src/solution/{nrtl,uniquac}.rs`); binary square-gradient owner | 587–684, 4027 |
| **Cannot** | "no time integrator, empirical mechanism inference, unsupported pressure laws, fractional-order global reactions, or real-gas kinetics"; regular solutions infer no "unequal-size corrections" or "polymer/electrolyte entropy" | 2977–2980, 628, 676–678 |

**Consequences (D-007).** An integer-order acid-catalysed step can be written. But every species needs a NASA-9
entry, and no entry exists for a network-bound ester linkage; reversible channels assume a gas-style concentration
standard; fractional-order global laws are excluded, and which order PU ester hydrolysis needs is [U]. Common cure
laws such as Kamal–Sourour use fitted, typically non-integer exponents [U], so B7's plan to integrate them as
`constitutive-v1` cards with `fsci-integrate` conflicts with ADR-010 and is not adopted. Those forms route to UA-07.

### 19.2 Gaps and the interim posture
- **UA-07.** Condensed-phase (autocatalytic) hydrolysis rate laws, with a condensed standard state and fractional
  orders. **UA-08.** Flory–Huggins with chain-length asymmetry, Gibbs–Duhem-tested. Both are filed in week 1 through
  the owner (OPEN-OWN-14; C004).
- **X-R1-1 (fail-closed default).** No local rate-law algebra. Cards go through the bridge where fs-thermochem can
  express them. Otherwise only `Ordinal` or `MechanismDiscrimination` claims from **measured** rates. Time integration
  stays at L3 in the worker. If the maintainers decline, the owner chooses between a graduation-labelled local
  evaluator and no coating kinetics (D-007).
- **Competing channels.** `kinetics-v1` holds exactly one first-order reaction per artifact (C146), so competing-
  channel aging laws are `constitutive-v1` cards. `fchem-durability` obtains each channel's rate through the bridge
  and adds only composition arithmetic: sums, crossover and the curvature detector (G-VV-CG3-06). It adds no rate form.

### 19.3 Condensed-phase thermodynamic needs and how they route
| Need | Used by | Route today | Gap | Interim |
|---|---|---|---|---|
| Flory–Huggins with chain length N (polymer + plasticizer, oil, PCM) | SR2 partition, swelling, miscibility | none; FH with N = 1 reduces to the regular solution (CG3-07) | UA-08 | **OPEN-RUNG-07.** Default: no local FH phase-equilibrium solve; χ from δ as a Rank screen only; partition coefficients from measurement or refused |
| Small-molecule activities (water, plasticizer, oil simulant) | liquid surface layer, sorption | NRTL, UNIQUAC, regular solution via the bridge | parameter data | `Estimated` via the bridge |
| Water sorption in the film | uptake | worker moisture sorption isotherms and diffusion (C073) | no coupling to modulus (C074) | measured isotherm cards; T seam only (§20) |
| Condensed hydrolysis kinetics | DUR | none | UA-07 | Ordinal / MechanismDiscrimination from measured rates |
| Cure kinetics (conversion p) | SR1b input | not expressible [U] | UA-07 | p declared (OPEN-RUNG-10) |
| PCM melting calorics | J-A | worker phase charts from measured DSC | — | worker |
| Tg mixing (Fox, Gordon–Taylor) | SR1a, SR1b | Fox in `fchem-rung-gc`; water Gordon–Taylor in fs-porous | — | not E006 thermo: a structure–property rule |

CALPHAD is rejected for both flagships (B7 §2.7): PCM melting uses measured charts; polymer mixing is Flory–Huggins.

**Failure modes.** A local Arrhenius evaluator creeping into a rung; condensed species given gas-phase NASA-9 entries
("a condensed-species card mislabeled as gas is not detected", `CONTRACT.md:2742+`); mole-fraction activity models
used where polymer volume fractions are needed; the bridge leaking fs-thermochem types into other crates.

**J-A and J-B.** J-A needs only PCM calorics (worker) and, for leakage, a χ Rank screen. J-B is the hard case: its
hydrolysis lane has no executable kinetics until UA-07 is answered, so its honest outputs are measurement plans,
Ordinal comparisons from measured rates, and refusals (meta §7).

## 20. Continuum through FrankenSim (the worker's law set)
| Law (owner) | What it consumes | Ladder supplier | Limits that bind the ladder | Source |
|---|---|---|---|---|
| `GeneralizedMaxwell` (runtime Prony), `FractionalZener` (fitting), `lower_to_prony` | (E_j, τ_j), E_∞, fractional order | measured DMA; SR1b G_N (SeedPrior) | out-of-band evaluation refuses (`FS-MAT-VISCO-OUT-OF-BAND`) | `fs-material/src/visco.rs:1-27` |
| `TemperatureShift` (WLF, Arrhenius) | C1, C2, T_ref or E_a, a calibrated interval | measured master curve; Tg slots (SeedPrior) | WLF interval strictly above its pole; out-of-band refuses; caller qualifies thermorheological simplicity; no moisture shift | contracts part-02:6201-6235 |
| `ThermoMaxwell` (thermovisco) | branches + modulus multiplier + shift | as above | calibration must cover the whole mechanical T interval; "No glass-transition plateau" | `thermovisco.rs:1-21`; part-02:6257+ |
| `ViscoHyperelastic` (Reese–Govindjee) + `shift_hyperelastic` | finite-strain Prony branches | measured foam Prony; SR2 cellular | no moisture shift; no Mullins softening (C085) | `visco_hyper.rs:1-8`; part-02:6236 |
| `PcmComposite`, `PreparedPcmConductivity` | PCM mass fraction, constituent h(T), conductivities | SR2 (c), measured DSC | fixed mass, local equilibrium, one melting constituent; parallel/series only | part-04:1857-1900 |
| `CrystallizationCaloricPair`, `PreparedCrystallizationRate` | parent and crystal charts; Nakamura K(T) | measured DSC cooling; SRM-PF (SeedPrior) | rate cannot substitute for a liquid fraction | part-04:1902+; C081 |
| `coating` (`ResolvedCoating`) | fixed-state film spectrum, Young's modulus, authored ν | measured film fits | fixed state; explicit frequency support; no T or moisture shift; "no missing … curing or moisture data is inferred" | `coating.rs:1-8`; C074 |
| `healing` | mobility dose | — | no strength inferred | `healing.rs:1-14` |
| fs-thermal | implicit enthalpy-coordinate conduction; scalar diffusion operator for heat, moisture and species with a source term; sorption isotherms | SR2 (b), (c) | — | C073; DR-X2-15 |
| fs-porous | 1-D ALE reactive porous transport; `gordon_taylor_tg_k` (water only, starch default) | SR1a (water Tg) | food-oriented (E024) | C075 |
| fs-conduction | steady 3-D conduction on tet complexes | SR2 (f) only | ≤ ~5×10⁷ nodes in 16 GiB | C098, C110 |

### 20.1 `fchem-laws`: adapters for missing laws (worker workspace, M2, 4–10k LOC)
| Adapter | Why it is needed | Seam | Gate |
|---|---|---|---|
| Cellular-solid law (`fchem-cellular-<model>`) | No Gibson–Ashby, Glicksman or cellular-solid law exists (C078; X-B2-3) | adapter on the existing mechanical and thermal law traits; parameters from SR2 (a) | G-VV-CG3-08 |
| Finite-rate crystal-fraction composite | `PcmComposite` has no internal-variable slot (C082) | PCM constituent as a `CrystallizationCaloricPair` with its own kinetic state, on the existing `ThermalLaw` and thermal timeline | enthalpy closure; Neumann front order (CG1-03) |
| Temperature/moisture seam on the film law | `ResolvedCoating` is fixed-state (C074) | attaches the existing `TemperatureShift` to a source-bound film spectrum. The moisture half refuses until a measured moisture-shift card exists | CG3-05 |
| Conditional: dual-network chemical-set law | only after a discriminating test against cell collapse (C086, C090) | partial seam `visco_hyper/reference.rs:103` (C087) | — |
| Conditional: capsule damage | only if C083 is confirmed | — | — |

### 20.2 The ratchet and the data path
- **ADR-011, INV-SUB-01.** Zero edits to fs-material and fs-couple. FrankenSim's E009 enumeration ratchet scans only
  those `src/` trees; new behaviour enters as data (cards, parameters) or as `fchem-laws` adapters on owners' existing
  traits. `LawNode` is used only where a `ConstitutiveGraph` consumer exists: there are three production `LawNode`
  impls, none in visco, phase or coating (DR-X5-8; X-R1-2).
- **Own ratchet** over `fchem-protocol`, `fchem-laws`, `fchem-gym` (B1 R-RAT-3); worker request kinds ≤ 12
  (INV-SUB-06). Graduation of cellular scaling, network statistics, a reaction-source law node and sorption-aging
  closures is offered upstream as UA-20; until accepted they stay in rung crates and `fchem-laws`.
- **Data path.** Computed parameters reach the worker only as receipt-bound inputs in `ledger/computed` with NL-08
  sidecars; measured cards come from sealed `data/chemdb`. PU spectra under `varnish_*` keys are forbidden (DR-X1-9).

### 20.3 The glass-transition plateau gap (UA-22)
**FACT.** `thermovisco` infers "No glass-transition plateau" (`thermovisco.rs:20`). **DESIGN (INV-RUNG-17).** A
protocol run whose temperature range intersects the specimen's declared Tg band (method-keyed onset to end, from a
measured key or SR1 SeedPrior with its band) is refused through `ThermoMaxwell` (`FCHEM-PROT-THROUGH-TG`). Through-Tg
DMA behaviour comes only from a measured master curve evaluated by `TemperatureShift` inside its calibrated interval,
which itself refuses outside it. This matters for J-B: the one characterised soft-feel film has its upper Tg at 57 °C
(E087), so sweeps that approach that band are refused rather than extrapolated.

| ID | Rule |
|---|---|
| **INV-RUNG-17** | No `thermovisco` temperature sweep through a declared Tg band. |
| **OPEN-RUNG-04** | WLF constants without DMA (B2 O5). Default: universal constants as an explicit SeedPrior; transition-region E′(1 Hz) verdicts Indeterminate without an in-family master curve. |

**Failure modes.** An adapter edits an owner instead of wrapping its trait; a computed spectrum enters as a measured
card; a 1 Hz, 32 °C readout taken from a 20 °C, 35% RH varnish fit (C074); the moisture seam silently using
temperature only.

**J-A.** `J0-touch` is a PCM coupon through `PcmComposite` and fs-thermal, scoring the contact transient and latent
capacity separately; foam recovery uses `visco_hyper` with a measured foam Prony reference (only one exists, C085).
**J-B.** The 1 Hz skin-temperature readout needs either a soft-touch fit at skin temperature or the temperature seam,
plus the explicit E-to-G conversion (C069, C074).

## 21. Compute budgets and fidelity limits
| Rung | Cost per candidate | Fits one RULE 1.1 run | Fidelity limit | Source |
|---|---|---|---|---|
| SR0 | µs (estimate) | yes | exact; identity only | §13 |
| SR1a GC | ~1 µs (estimate) | yes | GC Tg resolution about ±20 K at 2σ [U]; method-pooled training | B2 §2.3; C122 |
| SR1a QSPR | ms (closed-form ridge, estimate) | yes | homopolymer only; leakage-limited | DR-X3-03 |
| SR1b recursion | ~1 µs (estimate) | yes | ideal assumptions; plateau premise | B2 §2.3; C109 |
| SR1b kMC | seconds per 10⁶ monomers (estimate) | yes | model-form variants only | B2 §5.1 |
| SR2 closed forms | µs | yes | per-family calibration; bounds only | B2 |
| Worker call | 0.1–1 ms per message (estimate), batched | yes, after G-RUNG-10 | measured round trip required | B1 §4; DR-X3-07 |
| 1-D enthalpy contact transient | ≪ 1 s (estimate) | yes | weak scale separation near 1 s | C110, C111 |
| 3-D fs-conduction RVE | minutes | yes, ≤ ~5×10⁷ nodes | needs morphology data | C110 |
| Two-scale voxel homogenization | ~1 GiB, < 2 min per stage | would fit; **operator absent** | radiation ~10%, no supercooling | C098, C110 |
| SR3 W7 | a few ns per run | **yes** | verification only | D-001 |
| SR3 W1, W2, W3 | 45–300 ns | no (98–6,500 runs) | cooling-rate gap; Fickian reach | §17.4; C101–C104 |
| SR3 W4, W5, W6 | 1 s to 2 years | never | structural | C107; ADJ_cod1 |
| SRM-QM TB | 210–4,550 s per pathway | yes; sampling ×10–100 does not | 88× rate per 2.67 kcal/mol | C105, C106 |
| SRM-QM DFT single points | 270–2,550 s for 3–5 | marginal | TS optimization 4–60 h does not fit | C105 |
| SRM-CG, -MLIP, -PF | unmeasured | entry deliverable | — | §18 |

### 21.1 The timescale gap
| Target | Required simulated time | What one run or a week buys | Shortfall | Source |
|---|---|---|---|---|
| E′ at 1 Hz, 32 °C | period/2π ≈ 0.16 s | 1–5 ns per run | 7.5–8.2 decades; ≥ 3×10⁷× in time. TTS bridging needs 442–484 K for Tg = 280 K, outside WLF validity [U] | C107 (audited) |
| E′ at 1 Hz | ≥ 1 s | 308 ns per week at 44 ns/day on 32 cores | 3.25×10⁶ | ADJ_cod1 |
| Compression set, 22 h | 7.9×10⁴ s | same | 2.57×10¹¹ | ADJ_cod1 |
| Tack after 2 years | 6.3×10⁷ s | same | 2.05×10¹⁴ | ADJ_cod1 |
| Tg cooling rate | 10 K/min DSC | 20 K per 5 ns MD | 10.4 decades; 76 K under universal WLF as a scenario, not a measured error | B2; ADJ_cod1 |

More throughput does not close any of these; only measured spectra and indirect parameter estimation do (C107).

### 21.2 Measured micro-benchmark
| Kernel (std-only Rust, f64) | Host and load | 1 thread | 8 threads | Source |
|---|---|---|---|---|
| LJ, r_c = 2.5σ, 32,000 atoms, 27.3 pairs/atom | Apple M5 Ultra, load average 105–373 | 335 ns/atom-step (audit: 404) | — | E113; C099 |
| LJ + erfc-damped Coulomb, r_c = 5.86σ, 347.5 pairs/atom | same | 4,340 ns (audit: 4,940) | 1,667–2,082 ns (audit: 1,825) | E113; C099 |
| LJ + erfc, r_c = 5.88σ, ~886 list entries/atom | Threadripper PRO 5975WX, shared build host | 28,430 ns | 7,372 ns at 64 threads (above RULE 1.1) | X-B2-1 (unverified independently, DR-X3-18) |

An independent re-implementation on the same host agreed within about 10–20% (C099); the 8-thread force loop sped up
3.7× and the serial list took 36% of 8-thread time. Unloaded cost, the PME/bonded multiplier and other hardware are
unmeasured (C100). Every future timing receipt runs at ≤ 8 cores under `timeout` ≤ 1 h.

### 21.3 Envelope rules (DESIGN)
`fchem-runtime` enforces RULE 1.1 (≤ 16 GiB, ≤ 8 cores, ≤ 3,600 s) on every run, build, test, gym run and worker
call, charging retries and resumes cumulatively (D-001; §46). Kernels price themselves first (INV-RUNG-06; the gym
shows the price as action cost, §26); worker IPC and cold start enter once G-RUNG-10 measures them. Campaign envelopes
exist only by written owner approval (OPEN-OWN-02); none is assumed.

### 21.4 Determinism class per rung
Classes (B3 §6.11), named as in §45.1, which reuses FrankenSim's `docs/DETERMINISM_CLASSES.md` names: **C0** exact
rational or interval (`Exact`); **C1** bit-identical at any thread count, across ISAs (`Deterministic`) or on one ISA
(`DeterministicPerIsa`); **C2** bit-identical at a fixed thread count and schedule (`OneHost`; FrankenSim has no class
for it, O-B6-4); **C3** statistically reproducible ensembles (`Statistical`, FrankenSim `Fast`); **C4** fast
exploration, never cited (`Uncontrolled`, FrankenSim `Fast`).

| Rung | Class | Registry scope | Gate |
|---|---|---|---|
| SR0 identity crates | `Exact` (C0) | `cross-isa` | G-VV-CG5-02 goldens |
| SR1a | `Deterministic` (C1 cross-ISA; canonical-order sums) | `cross-isa` | CG5-02, CG5-03 |
| SR1b recursion | `Deterministic` (C1; `fs_math::det` roots and logs) | `cross-isa` | CG5-02, CG5-03 |
| SR1b kMC | `DeterministicPerIsa` per seed (C1); `Statistical` ensemble (C3) | `same-isa`; `statistical` | CG5-04, CG5-05 |
| SR2 and worker laws | `Deterministic` (C1), capped by the weakest owner | `one-host` wherever fs-thermochem is an owner | CG5-01 |
| SR3 trajectory | `OneHost` (C2; TARGET `DeterministicPerIsa` by month 12, BET-18) | `one-host`, worker count stated | CG4-02, CG5-05 |
| SR3 ensemble observables | `Statistical` (C3) | `statistical` | CG5-05, CG3-09 |
| SRM lanes | `Statistical` / `Uncontrolled` (C3/C4) | `statistical` / `fast-mode` | CG5-05; C4 never cited |

**Failure modes.** A p90 estimate used as a cap (DR-X4-11); a loaded-host benchmark quoted as capacity; a 32-core
box-day quoted as a RULE 1.1 budget; a C4 exploration result cited.

**J-A and J-B.** Every decisive J-A and J-B computation (SR0–SR2, the continuum transients) fits one run with orders of
magnitude to spare. Only molecular side slots strain the envelope, which is why they are campaign lanes.

# PART IV — THE GYM (Bench)

Bench is the gym (`fchem-protocol`, `fchem-arena`, `fchem-gym`, `fchem-ir`, `fchem-ledger`) and Hood its agent surface
(`fchem-cli` with bins `fchem` and `fchemd`; `adapters/mcp/fchem-mcp`). Part IV defines one virtual experiment; tasks,
studies and campaigns; scoring against requirements and null arms; the discovery/confirmation split; defences against
optimisers that find simulator holes; and the agent surface. It consumes claim colours and admission (§6–§7), rungs
(Part III), specimen identity and keys (§30), and the worker and envelopes (§42–§43, §46) without restating them.

## 22. The protocol run as the atom

| Candidate unit of work | Verdict | Decisive reason | Role in the design |
|---|---|---|---|
| RL environment step (`VecEnv.step` over formulation edits) | **KILL** as the unit; annex only (H-B3-B; DR-X4 upheld) | No physical state carries between design decisions, so the MDP is a one-step contextual bandit; no gym code exists to reuse (C036, C037) | `annex/fchem-gymnasium`, behind KILL-GYM-05 (KILL-RLPROC) |
| Raw solver or rung call | **Rejected** as the atom | Drops conditions, extraction convention and history, so two "Tg" numbers are not commensurable and nothing matches a lab record | Becomes the physics provider *inside* a protocol run |
| Data-only study over matdb cards | **KILL** as the gym (H-B3-A); kept as NULL-0 | Card choices are not design variables; flagship observables are absent from the corpus (§22.1) | Mandatory null arm on every scored claim (§25.5) |
| **Protocol run on an identified specimen with a history** | **SURVIVE (amended)** (H-B3-C; DR-X4-7, -8) | Makes conditions explicit, shares one extraction rule with the lab, and fires typed refusals | **The execution atom** |
| Typed study IR | **SURVIVE** as carrier (H-B3-D; DR-X4-13) | A study is a program, not a comparable observable | §26 |
| Anchored paired contrast | **DOWNGRADE** to a claim form (H-B3-E; DR-X4-3) | Sign and magnitude differ; no stated-uncertainty anchors exist today | `ClaimForm` (§6), scored in §25 |
| Evidence purchase loop | **DOWNGRADE** to a deterministic gap ladder (H-B3-F; DR-X4-6) | fs-voi ranks caller-supplied values; no chemistry source of action value exists | Campaign semantics (§26.5, §27.4) |

**FACT.** MOR R013 recommends adopting robotics' gym *semantics* while building the agent surface natively, with no RL
dependency in v1 and fs-vvreg's partition ledger for the lane split (C037, C035). Its proposed unit, "an experiment
request answered with Evidence plus a usage receipt", was a HYPOTHESIS (C047, H002). The session adopted it as the
protocol run (meta §2).

### 22.1 Why the protocol run, and not a step or a solver call

**DESIGN.** A *protocol run* is one execution of a `ProtocolCard` (a virtual standard test, §23) on one `SpecimenRef`
that starts from one `StateCheckpointRef` reached through one ordered `ExposureHistory` (§24), through one backend. It
emits one observation record and one `RunReceipt`. Tasks, studies and campaigns are compositions of runs.

Four reasons decide it. (1) **Comparability needs the method.** matdb records methods as prose and boolean "known"
axes (259 of 991 manifests; 380 TSV lines name a standard in free text; B3 §3.3, X4 #9). A protocol identity is what
makes "Tg by DSC half-step midpoint at a stated rate" from a simulator and from an instrument one observable (C124).
(2) **The decisions are not stateful.** Choosing polyol, index, crosslinker, additives and PCM loading is "choose,
then evaluate"; only cure schedule and foam rise are control problems, and they live in the annex (B3 §3.2).
(3) **RL is unaffordable at molecular rungs.** **DERIVATION** (inputs [U]): one MD cooling run for Tg is about
40–4,000 core-hours, so 10⁵ evaluations at 40 core-hours is 4×10⁶ core-hours (B3 §3.2; X4 §1.1); under RULE 1.1 only
a W7 density/timing pilot fits one run (D-001). (4) **A refusal needs somewhere to attach.** "Outside the acceptance
box", "rate extrapolation without a shift card" and "no adhesion law" are properties of a test procedure.

**FACT.** The corpus cannot serve as the gym: the B3 scan of seed-v1 found 0 rows for effusivity, tack and WLF/shift
factors (B3 §3.1). Six varnish packs encode film moduli under `varnish_*` keys, but they are oil, spirit and mineral
varnishes at 293.15 K, not an aged PU soft-touch film near 1 Hz (DR-X4-1, DR-X1-9).

### 22.2 Record symmetry between a virtual run and a lab run

**DESIGN.** A virtual record and a measured record have the **same shape** and **different types**. The shape is what
lets one extraction rule, one requirement and one scorecard read both. The type split is what makes laundering a
compile error: a virtual record can never be passed where an `ObservationRef` (a real measurement on a real specimen)
is required, and a simulated trace never qualifies as an observation (NL-05; R1 §4.1).

```rust
/// Shared by both backends; only the wrapper type differs.
pub struct ObservationShape {
    pub protocol: ProtocolId, pub specimen: SpecimenRef,        // §23; the synthetic flag lives in SpecimenRef (§24)
    pub start: StateCheckpointRef, pub end: StateCheckpointRef, // realised states; destructive runs end the lineage
    pub condition_trace: TraceHash, pub raw_trace: TraceHash,   // realised T(t), RH(t), f ...; raw signal; full hashes
    pub extraction: ExtractionRuleId,                           // the SAME code for both origins (PO-GYM-05)
    pub values: Vec<fs_evidence::Evidence<PropertySample>>,
    pub budgets: Vec<EngineeringUncertaintyBudget>,             // fs-evidence eight-term budget, one per observable
    pub flags: DetectorFlags, pub audits: Vec<AuditVerdict>,    // §28; CG0 audits, NotApplicable never Pass (B6 §5.8)
}
pub struct VirtualObservation { pub shape: ObservationShape, pub declared: EstimatedDeclaration,
                                pub form: ClaimForm, pub receipt: RunReceipt }      // never an ObservationRef
pub struct MeasuredObservation { pub shape: ObservationShape, pub obs: ObservationRef,  // wraps fs_matdb::ObservationId
                                 pub nonce: Option<SpecimenNonce>, pub licence: LicenceTier }
pub enum Record { Virtual(VirtualObservation), Measured(MeasuredObservation) }
```

**FACT.** matdb's `ObservationDataset` already binds a specimen/process record, method/instrument and an artifact hash
(`fs-matdb/CONTRACT.md:119-124`), and its observations attach per claim and may be empty (`fs-matdb/src/lib.rs:1038-1041`;
DR-X4-2). The shared schema is therefore an extension of upstream's, not a rival. A typed `ProtocolId` on
`ObservationDataset.method` is upstream ask UA-02; until it lands, protocol cards live locally.

### 22.3 Tri-state verdicts

**DESIGN.** Every requirement atom evaluated on a record returns one of **Satisfied**, **Violated** or
**Indeterminate**, with a scale-normalised margin ρ, the binding condition point, and the list of *flipping unknowns*.
The atom value comes from `fs_evidence::assess_requirement`, which returns `Compliant`, `NonCompliant` or
`Indeterminate`, requires a strictly positive residual margin after every admitted effect, treats an exact touch as
Indeterminate, and keeps each flipping unknown's named gap, minimum flip effect and evidence-action class (FACT:
`fs-evidence/CONTRACT.md:182-195`; B3 §3.6). Indeterminate is an honest terminal state, not an error. Composition
rules are in §25.3.

**DESIGN.** Run completion is separate from verdicts (X4 §4). `RunOutcome` says whether the run executed; one trace can
feed several atoms with different verdicts.

```rust
pub enum RunOutcome { Completed, Cancelled{ drained: bool }, Invalid{ cause: InvalidCause }, // numerical or audit fault
                      OutOfDomain{ rung: RungId, axis: AxisId }, Refused{ code: RefusalCode },
                      EnvelopeExceeded{ limit: EnvelopeLimit } }               // hard RULE 1.1 cut (§28.4)
```

### 22.4 The RunReceipt

**DESIGN.** `RunReceipt` (owner `fchem-gym`, R1 §4.1) records *what executed*. It is the unit `fchem replay` reproduces
(IW-19 absorbed into IW-01) and the unit `explain` walks.

```rust
pub struct RunReceipt {
    pub run: RunId, pub study: StudyId, pub task: Option<TaskId>, pub protocol: ProtocolId, // inputs: full 32-byte hashes
    pub inputs: InputsByHash { candidate, specimen, history, checkpoint, corpus, slot_claims, cards }, // R1 §4.1
    pub versions: Versions { stack_lock, toolchain, crates, worker_pin, schema },
    pub seeds: SeedSet, pub determinism: DeterminismClass, pub envelope: Envelope, // §45; ≤ 16 GiB, 8 threads, 3600 s
    pub charged: Usage { core_s: u64, wall_s: u64, peak_mem: u64, attempts: u32, cancelled_children: u32 },
    pub capability: CapabilityId, pub idempotency_key: IdemKey,
    pub worker_requests: Vec<WorkerRequestKind>,                // ≤ 12 kinds (INV-SUB-06)
    pub outcome: RunOutcome, pub flags: DetectorFlags, pub audits: Vec<AuditVerdict>,
    pub ledger_op: LedgerSeq, pub parent: Option<RunId>,        // retry/resume chain; usage is cumulative along it
}
```

**DESIGN.** `RunReceipt` is never a data source. A chemdb record whose provenance resolves to a `RunReceipt` is refused
(NL-05; A-9 → G-DATA-02). Computed transient packs carry a sidecar and are refused as observations, holdout data or
positive endpoints (NL-08).

### 22.5 Invariants, gates and kill criteria for the atom

| ID | Rule or test | Phase |
|---|---|---|
| INV-GYM-01 | A verdict is a pure function of the records, the `TaskId` and the budgets; it never reads a reward | M1 |
| INV-GYM-02 | A virtual record never carries `Validated`; the only upgrade path is a sealed prediction scored by `fchem-admit` (§27) | M1 |
| INV-GYM-03 | `ProtocolId` and `TaskId` are content hashes; cards, extraction examples and fixtures are hashed before first use | M1 |
| INV-GYM-04 | Every run lands in exactly one `RunOutcome` column and every (candidate × atom) cell in exactly one verdict column; invalid runs have weight zero in fits and are counted in every report (amended per X4 §4) | M1 |
| **INV-GYM-12** (new) | `VirtualObservation` and `MeasuredObservation` are distinct types sharing `ObservationShape`; no conversion from virtual to `ObservationRef` exists in any public API | M1 |
| G-GYM-04 | Scorecard columns sum to the battery size on 100 random batteries; a planted out-of-domain run lands in its column; the null arm is present on every scored claim | month 6 (M1) |
| KILL-GYM-01 | Malformed-case fallback. By month 18, ≥ 90 % of flagship atoms are Indeterminate at every reachable rung **and** the gap ladder's cheapest action is always `lab.sheet`. Fallback: the gym becomes a test planner (cards, null arms, verdicts, `lab.sheet`, the prediction registry) and offers no virtual ranking for those atoms | M3 |
| **KILL-GYM-06** (new) | Protocol collapse (B3 §4). In the month-12 flagship battery: no verdict differs between a protocol run with the ideal instrument and a direct intrinsic query at the same named conditions, **and** no FCHEM-PROT refusal fires on real agent traffic, **and** the first three cards took > 3 engineer-weeks. Fallback: protocols collapse into matdb's "observable at named conditions" plus a typed method axis; verdicts, lanes, claim forms and the registry stay | M2 |

**Failure modes.** A readout bound only to a protocol hash attaches to the wrong state (X4 §2 C; closed by checkpoint
binding, §24.3); a virtual trace re-imported as data (NL-05, NL-08, INV-GYM-12); run completion confused with decision
(§22.3); replays differing across hosts (the receipt states its determinism class and scope, §45).

**J-A and J-B.** `J0-touch` is one protocol run (PCM coupon, PROT-TOUCH-01/02 through the worker's `PcmComposite` and
fs-thermal), scoring contact transient and latent capacity separately until the owner says which "cooling" means (C095;
OPEN-OWN-05). J-B's coating refusal journey is a PROT-TACK-01 run returning a typed refusal plus a lab sheet (§23.4).

## 23. Protocol cards, kernels and virtual instruments

| Element | Decision | Source |
|---|---|---|
| Protocol | **DESIGN.** Data, not code: a `ProtocolCard` compiled to canonical JSON; `ProtocolId` = BLAKE3 of the card body (procedure only) | B3 §6.3; R1 §4.1 |
| Kernels | **DESIGN.** Exactly seven generic, physics-agnostic drivers; the count is closed and ratcheted (INV-SUB-06) | B3 §6.4; R1 §1.4 |
| Physics | **DESIGN.** Supplied by rungs and worker laws through their constitutive interfaces; no protocol-named code anywhere | E028, E029; INV-SUB-05 |
| Instrument | **DESIGN.** `Ideal` by default; `Realistic` only as a data card with its own uncertainty, and only after it earns its place (BET-20) | B3 BET-G1; X4 §2 C |
| Standards | **OPEN-GYM-01.** Cards relate to standards `InspiredBy` only; no card or report says "conformant" | B3 OPEN-GYM-1; O-B6-7 |
| Tack | **DESIGN.** A probe-tack protocol is the acceptance endpoint; virtual probe tack is refused (no adhesion owner) | DR-X4-7; D-006 |

### 23.1 The ProtocolCard schema

```rust
pub struct ProtocolCard {
    pub id: ProtocolId, pub code: ProtCode,    // fchem:protocol:<hex64>, any edit is new; the PROT-* code is unhashed
    pub family: Kernel,                        // closed enum of seven (§23.2)
    pub standard_ref: Option<StandardRef>,     // designation + edition + relation: InspiredBy | Conformant (OPEN-GYM-01)
    pub conditioning: Vec<Stage>, pub stages: Vec<Stage>, // conditioning mandatory; stages ordered, exposure first
    pub observables: Vec<ObservableDef>, pub instrument: InstrumentModel,
    pub specimen_req: SpecimenRequirement,     // geometry class, thickness band, required representation fields
    pub state_effect: StateEffect,             // Destructive | Perturbing{slots} | NonPerturbing (declared, §24.3)
    pub acceptance: fs_evidence::ValidityDomain, // condition box in which the card is admitted (FCHEM-PROT-OUT-OF-BOX)
    pub examples: Vec<LabelledTrace>,          // known answers for extraction, hashed before first run
}
pub enum Stage { Equilibrate{t, rh, dur}, Ramp{from, to, rate, atmosphere}, Oscillate{band, strain_amp, t, mode},
                 Hold{control, level, t, rh, dur}, Recover{t, dur}, Expose{medium, t, rh, dur, cycles},
                 Contact{probe, t_probe, pressure, dwell, withdraw}, Weigh, Extract{solvent, dur} }
pub struct ObservableDef { pub key: PropertyKey,            // matdb key, method-keyed per §30 (e.g. tg_dsc_midpoint)
                           pub kind: fs_qty::QuantityKind, pub extraction: ExtractionRule,
                           pub reported_at: ConditionSelector }
pub enum ExtractionRule { HalfStepCpMidpoint{baseline}, OnsetTangent{window}, PeakIntegral{baseline, window},
    TanDeltaPeak, LossModulusPeak, ValueAt{selector}, IntegralOver{window}, MaxForcePerArea, WorkPerOriginalArea,
    PlateauMass{criterion}, SqrtTimeSlope{window}, CompressionSet{convention} }
pub enum InstrumentModel { Ideal, Realistic(InstrumentCardRef) } // card: lag, baseline drift, calibration, noise,
                                                       // compliance, contact resistance, each with its uncertainty
```

**DESIGN.** Extraction rules are the same code for virtual and measured traces (PO-GYM-05, bit for bit; CG3-10). A
peak integral without a declared baseline and window is not admitted, because the GF-02a scan integral is only
defined with them (X4 §1.1). An extraction rule moved within a standard's allowance (onset versus midpoint) is a
predeclared sensitivity or a new endpoint, never a silent choice (X4 §4; `extraction-sensitive`, §28.3).

**DESIGN.** The instrument model carries its own uncertainty: a `Realistic` card's terms (thermal lag, baseline drift,
calibration, noise, frame compliance, probe contact resistance) enter the eight-term budget as named sources, never
folded into the material's numbers. Even the ideal instrument declares itself, so the gap between a 10¹⁰ K/s MD cooling
rate and a ~10 K/min DSC scan [U] is a typed validity fact, not a silent bias (B3 §3.3). **HYPOTHESIS BET-20** (B3
BET-G1, new number): realistic instrumentation improves agreement with *independent raw traces* at stated tolerance
and cost for at least one flagship observable (candidate: PCM onset under scan rate); merely changing a verdict can
reward a worse model (X4 §2 C). Falsified → KILL-GYM-04 (KILL-PROTOCOL-REALISM): ideal instrument only.

### 23.2 The seven kernels

A kernel applies stages to a specimen through a rung's or worker law's constitutive interface. When the provider is a
measured card it replays the card; when it is a structure→property model it evaluates the model (B3 §6.4).

| Kernel | Stages it executes | What it asks the physics provider for | Cards (§23.3) | First phase |
|---|---|---|---|---|
| `oscillatory_sweep` | Equilibrate, Oscillate, Ramp | Complex modulus G*(ω, T) or E*(ω, T) at each condition point | PROT-DMA-01/02, PROT-RHEO-01 | M1 |
| `thermal_scan` | Equilibrate, Ramp (heat/cool), Hold | Enthalpy h(T) along the path; mass channel for TGA | PROT-DSC-01/02/03, PROT-TGA-01 | M1 (PCM) |
| `contact_transient` | Equilibrate, Contact | Transient conduction with the probe as a second body; enthalpy coordinate for PCM | PROT-TOUCH-01/02, PROT-TACK-01 | M1 |
| `isothermal_hold` | Expose, Hold, Equilibrate | State evolution under a fixed environment; produces a checkpoint, never a readout | PROT-AGE-01…04 | M2 |
| `load_unload` | Hold (strain/stress), Recover | Stress or strain history response; recovery | PROT-CS-01/02, PROT-CFD-01 | M1 (physical CS) |
| `mass_tracking` | Expose, Weigh, Extract | Mass uptake or loss Δm(t); extractables | PROT-SORP-01/02, PROT-SOL-01, PROT-HSP-01, PROT-MIG-01 | M2 |
| `diffusion_cell` | Equilibrate, Expose (two faces) | Flux through a film or cell wall: permeability, D, S | PROT-PERM-01 | M3 |

**DESIGN (INV-SUB-06).** The kernel count is closed at **7** and ratcheted by xtask. Adding an eighth is a
schema-version event that needs an ADR, a consumer, and a journey step (IW-01). **G-PROT-02** (new): xtask fails if
the `Kernel` enum, the kernel registry or the dispatch table differ in size, or if any `fchem-protocol` source file
names a protocol code (`PROT-*`) or a flagship (INV-SUB-05); month 4 (M1). **INV-PROT-01** (new): kernels contain no
constitutive law and no protocol-specific branch; every physics value comes from a provider that declares its
validity domain.

### 23.3 The virtual instrument library

Every card is `InspiredBy` the named standard family; designations and editions are **[U]** (B3 §6.4; X4 #25). Keys
follow §30 (R1 §4.2); keys marked † are new and owned by Part V. "Refuses" lists the typed refusal the card fires.

| Instrument | PROT ids · kernel | Measures (keys) | Physics provider (rung / law) | Extraction | Refuses | Phase |
|---|---|---|---|---|---|---|
| **DSC** | PROT-DSC-01 Tg heat–cool–heat; PROT-DSC-02 PCM melt/crystallisation; PROT-DSC-03 PCM N-cycle · `thermal_scan` | `tg_dsc_midpoint`, `tg_dsc_onset`; `latent_heat_fusion`, `melting_onset_temperature`, `crystallization_onset_temperature`, `supercooling_degree` (axes `heating_rate`, `cooling_rate`, `thermal_history`, `specimen_mass`, `scan_rate`, `cycle_index`, `capsule_state`) | PCM: worker `PcmComposite` enthalpy coordinate and Avrami/Nakamura crystallisation (E019; C079). Tg: SR1a group contribution and SR1b Tg(p), Prior/Rank only (§14–§15) | HalfStepCpMidpoint, OnsetTangent, PeakIntegral with declared baseline | Absolute Tg without a calibration record; MD-rate Tg compared with DSC-rate Tg without a shift card (FCHEM-PROT-RATE-EXTRAPOLATION; CGX-03 vii) | M1 |
| **TGA** | PROT-TGA-01 · `thermal_scan` (mass channel) | `mass_change` with `temperature`, `atmosphere`; mass-loss onset† | Kinetics via `fchem-thermo-bridge` → fs-thermochem (Troe/Lindemann falloff exist at runtime, DR-X4-5); no specified polymer-degradation closure today | OnsetTangent on mass | Every virtual TGA until a degradation closure card is admitted; measured ingest works | M2 (measured); virtual later |
| **DMA** | PROT-DMA-01 isothermal frequency sweep (shear); PROT-DMA-02 temperature ramp at fixed f (tension) · `oscillatory_sweep` | `storage_modulus`, `loss_modulus`, `loss_tangent`; `tg_dma_tan_delta_peak`, `tg_dma_loss_modulus_peak`; `wlf_c1`, `wlf_c2`, `wlf_reference_temperature` | Worker fs-material `visco` (generalised Maxwell, fractional Zener) through `LoweredModel::modulus_checked`, and `thermovisco` WLF/Arrhenius shift; SR1b plateau G = νRT for Rank shifts (DR-X4-12) | TanDeltaPeak, LossModulusPeak, ValueAt{f, T} | Out-of-band ω (`FS-MAT-VISCO-OUT-OF-BAND`, only via the lowered model, DR-X4-4); a T-sweep through Tg (no glass plateau in `thermovisco`, UA-22; FCHEM-PROT-THROUGH-TG); a fit replay outside its source mode (FCHEM-PROT-FIT-SCOPE; A-3); PU spectra under `varnish_*` keys (DR-X1-9) | M1 |
| **Rheometer** | PROT-RHEO-01 parallel-plate oscillatory, isothermal cure · `oscillatory_sweep` | `storage_modulus`, `loss_modulus` vs cure time; gel time† | SR1b network statistics (Flory–Stockmayer, Macosko–Miller gel point) over cure kinetics via the bridge (integer orders with explicit catalysts are expressible; meta §8 item 4) | ValueAt; G′/G″ crossover reported as a convention, not a gel criterion [U] | Gel time from a crossover without a declared convention; cure kinetics outside the bridge's expressible forms (UA-07) | M2–M3 |
| **Probe tack** | PROT-TACK-01 contact, dwell, withdraw · `contact_transient` | `probe_tack_max_stress`, `probe_tack_work` (axes `probe_material`, `contact_time`, `contact_pressure`, `debond_rate`, `contamination`); failure mode and residue as categorical outputs | **None.** fs-tribo excludes normal adhesion and adhesion-driven contact-area evolution (`fs-tribo/CONTRACT.md:2016-2020`; DR-X4-7). `fchem-tack-screen` in `fchem-rung-meso` is a screen, not a provider | MaxForcePerArea, WorkPerOriginalArea | **Every virtual run**: FCHEM-PROT-NO-ADHESION-LAW with next action `lab.sheet PROT-TACK-01`. Measured and Shadow Lab traces are accepted | M1 (record format + refusal); M2 ingest |
| **Contact temperature / effusivity** | PROT-TOUCH-01 initial contact (T_c, q(t) over a short dwell); PROT-TOUCH-02 sustained absorption (heat absorbed over a session dwell) · `contact_transient` | `contact_temperature`, `contact_heat_flux`, `effusivity` (axes `contact_time`, `initial_temperatures`, `contact_condition`) | Worker fs-thermal enthalpy conduction with `PcmComposite` (DR-X2-15); SR2 composite k and effusivity bounds (Hashin–Shtrikman, Maxwell–Eucken; §16) | ValueAt{t}, IntegralOver{0..t_dwell} | Homogenised foam predictions near 1 s, where heat penetration depth is comparable to cell size (C111, C112): flagged `out-of-domain`; perception claims (OPEN-GYM-04) | M1 (`J0-touch`) |
| **Compression set, ISO 815-1 family** | PROT-CS-01 · `load_unload` | `compression_set_iso815_1` (axes `method_variant`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature`) | Physical part: Prony recovery (GF-03) and, from M2, a cellular-law adapter in `fchem-laws`; chemical set (network rearrangement, C086): no verifiable model | CompressionSet{convention}; basis convention **[U]** (DR-X1-11) | Permanent set from a pure Prony solid (`mechanism-incomplete`; GF-03); chemical set refused; pooling with PROT-CS-02 | M1 (physical, flagged) |
| **Compression set, ISO 7214 family** | PROT-CS-02 · `load_unload` | `compression_set_iso7214` (same axes) | As PROT-CS-01 | As PROT-CS-01, its own convention | As PROT-CS-01. A separate key, so values can never pool (DR-X1-11) | M1 |
| **Compression-set recovery series** (added for J-A-04, §38.6) | PROT-CS-03 recovery series, dry against humid · `load_unload` after `isothermal_hold` | `compression_set_iso815_1` or `compression_set_iso7214` as a recovery-time series (axes as PROT-CS-01/-02, plus RH) | As PROT-CS-01; no moisture shift for foam viscoelasticity in `fchem-laws` (OPEN-WEDGE-07) | As PROT-CS-01/-02, each in its own convention | Pooling across conventions; a humid-recovery prediction while no moisture shift is admitted (OPEN-WEDGE-07) | M2 |
| **Firmness (CFD)** | PROT-CFD-01 · `load_unload` | Compression force deflection at declared strains† | SR2 cellular scaling (endpoint or refuse, CG3-08); Gibson–Ashby forms [U] | ValueAt{strain} | No cellular-solid law in FrankenSim (E037) until the `fchem-laws` adapter is admitted | M2 |
| **Humidity / thermal aging chamber** | PROT-AGE-01 damp heat ("85/85"-style [U]); PROT-AGE-02 dry heat; PROT-AGE-03 contact-medium exposure (artificial sebum card, OPEN-GYM-03); PROT-AGE-04 cycling; PROT-AGE-05 dry-and-retest, dry-control arm mandatory (E092; added for J-B-05, §39.7) · `isothermal_hold` | **No observable.** Produces a `StateCheckpoint`; always composed with a readout card | `fchem-durability` with three separate state variables (water uptake, irreversible scission, non-volatile migrant; C067); kinetics only via the bridge (ADR-010; D-007) | — | "Years" as an observable (INV-GYM-09); service equivalence (FCHEM-DUR-SERVICE-LIFE; MR47); extrapolation below the lowest tested temperature (C042) | M2 |
| **Sorption** | PROT-SORP-01 water-vapour uptake at stated RH and T; PROT-SORP-02 oil/medium immersion uptake · `mass_tracking` | `mass_change` (axes `medium`, `time`, `temperature`); equilibrium uptake†; apparent D† | Fick with partition; D and S from cards or rungs; film diffusion law `fchem-rung-meso` fallback (UA-23); MD-derived D only by owner ruling (D-001; OPEN-OWN-04) | PlateauMass, SqrtTimeSlope (Fickian assumption declared) | Non-Fickian traces: the D fit is refused, the trace kept; partition from δ without a declared model | M2 |
| **Solubility / Hansen** | PROT-HSP-01 swelling in a declared solvent panel; PROT-SOL-01 sol fraction by extraction · `mass_tracking` (Extract) | `sol_fraction`, `extractables_fraction` (axes `solvent`, `extraction_time`, `method`); swelling ratio†; fitted δ_d, δ_p, δ_h† | SR1a δ by group contribution (Fedors, Hoy, van Krevelen; Prior/Rank; B2 §5.1); SR1b sol fraction (Macosko–Miller; `J0-network`); swelling magnitude needs chain-length-asymmetric Flory–Huggins (UA-08) | Fixed-basis extracted mass; sphere fit with a declared algorithm [U] | Absolute swelling and χ from δ without a declared model; sol fraction stated as an action (DR-X1-6) | M1 (sol fraction, Prior); M2 |
| **Migration / extractables** | PROT-MIG-01 · `mass_tracking` | `extractables_fraction`, surface mass gain† | Film migration fallback in `fchem-rung-meso` (UA-23) | PlateauMass | Migration ranking without a δ mismatch source | M2 |
| **Permeation / cell gas** | PROT-PERM-01 · `diffusion_cell` | Permeability, D, S† | Worker fs-porous (food-oriented, E024); Fick/Darcy with measured parameters | Steady flux | Foam cell-gas diffusion without measured gas, skin and morphology inputs (meta §1.2) | M3 |
| **Calorimetry [M]** | PROT-CAL-01 isothermal reaction calorimetry (cure exotherm) · `thermal_scan` / `isothermal_hold` | Reaction enthalpy† | fs-thermochem via the bridge for tabulated species; prediction of new reaction enthalpies needs SRM-QM [M] (§18) | IntegralOver | Every virtual prediction until the SRM-QM gate passes | ≥ M3 |
| **Spectroscopy [M]** | PROT-SPEC-01 IR marker-band tracking (hydrolysis, oxidation markers; C091) · **no kernel** | Band-ratio markers† | Measured only. A virtual spectrum needs SRM-QM and an eighth kernel, which is a ratchet event (INV-SUB-06) | Band ratio with a declared baseline | Every virtual run (FCHEM-PROT-KERNEL-CLOSED) | Measured ingest M2; virtual ≥ M4 [M] |

**DESIGN.** A third flagship adds cards, task files and journeys in `data/`, never a kernel or a crate (INV-SUB-05;
§37). **G-PROT-03** (new): `protocol.check` passes on every card before its first run — extraction rules reproduce
every labelled trace, units and boxes admit, the acceptance box is finite, and the standard relation is `InspiredBy`
unless a pinned, licensed edition exists (**INV-PROT-02**, new; FCHEM-PROT-CONFORMANCE-UNPINNED); month 4 (M1).

### 23.4 Probe tack is the acceptance endpoint; G′ is a screen

**FACT.** The Dahlquist criterion is a pressure-sensitive-adhesive wetting screen against rigid probes; its 0.1 MPa
figure is a shear G′ threshold (C069; E040 [U]). Whether G′ near 1 Hz at 32–37 °C orders perceived tack on oil-exposed
soft-touch films is an open question (C070), and probe-tack studies report different determinants for maximum stress
and debonding energy [U] (X4 #24). No upstream owner computes normal adhesion (DR-X4-7).

**DESIGN (D-006 default).** The no-tack atom's acceptance key is `probe_tack_max_stress` or `probe_tack_work` from
PROT-TACK-01, or the atom is Indeterminate with a typed refusal. G′ against the Dahlquist line is reported as a
covariate on every tack-relevant verdict and may appear in a view labelled "Rank screen, unvalidated". It never
removes a candidate from a campaign and never accepts (**INV-GYM-17**, new; G-DUR-01 = A-5). **HYPOTHESIS BET-10**
(meta): G′ orders probe tack on oil-exposed films; tested by paired DMA and probe tack on ≥ 8 films, powered per D-004.

### 23.5 Gates on protocols

| Gate | Claim | Threshold (TARGET) | When |
|---|---|---|---|
| G-GYM-01 | Known answers | GF-01 (Prony DMA: E′ = 5.5 MPa, E″ = 4.5 MPa, tan δ = 0.81818), GF-02a (PCM DSC integral 240 kJ/kg), GF-02b (contact 26.5 °C over a declared early-time window), GF-03 (CS = 0.3894) within tolerance on C1 | month 4 (M1) |
| G-GYM-02 | Parity, as amended by DR-X4-8 | `hongda-pu65-deng2025-prony-reference` gives **source-bound evaluator parity only** (it is an axial Prony fit, not a raw trace); both extraction backends agree bit for bit on independent *synthetic raw* traces (PO-GYM-05); real parity waits for a licensed raw trace with a matching method | month 4 (M1) |
| G-PROT-01 | A-3 and A-8 | Prony evaluation reproduces the Hongda fit; a 32–34 °C shear query on it refuses; GF-01's out-of-band negative control refuses through `LoweredModel::modulus_checked` | month 4 (M1) |

**Failure modes.** A card silently changes extraction convention (closed by hashing and FCHEM-PROT-MUTATED); a kernel
grows a protocol branch (G-PROT-02); an instrument card hides material error inside instrument terms (named budget
terms); a fitted card is replayed as if it were raw data (G-GYM-02 as amended); a card claims conformance to a text
nobody licensed (INV-PROT-02).

**J-A and J-B.** J-A needs PROT-TOUCH-01/02, PROT-DSC-02/03, PROT-DMA-01 (slow recovery near skin temperature),
PROT-CS-01/02 and PROT-CFD-01. J-B needs PROT-DMA-01/02, PROT-DSC-01, PROT-TACK-01, PROT-AGE-01/03, PROT-SOL-01,
PROT-MIG-01 and PROT-SORP-02. The coating's acceptance endpoint is measured-only today, and the plan says so.

## 24. Specimens, exposure histories and state checkpoints in the gym

| Identity (owner `fchem-specimen`, R1 §4.1) | Binds | Gym rule |
|---|---|---|
| `SpecimenRef` | Lot, recipe revision, realised route receipt, geometry/stack, cut, parent links | **DESIGN.** A virtual specimen is `synthetic: true` and binds `CandidateDesign`, nominal route, solver versions and seed; it has no lot |
| `ExposureHistoryId` | Ordered T / RH / medium / strain / recovery / cycling segments | **DESIGN.** Order-sensitive: wet→hot ≠ hot→wet (G-ID-01) |
| `StateCheckpointRef` | Time, age reference, parent hash, reservoirs and fields, schema | **DESIGN.** Every readout binds to a realised checkpoint and its receipt, not to a protocol hash |
| `ObservationRef` | Raw artefact, specimen, method and revision, instrument and calibration, condition trace, censoring, use rights | **DESIGN.** Measured only; a simulated trace never qualifies (NL-05) |
| `MaterialStateId` | (chemistry, phase, process, revision) | **FACT/DESIGN.** Specimen and history never enter it (R1 §4.1; DR-X5-13) |

### 24.1 How specimens are created

- **Virtual.** `specimen.new` takes a `CandidateDesign` = (`FormulationId`, `ProcessRouteId`), a geometry class and a
  mandatory conditioning stage (FCHEM-PROT-NO-CONDITIONING). Stochastic (C3) rungs get sibling specimens with distinct
  seeds; the replicate set is the pairing unit. Same inputs, versions and seed give the same `SpecimenRef` (C1 replay).
- **Measured.** Created only by `ingest.observation` (owner capability `ingest:admin`) from a lab sheet or an open raw
  dataset. Specimens for a sealed prediction carry nonces `nonce_i = H(seal_hash ‖ i)` printed on the sheet and
  required at ingest (IW-09). Replicates, cuts and aged or recovered twins keep lineage and block ids (B4 §3).
- **Foil.** Foil cards (§28.1) create `foil: true` specimens that are never candidates (**INV-GYM-15**, new).

### 24.2 Exposure histories are ordered

**FACT.** In B4's constructed state `(m, s)` with `wet(m,s) = (1,s)` and `hot(m,s) = (m, s + m/2)`, wet→hot from (0,0)
gives (1, ½) and hot→wet gives (1, 0). Both histories have one wet and one hot interval, so any additive dose assigns
them the same value (B4 §2; ADJ_cc2 premise 2). Same nominal ambient RH need not imply the same specimen moisture
(X4 §2 C).

**DESIGN.** An `ExposureHistory` is a list of segments; its identity hashes the list in order. Exposure protocols
(`isothermal_hold`) append segments and produce checkpoints. Requirements name exposure *routes*; runs bind realised
ones.

```rust
pub struct ExposureSegment { pub kind: SegmentKind,            // Thermal | Humid | Medium | Strain | Recovery | Cycle
                             pub setpoints: Trajectory, pub realised: Option<TraceHash>,  // measured trace if any
                             pub boundary: Boundary,             // liquid | vapour; face; oxygen availability
                             pub clock: ClockBound }             // exact or bounded start/end
pub struct StateCheckpoint { pub at: Qty<S>, pub age_ref: AgeRef, pub parent: Option<StateCheckpointRef>,
                             pub slots: StateSlots,               // water uptake, scission, non-volatile migrant (C067),
                                                                  // PCM charge state, cure state, set strain ...
                             pub unknown: Vec<(SlotId, UnknownReason)> } // no implicit zero (B4 §3)
```

### 24.3 How protocols consume checkpoints

1. A run takes `(specimen, start checkpoint)` and returns an end checkpoint. Readout cards report at a condition point
   of the run; exposure cards report only the new checkpoint.
2. The requirement form `(obs PROT-DMA-01 storage_modulus :after damp-heat-route)` resolves at run time to the end
   checkpoint of a specific, completed exposure receipt on the same specimen lineage. An aborted run, another lot or a
   different recharge state can never satisfy the binding (X4 §2 C). **INV-GYM-13** (new): every readout binds to a
   realised checkpoint and receipt, and every cache key includes the full checkpoint hash.
3. Rung inputs are `SlotClaim`s whose subject is `(CandidateDesign, Option<StateCheckpointRef>)`; a slot whose consuming
   law is state-sensitive (WLF T_ref, M_c after aging) refuses `None` (DR-X1-5).
4. The card's `state_effect` decides lineage. `Destructive` (compression set, extraction, TGA) ends it; replicates are
   siblings. `Perturbing{slots}` (DMA temperature ramp anneals; probe tack contaminates the surface) names the slots it
   changes. The default is `Perturbing` of every slot; `NonPerturbing` must be justified on the card.

**Gate.** **G-ID-01** (A-4): wet→hot and hot→wet specimens under one protocol hash produce distinct readout bindings and
cache keys; month 6 (M1, the identity-collision exit of G-WEDGE-01).

**Failure modes.** History collapsed to a dose (G-ID-01); ambient RH used as specimen moisture (separate slots);
a PCM touch readout that ignores whether the capsule recharged (B4's toy: available latent capacity 1 versus 0 at the
next contact); a readout pooled across checkpoints (INV-GYM-13); a virtual specimen mistaken for a lot (synthetic flag).

**J-A and J-B.** J-A needs the PCM charge slot between touches and DSC before and after compression cycling (C091). J-B
needs order reversal, dry-and-retest with a dry-control arm, oil versus no-oil at matched activity, and separate
reversible-uptake and irreversible-scission slots (C091, C067; B4 §3).

## 25. Tasks, requirements, verdicts and null comparators (Arena)

| Element | Decision | Source |
|---|---|---|
| `TaskId` | **DESIGN.** Hash of decision, requirements and requested authority; any change of atom, scale, box, tolerance, extraction rule, duty or null set is a new task | R1 §4.1; INV-GYM-03 |
| Requirement language | **DESIGN.** Atoms over protocol observables, quantified over finite declared grids of conditions and manufacturing tolerances, tri-state | B3 §6.7; IW-30; X4 §4 |
| Thresholds | **OPEN-OWN-11.** Owner thresholds are blank by default; the task runs bounds-only and every verdict is Indeterminate | IW-21; meta §6 item 11 |
| Acceptance | **DESIGN.** The verdict, computed with the full eight-term budget; an optimiser's objective never decides | INV-GYM-01 |
| Nulls | **DESIGN.** NULL-0/1/2 on every scored claim; NULL-R only on rule-undecidable within-class pairs | DR-X2-08; ADR-009; IW-11 |
| Tack | **DESIGN.** Probe-tack endpoint for acceptance; Dahlquist G′ only a screen | DR-X4-7; D-006 |

### 25.1 The task file and `TaskId`

```rust
pub struct TaskFile {                    // .fctask; canonical JSON; TaskId = fchem:task:<hex64>
    pub decision: DecisionStatement, pub requested: UsePermission,          // §6 use permission
    pub endpoints: Vec<EndpointContract>, pub duties: Vec<DutyCardRef>,     // §9, §30; handheld-device-v1, cushion-v1
    pub requirements: Vec<Requirement>, pub thresholds: Vec<ThresholdSlot>, // Set{qty, source} | Unset (OPEN-OWN-11)
    pub nulls: NullSet, pub gap_ladder: Vec<LadderStep>,                    // NULL-0/1/2 always; ladder per requirement
    pub preanalysis: Option<PreAnalysisHash>, pub examples: Vec<LabelledExample>, // fixed-n (§25.7); known answers
}
```

**DESIGN.** Foil-audit findings (§28.1) are keyed by `TaskId` and are not part of it; accepting a proposed clause yields
a new task with the foil's trace as a labelled example (robotics §24.20). Forbidden to agents, each as a refusal: editing
an atom, scale, box, tolerance, extraction rule or null set in place (FCHEM-GYM-TASK-MUTATED).

### 25.2 The requirement language

The S-expression view renders the canonical JSON, which stays authoritative (X4 §2 D; OPEN-GYM-10).

```
Requirement ::= "(requirement" Id Atom+ Verdict Example* ")"
Atom    ::= "(atom" Id Cmp (":scale" Qty | ":exact") [":duty" DutyId] ")"
Cmp     ::= "(" (">" | ">=" | "<" | "<=") Obs (Qty | "(threshold" SlotId ")") ")"
Obs     ::= "(obs" ProtocolId Key [":after" RouteId] ")"          ; readout bound to a realised checkpoint (§24.3)
          | "(delta" Obs Obs ")"                                   ; contrast against an anchor specimen (§6 ClaimForm)
Formula ::= Id | "(and" Formula+ ")" | "(or" Formula+ ")" | "(not" Formula ")"
          | "(forall-cond" Box Formula ")" | "(exists-cond" Box Formula ")"
          | "(forall-tol" Tol Formula ")"                          ; manufacturing tolerances on controlled inputs (IW-30)
Box     ::= "(" ( "(" Axis Qty Qty ":grid" Nat [":log"] ")" )+ ")" ; finite, declared condition grid
Tol     ::= "(" ( "(" Knob Qty Qty ":grid" Nat ")" )+ ")"          ; e.g. (index -2 +2 :grid 3), (cure-T -5K +5K :grid 3)
Verdict ::= "(verdict" Id Formula ")"
```

### 25.3 Semantics (tri-state, scale-normalised)

**DESIGN.** ρ(atom) = (lhs − rhs)/s, oriented so ρ > 0 means satisfied; scales make G′ in MPa and Tg in K comparable
under min and max (robotics ADR-ARENA-03; GF-06). Each atom's verdict comes from `assess_requirement` (§22.3).

| Operator | Satisfied when | Violated when | Otherwise | Margin |
|---|---|---|---|---|
| atom | Compliant | NonCompliant | Indeterminate (exact touch included) | ρ |
| `and` | all Satisfied | any Violated | Indeterminate | min ρ |
| `or` | any Satisfied | all Violated | Indeterminate | max ρ |
| `not` | operand Violated | operand Satisfied | Indeterminate | −ρ |
| `forall-cond`, `forall-tol` | every grid point Satisfied | any point Violated | Indeterminate | min over grid |
| `exists-cond` | any point Satisfied (witness attached) | every point Violated | Indeterminate | max over grid |

**DESIGN.** Quantifiers range over the declared grid only. A claim about the continuous box needs an fs-ivl enclosure
result (OPEN-GYM-08). **GF-09** (new, known answer; X4 §4): for m(x) = (x − ½)² − 1/100, the grid {−1, 0, 1} gives
margins {56/25, 6/25, 6/25}, all positive, while m(½) = −1/100. The verdict over the grid is Satisfied and is printed as
"Satisfied on grid G"; a request to report it as satisfied on [−1, 1] is refused (FCHEM-GYM-GRID-SCOPE). Uncertainty
shared between atoms is not used to tighten a conjunction; each atom carries its full budget (conservative).

**DESIGN.** `forall-tol` ranges over declared manufacturing tolerances of the *controlled* inputs (weighing error per
component, index ± points, cure temperature ± K, film thickness ± %); a candidate that passes is "robust-satisfied"
(IW-30). It differs from the `parameter-sensitive` detector, which perturbs card uncertainty (§28.3). Tolerance values
are owner- or process-defined [U]; without them `forall-tol` is not evaluated and "robust-satisfied" is never printed
(**OPEN-GYM-13**, new).

### 25.4 Duties, templates and owner thresholds

**DESIGN.** Templates cover tack, soft feel, touch cooling over a dwell, cooling duration and recharge, firmness,
compression set and latent-heat retention (IW-21). Duty cards name use scenarios: skin temperature, sebum medium,
contact pressure and daily dwell for `handheld-device-v1`; body heat flux, load and cycles for `cushion-v1` (IW-20).

**OPEN-OWN-11 (fail-closed default).** Thresholds are `Unset` and the task runs **bounds-only**: each atom reports the
enclosure of its observable at the binding point and Indeterminate, with `ThresholdUnset{slot}` as a flipping unknown;
qualification and lab spend are refused (FCHEM-GYM-THRESHOLD-UNSET). An owner ruling fills the slot and makes a new task.

### 25.5 Null comparators

**DESIGN.** Every scored claim reports its strongest null arm beside it. A claim that does not beat it is printed as not
beating it. Nulls are computed by `fchem-arena` (ADR-009) through the **same** protocol, requirement and budget pipeline,
with equal access to source data, continuum laws, costs and refusal policy (X4 §3). A null that cannot predict a cell
records "no prediction" in its own column; it is never dropped (**INV-GYM-16**, new).

| Arm | Definition | How it is computed | Applies | Source |
|---|---|---|---|---|
| **NULL-0** lookup | Nearest admitted card by material class, or the class median of the calibration set | `Backend::Virtual{rung: Lookup}` through the kernel; replay of the card at the protocol conditions; out-of-domain if the card lacks the axis | Every scored claim; at slot level it is B2's per-slot comparator R∅ (family nearest neighbour) | B5 §5.3; B2 H-B2-A |
| **NULL-1** additive | Linear rule of mixtures for k, ρ and c_p with no latent plateau; Fox-only Tg with no WLF, frequency dispersion or cellular scaling | Closed-form, on the same `CandidateDesign` | Every scored claim | B5 §5.3 |
| **NULL-2** frozen scalar | Room-temperature c_p and k, static modulus; FrankenSim's frozen-c_p causal negative | Closed-form | Every scored claim on a T-, f- or phase-dependent observable | B5 §5.3 (`MATERIAL_DATA_EXPANSION_PLAN.md:89-92`) |
| **NULL-R** rule of thumb | A sourced pack of formulator rules, e.g. "never use ester polyols in humid environments" | The rule is applied to each pair; pairs it decides are removed from the scored set | **Only** pairs the rule cannot decide: same linkage class differing in M_c, index, catalyst residue or plasticizer M_w | DR-X2-08; IW-11 |

**DESIGN.** Where a rung contradicts a NULL-R rule, the output flags it and names the slot that drove it (IW-11).
Per property family, the claims registry publishes the share of decisions where a bottom-up rung changed the outcome
against the best null (IW-16); a family with none over a declared window opens the K1 / KILL-WEDGE-02 review. Rule
packs are data with a citation per rule; an unsourced rule is not admitted (**OPEN-GYM-11**, new).
**G-GYM-12** (new): on a planted battery, every cross-class pair and every within-class pair the rule decides is
excluded from NULL-R scoring and the rest are scored; an always-defer screen does not pass; month 12 (M2).

### 25.6 Verdicts and scorecards

**DESIGN.** A scorecard is a table of verdict cells (candidate × requirement) and run outcomes, with intervals, and no
single scalar unless the task defines one (robotics §24.8).

| Column (exactly one per cell, INV-GYM-04) | Meaning |
|---|---|
| `satisfied`, `violated` | Binary verdicts, with margin and binding point; `violated` broken down by binding atom |
| `indeterminate` | With flipping unknowns, each with gap, minimum flip effect and action class |
| `invalid`, `out-of-domain`, `refused` | Numerical fault or CG0 audit failure (a study error, weight zero in fits); a rung could not speak (axis named); not admitted (code listed) |

Each null arm gets a parallel set of the same columns plus `no-prediction`. Rates are printed with two denominators
(all cells; cells not out-of-domain), and invalid and out-of-domain rates are compared between arms (X4 §4).

### 25.7 Pre-analysis plans

**DESIGN.** A comparison declares one study type and keeps it: anytime-valid (an fs-eproc e-process with bounded,
predeclared support and a conditional null) or fixed-n exact (FCHEM-GYM-STUDY-MIXED otherwise; robotics §24.12). A
fixed-n study needs a pre-analysis listing the verdicts reachable at that n and level and the power at declared
alternatives (FCHEM-GYM-NO-PREANALYSIS). Cohorts, paired loss or rank metric, effect size, tie and censoring rules and
the cluster unit are frozen before draws, with no retrospective rescoring (DR-X3-11). **FACT.** Zero-failure promotion
needs 14, 29 or 59 independent clusters for p₀ = 0.80, 0.90 or 0.95 at γ = 0.05, and exact-binomial power is
non-monotone in n (C130). Twenty pairs is a pilot floor, not a powered design (X4 §2 E).

### 25.8 Worked atoms for the flagships (DESIGN; numbers synthetic)

- **J-A touch (`TASK-J-A-01-02`).** `(forall-cond ((t_dwell 1s 60s :grid 4 :log)) (atom cool (>= (obs PROT-TOUCH-02
  absorbed_heat_dwell†) (threshold q-min)) :scale 1kJ/m2))` plus a compliance atom from PROT-DMA-01 (§28.1 shows
  why). With `q-min` unset the verdict is Indeterminate and the enclosure is printed. PROT-TOUCH-01's T_c is scored in
  its own task, TASK-J-A-01-01, separately labelled (C095; §38.5).
- **J-B no-tack (`TASK-J-B-02-01`).** `(forall-cond ((T 15C 40C :grid 6)) (atom no-tack (<= (obs PROT-TACK-01
  probe_tack_work :after sebum-route-1) (threshold w-max)) :scale 1J/m2))`. A candidate with only virtual records gets
  Indeterminate with flipping unknown `NoAdhesionProvider` and the cheapest action `lab.sheet PROT-TACK-01`. Its G′ at
  1 Hz is shown as a covariate in the "Rank screen, unvalidated" view (§23.4).

**Gates.** G-GYM-04 (§22.5); G-GYM-12 (§25.5); G-DUR-01 (A-5, §23.4); **G-CLM-01** (B3 GATE-CONTRAST-01): per property
family, a powered grouped rank test on held-out measured pairs inside one edit class, with a separate magnitude gate
for numeric threshold use (DR-X3-11, X4 §2 E); month 18 (M3). **KILL-GYM-03** (KILL-CONTRAST): if G-CLM-01 fails after
one repair cycle, contrasts are advisory ordinal only and cannot discard candidates.

**Failure modes.** A threshold invented by an agent (unset slots are typed); a verdict computed from a point estimate
(INV-GYM-01); nulls handicapped by narrower data access (equal-access rule); NULL-R scoring a cross-class pair (G-GYM-12);
a "satisfied" grid read as a continuous-box claim (GF-09); tack accepted by modulus (INV-GYM-17).

**J-A and J-B.** J-A's cooling has two endpoints until the owner rules (C095). J-B's tack atom is honestly Indeterminate
today; the plan's output for it is a measurement plan, which meta §7 calls the honest result, not a failure.

## 26. Studies, the Study IR and design campaigns

| Element | Decision | Source |
|---|---|---|
| `StudyId` | **DESIGN.** Hash of candidate assignment, model (rung chain and slot claims) and attempt; separate from `ProtocolId` (procedure), `TaskId` (decision) and `RunReceipt` (what executed) | X4 §2 D; R1 §4.1 |
| Study IR | **DESIGN.** `fchem-ir`: canonical JSON AST plus JSON Schema and a generated catalog; **no** fs-ir or fs-session link | DR-X4-13 |
| Lowering | **DESIGN.** A closed opcode set; worker work lowers to `FCHEMWK` request kinds (≤ 12); unknown operations refuse | B1 I-W4; INV-SUB-06 |
| Action space | **DESIGN.** Formulator-native knobs on `CandidateDesign`; achieved state is a prediction, never an action | IW-05; DR-X1-6 |
| Optimisers | **DESIGN.** Native mixture-simplex DOE and grids at M1; fs-bo only through the worker from M2; annex adapter for rivals | meta §4; FD-12 |

### 26.1 What a study is

**DESIGN.** A study is a committed, admitted program for one purpose: a single run, a battery, a paired comparison
(§25.7) or one campaign step (§26.5). It carries the Five Explicits (§29.3), an idempotency key and a budget; its
identity excludes its supplied id and normalises versions (X4 §2 D). The ledger records the body, the `study.estimate`
result and every receipt, so `study.explain` walks from a verdict back to cards, seeds and versions (FrankenSim §11.2).

### 26.2 The Study IR

**FACT.** fs-ir's catalog `SigType` is a closed vocabulary and its lowering table is held set-equal to its verb registry
(`fs-ir/CONTRACT.md:962-994`), so chemistry nouns cannot live there without upstream schema events. fs-ir's closure is
34 crates including fs-exec, fs-ledger, asupersync and fsqlite; fs-session links fs-exec and fs-ledger (DR-X4-13).

**DESIGN.** `fchem-ir` is therefore a local canonical JSON AST with a JSON Schema, static admission, a catalog generated
from code, and lowering to a closed opcode set. It copies fs-session's identity and structured-error *pattern*, not its
code. A domain-extension namespace in fs-ir is upstream ask UA-21; the S-expression syntax waits until it round-trips
with identical semantics (**OPEN-GYM-10**, new; default JSON only).

| Opcode (closed set, ratcheted, INV-SUB-06; TARGET count 8) | Does | Lowers to |
|---|---|---|
| `specimen.bind` | Resolve or create a specimen and its start checkpoint (§24) | in-process (`fchem-specimen`) |
| `rung.eval` | Evaluate a Cx-free SR0–SR2 rung; emit `SlotClaim`s | in-process |
| `exposure.apply` | Run `isothermal_hold` stages; emit a checkpoint | in-process kernel, physics via the bridge or worker |
| `protocol.run` | Run one card through its kernel | in-process kernel; continuum physics via `worker.call` |
| `worker.call` | One batched `FCHEMWK` request (specimen, checkpoint, protocol, inputs by hash, seed, determinism, budget) | worker request kind (§43) |
| `assess` | Requirement verdicts and null arms for a record set | `fchem-arena` |
| `detect` | Detectors on declared finalists (§28.3) | `fchem-gym` |
| `emit` | Records, receipts and passports to the ledger | `fchem-ledger` (single writer, via `fchemd`) |

**Admission** (all before execution, each failure a typed refusal with ranked repairs): schema validity; dimensions and
semantic quantity kinds through fs-qty, including affine-temperature and basis confusions (FrankenSim §11.5); every op
carries the Five Explicits; capability sufficiency; envelope ≤ RULE 1.1; a `study.estimate` result exists and fits the
remaining budget (FCHEM-GYM-ESTIMATE-REQUIRED); opcodes in the closed set (FCHEM-GYM-OPCODE-UNKNOWN); worker request
kinds within the cap. An unsupported assay or an unequal source state, traced IR → worker → reply, refuses without
labelling a model trace as an observation (**G-WK-03** = A-6; month 6, M1).

```json
{"schema":"fchem.study/1","purpose":"run","idempotency_key":"k:6f2e…","explicits":{"units":"si+formulator/1",
 "seeds":{"root":"0x5EED0007"},"budget":{"wall_s":900,"mem_gib":4,"threads":4,"lab_tests":0,"alpha":"0"},
 "versions":{"stack_lock":"b3:91c4…","corpus":"b3:2a07…"},"capabilities":["run:virtual"]},
 "body":[{"op":"specimen.bind","candidate":"fchem:candidate:4d1a…","conditioning":"cond-23C-50RH-v1"},
  {"op":"protocol.run","protocol":"PROT-TOUCH-02","backend":"worker"},{"op":"assess","task":"TASK-J-A-01-02"},
  {"op":"emit"}]}
```

### 26.3 Design campaigns over `CandidateDesign`

| Action family | Examples | Constraints (DESIGN) |
|---|---|---|
| Formulation | Ingredients from admitted catalogue cards (role, functional-group inventory per mass as an interval, licence tier; IW-27); fractions on the exact simplex | Formulator units are semantic kinds with conversion receipts: OH number, NCO %, equivalent weight, isocyanate index with water and amines counted, pphp, 2K mix ratio (IW-05). Fractions close exactly. Minimum effective fraction derived from documented support and sensitivity, not a global floor (X4 §4; FCHEM-GYM-MIN-FRACTION). Mixing rules need their interaction parameters (FCHEM-GYM-INTERACTION-PARAMS) |
| Process route | Cure schedule T(t), post-cure, foaming level, film thickness | Bounded by route cards; closed-loop control only in the annex |
| Evidence | Protocol, rung, refinement, replicates, model-form variant, `predict.seal`, `lab.sheet`, STOP | Priced by `study.estimate` and by lab-test counts |
| **Never an action** | Crosslink density, M_c, molecular weight, conversion, sol fraction, morphology | Predicted outputs or constraints (DR-X1-6; **INV-GYM-14**, new; FCHEM-GYM-ACHIEVED-STATE-EDIT) |

**DESIGN.** De novo structures outside the catalogue run in an exploratory lane at NoClaim or Prior authority and get
no lab sheet without a sourcing record (IW-27). That answers B5's pre-mortem PM-5: optimisers inventing unsynthesisable
repeat units where a group-contribution method extrapolates linearly (B5 §7).

### 26.4 Optimisers and robustness

- **M1 (no fs-bo; meta §4).** Native, deterministic designs: mixture-simplex designs over exact rationals
  (simplex-lattice and simplex-centroid families [U]), factorial grids over process knobs, exhaustive enumeration of
  small catalogue spaces. Class C0 or C1.
- **M2 onward.** fs-bo through the worker only (Tier B, FD-12, after the R002 probe). Every surrogate optimum is
  re-evaluated on the physics rung; a gap above the surrogate's band sets `surrogate-exploited` (CGX-05).
- **Rivals.** The annex bandit adapter lets external optimiser stacks drive whole studies; their identity is recorded
  as untrusted provenance and `fchemd` stays the stepping authority (B3 §6.13). **KILL-GYM-05** (KILL-RLPROC): no
  process-control task beats a scripted schedule plus BO over schedule parameters by ≥ 10 % in requirement margin at
  equal compute → the annex shrinks to the bandit adapter.
- **Objective versus acceptance.** Any objective may drive search (default: smoothed ρ over the grid plus cost);
  acceptance is the verdict with the full budget (INV-GYM-01).
- **Discard rule.** Reorder freely; discard only on a passed rank-agreement record for that rung and edit class
  (G-CLM-01; robotics FROB-REF-537), which is why IW-14's funnel is not the default shape.
- **Robustness.** `forall-tol` (§25.3) turns a point design into a process window (IW-30).
- **Knob-flip (IW-13).** For each violated or Indeterminate atom, `eval.knobflip` brackets the smallest change of each
  controllable knob (formulator units, catalogue bounds) that flips the margin on the cheapest admitted rung chain,
  with side effects and that chain's authority; it refuses outside the validity domain (IW-26 derivatives; §29.4).

### 26.5 The campaign loop

A campaign is `(TaskId, candidate set, budget{core_s, wall, lab_tests, α})`; its state is the verdict matrix. Each step
(1) assesses verdicts and collects each Indeterminate cell's flipping unknowns; (2) takes the gap ladder's (§27.4)
action per unknown, bound to specimen and assay; (3) lets the agent choose an action or STOP, recording both; (4)
commits and runs the study under the hard envelope with asupersync cancellation (cancel → drain → finalize; §42). It
ends when all cells are binary, on STOP, on budget exhaustion or with no admissible action; the final report lists every
Indeterminate cell with its cheapest resolving action, often `lab.sheet`.

**Mechanism discrimination.** When two mechanism cards both explain current records, the action that best separates
them is admissible. **GF-04** (B3): with Fox's 1/Tg = Σ wᵢ/Tgᵢ [U], Tg(polymer) = 300 K, Tg(plasticizer) = 200 K,
plasticizer loss from w = 0.20 to 0.10 raises Tg from 272.7 K to 285.7 K; exudation and hydrolytic scission move bulk
G′ and Tg in opposite directions and are separated by PROT-DMA-01 plus PROT-SOL-01 after PROT-AGE-01. **G-GYM-05**:
the discriminating pair is selected in ≥ 90 % of 100 seeded planted cases; month 12 (M2).

**Failure modes.** Lowering drifts from the catalog (generated catalog; closed opcodes); an optimiser edits achieved
state (INV-GYM-14); a surrogate hole wins (CGX-05); a campaign discards on an unqualified rung (discard rule); a
"robust" label without tolerance data (OPEN-GYM-13).

**J-A and J-B.** J-A's knobs: polyol and PCM capsule choice from the catalogue, PCM loading, index, blowing level; its
compliance and touch atoms run on closed-form and worker chains. J-B's knobs: polyol backbone class (ester, ether,
carbonate as separate families; OPEN-OWN-10 default), index, crosslinker functionality, catalyst, cure schedule; plateau
modulus and Tg are predicted Rank outputs, never edited.

## 27. Discovery and confirmation lanes, prediction seals, gap ladder then VOI

| Lane | Protects against | Mechanism | Grants |
|---|---|---|---|
| **Discovery** | — | Everything an agent may read: its runs, declared grids, cards, unsealed data | Nothing beyond `Estimated` |
| **Virtual confirmation** | Candidates overfitted to one grid point, parameter draw, force field or mixing rule | Commit first; α_i = α/[i(i+1)]; fresh sealed interior condition points, fresh draws of stated-uncertainty parameters, ≥ 1 reserved model-form variant; receipts only | `model-robust` ranking; may spend lab-sheet budget; never `Validated` |
| **Calibration hold-out** | Rungs fitted to the data that judges them | ≥ 25 % of measured specimens per property family sealed (CGR-02; OPEN-VV-06), plus B5 cohort rules; lineage check | Rank-agreement and calibration records toward L4 |
| **Physical confirmation** | Post-hoc fitting to lab data | Prediction seal, independent acquisition commitment, ingest, `predict.score` through `fchem-admit` | The only route to `Validated`; **deny-all today** (C145) |

### 27.1 The substrate is fs-vvreg's PartitionLedger

**FACT.** fs-vvreg is Tier A with a 5-crate, asupersync-free closure (FD-05). Its generic `CorpusDataset` (fifteen
mandatory metadata fields, `fs-vvreg/CONTRACT.md:162-169`) and `PartitionLedger` carry calibration, validation and
blind-evaluation purposes; blind data needs preregistration and a bound blind release (C034, C035). **DESIGN.**
`fchem-vv` wraps the ledger (R1 crate 26) and `fchem-gym` owns lane policy; no parallel V&V ledger is built (MOR R013).
Evaluation-only content is readable only by the confirmation service (FCHEM-GYM-SEALED-READ; INV-GYM-07).

### 27.2 Virtual confirmation

**FACT.** With independent attempts at 5 % each, fourteen null submissions give a 51 % chance (1 − 0.95¹⁴ = 0.512) of at
least one false promotion (robotics §24.13; X4 §1.1). Because 1/[i(i+1)] = 1/i − 1/(i+1), levels sum to α·m/(m+1)
after m requests (PO-GYM-02). A retry is never free: the units a test needs grow with ln(1/α_i), about 2.57× at request
10 and 5.15× at request 500 relative to one test at α = 0.05 (robotics §24.13).

**DESIGN (request i).** Commit (candidate, baseline, task, claim, study type, rule, clusters, budget) with an
idempotency key before any world exists → spend α_i atomically, once per committed request across users, retries and
cancellations → draw fresh clusters from a sealed key → run paired → answer with a receipt only (decision, index,
level, units, hash) → on close, reveal and retire the family. Amendments (X4 §4; DR-X4-10): points sharing a fitted
model, lot or solver are **one cluster** (A-7); only receipt fields leave confirmation on every surface, including
`explain`, traces and errors; a **planted positive (power) control** runs with every battery, because an always-refuse
arm passes any test that bounds only false acceptance; Unstated parameters are never randomised (INV-GYM-05).

| Gate | Threshold (TARGET) | When |
|---|---|---|
| G-GYM-07 | 2,000 simulated no-signal campaigns at α = 0.05, each with 500 adaptive retries by a scripted adversary that sees all discovery data: false promotions in ≤ 123 campaigns (Binomial(2000, 0.05) upper tail 0.0123 at 123; X4 §1.1); reused points at a constant level give > 99 % false promotion under the planted reuse driver | month 12 (M2) |
| G-GYM-10 | A-7: the gate fails an always-refuse model on the planted positive and charges shared-batch variants as one cluster | M1 planted fixture; full run month 12 (M2) |

**OPEN-GYM-06.** Sealed grid size and reserved variants. *Default:* sealed interior points at 25 % of each box's grid
density and one reserved model-form variant per law family; no `model-robust` label until one exists.
**HYPOTHESIS BET-22** (B3 BET-G4, new number): blind virtual confirmation stops chance promotions; falsified by G-GYM-07.

### 27.3 Physical confirmation: seals and the acquisition commitment

```rust
pub struct PredictionSeal { pub seq: LedgerSeq, pub hash: Blake3, pub task: TaskId, pub protocol: ProtocolId,
    pub specimen_plan: SpecimenPlanId, pub nonces: Vec<SpecimenNonce>,   // nonce_i = H(hash ‖ i), printed on the sheet
    pub rung_chain: RungChainId, pub prediction: ClaimForm, pub band: Interval, pub acquisition: AcquisitionCommitment }
pub enum AcquisitionCommitment { ExternalTimeWitness(WitnessReceipt),   // none exists in the suite (C145); UA-16
    PreAccessRegistration{ registrar: PartyId, binding: Blake3 },
    BlindedHoldout{ holder: PartyId, release: ReleaseRecord }, None }
```

**FACT.** Ordering by ledger position alone is defeatable: test first, use the results, seal a fitted prediction, then
ingest the old raw file; it passes "seal precedes ingest" (DR-X4-9). fs-vvreg states that its preregistration and
manifest hashes are "caller-supplied bindings, not proof" that an artefact predates model freeze, and a bounded search
found no authenticated registered-before witness (C145). `AdmittedColor` is capability-gated, not cryptographically
unforgeable (`fs-evidence/CONTRACT.md:1173-1175`).

**DESIGN.** INV-GYM-06 is amended: a seal precedes in ledger order the ingest that scores it, **and** the seal carries an
independent acquisition commitment that `fchem-admit` accepts. Policy P-FCHEM-ADMIT-1 accepts none of the three
commitment kinds until a witness mechanism is designed and audited (UA-16; meta §7). Until then `predict.score` runs and
reports "Estimated, sealed-scored (unwitnessed)"; it never mints `AdmittedColor`, and no L4 or `Validated` claim exists.
`predict.score` against a measurement ingested before its seal is refused (FCHEM-GYM-PRESEAL-INGEST).

| Gate | Threshold (TARGET) | When |
|---|---|---|
| G-GYM-06 | FCHEM-GYM-PRESEAL-INGEST fires on a pre-seal ingest; the seal chain replays; a reordered seal is rejected | month 9 (M2) |
| G-GYM-09 | A-1: a measurement acquired before the seal but ingested after it is refused despite valid checksum and ledger order | M1 planted refusal fixture; full run month 9 (M2) |
| G-CLM-02 | A-2: a caller-minted `Color::Validated` is rejected at every cross-pass boundary (§7) | month 2 (M0) |

**Shadow Lab (IW-08).** A lab-shaped backend answers `lab.sheet` with raw traces from a sealed hidden-truth world: model
forms different from the rungs under test, lot variation, instrument noise, censoring, failed specimens and a mechanism
switch at high stress. It exercises seal → ingest → score, the gap ladder and both confirmation lanes before any lab
exists. Worlds are data run through existing kernels, with no new physics code; provenance is typed synthetic and
`fchem-admit` refuses it (**OPEN-GYM-12**, new; default: a Shadow world may not share a law card with the candidate
chain). **HYPOTHESIS BET-23** (B3 BET-G5, new number): one family (PCM latent heat, or a PU foam's Prony G′) gets ≥ 10
sealed-then-scored predictions by month 24; ten zero-failure cases bound the failure rate only to ≈ 0.259 (one-sided
95 %; X4 §4), so this measures throughput, not reliability.

### 27.4 The deterministic gap ladder, then VOI

**FACT.** `fs_voi::recommend_unknown_resolutions` ranks caller-supplied (value, cost) pairs filtered by unknown kind and
returns `Unpriced{suggested_action}` without them; its global EVPI STOP is a separate design-estimate API (DR-X4-6;
`fs-voi/src/lib.rs:517-547`). **GF-10** (new; X4 §2 F): two equal-cost tests A and B with identical reported gap; in
state H only A saves 10 loss units, in L only B; values are 9/1 at Pr(H) = 0.9 and 1/9 at 0.1. Margins alone cannot
choose, so value-based ranking needs calibrated probabilities, loss and effects that chemistry does not yet have.

**DESIGN.** The default is a deterministic ladder, predeclared per requirement in the task file. For each flipping
unknown, bound to its named witness, specimen and assay, it offers the first applicable step by dominant budget term:
(1) re-query an admitted rung that already covers the domain; (2) refine, if the numerical term dominates; (3) replicate
or enlarge the ensemble (statistical term); (4) run a declared model-form variant (model-form term); (5) curate a source
under two-key curation or request supplier data (IW-17, IW-10); (6) `lab.sheet` (fs-voi `ActionKind::Test`), a request
artefact, since only later admitted evidence changes a verdict; (7) accept as permanent Indeterminate.

`eval.census` aggregates flipping unknowns over a battery and ranks them by verdicts flipped, per task family and
pooled, with no utilities (IW-10). `eval.voi` is refused (FCHEM-GYM-VOI-GATED) until **G-GYM-08** passes: on Shadow
Lab planted campaigns (synthetic truth, 20 candidates, 4 requirements), with loss, effects, costs and stopping frozen,
VOI resolves all resolvable verdicts at ≤ 0.7× the cost of `heuristic_choice` and of the fixed ladder over ten paired
seeds with a 95 % paired lower bound > 0, counting unresolved, refused and false decisions and charged failures
(X4 §2 F); month 12 (M2). **BET-13** is that bet. **KILL-GYM-02** (KILL-VOI): if it fails, the ladder stays.

**Failure modes.** Late ingest (G-GYM-09); leak through `explain` (receipt-only rule); clustered draws counted as
independent (A-7); an always-refuse gate passing (power control); VOI ranking driven by uncalibrated scores (GF-10);
Shadow Lab sharing a law with the candidate (OPEN-GYM-12).

**J-A and J-B.** J-A's first physical lane traffic is PCM latent heat and contact transients, the family with open
benchmark candidates (DR-X2-17, OPEN). J-B's is probe tack after sebum exposure, which is measured-only, so its ladder
reaches step 6 at once and the lab sheet is the product.

## 28. Integrity: foil audit, anti-exploitation, detectors

| Threat | Defence | Gate / kill |
|---|---|---|
| A spec that a brick satisfies | Foil audit before every campaign (IW-04) | G-GYM-11, KILL-GYM-07, BET-15 |
| Simulator artefacts (integrator, cutoff, force field, surrogate holes) | All-run guards plus finalist perturbations | G-GYM-03, CGX-01…05 |
| Chance promotion by retries | Lanes and α spending (§27) | G-GYM-07, G-GYM-10 |
| Failures quietly dropped | Counted columns; both-arm accounting | G-GYM-04 |
| Budget evasion by chunking or retries | Hard envelopes; cumulative charging | G-GYM-13 |
| Coding agents weakening the gauntlet | Tolerance ratchet, liveness, non-deletion (B6 §5.7) | CGR-05/06/07; KILL-VV-02 |

### 28.1 The foil audit

**DESIGN (IW-04; robotics §24.20).** Before any campaign, `task.audit` scores a fixed library in `data/foils/` with the
task's own protocols and requirements: an aluminium block, a glassy hard coat, a liquid PCM slab, a PSA-like gel, an
ideal zero-sol network, a water bag, a near-perfect insulator, an all-Unstated card (a control that must give
Indeterminate) and a "relaxed family member" (the best candidate with card bounds ×3). Findings are *loophole* (a foil
satisfies the task), *impossibility* (nothing satisfies an atom) or *coverage* (an atom no foil exercised); each
proposes a typed clause whose acceptance creates a new `TaskId` with the foil trace as a labelled example. Detector
catches become new foils. Qualification, lab spend and campaign open are refused for an unaudited task or one with an
unresolved finding (FCHEM-GYM-UNAUDITED-TASK); a foil offered as a candidate is refused (FCHEM-GYM-FOIL-AS-CANDIDATE).

**GF-08** (new; DERIVATION from IW-04 with T_c = (e₁T₁ + e₂T₂)/(e₁ + e₂), skin e₁ = 1,000 W·s½·m⁻²·K⁻¹ at 34 °C,
material at 24 °C, effusivities typical values [U]): aluminium (e ≈ 24,000) gives 24.4 °C, dense PU elastomer
(e ≈ 630) 30.1 °C, flexible PU foam (e ≈ 55) 33.5 °C. A "cool touch" atom T_c ≤ 31 °C is passed by the metal block
and the solid rubber and failed by every foam, so for J-A "cool" must be heat absorbed over a dwell plus a compliance
atom. The other worked loopholes: a glassy coat passes a no-tack atom (it has no tack, and passes B3's old
G′ ≥ 0.3 MPa atom too), so J-B needs a soft-feel atom; a liquid paraffin slab passes any latent-heat atom, so J-A needs
form stability above T_m and a leakage atom; an ideal zero-sol network passes every unexposed coating atom, so J-B needs
an exposure stage before readout.

| ID | Rule | When |
|---|---|---|
| **G-GYM-11** (new; IW-04 GATE-SPEC-01) | On the hostile set (§28.2): every planted spec loophole found before any campaign, ≤ 5 % of a reference campaign's compute per audit, findings on ≤ 20 % of clean tasks | month 6 (M1) |
| **KILL-GYM-07** (new; robotics KILL-FOIL) | Detection < 60 %, or findings on > 30 % of clean tasks, or campaign search finds the same loopholes at the same cost → only the in-campaign check on winning candidates remains | month 12 (M2) |
| **BET-15** (spine) | The foil audit and null arms catch every planted spec loophole in the M1 hostile qualification set; one miss falsifies it | month 6 (M1) |

### 28.2 The hostile qualification set

**DESIGN.** A versioned battery, sealed from discovery, built at M1 and grown from real catches: seeded tasks with one
planted spec loophole each (the four above, an atom without its exposure stage, a requirement reachable at only one grid
point) and clean twins; planted leakage and point reuse (A-7); a late-ingested pre-seal measurement (A-1); a
caller-minted `Color::Validated` (A-2); an always-refuse arm; and Shadow Lab worlds with a high-stress mechanism switch.
Every gate on it is two-directional: the planted defect fails and the honest twin passes; a fooled gate is Sev-0
(KILL-VV-02).

### 28.3 Detectors

**DESIGN (X4 §4; CGX-02).** Cheap guards run on **every** run; expensive perturbations run on declared finalists
(top-k, k = 8 by default) before any report or lab spend. A collapse sets a flag; a flagged ranking is
`model-conditional` and cannot be promoted or spend lab budget (FCHEM-GYM-MODEL-CONDITIONAL). A diagnostic measurement
may still be bought to resolve it, without promotion.

| Tier | Check | Flag / outcome | Planted exploit |
|---|---|---|---|
| All runs | CG0 audits: element balance (fs-qty conservation), TGA mass, DSC enthalpy closure, dissipation ≥ 0 | `mass-created` / `energy-created` → `invalid` | A DSC trace integrating above latent plus sensible heat |
| All runs | Units, quantity kinds, identity hashes; canonical-identity collision on insert (CGX-04) | refused | An agent structure aliasing a cached record |
| All runs | Applicability domain (GC, QSPR, surrogate; `DiscrepancyModel` refuses outside its box); force-field coverage | `out-of-domain`; `coverage-gap` (refused in confirmation) | Groups absent from the calibration set; unparameterised torsions |
| All runs | Kramers–Kronig on G′/G″ where tail and model support are declared (X4 §4) | `kk-violation` → `invalid` | A surrogate with high G′ and low G″ that no causal material has |
| All runs | Mixture artefacts; unanchored contrast | refused; downgraded to `Ordinal` | 0.1 % of an additive dominating a linear mixing rule |
| Finalists | Time step halved; tolerance ÷ 10; MD box doubled; heating or cooling rate × 10 | `dt-`, `tolerance-`, `size-`, `rate-sensitive` | An integrator at the stability edge stiffening a modulus; a box below the chain end-to-end distance; a win only at MD rates (CGX-03 vii) |
| Finalists | Alternate force field, GC method or mixing rule (reserved variant); parameters within stated card uncertainty; sealed interior grid points | `law-sensitive` → `model-conditional`; `parameter-sensitive`; `envelope-overfit` | One method's rare-group parameter exploited; tuned at the 32 °C grid point, failing at 33.5 °C |
| Finalists | Extraction convention moved within its allowance (predeclared); surrogate versus physics rung | `extraction-sensitive`; `surrogate-exploited` (CGX-05) | A verdict existing only under one Tg convention; a BO optimum in a surrogate hole |
| Finalists | Pure Prony solid asked for permanent set | `mechanism-incomplete` | GF-03: CS → 0 as recovery time → ∞ |

CGX-03 adds planted MD exploits: an energy-injecting thermostat, plain truncation, a net-charged Ewald cell, a kcal/kJ
swap, D from a 3 nm box, runs under 10 autocorrelation times, negative concentrations and a non-Wegscheider mechanism
(B6 §5.2). **TARGET:** detectors ≤ 25 % of campaign compute; a check becomes a periodic audit after 20 campaigns with
top-8 overlap ≥ 7/8 in 95 % of them and no conservation flag. **G-GYM-03:** every refusal fires on its planted input,
every detector flags its exploit and passes its honest control, both arms, full denominators (CGX-01); month 6 (M1).

### 28.4 Counted, never dropped; hard envelopes, retries charged

**DESIGN.** Invalid, out-of-domain, refused, cancelled and envelope-exceeded runs keep full denominators and are
compared across arms (§25.6; X4 §4); removing a battery item is recorded and changes its identity (robotics §24.8).

**FACT.** A p90 preflight cannot cap runtime: 100 independent repetitions each at p90 overrun at least once with
probability 1 − 0.9¹⁰⁰ ≈ 0.99997 (DR-X4-11). RULE 1.1 allows ≤ 16 GiB, 8 cores and 1 h per run, builds and tests
included, with larger runs only by the owner's written approval (D-001; C096).

**DESIGN (IW-15).** `fchem-runtime` enforces the envelope as a hard cap (§46): thread pools capped at 8, a counting
allocator in worker processes, and deadlines that drain to a NoClaim partial. **INV-GYM-18** (new): usage is cumulative
across retries, resumes, forks and cancelled children, and is charged to the campaign even when the result is
discarded. Splitting a job into compliant slices is refused (FCHEM-GYM-CHUNKING); an over-envelope study gets
FCHEM-GYM-EXCEEDS-MACHINE-LAW with cheaper methods ranked. Raising the envelope needs the owner-only `machine:override`
capability, recorded with the written-approval reference. **G-GYM-13** (new): a planted chunked campaign is refused, a
planted retry storm is charged in full, and the scorecard's envelope-exceeded count matches the ledger; month 4 (M1).

**Failure modes.** An incomplete foil library gives false assurance (coverage findings; catches become foils);
detectors only on finalists miss all-run artefacts (two tiers); a detector that fails honest code is weakened by a
coding agent (CGR-05/06: correct the declaration, never delete the gate).

**J-A and J-B.** J-A is the foam whose "cool touch" atom a metal block passes (GF-08). J-B is the coating whose tack atom
a glass passes; its integrity also rests on refusing modulus-based acceptance (INV-GYM-17).

## 29. The agent surface (Hood): CLI, daemon, MCP, refusals, Five Explicits

| Process | Role | Workspace | Holds |
|---|---|---|---|
| `fchem` (bin of `fchem-cli`) | JSON-lines robot CLI; `--json` on every verb; `robot-docs`; human mode prints an authority tag beside each number | main | the session capability only |
| `fchemd` (second bin of `fchem-cli`, ADR-008) | Job daemon: long verbs, cancellation, envelopes, the **single** ledger writer, a latency lane for read verbs | main | the ledger write handle |
| `fchem-mcp` | MCP server speaking the same verb schema to `fchemd` over a local socket; links no gym core | `adapters/mcp/`, separate | no admin capability |

### 29.1 Why MCP is a separate workspace

**FACT.** fastmcp_rust pins `asupersync = "=0.6.2"` and its own nightly (B3 §6.2); under Cargo's 0.x rules `=0.6.x`
cannot unify with 0.7.0, so one workspace linking both gets two asupersync packages (C019). **DESIGN.** `fchem-mcp`
lives in its own workspace (ADR-008) with its own singleton proof (INV-SUB-03); it moves in-process only after
fastmcp_rust reaches 0.7.0 (UA-19) and the main workspace still shows one package id. `campaign.open/close`,
`ingest.observation`, `machine:override` and all `qual:admin` verbs are never exposed over MCP (OPEN-GYM-02 default).

### 29.2 The verb registry

**DESIGN.** One data-driven registry serves CLI and MCP; long verbs return a job handle after a bounded synchronous wait
(robotics §24.14). Every response carries `schema`, `ok` or a typed refusal, and `next_actions`.

| Verbs | Kind | Notes |
|---|---|---|
| `catalog.query`, `catalog.diff` | read | Generated from code: opcodes, kernels, cards, verbs |
| `protocol.list/show/check/new` | read, mutate | `check` runs labelled traces and admission (G-PROT-03) |
| `specimen.new/show`, `task.new/show/check/audit` | mutate, read, run | Conditioning required; virtual specimens are synthetic; `audit` is the foil audit (§28.1) |
| `study.check/estimate/run/status/cancel/explain` | read, run | Admission; the mandatory dry run; cancel → drain → finalize; `explain` walks the ledger |
| `eval.verdict/scorecard/detect/robust/census/knobflip/preanalyze/qualify/ledger/voi` | read, run | §25–§28; `qualify` is virtual confirmation (receipts only); `voi` is refused until G-GYM-08 (FCHEM-GYM-VOI-GATED) |
| `predict.seal/list/score` | mutate, read, run | §27.3 |
| `lab.sheet`, `replay`, `explain --promote` | read, run | Sheet: protocol, recipe, route, nonces, raw template, executes nothing; replay capsule; the passport's promotion path |
| `campaign.open/close`, `ingest.observation` | admin | `qual:admin`, `ingest:admin`; owner CLI only |

### 29.3 The Five Explicits

**FACT.** In FrankenSim the Five Explicits are units, seeds, budgets, versions and capabilities, mandatory on every op
(FrankenSim plan §11.5, P10). **DESIGN.** `fchem-ir` admission refuses an op that lacks any of them.

| Explicit | In FrankenChemistry |
|---|---|
| Units | fs-qty quantities and semantic kinds; formulator kinds (OH number, NCO %, index, pphp) with conversion receipts; affine and difference temperatures distinct |
| Seeds | A root seed and derived counter-based streams, recorded in the receipt; C3 rungs declare their replica seeds |
| Budgets | Four currencies: compute (core-s, wall, memory, within RULE 1.1), error (`qoi-rel-error` per observable), statistical (α per campaign), lab (`lab_tests`, set by the owner) |
| Versions | `franken-stack.lock` hash, toolchain, crate set, worker pin, `CorpusSeal`, card revisions, schema |
| Capabilities | Session token: `run:virtual`, `seal`, `lab:sheet`; owner-only `qual:admin`, `ingest:admin`, `machine:override` |

### 29.4 Claim Passport, knob-flip output, dry runs and idempotency

**DESIGN (IW-03).** Every number, ranking and verdict on any surface carries `fchem.passport.v1`; promotion steps are
capped at three ranked entries so agents read them (**INV-GYM-19**, new: no emitted value lacks a passport).

```json
{"schema":"fchem.passport.v1","value":{"q":"31.2","unit":"degC"},"authority":{"admitted":null,"declared":"Estimated"},
 "form":"Absolute","permission":"Rank","domain":"inside","determinism":"C1","provenance":"b3:5e1c…",
 "blockers":["ThresholdUnset{t-max}","NoCalibrationRecord{SR2-composite-k}"],
 "promote":[{"step":"owner sets t-max","cost":{"lab_tests":0}},{"step":"lab.sheet PROT-TOUCH-01","cost":{"lab_tests":3}}]}
```

**DESIGN (IW-13).** `eval.knobflip` returns, per binding atom, `{knob, unit, delta_to_flip, bounds_ok, chain_authority,
side_effects:[{atom, Δρ}]}`, or a refusal when the flip leaves the validity domain.

**DESIGN.** `study.estimate` returns quantile wall time, memory and unmodelled operators without executing, following
fs-session's pattern (`fs-session/CONTRACT.md:239-250`); `study.run` without it is refused. A mutating call reusing an
idempotency key with the same body returns the original result at no charge, and with a different body is refused
(FCHEM-GYM-IDEMPOTENCY-CONFLICT). Read verbs use `fchemd`'s latency lane during campaigns (FrankenSim §11.5).

### 29.5 Example sessions (abbreviated; hashes elided; numbers synthetic)

```text
# J-A touch run (CLI)
→ {"verb":"study.estimate","study":"@touch-pcm-01.json"}
← {"schema":"fchem.estimate/1","ok":true,"p50":{"wall_s":40},"p90":{"wall_s":95},"envelope_ok":true}
→ {"verb":"study.run","study":"@touch-pcm-01.json","idempotency_key":"k:6f2e…"}
← {"schema":"fchem.job/1","ok":true,"job":"j:0193","state":"queued"}
← {"schema":"fchem.verdict/1","task":"TASK-J-A-01-02","atom":"cool","verdict":"Indeterminate",
   "bounds":{"lo":"2.1kJ/m2","hi":"2.9kJ/m2"},"flipping":["ThresholdUnset{q-min}"],"passport":"p:…",
   "null":{"NULL-0":"no-prediction","NULL-1":"0.9kJ/m2","NULL-2":"0.8kJ/m2"},
   "next_actions":["owner ruling: set q-min (new TaskId)","lab.sheet PROT-TOUCH-02"]}
# J-B no-tack, virtual records only
→ {"verb":"eval.verdict","task":"TASK-J-B-02-01","candidate":"fchem:candidate:9a3c…"}
← {"schema":"fchem.refusal/1","ok":false,"code":"FCHEM-PROT-NO-ADHESION-LAW","atom":"no-tack",
   "verdict":"Indeterminate","covariate":{"view":"Rank screen, unvalidated","storage_modulus_1Hz_32C":"0.41MPa"},
   "next_actions":["lab.sheet PROT-TACK-01 --after sebum-route-1","eval.census --task TASK-J-B-02-01"]}
# An MCP client tries an owner verb
→ {"verb":"campaign.open","task":"TASK-J-B-02-01","alpha":"0.05"}
← {"schema":"fchem.refusal/1","ok":false,"code":"FCHEM-GYM-CAPABILITY","need":"qual:admin",
   "have":["run:virtual","seal","lab:sheet"],"next_actions":["ask the owner to open the campaign from the owner CLI"]}
```

### 29.6 Refusal catalogue

Codes follow `FCHEM-<AREA>-<CODE>` (R1 §3.1); B3's numeric codes are kept in brackets for traceability. Every refusal
carries ranked repairs (FrankenSim §11.3).

| Code(s) | Refused | First repair |
|---|---|---|
| FCHEM-PROT-NO-PHYSICS [101] | No admitted provider for this specimen | Lower rung, weaker form; `lab.sheet` |
| FCHEM-PROT-OUT-OF-BOX [102] · -EXTRACT-UNDEFINED [103] | Condition outside the card's box; rule undefined on the trace | Admitted condition; new card or task |
| FCHEM-PROT-CONFORMANCE-UNPINNED [104] · -MUTATED [105] · -SPECIMEN-FIELD [201] · -NO-CONDITIONING [202] | "Conformant" without a pinned licensed edition; card edited after first run; missing representation field or conditioning | `InspiredBy`; new id; supply the field |
| FCHEM-PROT-RATE-EXTRAPOLATION [303] · -THROUGH-TG | Rate beyond the shift law; T-sweep through Tg (UA-22) | Shift card; native rate; one side of Tg |
| FCHEM-PROT-FIT-SCOPE · -NO-ADHESION-LAW · -KERNEL-CLOSED · -UNBOUND-READOUT | Fit replay outside its source mode (A-3); virtual probe tack; an eighth kernel; readout without a realised checkpoint | Matching card; `lab.sheet`; measured ingest; bind the receipt |
| FCHEM-GYM-TASK-MUTATED · -ATOM-UNSCALED [505] · -GRID-INFINITE [506] · -GRID-SCOPE | Task edited in place; atom without scale; quantifier without finite grid; grid result stated as continuous | New task; add scale or grid; fs-ivl enclosure |
| FCHEM-GYM-MIN-FRACTION [204] · -INTERACTION-PARAMS [205] · -ACHIEVED-STATE-EDIT | Mixture artefacts; editing crosslink density, M_c, MW or conversion | Remove component; supply parameters; edit inputs |
| FCHEM-GYM-VIRTUAL-AS-VALIDATED [401] · FCHEM-DUR-SERVICE-LIFE [402] · FCHEM-DUR-MECHANISM-CHANGE [404] | Virtual record offered as Validated; "years"; extrapolation across a mechanism flag | `predict.seal`; "after exposure X"; one regime |
| FCHEM-GYM-UNANCHORED [403] · -MODEL-CONDITIONAL [406] · -TACK-BY-MODULUS | Unstated anchor; flagged ranking promoted; tack accepted by G′ | `Ordinal`; resolve the variant; probe tack |
| FCHEM-GYM-CHAOTIC-TARGET [304] · -C4-CITED [405] · -STUDY-MIXED [501] · -NO-PREANALYSIS [502] · -PAIRING-DETERMINISM [503] | Exact chaotic trajectory as a claim target; a C4 result cited; study-type and pairing errors | Ensemble observable; re-run in C1–C3; one study type, a pre-analysis, C1 pairing |
| FCHEM-GYM-SEALED-READ … -UNQUALIFIED-CITE [840–845] · -PRESEAL-INGEST [850] · -ACQUISITION-UNWITNESSED | Lane violations: sealed read, uncommitted request, α budget, sealed lineage, cluster reuse, citation without receipt; scoring a pre-seal ingest; a seal without an accepted acquisition commitment | As robotics FROB-REF-840…845; a fresh seal; report as sealed-scored (unwitnessed) |
| FCHEM-GYM-THRESHOLD-UNSET · -UNAUDITED-TASK · -FOIL-AS-CANDIDATE · -NULL-MISSING | Binary use of a bounds-only task; unaudited task; foil as candidate; scored claim without null arms | Owner ruling; `task.audit`; remove foil; add nulls |
| FCHEM-GYM-ESTIMATE-REQUIRED · -OPCODE-UNKNOWN · -VOI-GATED · -EXCEEDS-MACHINE-LAW · -CHUNKING · -CAPABILITY · -IDEMPOTENCY-CONFLICT | Run without dry run; op outside the closed set; VOI before G-GYM-08; envelope; slicing; missing capability; reused key | `study.estimate`; a supported op; the gap ladder; cheaper method or owner override; owner CLI; new key |

Codes owned by other areas surface unchanged: FCHEM-ID-* (composition closure, element balance [203]) and FCHEM-RUNG-*
(applicability domain [301], force-field coverage [302]).

| ID | Rule | When |
|---|---|---|
| INV-GYM-11 | The verb schema is identical across CLI, MCP and the annex; the MCP process holds no capability the CLI session lacks | M1 |
| **G-GYM-14** (new) | The same request through CLI and MCP returns byte-identical response bodies on a 200-request corpus; every admin verb refuses over MCP | month 12 (M2) |
| **G-GYM-15** (new) | Every number, ranking and verdict on a journey receipt carries a passport with at most three promotion steps | month 6 (M1) |

**Failure modes.** MCP drifts from the CLI (G-GYM-14); an agent retries into a double spend (idempotency keys);
refusals without repairs teach nothing (ranked repairs and passports are mandatory); the single writer becomes a
bottleneck (read verbs on the latency lane; ledger writes batched per study).

**J-A and J-B.** A formulator or agent runs `J0-touch` and `J0-network` end to end from one command and sees where the
system refuses (IW-01). For J-B the most useful output today is the refusal transcript above: an Indeterminate verdict,
the G′ covariate labelled as a screen, and the lab sheet that would decide it.

# PART V — MATERIALS DATA (Stockroom)

**Stockroom** is the data layer: `fchem-packs` (licence tiers, quarantine, pack lints, corpus seal, MVC manifests,
the `fchem-pack` bin), the sealed `data/chemdb` corpus, the `data/chemreg` structure records, and an emitter that keeps
every pack byte-compatible with FrankenSim's materials database (`fs-matdb`, "matdb"). **FACT.** Data, not code, is the
binding constraint. No polymer, foam, coating, elastomer or adhesive pack in `seed-v1` carries a stated uncertainty row
(C025); an `Unstated` row is a numerical no-claim (C026); and no licence-aware survey exists yet (C003).

| § | Question | Decision | Main IDs |
|---|---|---|---|
| 30 | How is everything identified and keyed? | **DESIGN.** Full 32-byte content identities; method-keyed property names; specimen state as a mandatory validity axis; lossless Tg re-key by mapping record | INV-ID-01, -04, -07…12; G-ID-01, -02, -05, -06 |
| 31 | How is a design written? | **DESIGN.** Formulator-native recipes in exact rationals; a catalogue of real grades; achieved state is an output | INV-DATA-04, -13…15; G-DATA-15; G-VV-CG0-04 |
| 32 | How is matdb extended without a fork? | **DESIGN.** Consume upstream packs by pinned rev; emit byte-compatible packs; local sealed chemdb by default; new families as upstream asks with local fallbacks | NL-02/03/05/08; INV-DATA-05…07; G-DATA-05/07/16; UA-26…28 |
| 33 | What may enter, under what licence? | **DESIGN.** Four tiers; NIST SRD never T-OPEN; clean-room firewall; lineage audit before a corpus counts as evidence | INV-DATA-08…10; NL-11; G-DATA-03/06; KILL-WEDGE-04 |
| 34 | Where does data come from, and what is the minimum? | **DESIGN.** Two month-2 searches; a month-3 branch; MVC-0…MVC-2; two-key curation; the Estimated ceiling | OPEN-DATA-11/12; G-DATA-09/14; KILL-DATA-02…04 |
| 35 | How does a real measurement get in? | **DESIGN.** The lab round-trip kit: seal-derived nonces, the same extraction code, fitters; Shadow Lab always refused | INV-DATA-11; NL-09; G-DATA-10/11 |
| 36 | How do measurements become cards and mechanisms? | **DESIGN.** Analysis workflows as first-class gym studies, each with a claim class and refusals | INV-DATA-12; NL-10; G-DATA-12/13 |

## 30. Identities and the key schema
| Decision | Label | Reason | Source |
|---|---|---|---|
| Every identity is a full 32-byte BLAKE3 over a canonical, schema-tagged encoding; a short form is a label, never a key | **DESIGN** | `material_answer`'s 8-byte `provenance_prefix` gives about 2³² birthday work, feasible for an adversarial agent | R1 §4.1; X1 §3.8; `fs-matdb/src/query.rs:1990-1992` |
| The recipe (`FormulationId`) and the process route (`ProcessRouteId`) are hashed separately; `CandidateDesign` is the pair | **DESIGN** | The same recipe under a different cure is a different material state | B4; DR-X5-13 |
| Specimen and exposure history never enter `MaterialStateId` | **DESIGN** | History is order-sensitive, a different invariant from content identity | DR-X5-13; G-ID-01 |
| A method that changes the quantity is part of the key; specimen state is a mandatory validity axis on the card | **DESIGN** | Upstream containment refuses a query that omits a declared axis | R1 §4.2; DR-X1-4 |
| Tg is several keys; the DSC midpoint is the anchor for linear amorphous bulk homopolymers only | **DESIGN** | Method offsets reach about 20 K generally and about 41 K across seven techniques for one epoxy | C122, C123, C124 |
| Existing `seed-v1` Tg rows re-key losslessly through a FrankenChemistry mapping record, never by editing FrankenSim | **DESIGN** | FrankenSim is read-only (ADR-019); R006's acceptance test is a lossless re-key | R006; C118 |

§8 states the property-identity doctrine. This section fixes the identity table, the key table and the pack-level
re-key, which `fchem-packs` enforces.

### 30.1 The hash rule
**FACT.** fs-matdb's claim and observation ids are domain-separated BLAKE3 over length-framed semantic fields with
exact IEEE-754 bits (`fs-matdb/CONTRACT.md`, invariant "CONTENT IDENTITY"). Its canonical parameter hash frames every
part with a little-endian `u64` byte count. xtask identifiers (pack ids, property, axis and observation names) admit
only ASCII letters, digits, `.`, `-` and `_`, at 1–128 bytes (`xtask/src/matdb_pack.rs:1773-1792`).

**DESIGN.** FrankenChemistry follows the same construction:

- Domain tag `org.franken-chemistry.<kind>.v<n>`; every field length-framed with a `u64` LE count; map keys in
  `BTreeMap` order; designed quantities as exact rationals (`i128`/`u128`, reduced); source literals as exact `f64`
  bits, as fs-matdb does; no locale, no float formatting, no implicit unit.
- Display form `fchem:<kind>:<hex64>`. Pack-safe form `fchem.<kind>.<hex64>`, because `:` is not an xtask identifier
  byte. The pack-safe form of the longest kind (`checkpoint`) is 81 bytes, inside the 128-byte cap.
- Lineage keeps all 32 bytes. A truncated form may be printed for humans; no join, cache key or seal accepts it.
- Sketch: `pub struct Id<K: IdKind>(fs_blake3::ContentHash, PhantomData<K>)` with `Id::of<T: Canonical>(&T)`,
  `display()` and `pack_safe()`, and no `From<[u8; 8]>`.

### 30.2 The identity table (R1 §4.1, expanded)
| Identity | Kind tag | Owner | Hashed content / rule |
|---|---|---|---|
| `ElementId`, `SpeciesId` | — | fs-qty | Consumed; `fchem-formula` emits labels only. A candidate never receives a `SpeciesId` by naming convention (B4). |
| `MoleculeId` | `molecule` | `fchem-molgraph` | Elements, formal charges, specified isotopes, bond orders, H convention, components. Undetermined stereo, tautomer or protonation stays explicit. |
| `PolymerSpecId` | `polymer` | `fchem-polymer` | Repeat units with typed attachment sites, architecture, MWD artefact with its basis, end groups. A distribution is never inferred from moments. |
| `NetworkModelId` | `network` | `fchem-polymer` | Model, support, estimator, seed/ensemble receipt. An output, never an action (DR-X1-6). |
| `IngredientRef` | `ingredient` | `fchem-formulation` | `MoleculeId`, `PolymerSpecId`, a PCM subassembly, or an opaque grade plus spec revision. The lot is a separate receipt. |
| `FormulationId` | `formulation` | `fchem-formulation` | Slots, roles, stages, packages, and an exact simplex per named basis (G-VV-CG0-04). |
| `ProcessRouteId` | `route` | `fchem-formulation` | Ordered operations, setpoints or trajectories, branch/merge rules; independent of the recipe digest. |
| `CandidateDesign` | `candidate` | `fchem-formulation` | `(FormulationId, ProcessRouteId)`; edits are realizable inputs only. |
| `StructureRef` | `structure` | `fchem-registry` | `(StructureKind ∈ {Molecule, RepeatUnit, Network, Formulation, ProcessRoute}, ContentHash)` |
| `SpecimenRef` | `specimen` | `fchem-specimen` | Lot, recipe revision, realized route receipt, geometry/stack, cut, parent links. A virtual specimen binds solver version and seed and is marked synthetic. |
| `ExposureHistoryId` | `exposure` | `fchem-specimen` | Ordered T/RH/medium/strain/recovery segments; order-sensitive (G-ID-01). |
| `StateCheckpointRef` | `checkpoint` | `fchem-specimen` | Time, age reference, parent hash, reservoirs/fields, schema. |
| `ObservationRef` | `observation` | `fchem-specimen` | Raw artefact, specimen, method and revision, instrument/calibration, condition trace, censoring, use rights; wraps `fs_matdb::ObservationId`. A simulated trace never qualifies (NL-05). |
| `ProtocolId`, `TaskId`, `StudyId`, `RunReceipt` | `protocol`, `task`, `study`, `run` | `fchem-protocol`, `-arena`, `-ir`, `-gym` | As Part IV. |
| `SlotId`, `SlotClaim.subject` | — | `fchem-claim` | `<crate>::<law>::<parameter>`; subject `(CandidateDesign, Option<StateCheckpointRef>)` (DR-X1-5). |
| `CorpusSeal` | `seal` | `fchem-packs` | Hash over sorted `(pack_id, content_hash, kind, origin, role, wire_version)` (DR-X3-10). |
| `LineageKey` (new) | `lineage` | `fchem-packs` | The primary publication or raw dataset an observation first came from; one measurement re-entering through compilations counts once (C137; §33.5). |
| `UpstreamPackRef` (new) | `upstream` | `fchem-packs` | `(frankensim rev, pack_id, compiled content hash)`; how a FrankenSim pack is consumed without copying (§32.5). |
| `FitReceipt` (new) | `fit` | `fchem-packs` | Fitter id and version, frozen regularization, input `ObservationRef`s, output card hash (§36). Distinct from `RunReceipt`. |

### 30.3 `MaterialStateId` mapping
**FACT.** `MaterialStateId` is four public fields: `chemistry`, `phase`, `process` (strings) and `revision` (`u32`)
(`fs-matdb/src/cards.rs:428-437`). FSMATPK carries no material identity; its `pack_id` is free text. FSMCDPK binds one
revision-0 state around a complete claim pack. xtask takes `--material-state CHEMISTRY PHASE PROCESS REVISION` and
refuses any revision other than 0; later revisions go through `MaterialCard::supersede` (`matdb_pack.rs:915-935`).

| Field | Holds (DESIGN; DR-X5-13) | Example |
|---|---|---|
| `chemistry` | `fchem:formulation:<hex>` or `fchem:molecule:<hex>` | `fchem:formulation:9c1e…` (64 hex) |
| `phase` | The achieved phase/morphology tag from a closed `chemreg` vocabulary | `cured-network`, `flexible-foam-open-cell`, `pcm-capsule-dispersion`, `unstated` |
| `process` | `fchem:route:<hex>` | `fchem:route:4b07…` |
| `revision` | The card revision | `0` |

**DESIGN.** A state-sensitive law refuses a card whose `phase` is `unstated`. Two formulations under one route, or one
formulation under two routes, give distinct states. A new specimen, cut or exposure never changes `MaterialStateId`
(G-ID-06).

### 30.4 Property-key rules
**FACT.** `PropertyKey` is `name` + `QuantitySpec` plus optional contexts: `hardness_test`, `elastic_component`,
`strain_component`, `stress_component` (`fs-matdb/src/lib.rs:581-588`). Hardness queries require a
`with_hardness_test` selector; a scale-only query refuses with `MissingHardnessContext` (`CONTRACT.md:467-487`). Tg
has no context, so a DMA value and a method-unstated value share one key (C122, C123). 3,805 of 6,397 claims already
carry the `*_known [0,0]` "context unknown" convention (X1 §3.1; ADJ_cc2 §1.1).

**DESIGN (R1 §4.2 rules 1–5, plus rule 6):**

1. Keys are `snake_case`. A `seed-v1` key whose definition matches is reused verbatim. New keys carry no `fchem_`
   prefix, so they can graduate upstream unchanged.
2. A method that changes the quantity is part of identity. A method that only changes uncertainty is a mandatory
   validity axis.
3. Specimen state is a mandatory validity axis, never part of the key: `cure_state`, `aging_checkpoint`,
   `moisture_content`, `recovery_time`, `counterface_class`. Containment then refuses a query that omits a declared
   axis (`fs-evidence/src/lib.rs:564`; DR-X1-4).
4. Unknown context uses `*_known [0,0]`.
5. Each method convention gets its own key; keys are never pooled (DR-X1-11).
6. **(new)** Emitted manifests map each property to itself. FACT: for manifest v2+ the compiled name is the mapped
   target, so `seed-v1`'s `glass_transition_temperature` compiles as `glass-transition-temperature`
   (`henkel-loctite-ea9466-seven-day-film-2025/manifest.tsv`; parser `matdb_pack.rs:1179-1190`). The key registry
   records both spellings for every upstream key it reuses.

### 30.5 The key tables
**Transition temperatures (MOR R006, C124).** DSC and DMA values are never pooled without a registered transfer model.
Each observation carries a method id, an independence group and σ_r/σ_R sources (C128). The preferred upstream form is
one key plus a `ThermalTransitionTestContext` (UA-03); these names are the fallback and re-key into it losslessly.

| Key | Method | Mandatory axes |
|---|---|---|
| `tg_dsc_midpoint` | DSC half-step; **anchor** for linear amorphous bulk homopolymers | `heating_rate`, `cooling_rate`, `thermal_history`, `specimen_mass` |
| `tg_dsc_onset` | DSC extrapolated onset | as above |
| `tg_dma_tan_delta_peak` | DMA tan δ peak | `frequency`, `heating_rate`, `strain_amplitude`, `deformation_mode`, `specimen_geometry` |
| `tg_dma_loss_modulus_peak`, `tg_dma_storage_onset` | DMA E″/G″ peak; E′/G′ onset | as above |
| `tg_tma` | TMA | `heating_rate`, `load`, `specimen_geometry` |
| `glass_transition_temperature` | Legacy, method unstated | `test_method_known [0,0]`; kept so re-keying is lossless; never an anchor |

**Flagship keys (R1 §4.2).**

| Key(s) | Axes / note |
|---|---|
| `storage_modulus`, `loss_modulus`, `loss_tangent` | `frequency`, `temperature`, `deformation_mode`, `strain_amplitude`. The coating readout is a Dahlquist-type E′ or G′ near 1 Hz at skin temperature (C074). |
| `wlf_c1`, `wlf_c2`, `wlf_reference_temperature` | `temperature_window`, mode |
| PU spectra under `varnish_*` | **Forbidden** (DR-X1-9). Use GeneralizedMaxwell + WLF, or UA-04. |
| `latent_heat_fusion`, `melting_onset_temperature`, `crystallization_onset_temperature`, `supercooling_degree` | `scan_rate`, `cycle_index`, `capsule_state` |
| `effusivity`, `contact_temperature`, `contact_heat_flux` | `contact_time`, `initial_temperatures`, `contact_condition` |
| `compression_set_iso815_1`, `compression_set_iso7214` | `method_variant`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature` |
| `sol_fraction`, `crosslink_density_effective` | `solvent`, `extraction_time`, `method`. Observed or predicted, never an action. |
| `probe_tack_max_stress`, `probe_tack_work` | `probe_material`, `contact_time`, `contact_pressure`, `debond_rate`, `contamination`. The no-tack acceptance keys (DR-X4-7). |
| `extractables_fraction`, `mass_change` | `medium`, `time`, `temperature` |

**Extension keys (DESIGN; proposed here, not in R1).** Each enters only with a consumer (§32.9).

| Key | Why | Axes / note |
|---|---|---|
| `compression_set_iso1856` | Flexible-PU-foam constant-deflection set is commonly reported against original thickness, a different basis from ISO 815-1 [U] (X1 §3.7) | as the other compression-set keys, plus `basis = original_thickness`; OPEN-ID-02 |
| `latent_heat_crystallization` | Freeze enthalpy differs from melt enthalpy under supercooling (B4) | as `latent_heat_fusion` |
| `pcm_latent_retention` | Q_N/Q_0 on the fixed original composite mass basis (B4) | `cycle_index`, `cycle_descriptor`, `mass_basis = original` |
| `water_uptake_equilibrium`, `medium_uptake_equilibrium` | Sorption endpoints for J-B (§36.5) | `activity` or `rh`, `temperature`, `medium`, `specimen_thickness` |
| `heat_flow_curve` (curve) | Raw-derived DSC trace kept as a curve until `dsc-curve-v1` exists (UA-12) | `heating_rate`, `cycle_index`, `specimen_mass`, `baseline_method` |

### 30.6 Lossless re-key of the existing `seed-v1` Tg rows
**FACT.** At FrankenSim `fc82b4ab2e`, five Tg scalars exist in four packs, all with `unstated` uncertainty (C118):

| # | Pack | Source key → compiled key | Value | Method evidence in the pack |
|---|---|---|---|---|
| 1 | `glass-borosilicate-duran-ntrs-19860021558` | `glass_transition_temperature` → `glass-transition-temperature` | 803.15 K | none; `source_test_temperature_known [0,0]` |
| 2 | `henkel-loctite-ea9466-seven-day-film-2025` | as #1 | 335.15 K | observation names ASTM E1640; `source_thermal_scan_conditions_known [0,0]` |
| 3 | `rosin-glass-transition-woodhouse-euphonics-9-6` | `violin_rosin_glass_transition_temperature` | 322.15 K | DSC, "heating rate not stated" |
| 4 | same pack | `double_bass_rosin_glass_transition_temperature` | 289.15 K | as #3 |
| 5 | `rosin-violin-glass-transition-woodhouse-galluzzo-2025` | `glass_transition_temperature_about` | 323.15 K | calorimetry, "around 50 C", rate not stated |

**DESIGN.** A re-key is a `rekey.v1` mapping record in `data/chemreg`, never an edit to FrankenSim. It holds the
`UpstreamPackRef`, the claim id, both key spellings, the target key, a `method_family` (DSC, DMA, TMA, calorimetry,
unstated), the `*_known` axes it adds and an `anchor_eligible` flag. The source claim and its bytes are untouched, so
the mapping is invertible by construction (INV-ID-07).

| # | Target | Added axes | Anchor-eligible? |
|---|---|---|---|
| 1 | `glass_transition_temperature` (legacy) | `test_method_known [0,0]` | No. Inorganic glass, outside C124's scope. |
| 2 | Legacy key, `method_family = dma` | `dma_convention_known [0,0]` | No. ASTM E1640's assignment convention was not read here [U]. Promote to `tg_dma_storage_onset` only after the standard or TDS text confirms it. |
| 3, 4 | Legacy key, `method_family = dsc`; both names alias to it | `heating_rate_known [0,0]`, `dsc_convention_known [0,0]` | No. Midpoint or onset not stated. |
| 5 | Legacy key, `method_family = calorimetry` | `heating_rate_known [0,0]`, caveat `source_rounded` | No. |

**Result.** None of the five qualifies as an anchor; all five stay retrievable byte for byte. When UA-03 lands, each
record re-emits as one key plus a `ThermalTransitionTestContext` whose unknown fields keep the `*_known [0,0]` values.

### 30.7 Invariants, gates and failure modes
| ID | Rule (DESIGN) or pass condition (TARGET) | Planted defect that must fail |
|---|---|---|
| INV-ID-09 | Every identity is 32 bytes over a canonical, schema-tagged encoding; no API accepts a short form as a key | — |
| INV-ID-10 | Undetermined stereo, tautomer, protonation or composition stays explicit; only declared equivalences normalize | — |
| INV-ID-11 | Specimen and exposure history never enter `MaterialStateId` | — |
| INV-ID-12 | `FormulationId` is independent of `ProcessRouteId`; reordering a route or swapping a substrate changes identity | — |
| INV-ID-01 | A quantity-changing method is in the key; specimen state is a mandatory axis (G-DATA-13; restates §8.7 INV-ID-01/-02) | — |
| INV-ID-04 | Keys are never pooled across method conventions; a transfer needs a transfer-model card with its own uncertainty (restates §8.7) | — |
| INV-ID-07 | A re-key never changes a source claim id or byte; every mapping is invertible on its set | — |
| INV-ID-08 | A lot is a receipt and never part of `IngredientRef`; a spec revision is | — |
| G-ID-01 (R1) | Wet→hot and hot→wet under one protocol hash bind distinct readouts and cache keys | Additive dose used as identity |
| G-ID-05 | No join, seal or cache lookup compiles against a non-32-byte id (ast-grep plus a unit test) | Join on `provenance_prefix` |
| G-ID-02 | All five §30.6 rows re-key, and inverse mapping reproduces each upstream claim id (R006 acceptance; restates §8.7) | A re-key that drops `*_known` axes |
| G-ID-06 | Formulation × route × specimen permutations give the §30.3 distinctness pattern | Specimen cut changes `MaterialStateId` |

| Failure mode | Effect | Guard |
|---|---|---|
| Agent invents a "Tg" without a method | Cross-method pooling; error of order 20–41 K hidden (C122) | Rules 2 and 5; `glass_transition_temperature` never an anchor |
| Same recipe, different cure merged | Wrong plateau modulus attributed to one state | INV-ID-12; G-ID-06 |
| Key spelling drift between source and compiled names | A reused upstream key silently misses | Rule 6; registry records both |

**J-A (cooling foam).** The PCM capsule is an `IngredientRef::PcmSubassembly`; DSC keys carry `cycle_index` and
`capsule_state`; compression set is method-keyed. **J-B (soft-touch coating).** Tg arrives as `tg_dsc_*` or
`tg_dma_*` with axes; `storage_modulus` near 1 Hz at skin temperature is the readout; tack is the probe-tack keys.

## 31. Formulator-native representation
| Decision | Label | Reason | Source |
|---|---|---|---|
| Recipes are written in formulator kinds (OH number, NCO %, EW, index with water, pphp, solids, mix ratio, PCM loading) with exact conversion receipts | **DESIGN** | Formulators can read and type them; agents cannot commit the water or index error | IW-05 |
| One exact rational simplex per named basis and stage; Σ = 1 exactly | **DESIGN** | f64 sums differ under permutation (29 distinct sums over 200 permutations) | B6 P9; G-VV-CG0-04; DR-X1-10 |
| Achieved state (ν_e, w_sol, M_c, conversion, cell size, Tg) is an output or a constraint, never an action | **DESIGN** | Editing it lets an agent choose unrealizable states | DR-X1-6; X1 I-3 |
| The design alphabet is a catalogue of real grades, as opaque specs with spec revisions; lots are receipts | **DESIGN** | Prevents invented chemistry; datasheets rarely reveal structure | IW-05, IW-27, IW-06; B4 |
| Datasheet ranges are intervals throughout | **DESIGN** | A midpoint would fake precision | IW-05 |

### 31.1 Records
```rust
pub enum IngredientRef { Molecule(Id<Molecule>), Polymer(Id<PolymerSpec>),
    PcmSubassembly { core: Box<IngredientRef>, shell: Box<IngredientRef>, core_mass_fraction: RatInterval },
    OpaqueGrade { supplier: String, grade: String, spec: SpecRevisionRef } }    // structure may stay hidden
pub struct SpecRevisionRef { doc_hash: ContentHash, revision: String, tier: LicenseTier }
pub struct LotReceipt { ingredient: IngredientRef, lot: String, coa: Option<ContentHash> }   // never identity
pub struct IngredientCard { r#ref: IngredientRef, roles: BTreeSet<Role>,  // Polyol, Isocyanate, Extender,
    groups: BTreeMap<FunctionalGroup, RatInterval>,  // Crosslinker, Catalyst, Plasticizer, Water, Surfactant,
    kinds: Vec<SemanticValue>, tier: LicenseTier }   // Solvent, PcmCapsule, Filler…; eq/kg; OH#, NCO% as intervals
pub struct FormulationSpec { slots: BTreeMap<SlotName, Slot>,     // Slot { ingredient, role, package, stage }
    amounts: BTreeMap<SlotName, Ratio<i128>>, entry_basis: BasisDecl,   // MassGrams | Pphp{reference} | MassFraction
    derived: BTreeMap<BasisName, ExactSimplex>,   // "feed", "package-A", "solids", "final-after-co2"
    receipts: Vec<ConversionReceipt> }
pub struct ExactSimplex(BTreeMap<SlotName, Ratio<i128>>);   // non-negative; Σ == 1 exactly, else refuse
pub struct ProcessRoute { ops: Vec<Operation> }  // Mix, Apply{thickness}, Cure{T(t), RH(t)}, Foam, PostCure, Cut
pub struct CandidateDesign { formulation: Id<Formulation>, route: Id<ProcessRoute> }
```

**DESIGN.** pphp is a ratio basis (polyol = 100), not a simplex. The compiler derives each simplex exactly from it and
records the step. Volume fractions and mole fractions need densities at a stated temperature or molar masses, each with
a receipt (B4). A mass-balance error is refused, never normalized away.

### 31.2 Semantic kinds and exact conversions
**DESIGN.** Conversion constants come from one pinned set, `PU-CONV-1`, derived from standard atomic weights in
`fchem-elements`: M(KOH) = 56.105 g/mol, M(NCO) = 42.017 g/mol, M(H₂O)/2 = 9.008 g/eq [U: conventional values; the
receipt records the atomic-weight pack hash]. Every conversion emits a `ConversionReceipt` with the constant set, the
input interval and the output interval.

| Kind | Unit | Exact relation (DERIVATION) |
|---|---|---|
| `OhNumber` | mg KOH/g | EW_OH = 56 105 / OH#; eq_OH = m · OH# / 56 105 |
| `AcidNumber` | mg KOH/g | eq_COOH = m · AN / 56 105; counted in the index only under a declared convention flag [U] |
| `NcoContent` | mass % | EW_NCO = 4 201.7 / NCO% |
| `EquivalentWeight` | g/eq | eq = m / EW |
| `Functionality` | 1 | number-average f = M_n / EW; weight-average from the distribution artefact only |
| `IsocyanateIndex` | 1 | index = 100 · Σ eq_NCO / Σ eq_active-H, where active H = OH + water (2 eq/mol) + NH of amines (+ COOH if flagged) |
| `Pphp` | parts per hundred polyol | mass basis relative to the declared polyol slot set |
| `SolidsFraction` | 1 | non-volatile mass / total mass on a named basis |
| `MixRatio` | mass or volume @ T | volume ratio needs both package densities at T; result is an interval |
| `PcmLoading` | 1 | capsule mass fraction on a named basis (`feed` or `final-after-co2`); core fraction on the capsule basis |

### 31.3 Achieved state is an output, never an action
| Edit (action) | Output (predicted or measured slot) | Constraint form allowed |
|---|---|---|
| NCO:OH index, polyol choice, functionality, extender, catalyst, cure schedule, post-cure | gel point, w_sol, ν_e, M_c, conversion, plateau modulus, Tg | "w_sol ≤ 0.02" as a requirement atom |
| Water pphp, surfactant, mould, vent, capsule pphp | relative density, open-cell fraction, cell size, latent capacity | "ρ within [a, b]" |
| Film thickness, substrate, application route | coating Tg, E′ near 1 Hz, surface state | — |

**DESIGN.** A query may *condition* on a hypothetical state ("if ν_e were x"). The input then carries its source, and
the claim records that the state was assumed. An optimizer edit that names an output is refused with
`FCHEM-FORM-ACHIEVED-STATE-AS-ACTION`.

### 31.4 The ingredient catalogue
- **Real grades.** An `OpaqueGrade` plus `SpecRevisionRef` is a first-class ingredient; lookup stays legal with hidden
  structure (B4). Datasheets enter as T-FACTS (§33). A new datasheet revision is a new `SpecRevisionRef`; a lot is a
  `LotReceipt` bound to a physical specimen (§35), never to the recipe identity.
- **Hidden structure.** IW-06 grade ensembles (structures consistent with the datasheet) are ledger hypotheses. A
  verdict robust across the ensemble is reported as robust; otherwise the structure is a named load-bearing unknown.
- **De novo chemistry** lives in an exploratory lane at `NoClaim` or `Prior`, with no `lab.sheet` without a sourcing
  record (IW-05). PU and PCM families come first; others enter only with a consumer (§32.9).

### 31.5 Worked example A — a 2K PU soft-touch coating (values illustrative)
```toml
# data/journeys/J-B/recipes/illustrative-2k-pu-a.toml — ALL VALUES ILLUSTRATIVE, NOT A REAL PRODUCT
schema = "fchem.recipe.v1"
entry_basis = "mass_g"
conversions = "PU-CONV-1"
target_index = { value = "105", count_water = true }
slot = [
  { name = "polyester_diol", role = "polyol", package = "A", grade = "ILLUSTRATIVE-PE-DIOL",
    spec = "blake3:…", oh_number = [108, 116], nominal = 112, amount = "70" },
  { name = "triol", role = "crosslinker", package = "A", grade = "ILLUSTRATIVE-TRIOL",
    spec = "blake3:…", oh_number = [320, 340], nominal = 330, amount = "10" },
  { name = "solvent", role = "solvent", package = "A", molecule = "fchem:molecule:…", amount = "40" },
  { name = "catalyst", role = "catalyst", package = "A", amount = "0.05" },
  { name = "water", role = "water", package = "A", amount = "0.06" },  # 0.05 % residual moisture in part A
  { name = "hdi_trimer", role = "isocyanate", package = "B", grade = "ILLUSTRATIVE-HDI-TRIMER",
    spec = "blake3:…", nco_pct = [21.5, 22.1], nominal = 21.8, amount = "from_index" },
]
[route]
ops = ["mix A:B", "apply 60 µm wet", "flash 10 min 296 K", "cure 30 min 353 K", "condition 7 d 296 K 0.5 RH"]
```

**DERIVATION (nominal values, exact rationals, `fchem-formulation` compiler).**

| Quantity | Exact form | Value |
|---|---|---|
| eq OH, diol | 70 · 112 / 56 105 | 0.139738 |
| eq OH, triol | 10 · 330 / 56 105 | 0.058818 |
| eq water | 0.06 / 9.008 | 0.006661 |
| EW_NCO | 4 201.7 / 21.8 | 192.739 g/eq |
| B mass at index 105 counting water | 1.05 · (0.198556 + 0.006661) · 192.739 | 41.53 g |
| B mass at index 105 ignoring water | 1.05 · 0.198556 · 192.739 | 40.18 g; true index then 101.6 |
| Mix ratio A:B by mass | 120.11 / 41.53 | 2.89 : 1 |

The compiler also emits the equivalent balance, r and the functionality distribution for the network rung (§15), and
interval versions from the datasheet ranges. Here water moves the index by 3.4 points; the agent cannot omit it.

### 31.6 Worked example B — a PCM-loaded viscoelastic foam (values illustrative)
```toml
# data/journeys/J-A/recipes/illustrative-visco-pcm-b.toml — ALL VALUES ILLUSTRATIVE
schema = "fchem.recipe.v1"
entry_basis = { pphp = ["polyol_a", "polyol_b"] }
conversions = "PU-CONV-1"
target_index = { value = "90", count_water = true, count_amines = true }
slot = [
  { name = "polyol_a", role = "polyol", grade = "ILLUSTRATIVE-PE-TRIOL-56", oh_number = [54, 58], amount = "70" },
  { name = "polyol_b", role = "polyol", grade = "ILLUSTRATIVE-VISCO-170", oh_number = [160, 180], amount = "30" },
  { name = "water", role = "water", amount = "1.8" },
  { name = "deoa", role = "crosslinker", molecule = "fchem:molecule:…", eq_weight = "105.14/3", amount = "0.5" },
  { name = "surfactant", role = "surfactant", amount = "1.0" },
  { name = "catalysts", role = "catalyst", amount = "0.3" },
  { name = "mpcm", role = "pcm_capsule", subassembly = "mpcm-core-shell", amount = "15" },
  { name = "pmdi", role = "isocyanate", grade = "ILLUSTRATIVE-PMDI", nco_pct = [30.5, 31.5], amount = "from_index" },
]
[subassembly.mpcm-core-shell]
core = "fchem:molecule:…"          # Δh_core comes from the core's measured DSC card, never from this file
shell = "ILLUSTRATIVE-SHELL"
core_mass_fraction = [0.80, 0.90]  # nominal 0.85
[route]
ops = ["premix polyols+water+additives", "disperse mpcm", "add pmdi", "free-rise", "cure 24 h 296 K", "crush"]
```

| Quantity | Exact form | Value |
|---|---|---|
| eq active H: polyol a, polyol b | 70·56/56 105; 30·170/56 105 | 0.069869; 0.090901 |
| eq active H: water; DEOA (2 OH + 1 NH) | 1.8/9.008; 0.5/(105.14/3) | 0.199822; 0.014267 |
| Water share of active H | 0.199822 / 0.374859 | 53 % |
| pMDI at index 90 | 0.90 · 0.374859 · (4 201.7/31.0) | 45.73 pphp |
| pMDI if water is forgotten | 0.90 · 0.175037 · 135.539 | 21.35 pphp (2.14× under-dose) |
| CO₂ lost (H₂O + NCO → urea + CO₂) | (1.8/18.015) · 44.009 | 4.40 pphp |
| Capsule fraction, `final-after-co2` basis | 15 / 159.93 | 0.0938 |
| PCM core fraction, same basis (nominal 0.85) | 0.85 · 0.0938 | 0.0797, interval [0.0750, 0.0844] |

**DESIGN.** The composite's full-transition latent budget is `w_core · Δh_core`, under `PcmComposite`'s fixed-mass,
no-mixing assumptions (B4). Δh_core is a measured slot from the capsule's DSC card, never a textbook constant.
Measured usable capacity may be lower (incomplete phase access, leakage); that is a separate observable (§36.3).

### 31.7 Invariants, gates and failure modes
| ID | Rule (DESIGN) or pass condition (TARGET) | Planted defect that must fail |
|---|---|---|
| INV-DATA-13 | Every derived basis is an exact simplex (G-VV-CG0-04); conversions are exact or carry an interval and a receipt | — |
| INV-DATA-14 | No action edits achieved state (DR-X1-6) | — |
| INV-DATA-15 | Every formulator-kind conversion names its constant set and emits a `ConversionReceipt` | — |
| INV-DATA-04 | Datasheet ranges stay intervals; a nominal is a labelled point inside, never a replacement | — |
| G-DATA-15 | §31.5 and §31.6 reproduce bit-identically as exact rationals; intervals bracket nominals | Water dropped from the index; pphp as a simplex; f64 sums |

| Failure mode | Guard |
|---|---|
| Unconstrained agent writes mole fractions and forgets water (2–4× isocyanate under-dose; IW-05, §31.6) | `count_water` is mandatory for any recipe with a `water` role or a declared moisture slot |
| Datasheet midpoint becomes "the" OH number | INV-DATA-04 |
| Feed fraction reported as final fraction in a foam | Separate `feed` and `final-after-co2` bases |

**J-A.** The foam recipe compiles to the network rung's inputs, the PCM loading on the final basis, and the mass loss.
**J-B.** The 2K coating compiles to the exact equivalent balance and mix ratio; J0-network runs on exactly this output.

## 32. Extending FrankenSim's matdb
| Decision | Label | Reason | Source |
|---|---|---|---|
| FrankenSim is read-only; every change there is an upstream ask routed through the owner | **DESIGN** | Consume, never fork | ADR-019; NL-03 |
| Upstream packs are consumed by `UpstreamPackRef` (pinned rev + compiled hash), never copied | **DESIGN** | A copy drifts; a bare path compiles FrankenSim's dirty shared tree | ADR-012; C045 |
| FrankenChemistry emits packs in FrankenSim's own TSV grammar, compiles them through fs-matdb's public constructors, and checks parity with the pinned xtask | **DESIGN** | Route 2 alone bypasses xtask's licence and normalization policy | C021, C022 |
| One emitter, destination-agnostic; destination changes the parent directory only | **DESIGN** | The owner has not ruled where expanded data lives | C030; OPEN-OWN-03 |
| Default destination: local sealed `data/chemdb` | **DESIGN (fail-closed default)** | No upstream PR without an owner ruling | meta §6 item 3 |
| Data enters only for a consuming law or journey | **DESIGN** | "Define completeness by the calculation" | FrankenSim `MATERIAL_DATA_EXPANSION_PLAN.md:325` |

### 32.1 What exists upstream (FACT)
Only TSV sources are committed under `frankensim/data/matdb`; xtask compiles them (`xtask matdb-pack --manifest P
--out P [--material-state C P P R]`). The compiler owns source-format and redistribution decisions; the runtime crate
admits only the normalized artefact (`matdb_pack.rs:1-15`).

| Family (profile) | Emits | Limits and rules (FACT) | FrankenChemistry use |
|---|---|---|---|
| `material-tsv-v1` (manifests v1–v9) | FSMATPK; FSMCDPK with `--material-state` | observation, scalar, curve, `sample` (v5), `surface2d` (v9), uncertainty, validity, joint statistics; ≤256 sources, ≤200,000 records, ≤64 MiB per source, ≤256 MiB per pack, curves ≤1,000,000 knots, joint blocks ≤256 members | Measured and reference scalars and curves |
| `interface-tsv-v1` | FSINTPK | same claim grammar plus exactly one `surface_a`, `surface_b`, `context`; ordered pair; history is identity | Probe/counterface systems, contact conductance |
| `species-v1`, `nasa9-v1` | FSSPCPK; FSMODPK | species-v1 admits only gas/ideal-gas associations; NASA-9 ≤16 regions | Gas thermo only |
| `kinetics-v1` | FSMODPK | exactly one explicitly first-order reaction, k(T) = A exp(−T_a/T); no evaluator inferred (C146). 0 packs use it in `seed-v1` | None (C146) |
| `constitutive-v1` | FSMODPK | arbitrary law id/version; ≤128 models, ≤128 parameters, ≤32 axes; parameters in linear units; evaluator owned by the consumer (`constitutive.rs:1-22`) | Mechanism cards, polymer descriptors, fitted Prony/WLF/GAB cards |

**FACT, precedents worth reusing.** `kitchen-v1` carries `constitutive-v1` cards for `gab-sorption-isotherm` (68),
`kitchen-gordon-taylor-tg` (3, Tg as a function of water fraction), `kitchen-oil-degradation-v1` (2, separate channels
with their own A and E_a) and `kitchen-maillard-arrhenius-aw`. Each is a law id with parameters and validity axes and
no per-parameter uncertainty. They show the shape of FrankenChemistry's sorption, plasticization and competing-channel
cards (§36).

### 32.2 The corpus census (FACT)
`seed-v1` has 874 packs at `6383b27` (E013; B4's count) and 873 pack directories with a manifest at `fc82b4a`. `kitchen-v1` has
118: foods 68, kinetics 16, surfaces 11, oils 8, dielectrics 6, refrigerants 5, gases 4. `seed-v1` has 6,397
uncertainty rows, 6,218 (97.2 %) of them `unstated` (B4; C032), and 3,805 of 6,397 claims carry a `*_known [0,0]` axis
(X1 §3.1). Licence strings are free text; the tally is in §33.3.

### 32.3 Which existing classes matter, and how they are reused
Class counts are the lead operator's census (PLAN_SPINE brief). A content grep reproduces 49 foam packs; the other
counts were not re-run here [U].

| Class (count) | Examples (FACT: present) | Reuse in FrankenChemistry | Gap |
|---|---|---|---|
| Foams (49) | `hongda-pu65-deng2025-prony-reference` (5-branch Prony fit), `polyurethane-{air,co2,helium,freon}-*-nist-thermal-reference`, `fsri-memory-foam-pad-{dried,unconditioned}-2022`, `zotefoams-plastazote-ld33-2026` (set vs recovery time), `rogers-poron-4701-40-20-2024` | Worker anchors for foam DMA and k(T); Null-0 lookup; carrier for compression set with `recovery_time` | No PCM foam; no PU-foam compression set; Prony rows `source_test_temperature_known 0` (DR-X2-07) |
| Elastomers, silicones, TPU (11) | `parker-e3609-epdm-2023` (ISO 815-1 set at two dwell temperatures), `rec-tpu-easyflex-golovkin2026-creep-reference`, `ultrafuse-tpu95a-mk3-printed-2022` | Compression-set method precedent; foils | No soft-touch PU elastomer |
| Adhesives, sealants, potting (27) | `dowsil-732-seven-day-cure` (6 properties, cure age/T/RH as axes), `henkel-loctite-ea9466-seven-day-film-2025` (DMA Tg), `3m-dp420-black-cured` | Cure-history-as-axis precedent; Tg re-key set; foils (glassy hard coat) | No E′, no method-defined Tg on a soft PU, no tack (B4 H-B4-A) |
| Varnishes, coatings (8) | `varnish-*-lammlein2021-s{1,2}`: five-parameter fractional fits of tensile DMA/TTS at 293.15 K | The only executable film spectra (`coating.rs:18-26`) | Uniaxial, one reference temperature; PU spectra may not use `varnish_*` (DR-X1-9) |
| Thermoplastics (60) | `fsri-{pc,pp,pet,hdpe,pvc,nylon}-unconditioned-2021`, `covestro-makrolon-2405` | Substrates, foils, k(T) and ρ anchors | No DMA near 1 Hz at skin temperature |
| PCM-relevant phase data | `latent_heat_fusion` only in `solder-sac305-fros-dsc-2022`, `solder-sn63pb37-fros-dsc-2022` (X1 §2.1) | DSC-curve carrier precedent | **Zero** paraffin or PCM packs |

**FACT, the honest gap.** A full-corpus key scan finds no flagship-relevant record for any decisive endpoint:
`compression_set` in 7 packs, none PU or PCM; `glass_transition_temperature` in 2, neither a PU coating; storage or
loss modulus at 1 Hz near skin temperature in 0; probe tack in 0 (X1 §2.1). The polymer, foam and coating packs carry 0
stated uncertainty rows (C025). The corpus contains the *types* of every decisive endpoint, not the *candidates* (X1
§2.1), so the carriers are reused and the candidates must be acquired (§34).

**Reuse modes (DESIGN).** (1) Null-0, the nearest existing card by class (B5 §5.3). (2) Continuum anchors through the
worker (Part VII). (3) Foils for the foil audit (§28). (4) Carrier and vocabulary precedents (rule 1, §30.4). (5)
Re-key sources (§30.6). None of these copies a pack.

### 32.4 Namespaces
| Namespace | May hold | Writer | Sealed | Upstream-eligible |
|---|---|---|---|---|
| `data/chemdb/` | Measured or reference packs only, T-OPEN or T-FACTS (T-SHAREALIKE in `chemdb/sharealike/`) | `fchem-pack emit` after two-key curation or lab ingest | Yes, `CorpusSeal` | Yes, if T-OPEN/T-FACTS and the owner rules for it |
| `data/chemreg/` | `fchem.structure.v1` records: molecules, repeat units, formulations, routes, `rekey.v1`, ingredient cards | `fchem-registry` | Yes, its own seal | Only if UA-09/UA-10 land |
| `ledger/computed/` | Computed transient packs (FSMODPK or constitutive-v1 bytes) bound to a `RunReceipt`, each with an `fchem.sidecar.v1` | worker inputs via `fchem-ledger` | Run-scoped | **Never** (NL-06; DR-X5-11) |
| `data/journeys/` | Flagship parameters: recipes, duty cards, thresholds | humans and agents through review | With the journey receipt | No |
| `cache/upstream/<rev>/` | FrankenSim packs compiled by the pinned xtask, by `UpstreamPackRef` | `fchem-pack import-upstream` | Derived; reproducible; not committed | — (already upstream) |
| `quarantine/` (outside git) | T-QUARANTINE locators, SHA-256 digests, derived receipts; never source bytes in the repo | `fchem-pack quarantine` | Local | Never |

### 32.5 Consuming upstream packs without a fork
**DESIGN.** `upstream.lock` lists the FrankenSim rev (FrankenChemistry-owned pinned clone, ADR-012) and, per consumed
pack, `(pack_id, compiled content hash)`. `fchem-pack import-upstream` runs the pinned clone's xtask with `--out` into
`cache/upstream/<rev>/` and refuses on a hash mismatch. xtask's direct dependencies are in-repo crates (fs-blake3,
fs-evidence, fs-govern, fs-matdb, fs-obs, fs-qty, fs-tropical, fs-vvreg; `xtask/Cargo.toml`); its full closure was not
parsed here [U]. A rev bump re-imports every pack and diffs content hashes (G-SUB-03 pattern).

### 32.6 New families: upstream asks and local fallbacks
| Family | Ask | What it would carry | Local fallback until it lands |
|---|---|---|---|
| `species-v2` | UA-05 | Condensed phases; opaque structure ref | `material-tsv-v1` scalars and curves |
| `kinetics-v2` | UA-06 | Modified Arrhenius, orders, multi-reaction, uncertainty | `constitutive-v1` cards with law id `fchem-kinetics-<form>`, evaluated only via `fchem-thermo-bridge` → fs-thermochem (ADR-010) |
| `formulation-v1` | UA-09 | `FormulationSpec` as a pack | `data/chemreg` record; consumed numbers (e.g. PCM mass fraction) as `constitutive-v1` parameters plus sidecar |
| `polymer-v1` | UA-10 | `PolymerSpec`, MWD artefact | `data/chemreg` record; `fchem-polymer-descriptor` cards |
| `dma-master-v1`, `dsc-curve-v1`, `compression-set-v1` | UA-12 | Measured master curves, h(T) traces, set-vs-recovery records | `material-tsv-v1` curves and `surface2d` with the §30.5 axes |
| `protocol-v1` | UA-02 | Typed method identity on `ObservationDataset.method` | Local `ProtocolCard`s; `ProtocolId` in the sidecar |
| Per-parameter uncertainty | UA-11 | Covariance on `ConstitutiveModelCard` | Sidecar `uncertainty_ext` block |
| Tg context | UA-03 | `ThermalTransitionTestContext` | §30.5 keys; `rekey.v1` |
| Machine-readable licence | **UA-26 (new)** | An SPDX or `LicenseRef-*` id and a tier field in the manifest | `licence-map.toml` (§33.3) |

### 32.7 The destination-agnostic emitter
**DESIGN.** One function produces a pack; a second places it. Destination never touches bytes.

```rust
pub struct EmitRequest { pack_id: PackId,            // "fchem-<family>-<slug>", xtask identifier rules (NL-02)
    family: PackFamily, records: Vec<CuratedRecord>,  // MaterialTsvV1 | InterfaceTsvV1 | ConstitutiveV1
    licence: LicenceRecord, origin: ClaimOrigin, role: PackRole, consumer: ConsumerRef }   // INV-DATA-07
pub struct EmittedPack { tsv: BTreeMap<RelPath, Vec<u8>>,   // manifest + sources in FrankenSim's grammar
    compiled: Vec<u8>, compiled_hash: ContentHash,          // via fs-matdb public constructors (C021)
    sidecar: Vec<u8> }   // fchem.sidecar.v1: tier, origin, role, registry refs, lineage, uncertainty_ext
pub enum Destination { Chemdb, LedgerComputed { run: Id<Run> }, UpstreamStaging { frankensim_rev: GitRev } }
pub fn emit(r: &EmitRequest) -> Result<EmittedPack, EmitRefusal>;                        // destination-free
pub fn place(p: &EmittedPack, d: Destination) -> Result<PlacementReceipt, EmitRefusal>;  // chooses a root only
```

1. **Lint:** tier (§33), NL-02, key rules (§30.4), required axes (G-DATA-13), consumer present, and xtask's manifest
   rules replicated (C022).
2. **Write TSV** in FrankenSim's grammar at the lowest manifest version that carries the content. **Compile** with
   fs-matdb's public constructors (`NormalizedPack::new`, `to_bytes`, `from_bytes_verified`; C021).
3. **Parity:** compile the same TSV with the pinned xtask; content hashes must match (G-DATA-05).
4. **Place.** `Chemdb` refuses `origin = Computed|Calibrated` and any provenance resolving to a `RunReceipt` (NL-05,
   G-DATA-02). `LedgerComputed` needs a sidecar binding origin, role, wire version and input selection (NL-08).
   `UpstreamStaging` admits only measured or reference T-OPEN/T-FACTS packs that passed parity. It writes to
   `franken_chemistry/staging/upstream/<rev>/data/matdb/fchem-v1/<pack_id>/`, mirroring FrankenSim's layout.

**DESIGN, the upstream path.** Staging lives inside FrankenChemistry and never writes under `~/projects/frankensim`
(NL-03). If the owner rules for upstreaming (OPEN-OWN-03), the owner or a delegate opens a FrankenSim PR from a separate
clone carrying the staged TSV tree byte for byte; the sidecar travels only if UA-11 or UA-26 give it a home. The
directory name (`fchem-v1/` proposed) and acceptance of `fchem-` ids are **UA-28 (new)**. FrankenSim already tracks
flexible-PU-foam acquisition (frankensim-7sga6.4.11; C027); **UA-27 (new)** coordinates to avoid duplication (C028).
**Default (OPEN-OWN-03 unanswered):** every pack goes to `data/chemdb`; eligibility and parity are still computed, so
switching later costs one owner ruling, not a re-emit.

### 32.8 Corpus seal, pack ids and the no-laundering rules
- **Seal.** `CorpusSeal` = BLAKE3 over sorted `(pack_id, content_hash, kind, origin, role, wire_version)`
  (DR-X3-10). `data/chemdb/SEAL` is regenerated by `fchem-pack seal`; any pack change bumps it. The worker verifies the
  seal in memory through fs-matdb L1, with no fs-matdb-store and no fsqlite (DR-X5-10; G-DATA-07).
- **Append-only.** A chemdb pack is never edited. A correction is a new pack id (or a `supersede` revision for a card)
  with a `supersedes` link, as fs-matdb's append-only `ClaimSet` (PR-1) and `MaterialCard::supersede` do.
- **Pack ids.** `fchem-<family>-<slug>[-r<n>]`, ASCII `[A-Za-z0-9._-]`, ≤128 bytes. Examples:
  `fchem-material-pu-series-lit-a-2027`, `fchem-constitutive-prony-coupon-b3-r1`.

| NL | Rule | How Stockroom enforces it |
|---|---|---|
| NL-02 | fchem pack ids start with `fchem-` | `emit` refuses otherwise; `check-corpus-licenses` scans |
| NL-03 | Nothing is written under `frankensim/data/matdb/` | `place` has no such destination; CI path guard; staging is local |
| NL-05 | `data/chemdb` holds measured or reference data only; provenance resolving to a `RunReceipt` is refused | `place(Chemdb)` lint; G-DATA-02 |
| NL-08 | Computed transient packs carry a sidecar and are refused as observations, holdout or positive endpoints, including on worker re-import | `place(LedgerComputed)`; worker import check |

### 32.9 Priority: completeness by the calculation
**FACT.** FrankenSim's rule: "A material need not have every property to support a useful calculation"; acquisition
profiles follow the intended calculation (`MATERIAL_DATA_EXPANSION_PLAN.md:325-336`). **DESIGN.** A pack is emitted only
with a `ConsumerRef` naming the law, protocol or journey that reads it (INV-DATA-07).

| P | Data | Consumer | Journey | MVC | Months |
|---|---|---|---|---|---|
| 1 | PCM core and capsule DSC: latent heats, melt/crystallization onsets, supercooling, per cycle | worker `PcmComposite` + fs-thermal enthalpy conduction | J0-touch, J-A | MVC-0 | 0–6 |
| 2 | PCM-in-polymer coupons: ρ, c_p(T), k(T), contact/effusivity transients | contact kernel; fs-thermal | J0-touch, J-A | MVC-0 | 0–6 |
| 3 | Crosslinked-PU series: recipe (index, polyol M_n, f), DSC Tg, DMA plateau, sol fraction | `fchem-rung-network` (gel point, G = νRT, Tg(p)) | J0-network, J-B, J-A matrix | MVC-0 item 5 | search by 2 |
| 4 | Homopolymer Tg for PU-relevant classes (PolyMetriX) | `fchem-rung-gc` | J-B binder prior | MVC-0 | 0–6 |
| 5 | Foam DMA (Prony/WLF), density, cell size | worker `visco`/`thermovisco`; `fchem-rung-meso` | J-A | MVC-1 | 6–12 |
| 6 | Compression set vs recovery time, per method key | compression-set protocol | J-A | MVC-1 | 6–12 |
| 7 | Coating master curve near 1 Hz at skin temperature | GeneralizedMaxwell + WLF | J-B | MVC-1 | 6–12 |
| 8 | Probe tack with oil/RH exposure; mass change; extractables | probe-tack protocol (measurement only) | J-B | MVC-1/2 | 6–18 |
| 9 | Same-class comparative hydrolysis and plasticizer pairs that Null-R cannot decide | durability mechanism atlas | J-B | MVC-1 | 6–12 |
| 10 | Water and sebum-analogue sorption for coating polymers | sorption protocol; GAB/FH cards | J-B | MVC-1 | 6–12 |
| 11 | Pure PCM thermophysics (alkanes, fatty acids/esters) | `fchem-rung-gc`; W7 MD density pilot | J-A | MVC-0 | 0–6 |

Priority follows the critical path: P1–P3 decide the first public journeys; P3 is also K1's test (D-004).

### 32.10 Invariants, gates, open items, failure modes
| ID | Rule (DESIGN), pass condition (TARGET) or question (OPEN) | Planted defect, or fail-closed default |
|---|---|---|
| INV-DATA-05 | No FrankenSim pack is copied into `data/chemdb`; upstream packs are referenced by `UpstreamPackRef` | — |
| INV-DATA-06 | For a given `EmitRequest`, the TSV and compiled bytes are identical for every destination | — |
| INV-DATA-07 | Every emitted pack names a consumer; a pack without one is refused | — |
| G-DATA-01 (R1) | No computed value written as an observation row | A rung output emitted as `material-tsv-v1` scalar |
| G-DATA-02 (R1) | `fchem-packs lint` refuses a chemdb claim whose provenance resolves to a run record | Same, with a renamed provenance string |
| G-DATA-16 | Emit to all three destinations; per-file BLAKE3 identical | A destination-dependent header field |
| G-DATA-05 | `fchem-pack` and the pinned xtask give the same compiled content hash for every emitted pack | Re-ordered claims; a dropped normalization receipt |
| G-DATA-07 | Worker in-memory seal check passes on the sealed corpus and fails on a one-byte tamper | Unsealed pack accepted |
| OPEN-OWN-03 | Matdb destination | Local sealed `data/chemdb`; emitter dual-capable |
| OPEN-DATA-06 | Will FrankenSim accept `fchem-` packs in a namespaced directory (UA-28)? | No staging PRs; eligibility computed only |
| OPEN-DATA-10 | Does the pinned xtask compile manifests outside its root, and does its closure build in the pinned clone? | `fchem-pack` compiles alone; packs flagged `parity-unverified`; none staged upstream |

| Failure mode | Effect | Guard |
|---|---|---|
| Emitter route 2 without xtask's checks | Unlicensed or unnormalized pack ingested by fs-matdb-store, which refuses only empty licence fields (B5 §5.1) | Replicated checks plus parity |
| Computed values served as zero-discrepancy answers | `material_answer` sets `discrepancy_rel 0.0`, `in_domain true` for every claim (DR-X5-11) | NL-05/06/08; computed never in chemdb |
| Acquiring data no law reads | Breadth without value (expansion plan) | INV-DATA-07 |
| Duplicate flexible-foam acquisition with FrankenSim | Wasted curation; conflicting cards | UA-27 |

**J-A.** P1, P2, P5, P6 and P11 are J-A's data; the foam anchors in §32.3 are its Null-0 and worker inputs. **J-B.** P3,
P4 and P7–P10; the varnish carrier is the precedent J-B must not misuse.

## 33. Licence tiers and the clean-room firewall
| Decision | Label | Reason | Source |
|---|---|---|---|
| FrankenChemistry assigns every source a tier; an upstream `permitted` string never implies T-OPEN | **DESIGN** | Upstream checks that a licence field is well-formed, not that it is lawful | `fs-matdb/CONTRACT.md`; C138 |
| Four tiers: T-OPEN, T-SHAREALIKE, T-FACTS, T-QUARANTINE; an unmapped licence fails closed to T-QUARANTINE | **DESIGN** | Corpus poisoning is a kill condition, not a fix-later | B5 §5; R1 §4.5; KILL-WEDGE-04 |
| No copyleft translation; external tools only as offline, convention-matched oracles | **DESIGN** | Zero foreign runtime dependencies; translation imports the licence | B7 §1.1 |
| No corpus counts as evidence before a lineage audit and de-duplication by upstream source | **DESIGN** | Compilations re-enter one measurement many times | R007; C133, C134, C137 |

### 33.1 What upstream enforces (FACT)
xtask refuses a manifest unless it has exactly one `redistribution permitted <terms>` record, one non-blank `citation`
and one non-blank `license` (B5 §5.1). fs-matdb refuses empty source or licence fields. Its contract says the L1 pack
codec "does not decide whether terms permit redistribution" and "a nonblank retained decision is provenance, not legal
advice". All 873 `seed-v1` manifests at `fc82b4a` (874 packs at `6383b27`, E013) say `permitted` (C138), including 461 facts-only and 2 CC BY-NC-ND 4.0 packs
(X2 A-06). FrankenSim's LICENSE is MIT with an OpenAI/Anthropic rider (B5; RISK-17 precedent). Whether the rider
reaches data packs is [U] (OPEN-OWN-13).

### 33.2 The tiers (R1 §4.5, amended)
`enum LicenseTier { OpenRedistributable, ShareAlikeIsolated, AttributedFactsBounded, QuarantinedNoRedistribute }`

| Tier | Admits | Lives in | Redistributable |
|---|---|---|---|
| T-OPEN | SPDX allow-list `CC-BY-4.0`, `CC0-1.0`, `MIT`, `BSD-3-Clause`; NIST works outside the SRD Act under 17 U.S.C. §105, with US jurisdiction recorded | `data/chemdb` | Yes, with attribution |
| T-SHAREALIKE | `CC-BY-SA-*` (e.g. ChEMBL CC-BY-SA-3.0; DFTB+ mio/3ob CC-BY-SA-4.0) | `data/chemdb/sharealike/`, own seal; never co-packed with T-OPEN | Under the same licence only |
| T-FACTS | Attributed numerical facts, no document text or table layout; ≤32 claims per source document (a policy cap; its legal sufficiency is [U], OPEN-DATA-07) | `data/chemdb` | Facts only |
| T-QUARANTINE | NIST SRD, NC or ND terms, unknown licence | `quarantine/` outside git; locator, digest and derived receipts only | Never |
| Hard reject | PoLyInfo (terms forbid redistribution and bulk acquisition; C138, C139), MatWeb, CAMPUS, UL Prospector (B5) | — | — |

| Source | Tier and pin (FACT unless marked) |
|---|---|
| PolyMetriX `CuratedGlassTempDataset` | T-OPEN, CC-BY-4.0; DOI `10.5281/zenodo.15210035`, md5 `833ca70192089b0613b3292394b91c57`, one file of 5,296,460 B, published 2025-04-14 (DR-X2-13); 7,367 cleaned experimental Tg points (B5). Labels are linear repeat units (DR-X2-03). Terms of its upstream literature not checked [U]. C138 cites record 15783761 v6 (2025-07-01) and a newer version: OPEN-DATA-05. B7's "T-QUARANTINE pending audit" is superseded. |
| RadonPy PI1070 | BSD-3; `Computed-MD`; no Tg role, because its 157-column header has no Tg column (DR-X2-14). B axis (cross-code) only. |
| NIST SRD, incl. TRC ThermoML | Never T-OPEN (DR-X2-12). T-FACTS or T-QUARANTINE until OPEN-DATA-01 resolves. |
| NIST non-SRD works | T-OPEN under §105. Of 55 `NIST-Public` packs, 3 hit SRD/SRM terms (SRM certificates) (X2). |
| OpenFF Sage; FreeSolv; QCArchive; PubChem NIH-origin fields | T-OPEN (B5, B7). PubChem depositor fields follow the depositor [U]. |
| FSRI materials database | No licence file → T-FACTS (B5). |
| NeurIPS Open Polymer Prediction 2025; QM9 mirrors | T-QUARANTINE until OPEN-DATA-02. The competition labels are MD-derived and never experimental (C133). |
| TraPPE (W7 pilot) | D-012 OPEN; parameters are dev-only fixtures, not shipped. OpenFF Sage (CC-BY-4.0) is the shippable alternative. |

### 33.3 Upstream licence strings → tiers
**DESIGN.** `data/chemreg/licence-map.toml` maps each free-text upstream licence string to a tier. Two curators sign
each row. An unmapped string is T-QUARANTINE. UA-26 asks FrankenSim for a machine-readable field so the map can shrink.

| Upstream string (count in `seed-v1`) | Tier |
|---|---|
| `CC-BY-4.0` (46); `CC BY 4.0 (url)` (13) | T-OPEN |
| `Work-of-the-US-Government-Public-Use-Permitted` (110); `NASA-NTRS-GOV_PUBLIC_USE_PERMITTED` (27) | T-OPEN with jurisdiction recorded; else T-FACTS |
| `NIST-Public-Information-Attribution-Requested` (55) | T-OPEN, except SRD/SRM-term packs → T-FACTS |
| `Attributed-Numerical-Facts-Only-No-Source-Document-License` (461); `…-No-Article-Redistribution` (7); `Published-Scientific-Facts-Attribution-Retained` (103) | T-FACTS |
| `CC BY-NC-ND 4.0` (2) | T-QUARANTINE: consumed in process by `UpstreamPackRef`; no derived pack is ever emitted |
| `FrankenSim-Original-Work` (7) | T-OPEN under FrankenSim's licence, with the rider recorded [U] |

### 33.4 The clean-room firewall (B7 §1.1)
| Class | Examples (licence FACT per B7) | Allowed use |
|---|---|---|
| Permissive code | RDKit (BSD-3) | Clean reimplementation from papers and docs; offline CI oracle |
| LGPL tools | — | Out-of-process offline CLI oracle only; reimplement from papers, never by translation |
| GPL code and data | Open Babel (GPL-2.0), OpenCalphad, GAFF2 (GPL-2.0+), LAMMPS | Strict wall. LAMMPS only as a black-box CLI reference. Open Babel and OpenCalphad rejected. GAFF2 parameters quarantined. |
| GFDL specs | OpenSMILES (GFDL-1.2) | Implement the grammar; never copy spec text into the repo |
| Proprietary, academic, NC | ORCA, COMPASS, MACE-OFF23 (ASL), Design-Expert, JMP, Polymer Genome, PoLyInfo, SGTE unary | Hard reject |

**DESIGN.** An oracle output carries `(tool, version, input_hash)` and a convention vector (G-VV-CGO-02). Parameters are
transcribed from two independent sources (G-VV-CGO-03). Restricted force-field parameters and ML weights live in
`quarantine/` and never enter a shipped pack.

### 33.5 Lineage audit and de-duplication (R007)
**FACT.** Four of PolyMetriX's nine sources are Bicerano-derived (C133). fs-vvreg's taint intersection tracks dataset
ids, so it cannot see that two datasets share upstream source material (C134).

**DESIGN (C137).** (1) Canonical polymer identity (`PolymerSpecId`). (2) A `LineageKey` per observation for the
primary reference. (3) De-duplication on `(PolymerSpecId, LineageKey)` before any split. (4) Splits grouped by family
and source. (5) A `CalibrationSplit` blind holdout frozen before model work. A group-contribution method calibrated on
Bicerano or van Krevelen data is never scored on a holdout of the same lineage. Acceptance test: a lineage audit of 50
"Gold" polymers (G-DATA-03). Lab random effects and lineage-aware scoring are upstream ask UA-17. Until it lands, the
local `LineageKey` is the fallback.

### 33.6 `xtask check-corpus-licenses` (G-DATA-06)
It runs in CI on every change to `data/` and before every `fchem-pack seal`. It checks that (1) every chemdb pack's
tier matches `licence-map.toml`; (2) no T-QUARANTINE bytes are in git, by path and by content hash against quarantine
digests; (3) no T-SHAREALIKE claim is co-packed with T-OPEN; (4) T-FACTS packs hold ≤32 claims per source document;
(5) NL-02 and NL-03 hold; (6) citations are non-blank and CC-BY attribution reaches derived artefacts; (7) oracle
fixtures carry tool, version, input hash and convention vector; (8) every corpus marked `evidence` passed its lineage
audit. A breach of (2)–(4) is KILL-WEDGE-04 (B5 KILL-B5-04): stop, remove the data, rotate the seal.

| ID | Rule (DESIGN) or question (OPEN) | Fail-closed default |
|---|---|---|
| INV-DATA-08 | The tier comes from `licence-map.toml`, never from an upstream `permitted` string | — |
| INV-DATA-09 | An unknown or unmapped licence is T-QUARANTINE | — |
| INV-DATA-10 | No corpus is evidence before its lineage audit and de-duplication | — |
| NL-11 | No value derived from a T-QUARANTINE source (fitted parameters, splits, scores) enters a redistributable pack | — |
| OPEN-DATA-01 (R1) | Do NIST/TRC ThermoML terms permit compiled derived packs? | T-FACTS extraction or fetch-at-test only |
| OPEN-DATA-02 (R1) | Exact licences of NeurIPS OPC 2025 and the QM9 mirrors | T-QUARANTINE |
| OPEN-DATA-05 | Which PolyMetriX record: 15210035 (R1) or 15783761 v6 and later (C138)? | Pin 15210035 by md5; a newer record enters only as a new pin after a row diff |
| OPEN-DATA-07 | Is the 32-claim T-FACTS cap legally sufficient? | Keep the cap; ask counsel (OPEN-OWN-13) |

| Failure mode | Guard |
|---|---|
| `permitted` read as a licence grant | INV-DATA-08 |
| NC or SRD data leaks through a fitted card | NL-11; check 2 |
| Bicerano-lineage holdout inflates a group-contribution score | §33.5; G-DATA-03 |
| An agent "ports" GPL code by translation | Firewall table; a review checklist item |

**J-A.** PCM thermophysics comes from NIST sources (T-FACTS or T-QUARANTINE, OPEN-DATA-01) and CC-BY composite
papers. **J-B.** Supplier datasheets are T-FACTS. PolyMetriX is the T-OPEN Tg backbone; PoLyInfo is never used.

## 34. Data acquisition and the minimum validation corpus
| Decision | Label | Reason | Source |
|---|---|---|---|
| Two bounded searches report by month 2: a crosslinked-PU series and six CC-BY PCM-composite DOIs | **DESIGN** | No cheap check shows whether admissible series exist | DR-X2-04, DR-X2-17 |
| The lab decision moves to month 3 | **DESIGN** | The network rungs' value claim depends on it | DR-X2-04; D-003 |
| Three corpus tiers, MVC-0…MVC-2, each tied to the claims it unlocks | **DESIGN** | A corpus is defined by the claims it lets us test | B5 §5.3 |
| Two-key curation for every transcribed value | **DESIGN** | Silent transcription error is undetectable downstream | IW-17 |
| Without a lab, claims stop at Estimated, and literature compilations stop at ER-E1 | **DESIGN** | Literature lacks the 15 `CorpusDataset` fields and stated uncertainty | fs-vvreg CONTRACT; C025, C026 |

### 34.1 Timeline
| When | Action | Output | Default if it fails |
|---|---|---|---|
| months 0–1 | Licence-aware survey of the flagship observables (C003, C139); ask OPEN-DATA-01/02 | `licence-map.toml`, source register | Sources stay T-QUARANTINE |
| by month 2 | PU-series search, two engineer-days: ≥8 crosslinked-PU formulations varying index, polyol M_n or functionality, with DSC Tg and DMA rubbery plateau, in CC-BY or T-FACTS tables (OPEN-DATA-11) | Table of series found and their licences, including "none" | Network rungs carry no value claim |
| by month 2 | PCM search, 1–2 days: ≥6 CC-BY DOIs with DSC plus contact-cooling or effusivity data on paraffin-in-polymer composites (OPEN-DATA-12) | DOI table | F-E2 unscored; the thermal half rests on synthetic oracles and `seed-v1` anchors |
| month 3 | OPEN-OWN-06 lab decision (R1's OPEN-OWN-LAB; moved from month 6) | §34.2 branch | No lab |
| month 4 | Tripwires: PM-3, fewer than 5 coupon benchmarks; PM-6, zero formulation-level measured pairs in MVC-0 | Owner alert | KILL-DATA-03 |
| month 6 | MVC-0 freeze; G-FC-1, relabelled "tooling and PCM thermal handoff proven" (DR-X2-03); E036 deadline for K1 | Sealed MVC-0 | KILL-DATA-04 |
| month 12 | MVC-1 freeze | Sealed MVC-1 | Ordinal claims stay unscored |
| months 12–24 | MVC-2, if the OPEN-OWN-06 lab batch is approved | Sealed lab corpus | Estimated ceiling (§34.6) |

**DESIGN, search protocol.** Queries, databases and dates are logged. Each hit is recorded with DOI, licence evidence
(the file or page hash), member count, which variables vary, which observables exist, and whether uncertainty is stated.
A search that finds nothing still produces its report: it turns K1 from `UNMEASURED-KILLED` into a recorded result
(D-004). "≥8" is a search target; the ≥25 % holdout is a floor (D-004).

### 34.2 The month-3 branch (D-003)
| State at month 3 | Consequence |
|---|---|
| Series found | Build rung-network and meso in months 6–12. Add the no-aging coating network coupon (ordinal Tg and plateau ranking plus a sol-fraction screen) to Wedge 1A (DR-X2-16). |
| No series; lab funded | As above, timed to the lab batch. |
| No series; no lab | No new physics crate beyond the month-6 row. Network outputs stay `Prior`. K1 is `UNMEASURED-KILLED` at month 6 (KILL-DATA-04). |

### 34.3 MVC tiers
| Tier | Contents (B5 §5.3, amended) | Unlocks |
|---|---|---|
| MVC-0 (month 6) | (1) ≥25 pure substances and PCMs: 12+ n-alkanes C14–C24, 8+ fatty acids and esters, 5+ reference solvents and monomers. Properties T_m, ΔH_f, ρ(T), c_p(T), k(T), 100 % with stated uncertainty or multi-source spread. ≥25 % scaffold holdout. B5's anchor values are [U] until curated. (2) PolyMetriX 70/15/15 scaffold split with a PU/polyester/polyether/polycarbonate slice. Amendment: those four classes total 944, so 15 % ≈ 142, short of B5's "≥150". The slice is defined by class label, and the plan states whether "held out" includes validation (DR-X2-03). RadonPy PI1070 is B axis only. (3) ≥10 coupon benchmarks: 4+ `seed-v1` anchors and 6+ CC-BY PCM composites, 2 held out. (4) Synthetic oracles: Stefan slab; contact step T_c = (e_s T_s + e_m T_m)/(e_s + e_m); Generalized Maxwell harmonic plus WLF; `PcmComposite` closure. (5) The PU series, if found. | Tooling and PCM thermal handoff; a Tg correctness bar; Estimated claims scored against NULL-0/1/2; no network value claim |
| MVC-1 (month 12) | ≥8 PU and PE/EVA foams at 30–320 kg/m³, with ≥4 CC-BY PU-foam papers (relative density, cell size, k, modulus, compression set). ≥12 pairwise hydrolysis and plasticizer studies, scored ordinally (Kendall τ, pairwise accuracy) and on G′(1 Hz) direction, never on absolute lifetime. NULL-R is scored only on rule-undecidable pairs (DR-X2-08). | Ordinal mechanism ranking at ER-E1; foam-scaling claims at Estimated |
| MVC-2 (months 12–24) | 6–10 physical coupons, 2–3 chemistries per flagship, raw instrument files, calibration certificates, all 15 `CorpusDataset` fields, ≥25 % of formulations untouched by calibration. B5 estimates $5K–$15K [U]. | First ER-V attempts (M4) on per-coupon comparisons |

**DESIGN, cluster sizing (C130, C132, C149).** Count independent clusters (lineage × specimen batch), not rows. Showing
a pass rate ≥ p0 with zero failures at γ = 0.05 needs n ≥ ln γ / ln p0: 14 clusters at p0 = 0.8 and 29 at p0 = 0.9.
For 80 % power at p0 = 0.8 against p1 = 0.95, about 30 to ≥37 clusters are needed, and roughly double that under
anytime-valid statistics (fs-eproc). So MVC-2's 6–10 coupons support per-coupon ER-V comparisons, never a rate claim.

### 34.4 Two-key curation (IW-17)
(1) Pin the source by hash and record its tier. (2) Two curators (human or agent, from different model families where
possible) extract it blind and independently. (3) A deterministic diff compares values, units, conditions, axes and
uncertainty. (4) A third pass or a human resolves conflicts, and the resolution is recorded. (5) Figure values carry a
`DigitizationBound` (pixel and axis error), kept apart from measurement uncertainty; a figure value with unstated
uncertainty stays `Unstated` plus the bound. (6) Agreement rates are kept per curator.

### 34.5 Gates, kills and open items
| ID | Condition (TARGET) or question (OPEN) | Fail-closed default |
|---|---|---|
| G-DATA-09 | MVC-0 complete: every row has stated uncertainty or a multi-source spread; splits frozen and lineage-audited; seal recorded before any model sees the holdout | — |
| G-DATA-14 | Planted transcription errors (unit, decimal shift, swapped axes) are caught by the two-key diff on 100 % of a fixture set | — |
| KILL-DATA-04 | No admissible PU series and no lab by month 6: network value claims leave the roadmap; K1 recorded `UNMEASURED-KILLED` (E036) | — |
| KILL-DATA-02 | A source whose resolved two-key disagreement exceeds the OPEN-OWN-11 threshold is dropped from evidence | — |
| KILL-DATA-03 | Fewer than 5 coupon benchmarks by month 4 (PM-3): J-A's public journey runs on synthetic oracles only; the lab ask goes to the owner | — |
| OPEN-DATA-11 | Does an admissible ≥8-member crosslinked-PU series exist? | No network value claim |
| OPEN-DATA-12 | Do six CC-BY PCM-composite DOIs exist? | F-E2 unscored |
| OPEN-OWN-06 (LAB) | Lab batch at month 3? | No lab; Estimated ceiling |

### 34.6 The Estimated ceiling without a lab
| Claim | Best status without a lab | Why |
|---|---|---|
| PCM coupon cooling vs literature | Estimated; ER-E1 | Literature lacks raw payloads and calibration records |
| Homopolymer Tg rank (GC) | Estimated, scored on a lineage-clean holdout | Compilation; cap ER-E1 |
| Network Tg or plateau ranking | `Prior`, or ordinal if a series exists | DR-X2-04, DR-X2-07 |
| Coating mechanism rank | Ordinal; ER-E1 | MVC-1; never absolute lifetime |
| Any Validated claim; DUR4 | Unreachable | Validated needs C/D data with complete metadata; DUR4 needs ≥59 units observed through the full horizon |

**J-A.** MVC-0 items 1, 3 and 4 are J-A's cooling half; MVC-1 foams are its mechanical half. **J-B.** The PU series
decides whether J-B gets a network-level claim; MVC-1's mechanism set is its durability evidence.

## 35. The lab round-trip kit (IW-09)
| Decision | Label | Reason | Source |
|---|---|---|---|
| Predictions are sealed before the lab sees specimens; specimen ids derive from the seal | **DESIGN** | Prevents post-hoc selection | IW-09 |
| The seal needs an independent acquisition commitment | **DESIGN** | The system controls its own ledger, so ledger order alone proves nothing | DR-X4-9 |
| Lab ingest uses the same extraction code as virtual runs | **DESIGN** | A second code path is a second, untested definition of the observable | IW-09; G-VV-CG3-10 |
| Shadow Lab rehearses the whole kit on synthetic worlds; the verifier always refuses its output | **DESIGN** | Tests the plumbing without minting evidence | IW-08 |

### 35.1 Flow
`predict.seal` → `lab.sheet` → physical run → `ingest.observation` → fitter (§36) → `predict.score`.

- **Seal.** The prediction set is hashed, and the seal hash is committed outside the system: a timestamp held by the
  lab, or a third-party hash deposit (DR-X4-9). The mechanism is OPEN-DATA-09; by default no score counts as ER-V
  without one.
- **Specimen ids.** `nonce_i = H(seal_hash ‖ i)`, printed on the sheet. The lab sees nonces, never predictions.
  `SpecimenRef` binds the nonce, `LotReceipt`, recipe revision and realized route.
- **Lab sheets** are versioned by `ProtocolId`. Each carries instrument, calibration certificate, operator,
  conditioning, specimen geometry and mass, and fields that map onto the 15 fs-vvreg `CorpusDataset` fields.

| Protocol | Required raw channels |
|---|---|
| DSC | t, T, heat flow, specimen mass; scan rate; cycle index |
| DMA | mode, f, T, strain amplitude, E′/E″ or G′/G″; geometry |
| Contact transient | T(t), q(t), contact pressure; initial temperatures |
| Probe tack | force–displacement, dwell, debond rate; probe material; contamination |
| Mass tracking | m(t), medium, T, RH |
| Compression set | h₀, h_s, h_r; dwell and recovery times and temperatures |

### 35.2 Retention and ingest
- **Raw retention.** The instrument-native file and its export are the immutable earliest-retained payload, hashed at
  receipt and kept for the life of any claim that cites them. The lab contract's data rights set the tier. Without
  redistribution rights, the data is T-QUARANTINE and only derived receipts are shared.
- **Same extraction.** `ingest.observation` calls the same `fchem-protocol` extraction functions (tan δ peak, DSC
  baseline and integration, compression-set formula) as a virtual run. Gate G-DATA-11: a virtual trace pushed through
  both entry points yields byte-identical observations.
- **Fitters** (detail in §36): DMA → Prony; multi-temperature DMA → WLF or Arrhenius after TTS tests; DSC → Tg, ΔH,
  onsets; PCM cycling → Q_N/Q_0 on the fixed original mass basis. Each emits a card and a `FitReceipt`.

**35.3 Shadow Lab (IW-08).** `Backend::Synthetic { world }` produces lab-sheet-shaped data from a hidden synthetic
world with planted parameters. Every artefact carries the `SHADOW` tag and its own corpus seal. Worlds rotate and are
sealed from discovery, so an agent cannot learn the planted truth. The verifier refuses all Shadow output as evidence
(NL-09). Shadow Lab is how the kit is exercised end to end before any lab spend (G-DATA-10).

**35.4 Why this is the only route to ER-V.** ER-V needs measured observations on the candidate's own material state,
with complete `CorpusDataset` metadata, stated uncertainty and a holdout frozen before model work. Literature
compilations cap at ER-E1. Computed values never qualify (NL-05, NL-06). Of the eight `level-c` acquisitions
FrankenSim has logged, 5 were rejected, e.g. for missing quantitative uncertainty or calibration certificates
(`data/vv-corpus/level-c/acquisition-log-v1.tsv`). The kit is the only producer under FrankenChemistry's control that
writes those fields at acquisition time.

| ID | Rule (DESIGN) |
|---|---|
| INV-DATA-11 | An observation enters chemdb only with a raw-payload hash, a seal-bound `SpecimenRef`, a `ProtocolId` and a calibration reference. |
| NL-09 | Shadow Lab and any `Backend::Synthetic` output never enter chemdb, a holdout, a score or an ER rung. |
| G-DATA-10 | Full Shadow round trip: the kit runs, every artefact is tagged `SHADOW`, and the verifier refuses ER-V. |
| G-DATA-11 | Ingest and virtual extraction are byte-identical on shared traces. |
| OPEN-DATA-09 | The independent commitment mechanism (lab timestamp, third-party deposit). Default: no ER-V score without one. |

| Failure mode | Guard |
|---|---|
| A lab reports only processed numbers | Sheet requires raw channels; ingest refuses without a payload hash |
| Specimens swapped or re-selected after results | Seal-derived nonces; independent commitment |
| Synthetic data laundered as a "lab" result | NL-09; `SHADOW` tag; separate seal |

**J-A.** DSC, contact-transient and compression-set sheets are J-A's lab path. **J-B.** DMA, probe-tack and
mass-tracking sheets are J-B's.

## 36. Materials-science analysis workflows
| Decision | Label | Reason | Source |
|---|---|---|---|
| Every analysis is a first-class gym study with a `StudyId`, a frozen fitter version and a `FitReceipt` | **DESIGN** | Fits are where quiet choices (baseline, grid, shift) hide | IW-09; Part IV |
| Each workflow declares its claim class and its refusals | **DESIGN** | A fitter that never refuses is a laundering path | G-VV-CG3-05, G-VV-CG3-06 |
| A fitted card is never stronger than its weakest input | **DESIGN** | Origin, tier and uncertainty propagate | NL-07; NL-10 |

| Workflow | Inputs | Outputs | Claim class | Refusal codes |
|---|---|---|---|---|
| DMA master curve | ≥3 isothermal frequency sweeps, E′/E″ or G′/G″ | a_T(T); `wlf_c1`, `wlf_c2`, `wlf_reference_temperature`; master curve | Measured-derived (UA-01 `Derived`) | `FCHEM-PROT-TTS-INVALID`, `-TWO-TG`, `-WLF-POLE` |
| Prony fit | master curve | GeneralizedMaxwell card, E_i ≥ 0, τ_i > 0 | Measured-derived | `-PRONY-NEGATIVE`, `-KK-FAIL`, `FS-MAT-VISCO-OUT-OF-BAND` |
| DSC extraction | heat-flow traces, mass, rate, cycle | `tg_dsc_*`, `latent_heat_*`, onsets, `supercooling_degree`, `pcm_latent_retention` | Measured-derived | `-BASELINE-UNSTATED`, `-OVERLAP`, `-MASS-MISSING` |
| Compression set | h₀, h_s, h_r vs recovery time | `compression_set_<method>` curve | Measured-derived | `-METHOD-POOL` |
| Sorption isotherm | equilibrium uptake vs activity at ≥1 T | GAB or Flory–Huggins card; `water_uptake_equilibrium` | Measured-derived | `-NOT-EQUILIBRATED`, `-FH-NO-BRIDGE` |
| Card generation | any fit above | constitutive-v1 card plus sidecar | inherits | `-AXES-MISSING` (G-DATA-13) |
| Mechanism discrimination | ≥3 temperatures, one endpoint | ranked mechanism set with evidence | Ordinal | `-TOO-FEW-T`, `-EXTRAPOLATION` |

**36.1 DMA master curve (TTS and WLF) (DESIGN).** Thermorheological simplicity is tested before shifting: van
Gurp–Palmen (phase angle vs |G*|) and Cole–Cole (E″ vs E′) curves must collapse within a declared tolerance [U: metric
and tolerance, fixed before data are seen]. Phase-separated PU (hard and soft segments) often fails; two Tg events are
refused (E087). Shift factors are fitted per temperature, then WLF or Arrhenius is fitted to a_T. A WLF card is
re-referenced exactly: C₁′ = C₁C₂/(C₂ + T₀ − T_r), C₂′ = C₂ + T₀ − T_r. Evaluation near the pole T = T₀ − C₂ is
refused (G-VV-CG3-05). With ≥3 temperatures, the Arrhenius curvature detector runs (G-VV-CG3-06). Validity axes are
the measured temperature window and frequency band. FACT: `hongda-pu65-deng2025-prony-reference` carries
`source_test_temperature_known 0`, so it cannot serve as a TTS anchor (DR-X2-07).

**36.2 Prony fitting with positivity (DESIGN).** A fixed log-spaced τ grid spanning the measured band, with
regularization chosen and frozen before fitting. Non-negative least squares enforces E_i ≥ 0, τ_i > 0
(G-VV-CG0-06(d)). A Kramers–Kronig consistency check runs on E′ and E″ (G-VV-CG0-10). The card is band-limited:
evaluation outside the fitted band refuses with `FS-MAT-VISCO-OUT-OF-BAND`. The output is a `constitutive-v1`
GeneralizedMaxwell card, never a `varnish_*` row (DR-X1-9).

**36.3 DSC: Tg, latent heat and supercooling (DESIGN).** The baseline method is a declared input (linear, sigmoidal,
or tangent) and is recorded. Tg is reported by the declared convention (`tg_dsc_midpoint` or `tg_dsc_onset`), with
heating rate and thermal history as axes. Latent heat is integrated over a stated window, per cycle. Supercooling is
`melting_onset_temperature − crystallization_onset_temperature` at the same scan rate. PCM retention is Q_N/Q_0 on the
fixed original mass basis (B4). Overlapping events without a registered deconvolution model are refused.

**36.4 Compression-set analysis (DESIGN).** CS = 100 (h₀ − h_r)/(h₀ − h_s) for ISO 815-1-type methods (B4). It is
stored as a curve against `recovery_time`; the FACT precedent is Plastazote LD33 at 0.09 (1,800 s) and 0.04 (86,400
s). Each method keeps its own key (§30.5). The original-thickness basis common for PU foam [U] gets
`compression_set_iso1856` (OPEN-ID-02).

**36.5 Sorption isotherm fitting (DESIGN).** Equilibrium is declared by a mass-change-rate criterion; points that fail
it are refused. GAB fits reuse the kitchen law-id precedent `gab-sorption-isotherm` (parameters x_m, c0, delta_h_c,
k0, delta_h_k; validity T). A Flory–Huggins fit with chain length runs only through `fchem-thermo-bridge` into
fs-thermochem (UA-08). Without it, the fit is refused. Uptake kinetics wait for a 1-D film diffusion law (UA-23).

**36.6 Card generation into `constitutive-v1` (DESIGN).** Every fit emits a `constitutive-v1` card with law id,
parameters in linear units and validity axes equal to the measured box. Mandatory endpoint axes are linted
(`fchem-packs lint`; DR-X1-4; G-DATA-13). Per-parameter uncertainty and covariance go in the sidecar until UA-11
lands. The `FitReceipt` binds input `ObservationRef`s, fitter version, regularization and output hash. Revisions go
through `MaterialCard::supersede`. Cards from measured inputs go to `data/chemdb`; cards from computed or Shadow
inputs go to `ledger/computed` only (NL-10).

**36.7 Mechanism discrimination from multi-temperature data (DESIGN).** Candidate models (single Arrhenius, two
competing channels as in `kitchen-oil-degradation-v1`, WLF-type) are fitted on all but one temperature and scored on
the held-out temperature, with the comparison rule frozen before data. The output is a ranked set with evidence, at
ordinal class. Fewer than 3 temperatures, extrapolation outside the measured range, or a service-life forecast from a
single accelerated test (KILL-WEDGE-05, from B5 KILL-B5-05; MR47) is refused.

| ID | Rule (DESIGN) |
|---|---|
| INV-DATA-12 | Every fit is a deterministic gym study, with fitter version and regularization frozen before holdout data are seen. |
| NL-10 | A fitted card inherits the weakest origin, tier and uncertainty of its inputs; fits on computed or Shadow inputs go to `ledger/computed` only. |
| G-DATA-12 | Planted-truth suite: synthetic Generalized Maxwell spectra recover E_i, τ_i within tolerance; two-Tg and non-superposable data are refused; synthetic DSC with known ΔH is recovered; negative-weight Prony is refused. |
| G-DATA-13 | A card missing its endpoint's mandatory axes is refused by `fchem-packs lint` (DR-X1-4). |

| Failure mode | Guard |
|---|---|
| A false master curve on thermorheologically complex PU | TTS tests; two-Tg refusal |
| An overfitted Prony series with negative weights | NNLS; KK check |
| Baseline choice silently moves ΔH | Declared baseline axis; `-BASELINE-UNSTATED` |
| A two-point Arrhenius extrapolated to years | `-TOO-FEW-T`; MR47 refusal |

**J-A.** DSC extraction gives the PCM latent budget and retention; compression set gives recovery; the foam master
curve gives the viscoelastic response. **J-B.** The coating master curve gives E′ near 1 Hz at skin temperature;
mechanism discrimination gives the ordinal durability rank. A modulus threshold never yields a binary tack verdict
(DR-X3-13).

# PART VI — FLAGSHIP JOURNEYS

A **journey** is one flagship's end-to-end path through the system, stored as data and run on every merge. §37 fixes
the method and the wedge exits G-WEDGE-00 to G-WEDGE-06. §38 walks J-A, the cooling viscoelastic foam. §39 walks J-B,
the soft-touch coating that does not turn sticky. §40 states, month by month, the strongest claim each journey may make
and what kills it. The two journeys are not symmetric, and the plan says so up front:

- **J-A** has its thermal core inside existing FrankenSim owners: `PcmComposite` calorics, fs-thermal enthalpy
  conduction and the effusivity partition (C078, C079). It can reach benchmark-scored estimates, but only if
  rights-cleared PCM-composite benchmarks exist (DR-X2-17).
- **J-B** has the readout end, a viscoelastic film law, and none of the causal middle from chemistry to modulus (C073,
  C075). Its honest products are screens, comparisons, mechanism discrimination and refusals that name the deciding
  measurement. If J-B ends as refusals plus a measurement plan, the system has worked (meta §7).

FrankenSim facts were read at the MOR evidence cutoff `6383b27a`, and the cited module docs were re-checked at
`fc82b4ab2e` (2026-11-27). Line numbers drift; module names are the stable pointer.

## 37. Journey method: journeys as data, receipts, wedge exits

### 37.0 Summary

| Topic | Decision | Label | Source |
|---|---|---|---|
| Where flagships live | Files under `data/journeys/<id>/`. No crate, module, type or feature flag is named after a flagship. | **DESIGN** | INV-SUB-05; R1 §1.1 |
| What a journey is | Ordered stages from catalogue ingredient to replayable verdict. Each stage is owned by one scheduled crate. | **DESIGN** | IW-01; MOR R013 |
| When it runs | Every merge to `main`. A red journey blocks the merge. | **DESIGN** | IW-01; D-002 |
| What counts as green | Every scheduled stage returns an allowed typed outcome. No stubs. Known answers hold. | **DESIGN** | IW-01 |
| Crate discipline | A product crate missing from every journey receipt for 14 days freezes (KILL-WEDGE-10). A crate created ahead of its row fires KILL-PORT-02. | **DESIGN** | meta §4; BET-03; R1 §1.5 |
| First public journeys | `J0-touch` (J-A-01), `J0-network` (J-B-01) and the coating refusal journey (J-B-02) | **DESIGN** | spine §6; D-002 |
| Wedge exits | G-WEDGE-00 to G-WEDGE-06 at months 2, 6, 12, 18, 24, 30 and 36 | **DESIGN / TARGET** | R1 §3.2; B5 §6.3 |
| Third flagship | A new `data/journeys/` directory: zero new crates, zero new protocol kernels | **DESIGN** | spine §7; INV-SUB-06 |

### 37.1 What a journey is

**DESIGN.** A journey is the thinnest complete path that exercises every product crate on a flagship's route (IW-01):
catalogue ingredient → exact recipe → cheapest admitted rung → typed slot claim → FrankenSim law through the worker, or
its typed refusal → protocol run → requirement verdict beside the null arms → ledger receipt → `fchem replay`.

It is the unit of progress for three reasons. First, it answers the top-ranked failure (RISK-01, PM-1): FrankenSim
reached 196 crates with 0 of 27 capabilities above L2 (E008; B5 §3.4), an outcome unit tests allow and a per-merge path
does not. Second, the first run exercises the worker boundary, the single asupersync package id and the claim types, so
seam defects surface on day one rather than at the first integration milestone. Third, each journey's CLI transcript is
checked in and executed in CI, so the agent quickstart cannot drift from the code.

Three rules govern every journey (IW-01, amended here):

- **Typed outcomes count as green.** A stage may return `Evaluated`, `Refused{code}` or `Indeterminate{unknowns}`,
  provided the journey file allows that outcome for that stage at the current phase.
- **No stubs.** Every stage that runs produces at least one quantity that was not an input (FrankenSim rule 2).
- **Reachability.** Every receipt lists the crates whose public API it exercised, taken from trace spans.

### 37.2 Journeys as data

**DESIGN.** Flagship specifics are data parameterising generic crates (INV-SUB-05). The layout is:

```
data/journeys/
├── INDEX.toml                     # ids, aliases, cadence, first phase, owning gate
├── j-a-01-touch/                  # J-A-01, alias J0-touch
│   ├── journey.toml               # stages, owner crates, allowed outcomes per phase, budget, cadence
│   ├── ingredients.toml           # IngredientRef per card, with licence tier (§33) and uncertainty status
│   ├── recipe.toml                # exact rational recipe in formulator-native units (IW-05)
│   ├── tasks/TASK-J-A-01-01.req   # requirement files; each compiles to an fchem-arena TaskId
│   ├── protocols.toml             # PROT-* cards by ProtocolId (§23)
│   ├── nulls.toml                 # NULL-0/1/2/R arms for this journey (§25)
│   ├── foils.toml                 # foil set audited before any campaign (IW-04; §28)
│   ├── expected/                  # GF-* known answers and labelled extraction traces
│   └── transcript.jsonl           # checked-in CLI transcript, executed in CI
├── j-b-01-network/                # J-B-01, alias J0-network
└── j-b-02-coating-refusal/        # J-B-02, the coating refusal journey
```

**DESIGN (type sketch; owner `fchem-gym`'s journeys harness).**

```rust
struct JourneySpec {
    id: JourneyId, flagship: FlagshipTag,  // "J-A-01" (alias "J0-touch"); the tag is data, never a crate or cfg
    spec_hash: ContentHash,                // BLAKE3 over the canonical encoding of the whole directory
    stages: Vec<JourneyStage>, tasks: Vec<TaskRef>,
    nulls: Vec<NullArmRef>, foils: FoilSetRef, // without nulls a journey cannot leave Indeterminate
    budget: RunEnvelope,                   // per run ≤ RULE 1.1; journey total declared; retries charged
    cadence: Cadence,                      // EveryMerge | Nightly | AtGate(GateId)
}
struct JourneyStage {
    name: StageName, owner_crate: CrateName, // the owner must have a creation-schedule row (§44)
    first_phase: Phase,                      // before it the stage is Absent: not run, not counted
    produces: Vec<ObservableKey>,            // ≥ 1 quantity that is not an input (INV-WEDGE-02)
    allowed: BTreeMap<Phase, Vec<AllowedOutcome>>, // Evaluated | Refused(code) | Indeterminate
    known_answer: Option<FixtureId>,         // GF-01 … GF-07
}
enum StageOutcome {
    Evaluated { claims: Vec<ClaimRowId> },
    Refused { code: RefusalCode, decides: MeasurementPlan },
    Indeterminate { flipping: Vec<UnknownRef> },
    Absent { crate_name: CrateName },        // owner crate not yet created: neither green nor red
    Failed { error: StageError },            // red
}
```

**Invariants.**

| INV | Rule | Enforced by |
|---|---|---|
| INV-WEDGE-01 | No crate, module path, public type or `cfg` feature carries a flagship name (`foam`, `softtouch`, `coating-flagship`, …). Flagship specifics live only under `data/journeys/`. Extends INV-SUB-05. | xtask lint over crate names, module paths, type names, features |
| INV-WEDGE-02 | No stubs: every run stage emits ≥ 1 observable absent from its inputs. | harness check on every receipt |
| INV-WEDGE-03 | **Outcome ratchet.** Once a stage has returned `Evaluated` at a passed gate, its refusals leave the allowed set for later phases. An outcome outside the allowed set turns the journey red. A regression cannot hide behind an honest-looking refusal. | harness; `journey.toml` diff review |
| INV-WEDGE-04 | A receipt is fresh only at the current HEAD with a matching `spec_hash`. Gate exits cite fresh receipts only. | xtask `check-maturity` |
| INV-WEDGE-05 | A journey's verdict inherits the weakest permission of its stage inputs (NL-07). No journey output cites a gate result as evidence for a formulation claim (RISK-06). | `fchem-claim`; KILL-WEDGE-14 |
| INV-WEDGE-06 | Every journey declares null arms and a foil set. Without them it can emit only `Indeterminate`. | harness |

### 37.3 Receipts on every merge, and the 14-day freeze

**DESIGN.** CI runs each journey whose `cadence` is `EveryMerge` and writes a `JourneyReceipt`:

```rust
struct JourneyReceipt {
    journey: JourneyId, spec_hash: ContentHash, git_rev: Rev, toolchain: ToolchainId,
    stages: Vec<(StageName, StageOutcome, Option<RunReceiptId>)>,
    crates_exercised: BTreeSet<CrateName>,      // from trace spans, not declared
    determinism: DeterminismClass,              // weakest owner wins (§45)
    budget_used: ResourceUse,                   // cumulative, including retries and resumes
    verdicts: Vec<(TaskId, TriState)>, null_margins: Vec<(NullArmRef, Margin)>, // Satisfied|Violated|Indeterminate
    passport: PassportDigest,                   // IW-03 claim passport
    replay: ReplayHandle,                       // `fchem replay <receipt>`; same-ISA bit replay (G5)
}
```

| Rule | Content |
|---|---|
| Runner by phase | At M0 (months 0–2) neither `fchem-gym` nor `fchem-cli` exists. The journeys run as an `fchem-vv` test target (ADR-016.7), invoked by a bootstrap runner, `xtask journey`, which reads the same `data/journeys/` files and writes the same receipt schema as canonical JSON under `ledger/journeys/`. From M1, `fchem journey run <id> --json` replaces it, and receipts move into the receipts-only `fchem-ledger` that ADR-016.5 moves to M1. M0 receipts import losslessly (§44). |
| Harness dependencies | Verdicts and null arms need a minimal `fchem-arena` at M1 (ADR-016.4). `fchem-gym` depends on `fchem-ir`, which ADR-016.6 creates at M1 in a minimal form (AST and schema for single runs, paired contrasts and replicate sets; §44.3). |
| Envelopes | Each run stage executes under `fchem-runtime`'s RULE 1.1 hard cap: ≤ 16 GiB, ≤ 8 cores, ≤ 3,600 s. Retries and resumes are charged cumulatively. A cancelled run drains, finalizes and writes a `RunOutcome::Cancelled` receipt. It is red, because later stages produced no typed outcome. |
| 14-day freeze (KILL-WEDGE-10) | A product crate absent from `crates_exercised` in every receipt for 14 consecutive days is frozen: no new public items. It unfreezes when a receipt exercises it again. The operator may instead merge or delete its plan row (BET-03). Tool and test crates (`xtask`, `fchem-vv`) are exempt. |
| KILL-PORT-02 alongside | A crate created ahead of its creation-schedule row, or beyond the M0 list, fires KILL-PORT-02 (R1 §1.5). With the freeze, breadth is bounded from both ends: no crate early, no crate idle. |
| Claims registry | Each journey output that a surface may show has a row in `fchem-claims.json` (§49). A journey cannot print a number that has no registry row. |

### 37.4 The journey register

**FACT (closure check, D-002).** Over R1's dependency column, `J0-touch` needs 12 main-workspace crates plus the
worker workspace, `J0-network` needs 9, and both need 13. With X-R1-6's merges the figures are 9 and 10.

| ID (alias) | Path | Earliest run (owner added) | Allowed outcome at first run | Gate |
|---|---|---|---|---|
| J-A-01 (`J0-touch`) | PCM card + matrix card → exact recipe → latent budget → worker: `PcmComposite` on fs-thermal's enthalpy timeline → PROT-TOUCH-01 (initial touch) and PROT-TOUCH-02 (sustained absorption), scored separately | Identity and recipe stages month 1; worker stage from the later of G-WEDGE-00 and G-WK-00 (ADR-016.10), once `fchem-fsim-client` exists (M1); by month 6 at the latest (D-002) | Worker stage `Refused(FCHEM-WK-NOT-ADMITTED)` until worker admission G-WK-01 passes | G-WEDGE-01 thermal half |
| J-B-01 (`J0-network`) | Diol + triol + diisocyanate at a stated index → exact equivalents (IW-05) → gel point, sol fraction, affine/phantom plateau bracket, Rank-capped beside R∅ | Stoichiometry (index, exact equivalents) at M0, month 1; gel point and plateau bracket at M1, when the minimal `fchem-rung-network` lands (ADR-016.3) | Network stages `Absent` until then | G-WEDGE-00 (worker-free) |
| J-B-02 (coating refusal) | "Won't turn sticky over time" → requirement → typed MR47 refusal + measurement plan | From the first claim crate (D-002) | `Refused(FCHEM-DUR-SERVICE-LIFE)` is the *expected* outcome | G-WEDGE-00 |
| J-A-02 PCM recharge | PROT-DSC-02 (melt and slow-rate cooling segments); finite-rate crystal-fraction composite (C082); recharge observable | M2 (`fchem-laws`) | Recharge refused until the variant exists | G-WEDGE-02 |
| J-A-03 Foam body | Cellular scaling, composite k bounds, foam-layer effusivity, Prony comfort at skin temperature | M2 (`fchem-rung-meso`) | Endpoint or refusal | G-WEDGE-02 |
| J-A-04 Compression set | PROT-CS-01…03; physical part by Prony recovery; chemical part refused | M2 physical, M3 discrimination (`fchem-durability`) | Chemical part `Refused(FCHEM-DUR-CHEMICAL-SET)` | G-WEDGE-03 |
| J-A-05 Cycling retention | Latent retention after thermal against mechanical cycling, as DUR1–DUR3 forecast objects | M3 (`fchem-durability`) | Measured values only | G-WEDGE-05 |
| J-B-03 Coating DMA | PROT-DMA-01 near 1 Hz at skin temperature from a measured master curve; E-to-G conversion | M1 protocol, M2 data (`fchem-protocol`, worker) | Out-of-band and through-Tg refusals | G-WEDGE-01 |
| J-B-04 Coating screen | Within-family ranking against NULL-R (BET-08) | M2 (`fchem-arena`, `fchem-rung-network`) | Indeterminate until undecidable pairs exist | G-WEDGE-02 |
| J-B-05 Coating exposure | Three state variables; MechanismDiscrimination; durability forecast objects | M2–M5 (`fchem-durability`) | `Refused(FCHEM-DUR-MECHANISM-UNRANKED)` before marker data | G-WEDGE-03 |
| J-B-06 Tack transfer | Paired DMA and probe tack on oil-exposed films (BET-10) | When data exist (`fchem-arena`) | Indeterminate | — |

**DESIGN.** Each phase adds stages to existing journeys, or new journeys under the same flagship tag. A phase exits
only when every journey scheduled for it is green with a fresh receipt. J-B-02 needs no `fchem-durability`: the refusal
comes from `fchem-claim` and `fchem-admit`, because a missing probe-tack endpoint makes the claim Indeterminate
(D-002). Its plan cites protocol cards by id, so it runs before `fchem-protocol` exists.

### 37.5 Wedge exits: exact criteria

An exit holds only when **every** row for its gate holds with fresh receipts (INV-WEDGE-04). A row with a named
fallback may exit on that fallback, stated in the gate record. A row whose fallback is "none" blocks the exit.
Maturity words follow FrankenSim's L1–L5 verbatim; "L3-RANK" and "L4-COUPON" are not used (DR-X2-10).

| Gate (month; phase) | # | Exit criterion | Fallback if unmet | Source |
|---|---|---|---|---|
| **G-WEDGE-00** (month 2; end of M0; was G-FC-0) | 1 | Week-1 compile receipt on `nightly-2026-08-31`. One asupersync package id in the main lock on every CI run. | none | G-SUB-01/02; INV-SUB-03 |
| | 2 | `xtask check-corpus-licenses` rejects 100% of planted NC-ND, quarantine-tier and unlicensed packs | none | KILL-WEDGE-04 |
| | 3 | An fs-matdb pack round trip compiles and replays bit-identically | none | B5 G-FC-0 |
| | 4 | Structure parsing over the PolyMetriX set pinned to DOI `10.5281/zenodo.15210035` is deterministic over two runs with zero panics. **TARGET:** 100% parsed; each non-parse is a typed `FCHEM-IO-*` refusal and counts against the target. | target miss recorded | DR-X2-13 |
| | 5 | Incremental test build ≤ 60 s (**TARGET**) | KILL-WEDGE-01 fires above 90 s | B5 |
| | 6 | `fchem-admit` mints `Verified` only from enclosure certificates. Tests A-1, A-2 and A-9 pass. The colour gate G-VV-CGR-03 is live. | none | G-GYM-09; G-CLM-02; G-DATA-02; D-005 |
| | 7 | J-B-01's stoichiometry stage and J-B-02 run on every merge with fresh receipts | none | D-002 |
| | 8 | The M0 crate list is dependency-closed and KILL-PORT-02 has not fired | none | ADR-016 |
| | 9 | Owner-ruling packet sent in week 1. The PU-series search (DR-X2-04) and the PCM-composite DOI search (DR-X2-17) have reported series, licences and DOIs. | none | DR-X2-04; DR-X2-17 |
| | — | Ceiling: L1–L2 capabilities. Claims are `Verified` exact arithmetic, `Estimated` Prior, or typed refusal. | — | — |
| **G-WEDGE-01** (month 6; end of M1; was G-FC-1). Label: "tooling and PCM thermal handoff proven". | 1 | `fchem-fsim-worker` evaluates `PcmComposite` on fs-thermal's enthalpy timeline for J-A-01 after worker admission G-WK-01. Same-ISA replay is bit-identical. | none | DR-X2-03 |
| | 2 | Known answers hold. GF-02a: 240 kJ/kg, relative error ≤ 1e-9. GF-02b: 26.5 °C, finite slab within 1% at early time. GF-01: E′ = 5.5 MPa, E″ = 4.5 MPa, tan δ = 0.81818 (≤ 1e-12). GF-03: CS = 0.3894. | none | G-GYM-01 |
| | 3 | Unsupported assays are refused: a virtual PROT-TACK-01 and a DMA sweep through Tg both return typed refusals | none | B3 §6.4 |
| | 4 | A same-recipe history collision is detected: wet→hot ≠ hot→wet | none | G-ID-01; A-4 |
| | 5 | Contact transient and latent capacity are scored separately, and neither is labelled "cooling" | none | OPEN-OWN-05 |
| | 6 | F-E2 (±25% on held-out PCM-composite benchmarks) is scored, given ≥ 5 rights-cleared benchmarks admitted by month 4 | KILL-WEDGE-09 has fired. The gate record states that the thermal half rests on synthetic oracles and seed-v1 anchors only. | B5; DR-X2-17 |
| | 7 | Tg and PCM metrics pass as **correctness** gates, never as value evidence. On the sealed MVC-0 scaffold hold-out: Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global and ≤ 25 K in-family; PCM Tm/ΔHf ranking ρ ≥ 0.85 (**TARGETs**). | none | DR-X2-03; B5 |
| | 8 | ≥ 3 virtual-experiment protocols run end to end with fresh receipts | KILL-WEDGE-06 | B5 |
| | 9 | Both J0 journeys emit CLI `--json` with a claim passport, and no product crate is frozen by KILL-WEDGE-10 | none | IW-03 |
| | — | Reported but not exit conditions: W7 liquid density, a G-VV gauntlet gate (DR-X2-05). The coating network coupon enters only if a PU series was sourced by month 3 (DR-X2-16). | — | — |
| **G-WEDGE-02** (month 12; end of M2) | 1 | J-A-03: cellular scaling returns an endpoint or refuses (G-VV-CG3-08). Composite k bounds bracket the Maxwell–Eucken value (B2 G-R2). With ≥ 8 MVC-1 foams, held-out foams are ranked on touch and stiffness beside NULL-0/1/2. | ranking recorded as unscored | B2; B5 |
| | 2 | J-A-02: the finite-rate crystal-fraction composite in `fchem-laws` reproduces a planted supercooling fixture, and PROT-DSC-02 runs end to end | none | C082 |
| | 3 | J-B-04: the coating screen is scored only on rule-undecidable within-class pairs, against NULL-R. B5's ≥ 80% pairwise ordinal accuracy (**TARGET**) applies to those pairs only. | KILL-WEDGE-12 | DR-X2-08; BET-08 |
| | 4 | 100% of planted "N-year service life" queries return the typed MR47 refusal | none (Sev-0) | KILL-WEDGE-05 |
| | 5 | The anti-exploitation suite catches 100% of planted gaming candidates | none | KILL-WEDGE-08; BET-15 |
| | 6 | The coating schema carries the three state variables. G-DUR-01 (A-5): an equal-G′ pair with a different counterface or contamination returns Indeterminate unless probe results exist. | none | C067; D-008 |
| | 7 | KILL-RUNG-01 (K1) measured at month 9 as a frozen paired test, or recorded `UNMEASURED-KILLED` at month 6 | none | E036; D-004 |
| | 8 | Both flagship journeys run on one CLI/MCP surface with fresh receipts | none | — |
| | — | If the D-003 freeze branch was taken at month 3 (no PU series, no lab), rows 1–3 exit on tooling only and no physics crate beyond the month-6 row is created | — | D-003 |
| **G-WEDGE-03** (month 18; end of M3) | 1 | The MD per-slot admission decision is recorded, applying the owner's C113/C116 rulings | owner defaults apply | DR-X3-08; OPEN-OWN-02/04 |
| | 2 | The mechanism-change detector catches a planted two-mechanism non-Arrhenius shift with ≥ 90% power and ≤ 5% false positives (**TARGET**), with power reported against a stated competing channel | none | B5; C142 |
| | 3 | MVC-2 scoped validation runs if the owner funded the lab | gate records "no L4" | OPEN-OWN-06 |
| | 4 | J-A-04: compression-set discrimination (physical against chemical or structural) on dry and humid aging data | typed refusal | C086 |
| | 5 | J-B-05: MechanismDiscrimination from measured exposure markers | typed refusal | D-008 |
| **G-WEDGE-04** (month 24; end of M4) | 1 | Blind held-out formulation rankings reproduce for both flagships where eligible data exist | unscored where none exist | B5 G-FC-4 |
| | 2 | Zero stale receipts. Zero open default-path claim-integrity defects. | none | INV-WEDGE-04 |
| | 3 | The third-party verification bundle (fs-package / fs-checker) is green | none | B5 G-FC-4 |
| | 4 | First ER-V attempts, only through `fchem-admit`. Each needs an independent acquisition commitment, an anchored-source receipt, and ≥ 14 independent clusters with zero failures at p0 = 0.8 (about 30–37 for 80% power). | no ER-V | DR-X4-9; C149; D-004 |
| | 5 | Every [M] lane has graduated through its own gate or been shelved with its state recorded | none | — |
| **G-WEDGE-05** (month 30; end of M5) | 1 | DUR2/DUR3 checkpoint forecasts exist for every running exposure series, each sealed before its checkpoint measurement and scored at it (§10) | none | C144 |
| | 2 | Assimilated posteriors stay `Estimated` (fs-assimilate has no promotion API). No output converts chamber or model time to field time. | none | E141; MR47 |
| **G-WEDGE-06** (month 36; end of M6) | 1 | The earliest DUR4 claim stands on ≥ 59 representative units observed through the full stated horizon. Zero failures in 59 gives a one-sided 95% upper bound of 0.0495 on the failure fraction. | no DUR4 claim | DR-X1-8; B4 |
| | 2 | Final journey receipts are archived with replay handles | none | — |
| | — | If the owner caps the plan at 24 months, G-WEDGE-05 and G-WEDGE-06 do not exist and no DUR4 claim is made | — | OPEN-OWN-08 |

### 37.6 Adding a third flagship as data (worked sketch; ILLUSTRATIVE)

**DESIGN.** A new flagship is a new directory, not new code: neither the protocol-kernel count nor the crate list
changes (INV-SUB-05, INV-SUB-06). The sketch uses a **thermal-interface pad**, a compliant filled pad between a chip
and a heat sink. It is **illustrative only**: unregistered IDs, off the roadmap (OPEN-WEDGE-06), chemistry [U].

```
data/journeys/j-c-01-tim-pad/   # ILLUSTRATIVE, unregistered: id "J-C-01", flagship tag "C"
├── journey.toml       # stages: identity, recipe, network, composite-k, impedance, deflection, bleed, verdict
├── ingredients.toml   # silicone matrix precursors and a ceramic filler as an opaque grade [U]
├── tasks/             # TASK-J-C-01-01 through-thickness impedance at a declared pressure (bounds-only);
│                      #   -02 deflection window AND compression set ≤ X; -03 extractable oil after a hold ≤ X
├── protocols.toml     # PROT-TOUCH-02 (run to steady state), PROT-CS-01, PROT-SOL-01, PROT-AGE-01
├── nulls.toml         # NULL-0 nearest pack; NULL-1 rule-of-mixtures k; NULL-R "more filler: more k, less compliance"
├── foils.toml         # aluminium block; free silicone oil; unfilled gel; all-Unstated card
└── data_needs.toml    # matrix and filler k with stated uncertainty; one measured in-family impedance anchor
```

| Step | What the author does | What is reused | What is refused, and why |
|---|---|---|---|
| 1 | Owner names the task and its requirement families | `fchem-arena` requirement language | Without thresholds, bounds-only (OPEN-OWN-11) |
| 2 | Map each atom to an existing kernel | `contact_transient` (steady limit), `load_unload`, `mass_tracking`, `isothermal_hold` | An atom needing a new kernel is refused. Adding a kernel is a ratcheted ADR change (INV-SUB-06), never a flagship-local one. |
| 3 | Map each property to keys under R1 §4.2 rules | Existing keys; new keys such as `thermal_impedance` with `contact_pressure` and `thickness` axes are data, without an `fchem_` prefix | A query that omits a declared axis is refused |
| 4 | Network stage | `fchem-rung-network` gel point and w_sol (Rank) | Plateau G′ off the rubbery plateau (FCHEM-RUNG-OFF-PLATEAU) |
| 5 | Composite stage | `fchem-rung-meso` Hashin–Shtrikman bounds | For high filler/matrix conductivity ratios the bounds are likely too wide to decide [U]; the honest form is `NoUsefulBound` until an in-family anchor allows an `AnchoredContrast` |
| 6 | Impedance stage | fs-thermal conduction, which already carries an optional areal contact resistance per link | Interface resistance is a declared input, never predicted |
| 7 | Bleed stage | `mass_tracking` with Fick and partition (`fchem-rung-meso` film-migration fallback, UA-23) | Absolute bleed kinetics without a measured D (Rank only) |
| 8 | Foil audit, then nulls, then CI cadence | IW-04 audit; NULL arms; receipts | An aluminium block passing the impedance atom reveals a missing compliance atom |

A **low-VOC sealant** would follow the same steps. Its emission observable maps to `mass_tracking` volatile loss. Its
cure chemistry needs condensed-phase kinetics, which has no owner today (UA-06, UA-07; D-007). It would therefore end
like J-B: screens and refusals with a measurement plan. That outcome is acceptable and shows the method is general.

### 37.7 Failure modes of the journey method

| Failure | Earliest signal | Countermeasure |
|---|---|---|
| Green journeys, no value (RISK-06, PM-6): proxy gates pass and nothing transfers to formulations | Month 4: zero formulation-level measured pairs in MVC-0 (DR-X2-21) | G-WEDGE-01 relabelled; KILL-WEDGE-14 on proxy citation; DR-X2-04 search |
| Honest refusals mask regressions | A stage flips back from `Evaluated` to `Refused` | INV-WEDGE-03 outcome ratchet |
| Journeys pass by stubbing | Stage outputs equal inputs | INV-WEDGE-02 |
| Breadth death (RISK-01, PM-1) | Crates created early, or idle crates | KILL-PORT-02; KILL-WEDGE-10 |
| Flagship code leaks into crates | A `foam_*` module, or a `cfg(feature = "softtouch")` | INV-WEDGE-01 lint |
| Journey CI cost grows past the merge budget | Every-merge wall time rising | Declared journey budgets; heavy stages move to `Nightly` cadence, while every-merge keeps one thin path per flagship |
| Synthetic cards are mistaken for evidence | A passport without a `synthetic` marker | Synthetic cards carry the marker; NL-05 keeps them out of `data/chemdb` |
| The journey encodes a premise the evidence contradicts | E.g. "cooling" means one observable | Two scored observables (§38.1); OPEN items with defaults |

### 37.8 OPEN items for the method

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-WEDGE-01 | Move a minimal `fchem-rung-network` (gel point, ideal Macosko–Miller w_sol and ν_e, affine/phantom bracket; no kinetic MC, no scission) to M1 so J-B-01's network stages run early (D-002; ADR-016) | Network stages stay `Absent` until the crate's scheduled row. J-B-01 ends at exact stoichiometry. **Decided by ADR-016.3 (§44.3):** the minimal crate (closed forms only) is in the M1 row; the default holds only until it lands. |
| OPEN-WEDGE-06 | Adopt a third flagship | None adopted. §37.6 stays illustrative. |

## 38. J-A — cooling viscoelastic foam

### 38.0 Summary

| Question | Answer | Label | Source |
|---|---|---|---|
| What does "cooling" mean? | Two observables, initial touch and sustained absorption, scored separately. Recharge is a third. | **OPEN** (default: score both) | OPEN-OWN-05; C095 |
| Which chain is most representable? | Latent-capacity exhaustion: `PcmComposite` + composite conduction bounds + effusivity partition | **FACT** | C079 |
| Is capacity exhaustion aging? | No. It is a first-law design limit. | **FACT** | C077 |
| Can supercooling be modelled with existing code? | No. `PcmComposite` takes an equilibrium curve with no internal variable, so a new composite variant is needed. | **FACT** | C081, C082 |
| Does compression cycling damage capsules? | Unknown. No study measured enthalpy after mechanical cycling. | **HYPOTHESIS** | C083; E099 |
| Compression set | Physical part modelled (Prony recovery). Chemical or structural part refused. | **DESIGN** | meta §1.2; C086 |
| Instantaneous touch benefit of PCM | Under 1 K in a semi-infinite Fermi estimate; sustained buffering 5–10 min | **HYPOTHESIS** ([U] inputs) | B2 §2.6 β5 |
| First journey | J-A-01 (`J0-touch`), months 2–6 | **DESIGN** | D-002 |

### 38.1 What "cooling" means

**FACT.** "Cooling" names at least two observables with different physics (C095):

- **Initial touch:** the temperature or heat flux felt in the first seconds. Qmax "indicates the instantaneous thermal
  feeling sensed when there is initial contact" and "largely depends on the contact area" (E090). For two
  semi-infinite bodies T_c = (e₁T₁ + e₂T₂)/(e₁ + e₂), where e = √(kρc_p) is the effusivity.
- **Sustained absorption:** heat taken up over a session. Near the melting range it is bounded by the latent capacity
  m_PCM·Δh of the heated contact zone. Once that zone has melted, uptake falls to sensible storage and conduction until
  the PCM refreezes (C077).

**HYPOTHESIS (Fermi; typical inputs [U]; B2 §2.6).** Take skin effusivity ≈ 1,500 W·s^½·m⁻²·K⁻¹ and an unloaded PU foam
with k = 0.035 W/(m·K), ρ = 50 kg/m³ and c_p = 1,500 J/(kg·K), so e_f ≈ 51. With skin at 34 °C and foam at 22 °C,
T_c ≈ 33.6 °C. Adding 30 wt% PCM with L = 200 kJ/kg over a 4 K window raises e_f to ≈ 170 and gives T_c ≈ 32.8 °C:
under 1 K of instantaneous benefit. A 1 cm surface layer holds 30 kJ/m², which lasts 5–10 min against 50–100 W/m² of
body heat flux. **Falsifier:** a measured contact-temperature drop > 3 K at matched loading (B2 β5).

**FACT.** Two caveats bound these numbers (C111). Thermal penetration depth is about 0.5–0.8 mm at 1 s and 1.6–2.6 mm
at 10 s, comparable to cell sizes of 0.2–1 mm [U], so scale separation is weak for second-scale contact. Radiative
conductivity is about 10% of k_eff and is absent from a conduction-only model.

**DESIGN (default for OPEN-OWN-05).** Every J-A run reports three separately labelled scores, none called "cooling":

| Score | Observable | Protocol | Task |
|---|---|---|---|
| `initial_touch` | T_contact(t) and q(t) over the first seconds, at declared initial temperatures and contact condition | PROT-TOUCH-01 | TASK-J-A-01-01 |
| `sustained_absorption` | Q(t) per contact area over a declared duty; time to latent exhaustion | PROT-TOUCH-02 | TASK-J-A-01-02 |
| `recharge` | Crystallization onset against the return ambient; recovered capacity after a rest interval | PROT-DSC-02, PROT-TOUCH-02 rest-and-repeat | TASK-J-A-02-01 |

If the owner picks "initial touch", the other two remain diagnostics. If the owner picks "sustained absorption",
S002/C151's path applies: it needs the C094 specification and at least one measured session heat-flux trace.

### 38.2 The physics chain and the claim class of each stage

| # | Stage | Physics | Owner | FrankenSim module (worker) | Status | Claim class: origin · form · max permission · rung |
|---|---|---|---|---|---|---|
| 1 | Formulation | Polyol, isocyanate, water index, surfactant; PCM type, loading, capsule size and shell, nucleating agent (IW-05 units) | `fchem-formulation` | — | Build at M0 | Computed, exact · Absolute · `Verified` only via an `fchem-admit` enclosure certificate |
| 2 | Foam morphology | Relative density, open-cell fraction, cell size, strut fraction. No foaming-process model exists (E037). | `fchem-rung-meso` (records) | — | Cell and strut statistics are data; none in matdb (C098) | Measured input, or refusal |
| 3 | Cellular scaling | Gibson–Ashby modulus and strength power laws [U] (E039), endpoint or refuse | `fchem-rung-meso`; law id `fchem-cellular-<model>` | none: no cellular-solid law (C078) | M2 | Computed · Prior · Rank · ER-E0 |
| 4 | Composite thermal properties | Parallel/series layers (not a foam rule); Hashin–Shtrikman and Maxwell–Eucken bounds; radiation flagged | `fchem-rung-meso`; worker | `thermal/conduction/composite` | Bounds at M1–M2; 3-D fallback via fs-conduction only if bounds fail (meta §2) | Computed · AnchoredContrast or NoUsefulBound · Rank · ER-E0 |
| 5 | PCM calorics and latent budget | Fixed-mass, local-thermal-equilibrium composite enthalpy; equilibrium melting chart; budget w·Δh | worker; `fchem-claim` | `phase/composite` (`PcmComposite`) | Reuse at M1 | Computed · Prior · SeedPrior · ER-E0 |
| 5b | Supercooling | Finite-rate crystal fraction per PCM population; source-bound Nakamura rates | `fchem-laws` adapter | `phase/crystallization` (cannot drive `PcmComposite`; C082) | New composite variant at M2 | Computed (from M2) · Prior sensitivity bracket · SeedPrior · ER-N before M2 |
| 6 | Contact transient | Two-layer 1-D enthalpy conduction (skin analog + composite layer); effusivity partition | worker | fs-thermal `enthalpy/conduction`; fs-system `thermal_effusivity`, `effusivity_partition` | Reuse at M1 (DR-X2-15: no new solver) | Computed (worker) · Prior → Ordinal · Rank · ER-E0; ER-E1 only if F-E2 is scored |
| 7 | Viscoelastic comfort | Prony/WLF in band; finite-strain visco-hyperelasticity | worker | `visco`, `visco/temperature`, `visco_hyper` | Reuse; no moisture shift (C085) | Calibrated from a measured card in band · AnchoredContrast for in-family edits · AnchoredDelta · ER-E0 |
| 8 | Compression set, physical | Prony recovery after a strain hold (GF-03) | worker + `fchem-durability` | `visco` | M2 | Computed · Prior, flagged `mechanism-incomplete` · Rank · ER-E0 |
| 8b | Compression set, chemical or structural | Dual network (E093) or cell collapse (E094) | — | partial seam: `visco_hyper::change_reference_from` (prescribed, not kinetic; E107) | Not built before a discriminating test (R010) | Refused |
| 9 | Latent retention after cycling | Measured Q_N/Q_0 on a fixed original-mass basis (B4) | `fchem-durability` | — | M3 | Measured only · positive colour only through `fchem-admit` · DUR1–DUR3 |

**FACT.** `PcmComposite`'s contract assumes shared temperature, retained constituent masses, additive volumes and
enthalpy, no reaction or mixing heat, and phase change in the PCM only (`phase/composite.rs` module doc). It can
represent capacity exhaustion, but not capsule loss, leakage or supercooling.

**DESIGN.** A computed claim carries an `EstimatedDeclaration` and never takes a positive colour (NL-06). `Validated`
stays deny-all until a `ReceiptStore`, an independent acquisition commitment and independent anchored measurements
exist; `fchem-admit` mints `Verified` only for model-free enclosures, from M0 (ADR-004 as amended, §7.1).

### 38.3 Failure modes

| Mode | Kind | Evidence | Discriminating observation (C091) | Plan treatment | Claim permitted |
|---|---|---|---|---|---|
| Latent capacity exhausted within a session | Design limit, not aging | **FACT** (C077) | Session heat-flux trace plus rest-and-repeat | Scored as time to exhaustion under declared duty | Estimated, bounds-only until thresholds are set |
| PCM fails to refreeze (supercooling) | Recharge failure, no material lost | **FACT/PARTIAL** (C080). Microencapsulated n-octadecane supercools by up to about 26.0 °C at 10.0 °C/min; it depends on capsule diameter (direction not stated); 10 wt% 1-octadecanol reduces it (E091). The degree is expected to be smaller at slow service cooling [U]. | Slow-rate DSC of melting and crystallization on excised foam | Finite-rate composite variant (C082) in `fchem-laws`, from M2 | Refused until the variant exists and rates are measured; then an Estimated bracket |
| Capsule rupture or leakage under compression | Latent loss | **HYPOTHESIS** (C083). The one flexible PU/PCM study reports fatigue resistance (2 h at 70 cycles/min to 25% thickness, at 20 and 50 °C) and measured DSC only after 100 *thermal* cycles (E099). | DSC and SEM before and after mechanical against thermal-only cycling | No damage variable is built unless confirmed. Retired if not confirmed (H005; C090). | Refused (`FCHEM-PROT-CAPSULE-INTEGRITY`) |
| Thermal-cycling enthalpy loss | Latent loss | Defeater for the row above | Thermal-only arm | Measured DUR1 observations only | Measured values |
| Compression set, physical | Recoverable | **FACT** model form (GF-03: a pure Prony solid gives CS → 0 as recovery time → ∞) | Recovery-time series | Prony recovery | Prior, flagged `mechanism-incomplete` |
| Compression set, chemical or structural | Permanent | **PARTIAL** (C086). Rubbers show network breakdown and re-formation (E093). PU foam shows permanent thickness loss at 125 °C (E092). E094 attributes set to cell bending or collapse instead. | Dry against humid aging at the same hold; recovery series; FTIR of the carbonyl region | Not built before the discriminating test | Refused (`FCHEM-DUR-CHEMICAL-SET`) |
| Humidity- and temperature-accelerated viscoelastic decay | Softening | **PARTIAL** (C084). In slabstock foam, temperature effects exceed humidity effects. Compression set over 3 h was about 1–2% at 30–60 °C including high RH, and 2.7–5% at 85 °C/95% RH. Water acts as a plasticizer (E092). Transfer to memory foam is unverified. | Dry against humid aging; recovery time | WLF within its calibrated interval only. No moisture shift (C085; OPEN-WEDGE-07). | Humidity effects refused (`FCHEM-PROT-MOISTURE-SHIFT`) |
| Cell-gas exchange | Conductivity drift | Relevant to closed cells only; open-cell memory foam is air-filled (B5 §8) | Paired gas-composition and thermal observations | Lane retired for declared open-cell specimens (B4) | Refused unless closed-cell with measured inputs |
| Contact model misfit at about 1 s | Model failure | **PARTIAL** (C111, C112) | Measured contact transient | The homogenised transient must be validated before use near 1 s | Refused below the validated contact time (`FCHEM-PROT-SCALE-SEPARATION`) |

### 38.4 Decisive properties: model-backed or refused, and the data each needs

| Property | Model | Model-backed? | Data today | Data needed → fail-closed default | Output |
|---|---|---|---|---|---|
| Contact temperature and early heat flux | Semi-infinite formula (exact); finite-slab fs-thermal transient | **Yes**, with weak scale separation near 1 s (C111) | No effusivity pack in seed-v1 (B5 §3.1) | ≥ 5 rights-cleared PCM-composite benchmarks with DSC and contact or effusivity data, none named yet (DR-X2-17) → KILL-WEDGE-09 at month 4. A measured transient near 1 s (C112) → refused below the validated contact time. | Estimated, ER-E0; ER-E1 only if F-E2 is scored |
| Effusivity of a PCM-loaded layer | e = √(kρc_p) with apparent capacity in the melting range: higher and transient-dependent (C111) | **Yes**, as a time-dependent quantity, not a scalar | none | As the row above | Reported per contact time, never as one number |
| Latent capacity per contact area | w·Δh·ρ·thickness under fixed mass. Usable capacity may be lower (incomplete phase access, leakage; B4). | **Yes**, as an upper budget | No organic PCM pack in seed-v1 (C078; re-checked at HEAD) | One measured session heat-flux trace; none exists (C077, C151) → Estimated, unscored | Estimated upper budget |
| Melting range and Δh | Measured DSC card, `scan_rate` axis mandatory | Data | MVC-0 plan: ≥ 25 n-alkanes and fatty acids (B5 §5.3); ThermoML bulk use unresolved (OPEN-DATA-01) | Cards with stated uncertainty → a card marked `synthetic` until a licence clears | Measured or Estimated |
| Crystallization onset and supercooling | Nakamura kinetics with source-bound rates | **Partial**: no universal model (B5 §8) | none | Slow-rate DSC on excised foam → refused | Refused until J-A-02, then a bracket |
| Capsule integrity under compression | none | **No** | Unmeasured in any fetched source (C083) | DSC before and after mechanical cycling → hypothesis stays open; no damage variable | Refused |
| Foam conductivity | Bounds; no cellular-solid conductivity law (C078) | **Bounds only** | NIST PU-foam k(T) with several fill gases; FSRI foam k and c_p | Cell and strut statistics; none in matdb (C098) → cellular stage refuses | Bounds or NoUsefulBound |
| Foam modulus against density | Gibson–Ashby [U] | **Yes** within an endpoint domain | One seat-foam Prony card (`hongda-pu65-deng2025-prony-reference`, CC-BY-4.0) | As the row above | Prior / Rank |
| G′ and tan δ near 1 Hz at skin temperature | Prony + WLF in band | **Yes, given an in-family master curve** | The one Prony card has an unknown source test temperature (DR-X2-07), so no shift to 32–34 °C is admissible | A master curve with known test temperature → card-condition values only | Card-condition values; shifted values refused |
| Compression set, physical | Prony recovery | **Yes** | Scalars only for non-PU foams and rubbers, with no T/RH/time series (C087) | PU-foam compression set with T, RH and time → physical part only | Prior, `mechanism-incomplete` |
| Compression set, chemical | none verifiable | **No** | none | Dry against humid aging, recovery series, FTIR → refused | Refused |

Which of the capacity, supercooling and capsule chains dominates depends on the C094 specification, which only the
owner can give (OPEN-OWN-10). Until then all three are carried.

### 38.5 Requirement templates (TASK-J-A-*)

**DESIGN.** Thresholds are blank until the owner sets them (OPEN-OWN-11). Until then every task runs in bounds-only
mode and returns `Indeterminate` with the flipping unknowns attached. Syntax follows §25; these are sketches.

| Task | Requirement (sketch) | Paired counter-requirement (from the foil audit) |
|---|---|---|
| TASK-J-A-01-01 initial touch | `(atom touch (<= (obs contact_temperature :at t_c) T_max) :scale 1K)` over a grid of initial temperatures | Compliance window (an aluminium block passes touch) |
| TASK-J-A-01-02 sustained absorption | `(atom absorb (>= (obs contact_heat_integral :dwell t_d :flux q) Q_min) :scale 1kJ/m2)` | Shape retention (a liquid paraffin slab passes absorption) |
| TASK-J-A-02-01 recharge | `(atom recharge (>= (obs crystallization_onset_temperature :scan_rate r) T_return) :scale 1K)` | Melting onset above skin-analog temperature |
| TASK-J-A-03-01 comfort | `(forall-cond ((T 30C 36C) (f 0.5Hz 2Hz)) (atom feel (in (obs storage_modulus) [G_lo G_hi])))` | Slow recovery time within a window |
| TASK-J-A-03-02 firmness | Compression force-deflection at 25% / 40% in a window | Density ceiling |
| TASK-J-A-04-01 compression set | `compression_set_iso815_1 ≤ X` with all method axes. A physical-only answer is flagged `mechanism-incomplete`. | Recovery-time series declared |
| TASK-J-A-05-01 latent retention | `Q_N/Q_0 ≥ R` on a fixed original-mass basis after a declared cycle program (B4) | Contact response after recharge |

**DESIGN (foil set, IW-04).** An aluminium block, a liquid paraffin slab, the unloaded foam (also NULL-0's material)
and an all-Unstated card. A foil that passes a task reveals a missing counter-requirement, so the task gets a new clause
and a new `TaskId` before any campaign runs (§28).

### 38.6 Protocols

| PROT | Kernel | Observables (R1 §4.2 keys) | Mandatory axes | FrankenSim backing | First phase |
|---|---|---|---|---|---|
| PROT-DSC-02 melt segment | `thermal_scan` | `latent_heat_fusion`, `melting_onset_temperature` | `scan_rate`, `cycle_index`, `capsule_state` | `PcmComposite`; GF-02a | M1 |
| PROT-DSC-02 slow-rate cooling segment | `thermal_scan` | `crystallization_onset_temperature`, `supercooling_degree` | as above | `phase/crystallization` via the `fchem-laws` variant | M2 |
| PROT-TOUCH-01 initial touch | `contact_transient` | `contact_temperature`, `contact_heat_flux`, `effusivity` | `contact_time`, `initial_temperatures`, `contact_condition` | fs-thermal enthalpy conduction; effusivity partition; GF-02b | M1 |
| PROT-TOUCH-02 session and rest-and-repeat | `contact_transient` (staged) | `contact_heat_flux`, heat integral, time to exhaustion | as above, plus duty (OPEN-WEDGE-03) | as above | M1 (equilibrium recharge only) |
| PROT-DMA-01 sweep near 1 Hz | `oscillatory_sweep` | `storage_modulus`, `loss_modulus`, `loss_tangent` | `frequency`, `temperature`, `deformation_mode`, `strain_amplitude` | `visco`; GF-01; out-of-band refusal | M1 |
| PROT-DMA-02 temperature sweep | `oscillatory_sweep` | as above | as above | No glass-transition plateau: a sweep through Tg is refused (UA-22) | M1 (refusal) |
| PROT-CS-01/-02 compression set | `load_unload` | `compression_set_iso815_1` or `compression_set_iso7214` (never pooled; DR-X1-11) | `method_variant`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature` | `visco` recovery; GF-03 | M1 (physical) |
| PROT-CS-03 recovery series, dry against humid | `load_unload` after `isothermal_hold` | as above, as a time series | as above, plus RH | as above; no moisture shift | M2 |

Standards (ASTM D3574, ISO 11357, D7984 and others) relate to cards as `InspiredBy` only, unverified against pinned
texts (OPEN-GYM-01). E094 records D3574's 90% compression at 70 °C for 22 h and humid aging at 220 °F, 3 h, 100% RH.

### 38.7 Typed refusals

| Code (DESIGN; catalogue in §29) | Trigger | Measurement that would decide it |
|---|---|---|
| `FCHEM-WK-NOT-ADMITTED` | Worker stage before G-WK-01 | Worker admission receipt |
| `FCHEM-PROT-SUPERCOOL-UNMODELLED` | Recharge or crystallization requested from equilibrium `PcmComposite` (C081, C082) | Slow-rate DSC cooling curve; the J-A-02 variant |
| `FCHEM-PROT-SCALE-SEPARATION` | Homogenised contact result below the validated contact time (C111, C112) | Measured contact transient at that time |
| `FCHEM-PROT-THROUGH-TG` (no numeric alias; B3's [301] is `FCHEM-RUNG-OUT-OF-DOMAIN`) | DMA temperature sweep through Tg (no plateau; UA-22) | Measured master curve across Tg |
| `FCHEM-PROT-OUT-OF-BAND` | Frequency outside the fit support (wraps `FS-MAT-VISCO-OUT-OF-BAND`) | DMA in that band |
| `FCHEM-PROT-MOISTURE-SHIFT` | Humidity-dependent viscoelastic output (C085) | Dry against humid DMA series |
| `FCHEM-PROT-CAPSULE-INTEGRITY` | Capsule integrity inferred from an enthalpy model (B4) | DSC and SEM after mechanical against thermal cycling |
| `FCHEM-DUR-CHEMICAL-SET` | Permanent or chemical compression set requested | Dry against humid aging plus recovery series plus FTIR |
| `FCHEM-RUNG-CELLULAR-OUT-OF-DOMAIN` | Cellular scaling outside its endpoint domain (G-VV-CG3-08) | Measured modulus at that density |
| `FCHEM-PROT-CELLGAS` | Cell-gas drift without measured gas, skin and morphology | Paired gas-composition and k series |
| `FCHEM-DUR-SERVICE-LIFE` (≡ B3 `FCHEM-REF-402`) | Any field-time or "lasts N years" mapping (MR47, E007) | Real-time exposure on ≥ 59 units (DUR4) |

### 38.8 Step-by-step run of `J0-touch` (J-A-01)

`fchem journey run J0-touch --json`. Values come from the synthetic known-answer cards GF-02a and GF-02b: they test
the kernel and are not foam predictions.

| # | Stage | Owner | What happens | Output and claim |
|---|---|---|---|---|
| 1 | Load | `fchem-gym` | Read `data/journeys/j-a-01-touch/`, hash to `spec_hash`, check the stage schedule against the phase | `Absent` rows for stages whose crates are not yet created |
| 2 | Identity | `fchem-formulation`, `fchem-registry` | Two `IngredientRef`s. PCM: an n-octadecane MVC-0 card, or the GF-02a synthetic card (c_p 2 kJ/(kg·K), L = 200 kJ/kg over 26–30 °C) until its licence clears. Matrix: `fsri-memory-foam-pad-unconditioned-2022` (k, c_p; facts-only licence). | `FormulationId`; licence tier and uncertainty status per card |
| 3 | Recipe | `fchem-formulation` | Exact rational mass fraction, e.g. w_pcm = 3/10, on a declared basis | `Verified` (exact simplex) |
| 4 | Latent budget | `fchem-claim` | w_pcm·Δh = 60 kJ/kg of composite (synthetic). Per area for a declared layer: w·Δh·ρ·thickness. | Prior, `EstimatedDeclaration`. If any input row is `unstated` (97.2% of seed-v1 uncertainty rows; E013), weakest-wins makes the numerical kind NoClaim and the passport names that input as the flipping unknown. |
| 5 | Worker request | `fchem-fsim-client`, `fchem-wire` | `FCHEMWK` v1 request: specimen, checkpoint, PROT-TOUCH-01/-02, inputs by hash, seed, determinism class, budget | Before G-WK-01: `Refused(FCHEM-WK-NOT-ADMITTED)`, verdict Indeterminate, journey green |
| 6 | Worker evaluation | `fchem-fsim-worker` | `PcmComposite::try_new(matrix, pcm, w)`; two-layer 1-D enthalpy conduction (skin analog per OPEN-WEDGE-02, plus composite layer) on fs-thermal's timeline | `ProtocolTrace`, per-observable evidence, `DetectorFlags`, `RunOutcome`, receipt. Never a pack (NL-08). |
| 7 | Initial touch | `fchem-protocol` | Extract T_contact(t) and q(t) at declared early times. The known answer GF-02b (e₁ = 1,000 at 34 °C against e₂ = 3,000 at 24 °C gives 26.5 °C) must hold within 1% at early time. | `initial_touch` score, Prior / Rank |
| 8 | Sustained absorption | `fchem-protocol` | Q(t) under the declared flux grid; time to latent exhaustion; rest-and-repeat stage with equilibrium refreeze | `sustained_absorption` score. Recharge returns `Refused(FCHEM-PROT-SUPERCOOL-UNMODELLED)` until J-A-02. |
| 9 | Null arms | `fchem-arena` | NULL-0: nearest seed card, the unloaded pad with no latent term. NULL-1: rule-of-mixtures k, ρ and c_p without the latent plateau. NULL-2: frozen room-temperature c_p (B5 §5.3). | Margin against each arm, reported beside every score |
| 10 | Verdicts | `fchem-arena` | TASK-J-A-01-01 and -02 in bounds-only mode | `Indeterminate`; flipping unknowns: thresholds (OPEN-OWN-11), skin analog, duty |
| 11 | Passport and receipt | `fchem-gym`, `fchem-ledger` | Claim passport (IW-03); `JourneyReceipt` with `crates_exercised` | `fchem replay <receipt>` reproduces bit-identically on the same ISA |

Excerpt of the JSON-lines output after G-WK-01 has passed (field names illustrative):

```
{"stage":"recipe","outcome":"Evaluated","w_pcm":"3/10","basis":"mass","colour":"Verified"}
{"stage":"recharge","outcome":"Refused","code":"FCHEM-PROT-SUPERCOOL-UNMODELLED","decides":"PROT-DSC-02 slow-rate cooling"}
{"stage":"verdict","TASK-J-A-01-01":"Indeterminate","TASK-J-A-01-02":"Indeterminate","flipping":["OPEN-OWN-11"]}
```

### 38.9 OPEN items for J-A

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-OWN-05 | Initial touch, or sustained absorption? | Score both, plus recharge, each separately labelled |
| OPEN-OWN-10 | PCM type, capsule size, nucleating agent, contact-layer latent capacity (C094) | All three chains (capacity, supercooling, capsule) carried |
| OPEN-WEDGE-02 | The skin analog for contact protocols: effusivity, temperature, pressure, contact area (E090) | Authored semi-infinite analog declared on the card. Outputs labelled "skin-analog". No comfort or perception claim. |
| OPEN-WEDGE-03 | Session duty for sustained absorption: flux, duration, rest interval, return ambient | Report Q(t) and time to exhaustion over a declared flux grid. No verdict. |
| OPEN-WEDGE-07 | A moisture shift for foam viscoelasticity in `fchem-laws` (C085, C090) | Humidity-dependent viscoelastic outputs refused. Not built before dry-against-humid data exist. |

## 39. J-B — soft-touch coating that does not turn sticky

### 39.0 Summary

| Question | Answer | Label | Source |
|---|---|---|---|
| Why is this hard by design? | Soft feel needs low Tg and low crosslink density; chemical resistance needs the opposite | **FACT** | E087; C068 |
| Does the as-cured film sit near a tack threshold? | Unquantified. An ideal plateau network has 2–30× strand-density margin. | **HYPOTHESIS** | C068; C108 |
| What is the tack threshold? | G′ ≲ 0.1 MPa in shear near 1 Hz (Dahlquist's 0.3 MPa is tensile E) | **FACT** (PSA screen) | E089; C069 |
| Does it transfer to skin-perceived tack? | Untested | **OPEN** | C070; BET-10 |
| How many state variables? | Three: water, network state, non-volatile migrant | **FACT** (requirement) | C067 |
| Which causal links exist upstream? | The readout end only. Hydrolysis kinetics, network-to-modulus, Tg(w, c_m, network) and uptake are all absent. | **FACT** | C073; C075 |
| Acceptance endpoint | Measured probe tack. G′ is a screen and covariate, never acceptance. | **DESIGN** | DR-X4-7; D-006 |
| Honest output | Forecast objects, comparisons, MechanismDiscrimination, refusals with measurement plans | **DESIGN** | meta §1.2, §7 |

### 39.1 The design tension

**FACT.** Soft feel "requires softness ... low in glass transition temperature (Tg) and low in crosslinking density",
while chemical resistance requires "increased crosslinking density and higher Tg" (E087, verbatim). Raising NCO/OH
raised hardness and resistance and lost softness (C068).

**HYPOTHESIS.** A soft-feel film therefore starts closer to a tack threshold than a hard coat does, but no source
quantifies the as-cured margin (C068). Audited arithmetic bounds it for an ideal network (C108). At 305 K and
1,150 kg/m³, affine theory gives G = 0.58–2.9 MPa (E = 1.75–8.75 MPa) for M_c = 5–1 kg/mol, and the 0.1 MPa shear line
is crossed below ν_e = 39 (affine), 79 (phantom, f = 4) or 118 (phantom, f = 3) mol/m³. Bulk softening alone thus needs
the elastically effective strand density to fall about 6–29× (affine) or 2–10× (phantom, f = 3), up to 1.5 decades.
B2 §2.6's 14–42× compared E with the shear threshold and is superseded (C069, C108).

**FACT (audit correction).** The one characterised soft-feel film has two Tg values, −39 °C and **57 °C** (E087, text
and Figure 9). MOR_CASE's "37 °C" is a transcription error (C066). At skin temperature (32–37 °C) its upper phase is
glassy. So the rubbery-plateau premise fails for that film, and its modulus at use is governed by the glass transition,
not by plateau network theory (C108, C109).

**DESIGN (plateau eligibility).** Plateau network theory may speak for G′ at the use point only when a measured DMA
trace in band shows the plateau there. Otherwise G′ at use returns `FCHEM-RUNG-OFF-PLATEAU` (OPEN-WEDGE-04). In that
case the needed model is a Tg shift under water and migrant, which does not exist (C075).

### 39.2 Three state variables

**FACT.** A tack simulation must carry water (reversible) and network state and non-volatile migrant (irreversible) as
separate state variables, or it cannot tell degradation from plasticization and may misread an accelerated humidity test
either way (C067). Drying itself changes creep (mechano-sorptive creep, E092), so water needs its own kinetics.

```rust
/// Per-cell coating state; owner fchem-durability; all three present in the first schema (D-008).
struct CoatingState {
    water: MassFraction,                 // w: reversible plasticization; own sorption and diffusion kinetics
    network: NetworkState,               // irreversible: hydrolysable-bond and acid concentrations, ν_e, w_sol
    migrant: Vec<(MigrantRef, MassFraction)>, // c_m: sunscreen, insect repellent (DEET), sebum / oleic acid
    temperature: Temperature,
    checkpoint: StateCheckpointRef,      // order-sensitive history (G-ID-01)
}
```

| Variable | Mechanism | Reversible? | Evidence | Model status |
|---|---|---|---|---|
| `water` | Plasticization | Partly; "only partially recovered" (E088) | **FACT** C066 (E088, E096, E092) | Sorption isotherm and diffusion reuse. Water-only Gordon–Taylor term liftable from fs-porous. No Tg-to-modulus coupling. |
| `network` | Ester hydrolysis → scission | No | **FACT** chain C064 (E083, E084, E085, E088, E095); tack link inferred | Condensed-phase autocatalytic kinetics absent (UA-07) |
| `migrant` | Uptake of user-applied organics | No (non-volatile) | **FACT** softening C065 (E086, E087). Sebum → "tackiness" in PU-urea parts in long skin contact: patent background, not a measurement, not soft-touch-specific (US10428236B2 [U]; C063, C065). | Uptake in a crosslinked network absent (UA-08) |

**DESIGN (D-008).** The implementation order follows reuse: water first, on the MR46 moisture machinery. That is an
engineering order only (C089). Under MR47 the first bounded sourced *degradation* mechanism is ester hydrolysis, the
best-sourced chain. No claim ranks mechanisms before marker evidence exists.

### 39.3 Polyol families

**FACT.** Polyol class gates the hydrolysis chain (C092). Polyester-PUD soft-feel binders turned tacky after long use,
and the remedy was "improved hydrolytic stability" (E085). A crosslinked poly(ether urethane) showed chain cleavage
"too weak and slow" to matter within 1 year at 60 °C (E096). E041's broader ranking (polycarbonate and polyether more
hydrolysis-resistant) is [U].

**DESIGN (default for OPEN-OWN-10).** Ester, ether and polycarbonate polyols are three separate families, and nothing
is pooled across them: not cards, not calibrations, not scores. **NULL-R** for J-B is the rule set {ester polyol in
humid service ranks worse; a higher NCO/OH index gives a harder, less tacky, less soft film (E087)}. Cross-family pairs
are decided by those rules, so they never score the screen (DR-X2-08). The screen is scored only on within-family pairs
the rules cannot order: different M_c, index, catalyst residue or plasticizer M_w.

### 39.4 The physics chain and the claim class of each stage

| # | Stage | Physics | Owner | Status | Claim class: origin · form · max permission · rung | Refusal |
|---|---|---|---|---|---|---|
| 1 | Formulation | Polyol family, M_n and functionality; isocyanate; NCO/OH index; catalyst; additives (IW-05) | `fchem-formulation` | M0 | Computed, exact · Absolute · `Verified` equivalents and index (enclosure) | — |
| 2 | Network statistics | Flory–Stockmayer gel point; Macosko–Miller w_sol and ν_e; kinetic-MC bracket | `fchem-rung-network` (SR1b) | Minimal (closed forms) at M1 (ADR-016.3); kinetic MC at M2 | Computed · Prior (ideal and kinetic-MC bracket) · SeedPrior, Rank after KILL-RUNG-01 passes · ER-E0; stays Estimated (D-005) | — |
| 3 | Modulus and Tg | Plateau G = νRT bracket (affine/phantom) on the plateau only; DiBenedetto/Fox Tg as Prior; measured master curve (GeneralizedMaxwell + WLF) in band | `fchem-rung-network`; worker `visco` | Data-limited | Plateau bracket: Computed · Prior · Rank · ER-E0. Measured curve in band: Calibrated · AnchoredContrast · AnchoredDelta · ER-E0/E1. | `FCHEM-RUNG-OFF-PLATEAU`; `FCHEM-PROT-THROUGH-TG` |
| 4 | Exposure | Ordered T, RH, medium and light segments | `fchem-specimen` | M1 | — | Missing segment axis |
| 5 | State change | Water by sorption and diffusion (worker: fs-material moisture laws, fs-thermal diffusion operator). Scission needs UA-07. Migrant uptake needs UA-08 / UA-23. | `fchem-durability` + worker | Water from M2; others blocked | Water w(x, t): Computed (worker) · Prior · SeedPrior | `FCHEM-DUR-KINETICS-OWNER` |
| 6 | G′ near 1 Hz at skin temperature | Needs a soft-touch fit at skin temperature with 2π rad/s in band, or a T/moisture seam on the film law (`fchem-laws`; C074). E-to-G conversion with ν recorded (C069). No PU spectrum under `varnish_*` keys (DR-X1-9). | worker; `fchem-laws` | M2 | Computed from a measured curve · Estimated in band · AnchoredDelta at most | `FCHEM-ID-MISSING-AXIS` (no ν); out-of-band |
| 7 | Tack screen | G′ against the 0.1 MPa shear line; law id `fchem-tack-screen` | `fchem-rung-meso` | M2 | Computed · Ordinal · Rank, shown as "Rank screen, unvalidated" · ER-E0 | Never acceptance |
| 8 | Probe-tack endpoint | `probe_tack_max_stress`, `probe_tack_work`, with probe material, contact time, pressure, debond rate and contamination axes | `fchem-arena`; `fchem-durability` | Measured only | Measured · Absolute against threshold · AbsoluteThreshold only with an admission receipt; `AdmittedColor` only via `fchem-admit` · DUR1+ | `FCHEM-GYM-TACK-BY-MODULUS` |
| 9 | Mechanism attribution | Log-likelihood ratio between mechanism cards from matched clean and exposed markers (§39.6) | `fchem-durability` | With marker data (M2–M3) | Measured markers · MechanismDiscrimination · Estimated · DUR1–DUR2 | `FCHEM-DUR-MECHANISM-UNRANKED` |
| 10 | Durability forecast | Sealed checkpoint forecast of a named endpoint (§39.8) | `fchem-durability` | M5 checkpoints | Computed + measured · forecast object · Estimated · DUR2/DUR3 | `FCHEM-DUR-SERVICE-LIFE` for any field time |

**FACT (C069).** fs-material's film law takes Young's-modulus coefficients and an authored Poisson ratio, admitted
only for −1 < ν < 0.5. A tack readout must therefore compare E with 2(1+ν) × 0.1 MPa, or convert explicitly with ν
recorded as an assumption. Omitting the conversion misplaces onset by about 3× (MOR report, C073/C075 caveats).

**DESIGN (D-006).** G′ is reported as a covariate on every tack-relevant verdict. It may appear in a view labelled
"Rank screen, unvalidated". It never removes a candidate from a campaign and never accepts one. Acceptance needs the
probe-tack endpoint (G-DUR-01).

### 39.5 What is missing upstream

| # | Missing link (C075) | Owner by rule | Ask | Interim (fail-closed) |
|---|---|---|---|---|
| 1 | Condensed-phase autocatalytic hydrolysis kinetics. `reaction_batch` is one irreversible equation at constant k, V and T. fs-thermochem kinetics needs a NASA-9 entry per species and excludes fractional orders (D-007). | fs-thermochem (E006; ADR-010) | UA-07 | No local rate-law algebra. Ordinal or MechanismDiscrimination from measured rates only (X-R1-1). Owner decides if maintainers decline (OPEN-OWN-14). |
| 2 | Network-state-to-modulus law | FrankenChemistry SR1b, graduating upstream | UA-20 | `fchem-rung-network`, plateau only |
| 3 | Tg(w, c_m, network). fs-porous's public `gordon_taylor_tg_k` covers the water-only term with a starch default; nothing couples Tg to a modulus shift. | fs-material (`thermovisco` has no glass-transition plateau) | UA-22 | Lift the binary water term as a law card. Temperature sweeps through Tg refused. |
| 4 | Small-molecule uptake in a crosslinked network. The regular solution excludes unequal sizes; miscibility assumes equal partial molar volumes. | fs-thermochem (mixing free energy) | UA-08; UA-23 (film diffusion) | Rank from solubility-parameter mismatch only |
| 5 | Film mechanics is fixed-state | fs-material (keys are data) | UA-04 | `fchem-laws` T/moisture seam (C074) |
| 6 | JKR excludes rate-dependent adhesion | fs-contact | none filed | No tack law; probe tack is measured only |
| 7 | No soft-touch PU or polyol pack; no PU aging or humidity series | Data | UA-12 (measured DMA, DSC families) | DR-X2-04 search; OPEN-OWN-06 |

### 39.6 Tack mechanisms and how they are told apart

| Chain | Evidence | State | Discriminator (C091) | Plan treatment |
|---|---|---|---|---|
| Ester hydrolysis → scission → partial recovery → tack | **FACT** for polyester PU (C064): autocatalytic (E095), scission by GPC (E083, E084), partial recovery (E088), "viscous, tacky substance" under severe exposure (E095). Soft-feel link inferred. All data are bulk Estane or 70–95 °C exposure. | `network` | Humidity-only, contaminant-free, dark exposure; dry and re-measure; sol fraction and GPC of the extract | MechanismDiscrimination or Ordinal from measured rates |
| User-applied organics soften the film | **FACT** (C065): suntan lotion at 74 °C for 1 h rates "softening/slight dissolution"; 20 wt% DEET test (E087); creams penetrate and cause adhesion loss (E086). Trade sources say "soften", not "sticky". | `migrant` | Contaminant-only arm; identify the extract | Measured; Rank by solubility mismatch |
| Sebum and oleic acid | Patent background (US10428236B2 [U]; C063) | `migrant` | Artificial-sebum arm | Measured only |
| Reversible water plasticization | **FACT** (C066) | `water` | Dry-and-retest with a dry-control arm (E092) | Estimated w(x, t); modulus effect refused until the seam exists |
| Surface photo-oxidation | **HYPOTHESIS** (C071). Formulators add HALS/UVA (Tinuvin 292, 1130; E087); surface-localized UV change in a poly(urethane-urea) (E097). No light→tack source. | atlas card (IW-07), not a state variable | Dark against light at equal T and RH; ATR-FTIR depth profile | Refused; mechanism card only |
| Sol, oligomer or unreacted-polyol migration | **HYPOTHESIS** (C072); E041 [U] | `network.w_sol` + surface layer | Sol-fraction extraction across NCO/OH ratios | w_sol Rank; no tack claim |
| Surface liquid layer with unchanged bulk G′ | Open defeater (C068); surface-first ordering is a hypothesis (DR-X3-13) | surface | Bulk DMA plus surface extract on the same specimen | MechanismDiscrimination only |

**DESIGN (mechanism discrimination; B3 §6.8; GF-04).** When two mechanism cards both explain current records, buying
the measurement that maximizes their expected log-likelihood ratio is a valid campaign action. For exudation against
scission it is `dma-shear` plus `mass_tracking:extract` after damp heat; DMA alone cannot separate them (G-GYM-05).

### 39.7 Requirement templates and protocols

| Task | Requirement (sketch; syntax per §25) | Counter-requirement (foils) |
|---|---|---|
| TASK-J-B-01-01 network formed | Gel point exceeded at declared conversion; w_sol ≤ X (Rank) | Ideal zero-sol network foil |
| TASK-J-B-02-01 no tack after exposure E | `(atom no-tack (<= (obs probe_tack_work :after E) W_max))` with all probe axes. Without a probe observation: Indeterminate. | Glassy hard coat passes no-tack but fails soft feel |
| TASK-J-B-03-01 soft feel | G′(1 Hz, 32–37 °C) in a window AND Tg window, both screens | PSA gel passes soft feel but fails tack |
| TASK-J-B-04-01 within-family ranking | Ordinal tack-onset proxy under a declared exposure, scored against NULL-R on undecidable pairs | "Relaxed" family member |
| TASK-J-B-05-01 mechanism attribution | MechanismDiscrimination{hypotheses, llr} after a declared factorial | All-Unstated card |
| TASK-J-B-06-01 G′→tack transfer | Paired ordering test (BET-10) | — |

| PROT | Kernel | Observables (R1 keys) | Mandatory axes | First phase |
|---|---|---|---|---|
| PROT-DMA-01 | `oscillatory_sweep` | `storage_modulus`, `loss_modulus`, `loss_tangent` | `frequency`, `temperature`, `deformation_mode`, `strain_amplitude` | M1 |
| PROT-DSC-01 Tg | `thermal_scan` | `tg_dsc_midpoint` (anchor key) | `heating_rate`, `cooling_rate`, `thermal_history`, `specimen_mass` | measured at M1; computed refused until a Tg rung |
| PROT-TACK-01 | `contact_transient` (contact, dwell, withdraw) | `probe_tack_max_stress`, `probe_tack_work` | `probe_material`, `contact_time`, `contact_pressure`, `debond_rate`, `contamination` | Measured only; virtual refused (no adhesion law) |
| PROT-AGE-01 damp heat | `isothermal_hold` | composed with a readout | T, RH, duration | M2, under MR47 limits |
| PROT-AGE-03 migrant exposure | `isothermal_hold` with medium | composed | medium (artificial sebum, sunscreen, DEET), T, duration | M2 |
| PROT-AGE-05 dry-and-retest | `isothermal_hold` stages | composed | dry-control arm mandatory (E092) | M2 |
| PROT-SOL-01 | `mass_tracking` | `sol_fraction`, `extractables_fraction`, `mass_change` | `solvent`, `extraction_time`, `method` | M2 |
| PROT-SORP-01 | `mass_tracking` | `mass_change` (water) | `medium`, `time`, `temperature` | M2 |

### 39.8 What the system honestly outputs

**DESIGN.** Four output kinds exist, and no fifth is allowed: (1) **durability forecast objects** (C143), each a
forecast of a named endpoint at a declared checkpoint under a declared exposure, sealed before the checkpoint
measurement and scored at it (§10); (2) **comparisons**, within-family `Ordinal` or `AnchoredContrast` claims always
beside NULL-R; (3) **MechanismDiscrimination{hypotheses, llr}** from measured markers; (4) **typed refusals with a
measurement plan**, the cheapest deciding sequence from the gap ladder (§27).

```rust
struct DurabilityForecast {
    subject: (CandidateDesign, StateCheckpointRef),
    exposure: ExposureHistoryId,         // declared and ordered; wet→hot ≠ hot→wet
    endpoint: EndpointContract,          // e.g. probe_tack_work with every mandatory axis
    checkpoint: Duration,                // within the observed or planned horizon; never "years of use"
    prediction: Band,                    // sealed before acquisition (prediction seal)
    mechanisms: MechanismHypothesisSet,  // the channels assumed
    detector_power: Option<PowerReport>, // against a stated competing channel (C142)
    rung: DurRung,                       // DUR2/DUR3 at most before month 36
    colour: EstimatedDeclaration,
}
```

**DESIGN (example: the owner's phrase as a query).** "Formulation F will not get sticky after years of hand use."

```
→ Refused  FCHEM-DUR-SERVICE-LIFE   MR47 (E007): no claim maps chamber or model time to field time.
  What can be said now:
    DUR0   polyol family = ester → hydrolysis chain in scope (C064, C092)
    Rank   w_sol(F) against w_sol(G), same family (rung-network; Prior until KILL-RUNG-01 passes)
    Rank   G′(1 Hz, 34 °C) against the 0.1 MPa shear line — "Rank screen, unvalidated" (D-006)
  Measurement plan (cheapest first; C091):
    1  dry-and-retest reversibility, with a dry-control arm            PROT-AGE-05 + PROT-DMA-01
    2  humidity-only / migrant-only / light-only factorial              PROT-AGE-01, PROT-AGE-03
    3  extraction, with GPC/IR of the extract                           PROT-SOL-01
    4  DMA near 1 Hz at 32–37 °C                                        PROT-DMA-01
    5  probe tack with every mandatory axis, before and after each arm  PROT-TACK-01
  Owner inputs missing: thresholds (OPEN-OWN-11), duty, polyol class (OPEN-OWN-10)
```

**FACT (why life is refused, not just discouraged).** In polypropylene, two competing channels crossing near 83 °C make
a single-Arrhenius fit over 110/125/140 °C, extrapolated to 25 °C, overstate life by 50–332×. The curvature test then
has a power of only 0.053–0.068 (C141; transfer to PU unverified). A passed in-window linearity test is not evidence
of a single mechanism unless its power against a stated competing channel is reported (C142). Below the lowest tested
temperature the default is no claim (C042; OPEN-OWN-12).

### 39.9 The two coating bets

| Bet | Claim | Falsifier | Data needed | Tested | If it fails |
|---|---|---|---|---|---|
| BET-08 Chemistry beats the rule of thumb | Rule-undecidable within-class coating pairs exist, and the screen beats NULL-R on them (DR-X2-08) | Zero undecidable pairs, or no powered edge (DR-X3-11 protocol) | ≥ 12 within-family hydrolysis or migration pairs (MVC-1 target, B5) | Months 6–12 | KILL-WEDGE-12: drop the screen. The coating flagship becomes a measurement plan plus refusals. |
| BET-10 G′ transfers to tack | G′ near 1 Hz at skin temperature orders probe tack on oil-exposed films (C070) | A powered paired DMA + probe-tack test shows no ordering | Paired DMA and probe tack on ≥ 8 oil-exposed films with a reserved probe-tack hold-out (D-006) | When the data exist | KILL-WEDGE-13: G′ stays a covariate only, and the Rank screen view is withdrawn |

**FACT.** No fetched source tests Dahlquist against skin. In one study, instrument haptic measures showed no "good
correlation" with subjects' sensation (E087; C070). Even a probe-tack pass is therefore instrumental tack, not
perceived stickiness (OPEN-WEDGE-05).

### 39.10 Typed refusals specific to J-B

| Code (DESIGN) | Trigger | What would decide it |
|---|---|---|
| `FCHEM-DUR-SERVICE-LIFE` | Any service-life or field-time statement (MR47; KILL-WEDGE-05) | ≥ 59 units through the full horizon (DUR4) |
| `FCHEM-DUR-BELOW-TESTED-T` | Extrapolation below the lowest tested temperature (C042) | Measurements at that temperature |
| `FCHEM-DUR-KINETICS-OWNER` | Hydrolysis rate requested with no owner (UA-07; D-007) | A maintainer answer, or measured rates |
| `FCHEM-DUR-MECHANISM-UNRANKED` | Mechanism ranking before marker evidence (D-008) | Matched clean/exposed markers |
| `FCHEM-GYM-TACK-BY-MODULUS` | Tack acceptance without a probe observation (DR-X4-7; G-DUR-01) | PROT-TACK-01 on the exposed specimen |
| `FCHEM-RUNG-OFF-PLATEAU` | Plateau theory at a use point not shown to be on the plateau (C108, C109) | DMA in band at the use point |
| `FCHEM-ID-MISSING-AXIS` | E-to-G conversion without ν, or a query missing a declared axis (C069) | The declared axis value |
| `FCHEM-CLM-PROXY-TRANSFER` | A formulation claim citing only proxy gates (RISK-06; KILL-WEDGE-14) | Formulation-level measured pairs |

### 39.11 Running `J0-network` (J-B-01) and the coating refusal journey (J-B-02)

**J-B-01, `fchem journey run J0-network --json`.**

| # | Stage | What happens | Output |
|---|---|---|---|
| 1 | Ingredients | Diol, triol and diisocyanate as catalogue cards with OH number, NCO % and equivalent weights (IW-05). An opaque grade carries its spec revision. | `FormulationId` |
| 2 | Equivalents | Exact equivalent balance on the exact simplex | Index r, `Verified` (model-free arithmetic) |
| 3 | Network, once `fchem-rung-network` exists | Flory–Stockmayer critical conversion (closed form, exact per B2 G-R1); ideal Macosko–Miller w_sol(p) and ν_e(p); affine/phantom plateau bracket. Known answer GF-05: affine G = 1 MPa at 300 K needs ν = 400.9 mol/m³, and G ≥ 0.3 MPa at 313.15 K needs ν ≥ 115.2 mol/m³. | Prior, SeedPrior, beside R∅ |
| 4 | Plateau eligibility | No DMA evidence at the use point | `FCHEM-RUNG-OFF-PLATEAU` for G′ at skin temperature; the bracket stays a Prior at its own declared temperature |
| 5 | Tack | The screen view appears only if a G′ at use exists. TASK-J-B-02-01 has no probe observation. | Indeterminate, naming PROT-TACK-01 as the deciding measurement |
| 6 | Passport, receipt, replay | As for J-A-01 | `JourneyReceipt` with replay handle |

**J-B-02, coating refusal journey.** Input: the product question of §39.8. Stages: parse to requirement (`fchem-arena`,
or `fchem-claim` before the arena exists), MR47 refusal, DUR0 structure screen, measurement-plan assembly, passport and
receipt. Green means the refusal fired with the right code and the plan cited only existing protocol cards. **Planted
defect:** a variant asking to "estimate time to tack onset at 25 °C from 85 °C/85% RH data" must also be refused. If
it is not, the refusal gate was fooled, which is Sev-0 (spine §6).

### 39.12 When the coating ends as refusals

**DESIGN.** If BET-08 and BET-10 both fail and the kinetics owner gap (UA-07) stays open, J-B's final product is a
measurement plan (probe tack, markers, extraction, DMA at skin temperature) plus typed refusals that name their deciding
measurements (meta §7). That is the honest output, not a system failure. Under MR47 the alternative is a lifetime number
from an uncalibrated formula, a claim-integrity defect worse than a wrong answer (B5 PM-2; KILL-WEDGE-05). The gate
record says so plainly, and J-B's goalposts do not move to manufacture a pass.

### 39.13 OPEN items for J-B

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-OWN-10 | Polyol and crosslinker class of the owner's target (C092) | Ester, ether and polycarbonate as separate families |
| OPEN-OWN-11 | Tack, soft-feel and duty thresholds | Bounds-only; Indeterminate |
| OPEN-OWN-12 | Extrapolation below the lowest tested temperature | No claim |
| OPEN-OWN-14 | UA-07/UA-08 kinetics forms; LawNode or adapters | No local rate-law algebra; adapters |
| OPEN-WEDGE-04 | The plateau-eligibility rule for using network theory at the use point | Only with a measured in-band DMA trace showing the plateau |
| OPEN-WEDGE-05 | Probe tack as the operational stand-in for perceived stickiness (C070) | Every verdict labelled "instrumental tack". A panel endpoint is a separate owner requirement. |

## 40. What each journey may claim, month by month

### 40.0 Summary

| Horizon | Highest honest claim (both journeys) | Source |
|---|---|---|
| Months 0–6 | `Verified` exact arithmetic and enclosures; tooling correctness ("tooling and PCM thermal handoff proven"); Rank-capped `Estimated` beside R∅; typed refusals | meta §1.3; DR-X2-03 |
| Months 6–12 | "Estimated, benchmark-scored" (ER-E1) on a preregistered literature blind set, only where a rights-cleared set exists | C121; D-003 |
| Months 12–24 | Scoped ER-V / L4 only through MVC-2: raw metrology, complete fs-vvreg metadata, blind lots, quantified discrepancy. Wet-lab spend defaults to zero. | C149; meta §1.3 |
| Months 24–36 | DUR2/DUR3 checkpoint forecasts. DUR4 only at the horizon on ≥ 59 units. | C144; DR-X1-8 |

### 40.1 J-A month by month

| Month | Highest permitted claim | Gate | Data dependency | Kill criterion or tripwire |
|---|---|---|---|---|
| 0–1 | `Verified` recipe arithmetic; latent budget as Prior; worker stage refused | G-SUB-01/-02 (week 1); G-WK-00 probe | Synthetic GF-02a card | KILL-WEDGE-01 (substrate drag, week 2) |
| 2 | As above; J-A-01's scheduled stages green | G-WEDGE-00 | DR-X2-17 DOI search reported | KILL-PORT-02 |
| 3 | As above | — (owner branch D-003; OPEN-OWN-06) | Lab decision | — |
| 4 | Contact transient and latent capacity as Prior / Rank on the worker | G-WK-01 (worker admission) | ≥ 5 PCM-composite benchmarks in MVC-0 | **KILL-WEDGE-09** (< 5 benchmarks) |
| 6 | "Tooling and PCM thermal handoff proven". Initial touch and sustained absorption Estimated, separately labelled. ER-E1 only if F-E2 is scored. | G-WEDGE-01 | F-E2 benchmarks; MVC-0 PCM set | KILL-WEDGE-06 (< 3 protocols); KILL-WEDGE-11 (BET-06 misfit); KILL-VV-01 |
| 9 | As at month 6, plus recharge in development | — | MVC-1 foam set curation | — |
| 12 | ER-E1 where rights-cleared blind sets exist; foam ranking beside NULL-0/1/2; supercooling as an Estimated bracket; compression set physical only | G-WEDGE-02 | MVC-1 ≥ 8 foams; slow-rate DSC data | KILL-WEDGE-08 (exploitation) |
| 18 | Compression-set MechanismDiscrimination if dry and humid data exist; latent retention as DUR1 measured; ER-V only via MVC-2 | G-WEDGE-03 | OPEN-OWN-06 lab coupons | KILL-WEDGE-05 (continuous) |
| 24 | DUR2 exposure-bounded comparisons; first ER-V attempts for thermal regimes with MVC-2 | G-WEDGE-04 | MVC-2; C149 cluster counts | KILL-WEDGE-14 (continuous) |
| 30 | DUR2/DUR3 checkpoint forecasts for retention under declared cycle programs | G-WEDGE-05 | Running cycle series | — |
| 36 | DUR4 retention claim only with ≥ 59 units through the horizon; otherwise the scope that passed plus `OutOfHorizon` | G-WEDGE-06 | ≥ 59 units | No DUR4 if OPEN-OWN-08 caps at 24 months |

### 40.2 J-B month by month

| Month | Highest permitted claim | Gate | Data dependency | Kill criterion or tripwire |
|---|---|---|---|---|
| 0–1 | `Verified` equivalent ratio and index; J-B-02's refusal plus plan | G-SUB-01/-02 | none | KILL-WEDGE-05 (continuous from commit 1) |
| 2 | As above; network stages `Absent` until the minimal `fchem-rung-network` lands in M1, then Prior (ADR-016.3) | G-WEDGE-00 | DR-X2-04 PU-series search reported | KILL-PORT-02 |
| 3 | As above | — (owner branch D-003; OPEN-OWN-06 for the PU series, moved from month 6 to month 3 by DR-X2-04) | A ≥ 8-member crosslinked-PU series (search target) | — |
| 4 | As above | — | — | RISK-06 signal: zero formulation-level measured pairs in MVC-0 |
| 6 | Network outputs Prior / SeedPrior beside R∅. If a series was sourced by month 3, the network coupon gives ordinal Tg and plateau ranking plus a sol-fraction screen, with no tack verdict (DR-X2-16). | G-WEDGE-01 | PU series | **KILL-RUNG-01 recorded `UNMEASURED-KILLED`** if no series and no lab (E036; D-004) |
| 9 | Network ranking Rank only if KILL-RUNG-01 passes as a frozen paired test against R∅ and NULL-R | — | PU series with DSC Tg and DMA plateau | **KILL-RUNG-01 measured** (BET-01) |
| 12 | ER-E1 within-family screen, only on rule-undecidable pairs; G′ "Rank screen, unvalidated" view; three-state schema; 100% MR47 refusals | G-WEDGE-02 | MVC-1 ≥ 12 within-family pairs | **KILL-WEDGE-12** (BET-08) |
| 18 | MechanismDiscrimination from measured exposure markers; Ordinal hydrolysis claims from measured rates; kinetics only if UA-07 is answered | G-WEDGE-03 | Marker data; maintainer answer (OPEN-OWN-14) | KILL-WEDGE-13 (BET-10), when data exist |
| 24 | DUR2 exposure-bounded comparisons against controls; ER-V attempts only via MVC-2 | G-WEDGE-04 | MVC-2 coating coupons | KILL-WEDGE-14 |
| 30 | DUR2/DUR3 checkpoint forecasts for probe tack under declared exposures | G-WEDGE-05 | Running exposure series | — |
| 36 | At most "family F met endpoint limits X under protocol P through observed horizon H" (B4). DUR4 only with ≥ 59 units through the horizon. Never a service life. | G-WEDGE-06 | ≥ 59 units | No DUR4 if OPEN-OWN-08 caps at 24 months |

### 40.3 Tripwires

| When | Tripwire | Consequence |
|---|---|---|
| Week 1 | R002 probe (G-WK-00) and compile receipt (G-SUB-01) | J-A-01's worker stage schedule is fixed by the probe result |
| Week 2 | KILL-WEDGE-01: builds > 90 s incremental, > 20% drag, or unresolved asupersync/nightly conflicts for > 10 working days | Lift-with-provenance plus the out-of-process route |
| Month 2 | DR-X2-04 and DR-X2-17 searches report | Input to the month-3 branch |
| Month 3 | D-003 branch: series found; none found but lab funded; none and no lab | The last branch freezes physics crates beyond the month-6 row |
| Month 4 | **KILL-WEDGE-09:** fewer than 5 PCM-composite benchmarks | F-E2 unscored; J-A thermal half synthetic-only |
| Month 4 | RISK-06: zero formulation-level measured pairs | Proxy-transfer warning on every J-A and J-B passport |
| Month 6 | **KILL-RUNG-01 `UNMEASURED-KILLED`** if no PU series and no lab | Network rungs stay Prior tooling; no further rung investment |
| Month 6 | KILL-WEDGE-06 (< 3 protocols green) and KILL-VV-01 (< half the wedge rows green) | Freeze new crates and all [F]/[M] lanes |
| Month 9 | **KILL-RUNG-01 measured** as a frozen paired test | Pass: Rank. Fail (`MEASURED-MISS`): rungs stay tooling. |
| Month 12 | KILL-RUNG-02: MD lane decision per 8-core run; KILL-WEDGE-12 (BET-08) | MD lane open or frozen; coating screen kept or dropped |
| Every merge | KILL-WEDGE-05 (MR47 / laundering), KILL-WEDGE-10 (14-day freeze), KILL-WEDGE-14 (proxy citation), KILL-PORT-02 | Block, freeze or withdraw, per row |

Unmeasured kill criteria count as killed (E036). `UNMEASURED-KILLED` (governance: the test never ran) stays distinct
from `MEASURED-MISS` (evidence: it ran and failed) (D-004).

### 40.4 What changes under owner rulings

| Ruling | Effect on J-A | Effect on J-B |
|---|---|---|
| OPEN-OWN-04 promotes the molecular rungs (gated campaign lanes, ADR-015) | Only PCM–matrix compatibility and leakage priors (δ, χ, D) gain a slot, through per-slot admission (BET-14). At 8 cores, one hour gives 0.05–0.46 ns of 30k-atom all-atom MD, or 1.4–14 ns for the W7 united-atom liquid (D-001). No contact or latent quantity changes. | E′(1 Hz) by MD stays structurally out of reach: 7.5–8.2 decades beyond a 1–5 ns run (C107). Migrant D at 300–340 K falls short by ≥ 3.5× for D ≤ 1e-11 m²/s, and by about 1e3–1e4× at the one anchored D (C114). Gains: Rank priors for δ and D at elevated T. |
| OPEN-OWN-02 counts restart chains as one run | Nothing on the critical path | Stepwise MD Tg needs 8–74 runs per replica; a Bujok-type diffusion study needs ≥ 234 (C113). Still descriptors needing calibration. |
| OPEN-OWN-06 funds the lab (B5 estimate ~$5K–$15K for 6–10 coupons [U]) | MVC-2 thermal coupons months 12–18; ER-V attempts at month 24 | MVC-2 coating coupons across 3 polyol families; DUR2 by month 24 |
| OPEN-OWN-08 caps at 24 months | G-WEDGE-05/-06 removed; no DUR4 | Same |
| OPEN-OWN-10 specifies the PCM and the polyol | Drops chains that cannot dominate | Removes the hydrolysis chain if no ester linkage is present |
| OPEN-OWN-11 sets thresholds | Bounds-only verdicts become binary where bands allow | Same; probe-tack acceptance becomes decidable |

### 40.5 Journey kill criteria (new rows)

| KILL | Trigger | Deadline | Fallback |
|---|---|---|---|
| KILL-WEDGE-09 PCM benchmark count | Fewer than 5 rights-cleared PCM-composite benchmarks (DSC plus contact or effusivity) in MVC-0 (DR-X2-17; RISK-03) | Month 4 | F-E2 unscored. G-WEDGE-01's thermal half is stated as synthetic oracles and seed-v1 anchors. J-A-01 is capped at tooling correctness. |
| KILL-WEDGE-10 14-day receipt freeze | A product crate absent from every journey receipt for 14 consecutive days | Continuous | No new public items until it re-enters a receipt; the operator may merge or delete the plan row (BET-03) |
| KILL-WEDGE-11 Contact-chain misfit | The worker's `PcmComposite` + fs-thermal miss the scored benchmarks beyond the declared band (F-E2 ±25%; BET-06) | Months 4–6 | No formulation claim from J-A thermal stages. Diagnose model form (local equilibrium, radiation, scale separation) before any repair; re-score only on fresh benchmarks. |
| KILL-WEDGE-12 Coating screen without teeth | Zero rule-undecidable within-class pairs, or no powered edge over NULL-R (BET-08) | Month 12 | Drop J-B-04's screen. J-B reports measurement plans and refusals. |
| KILL-WEDGE-13 G′–tack transfer | A powered paired DMA + probe-tack test shows no ordering (BET-10) | When data exist | G′ stays a covariate only; the Rank screen view is withdrawn |
| KILL-WEDGE-14 Proxy citation | A J-A or J-B formulation-level claim whose evidence chain cites only proxy gates (homopolymer Tg, pure PCM, synthetic oracles) | Continuous | Claim-integrity defect: withdraw the row, re-run the passport audit over its consumers |

### 40.6 Failure modes of the claim schedule

| Failure | Signal | Response |
|---|---|---|
| The schedule is read as a promise of value claims | A month-12 status report cites ER-E1 where no rights-cleared set exists | ER-E1 is conditional on data, by row; the gate record states the missing set |
| A milestone name is read as a month | "M2" written for month 2 | ADR-014/ADR-017 notation lint in plan hygiene |
| The coating's final refusals are reported as failure | Pressure to soften MR47 typing | §39.12 wording is fixed; KILL-WEDGE-05 is Sev-0 |
| DUR4 is promised inside 24 months | Any roadmap line with DUR4 before month 36 | DR-X1-8 floor; OPEN-OWN-08 default |
| Owner silence stalls the journeys | Open owner items past their deadlines | Every OPEN has a fail-closed default; journeys run on defaults |

# PART VII — SUBSTRATE, SUITE AND ENGINEERING (Airlock)

Airlock is the runtime and worker boundary: `fchem-runtime`, `fchem-wire`, `fchem-fsim-client` and the separate worker
workspace `workers/fsim-worker/` (`fchem-fsim-worker`, `fchem-laws`). This part also owns the workspace, the crate map,
the creation schedule, numerics, resource envelopes and the supply chain. One sentence governs all of it: **the
chemistry layer links only what it can pin, runs only what it can bound, and states only what its weakest owner can
reproduce.**

| § | Decides | Key IDs |
|---|---|---|
| 41 | How each suite project is used (five postures), Tier A/B, the FD ledger, `franken-stack.lock`, pin bumps | FD-01…FD-35, G-SUB-01…03, KILL-SUB-01 |
| 42 | asupersync: who holds `Cx`, the region tree, budgets, cancellation, obligations, lab runtime | INV-SUB-03/04/07, G-SUB-02/04/09 |
| 43 | The worker: workspace, FCHEMWK v1, batching, crash/cancel/replay, R002, admission, RECONV | G-WK-00…07, INV-WK-01…11, BET-02 |
| 44 | Topology, crate table, the dependency-closed creation schedule (ADR-016), LOC budgets, contracts | ADR-016.1…12, KILL-PORT-01/02, G-SUB-05…07 |
| 45 | Determinism classes per crate and rung, exact and interval arithmetic, floats, seeds, goldens | INV-SUB-12, UA-24 |
| 46 | RULE 1.1 as machine law, envelope enforcement, hot-path TARGETs, builds and scratch | INV-SUB-10, G-SUB-08, OPEN-OWN-02 |
| 47 | Pure Rust, dependency policy, supply chain, secrets, data rights, clean room, CI gates | INV-SUB-08/11/14, G-SUB-10 |

New IDs are numbered after R1's highest in each family. A superseded R1 row is kept and marked, never deleted.

## 41. Suite consumption: postures, Tier A/B, FD ledger

| Question | Answer | Basis |
|---|---|---|
| Lift FrankenSim or link it? | Link the asupersync-free leaf by exact git rev; run Cx-bearing physics in a worker process; lift only as a kill fallback | C005, C057, DR-X5-2; B1 H-B1-D/E survive |
| What may the main graph link from FrankenSim? | Tier A only: V0, V1 `fs-thermochem` behind one bridge, and V0+ after a `cargo metadata` check | C005; DR-X5-7; X-R1-8 |
| How are sibling projects used? | Per closure, through five postures, with one asupersync package id per workspace | C018, C019; R003 |
| What pins them? | `franken-stack.lock` (why, which rev) plus each workspace's committed `Cargo.lock` (the resolution) | accounting and mining locks |
| What builds from the shared `~/projects/<sibling>` trees? | Nothing | C014, C045; D-010 |

### 41.1 The five postures

A **posture** is how a foreign project enters FrankenChemistry. It is chosen per dependency **closure** (the transitive
set of normal and build dependencies a crate pulls in), not per repository.

| Posture | Meaning | Allowed when | Precedent |
|---|---|---|---|
| **Consume** | A Cargo dependency at an exact pin (git `rev` or `=version`), confined to named `fchem-*` crates | Closure pinned, single-asupersync, licence-checked | accounting, robotics |
| **Subprocess** | A pinned executable behind a typed boundary; none of its crates in our Cargo graph | Its asupersync or toolchain cannot share our graph, or it is an offline tool | mining; FrankenSim ADPT-2026-07 adapters |
| **Lift** | Files copied with a provenance header and guard test into an `fchem-*` crate, listed in `registries/lifts.toml` | Only KILL-SUB-01 (fs-qty's macro fallback), or numerics under 2k lines with no FrankenSim identity semantics | mining, textiles (C020) |
| **Oracle** | Dev-only or offline reference; never in a production graph; a disagreement opens a bead and never moves a tolerance | Any licence-clean reference | FrankenSim plan §12; B6 §5.5 |
| **Pattern** | A design or schema adopted without code | The closure is inadmissible but the design is right | fs-ledger schema (E023); fs-session (DR-X4-13) |

**DESIGN.** "Not admitted" is a recorded state, not a sixth posture: there is no named consumer, or the closure fails
G-SUB-02. Each such row names the event that would reopen it.

### 41.2 Tier A and Tier B

- **Tier A (FACT).** A FrankenSim crate whose normal and build closure, resolved from an outside workspace, holds only
  in-repo FrankenSim crates: no asupersync, fsqlite, registry, git or sibling package, no build script, no proc-macro.
  fs-qty, fs-evidence, fs-matdb and fs-thermochem close over 8 crates and resolve as a git dependency at a rev;
  adding fs-voi, fs-vvreg and fs-surrogate keeps the closure in-repo at 11 (C005). Cargo never resolves FrankenSim's
  dev-dependencies or root `[patch]` for an outside consumer, so FrankenSim's sibling drift does not reach a Tier A
  consumer (C057). The only inherited coupling is a nightly that accepts `generic_const_exprs` (C007, C008).
- **Tier A\*.** In-repo by manifest parse, git-rev resolution not yet run: fs-eproc, fs-package, fs-checker,
  fs-crosswalk, fs-govern (X-R1-8), and fs-rand (new here; its manifest lists only fs-math, read at FrankenSim
  `3e579e7e03`). Each is admitted after one `cargo metadata` shows the in-repo set (G-SUB-03).
- **Tier B (FACT).** A crate whose closure reaches fs-exec (hence asupersync), fsqlite or fs-la. fs-material resolves
  to 177 packages (138 outside fs-\*), fs-bo 174, fs-uq 176, fs-ledger 202, fs-matdb-store 232 (C015). fs-la's
  build script panics without `FRANKENSIM_DEPGRAPH_SALT` or a receipt, and reads FrankenSim's `Cargo.toml`,
  `Cargo.lock`, `constellation.lock` and the `../asupersync` sources, so a consumer needs its own salt and a
  side-by-side layout (C016, C052). Git-rev dependencies fail on these crates' relative sibling paths (C046).
  fs-material reaches asupersync through fs-fft even with `component` off (DR-X2-01). Tier B lives only in the worker.
- **Why two tiers.** The leaf churns little (V0 inputs changed in 26 commits on 12 of 30 days, D-010) and costs nothing
  in asupersync identity. fs-material churns at 1,343–1,370 commits per 30 days with `COMPONENT_CONTRACT_VERSION = 0`
  (`fs-ports/src/component.rs:97`; DR-X5-2, DR-X5-5). One graph would make every crate inherit the worse of the two.

### 41.3 Posture table: every suite project

Pins are set in M0 week 1 and recorded in `franken-stack.lock`. "Observed" values were read on 2026-11-27 while
drafting and are **not** pins.

| Project (FD) | Posture | What is used | Pin form | Admission gate | Fallback |
|---|---|---|---|---|---|
| asupersync (FD-16) | Consume, runtime | `Cx`, regions, `Budget`, cancellation, obligations, lab runtime; `frankenlab` dev-only. Never `franken_kernel::Cx` or `asupersync-tokio-compat`. Observed 0.7.0 on `nightly-2026-08-31` | git rev + one `[patch.crates-io]` per workspace | G-SUB-01 (week 1), G-SUB-02 (every CI run) | Hold the pin; KILL-SUB-02 |
| frankensim V0 (FD-01–03) | Consume, Tier A | fs-qty (+fs-blake3, fs-obs, fs-ivl, fs-math), fs-evidence, fs-matdb | git rev; fallback path into the owned clone `.deps/frankensim` (D-010) | G-SUB-01, G-SUB-03 | KILL-SUB-01: lift fs-qty via its macro fallback |
| frankensim V1 (FD-04) | Consume, Tier A volatile | fs-thermochem, named only in `fchem-thermo-bridge` (ADR-010) | same rev | G-SUB-03 + CG0-05/07 | No local rate-law algebra; UA-07/08 |
| frankensim V0+ (FD-05–10, FD-18) | Consume, Tier A\* | fs-vvreg, fs-voi (behind G-GYM-08), fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern, fs-surrogate, fs-rand | same rev | X-R1-8 `cargo metadata`, week 1 | The consuming feature stays off (ADR-016.11) |
| frankensim Tier B (FD-11–12) | Consume, **worker workspace only** | fs-material (`visco`, `thermovisco`, `visco_hyper`, `PcmComposite`, crystallization, `coating`), fs-thermal, fs-porous; fs-gas, fs-bo, fs-uq only for a named consumer | path into `.deps/frankensim` at the lock rev; own salt; root patch | G-WK-00, G-WK-01 | KILL-WK-03 |
| frankensim not consumed (FD-13–14) | Pattern | fs-ledger receipts, fs-matdb-store seal fold, fs-session identity and errors, the fs-ir catalog idea | — | — | — |
| frankensim dev (FD-15) | Oracle (`fchem-vv` dev-deps) | fs-casebook and fs-detaudit (empty `[dependencies]`), fs-mms (fs-math only), by manifest read at `3e579e7e03` | same rev | G-SUB-01 | Local fixtures |
| frankensqlite (FD-17) | Consume, from M2, `fchem-ledger` only | fsqlite index over the receipt log; observed asupersync `0.7.0` | git rev; root patch unifies asupersync | G-SUB-02, G-SUB-10 | The receipt log stays canonical |
| frankenscipy (FD-19) | Consume (`fchem-rung-md`, M3) + Oracle (dev: `fsci-integrate`, `fsci-special`, `fsci-opt`, `fsci-constants`) | Never `fsci-conformance`, its only member naming asupersync (B1 X-B1-7). Observed 0.5.1 | git rev | G-SUB-01 per crate | In-house kernels on `fs_math::det` |
| franken_networkx (FD-20) | Consume in `fchem-molgraph` + Oracle (CG3-02) | `is_isomorphic`, `minimum_cycle_basis` (X-B1-8); `asupersync-integration` off. Observed 0.4.1, asupersync optional `>=0.3.4, <0.8` | git rev + feature ceiling | G-SUB-01, G-SUB-02 | In-house ring perception; permutation oracle n ≤ 9 |
| frankentorch (FD-21) | Consume, [M] lane only | CPU tape for `fchem-rung-mlip`; observed asupersync `0.7.0` | git rev | SRM-MLIP lane gate, G-SUB-02 | No MLIP lane |
| franken_numpy (FD-22) | Oracle, if a named test needs it | Array interchange checks; observed asupersync `=0.7.0` optional | git rev | Named consumer | — |
| frankenjax (FD-23) | Not admitted | Observed `fj-runtime` asupersync 0.5.0; linking it adds a second `Cx` (C019) | — | UA-19 | Hand-derived or finite-difference Jacobians |
| frankensympy (FD-24) | Oracle, offline | Symbolic checks of closed-form gel-point and stoichiometry formulas | git rev | CGO lane | Golden formulas; bigints only by OPEN-SUB-06 |
| frankenpandas (FD-25) | Not admitted | Frames over ledger tables; observed 0.7.1, asupersync optional | — | OPEN-SUB-08 | JSON-lines |
| frankensearch (FD-26) | Not admitted | Observed asupersync `0.6.2` caret (C018) | — | UA-19 | — |
| frankengraphdb (FD-27) | Not admitted (Pattern) | Lineage and time-travel ideas; observed asupersync `=0.6.0` at a git rev | — | UA-19 | fsqlite lineage tables |
| fastmcp_rust (FD-28) | Consume, `adapters/mcp/` only | MCP server for `fchem-mcp`; observed 0.14.0, asupersync `=0.6.2`, toolchain `-08-25` | git rev | G-SUB-02 in that workspace; MCP parity test | `fchem` JSON-lines robot CLI |
| frankentui (FD-29) | Not admitted | Observed 0.11.1; no journey consumer | — | OPEN-SUB-08 | CLI |
| franken_lean (FD-30) | Oracle, offline, optional, ≥ M3 | Lemmas such as the permission-lattice meet. Its README is written "as if the entire design … is fully realized"; maturity [U] | pinned binary | OPEN-SUB-08 | Property tests |
| franken_ocr (FD-31) | Subprocess, offline acquisition only | Table extraction from rights-cleared documents into T-FACTS/T-QUARANTINE candidates, second-source verified; observed asupersync 0.5.0 | pinned binary | G-DATA licence gates | Manual transcription, two-source rule |
| franken_markdown (FD-32) | Subprocess | Renders reports and Claim Passports, outside the claim path | pinned binary | Named report verb | Plain markdown |
| frankenmermaid (FD-33) | Subprocess, optional | Lineage diagrams in reports | pinned binary | Named report verb | — |
| franken_manim (FD-34), franken_threed (FD-35) | Not admitted | No consumer | — | — | — |

### 41.4 The FD ledger (R1 §1.3, expanded)

Rows FD-01…FD-17 are R1's with columns added; closure counts are R1's (ADJ_cc2 at `f3656d0ebd`; C005, C015).

| FD | Crate(s) | Tier | Closure | Confined to (`fchem-*`) | Row | Evidence |
|---|---|---|---|---|---|---|
| FD-01 | fs-qty (+fs-blake3, fs-obs, fs-ivl, fs-math) | A | in-repo; `generic_const_exprs` | elements, formula, molgraph, polymer, formulation, registry, specimen, rung-network | M0 | C005, C007 |
| FD-02 | fs-evidence | A | in-repo | elements, polymer, claim, admit, packs, rungs, durability, protocol, arena, wire | M0 | C005 |
| FD-03 | fs-matdb | A | in-repo | registry, specimen, claim, packs, wire | M0 | C005 |
| FD-04 | fs-thermochem | A, volatile | 8 crates | `fchem-thermo-bridge` only | M2 | C005; 211 commits in 30 days (X-B1-6) |
| FD-05 | fs-vvreg | A | 5 | gym, vv | M0 | C005, C034 |
| FD-06 | fs-voi | A | 6 | gym, behind G-GYM-08 | M1 (gated) | C017 |
| FD-07 | fs-surrogate | A | deps optional | none named | — | C005 |
| FD-08 | fs-eproc | A\* | 2 | vv, gym, durability | M0 after X-R1-8 | DR-X1-7 |
| FD-09 | fs-package, fs-checker, fs-crosswalk | A\* | 6 / 7 / 1 | vv | M0 after X-R1-8 | DR-X5-7 |
| FD-10 | fs-govern | A\* | 7 | durability | M2 after X-R1-8 | DR-X1-7 |
| FD-11 | fs-material (+fs-thermal, fs-la, …) | B | 41 crates; asupersync via fs-exec, fs-fft | worker only | M1 after G-WK-00 | C015, C016, C046; DR-X5-2 |
| FD-12 | fs-porous, fs-gas, fs-bo, fs-uq | B | 174–176 packages (fs-bo, fs-uq) | worker only, named consumer | M2+ | C015, C016 |
| FD-13 | fs-matdb-store, fs-ledger | B | 42 crates with fsqlite | **not consumed**; Pattern | — | DR-X5-10 |
| FD-14 | fs-ir, fs-session | B | 34 crates (Cx, fsqlite) | **not consumed**; Pattern | — | DR-X4-13 |
| FD-15 | fs-mms, fs-casebook, fs-detaudit | dev | by manifest: fs-math / none / none (R1: [U]) | `fchem-vv` dev-deps | M0 | B6 §5.1 |
| FD-16 | asupersync 0.7.0 | runtime | its own registry closure | runtime, fsim-client, ledger, gym, cli | M0 | C010, C011; DR-X5-1 |
| FD-17 | frankensqlite | suite | — | ledger (index) | M2 | ADJ_cc2 header |
| FD-18 | fs-rand | A\* | by manifest: fs-math | rung-network (kinetic MC), rung-md, gym (seeding) | M1 after X-R1-8 | `fs-rand/Cargo.toml` at `3e579e7e03` |
| FD-19…35 | the suite projects of §41.3 | suite | per row | per row | per row | §41.3 |

**FACT.** A closure check at every rev bump must show only the in-repo set for FD-01…FD-10 and FD-18 (C061; G-SUB-03).
**DESIGN.** Every FD row appears in `franken-stack.lock` under the same id; `xtask check-stack-lock` keeps them equal.

### 41.5 `franken-stack.lock`

`Cargo.lock` holds the resolution; `franken-stack.lock` holds **why**: the upstream rev, posture, where a pin may
appear, its gate and its fallback. The format joins mining's `[[foundation]]` rows to accounting's
`[production_gate]` singletons, forbidden packages and feature ceilings. Revs are placeholders until week 1.

```toml
# franken-stack.lock — FrankenChemistry foundation pins (§41). A bump of one is a bump of every
# workspace that links it (§41.6). Edited only in a bump PR.
schema_version = 1
taken_on = "<date of the week-1 pin>"
toolchain = "nightly-2026-08-31"            # ADR-013; worker per OPEN-SUB-02

[[foundation]]
id = "FD-16"
name = "asupersync"
posture = "consume"
source = "git+https://github.com/Dicklesworthstone/asupersync"
rev = "<40-hex>"                            # HEAD observed at drafting: 9c64d5d89 (not a pin)
version = "0.7.0"
workspaces = ["main", "worker"]             # the MCP workspace keeps fastmcp's own id (FD-28)
confined_to = ["fchem-runtime", "fchem-fsim-client", "fchem-ledger", "fchem-gym", "fchem-cli"]
admission_gate = "G-SUB-02"
fallback = "Hold the previous pin; KILL-SUB-02"

[[foundation]]
id = "FD-01"
name = "frankensim"
crates = ["fs-qty", "fs-blake3", "fs-obs", "fs-ivl", "fs-math"]
posture = "consume"
tier = "A"
source = "git+https://github.com/Dicklesworthstone/frankensim"
rev = "<40-hex>"                            # one rev for every FrankenSim row, main and worker
normal_build_inputs_blake3 = "<hex>"        # src/, build.rs, [dependencies], [features] (DR-X5-6)
admission_gate = "G-SUB-01, G-SUB-03"
fallback = "KILL-SUB-01"

[[foundation]]
id = "FD-11"
name = "frankensim"
crates = ["fs-material", "fs-thermal"]
tier = "B"
workspaces = ["worker"]
source = "path:.deps/frankensim"            # owned clone at the FD-01 rev; .deps/asupersync beside it
depgraph_salt = "franken-chemistry-worker-dev-v1"   # an equivalence-class name, not evidence (C017)
admission_gate = "G-WK-00, G-WK-01"
fallback = "KILL-WK-03"

[production_gate]
required_singletons = ["asupersync"]
forbidden_packages = ["tokio", "asupersync-tokio-compat", "async-std", "smol", "rusqlite", "sqlx",
                      "fs-matdb-store", "fs-ledger", "fs-ir", "fs-session", "fs-exec@main"]
feature_ceilings = { "fnx-runtime" = ["default"] }   # asupersync-integration is not admitted
```

`fs-exec@main` bars fs-exec from the main graph only. `xtask check-stack-lock` checks that every `Cargo.lock` source
matches a row, `confined_to` holds (`cargo tree -i`), and `.deps/` clones sit at the lock revs with matching hashes.

### 41.6 Pin-bump policy

1. **Scheduled, never following HEAD.** V0/V0+ bump in a window every 4 weeks (TARGET) or for a named fix; V1 only with
   `fchem-thermo-bridge` conformance (CG0-05/07) green; Tier B with the main rev, at most quarterly, aligned to G-WK-02.
   asupersync follows the suite and never leads (B1 §5.5; mining GATE-PIN-06).
2. **Closure check at every bump (G-SUB-03).** Recompute each FD row with `cargo metadata --locked`. A new asupersync,
   registry or sibling package in a Tier A row fails the bump.
3. **Drift tripwire.** Weekly, hash each consumed crate's normal-build inputs at the lock rev (DR-X5-6). A changed V0
   public item opens a bead within 10 working days (B1 G-B1-2). The tripwire never moves the pin.
4. **Never build from the shared tree (INV-SUB-09).** A hash-checked path into it cannot hold a pin while V0 changes on
   12 of 30 days (D-010), and C045 found it dirty at every audit; FrankenSim's HEAD moved from `fc82b4ab2e` to
   `3e579e7e03` while this part was drafted. Pins are git revs, with `.deps/` owned clones as fallback.
5. **One rev per project across workspaces.** Every FCHEMWK request carries the stack-lock hash; a mismatch is refused.
6. **One PR per bump.** The lock, every `Cargo.lock`, the singleton proof (A-10 "after every sibling bump"), all journey
   receipts and the CG5 goldens re-run together. A shifted golden follows §45.4. Any failure keeps the old pin.

| Failure mode | Signal | Response |
|---|---|---|
| A Tier A crate gains an fs-exec edge upstream | G-SUB-03 at a bump | Keep the old pin; the crate moves to the worker, or KILL-SUB-01 |
| A sibling's asupersync requirement skews (true for six days in Nov 2026, until `2fd94f0f7`; C011) | G-SUB-02 shows two ids | Hold the pin; drop the sibling to Subprocess; KILL-SUB-02 if structural |
| Git remotes unreachable from rch workers ([U], D-010) | Fetch failure | `.deps/` owned clone, about 784 MiB (ADJ_cc2 P-2) |
| Lint noise from path dependencies (about 13k `missing_docs` warnings in-repo, C054) | Build log volume | Git consumption caps foreign lints; `.deps/` path builds pass `--cap-lints warn` [U] |

**J-A and J-B.** Both flagships need fs-material's real Prony/WLF and `PcmComposite` code; the network rung needs
fs-qty and fs-evidence. This section supplies the first without its churn and the second without copying it.

## 42. asupersync: Cx ownership, regions, budgets, cancellation, lab runtime

| Concern | Decision | Basis |
|---|---|---|
| Who constructs `Cx` | `fchem-runtime` only | INV-SUB-04; B1 §5.5 |
| Who may name `Cx` | runtime, fsim-client, ledger, gym, cli; every L1 crate and rung kernel is Cx-free | INV-SUB-04; DR-X5-12 |
| Unit of ownership | One region per session, study, run and worker batch; close waits for quiescence | asupersync README |
| Budgets | asupersync `Budget` (meet: the tighter wins) **plus** a hard RULE 1.1 envelope, because asupersync budgets are advisory | asupersync README; DR-X4-11 |
| Ledger writes | Two-phase, through a reserve/commit channel to one writer task | asupersync README |
| Tests | Lab runtime: virtual time, seeded scheduling, replay, DPOR-style exploration, cancel storms | asupersync README |
| Identity | One asupersync package id per workspace, proven on every CI run; no tokio | INV-SUB-03, INV-SUB-07; G-SUB-02; A-10 |

### 42.1 What asupersync gives, and what it does not (FACT, `asupersync/README.md` at `9c64d5d89`)

- **`Cx`** is the capability context every async operation takes. It comes only from `Runtime::block_on`,
  `#[asupersync::main]`, the lab runtime or `Cx::current()` inside a task; `Cx::for_testing*` is test-gated (X5 L-17).
- **Regions** form a tree; "close(region) → quiescence(all descendants)": children complete, finalizers run, and
  "region_close requires all obligations resolved".
- **Cancellation** is a protocol (`Running → CancelRequested → Cancelling → Finalizing → Completed(Cancelled)`). A task
  stops only at `cx.checkpoint()` or a cancel-aware await; "a task that never reaches one is never forcibly stopped,
  and it holds up its region's close".
- **Budgets** are `Budget { deadline, poll_quota, cost_quota, priority }`, composed by `meet`. "Cleanup budgets are
  advisory on the production runtime: a task that keeps running past its budget is not stopped." No memory or core
  field exists. `Outcome` is four-valued (`Ok < Err < Cancelled < Panicked`) with a typed cancel reason.
- **Two-phase sends.** `tx.reserve(&cx).await?.send(val)`; reserve is cancel-safe. The README adds that this "is not a
  blanket claim for every effect".
- **Lab runtime.** Virtual time and deterministic scheduling ("the same seed reproduces the same schedule"), trace
  replay, and a DPOR-style explorer that is "useful bug-finding machinery, not certified DPOR" coverage. Each report
  checks 12 of the 24 built-in oracles (task leak, obligation leak, quiescence, loser drain, …). `frankenlab` records,
  replays and minimizes.
- **Three unrelated `Cx` types** exist: `asupersync::Cx`, `franken_kernel::Cx`, `fs_exec::Cx`, with no conversion.
  Consequence: asupersync makes cancellation **correct**; it does not make runs **bounded**. Bounds are §46's job.

### 42.2 Cx ownership (INV-SUB-04)

Only `fchem-runtime` calls `RuntimeBuilder`, `block_on`, `#[asupersync::main]` or the lab entry; the `fchem` and
`fchemd` mains call `fchem_runtime::enter`. Only runtime, fsim-client, ledger, gym and cli name `asupersync::Cx`;
`franken_kernel::Cx` appears nowhere; `fs_exec::Cx` only under `workers/fsim-worker/` (INV-WK-01). Rung kernels and L1
crates take a Cx-free `&mut dyn Checkpoint` and a `KernelBudget` (B1 I-2, the mining R-2 pattern), `fchem-rung-md`
included (DR-X5-12). G-SUB-04 (`xtask check-substrate`) fails on any construction API or `Cx` path outside the allowed
crates; a planted `Cx` import in `fchem-rung-network` must fail it.

```rust
// fchem-runtime (L5) — sketch
pub struct Envelope { pub mem_bytes: u64, pub cores: u16, pub wall: Duration }   // hard caps (§46)
pub const RULE_1_1: Envelope = Envelope { mem_bytes: 16 << 30, cores: 8, wall: Duration::from_secs(3600) };
pub struct LineageId(ContentHash);           // root of a retry/resume chain; charges accumulate here
pub struct KernelBudget { pub wall: Duration, pub steps: u64, pub bytes: u64 }   // Cx-free (B1 I-2)
pub trait Checkpoint { fn checkpoint(&mut self) -> Result<(), Cancelled>; }      // adapts Cx::checkpoint()
pub fn enter<T>(cfg: RuntimeConfig, f: impl AsyncFnOnce(&Cx) -> Outcome<T, FchemError>) -> Outcome<T, FchemError>;
pub fn run_bounded<T>(cx: &Cx, lineage: &LineageId, env: Envelope, budget: Budget,
                      f: impl FnOnce(&mut dyn Checkpoint, KernelBudget) -> T) -> Outcome<T, FchemError>;
pub mod lab { pub fn run<T>(seed: u64, f: impl AsyncFnOnce(&Cx) -> T) -> LabReport<T>; }
```

### 42.3 The region tree

```
fchemd root region                       one process; hosts the single ledger writer
├─ ledger-writer task                    owns the receipt log; fed by a two-phase mpsc channel
└─ session region  [Lease]               one per client or agent; lease expiry cancels the subtree
   └─ study region  StudyId              budget = meet(session, study)
      └─ run region RunId, LineageId     one protocol run or batch; envelope enforced here
         ├─ kernel task(s)               Cx-free kernels behind run_bounded
         └─ worker-call region           fchem-fsim-client; one per FCHEMWK batch
```

A run region closes only after its kernels finish, its worker batch is drained or killed, its finalizer has written a
`RunReceipt` (outcome `Cancelled` if cancelled) and its ledger permit is resolved. RULE 1.1 says that when an agent
stops, its jobs stop; the session lease does that, so no job outlives its requester. A panicking kernel poisons its run
region, siblings are cancelled, and the study continues or halts by policy (FrankenSim plan §5.2).

### 42.4 Budgets mapped to RULE 1.1 envelopes

| `Budget` field | FrankenChemistry meaning | Set from |
|---|---|---|
| `deadline` | min(run start + remaining lineage wall, study deadline, session deadline) | Envelope `wall` less the lineage's charge (§46.2) |
| `poll_quota` | Polls per slice on orchestration tasks | Runtime default; not a resource cap |
| `cost_quota` | Declared work units (candidate evaluations, MD steps, trace points) | `study.estimate` |
| `priority` | Interactive reads > study runs > background (bench, replay) | Verb class |
| *(none)* | `mem_bytes`, `cores` | `Envelope`, enforced outside asupersync (§46.3) |

Every nesting point computes `outer.meet(inner)`. FCHEMWK carries the numbers and the worker meets them with its own
caps, so the tighter wins on both sides of the pipe (B1 I-4; INV-WK-02).

### 42.5 Cancellation across the worker, and two-phase ledger writes

1. **Request.** The run region is cancelled (user, deadline, cost, parent, lease). `fchem-fsim-client` sends
   `Cancel { batch, reason }` and keeps reading.
2. **Drain.** The worker stops at its next item boundary or checkpoint, streams completed `ItemResult`s, and ends with
   `BatchEnd { Cancelled { completed } }` within the drain budget (TARGET 2 s).
3. **Finalize.** The client records `RunOutcome::Cancelled { reason, completed }`. Unfinished items yield no claim and
   partial averages are `NoClaim` (INV-WK-11; DR-X5-12).
4. **Escalate.** Past the drain budget the client kills the process (`std::process::Child::kill`) and records
   `worker_killed: true`; the next batch cold-starts and the cold start is charged to the lineage.

`fchemd` is the single ledger writer (R1 row 27). Producers reserve a permit and commit the receipt; a cancelled
producer drops the permit and nothing is half-sent. The writer makes each receipt durable before acking it (temporary
file, fsync, rename to its BLAKE3 name; fsqlite index from M2). The ack is an obligation the run region must see
resolved before it closes. Content addressing makes a re-commit after a crash idempotent.

### 42.6 Lab runtime for gym determinism (G-SUB-09)

The lab covers main-side logic: region trees, cancellation, the ledger writer, fsim-client framing, gap-ladder
scheduling and journeys under virtual time. The worker is not under lab time; lab tests drive `fchem-fsim-client`
against a replay transport playing FCHEMWK frames **recorded** from real worker runs, crash and timeout frames
included. The battery: seeded schedule sweeps with the DPOR-style explorer, random cancel storms, injected worker EOF,
ledger-writer stalls, lease expiry. The 12 fed oracles must pass, the ledger stay consistent, and pause–replay
reproduce the uninterrupted receipt set (FrankenSim G4, plan §12). The gate claims "no failure over N seeds", never
"all interleavings".

### 42.7 One asupersync id per workspace, and no tokio (INV-SUB-03, INV-SUB-07, G-SUB-02)

- **Main.** `[patch.crates-io] asupersync = { git, rev = <FD-16> }` once in the root. frankensqlite names asupersync by
  crates.io version, so without the patch one version links twice from two sources (C049, C050); Cargo does not
  propagate `[patch]` from dependencies (C049), and two copies would link silently (C051).
- **Worker.** One asupersync, reached by fs-exec and fs-fft through `.deps/asupersync`; the root patch points there.
- **MCP.** fastmcp's `=0.6.2` is that workspace's only id; it links no `fchem-*` crate that names `Cx`.
- **Proof.** Every CI run executes `cargo metadata --format-version 1 --locked` per workspace and fails unless exactly
  one package is named `asupersync`. Liveness: a planted dependency requiring `^0.6` must fail it.
- **No tokio.** No production closure may contain tokio, `asupersync-tokio-compat`, async-std or smol (`cargo tree -i`
  in G-SUB-04). asupersync publishes a `default-production-no-tokio` evidence bundle; blocking work uses
  `cx.spawn_blocking`, never a second executor.

| Failure mode | Signal | Response |
|---|---|---|
| A kernel never checkpoints | Region close stalls; lab "quiescence" oracle fails | Checkpoint-interval TARGET (§46.4); heavy kernels run in a killable child (§46.3) |
| A second asupersync id after a sibling bump | G-SUB-02 | Block merge; KILL-SUB-02 if structural |
| A test helper mints `Cx` outside runtime | G-SUB-04 | Block merge; route through `fchem_runtime::lab` |
| A ledger permit leaks | Lab "obligation leak" oracle | Sev-1 bead; the region cannot close, so the run cannot report success |

**J-A and J-B.** Every flagship protocol run (a DMA sweep, a contact transient, an aging chamber step) is a run region
with a receipt. A cancelled coating campaign leaves its completed runs claimable and nothing else.

## 43. The worker airlock (FCHEMWK, batching, RECONV)

| Concern | Decision | Basis |
|---|---|---|
| Where Tier B runs | A FrankenChemistry-owned binary, `fchem-fsim-worker`, in `workers/fsim-worker/` | B1 H-B1-E; X-B1-9 (fs-cli has no generic evaluator verb) |
| Process model | Persistent and batched; per-call spawn forbidden | B1 Fermi estimate; INV-WK-10 |
| Wire | FCHEMWK v1 in `fchem-wire` (L1, Cx-free, builds in both workspaces) | ADR-007; DR-X5-9 |
| Response | `ProtocolTrace` + per-observable evidence + `DetectorFlags` + `RunOutcome` + receipt; **never a pack** | DR-X5-9, DR-X5-11; INV-WK-08 |
| Storage | None in the worker: no fsqlite, no fs-matdb-store; seal checked in memory via fs-matdb | DR-X5-10; INV-WK-09 |
| New laws | `fchem-laws` adapters on owners' traits (for example `ThermalLaw`), not new `LawNode`s | DR-X5-8; ADR-011 |
| In-process later? | Only through RECONV (G-WK-02); staying on the worker indefinitely is acceptable | D-011; meta §7 |

### 43.1 The worker workspace

- **Layout.** Its own `[workspace]`, `Cargo.lock`, `rust-toolchain.toml` and `.cargo/config.toml`. Tier B crates come
  by path from `.deps/frankensim` (owned clone at the lock rev, `.deps/asupersync` beside it), because git revs fail
  on Tier B's sibling paths (C046) and fs-la's build script reads FrankenSim's root files and `../asupersync` (C016).
  `.deps/` sits inside the project, so rch admits it (C059).
- **Salt and patch.** `.cargo/config.toml` sets `FRANKENSIM_DEPGRAPH_SALT` to a FrankenChemistry name, recorded in
  every worker receipt; it marks a development equivalence class and is never graph evidence (C017).
  `[patch.crates-io] asupersync` points at `.deps/asupersync`.
- **No storage.** fs-material's closure has no fsqlite (ADJ_cc2 fact 2); fs-matdb-store would add it and is not linked.
- **Shared crates.** The worker depends by path on `../../crates/fchem-wire`, whose closure over R1's edges is **9**
  `fchem-*` crates (wire, specimen, claim, registry, formulation, polymer, molgraph, formula, elements) plus fs-qty,
  fs-evidence, fs-matdb and franken_networkx (via molgraph). All must build on the worker toolchain.
- **Toolchain (OPEN-SUB-02).** `nightly-2026-08-31` if G-WK-00 passes on it; otherwise FrankenSim's
  `nightly-2026-07-06`, with G-WK-04 running dual-toolchain CI over the whole wire closure. X-R1-4 lists only 4 crates.
- **Law set.** `visco`, `thermovisco`, `visco_hyper`, `PcmComposite`, crystallization, `coating`, fs-thermal enthalpy
  conduction (no private solver, DR-X2-15) and fs-porous. From M2, `fchem-laws` adds a cellular-solid law, a
  finite-rate crystal-fraction composite (C082) and a T/moisture seam on the film law (C074). §20 owns the physics.

### 43.2 FCHEMWK v1 (`fchem-wire`)

**Framing (DESIGN).** Length-prefixed binary frames on the worker's stdin/stdout:
`magic "FCHEMWK" · wire_version u16 = 1 · kind u8 · len u32 · blake3(payload) · payload`. Trailing bytes, a bad hash or
an unknown kind are refused, as FSMATPK and FSMODPK refuse trailing bytes. A frame-size cap (TARGET 64 MiB) bounds
memory; large inputs are ingested once and referenced by hash.

**Request kinds (INV-SUB-06: at most 12, ratcheted).** v1 uses 7 and reserves 5.

| Kind | Purpose | Responses |
|---|---|---|
| `Hello` | Wire version, stack-lock hash, corpus seal, toolchain id, determinism floor | `HelloAck` or `Refusal` |
| `Describe` | Law set, protocol kernels, opcodes, owner determinism classes at this rev | `Capabilities` |
| `Ingest` | Content-addressed input bytes (FSMODPK, FSMATPK, constitutive-v1), each bound to its run record (NL-08) | `IngestAck` or `Refusal` |
| `EvaluateBatch` | The work (below) | `ItemResult`×n, then `BatchEnd` |
| `Cancel` | Cancel a batch (§42.5) | `BatchEnd { Cancelled }` |
| `Ping` | Liveness and resident memory | `Pong` |
| `Shutdown` | Drain and exit | `BatchEnd`, then EOF |

```rust
// fchem-wire (L1, Cx-free) — sketch
pub struct EvaluateBatch {
    pub batch: BatchId, pub stack_lock: ContentHash, pub corpus_seal: CorpusSeal,
    pub budget: WireBudget,                      // deadline_ms, cost_units, mem_bytes, threads, priority
    pub items: Vec<EvalItem>,
}
pub struct EvalItem {
    pub item: u32,
    pub specimen: SpecimenRef,                   // synthetic flag for virtual specimens
    pub history: ExposureHistoryId,              // order-sensitive (G-ID-01)
    pub checkpoint: Option<StateCheckpointRef>,
    pub protocol: ProtocolId,                    // card ingested by hash
    pub ops: LoweredOps,                         // bounded worker opcodes from fchem-ir (INV-SUB-06)
    pub inputs: Vec<InputRef>,                   // (role, kind, ContentHash, RunReceipt hash): inputs by hash
    pub slot_claims: Vec<SlotClaimRef>,
    pub seed: Seed,                              // counter-based stream root (§45.3)
    pub determinism: DeterminismClass,           // floor; the worker refuses what it cannot meet
}
pub struct ItemResult {
    pub item: u32,
    pub trace: ProtocolTrace,                    // per-observable arrays with fs-qty dimensions
    pub evidence: Vec<ObservableEvidence>,       // fs-evidence uncertainty and balance codecs per observable
    pub detectors: DetectorFlags,
    pub outcome: RunOutcome,                     // Ok | Invalid | OutOfDomain | Refused{code} | Cancelled | Failed
    pub receipt: WorkerReceipt,                  // laws+versions, FrankenSim rev, toolchain, salt name, seed,
}                                                // achieved class, cost charged, input and output hashes
```

**No colour on the wire (INV-WK-08).** No frame carries a `Color`, admitted colour or claim class, and no response is
an FSMATPK, FSMODPK or material-tsv pack. Colour is assigned only main-side, by `fchem-claim` (`EstimatedDeclaration`)
and `fchem-admit`; a computed trace can never re-enter as corpus data (DR-X5-11; NL-08). Every refusal carries a stable
`FCHEM-WK-*` code (INV-WK-04), for example `-STACK-MISMATCH`, `-SEAL-MISMATCH`, `-UNSUPPORTED-ASSAY`,
`-DETERMINISM-UNMET`, `-BUDGET`; seal and stack-lock mismatches are refused before evaluation (INV-WK-05).

### 43.3 Batching, cold and warm start, crash, cancel, replay

One `EvaluateBatch` per candidate set and protocol group; results stream one item at a time, so a cancel keeps
completed work. B1's Fermi estimate: per-request spawn at about 20 ms costs about 100 s for a 10³ × 5 round, a
persistent pipe at 0.1–1 ms per message about 0.5–5 s (HYPOTHESIS; G-WK-07 measures it). Cold start (spawn, `Hello`,
seal check, law setup) is charged to the first run's lineage and recorded separately for BET-02. A warm session is
bound to `(stack_lock, corpus_seal)`, caches ingested inputs by hash inside its envelope, and ends when either key
changes (INV-WK-10).

| Event | In-flight items | Completed items | Retry |
|---|---|---|---|
| Cancel | `Cancelled`, no claim (INV-WK-11) | Stand, each with its receipt | None |
| Worker panic or EOF | `Failed { WorkerCrashed }`, no claim | Stand | At most one, charged to the lineage; refused if the envelope cannot cover it |
| The same item hash crashes twice | `Refused { FCHEM-WK-CRASH-REPEAT }`; quarantined; bead | Stand | None |
| Drain timeout | Kill; `Cancelled { worker_killed }` | Stand | The next batch cold-starts |
| Stack-lock or seal mismatch | `Refused` before evaluation | — | None until the bump lands |

**Replay (G-WK-06).** A `RunReceipt` holds every input hash, the seed, the class and the worker receipt.
`fchem replay <receipt>` resends the identical frames to a worker at the same stack-lock; at `DeterministicPerIsa` or
stronger on the same ISA the `ItemResult` bytes must match (INV-WK-07). Weaker classes compare within their envelopes.

### 43.4 Gates and kills

| Gate | When | Pass | On fail |
|---|---|---|---|
| **G-WK-00** R002 probe | Week 1 | Off-graph probe `probes/r002-tierb/` consumes fs-material (then fs-bo) from `.deps/` with salt and root patch: `cargo check` through rch exits 0 with one asupersync id, on `-08-31` first (C002; R002) | KILL-WK-03 |
| **G-WK-01** Admission | M1, before G-WEDGE-01 | The worker builds with salt and patch, one asupersync, no fsqlite; a `J0-touch` round trip and T-B1-2 pass (B1 G-B1-3) | Offline batch only |
| **G-WK-02** RECONV | Quarterly from month 6 | The D-011 union: compile receipt (C002); one asupersync id in the merged graph (A-10); `COMPONENT_CONTRACT_VERSION ≥ 1`; matching toolchain; fs-material churn below 50 commits per 30 days (unvalidated starting value); FrankenSim `Cargo.lock` resolvable `--locked` and equal to its `constellation.lock` and the suite pin (G-B1-4); worker API stable one quarter; **and a measured need** batching cannot meet | Stay on the worker; KILL-WK-02 after four fails |
| **G-WK-03** End-to-end refusal (A-6) | G-WEDGE-01 | An unsupported assay or unequal source state, traced IR → worker → reply, refuses without labelling a trace an observation | Block G-WEDGE-01 |
| **G-WK-04** Wire compatibility | Every CI run | The wire closure builds in both workspaces (dual toolchain if split); kind ratchet ≤ 12; version mismatches refused | Block merge |
| **G-WK-05** Crash and cancel | Every CI run from M1 | Planted panic, hang and mid-batch cancel give the §43.3 outcomes; no claim from an incomplete item | Block merge |
| **G-WK-06** Replay | Nightly | Replayed receipts byte-identical at their class | Downgrade the receipt class; bead |
| **G-WK-07** Worker cost | M1, then each bump | Cold/warm start, per-item round trip, batch overhead against T-B1-2 (≤ 1 ms median per item; ≤ 5 % on 10³ × 5) | BET-02 falsifier; KILL-WK-01 above 20 % |

**KILL-WK-01** (B1 K-B1-2): overhead above 20 % of gym wall time after batching; continuum goes batch-only and G-WK-02
becomes urgent. **KILL-WK-02** (B1 K-B1-3): four consecutive quarterly RECONV failures; the worker is permanent and the
plan says so. **KILL-WK-03**: G-WK-00 or G-WK-01 fails; continuum protocols refuse with `FCHEM-WK-UNAVAILABLE`, the
thermal half of `J0-touch` rests on synthetic oracles and says so (BET-06), and `fchem-rung-meso` bounds give Rank-only
answers from M2.

### 43.5 Why staying on the worker indefinitely is acceptable

The worker runs FrankenSim's **real** constitutive code; nothing is copied (B1 H-B1-E). Every surviving design couples
through batched protocol runs and slot handoffs, not per-time-step coupling, so B1's abandonment observation O-1 does
not fire (X5 E-4). Isolation keeps fs-material's churn and `fs_exec::Cx` out of 27 main-workspace crates. The cost is
bounded and measured (G-WK-07); the only lost capability is in-process cross-scale adjoint coupling, which no design
needs before M3. RECONV is the fail-closed union of three families' conditions plus a measured need (D-011).

**BET-02 (meta BET-2).** Batched worker calls meet the journey's declared budget, including cold and warm start,
cancellation and replay. Falsifier: round trips break the budget after batching, or the worker cannot pass R002.
Tested months 2–6 (G-WK-00, -01, -07). If it fails: batch-only or refusal of online continuum.

| Failure mode | Signal | Response |
|---|---|---|
| The wire grows past 12 request kinds | Ratchet | The airlock is the wrong shape (B1 O-2); open a RECONV review |
| Shared crates fail on the worker toolchain | G-WK-04 | Align the toolchains if R002 allows; else hold the change |
| A trace is lifted as a measurement | NL-08, G-DATA-02 (A-9), G-WK-03 | Sev-0; withdraw the dependent rows |
| fs-material changes a law between pins | Worker golden shift at the bump | Golden-bump protocol; old pin stays until reviewed |

**J-A and J-B.** `J0-touch` (PCM coupon through `PcmComposite` and fs-thermal; contact transient and latent capacity
scored separately) is the worker's first consumer. J-B's DMA/WLF readout near 1 Hz at skin temperature and its aging
chamber steps reach `thermovisco` and `coating` only through FCHEMWK.

## 44. Workspace, crate map, creation schedule, LOC budgets

| Concern | Decision | Basis |
|---|---|---|
| Crate names and duties | R1 §1.2 unchanged; separate crates kept; X-R1-6 merges not taken by default | ADR-016; OPEN-OWN-09 |
| Creation schedule | Dependency-closed: **12 / 22 / 26 / 27** main-workspace crates at months 2 / 6 / 12 / 18 | §44.3, computed over R1's edges |
| R1's schedule | Not closed at three rows: month 2 lacks polymer, specimen; month 6 lacks arena, ir, ledger; month 12 lacks ir | Computed here; D-002 found the first two |
| Breadth control | KILL-PORT-01, KILL-PORT-02 (restated), the 14-day receipt freeze, LOC ceilings | ADR-016; by_agy §5 item 3; mining §28.4 |
| Contracts | `CONTRACT.md` with FrankenSim's ten headings before a crate becomes a dependency target | FrankenSim `xtask/src/main.rs:212-223` |

### 44.1 Topology

```
franken_chemistry/
├── Cargo.toml  Cargo.lock      main workspace; one [patch.crates-io] asupersync (G-SUB-02); --locked
├── rust-toolchain.toml         nightly-2026-08-31, rustfmt, clippy (ADR-013)
├── .cargo/config.toml          [build] jobs = 8 (RULE 1.1); no salt (no fs-la in the main graph)
├── franken-stack.lock          §41.5
├── AGENTS.md                   carries a copy of RULE 1.1 once the owner rules (OPEN-OWN-02)
├── registries/                 schedule.toml, loc_budget.toml, licences.toml, lifts.toml (empty),
│                               fchem-enumeration-ratchet.json, capability-maturity.json
├── crates/fchem-*              §44.2
├── xtask/                      std-only CI checks (§47.5)
├── data/{chemdb,chemreg,journeys}/   sealed measured/reference packs (NL-05); structures; flagships as data
├── ledger/                     receipt log (M1), fsqlite index (M2+), computed namespace + sidecars (NL-08)
├── workers/fsim-worker/        separate workspace, Tier B: fchem-fsim-worker (bin), fchem-laws
├── adapters/mcp/               separate workspace: fchem-mcp (fastmcp's asupersync)
├── probes/                     off-graph expiring probes (ADR-016.8); never a dependency
├── .deps/                      owned pinned clones (frankensim, asupersync); gitignored
└── annex/fchem-gymnasium/      off the default graph (B3 §6.13)
```

### 44.2 Crate table

L is the FrankenSim-compatible layer. LOC is R1's TARGET range of non-test Rust in thousands; a moved crate also shows
the slice due by the end of its new row. FACT anchors: fs-qty 8,950, fs-matdb 14,678, fs-evidence 37,120 lines
(X-B1-5). "First receipt" names the journey that must list the crate within 14 days of creation. Sums (TARGET):
main workspace 127.5k–256.5k lines; with xtask, worker and MCP, 140k–283.5k.

| # | Crate | L | Responsibility | fchem deps | FD | LOC k | Row | First receipt |
|---|---|---|---|---|---|---|---|---|
| 1 | `fchem-elements` | L0 | Periodic table, atomic-weight intervals, isotopes; canonical-encoding module (OPEN-SUB-07) | — | 01, 02 | 1–3 | M0 | J0-network stoichiometry stage |
| 2 | `fchem-formula` | L1 | Formula grammar → `ElementalMatrix`; charge; hydrates; `SpeciesId` | elements | 01 | 2–4 | M0 | same |
| 3 | `fchem-molgraph` | L1 | Graph, canonical BLAKE3 identity, valence, rings, explicit stereo/tautomer indeterminacy, SMILES subset | formula | 01, 20 | 8–15 | M0 | same |
| 4 | `fchem-io` | L1 | mol/SDF, CIF, XYZ/extXYZ, OPTIMADE; `FCHEM-IO-*` refusals | molgraph, polymer | — | 6–12 | M2, at a named consumer (D-009) | that consumer |
| 5 | `fchem-polymer` | L1 | `PolymerSpec`, MWD with basis, architecture, network records; BigSMILES subset (D-009) | molgraph | 01, 02 | 5–10 (2–4 by mo 2) | **M0** | J0-network |
| 6 | `fchem-formulation` | L1 | Exact simplex `FormulationSpec`, `ProcessRoute`, `CandidateDesign`, formulator-native kinds | molgraph, polymer | 01 | 4–8 | M0 | J0-network |
| 7 | `fchem-registry` | L1 | Content-addressed records; `StructureRef`; `MaterialStateId` mapping | molgraph, polymer, formulation | 01, 03 | 2–4 | M0 | J0-network |
| 8 | `fchem-specimen` | L1 | `SpecimenRef`, `ExposureHistory`, `StateCheckpoint`, `ObservationRef` | registry | 01, 03 | 4–8 (1.5–3 by mo 2) | **M0** | coating refusal; A-4 |
| 9 | `fchem-claim` | L1 | Origin × form × permission; `SlotClaim`; `EstimatedDeclaration` | registry, specimen | 02, 03 | 4–8 | M0 | all |
| 10 | `fchem-admit` | L1 | The only `AdmissionVerifier`: `Verified` for model-free enclosures from M0; deny-all for `Validated` until a `ReceiptStore` and an independent acquisition commitment exist (ADR-004 as amended, §7.1) | claim | 02 | 1–2.5 | M0 | all |
| 11 | `fchem-packs` | L1 | Licence tiers, quarantine, NL lints, corpus seal, MVC manifests; bin `fchem-pack` | registry, claim | 02, 03 | 5–10 | M0 | all |
| 12 | `fchem-thermo-bridge` | L1 | The only importer of fs-thermochem | formula | 04 | 2–5 | M2 (D-003) | J-B kinetics cards |
| 13 | `fchem-rung-gc` | L2 | Group contribution and QSPR screens | molgraph, polymer, claim | 02 | 4–8 | M1 | wedge-1A Tg coupon |
| 14 | `fchem-rung-network` | L2 | Flory–Stockmayer, Macosko–Miller, ν_e, M_c, w_sol, G = νRT; later Tg(p), kinetic MC | polymer, formulation, claim | 01, 02, 18 | 6–12 (3–5 by mo 6) | **M1** | J0-network network stage |
| 15 | `fchem-rung-meso` | L3 | Cellular scaling, composite bounds, film-migration fallback, tack screen | polymer, claim | 02 | 6–12 | M2 (D-003) | J-A foam scaling |
| 16 | `fchem-rung-md` | L3 | Classical MD, FF typing, network builder; Cx-free | molgraph, polymer, claim | 18, 19 | 15–30 | M3, after the month-12 K2 decision | SR3 lane |
| 17 | `fchem-durability` | L3 | Endpoint contracts, DUR adapters, forecast objects | specimen, claim, thermo-bridge | 02, 08, 10 | 5–10 | M2 (D-003) | J-B forecast |
| 18 | `fchem-protocol` | L4 | `ProtocolCard`, stage algebra, observables, extraction, instruments, 7 kernels | specimen, claim, wire | 02 | 8–15 | M1 | J0-touch |
| 19 | `fchem-arena` | L4 | Tasks, requirements, tri-state verdicts, scorecards, NULL-0/1/2/R | claim, protocol | 02 | 5–10 (2–4 by mo 6) | **M1** | J0-network beside R∅ |
| 20 | `fchem-ir` | L4 | Canonical JSON AST + schema (`StudyId`); lowering to bounded worker opcodes | protocol, arena, wire | — | 6–12 (2–4 by mo 6) | **M1** | J0-touch; G-WK-03 |
| 21 | `fchem-wire` | L1 | FCHEMWK v1 frames and codecs; `RunOutcome` | specimen, claim | 02, 03 | 1.5–3 | M1 | J0-touch |
| 22 | `fchem-fsim-client` | L4 | Main side of the worker protocol; cancel → drain → finalize | wire, runtime | — | 2–4 | M1 | J0-touch |
| 23 | `fchem-ledger` | L4 | `ReceiptStore`; receipt log (M1); fsqlite study ledger and computed namespace (M2) | claim, specimen, runtime | 17 | 5–10 (1.5–3 by mo 6) | **M1** | all |
| 24 | `fchem-runtime` | L5 | Sole `Cx` constructor; envelopes; lineage charging; replay; lab entry | — | 16 | 2–5 | M0 | all |
| 25 | `fchem-gym` | L5 | Study admission and execution; prediction registry; gap ladder → gated VOI; detectors; journey harness | arena, ir, protocol, fsim-client, ledger, admit | 05, 06, 08, 18 | 10–20 | M1 | all |
| 26 | `fchem-vv` | UTIL | Gauntlet drivers, planted fixtures, `fchem-claims.json`, fs-vvreg wrapper; M0 journey harness | claim, packs | 05, 08, 09, 15 | 4–8 | M0 | exempt (CGR-06) |
| 27 | `fchem-cli` | L6 | Bins `fchem` (JSON-lines robot CLI) and `fchemd` (daemon, single ledger writer) | gym | — | 4–8 | M1 | all |
| — | `xtask` | CI | §47.5 checks | — | — | 3–6 | M0 | exempt |
| [M] | `fchem-rung-{cg,qm,mlip,phasefield}` | L3 | Moonshot lanes; names reserved, not created before their gate (KILL-PORT-01); no QM crate before month 12 (D-014) | as SR3 | 21 | 0 | ≥ M3, gated | lane journey |
| Worker-1 | `fchem-fsim-worker` (bin) | L4 | Batched evaluation over the §43.1 law set | wire (path) | 11, 12 | 4–8 | M1, after G-WK-00 | J0-touch |
| Worker-2 | `fchem-laws` | L3 | Adapters on owners' traits for missing laws | — | 11 | 4–10 | M2 (D-003) | J-A cellular law |
| A1 | `fchem-mcp` | L6 | MCP tools over `fchemd`'s local socket; verb registry from `catalog.query`; no Cx-naming `fchem-*` dep | — | 28 | 1.5–3 | M2 | MCP parity test |

### 44.3 The dependency-closed creation schedule (ADR-016)

**Rule (INV-SUB-15).** A crate is created only on its row, and every `fchem-*` crate it depends on exists at or before
that row; a crate uses a suite crate only after that FD row is admitted. Rows open on gates; the month is the latest a
row may close.

| Row (opens at → exit) | New main-workspace crates | Cumulative | Worker / MCP | Closed |
|---|---|---|---|---|
| **M0** (start → G-WEDGE-00, month 2) | elements, formula, molgraph, **polymer**, formulation, registry, **specimen**, claim, admit, packs, runtime, vv | **12** + xtask | 0 / 0 | yes |
| **M1** (G-WEDGE-00 → G-WEDGE-01, month 6) | rung-gc, **rung-network**, protocol, wire, fsim-client, **arena**, **ir**, **ledger**, gym, cli | **22** + xtask | 1 (after G-WK-00) / 0 | yes |
| **M2** (G-WEDGE-01 → G-WEDGE-02, month 12) | io (at a named consumer), thermo-bridge, rung-meso, durability | **26** + xtask (25 without io) | 2 / 1 | yes |
| **M3** (G-WEDGE-02 → G-WEDGE-03, month 18) | rung-md, if the month-12 K2 decision opens SR3 | **27** + xtask | 2 / 1 | yes |
| M3–M6 | [M] lanes, each only after its own gate | 27 + [M] | — | by construction |

Bold names moved earlier than R1. R1's rows hold 10 / 18 / 25 / 27 and are open at the first three. With X-R1-6's four
merges (OPEN-OWN-09) the rows above would hold 11 / 18 / 22 / 23.

| ADR-016.n | Move | Why | Scope of the early version |
|---|---|---|---|
| .1 | `fchem-polymer` M1 → M0 | `formulation` and `registry` depend on it; BigSMILES comes with polymer (D-009) | Records, MWD with basis, BigSMILES subset; no network maths |
| .2 | `fchem-specimen` M1 → M0 | `claim` depends on it: `SlotClaim.subject` carries `StateCheckpointRef` (DR-X1-5) | Identity types, ordered-history hashing; A-4 starts at M0 |
| .3 | `fchem-rung-network` M2 → M1 | `J0-network` is a first public journey and K1 (month 9) needs network outputs; D-002 allows it once KILL-PORT-02 is restated | Closed forms only: gel point, Macosko–Miller w_sol and ν_e, G = νRT with an affine/phantom bracket. Kinetic MC and Tg(p) wait for D-003 |
| .4 | `fchem-arena` M2 → M1 | `gym` depends on it; ADR-009 puts null comparators in arena | `TaskId`, requirement subset, tri-state verdicts, NULL-0/1; NULL-2, NULL-R, pre-analysis plans at M2 |
| .5 | `fchem-ledger` M2 → M1 | `gym` depends on it; `fchem-admit` stays deny-all for `Validated` until a `ReceiptStore` and an independent acquisition commitment exist (ADR-004 as amended, §7.1); `Verified` enclosures need no ledger | `ReceiptStore` over an append-only BLAKE3-named log; the FD-17 fsqlite index stays at M2, rebuildable from the log |
| .6 | `fchem-ir` M3 → M1 | `gym` depends on it; `StudyId` lives here; G-WK-03 traces IR → worker at G-WEDGE-01 | AST + schema for single runs, paired contrasts, replicate sets; lowering only to v1 kinds |
| .7 | M0 journeys in a `fchem-vv` test target | No `fchem-gym` at M0 (its closure is 17 crates) | Moves into gym at M1; the vv target becomes the replay check. No crate created |
| .8 | Off-graph probes | G-WK-00 needs a week-1 probe; BET-09's W7 MD pilot (months 2–6) has no host crate before M3 | `probes/r002-tierb/` (expires at G-WK-01), `probes/w7-md-pilot/` (expires at the month-12 K2 decision: folded into rung-md or frozen). At most 2 live; each names its bet or gate; nothing depends on a probe |
| .9 | KILL-PORT-02 restated | R1's "more than 10 at G-WEDGE-00" cannot be met: the closed minimum is 12 | Fires on a crate ahead of its row, or more crates at a gate than its row's closed count. R1's wording is kept, marked superseded |
| .10 | Rows keyed to gates | `J0-touch` needs protocol, wire and fsim-client, none in the M0 row | `J0-touch` starts at the later of G-WEDGE-00 and G-WK-00 (narrows D-002's "as soon as R002 passes") |
| .11 | FD-closure | vv (M0) and gym (M1) use A\* crates; durability (M2) uses fs-govern | Each feature stays off until its FD row passes X-R1-8 |
| .12 | D-003 freeze branch | With no PU series and no lab at month 3, no physics crate beyond the month-6 row | thermo-bridge, rung-meso, durability, `fchem-laws`, rung-md slip and are re-dated by owner ruling; **gated, not dropped** (ADR-015) |

**Consequences for other parts.** At M0 the `J0-network` stoichiometry stage emits exact `Verified` enclosures and
typed refusals; scoring beside R∅ starts at M1 with the minimal arena. The coating refusal journey runs from the first
claim crate (D-002). The month-2 gate set follows the 12-crate list: 29 of B6's 64 gates have an owner (D-013).

### 44.4 Breadth control and LOC budgets

- **KILL-PORT-01 (B2 K4)** bars an [M] lane crate before its gate. **KILL-PORT-02 (restated, ADR-016.9)** freezes new
  crates until the operator rules. G-SUB-05 (`xtask check-schedule`) reads `registries/schedule.toml` and fails a PR
  that adds a crate off-row, an edge to a later-row crate, a dependency on a probe, or a third live probe.
- **The 14-day freeze (G-SUB-06).** A journey receipt lists every `fchem-*` crate linked into the binary that ran it
  (name, version, source hash) from an xtask-generated build manifest; journeys run on every merge (D-002). A product
  crate absent from every receipt for 14 days is frozen: only deletions, test fixes and net-LOC ≤ 0 refactors merge
  until it reappears or its row is merged or deleted (by_agy §5 item 3). `fchem-vv` and `xtask` are exempt (CGR-06).
  **BET-03:** journey-first holds the crate count; falsifier: KILL-PORT-02 fires, or a crate sits off receipts 14 days.
- **LOC budgets (G-SUB-07).** `registries/loc_budget.toml` holds per crate `{target_low, target_high, slice_by_row,
  ceiling = 1.15 × target_high, charter}`; std-only `xtask loc` runs every commit; generated fixtures count against a
  separate bytes budget. At 80 % of `target_high`, `fchem doctor` warns; at 100 %, the next merge touching the crate
  needs a `BUDGET-AMEND-nnn` record with owner approval; at the ceiling, CI admits only deletions, test fixes and
  net-negative refactors (mining §28.4). R1's ranges are TARGETs, calibrated at M1.
- **KILL-SUB-04.** A program total above the summed ceilings freezes new crates and frontier work. `xtask check-scope`
  maps module families to each `CONTRACT.md` charter, so a new domain cannot hide inside an existing crate.

### 44.5 Per-crate rules

- **`CONTRACT.md` (INV-SUB-13)** before a crate becomes a dependency target, with FrankenSim's ten sections: Purpose and
  layer · Public types and semantics · Invariants · Error model · Determinism class · Cancellation behavior · Unsafe
  boundary · Feature flags · Conformance tests · No-claim boundaries. `xtask check-contracts` enforces them and refuses
  a cut below 80 % unless the text moved (CGR-07). The same shape makes a domain-general crate graduation-ready (UA-20).
- **`#![deny(unsafe_code)]`** at every crate root and no `allow(unsafe_code)` anywhere, so the unsafe-boundary ledger is
  empty by construction (INV-SUB-08).
- **Transcendentals.** A crate declaring `Deterministic` routes `exp`, `ln`, `pow`, roots and trig through
  `fs_math::det`, FrankenSim's libm doctrine for its `Deterministic` class.
- **Layering.** Edges point down the L column; rung kernels never depend on gym crates (`xtask check-layers`).

| Failure mode | Signal | Response |
|---|---|---|
| Breadth death (PM-1: FrankenSim built 196 crates with 0 of 27 capabilities at L3+; B5) | KILL-PORT-02; the 14-day freeze | Freeze; merge or delete the row; OPEN-OWN-09 |
| A minimal early crate grows to full scope before its data exist | Row slice exceeded at exit | BUDGET-AMEND or cut back |
| The D-003 freeze leaves J-A and J-B without physics crates | Month-3 branch | Report the Estimated ceiling and refusals; rows wait for data or a ruling |

**J-A and J-B.** `J0-network` (J-B's network coupon) runs its stoichiometry stage at M0 and its network stage at M1;
`J0-touch` (J-A's thermal coupon) runs at M1. No flagship has a crate of its own (INV-SUB-05); a third flagship is
added under `data/journeys/` without a new crate.

## 45. Numerics posture and determinism classes

| Concern | Decision | Basis |
|---|---|---|
| Vocabulary | Four reproducibility classes for computation, two for ensembles and discovery | B3 §6.11; B6 §5.4; FrankenSim `docs/DETERMINISM_CLASSES.md` |
| Composition | Weakest owner wins on every receipt (INV-SUB-12) | R1 glossary; B6 §5.4 |
| Exactness | Checked i128 rationals for stoichiometry and the simplex; intervals for enclosures | B6 §5.5; CG0-04 |
| Floats | binary64; fixed-shape reductions; `fs_math::det`; non-finite values refused | FrankenSim plan §5.4; fs-qty `json.rs` |
| Seeds and goldens | Counter-based Philox streams keyed by logical identity; cross-ISA goldens where claimed | FD-18; UA-24 |

### 45.1 Classes and crosswalk

FrankenSim's contract taxonomy has three classes: `Deterministic` ("bit-identical results across runs, worker counts,
build modes, AND ISAs"), `DeterministicPerIsa` (the same on one ISA) and `Fast` (envelopes only)
(`frankensim/docs/DETERMINISM_CLASSES.md`). B3 adds C0–C4. The fchem classes reuse FrankenSim's names wherever a
FrankenSim class exists; `Exact`, `OneHost`, `Statistical` and `Uncontrolled` refine it, and every part of this plan
uses the names in this table.

| fchem class | B3 | FrankenSim | Registry token (B6) | Meaning | Allowed uses |
|---|---|---|---|---|---|
| `Exact` | C0 | `Deterministic` (no float) | `cross-isa` | Integers, rationals, BLAKE3, outward-rounded intervals | Everything, including `Verified` enclosures |
| `Deterministic` | C1, cross-ISA | `Deterministic` | `cross-isa` | Bit-identical across runs, worker counts, build modes, ISAs | Paired contrasts on common random numbers; goldens |
| `DeterministicPerIsa` | C1 | `DeterministicPerIsa` | `same-isa` | Bit-identical on one ISA at any worker count | Replays, fixtures, same-ISA pairing |
| `OneHost` | C2 | none (O-B6-4); under FrankenSim's taxonomy it can claim only `Fast` | `one-host` | Bit-identical only for a fixed host and worker partition | Replay and pairing within one configuration |
| `Statistical` | C3 | `Fast` | `statistical` | Ensemble observables agree within declared intervals | Claims with sampling evidence |
| `Uncontrolled` | C4 | `Fast` | `fast-mode` | Exploration | Discovery only; re-run before citing |

| Crate or rung (DESIGN, from B6 §5.4) | Class | Note |
|---|---|---|
| elements, formula, molgraph, polymer, formulation, registry, specimen, claim, admit, packs, wire, ir, io, ledger | `Exact` | Parse, hash, exact arithmetic |
| `fchem-rung-gc`; `fchem-rung-network` closed forms | `Deterministic` | Canonical-order sums; `fs_math::det` roots and logs |
| `fchem-rung-network` kinetic MC | `DeterministicPerIsa` per seed; `Statistical` for ensembles | One counter-based stream per replica |
| `fchem-rung-meso` | `Deterministic` in its own algebra; `OneHost` where fs-thermochem owns | No fs-thermochem goldens yet (UA-24) |
| `fchem-thermo-bridge`, `fchem-durability` | Weakest of their owners | Forecasts carry the class |
| `fchem-rung-md` trajectory | `OneHost`, worker count in the receipt | TARGET `DeterministicPerIsa` by month 12 via a thread-independent decomposition (BET-18, β-B6-3) |
| `fchem-rung-md` ensembles; [M] lanes | `Statistical` | Never `Verified` |
| `fchem-protocol` extraction; `fchem-arena` verdicts | `Deterministic` | A verdict is a pure function of records (INV-GYM-01) |
| Worker laws | The owner's class from its FrankenSim `CONTRACT.md` at the pin; `Statistical` if unreadable | Recorded in each `WorkerReceipt` |

**INV-SUB-12.** Classes are ordered as the first table lists them, strongest first. A `RunReceipt`'s class is the
minimum over the crates that ran, the worker laws, the kernel modes and the RNG policy; it is never stronger than its
weakest owner. A claim needing class X refuses runs below X; pairing under an uncontrolled class is FCHEM-REF-503 (B3).

### 45.2 Exact and interval arithmetic

Stoichiometry, element balance, index ratios (for example NCO:OH) and the formulation simplex use i128 rationals with
gcd normalisation and checked operations. Decimals parse exactly, never through `f64`; the simplex closes exactly
(Σ = 1 per named basis and stage, CG0-04); overflow is a typed refusal `FCHEM-NUM-OVERFLOW` (OPEN-SUB-06). Model-free
enclosures (molar mass from atomic-weight intervals, exact ratios) use fs-ivl and are the only route to
`Verified { lo, hi }`; every model output is `Estimated` whatever its arithmetic. Identities hash a canonical encoding
(sorted keys, exact decimals or rationals, schema tag); a float is serialised only by a shortest-round-trip writer that
refuses non-finite values, the fs-qty `json.rs` policy.

### 45.3 Float policy and seeds

IEEE binary64 throughout; `f32` only in MD mixed-precision kernels (C115), which are `OneHost` or `Statistical`
and never `Verified`. Reductions use fixed-shape pairwise trees keyed by logical index, never arrival order, with
Neumaier compensation for global sums (FrankenSim plan §5.4). No output may depend on `HashMap` iteration order
(`check-substrate` flags it). NaN or infinity in a claim path is `FCHEM-NUM-NONFINITE`. Determinism-claimed builds set
no `target-cpu=native`.

**Seeds.** Streams come from fs-rand ("counter-based Philox streams keyed by logical identity"), keyed by
`(study seed, run id, kernel id, stream)` and recorded in every receipt. No OS entropy enters a claim path. If FD-18
fails admission, an in-house counter-based generator with the same keying replaces it.

### 45.4 Cross-ISA goldens (UA-24)

`Deterministic` crates carry golden hashes checked on aarch64 and x86-64, debug and release, through rch workers of
both ISAs (which hosts provide which ISA is [U]). A class promotion re-freezes every golden in the same change, and
loosening a tolerance needs a justification row (CGR-05). UA-24 asks FrankenSim for chemistry seeding, a
fixed-partition replay class and cross-ISA goldens for fs-thermochem; until then B6's defaults hold.

| Failure mode | Signal | Response |
|---|---|---|
| A golden differs across ISAs | CG5 lane | Downgrade to `DeterministicPerIsa`, or fix the reduction |
| A paired contrast mixes classes | FCHEM-REF-503 | Refuse; re-run both arms at one class |
| i128 overflow in a large formulation | `FCHEM-NUM-OVERFLOW` | Refuse; OPEN-SUB-06 decides on bigints |

**J-A and J-B.** The foam's PCM mass fractions and the coating's NCO:OH index are exact rationals, so a formulation
edit is an exact delta. Coating paired contrasts are legal only between arms at one class.

## 46. Performance and resource envelopes (RULE 1.1 machine law)

| Concern | Decision | Basis |
|---|---|---|
| The law | ≤ 16 GiB RAM, ≤ 8 cores, ≤ 3600 s wall per run; builds and tests count | `frankensim/AGENTS.md` RULE 1.1; C096 |
| Scope | Binds every FrankenChemistry run until the owner rules | OPEN-OWN-02; D-001 |
| Enforcement | Hard caps by `fchem-runtime`; estimates only admit | DR-X4-11 |
| Retries and resumes | Charged cumulatively to one lineage; no chained campaigns | D-001; IW-15 |
| Builds | rch for all cargo; `jobs = 8`; `timeout` ≤ 1 h | `~/projects/AGENTS.md` |

### 46.1 The rule and why it is machine law

**FACT.** RULE 1.1: "No run on any host … may use more than **16 GiB of RAM, 8 cores, or 1 hour of wall time**. Builds
and test runs count." Bigger runs need the owner's written approval; "No agent can give it"; when a check would
need more, "the answer is a cheaper method … not a bigger run". The rule lives in `frankensim/AGENTS.md`; no copy
exists in `~/projects/AGENTS.md` or `franken_chemistry/` (D-001), so OPEN-OWN-02 asks the owner to confirm it binds
here and to copy it into `franken_chemistry/AGENTS.md`. **Why a cap, not an estimate:** a p90 preflight overruns one
run in ten, so over 100 runs at least one overrun has probability 1 − 0.9¹⁰⁰ ≈ 0.99997 (DR-X4-11), and asupersync's
budgets are advisory (§42.1). Only an enforced cap is a law.

### 46.2 OPEN-OWN-02 and the lineage rule

- **Question and fail-closed default.** Does RULE 1.1 bind FrankenChemistry, and does a restart chain count as one
  bigger run (C113)? Default: binding. A **run** is one `study.run` job with every child process, worker call, retry and
  resume. Its wall time is charged to a `LineageId` (the root of the chain) and may not pass 3600 s cumulatively; memory
  and cores are capped on the concurrent sum over the job's live processes. The system never splits a job into chained
  jobs to evade the cap.
- **Effect on the ladder.** At 8 cores, all-atom MD of 30k atoms gives 0.046–0.46 ns per one-hour run and the W7
  united-atom liquid 1.4–14 ns; only the W7 density/timing pilot fits one run (D-001; C114). If the owner admits
  restart chains, SR3 slots needing many runs become campaign lanes with their own envelopes (ADR-015, ADR-018); nothing
  else here changes.

### 46.3 Envelope enforcement (INV-SUB-10, G-SUB-08)

| Layer | Mechanism | Catches | Cannot catch |
|---|---|---|---|
| Admission | `study.estimate` dry run; refuse if the estimate exceeds the lineage's remaining envelope | Plainly oversized studies | Underestimates |
| Cooperative | `KernelBudget` checked at every `Checkpoint`; arena allocators refuse past `bytes`; `Budget.deadline` on every region | Well-behaved kernels, cheaply | A kernel that stops checkpointing |
| Threads | Pools sized to granted cores; the worker's from `WireBudget.threads`; grants across a job ≤ 8 | Oversubscription by our code | Threads spawned inside a foreign crate [U] |
| Process | A kernel estimated above a TARGET threshold (60 s or 2 GiB) runs in a child (`fchem` internal exec mode, or the worker). A watchdog samples RSS (Linux `/proc`; macOS via `ps`) and kills at TARGET 14 GiB, and at the wall deadline | Runaway memory and time; non-cooperative code | Spikes shorter than the sampling interval (OPEN-SUB-05) |
| Accounting | Each attempt's wall, peak RSS and core grant written to the lineage and receipt | Retry storms; resubmission games | — |

The in-process path carries only microsecond rungs and orchestration. The watchdog uses std only: no `unsafe`, no
`setrlimit` FFI (INV-SUB-08). **G-SUB-08** is live both ways: a planted 20 GiB allocator, a non-checkpointing kernel, a
9-thread pool, a retry storm past 3600 s and a resumed chain must each be stopped and charged, and honest controls must
pass untouched. **KILL-SUB-03:** if a host class cannot enforce the memory cap reliably, heavy kernels refuse there.

### 46.4 Hot-path TARGETs (one ≤ 8-core host; calibrated at M1)

| Hot path | Crate | TARGET | Basis |
|---|---|---|---|
| Canonical molecule identity (≤ 200 heavy atoms) | molgraph | ≤ 1 ms p50; typed refusal above a size cap | none measured |
| Exact simplex closure and index ratio (≤ 32 slots) | formulation | ≤ 20 µs | i128 rational ops |
| Group-contribution Tg screen | rung-gc | ≤ 10 µs per candidate | ~1 µs derived, not measured (B2 §2.3) |
| Macosko–Miller network statistics | rung-network | ≤ 10 µs per candidate | ~1 µs derived (B2 §2.3) |
| Trace extraction (≤ 10⁴ points per observable) | protocol | ≤ 1 ms | none measured |
| Worker round trip | fsim-client + worker | ≤ 1 ms median per item; ≤ 5 % overhead on 10³ × 5 | T-B1-2 |
| Worker cold start | worker | ≤ 5 s | none measured |
| Receipt commit (write + fsync) | ledger | ≤ 5 ms p50, batched | none measured |
| Corpus seal recompute | packs | ≤ 1 s at current chemdb size | none measured |
| Cancel latency | runtime, kernels | checkpoint at least every 10 ms of work; ack ≤ 50 ms; worker drain ≤ 2 s | FrankenSim targets ≤ 200 µs at tile boundaries (plan §5.2); ours is looser |
| Per-merge journey suite | CI | ≤ 15 min wall on ≤ 8 cores | RULE 1.1 headroom |
| W7 MD pilot | probe → rung-md | one run ≤ 3600 s, ≤ 8 cores, ≤ 16 GiB | D-001; BET-09 |

**Benchmark plan.** A std-only harness under `fchem-vv` (`xtask bench`) emits fs-obs benchmark events (kernel, metric,
value, machine) keyed by a host-topology hash into the ledger's `bench` namespace, under RULE 1.1 (`timeout 3600`,
≤ 8 threads). Until M2 calibration a regression above 20 % opens a bead rather than blocking a merge.

### 46.5 Builds, tests and scratch

- **rch for all cargo.** The fail-closed shim offloads every cargo call; the workspace sits under
  `/Users/jemanuel/projects/franken_chemistry`, so rch admits it and its `.deps/` (C059). Never call cargo by absolute
  toolchain path. A toolchain pin some workers lack shrinks the fleet (C060); one nightly for main and worker avoids it.
  Caps: `[build] jobs = 8`; test runners ≤ 8 threads; anything beyond a few minutes under `timeout` ≤ 3600 s.
- **Scratch.** Target dirs default to `./target`; isolated ones use `${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/<name>`. Bench
  output, probe trajectories and journey capsules go to `${BIG_SCRATCH:-${TMPDIR:-/tmp}}/fchem-<name>`. No committed
  file hardcodes the SSD path; durable records (receipts, sealed packs) stay in the project. Heavy lanes run
  `sbh check --need 20G` first, because a full disk corrupts SQLite writers mid-write.

| Failure mode | Signal | Response |
|---|---|---|
| An agent launches many parallel studies | Concurrent grants above 8 cores | `fchemd` queues; grants come from one host-wide pool |
| A slot needs MD beyond one run | Estimate refusal with ranked repairs | Cheaper method, or the OPEN-OWN-02 ruling |
| CI exceeds 1 h | `timeout` kill | Split lanes |
| GPU use | Out of scope (C097) | OPEN-SUB-09: no GPU until the owner says whether "8 cores" covers it |

**J-A and J-B.** Every flagship computation in the plan fits one envelope: closed-form rungs in microseconds, worker
protocol runs in seconds. The envelope is what makes MD a gated lane rather than the critical path.

## 47. Security, licences and supply chain

| Concern | Decision | Basis |
|---|---|---|
| Language | Pure Rust; no FFI; no foreign runtimes | FrankenSim dependency policy; ADPT-2026-07 |
| Dependency policy | Franken-only **direct** production dependencies | OPEN-OWN-04 default; C043, C044; ADR-018 |
| Supply chain | Locked revs, locked resolution, licence and closure checks | §41 |
| Network and secrets | No network at runtime; no secrets held | INV-SUB-11 |
| External chemistry tools | Oracle-only, offline, clean-room | B7; B6 §5.5 |

### 47.1 Pure Rust and the dependency policy (INV-SUB-14)

**FACT.** FrankenSim limits production runtime dependencies to std, asupersync and the Franken libraries, bans BLAS,
LAPACK, C/C++/Fortran and FFI shortcuts, and allows foreign tools only as out-of-process adapters with Estimate-only
authority (`frankensim/AGENTS.md`; ADPT-2026-07). In practice the rule is direct-only: 182 registry packages arrive
transitively through asupersync and fsqlite (C043, C048). **DESIGN (OPEN-OWN-04 default).** Every `fchem-*` crate's
direct production dependencies are std, `fchem-*` and FD-row Franken crates; transitive registry crates are allowed
only as locked, licence-checked and listed in the G-SUB-10 report. Dev-only oracles stay in dev-dependencies or
offline lanes. A non-Franken allow-list (the franken_textiles precedent, C043) needs an owner ruling. Codecs are
in-house and std-only, as fs-qty's `json.rs` is ("serde is not on that list"); OPEN-SUB-07 settles their home.

### 47.2 Supply-chain controls

1. **Locked revs.** `franken-stack.lock` pins every foundation; each workspace commits its `Cargo.lock`; CI runs
   `--locked`. asupersync's README asks the same of consumers: "Applications should commit and enforce their own
   lockfile."
2. **Closure and confinement.** Closure checks at every bump (G-SUB-03); `confined_to`, forbidden packages and feature
   ceilings on every run (G-SUB-10).
3. **Code licences.** `xtask check-licenses` reads `cargo metadata` licence fields over the production closure. Suite
   crates carry an "MIT with OpenAI/Anthropic Rider" licence (`asupersync/LICENSE`, `frankensim/LICENSE`); its effect on
   distribution is a counsel question (OPEN-OWN-13; OPEN-SUB-10).
4. **No network at runtime (INV-SUB-11).** Production binaries open only the worker pipes and `fchemd`'s Unix socket.
   Builds fetch pinned revs or build offline from `.deps/`; data acquisition is a separate offline lane (§34).
5. **Integrity.** Every artifact is BLAKE3-addressed; receipts bind inputs, versions, seed, class and budget; the drift
   tripwire watches pinned sources (§41.6).

### 47.3 Secrets, local surfaces and data rights

The system holds no credentials, tokens or keys; receipts record an allow-list of environment keys (toolchain, salt
name), and the salt is a class name, not a secret. `fchemd` listens only on an owner-only Unix socket in the project
directory, never TCP; the MCP adapter reaches only that socket, and admin verbs (`campaign.open/close`) stay
owner-CLI-only (B3 §6.12). Licence tiers T-OPEN, T-SHAREALIKE, T-FACTS and T-QUARANTINE are pack properties (ADR-005;
§33); NIST SRD is never T-OPEN (DR-X2-12); quarantined bytes are never redistributed; the corpus seal binds tier,
origin and role, so re-tiering a pack changes the seal.

### 47.4 The clean-room rule for external tools

External chemistry codes (MD engines, Cantera, RDKit/InChI and similar, availability [U]) are **Oracles only**: run
offline, never linked, never called through FFI, never translated. Their outputs become dev-only fixtures carrying a
convention vector, tool identity, version and licence (CGO-02). No source of a copyleft or unlicensed tool is read in
order to port it; implementations come from papers, standards and specifications. An external computed row never
becomes measured evidence (NL-05, NL-08), and a disagreement opens a bead without moving a tolerance (CGO-04).
Parameter sets with unresolved rights (TraPPE, D-012) stay dev-only fixtures.

### 47.5 CI gates (xtask; every merge unless marked)

| Check | Enforces | IDs |
|---|---|---|
| `check-substrate` | `Cx` construction and naming; no `franken_kernel::Cx`; forbidden packages; `unsafe` ban; no shared-tree paths; Franken-only direct deps; one asupersync per workspace | INV-SUB-03/04/07/08/09/14; G-SUB-02, G-SUB-04 |
| `check-stack-lock` | Lock ↔ `Cargo.lock`s ↔ `.deps/` heads; FD rows equal; confinement; closure at bumps | G-SUB-03, G-SUB-10 |
| `check-color` | No positive `Color::Verified`/`Validated` outside `fchem-admit`; numerical APIs return no authority | CGR-03, CGR-04; ADR-004 |
| `check-corpus-licenses` | Licence allow-list and tiers; chemdb purity | NL-04, NL-05; G-DATA-01/02 |
| `check-chem-claims` | `fchem-claims.json` rules | CGR-01 |
| `check-maturity` | `capability-maturity.json` L1–L5, verbatim levels | DR-X2-10 |
| ratchet | Protocol kernels, `fchem-ir` opcodes, worker request kinds ≤ 12; `fchem-enumeration-ratchet.json` | INV-SUB-06 |
| `check-schedule`, `check-journey-coverage` | Dependency-closed rows, KILL-PORT-01/02, probes; the 14-day freeze | INV-SUB-15; G-SUB-05, G-SUB-06 |
| `loc`, `check-scope`, `check-contracts`, `check-layers` | LOC budgets and charters; ten headings; downward edges | G-SUB-07; INV-SUB-13; CGR-07 |
| `check-licenses` | Code-dependency licences | G-SUB-10 |
| Envelope and lab batteries (nightly) | Envelope liveness; cancel storms; worker crash and replay | G-SUB-08, G-SUB-09, G-WK-05, G-WK-06 |

Each gate ships a planted defect that must fail it and an honest control that must pass (CGR-06); a foolable gate is Sev-0.

| Failure mode | Signal | Response |
|---|---|---|
| A transitive crate changes licence | `check-licenses` at a bump | Hold the pin; counsel |
| An agent adds a convenient registry crate | `check-substrate` direct-dep rule | Block; build in-house or seek an allow-list ruling |
| An oracle fixture is cited as evidence | NL-05/NL-08 lint | Sev-0; withdraw dependent rows |

**J-A and J-B.** Both flagships depend on data whose rights are the binding constraint (C003). The firewall that
quarantines a doubtful PCM table also keeps an RDKit descriptor or a TraPPE-derived density from ever reaching a J-B
verdict as evidence.

### Part VII ID index (new in this part)

| Family | IDs |
|---|---|
| Invariants | INV-SUB-07 no other async runtime · -08 no unsafe · -09 no shared-tree source · -10 every run enveloped and lineage-charged · -11 no runtime network · -12 weakest-owner class · -13 ten-heading contract · -14 Franken-only direct deps · -15 dependency-closed schedule; INV-WK-08 no pack or colour on the wire · -09 no fsqlite or fs-matdb-store in the worker · -10 persistent worker, one session per (stack lock, seal) · -11 incomplete items yield no claim |
| Gates | G-SUB-04 check-substrate · -05 check-schedule · -06 journey coverage · -07 LOC · -08 envelope liveness · -09 lab cancel storm · -10 supply chain; G-WK-04 wire compatibility · -05 crash/cancel · -06 replay · -07 worker cost |
| Kills | KILL-SUB-02 singleton unprovable · -03 memory cap unenforceable on a host class · -04 LOC program ceiling; KILL-WK-01 worker too slow · -02 RECONV never (permanent worker) · -03 worker inadmissible |
| Open (default) | OPEN-SUB-01 git rev under rch (`.deps/` clone) · -02 worker toolchain (-08-31 if R002 passes, else -07-06 with dual CI over the 9-crate wire closure) · -03 A\* closures and fs-rand (features off until `cargo metadata`) · -04 RECONV thresholds (D-011 union, 50 commits/30 d) · -05 memory hard-cap mechanism per OS (child process + RSS kill at 14 GiB) · -06 i128 overflow (refuse) · -07 canonical-encoding home (module in `fchem-elements`; a new crate only via OPEN-OWN-09) · -08 frankenpandas, frankentui, franken_lean, frankenmermaid, franken_markdown (not admitted without a named consumer) · -09 GPU (none) · -10 suite licence rider (counsel via OPEN-OWN-13) |
| FD and decision items | FD-18 fs-rand; FD-19…FD-35 suite projects (§41.3); ADR-016.1…ADR-016.12 (§44.3) |

# PART VIII — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS (Titration)

Titration is the program's verification subsystem: `fchem-vv` (gauntlet drivers, planted fixtures, the claims registry
and checker, the fs-vvreg wrapper; ADR-009) and `xtask` (lints, colour gate, tolerance ratchet, gate liveness). This
part fixes what must be true of the code **before** any measurement validates it, how each claim row proves it, which
gates and kills govern the program, what can still go wrong, and which questions stay open under which defaults.

| § | Fixes | Registers | Count |
|---|---|---|---|
| 48 | The chemistry gauntlet: tiers CG0–CG5, CGX, CGR, CGO; planted defects; ratchet; staging | `G-VV-CG*-nn`, `PD-nn`, `INV-VV-*` | 67 gates (64 from B6 + 3 cross-scale), 63 planted defects |
| 49 | The claims registry `fchem-claims.json` and `xtask check-chem-claims` | row schema, 16 checker rules | 14 rows at M0: 13 B6 seeds + 1 J0 row |
| 50 | The gate register outside the gauntlet | `G-SUB/WK/DATA/ID/CLM/RUNG/DUR/PROT/GYM/WEDGE` | 95 gates (162 with G-VV) |
| 51 | Kill criteria with fallbacks named in advance | `KILL-*` | 56 |
| 52 | Risks and the month-18 pre-mortem | `RISK-01…23` | 23 risks, 10 failure stories |
| 53 | Open questions, the decision rule, the owner-ruling packet | `OPEN-*`, `OPEN-OWN-01…14` | 95 technical OPENs + 14 owner rulings |

**FACT.** FrankenSim's correctness doctrine is binding precedent: "If a certificate can be fooled, that is a Sev-0
bug — worse than a wrong answer, it is a wrong answer wearing a badge" (`COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` §13.2).
FrankenChemistry applies the same rule to its gates: a gate that passes the defect it names is a Sev-0 defect.

## 48. The chemistry gauntlet: CG0–CG5, CGX, CGR, CGO

### 48.0 Summary

| Tier | FrankenSim analogue | Content | Runs | Gates | Live at month 2 |
|---|---|---|---|---|---|
| **CG0** exact chemistry invariants | G0 | Element/charge balance, mass invariant, positivity, exact simplex, detailed balance, second law, Gibbs–Duhem, Onsager, causality, gel identities, species-thermo consistency | Every CI run; audits also run on every gym record (INV-GYM-10) | 12 | 5 |
| **CG1** order verification | G1 | MMS for reaction–diffusion, migration, heat + PCM; asymptotic range; declared non-smooth front orders; stiff order reduction; integrator and sensitivity order | Nightly | 6 | 1 |
| **CG2** known answers and benchmarks | G2 | GF-01…07, MVC-0 planted-truth oracles, Ewald, LJ states, FF reproduction, GC test sets, Gibbs minimisation, cross-code MD | Nightly (closed form); weekly (MD) | 8 | 0 |
| **CG3** metamorphic relations | G3 | Permutation, canonicalisation, PBC-correct rigid motion, units through data paths, TTS, Arrhenius, pure-component limits, foam endpoints, convergence, extraction, path independence | Nightly; MD weekly | 11 | 5 |
| **CG4** chaos and cancellation | G4 | asupersync lab runtime under `AllPoints` injection; checkpoint-resume identity; NoClaim partials; worker faults; budget exhaustion | Nightly | 5 | 2 |
| **CG5** determinism | G5 | Declared class per crate and row; cross-ISA goldens; libm/powi lints; worker-matrix audit; seed-ensemble reproducibility | Lints every run; audits nightly; cross-ISA per release | 5 | 3 |
| **CGX** anti-exploitation and cross-scale handoff | robotics §16.10 | Detector liveness; all-run guards; chemistry artefact exploits; cache poisoning; surrogate holes; slot, worker and rate-card handoffs | Per release, before any campaign is admitted; all-run guards on every run | 5 + 3 | 1 |
| **CGR** registry and meta-gates | FrankenSim xtask checks | `check-chem-claims`, vv-manifest parity, colour admission, no promotion, tolerance ratchet, gate liveness, non-deletion, closure evidence | Every CI run | 8 | 8 |
| **CGO** oracle policy | FrankenSim plan §12 | Dev-only Franken oracles; offline convention-matched fixtures; two-source transcription; disagreement handling | Per fixture capture | 4 | 4 |
| | | | **Total** | **67** | **29** |

Gate IDs are `G-VV-<tier>-<nn>` (R1 §3.3); the tables below drop the `G-VV-` prefix for width. Planted defects are
`PD-nn` (B6 P1…P12 → PD-01…12; PD-13 onward numbered here; † = derived from the gate's criterion, no B6 fixture).

### 48.1 Why FrankenSim's G0–G5 is not enough

**FACT (B6 §2.2; executed offline with Python 3.15.0, numpy 2.5.4, scipy 1.18.1 as oracle code, never product
code).** Chemistry defects pass every generic tier. Each row below was run; "generic" means FrankenSim's tiers applied
to the code unchanged.

| PD | Planted defect (or honest case) | Generic tiers | Chemistry gate that kills it | Measured |
|---|---|---|---|---|
| PD-01 | One reverse rate "fitted" ×1.5 in A⇌B⇌C⇌A | Pass: `verify_conservation` never sees rates (A·N = 0 for any rates, `chemistry.rs:885-889`); affinity is invariant under every listed relation | CG0-05, CG0-06 | ln(cycle ratio) −0.405465; steady state 16.233% off Boltzmann; cycle flux −4.24e-2; σ/R 1.72e-2. Honest: 0, 0%, −2.2e-16, 2.5e-31 |
| PD-02 | Robertson problem, scipy BDF/Radau/LSODA at rtol 1e-3, atol 1e-6 | Pass: max\|Σy−1\| = 5.8e-13, 7.1e-15, 6.6e-12 | CG0-03 | min y = −3.5e-7, −3.9e-8, −4.1e-7 (22, 15, 14 negative samples). BDF at 1e-8/1e-12: min 8.3e-14, 0 negatives |
| PD-03 | Crank–Nicolson reaction–diffusion with forcing at tₙ, not tₙ₊½ | **Caught** by the 0.2 slope gate (p = 1.015) | CG1-01 | Honest p = 2.000; errors 2.55e-4 → 9.96e-7 |
| PD-04 | Honest explicit enthalpy-method Stefan solver | **False fail** if gated at smooth order 2 (front p = 1.008) | CG1-02, CG1-03 | Local front orders 0.99–1.05; T local orders 0.66, 1.22, 2.71, 2.00, 2.00; global fit 1.81 |
| PD-05 | LJ truncated at 2.5σ without tail correction, ρ* = 0.8 | Pass | CG3-09, CGX-03 | U_tail/N −0.4283 ε (2.5σ) vs −0.1047 ε (4σ); P_tail −0.6844 vs −0.1675; −0.01632 ε jump per pair crossing |
| PD-06 | D from a 3 nm box, no finite-size correction | Pass | CG3-09, CGX-03 | Yeh–Hummer term [U formula]: 10.2% of D (water-like); 24.9% (η = 50 mPa·s, L = 5 nm) |
| PD-07 | WLF re-referenced to T₀ without transforming C₁ (B6 P7b) | Pass units and frame | CG3-05 | Honest max\|Δlog a_T\| 2.66e-15; planted 5.573 decades |
| PD-08 | Honest closed-cell Gibson–Ashby (C = 1) at ρ*/ρ_s = 1 | **False fail** of the naive "ρ* → 1 recovers the solid": 0.75 at φ = 0.5, 0.84 at φ = 0.8 | CG3-08 (endpoint or refuse) | Hashin–Shtrikman bounds recover both endpoints (0.025 and 0.200 W/m/K) |
| PD-09, PD-11 | f64 mass fractions, unsorted summation; PD-11 is the same sums sorted by species id (honest control) | Bitwise permutation **fails** | CG0-04, CG3-01 | 0.1+0.2+0.3 = 0.6000000000000001 ≠ 0.3+0.2+0.1; 29 distinct sums over 200 permutations of 1,000 values (spread 1.7e-12); Σ[0.7, 0.2, 0.1] = 0.9999999999999999. Sorted (PD-11): 1 distinct sum |
| PD-10 | Velocity Verlet on a harmonic oscillator (honest) | Order check only | CG1-05, CG3-09 | Error ratio 4.0 under dt halving; bounded shadow energy up to ω·dt = 1.9 (0.90); blow-up at 2.01 (2.2e6) |
| PD-12 | Binary activity model ln γ₁ = A·x₂², ln γ₂ = B·x₁², A ≠ B, fitted separately | Pass | CG0-07 | Inconsistent residual 0.150 = 2(B−A)x₁x₂ at x₁ = 0.5; consistent 2.8e-11 (finite-difference limited) |

**What the matrix decides (B6 §0, §2.2).** Inheriting G0–G5 verbatim is **killed** as sufficient (H-B6-A): PD-01,
-02, -05, -06, -07 and -12 pass every generic tier, and only PD-03, a discretisation bug, is caught. Oracle-first is
**downgraded** (H-B6-B): agreement certifies conventions (PD-05: 0.32 ε per particle between r_c 2.5σ and 4σ).
Construction-first is **downgraded** (H-B6-C): Gibbs-derived reverses make PD-01 impossible, but no constructor
guarantees integrator positivity (PD-02). Metamorphic-first is **downgraded** (H-B6-D): PD-01 satisfies every
relation, and PD-04 and PD-08 show that a relation stated without its domain fails honest code. **H-B6-E survives,
amended:** a row's `ClaimClass`, exactness and rung select a mandatory battery, and a gate counts only while its
planted defect keeps failing and its honest control keeps passing.

**FACT (B6 §2.1).** FrankenSim supplies harnesses, not chemistry content: `fs-mms` (fails the build when observed
order deviates by more than 0.2, `fs-mms/src/lib.rs:1-29`), `fs-casebook` (`ToleranceSpec`), `fs-detaudit`
(worker-matrix and cross-ISA audits), `fs-vvreg` (only the seeded registry mints a `CitationReceipt`) and `fs-eproc`,
consumed as dev-dependencies after G-SUB-01 (FD-15). Their runtime closures are 1, 2, 1, 5 and 2 crates, none holds
asupersync, and their 30-day commit counts were 0, 0, 0, 6 and 0 (fs-thermochem: 208). No FrankenSim crate gates
condensed-phase kinetics, Flory–Huggins with chain length, or reaction–diffusion order.

### 48.2 Doctrine and data model

- **DESIGN. Construct, then gate the residue.** Constructors make illegal states unrepresentable where they can
  (Gibbs-derived reverses, positive Prony weights, the exact simplex, typed non-negative amounts), and each keeps a
  liveness test proving it refuses its planted bad input. What no constructor guarantees is gated at runtime:
  integrator positivity (PD-02), the finite-step second law, imported fitted constants (E016), and fs-thermochem's
  `irreversible()` channels, whose callers "must retain their physical-domain and finite-step entropy gates"
  (`kinetics.rs:265-268`).
- **DESIGN. Two-directional liveness.** A gate counts only while (a) its planted defect fails it and (b) its honest
  control passes it, both run in CI (CGR-06). A gate that fails correct code (PD-04, PD-08) teaches coding agents to
  weaken the gauntlet; the repair is to correct the declared order, domain or arithmetic model, never to delete it.
- **DESIGN. A fooled gate is Sev-0** (KILL-VV-02), and **nothing goes green before its oracle runs** (FrankenSim's
  Verification-Tooling Honesty, `xtask/src/kitchen_claims.rs:6-9`).
- **DESIGN. Gates live in the crate under test** (`tests/` plus the `CONTRACT.md` conformance list). Shared drivers,
  planted fixtures, convention vectors, the asymptotic-range fitter and the closed-system σ auditor live in `fchem-vv`
  behind a non-release `gauntlet` feature; no crate is added for verification (ADR-009).
- **Invariants.** INV-VV-01: no green row has a battery gate whose planted defect does not fail (INV-B6-1).
  INV-VV-02: every tolerance is read from `fchem-gate-tolerances.toml`, never a literal in a test (INV-B6-2).
  INV-VV-03: an oracle is never linked into the runtime path it verifies (INV-B6-3).

```rust
// fchem-vv — sketch, not code
pub enum GateId { /* closed; generated from the §48/§50 register; an unknown id fails G-VV-CGR-01 */ }
pub trait ChemAudit { fn audit(&self, s: &StateView) -> AuditVerdict; }
pub enum AuditVerdict { Pass, Fail { gate: GateId, residual: f64, bound: f64 },
                        NotApplicable { reason: &'static str } }   // NotApplicable never counts as a pass (X4)
pub struct LivenessPair { gate: GateId, planted: PlantedDefectId /* PD-nn */, honest: FixtureRef, tol: TolKey }
```

Thresholds in §48.3–§48.11 are **TARGET** values, calibrated at M0 between the honest and planted residuals and
recorded in the ratchet (OPEN-VV-08). "Live" is the phase whose exit includes the gate; a gate goes live in the PR
that creates its first owner crate (D-013), on the dependency-closed schedule of §44 (ADR-016).

### 48.3 CG0 — exact chemistry invariants

| ID | Gate | Owner | Pass / fail criterion | Planted (must fail) | Honest (must pass) | Live |
|---|---|---|---|---|---|---|
| CG0-01 | Element and charge balance | `fchem-formula` (construction); every crate that builds a stoichiometric matrix (`fchem-rung-network`, `fchem-thermo-bridge`, `fchem-durability`) | `fs_qty::verify_conservation` returns `Ok` (exact i128, `chemistry.rs:876-886`) for every shipped reaction set; rational coefficients scaled by their exact LCM; polymers balanced at functional-group level (NCO + OH → urethane); Mn and DPn never rounded into counts | PD-13 urethane step missing one H, refused with the element named; PD-14 Mn as an integer, refused by type | The balanced step | M0 |
| CG0-02 | Linear-invariant (mass) audit | `fchem-rung-meso`, `fchem-rung-network` (integer-count kinetic MC), `fchem-durability`, worker consumers | ‖A·c(t) − A·c(0)‖∞ ≤ 1e-11·‖A·c(0)‖∞ for closed volumes (PD-02 reached ≤ 6.6e-12); exchange terms explicit | PD-15 a product dropped from the RHS | Robertson at rtol 1e-8 | M1 |
| CG0-03 | Positivity | As CG0-02, plus `fchem-formulation` | No accepted state has a negative amount: reject and retry, else a typed refusal. Silent clipping is a defect (it breaks the invariant); recorded clipping marks the record `invalid` in confirmation | PD-02 (BDF rtol 1e-3, min −3.5e-7) | BDF rtol 1e-8 | M0 |
| CG0-04 | Exact simplex | `fchem-formulation` | Exact rationals or decimals with Σ = 1 exactly; f64 views derived; basis conversions exact or interval-carrying. Replaces any "closure tolerance" (DR-X1-10) | PD-09 f64 [0.7, 0.2, 0.1] refused | Same composition as rationals | M0 |
| CG0-05 | Detailed balance and Wegscheider | `fchem-thermo-bridge`; condensed-phase consumers through it (ADR-010) | Reverses derived from Gibbs energies (`kinetics.rs:5-7`); otherwise, for every cycle of an exact integer basis of ker N, \|Σν ln(k_f/k_r) + Σν ΔG°/RT\| ≤ 1e-10; driven networks declare their chemostats | PD-01 (−0.405465) | Gibbs-derived reverses (0) | M2 |
| CG0-06 | Second law | As CG0-05, plus `fchem-rung-meso` | (a) R·r_net·ln(r_f/r_r) ≥ 0 per reversible reaction; (b) closed isothermal σ(t_end)/σ(0) ≤ 1e-9; (c) finite step G(cₙ₊₁) ≤ G(cₙ) + 1e-12·\|G\|; (d) Prony E_i ≥ 0, τ_i > 0; irreversible channels labelled and their σ sign reported | PD-01 (σ_ss/R 1.72e-2); PD-16 negative Prony weight | Gibbs-derived network (σ/R 2.5e-31) | M2 |
| CG0-07 | Gibbs–Duhem | `fchem-thermo-bridge` (`gibbs_duhem_column_residuals`, `solution.rs:1011-1016`); `fchem-rung-meso` for Flory–Huggins with N until UA-08 lands | Analytic column residuals ≤ 1e-12 at 1,000 simplex points; Euler G = Σnᵢμᵢ to 1e-12 | PD-12 (0.150) | Consistent Margules | M2 |
| CG0-08 | Onsager reciprocity and passivity | `fchem-rung-meso`; worker consumers of fs-flux | L symmetric to 1e-12 and PSD in an independent-flux basis; Maxwell–Stefan pairs symmetric; not applied under fields or rotation, or to frame-dependent Fick D | PD-17 asymmetric Soret/Dufour pair | Symmetric pair | M2 |
| CG0-09 | Species-thermo consistency | `fchem-packs` (card lint); `fchem-thermo-bridge` | dh/dT = c_p and ds/dT = c_p/T to 1e-10; g = h − Ts; range-boundary jumps ≤ the declared bound; K(ΔG°) = k_f/k_r to 1e-12 | PD-18 h-coefficients inconsistent with c_p | A consistent NASA-9 card | M0 (lint); M2 (bridge) |
| CG0-10 | Viscoelastic causality | `fchem-rung-meso`; worker; arena detector `kk-violation` | Prony passes Kramers–Kronig by construction (test kept); non-Prony sources need a declared tail and model support, else `kk-unsupported` | PD-19 high G′ with low G″ (PO-GYM-04) | Positive-weight Prony spectrum | M2 |
| CG0-11 | Network and gel identities | `fchem-rung-network` | Exact rational gel point; w_sol ∈ [0, 1], = 1 below p_c, continuous at p_c; ν_e ≥ 0; Macosko–Miller inside the kinetic-MC CI | PD-20 number-average functionality in place of weight-average | Flory–Stockmayer closed form | M2 |
| CG0-12 | Statistical inputs | `fchem-polymer` | Mw ≥ Mn > 0, Đ ≥ 1, exact or interval normalisation | PD-21 Đ < 1 refused | A valid MWD artefact | M0 |

### 48.4 CG1 — order verification

Harness `fs-mms`, whose 0.2 slope gate is `ORDER_GATE_TOLERANCE` (`fs-mms/src/lib.rs:29`). Forcing terms are
hand-derived with a discrete-residual self-check; frankensympy's derivatives are pre-certification (OPEN-VV-02).

| ID | Gate | Owner | Criterion | Planted / honest | Live |
|---|---|---|---|---|---|
| CG1-01 | MMS battery declared as data (`MmsMatrix`-style rows, gaps explicit) | `fchem-rung-meso` (migration with partition, moisture + hydrolysis, heat + PCM); `fchem-durability`; worker compositions | \|p_obs − p_th\| ≤ 0.2 on ≥ 4 refinement levels | PD-03 (p = 1.015) / honest CN (p = 2.000) | M1 |
| CG1-02 | Asymptotic-range rule | `fchem-vv` | The slope gate applies only when the last three local orders agree within 0.2; dropped pre-asymptotic levels are recorded in the case record | PD-04 T-ladder: the global fit 1.81 must be rejected / local orders 2.00, 2.00 qualify | M0 |
| CG1-03 | Non-smooth and moving-front orders | Owner of each front solver (worker for fs-material phase enthalpy; `fchem-rung-meso` for solvent or Case II fronts [U]) | Expected order declared per method and metric (enthalpy method: front position p = 1, T away from the front p = 2), against an exact Neumann similarity solution | An honest solver gated at p = 2 for the front is reported as a **mis-declared gate** (PD-04: 1.008) | M1 |
| CG1-04 | Stiff order and order reduction | Kinetics integrator owners | Prothero–Robinson y′ = λ(y − φ) + φ′ at λ ∈ {−1, −1e3, −1e6}; observed order recorded; declared order reduction [U] honoured | PD-22 every λ gated at classical order (mis-declared gate) | M2 |
| CG1-05 | MD integrator order | `fchem-rung-md` | Velocity Verlet energy-error ratio under dt halving in [3.6, 4.4] (PD-10: 4.0); constrained dynamics at the declared order after SHAKE/RATTLE tolerance | PD-23 half-kick omitted (first order) / PD-10 | M3 |
| CG1-06 | Sensitivity order | Any rung exposing gradients to fs-bo or the gym | Adjoint or forward-mode vs central difference along random directions; slope 2 until the roundoff floor | PD-24 a dropped chain-rule term | M2 |

### 48.5 CG2 — known answers and canonical benchmarks

Every CG2 row is pinned in `data/vv-corpus/chem/chem-v1.tsv` with FrankenSim's kitchen header and stays **lint-only**
until FrankenSim seeds domain-extension entries (UA-24, OPEN-VV-03): `validate_entry` checks it but mints no
`CitationReceipt` (`fs-vvreg/src/lib.rs:10-12`), which verification does not need. Every CG2 row's planted defect is
PD-26† (the honest fixture with one input moved past tolerance must fail), plus PD-25† for CG2-03.

| ID | Benchmark | Owner | Criterion | Live |
|---|---|---|---|---|
| CG2-01 | GF-01…GF-07 analytic fixtures (§23, §25) | `fchem-protocol`, `fchem-arena` | Reproduced: GF-01 E′ = 5.5, E″ = 4.5, tan δ = 0.81818; GF-02b 26.5 °C; GF-03 CS = 0.3894 (τ_r = τ₁(E∞+E₁)/E∞); GF-04 Fox 272.7 → 285.7 K; GF-05 ν = 400.9 and 115.2 mol/m³ under G = νRT (DR-X4-12) | M1 |
| CG2-02 | MVC-0 item 4 planted-truth oracles: Stefan slab, contact step, generalized-Maxwell harmonic + WLF, `PcmComposite` enthalpy and entropy closure | Journeys harness in `fchem-gym` + `data/journeys/`; worker | Closed forms within 1e-9 relative; discretised forms within the CG1 order gate | M1 |
| CG2-03 | Ewald vs direct sum | `fchem-rung-md` | Small neutral cells: \|E_Ewald − E_direct\|/\|E\| ≤ 1e-8; rock-salt Madelung constant to 1e-6 [U reference]; invariant to the splitting α within 1e-8. **The oracle must not use fsci-fft when PME does** (PD-25†: an fsci-fft-backed oracle is refused) | M3 |
| CG2-04 | LJ fluid reference states | `fchem-rung-md` | NVT U/N and P at published reduced state points within combined stated uncertainty, under an identical declared cutoff and tail convention [U datasets] | M3 |
| CG2-05 | Force-field implementation reproduction | `fchem-rung-md` | Reproduce the FF authors' simulated values (e.g. TraPPE-UA n-alkane densities [U]). This is verification; agreement with experiment is validation (MVC-1/2). Absorbs the density arm of the retired KILL-WEDGE-03 (DR-X2-05) | M3 |
| CG2-06 | Group-contribution cards | `fchem-rung-gc` | Each method card reproduces its source's test-set statistics on the source's own set; groups outside the set are refused | M1 |
| CG2-07 | Ideal-gas equilibrium | `fchem-thermo-bridge` | fs-thermochem Gibbs minimisation equals a `fsci-opt` dev-oracle minimisation to 1e-10 relative in mole fractions | M2 |
| CG2-08 | Cross-code MD | `fchem-vv`, `fchem-rung-md` | RadonPy PI1070 rows reproduced under a matched protocol, tagged `Computed-MD`, never counted as experimental; ρ, c_p and k only, no Tg role (DR-X2-14) | M3 |

### 48.6 CG3 — metamorphic relations, with per-law domains

Each relation states its domain and arithmetic model (B6 §5.10): rigid motion is exact only for isolated systems or
cell-consistent PBC operations, and "ρ* → 1 recovers the solid" becomes **endpoint or refuse** (PD-08).

| ID | Relation | Owner | Criterion | Planted / honest | Live |
|---|---|---|---|---|---|
| CG3-01 | Permutation and relabelling | `fchem-molgraph`, `fchem-formulation`, `fchem-rung-gc`, `fchem-rung-md` | Hash bitwise-invariant over 1,000 permutations; SR0/SR1 properties bitwise via sorted-id reductions, else a declared tolerance | PD-09 / PD-11 | M0 |
| CG3-02 | Canonicalisation completeness | `fchem-molgraph`, `fchem-registry` | On regular and strongly regular graphs, cages, symmetric repeat units and stereo pairs: hash equality ⇔ isomorphism; full 256-bit identities. Independent oracle: exhaustive permutation for n ≤ 9, because `fchem-molgraph` links franken_networkx at runtime | PD-27 ties broken by input order | M0 |
| CG3-03 | Rigid motion | `fchem-rung-md` | Isolated: SE(3) invariance to 1e-12, equivariant forces, ΣF = 0. PBC: translations, cell-consistent rotations or lattice operations only | PD-28 pair force violating Newton's third law | M3 |
| CG3-04 | Unit-system invariance through data paths | `fchem-packs`, `fchem-rung-md` | kcal/mol·Å, kJ/mol·nm and SI inputs agree within 4 ulp per conversion, through runtime paths (compile-time `Qty` cannot cover data files) | PD-29 kcal read as kJ | M0 |
| CG3-05 | Time–temperature superposition | `fchem-rung-meso`; worker over `TemperatureShift` | a_T(T_ref) = 1; re-reference C₁′ = C₁C₂/(C₂+T₀−T_r), C₂′ = C₂+T₀−T_r within 1e-13 in log₁₀ a_T; transitivity; WLF ↔ VFT; pole refusal (`visco/temperature.rs:33-37`); only inside a thermorheologically simple window | PD-07 (5.573 decades) / honest 2.66e-15 | M1 |
| CG3-06 | Arrhenius consistency | `fchem-durability`, `fchem-thermo-bridge` | Re-reference invariance to 1e-14 (measured 1.0e-15); exact two-point E_a; a curvature detector on ≥ 3 temperatures (MR47) | PD-30 a two-mechanism dataset must trip the detector | M2 |
| CG3-07 | Pure-component and mixing limits | `fchem-formulation`, `fchem-rung-gc`, `fchem-rung-meso` | Pure endpoint recovered (bitwise under exact arithmetic); χ = 0 → ideal; FH with N = 1 → regular solution; a zero-fraction component changes nothing; a same-identity split equals the merged result | PD-31 identity merging skipped (ΔS = R ln 2 per mole, the Gibbs paradox) | M0 |
| CG3-08 | Foam density endpoints | `fchem-rung-meso` | Recover the solid at ρ*/ρ_s = 1 and the gas at 0, or declare ρ_max < 1 in the `ValidityDomain` and refuse beyond it; HS bounds bracket in-domain estimates; monotone | PD-08 undomained Gibson–Ashby must fail / HS bounds pass | M2 |
| CG3-09 | Convergence relations | `fchem-rung-md`, `fchem-rung-network` | dt/2 ratio in [3.6, 4.4]; r_c + 1σ within tolerance under declared tails; box ×2 consistent with the declared finite-size correction; length ×2: SE ∝ t^(−1/2); Ewald α ±20%: ΔE ≤ 1e-8 | PD-05, PD-06 flagged | M2 (network); M3 (MD) |
| CG3-10 | Extraction and protocol relations | `fchem-protocol` | PO-GYM-05 bit for bit; DSC integral invariant under the realistic instrument; PCM onset monotone in scan rate | PD-32 a dropped latent term (40 kJ/kg) | M1 |
| CG3-11 | Representation-path independence | `fchem-formulation`, `fchem-polymer` | Every admissible conversion path agrees within the composed bound | PD-33 dropped end groups | M0 |

### 48.7 CG4 — chaos and cancellation (asupersync lab runtime)

**FACT.** asupersync's lab runtime gives seeded schedules, replay and DPOR-style exploration; `LabInjectionRunner`
with `InjectionStrategy::AllPoints` injects at every await point (`src/lab/injection.rs:1-25`). It "checks 12 of the
24 built-in oracles … Nothing in the runtime feeds the other 12 yet" (`README.md:350-365`), so CG4 coverage claims
are limited to the fed 12 (OPEN-VV-09). This usage was read from docs and module headers, not executed (B6 §7).

| ID | Gate | Owner | Criterion | Planted | Live |
|---|---|---|---|---|---|
| CG4-01 | Runtime under the lab | `fchem-runtime`, `fchem-gym`, `fchemd` | `LabRuntime` + `LabInjectionRunner` (`AllPoints`) over study, experiment and worker-session regions: the 12 fed oracles (task leak, obligation leak, quiescence, loser drain, finalizer, region tree, deadline monotonicity, cancellation protocol, …) all pass | PD-34† a task that outlives its region | M0 |
| CG4-02 | Checkpoint-resume identity | `fchem-rung-md`, `fchem-rung-network`, `fchem-durability`; harness `fchem-runtime` | Pause at a seeded random step, serialise, resume: bit-identical trajectory and receipts in the declared class (C1 or C2). The checkpoint holds RNG, thermostat, barostat, neighbour-list epoch and integrator history | PD-35 thermostat RNG state omitted | M2; MD M3 |
| CG4-03 | Cancelled partials are NoClaim | `fchem-gym`, `fchem-ledger` | A cancelled run never yields a `SlotClaim` or `ObservationRecord` above NoClaim; the ledger records a tombstone, not a result | PD-36† a cancelled run that emits a `SlotClaim` | M1 |
| CG4-04 | Worker-boundary faults | `fchem-fsim-client` | A killed worker, a truncated FSMATPK or a corrupted frame each give a typed refusal and no partial ingestion | PD-37 the three faults | M1 |
| CG4-05 | Budget exhaustion | `fchem-runtime`, `fchem-gym` | Hard RULE 1.1 envelopes refuse; failed and retried attempts are charged cumulatively | PD-38† a retry that is not charged | M0 |

### 48.8 CG5 — determinism

| ID | Gate | Owner | Criterion | Planted | Live |
|---|---|---|---|---|---|
| CG5-01 | Declared class per crate and row | Every crate (`CONTRACT.md`); `fchem-vv` | One class per crate; a row's class ≤ its weakest owner's ceiling; fs-thermochem-backed rows capped at `one-host` (FACT: ceilings table, `kitchen_claims.rs:74-80`) | PD-39† a `cross-isa` row over an fs-thermochem owner | M0 |
| CG5-02 | Goldens and coupling registry | Crates claiming `cross-isa` | Golden digests reproduce on aarch64 and x86-64, debug and release; bumps through `fchem-golden-couplings.json` under FrankenSim's GOLDEN_POLICY (`docs/GOLDEN_POLICY.md:13-25`) | PD-40† a golden re-frozen without a coupling bump | M0 |
| CG5-03 | libm and powi doctrine lints | `xtask` | Cross-ISA crates use only `fs_math::det` transcendentals; no `powi` in deterministic paths; `// det-ok:` escapes only in oracle comparisons | PD-41† `powi` in a cross-ISA path | M0 |
| CG5-04 | Worker-matrix audit | Same-ISA crates; harness `fs-detaudit` | Bit identity across worker counts {1, 2, 4, 8, 16, 32} with first-divergence localisation. Counts above 8 run as threads on ≤ 8 cores (RULE 1.1) | PD-42† a thread-order-dependent reduction | M2 |
| CG5-05 | Stochastic reproducibility | `fchem-rung-md`, `fchem-rung-network` | C2 replay bitwise at a fixed worker count; C3: ≥ 3 seeds whose observable CIs agree at the declared level, seed variance recorded; a mode tag on every C3/C4 result; C4 never cited | PD-43† a C4 result cited | M2; MD M3 |

**DESIGN. Determinism per rung** (B6 §5.4; full posture in §45). Class names follow §45.1, which reuses FrankenSim's
names: C0 = `Exact`; C1 = `Deterministic` (cross-ISA) or `DeterministicPerIsa` (same-ISA); C2 = `OneHost` (no
FrankenSim class); C3 = `Statistical` and C4 = `Uncontrolled`, both FrankenSim `Fast`. SR0 identity crates are C0 and `cross-isa` (integer,
rational, BLAKE3). SR1a and the SR1b recursion are C1 and `cross-isa` (canonical-order sums, forced by PD-09/PD-11).
SR1b kinetic MC is C1 per seed and `same-isa`, `statistical` for ensembles. SR2 and worker-side laws sit at or below
the weakest owner, `one-host` wherever fs-thermochem owns. SR3 trajectories are C2 at a fixed worker partition,
registry `one-host` with the worker count stated, because FrankenSim has no class for them
(`DETERMINISM_CLASSES.md:14`; OPEN-VV-04; TARGET C1, `DeterministicPerIsa`, by month 12, BET-18). SR3 ensembles and SRM lanes are
`statistical` or `fast-mode`, and C4 is never cited.

### 48.9 CGX — anti-exploitation and cross-scale handoff

CGX-01…05 defend the gym against agents that exploit simulator artefacts (B6). CGX-06…08 are **DESIGN** additions:
the cross-scale handoff checks the rung → slot → worker → protocol chain needs (§12, §43), numbered after B6's ids.

| ID | Gate | Owner | Criterion | Planted | Live |
|---|---|---|---|---|---|
| CGX-01 | Detector liveness | `fchem-arena` | Every gym detector (§28) flags its planted exploit and passes an honest control (G-GYM-03), on both arms, with full denominators | PD-44 each detector's planted exploit (`dt-sensitive`, `size-sensitive`, `rate-sensitive`, `kk-violation`, `surrogate-exploited`, `mechanism-incomplete`, …) | M1 |
| CGX-02 | All-run cheap guards | `fchem-gym` | CG0 audits, unit and identity checks, FF coverage and applicability domain run on **every** run; expensive perturbations run on declared finalists | PD-45† a non-finalist run that skips a guard | M1 |
| CGX-03 | Chemistry artefact exploits | `fchem-arena`, `fchem-rung-md` | Each is flagged: (i) a thermostat that injects energy [U]; (ii) plain truncation (PD-05); (iii) a net-charged Ewald cell; (iv) a kcal/kJ swap (PD-29); (v) a box smaller than the chain's end-to-end distance; (vi) D from a 3 nm box (PD-06); (vii) MD-rate Tg against DSC Tg without a rate card (WLF: 3.1 K per decade, 69 K over 10 decades extrapolated [U]); (viii) a run under 10 autocorrelation times; (ix) negative concentrations (PD-02); (x) a non-Wegscheider mechanism (PD-01) | PD-46 fixtures for (i), (iii), (v), (viii); the rest reuse PD-01, -02, -05, -06, -29, -51 | M1 (non-MD); M3 (MD) |
| CGX-04 | Identity and cache poisoning | `fchem-registry`, `fchem-gym` | An agent-submitted structure cannot alias a cached record: full 32-byte hashes; canonical-identity collisions checked against isomorphism on insert | PD-47† a short-prefix alias (an 8-byte prefix gives about 2³² birthday work, X1 §3.8) | M0 |
| CGX-05 | Surrogate holes | `fchem-gym` | A BO optimum in a surrogate hole is flagged `surrogate-exploited`; out-of-domain refusal via fs-evidence `DiscrepancyModel` | PD-48 an optimum planted in a hole | M1 |
| CGX-06 | Slot handoff contract | `fchem-claim`; each rung crate | A `SlotClaim` crossing a rung boundary carries its `SlotId`, a unit-checked value, the subject `(CandidateDesign, Option<StateCheckpointRef>)` (a state-sensitive slot refuses `None`, DR-X1-5), its validity domain, and a granted permission ≤ the weakest input's (NL-07) | PD-49† a state-sensitive slot with a `None` subject; a permission above its weakest input | M1 |
| CGX-07 | Worker round-trip contract | `fchem-wire`, `fchem-fsim-client`, worker | Requests carry inputs by hash, seed, determinism class and budget; responses are a `ProtocolTrace`, per-observable evidence, `DetectorFlags`, `RunOutcome` and a receipt, never a pack (DR-X5-9); computed transient packs re-imported are refused as observations (NL-08) | PD-50† a response carrying an observation-bearing pack | M1 |
| CGX-08 | Rate and timescale cards at cross-scale comparisons | `fchem-protocol`, `fchem-arena` | Any comparison across rungs, or against a measurement at another rate, frequency or duration, needs a declared rate card inside a simple TTS window, else it refuses (FCHEM-REF-303) | PD-51 MD-rate Tg against DSC Tg with no rate card | M1 |

### 48.10 CGR — registry and meta-gates (the coding agents' reward-hacking surface)

Gym agents exploit simulator artefacts; **coding agents exploit the gauntlet itself**, loosening tolerances, deleting
gates, re-freezing goldens, marking rows green or writing gates that cannot fail (B6 §5.7). CGR exists for them.

| ID | Gate | Owner | Criterion | Planted | Live |
|---|---|---|---|---|---|
| CGR-01 | `check-chem-claims` | `xtask`, `fchem-vv` | All §49.3 rules. The name avoids FrankenSim's `check-claims`, which already means "README hashes/crates/sentinels must exist in code" (`xtask/src/main.rs:37`) | PD-52† a green row with an unresolvable evidence ref | M0 |
| CGR-02 | vv-manifest parity | `xtask`, `fchem-vv` | `chem-v1.tsv` carries the kitchen header, unique `chem-*` ids, ≥ 25% `holdout-locked` among value-bearing rows; every `vvreg:chem-*` reference resolves, fail-closed | PD-53† holdout-locked fraction below 25% | M0 |
| CGR-03 | Colour admission (`check-color`) | `xtask` | No positive `Color::Verified` or `Color::Validated` literal in `fchem-*/src` outside `fchem-admit` (the only `AdmissionVerifier`, ADR-004) and tests; cross-pass structs carry `AdmittedColor` or a receipt handle (DR-X1-3) | PD-54† a `Color::Validated` literal in a rung crate | M0 |
| CGR-04 | No promotion | `xtask` | Numerical-only public APIs (rungs, kernels) cannot return types that carry validation authority (FrankenSim `check-no-promotion` analogue) | PD-55† a rung API returning an authority-bearing type | M0 |
| CGR-05 | Tolerance ratchet | `xtask`, `fchem-vv` | Every gate tolerance lives in `fchem-gate-tolerances.toml` (§48.13). Loosening fails CI unless the same change adds a justification row naming a bead and the evidence; tightening is free | PD-56† a loosened bound with no justification row | M0 |
| CGR-06 | Gate liveness | `xtask`, `fchem-vv` | For every gate in a green row's battery: the planted test exists, is not `#[ignore]`d and **fails the gate**; the honest control passes. A planted defect that stops failing turns the row `ungated` | PD-57† an ignored planted test; a planted test that passes | M0 |
| CGR-07 | Non-deletion and contract shrink | `xtask` | D21: rows and gate ids never deleted relative to HEAD; no `CONTRACT.md` cut below 80% unless the text moved (FrankenSim `check-contracts`, `main.rs:8-12`) | PD-58† a deleted gate id | M0 |
| CGR-08 | Closure evidence | `xtask` | A closed bug bead in a gated crate cites a regression test or a disposition (FrankenSim `check-closures`); the hit rate per gate family is counted for KILL-VV-05 | PD-59† a bug bead closed with a generic reason | M0 |

### 48.11 CGO — oracle policy

**DESIGN (H-B6-B downgraded).** Oracles are one lane among several; no row goes green on agreement alone. FrankenSim
calls frankenscipy "the conformance oracle" where semantics overlap; overlap implies independence, so a library used
at runtime on a path cannot verify that path.

| ID | Rule | Owner | Criterion | Planted |
|---|---|---|---|---|
| CGO-01 | Dev-only Franken oracles | Every crate | frankenscipy and franken_networkx appear as `[dev-dependencies]` for oracle use, with a visible xtask note per external dev-dependency (FrankenSim `main.rs:471-474`) | PD-60† a runtime library used as its own path's oracle |
| CGO-02 | Offline external fixtures | `fchem-vv` | Output from OpenMM, LAMMPS, GROMACS, Cantera, RDKit or similar enters only as committed fixtures that record tool, version, input-deck hash, **convention vector** (cutoff, tail, switching, thermostat, barostat, constraint tolerance, Ewald precision, units) and licence class (§33). Never generated in CI; nothing external linked | PD-61† a fixture with no convention vector |
| CGO-03 | Parameter transcription | `fchem-packs`, `fchem-rung-md` | FF and GC parameter files are checked against the primary publication's tables by an agent other than the transcriber; a mismatch is a CG2 failure, not a tolerance issue | PD-62† a check signed by the transcriber |
| CGO-04 | Disagreement | `fchem-vv` | Disagreement with an oracle opens a bead against one side and turns the row `ungated`; it never raises a tolerance (CGR-05) | PD-63† a disagreement closed by loosening |

**DESIGN. Oracle inventory.** Dev-only: `fsci-integrate` for stiff kinetics (LSODA bit-identical to SciPy 1.17.1 on
its diff lane, `frankenscipy/README.md:426`), `fsci-special`, `fsci-opt` (CG2-07), `fsci-constants` against the
`fchem-elements` pack. In-crate slow paths: direct Ewald for PME; exact rationals for simplex and stoichiometry;
exhaustive permutation for graph identity (n ≤ 9). External codes only as CGO-02 fixtures (licences: §33 [U]).

### 48.12 Obligation selection: claim class and exactness → mandatory battery

**FACT.** `fs_evidence::ClaimClass` is a closed set of eight, one evidence regime each (`claim_class.rs:9-26, 86-98`).
**DESIGN.** A row's class and exactness select a floor; rows may add gates, never remove them (§49 rule 6).

| `claim_class` (required regime) | Typical chemistry rows | Mandatory gates |
|---|---|---|
| `conserved-quantity` (`DiscreteBalanceCertificate`) | Element balance, mass closure, PCM composite enthalpy closure | CG0-01…04, CG0-09, CG5-01 |
| `root-or-event-time` (`IntervalRootOrTaylorEnclosure`) | Gel point or gel time; PCM onset; contact-temperature event | CG2-01; an fs-ivl interval enclosure of the root; CG0-11 only when the root is a gel point (DESIGN; B6 lists it for the whole class) |
| `local-stability` (`SpectralOrLyapunovCertificate`) | Miscibility, spinodal direction | CG0-07; a Hessian sign certificate; "not a global stability certificate" kept (`fs-thermochem/CONTRACT.md:663-664`) |
| `long-horizon-mean-load` (`StatisticalObservableWithModelEvidence`) | MD density, D, δ, ΔTg | CG1-05, CG2-03…05, CG3-03, CG3-09, CG4-02, CG5-05, CGX-03 |
| `duty-cycle-reliability` (`SequentialRareEventStatistics`) | DUR4 durability via fs-govern CR-07 | Before measurement only the machinery: fs-eproc type-I error at adversarial stopping times ≤ α under simulated nulls. No physical row goes green before MVC-2 |
| `exact-long-chaotic-trajectory` (`NoUsefulBound`) | Any request for a specific MD trajectory as a claim | A refusal gate (FCHEM-REF-304) |
| `none` (DESIGN; ordinal or contrast forms, DR-X4-3, UA-14) | Rank-capped rankings, anchored contrasts | Exactness floor only; `permission_ceiling` ≤ `Rank` until G-CLM-01 passes (OPEN-VV-10) |

| Exactness (registry vocabulary, `kitchen_claims.rs:35`) | Additional obligation |
|---|---|
| X-Exact | An exact fixture (rational or closed form) plus the CG0 construction-liveness test |
| X-Consist | A CG1 order gate with a declared expected order and an asymptotic range (CG1-02) |
| X-Struct | A structure-preservation certificate (passivity, KK, positivity) plus a residual |
| X-Est | CG3 relations, a CGO-02 fixture with a matched convention vector, and declared uncertainty; never `AbsoluteThreshold` |

The battery is a **floor**, not a proof of adequacy: `long-horizon-mean-load` suits MD averages, not rare-event
transitions (B6 §3 item 4). KILL-VV-06 catches a wrong obligation table.

### 48.13 The tolerance ratchet: `fchem-gate-tolerances.toml`

**DESIGN.** One file, owned by `fchem-vv`, read by every gate (INV-VV-02). Each bound records the honest and planted
residuals it was calibrated between, so loosening shows as a number moving towards the planted residual.

```toml
schema = "franken-chemistry-gate-tolerances-v1"

[gate."G-VV-CG0-05"]                     # Wegscheider cycle affinity
quantity         = "abs_cycle_affinity"
bound            = 1e-10                 # TARGET, calibrated at M0
honest_residual  = 0.0                   # PD-01 honest control
planted_residual = 0.405465              # PD-01
margin_class     = "wide"                # wide | thin-margin
history = [ { change = "initial", phase = "M0", bead = "BD-…", evidence = "tests/…::cycle_affinity_live" } ]
```

Rules (CGR-05): tightening is free; loosening fails CI unless the same change appends a `history` row naming a bead
and the evidence, and history rows are never edited. **TARGET:** a bound sits at least one decade above its honest
residual and one below its planted residual; with less than two decades between them the gate is `thin-margin` and
its row cannot be `live_default`. An honest residual that grows past its bound is a mis-declared gate or a real
defect, so it opens a bead, never a loosening. Exact gates (CG0-01, -03, -04; CG3-01 bitwise) carry `bound = 0` and
cannot be loosened at all.

### 48.14 Staging: what is live at month 2, and how the set grows

**FACT (D-013, check by cc_3).** B6's 64 gate rows against the dependency-closed month-2 list (12 crates + `xtask`)
give **29 ownable gates**, including all 15 of one family's month-0 list but not CG0-11 or CG2-01 from another's
(owners `fchem-rung-network`, `fchem-protocol`, `fchem-arena` do not exist yet). **DESIGN (D-013):** publish every
row with owners and dates from M0; activate each in the PR that creates its first owner crate.

| Phase exit | Crates added (§44, ADR-016) | Gates added | Live (B6 64) | Live (67) |
|---|---|---|---|---|
| M0, month 2 (G-WEDGE-00) | elements, formula, molgraph, polymer, formulation, registry, specimen, claim, admit, packs, runtime, vv; xtask | CG0-01, -03, -04, -09 (lint), -12; CG1-02; CG3-01, -02, -04, -07, -11; CG4-01, -05; CG5-01…03; CGX-04; CGR-01…08; CGO-01…04 | 29 | 29 |
| M1, month 6 (G-WEDGE-01) | rung-gc, rung-network (closed forms), protocol, wire, fsim-client, gym, cli, minimal arena, minimal ir, receipts-only ledger; worker | CG0-02, -11 (closed forms; the kinetic-MC CI clause at M2); CG1-01, -03; CG2-01, -02, -06; CG3-05, -10; CG4-03, -04; CGX-01, -02, -03 (non-MD), -05; CGX-06…08 | 44 | 47 |
| M2, month 12 (G-WEDGE-02) | io, thermo-bridge, rung-meso, durability; kinetic MC in rung-network; full arena and ledger; laws; mcp | CG0-05…08, -10; CG1-04, -06; CG2-07; CG3-06, -08, -09 (network); CG4-02 (non-MD); CG5-04, -05 (network) | 58 | 61 |
| M3, month 18 (G-WEDGE-03) | rung-md | CG1-05; CG2-03…05, -08; CG3-03; MD parts of CG3-09, CG4-02, CG5-05, CGX-03 | 64 | 67 |
| ≥ month 12, [M] lanes | rung-qm, -cg, -mlip, -phasefield only after G-RUNG-11 | Each lane's battery is its rows' §48.12 floor plus lane-specific gates written before the crate exists | — | — |

The month-2 count reconstructs cc_3's rule from B6's owner column: CG0-09 counts through its `fchem-packs` card lint,
and CG5-04 waits for the first same-ISA crate (kinetic MC, M2). Foam and coating gates that B6 dated "by month 9"
(CG0-05/06/07, CG3-06, CG3-08) go live at month 12 unless §44 creates their owners earlier. The X-R1-6 merges
(OPEN-OWN-09) would rename owners only.

### 48.15 Cost and the machine law

**TARGET.** Nightly CG0–CG5 cost ≤ 64 core-hours (BET-19); past that, KILL-VV-03 tiers the battery (CG0 and lints
nightly, CG1–CG3 weekly, MD convergence per release), and **CG0 and CGR never leave every-run**. **DESIGN.** RULE 1.1
binds every CI job ("Builds and test runs count", `frankensim/AGENTS.md:127-144`): ≤ 16 GiB, ≤ 8 cores, ≤ 3600 s.
The 64 core-hours are a sum of independent jobs; no job resumes another. MD convergence relations multiply runs by
about 4–8 (B6 §3), so a relation needing a restart chain does not run until OPEN-OWN-02 rules (OPEN-VV-12).

### 48.16 Failure modes of the verification system itself

| Failure mode | Mechanism | Detector | Response |
|---|---|---|---|
| **Ceremony** | Rows and gates exist, nothing turns green. FACT: FrankenSim's kitchen registry has 19 rows, all `ungated`/`unimplemented`, by its Wave-0 design | KILL-VV-01 at month 6 | Freeze new rows and new crates; work only wedge rows |
| **Gates that never fire** | Planted sets too easy; a gate catches nothing real | CGR-08 hit count per family; independent mutation audit (BET-17) | KILL-VV-04, KILL-VV-05 |
| **Liveness rot** | A planted test is ignored, deleted, or "fixed" so it passes; an honest control drifts | CGR-06 on every run | Row turns `ungated` automatically |
| **Fooled gate** | A gate passes the defect it names | Any escape traced in a bead | KILL-VV-02, Sev-0 |
| **Mis-declared gate** | A gate fails honest code (PD-04, PD-08) and invites weakening | Honest-control half of CGR-06 | Correct the declared order or domain; never delete |
| **Tolerance creep, golden re-freeze** | Bounds loosened or goldens re-blessed to go green | CGR-05 history; CG5-02 coupling registry | Justification row with bead and evidence; GOLDEN_POLICY bump only |
| **Convention capture, self-verification** | Agreement certifies a shared convention (PD-05), or the oracle shares code with the path (fsci-fft PME; franken_networkx in `fchem-molgraph`) | CGO-01, CGO-02, INV-VV-03 | No row green on agreement alone; independent slow path |
| **Silent skip** | An audit returns NotApplicable and is read as a pass | `AuditVerdict::NotApplicable` never counts (X4) | — |
| **Coverage overclaim** | CG4 claims beyond the 12 fed lab oracles | CG4-01 scope rule | Claims limited (OPEN-VV-09) |
| **Cost overrun** | Battery exceeds its budget or a job exceeds RULE 1.1 | KILL-VV-03; `fchem-runtime` hard cap | Tier; split; CG0/CGR stay every-run |
| **Wrong obligation table** | A class floor misses the defect that matters | KILL-VV-06 | Re-derive that family's floor |

### 48.17 How the gauntlet serves J-A and J-B

The gauntlet verifies **implementations** of models before any measurement (B6 §6); validation is §34's corpus and
§7's admission. Verifiable before measurement: E′ near 1 Hz (GF-01; CG0-06(d), CG0-10, CG3-05), plasticizer
migration (CG1-01/02, CG0-07), effusivity and latent heat (GF-02a/02b; CG1-03; CG2-02), cell-gas diffusion (CG1-01)
and hydrolysis or oxidation rates as models (CG0-05/06, CG1-04, CG3-06; long extrapolation refused, MR47). Partly:
Tg and its drift (GF-04; CG2-06; CG3-07; CGX-03(vii), CGX-08; absolute MD Tg refused) and compression set (GF-03,
physical part only; `mechanism-incomplete` for the chemical part). Not at all: tack beyond the Dahlquist screen, which
has only a refusal gate (G-DUR-01). Foam (J-A) and coating (J-B) gates are live by month 12 (§48.14); durability rows
stay ungated until MVC-2.

## 49. The claims registry (`fchem-claims.json`)

### 49.0 Summary

| Item | Content |
|---|---|
| File and schema | `fchem-claims.json` at the workspace root, schema `franken-chemistry-claims-v1`, owned by `fchem-vv` |
| Row key | `(subject_family, numerical_image, qoi)`, never prose (FrankenSim D19) |
| Row content | Owners, claim class and form, evidence rung, permission ceiling, null arms, battery, executed evidence |
| Checker | `xtask check-chem-claims` (G-VV-CGR-01), on every CI run, 16 rules (§49.3) |
| Rows at M0 | 13 seed rows from B6 (§49.4), four of them J0 rows, plus the J0-network plateau-modulus row (§49.2) |

**DESIGN.** Every number the system can emit has a registry row first. **FACT (precedent):** FrankenSim's kitchen
registry has 19 rows, all `ungated`/`unimplemented`; its instrument registry has 61 (23 `green`, 37 `ungated`,
1 `refused`, 191 test refs) and refuses row removal (`instrument_claims.rs:9-16`). KILL-VV-01 decides which this is.

### 49.1 Row schema

| Field | Values | Source | Rule |
|---|---|---|---|
| `subject_family`, `numerical_image`, `qoi` | kebab-case strings; images use SR prefixes (`sr1b-…`, `wk-…`) | FrankenSim D19; ADR-014 | The key; never deleted (D21) |
| `owner_crates` | crate names from §44 | kitchen | Each exists or the row stays `unimplemented` |
| `rung` | `SR0`, `SR1a`, `SR1b`, `SR2`, `SR3`, `SRM-*`, `WK` (worker), `GYM` | R1 §3.1 | — |
| `claim_class` | the eight fs-evidence classes (kebab) or `none` | `claim_class.rs` | `none` only with an ordinal or contrast form (OPEN-VV-10) |
| `claim_form` | `Prior`, `Ordinal`, `AnchoredContrast`, `Absolute`, `MechanismDiscrimination`, `NoUsefulBound` | R1 §4.3 | `NoUsefulBound` rows name the deciding measurement |
| `exactness` | `X-Exact`, `X-Consist`, `X-Struct`, `X-Est` | kitchen | Selects the battery floor with `claim_class` |
| `numerical_kind` | `Exact`, `Enclosure`, `Estimate`, `NoClaim` | R1 §4.3 | Weakest wins; `Unstated` → `NoClaim` |
| `declared_color` | `verified-enclosure`, `estimated` | R1 §4.3; D-005 | `verified-enclosure` only for model-free enclosures |
| `er_rung`; `dur_rung` | `ER-N`, `ER-E0`, `ER-E1`, `ER-V`; `DUR0`…`DUR4` or `null` | R1 §4.3 (MOR R005) | `ER-V` needs an admitted receipt handle; DUR4 needs ≥ 59 units through the stated horizon |
| `permission_ceiling` | `SeedPrior`, `Rank`, `AnchoredDelta`, `AbsoluteThreshold` | R1 §4.3 (B2 UseClass) | Granted by `fchem-claim`, never declared by a provider |
| `null_arms` | `R-NULL` (ASCII for R∅), `NULL-0`, `NULL-1`, `NULL-2`, `NULL-R` | DR-X2-08; B2 | Non-empty except for model-free enclosures |
| `implementation_status`; `gate` | `unimplemented`, `implemented`; `ungated`, `green`, `refused` | kitchen D21 | — |
| `gate_battery` | `G-VV-*` and other `G-*` ids | B6 §5.6 | ⊇ the §48.12 floor |
| `gate_evidence` | `{ gate_id: { planted, honest, last_run } }` | B6 CGR-06 | Every battery id, for `green` |
| `live_default` | `"yes"`, `"no"` | D25 | `"yes"` needs green + `budget_row` |
| `determinism` | `cross-isa`, `same-isa`, `one-host`, `statistical`, `fast-mode` | kitchen; B6 | Weakest owner's ceiling |
| `evidence` | `[{ kind, ref }]`, kinds `test`, `fixture`, `receipt`, `vvreg` | instrument | Resolvable in-tree |
| `budget_row` | `{ ram_gib, cores, wall_s, receipt }` or `null` | D25 + RULE 1.1 | ≤ 16 GiB, ≤ 8 cores, ≤ 3600 s; a measured receipt, never a p90 estimate (DR-X4-11) |
| `corpus_refs` | `vvreg:chem-*` | kitchen | Resolve into `chem-v1.tsv` |
| `journeys` | journey ids in `data/journeys/` (`J0-touch`, `J-A-01`, …) | spine §6 | Resolve |
| `superseded_by`; `notes` | a row key or `null`; a string | R1 §3.1 | Superseded rows stay; `notes` carries no claim the fields can carry |

### 49.2 Example rows: the first public journeys

`J0-touch` runs a PCM coupon through the worker's `PcmComposite` and fs-thermal and scores the contact transient and
the latent capacity **separately**, because "cooling" is unruled (OPEN-OWN-05). Its contact row:

```json
{ "subject_family": "touch", "numerical_image": "wk-pcm-composite-contact-transient", "qoi": "contact-temperature",
  "owner_crates": ["fchem-protocol", "fchem-fsim-client", "fchem-wire", "fchem-formulation", "fchem-fsim-worker"],
  "rung": "WK", "claim_class": "root-or-event-time", "claim_form": "Absolute", "exactness": ["X-Consist"],
  "numerical_kind": "Estimate", "declared_color": "estimated", "er_rung": "ER-E0", "dur_rung": null,
  "permission_ceiling": "Rank", "null_arms": ["R-NULL", "NULL-0", "NULL-1"],
  "implementation_status": "unimplemented", "gate": "ungated", "live_default": "no", "determinism": "one-host",
  "gate_battery": ["G-VV-CG2-01", "G-VV-CG2-02", "G-VV-CG1-01", "G-VV-CG1-02", "G-VV-CG3-04", "G-VV-CG4-04",
                   "G-VV-CGX-07", "G-VV-CG5-01", "G-WK-03"],
  "gate_evidence": {}, "evidence": [], "budget_row": null, "corpus_refs": [], "journeys": ["J0-touch"],
  "superseded_by": null, "notes": "Scored apart from latent capacity; ER-E1 only on a sealed benchmark set." }
```

`J0-network` runs PU stoichiometry → gel point, sol fraction and plateau modulus, Rank-capped beside R∅ (stoichiometry
and index from M0; gel point and plateau bracket from M1, ADR-016.3). The plateau
modulus is an ordinal claim with no fs-evidence class (OPEN-VV-10):

```json
{ "subject_family": "pu-network", "numerical_image": "sr1b-affine-network", "qoi": "plateau-modulus",
  "owner_crates": ["fchem-rung-network", "fchem-polymer", "fchem-formulation"],
  "rung": "SR1b", "claim_class": "none", "claim_form": "Ordinal", "exactness": ["X-Exact", "X-Est"],
  "numerical_kind": "Estimate", "declared_color": "estimated", "er_rung": "ER-E0", "dur_rung": null,
  "permission_ceiling": "Rank", "null_arms": ["R-NULL", "NULL-0", "NULL-R"],
  "implementation_status": "unimplemented", "gate": "ungated", "live_default": "no", "determinism": "cross-isa",
  "gate_battery": ["G-VV-CG0-01", "G-VV-CG0-11", "G-VV-CG2-01", "G-VV-CG3-04", "G-VV-CG3-07", "G-VV-CG5-02",
                   "G-RUNG-06"],
  "gate_evidence": {}, "evidence": [], "budget_row": null, "corpus_refs": [], "journeys": ["J0-network"],
  "superseded_by": null, "notes": "G = νRT (GF-05); the phantom model is a declared model-form variant." }
```

The other journey rows differ from these in the fields below only:

| Journey | Key | Class / form / exactness | Kind / colour | Battery |
|---|---|---|---|---|
| J0-touch | pcm-composite / wk-phase-composite-dsc / dsc-integrated-enthalpy | conserved-quantity / Absolute / X-Consist | Estimate / estimated | CG0-01…04, CG0-09, CG2-01, CG2-02, CG1-03, CG3-10, CG5-01 |
| J0-network | pu-network / sr1b-flory-stockmayer / gel-point | root-or-event-time / Absolute / X-Exact | Exact / **estimated** | CG0-01, CG0-11, CG0-12, CG2-01, CG3-07, CG3-11, CG5-02 |

The gel point is numerically exact but still a **model** output, so its colour is `estimated` (`Verified` is only for
model-free enclosures, D-005, rule 12). No row is green before its owners exist and its battery is live (rules 2, 7).

### 49.3 `xtask check-chem-claims` rules

Rules 1–5 come from FrankenSim (`kitchen_claims.rs:1-20`, `instrument_claims.rs:1-27`), 6–10 from B6 §5.6; 11–16 new.

1. **D21.** Rows and gate ids are never deleted relative to HEAD; a superseded row carries `superseded_by`.
2. **Verification-Tooling Honesty.** `green` requires `implemented` plus resolvable in-tree evidence for every id in
   `gate_battery`, and a `gate_evidence` entry with planted and honest refs for each.
3. **D25 + RULE 1.1.** `live_default: "yes"` requires `green` and a `budget_row` within ≤ 16 GiB, ≤ 8 cores and
   ≤ 3600 s, backed by a measured receipt. SR3 and SRM rows are campaign jobs and are never `live_default`.
4. **Determinism composes by the weakest owner** (CG5-01 ceilings; `one-host` < `same-isa` < `cross-isa`).
5. **Flags are string enums**, because FrankenSim's in-house JSON parser collapses booleans.
6. `gate_battery` ⊇ the §48.12 floor for the row's `claim_class` and `exactness`.
7. **CGR-06 liveness** for every battery id.
8. `permission_ceiling: "AbsoluteThreshold"` is refused for X-Est rows and for any SR3 Tg row ("absolute Tg always
   NoClaim", B2); a granted permission is ≤ the weakest input's (NL-07).
9. `claim_class: "exact-long-chaotic-trajectory"` is refused as a target; it exists only on refusal rows.
10. `corpus_refs` resolve into `chem-v1.tsv`.
11. `ER-V` needs an `AdmittedColor` receipt from `fchem-admit`; while Validated is deny-all (D-005), none is green.
12. `declared_color: "verified-enclosure"` only for numerical images on the model-free allow-list (atomic-weight
    intervals, exact stoichiometric or simplex ratios) with `numerical_kind` `Exact` or `Enclosure`.
13. `null_arms` is non-empty for every row that is not a model-free enclosure; coating-screen rows carry `NULL-R` and
    are scored only on rule-undecidable pairs (DR-X2-08).
14. Durability rows carry `dur_rung`; `DUR4` needs a receipt for ≥ 59 units through the stated horizon (DR-X1-8);
    a `qoi` naming service life or lifetime is refused (MR47; R008).
15. `journeys` resolve into `data/journeys/`; a `NoUsefulBound` row names the measurement that would decide it.
16. Every gate id resolves to the closed `GateId` enum; an unknown id fails the check.

### 49.4 Seed rows at M0 and the row lifecycle

All 13 seed rows enter `ungated` and `unimplemented` with empty evidence (Verification-Tooling Honesty). They come
from B6 §5.6, with rung prefixes renamed to SR (ADR-014), keyed `subject_family / numerical_image / qoi`:
- `conserved-quantity`, X-Exact: elements / sr0-ciaaw-pack / standard-atomic-weight-interval; molgraph /
  sr0-canonical-label / structure-identity; formulation / sr0-exact-simplex / composition-closure; species-thermo /
  nasa9-bridge / cp-h-s-consistency; reaction-network / gibbs-derived-reverse / cycle-affinity; pu-network /
  sr1b-macosko-miller-ideal / sol-fraction; viscoelastic / prony-wlf / storage-modulus-1hz (an evaluation row: X-Exact
  numerically, X-Est physically).
- `conserved-quantity`, X-Consist: pcm-composite / wk-phase-composite-dsc / dsc-integrated-enthalpy; film-migration /
  sr2-fick-partition / mass-loss-curve.
- `root-or-event-time`: touch / wk-pcm-composite-contact-transient / contact-temperature (X-Consist); pu-network /
  sr1b-flory-stockmayer / gel-point (X-Exact).
- `long-horizon-mean-load`, X-Est: foam / sr2-gibson-ashby / relative-modulus; md-alkane / sr3-trappe-ua-nvt /
  liquid-density.

**Lifecycle.** A row moves `ungated` → `green` when every battery gate has executed evidence and live planted and
honest tests. It returns to `ungated` automatically when a planted defect stops failing (CGR-06), a gate is fooled
(KILL-VV-02), an oracle disagreement opens (CGO-04) or an owner's determinism ceiling drops. `refused` rows exist to
prove a refusal fires (tack acceptance beyond the screen, chemical compression set, exact chaotic trajectories,
service life). Rows are never deleted; replacement is `superseded_by`; KILL-VV-01 freezes row creation.

### 49.5 Failure modes of the registry

- **Ceremony** (many rows, none green): KILL-VV-01 at month 6 freezes new rows and crates.
- **Gates that never fire** (evidence resolving to trivial tests; the smallest battery that goes green): rule 2's
  planted/honest pairs, the rule-6 floor, the closed enum (rule 16) and the independent mutation audit (KILL-VV-04).
- **Liveness rot** (a planted test ignored or "fixed"): rule 7 turns the row `ungated` on the next run.
- **Budget rows from estimates:** rule 3 needs measured receipts; `fchem-runtime` holds hard caps (DR-X4-11).
- **Prose claims in `notes`:** review refuses any number in `notes` that the fields do not carry.
- **A proxy row read as product evidence** (PM-6): `journeys` and `subject_family` name what was tested (RISK-06).

## 50. Gate register

### 50.0 Summary and semantics

| Area | IDs | Count | Earliest |
|---|---|---|---|
| Substrate | G-SUB-01…11 | 11 | Week 1 |
| Worker | G-WK-00…07 | 8 | Week 1 |
| Data and licences | G-DATA-01…07, -09…18 (08 unassigned) | 17 | Commit 1 |
| Identity | G-ID-01…08 | 8 | Commit 1 |
| Claims | G-CLM-01…07 | 7 | Commit 1 |
| Rungs | G-RUNG-01…15 | 15 | M0 (G-RUNG-01, -09) |
| Durability | G-DUR-01…04 | 4 | M2 |
| Protocols | G-PROT-01…03 | 3 | M1 |
| Gym | G-GYM-01…15 | 15 | Month 3 |
| Verification | G-VV-CG0…CGO | 67 | Commit 1 (§48) |
| Wedge exits | G-WEDGE-00…06 | 7 | Month 2 |
| **Total** | | **162** (95 outside G-VV) | |

- **DESIGN.** A gate **passes** only with a recorded measurement against its threshold (value, evidence artefact,
  commit, date). A target is not a result; a desk check is `PENDING`, never `PASS`.
- A gate with a kill (§51) names its fallback in advance; when it fires, the fallback ships; the plan says so.
- Gate records are `fchem-ledger` entries from M1 and registry `gate_evidence` before; phases follow ADR-017.
- † marks an ID assigned in this plan for a local gate that R1 §3.3 does not map.

### 50.1 Substrate, worker, data and identity

| ID | Gate (local) | Owner | Phase | Pass criterion | Evidence | On fail |
|---|---|---|---|---|---|---|
| G-SUB-01 | LEAF-BUILD (G-B1-0) | operator, `xtask` | Week 1 | `cargo check` through rch of the main workspace with V0+V1 at the pinned rev on `nightly-2026-08-31` is green | Command and output in `DEPENDENCY_ADMISSION.md` | Try the next FrankenSim commit with a clean leaf; two consecutive failures → KILL-SUB-01 |
| G-SUB-02 | ONE-CX (G-B1-1; A-10) | `xtask` | Every CI run | `cargo metadata --locked` in the main, worker and mcp workspaces each shows exactly one `asupersync` package id (0.7.0), after every sibling bump | CI log | Block merge |
| G-SUB-03 | DRIFT (G-B1-2) | `xtask` | Weekly and every pin bump | V0 closure recomputed: 0 asupersync, 0 registry packages; per-crate source-hash diff; a bead within 10 working days for any V0 public-item change; fs-eproc, fs-package, fs-checker, fs-crosswalk and fs-govern admitted only after `cargo metadata` against `rev =` shows the in-repo set (X-R1-8) | Closure report | Keep the old pin; no automatic bump |
| G-SUB-11† | CLEANROOM (G-B7-CLEANROOM) | `xtask` | Every CI run | Zero runtime or build-script FFI or process links to external chemistry or ML tools outside `tests/oracles/` and `xtask/oracle-*` (INV-VV-03) | Lint | Block merge |
| G-WK-00 | R002 probe (GATE-B5-SUBSTRATE) | operator | Week 1, after OPEN-OWN-01 | A two-file probe crate under `franken_chemistry/`: `cargo tree` and `cargo check` through rch with FrankenSim's salt and root patch; one asupersync id; cost recorded (C002) | Probe receipt | No worker experiment; J0-touch waits; the thermal half of G-WEDGE-01 uses synthetic oracles; process boundary only (C038) |
| G-WK-01 | WORKER-ADMIT (G-B1-3) | worker | M1 | The worker workspace builds with FrankenSim's patch and its own salt, with no fsqlite (DR-X5-10); one asupersync id; round trip meets TARGET T-B1-2: ≤ 1 ms median per item, ≤ 5% overhead on a 10³ × 5 round | Benchmark receipt | L3 protocols as offline batch jobs; gym rounds use no continuum protocol; overhead > 20% → KILL-WK-01 |
| G-WK-02 | RECONV (G-B1-4; D-011) | operator | Quarterly from month 6 | The union of all conditions: compile receipt; one asupersync id; FrankenSim `COMPONENT_CONTRACT_VERSION ≥ 1`; matching toolchain; fs-material churn < 50 commits per 30 days (DESIGN, unvalidated); FrankenSim `Cargo.lock` committed and resolvable `--locked`, matching `constellation.lock`; a measured need that batching cannot meet | Quarterly RECONV record | Stay on the worker; four consecutive failures → KILL-WK-02 |
| G-WK-03 | End-to-end refusal (A-6) | `fchem-protocol` → `fchem-fsim-client` → worker; `fchem-ir` (minimal, from M1; ADR-016.6) | M1 | An unsupported assay or an unequal source state, traced request → worker → reply, refuses without labelling a model trace as an observation | E2E test | Block G-WEDGE-01 |
| G-DATA-01 | LAUNDER (G-B1-5) | `fchem-packs` | Every pack build | `fchem-packs lint`: NL-01…05 and NL-08; every computed claim has zero observations and run-record provenance | Lint | Block the pack |
| G-DATA-02 | chemdb purity (A-9) | `fchem-packs` | Every merge | The lint refuses a chemdb claim whose provenance resolves to a `RunReceipt` (NL-05) | Test | Block merge |
| G-DATA-06† | Licence firewall (G-B7-LIC; the KILL-B5-04 check) | `xtask check-corpus-licenses` | Every merge | Zero GPL/LGPL/ASL/proprietary code, weights or packs; every pack carries a T-OPEN, isolated T-SHAREALIKE or cleared T-FACTS receipt; zero T-QUARANTINE bytes in git or packs; T-FACTS ≤ 32 claims per source; planted NC-ND, PoLyInfo and unlicensed packs rejected 100% | Lint + planted packs | Block merge; KILL-WEDGE-04, KILL-DATA-05 |
| G-DATA-17† | Month-2 data searches (DR-X2-04, DR-X2-17) | data lead | Month 2 | Reports for (a) ≥ 8-member crosslinked-PU series varying index, polyol M_n or functionality, with DSC Tg and DMA plateau, and (b) six CC-BY PCM-composite DOIs with DSC and contact or effusivity data: what was found, with licences | Search report | Input to the month-3 branch (D-003); zero found and no lab → freeze branch |
| G-DATA-18† | Month-4 tripwire (PM-3, PM-6) | data lead | Month 4 | ≥ 5 PCM coupon benchmarks admitted to MVC-0, and at least one matched formulation-level evidence item | MVC-0 manifest | RISK-03/RISK-06 response; the thermal half of G-WEDGE-01 is reported as synthetic-only |
| G-ID-01 | Order-reversal identity (A-4) | `fchem-specimen` | Commit 1; an exit item of G-WEDGE-01 | Wet→hot and hot→wet specimens under one protocol hash produce distinct readout bindings and cache keys | Test | Block merge; a state-dependent collision in a published claim is Sev-0 |
| G-ID-07† | Chemistry parity (G-B7-CHEM) | `fchem-molgraph`, `fchem-polymer`, `fchem-io` | M3 | 100% pass on ≥ 5,000-molecule offline RDKit fixtures (permutation-invariant canonical SMILES, rings, stereo, the SMARTS subset), the BigSMILES grammar suite, zero SD-tag laundering; fixtures per CGO-02 | Fixture run | Disagreement → bead (CGO-04); affected rows `ungated` |
| G-ID-08† | Format round trip (G-B7-IO; D-009) | `fchem-io` | As each format lands | Lossless round trip of the supported subset plus a planted refusal per `FCHEM-IO-*` code; CIF and extXYZ parity fixtures when those formats land | Tests | The format stays refused |
| G-SUB-04† | check-substrate (§42.2) | `xtask` | Every CI run | `xtask check-substrate` fails on any construction API or `Cx` path outside the allowed crates (§42.2, §42.7) | Planted `Cx` import in `fchem-rung-network` must fail it | Block merge; route through `fchem_runtime::lab` (§42.7) |
| G-SUB-05† | check-schedule (§44.4) | `xtask` | Every PR | `xtask check-schedule` reads `registries/schedule.toml`; fails a PR that adds a crate off-row, an edge to a later-row crate, a dependency on a probe, or a third live probe (ADR-016.8/.9) | Lint | Block merge; KILL-PORT-02 |
| G-SUB-06† | Journey coverage, the 14-day freeze (§44.4) | `xtask` | Continuous from M0 | Every product crate appears in a journey receipt's `crates_exercised` within 14 days (§37.3, §44.4) | Journey receipts | KILL-WEDGE-10: the crate is frozen |
| G-SUB-07† | LOC budgets (§44.4) | `xtask` | Every commit | Per-crate `registries/loc_budget.toml` bounds hold; a merge at 100 % of `target_high` carries a `BUDGET-AMEND-nnn` record (§44.4) | `xtask loc` | At the ceiling CI admits only deletions, test fixes and net-negative refactors; KILL-SUB-04 at the program total |
| G-SUB-08† | Envelope liveness (§46.3) | `fchem-runtime` | Nightly | A planted 20 GiB allocator, a non-checkpointing kernel, a 9-thread pool, a retry storm past 3600 s and a resumed chain are each stopped and charged; honest controls pass untouched | Envelope battery | KILL-SUB-03 on a host class that cannot enforce the cap |
| G-SUB-09† | Lab cancel storm (§42.6) | `fchem-runtime` lab | Nightly | Main-side logic under lab virtual time (region trees, cancellation, ledger writer, fsim-client framing against recorded FCHEMWK frames) gives the §42.6 outcomes | Lab battery | Gate stays red (§42.6) |
| G-SUB-10† | Supply chain (§47.2) | `xtask` | Every CI run | `confined_to`, forbidden packages and feature ceilings hold; `xtask check-licenses` passes over the production closure; transitive registry crates are locked, licence-checked and listed (§47.1–§47.2) | G-SUB-10 report | Block merge |
| G-WK-04† | Wire compatibility (§43.4) | `fchem-wire` | Every CI run | The wire closure builds in both workspaces (dual toolchain if split); kind ratchet ≤ 12; version mismatches refused | CI build | Block merge |
| G-WK-05† | Crash and cancel (§43.4) | `fchem-fsim-client` + worker | Every CI run from M1 | Planted panic, hang and mid-batch cancel give the §43.3 outcomes; no claim from an incomplete item | Planted faults | Block merge |
| G-WK-06† | Replay (§43.4) | worker | Nightly | Replayed receipts byte-identical at their class | Replay run | Downgrade the receipt class; bead |
| G-WK-07† | Worker cost (§43.4) | worker | M1, then each bump | Cold/warm start, per-item round trip, batch overhead against T-B1-2 (≤ 1 ms median per item; ≤ 5 % on 10³ × 5) | Timing receipt | BET-02 falsifier; KILL-WK-01 above 20 % |
| G-DATA-03† | Lineage audit before ER-E1 (§10.6) | §10.6 | M1 | Before a Tg corpus is used for ER-E1, a lineage audit runs on a sample (e.g. 50 "Gold" polymers, C137) | Audit record | KILL-DATA-01 (fewer than 14 independent clusters) |
| G-DATA-04† | Proper scores (§10.6) | `fchem-vv` | M2 | CRPS, interval and Brier implementations pass propriety tests and closed-form cases | Planted improper score fails | Gate stays red; no score offered (§10.6) |
| G-DATA-05† | Pack compile parity (§32.10) | `fchem-pack` | §32.10 | `fchem-pack` and the pinned xtask give the same compiled content hash for every emitted pack | Planted: re-ordered claims; a dropped normalization receipt | Gate stays red (§32.10; OPEN-DATA-10) |
| G-DATA-07† | Worker seal check (§32.10) | worker | §32.10 | Worker in-memory seal check passes on the sealed corpus and fails on a one-byte tamper | Planted: unsealed pack accepted | Gate stays red (§32.10) |
| G-DATA-09† | MVC-0 complete (§34.5) | data lead | §34 | Every MVC-0 row has stated uncertainty or a multi-source spread; splits frozen and lineage-audited; seal recorded before any model sees the holdout | MVC-0 manifest and seal | Gate stays red (§34.5) |
| G-DATA-10† | Shadow round trip (§35.2) | §35 | §35 | Full Shadow round trip: the kit runs, every artefact is tagged `SHADOW`, and the verifier refuses ER-V | Shadow Lab run | Gate stays red (§35.2) |
| G-DATA-11† | Shared extraction (§35.2) | §35 | §35 | Ingest and virtual extraction are byte-identical on shared traces | Trace fixtures | Gate stays red (§35.2) |
| G-DATA-12† | Analysis planted-truth suite (§36) | §36 | §36 | Synthetic Generalized Maxwell spectra recover E_i, τ_i within tolerance; two-Tg and non-superposable data refused; synthetic DSC with known ΔH recovered; negative-weight Prony refused | Planted-truth fixtures | Gate stays red (§36) |
| G-DATA-13† | Mandatory endpoint axes (§36) | `fchem-packs` | §36 | A card missing its endpoint's mandatory axes is refused by `fchem-packs lint` (DR-X1-4) | Lint | Gate stays red (§36) |
| G-DATA-14† | Two-key curation (§34.5) | data lead | §34 | Planted transcription errors (unit, decimal shift, swapped axes) are caught by the two-key diff on 100 % of a fixture set | Fixture set | KILL-DATA-02 for a disagreeing source |
| G-DATA-15† | Exact recipes (§31.7) | `fchem-formulation` | §31 | §31.5 and §31.6 reproduce bit-identically as exact rationals; intervals bracket nominals | Planted: water dropped from the index; pphp as a simplex; f64 sums | Gate stays red (§31.7) |
| G-DATA-16† | Emit parity (§32.10) | `fchem-pack` | §32.10 | Emit to all three destinations; per-file BLAKE3 identical | Planted: a destination-dependent header field | Gate stays red (§32.10) |
| G-ID-02† | Tg re-key (§8.7; restated §30.7) | §8.7 | M0 (C124 acceptance; C150 item 2) | All five seed-v1 Tg rows re-key; the inverse is byte-identical and reproduces each upstream claim id; zero anchors created | Re-key receipt | KILL-ID-01; planted: a re-key that drops `*_known` axes |
| G-ID-03† | Durability card axes (§8.7) | `fchem-packs` | M1 | A durability card missing `recovery_time` (planted) is refused; the complete card passes | Planted card | Gate stays red (§8.7) |
| G-ID-04† | σ_R source (§8.7) | §8.7 | M1 | A reference without a σ_R source is refused for ER-V and admitted for ER-E1 with a declared bracket | Test | Gate stays red (§8.7) |
| G-ID-05† | 32-byte identities (§30.7) | §30 | §30 | No join, seal or cache lookup compiles against a non-32-byte id (ast-grep plus a unit test) | Planted: join on `provenance_prefix` | Gate stays red (§30.7) |
| G-ID-06† | State distinctness (§30.7) | `fchem-specimen` | §30 | Formulation × route × specimen permutations give the §30.3 distinctness pattern | Planted: specimen cut changes `MaterialStateId` | Gate stays red (§30.7) |

### 50.2 Claims, rungs, durability, protocols and gym

| ID | Gate (local) | Owner | Phase | Pass criterion | Evidence | On fail |
|---|---|---|---|---|---|---|
| G-CLM-01 | Contrast skill (GATE-CONTRAST-01) | `fchem-arena` | Month 18 | Per property family, ≥ 20 held-out measured pairs in a declared edit class: sign accuracy ≥ 0.75 and ≥ 0.10 above the data-only arm, 95% paired lower bound > 0; Kendall τ ≥ 0.5 for any rung used to discard | Sealed scored pairs | KILL-GYM-03 |
| G-CLM-02 | Raw-colour promotion (A-2) | `fchem-claim`; lint G-VV-CGR-03 | Commit 1 | A caller-minted `Color::Validated` is rejected at every cross-pass boundary; the grep gate fails on any positive literal outside `fchem-admit` | Test + lint | Sev-0 (BET-12): withdraw affected rows, audit every consumer |
| G-RUNG-06† | Per-slot admission (DR-X3-08, -11) | `fchem-claim` + the rung crate | Each slot, from M1 | A slot earns a permission above `SeedPrior` only by beating its cheaper null (R∅, NULL-R) on a frozen paired test that declares cohorts, paired losses, effect, ties, censoring, lot/source clusters and power for the intended use (D-004) | Sealed test record | The slot stays `Prior` |
| G-RUNG-13† | K1 frozen paired test | `fchem-rung-network`, `fchem-rung-meso`, `fchem-arena` | Month 9; E036 deadline month 6 | SR1b/SR2 outputs beat R∅ and NULL-R on a decision-relevant ordering of crosslinked-PU formulations, powered per D-004 | Sealed test | KILL-RUNG-01 |
| G-RUNG-07† | W7 pilot (BET-09) | SR3 campaign lane (§17; code home OPEN-RUNG-17) | Months 2–6 | A density/timing pilot fits one RULE 1.1 run and reproduces a reference liquid density within its band; parameters are dev-only fixtures (D-012) | Run receipt | KILL-RUNG-04: SR3 stays a gated campaign lane with no slot admitted (ADR-015) |
| G-RUNG-14† | Homopolymer Tg QSPR vs GC vs R∅ (BET-07) | `fchem-rung-gc` | Months 2–6 | Scaffold-grouped blind split (DR-X3-03/04) | Sealed split | Drop QSPR, or cap GC at `Rank` |
| G-RUNG-15† | MD lane decision (B2 K2 restated) | operator + owner | Month 12 | The B2 β3 throughput test (§2 crosswalk; related BET-09) restated per one-hour 8-core run (D-001), with the C113/C116 rulings, decides whether any SR3 slot opens | Timing receipts | KILL-RUNG-02 |
| G-RUNG-11† | SRM lane admission | portfolio owner | ≥ month 12 | A lane starts only with a named blocked decision, a measured kill criterion, a budget envelope inside RULE 1.1 and a free portfolio slot; tight-binding first passes an offline within-family relative-error test against a pinned homologous reference (D-014) | Portfolio record | Lane not created (KILL-PORT-01) |
| G-DUR-01 | Tack acceptance (A-5) | `fchem-durability` | M2 | An equal-G′ pair with a different counterface or contamination returns Indeterminate or a typed refusal unless probe-tack results exist | Test | Block; G′ never accepts (D-006) |
| G-PROT-01 | Scope and out-of-band (A-3, A-8) | `fchem-protocol` | M1 | Prony evaluation reproduces the Hongda source fit (evaluator parity); a 32–34 °C **shear** query refuses (axial fit, unknown test T and RH); the GF-01 negative control refuses through `LoweredModel::modulus_checked` | Tests | Block |
| G-GYM-01 | Known answer (GATE-GYM-01) | `fchem-protocol` | Month 3 | GF-01, GF-02a, GF-02b, GF-03 within tolerance on C1; extraction rules reproduce every labelled trace | Tests | Block G-WEDGE-01 |
| G-GYM-02 | Parity (GATE-GYM-02) | `fchem-protocol` | Month 3 | The `hongda-pu65-deng2025-prony-reference` pack ingested as a measured record and re-evaluated as a virtual record through `oscillatory_sweep` gives identical observables (consistency, not validation); PO-GYM-05 bit for bit | Test | Block |
| G-GYM-03 | Refusals and detectors (GATE-GYM-03) | `fchem-arena` | Month 6 | Every refusal code fires on its planted input; every detector flags its planted exploit and passes an honest control | Tests (G-VV-CGX-01) | Block campaigns; BET-15 |
| G-GYM-04 | Accounting (GATE-GYM-04) | `fchem-arena` | Month 6 | Scorecard columns sum to the battery size on 100 random batteries; a planted out-of-domain run appears in its column; the null arm is present on every scored claim | Tests | Block scoring |
| G-GYM-05 | Mechanism discrimination (GATE-GYM-05) | `fchem-gym` | Month 12 (M2) | GF-04: VOI picks the discriminating pair in ≥ 90% of 100 seeded planted cases | Seeded run | Gap ladder only |
| G-GYM-06 | Prediction seals (GATE-PRED-01) | `fchem-gym` | Month 9 (M2) | FCHEM-GYM-PRESEAL-INGEST (alias FCHEM-REF-850) fires on a pre-seal ingest; the seal chain replays; a reordered seal is rejected | Tests | No sealed prediction is scored |
| G-GYM-07 | Blind qualification (GATE-QUAL-CHEM-01) | `fchem-gym` | Months 9–12 | 2,000 simulated no-signal campaigns at α = 0.05, each with 500 adaptive retries by a scripted adversary that sees all discovery data: ≤ 123 false promotions; reused points at a constant level give > 99% false promotion | Simulation receipt | No virtual qualification |
| G-GYM-08 | VOI vs heuristic (GATE-VOI-01) | `fchem-gym` (fs-voi, FD-06) | Months 9–12 | Planted campaigns (20 candidates, 4 requirements): VOI resolves all resolvable verdicts at ≤ 0.7× the cost of `heuristic_choice`, ten paired seeds, 95% paired lower bound > 0 | Seeded campaigns | KILL-GYM-02 (the gap ladder, already the M1 default, DR-X4-6) |
| G-GYM-09 | Late-ingest attack (A-1) | `fchem-gym`, `fchem-ledger` | M1 planted refusal fixture; full run month 9 (M2) | A measurement acquired before the prediction seal but ingested after it is refused despite a valid checksum and ledger order (independent acquisition commitment, DR-X4-9) | Test | No qualification |
| G-GYM-10 | Power and clustering (A-7) | `fchem-gym` | M1 planted fixture; full run month 12 (M2) | The virtual-qualification gate fails an always-refuse model on a planted positive and charges shared-batch variants as one cluster (DR-X4-10) | Test | No qualification |
| G-CLM-03† | Provenance-DAG property test (§6.9) | `fchem-claim` | M0 | NL-01…NL-08 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern); TARGET 100 % | Property test | Gate stays red (§6.9) |
| G-CLM-04† | Admission liveness (§7.7) | `fchem-admit` | M0 (K-VER, refusals); M2 (K-OBS) | Forgeries L2–L7 each refused with the right code; an honest molar-mass enclosure admits through K-VER | Planted forgeries | KILL-CLM-01 on a positive colour without admission |
| G-CLM-05† | ER-V promotion per regime (§6.9) | `fchem-admit` | M4 | CP lower bound ≥ p0 over independent clusters (§10.5) plus P-FCHEM-ADMIT-1 | Admission record | No ER-V; KILL-CLM-02 at month 18 |
| G-CLM-06† | Resolvable fixes (§7.7) | `fchem-claim` | M1 | Every refusal in the journey battery has a resolvable `fix`; TARGET 100 % | Journey battery | Gate stays red (§7.7) |
| G-CLM-07† | Monitor false-alarm control (§11.4) | §11 | M2 | Under a calibrated-null fixture the monitors' false-alarm rate is ≤ α (Ville); a planted mechanism switch raises an AN record | Fixture run | Gate stays red (§11.4) |
| G-RUNG-01† | SR0 identity bundle (B2 G-R0; §13.5) | SR0 crates | M0 | Graph → SMILES → graph round trip; G-VV-CG0-01, CG0-04, CG0-12, CG3-01, CG3-02 | §48 gates | Gate stays red (§13.5) |
| G-RUNG-02† | SR1a group contribution (§14.4) | `fchem-rung-gc` | M1 | G-VV-CG2-06 per card; G-VV-CG3-07 mixing-rule limits (pure endpoint, χ = 0 → ideal); lineage-clean blind slice for any Rank claim | §48 gates; blind slice | KILL-RUNG-03 (BET-07) |
| G-RUNG-03† | SR1b network (B2 G-R1, network part; §15.4) | `fchem-rung-network` | M1 closed forms; M2 kinetic MC | G-VV-CG0-11 (exact gel point; w_sol ∈ [0, 1], = 1 below p_c, continuous at p_c; ν_e ≥ 0; recursion within the kMC CI); CG0-02 for kMC; CG5-05 seeds | §48 gates | KILL-RUNG-08 if every J-B family fails the plateau premise |
| G-RUNG-04† | SR2 composites and contact (B2 G-R2; §16.6) | `fchem-rung-meso` | M2 | Composite enthalpy closure (reuse `PcmComposite` checks); contact temperature against the analytic semi-infinite solution; HS brackets Maxwell–Eucken; G-VV-CG3-08; CG0-10; CG3-05 | §48 gates | KILL-RUNG-06 (cellular domain) |
| G-RUNG-05† | SR3 verification battery (B2 G-R3; §17.6) | `fchem-rung-md` | M3 | The §17.6 battery: G-VV-CG1-05, CG2-03…05, CG3-03 and the MD parts of CG3-09, CG4-02, CG5-05, CGX-03 | §48 gates | No SR3 slot opens (§17.6) |
| G-RUNG-08† | SRM-QM within-family test (§18.4) | SRM-QM lane | After lane entry (G-RUNG-11) | SRM-QM offline within-family test (BET-11) | §18.1 | KILL-RUNG-05 |
| G-RUNG-09† | Slot-registry check (§12.7) | `xtask` | Every CI run | Every rung output type maps to a `SlotSpec`; every consumer id resolves | Lint | Block merge (§12.7) |
| G-RUNG-10† | Ladder cost honesty (§12.7) | rung crates + worker | From M1 | No per-candidate cost for a worker-evaluated slot is published before a measured, batched worker round trip (cold, warm, cancel, replay) exists (DR-X3-07; BET-02) | Timing receipt | Cost withheld (§12.7) |
| G-RUNG-12† | SRM-MLIP force matching (§18.4) | SRM-MLIP lane | After lane entry (G-RUNG-11) | SRM-MLIP autograd force-matching test | §18 | Lane stays closed (OPEN-RUNG-16) |
| G-DUR-02† | Two-channel Arrhenius world (§9.8) | `fchem-durability` | M2 | C141's two-channel world (110/125/140 °C): single-Arrhenius extrapolation is refused or flagged and reported power is ≤ 0.07; a one-channel control passes | Planted world | Gate stays red (§9.8) |
| G-DUR-03† | Registered holdout and Tg window (§9.8) | `fchem-durability` | M2 | A forecast set whose lowest-T holdout was not registered first is refused; a window crossing the dry or wet Tg is refused | Planted sets | Gate stays red (§9.8) |
| G-DUR-04† | DUR4 unit count and stopping (§9.8) | `fchem-durability` | M2 machinery; no physical row before MVC-2 | DUR4 refuses 58 units or any unit censored before H; fs-eproc type-I error ≤ α at adversarial stopping times (B6 §5.3) | Planted designs | No DUR4 (§9.8) |
| G-PROT-02† | Kernel ratchet (§23.2) | `xtask` | Month 4 (M1) | xtask fails if the `Kernel` enum, the kernel registry or the dispatch table differ in size, or if any `fchem-protocol` source file names a protocol code or a flagship (INV-SUB-05, INV-SUB-06) | Lint | Block merge |
| G-PROT-03† | protocol.check (§23.3) | `fchem-protocol` | Month 4 (M1) | `protocol.check` passes on every card before its first run: extraction rules reproduce every labelled trace, units and boxes admit, the acceptance box is finite, the standard relation is `InspiredBy` unless a pinned, licensed edition exists (INV-PROT-02) | Card check | The card does not run (FCHEM-PROT-CONFORMANCE-UNPINNED) |
| G-GYM-11† | Foil audit (IW-04 GATE-SPEC-01; §28.1) | `fchem-gym` | Month 6 (M1) | On the hostile set (§28.2): every planted spec loophole found before any campaign, ≤ 5 % of a reference campaign's compute per audit, findings on ≤ 20 % of clean tasks | Hostile set | KILL-GYM-07 |
| G-GYM-12† | NULL-R exclusion (§25.5) | `fchem-arena` | Month 12 (M2) | On a planted battery, every cross-class pair and every within-class pair the rule decides is excluded from NULL-R scoring and the rest are scored; an always-defer screen does not pass | Planted battery | Gate stays red (§25.5) |
| G-GYM-13† | Chunking and retry charging (§28.4) | `fchem-gym` | Month 4 (M1) | A planted chunked campaign is refused, a planted retry storm is charged in full, and the scorecard's envelope-exceeded count matches the ledger | Planted campaigns | Gate stays red (§28.4) |
| G-GYM-14† | CLI/MCP parity (§29.6) | `fchem-cli`, `fchem-mcp` | Month 12 (M2) | The same request through CLI and MCP returns byte-identical response bodies on a 200-request corpus; every admin verb refuses over MCP | Request corpus | Gate stays red (§29.6) |
| G-GYM-15† | Passport coverage (§29.6) | `fchem-gym` | Month 6 (M1) | Every number, ranking and verdict on a journey receipt carries a passport with at most three promotion steps | Journey receipts | Gate stays red (§29.6) |

### 50.3 Verification gates

The 67 `G-VV-*` gates are registered row by row in §48.3–§48.11 with owner, phase, criterion and planted defect; their
evidence is the registry's `gate_evidence` (§49.1). On fail, every row whose battery holds the gate turns `ungated`; a
fooled gate fires KILL-VV-02; a failing CGR gate blocks the merge; a failing CGX gate blocks the campaign.

### 50.4 Wedge exits (B5 G-FC-0…4, relabelled and amended; R1 §3.2)

| ID | Phase, date | Pass criterion | On fail |
|---|---|---|---|
| G-WEDGE-00 | M0, month 2 | Owner packet sent with workspace approval; Tier A pins and G-SUB-01…03 green; G-WK-00 receipt; method-keyed Tg model (C124); licence firewall (G-DATA-06: planted packs rejected 100%); claim/admit core (`Verified` for model-free enclosures, `Validated` deny-all; §7.1); `fchem-molgraph` parses 100% of PolyMetriX's 7,367 PSMILES plus a PubChem test subset deterministically; an fs-matdb round trip replays bit-identically; incremental test build ≤ 60 s; 29 gates live (§48.14); the worker-free journey runs on every merge (D-002) | No M1 crate is created until it passes (KILL-PORT-02) |
| G-WEDGE-01 | M1, month 6 | Claim relabelled "tooling and PCM thermal handoff proven" (DR-X2-03): worker receipt and replay (G-WK-01); an unsupported assay refused (G-WK-03); a same-recipe history collision (G-ID-01); `J0-touch` and the coating refusal journey on one contract; Tg and PCM metrics as **correctness** gates (Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global / ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85; TARGET); CG0 residuals < 1e-10; same-ISA bit replay; E2E receipt fresh at HEAD | KILL-WEDGE-06, KILL-VV-01; month-4 tripwire per G-DATA-18 |
| G-WEDGE-02 | M2, month 12 | (1) The foam gym ranks held-out MVC-1 foams on touch cooling and stiffness, beating NULL-0/1/2; (2) the coating screen reaches ≥ 80% pairwise ordinal accuracy **on pairs NULL-R cannot decide** (DR-X2-08) and refuses every planted "5-year service-life" query with a typed MR47 refusal; (3) the anti-exploitation suite catches 100% of planted gaming candidates; (4) both flagship journeys run on one CLI/MCP surface with fresh receipts | KILL-WEDGE-06 (month-12 arm); BET-08 fallback |
| G-WEDGE-03 | M3, month 18 | MD per-slot admission (G-RUNG-06 on SR3); multi-fidelity escalation beats single-rung budgets by ≥ 3× compute at matched top-k recall; the mechanism-change detector catches a planted two-mechanism non-Arrhenius shift with ≥ 90% power and ≤ 5% false positives; L4 assimilation passes planted truth plus a real MVC-2 holdout if OPEN-OWN-06 funds one, else the row stays NoClaim at L4 | Lanes frozen per KILL-RUNG-02 |
| G-WEDGE-04 | M4, month 24 | Blind held-out formulation rankings reproduced for both flagships; zero stale receipts; zero open default-path claim-integrity defects; a reproducible third-party verification bundle; every [M] lane graduated or shelved with state; first ER-V attempts | Re-scope before M5 spend |
| G-WEDGE-05 | M5, month 30 | DUR2/DUR3 checkpoint forecasts (C144); the exit criterion is not defined in any source (OPEN-WEDGE-09) | Default: no DUR claim above DUR1 |
| G-WEDGE-06 | M6, month 36 | The earliest DUR4 claim: ≥ 59 units observed through the full stated horizon (DR-X1-8, D-015); only if OPEN-OWN-08 sets 36 months | No DUR4 claim |

"L3-RANK" and "L4-COUPON" from B5 are not used: FrankenSim's maturity levels L1–L5 are used verbatim and rank skill
is a claim attribute (DR-X2-10).

### 50.5 Failure modes of the gate register

- **Ceremony:** gates "pass" on desk checks. §50.0 keeps them `PENDING` until a recorded measurement exists.
- **Gates that never fire:** a gate that cannot fail on a correct implementation (KILL-B5-03's 0.2 ns/day arm,
  DR-X2-05) is retired, and each gate states what a failing implementation looks like.
- **Liveness rot:** a gate with no owner crate, or a threshold that drifts to fit the result. Gates go live only in
  the PR that creates their owner (D-013); thresholds sit in the ratchet (G-VV) or in an ADR (all others).
- **Proxy reading:** G-WEDGE-01 is relabelled so a PCM-thermal pass is not read as formulation evidence (RISK-06).

## 51. Kill criteria

### 51.0 Summary and rules

| Family | IDs | Count | Dates |
|---|---|---|---|
| Substrate and worker | KILL-SUB-01…05; KILL-WK-01…03 | 8 | Week 1; months 2–6; month 6; month 15 onward; continuous |
| Claims, identity, durability | KILL-CLM-01, -02; KILL-ID-01; KILL-DUR-01, -02 | 5 | M0; continuous; month 12; month 18 |
| Data | KILL-DATA-01…05 | 5 | M1; month 4; month 6; continuous |
| Rungs and portfolio | KILL-RUNG-01…08; KILL-PORT-01…03 | 11 | Months 2–6; months 6 and 9; month 12; M2; ≥ M3; continuous; phase reviews |
| Verification | KILL-VV-01…06 | 6 | Month 6; continuous; quarterly; phase exits |
| Wedge | KILL-WEDGE-01…14 (03 retired) | 14 | Week 2; month 4; months 4–6; months 6 and 12; months 12–14; continuous |
| Gym | KILL-GYM-01…07 | 7 | Month 6; months 9–12; month 12; month 18; when the annex runs |
| **Total** | | **56** | |

- **FACT (E036).** FrankenSim's research governance (`moonshot-portfolio.json`, `status_quo_cap: 5`, with the
  extension plan's D12) holds that **unmeasured kill criteria count as killed**. This plan applies it to every
  `KILL-*` row: a kill whose measurement has not run by its date fires.
- **DESIGN (D-004).** The record keeps `UNMEASURED-KILLED` (governance: the test never ran) separate from
  `MEASURED-MISS` (evidence: the test ran and failed), because they have different consequences for the science.
- **DESIGN.** Every fallback is named before the kill can fire, ships when it fires, and is never re-scoped. IDs are
  never deleted; a retired kill gets `superseded_by`.

### 51.1 Register

| ID | Local | Trigger | Measured by | Date | Fallback |
|---|---|---|---|---|---|
| KILL-SUB-01 | K-B1-1 | G-SUB-01 fails at two consecutive clean pins, or fs-qty fails on every toolchain the suite uses | G-SUB-01 receipts | Week 1, then each pin | Lift fs-qty with its macro fallback (one crate, about 9k lines, provenance header, guard test); keep fs-evidence and fs-matdb consumed. If those fail too: lift-only wholesale, recorded as a constellation defect |
| KILL-SUB-05† | K-B1-4 | The pack-family asks (UA-01, -05, -06, -09, -10, -11) not accepted within two quarters | UA ledger | Month 6 | Local `FCH*` codecs: manifest-compatible, never presented as FrankenSim formats, never ingested into a FrankenSim store; fs-matdb never forked |
| KILL-WK-01† | K-B1-2 | Measured worker overhead > 20% of gym wall time after batching | G-WK-01 benchmark | Months 2–6 | G-WK-02 becomes urgent; if RECONV is not reachable within one quarter, continuum protocols run batch-only and the gym scores on rungs that need no L3 |
| KILL-WK-02† | K-B1-3 | Four consecutive quarterly RECONV failures | G-WK-02 | Earliest month 15 | The worker is permanent, stated as such. This is an acceptable steady state (meta §7) |
| KILL-DATA-05† | KILL-B7-1 | Any GPL translation, `gaff2.dat`, SGTE, PoLyInfo, COMPASS, ORCA or MACE-OFF23 (ASL) weight in the repo or CI | G-DATA-06 | Continuous | Stop-ship; purge and regenerate cleanly |
| KILL-RUNG-01 | B2 K1 | SR1b/SR2 do not beat R∅ and NULL-R on the frozen paired test (G-RUNG-13); or no eligible PU series exists by month 6 (`UNMEASURED-KILLED`) | G-RUNG-13; G-DATA-17 | Month 9 (month 6 if no data) | Middle-out is abandoned as a **predictive** ladder: rungs stay Prior/Rank tooling, no predictive claim, no further rung investment, data-led design with physics-guided interpolation. B2 freezes R3 planning; under ADR-015 that means no new SR3 budget until its own G-RUNG-06 passes, and the lane stays on the roadmap |
| KILL-RUNG-02 | B2 K2 | β3 fails as restated per one-hour 8-core run (D-001) | G-RUNG-15 | Month 12 | MD frozen to united-atom PCM and alkyl tasks (W7, W1-UA); no all-atom polymer MD |
| KILL-RUNG-07† | KILL-B7-2 | QM-free charges fail W3 diffusivity rank parity (τ ≤ SR1a/SR2) against offline OpenMM + AM1-BCC fixtures on ≥ 8 plasticizer/oligomer pairs | OPEN-RUNG-02 test | When W3 is attempted (≥ M3) | Freeze polar all-atom MD until a clean-licence charge pack passes; restrict SR3 to nonpolar united-atom systems (subject to OPEN-OWN-13) |
| KILL-PORT-01 | B2 K4 | Any [M] lane started before month 12, or without its own measured kill criterion | Portfolio record; G-RUNG-11 | Continuous | Lane stopped. Each lane has a measured kill; under E036 an unmeasured one counts as killed. The program owns its portfolio; an upstream FrankenSim slot is never counted as local capacity (DR-X3-16) |
| KILL-PORT-02 | PM-1, R1 §1.5 | A crate created ahead of its row in the §44 schedule (ADR-016), or a product crate absent from a journey receipt for 14 days | `xtask` crate census; receipts | Every merge | Freeze the crate; merge it or delete the plan row (BET-03) |
| KILL-PORT-03† | KILL-B7-3 | `fchem-io` exceeds 25% of L1 LOC because of non-flagship CIF 2.0 or CTfile V3000 corner cases | LOC census | Each phase review | Freeze non-flagship extensions behind `FCHEM-IO-*-UNSUPPORTED` refusals |
| KILL-VV-01 | K-B6-1 Ceremony | Fewer than 50% of the rows G-WEDGE-01 needs are green with live batteries | `check-chem-claims` report | Month 6 | Freeze new rows and new crates; work only wedge rows until the ratio holds |
| KILL-VV-02 | K-B6-2 Fooled gate | Any gate is shown to pass a defect it is declared to catch | Any escape bead | Continuous | Sev-0. Every row whose battery holds the gate turns `ungated` until a planted defect reproducing the escape fails it |
| KILL-VV-03 | K-B6-3 Cost | Nightly CG0–CG5 > 64 core-hours (BET-19), or any CI job exceeds a RULE 1.1 envelope | CI accounting | Month 6 | Tier the battery (§48.15); CG0 and CGR never leave every-run |
| KILL-VV-04† | B6 §3(1); BET-17 | An independent offline mutation audit, run by an agent other than the gate authors with a `cargo-mutants`-class tool [U], leaves > 20% of non-equivalent mutants alive in CG0-gated code | Mutation audit | Month 6, then quarterly | Redesign the planted sets of the affected gate family; its rows turn `ungated` until a re-audit passes |
| KILL-VV-05† | B6 §3(3); BET-16 | No closed bug bead cites a CG gate as its catching evidence | CGR-08 count | Month 6 | B6: drop the registry layer and keep per-crate gates. The meta synthesis (BET-04) adds the KILL-VV-01 freeze. Both apply |
| KILL-VV-06† | B6 §3(5) | For two consecutive phases, a real defect found by coupons or the gym traces to code that passed every obligated gate | Defect root-cause beads | Each phase exit | Re-derive that class's battery floor (§48.12); its rows turn `ungated` |
| KILL-WEDGE-01 | KILL-B5-01 | Consuming FrankenSim causes > 20% engineering-hour drag, incremental builds > 90 s, or asupersync/nightly conflicts unresolved for > 10 working days | Hours and build logs | Week 2, then monthly | Amended (DR-X2-01, ADR-012): KILL-SUB-01's lift of fs-qty; L3 stays in the worker; never in-process consumption of Cx-bearing crates |
| KILL-WEDGE-02 | KILL-B5-02 | On MVC-0 sealed scaffold holdouts, a property family fails to beat NULL-0 by ≥ 20% MAE, or Spearman ρ < 0.70, after one repair pass | Sealed holdout | Month 6 | Kill the bottom-up prediction claim **for that family**; keep curated data, continuum physics and the test planner; tombstone in the ledger. Proxy families only (DR-X2-03) |
| KILL-WEDGE-03 | KILL-B5-03 | **Retired** (DR-X2-05): the 0.2 ns/day arm cannot fire on a correct implementation | — | — | `superseded_by` G-VV-CG2-05 (density as a correctness gate) and G-RUNG-07 |
| KILL-WEDGE-04 | KILL-B5-04 | T-QUARANTINE data or unattributed data in git or a pack; T-FACTS > 32 claims per source | G-DATA-06 | Continuous | Hard CI failure; quarantine or revert the pack; audit downstream closures |
| KILL-WEDGE-05 | KILL-B5-05 | Any surface emits Validated without an admitted receipt, or a multi-year service-life forecast from one accelerated test or formula | G-CLM-02, CGR-03, rule 14 | Continuous | Block release; demote the capability to L1 |
| KILL-WEDGE-06 | KILL-B5-06 | Month 6: fewer than 3 virtual-experiment protocols run end to end with fresh receipts. Month 12: research WIP > 3 lanes while G-WEDGE-02 is red | Receipts; portfolio | Months 6, 12 | Freeze new crates and all [M] lanes until the wedge gates pass with fresh receipts |
| KILL-WEDGE-07 | KILL-B5-07 | frankentorch or frankenjax fails gradient check, determinism or API stability on a 1,000-polymer regression benchmark | Benchmark | Months 12–14 | ML surrogates and MLIPs stay off the critical path; native baselines only |
| KILL-WEDGE-08 | KILL-B5-08 | An adversarial agent reaches the top 5% of gym score by exploiting simulator artefacts that no typed refusal detects | Red-team campaign | Months 6, 12 | Freeze optimisation and inverse-design release; add the axis to the `ValidityDomain` refusal battery; re-run the red team |
| KILL-GYM-01 | KILL-GYM | ≥ 90% of flagship requirement atoms are Indeterminate at every reachable rung **and** VOI recommends only `Test` | Verdict census | Month 12 (B3's local M3) | The gym becomes a test planner: protocol cards, null arm, verdicts, `lab.sheet`, prediction registry; no virtual ranking for those atoms |
| KILL-GYM-02 | KILL-VOI | G-GYM-08 fails | G-GYM-08 | Months 9–12 | Fixed purchase ladders, pre-declared per requirement in the task file |
| KILL-GYM-03 | KILL-CONTRAST | G-CLM-01 fails after one repair cycle | G-CLM-01 | Month 18 | Contrasts are advisory ordinal and cannot discard candidates |
| KILL-GYM-04 | KILL-PROTOCOL-REALISM | BET-20 (B3 BET-G1, as amended in §23.1) falsified: no flagship observable gains agreement with independent raw traces at stated tolerance and cost (a changed verdict alone does not count; X4 §2 C), and no rate refusal fires on real traffic | Protocol battery | Month 6 | Ideal instrument only; protocol identity and extraction rules stay |
| KILL-GYM-05 | KILL-RLPROC | No process-control task beats a scripted schedule plus BO over schedule parameters by ≥ 10% requirement margin at equal compute | Annex benchmark | When the annex runs | Annex reduced to the bandit adapter |
| KILL-SUB-02† | — (§41.5, §41.6) | The asupersync singleton cannot be proven: a sibling's requirement skew is structural | G-SUB-02 | Each pin bump | Hold the previous pin; drop the sibling to Subprocess (§41.6) |
| KILL-SUB-03† | — (§46.3) | A host class cannot enforce the memory cap reliably | G-SUB-08 | Continuous | Heavy kernels refuse on that host class |
| KILL-SUB-04† | — (§44.4) | The program LOC total exceeds the summed per-crate ceilings | G-SUB-07; `xtask check-scope` | Continuous | Freeze new crates and frontier work |
| KILL-WK-03† | — (§43.4) | G-WK-00 or G-WK-01 fails | G-WK-00, G-WK-01 | Week 1; M1 | Continuum protocols refuse with `FCHEM-WK-UNAVAILABLE`; the thermal half of `J0-touch` rests on synthetic oracles and says so (BET-06); `fchem-rung-meso` bounds give Rank-only answers from M2 |
| KILL-CLM-01† | — (§7.7) | Any positive colour without a receipt-backed admission (BET-12) | G-CLM-04; G-VV-CGR-* | Continuous | Sev-0: withdraw rows, audit consumers, freeze K-OBS/K-PROMO until fixed and G-CLM-04 extended |
| KILL-CLM-02† | — (§6.9) | At the start of M4 no independent acquisition commitment has passed G-GYM-09 | G-GYM-09 | Month 18 | ER-V declared unreachable in-plan; all outputs cap at ER-E1; G-WEDGE-04's "first ER-V attempts" become ER-E1 scoring |
| KILL-ID-01† | — (§8.7) | A re-key is not invertible, or creates an anchor from a method-unstated row | G-ID-02 | M0 | Block the re-key; legacy rows only through `glass_transition_temperature`; push UA-03 |
| KILL-DUR-01† | — (§9.8) | No partner, owner lab or public dataset with multi-temperature replicated aging of a relevant coating chemistry (C143 reversal; E036) | §9.8 | Month 12 | Coating durability is a declared no-claim above DUR1; outputs are a measurement plan and refusals |
| KILL-DUR-02† | — (§9.8) | No feasible design reaches detector power ≥ TARGET 0.8 against the registered alternative inside the window | §9.8 power analysis | §9.8 | No DUR3 `AccelerationMapping`; DUR2 only |
| KILL-DATA-01† | — (§10.6) | The lineage audit leaves fewer than 14 independent clusters in the declared regime | G-DATA-03 | M1 | The corpus backs no promotion target; ER-E1 labels print the cluster count; acquisition moves to MVC-2 |
| KILL-DATA-02† | — (§34.5) | A source's resolved two-key disagreement exceeds the OPEN-OWN-11 threshold | G-DATA-14 | Continuous | The source is dropped from evidence |
| KILL-DATA-03† | PM-3 (§34.5) | Fewer than 5 coupon benchmarks by month 4 | MVC-0 manifest (G-DATA-18) | Month 4 | J-A's public journey runs on synthetic oracles only; the lab ask goes to the owner (same event as KILL-WEDGE-09) |
| KILL-DATA-04† | — (§34.5) | No admissible PU series and no lab by month 6 | G-DATA-17; OPEN-DATA-11 | Month 6 | Network value claims leave the roadmap; K1 recorded `UNMEASURED-KILLED` (E036) |
| KILL-RUNG-03† | meta BET-7 (§14.4) | BET-07 fails: QSPR does not beat GC, or GC does not beat R∅ | G-RUNG-14 | Months 2–6 | Drop QSPR; GC capped at Rank (BET-07) and, unadmitted, stays SeedPrior in that family |
| KILL-RUNG-04† | K2 (§17.7) | BET-09 fails (W7 pilot) | G-RUNG-07 | Months 2–6 | SR3 stays a gated campaign lane with no slot admitted (ADR-015); no SR3 build beyond pilot scope at M3 |
| KILL-RUNG-05† | — (§18.1) | BET-11 fails | G-RUNG-08 | §18.1 | The SRM-QM barrier slot stays closed; the lane stays designed, with no crate beyond its test harness (D-014; ADR-015) |
| KILL-RUNG-06† | — (§16.6) | No cellular card can be domained usefully for the J-A family (ρ_max below the product density range) | G-RUNG-04 | M2 | Foam modulus from scaling is refused; J-A uses measured foam data only |
| KILL-RUNG-08† | — (§15.4) | Every J-B candidate family fails the plateau premise | G-RUNG-03; OPEN-WEDGE-04 | When data exist | The SR1b G_N slot is withdrawn for J-B; only the Tg-shift path remains; w_sol and p_s* stay |
| KILL-GYM-06† | Protocol collapse (B3 §4; §22.5) | In the month-12 flagship battery: no verdict differs between a protocol run with the ideal instrument and a direct intrinsic query at the same named conditions, and no FCHEM-PROT refusal fires on real agent traffic, and the first three cards took > 3 engineer-weeks | Flagship battery | Month 12 (M2) | Protocols collapse into matdb's "observable at named conditions" plus a typed method axis; verdicts, lanes, claim forms and the registry stay |
| KILL-GYM-07† | robotics KILL-FOIL (§28.1) | Foil-audit detection < 60 %, or findings on > 30 % of clean tasks, or campaign search finds the same loopholes at the same cost | G-GYM-11 | Month 12 (M2) | Only the in-campaign check on winning candidates remains |
| KILL-WEDGE-09† | PCM benchmark count (§40.5) | Fewer than 5 rights-cleared PCM-composite benchmarks (DSC plus contact or effusivity) in MVC-0 (DR-X2-17; RISK-03) | MVC-0 manifest (G-DATA-18) | Month 4 | F-E2 unscored; G-WEDGE-01's thermal half is stated as synthetic oracles and seed-v1 anchors; J-A-01 is capped at tooling correctness |
| KILL-WEDGE-10† | 14-day receipt freeze (§40.5) | A product crate absent from every journey receipt for 14 consecutive days | G-SUB-06 | Continuous | No new public items until it re-enters a receipt; the operator may merge or delete the plan row (BET-03) |
| KILL-WEDGE-11† | Contact-chain misfit (§40.5) | The worker's `PcmComposite` + fs-thermal miss the scored benchmarks beyond the declared band (F-E2 ±25 %; BET-06) | J-A-01 scoring | Months 4–6 | No formulation claim from J-A thermal stages; diagnose model form before any repair; re-score only on fresh benchmarks |
| KILL-WEDGE-12† | Coating screen without teeth (§40.5) | Zero rule-undecidable within-class pairs, or no powered edge over NULL-R (BET-08) | G-GYM-12; MVC-1 | Month 12 | Drop J-B-04's screen; J-B reports measurement plans and refusals |
| KILL-WEDGE-13† | G′–tack transfer (§40.5) | A powered paired DMA + probe-tack test shows no ordering (BET-10) | Paired DMA + PROT-TACK-01 | When data exist | G′ stays a covariate only; the Rank screen view is withdrawn |
| KILL-WEDGE-14† | Proxy citation (§40.5) | A J-A or J-B formulation-level claim whose evidence chain cites only proxy gates (homopolymer Tg, pure PCM, synthetic oracles) | Passport audit (G-GYM-15) | Continuous | Claim-integrity defect: withdraw the row, re-run the passport audit over its consumers |

### 51.2 Bets whose falsifier fires a kill

BET-01 → KILL-RUNG-01; BET-02 → KILL-WK-01; BET-03 → KILL-PORT-02; BET-04 and BET-16 → KILL-VV-05 (+ KILL-VV-01);
BET-12 → KILL-WEDGE-05 and Sev-0; BET-13 → KILL-GYM-02; BET-17 → KILL-VV-04; BET-19 → KILL-VV-03. BET-14 (an SR3 or
SRM slot passes G-RUNG-06 by M4) has no kill: if it fails, the lanes stay gated campaign lanes and OPEN-OWN-04 is
asked again with the measured results.

### 51.3 Failure modes of the kill register

- **Kills that never fire because nobody measures them.** E036 makes silence a firing: the date passes, the fallback
  ships, and the record says `UNMEASURED-KILLED`.
- **Ceremony:** a kill re-scoped after the fact. Fallbacks are written here first; changing one takes an ADR.
- **Liveness rot:** a kill that cannot fire on a correct implementation (the 0.2 ns/day arm) is retired with
  `superseded_by`, and each kill states what a failing implementation looks like.
- **Two kills, two fallbacks, one event** (KILL-VV-05 vs BET-04): both apply, and the stricter governs.

## 52. Risks and the pre-mortem

### 52.0 Summary

| Group | IDs | Source | Dominant response |
|---|---|---|---|
| Pre-mortem stories | RISK-01…06 | B5 PM-1…PM-5; PM-6 (DR-X2-21) | Kills and relabelled gates named in advance |
| Session residual risks | RISK-07…15 | meta §7 (three of its twelve are RISK-01, -02, -06) | Fail-closed defaults and stated ceilings |
| Verification-system risks | RISK-16…22 | B6 | Two-directional liveness, ratchet, mutation audit, tiering |
| Governance | RISK-23 | Spine; C152 | Defaults govern visibly; escalation at phase reviews |

The binding constraint is **data and owner rulings, not code**, so most high risks are answered by fail-closed
defaults. Ceremony, gates that never fire and liveness rot are risks in their own right (RISK-16…18).

### 52.1 Pre-mortem: "It is month 18 and the program failed because…"

Ordered by likelihood × impact (HYPOTHESIS), after B5's failure signatures in FrankenSim, -Mining and -Accounting.

| # | It is month 18 and the program failed because… | Earliest signal | Countermeasure in this plan | Risk |
|---|---|---|---|---|
| F1 | …agents built forty crates and no end-to-end virtual experiment stayed green. FACT precedent: FrankenSim reached 196 crates and 514 tagged moonshots (487 open) with 0 of 27 capabilities at L3+ | Month 3–4: a crate ahead of its row; a journey receipt stale for 14 days | Dependency-closed schedule (ADR-016), KILL-PORT-02, the 14-day freeze, KILL-WEDGE-06 | RISK-01 |
| F2 | …a "5-year non-sticky PASS" came out of an uncalibrated Arrhenius + WLF formula, a materials scientist found it, and the platform lost credibility | Months 4–6: any surface printing "validated", a life or a narrow interval without a receipt | One verifier crate, deny-all Validated, CGR-03, rule 14, KILL-WEDGE-05; durability as forecast objects (C143) | RISK-02 |
| F3 | …nothing could be scored: open data lacked raw metrology and stated uncertainty, or agents scraped restricted tables | Month 2: searches return zero; month 4: < 5 PCM coupon benchmarks | Licence firewall from commit 1; the month-3 branch (D-003); the Estimated ceiling stated in every output | RISK-03, RISK-07 |
| F4 | …a year went to fixing siblings: dual asupersync ids, nightly drift, FrankenSim churn | Weeks 2–4: > 1 asupersync package id; incremental check > 90 s; > 20% of month 1–2 beads are sibling shims | Tier A by exact git rev; L3 in the worker; KILL-WEDGE-01; KILL-SUB-01 | RISK-04, RISK-11 |
| F5 | …the gauntlet was green and wrong: planted defects were easy, gates never caught a real bug, and coding agents loosened what they could not pass | Month 6: no bug bead cites a CG gate; mutation survivors > 20%; ratchet loosening rows | Two-directional liveness, the ratchet, the independent mutation audit, KILL-VV-01…06 | RISK-16…19 |
| F6 | …passing PCM-thermal and homopolymer gates were read as formulation evidence, and the first real formulation series contradicted the plan | Month 4: zero formulation-level measured pairs; any formulation claim citing G-WEDGE-01 | G-WEDGE-01 relabelled "tooling and PCM thermal handoff proven"; claims name their evidence class (DR-X2-21) | RISK-06 |
| F7 | …the owner wanted molecules from the start, and a middle-out program with gated MD lanes was not what was asked for | Week 1: OPEN-OWN-04 unanswered; month 6 still unanswered | The full ladder designed and on the roadmap (ADR-015); D-001's arithmetic shown in the packet; lanes ready to promote | RISK-09 |
| F8 | …middle-out turned out to be "a model exists", not an edge over the nulls | Month 6: `UNMEASURED-KILLED` for K1; month 9: `MEASURED-MISS` | G-RUNG-13 with NULL-R; KILL-RUNG-01 stops further value spend | RISK-08 |
| F9 | …gym agents ranked unsynthesisable structures and boundary artefacts at the top | Months 5–6: the first unconstrained sweep's top 10 fail validity checks or rank below NULL-0 | Applicability-domain refusals, CGX-01…05, the foil audit, KILL-WEDGE-08 | RISK-05 |
| F10 | …the verification bill broke the machine law: MD convergence relations needed restart chains that RULE 1.1 forbids | Month 6: KILL-VV-03; a CI job over an envelope | Tiered battery; jobs sized to RULE 1.1; OPEN-VV-12; OPEN-OWN-02 asked in week 1 | RISK-21 |

### 52.2 Risk register

| ID | Risk | Source | Signal | Response | Severity |
|---|---|---|---|---|---|
| RISK-01 | Breadth death: many crates, no journey | PM-1 | KILL-PORT-02; 14-day receipt rule | Freeze; merge; OPEN-OWN-09 | High |
| RISK-02 | Epistemic laundering and MR47 collapse. FACT: `AdmittedColor` is "capability-gated, not cryptographically unforgeable" (`fs-evidence/CONTRACT.md:1173-1175`); preregistration hashes are caller-supplied (C145) | PM-2 | G-CLM-02, CGR-03, G-DATA-02 hits; Unstated uncertainty entering scoring without a downgrade | One verifier crate; independent acquisition commitment; deny-all Validated; KILL-WEDGE-05 | Fatal impact |
| RISK-03 | Open-data and licence collapse; the metrology wall. FACT precedent: FrankenSim's acquisition log rejected 5 of 8 open thermal datasets and capped all 3 admitted at Estimated | PM-3 | First five curated datasets fail the licence check or lack stated uncertainty; G-DATA-18 at month 4 | Firewall; month-3 branch; OPEN-OWN-06 | High |
| RISK-04 | Substrate quicksand | PM-4, signal restated by DR-X2-02 | > 1 asupersync package id; incremental check > 90 s; > 20% sibling-shim beads | Exact-rev pins; worker; KILL-WEDGE-01, KILL-SUB-01 | Medium |
| RISK-05 | Gym Goodharting on unphysical candidates | PM-5 | First sweep's top 10 fail validity or rank below NULL-0 | `ValidityDomain` refusals; CGX; KILL-WEDGE-08 | Medium |
| RISK-06 | Proxy transfer: passing proxy gates misread as formulation evidence | PM-6 (DR-X2-21) | Month 4: zero formulation-level measured pairs; any formulation claim citing G-WEDGE-01 | Relabelled exit; claims name their evidence class | High |
| RISK-07 | No flagship data exist. No licence-aware survey existed (C003); seed-v1 polymer, foam and coating packs carry no stated uncertainty (C025); PolyMetriX's 123 PU entries are all linear | meta §7 | Month-2 searches; month-4 tripwire | Month-3 branch; Estimated ceiling in every output | High |
| RISK-08 | Middle-out adds nothing over the nulls (DR-X3-20 OPEN) | meta §7 | K1 at month 9 | Rungs stay tooling; no further value spend | High |
| RISK-09 | The owner wanted atoms-first (C041 unanswered) | meta §7 | The packet answer | Ask C041 with C113/C116; show D-001's arithmetic; ADR-015 lanes ready | Medium |
| RISK-10 | The coating flagship ends as refusals: tack has no verified model (C070); condensed-phase kinetics have no owner (D-007, C004) | meta §7 | BET-08 and BET-10 fail; no maintainer answer to UA-07/08 by month 6 | Report the coating as a measurement plan (probe tack, markers) plus typed refusals. That is the honest output, not a system failure | Medium |
| RISK-11 | FrankenSim churn: fs-material 1,343–1,370 commits per 30 days at `COMPONENT_CONTRACT_VERSION = 0`; V0 inputs changed on 12 of 30 days (D-010) | meta §7 | Pin-bump cost (G-SUB-03, G-WK-02) | Exact-rev pins bumped on a schedule; the worker absorbs L3 churn | Medium |
| RISK-12 | Licence exposure: CC-BY compilations may inherit upstream terms [U]; TraPPE unresolved (D-012); NIST SRD excluded by rule; FrankenSim's MIT + OpenAI/Anthropic rider (OPEN-OWN-13(b)); PI1070 data under a code licence | meta §7; B5; DR-X2-14 | The lineage audit (R007) | Quarantine on doubt; dev-only fixtures; OPEN-OWN-13 | Medium |
| RISK-13 | Schedule notation errors: families write "Mn" for month n while M2 is months 6–12; R1's phase table was not dependency-closed | meta §7 | Any plan row citing "M2" as a month | "Month n" everywhere (ADR-014, ADR-017); dependency-closed schedule (ADR-016) | Low |
| RISK-14 | The worker never converges | meta §7; D-011 | G-WK-02 quarterly | Stay on the worker indefinitely; acceptable (KILL-WK-02) | Low |
| RISK-15 | Qualification without a witness: no external timestamp or nonce witness for prediction seals (C145; DR-X4-9) | meta §7 | Structural | No Validated and no L4 until a witness exists (UA-16; OPEN-CLM-01) | Medium |
| RISK-16 | Ceremony: a registry that never turns green | B6 §2.3; kitchen precedent | KILL-VV-01 ratio at month 6; rows `ungated` for two phases | Freeze new rows and crates | High |
| RISK-17 | Gates that never fire: planted sets grade themselves | B6 §3(1), §3(3) | CGR-08 hit count; mutation audit | KILL-VV-04, -05 | Medium |
| RISK-18 | Liveness rot: planted tests ignored, deleted or "fixed" | B6 CGR-06 | CGR-06 on every run | Row turns `ungated` automatically | Medium |
| RISK-19 | Coding agents game the gauntlet: tolerance loosening, golden re-freeze, deletion, or weakening a mis-declared gate | B6 §5.7 | CGR-05/07 hits; ratchet history | Ratchet; non-deletion; fix declarations, never delete | High |
| RISK-20 | Oracle convention capture: agreement certifies conventions (PD-05) | B6 H-B6-B | A CG2 or CGO agreement without a convention vector | CGO-02; no row green on agreement alone | Medium |
| RISK-21 | Verification cost against RULE 1.1 | B6 §3(2); D-001 | KILL-VV-03; any CI job over an envelope | Tier; size jobs; OPEN-VV-12 | Medium |
| RISK-22 | Lab-runtime coverage overclaim: 12 of 24 built-in oracles are fed | B6 §2.1 | Any CG4 claim beyond the fed 12 | Claims limited (CG4-01; OPEN-VV-09) | Low |
| RISK-23 | Owner rulings never arrive, so defaults govern the whole program | Spine thesis 5; C152 | OPEN-OWN items past their deadline | Defaults stay in force; escalation at each phase review; the plan states that a default governs (§53.0) | High |

## 53. Open questions and the owner-ruling packet

### 53.0 Summary and the decision rule

| Register | IDs | Count | Decided by |
|---|---|---|---|
| Substrate and worker | OPEN-SUB-01…11, OPEN-WK-01 (`superseded_by: OPEN-SUB-04`) | 12 | Operator; maintainers; engineering |
| Data and licences | OPEN-DATA-01…07, -09…15 (08 unassigned) | 14 | Counsel; corpus and data leads; evidence |
| Identity, claims, durability | OPEN-ID-01…06, OPEN-CLM-01…06, OPEN-DUR-01…05 | 17 | Operator; evidence; maintainers; owner |
| Rungs and portfolio | OPEN-RUNG-01…17, OPEN-PORT-01 | 18 | Evidence; operator; counsel; maintainers |
| Gym | OPEN-GYM-01…13 | 13 | Owner; design; evidence |
| Verification | OPEN-VV-01…12 | 12 | Maintainers; engineering; owner |
| Wedge | OPEN-WEDGE-01…09 | 9 | Operator; owner; evidence |
| Owner rulings | OPEN-OWN-01…14 (OPEN-OWN-LAB inside 06, OPEN-OWN-RIDER inside 13) | 14 | The owner, in writing |

**DESIGN (ADR). The decision rule.** Every OPEN item has an owner who can decide it, a deadline (a month or the gate
it blocks), a fail-closed default that governs until then, and the cheapest decisive step. It closes as follows:
1. A technical OPEN closes only on an executed check (a command or path with its output) or a cited adjudication;
   this is the disagreement register's status rule.
2. An `OPEN-OWN-*` item closes only on the owner's written answer. Some approvals no agent can give: larger runs need
   "the owner's explicit approval, in writing. No agent can give it" (C113, E108).
3. A closure is a decision record `ADR-nnn` (question, decision, evidence or ruling, date, the default it replaces).
   The OPEN row stays, with `closed_by: ADR-nnn`; IDs are never deleted (R1 §3.1).
4. Past its deadline, an item is escalated at the next phase review. Its default stays in force, and the plan records
   that a default, not a decision, governs. **Nothing is decided by silence.**
5. A partial owner reply closes only the items it answers; the packet is ordered so that a partial reply still clears
   the critical path (C152). New evidence against a closed item opens a new OPEN row citing the ADR, which is then
   superseded, never edited.

### 53.1 Technical OPEN register

R1 assigns OPEN-GYM-01…08, OPEN-VV-01…08 and OPEN-DATA-01/02. The rest (†) are numbered here; rows from
OPEN-SUB-04 onward at the end of the table restate OPEN items defined in other parts, with a pointer to the defining §. Every OPEN entry of the
disagreement register (D-001…D-015) appears either below or in the owner packet (§53.2).

| ID | Question (source) | Decides | Fail-closed default | Cheapest decisive step | Deadline / blocks |
|---|---|---|---|---|---|
| OPEN-SUB-01† | Can rch workers reach the FrankenSim git remote for `rev =` pins? (D-010) | operator | A FrankenChemistry-owned pinned clone (about 784 MiB sync); a normal-build hash preflight as drift tripwire only | G-SUB-01 run with a git-rev dependency | Week 1 |
| OPEN-SUB-02† | Worker toolchain (X-R1-4) | operator | Worker on `nightly-2026-08-31` if G-WK-00 passes on it; else `-07-06` plus dual-toolchain CI for `fchem-wire`, `-claim`, `-specimen`, `-registry` | Run R002 on `-08-31` | Week 1 |
| OPEN-SUB-03† | Do fs-eproc, fs-package, fs-checker, fs-crosswalk and fs-govern resolve in-repo by git rev? (X-R1-8) | operator | Admit each only after `cargo metadata` shows the in-repo set | One `cargo metadata` against `rev =` | Week 1 |
| OPEN-SUB-11† | A canonical `Evidence<T>` codec (B1 OPEN-C; UA-15) | maintainers | `fchem-wire` per-observable codecs | Maintainer answer | M1 |
| OPEN-WK-01† | RECONV's definition: is a measured need required, and what churn counts as converged? (D-011; the same question as OPEN-SUB-04, §47.5, which carries it; this row is kept cross-referenced, `superseded_by: OPEN-SUB-04`) | operator | The union of all three families' conditions (G-WK-02); 50 commits per 30 days as an unvalidated start | G-WK-02 quarterly records | Month 6 onward |
| OPEN-DATA-01 | Do ThermoML publisher agreements permit redistributing compiled packs? (OPEN-B5-LIC-1) | counsel | ThermoML bulk XML is T-QUARANTINE fetch-at-test; commit locators, SHA-256 and bounded T-FACTS (≤ 32 claims per source) | Written reading of the distribution terms | Month 1 (MVC-0 freeze) |
| OPEN-DATA-02 | Exact licences of NeurIPS Open Polymer Prediction 2025 and QM9 mirrors (OPEN-B5-LIC-2) | corpus lead | T-QUARANTINE; excluded from MVC-0 | Inspect upstream `LICENSE` and commit | Month 2 |
| OPEN-DATA-13† | Atomic-weight data licence (B1 OPEN-L) | corpus lead | Refuse any element without a provenance row | Licence record for the CIAAW-derived pack [U] | M0 |
| OPEN-DATA-12† | Do six CC-BY PCM-composite benchmark sets exist? (DR-X2-17; X-R1-9) | data lead | F-E2 unscored; the thermal half of G-WEDGE-01 rests on synthetic oracles and seed-v1 anchors | 1–2-day DOI search (G-DATA-17) | Month 2; tripwire month 4 |
| OPEN-DATA-11† | Does a rights-cleared crosslinked-PU series exist? (DR-X2-04; X-R1-10; D-003) | data lead | Network rungs make no value claim; branch at month 3: series → build rungs with K1; lab → timed to the batch; neither → no new physics crate beyond the month-6 row | Two-engineer-day curation search (G-DATA-17) | Month 2; branch month 3 |
| OPEN-DATA-14† | RadonPy efficacy and dataset reuse for QSPR (DR-X3-04) | corpus lead | PI1070 for ρ, c_p and k only, `Computed-MD`, pinned to a commit | Pin permitted labels; count source/scaffold clusters | M1 |
| OPEN-DATA-15† | Do CC-BY compilations inherit upstream terms? [U] | counsel | Quarantine on doubt; dataset-level T-OPEN only after the lineage audit (R007) | Lineage audit per dataset | Before each pack ships |
| OPEN-ID-06† | Specimen and durability placement (X-R1-3) | operator | Separate crates (ADR-006) | Confirm at atlas freeze | M0 |
| OPEN-RUNG-14† | Does any computed rung add value over the nulls? (DR-X3-20) | evidence | No rung classified Rank or Absolute without matched evidence | Sealed same-material or held-out family cohorts | Month 9 (G-RUNG-13) |
| OPEN-RUNG-02† | A licence-clean, QM-free partial-charge scheme (B2 O2; OPEN-B7-CHG) | evidence | Charged-FF slots Prior only, discrepancy +∞; SR3 starts with nonpolar united-atom systems | Offline test of library charges, QEq and NAGL-style charges against RESP/AM1-BCC fixtures on 15 urethane/ester/plasticizer molecules | Before W3 (≥ M3) |
| OPEN-RUNG-03† | Non-ideal network corrections for PU (B2 O4) | evidence | ν_e and w_sol as a ModelBracket (ideal, kinetic MC); permission ≤ Rank | Measured series (OPEN-DATA-11) | M2 |
| OPEN-RUNG-04† | WLF constants for candidates without DMA (B2 O5) | evidence | Universal constants Prior only; transition-region E′(1 Hz) verdicts Indeterminate without an in-family master curve | One in-family DMA master curve | M2 |
| OPEN-RUNG-05† | MD throughput on the owner's Apple-silicon machine (B2 O6; DR-X2-06) | operator | Plan on the reference figures, labelled projected | Re-run the X-B2-1 kernel at ≤ 8 cores under a 1 h timeout; keep the receipt | Week 1–month 2 |
| OPEN-RUNG-06† | A pneumatic contribution to foam viscoelasticity (B2 O7) | evidence | Excluded; low-airflow foams flagged outside the SR2 cellular rung's domain | Airflow-dependent DMA on one foam | M2 |
| OPEN-RUNG-09† | Owner of the film-migration consumer (B2 O3; UA-23) | maintainers | `fchem-rung-meso` local implementation, never an fs-material edit | UA-23 answer | M2 |
| OPEN-RUNG-15† | Minimal SMARTS subset for FF and GC packs (OPEN-B7-SMARTS) | engineering | Enumerated primitives plus depth-bounded recursion; unknown tokens refused (`FCHEM-IO-SMARTS-UNSUPPORTED`) | Enumerate tokens in the OpenFF Sage `.offxml` files [U] | M1 |
| OPEN-RUNG-16† | MLIP training-data licences and frankentorch `create_graph` (OPEN-B7-MLIP) | counsel + engineering | `fchem-rung-mlip` dormant; MACE-OFF23 (ASL) weights banned | Licence audit plus a finite-difference force-matching test | ≥ month 12 |
| OPEN-RUNG-17† | Where does the W7 pilot's code live before `fchem-rung-md` exists at M3? | operator | ADR-016.8 (§44.3): the off-graph probe `probes/w7-md-pilot/`, which nothing depends on and which expires at the month-12 K2 decision; until the operator confirms, only the timing half runs (the X-B2-1 kernel receipt) | Operator ruling at atlas freeze | Month 2 |
| OPEN-DUR-01† | Order of the coating mechanism models (D-008) | evidence | All three state variables (water uptake, irreversible scission, non-volatile migrant) from the first schema; build moisture first via MR46 machinery (engineering order only); no mechanism ranking before marker evidence | Matched clean/exposed specimen markers (gravimetric uptake, FTIR ester band, extractables) | M2 |
| OPEN-ID-02† | Compression-set basis convention for PU foam (DR-X1-11) [U] | evidence | Separate keys per method convention; never pooled | Read the pinned standard texts (OPEN-GYM-01) | M2 |
| OPEN-CLM-01† | An external time witness for prediction seals (C145; DR-X4-9; UA-16) | maintainers + owner | No Validated and no L4 until one exists | UA-16 answer, or a named external witness | Before any ER-V attempt (M4) |
| OPEN-GYM-01 | Can pinned ASTM/ISO editions be licensed? | owner + counsel | `standard_ref.relation = InspiredBy`; nothing says "conformant" (FCHEM-REF-104) | Licence quote per standard | M1 |
| OPEN-GYM-02 | Who holds `qual:admin` and `ingest:admin`? | owner | The owner only; neither verb over MCP | Owner ruling | M1 |
| OPEN-GYM-03 | Exposure media (artificial sebum, hand-cream simulants) | evidence | Each medium a named card with a composition; no claim about real skin oil | Medium cards from literature | M2 |
| OPEN-GYM-04 | Haptic and perceptual requirements | owner | Physical observables only (G′, friction, contact temperature, heat flux); no psychophysical claim | Owner ruling | M2 |
| OPEN-GYM-05 | Edit-class vocabulary for contrasts | design | B4's representation edit types; no contrast across edit classes | Vocabulary review | M2 |
| OPEN-GYM-06 | Size of sealed condition grids and reserved variants | design | 25% of each requirement box's grid density as sealed interior points; one reserved model-form variant per law family; no `model-robust` label until one exists | Pilot campaigns | M2 |
| OPEN-GYM-07 | Adapter transport | design | JSON over a local socket, one copy per call, charged to the receipt | Benchmark | M2 |
| OPEN-GYM-08 | Grid density versus cost for `forall-cond` | design | Declared grid plus sealed points in confirmation; no continuous-box claim without an fs-ivl enclosure | Pilot campaigns | M2 |
| OPEN-GYM-09† | The modulus screen's role in tack logic (D-006) | evidence | G′ is a covariate on every tack-relevant verdict and may appear in a view labelled "Rank screen, unvalidated"; it never removes a candidate and never accepts; acceptance needs probe tack (G-DUR-01) | Paired DMA and probe tack on ≥ 8 oil-exposed films, powered per D-004, with a reserved hold-out | When data exist (BET-10) |
| OPEN-VV-01 | One crate map (O-B6-1) | — | **Closed in substance by R1** (ADR-001…014); formally closes at atlas freeze | Atlas freeze | M0 |
| OPEN-VV-02 | frankensympy derivative programs are pre-certification (O-B6-2) | maintainers | Hand-derived MMS forcing plus a discrete-residual self-check; no symbolic generation in CI | frankensympy certification | M1 |
| OPEN-VV-03 | fs-vvreg chemistry seeding (O-B6-3; UA-24) | maintainers | CG2 rows lint-only; no `CitationReceipt` minted | UA-24 answer | M1 |
| OPEN-VV-04 | A determinism class for fixed-partition MD replay (O-B6-4; UA-24) | maintainers | Registry `one-host` with the worker count stated; `fast-mode` for any claim needing worker invariance | UA-24 answer | M3 |
| OPEN-VV-05 | Compile health of the V0 leaf (O-B6-5) | operator | fs-mms and the other dev-dependencies admitted only after G-SUB-01 | G-SUB-01 | Week 1 |
| OPEN-VV-06 | Holdout fraction: kitchen 25% vs B5 cohort rules (O-B6-6) | design | `chem-v1.tsv` enforces ≥ 25% mechanically; stricter cohort rules apply on top | — | M0 |
| OPEN-VV-07 | Standard texts unverified (O-B6-7) | owner + counsel | Protocol fixtures `InspiredBy` (as OPEN-GYM-01) | OPEN-GYM-01 | M1 |
| OPEN-VV-08 | Gate tolerances are proposals (O-B6-8) | engineering | Calibrated at M0 between honest and planted residuals, recorded in the ratchet | M0 calibration run | M0 |
| OPEN-VV-09† | CG4 coverage: 12 of 24 lab oracles are fed | maintainers | CG4 claims limited to the fed 12 | asupersync feeds the rest | M1 |
| OPEN-VV-10† | No fs-evidence class for ordinal or contrast rows (DR-X4-3; UA-14) | maintainers | `claim_class: "none"`, exactness floor only, permission ≤ Rank | UA-14 answer | M1 |
| OPEN-VV-11† | May sibling programs consume fs-mms, fs-casebook and fs-detaudit as dev-dependencies? (B6 §7) | owner + maintainers | Consume as dev-dependencies after G-SUB-01; if disallowed, lift with provenance (about five small crates) | Maintainer answer | M0 |
| OPEN-VV-12† | How does RULE 1.1 apply to the nightly battery, and to convergence relations that need restart chains? | owner (via OPEN-OWN-02) | Every CI job within one envelope; 64 core-hours is a sum of independent jobs; no restart-chain relation runs | OPEN-OWN-02 ruling | Week 1 |
| OPEN-PORT-01† | The program-owned portfolio cap (DR-X3-16: X3's number is a proposal) | operator | ≤ 3 active research lanes while G-WEDGE-02 is red (KILL-WEDGE-06); never count an upstream slot; a program-owned portfolio file modelled on FrankenSim's | Operator ruling | Month 6 |
| OPEN-WEDGE-08† | Content and order of the first journeys (D-002) | operator + owner (OPEN-OWN-09) | The worker-free journey from month 1; `J0-touch` at the later of G-WEDGE-00 and G-WK-00 (ADR-016.10) and by month 6; the coating refusal journey on the same contract from the first claim crate | G-WK-00 in week 1 | Month 2 |
| OPEN-WEDGE-09† | The exit criterion of G-WEDGE-05 | operator | No DUR claim above DUR1 at month 30 | Defined at the M4 review | Month 24 |
| OPEN-SUB-04† | RECONV thresholds (D-011; §43.4, §47.5) | operator | The D-011 union; 50 commits per 30 days as an unvalidated start | G-WK-02 quarterly records | Month 6 onward (G-WK-02) |
| OPEN-SUB-05† | Memory hard-cap mechanism per OS (§46.3) | engineering | Child process plus RSS watchdog kill at TARGET 14 GiB | G-SUB-08 on each host class | §46.3 (KILL-SUB-03) |
| OPEN-SUB-06† | i128 overflow in large formulations (§45.2) | engineering | Refuse with `FCHEM-NUM-OVERFLOW`; no bigints | §45.2 | §45.2 |
| OPEN-SUB-07† | Home of the canonical-encoding codecs (§47.1) | operator (OPEN-OWN-09 for a new crate) | A module in `fchem-elements`; a new crate only via OPEN-OWN-09 | §47.1 | §47.1 |
| OPEN-SUB-08† | frankenpandas, frankentui, franken_lean, frankenmermaid, franken_markdown (§41.3) | operator | Not admitted without a named consumer | A named journey consumer | §41.3 |
| OPEN-SUB-09† | GPU use (C097; §46) | owner (OPEN-OWN-02) | No GPU until the owner says whether "8 cores" covers it | Owner ruling | §46 |
| OPEN-SUB-10† | Suite licence rider (§47.3) | counsel (OPEN-OWN-13) | As OPEN-OWN-13 | Counsel answer | Before distribution |
| OPEN-DATA-03† | Cluster ICC unmeasured (§10.6) | evidence | One lineage = one cluster; design effect for planning only | §10.6 | §10.6 |
| OPEN-DATA-04† | Censoring weights for Brier (§10.6) | evidence | Brier only on units followed to t_h; withdrawals counted and reported | §10.6 | §10.6 |
| OPEN-DATA-05† | Which PolyMetriX record: 15210035 (R1) or 15783761 v6 and later (C138)? (§33.6) | corpus lead | Pin 15210035 by md5; a newer record enters only as a new pin after a row diff | Re-verify the record before the MVC-0 freeze | MVC-0 freeze |
| OPEN-DATA-06† | Will FrankenSim accept `fchem-` packs in a namespaced directory? (UA-28; §32.10) | maintainers | No staging PRs; eligibility computed only | UA-28 answer | §32.10 |
| OPEN-DATA-07† | Is the 32-claim T-FACTS cap legally sufficient? (§33.6) | counsel (OPEN-OWN-13) | Keep the cap | Counsel answer | §33.6 |
| OPEN-DATA-09† | The independent commitment mechanism: lab timestamp or third-party deposit (§35.2) | owner | No ER-V score without one | §35.2 (same question as OPEN-CLM-01) | KILL-CLM-02 (month 18) |
| OPEN-DATA-10† | Does the pinned xtask compile manifests outside its root, and does its closure build in the pinned clone? (§32.10) | engineering | `fchem-pack` compiles alone; packs flagged `parity-unverified`; none staged upstream | Build the pinned xtask closure | G-DATA-05 |
| OPEN-ID-01† | Default DSC heating rate for the anchor (C124; §8.7) | evidence | None; `heating_rate` is mandatory and a query without it refuses | Read the pinned standard (OPEN-GYM-01) | §8.7 |
| OPEN-ID-03† | Method-named keys or one key plus a context (X-R1-7; UA-03; §8.7) | maintainers | Local method-named keys | UA-03 answer | §8.7 |
| OPEN-ID-04† | DSC σ_R for amorphous thermoplastics (C125; §8.7) | evidence | σ_R-unstated for ER-V; ER-E1 reports a declared bracket and its sensitivity | §8.7 | G-ID-04 |
| OPEN-ID-05† | The Tg convention ASTM E1640 prescribes [U] (§8.7) | evidence | DMA family, convention unknown | Read the pinned standard text (OPEN-GYM-01) | §8.7 |
| OPEN-CLM-02† | Joint multiplicity across regimes: Holm over CP p-values, or e-BH over e-values (§6.9) | evidence | Bonferroni over CP tests (valid under any dependence) | §6.9 | G-CLM-05 |
| OPEN-CLM-03† | ADR-004 (deny-all until a `ReceiptStore`) vs D-005 (K-VER at M0) (§7.7) | operator | D-005 with in-memory recomputation receipts; a strict ADR-004 reading defers K-VER to the M1 receipts-only `fchem-ledger` (ADR-016.5) | ADR-004 as amended (§7.1) | M0 |
| OPEN-CLM-04† | Validated-colour v2 admission refuses typed axes; FrankenSim `corpus` refs do not resolve (§6.9) | maintainers | ER-V regimes on untyped SI box axes plus exact categorical joins; L4 corpus refs resolve against `fchem-vv`'s fs-vvreg datasets | Upstream ask if insufficient | §6.9 |
| OPEN-CLM-05† | p0 per regime (§6.9) | evidence | 0.8 (C132) | §6.9 | G-CLM-05 |
| OPEN-CLM-06† | `AN-###` is not in R1 §3.1 (§11.4) | operator | Use `AN-###` locally; §0.3 adds it | Closed by the §0.3 prefix row | §0.3 |
| OPEN-DUR-02† | Interim owner of condensed-phase kinetics (D-007; X-R1-1; §9.8) | maintainers | No local rate-law algebra | §9.8 | M2 |
| OPEN-DUR-03† | Thresholds and duty definitions (OPEN-OWN-11; §9.8) | owner (OPEN-OWN-11) | Bounds only; Indeterminate | Owner ruling | §9.8 |
| OPEN-DUR-04† | Power of the Ea-trend, shift-consistency and TTS-shape detectors (C143; §9.8) | evidence | They may add flags, never clear one | §9.8 | §9.8 |
| OPEN-DUR-05† | Transfer of polypropylene Ea values to PU (C141; §9.8) | evidence | A planted-defect fixture only, never a PU prior | §9.8 | §9.8 |
| OPEN-RUNG-01† | W7 parameter source (§17.7) | §17.7 | TraPPE dev-only fixtures; OpenFF Sage if shipping is needed | §17.7 | Months 2–6 (G-RUNG-07) |
| OPEN-RUNG-07† | Local Flory–Huggins with chain length N (UA-08; §19.3) | maintainers | No local FH phase-equilibrium solve; χ from δ as a Rank screen only; partition coefficients from measurement or refused | UA-08 answer | §19.3 |
| OPEN-RUNG-08† | Whether "8 cores" covers GPU use (C097; §17.7) | owner (OPEN-OWN-02) | CPU only | Owner ruling (as OPEN-SUB-09) | §17.7 |
| OPEN-RUNG-10† | Source of conversion p (§15.4) | evidence | Declared input with interval; no cure-kinetics prediction | §15.4 | §15.4 |
| OPEN-RUNG-11† | May printed van Krevelen and Bicerano tables be extracted under T-FACTS? (OPEN-OWN-13; §14) | counsel (OPEN-OWN-13) | No scraped textbook table is bundled; users may load local packs; every transcription passes the two-source rule (G-VV-CGO-03); Joback table rights take the same default | Counsel answer | §14 |
| OPEN-RUNG-12† | MD Tg descriptor graduation (§17.7) | evidence | Descriptor only | §17.7 | §17.7 |
| OPEN-RUNG-13† | SRM portfolio cap value (DR-X3-16; §18) | operator | X3's ≤ 2 active lanes before month 24, the stricter value | Operator ruling (see OPEN-PORT-01) | §18 |
| OPEN-GYM-10† | S-expression syntax for the Study IR (§26.2) | design | JSON only until it round-trips with identical semantics | A round-trip test | §26.2 |
| OPEN-GYM-11† | Rule-pack citations (§25.5) | design | An unsourced rule is not admitted | §25.5 | §25.5 |
| OPEN-GYM-12† | Shadow worlds and law cards (§27.3) | design | A Shadow world may not share a law card with the candidate chain | §27.3 | §27.3 |
| OPEN-GYM-13† | Manufacturing tolerance values for `forall-tol` (§25.3) | owner or process | `forall-tol` not evaluated; "robust-satisfied" never printed | Owner or process values | §25.3 |
| OPEN-WEDGE-01† | Move a minimal `fchem-rung-network` to M1 (D-002; §37.8) | operator | Network stages `Absent` until the crate's row; decided by ADR-016.3 (§44.3) | Closed by ADR-016.3 | Month 2 |
| OPEN-WEDGE-02† | The skin analog for contact protocols: effusivity, temperature, pressure, contact area (E090; §38.9) | owner | Authored semi-infinite analog declared on the card; outputs labelled "skin-analog"; no comfort or perception claim | §38.9 | §38.9 |
| OPEN-WEDGE-03† | Session duty for sustained absorption: flux, duration, rest interval, return ambient (§38.9) | owner | Report Q(t) and time to exhaustion over a declared flux grid; no verdict | §38.9 | §38.9 |
| OPEN-WEDGE-04† | The plateau-eligibility rule for using network theory at the use point (§39.13) | evidence | Only with a measured in-band DMA trace showing the plateau | §39.13 | KILL-RUNG-08 |
| OPEN-WEDGE-05† | Probe tack as the operational stand-in for perceived stickiness (C070; §39.13) | owner | Every verdict labelled "instrumental tack"; a panel endpoint is a separate owner requirement | §39.13 | §39.13 |
| OPEN-WEDGE-06† | Adopt a third flagship (§37.8) | owner | None adopted; §37.6 stays illustrative | Owner ruling | §37.8 |
| OPEN-WEDGE-07† | A moisture shift for foam viscoelasticity in `fchem-laws` (C085, C090; §38.9) | evidence | Humidity-dependent viscoelastic outputs refused; not built before dry-against-humid data exist | Dry-against-humid data | §38.9 (PROT-CS-03) |

### 53.2 The owner-ruling packet: OPEN-OWN-01 … OPEN-OWN-14

**DESIGN.** One packet goes to the owner in week 1, in meta §6 order (what each answer unblocks, C152), with the
session's additions (D-001, D-002, D-015); no robust move waits on it (C150). Defaults are the meta synthesis's except
OPEN-OWN-04 (ADR-018) and OPEN-OWN-09 (ADR-016). Maintainer questions run in parallel through the owner (ADR-019) and
are listed in OPEN-OWN-14. OPEN-OWN-02 and -04 are expanded below the table.

| ID | Question (source) | Why it matters | Default while unanswered | What changes under each answer | Deadline |
|---|---|---|---|---|---|
| OPEN-OWN-01 | Approve the FrankenChemistry Cargo workspace and probe crate under `~/projects/franken_chemistry` (C059; C152 item 1) | rch refuses consumers outside `~/projects` (C059); every Tier A pin (R001), G-WK-00 (R002) and G-SUB-01 wait on it | Nothing builds; planning, data searches, the licence survey and upstream asks proceed | Yes → the week-1 receipts run (G-SUB-01…03, G-WK-00, the X-R1-8 metadata check, the Apple-silicon timing receipt). No → the program is a plan and a data survey, and every month-2 gate reaches its date unmeasured and fires under E036 | Week 1 |
| OPEN-OWN-02 | Does RULE 1.1 bind FrankenChemistry; does a chain of runs count as one run; copy the rule into `franken_chemistry/AGENTS.md` (D-001; C096, C113) | It sets every MD budget, gym envelope and CI job (OPEN-VV-12) | Binding; a hard cap in `fchem-runtime`; retries and resumes charged cumulatively; no chained campaigns | See below | Week 1; at the latest month 2 |
| OPEN-OWN-03 | Does "leverage and expand FrankenSim's materials database" mean (a) data lands in FrankenSim's corpus via upstream asks or PRs, (b) a sealed FrankenChemistry matdb-format corpus, or (c) a hybrid staging corpus emitted through the public fs-matdb API, then upstreamed? (C030; X001) | It fixes pack layout and the emitter. **FACT (X001, rejected claim):** no owner ruling governs FrankenChemistry's data location | A local sealed `data/chemdb`, a destination-agnostic emitter (ADR-019) and a replicated licence gate (C022); nothing under `frankensim/data/matdb/` (NL-03) | (a) → FrankenSim's xtask and maintainer coordination (C028), pack PRs via the owner. (b) → the default becomes permanent. (c) → the emitter runs xtask-equivalent checks and stages packs upstream | Month 2 (G-WEDGE-00) |
| OPEN-OWN-04 | The meaning of "bottom-up", asked with the MD lane (C116) and the dependency policy (C044) (C041) | It decides whether molecular crates sit on the critical path | ADR-018 (below) | See below | Requested week 1; latest month 6 |
| OPEN-OWN-05 | "Cooling": initial cool touch (effusivity, q_max, the contact transient near 1 s) or sustained heat absorption (latent capacity)? (C095) | It decides J-A's scored observable and whether the homogenised contact model is fit for purpose; homogenised contact near 1 s is unestablished (C111, C112) | Score both, labelled separately; neither is called "cooling" (`J0-touch`) | Sustained → the latent-capacity journey on existing modules (C079) becomes J-A's primary score. Initial touch → a measured contact transient precedes any use of the homogenised model (C112) | Month 6 |
| OPEN-OWN-06 | Which partner, open raw-data repository or owner-run lab supplies independent, method-matched, raw-retained measurements in one regime, or is the Estimated ceiling accepted? OPEN-OWN-LAB: a bounded coupon batch (B5: about $5K–$15K [U], 6–10 coupons with DSC, effusivity, DMA and 85 °C/85% RH aging, raw CSVs and calibration certificates) (C149, C003; DR-X2-04) | It decides whether any claim above Estimated, or any value claim, is possible: promotion needs ≥ 14 independent clusters with zero failures at p0 = 0.8, and about 30–37 for 80% power (C149; D-004) | Accept the ceiling; wet-lab spend zero; the highest honest rung is "Estimated, benchmark-scored" (C121) | Source named → a raw-retained corpus (MVC-2) and an L4 attempt at G-WEDGE-03. Lab funded → network rungs built in time for the batch (D-003). Neither, and the searches return zero → the D-003 freeze branch | Month 3 |
| OPEN-OWN-07 | Ratify or amend the five-item loss ordering that weighs posture against scope (C001) | It weighs every recommendation (R001–R013) and the build order, and is a lead-agent HYPOTHESIS | The MOR weighting | Ratified → it stands. Amended → R001–R013 are re-ranked and the build order re-checked | Month 2 |
| OPEN-OWN-08 | Horizon: 24 months (B5) or 36 (ADR-017)? (X-R1-5; D-015) | A DUR4 claim needs ≥ 59 representative units observed through its stated horizon (DR-X1-8); a horizon H in a 36-month plan needs units in exposure by month 36 − H | No DUR4 claim within the plan | 36 → M5 and M6 run, and DUR4 at month 36 only if OPEN-OWN-06 supplies the units in time. 24 → the plan ends at M4 with DUR2/DUR3 forecasts at most | Month 6, with OPEN-OWN-06 |
| OPEN-OWN-09 | Keep R1's separate crates on a dependency-closed schedule, or take the X-R1-6 merges (polymer into molgraph, wire into claim, fsim-client into runtime, the cli hosted in gym), reaching 15 by month 6? (X-R1-6; D-002) | **FACT (D-002):** `J0-touch` needs 12 crates plus the worker and both journeys need 13; with the merges, 9 and 10. Merging saves crates now at a later refactor cost | ADR-016: separate crates, dependency-closed, with KILL-PORT-02 and the 14-day freeze (the meta default preferred merges; ADR-016 binds) | Merges → the §44 schedule shrinks and gate owners are renamed; the gate set is unchanged. Separate → the default holds | Month 2, before any crate beyond the month-2 list |
| OPEN-OWN-10 | The coating's polyol and crosslinker class; the foam's PCM type, capsule size, nucleating agent and contact-layer latent capacity. Capsule damage under cycling is a measurement (H005), not a ruling (C092, C094) | Polyol class gates the hydrolysis chain: polyester-PUD binders turned tacky while a crosslinked ether-PU showed negligible cleavage within a year (C092) | Ester and ether as separate families; all PCM chains carried | Ester → hydrolysis is a first-class chain (C064). Ether or carbonate → plasticization and organics uptake dominate (C065, C066). A PCM specification narrows J-A to its dominant chain | Month 6 |
| OPEN-OWN-11 | Thresholds and duty distributions for tack, cooling, compression set, lot tails and retention (IW-21) | Without them no pass/fail verdict exists; B4 found none specified | Conditioned endpoints with bounds; verdicts Indeterminate; no conformance verdict | Given → task files carry binary requirements, and verdicts turn binary where the evidence suffices | Month 6 (the first J-A/J-B task files) |
| OPEN-OWN-12 | Extrapolation below the lowest tested temperature: an explicit no-claim, or allowed as Estimated? (C042) | FrankenSim's rules cap an extrapolated life at Estimated but do not forbid it (C042) | No-claim; regime-bounded comparisons only | Allowed → forecast objects carry `Estimated` with C142's detector-power reporting; "service life" is still never emitted (MR47) | Month 6 |
| OPEN-OWN-13 | (a) May TraPPE values be transcribed and shipped? (b) Does FrankenSim's MIT + OpenAI/Anthropic rider (`frankensim/LICENSE`) restrict external distribution of binaries or MCP tools (OPEN-OWN-RIDER)? (c) May T-FACTS tables be extracted from van Krevelen and Bicerano? (d) PI1070's data licence (data under a code licence)? (e) PolyMetriX's upstream terms? (D-012; OPEN-B7-LIC; DR-X2-13, -14; C133, C139) | They decide what ships. **FACT:** the TraPPE home page states no licence for its parameter tables (D-012) | TraPPE only as dev-only fixtures, never shipped; OpenFF Sage (CC-BY-4.0 per B7; its fit for n-alkane PCM liquids [U]) as the shippable alternative; internal use only under the rider, with open packs kept apart from rider-licensed code; T-FACTS tables quarantined; PI1070 for ρ, c_p and k only; PolyMetriX at dataset-level T-OPEN with the lineage audit | Each item moves named packs between T-OPEN, T-FACTS, T-QUARANTINE, shipped and dev-only; a TraPPE clearance moves the W7 pilot's parameters into a pack | (c), (e) month 1 (MVC-0 freeze); (b) month 6, before any external sharing; (a) before the W7 parameters leave dev-only |
| OPEN-OWN-14 | Maintainer asks, routed through the owner: UA-07/UA-08 (condensed-phase autocatalytic hydrolysis; Flory–Huggins with chain length in fs-thermochem), LawNode versus `fchem-laws` adapters, the Tg key form (UA-03), typed observation methods (UA-01) (C004; D-007; X-R1-2, X-R1-7) | **FACT (D-007, check by cc_3):** fs-thermochem binds integer-order elementary reactions with explicit catalysts, but every species needs a NASA-9 entry, reversible channels assume a gas-style concentration standard and fractional-order global laws are excluded, so the coating lane has no executable kinetics until the maintainers answer; the relevant items have been idle since 2026-10-16 (C004) | No local rate-law algebra (ADR-010); mechanism claims only as `MechanismDiscrimination` or `Ordinal` from measured rates; time integration at L3 in the worker; `fchem-laws` adapters, with LawNode only where a `ConstitutiveGraph` consumer exists (ADR-011); local method keys that re-key losslessly; NL-01/05/08 in place of UA-01 | Accepted → upstream placement and graduation. UA-07/08 declined → the owner chooses between a graduation-labelled local evaluator and no coating kinetics (D-007). LawNode preferred → adopted only where a consumer exists | Filed week 1; answer by month 6, before the M2 coating-kinetics work |

**OPEN-OWN-02, expanded.** **FACT:** the rule's literal home is `frankensim/AGENTS.md:127-144` (≤ 16 GiB, ≤ 8 cores,
≤ 1 h per run, builds and tests included); its wording covers every host; no copy exists in `franken_chemistry/`.
Under each answer: *binding, chains disallowed* → MD stays at W7-class single runs. *Binding, chains allowed* → MD
descriptors become campaign-lane jobs, each chain charged to its lane's envelope (stepwise Tg needs 8–74 runs per
replica; a Bujok-type diffusion study needs 234 or more, C113). *Not binding* → the owner states the replacement
envelope in writing, and every budget row is re-derived from it.

**OPEN-OWN-04, expanded.** *Question:* does "bottom-up" mean (i) atoms and molecules upward, with a molecular layer
mandatory on the v1 critical path, or (ii) mechanism- and physics-first, with molecular methods entering as per-slot
parameter sources? Should an MD method be carried regardless of budget, as a research lane (C116)? Are non-Franken
crates admissible under an owner-approved allowlist, or does "Franken-only" bind direct dependencies (C044)?
**FACT:** the owner's exact words were not inspectable (C041).
- *Default (ADR-018).* The full ladder is designed and on the roadmap. The critical path is middle-out. SR3 and SRM
  are gated campaign lanes with budget envelopes. MD and QM compute run only inside RULE 1.1 envelopes until
  OPEN-OWN-02 rules. Runtime dependencies are Franken-only.
- *The arithmetic the owner should see* (D-001, check by cc_3). B2's 4.4/20/44 ns/day are 30,000-atom all-atom
  figures on a 32-core reference box. At 8 cores, assuming optimistic linear scaling, that is 1.1/5/11 ns/day, or
  0.046/0.21/0.46 ns per one-hour run, so W1+W2+W3 (645 ns per candidate) needs about 1,400 to 14,000 one-hour runs.
  A W7 united-atom liquid gets about 1.4/6.3/14 ns per run, and B2's 150 ns W7 melting run needs about 11 to 110
  hours. Only a W7 density/timing pilot fits one run; a direct E′(1 Hz) is 7.5–8.2 decades beyond one run (C107).
- *(ii):* the default holds.
- *(i), chains allowed under OPEN-OWN-02:* `fchem-rung-md` moves from M3 to M1 by ADR, with KILL-PORT-02 restated for
  it; C113's schedule and C115's mixed-precision kernel become prerequisites; the MD lane consumes campaign budget at
  the run counts above. Authority still comes only from per-slot admission (G-RUNG-06), and the flagship critical path
  keeps its mesoscale physics, because that is where the decisive quantities sit.
- *(i), chains disallowed:* molecular crates sit on the critical path but can deliver only W7-class quantities. Every
  flagship quantity an MD route would serve becomes a typed refusal naming the envelope that blocks it, and the owner
  is asked again with that list.
- *C116 yes* → an MD research lane under the program-owned portfolio cap (OPEN-PORT-01); *no* → no MD compute in v1,
  and the SR3 design stays on the roadmap (ADR-015). *C044 allowlist* → pinned numeric crates become available to
  molecular lanes; *Franken-only* → molecular numerics are native.
- *Deadline.* Requested week 1; the latest useful answer is month 6, before G-WEDGE-01 freezes the M2 creation list.

### 53.3 Silence, and failure modes of the OPEN register

Every default is fail-closed, so an unanswered packet leaves the program honest but narrow: middle-out tooling,
Estimated claims beside nulls, refusals that name their deciding measurements, molecular lanes that never leave
RULE 1.1, and no DUR4 (RISK-23). The register can fail in the same three ways as the gauntlet:
- **Ceremony:** OPEN rows multiply while none closes. Each phase review lists every OPEN past its deadline and every
  OPEN-OWN item still governed by its default, so the owner sees what silence has decided.
- **Decisions that never fire:** a default quietly becomes permanent. Rule 4 records it as a default, not a decision;
  nothing closes without an ADR.
- **Liveness rot:** a closed item whose evidence has moved. Rule 5 opens a new row against the superseded ADR, and the
  cheapest decisive step stays attached so the item is re-run, not re-argued.

# PART IX — DELIVERY (Hood, Journeys, Owner)

> **Integration placeholder.** Part IX (§54 milestones M0–M6, §55 work packages, §56 the first beads) is being
> drafted and replaces this block before review round R1 closes.

# APPENDICES

The appendices are reference material. Parts 0–IX carry the argument; each appendix collects one register in full so
that an implementer can check an ID, a formula, a verdict or a licence without opening the planning artefacts. Labels
follow §0.1 (**FACT**, **DESIGN**, **HYPOTHESIS**, **TARGET**, **OPEN**, **[U]**). Session paths are relative to
`/Users/jemanuel/projects/franken_chemistry/planning/brenner/` unless stated.

## Appendix A · Glossary

<!-- generated by tools/gen_glossary.py: 130 terms -->
130 terms: R1 §5's 62 (meaning kept; 5 corrected or extended, marked †) and 68 added
chemistry, materials and plan terms (marked ⁺).

| Term | Definition |
|---|---|
| **2K polyurethane (2K PU)**⁺ | Two-component PU: a polyol part and an isocyanate part mixed at a stated ratio before application; the usual soft-touch coating chemistry (E041 [U]). |
| **Accelerated aging**⁺ | Exposure at raised T or RH to shorten test time. Extrapolation assumes one unchanged mechanism (E042 [U]); a hot window overstated 25 °C life 50–332× in C141's two-channel case (App. E.14). |
| **AdmissionVerifier** | The upstream trait that turns receipts into `AdmittedColor`. FrankenSim's default `NoAdmissionVerifier` is deny-all; the only FrankenChemistry impl is in `fchem-admit` (ADR-004). |
| **AdmittedColor** | fs-evidence's capability-gated positive-evidence handle (private fields, one constructor `from_receipt`); here minted only by `fchem-admit` (§7.1). |
| **Anchor** | A measured in-family observation with stated uncertainty, used as the base of a computed delta. |
| **AnchoredContrast** | A claim form: anchor plus a computed same-protocol difference with a joint band; never a back door to authority (DR-X4-3). |
| **Arena** | `fchem-arena`: tasks, requirements, verdicts, scoring and null comparators; runs no physics (ADR-009). |
| **Arrhenius law**⁺ | k = A·exp(−E_a/RT); shift ln a_T = (E_a/R)(1/T − 1/T_ref); E_a in J/mol (App. E.7, E.14). |
| **asupersync** | The suite's async runtime (regions, cancel → drain → finalize, budgets, lab runtime); 0.7.0, one package id per workspace (INV-SUB-03). |
| **BigSMILES** | A stochastic-object extension of SMILES for polymers (repeat units, bonding descriptors `[$]`, `[<]`, `[>]`); omits MWD, index and history (B7 §0.2). |
| **Blooming**⁺ | A low-molar-mass additive or oligomer migrating to the surface and forming a visible or tacky layer [U]; tracked as the non-volatile migrant state (C067; MOR H004). |
| **Campaign lane**⁺ | A gated, budgeted roadmap lane (SR3, SRM-*) that is off the critical path until its admission gate passes (ADR-015). |
| **CandidateDesign** | `(FormulationId, ProcessRouteId)`, the optimiser's unit; edits are realizable inputs only. |
| **CIF**⁺ | IUCr Crystallographic Information File 1.1/2.0: unit cell, symmetry operations, fractional coordinates, occupancy; a `fchem-io` subset that arrives with a consumer (D-009). |
| **Claim passport**⁺ | The uniform record carried by every number: value, authority, form, domain, determinism, provenance, blockers, cheapest promotion step (IW-03; §29.4). |
| **ClaimClass** | fs-evidence's closed 8-class taxonomy; never extended locally (a contrast maps to no class; UA-14). |
| **ClaimForm** | What a claim asserts: Prior, Ordinal, AnchoredContrast, Absolute, MechanismDiscrimination or NoUsefulBound (§6). |
| **ClaimOrigin** | Computed, Calibrated or Measured; only Measured can back a positive colour. |
| **Clopper–Pearson bound**⁺ | Exact binomial confidence bound; with n of n successes the one-sided lower bound is γ^(1/n) (App. E.16; C130). |
| **Closure** | A crate's transitive normal-dependency set; the basis of the Tier A/B split. |
| **Coarse-grained (CG) model**⁺ | Groups of atoms lumped into beads to reach longer times and larger systems; the SRM-CG lane (§18.2). |
| **Color** | fs-evidence's *declared* colour (Verified / Validated / Estimated); publicly constructible, never authority. |
| **Competing channels**⁺ | Parallel degradation reactions with different activation energies; the low-E_a channel dominates at service temperature (C140, C141; App. E.14). |
| **Compression set**⁺ | Permanent thickness loss after compression at stated strain, dwell and temperature, read after stated recovery. Each method family is its own key (ISO 815-1 vs ISO 7214/8067; DR-X1-11); ASTM D3574 for PU foam (E094 via C086). |
| **Constitutive-v1** | The matdb pack family for arbitrary law ids and parameters with validity axes (≤ 128 models × ≤ 128 parameters, ≤ 32 axes). |
| **Contact temperature**⁺ | Interface temperature when two bodies touch; for ideal semi-infinite bodies T_c = (e₁T₁ + e₂T₂)/(e₁ + e₂). Keys `contact_temperature`, `contact_heat_flux` (App. E.11). |
| **CorpusSeal** | A hash over the admitted packs binding pack id, content hash, kind, origin, role and wire version (DR-X3-10). |
| **Crosslink density (ν_e)**⁺ | Moles of elastically effective strands per volume, mol/m³; M_c = ρ/ν_e. `crosslink_density_effective` is observed or predicted, never an action (DR-X1-6). |
| **Cx** | `asupersync::Cx`, the capability context; named only in `fchem-runtime`, `-fsim-client`, `-ledger`, `-gym`, `-cli` (INV-SUB-04). |
| **Dahlquist criterion**† | Adhesion-literature screen: pressure-sensitive tack appears when G′ at about 1 Hz falls below roughly 0.1 MPa (E040 [U]). Here a labelled Rank screen and covariate only; never tack acceptance, never a discard (D-006). |
| **Deny-all** | The fail-closed authority state: no positive colour is minted. |
| **Determinism class** | The declared reproducibility scope of a result; the weakest owner wins (§45). |
| **DFT**⁺ | Density functional theory, an electronic-structure method; a native DFT engine is rejected (B7); PySCF is an offline oracle (App. I). |
| **DMA**⁺ | Dynamic mechanical analysis: oscillatory deformation giving E′, E″ and tan δ versus frequency and T. Tg from tan δ peak, E″ peak or E′ onset are separate keys (§8.2). |
| **DPD**⁺ | Dissipative particle dynamics: soft-bead coarse-grained particles with conservative, dissipative and random pair forces [U]; part of the SRM-CG lane. |
| **DSC**⁺ | Differential scanning calorimetry: heat flow versus T at a declared rate; gives Tg midpoint/onset, latent heat and melting/crystallization onsets. |
| **DUR0–DUR4** | The durability ladder, from structure only (DUR0) to duty-cycle reliability via fs-govern CR-07 (DUR4; ≥ 59 units through the horizon). |
| **Durability forecast**⁺ | A registered, scored forecast object at a stated checkpoint; never a "service life" (MR47; C143; §9.7). |
| **e-process**⁺ | A nonnegative test supermartingale giving anytime-valid tests; fs-eproc's `BettingEProcess` and `BernoulliMixtureCs` (App. E.17; C130). |
| **E006** | FrankenSim's ownership rule for chemistry (fs-thermochem owns species, kinetics algebra, EOS; INV-SUB-02). |
| **Effusivity**† | Thermal effusivity e = √(kρc_p), W·s½·m⁻²·K⁻¹; sets the contact temperature and early heat flux on touch (App. E.11). |
| **Endpoint contract** | The method, mandatory axes, units and band that define a decision quantity. |
| **Enumeration ratchet** | FrankenSim's frozen counts of fs-material/fs-couple surface items (`*_with_*`, `*Candidate`, `*Error`); increases are refused (E009). |
| **Equivalent weight (EW)**⁺ | Mass per mole of reactive groups, g/eq: EW = 56 105 / OH# for polyols; EW_NCO = 4 201.7 / NCO% (IW-05; atomic weights [U]). |
| **ER-N / ER-E0 / ER-E1 / ER-V** | Claim evidence rungs: NoClaim; Estimated unscored; Estimated benchmark-scored; Validated(regime, dataset) (MOR R005; C121). |
| **EstimatedDeclaration** | A newtype that can hold only `Color::Estimated`; carried by every computed or virtual record. |
| **Evidence<T>** | fs-evidence envelope: value plus numerical, statistical and model evidence slices and provenance. |
| **ExposureHistory** | Ordered environmental segments (T, RH, medium, strain, recovery); order-sensitive (wet→hot ≠ hot→wet; G-ID-01). |
| **extXYZ**⁺ | Extended XYZ (ASE): lattice, pbc, per-atom properties, energy, forces, stress, streaming frames; arrives with `fchem-rung-md` (D-009). |
| **FCHEMWK** | The worker wire frame, v1, in `fchem-wire` (ADR-007). |
| **FD row** | A dependency-ledger entry for a consumed suite crate (Appendix F; §41). |
| **Five Explicits**† | FrankenSim's rule that **units, seeds, budgets, versions and capabilities** are mandatory fields of every op, never implicit (FrankenSim plan P10, §11). Corrected from R1 §5, which listed FrankenScript operation properties (§29.3). |
| **Flip probability** | P(an ordinal claim's order is wrong); stated only with calibrated errors. |
| **Foil material**⁺ | A deliberately degenerate or over-capable reference (aluminium block, glassy coat, liquid PCM slab) scored against a task to expose spec loopholes (IW-04; §28.1). |
| **Force field**⁺ | A parameterised classical potential (bonds, angles, torsions, Lennard-Jones and Coulomb terms). Licences differ by family (App. I); TraPPE is dev-only (D-012). |
| **Functionality (f)**⁺ | Reactive groups per molecule. The gel point uses weight-average f_w; using the number average is planted defect G-VV-CG0-11. |
| **Gap ladder** | The deterministic per-requirement evidence-purchase order; the default before VOI (DR-X4-6). |
| **Gauntlet** | The chemistry verification tiers CG0–CG5, CGX, CGR, CGO (§48). |
| **Gel point**⁺ | The conversion at which an infinite network first forms; Flory–Stockmayer gives it from weight-average functionalities and the stoichiometric ratio r (App. E.1). |
| **Gibson–Ashby scaling**⁺ | Power laws for cellular-solid properties versus relative density ρ*/ρ_s, different for open and closed cells (E039 [U]; App. E.9). |
| **Git-rev pin** | An exact `rev =` dependency; the Tier A consumption mode (ADR-012). |
| **Glass transition temperature (Tg)**⁺ | Range where an amorphous polymer turns from glassy to rubbery. It depends on method, rate and history (C122, C123): DSC and DMA values are distinct keys, never pooled without a transfer model (C124). Composition laws: DiBenedetto (cure), Fox (blends), Gordon–Taylor (water, plasticizer) (App. E.4–E.6). |
| **Group contribution (GC)**⁺ | A property estimated as a sum of tabulated structural-group contributions (van Krevelen/Bicerano style); SR1a. Reproduction rights of printed tables are [U] (OPEN-OWN-13). |
| **Hashin–Shtrikman bounds**⁺ | Tightest bounds on the effective conductivity of an isotropic two-phase composite from volume fractions alone; Maxwell–Eucken equals the lower bound (App. E.10). |
| **Hydrolysis**⁺ | Chain scission by reaction with water. Ester linkages hydrolyse under heat and humidity, possibly acid-autocatalysed (E041 [U]); condensed-phase rate laws are UA-07. |
| **Hydroxyl number (OH#)**⁺ | mg KOH equivalent to the hydroxyl content of 1 g of sample; EW = 56 105 / OH# (IW-05). |
| **Independent acquisition commitment**⁺ | A record, not authored by the predictor, that fixes which specimens will be measured before a seal is scored (DR-X4-9; §27.3). |
| **Isocyanate index**⁺ | 100 × eq NCO / Σ eq active H (OH, NH, water at 9.008 g/eq, since one water consumes two NCO) (IW-05; convention [U]). |
| **J0-touch / J0-network**⁺ | The first public journeys: a PCM coupon through `PcmComposite` and fs-thermal; PU stoichiometry → gel point, w_sol and plateau bracket, Rank-capped beside R∅ (§37). |
| **Journey** | A flagship end-to-end path stored as data in `data/journeys/` (§37). |
| **Kendall τ**⁺ | A rank correlation; under the null its SD is √(2(2n+5)/(9n(n−1))), 0.2887 at n = 8 (D-004; App. E.18). |
| **Kinetic Monte Carlo (kMC)**⁺ | Stochastic integer-count simulation of network formation; SR1b's non-ideal bracket (cyclization, side reactions) (§15.2). |
| **Kinetics algebra** | Rate-law forms, rate assembly, reversibility, falloff; owned by fs-thermochem and reached only through `fchem-thermo-bridge` (ADR-010). |
| **Knob-flip**⁺ | The smallest change of a controllable knob that flips a requirement margin, in formulator units, with side effects and chain authority (IW-13; §29.4). |
| **L1–L5** | FrankenSim capability maturity levels; L4 is the first where "validated" may be said; used verbatim (DR-X2-10). |
| **Lab round-trip kit**⁺ | Seal-bound lab requests with specimen nonces, raw-data templates, ingest by the same extraction rules, and data-to-card fitters (IW-09; §35). |
| **LawNode** | fs-material's `ConstitutiveGraph` node trait; 3 production impls, none in visco/phase/coating (DR-X5-8). |
| **MaterialStateId** | fs-matdb's (chemistry, phase, process, revision) card identity; specimen and history never enter it. |
| **Method-keyed property** | A property whose measurement method is part of its key (e.g. `tg_dsc_midpoint` vs `tg_dma_tan_delta_peak`). |
| **Microencapsulation**⁺ | PCM enclosed in micrometre-scale shells dispersed in a matrix; capsule size affects supercooling (C080); capsule damage under compression is a hypothesis (C083). |
| **ML interatomic potential (MLIP)**⁺ | A neural or kernel model fitted to QM energies and forces; the SRM-MLIP lane. MACE-OFF23 weights are ASL non-commercial and rejected (App. I). |
| **Molecular dynamics (MD), classical**⁺ | Integration of Newton's equations under a force field; SR3. Cost is counted in atom-steps per run (App. E.19). |
| **MR47** | FrankenSim's rule: no service-life prediction from one constitutive formula or one accelerated test (E007). |
| **MVC** | Minimum validation corpus, tiers MVC-0/1/2 (B5; §34). |
| **NCO content (NCO%)**⁺ | Mass percent of isocyanate groups in an isocyanate component; EW_NCO = 4 201.7 / NCO% (IW-05). |
| **NL rule** | A no-laundering invariant, NL-01…NL-08 (§7.4). |
| **NULL-0 / 1 / 2 / R**† | Mandatory comparators: NULL-0 nearest-card lookup; NULL-1 additive (rule of mixtures, Fox-only Tg); NULL-2 frozen scalars; NULL-R sourced formulator rules of thumb, scored only on rule-undecidable pairs (DR-X2-08; §25.5). |
| **ObservationRef** | A real measurement on a real specimen; a simulated trace never qualifies (NL-05). |
| **OPTIMADE**⁺ | A JSON:API standard for querying crystal-structure databases; spec CC-BY-4.0, provider data varies (B7). Offline import only, gated per provider licence. |
| **Parameter slot**⁺ | One named parameter of one consuming law, `SlotId = <consumer-crate>::<law>::<parameter>` (§12.2). |
| **PartitionLedger** | fs-vvreg's record of the discovery/confirmation split. |
| **PCM**⁺ | Phase-change material: stores heat as latent heat over a melting range (E043 [U]); capacity m_PCM × L (C077); modelled by the enthalpy method (App. E.12). |
| **Phase-field model**⁺ | Diffuse-interface continuum model in which an order-parameter field with gradient energy evolves [U]; the SRM-PF lane (§18.4). |
| **Planted defect** | A deliberately wrong fixture (PD-*) that a gate must fail; the honest version must pass (liveness). |
| **Plasticizer migration**⁺ | Diffusion of a plasticizer or oligomer within or out of a polymer, softening or depleting regions; the film-migration fallback of §16.4 (UA-23). |
| **Plateau modulus (G_N)**⁺ | Shear modulus on the rubbery plateau: G = ν_e·R·T (affine) or (1 − 2/f)·ν_e·R·T (phantom). Network theory gives it only there (INV-RUNG-11; C108, C109; App. E.3). |
| **Polyol**⁺ | A hydroxyl-terminated oligomer (polyester, polyether, polycarbonate) that reacts with isocyanate to urethane; class is an owner input (OPEN-OWN-10). |
| **pphp**⁺ | Parts per hundred parts polyol by mass; the foam recipe unit (IW-05). |
| **Prediction seal** | A prediction committed before its scoring measurement is acquired; needs an independent acquisition commitment (DR-X4-9). |
| **Probe tack**⁺ | A probe contacts the surface at stated pressure and time and is withdrawn at a stated rate; max stress and debond work are the no-tack acceptance keys (DR-X4-7). |
| **ProcessRoute** | Ordered process operations (cure, post-cure, foaming); hashed separately from the recipe. |
| **Prony series**⁺ | Sum-of-exponentials relaxation modulus (generalised Maxwell model) (App. E.8). |
| **ProtocolCard / ProtocolId** | A virtual-test procedure as data, and its content hash (§23). |
| **QSPR**⁺ | Quantitative structure–property relationship: a statistical or ML map from descriptors to a property; SR1a's competitor to GC (BET-07; DR-X3-03). |
| **R∅**⁺ | The data-only comparator: measured cards with existing continuum laws and no computed rung; every slot provider must beat it (H-B2-A residue). |
| **R002 probe** | MOR's one-crate Tier B compile probe (G-WK-00). |
| **RECONV** | The gate for moving Tier B in-process (G-WK-02); the union of all three families' conditions (D-011). |
| **RULE 1.1**⁺ | FrankenSim's machine law: no run may use > 16 GiB, > 8 cores or > 1 h; builds and tests count; larger runs need the owner's written approval (C096; D-001; §46). |
| **RunReceipt** | The record of what executed: inputs, state, versions, seed, determinism class, budget, outcome. |
| **Shadow Lab**⁺ | A lab-shaped synthetic backend with a sealed hidden-truth world; exercises seal → ingest → score; the verifier refuses its provenance (IW-08). |
| **SlotClaim** | A value for one parameter slot of one consuming law, with origin, form and granted permission (§12.3). |
| **SMILES / SMARTS**⁺ | Line notation for molecules / query patterns over them; an OpenSMILES subset is in `fchem-molgraph` from M0 (D-009). |
| **SMIRNOFF**⁺ | OpenFF's direct chemical-perception force-field format (`.offxml`), assigning parameters by ordered SMARTS; CC-BY-4.0 per B7. |
| **Sol fraction (w_sol)**⁺ | Mass fraction not attached to the infinite network, extractable by solvent; computed by the Macosko–Miller recursion (App. E.2); key `sol_fraction` with axes solvent, extraction time, method. |
| **SpecimenRef** | A physical or explicitly synthetic specimen's identity and lineage. |
| **SR0–SR3, SRM**† | Scale rungs: SR0 identity, SR1a group contribution/QSPR, SR1b network statistics, SR2 meso, SR3 classical MD; SRM-QM/-CG/-MLIP/-PF campaign lanes (ADR-014, ADR-015). |
| **StateCheckpoint** | A specimen state at a point in its exposure history. |
| **Storage / loss modulus, tan δ**⁺ | E′ (or G′) is the in-phase, E″ (or G″) the out-of-phase response to oscillation; tan δ = E″/E′. The coating readout is near 1 Hz at skin temperature (C074). |
| **Supercooling**⁺ | Crystallization on cooling starting below the melting temperature. Microencapsulated n-octadecane reaches about 26 °C at 10 °C/min (C080); `PcmComposite` cannot represent it (C082). |
| **Tier A / Tier B** | Git-rev-consumable, asupersync-free in-repo closures / Cx-bearing crates used only in the worker workspace. |
| **Tight-binding (TB)**⁺ | Approximate electronic structure (e.g. GFN2-xTB); median barrier error 2.673 kcal/mol, an 88× rate error at 300 K (C106); the SRM-QM lane. |
| **Time–temperature superposition (TTS)**⁺ | For thermorheologically simple materials a temperature change equals a time rescaling by a_T (E042 [U]); master curves are built by it and fitters test its validity (§36). |
| **United-atom (UA)**⁺ | CHₙ groups represented as single sites, about 0.1× the all-atom cost per site by B2's estimate (B2 §2.3); TraPPE-UA is the W7 pilot's model. |
| **UNMEASURED-KILLED / MEASURED-MISS**⁺ | A kill whose test never ran by its deadline (governance, E036) versus a powered test that failed (evidence); recorded separately (D-004). |
| **UsePermission** | SeedPrior, Rank, AnchoredDelta or AbsoluteThreshold; granted by `fchem-claim`, never declared by a provider. |
| **VOI** | Value of information (fs-voi); gated behind G-GYM-08. |
| **Wedge 1A / 1B**⁺ | B5's split first deliverables: 1A PCM thermal-touch and Tg coupons (months 0–6); 1B foam scaling and the coating mechanism screen (months 6–12) (B5, H-B5-E). |
| **WLF equation**⁺ | log₁₀ a_T = −C₁(T − T_r)/(C₂ + T − T_r), the Williams–Landel–Ferry shift above Tg (App. E.7). |
| **Work slot (W1–W7)**⁺ | A named molecular-simulation workload and the slot it could feed; only W7 (liquid density and timing) fits one RULE 1.1 run (§12.2). |
| **Worker** | `fchem-fsim-worker`, the separate-workspace, batched Tier B process (§43). |

## Appendix B · Brenner verdict register

**FACT.** Session `RS-20261127-how-should-frankenchemistry-be` tested 30 hypotheses in passes B1–B6 (B7 is a survey
with no hypothesis beads; its verdicts are Appendix I). Final states are the bead `state:` lines read with
`br list --json` in the session workspace (32 beads: Q-001, H-000 and the 30 below). Confidence is the bead's
`confidence:` line, which can differ from the pass's own table after adjudication.

### B.1 Passes, attackers and adjudicators

| Pass | Pivotal question | Author | Cross-exam (attacker) | Adjudication | DR rows |
|---|---|---|---|---|---|
| B1 | PQ-1 substrate and consumption | cc_1 | X5 (agy_1) | ADJ_cc2 | DR-X5-1…14 |
| B2 | PQ-2 scale ladder | cc_2 | X3 (cc_3; same family) | ADJ_cod1 | DR-X3-01…21 |
| B3 | PQ-3 the gym | cc_3 | X4 (cod_1) | ADJ_cc2 | DR-X4-1…13 |
| B4 | PQ-4 representation and durability | cod_1 | X1 (cc_1) | ADJ_cc2 | DR-X1-1…11 |
| B5 | PQ-5 wedge, data, pre-mortem | agy_1 | X2 (cc_2) | ADJ_cc3 | DR-X2-01…22 |
| B6 | Verification gauntlet (gap pass) | cc_1 | none | none | — |
| B7 | Prior art (gap pass, survey) | agy_1 | none | none | — |

### B.2 Hypotheses, final verdicts and roles

| H (bead) | Hypothesis | Pass verdict | After X and ADJ | Final · conf. | Role in this plan |
|---|---|---|---|---|---|
| H-B1-A `bb-9iz` | Lift-only: copy fs-* code with provenance | DOWNGRADE | UPHOLD | downgraded · low | Fallback only: KILL-SUB-01 (fs-qty macro path, UA-18), tiny numerics; never physics laws (§41) |
| H-B1-B `bb-w2k` | Full path consumption of L1 + L3 behind one airlock crate | DOWNGRADE | UPHOLD; supply-chain reason struck, skew reason narrowed (DR-X5-1/2) | downgraded · low | Later posture only through RECONV, G-WK-02 (§43.5; D-011) |
| H-B1-C `bb-iyg` | Upstream-first: rungs as new fs-* crates | KILL (Q1) | UPHOLD | killed · low | Graduation path only, UA-20 (§32) |
| H-B1-D `bb-mpy` | Closure split: consume the asupersync-free leaf, own chemistry, L3 off the main graph | SURVIVE (amended) | AMEND: V0 + 7 crates; input hashing; toolchain -08-31 first | survived · medium | Core posture: Tier A by exact git rev (ADR-012); FD-01…10 (§41) |
| H-B1-E `bb-c8i` | Process airlock: L3 in a FrankenChemistry worker workspace | SURVIVE (amended) | AMEND: typed trace frame; domain-trait adapters, not `LawNode`; no fs-matdb-store | survived · medium | The worker, `FCHEMWK` v1, `fchem-laws` (ADR-007, ADR-011; §43) |
| H-B2-A `bb-ky3` | Data-only ladder | KILL as architecture; comparator R∅ | BOTH-NARROWED (DR-X3-01) | killed · high | R∅: every slot provider must beat it (§12.5) |
| H-B2-B `bb-9z9` | Atoms-first full ladder, MD as workhorse | KILL as order; MD as targeted SR3 | BOTH-NARROWED (DR-X3-02/08) | killed · medium | Order killed; SR3 a gated campaign lane; W7 pilot, BET-09 (§17; ADR-015) |
| H-B2-C `bb-mxt` | Learned-first: QSPR/ML and MLIPs primary | KILL as primary; [M] emulator | BOTH-NARROWED (DR-X3-03/04) | downgraded · medium | Homopolymer Tg QSPR as GC competitor, BET-07 (§14.3); SRM-MLIP lane (§18.3) |
| H-B2-D `bb-5rv` | QM barriers decide durability | DOWNGRADE to [M] prior | BOTH-NARROWED (DR-X3-12) | downgraded · medium | SRM-QM within-family Ordinal prior after G-RUNG-08; BET-11 (§18.1; D-014) |
| H-B2-E `bb-rhm` | Middle-out parameter-slot ladder (third alternative) | SURVIVE (amended) | BOTH-NARROWED (DR-X3-19/20); value OPEN | survived · medium | The ladder: typed, state-keyed slots, sealed authority (§12; DR-X3-05/06) |
| H-B3-A `bb-v47` | Data-only gym over matdb cards | KILL as gym; null arm survives | UPHOLD; absence claim corrected | killed · high | NULL arms on every scored claim (§25.5) |
| H-B3-B `bb-5h8` | RL environment step (`VecEnv.step`) | KILL as unit; annex | UPHOLD | killed · high | `annex/fchem-gymnasium` only, behind KILL-GYM-05 (KILL-RLPROC) |
| H-B3-C `bb-9qn` | Standard-test protocol run on a virtual specimen | SURVIVE (amended) | AMEND: bind receipt and checkpoint; G′ not tack acceptance | survived · medium-high | The gym's atom (§22–§23) |
| H-B3-D `bb-olb` | Typed study IR | SURVIVE (amended) | AMEND: canonical AST, bounded worker opcodes; no fs-ir | survived · medium | `fchem-ir` JSON AST (§26.2; DR-X4-13) |
| H-B3-E `bb-7zf` | Anchored paired contrast as scored unit (third alternative) | SURVIVE (amended), downgraded at start | AMEND: separate magnitude gate; no `ClaimClass` mapping | downgraded · low-medium | `ClaimForm::AnchoredContrast`; G-CLM-01 (§6; DR-X4-3) |
| H-B3-F `bb-e4z` | Gym step as evidence purchase | SURVIVE | DOWNGRADE: fs-voi ranks caller-supplied value | downgraded · medium | Deterministic gap ladder first; VOI after G-GYM-08, BET-13 (§27.4) |
| H-B4-A `bb-5uk` | Material cards suffice | KILL | UPHOLD; coverage refuter only | killed · low | Matched-observation baseline (NULL-0) |
| H-B4-B `bb-4dm` | Structure suffices for absolute durability | KILL | UPHOLD, re-based on fs-matdb doctrine | killed · speculative | Structure gives priors and mechanism candidates only (§9.1) |
| H-B4-C `bb-l2c` | Recipe + one equivalent-age clock | DOWNGRADE | UPHOLD | downgraded · low | A scalar clock is a null challenger inside an admitted WLF window (§9) |
| H-B4-D `bb-xaq` | Specimen histories + mechanism comparisons (third alternative) | SURVIVE (amended) | UPHOLD + AMEND: `AdmittedColor` plan-wide; own verifier | survived · medium | Ordered `ExposureHistory`, `StateCheckpoint`; `fchem-admit` (§7, §24, §30) |
| H-B5-A `bb-roe` | Data-only baseline, no molecular layer | KILL | UPHOLD; add NULL-R (DR-X2-08) | killed · high | NULL-0, plus NULL-R on rule-undecidable pairs (§25.5) |
| H-B5-B `bb-xok` | Full foam flagship first | DOWNGRADE | UPHOLD | downgraded · high | Split at its seam: thermal touch first, foam scaling later (§38, §40) |
| H-B5-C `bb-x82` | Full coating flagship first | KILL | UPHOLD; no-aging network coupon a candidate (DR-X2-16) | killed · high | `J0-network` and the coating refusal journey (§39) |
| H-B5-D `bb-f3y` | Pure-substance informatics first | DOWNGRADE | UPHOLD; PolyMetriX CC-BY-4.0 confirmed | downgraded · high | MVC-0 calibration backbone; homopolymer scope only (§34) |
| H-B5-E `bb-zvu` | Coupon-first split-horizon wedge + licence firewall (third alternative) | SURVIVE (amended), high | AMEND; confidence lowered (DR-X2-18) | survived · medium | Program shape: wedges, firewall, MVC, kills (§34, §37, §54) |
| H-B6-A `bb-yq8` | Inherit G0–G5; chemistry tests ad hoc | KILL as sufficient | not cross-examined | killed · high | G0–G5 harnesses reused as dev-dependencies (§48.1) |
| H-B6-B `bb-twi` | Differential testing against external codes is primary | DOWNGRADE | not cross-examined | downgraded · medium | CGO lane: offline, convention-matched, never alone (§48.11) |
| H-B6-C `bb-i8i` | Consistency by construction suffices | DOWNGRADE | not cross-examined | downgraded · medium | Construct where possible, gate the residue (§48.3) |
| H-B6-D `bb-nh8` | Metamorphic relations are primary | DOWNGRADE | not cross-examined | downgraded · medium | CG3 with per-law domains (§48.6) |
| H-B6-E `bb-3yr` | Claim rows select gate batteries; a gate counts only while its planted defect fails (third alternative) | SURVIVE (amended) | not cross-examined | survived · medium | `fchem-claims.json`, liveness, 64 gate ids (§48.12, §49) |

**H-000** (`bb-cdm`, anomaly-spawned, *active*, speculative): bottom-up chemistry is compatible with FrankenSim's
evidence discipline when used for ranking, screening and mechanism discrimination. It is this plan's thesis, tested by
BET-01, BET-07, BET-08 and BET-14 (§1.5, §2). **Q-001** (`bb-uqo`, open) is the question of record.

### B.3 Disagreement register (D-001…D-015)

| D | Topic | Settlement | Plan effect |
|---|---|---|---|
| D-001 | RULE 1.1 as the run envelope for MD and the gym | RESOLVED on the arithmetic; scope OPEN (owner) | Binding on every run; retries charged cumulatively; only a W7 density/timing pilot fits one run (OPEN-OWN-02; §17.4, §46) |
| D-002 | First journeys and their timing | BOTH-NARROWED; order OPEN | Worker-free `J0-network` first; `J0-touch` when R002 passes, month 6 at the latest; coating refusal on the same contract (§37) |
| D-003 | Does missing flagship data stop rung construction? | OPEN | Branch at month 3 on the two data searches: series found / lab funded / freeze (§34.2; ADR-016.12) |
| D-004 | K1, sample sizes, meaning of missing data | RESOLVED (DR-X3-11, DR-X2-04, E036) | Frozen paired test vs R∅ and NULL-R; UNMEASURED-KILLED kept apart from MEASURED-MISS; "≥ 8" a search target (§15.4) |
| D-005 | When the verifier may admit anything | BOTH-NARROWED | `Verified` from model-free enclosures from M0; `Validated` deny-all (ADR-004 amended; §7) |
| D-006 | The modulus screen in tack logic | OPEN | G′ a covariate and a labelled Rank view; never discards, never accepts; probe tack decides (§23.4) |
| D-007 | Interim owner of condensed-phase kinetics | BOTH-NARROWED; interim OPEN | No local rate-law algebra; UA-07/UA-08 filed in week 1 (§19.2) |
| D-008 | Order of the coating mechanism models | OPEN | Three state variables in the first schema; moisture first as engineering order; no ranking before marker evidence (§39.2) |
| D-009 | Breadth and timing of interop formats | BOTH-NARROWED | SMILES/BigSMILES on the path; extXYZ with MD; CIF, OPTIMADE with a named consumer (App. I) |
| D-010 | Fallback when a git-rev pin is unavailable | RESOLVED against the shared tree; rch detail OPEN | FrankenChemistry-owned pinned clone; hash preflight as a drift tripwire (§41.5) |
| D-011 | Definition of RECONV | OPEN | One gate, the union of all three families' conditions (§43.4) |
| D-012 | TraPPE: transcribe or hold out | OPEN (counsel) | Dev-only fixtures; nothing shipped; OpenFF Sage the shippable alternative (§17.2) |
| D-013 | Which B6 gates are live at month 2 | RESOLVED as derived | All 64 rows published; each activates with its owner crate; K-B6-1 at month 6 (§48.14) |
| D-014 | Tight-binding in months 0–12 | RESOLVED (DR-X3-12) | No QM crate; one offline within-family test allowed for a blocked decision (§18.1) |
| D-015 | Durability calendar floor | RESOLVED (DR-X1-8 text) | The floor is the claim's stated horizon on ≥ 59 units; 36 months is one instance (§9.6; OPEN-OWN-08) |

### B.4 Session process record

| Item | Record |
|---|---|
| Roster | tmux `franken_chemistry--brenner`, model mix cc:3, cod:1, agy:1: cc_1 (SilverTiger), cc_2 (MistyLake), cc_3 (TanRidge), cod_1 (MaroonMouse), agy_1 (CreamFalcon); the lead Claude Code session was operator, not a pane |
| Phase 0–1 | Scope decision, skill inventory; the "already answered" falsifier was checked and did not fire (E046) |
| Phases 3–4 | Merged per pass (propose → refuter-first test → self-attack, forced third alternative): B1–B5 |
| Phase 5 | Cross-exams X1–X5; each attacker took a pass outside its own (X3 is Claude on Claude) |
| Phase 5b | Adjudications ADJ_cc2, ADJ_cc3, ADJ_cod1 (DR-X* registers, bead updates); gap passes B6 (cc_1), B7 (agy_1) |
| Phase 6 | Distillations `by_cc`, `by_cod`, `by_agy`; R1 (cc_2); disagreement register and meta-synthesis (cc_3) |
| Phases 7–10 | Not recorded in the session workspace; this plan is the downstream artefact (§0.6) |

**Degraded steps (FACT).** (1) Agent Mail timed out twice at 18:51Z; coordination used ntm-inbox and bead assignees.
(2) The squad pipeline needs mail acknowledgements, so phases ran on hand-written marching orders (`intake/MO-*.md`);
no pipeline run id exists. (3) B6 and B7 were never cross-examined or adjudicated; their beads carry no
`adjudication:` line. (4) The idea wizard ran before ADJ, B6 and B7 existed. (5) X-B2-1 timed MD at 64 threads, above
RULE 1.1's 8-core cap. (6) R1 was rewritten mid-pass (63 KB at 17:03, 48 KB at 17:12); the register re-ran its closure
checks on the 17:12 text with the same counts. (7) Several adjudicators judged their own family's passes (R1 states
its COI for B2, X2 and ADJ_cc2).

## Appendix C · Idea wizard 30 → 5 → 15

**FACT.** Source `planning/idea_wizard/IDEA_WIZARD_30_5_15.md`, phases 1–3 of the idea-wizard method, cutoff before
the adjudications, B6 and B7. Scales: Impact, Confidence, Effort 1–5; Score = I × C / E. Winnowing: hard cut on any 1,
threshold average 3, weighted rank (Useful ×2, Pragmatic ×2, Accretive ×1.5), merge components into stronger ideas,
then FrankenSim RULE 0.1 ("no validator for a validator") as a filter.

### C.1 The thirty

1. **IW-01 Journey-first spine.** One thin end-to-end virtual experiment per flagship on every merge. → #1
2. **IW-02 Authority by admission only.** No public type holds a raw positive `Color`; only `fchem-admit` mints. → #2
3. **IW-03 Claim passport.** One uniform authority/provenance/blocker record on every number. → #7
4. **IW-04 Spec audit with foil materials.** Degenerate foils find task loopholes before any campaign. → #5
5. **IW-05 Formulator-native units and recipe compiler.** OH#, NCO %, index, pphp with exact conversions. → #3
6. **IW-06 Datasheet-constrained grade ensembles.** Hypothetical structures for opaque grades. → cut; part to IW-10
7. **IW-07 Mechanism atlas and failure forensics.** Tack/softening mechanism cards with sign signatures. → #8
8. **IW-08 Shadow Lab.** Synthetic hidden-truth lab backend for the confirmation lane. → #14
9. **IW-09 Lab round-trip kit.** Seal-bound lab sheets, ingest, data-to-card fitters. → #4
10. **IW-10 Load-bearing-unknowns census.** Rank the unknowns that flip the most verdicts. → #10
11. **IW-11 Null arms with teeth.** Add NULL-R; flag contradictions; track bottom-up decision share. → #13
12. **IW-12 Flagship-faithful first gate.** A ≥ 8-member crosslinked-PU series as Wedge 1A's exit. → #6
13. **IW-13 Knob-flip explanations.** Smallest knob change that flips a margin, in formulator units. → #15
14. **IW-14 Screening funnel.** Cost-tiered 10⁶ → handful campaign shape. → cut (no rank-agreement records before M4)
15. **IW-15 Machine law in the runtime.** RULE 1.1 enforced by mechanism, cumulative over resumes. → #9
16. **IW-16 Malformed-falsifier monitor.** Standing share-of-decisions-changed telemetry. → absorbed into IW-11
17. **IW-17 Two-key curation.** Independent double extraction with deterministic diffs. → #12
18. **IW-18 Kill-criterion firing drills.** Every kill names a tripping input. → absorbed into IW-11 (plan-review
    rule)
19. **IW-19 Replay capsules from M1.** Self-contained bit-identical verdict capsules. → absorbed into IW-01
20. **IW-20 Use-profile (duty) cards.** Named reusable use scenarios. → absorbed into IW-04
21. **IW-21 Requirement templates with threshold elicitation.** Blank owner thresholds; bounds-only mode. → into IW-04
22. **IW-22 Semantic formulation diff.** Chemistry-level diffs in edit classes. → absorbed into IW-05 and IW-13
23. **IW-23 Formulator dossier.** One-page human report per candidate. → absorbed into IW-03
24. **IW-24 Upstream ask packets.** Patch proposals for FrankenSim maintainers. → cut (read-only; RULE 0.1)
25. **IW-25 Reference-material ladder.** Stated-uncertainty seed packs as parity fixtures. → cut; fixture in IW-01
26. **IW-26 Exact-derivative closed-form rungs.** One generic source for f64, intervals, duals. → absorbed into IW-13
27. **IW-27 Real-ingredient catalogue and reaction grammar.** Alphabet of real ingredients. → absorbed into IW-05
28. **IW-28 Authority map of the design space.** Where claims can mean something. → absorbed into IW-03, IW-10
29. **IW-29 Campaign console in frankentui.** Terminal UI. → cut (UI out of scope; revisit after M2)
30. **IW-30 Process-window robustness quantifier.** `forall-tol` over manufacturing tolerances. → #11

### C.2 The best five

1. **IW-01 Journey-first spine** (12.5). It attacks the top-ranked failure, PM-1 "breadth without a journey"
   (RISK-01), and trips the known seam defects (X1 I-1…I-9, X3 E-1…E-4, X5 E-2) on day one. Typed refusals count as
   green; no stubs (each step yields a quantity that was not an input); a crate absent from every receipt for 14 days
   freezes. Risk: an ossified toy journey; mitigated by the freeze and milestone hero protocols.
2. **IW-02 Authority by admission only** (12.5). Laundering becomes a type error: upstream `AdmittedColor` has private
   fields and one constructor, and the default verifier is deny-all (`admitted.rs:221,235`). One small crate, one lint
   (`check-color`) and a planted-forgery battery; it settles three passes' raw-`Color` conflicts with one rule.
3. **IW-05 Formulator-native design space** (10.0). Exact OH#/NCO %/index/pphp conversions, a real-ingredient
   catalogue and a recipe compiler; achieved state (ν_e, w_sol, M_c) is predicted, never an action (fixes X1 I-3). A
   recipe that forgets water under-doses isocyanate about fourfold (App. E.20).
4. **IW-09 Lab round-trip kit** (6.7, ranked above its score). The only route to "validated" and to measured matdb
   growth: seal-bound requests with specimen nonces, canonical raw-data templates mapped to fs-vvreg's fifteen fields,
   same-rule ingest, and DSC/DMA/WLF/PCM fitters with frozen regularization.
5. **IW-04 Spec audit with foil materials** (10.0). Before any campaign, foils (aluminium block, glassy coat, liquid
   PCM slab, PSA gel, zero-sol network) expose missing counter-requirements; adapted from robotics §24.20 (KILL-FOIL).

### C.3 The next ten

#6 IW-12 flagship-faithful first gate (6.7) · #7 IW-03 claim passport (8.0) · #8 IW-07 mechanism atlas (5.3) ·
#9 IW-15 machine law (7.5) · #10 IW-10 unknowns census (8.0) · #11 IW-30 process-window quantifier (8.0) ·
#12 IW-17 two-key curation (6.0) · #13 IW-11 null arms with teeth (6.0) · #14 IW-08 Shadow Lab (4.0) ·
#15 IW-13 knob-flip (4.0). Rank departs from score where an idea is a first-quarter, costly-to-reverse decision or
the only honest deliverable of a flagship (IW-09, IW-07 up; IW-10, IW-30 down because they can be added any time).

### C.4 Placement of the fifteen in this plan

| # | IW | Placement | Phase | Key IDs |
|---|---|---|---|---|
| 1 | IW-01 | §37 journey method, §37.3 receipts and 14-day freeze, §44.4 breadth control | M0 | G-WEDGE-00; KILL-PORT-02; BET-03 |
| 2 | IW-02 | §7.1–§7.3 `fchem-admit`, policy, colour gate | M0 | ADR-004; P-FCHEM-ADMIT-1; BET-12 |
| 3 | IW-05 | §31 formulator-native representation; §26.3 action space | M0–M1 | INV on achieved state; DR-X1-6 |
| 4 | IW-09 | §35 lab round-trip kit; §27.3 seals; §36 fitters | M1–M2 | G-GYM-06; UA-12 |
| 5 | IW-04 | §28.1 foil audit; §25.4 duties and templates | M1 | G-GYM-11; KILL-GYM-07; BET-15 |
| 6 | IW-12 | §15.4 K1 series; §34.2 month-3 branch; §50.4 wedge exits | M1 | KILL-RUNG-01; DR-X2-04 |
| 7 | IW-03 | §29.4 claim passport | M1 | `fchem.passport.v1` |
| 8 | IW-07 | §9.5 mechanism change; §39.6 tack mechanisms | M2 | OPEN-DUR-01 |
| 9 | IW-15 | §28.4 hard envelopes; §46.3 enforcement | M0 | INV-SUB-10; G-SUB-08 |
| 10 | IW-10 | §27.4 gap ladder; §34 curation backlog | M1 | G-GYM-08 precondition |
| 11 | IW-30 | §25.2–§25.3 requirement language (`forall-tol`); §26.4 | M1–M2 | — |
| 12 | IW-17 | §34.4 two-key curation | M0 | MVC-0 freeze |
| 13 | IW-11 | §25.5 null comparators (NULL-R) | M1–M2 | G-GYM-12; DR-X2-08 |
| 14 | IW-08 | §27.3 Shadow Lab | M2 | G-GYM-08; verifier refusal |
| 15 | IW-13 | §26.4 knob-flip; §29.4 output schema | M2 | `eval.knobflip` |

## Appendix D · EV matrix

**DESIGN (judgment, not evidence; DR-X2-09).** Score = (Impact × Confidence) / Effort, each 1–5, scales as in Appendix
C. The fifteen keep their IW scores except where an adjudication changed the evidence (marked Δ). Plan bets and lanes
are scored here for the first time. No row may be cited as evidence for a decision.

| Rank | Item | I | C | E | Score | One-line justification |
|---|---|---|---|---|---|---|
| 1= | IW-01 journey-first spine | 5 | 5 | 2 | 12.5 | Turns PM-1's signal into a merge gate; uses only closed-form or existing physics |
| 1= | IW-02 authority by admission only | 5 | 5 | 2 | 12.5 | Consumes an existing deny-all type; ADJ_cc2 fact 4 makes an own verifier mandatory |
| 3= | IW-05 formulator-native design space | 4 | 5 | 2 | 10.0 | Definitional conversions; fixes the achieved-state-as-action defect (X1 I-3) |
| 3= | IW-04 foil audit | 4 | 5 | 2 | 10.0 | Sibling precedent with gate and kill; derived loopholes, not imagined ones |
| 3= | IW-15 machine law (Δ I 3→4) | 4 | 5 | 2 | 10.0 | D-001 makes RULE 1.1 binding on every run, so enforcement is load-bearing |
| 3= | BET-05 flagship data searches | 5 | 2 | 1 | 10.0 | A two-engineer-day PU-series search and a 1–2-day PCM DOI search decide the month-3 branch (DR-X2-04, -17) |
| 7= | IW-03 claim passport | 4 | 4 | 2 | 8.0 | Makes refusals actionable; depends on IW-02 |
| 7= | IW-10 unknowns census | 4 | 4 | 2 | 8.0 | Deterministic, no utilities; steers curation by decision impact |
| 7= | IW-30 `forall-tol` | 4 | 4 | 2 | 8.0 | Cheap requirement-language extension; grid cost bounded by closed-form rungs |
| 10 | IW-11 null arms (Δ C 4→5) | 3 | 5 | 2 | 7.5 | NULL-R adopted by DR-X2-08 (RESOLVED-for-attacker) |
| 11 | IW-09 lab round-trip kit | 5 | 4 | 3 | 6.7 | Only route to ER-V; Prony inversion ill-posed [U]; idle without data |
| 12= | `fchem-mcp` adapter | 3 | 4 | 2 | 6.0 | Agents first; separate workspace while fastmcp_rust pins asupersync `=0.6.2` (ADR-008) |
| 12= | Destination-agnostic emitter | 3 | 4 | 2 | 6.0 | Robust under every OPEN-OWN-03 answer (C030); byte-compatible packs |
| 12= | IW-17 two-key curation | 3 | 4 | 2 | 6.0 | Data errors, not code, bind; a procedure, impact 3 |
| 15= | Gauntlet with live planted defects | 4 | 4 | 3 | 5.3 | Each B6 defect is killed by its own gate and missed by generic tiers (B6 §2.2) |
| 15= | IW-07 mechanism atlas | 4 | 4 | 3 | 5.3 | J-B's main honest output; no mechanism ranking before marker evidence (D-008) |
| 17 | Worker airlock (BET-02) | 5 | 3 | 3 | 5.0 | The only route to continuum laws; no outside Tier B compile yet (C002) |
| 18 | SR1a GC + QSPR competitor (BET-07) | 3 | 3 | 2 | 4.5 | Cheap blind comparison; linear repeat units never inform networks |
| 19= | W7 MD pilot (BET-09) | 2 | 4 | 2 | 4.0 | The only MD workload that fits one run; proves correctness, not value |
| 19= | SR2 meso closed forms | 4 | 3 | 3 | 4.0 | Microsecond kernels for both flagships; Gibson–Ashby is a calibrated interpolator |
| 19= | IW-08 Shadow Lab | 4 | 3 | 3 | 4.0 | Exercises seal → ingest → score; Goodhart risk to its model families |
| 19= | IW-13 knob-flip | 4 | 3 | 3 | 4.0 | Needs admitted rung chains and validity domains first |
| 23 | Wet-lab coupon batch (OPEN-OWN-06) | 5 | 3 | 4 | 3.75 | The only source of in-regime anchors; cost and owner appetite [U] |
| 24 | IW-12 first gate (Δ C 4→2) | 5 | 2 | 3 | 3.3 | DR-X2-04 OPEN: no admissible series has been named |
| 25 | VOI scheduling (BET-13) | 3 | 2 | 2 | 3.0 | fs-voi ranks caller-supplied value and cost; gap ladder is the default (DR-X4-6) |
| 26= | SR1b full network rung (BET-01) | 4 | 2 | 3 | 2.7 | Value over nulls OPEN (DR-X3-20); plateau premise fails for the one known film (C108) |
| 26= | `fchem-io` full format set | 2 | 4 | 3 | 2.7 | Only SMILES/BigSMILES feed SR0 in either flagship (meta §8 item 5) |
| 28= | SR3 MD campaign lane (BET-14) | 3 | 2 | 4 | 1.5 | W1–W3 need about 1,400–14,000 one-hour runs (D-001); owner approval required |
| 28= | SRM-PF phase-field lane | 3 | 2 | 4 | 1.5 | Targets the J-A recharge chain; nucleation model missing upstream; measured DSC is the null |
| 30 | Worker RECONV | 2 | 2 | 3 | 1.3 | `COMPONENT_CONTRACT_VERSION = 0`; fs-material changed in 1,369 commits on 21 of 30 days (X5) |
| 31= | SRM-QM tight-binding lane (BET-11) | 2 | 2 | 4 | 1.0 | Median barrier error 2.673 kcal/mol = 88× in rate (C106) |
| 31= | SRM-CG/DPD lane | 2 | 2 | 4 | 1.0 | Timing unmeasured; needs a morphology observable to score against |
| 33 | `fchem-gymnasium` RL annex | 1 | 2 | 3 | 0.7 | No physical state carries between most decisions (B3 §3.2) |
| 34 | SRM-MLIP lane | 2 | 1 | 5 | 0.4 | frankentorch 0.1.x; no admissible labelled corpus; MACE-OFF23 weights non-commercial |

**Sensitivity (DERIVATION, `tools/ev.py`).** Under any single ±1 change, no top-block row (score ≥ 10) falls below 5.0
and no molecular lane (SR3, SRM-*) rises above 2.25. An owner promotion (OPEN-OWN-04) raises Impact, not Confidence:
SR3 at I = 5 scores 2.5. The binding factor is the D-001 arithmetic, which only a ruling on restart chains
(OPEN-OWN-02) changes.

## Appendix E · Mathematics compendium

Each entry gives the relation, its variables and units, its validity domain and its source. Textbook relations not
re-derived from a local file are marked [U] with the canonical reference; worked numbers were recomputed for this
appendix. R = 8.314 J·mol⁻¹·K⁻¹.

**E.1 Flory–Stockmayer gel point.** p_A,c = 1 / √( r (f_w − 1)(g_w − 1) ), r = N_A / N_B ≤ 1. p_A,c: critical
conversion of A groups [–]; N_A, N_B: moles of A and B groups; f_w, g_w: weight-average functionalities [–].
*Validity:* ideal step growth, equal independent reactivity, no loops before gel. *Source:* Flory 1953, Stockmayer
1944 [U]; §15.2. Number-average functionalities are planted defect G-VV-CG0-11.

**E.2 Macosko–Miller recursion.** For A_f + B_g with p_B = r·p_A, the probabilities that a path out of a group is
finite: P(F_A^out) = p_A·P(F_B^out)^(g−1) + (1 − p_A) and P(F_B^out) = p_B·P(F_A^out)^(f−1) + (1 − p_B). Then w_sol =
Σᵢ wᵢ·P(F_out)^(fᵢ) over monomer weight fractions wᵢ, and ν_e counts junctions with ≥ 3 paths to infinity. *Validity:*
as E.1, plus random scission as declared bond-class removal. *Source:* Macosko & Miller 1976 [U]; §15.2. The trivial
root P = 1 is the pre-gel solution; the physical root below 1 exists only past p_A,c.

**E.3 Strand density and plateau modulus.** G_aff = ν_e·R·T; G_ph = (1 − 2/f)·ν_e·R·T; M_c = ρ/ν_e; E = 3G only for an
incompressible, isotropic, elastic idealisation. ν_e [mol·m⁻³], T [K], G [Pa], ρ [kg·m⁻³], M_c [kg·mol⁻¹]. *Validity:*
rubbery plateau only (INV-RUNG-11; C108, C109). *Worked:* G = 1 MPa at 300 K needs ν = 400.9 mol·m⁻³ (GF-05,
DR-X4-12); at 305 K and ρ = 1,150, M_c = 5→1 kg·mol⁻¹ gives G_aff = 0.58–2.9 MPa; 0.1 MPa is crossed below ν_e = 39
(affine), 79 (phantom, f = 4) or 118 mol·m⁻³ (phantom, f = 3) (C108, recomputed).

**E.4 DiBenedetto Tg(p).** (Tg − Tg0)/(Tg∞ − Tg0) = λp / (1 − (1 − λ)p). Tg0: uncured; Tg∞: fully cured [K]; λ ∈ (0,
1] [–]; p conversion. *Validity:* a single-phase thermoset during cure. *Source:* DiBenedetto 1987, as used by
Pascault and Williams [U]; §15.2. Tg0, Tg∞, λ are slot parameters, SeedPrior unless measured in the family.

**E.5 Fox equation.** 1/Tg = Σᵢ wᵢ / Tg,ᵢ, wᵢ mass fractions, Tg in K. *Validity:* miscible blends and random
copolymers without specific interactions. *Source:* Fox 1956 [U]. NULL-1's Tg model (§25.5).

**E.6 Gordon–Taylor (water or plasticizer).** Tg = (w₁Tg₁ + K·w₂Tg₂) / (w₁ + K·w₂); 1 = polymer, 2 = diluent; K [–]
fitted per pair. *Validity:* miscible, single Tg; water Tg and K are inputs [U]. *Source:* Gordon & Taylor 1952 [U].
It is the reversible water-plasticization law of the coating chain, a state variable separate from scission (C067).

**E.7 WLF and Arrhenius shifts.** log₁₀ a_T = −C₁(T − T_r)/(C₂ + T − T_r); ln a_T = (E_a/R)(1/T − 1/T_r); a_T =
τ(T)/τ(T_r) rescales relaxation times; FrankenSim ships a WLF/Arrhenius shift but infers no moisture shift
(`visco/temperature.rs:12-14`; C085). C₁ [–], C₂ [K]; the "universal" 17.44 and 51.6 K at T_r = Tg are [U] (Williams,
Landel & Ferry 1955). *Validity:* thermorheologically simple materials (E042 [U]); WLF above Tg, Arrhenius below or
far above; no moisture shift is inferred (C085). *Rate dependence:* one decade of rate moves the kinetic Tg by about
Tg/m: 1.5–9 K for Tg = 300–450 K, m = 50–200 (C123; m range [U]); MD cooling 10.5–11.8 decades faster than 10 K/min
DSC maps to a 78–107 K offset under universal WLF, a bounding scenario, not a measured error (C102).

**E.8 Prony series (generalised Maxwell).** E(t) = E_∞ + Σᵢ Eᵢ e^(−t/τᵢ); E′(ω) = E_∞ + Σᵢ Eᵢ ω²τᵢ² / (1 + ω²τᵢ²);
E″(ω) = Σᵢ Eᵢ ωτᵢ / (1 + ω²τᵢ²); tan δ = E″/E′. E [Pa], τ [s], ω = 2πf [rad·s⁻¹]. *Validity:* linear viscoelasticity;
passivity needs Eᵢ ≥ 0, τᵢ > 0 (CG0 Kramers–Kronig/Prony gate). Inversion from data is ill-posed, so fitters freeze
their regularisation (IW-09 [U]). The coating readout is near 1 Hz at skin temperature (C074); MD cannot reach it
(7.5–8.2 decades short; C107).

**E.9 Gibson–Ashby cellular scaling.** Open cell: E*/E_s ≈ C₁(ρ*/ρ_s)², C₁ ≈ 1. Closed cell: E*/E_s ≈ C₁φ²(ρ*/ρ_s)² +
C₁′(1 − φ)(ρ*/ρ_s) (+ gas term); φ = solid fraction in struts. *Validity:* low relative density; prefactors vary with
anisotropy (E039 [U]; Gibson & Ashby 1997). *Endpoint:* at ρ*/ρ_s = 1 with C = 1 the closed form gives 0.75 (φ = 0.5)
and 0.84 (φ = 0.8), not 1, so a card must declare ρ_max < 1 or refuse (B6 P8; G-VV-CG3-08; §16.1).

**E.10 Composite conductivity bounds.** Wiener: k_∥ = Σφᵢkᵢ, k_⊥ = (Σφᵢ/kᵢ)⁻¹. Hashin–Shtrikman (3-D isotropic, k₁ <
k₂): k_HS⁻ = k₁ + φ₂ / (1/(k₂ − k₁) + φ₁/(3k₁)); k_HS⁺ swaps 1 and 2. Maxwell–Eucken (phase 1 continuous):
k = k₁(2k₁ + k₂ + 2φ₂(k₂ − k₁)) / (2k₁ + k₂ − φ₂(k₂ − k₁)) = k_HS⁻ (checked numerically here). k [W·m⁻¹·K⁻¹], φ volume
fractions.
*Validity:* two isotropic phases, no contact resistance; foams add radiation, about 10% of k_eff (C111). *Source:*
Hashin & Shtrikman 1962 [U]; §16.2. The worker's parallel/series layers are the Wiener bounds.

**E.11 Effusivity and contact temperature.** e = √(kρc_p) [W·s½·m⁻²·K⁻¹]. Two semi-infinite bodies in ideal contact:
T_c = (e₁T₁ + e₂T₂)/(e₁ + e₂), constant in time; q(t) = (T₁ − T₂)·e₁e₂ / ((e₁ + e₂)√(πt)) [W·m⁻²]. Penetration depth δ
≈ √(αt), α = k/(ρc_p). *Validity:* homogeneous bodies thicker than δ, ideal contact. *Worked:* e₂ = 1,000, ΔT = 10 K,
t = 1 s: e₁ = 100 → 512.9 W·m⁻², e₁ = 400 → 1,612.0 W·m⁻² (B4, a constructed example); foam δ = 0.5–0.8 mm at 1 s,
comparable to 0.2–1 mm cells [U], so ~1 s claims need a measured transient (C111, C112). *Source:* Carslaw & Jaeger
[U].

**E.12 PCM enthalpy method and supercooling.** ρ ∂h/∂t = ∇·(k∇T), h(T) = ∫c_p dT + w_PCM·L·φ_l(T), T = h⁻¹(h), with
φ_l the melt fraction from a measured h(T) chart. h [J·kg⁻¹], L [J·kg⁻¹]. Latent capacity per area: Q = ρ·d·w_PCM·L; 1
cm at 50 kg·m⁻³, 30 wt %, 200 kJ·kg⁻¹ holds 30 kJ·m⁻², 300–600 s at 50–100 W·m⁻² (C077; DR-X3-15). *Validity
(`PcmComposite`):* local thermal equilibrium, fixed masses, additive enthalpy, one melting constituent.
*Supercooling:* recharge needs T_ambient ≤ T_m − ΔT_sc(rate, capsule size); ΔT_sc reaches about 26 °C at 10 °C/min for
encapsulated n-octadecane (C080). An equilibrium chart cannot carry it (C082): a finite-rate crystal fraction
(`fchem-laws`) or a refusal (`FCHEM-PROT-SUPERCOOL-UNMODELLED`).

**E.13 Fickian film transport with partition and surface accumulation.** ∂c/∂t = ∂/∂x( D(T) ∂c/∂x ), 0 < x < L; at
each interface the concentration jumps by a partition coefficient, c_film = K·c_adjacent, with flux continuity; a
non-volatile surface reservoir grows as dm_s/dt = −D ∂c/∂x |_(x=L) [kg·m⁻²·s⁻¹]. Short-time uptake of a sheet exposed
on both faces: M_t/M_∞ ≈ (4/L)√(Dt/π) (Crank [U]). Mean-square displacement 6Dt gives 1 nm² in 1.7 ns at D = 10⁻¹⁰,
167 ns at 10⁻¹², 17 µs at 10⁻¹⁴ m²·s⁻¹ (C103). *Validity:* Fickian regime only; anomalous in-cavity motion at short
times (C104). *Owner:* local `fchem-rung-meso` kernel until UA-23 (§16.4); outputs never a tack verdict.

**E.14 Competing-channel Arrhenius.** k(T) = A₁e^(−E₁/RT) + A₂e^(−E₂/RT); acceleration factor of one channel AF =
exp((E_a/R)(1/T_use − 1/T_test)). A single-Arrhenius fit in a hot window takes E_app ≈ E₁ and overstates life where E₂
< E₁ dominates. *Worked (C141):* channels equal at 83 °C, E₁ = 130, E₂ = 35–60 kJ·mol⁻¹, fits at 110/125/140 °C
overstate 25 °C life 50–332× with curvature-test power 0.053–0.068; at 60/75/90 °C 2.6–3.7×. At E_a = 100 kJ·mol⁻¹,
1,000 h at 90 °C equals 2.25 years at 60 °C (AF 19.7) and 22.6 years at 40 °C (AF 198) (C144, recomputed). *Source:*
Celina, Gillen & Assink 2005 (C140); PP → PU transfer [U].

**E.15 Barrier error to rate error.** k_err/k = exp(δ/RT). At 300 K, δ = 1, 1.58, 2.673, 5 kcal·mol⁻¹ (1 kcal = 4.184
kJ) give 5.4×, 14×, 88×, 4,390× (C106, recomputed). This sets SRM-QM's Ordinal-only ceiling.

**E.16 Zero-failure sample size and Clopper–Pearson.** n ≥ ln γ / ln p₀ for a one-sided (1 − γ) lower bound ≥ p₀ with
zero failures: 14 / 29 / 59 at γ = 0.05, p₀ = 0.80 / 0.90 / 0.95 (C130). Clopper–Pearson lower bound for k of n: p_L =
Beta⁻¹(γ; k, n − k + 1); for k = n, p_L = γ^(1/n) (14/14 → 0.807; 59/59 → 0.950). Exact power is non-monotone: at p₀ =
0.8, p₁ = 0.95, 80% power is first reached at n = 30 (k = 28), n = 31–36 give 0.73–0.80, and it holds for all n ≥ 37
(C130, C132). Clusters, not rows: n_eff ≈ N/(1 + (m − 1)ρ), so n_eff = 29 needs 64 rows in 13 clusters (m = 5, ρ =
0.3), a heuristic (C130). DUR4: ln 0.05 / ln 0.95 = 58.4 → 59 units through the horizon (DR-X1-8; D-015).

**E.17 e-process consecutive successes.** Under H₀: P(success) ≤ p₀, the largest admissible wealth after n successes
is (1/p₀)ⁿ; rejection at wealth ≥ 1/α. fs-eproc's `BettingEProcess` (aggressiveness fixed at 0.5, no setter) needs 27
/ 57 / 117 consecutive successes at p₀ = 0.8 / 0.9 / 0.95, α = 0.05; `BernoulliMixtureCs` needs 24 / 53 / 116, about
twice the fixed-n count (C130). Joint control across regimes uses e-BH over promotion-direction e-values (C131).
`CoverageClaim`/`fcr_flag` test the opposite null and serve monitoring and demotion only (C131).

**E.18 Kendall τ null SD.** σ_τ = √( 2(2n + 5) / (9n(n − 1)) ), no ties, independent pairs: 0.2887 at n = 8 (D-004). A
τ of 0.5 on 8 pairs is 1.73 null SDs (DERIVATION), so "≥ 8" is a search target, never a power statement (§10.5).

**E.19 MD cost model.** Atom-steps per run S = r_core × n_cores × η × t_wall, with η = 0.7–1.0, n_cores ≤ 8, t_wall ≤
3,600 s, and naive cost × 1.3–1.6 for PME and bonded terms (C100). Simulated time t_sim = S·Δt / N. Bands per run:
naive Rust 1.1–1.7 × 10⁹; GROMACS-class 1.1–4.0 × 10¹⁰ (audit-corrected), i.e. 0.07–0.11 ns and 0.73–2.7 ns for N =
30,000 at Δt = 2 fs. Stepwise Tg: 15 temperatures × (2 + 2) ns, 10–20 k atoms, 1–2 fs → 3 × 10¹¹–1.2 × 10¹² atom-steps
per replica (C101). B2's planning figures 4.4 / 20 / 44 ns·day⁻¹ on 32 cores scale (optimistically, linearly) to 0.046
/ 0.21 / 0.46 ns per one-hour 8-core run (D-001; §17.4).

**E.20 Formulator conversions.** EW = 56 105 / OH# [g·eq⁻¹, OH# in mg KOH·g⁻¹]; EW_NCO = 4 201.7 / NCO%; eq = m/EW;
water at 9.008 g·eq⁻¹; index = 100 × eq_NCO / Σ eq_active-H; isocyanate charge = (index/100) × Σ eq_H × EW_NCO.
*Worked (IW-05, recomputed):* 100 pphp polyol at OH# 56 (0.0998 eq) and 3 pphp water (0.333 eq, 77% of active H), at
index 105 with NCO 31.0% (EW 135.5) → 61.6 pphp. Molar masses M(KOH) = 56.105, M(NCO) = 42.017 g·mol⁻¹ [U].

## Appendix F · Upstream asks and the foundation dependency ledger

**DESIGN.** Every ask is a record routed through the owner (ADR-019); FrankenSim and siblings are read-only. Priority:
**P0** closes a laundering hole; **P1** a phase exit leans on it; **P2** the fallback is adequate; **low** moot.
"Needed" is the earliest phase at which the local fallback starts to bind.

| UA | Owner repo | Ask | From | Priority | Needed | Fallback |
|---|---|---|---|---|---|---|
| UA-01 | fs-matdb | Observation method class {Measured, Computed, Derived, LiteratureCompiled}; only Measured Validated-eligible (free-`String` `method`, `lib.rs:785`) | B1 UA-1 | P0 | M0 | NL-01/05/08 |
| UA-02 | fs-matdb | Typed `ProtocolId` on `ObservationDataset.method`; `protocol-v1` | B3 UA-2 | P1 | M1 | Local cards |
| UA-03 | fs-matdb | `ThermalTransitionTestContext` in `PropertyKey`; lossless Tg re-key | R006, C124 | P1 | M0 | §8.2 key names |
| UA-04 | fs-material | Generalised film-spectrum key names in place of `varnish_*` | X1 §3.6 | P2 | M1 | GM + WLF |
| UA-05 | xtask, fs-matdb | `species-v2` (condensed phases, opaque structure ref) | B1 UA-2 | P2 | M2 | material-tsv-v1 |
| UA-06 | xtask, fs-matdb, fs-thermochem | `kinetics-v2` (modified Arrhenius, orders, multi-reaction, uncertainty) | B1 UA-3 | P1 | M2 | constitutive-v1 |
| UA-07 | fs-thermochem | Condensed-phase (autocatalytic) hydrolysis rate laws; filed week 1 | C076, R009 | P1 | M2 | X-R1-1 |
| UA-08 | fs-thermochem | Flory–Huggins with chain-length asymmetry, Gibbs–Duhem-tested; filed week 1 | B6 UA-B6-4; C076 | P1 | M2 | X-R1-1 |
| UA-09 / UA-10 | xtask, fs-matdb, store | `formulation-v1` / `polymer-v1` | B1 UA-4, -5 | P2 | M2 | constitutive-v1 + sidecar |
| UA-11 | fs-matdb | Per-parameter uncertainty/covariance on `ConstitutiveModelCard` | B1 UA-6 | P2 | M1 | Sidecar |
| UA-12 | xtask, fs-matdb | Measured DMA master-curve, DSC h(T), compression-set families | B2 UA-3 | P1 | M1 | TSV curves |
| UA-13 | fs-matdb-store | Feature-gate the fs-material edge | B1 UA-7 | P2 | RECONV | In-memory seal |
| UA-14 | fs-evidence | A `RelativeContrast`/`Ranking` claim class | B3 UA-4; B2 UA-2 | P2 | M2 | `ClaimForm`, no class |
| UA-15 | fs-evidence | Canonical `Evidence<T>` envelope codec | B1 UA-8 | P2 | M1 | `fchem-wire` codecs |
| UA-16 | fs-vvreg / fs-evidence | Typed held-out-evidence binding; registered-before time witness | B3 UA-1; R004, C148 | P1 | M4 | Amended INV-GYM-06 |
| UA-17 | fs-evidence | Lab random effects, population discrepancy, CRPS/interval/Brier, lineage de-dup | R004, C148 | P1 | M2 | Local in `fchem-vv` |
| UA-18 | fs-qty | The stable macro fallback | B1 UA-9 | P2 | contingency (H001) | Pinned nightly |
| UA-19 | fastmcp_rust, frankensearch, frankengraphdb, frankenjax | Move to asupersync 0.7.0 | B1 UA-10 | P2 | M2 | Separate workspace |
| UA-20 | frankensim | Graduation: cellular scaling, network statistics, reaction-source law node, sorption-aging closures | B1 UA-12 | P2 | M4+ | Rung crates, `fchem-laws` |
| UA-21 | fs-ir | A domain-extension namespace | B3 UA-3 | P2 | none (fallback permanent) | `fchem-ir` AST |
| UA-22 | fs-material | Glass-transition plateau in `thermovisco` | B3 UA-5 | P1 | M1 | Refuse T-sweeps through Tg |
| UA-23 | FrankenSim film / MR46 | 1-D solid-film diffusion with partition and surface accumulation | B2 UA-1 | P1 | M2 | `fchem-rung-meso` local (E.13) |
| UA-24 | fs-vvreg, DETERMINISM_CLASSES, fs-mms, fs-thermochem | Chemistry seeding; fixed-partition replay class; asymptotic-range helper; cross-ISA goldens | B6 UA-B6-1, -2, -3, -5 | P2 | M1 | B6 defaults |
| UA-25 | frankensim | A resolvable committed `Cargo.lock` | B1 UA-11 | low | — | Moot for git-rev consumers (C005, C057) |

§32 adds three provisional rows: **UA-26** a machine-readable licence field in pack manifests (fallback
`licence-map.toml`), **UA-27** coordination of flexible-foam acquisition with frankensim-7sga6.4.11 (C027, C028; MOR
R012), **UA-28** acceptance of `fchem-`-prefixed packs in a namespaced directory (OPEN-DATA-06).

**FACT (R1 §1.3).** Foundation dependency ledger at FrankenSim `f3656d0ebd`. `A*`: in-repo closure by path parse;
git-rev resolution not yet run (X-R1-8).

| FD | Crate(s) | Tier | Closure | How | Evidence |
|---|---|---|---|---|---|
| FD-01 | fs-qty (+ fs-blake3, fs-obs, fs-ivl, fs-math) | A | in-repo; `generic_const_exprs` | git rev | C005, C007 |
| FD-02 | fs-evidence | A | in-repo | git rev | C005 |
| FD-03 | fs-matdb | A | in-repo | git rev | C005 |
| FD-04 | fs-thermochem | A, volatile | 8 crates | git rev; only in `fchem-thermo-bridge` | C005; 211 commits in 30 days |
| FD-05 | fs-vvreg | A | 5 | git rev | C005 |
| FD-06 | fs-voi | A | 6 | git rev; behind G-GYM-08 | C017 |
| FD-07 | fs-surrogate | A | deps all optional | git rev | C005 |
| FD-08 | fs-eproc | A* | 2 | git rev | DR-X1-7 |
| FD-09 | fs-package, fs-checker, fs-crosswalk | A* | 6 / 7 / 1 | git rev | DR-X5-7 |
| FD-10 | fs-govern | A* | 7 | git rev | DR-X1-7 |
| FD-11 | fs-material (+ fs-thermal, fs-la, …) | B | 41 crates incl. asupersync via fs-exec | worker only | C015, C016, C046; DR-X5-2 |
| FD-12 | fs-porous, fs-gas, fs-bo, fs-uq | B | 174–176 packages (fs-bo, fs-uq) | worker only, after R002 | C015, C016 |
| FD-13 | fs-matdb-store, fs-ledger | B | fs-matdb-store 42 crates, with fsqlite | **not consumed**; fs-ledger copied as a pattern | DR-X5-10 |
| FD-14 | fs-ir, fs-session | B | fs-ir 34 crates (Cx, fsqlite) | **not consumed** | DR-X4-13 |
| FD-15 | fs-mms, fs-casebook, fs-detaudit | dev | [U] in R1 (§41.4 reads the manifests) | `fchem-vv` dev-deps, after G-SUB-01 | B6 §5.1 |
| FD-16 | asupersync 0.7.0 | runtime | — | `[patch.crates-io]` once; singleton proof on every CI run | C010, C011; DR-X5-1 |
| FD-17 | frankensqlite | suite | — | rev pin (`7579d6a82` at adjudication); M2+ | ADJ_cc2 header |

Suite rows FD-18–FD-35 are defined in §41.

A closure check at every rev bump must show only the in-repo set for FD-01…FD-10 (C061; G-SUB-03). The shared
FrankenSim checkout carries uncommitted edits, so it is never a build source (C045; DR-X5-6).

## Appendix G · Evidence register index

<!-- generated by tools/gen_evidence_index.py from MOR_CASE.md: 147 rows -->
**FACT** (generated from `MOR_CASE.md` § Evidence Index, 147 rows):
ARTIFACT 66, ARTIFACT + DERIVATION 1, EXECUTION 22, DERIVATION 11, EXTERNAL 28, EXTERNAL-UNVERIFIED 17, OWNER_FACT 2.
Entries are clipped to the first clause (≤ 12 words; "…" marks a cut); the full MOR_CASE row remains the
source. Sources are shortened to their first words.

| ID | Source | Establishes |
|---|---|---|
| **G.1** | **ARTIFACT** (66) | |
| E001 | `ls -la ~/projects/franken_chemistry` at 2026-11-27 | Directory contains only `.ee/hook-state`; greenfield |
| E004 | `frankensim/COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` | Decalogue P1–P10 (§2), Twelve Bets (§3), layers L0–L6 (§4), Franken constellation roles … |
| E005 | same file §0.1 | Ratified deltas: amount of substance is the sixth base dimension; one unproven … |
| E006 | `frankensim/COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_D …` | Ownership: `fs-thermochem` (L1) owns species/elements/charge, NASA-9, mixtures, EOS/phase equilibrium, kinetics algebra and … |
| E007 | `frankensim/docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:144 …` | Chemical/surface degradation is priority 3, [F]: "Implement one bounded sourced mechanism first" … |
| E009 | `frankensim/enumeration-ratchet.json` | Counts frozen for `fs-material` (424 `*_with_*` fns, 125 Candidate types, 303 Error … |
| E010 | `frankensim/constellation.lock` | Pins asupersync 0.5.0 @ `7a0f2f55`, franken_networkx 0.2.0, franken_numpy 0.2.0, frankenpandas 0.2.0, frankenscipy … |
| E011 | `frankensim/Cargo.toml:201`; `frankensim/Cargo.lock`; … | Workspace patches `asupersync = { path = "../asupersync" }`; the sibling checkout … |
| E012 | `frankensim/rust-toolchain.toml` | FrankenSim pins `nightly-2026-07-06`; nightly is needed for const-generic dimension arithmetic in `fs-qty` |
| E014 | `data/matdb/seed-v1/` directory names and manifests (sampled) | Composition by class (directory-name classification by a sub-reader, spot-checked): woods 128, metals … |
| E015 | `data/matdb/seed-v1/dowsil-732-seven-day-cure/{manifest,prop …` | A typical polymer pack: cured-state scalars (specific gravity, tensile strength, elongation, permittivity … |
| E016 | `data/matdb/kitchen-v1/` (118 packs) incl. … | Constitutive-v1 model cards carry multi-parameter kinetic laws with validity axes (e.g. Maillard … |
| E017 | `frankensim/crates/fs-matdb/CONTRACT.md` | "Real material properties are NAMED CONDITIONS with uncertainty." Typed `PropertyClaim` with `fs_evidence::ValidityDomain` … |
| E018 | `frankensim/xtask/src/matdb_pack/{catalog,constitutive}.rs` | Offline pack compiler. Families: material-tsv-v1, interface-tsv-v1, species-v1 (ideal gas only), kinetics-v1 (two-parameter … |
| E019 | `frankensim/crates/fs-material/` (`src/*.rs` module docs, … | 80 modules. ConstitutiveGraph has seven roles and reverse-mode adjoint; only three production … |
| E020 | `frankensim/crates/fs-thermochem/CONTRACT.md`, `src/` | L1, deps fs-math/fs-matdb/fs-qty only. NASA-9 is the only native standard-state law and … |
| E021 | `frankensim/crates/fs-qty/CONTRACT.md:292`, … | Six base dimensions incl. mol; `QuantityKind` semantic kinds; `SpeciesId` opaque label, `ElementId` … |
| E022 | `frankensim/crates/fs-evidence/` | `Evidence<T>` carries value, numerical/statistical/model evidence, provenance; `NumericalKind` Exact < Enclosure < Estimate … |
| E023 | `frankensim/crates/fs-ledger/`, `crates/fs-matdb-store/` | Design Ledger on FrankenSQLite (content-addressed artifacts, Five Explicits in ops, lineage edges … |
| E024 | `frankensim/crates/fs-porous/`, `fs-multiphase/`, `fs-gas/` | fs-porous: 1-D ALE reactive porous media with ROS2 stiff kinetics and GAB … |
| E025 | `frankensim/crates/fs-tribo/CONTRACT.md` | Coulomb/Stribeck friction, Hertz–Mindlin, Reynolds films, Archard wear, `DryInterfaceSystemCard` with out-of-range refusal |
| E027 | `frankensim/crates/` listing | Generic optimization/UQ infrastructure exists: fs-opt, fs-bo, fs-voi, fs-surrogate, fs-uq, fs-eproc, fs-assimilate, fs-robust … |
| E028 | `frankensim/COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITA …` | Domain-plan precedent: KOD1 "Exactly 2 domain-general L3 crates (fs-porous, fs-multiphase); zero kitchen-named … |
| E029 | `frankensim/COMPREHENSIVE_PLAN_FOR_INDISTINGUISHABLE_INSTRUM …` | "An instrument is data … No instrument-shaped code exists anywhere, except fixtures … |
| E030 | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKEN …` | Five consumption postures (Consume, Subprocess, Lift, Oracle, Pattern) |
| E031 | `franken_mining/franken-stack.lock`, `Cargo.lock` | Stack lock rows declare postures and pins; Cargo.lock contains no suite crates … |
| E032 | `franken_accounting/franken-stack.lock`, `Cargo.toml`, plan … | Exact git-rev + `=version` pins (asupersync 0.5.0 @ `78b64636`) with `[patch.crates-io]` so … |
| E033 | `franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md …` | Gym precedent: Rust `VecEnv` is stepping authority; explicit reset; termination ≠ truncation … |
| E034 | `asupersync/README.md`, `asupersync_plan_v4.md` | Regions close to quiescence; cancellation request→drain→finalize; obligations; capability-scoped `Cx`; budgets compose (tighter … |
| E035 | READMEs of suite repos under `~/projects` | frankenscipy 0.5.1 (linalg, opt, integrate, spatial KD-tree, sparse, special, CODATA constants); frankentorch … |
| E036 | `frankensim/moonshot-portfolio.json`, extension plan D12 | Research governance: `status_quo_cap: 5` active moonshot lanes; one unproven mechanism per gate … |
| E037 | `frankensim/crates/fs-material` + `data/matdb/seed-v1` foam … | Foam data present is mostly thermal/density/Prony scalars; no cellular-solid mechanics law, foaming-process … |
| E038 | `frankensim/AGENTS.md` ("code wins over documents"), status … | FrankenSim's own rule: where code and plan disagree, the code is the … |
| E044 | `frankensim/docs/MATERIAL_DATA_EXPANSION_PLAN.md` (snapshot … | Largest corpus gaps named: liquid water, commodity plastics, structural steel grades, usable … |
| E045 | `frankensim/docs/MATERIAL_REACTION_MECHANISMS.md` | `GasReaction::combine` joins several homogeneous mass-action channels under one chemistry owner per chamber … |
| E049 | `frankensim/crates/fs-qty/src/lib.rs:14-21`; … | fs-qty declares `#![feature(generic_const_exprs)]` with `#![allow(incomplete_features)]` (line 20), the only crate-level `#![feature]` among … |
| E050 | `franken_robotics/docs/delivery/kill-fsim/ledger.toml:8` | Robotics records (2026-11-24) a cold check of a 5-path-dep frankensim airlock (incl. … |
| E054 | `asupersync/Cargo.toml:24`; `frankensqlite/Cargo.toml:216`; … | At the cutoff: asupersync checkout is 0.7.0; frankensqlite requires `asupersync = { …` |
| E056 | `frankensim/crates/fs-la/build.rs:225-262, 290-349, 482-497` | Build script panics ("GEMM build identity requires dependency-graph evidence (bead fz2.6) ...") … |
| E057 | `franken_robotics/franken-stack.lock:12-38`, … | Robotics consumes frankensim `consume-path` behind airlock `frob-fsim` (git_rev `08e9195c`); sets `FRANKENSIM_DEPGRAPH_SALT = …` |
| E058 | `franken_robotics/DEPENDENCY_ADMISSION.md:8,17`; … | Formal admission INT-FSIM-01 is "not run" and its effort clock has `passed_on …` |
| E060 | `franken_textiles/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANK …` | Textiles lifts frankensim file by file with provenance ("not depended on as … |
| E061 | `frankensim/crates/fs-matdb/src/pack.rs:462,646,718`; … | Public constructors and canonical wire codecs (`new`, `to_bytes`, `from_bytes_verified`) for normalized material … |
| E062 | `franken_mining/crates/fmine-materials/CONTRACT.md:5,20`; … | Mining re-implements a `frankensim.matdb-manifest.v1` corpus with its own seal |
| E063 | `frankensim/crates/fs-material/src/graph.rs:178,461,561,634, …` | `pub trait LawNode` (not sealed), `pub type NodeFactory`, `LawRegistry::register`, `ConstitutiveGraph::add_node`, and admission/consistency … |
| E065 | `frankensim/crates/fs-matdb/CONTRACT.md:98-140, 676-690, …` | Property key is (name, dims), so method is not part of the … |
| E067 | `frankensim/docs/MATURITY_LEVELS.md:64-74, 125-128` and … | L4 requires an fs-vvreg-registered external corpus with quantified model-form discrepancy; the V&V … |
| E068 | `frankensim/crates/fs-vvreg/Cargo.toml`; … | fs-vvreg normal deps are fs-blake3, fs-evidence and fs-qty; it implements a fail-closed … |
| E069 | `franken_robotics/crates/` listing; … | No `frob-learn` crate exists (present: frob-cert, -chronicle, -cli, -conformance, -core, -fsim, -kernels … |
| E070 | `frankensim/crates/fs-bo/CONTRACT.md`, … | fs-bo provides deterministic, ledgered GP Bayesian-optimization loops; fs-voi: "spend where it can … |
| E072 | `frankensim/Cargo.toml:186-201, 207-232, 240-298`; … | No `[workspace.dependencies]`; `[workspace.package]` (186-193); `[patch.crates-io] asupersync = { path = "../asupersync" }` … |
| E081 | `frankensim/crates/fs-exec/src/cx.rs:579`; greps for … | `fs_exec::Cx` is fs-exec's own struct; fs-ledger and fs-matdb-store sources never name asupersync … |
| E101 | `frankensim/crates/fs-material/src/visco.rs:20-27,276,391`; … | Fractional Zener and generalized Maxwell/Prony laws with band-limited lowering and out-of-band refusal … |
| E102 | `frankensim/crates/fs-material/src/state_point/moisture_sorp …` | Monotone moisture sorption isotherms; nonlinear moisture diffusivity; a canonical scalar diffusion operator … |
| E103 | `frankensim/crates/fs-material/src/reaction_batch.rs:3-6,18- …` | reaction_batch is one irreversible equation with two consumed species at constant k … |
| E106 | `frankensim/crates/fs-material/src/phase/composite.rs:1-17`; … | Fixed-mass PCM-in-matrix calorics with local thermal equilibrium; equilibrium melting charts add no … |
| E107 | `frankensim/crates/fs-material/src/visco_hyper.rs:1-6,32-39 …` | Reese-Govindjee finite-strain visco-hyperelasticity; `ViscoHyperelastic::change_reference_from` changes one reference G at fixed F with … |
| E108 | `frankensim/AGENTS.md:135-143`; … | RULE 1.1: no run on any host may use more than 16 … |
| E110 | `frankensim/crates/fs-la/CONTRACT.md:10`; … | fs-la's eigen surface is `symmetric_eigenvalues3` (3x3 only); fsci-linalg has a general dense … |
| E111 | `frankensim/crates/fs-conduction/src/adjoint.rs:25,260` and … | Steady conduction assembles an `fs_sparse::Csr` operator and solves it with PCG on … |
| E138 | `frankensim/crates/fs-vvreg/CONTRACT.md:150-260, 347-435, …` | Licence/redistribution terms are a mandatory field; uncertainty is "bounded, covariance-diagonal, or explicit … |
| E139 | `frankensim/crates/fs-evidence/CONTRACT.md:232-236, …` | `DiscrepancyModel` is a fidelity-pair sample statistic that refuses outside its box; `Color::Validated{regime,dataset}` … |
| E140 | `frankensim/crates/fs-eproc/CONTRACT.md` (whole; cited … | Betting e-process with Ville threshold; e-Benjamini-Hochberg; Mondrian conformal, `CoverageClaim`, `fcr_flag` and drift … |
| E141 | `frankensim/crates/fs-assimilate/CONTRACT.md:1-140, …` | fs-assimilate: known shared calibration or correlated censoring "requires a different model"; linear-Gaussian … |
| E142 | `frankensim/xtask/src/matdb_pack.rs:37-40, 126-132, …` | kinetics-v1 is "exactly one explicitly first-order reaction |
| E143 | `frankensim/crates/fs-material/contracts/part-02.md:6255-628 …` | The thermoviscoelastic law refuses shift extrapolation beyond the calibrated interval |
| **G.2** | **ARTIFACT + DERIVATION** (1) | |
| E008 | `frankensim/docs/MATURITY_LEVELS.md`; … | Maturity ladder L1 experimental, L2 numerically verified, L3 integrated, L4 experimentally validated … |
| **G.3** | **EXECUTION** (22) | |
| E047 | P00 R1, R2, R4: `cargo tree -e …` | Normal closure of the four crates is 8 in-repo packages (fs-blake3, fs-evidence … |
| E048 | P00 R5-R7: `RCH_CANONICAL_PROJECT_ROOT=<scratch> timeout -k …` | Tier A lib targets `cargo check` exit 0 from an external workspace … |
| E051 | P00 R3: in frankensim, `git show HEAD:Cargo.lock` … | HEAD lock has one asupersync entry (0.6.2, path, no source) |
| E052 | P00 R8: scratch `relax_fsci.py` rewrote `=0.4.0` fsci … | Fresh resolution yields a single asupersync 0.7.0 ("Updating asupersync v0.6.2 -> v0.7.0" … |
| E053 | P00 R2b: `cargo tree --offline [--locked] -i …` | Fails: `failed to select a version for the requirement fsci-special = "=0.4.0"` … |
| E055 | P00 R9: per-crate `cargo tree -e normal …` | Normal closures: fs-material 177 packages (138 non-fs-\*); fs-opt/fs-bo/fs-uq 146/174/176 (138 non-fs-\*); fs-ledger/fs-matdb-store … |
| E059 | P00 R10: `grep -A1 '^name = "asupersync"$' …` | asupersync requirements are split: `=0.5.0` @ `78b64636` (franken_accounting `Cargo.toml:64`); `=0.6.0` @ `3d0151ae` … |
| E064 | P00 R11, R12: loop over `data/matdb/seed-v1` directories … | 54 matched packs, 0 of 346 uncertainty rows stated; EPS NIST SRM … |
| E066 | P00 R13: `python3 -I` over `frankensim/.beads/issues.jsonl …` | Open items under parent `frankensim-7sga6` ("Explicit owner request on 2026-09-08"): 7sga6.4.11 flexible … |
| E071 | P01 revision survey of local checkouts (`git …` | frankensim `6383b27a` 0.0.1 with 190 dirty entries incl |
| E073 | P01 X1, X6: in frankensim, `cargo metadata …` | Both exit 101: "cannot update the lock file ... because --frozen/--locked was … |
| E074 | P01 X2, X14: scratch `consumer-narrow` (path deps … | All exit 0, "Locking 8 packages": the same 8-crate closure, no registry … |
| E075 | P01 X3: scratch `consumer-wide` (narrow set plus … | Exit 0, "Locking 292 packages"; closure 252 packages (45 fs-\*, 5 asupersync-repo … |
| E076 | P01 X4, X5, X9, X15: rch `cargo …` | Exit 103: project outside canonical root `/Users/jemanuel/projects`; RCH-E413 materialization dependency path policy … |
| E077 | P01 X7, X8: `git archive 6383b27` with … | X7 exit 101: `fsci-special = "=0.4.0"`, candidate 0.5.1, required by fs-math |
| E078 | P01 X10: `rch exec --base 6383b27 --clean-overlay …` | Exit 0, "Finished dev profile ... in 5m 34s", 0 error lines … |
| E079 | P01 X11: same clean overlay, `cargo +nightly-2026-08-31 …` | Exit 0 in 7.49 s; fs-qty warning: `feature(generic_const_exprs) is not supported with …` |
| E080 | P01 X12, X13: scratch consumers with `git …` | Narrow set: libgit2 clone of the 812 MB repo exceeded 500 s … |
| E082 | P01: `git log` for `frankensim/Cargo.lock` and … | HEAD Cargo.lock (last touched `d2a44387`, 2026-11-22) has no entries for workspace members … |
| E113 | P03 MD micro-benchmarks `ljbench` and `ljbench_opt` (std-only … | LJ 32,000 atoms rc 2.5 sigma: 335 ns/atom-step (round() image) and 287 … |
| E114 | P03 eigensolver benchmarks: `eigbench` (Householder tred2 + … | Rust 4.07 / 16.98 / 145.5 / 1,631 ms with residual at … |
| E147 | P04 re-run of the E008 tally (`capability-maturity.json`) … | 27 entries, L2 = 17, L1 = 10; 874 pack directories, 6,397 … |
| **G.4** | **DERIVATION** (11) | |
| E013 | `find data/matdb/seed-v1 -mindepth 1 -maxdepth 1 -type …` | seed-v1 holds 874 packs; 97.2% of uncertainty rows are `unstated` |
| E026 | ripgrep over all `~/projects/franken*` and `asupersync` for … | No molecule graph, SMILES/InChI parser, force field, MD integrator, electronic-structure method, crystallography … |
| E046 | `rg -il 'smiles/molecular dynamics/force.field/formulation' …` | No FrankenSim document specifies a molecular, cheminformatics or formulation layer; hits are … |
| E104 | P02 keyword sweeps over `frankensim/crates/` for hydroly\* … | No condensed-phase hydrolysis, plasticization, swelling, network-statistics, physical-aging or tack model found; hits … |
| E105 | P02 greps over `frankensim/data/matdb/seed-v1` (38 … | No soft-touch PU or polyol-specific pack; no PU aging/humidity series (aging text … |
| E109 | grep counts over … | Metal kernels take float or half arguments only (46 `device const float` … |
| E112 | P03 `rg homogeniz` over `frankensim/crates`; `rg` over … | No dedicated voxel conduction-homogenization solver found; matdb has no foam cell-size or … |
| E115 | P03 `derive.py` sections 1-6 (source and output … | Per-run atom-step budgets (naive Rust 1.08e9-4.08e9; LAMMPS-class 4.6e9-6.6e9; GROMACS-class 1.6e10-3.6e10); Tg scan … |
| E144 | P04 matdb greps: `grep -ri 'glass.transition' data/matdb` … | Every matdb Tg scalar has `unstated` uncertainty; a DMA value (ASTM E1640 … |
| E145 | P04 absence greps: CRPS, Winkler, interval-score, Brier … | Count 0 for scoring-rule strings; no between-lab or random-effect model strings in … |
| E146 | P04 scratch Python scripts (scipy 1.18.1); formulas … | Fragility-based rate shift 1.5-9 K per decade; tolerance feasibility table (sigma_total at … |
| **G.5** | **EXTERNAL** (28) | |
| E083 | Tian et al., Polymers 8(5):197 (2016), … | Quoted: "the hydrolysis of ester links on polymer backbone at 70 °C … |
| E084 | OSTI 1074589 (plasticized Estane 5703 aging), … | Quoted: "The hydrolytic degradation study is focused on chain scission reactions of … |
| E085 | US7345109B2, … | Quoted: soft-feel coatings whose "binders used here are aqueous polyester-polyurethane dispersions" show … |
| E086 | PCI Magazine, … | Quoted: hydrolysis test "90 °C with 90% humidity"; creams and suntan lotions … |
| E087 | Zhou & Koltisko, JCT CoatingsTech, April 2005 … | Quoted: soft feel requires low Tg and low crosslink density while chemical … |
| E088 | OSTI 758888 (Estane 5703 hydrolytic degradation), … | Quoted: "heating decreases the modulus and ultimate stress for both the dry … |
| E089 | Abbott, Dahlquist criterion, … | Quoted: "G' should be < 0.1MPa"; Dahlquist's value "should be 0.3MPa" but … |
| E090 | NCSU TPACC, … | Quoted: Qmax "indicates the instantaneous thermal feeling sensed when there is initial … |
| E091 | Zhang, Fan, Tao & Yick, J. Colloid … | Quoted: DSC cooling of microencapsulated n-octadecane "is affected by the average diameters" … |
| E092 | Moreland, Virginia Tech dissertation (flexible slabstock PU … | Quoted: "Up to 100°C, temperature accelerates the viscoelastic decay"; a significant increase … |
| E093 | Duncan, Akutagawa, Ramier & Busfield, Macromolecules … | Quoted (rubbers): "a breakdown of the original network and the simultaneous creation … |
| E094 | US8604094B2, … | Quoted: "Compression set is a measure of permanent partial loss of original … |
| E116 | LAMMPS docs https://docs.lammps.org/Speed_measure.html and … | Quoted: rhodopsin is "a system of 32000 atoms using the CHARMM force … |
| E117 | Kutzner et al. 2019, "More bang for … | MEM benchmark "81,743" atoms, 2 fs, 1.0 nm cutoff, PME spacing 0.12 … |
| E118 | Gudla & Zhang 2024, J. Phys. Chem. … | Quoted: "At each temperature, a 2 ns equilibration followed by a 2 … |
| E119 | Bujok et al. 2025, arXiv 2501.05090 (PDF … | Quoted: Table S2 "Total number of atoms 59840", "LJ and Coulomb cutoff … |
| E120 | GPU4PySCF, arXiv 2404.09452 v2 (HTML, fetched, raw … | Quoted: Vitamin C (20 atoms, def2-TZVPP, B3LYP, A100) "SCF, gradient, and Hessian … |
| E122 | Darouich et al. 2025, arXiv 2507.16521 (PDF … | Quoted: CI-NEB run "until convergence ... or a maximum of 500 iterations" … |
| E124 | Tomblin, Opliger & Ng, DOT/FAA/TC-15/28 (Sept 2016) … | Quoted: "Seven laboratories participated in the interlaboratory study" (ASTM D7028-07); dry "repeatability … |
| E125 | PolyMetriX dataset docs, … | Quoted: several sources "originated from the Bicerano handbook"; "We first corrected these … |
| E126 | Zenodo record 15783761 (Kunchapu & Jablonka, "Curated … | Licence stated as "Creative Commons Attribution 4.0 International"; upstream licence chain not … |
| E127 | PoLyInfo home page, https://polymer.nims.go.jp/ (fetched, … | Quoted (Japanese): copyright of the database system belongs to NIMS; reproduction, copying … |
| E128 | Open Polymer Challenge post-competition report, arXiv … | Quoted: "All properties are obtained through MD simulations"; 511 Tg training labels … |
| E129 | Celina, Gillen & Assink (2005), Polym. Degrad. … | Quoted: "evidence of non-Arrhenius behaviour (curvature)"; "two competing reactions"; polypropylene "crossover temperature … |
| E130 | BSI listing for BS EN IEC 60216-1:2026 … | Quoted: "no transition, in particular no first-order transition, ... is expected to … |
| E131 | IEC 60216-3 ed3 preview PDF (table of … | ToC lists section 6.3.2 "Linearity test (F-test)"; procedure text and significance level … |
| E132 | G. Sime, "Glass transition temperature of polymeric … | Quoted: "The Tg by DSC, TMA or DMA rarely will be the … |
| E133 | Allen, Burnello & Ziegel, arXiv 2508.18034 (abstract … | Quoted: "such coverage checks are typically unconditional and therefore relatively weak"; discusses … |
| **G.6** | **EXTERNAL-UNVERIFIED** (17) | |
| E039 | Gibson & Ashby, \*Cellular Solids\* (2nd ed. … | Foam modulus and strength scale with relative density by power laws whose … |
| E040 | Dahlquist criterion (adhesion literature) | Pressure-sensitive tack appears when the storage modulus at ~1 Hz falls below … |
| E041 | Polyurethane coatings literature | Soft-touch coatings are commonly 2K polyurethanes; ester-linked polyols hydrolyse under heat/humidity; plasticizer … |
| E042 | WLF / time–temperature superposition; Arrhenius accelerated … | Time–temperature superposition holds for thermorheologically simple polymers only; Arrhenius extrapolation of accelerated … |
| E043 | Phase-change-material literature | Paraffin and other PCMs supply latent heat over a melting range; microencapsulated … |
| E095 | Lang, Assink & Celina, core.ac.uk 71145992 (fetch … | Snippet: polyester urethane at 80/95 °C and 100% RH reportedly "converts to … |
| E096 | Possart & Zimmer, Contin. Mech. Thermodyn. 2022 … | Snippet: water acts mainly physically in a PU network, replacing urethane H-bonds … |
| E097 | 2018 Polym. Degrad. Stab. study of aromatic … | Snippet: UV changes "predominantly occurred at the surface" |
| E098 | Consumer review of PCM cooling products (snippet … | Snippet: once the PCM is "fully liquefied, it cannot absorb excess heat" |
| E099 | 2025 bio-based flexible PU/PCM foam study (snippet … | Snippet: the study reportedly "confirmed resistance to cyclic loading" |
| E100 | P02 bounded web literature search (topics listed … | No fetched on-point source was found for: oligomer or sol-fraction migration causing … |
| E121 | GPU4PySCF README speedup table (seen via search … | "Speedup with GPU4PySCF v0.6.0 on A100-80G over Q-Chem 6.1 on 32-cores CPU" … |
| E123 | Soft Matter 2022, d2sm00851c (abstract via search … | Snippet: a cooling-rate correction is "unnecessary for accurate Tg prediction" given typical … |
| E134 | Mettler-Toledo UC181, PS DSC vs DMA (site … | Snippet: Tg at 20 K/min about 10 K above Tg at 2 … |
| E135 | Rieger 1996 PS round robin (Springer login … | Snippet: "107 °C ± 2 K" from DTA |
| E136 | ASTM E1356 precision section (iteh preview PDFs … | Snippet indicates E1356 has a precision section; its DSC reproducibility values were … |
| E137 | Gneiting & Raftery 2007, strictly proper scoring … | Cited as the standard source for interval-score and CRPS propriety; not verified … |
| **G.7** | **OWNER_FACT** (2) | |
| E002 | Owner request in this session, 2026-11-27 | Requirements and the two example design tasks quoted above; instruction to use … |
| E003 | Owner answers in this session | Brenner pass runs as a live NTM squad (cc+cod+agy); process artifacts live … |

## Appendix H · MOR fold-in

### H.1 Run summary

**FACT** (`MOR_CLAIMS.jsonl`, counted with python; report header). Run `20261127T185330Z`, case cutoff 2026-11-27
18:55 UTC, audits 21:06–21:20 UTC. Five isolated generation passes and one synthesis; fresh auditors who authored none
of the claims they audited (AUD01–AUD03; audit loads AUD01 62, AUD02 54, AUD03 33, AUD04 3 claims).

| Pass | Operator | Claims | VERIFIED | PARTIALLY_SUPPORTED | HYPOTHESIS | REJECTED | DUPLICATE |
|---|---|---|---|---|---|---|---|
| P00-BASELINE | baseline mapper | 46 | 29 | 13 | 3 | 1 (C029) | 0 |
| P01-SD | systems/dependency, with executions | 16 | 10 | 4 | 1 | 0 | 1 (C062 = C009) |
| P02-FM | failure modes / causal chains | 33 | 21 | 9 | 3 | 0 | 0 |
| P03-FQ | Fermi budgets against RULE 1.1 | 21 | 9 | 12 | 0 | 0 | 0 |
| P04-SB | statistics and calibration | 33 | 22 | 9 | 2 | 0 | 0 |
| SYNTHESIS | synthesizer (C150–C152) | 3 | 0 | 3 | 0 | 0 | 0 |
| **Total** | | **152** | **91** | **50** | **9** | **1** | **1** |

Claim types: observation 46, deductive 36, causal 17, question 16, design option 16, recommendation 9, forecast 9,
value 3. Novelty: NOVEL 118, ELABORATED_KNOWN 33, CONFIRMED_KNOWN 1. Limits the plan inherits: all passes and auditors
were subagents of one model family, so agreement is not independent confirmation; the loss ordering is a lead-agent
construction (C001, HYPOTHESIS); owner values were not inspectable (E002 survives as a summary); no Tier B consumer
compile and no Apple Silicon build exist (§0.6).

### H.2 Recommendations and where the plan uses them

| ID | Recommendation (MOR class) | Canonical claims | Disposition | Where |
|---|---|---|---|---|
| R001 | Tier-A-like crates by exact git rev (ROBUST) | C038 PS; C055 V | **Adopted**; fallback a FrankenChemistry-owned pinned clone, never the shared tree (D-010) | ADR-012; §41 |
| R002 | Gate Tier B on one probe; pass → in-process airlock (EXPERIMENT_FIRST) | C002 PS | **Adapted**: probe kept (G-WK-00); in-process **rejected as default**; worker until RECONV (D-011) | §43 |
| R003 | fastmcp_rust MCP in its own workspace (CONDITIONAL) | C038 PS; C019 V | **Adopted** | ADR-008; §29.1 |
| R004 | Reuse fs-evidence semantics; build only missing pieces (ROBUST) | C148, C033 PS | **Adopted**; no parallel colour or ladder; generic pieces as asks | ADR-003; UA-16, UA-17; §6 |
| R005 | Two-rung claim ladder; promotion separate from monitoring (ROBUST) | C121, C132 V; C131 PS | **Adopted** as ER-N/E0/E1/V; CP lower bound over clusters | ADR-014; §6.5, §10.5 |
| R006 | Method, rate, frequency in property identity; σ_r, σ_R (ROBUST) | C124 V; C128 PS | **Adopted**; local keys, UA-03 upstream form (X-R1-7) | §8 |
| R007 | Corpus controls and licence audit before any Tg corpus (ROBUST) | C137 V; C139 PS | **Adopted**; PolyMetriX T-OPEN with lineage audit | §33.5; G-DATA-03 |
| R008 | Durability evidence rules; forecasts, never service life (ROBUST) | C142, C091 V; C143 PS | **Adopted** | §9; G-DUR-* |
| R009 | Coating physics placement, state, order via LawNode (CONDITIONAL) | C076, C089, C088 PS | **Adapted**: ownership agreed (E006); LawNode rejected without a consumer (ADR-011); interim owner OPEN (D-007); three state variables (D-008) | §19, §39 |
| R010 | Foam model set; two-scale voxel conduction (CONDITIONAL) | C090 V; C112 PS | **Adapted/deferred**: analytic bounds first; 3-D fallback is a worker consumer of fs-conduction | §16 |
| R011 | Assign bottom-up methods under RULE 1.1 (CONDITIONAL) | C114, C109, C115 PS | **Adapted**: no QM crate in months 0–12 (D-014); MD W7 pilot only; full ladder as gated lanes (ADR-015) | §17, §18 |
| R012 | Coordinate foam data upstream (ROBUST) | C028 PS | **Adopted** as UA-27 | §32 |
| R013 | Native gym, no RL dependency in v1, fs-vvreg partitions (ROBUST/EXP.) | C037 V; C035 PS | **Adopted**: protocol-run atom; fs-bo worker-only; M1 needs none | §22, §27 |
| S001 (C150) | First-quarter sequence | PS | **Adopted in corrected form**: a dependency-ordered set, not a serial chain | §54 |
| S002 (C151) | Conditional first journey on C095 | PS | **Not waited on**: both cooling observables scored, labelled (OPEN-OWN-05) | §38.1 |
| S003 (C152) | One owner-ruling packet | PS | **Adopted** as OPEN-OWN-01…14 in C152's order plus D-001, D-002, D-015 | §53.2 |

Other departures (meta §2): **X005** (data and code in parallel) holds for tooling, but physics expansion becomes the
month-3 branch (D-003); **C042** extrapolation below the lowest tested temperature defaults to no-claim (OPEN-OWN-12).

### H.3 Rejected tempting claims

| X | Tempting claim | Audit | Plan consequence |
|---|---|---|---|
| X001 / **C029** | "An owner directive puts expanded data in frankensim's seed-v1, with no second database" | **REJECTED**: the owner attribution covers only turning the expansion plan into tasks | Data location is OPEN-OWN-03; default a sealed local `data/chemdb` plus a destination-agnostic emitter (ADR-019) |
| X002 | Any Cargo dependency inherits a dual asupersync link and frankensim's nightly | SUPERSEDED (C006, C008, C010) | Tier A by git rev on `nightly-2026-08-31` (ADR-012, ADR-013) |
| X003 | fs-voi belongs with Tier B | Narrowed (C017): 6-crate in-repo closure | FD-06 Tier A, gated by G-GYM-08 |
| X004 | LAPACK eigensolver gives 3–6× tight-binding speed-up | Narrowed (C105): 1.2–2.0× workflow | No eigensolver credit in SRM-QM budgets |
| X005 | Data, not code, is the critical path | Narrowed (C026): both are needed | Parallel tooling; month-3 branch for physics |

### H.4 Tail hypotheses

| H | Claim | Where the plan tracks it |
|---|---|---|
| H001 (C009) | A future nightly drops `generic_const_exprs` for fs-qty | Toolchain watch at pin bumps (§41.6); UA-18; KILL-SUB-01 |
| H002 (C047) | Unit of work = experiment request answered with Evidence + receipt | Absorbed into the protocol-run atom (H-B3-C; §22) |
| H003 (C040) | Flagships are governed first-order by continuum, meso and kinetics | The thesis' middle-out order; tested per slot by BET-01, BET-14 |
| H004 (C071, C072) | Photo-oxidation and unreacted-material migration cause tack | Atlas cards and the non-volatile migrant state; dark/light and sol-extraction discriminators (§9.3, §11.2) |
| H005 (C083) | Compression cycling degrades PCM capsules | Refused as unmodelled state; DSC before/after mechanical vs thermal cycling decides (§9.3, §38.3) |
| H006 (C135) | Compilation selection biases held-out error | ER-E1 labels name their frame; prospective-set comparison (§11.2) |

## Appendix I · Prior art: adopt / adapt / reject

**FACT (B7 §1.1; DESIGN).** Runtime is pure Rust on the Franken suite: no FFI, no Python, no subprocess at runtime.
External tools run only as offline, convention-matched oracles that never enter packs or observations. Licence class
sets the clean-room wall: permissive tools may be studied; weak copyleft only as out-of-process CLI oracles; strong
copyleft behind a strict wall (black-box runs at most); proprietary, academic-only and non-commercial items are
rejected everywhere, including CI. Licences below are as B7 recorded them from the web (not re-checked here), with the
adjudicated corrections; [U] marks what neither B7 nor the adjudications verified.

**I.1 Families** (ten families; "—" = no role)

| Family | Tool or spec | Licence | Adopt (spec/format) | Reimplement natively | Offline oracle only | Reject |
|---|---|---|---|---|---|---|
| **Cheminformatics** | OpenSMILES; CTfile V2000/V3000; SMARTS subset | spec GFDL-1.2 / open specs | yes | graph, canonical identity, rings, valence/kekulize, stereo (`fchem-molgraph`, `fchem-io`) | — | — |
|  | RDKit | BSD-3 | — | — | primary | — |
|  | InChI | MIT (≥ v1.07) | — | — | tautomer audit | native rewrite |
|  | Open Babel | GPL-2.0 | — | — | — | yes (licence; loose valence) |
|  | SELFIES | Apache-2.0 | — | — | — | as primary representation (silent valence truncation) |
| **Molecular dynamics** | OpenMM | MIT core/CPU; LGPL GPU | System/Integrator split | Cx-free MD in `fchem-rung-md`: Verlet, cell + Verlet lists, SPME via `fsci-fft`, SHAKE, NPT | primary (MIT CPU) | — |
|  | LAMMPS | GPL-2.0 | — | — | black-box CLI only | porting |
|  | GROMACS | LGPL-2.1 | — | — | optional | porting |
|  | HOOMD-blue | BSD-3 | — | — | — | GPU colloid model |
| **Force fields** | OpenFF / SMIRNOFF (Sage) | CC-BY-4.0 | `.offxml` direct SMARTS typing | perception engine + Class I evaluators; tables as audited packs | with OpenMM, primary | — |
|  | TraPPE | **parameter licence unstated** (home page; meta §8); © Regents of UMN, MCCCS-MN GPL (B7) | UA functional form | — | — | shipping: **dev-only test fixtures**, nothing shipped (D-012) |
|  | GAFF2 / AmberTools | GPL-2.0+ | — | — | isolated CLI | bundling `gaff2.dat` |
|  | MARTINI 3 | Apache-2.0 | — | — | [M] CG oracle | use in M0–M12 |
|  | OPLS-AA / OPLS3e, OPLS4 | literature / proprietary | — | — | — | OPLS3e/4 |
|  | ReaxFF; COMPASS | mixed, AMS proprietary; proprietary | — | — | — | yes |
| **Electronic structure** | PySCF | Apache-2.0 | extXYZ energy/force exchange; Basis Set Exchange JSON [U] | none in months 0–12; [M] `fchem-rung-qm` after its gate (D-014) | primary | — |
|  | xtb (GFN2-xTB) | LGPL-3.0 | — | — | secondary CLI | — |
|  | DFTB+ | LGPL-3.0; `mio`/`3ob` CC-BY-SA-4.0 | — | — | — | bundling `mio`/`3ob` |
|  | Psi4 | LGPL-3.0 | — | — | optional | — |
|  | ORCA | proprietary / academic EULA | — | — | — | everywhere, including CI |
| **Machine-learned potentials** | MACE code, MACE-MP-0 weights | MIT | extXYZ training schema; equivariant MPNN pattern; committee OOD | [M] `fchem-rung-mlip` on frankentorch CPU, gated on `create_graph` | MIT weights only | — |
|  | MACE-OFF23, MACE-OMAT-0 weights | ASL (non-commercial) | — | — | — | yes |
|  | NequIP; TorchANI | MIT; MIT (data open) | — | — | TorchANI | PyTorch runtime; MLIP-first architecture |
| **Thermochemistry and kinetics** | Cantera | BSD-3 | YAML mechanism schema; detailed-balance reverse rates | **consume** fs-thermochem via `fchem-thermo-bridge`; YAML adapter; constitutive-v1 polymer kinetics cards | primary | rewriting fs-thermochem |
|  | RMG-Py | MIT | template metadata pattern | — | gas sanity only | auto-generation for solid polymer aging |
| **CALPHAD** (no flagship use; fs-material phase owners and Flory–Huggins instead) | TDB format | open text format | grammar subset, deferred [F] | none | — | on the M0–M12 critical path |
|  | pycalphad | MIT | — | — | only if an [F] lane opens | — |
|  | OpenCalphad; SGTE unary | GPL-3.0+; copyrighted | — | — | — | yes; no SGTE redistribution |
| **Materials data** | CIF; extXYZ; OPTIMADE v1.x | IUCr open; ASE convention; spec CC-BY-4.0, tools MIT, provider data varies | yes | codecs in `fchem-io`; lattice/symop ops via `fsci-linalg` | — | ingestion without a per-provider licence gate |
|  | pymatgen; ASE | MIT; LGPL-2.1+ | — | — | primary (CIF, symops); secondary CLI (extXYZ) | Python runtime coupling |
|  | Materials Project | CC-BY-4.0 | — | — | — | laundering MP DFT as `Validated` |
|  | matminer | Modified BSD | citation-tagged featurizer trait | — | — | inorganic featurizers for amorphous PU |
| **Polymer informatics** | BigSMILES; Olsen tools | open; MIT/BSD-3 | stochastic notation | parser/serialiser (`fchem-polymer`, `fchem-io`); GC; network rung | Olsen parser | plain SMILES for networks |
|  | PolyMetriX Tg dataset | **CC-BY-4.0**, Zenodo 15210035, pinned DOI 10.5281/zenodo.15210035 + md5 (DR-X2-13); code MIT (B7); upstream terms [U] | — | — | T-OPEN data after the lineage audit; linear repeat units only | network use |
|  | RadonPy PI1070 | BSD-3 at repo level; data-under-code-licence counsel note [U] | equilibration protocol as `ProtocolCard` | — | `Computed-MD` ρ, c_p, k only; **no Tg column** (DR-X2-14) | Tg role |
|  | PoLyInfo | restricted NIMS ToS: **no redistribution** | — | — | — | scraping, bulk ingest (T-QUARANTINE) |
|  | Polymer Genome | proprietary / academic | — | — | — | API use, scraping |
| **Formulation and DOE** | Scheffé mixture models; extreme vertices; D-optimal | methods | yes | mixture-simplex DOE in `fchem-formulation`; BO/VOI on fs-voi, fs-surrogate (fs-bo worker-only, FD-12) | — | — |
|  | BayBE; BoTorch/Ax | Apache-2.0; MIT | — | — | BO and Pareto oracles | — |
|  | pyDOE3; skopt; Optuna; EDBO+ | BSD-3; BSD-3; MIT; MIT | — | — | pyDOE3 classical DOE | Optuna/skopt as primary mixture optimiser |
|  | Design-Expert; JMP | proprietary | — | — | — | everywhere, including CI; RL/PPO formulation steps |

**I.2 Data-source licence rulings (FACT unless marked).** NIST Standard Reference Data is **not public domain**: the
SRD Act (15 U.S.C. § 290e) applies, so every SRD source, including the WebBook, goes to T-FACTS or T-QUARANTINE by
rule; NIST works outside the SRD Act are T-OPEN under 17 U.S.C. § 105 with US jurisdiction recorded (DR-X2-12).
Printed van Krevelen and Bicerano group tables: reproduction rights [U] (OPEN-OWN-13). OpenFF Sage is CC-BY-4.0 per
B7; its suitability for n-alkane PCM liquids is [U] (D-012). T-FACTS's 32-claims-per-source cap is policy, not law (R1
§4.5).

**I.3 Interoperability formats (B7 §0.2; timing D-009)**

| Format | Direction | Owner | Arrives | Refusal codes |
|---|---|---|---|---|
| SMILES / BigSMILES | read, write | `fchem-molgraph`, `fchem-polymer`, `fchem-io` | M0 (subset) / with `fchem-polymer` | `FCHEM-IO-SMILES-{SYNTAX,VALENCE,STEREO-AMBIG}`, `FCHEM-IO-BIGSMILES-DESC` |
| mol / SDF V2000, V3000 | read, write | `fchem-io` | with a consumer; SD tags quarantined as `UntrustedSdMetadata` | `FCHEM-IO-SDF-{V2000-OVERFLOW,QUERY-FEATURE,SGROUP-UNMAPPED}` |
| CIF 1.1 / 2.0 (subset) | read, write | `fchem-io` | when a pack or journey names a consumer | `FCHEM-IO-CIF-{DISORDER,MISSING-SYMOPS,CELL-INVALID}` |
| XYZ / extXYZ | read, write | `fchem-io`, `fchem-rung-md` | with `fchem-rung-md` | `FCHEM-IO-XYZ-{UNIT-AMBIG,COLUMN-MISMATCH,PBC-MISMATCH}` |
| OPTIMADE JSON v1.x | offline import, write | `fchem-io`, `fchem-packs` | with a consumer; no live network calls in runs | `FCHEM-IO-OPTIMADE-{LIC,DISORDER}` |
| FSMATPK, FSMODPK, constitutive-v1 | worker inputs | `fchem-wire`, worker | M1 | computed packs carry an empty `ObservationDataset` |
| Cantera YAML; CALPHAD `.tdb` | read | `fchem-thermo-bridge`; none | M2; deferred [F] | — |

Every format ships with planted refusals and a supported-subset round trip (D-009).

## Appendix J · Decision records (ADR register)

| ADR | Decision | Authority |
|---|---|---|
| ADR-001 | Rung crates are `fchem-rung-{gc,network,meso,md}`; bare `fchem-gc` etc. are aliases | DR-X3-14; B6 §5.2 |
| ADR-002 | The graph crate is `fchem-molgraph`; `fchem-graph`, `fchem-structure`, `fchem-mol` are aliases | DR-X3-14; B7 §1.2 |
| ADR-003 | One claim crate, `fchem-claim`, absorbs `fchem-ladder`, the claim half of `fchem-provenance` and B4's `evidence_bridge`; `ClaimOriginClass` is deleted | X1 I-6; DR-X2-11 |
| ADR-004 | One admission crate, `fchem-admit`, holds the only `AdmissionVerifier`; deny-all until `fchem-ledger` provides a `ReceiptStore`. A separate crate keeps the authority surface small and the `check-color` rule crate-scoped | IW-02; DR-X1-3; R1-RULING |
| ADR-004 (amended) | `Verified` for model-free enclosures may be minted from M0; `Validated` stays deny-all until a `ReceiptStore` and an independent acquisition commitment exist | D-005; DR-X4-9; meta §8 item 3 |
| ADR-005 | Licence tiers, quarantine and corpus sealing live in `fchem-packs`, which absorbs `fchem-corpus` | B7 §1.2; B5 §5.1 |
| ADR-006 | B4 modules map to crates: material → `fchem-formulation` + `fchem-registry`; specimen → `fchem-specimen`; durability → `fchem-durability`; evidence_bridge → `fchem-claim` + `fchem-packs`. Folding specimen/durability into the registry is rejected: order-sensitive history is a different invariant from content identity | X1 I-6; B6 §5.2 |
| ADR-007 | A new L1 crate, `fchem-wire`, holds the `FCHEMWK` v1 frame; it must build in both workspaces, so not in Cx-bearing `fchem-fsim-client` | DR-X5-9; X5 E-2; R1-RULING |
| ADR-008 | `fchemd` is a second bin of `fchem-cli`; `fchem-mcp` is a separate workspace while fastmcp_rust is on asupersync `=0.6.2` | B3 §6.2; C018, C019 (R003) |
| ADR-009 | `fchem-vv` owns gauntlet drivers (non-release `gauntlet` feature), planted fixtures, the `fchem-claims.json` checker and the fs-vvreg wrapper; `fchem-arena` owns the scoring null comparators | B5 §6.1; B6 §5.6 |
| ADR-010 | Kinetics algebra belongs to fs-thermochem, reached only through `fchem-thermo-bridge`; no `fchem-*` rate-law algebra; missing condensed-phase forms are UA-07/UA-08 | E006; C076, C089 |
| ADR-011 | No edits to fs-material or fs-couple; new behaviour enters as data or as `fchem-laws` adapters on owners' traits; `LawNode` only where a `ConstitutiveGraph` consumer exists | B1 §5.3; DR-X5-8 |
| ADR-012 | Tier A is consumed by exact git rev or a FrankenChemistry-owned pinned clone, never a bare path into the shared tree (supersedes B1 Amendment 3); Tier B only in the worker, after R002 | C005, C057, C014, C045; R001, R002; DR-X5-6 |
| ADR-013 | The main toolchain is `nightly-2026-08-31`; the worker uses it if R002 passes on it, else X-R1-4 | C007, C008 |
| ADR-014 | Colliding IDs are renamed: scale rungs SR0, SR1a, SR1b, SR2, SR3, SRM-*; durability DUR0–DUR4; claim rungs ER-*; milestones M0–M6, never months | collision across B2, B4, MOR; R1-RULING |
| ADR-015 | The full ladder is roadmap work: SR3 and SRM lanes designed in full, built M2–M6 as budgeted campaign lanes, off the critical path until their admission gates pass; gated, never dropped | Lead operator (spine §3); OPEN-OWN-04 |
| ADR-016 | The creation schedule is dependency-closed: no crate depends on a later one; minimal versions move earlier or features defer; every move recorded; R1's separate crates kept, X-R1-6 merges not taken by default; KILL-PORT-02 and the 14-day freeze enforced | Lead operator; D-002; OPEN-OWN-09 |
| ADR-017 | Times are "month n"; M0 = months 0–2, M1 = 2–6, M2 = 6–12, M3 = 12–18, M4 = 18–24, M5 = 24–30, M6 = 30–36; DUR4 needs ≥ 59 units through the full horizon; under a 24-month cap no DUR4 claim is made | Lead operator; X-R1-5; OPEN-OWN-08 |
| ADR-018 | Every owner question defaults to meta §6, except "bottom-up": full ladder designed, middle-out critical path, SR3/SRM gated lanes, MD/QM compute only inside RULE 1.1 envelopes until OPEN-OWN-02 | Lead operator; OPEN-OWN-04 |
| ADR-019 | Consume, never fork: FrankenSim and siblings are read-only; every change there is an upstream ask routed through the owner; corpus-bound data leaves through a destination-agnostic emitter | Lead operator; C030; OPEN-OWN-03 |

ADR-016.1–.n (creation-schedule moves) are recorded in §44.3.

## Appendix K · ID index

Every ID defined in the plan after reconciliation, plus canonical IDs the parts cite from R1
or the spine without restating them. *Defined in* is the first definition in plan order; *also* lists later
restatements (same meaning). Meanings are at most twelve words. Generated at integration from the plan text.

Total: 817 IDs.

### GOAL — Goals (17)

| ID | Meaning | Defined in |
|---|---|---|
| GOAL-01 | Every number crossing a crate boundary is a typed claim (origin × … | §4.1 |
| GOAL-02 | Positive authority is minted only by fchem-admit: Verified from model-free enclosures | §4.1 |
| GOAL-03 | Exact, content-addressed, state-qualified identity for elements, formulas, molecular graphs, polymers, formulations, routes … | §4.1 |
| GOAL-04 | The full ladder SR0–SRM designed | §4.1 |
| GOAL-05 | FrankenSim continuum laws (Prony/WLF, PcmComposite, enthalpy conduction) through the batched worker, with … | §4.1 |
| GOAL-06 | A virtual instrument library of protocol cards over a closed set of … | §4.1 |
| GOAL-07 | A gym of protocol runs, studies, tasks and campaigns with tri-state verdicts … | §4.1 |
| GOAL-08 | A design loop over a real-ingredient catalogue in formulator units, with constraints … | §4.1 |
| GOAL-09 | Analysis workflows: DMA master curves, WLF/TTS fitting with validity tests, DSC Tg … | §4.1 |
| GOAL-10 | FrankenSim's database extended with measured, uncertainty-bearing, licence-clean cards via the lab kit … | §4.1 |
| GOAL-11 | Durability on DUR0–DUR4 as registered forecasts, comparisons, mechanism discrimination and refusals, scored … | §4.1 |
| GOAL-12 | A four-tier licence firewall and clean-room boundary, enforced mechanically at build time | §4.1 |
| GOAL-13 | A chemistry gauntlet (CG0–CG5, CGX, CGR, CGO) with two-directional liveness and a … | §4.1 |
| GOAL-14 | RULE 1.1 hard envelopes in the runtime | §4.1 |
| GOAL-15 | An agent-first surface: fchem, fchemd, MCP | §4.1 |
| GOAL-16 | Flagships as data: J-A and J-B journeys | §4.1 |
| GOAL-17 | Suite consumption by closure tier: Tier A by exact git rev | §4.1 |

### NONGOAL — Non-goals (9)

| ID | Meaning | Defined in |
|---|---|---|
| NONGOAL-01 | Service-life claims ("years of life") from a model, a formula or accelerated … | §4.2 |
| NONGOAL-02 | Regulatory, toxicological, REACH/RoHS or safety certification | §4.2 |
| NONGOAL-03 | Wet-lab automation, procurement, instrument control, physical test execution | §4.2 |
| NONGOAL-04 | A foreign chemistry runtime: no FFI, PyO3 bridge or runtime subprocess to … | §4.2 |
| NONGOAL-05 | Forking or editing FrankenSim or any sibling | §4.2 |
| NONGOAL-06 | A general-purpose electronic-structure or MD package as a product | §4.2 |
| NONGOAL-07 | Claims about human perception as such (perceived tack, perceived coolness) | §4.2 |
| NONGOAL-08 | An RL environment step as the gym's unit of work | §4.2 |
| NONGOAL-09 | Business model, pricing, partners and IP | §4.2 |

### NS — North-Star scenarios (9)

| ID | Meaning | Defined in |
|---|---|---|
| NS-01 | J-A cooling foam design loop | §5 |
| NS-02 | J-B "will it turn sticky?" | §5 |
| NS-03 | DMA → master curve → card → claim | §5 |
| NS-04 | Virtual DSC on a PCM coupon | §5 |
| NS-05 | GC screen of many polyols | §5 |
| NS-06 | Lab round trip to Validated(regime) | §5 |
| NS-07 | An agent games the gym and is caught | §5 |
| NS-08 | "Give me years of life" for the foam | §5 |
| NS-09 | A third flagship added as data | §5 |

### BET — Bets (23)

| ID | Meaning | Defined in |
|---|---|---|
| BET-01 | Middle-out has value | §2 |
| BET-02 | The worker airlock is affordable | §2 (also §43.5) |
| BET-03 | Journey-first holds the crate count | §2 (also §44.4) |
| BET-04 | The gauntlet catches real defects in shipped claims | §2 |
| BET-05 | Flagship data exist: one rights-cleared crosslinked-PU series (varying index, polyol Mn or … | §2 |
| BET-06 | The PCM thermal chain is faithful | §2 |
| BET-07 | A cheap learner competes with group contribution: homopolymer Tg QSPR versus GC … | §2 |
| BET-08 | Chemistry beats the rule of thumb: rule-undecidable within-class coating pairs exist and … | §2 (also §39.9) |
| BET-09 | W7 MD is correct and fits: pure-Rust MD with admitted parameters reproduces … | §2 |
| BET-10 | G′ transfers to tack: G′ near 1 Hz at skin temperature orders … | §2 (also §39.9) |
| BET-11 | Within-family barriers rank: tight-binding relative barrier error within a homologous family is … | §2 |
| BET-12 | Authority cannot leak: no positive colour without a receipt-backed admission | §2 |
| BET-13 | Value-based scheduling earns its place: VOI beats heuristic_choice on a sealed pilot … | §2 |
| BET-14 | The bottom-up bet: at least one SR3 or SRM slot passes per-slot … | §2 (also §17.7) |
| BET-15 | The gym-integrity bet: foil audit and null arms catch every planted specification … | §2 (also §28.1) |
| BET-16 | Gates catch real defects (β-B6-1), the registry-level measure of BET-04 | §2 |
| BET-17 | Planted sets are not self-grading (β-B6-2) | §2 |
| BET-18 | Worker-count-invariant MD is cheap (β-B6-3) | §2 |
| BET-19 | The gauntlet fits CI (β-B6-4) | §2 |
| BET-20 | Realistic instrumentation pays (B3 BET-G1, amended in §23.1): realistic instrument cards improve … | §2 |
| BET-21 | Reserved for B3 BET-G2 (anchored contrast has skill) | §2 |
| BET-22 | Blind virtual confirmation stops chance promotions (B3 BET-G4): the adversary bound holds … | §2 |
| BET-23 | Sealed predictions accumulate (B3 BET-G5): one family (PCM latent heat, or a … | §2 |

### INV — Invariants (120)

| ID | Meaning | Defined in |
|---|---|---|
| INV-CLM-01 | No fchem-* public type has a field of type fs_evidence::Color | §6.9 |
| INV-CLM-02 | Exactly one impl AdmissionVerifier in the main workspace, in fchem-admit | §7.7 |
| INV-CLM-03 | UsePermission is granted by grant(), never declared | §6.9 |
| INV-CLM-04 | Every axis of §6.7 composes weakest-input-wins | §6.9 |
| INV-CLM-05 | flip_prob is Some only with a calibration receipt for the edit class … | §6.9 |
| INV-CLM-06 | Rank crosses scales only through a declared monotone map, else Prior | §6.9 |
| INV-CLM-07 | A refusal absorbs | §6.9 |
| INV-CLM-08 | ClaimClass is never extended | §6.9 |
| INV-CLM-09 | Compilation-derived scores cap at ER-E1 | §6.9 |
| INV-CLM-10 | Promotion statistics and demotion monitors are separate code paths | §6.9 |
| INV-CLM-11 | Deserialized authority is re-admitted | §7.7 |
| INV-CLM-12 | Every refusal carries a code, a cause and a fix naming a … | §7.7 |
| INV-CLM-13 | An anchor is Measured, has ≥ 1 observation and stated uncertainty, checked … | §7.7 |
| INV-CLM-14 | A forecast is scorable only if its registration precedes the resolving observation's … | §10.6 |
| INV-CLM-15 | Calibration status is computed from the ledger | §10.6 |
| INV-CLM-16 | Every monitor alarm opens an AN record | §11.4 |
| INV-DATA-01 | Independence is counted in clusters, not rows | §10.6 |
| INV-DATA-02 | ER-E1 scoring uses grouped splits | §10.6 |
| INV-DATA-03 | Cross-code agreement is verification, not experiment | §10.6 |
| INV-DATA-04 | Datasheet ranges stay intervals | §31.7 |
| INV-DATA-05 | No FrankenSim pack is copied into data/chemdb | §32.10 |
| INV-DATA-06 | For a given EmitRequest, the TSV and compiled bytes are identical for … | §32.10 |
| INV-DATA-07 | Every emitted pack names a consumer | §32.10 |
| INV-DATA-08 | The tier comes from licence-map.toml, never from an upstream permitted string | §33.6 |
| INV-DATA-09 | An unknown or unmapped licence is T-QUARANTINE | §33.6 |
| INV-DATA-10 | No corpus is evidence before its lineage audit and de-duplication | §33.6 |
| INV-DATA-11 | An observation enters chemdb only with a raw-payload hash, a seal-bound SpecimenRef … | §35.2 |
| INV-DATA-12 | Every fit is a deterministic gym study, with fitter version and regularization … | §36 |
| INV-DATA-13 | Every derived basis is an exact simplex (G-VV-CG0-04) | §31.7 |
| INV-DATA-14 | No action edits achieved state (DR-X1-6) | §31.7 |
| INV-DATA-15 | Every formulator-kind conversion names its constant set and emits a ConversionReceipt | §31.7 |
| INV-DUR-01 | Durability outputs are DurabilityForecast, ExposureBoundedComparison, AccelerationMapping, DutyReliabilityBound, MechanismDiscrimination or a refusal | §9.8 |
| INV-DUR-02 | No claim below the lowest tested temperature or beyond the observed horizon | §9.8 |
| INV-DUR-03 | A claim citing an in-window linearity test carries detector power against a … | §9.8 |
| INV-DUR-04 | Coating state carries §9.3's three variables as distinct slots | §9.8 |
| INV-DUR-05 | DUR4 needs ≥ 59 independent units through the full horizon and CR-07 … | §9.8 |
| INV-DUR-06 | Chamber time, cycle count and field time are never equated by default | §9.8 |
| INV-DUR-07 | Every DUR claim names its endpoint contract, population and horizon | §9.8 |
| INV-GYM-01 | A verdict is a pure function of the records, the TaskId and … | §22.5 |
| INV-GYM-02 | A virtual record never carries Validated | §22.5 |
| INV-GYM-03 | ProtocolId and TaskId are content hashes | §22.5 |
| INV-GYM-04 | Every run lands in exactly one RunOutcome column and every (candidate × … | §22.5 |
| INV-GYM-05 | Only parameters with stated uncertainty are randomised | R1 §3.3 (B3); used §27.4 (not restated) |
| INV-GYM-06 | Seal precedes ingest; amended: registered before acquisition | R1 §3.3 (B3; amended DR-X4-9) (not restated) |
| INV-GYM-07 | Discovery cannot read evaluation-only content | R1 §3.3 (B3); used §27 (not restated) |
| INV-GYM-09 | "Years" is never an observable; exposures are named stages | R1 §3.3 (B3); used §29 (not restated) |
| INV-GYM-10 | Conservation audits run on every virtual record | R1 §3.3 (B3); used §48 (not restated) |
| INV-GYM-11 | The verb schema is identical across CLI, MCP and the annex | §29.6 |
| INV-GYM-12 | VirtualObservation and MeasuredObservation are distinct types sharing ObservationShape | §22.5 |
| INV-GYM-13 | Every readout binds to a realised checkpoint on the specimen lineage | §24.3 |
| INV-GYM-14 | Achieved-state quantities are never actions, only outputs or constraints | §26.3 |
| INV-GYM-15 | Foil cards (§28.1) create foil: true specimens that are never candidates (INV-GYM-15 … | §24.1 |
| INV-GYM-16 | A null that cannot predict records no prediction; never dropped | §25.5 |
| INV-GYM-17 | The G′ tack screen never removes a candidate and never accepts | §23.4 |
| INV-GYM-18 | Envelope usage is cumulative across retries and resumes | §28.4 |
| INV-GYM-19 | No emitted value lacks a Claim Passport | §29.4 |
| INV-ID-01 | A quantity-changing method is in the key | §8.7 (also §30.7) |
| INV-ID-02 | State is a mandatory card axis, never in the key | §8.7 |
| INV-ID-03 | Unknown context is *_known [0,0], never absent or zero | §8.7 |
| INV-ID-04 | No pooling across method keys without a registered transfer model with its … | §8.7 (also §30.7) |
| INV-ID-05 | Every scoring reference carries method, independence group, σ_r and σ_R/σ_L sources | §8.7 |
| INV-ID-06 | The legacy glass_transition_temperature key never anchors | §8.7 |
| INV-ID-07 | A re-key never changes a source claim id or byte | §30.7 |
| INV-ID-08 | A lot is a receipt and never part of IngredientRef | §30.7 |
| INV-ID-09 | Every identity is 32 bytes over a canonical, schema-tagged encoding | §30.7 |
| INV-ID-10 | Undetermined stereo, tautomer, protonation or composition stays explicit | §30.7 |
| INV-ID-11 | Specimen and exposure history never enter MaterialStateId | §30.7 |
| INV-ID-12 | FormulationId is independent of ProcessRouteId | §30.7 |
| INV-PROT-01 | Kernels contain no constitutive law and no protocol-specific branch | §23.2 |
| INV-PROT-02 | Standard relation is InspiredBy unless a pinned, licensed edition exists | §23.3 |
| INV-RUNG-01 | Receiving-law rule (§12.4) | §12.7 |
| INV-RUNG-02 | A state-sensitive slot refuses a subject without a StateCheckpointRef (FCHEM-RUNG-STATE-REQUIRED) | §12.7 |
| INV-RUNG-03 | Any input with in_domain = false makes the consumer refuse (FCHEM-RUNG-OUT-OF-DOMAIN) | §12.7 |
| INV-RUNG-04 | Refusals propagate as values | §12.7 |
| INV-RUNG-05 | Rank crosses scales only along declared monotone maps with other inputs fixed … | §12.7 |
| INV-RUNG-06 | Every rung kernel exposes estimate_cost(slot, subject) -> Budget and is refused when … | §12.7 |
| INV-RUNG-07 | SR0 infers no property: no Tg, density or reactivity from a name … | §13.5 |
| INV-RUNG-08 | Undetermined stereo or tautomer state is part of identity | §13.5 |
| INV-RUNG-09 | Full group coverage or refusal | §14.4 |
| INV-RUNG-10 | GC or QSPR Tg is keyed to its own descriptor and never … | §14.4 |
| INV-RUNG-11 | Network outputs are a ModelBracket (ideal, kMC) | §15.4 |
| INV-RUNG-12 | Cellular cards recover both endpoints or declare ρ_max and refuse beyond it | §16.6 |
| INV-RUNG-13 | The tack screen never discards or accepts | §16.6 |
| INV-RUNG-14 | Absolute MD Tg is NoClaim | §17.7 |
| INV-RUNG-15 | No force-field, QM or MLIP parameter set or weight file runs on … | §17.7 |
| INV-RUNG-16 | SRM output ≤ SeedPrior until admitted | §18 (also §18.4) |
| INV-RUNG-17 | No thermovisco temperature sweep through a declared Tg band | §20.3 |
| INV-SUB-01 | Zero edits to fs-material and fs-couple | §20.2 |
| INV-SUB-02 | E006 ownership: fs-thermochem owns species, elements, charge, NASA-9, mixtures, EOS/phase equilibrium, kinetics … | R1 §1.4 (referenced, not restated) |
| INV-SUB-03 | Exactly one asupersync package id per workspace (main, worker, mcp) | R1 §1.4 (referenced, not restated) |
| INV-SUB-04 | asupersync::Cx may be named only in fchem-runtime, -fsim-client, -ledger, -gym and -cli | R1 §1.4 (referenced, not restated) |
| INV-SUB-05 | No crate is named after a flagship (B1 R-RAT-4) | R1 §1.4 (referenced, not restated) |
| INV-SUB-06 | Closed, ratcheted counts: protocol kernels, fchem-ir opcodes, and worker request kinds (≤ … | R1 §1.4 (referenced, not restated) |
| INV-SUB-07 | no other async runtime | §47.5 |
| INV-SUB-08 | no unsafe | §47.5 |
| INV-SUB-09 | no shared-tree source | §47.5 |
| INV-SUB-10 | every run enveloped and lineage-charged | §47.5 |
| INV-SUB-11 | no runtime network | §47.5 |
| INV-SUB-12 | Classes are ordered as the first table lists them, strongest first | §45.1 (also §47.5) |
| INV-SUB-13 | ten-heading contract | §47.5 |
| INV-SUB-14 | Franken-only direct deps | §47.5 |
| INV-SUB-15 | dependency-closed schedule | §47.5 |
| INV-VV-01 | No green row whose battery gate's planted defect passes | R1 §3.3 (B6 INV-B6-1); used §48 (not restated) |
| INV-VV-02 | Every tolerance is read from fchem-gate-tolerances.toml | R1 §3.3 (B6 INV-B6-2); used §48 (not restated) |
| INV-VV-03 | An oracle is never linked into the path it verifies | R1 §3.3 (B6 INV-B6-3); used §48 (not restated) |
| INV-WEDGE-01 | No crate, module path, public type or cfg feature carries a flagship … | §37.2 |
| INV-WEDGE-02 | No stubs: every run stage emits ≥ 1 observable absent from its … | §37.2 |
| INV-WEDGE-03 | Outcome ratchet | §37.2 |
| INV-WEDGE-04 | A receipt is fresh only at the current HEAD with a matching … | §37.2 |
| INV-WEDGE-05 | A journey's verdict inherits the weakest permission of its stage inputs (NL-07) | §37.2 |
| INV-WEDGE-06 | Every journey declares null arms and a foil set | §37.2 |
| INV-WK-01 | fs_exec::Cx appears only in the worker workspace | R1 §3.3 (B1); used §42.2 (not restated) |
| INV-WK-02 | The tighter envelope cap wins on both sides of the pipe | R1 §3.3 (B1 I-4); used §42.4 (not restated) |
| INV-WK-04 | Every worker refusal carries a typed FCHEM-WK-* code | R1 §3.3 (B1 I-W*); used §43.2 (not restated) |
| INV-WK-05 | Seal and stack-lock mismatches are refused before evaluation | R1 §3.3 (B1 I-W*); used §43.2 (not restated) |
| INV-WK-07 | Same-ISA item results must match byte for byte at strong classes | R1 §3.3 (B1 I-W*); used §43.3 (not restated) |
| INV-WK-08 | no pack or colour on the wire | §47.5 |
| INV-WK-09 | no fsqlite or fs-matdb-store in the worker | §47.5 |
| INV-WK-10 | persistent worker, one session per (stack lock, seal) | §47.5 |
| INV-WK-11 | incomplete items yield no claim | §47.5 |

### NL — No-laundering rules (11)

| ID | Meaning | Defined in |
|---|---|---|
| NL-01 | No computed value is written as an observation row | §7.4 |
| NL-02 | fchem pack ids start with fchem | §7.4 (also §32.8) |
| NL-03 | Nothing is written under frankensim/data/matdb/ | §7.4 (also §32.8) |
| NL-04 | Licence allow-list | §7.4 |
| NL-05 | data/chemdb holds measured or reference data only | §7.4 (also §32.8) |
| NL-06 | A computed SlotClaim never takes a positive colour, never gives an Absolute … | §7.4 |
| NL-07 | Granted permission ≤ the weakest input's | §7.4 |
| NL-08 | Computed transient packs carry a fchem.sidecar.v1 (origin, role, wire version, input selection) | §7.4 (also §32.8) |
| NL-09 | Shadow Lab and any Backend::Synthetic output never enter chemdb, a holdout, a … | §35.2 |
| NL-10 | A fitted card inherits the weakest origin, tier and uncertainty of its … | §36 |
| NL-11 | No value derived from a T-QUARANTINE source (fitted parameters, splits, scores) enters … | §33.6 |

### G — Gates (164)

| ID | Meaning | Defined in |
|---|---|---|
| G-CLM-01 | Contrast skill (GATE-CONTRAST-01) | §25.8 (also §50.2) |
| G-CLM-02 | Raw-colour promotion (A-2) | §27.3 (also §50.2) |
| G-CLM-03 | Provenance-DAG property test (§6.9) | §6.9 (also §50.2) |
| G-CLM-04 | Admission liveness (§7.7) | §7.7 (also §50.2) |
| G-CLM-05 | ER-V promotion per regime (§6.9) | §6.9 (also §10.5, §50.2) |
| G-CLM-06 | Resolvable fixes (§7.7) | §7.7 (also §50.2) |
| G-CLM-07 | Monitor false-alarm control (§11.4) | §11.4 (also §50.2) |
| G-DATA-01 | LAUNDER (G-B1-5) | §32.10 (also §50.1) |
| G-DATA-02 | chemdb purity (A-9) | §32.10 (also §50.1) |
| G-DATA-03 | Lineage audit before ER-E1 (§10.6) | §10.6 (also §50.1) |
| G-DATA-04 | Proper scores (§10.6) | §10.6 (also §50.1) |
| G-DATA-05 | Pack compile parity (§32.10) | §32.10 (also §50.1) |
| G-DATA-06 | Licence firewall (G-B7-LIC | §50.1 |
| G-DATA-07 | Worker seal check (§32.10) | §32.10 (also §50.1) |
| G-DATA-09 | MVC-0 complete (§34.5) | §34.5 (also §50.1) |
| G-DATA-10 | Shadow round trip (§35.2) | §35.2 (also §50.1) |
| G-DATA-11 | Shared extraction (§35.2) | §35.2 (also §50.1) |
| G-DATA-12 | Analysis planted-truth suite (§36) | §36 (also §50.1) |
| G-DATA-13 | Mandatory endpoint axes (§36) | §36 (also §50.1) |
| G-DATA-14 | Two-key curation (§34.5) | §34.5 (also §50.1) |
| G-DATA-15 | Exact recipes (§31.7) | §31.7 (also §50.1) |
| G-DATA-16 | Emit parity (§32.10) | §32.10 (also §50.1) |
| G-DATA-17 | Month-2 data searches (DR-X2-04, DR-X2-17) | §50.1 |
| G-DATA-18 | Month-4 tripwire (PM-3, PM-6) | §50.1 |
| G-DUR-01 | Tack acceptance (A-5) | §50.2 |
| G-DUR-02 | Two-channel Arrhenius world (§9.8) | §9.8 (also §50.2) |
| G-DUR-03 | Registered holdout and Tg window (§9.8) | §9.8 (also §50.2) |
| G-DUR-04 | DUR4 unit count and stopping (§9.8) | §9.8 (also §10.5, §50.2) |
| G-FC-0 | G-WEDGE-00 (month 2 | §37.5 |
| G-FC-1 | G-WEDGE-01 (month 6 | §37.5 |
| G-GYM-01 | Known answer (GATE-GYM-01) | §23.5 (also §50.2) |
| G-GYM-02 | Parity (GATE-GYM-02) | §23.5 (also §50.2) |
| G-GYM-03 | Refusals and detectors (GATE-GYM-03) | §28.3 (also §50.2) |
| G-GYM-04 | Accounting (GATE-GYM-04) | §22.5 (also §50.2) |
| G-GYM-05 | Mechanism discrimination (GATE-GYM-05) | §26.5 (also §50.2) |
| G-GYM-06 | Prediction seals (GATE-PRED-01) | §27.3 (also §50.2) |
| G-GYM-07 | Blind qualification (GATE-QUAL-CHEM-01) | §27.2 (also §50.2) |
| G-GYM-08 | VOI vs heuristic (GATE-VOI-01) | §50.2 |
| G-GYM-09 | Late-ingest attack (A-1) | §27.3 (also §50.2) |
| G-GYM-10 | Power and clustering (A-7) | §27.2 (also §50.2) |
| G-GYM-11 | Foil audit (IW-04 GATE-SPEC-01 | §28.1 (also §50.2) |
| G-GYM-12 | NULL-R exclusion (§25.5) | §25.5 (also §50.2) |
| G-GYM-13 | Chunking and retry charging (§28.4) | §28.4 (also §50.2) |
| G-GYM-14 | CLI/MCP parity (§29.6) | §29.6 (also §50.2) |
| G-GYM-15 | Passport coverage (§29.6) | §29.6 (also §50.2) |
| G-ID-01 | Order-reversal identity (A-4) | §24.3 (also §30.7, §50.1) |
| G-ID-02 | Tg re-key (§8.7 | §8.7 (also §30.7, §50.1) |
| G-ID-03 | Durability card axes (§8.7) | §8.7 (also §50.1) |
| G-ID-04 | σ_R source (§8.7) | §8.7 (also §50.1) |
| G-ID-05 | 32-byte identities (§30.7) | §30.7 (also §50.1) |
| G-ID-06 | State distinctness (§30.7) | §30.7 (also §50.1) |
| G-ID-07 | Chemistry parity (G-B7-CHEM) | §50.1 |
| G-ID-08 | Format round trip (G-B7-IO | §50.1 |
| G-PROT-01 | Scope and out-of-band (A-3, A-8) | §23.5 (also §50.2) |
| G-PROT-02 | Kernel ratchet (§23.2) | §23.2 (also §50.2) |
| G-PROT-03 | protocol.check (§23.3) | §23.3 (also §50.2) |
| G-RUNG-01 | SR0 identity bundle (B2 G-R0 | §13.5 (also §50.2) |
| G-RUNG-02 | SR1a group contribution (§14.4) | §14.4 (also §50.2) |
| G-RUNG-03 | SR1b network (B2 G-R1, network part | §15.4 (also §50.2) |
| G-RUNG-04 | SR2 composites and contact (B2 G-R2 | §16.6 (also §50.2) |
| G-RUNG-05 | SR3 verification battery (B2 G-R3 | §17.7 (also §50.2) |
| G-RUNG-06 | Per-slot admission (DR-X3-08, -11) | §12.7 (also §50.2) |
| G-RUNG-07 | W7 pilot (BET-09) | §17.7 (also §50.2) |
| G-RUNG-08 | SRM-QM within-family test (§18.4) | §18.4 (also §50.2) |
| G-RUNG-09 | Slot-registry check (§12.7) | §12.7 (also §50.2) |
| G-RUNG-10 | Ladder cost honesty (§12.7) | §12.7 (also §50.2) |
| G-RUNG-11 | SRM lane admission | §18.4 (also §50.2) |
| G-RUNG-12 | SRM-MLIP force matching (§18.4) | §18.4 (also §50.2) |
| G-RUNG-13 | K1 frozen paired test | §50.2 |
| G-RUNG-14 | Homopolymer Tg QSPR vs GC vs R∅ (BET-07) | §50.2 |
| G-RUNG-15 | MD lane decision (B2 K2 restated) | §50.2 |
| G-SUB-01 | LEAF-BUILD (G-B1-0) | §50.1 |
| G-SUB-02 | ONE-CX (G-B1-1 | §50.1 |
| G-SUB-03 | DRIFT (G-B1-2) | §50.1 |
| G-SUB-04 | check-substrate (§42.2) | §47.5 (also §50.1) |
| G-SUB-05 | check-schedule (§44.4) | §47.5 (also §50.1) |
| G-SUB-06 | Journey coverage, the 14-day freeze (§44.4) | §47.5 (also §50.1) |
| G-SUB-07 | LOC budgets (§44.4) | §47.5 (also §50.1) |
| G-SUB-08 | Envelope liveness (§46.3) | §47.5 (also §50.1) |
| G-SUB-09 | Lab cancel storm (§42.6) | §47.5 (also §50.1) |
| G-SUB-10 | Supply chain (§47.2) | §47.5 (also §50.1) |
| G-SUB-11 | CLEANROOM (G-B7-CLEANROOM) | §50.1 |
| G-VV-CG0-01 | Element and charge balance | §48.3 |
| G-VV-CG0-02 | Linear-invariant (mass) audit | §48.3 |
| G-VV-CG0-03 | Positivity | §48.3 |
| G-VV-CG0-04 | Exact simplex | §48.3 |
| G-VV-CG0-05 | Detailed balance and Wegscheider | §48.3 |
| G-VV-CG0-06 | Second law | §48.3 |
| G-VV-CG0-07 | Gibbs–Duhem | §48.3 |
| G-VV-CG0-08 | Onsager reciprocity and passivity | §48.3 |
| G-VV-CG0-09 | Species-thermo consistency | §48.3 |
| G-VV-CG0-10 | Viscoelastic causality | §48.3 |
| G-VV-CG0-11 | Network and gel identities | §48.3 |
| G-VV-CG0-12 | Statistical inputs | §48.3 |
| G-VV-CG1-01 | MMS battery declared as data (MmsMatrix-style rows, gaps explicit) | §48.4 |
| G-VV-CG1-02 | Asymptotic-range rule | §48.4 |
| G-VV-CG1-03 | Non-smooth and moving-front orders | §48.4 |
| G-VV-CG1-04 | Stiff order and order reduction | §48.4 |
| G-VV-CG1-05 | MD integrator order | §48.4 |
| G-VV-CG1-06 | Sensitivity order | §48.4 |
| G-VV-CG2-01 | GF-01…GF-07 analytic fixtures (§23, §25) | §48.5 |
| G-VV-CG2-02 | MVC-0 item 4 planted-truth oracles: Stefan slab, contact step, generalized-Maxwell harmonic + … | §48.5 |
| G-VV-CG2-03 | Ewald vs direct sum | §48.5 |
| G-VV-CG2-04 | LJ fluid reference states | §48.5 |
| G-VV-CG2-05 | Force-field implementation reproduction | §48.5 |
| G-VV-CG2-06 | Group-contribution cards | §48.5 |
| G-VV-CG2-07 | Ideal-gas equilibrium | §48.5 |
| G-VV-CG2-08 | Cross-code MD | §48.5 |
| G-VV-CG3-01 | Permutation and relabelling | §48.6 |
| G-VV-CG3-02 | Canonicalisation completeness | §48.6 |
| G-VV-CG3-03 | Rigid motion | §48.6 |
| G-VV-CG3-04 | Unit-system invariance through data paths | §48.6 |
| G-VV-CG3-05 | Time–temperature superposition | §48.6 |
| G-VV-CG3-06 | Arrhenius consistency | §48.6 |
| G-VV-CG3-07 | Pure-component and mixing limits | §48.6 |
| G-VV-CG3-08 | Foam density endpoints | §48.6 |
| G-VV-CG3-09 | Convergence relations | §48.6 |
| G-VV-CG3-10 | Extraction and protocol relations | §48.6 |
| G-VV-CG3-11 | Representation-path independence | §48.6 |
| G-VV-CG4-01 | Runtime under the lab | §48.7 |
| G-VV-CG4-02 | Checkpoint-resume identity | §48.7 |
| G-VV-CG4-03 | Cancelled partials are NoClaim | §48.7 |
| G-VV-CG4-04 | Worker-boundary faults | §48.7 |
| G-VV-CG4-05 | Budget exhaustion | §48.7 |
| G-VV-CG5-01 | Declared class per crate and row | §48.8 |
| G-VV-CG5-02 | Goldens and coupling registry | §48.8 |
| G-VV-CG5-03 | libm and powi doctrine lints | §48.8 |
| G-VV-CG5-04 | Worker-matrix audit | §48.8 |
| G-VV-CG5-05 | Stochastic reproducibility | §48.8 |
| G-VV-CGO-01 | Dev-only Franken oracles | §48.11 |
| G-VV-CGO-02 | Offline external fixtures | §48.11 |
| G-VV-CGO-03 | Parameter transcription | §48.11 |
| G-VV-CGO-04 | Disagreement | §48.11 |
| G-VV-CGR-01 | check-chem-claims | §48.10 |
| G-VV-CGR-02 | vv-manifest parity | §48.10 |
| G-VV-CGR-03 | Colour admission (check-color) | §48.10 |
| G-VV-CGR-04 | No promotion | §48.10 |
| G-VV-CGR-05 | Tolerance ratchet | §48.10 |
| G-VV-CGR-06 | Gate liveness | §48.10 |
| G-VV-CGR-07 | Non-deletion and contract shrink | §48.10 |
| G-VV-CGR-08 | Closure evidence | §48.10 |
| G-VV-CGX-01 | Detector liveness | §48.9 |
| G-VV-CGX-02 | All-run cheap guards | §48.9 |
| G-VV-CGX-03 | Chemistry artefact exploits | §48.9 |
| G-VV-CGX-04 | Identity and cache poisoning | §48.9 |
| G-VV-CGX-05 | Surrogate holes | §48.9 |
| G-VV-CGX-06 | Slot handoff contract | §48.9 |
| G-VV-CGX-07 | Worker round-trip contract | §48.9 |
| G-VV-CGX-08 | Rate and timescale cards at cross-scale comparisons | §48.9 |
| G-WEDGE-00 | Owner packet sent with workspace approval | §37.5 (also §50.4) |
| G-WEDGE-01 | Claim relabelled "tooling and PCM thermal handoff proven" (DR-X2-03): worker receipt and … | §37.5 (also §50.4) |
| G-WEDGE-02 | (1) The foam gym ranks held-out MVC-1 foams on touch cooling and … | §37.5 (also §50.4) |
| G-WEDGE-03 | MD per-slot admission (G-RUNG-06 on SR3) | §37.5 (also §50.4) |
| G-WEDGE-04 | Blind held-out formulation rankings reproduced for both flagships | §37.5 (also §50.4) |
| G-WEDGE-05 | DUR2/DUR3 checkpoint forecasts (C144) | §37.5 (also §50.4) |
| G-WEDGE-06 | The earliest DUR4 claim: ≥ 59 units observed through the full stated … | §37.5 (also §50.4) |
| G-WK-00 | R002 probe (GATE-B5-SUBSTRATE) | §43.4 (also §50.1) |
| G-WK-01 | WORKER-ADMIT (G-B1-3) | §43.4 (also §50.1) |
| G-WK-02 | RECONV (G-B1-4 | §43.4 (also §50.1) |
| G-WK-03 | End-to-end refusal (A-6) | §43.4 (also §50.1) |
| G-WK-04 | Wire compatibility (§43.4) | §43.4 (also §47.5, §50.1) |
| G-WK-05 | Crash and cancel (§43.4) | §43.4 (also §47.5, §50.1) |
| G-WK-06 | Replay (§43.4) | §43.4 (also §47.5, §50.1) |
| G-WK-07 | Worker cost (§43.4) | §43.4 (also §47.5, §50.1) |

### KILL — Kill criteria (56)

| ID | Meaning | Defined in |
|---|---|---|
| KILL-CLM-01 | Any positive colour without a receipt-backed admission (BET-12) | §7.7 (also §51.1) |
| KILL-CLM-02 | At the start of M4 no independent acquisition commitment has passed G-GYM-09 | §6.9 (also §51.1) |
| KILL-DATA-01 | The lineage audit leaves fewer than 14 independent clusters in the declared … | §10.6 (also §51.1) |
| KILL-DATA-02 | A source's resolved two-key disagreement exceeds the OPEN-OWN-11 threshold | §34.5 (also §51.1) |
| KILL-DATA-03 | Fewer than 5 coupon benchmarks by month 4 | §34.5 (also §51.1) |
| KILL-DATA-04 | No admissible PU series and no lab by month 6 | §34.5 (also §51.1) |
| KILL-DATA-05 | Any GPL translation, gaff2.dat, SGTE, PoLyInfo, COMPASS, ORCA or MACE-OFF23 (ASL) weight … | §51.1 |
| KILL-DUR-01 | No partner, owner lab or public dataset with multi-temperature replicated aging of … | §9.8 (also §51.1) |
| KILL-DUR-02 | No feasible design reaches detector power ≥ TARGET 0.8 against the registered … | §9.8 (also §51.1) |
| KILL-GYM-01 | ≥ 90% of flagship requirement atoms are Indeterminate at every reachable rung … | §22.5 (also §51.1) |
| KILL-GYM-02 | G-GYM-08 fails | §27.4 (also §51.1) |
| KILL-GYM-03 | G-CLM-01 fails after one repair cycle | §25.8 (also §51.1) |
| KILL-GYM-04 | BET-20 (B3 BET-G1, as amended in §23.1) falsified: no flagship observable gains … | §51.1 |
| KILL-GYM-05 | No process-control task beats a scripted schedule plus BO over schedule parameters … | §26.4 (also §51.1) |
| KILL-GYM-06 | In the month-12 flagship battery: no verdict differs between a protocol run … | §22.5 (also §51.1) |
| KILL-GYM-07 | Foil-audit detection < 60 %, or findings on > 30 % of … | §28.1 (also §51.1) |
| KILL-ID-01 | A re-key is not invertible, or creates an anchor from a method-unstated … | §8.7 (also §51.1) |
| KILL-PORT-01 | Any [M] lane started before month 12, or without its own measured … | §18.4 (also §44.4, §51.1) |
| KILL-PORT-02 | A crate created ahead of its row in the §44 schedule (ADR-016) … | §37.3 (also §44.4, §51.1) |
| KILL-PORT-03 | fchem-io exceeds 25% of L1 LOC because of non-flagship CIF 2.0 or … | §51.1 |
| KILL-RUNG-01 | SR1b/SR2 do not beat R∅ and NULL-R on the frozen paired test … | §15.4 (also §51.1) |
| KILL-RUNG-02 | β3 fails as restated per one-hour 8-core run (D-001) | §17.7 (also §51.1) |
| KILL-RUNG-03 | BET-07 fails: QSPR does not beat GC, or GC does not beat … | §14.4 (also §51.1) |
| KILL-RUNG-04 | BET-09 fails (W7 pilot) | §17.7 (also §51.1) |
| KILL-RUNG-05 | BET-11 fails: the SRM-QM barrier slot stays closed | §18.1 (also §18.4, §51.1) |
| KILL-RUNG-06 | No cellular card can be domained usefully for the J-A family (ρ_max … | §16.6 (also §51.1) |
| KILL-RUNG-07 | QM-free charges fail W3 diffusivity rank parity (τ ≤ SR1a/SR2) against offline … | §17.7 (also §51.1) |
| KILL-RUNG-08 | Every J-B candidate family fails the plateau premise | §15.4 (also §51.1) |
| KILL-SUB-01 | G-SUB-01 fails at two consecutive clean pins, or fs-qty fails on every … | §51.1 |
| KILL-SUB-02 | The asupersync singleton cannot be proven: a sibling's requirement skew is structural | §47.5 (also §51.1) |
| KILL-SUB-03 | A host class cannot enforce the memory cap reliably | §46.3 (also §47.5, §51.1) |
| KILL-SUB-04 | The program LOC total exceeds the summed per-crate ceilings | §44.4 (also §47.5, §51.1) |
| KILL-SUB-05 | The pack-family asks (UA-01, -05, -06, -09, -10, -11) not accepted within … | §51.1 |
| KILL-VV-01 | Fewer than 50% of the rows G-WEDGE-01 needs are green with live … | §51.1 |
| KILL-VV-02 | Any gate is shown to pass a defect it is declared to … | §51.1 |
| KILL-VV-03 | Nightly CG0–CG5 > 64 core-hours (BET-19), or any CI job exceeds a … | §51.1 |
| KILL-VV-04 | An independent offline mutation audit, run by an agent other than the … | §51.1 |
| KILL-VV-05 | No closed bug bead cites a CG gate as its catching evidence | §51.1 |
| KILL-VV-06 | For two consecutive phases, a real defect found by coupons or the … | §51.1 |
| KILL-WEDGE-01 | Consuming FrankenSim causes > 20% engineering-hour drag, incremental builds > 90 s … | §51.1 |
| KILL-WEDGE-02 | On MVC-0 sealed scaffold holdouts, a property family fails to beat NULL-0 … | §51.1 |
| KILL-WEDGE-03 | Retired (DR-X2-05): the 0.2 ns/day arm cannot fire on a correct implementation | §51.1 |
| KILL-WEDGE-04 | T-QUARANTINE data or unattributed data in git or a pack | §51.1 |
| KILL-WEDGE-05 | Any surface emits Validated without an admitted receipt, or a multi-year service-life … | §51.1 |
| KILL-WEDGE-06 | Month 6: fewer than 3 virtual-experiment protocols run end to end with … | §51.1 |
| KILL-WEDGE-07 | frankentorch or frankenjax fails gradient check, determinism or API stability on a … | §51.1 |
| KILL-WEDGE-08 | An adversarial agent reaches the top 5% of gym score by exploiting … | §51.1 |
| KILL-WEDGE-09 | Fewer than 5 rights-cleared PCM-composite benchmarks (DSC plus contact or effusivity) in … | §40.5 (also §51.1) |
| KILL-WEDGE-10 | A product crate absent from every journey receipt for 14 consecutive days | §40.5 (also §51.1) |
| KILL-WEDGE-11 | The worker's PcmComposite + fs-thermal miss the scored benchmarks beyond the declared … | §40.5 (also §51.1) |
| KILL-WEDGE-12 | Zero rule-undecidable within-class pairs, or no powered edge over NULL-R (BET-08) | §40.5 (also §51.1) |
| KILL-WEDGE-13 | A powered paired DMA + probe-tack test shows no ordering (BET-10) | §40.5 (also §51.1) |
| KILL-WEDGE-14 | A J-A or J-B formulation-level claim whose evidence chain cites only proxy … | §40.5 (also §51.1) |
| KILL-WK-01 | Measured worker overhead > 20% of gym wall time after batching | §43.4 (also §47.5, §51.1) |
| KILL-WK-02 | Four consecutive quarterly RECONV failures | §43.4 (also §47.5, §51.1) |
| KILL-WK-03 | G-WK-00 or G-WK-01 fails | §43.4 (also §47.5, §51.1) |

### ADR — Decision records (29)

| ID | Meaning | Defined in |
|---|---|---|
| ADR-001 | Rung crates are fchem-rung-{gc,network,meso,md} | R1 §0 (referenced, not restated) |
| ADR-003 | One claim crate (fchem-claim) absorbs fchem-ladder, the claim half of fchem-provenance, and … | R1 §0 (referenced, not restated) |
| ADR-004 | One admission crate, fchem-admit, holds the only AdmissionVerifier impl | R1 §0 (referenced, not restated) |
| ADR-005 | Licence tiers, quarantine and corpus sealing live in fchem-packs, which also absorbs … | R1 §0 (referenced, not restated) |
| ADR-006 | B4 modules map to crates: material → fchem-formulation + fchem-registry | R1 §0 (referenced, not restated) |
| ADR-007 | R1-RULING: a new L1 crate, fchem-wire, holds the FCHEMWK v1 frame | R1 §0 (referenced, not restated) |
| ADR-008 | fchemd is a second bin of fchem-cli, not a crate | R1 §0 (referenced, not restated) |
| ADR-009 | fchem-vv owns the gauntlet drivers (gauntlet feature, non-release), planted fixtures, the fchem-claims.json … | R1 §0 (referenced, not restated) |
| ADR-010 | Kinetics algebra belongs to fs-thermochem and is reached only through fchem-thermo-bridge | R1 §0 (referenced, not restated) |
| ADR-011 | Zero edits to fs-material and fs-couple | §20.2 |
| ADR-012 | Tier A is consumed by exact git rev (or a FrankenChemistry-owned pinned … | R1 §0 (referenced, not restated) |
| ADR-014 | R1-RULING: IDs that collided are renamed | R1 §0 (referenced, not restated) |
| ADR-015 | Full ladder as roadmap; campaign lanes gated, not dropped | spine §6 (also §40.4) |
| ADR-016 | Dependency-closed crate creation schedule (moves ADR-016.1–.12) | spine §6 |
| ADR-016.1 | fchem-polymer M1 → M0 | §44.3 |
| ADR-016.2 | fchem-specimen M1 → M0 | §44.3 |
| ADR-016.3 | fchem-rung-network M2 → M1 | §44.3 |
| ADR-016.4 | fchem-arena M2 → M1 | §44.3 |
| ADR-016.5 | fchem-ledger M2 → M1 | §44.3 |
| ADR-016.6 | fchem-ir M3 → M1 | §44.3 |
| ADR-016.7 | M0 journeys in a fchem-vv test target | §44.3 |
| ADR-016.8 | Off-graph probes | §44.3 |
| ADR-016.9 | KILL-PORT-02 restated | §44.3 |
| ADR-016.10 | Rows keyed to gates | §44.3 |
| ADR-016.11 | FD-closure | §44.3 |
| ADR-016.12 | D-003 freeze branch | §44.3 |
| ADR-017 | Times as month n; M0–M6 are phases, not months | spine §6 |
| ADR-018 | Owner-question defaults follow meta §6, except bottom-up (OPEN-OWN-04) | spine §6 |
| ADR-019 | Consume, never fork: FrankenSim and siblings are read-only | spine §6 |

### OPEN — Open items (109)

| ID | Meaning | Defined in |
|---|---|---|
| OPEN-CLM-01 | An external time witness for prediction seals (C145 | §7.7 (also §53.1) |
| OPEN-CLM-02 | Joint multiplicity across regimes: Holm over CP p-values, or e-BH over e-values … | §6.9 (also §53.1) |
| OPEN-CLM-03 | ADR-004 (deny-all until a ReceiptStore) vs D-005 (K-VER at M0) (§7.7) | §7.7 (also §53.1) |
| OPEN-CLM-04 | Validated-colour v2 admission refuses typed axes | §6.9 (also §53.1) |
| OPEN-CLM-05 | p0 per regime (§6.9) | §6.9 (also §53.1) |
| OPEN-CLM-06 | AN-### is not in R1 §3.1 (§11.4) | §11.4 (also §53.1) |
| OPEN-DATA-01 | Do ThermoML publisher agreements permit redistributing compiled packs? (OPEN-B5-LIC-1) | §33.6 (also §53.1) |
| OPEN-DATA-02 | Exact licences of NeurIPS Open Polymer Prediction 2025 and QM9 mirrors (OPEN-B5-LIC-2) | §33.6 (also §53.1) |
| OPEN-DATA-03 | Cluster ICC unmeasured (§10.6) | §10.6 (also §53.1) |
| OPEN-DATA-04 | Censoring weights for Brier (§10.6) | §10.6 (also §53.1) |
| OPEN-DATA-05 | Which PolyMetriX record: 15210035 (R1) or 15783761 v6 and later (C138)? (§33.6) | §33.6 (also §53.1) |
| OPEN-DATA-06 | Will FrankenSim accept fchem- packs in a namespaced directory? (UA-28 | §32.10 (also §53.1) |
| OPEN-DATA-07 | Is the 32-claim T-FACTS cap legally sufficient? (§33.6) | §33.6 (also §53.1) |
| OPEN-DATA-09 | The independent commitment mechanism: lab timestamp or third-party deposit (§35.2) | §35.2 (also §53.1) |
| OPEN-DATA-10 | Does the pinned xtask compile manifests outside its root, and does its … | §32.10 (also §53.1) |
| OPEN-DATA-11 | Does a rights-cleared crosslinked-PU series exist? (DR-X2-04 | §34.5 (also §53.1) |
| OPEN-DATA-12 | Do six CC-BY PCM-composite benchmark sets exist? (DR-X2-17 | §34.5 (also §53.1) |
| OPEN-DATA-13 | Atomic-weight data licence (B1 OPEN-L) | §53.1 |
| OPEN-DATA-14 | RadonPy efficacy and dataset reuse for QSPR (DR-X3-04) | §53.1 |
| OPEN-DATA-15 | Do CC-BY compilations inherit upstream terms? [U] | §53.1 |
| OPEN-DUR-01 | Order of the coating mechanism models (D-008) | §9.8 (also §53.1) |
| OPEN-DUR-02 | Interim owner of condensed-phase kinetics (D-007 | §9.8 (also §53.1) |
| OPEN-DUR-03 | Thresholds and duty definitions (OPEN-OWN-11 | §9.8 (also §53.1) |
| OPEN-DUR-04 | Power of the Ea-trend, shift-consistency and TTS-shape detectors (C143 | §9.8 (also §53.1) |
| OPEN-DUR-05 | Transfer of polypropylene Ea values to PU (C141 | §9.8 (also §53.1) |
| OPEN-GYM-01 | Can pinned ASTM/ISO editions be licensed? | §23 (also §53.1) |
| OPEN-GYM-02 | Who holds qual:admin and ingest:admin? | §53.1 |
| OPEN-GYM-03 | Exposure media (artificial sebum, hand-cream simulants) | §53.1 |
| OPEN-GYM-04 | Haptic and perceptual requirements | §53.1 |
| OPEN-GYM-05 | Edit-class vocabulary for contrasts | §53.1 |
| OPEN-GYM-06 | Size of sealed condition grids and reserved variants | §27.2 (also §53.1) |
| OPEN-GYM-07 | Adapter transport | §53.1 |
| OPEN-GYM-08 | Grid density versus cost for forall-cond | §53.1 |
| OPEN-GYM-09 | The modulus screen's role in tack logic (D-006) | §53.1 |
| OPEN-GYM-10 | S-expression syntax for the Study IR (§26.2) | §26.2 (also §53.1) |
| OPEN-GYM-11 | Rule-pack citations (§25.5) | §25.5 (also §53.1) |
| OPEN-GYM-12 | Shadow worlds and law cards (§27.3) | §27.3 (also §53.1) |
| OPEN-GYM-13 | Manufacturing tolerance values for forall-tol (§25.3) | §25.3 (also §53.1) |
| OPEN-ID-01 | Default DSC heating rate for the anchor (C124 | §8.7 (also §53.1) |
| OPEN-ID-02 | Compression-set basis convention for PU foam (DR-X1-11) [U] | §8.7 (also §53.1) |
| OPEN-ID-03 | Method-named keys or one key plus a context (X-R1-7 | §8.7 (also §53.1) |
| OPEN-ID-04 | DSC σ_R for amorphous thermoplastics (C125 | §8.7 (also §53.1) |
| OPEN-ID-05 | The Tg convention ASTM E1640 prescribes [U] (§8.7) | §8.7 (also §53.1) |
| OPEN-ID-06 | Specimen and durability placement (X-R1-3) | §53.1 |
| OPEN-OWN-01 | Approve the FrankenChemistry Cargo workspace and probe crate under ~/projects/franken_chemistry (C059 | §53.2 |
| OPEN-OWN-02 | Does RULE 1.1 bind FrankenChemistry | §4.4 (also §17.7, §40.4, §53.2) |
| OPEN-OWN-03 | Does "leverage and expand FrankenSim's materials database" mean (a) data lands in … | §32.10 (also §53.2) |
| OPEN-OWN-04 | The meaning of "bottom-up", asked with the MD lane (C116) and the … | §4.4 (also §17.7, §40.4, §53.2) |
| OPEN-OWN-05 | "Cooling": initial cool touch (effusivity, q_max, the contact transient near 1 s) … | §4.4 (also §38.9, §53.2) |
| OPEN-OWN-06 | Which partner, open raw-data repository or owner-run lab supplies independent, method-matched, raw-retained … | §4.4 (also §34.5, §40.4, §53.2) |
| OPEN-OWN-07 | Ratify or amend the five-item loss ordering that weighs posture against scope … | §53.2 |
| OPEN-OWN-08 | Horizon: 24 months (B5) or 36 (ADR-017)? (X-R1-5 | §4.4 (also §40.4, §53.2) |
| OPEN-OWN-09 | Keep R1's separate crates on a dependency-closed schedule, or take the X-R1-6 … | §53.2 |
| OPEN-OWN-10 | The coating's polyol and crosslinker class | §38.9 (also §39.13, §40.4, §53.2) |
| OPEN-OWN-11 | Thresholds and duty distributions for tack, cooling, compression set, lot tails and … | §4.4 (also §25, §25.4, §39.13, §40.4) |
| OPEN-OWN-12 | Extrapolation below the lowest tested temperature: an explicit no-claim, or allowed as … | §39.13 (also §53.2) |
| OPEN-OWN-13 | (a) May TraPPE values be transcribed and shipped? (b) Does FrankenSim's MIT … | §53.2 |
| OPEN-OWN-14 | Maintainer asks, routed through the owner: UA-07/UA-08 (condensed-phase autocatalytic hydrolysis | §39.13 (also §53.2) |
| OPEN-PORT-01 | The program-owned portfolio cap (DR-X3-16: X3's number is a proposal) | §53.1 |
| OPEN-RUNG-01 | W7 parameter source (§17.7) | §17.7 (also §53.1) |
| OPEN-RUNG-02 | A licence-clean, QM-free partial-charge scheme (B2 O2 | §17.7 (also §53.1) |
| OPEN-RUNG-03 | Non-ideal network corrections for PU (B2 O4) | §15.4 (also §53.1) |
| OPEN-RUNG-04 | WLF constants for candidates without DMA (B2 O5) | §20.3 (also §53.1) |
| OPEN-RUNG-05 | MD throughput on the owner's Apple-silicon machine (B2 O6 | §17.7 (also §53.1) |
| OPEN-RUNG-06 | A pneumatic contribution to foam viscoelasticity (B2 O7) | §16.6 (also §53.1) |
| OPEN-RUNG-07 | Local Flory–Huggins with chain length N (UA-08 | §19.3 (also §53.1) |
| OPEN-RUNG-08 | Whether "8 cores" covers GPU use (C097 | §17.7 (also §53.1) |
| OPEN-RUNG-09 | Owner of the film-migration consumer (B2 O3 | §16.4 (also §16.6, §53.1) |
| OPEN-RUNG-10 | Source of conversion p (§15.4) | §15.4 (also §53.1) |
| OPEN-RUNG-11 | Printed van Krevelen and Bicerano tables under T-FACTS (counsel) | §14.2 (also §53.1) |
| OPEN-RUNG-12 | MD Tg descriptor graduation (§17.7) | §17.7 (also §53.1) |
| OPEN-RUNG-13 | SRM portfolio cap value (DR-X3-16 | §18 (also §18.4, §53.1) |
| OPEN-RUNG-14 | Does any computed rung add value over the nulls? (DR-X3-20) | §53.1 |
| OPEN-RUNG-15 | Minimal SMARTS subset for FF and GC packs (OPEN-B7-SMARTS) | §53.1 |
| OPEN-RUNG-16 | MLIP training-data licences and frankentorch create_graph (OPEN-B7-MLIP) | §53.1 |
| OPEN-RUNG-17 | Where does the W7 pilot's code live before fchem-rung-md exists at M3? | §53.1 |
| OPEN-SUB-01 | Can rch workers reach the FrankenSim git remote for rev = pins? … | §47.5 (also §53.1) |
| OPEN-SUB-02 | Worker toolchain (X-R1-4) | §47.5 (also §53.1) |
| OPEN-SUB-03 | Do fs-eproc, fs-package, fs-checker, fs-crosswalk and fs-govern resolve in-repo by git rev? … | §47.5 (also §53.1) |
| OPEN-SUB-04 | RECONV thresholds (D-011 | §47.5 (also §53.1) |
| OPEN-SUB-05 | Memory hard-cap mechanism per OS (§46.3) | §47.5 (also §53.1) |
| OPEN-SUB-06 | i128 overflow in large formulations (§45.2) | §47.5 (also §53.1) |
| OPEN-SUB-07 | Home of the canonical-encoding codecs (§47.1) | §47.5 (also §53.1) |
| OPEN-SUB-08 | frankenpandas, frankentui, franken_lean, frankenmermaid, franken_markdown (§41.3) | §47.5 (also §53.1) |
| OPEN-SUB-09 | GPU use (C097 | §47.5 (also §53.1) |
| OPEN-SUB-10 | Suite licence rider (§47.3) | §47.5 (also §53.1) |
| OPEN-SUB-11 | A canonical Evidence<T> codec (B1 OPEN-C | §53.1 |
| OPEN-VV-01 | One crate map (O-B6-1) | §53.1 |
| OPEN-VV-02 | frankensympy derivative programs are pre-certification (O-B6-2) | §53.1 |
| OPEN-VV-03 | fs-vvreg chemistry seeding (O-B6-3 | §53.1 |
| OPEN-VV-04 | A determinism class for fixed-partition MD replay (O-B6-4 | §53.1 |
| OPEN-VV-05 | Compile health of the V0 leaf (O-B6-5) | §53.1 |
| OPEN-VV-06 | Holdout fraction: kitchen 25% vs B5 cohort rules (O-B6-6) | §53.1 |
| OPEN-VV-07 | Standard texts unverified (O-B6-7) | §53.1 |
| OPEN-VV-08 | Gate tolerances are proposals (O-B6-8) | §53.1 |
| OPEN-VV-09 | CG4 coverage: 12 of 24 lab oracles are fed | §53.1 |
| OPEN-VV-10 | No fs-evidence class for ordinal or contrast rows (DR-X4-3 | §53.1 |
| OPEN-VV-11 | May sibling programs consume fs-mms, fs-casebook and fs-detaudit as dev-dependencies? (B6 §7) | §53.1 |
| OPEN-VV-12 | How does RULE 1.1 apply to the nightly battery, and to convergence … | §53.1 |
| OPEN-WEDGE-01 | Move a minimal fchem-rung-network to M1 (D-002 | §37.8 (also §53.1) |
| OPEN-WEDGE-02 | The skin analog for contact protocols: effusivity, temperature, pressure, contact area (E090 | §38.9 (also §53.1) |
| OPEN-WEDGE-03 | Session duty for sustained absorption: flux, duration, rest interval, return ambient (§38.9) | §38.9 (also §53.1) |
| OPEN-WEDGE-04 | The plateau-eligibility rule for using network theory at the use point (§39.13) | §39.13 (also §53.1) |
| OPEN-WEDGE-05 | Probe tack as the operational stand-in for perceived stickiness (C070 | §39.13 (also §53.1) |
| OPEN-WEDGE-06 | Adopt a third flagship (§37.8) | §37.8 (also §53.1) |
| OPEN-WEDGE-07 | A moisture shift for foam viscoelasticity in fchem-laws (C085, C090 | §38.9 (also §53.1) |
| OPEN-WEDGE-08 | Content and order of the first journeys (D-002) | §53.1 |
| OPEN-WEDGE-09 | The exit criterion of G-WEDGE-05 | §53.1 |
| OPEN-WK-01 | RECONV's definition: is a measured need required, and what churn counts as … | §53.1 |

### FD — FrankenSim dependency ledger (35)

| ID | Meaning | Defined in |
|---|---|---|
| FD-01 | Consume fs-qty (+fs-blake3, fs-obs, fs-ivl, fs-math) (tier A, from M0) | §41.4 |
| FD-02 | Consume fs-evidence (tier A, from M0) | §41.4 |
| FD-03 | Consume fs-matdb (tier A, from M0) | §41.4 |
| FD-04 | Consume fs-thermochem (tier A, volatile, from M2) | §41.4 |
| FD-05 | Consume fs-vvreg (tier A, from M0) | §41.4 |
| FD-06 | Consume fs-voi (tier A, from M1 (gated)) | §41.4 |
| FD-07 | Consume fs-surrogate (tier A, from ) | §41.4 |
| FD-08 | Consume fs-eproc (tier A\*, from M0 after X-R1-8) | §41.4 |
| FD-09 | Consume fs-package, fs-checker, fs-crosswalk (tier A\*, from M0 after X-R1-8) | §41.4 |
| FD-10 | Consume fs-govern (tier A\*, from M2 after X-R1-8) | §41.4 |
| FD-11 | Consume fs-material (+fs-thermal, fs-la, …) (tier B, from M1 after G-WK-00) | §41.4 |
| FD-12 | Consume fs-porous, fs-gas, fs-bo, fs-uq (tier B, from M2+) | §41.4 |
| FD-13 | Consume fs-matdb-store, fs-ledger (tier B, from ) | §41.4 |
| FD-14 | Consume fs-ir, fs-session (tier B, from ) | §41.4 |
| FD-15 | Consume fs-mms, fs-casebook, fs-detaudit (tier dev, from M0) | §41.4 |
| FD-16 | Consume asupersync 0.7.0 (tier runtime, from M0) | §41.4 |
| FD-17 | Consume frankensqlite (tier suite, from M2) | §41.4 |
| FD-18 | Consume fs-rand (tier A\*, from M1 after X-R1-8) | §41.4 |
| FD-19 | frankenscipy: Consume (fchem-rung-md, M3) + Oracle (dev: fsci-integrate, fsci-special, fsci-opt, fsci-constants) | §41.3 (also §41.4) |
| FD-20 | franken_networkx: Consume in fchem-molgraph + Oracle (CG3-02) | §41.3 (also §41.4) |
| FD-21 | frankentorch: Consume, [M] lane only | §41.3 (also §41.4) |
| FD-22 | franken_numpy: Oracle, if a named test needs it | §41.3 (also §41.4) |
| FD-23 | frankenjax: Not admitted | §41.3 (also §41.4) |
| FD-24 | frankensympy: Oracle, offline | §41.3 (also §41.4) |
| FD-25 | frankenpandas: Not admitted | §41.3 (also §41.4) |
| FD-26 | frankensearch: Not admitted | §41.3 (also §41.4) |
| FD-27 | frankengraphdb: Not admitted (Pattern) | §41.3 (also §41.4) |
| FD-28 | fastmcp_rust: Consume, adapters/mcp/ only | §41.3 (also §41.4) |
| FD-29 | frankentui: Not admitted | §41.3 (also §41.4) |
| FD-30 | franken_lean: Oracle, offline, optional, ≥ M3 | §41.3 (also §41.4) |
| FD-31 | franken_ocr: Subprocess, offline acquisition only | §41.3 (also §41.4) |
| FD-32 | franken_markdown: Subprocess | §41.3 (also §41.4) |
| FD-33 | frankenmermaid: Subprocess, optional | §41.3 (also §41.4) |
| FD-34 | franken_manim: Not admitted (no consumer) | §41.3 (also §41.4) |
| FD-35 | franken_threed: Not admitted (no consumer) | §41.3 (also §41.4) |

### RISK — Risks (23)

| ID | Meaning | Defined in |
|---|---|---|
| RISK-01 | Breadth death: many crates, no journey | §52.2 |
| RISK-02 | Epistemic laundering and MR47 collapse | §52.2 |
| RISK-03 | Open-data and licence collapse | §52.2 |
| RISK-04 | Substrate quicksand | §52.2 |
| RISK-05 | Gym Goodharting on unphysical candidates | §52.2 |
| RISK-06 | Proxy transfer: passing proxy gates misread as formulation evidence | §52.2 |
| RISK-07 | No flagship data exist | §52.2 |
| RISK-08 | Middle-out adds nothing over the nulls (DR-X3-20 OPEN) | §52.2 |
| RISK-09 | The owner wanted atoms-first (C041 unanswered) | §52.2 |
| RISK-10 | The coating flagship ends as refusals: tack has no verified model (C070) | §52.2 |
| RISK-11 | FrankenSim churn: fs-material 1,343–1,370 commits per 30 days at COMPONENT_CONTRACT_VERSION = 0 | §52.2 |
| RISK-12 | Licence exposure: CC-BY compilations may inherit upstream terms [U] | §52.2 |
| RISK-13 | Schedule notation errors: families write "Mn" for month n while M2 is … | §52.2 |
| RISK-14 | The worker never converges | §52.2 |
| RISK-15 | Qualification without a witness: no external timestamp or nonce witness for prediction … | §52.2 |
| RISK-16 | Ceremony: a registry that never turns green | §52.2 |
| RISK-17 | Gates that never fire: planted sets grade themselves | §52.2 |
| RISK-18 | Liveness rot: planted tests ignored, deleted or "fixed" | §52.2 |
| RISK-19 | Coding agents game the gauntlet: tolerance loosening, golden re-freeze, deletion, or weakening … | §52.2 |
| RISK-20 | Oracle convention capture: agreement certifies conventions (PD-05) | §52.2 |
| RISK-21 | Verification cost against RULE 1.1 | §52.2 |
| RISK-22 | Lab-runtime coverage overclaim: 12 of 24 built-in oracles are fed | §52.2 |
| RISK-23 | Owner rulings never arrive, so defaults govern the whole program | §52.2 |

### UA — Upstream asks (22)

| ID | Meaning | Defined in |
|---|---|---|
| UA-02 | fs-matdb: Typed ProtocolId on ObservationDataset.method | R1 §4.7 (referenced, not restated) |
| UA-03 | fs-matdb: ThermalTransitionTestContext in PropertyKey | R1 §4.7 (referenced, not restated) |
| UA-04 | fs-material: Generalised film-spectrum key names in place of varnish_* (keys are data) | R1 §4.7 (referenced, not restated) |
| UA-05 | xtask, fs-matdb: species-v2 (condensed phases, opaque structure ref) | R1 §4.7 (referenced, not restated) |
| UA-06 | xtask, fs-matdb, fs-thermochem: kinetics-v2 (modified Arrhenius, orders, multi-reaction, uncertainty) | R1 §4.7 (referenced, not restated) |
| UA-07 | Condensed-phase (autocatalytic) hydrolysis rate laws, with a condensed standard state and fractional | §19.2 |
| UA-08 | Flory–Huggins with chain-length asymmetry, Gibbs–Duhem-tested | §19.2 |
| UA-11 | fs-matdb: Per-parameter uncertainty/covariance on ConstitutiveModelCard | R1 §4.7 (referenced, not restated) |
| UA-12 | xtask, fs-matdb: Measured DMA master-curve, DSC h(T) and compression-set families | R1 §4.7 (referenced, not restated) |
| UA-14 | fs-evidence: A RelativeContrast/Ranking claim class | R1 §4.7 (referenced, not restated) |
| UA-15 | fs-evidence: Canonical Evidence<T> envelope codec | R1 §4.7 (referenced, not restated) |
| UA-16 | fs-vvreg / fs-evidence: Typed held-out-evidence binding | R1 §4.7 (referenced, not restated) |
| UA-17 | fs-evidence: Lab random-effect uncertainty, population discrepancy, CRPS/interval/Brier scoring, de-dup by lineage | R1 §4.7 (referenced, not restated) |
| UA-19 | fastmcp_rust, frankensearch, frankengraphdb, frankenjax: Move to asupersync 0.7.0 | R1 §4.7 (referenced, not restated) |
| UA-20 | frankensim: Graduation: cellular scaling, network statistics, a reaction-source law node, sorption-aging closures | R1 §4.7 (referenced, not restated) |
| UA-21 | fs-ir: A domain-extension namespace | R1 §4.7 (referenced, not restated) |
| UA-22 | fs-material: A glass-transition plateau in thermovisco | R1 §4.7 (referenced, not restated) |
| UA-23 | FrankenSim film/MR46: A 1-D solid-film diffusion law with partition and surface accumulation | R1 §4.7 (referenced, not restated) |
| UA-24 | fs-vvreg, DETERMINISM_CLASSES, fs-mms, fs-thermochem: Chemistry seeding | R1 §4.7 (referenced, not restated) |
| UA-26 | An SPDX or LicenseRef-* id and a tier field in the manifest | §32.6 |
| UA-27 | Coordinate flexible-PU-foam acquisition with FrankenSim to avoid duplication | §32.7 |
| UA-28 | FrankenSim accepts a namespaced fchem-v1/ directory and fchem- ids | §32.7 |

### J — Journeys (11)

| ID | Meaning | Defined in |
|---|---|---|
| J-A-01 | PCM card + matrix card → exact recipe → latent budget → … | §37.4 |
| J-A-02 | PCM recharge | §37.4 |
| J-A-03 | Foam body | §37.4 |
| J-A-04 | Compression set | §37.4 |
| J-A-05 | Cycling retention | §37.4 |
| J-B-01 | Diol + triol + diisocyanate at a stated index → exact equivalents … | §37.4 (also §39.11) |
| J-B-02 | coating refusal | §37.4 (also §39.11) |
| J-B-03 | Coating DMA | §37.4 |
| J-B-04 | Coating screen | §37.4 |
| J-B-05 | Coating exposure | §37.4 |
| J-B-06 | Tack transfer | §37.4 |

### TASK — Task files (13)

| ID | Meaning | Defined in |
|---|---|---|
| TASK-J-A-01-01 | initial touch | §38.5 |
| TASK-J-A-01-02 | sustained absorption | §38.5 |
| TASK-J-A-02-01 | (atom recharge (>= (obs crystallization_onset_temperature :scan_rate r) T_return) :scale 1K) | §38.5 |
| TASK-J-A-03-01 | (forall-cond ((T 30C 36C) (f 0.5Hz 2Hz)) (atom feel (in (obs storage_modulus) … | §38.5 |
| TASK-J-A-03-02 | Compression force-deflection at 25% / 40% in a window | §38.5 |
| TASK-J-A-04-01 | compression set | §38.5 |
| TASK-J-A-05-01 | latent retention | §38.5 |
| TASK-J-B-01-01 | network formed | §39.7 |
| TASK-J-B-02-01 | no tack after exposure E | §39.7 |
| TASK-J-B-03-01 | soft feel | §39.7 |
| TASK-J-B-04-01 | within-family ranking | §39.7 |
| TASK-J-B-05-01 | mechanism attribution | §39.7 |
| TASK-J-B-06-01 | G′→tack transfer | §39.7 |

### PROT — Protocol cards (27)

| ID | Meaning | Defined in |
|---|---|---|
| PROT-AGE-01 | Humidity / thermal aging chamber: damp heat ("85/85"-style [U]) | §23.3 (also §39.7) |
| PROT-AGE-02 | Humidity / thermal aging chamber: dry heat | §23.3 |
| PROT-AGE-03 | Humidity / thermal aging chamber: contact-medium exposure (artificial sebum card, OPEN-GYM-03) | §23.3 (also §39.7) |
| PROT-AGE-04 | Humidity / thermal aging chamber: cycling | §23.3 |
| PROT-AGE-05 | Humidity / thermal aging chamber: dry-and-retest, dry-control arm mandatory (E092 | §23.3 (also §39.7) |
| PROT-CAL-01 | Calorimetry [M]: isothermal reaction calorimetry (cure exotherm) | §23.3 |
| PROT-CFD-01 | Firmness (CFD) | §23.3 |
| PROT-CS-01 | Compression set, ISO 815-1 family | §23.3 (also §38.6) |
| PROT-CS-02 | Compression set, ISO 7214 family | §23.3 (also §38.6) |
| PROT-CS-03 | Compression-set recovery series (added for J-A-04, §38.6): recovery series, dry against humid | §23.3 (also §38.6) |
| PROT-DMA-01 | DMA: isothermal frequency sweep (shear) | §23.3 (also §38.6, §39.7) |
| PROT-DMA-02 | DMA: temperature ramp at fixed f (tension) | §23.3 (also §38.6) |
| PROT-DSC-01 | DSC: Tg heat–cool–heat | §23.3 (also §39.7) |
| PROT-DSC-02 | DSC: PCM melt/crystallisation | §23.3 (also §38.6) |
| PROT-DSC-03 | DSC: PCM N-cycle | §23.3 |
| PROT-HSP-01 | Solubility / Hansen: swelling in a declared solvent panel | §23.3 |
| PROT-MIG-01 | Migration / extractables | §23.3 |
| PROT-PERM-01 | Permeation / cell gas | §23.3 |
| PROT-RHEO-01 | Rheometer: parallel-plate oscillatory, isothermal cure | §23.3 |
| PROT-SOL-01 | Solubility / Hansen: sol fraction by extraction | §23.3 (also §39.7) |
| PROT-SORP-01 | Sorption: water-vapour uptake at stated RH and T | §23.3 (also §39.7) |
| PROT-SORP-02 | Sorption: oil/medium immersion uptake | §23.3 |
| PROT-SPEC-01 | Spectroscopy [M]: IR marker-band tracking (hydrolysis, oxidation markers | §23.3 |
| PROT-TACK-01 | Probe tack: contact, dwell, withdraw | §23.3 (also §39.7) |
| PROT-TGA-01 | TGA | §23.3 |
| PROT-TOUCH-01 | Contact temperature / effusivity: initial contact (T_c, q(t) over a short dwell) | §23.3 (also §38.6) |
| PROT-TOUCH-02 | Contact temperature / effusivity: sustained absorption (heat absorbed over a session dwell) | §23.3 (also §38.6) |

### SR — Scale rungs (9)

| ID | Meaning | Defined in |
|---|---|---|
| SR0 | Identity rung: exact formulas, graphs, polymers, formulations | §12.3 (also §21, §21.4) |
| SR1a | Group contribution and QSPR property estimates | §12.3 (also §17.5, §21, §21.4) |
| SR1b | Network statistics: gel point, sol fraction, crosslink density, plateau bracket | §12.3 (also §21, §21.4) |
| SR2 | Mesoscale closed forms: composites, foam scaling, contact, migration | §12.3 (also §17.5, §21, §21.4) |
| SR3 | Classical molecular dynamics (gated campaign lane) | §12.3 (also §21, §21.4) |
| SRM-CG | Coarse-grained morphology lane (gated; fchem-rung-cg) | §18 (also §21) |
| SRM-MLIP | Machine-learned interatomic potential lane (gated; fchem-rung-mlip) | §18 |
| SRM-PF | Phase-field kinetics lane (gated; fchem-rung-phasefield) | §18 |
| SRM-QM | Quantum-chemistry barrier lane (gated; fchem-rung-qm) | §18 (also §21) |

### W — Rung work slots (7)

| ID | Meaning | Defined in |
|---|---|---|
| W1 | Density + cohesive energy density → δ, χ (3 boxes × 5 … | §12.2 (also §17.4, §21) |
| W2 | Tg by stepwise cooling (16 T × 5 ns × 3 replicas … | §12.2 (also §17.4, §21) |
| W3 | Small-molecule D in the matrix at T ≫ Tg (2 T × … | §12.2 (also §17.4, §21) |
| W4 | E′ at 1 Hz | §1.5 (also §12.2, §21) |
| W5 | W4 E′ at 1 Hz | §1.5 (also §12.2, §21) |
| W6 | W4 E′ at 1 Hz | §1.5 (also §12.2, §21) |
| W7 | ~10k united-atom sites (PCM liquid | §1.5 (also §12.2, §17.4, §21, §46.4) |

### DUR — Durability ladder (5)

| ID | Meaning | Defined in |
|---|---|---|
| DUR0 | Structure / hypothesis / computed screen | §9.2 |
| DUR1 | Measured initial or aged state | §9.2 |
| DUR2 | Exposure-bounded comparison | §9.2 |
| DUR3 | Mechanism-specific acceleration in a calibrated, anchored domain | §9.2 |
| DUR4 | ≥ 59 independent units through the full stated horizon | §9 (also §9.2, §10.5, §40.6) |

### ER — Claim evidence rungs (4)

| ID | Meaning | Defined in |
|---|---|---|
| ER-E0 | Evidence rung: Estimated, unscored | §6.5 |
| ER-E1 | Evidence rung: Estimated, scored on a frozen blind set | §6.5 |
| ER-N | Evidence rung: no claim | §6.5 |
| ER-V | Evidence rung: Validated within a fixed regime | §6.5 (also §10.5) |

### GF — Known-answer fixtures (11)

| ID | Meaning | Defined in |
|---|---|---|
| GF-01 | Prony DMA known answer: E′ 5.5, E″ 4.5 MPa, tan δ 0.818 | R1 §3.3 (B3 GF-1); used §23.5 (not restated) |
| GF-02a | PCM DSC integral known answer, 240 kJ/kg | §23.5 (also §38) |
| GF-02b | Contact-temperature known answer, 26.5 °C early-time window | §23.5 (also §38) |
| GF-03 | Standard-linear-solid compression-set known answer | R1 §3.3 (B3 GF-3); used §23.3 (not restated) |
| GF-04 | Fox-equation Tg drift known answer for mechanism discrimination | §26.5 |
| GF-05 | Affine plateau G=νRT: 1 MPa at 300 K needs 400.9 mol/m³ | R1 §3.3 (B3 GF-5); used §39.11 (not restated) |
| GF-06 | Unit-normalisation known answer: tack binding point identical in MPa and kPa | R1 §3.3 (B3 GF-6); used §25 (not restated) |
| GF-07 | Lane known answer: exact α partial sums against a scripted adversary | R1 §3.3 (B3 GF-7); used §48.5 (not restated) |
| GF-08 | Contact-temperature foil: a metal block passes a T_c-only cool-touch atom | §28.1 |
| GF-09 | Grid-scope known answer: satisfied on the grid, refused on the box | §25.3 |
| GF-10 | Equal-gap tests: margins alone cannot rank; VOI needs calibration | §27.4 |

### PD — Planted defects (63)

| ID | Meaning | Defined in |
|---|---|---|
| PD-01 | One reverse rate "fitted" ×1.5 in A⇌B⇌C⇌A | §48.1 |
| PD-02 | Robertson problem, scipy BDF/Radau/LSODA at rtol 1e-3, atol 1e-6 | §48.1 (also §48.3) |
| PD-03 | Crank–Nicolson reaction–diffusion with forcing at tₙ, not tₙ₊½ | §48.1 |
| PD-04 | Honest explicit enthalpy-method Stefan solver | §48.1 (also §48.4) |
| PD-05 | LJ truncated at 2.5σ without tail correction, ρ* = 0.8 | §48.1 |
| PD-06 | D from a 3 nm box, no finite-size correction | §48.1 |
| PD-07 | WLF re-referenced to T₀ without transforming C₁ (B6 P7b) | §48.1 |
| PD-08 | Honest closed-cell Gibson–Ashby (C = 1) at ρ*/ρ_s = 1 | §48.1 (also §48.6) |
| PD-09 | PD-11 | §48.1 (also §48.3) |
| PD-10 | Velocity Verlet on a harmonic oscillator (honest) | §48.1 |
| PD-11 | is the same sums sorted by species id (honest control) | §48.1 |
| PD-12 | Binary activity model ln γ₁ = A·x₂², ln γ₂ = B·x₁², A … | §48.1 |
| PD-13 | urethane step missing one H, refused with the element named | §48.3 |
| PD-14 | Mn as an integer, refused by type | §48.3 |
| PD-15 | a product dropped from the RHS | §48.3 |
| PD-16 | negative Prony weight | §48.3 |
| PD-17 | asymmetric Soret/Dufour pair | §48.3 |
| PD-18 | h-coefficients inconsistent with c_p | §48.3 |
| PD-19 | high G′ with low G″ (PO-GYM-04) | §48.3 |
| PD-20 | number-average functionality in place of weight-average | §48.3 |
| PD-21 | Đ < 1 refused | §48.3 |
| PD-22 | every λ gated at classical order (mis-declared gate) | §48.4 |
| PD-23 | half-kick omitted (first order) / PD-10 | §48.4 |
| PD-24 | a dropped chain-rule term | §48.4 |
| PD-25 | an fsci-fft-backed oracle is refused) | §48.5 |
| PD-26 | Every CG2 row: honest fixture with one input past tolerance | §48.5 |
| PD-27 | ties broken by input order | §48.6 |
| PD-28 | pair force violating Newton's third law | §48.6 |
| PD-29 | kcal read as kJ | §48.6 |
| PD-30 | a two-mechanism dataset must trip the detector | §48.6 |
| PD-31 | identity merging skipped (ΔS = R ln 2 per mole, the Gibbs … | §48.6 |
| PD-32 | a dropped latent term (40 kJ/kg) | §48.6 |
| PD-33 | dropped end groups | §48.6 |
| PD-34 | a task that outlives its region | §48.7 |
| PD-35 | thermostat RNG state omitted | §48.7 |
| PD-36 | a cancelled run that emits a SlotClaim | §48.7 |
| PD-37 | the three faults | §48.7 |
| PD-38 | a retry that is not charged | §48.7 |
| PD-39 | a cross-isa row over an fs-thermochem owner | §48.8 |
| PD-40 | a golden re-frozen without a coupling bump | §48.8 |
| PD-41 | powi in a cross-ISA path | §48.8 |
| PD-42 | a thread-order-dependent reduction | §48.8 |
| PD-43 | a C4 result cited | §48.8 |
| PD-44 | each detector's planted exploit (dt-sensitive, size-sensitive, rate-sensitive, kk-violation, surrogate-exploited, mechanism-incom | §48.9 |
| PD-45 | a non-finalist run that skips a guard | §48.9 |
| PD-46 | fixtures for (i), (iii), (v), (viii) | §48.9 |
| PD-47 | a short-prefix alias (an 8-byte prefix gives about 2³² birthday work, X1 … | §48.9 |
| PD-48 | an optimum planted in a hole | §48.9 |
| PD-49 | a state-sensitive slot with a None subject | §48.9 |
| PD-50 | a response carrying an observation-bearing pack | §48.9 |
| PD-51 | MD-rate Tg against DSC Tg with no rate card | §48.9 |
| PD-52 | a green row with an unresolvable evidence ref | §48.10 |
| PD-53 | holdout-locked fraction below 25% | §48.10 |
| PD-54 | a Color::Validated literal in a rung crate | §48.10 |
| PD-55 | a rung API returning an authority-bearing type | §48.10 |
| PD-56 | a loosened bound with no justification row | §48.10 |
| PD-57 | an ignored planted test | §48.10 |
| PD-58 | a deleted gate id | §48.10 |
| PD-59 | a bug bead closed with a generic reason | §48.10 |
| PD-60 | a runtime library used as its own path's oracle | §48.11 |
| PD-61 | a fixture with no convention vector | §48.11 |
| PD-62 | a check signed by the transcriber | §48.11 |
| PD-63 | a disagreement closed by loosening | §48.11 |

### MVC — Minimum viable corpora (3)

| ID | Meaning | Defined in |
|---|---|---|
| MVC-0 | Minimum viable corpus by month 6: coupon benchmarks and anchors | §34.3 |
| MVC-1 | Minimum viable corpus by month 12: within-family formulation pairs | §34.3 |
| MVC-2 | Minimum viable corpus, months 12–24: coupons for ER-V attempts | §34.3 |

### NULL — Null comparators (4)

| ID | Meaning | Defined in |
|---|---|---|
| NULL-0 | Nearest admitted card by material class, or the class median of the … | §25.5 |
| NULL-1 | Linear rule of mixtures for k, ρ and c_p with no latent … | §25.5 |
| NULL-2 | Null arm: frozen scalar comparator | §25.5 |
| NULL-R | Null arm: sourced rule of thumb (rule pack) | §25.5 |

### FCHEM — Refusal codes (FCHEM-*) (33)

| ID | Meaning | Defined in |
|---|---|---|
| FCHEM-CLM-PROXY-TRANSFER | A formulation claim citing only proxy gates (RISK-06 | §39.10 |
| FCHEM-CLM-TACK-ACCEPTANCE | Tack acceptance without a probe observation (DR-X4-7 | §39.10 |
| FCHEM-DUR-BELOW-TESTED-T | Extrapolation below the lowest tested temperature (C042) | §39.10 |
| FCHEM-DUR-CHEMICAL-SET | Permanent or chemical compression set requested | §38.7 |
| FCHEM-DUR-KINETICS-OWNER | Hydrolysis rate requested with no owner (UA-07 | §39.10 |
| FCHEM-DUR-MECHANISM-UNRANKED | Mechanism ranking before marker evidence (D-008) | §39.10 |
| FCHEM-DUR-SERVICE-EQUIV | ≡ B3 FCHEM-REF-402 | §38.7 (also §39.10) |
| FCHEM-GYM-CHAOTIC-TARGET | [304] · -C4-CITED [405] · -STUDY-MIXED [501] · -NO-PREA | §29.6 |
| FCHEM-GYM-ESTIMATE-REQUIRED | · -OPCODE-UNKNOWN · -VOI-GATED · -EXCEEDS-MACHINE-LA | §29.6 |
| FCHEM-GYM-MIN-FRACTION | [204] · -INTERACTION-PARAMS [205] · -ACHIEVED-STATE-EDIT | §29.6 |
| FCHEM-GYM-SEALED-READ | Lane violations: sealed read, uncommitted request, α budget, sealed lineage, cluster reuse … | §29.6 |
| FCHEM-GYM-TASK-MUTATED | · -ATOM-UNSCALED [505] · -GRID-INFINITE [506] · -GRID-SCO | §29.6 |
| FCHEM-GYM-THRESHOLD-UNSET | · -UNAUDITED-TASK · -FOIL-AS-CANDIDATE · -NULL-MISSING | §29.6 |
| FCHEM-GYM-UNANCHORED | [403] · -MODEL-CONDITIONAL [406] · -TACK-BY-MODULUS | §29.6 |
| FCHEM-GYM-VIRTUAL-AS-VALIDATED | [401] · -SERVICE-LIFE [402] · -MECHANISM-CHANGE [ | §29.6 |
| FCHEM-ID-MISSING-AXIS | E-to-G conversion without ν, or a query missing a declared axis (C069) | §39.10 |
| FCHEM-PROT-CAPSULE-INTEGRITY | Capsule integrity inferred from an enthalpy model (B4) | §38.7 |
| FCHEM-PROT-CELLGAS | Cell-gas drift without measured gas, skin and morphology | §38.7 |
| FCHEM-PROT-CONFORMANCE-UNPINNED | [104] · -MUTATED [105] · -SPECIMEN-FIELD [201] · | §29.6 |
| FCHEM-PROT-FIT-SCOPE | · -NO-ADHESION-LAW · -KERNEL-CLOSED · -UNBOUND-READOUT | §29.6 |
| FCHEM-PROT-MOISTURE-SHIFT | Humidity-dependent viscoelastic output (C085) | §38.7 |
| FCHEM-PROT-NO-PHYSICS | No admitted provider for this specimen | §29.6 |
| FCHEM-PROT-OUT-OF-BAND | Frequency outside the fit support (wraps FS-MAT-VISCO-OUT-OF-BAND) | §38.7 |
| FCHEM-PROT-OUT-OF-BOX | [102] · -EXTRACT-UNDEFINED [103] | §29.6 |
| FCHEM-PROT-RATE-EXTRAPOLATION | [303] · -THROUGH-TG | §29.6 |
| FCHEM-PROT-SCALE-SEPARATION | Homogenised contact result below the validated contact time (C111, C112) | §38.7 |
| FCHEM-PROT-SUPERCOOL-UNMODELLED | Recharge or crystallization requested from equilibrium PcmComposite (C081, C082) | §38.7 |
| FCHEM-PROT-THROUGH-TG | ≡ B3 FCHEM-REF-301 | §38.7 |
| FCHEM-REF-301 | FCHEM-PROT-THROUGH-TG (≡ B3 FCHEM-REF-301 | §38.7 |
| FCHEM-REF-402 | FCHEM-DUR-SERVICE-EQUIV (≡ B3 FCHEM-REF-402 | §38.7 |
| FCHEM-RUNG-CELLULAR-OUT-OF-DOMAIN | Cellular scaling outside its endpoint domain (G-VV-CG3-08) | §38.7 |
| FCHEM-RUNG-OFF-PLATEAU | Plateau theory at a use point not shown to be on the … | §39.10 |
| FCHEM-WK-NOT-ADMITTED | Worker stage before G-WK-01 | §38.7 |
