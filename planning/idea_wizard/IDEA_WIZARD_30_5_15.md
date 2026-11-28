# Idea Wizard 30 → 5 → 15 · FrankenChemistry plan

| Field | Record |
|---|---|
| Method | idea-wizard (`~/.claude/skills/idea-wizard/SKILL.md`, `references/PHASES.md`, `references/RUBRIC.md`), Phases 1–3 only. Phase 4 overlap check is §9. Phase 5 (beads) is deferred until the owner approves the plan. |
| Date / cutoff | 2026-11-27 |
| Subject | The plan to be written as `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. The owner's ask is MOR_CASE E002, and the question of record is `planning/brenner/intake/question_of_record.md`. |
| Grounding read | `~/projects/AGENTS.md`; `frankensim/AGENTS.md` (RULE 0.1, RULE 1.1, operating rules 1–6); `MOR_CASE.md` (E001–E147); question of record; the verdict tables and recommended designs of B1–B5; the summaries and integration sections of X1–X5; FrankenSim plan §2–§4 and §11.5; robotics plan §23–§24 (headings) and §24.20 in full; research beads (`br list --json`, 27 open). |
| Re-verified in this pass | `fs-evidence/src/admitted.rs:221,235` and `fs-evidence/CONTRACT.md` § "Admitted scientific color (bead 6pf9, stage S1)". `fs-voi/src/lib.rs:517` (`recommend_unknown_resolutions`) and `:702` (`heuristic_choice`). `fs-vvreg/CONTRACT.md:162-169` (fifteen mandatory `CorpusDataset` fields). `fs-package`, `fs-checker`, `fs-crosswalk`, `fs-eproc`, `fs-voi`, `fs-vvreg`, `fs-casebook` and `fs-probe` exist under `frankensim/crates/`. `docs/CLAIM_INTEGRITY.md` defines the claim-integrity defect class. Robotics `task.audit`, GATE-ARENA-11 and KILL-FOIL are at plan line 14097. |
| Not yet available | The adjudications (`ADJ_*`) and gap passes B6 (verification gauntlet) and B7 (prior art) were not on disk at this cutoff. Ideas that touch their scope say so. |
| Users | AI agents first, and expert humans (formulators, materials scientists, product engineers) equally. |
| Hard constraints honoured | Pure Rust. Franken-suite-only runtime dependencies. FrankenSim evidence discipline: nothing computed or extrapolated becomes "validated", and L4 is the first level where "validated" may be said. The fs-material/fs-couple enumeration ratchet: no new `*_with_*`, `*Candidate` or `*Error` there. Determinism. Explicit budgets (≤16 GiB, ≤8 cores, ≤3600 s per scenario by default). Consume, never fork. All sibling repositories read-only. |
| Labels | **FACT**: verified, with a cited source. **DESIGN**: proposed. **HYPOTHESIS**: testable. **TARGET**: a measurable goal. **DERIVATION**: arithmetic from stated inputs. **[U]**: an external fact not verified in this pass. |
| Scales | Impact 1–5 (5 = changes whether the program succeeds against the MOR loss function). Confidence 1–5 (5 = direct evidence or sibling precedent that it works and helps). Effort 1–5 (1 = days, 2 = one to two agent-weeks, 3 = about a month, 4 = a quarter, 5 = several quarters). Score = Impact × Confidence / Effort. |

---

## 0. One-screen summary

**Best five, in order**

1. **IW-01 Journey-first spine.** From M0 week 2, one thin end-to-end virtual experiment per flagship runs on every merge. Every product crate must sit on that path.
2. **IW-02 Authority by admission only.** No FrankenChemistry type carries a raw positive `Color`. Authority is FrankenSim's existing opaque `AdmittedColor`, minted only by a FrankenChemistry `AdmissionVerifier`. This makes laundering a type error.
3. **IW-05 Formulator-native design space.** Recipes use OH number, NCO %, equivalent weight, index (with water), pphp and mix ratio, with exact conversions. The design alphabet is a catalogue of real ingredients. Achieved state is predicted, never edited.
4. **IW-09 Lab round-trip kit.** A seal-bound lab request with specimen nonces and raw-data templates, an ingest path that uses the same extraction rules, and data-to-card fitters. It is the only route to "validated", and the mechanism by which matdb grows with measured cards.
5. **IW-04 Spec audit with foil materials.** Before any campaign, an aluminium block, a glassy coat, a liquid PCM slab and other foils are scored against the task to find loopholes and impossible atoms. It ships with requirement templates and duty cards.

**Next ten, in order:** IW-12 flagship-faithful first gate · IW-03 claim passport · IW-07 mechanism atlas and failure forensics · IW-15 machine law in the runtime · IW-10 load-bearing-unknowns census · IW-30 process-window robustness quantifier · IW-17 two-key curation · IW-11 null arms with teeth · IW-08 Shadow Lab · IW-13 knob-flip explanations.

---

## 1. Grounding: the facts the ideas are built on

1. **The most likely failure is breadth without a journey.** B5 ranks PM-1 first ("100 crates, zero end-to-end journeys"). FrankenSim has 27 capabilities, none above L2, after 20,947 commits (E008, E147; B5 §6.3). The plan's first end-to-end gate, G-FC-1, does not come until Month 6 (B5 §6.3).
2. **The passes disagree at their seams.** There are three crate maps (X1 I-6). Raw `Color` sits in cross-pass structs (X1 I-1, X3 E-1). A slot key ignores specimen history (X1 I-2, X3 E-2). The worker wire format cannot carry protocol traces (X5 E-2). These defects appear on the first end-to-end run, not in unit tests.
3. **Upstream already has the authority type.** `fs_evidence::Color` is "a DECLARATION: publicly constructible … never authority". `AdmittedColor` has private fields and a single constructor, `from_receipt(color, receipt, verifier)`. The default `NoAdmissionVerifier` is deny-all, and the authenticating verifier is HELM-side `fs_ledger::LedgerColorAdmissionVerifier` (FACT: `fs-evidence/CONTRACT.md` § "Admitted scientific color"; `src/admitted.rs:221,235`). fs-ledger is off FrankenChemistry's main graph (B1 §5.1).
4. **Only measurement can grant authority, and almost none exists.** 97.2% of the corpus's uncertainty rows are unstated (E013). There are 0 storage-modulus packs and 0 WLF packs (B2 X-B2-2). L4 needs an fs-vvreg corpus with fifteen mandatory fields (FACT: `fs-vvreg/CONTRACT.md:162-169`; E067). Wet-lab spend defaults to zero (OPEN-B5-LAB).
5. **Design variables must be controllable inputs.** Achieved cure, crosslink density and gel fraction are states, not actions (B4 "Recommended representation"; X1 I-3). Gym agents will otherwise invent unsynthesizable chemistry (B5 PM-5).
6. **The first gate measures proxies.** G-FC-1 scores linear-homopolymer Tg, n-alkane PCM data and alkane MD density. Both flagship matrices are crosslinked PU networks (X2 E-02). Two kill criteria cannot fire on a correct implementation (X2 E-03, E-05).
7. **The owner's machine law is absolute.** RULE 1.1: ≤16 GiB, ≤8 cores, ≤1 h, builds and tests included. Bigger runs need written owner approval (`frankensim/AGENTS.md`; E108). A p90 estimate cannot enforce a cap: with 100 independent runs each at p90, at least one overrun has probability 1 − 0.9¹⁰⁰ ≈ 0.99997 (X4 §4).
8. **No process porn.** FrankenSim RULE 0.1 forbids "a validator for a validator". Every idea below names a user-visible capability or a correctness defect it removes. Ideas whose main product is internal assurance were cut (§3).

---

## 2. The thirty ideas

**IW-01 · Journey-first spine.** One thin end-to-end virtual experiment per flagship is built in M0 weeks 2–4 and runs on every merge. The path is: catalogue ingredient → exact recipe → cheapest rung → typed slot claim → FrankenSim continuum law through the worker (or its typed refusal) → protocol → requirement verdict with null arms → ledger row → `fchem replay`. Each product crate's CONTRACT names the journey step that exercises it. A crate absent from every journey receipt for 14 days is frozen. Milestones add steps to the journeys rather than disconnected crates. Agents get one command that shows the whole system and where it refuses; humans get a demo transcript that is also the test. It needs nothing beyond std and crates already planned.

**IW-02 · Authority by admission only.** No FrankenChemistry public type has a field of type `fs_evidence::Color`. Positive authority is held only as upstream's opaque `AdmittedColor`, minted through FrankenChemistry's own implementation of the upstream `AdmissionVerifier` trait. Its policy requires a fs-vvreg grade on raw data, a prediction seal before ingest, post-seal specimen nonces, an in-regime query and stated observation uncertainty. Declared colours live in a read-only newtype. Deserialized authority must be re-admitted. A lint confines `Validated`/`Verified` construction to one crate, and planted forgeries are refused in tests. Laundering becomes a type error instead of a review finding.

**IW-03 · Claim passport.** Every number, ranking and verdict on any surface carries one uniform record:
- value and unit;
- admitted or declared authority;
- claim form and use class;
- validity-domain status and determinism class;
- provenance hash;
- typed blockers;
- the cheapest step that would promote it, with its price in compute or lab tests.

`fchem explain --promote <id>` prints it, human mode puts a short authority tag next to each number, and per-candidate dossiers are rendered from passports. Honest refusals become a to-do list rather than a wall.

**IW-04 · Spec audit with foil materials.** Before any campaign runs, `task.audit` scores a fixed library of deliberately degenerate or over-capable foil materials against the task's own requirements: an aluminium block, a glassy hard coat, a liquid paraffin slab, a PSA gel, an ideal zero-sol network, an all-Unstated card and a "relaxed" family member. A foil that passes reveals a missing counter-requirement. An atom that no plausible material can pass is mis-specified. Findings become typed clauses (and so a new `TaskId`) or labelled examples. Qualification is refused for an unaudited task. This adapts robotics §24.20.

**IW-05 · Formulator-native units and recipe compiler.** Formulator quantities are semantic kinds: OH number, acid number, NCO content, equivalent weight, isocyanate index (with water and amines counted), pphp, solids fraction, and 2K mix ratio by mass or by volume at a stated temperature. Each has an exact conversion receipt, and datasheet ranges are intervals. A recipe compiler derives the exact equivalent balance, stoichiometric ratio and functionality distribution that the network rung consumes. Outputs are printed as the recipe sheets formulators actually use.

**IW-06 · Datasheet-constrained grade ensembles.** Commercial grades rarely reveal structure. For an opaque grade, the system builds a small, explicitly hypothetical set of structures consistent with the datasheet's stated ranges (OH number, functionality, backbone class, molecular weight) and pushes it through the cheap rungs. Verdicts that hold across the set are reported as robust to the hidden structure. Otherwise the hidden structure becomes a named, load-bearing unknown with its cheapest resolving query. The ensemble is never stored as the grade's identity.

**IW-07 · Mechanism atlas and failure forensics.** The atlas is a data pack of tack, softening and degradation mechanism cards: ester hydrolysis, plasticizer or oligomer exudation, oil or lotion sorption, incomplete cure, surface photo-oxidation, water plasticization, migration from the substrate, and reversible thermal softening. Each card carries:
- a structural precondition checkable on the recipe or network;
- a sign signature over (exposure, readout) pairs;
- sources, or an explicit "no source found".

From the atlas the system reports a per-candidate mechanism-exposure profile and selects the smallest discriminating test set deterministically. In forensics mode it ranks the mechanisms consistent with the changes observed on a failed part.

**IW-08 · Shadow Lab.** A lab-shaped backend answers `lab.sheet` requests with raw-trace files drawn from a sealed hidden-truth world. The world's model forms differ from the rungs, and it includes lot variation, instrument noise, censoring, failed specimens and a mechanism switch at high stress. It exercises seal → ingest → score, VOI and the confirmation lanes end-to-end before any real lab exists, and it doubles as a benchmark for agent designers. Its provenance is typed as synthetic, and the admission verifier refuses it, so it can never mint authority.

**IW-09 · Lab round-trip kit.** This turns the physical-confirmation lane into something a formulator can use.
- **Request bundle:** post-seal specimen nonces, a recipe sheet, the conditioning route, the protocol card, and a canonical raw-data template per protocol family mapped to fs-vvreg's fifteen fields.
- **Ingest:** validates the template and runs the same extraction rule as virtual traces.
- **Data-to-card fitters:** DMA → Prony with causality checks; multi-temperature DMA → WLF with time-temperature-superposition validity tests; DSC → Tg and ΔH; PCM cycling → retention on a fixed mass basis. Their output is measured packs in the FrankenChemistry corpus.
- **Scoring:** `predict.score` closes the loop to admitted authority.

Open raw datasets use the same path.

**IW-10 · Load-bearing-unknowns census.** This aggregates, over a task battery, the flipping unknowns that `assess_requirement` already reports. The result is a ranked list of the unstated uncertainties, missing cards, missing anchors and hidden grade structures that flip the most flagship verdicts, each with its cheapest resolving action. It steers curation and acquisition by decision impact rather than convenience, which is FrankenSim's "completeness by the calculation" made executable (E044). It is deterministic and needs no calibrated utilities.

**IW-11 · Null arms with teeth.** Add Null-R, a sourced data pack of formulator rules of thumb, to Null-0/1/2.
- Every skill gate reports performance on pairs the rules cannot decide.
- Every output flags where a rung contradicts a rule and which slot drove the contradiction.
- Telemetry tracks, per property family, the share of decisions where bottom-up rungs changed the outcome against the best null arm. A family with none over a declared window opens the K1 / KILL-B5-02 review automatically.

**IW-12 · Flagship-faithful first gate.** Wedge 1A's exit gate gets a crosslinked-PU network coupon series: at least eight formulations varying index, polyol Mn and crosslinker functionality, with measured DSC Tg and DMA rubbery plateau. The series is curated from licensed literature or bought as one small coupon batch. The network-statistics rung must rank it better than Null-0 and Null-R under a grouped rank test. The same series is B2's K1 test. X2 E-02 proposed the series as an amendment; this idea makes it the gate.

**IW-13 · Knob-flip explanations.** For each violated or Indeterminate atom, report the smallest change of each controllable knob that flips the margin, in formulator units and within catalogue bounds. It is computed by bracketed root-finding on the cheapest admitted rung chain and carries that chain's authority. The report also lists the side effects of each flip on every other atom, and refuses when the flip lies outside the validity domain. It answers the formulator's second question: "what do I change?"

**IW-14 · Screening funnel.** Campaigns default to a cost-tiered funnel:
- closed-form rungs on 10⁵–10⁶ recipes;
- meso adapters on 10⁴;
- worker continuum protocols on 10³;
- MD on tens;
- the lab on a handful.

Kernels are batched structure-of-arrays code. Each tier may reorder priorities but may discard a candidate only with a passed rank-agreement record. Each tier has its own budget and escalation receipts.

**IW-15 · Machine law in the runtime.** RULE 1.1 is enforced by mechanism rather than by estimates:
- per-scenario envelopes in `fchem-runtime`;
- thread pools capped at 8;
- a counting allocator in worker processes;
- asupersync deadlines that drain to a NoClaim partial;
- cumulative accounting across resume and fork, so chunking cannot evade the cap;
- an owner-only override capability recorded in the ledger;
- an `ExceedsMachineLaw` refusal that lists cheaper methods.

**IW-16 · Continuous malformed-falsifier monitor.** The question of record's "malformed" falsifier becomes a standing measurement. Per property family, the system publishes in the claims registry the share of verdicts and rankings where bottom-up rungs changed the decision against the null arms. The program then learns whether the bottom-up layer earns its cost from real traffic, not only at M6 and M9.

**IW-17 · Two-key curation protocol.**
- Every curated source is extracted twice, by independent agents blind to each other.
- A deterministic diff compares values, units, conditions and uncertainty statements.
- Disagreements go to a third pass or a human.
- Figure-digitized values carry a typed digitization bound that is separate from measurement uncertainty.
- Agreement rates per curator are kept.

This turns the swarm's cheap parallelism against data errors, which B5 identifies as a bottleneck rather than code volume.

**IW-18 · Kill-criterion firing drills.** Every gate and kill criterion in the plan names a planted input that trips it, run once when the gate is written. A gate that a one-line rule satisfies is rewritten. This prevents the two kill criteria X2 found that cannot fire (E-03, E-05).

**IW-19 · Replay capsules from M1.** Every verdict exports a self-contained capsule: inputs by hash, cards, seeds, versions, toolchain and determinism class. `fchem replay` reproduces it bit-identically, and fs-package/fs-checker verify it without running solvers. This brings forward B5's M4 "external verification kit" to the first wedge.

**IW-20 · Use-profile (duty) cards.** Named, reusable scenarios of use that requirements reference:
- hand-held device: skin temperature, lotion or sebum medium card, contact pressure, daily dwell;
- cushion or mattress: body heat flux, load, cycles.

Tasks then compose, and a service claim has a declared duty before any modelling, as B4 requires.

**IW-21 · Requirement templates with threshold elicitation.** Task templates cover each flagship requirement family: tack, soft feel, touch cooling, cooling duration and recharge, firmness, compression set and latent-heat retention. Thresholds are blank and chosen by the owner, and a task runs in bounds-only mode until they are set. This turns B4's open "owner has not specified thresholds" into a form the owner can fill in.

**IW-22 · Semantic formulation diff.** `diff(a, b)` between candidates returns chemistry, not bytes. For example: "index +5, polyester diol → polycarbonate diol, predicted Mc −15%". Each change is mapped to B3 edit classes and to the verdict changes it causes. This follows FrankenSim §11.5 "semantic design diffs".

**IW-23 · Formulator dossier.** A one-page human report per candidate: the verdict matrix with binding atoms, the passport behind each number, the null-arm comparison, the mechanism profile and the lab sheet. It is rendered from ledger data as Markdown text with std only.

**IW-24 · Upstream ask packets.** Each FrankenSim upstream ask (B1 UA-1…UA-12, B3 UA-1…UA-5) would ship as a patch proposal compiled in a scratch copy, with a failing test and the local fallback, so maintainers can accept it in one sitting. The goal is to raise the acceptance odds of UA-1, which closes a laundering hole.

**IW-25 · Reference-material ladder for virtual instruments.** The proposed measured parity fixture, `hongda-pu65`, only replays a fit (X4). Instead, each protocol kernel would reproduce, through the full protocol path and within the stated uncertainty, the few seed-v1 reference packs that carry stated uncertainty, such as the EPS NIST SRM 1453 conductivity fit at relative 0.015 at 0.95 (E064).

**IW-26 · Exact-derivative closed-form rungs.** Closed-form R1/R2 rungs are written once, generic over a scalar trait. They then evaluate on f64 for speed, on fs-ivl intervals for enclosures, and on dual numbers for gradients. Sensitivities, numerical enclosures and design gradients all come from one source (FrankenSim P3).

**IW-27 · Real-ingredient catalogue and reaction grammar.** The design lane's alphabet is a catalogue of real ingredient cards (role, functional-group inventory per mass as an interval, licence tier), plus controllable process knobs. A small reaction grammar (for example NCO + OH → urethane; NCO + H₂O → urea + CO₂) derives the network and the mass loss. De novo structures are confined to an exploratory lane: NoClaim or Prior authority, and no lab sheet without a sourcing record.

**IW-28 · Authority map of the design space.** For a task, a map of which regions of recipe space have which attainable authority: near a measured anchor, inside a rank-valid edit class, Prior-only, or out of domain. Agents can then search where claims mean something rather than discovering it after a campaign.

**IW-29 · Campaign console in frankentui.** A terminal console for humans showing the verdict matrix, authority tags, refusals, the VOI queue and live job state.

**IW-30 · Process-window robustness quantifier.** A `forall-tol` quantifier in the requirement language ranges over declared manufacturing tolerances on the controlled inputs: weighing error per component, index ± points, cure temperature, film thickness. A recipe is "robust-satisfied" only if it passes over the whole tolerance box. Real formulations must survive the plant, not a point.

---

## 3. Winnowing: how 30 became 5, and why 25 lost

**Method.** The rubric (RUBRIC.md) was applied in four rounds:
1. **Hard cut:** any idea scoring 1 on any criterion. Pragmatic = 1 fails the owner's constraints or scope.
2. **Threshold:** average below 3.
3. **Rank:** weighted average, with Useful ×2, Pragmatic ×2, Accretive ×1.5.
4. **Synergy:** an idea that is a component of a stronger one is merged into it.

Two extra tie-breakers came from the decision contract:
- preference for **first-quarter decisions that are expensive to reverse** (the core data model, crate boundaries, the gym's unit of work);
- preference for ideas that move a **named pre-mortem cause** (PM-1 to PM-5) or a **loss-function item**.

FrankenSim RULE 0.1 was applied as a filter: ideas whose main product is internal assurance machinery lost.

| Idea | Outcome | Why it did not make the best five |
|---|---|---|
| IW-03 Claim passport | Next ten, #7 | High UX value, but largely a uniform schema over things B3 and B4 already produce (ranked repairs, flipping unknowns, typed causes). Its value depends on IW-02 existing first. |
| IW-06 Grade ensembles | Cut; partly absorbed into IW-10 | Medium confidence. Easy to misread as a back door around B4's rule "no deduced elemental inventory for unresolved proprietary grades". The robust part (hidden structure as a named unknown) lives in the census. |
| IW-07 Mechanism atlas | Next ten, #8 | Strong for Flagship B, but it lands in Wedge 1B (M2). X3 downgraded the quantitative support for mechanism discrimination, so confidence is 4, not 5. |
| IW-08 Shadow Lab | Next ten, #14 | Valuable test bed and agent benchmark, but it overlaps B3's planted-truth gates (GATE-VOI-01, GATE-QUAL-CHEM-01). It risks becoming a second simulator if scoped loosely. |
| IW-10 Census | Next ten, #10 | Cheap and useful, but a planning instrument over outputs the gym already computes. Lower irreversibility. |
| IW-11 Null arms with teeth | Next ten, #13 | Absorbs IW-16 and IW-18. Valuable but incremental over B5's existing Null-0/1/2. |
| IW-12 Flagship-faithful first gate | Next ten, #6 | Arguably top-five impact, but it is X2's amendment (credit there), and its data source is uncertain until a licensed series or a coupon batch is found. |
| IW-13 Knob-flip | Next ten, #15 | High human value, but it needs admitted cheap rung chains and validity domains first. Medium effort. |
| IW-14 Screening funnel | Cut | B5 M3 already plans multi-fidelity escalation. Discarding needs rank-agreement records that do not exist before M4 (B3 KILL-CONTRAST). Premature as a default shape. |
| IW-15 Machine law | Next ten, #9 | Non-negotiable, but budgets already appear on every run in B2 §5.6 and B3 §6.11. The improvement is enforcement, so its marginal impact is 3. |
| IW-16 Malformed-falsifier monitor | Absorbed into IW-11 | It is the telemetry half of the null arms. |
| IW-17 Two-key curation | Next ten, #12 | Real data-quality gain, but a procedure rather than a product capability. Impact 3. |
| IW-18 Kill-criterion drills | Absorbed into IW-11 as a plan-review rule | A standing harness that tests gates is a validator for a validator (RULE 0.1). A one-time "name the tripping input" rule at plan review is enough. |
| IW-19 Replay capsules | Absorbed into IW-01 | `fchem replay` is the spine's last step. fs-package/fs-checker verification follows at M4 as B5 planned. |
| IW-20 Duty cards | Absorbed into IW-04 | The audit needs duty cards to state tasks. |
| IW-21 Requirement templates | Absorbed into IW-04 | Same reason: templates are what the audit attacks. |
| IW-22 Semantic diff | Absorbed into IW-05 and IW-13 | It is the rendering of edit classes over the formulator vocabulary. |
| IW-23 Dossier | Absorbed into IW-03 | A rendering of passports. |
| IW-24 Upstream ask packets | Cut | FrankenSim is read-only to this program, and RULE 0.1 warns against spending effort on another repo's process. Asks stay as records with fail-closed local defaults (B1 §5.9). |
| IW-25 Reference-material ladder | Cut as standalone; recommended as a fixture inside IW-01 | Few seed-v1 packs carry stated uncertainty, so it is a fixture, not a program. |
| IW-26 Exact-derivative rungs | Absorbed into IW-13 | It is how knob-flip and gradients get computed. |
| IW-27 Ingredient catalogue + reaction grammar | Absorbed into IW-05 | Units without a real-ingredient alphabet still let agents invent chemistry. The two make one idea. |
| IW-28 Authority map | Absorbed into IW-03 and IW-10 | It is the spatial view of passports and the census. |
| IW-29 frankentui console | Cut | Out of scope: the question of record excludes "UI or visual design beyond the agent and CLI surface". Revisit after M2. |
| IW-30 Process-window robustness | Next ten, #11 | Useful and cheap, but an extension of the requirement language rather than a structural decision. |

---

## 4. The best five, in order

### 4.1 #1 · IW-01 Journey-first spine (absorbs IW-19, and the executable onboarding transcript)

**What it is (DESIGN).** Two journeys exist by the end of M0 week 4 and run on every merge to `main`.

**J0-touch** is the Flagship A seed: a cooling PCM coupon.
1. It takes two catalogue cards. One is a PCM (n-octadecane from MVC-0, or a card marked `synthetic` until its licence clears, per OPEN-B5-LIC-1). The other is a matrix card already in seed-v1, such as the FSRI memory-foam thermal pack (B5 MVC-0 item 3).
2. It forms an exact rational recipe.
3. It computes the R1 latent budget `w_pcm·Δh_pcm` (B4) as slot claims.
4. It asks the worker to evaluate `PcmComposite` on fs-thermal's enthalpy timeline. Following X2 E-09, it consumes FrankenSim's solver and does not write its own.
5. It runs the `contact_transient` protocol, reading heat absorbed over a dwell, with B3's GF-2b analytic fixture as the known answer.
6. It returns a requirement verdict with Null-0/1/2, a passport JSON, a ledger row, and `fchem replay`.

**J0-network** is the Flagship B seed: a coating network coupon, main graph only.
1. A diol, a triol and an isocyanate are combined at a stated index.
2. The exact equivalent balance comes from IW-05.
3. The R1b rung gives the gel point and an affine/phantom plateau bracket (B2; B3 GF-5).
4. Tack and soft-feel atoms (IW-04) give a verdict, which is Prior/Rank or Indeterminate as the evidence allows.
5. It returns a passport and a replay.

**Rules for the journeys:**
- **Typed outcomes count as green.** Until worker admission G-B1-3 passes, J0-touch's worker step returns the typed refusal "worker not admitted". The verdict is then Indeterminate with that blocker named, and the journey is green because it produced the typed outcome honestly. By the end of M1 the worker step must return an evaluated result, which makes G-B1-3 visible from week 4 instead of month 2.
- **No stubs.** Each step must produce at least one quantity that was not an input, following FrankenSim operating rule 2 ("Each demo has at least one test of a quantity that was not an input"). A stub cannot pass.
- **Reachability.** Each product crate's CONTRACT names its journey step. Every journey receipt lists the crates whose public API it exercised, taken from trace spans. A cheap xtask check freezes a crate (no new public items) that is absent from every receipt for 14 days. Tool and test crates are exempt.
- **Growth.** Each milestone adds steps or branches:
  - J1 adds the DSC protocol and the Tg rung;
  - J2 adds foam scaling and the mechanism atlas;
  - J3 adds the lab round-trip on Shadow Lab, then on real data.
  - A milestone's exit gate is "journey Jn green with a fresh receipt", plus that milestone's skill gates.
- **Documentation.** The CLI transcripts of the journeys are checked in and serve as the agent quickstart (`robot-docs` examples execute in CI).
- **Fixtures.** IW-25's reference packs with stated uncertainty are added as parity fixtures where they apply.

**How users perceive it.** An agent gets one command, `fchem journey run j0-touch --json`, that shows the whole system working and exactly where it refuses. A formulator sees a demo that is also the test. The owner sees an end-to-end path in week 4 rather than month 6. Reviewers see a single place where seams break.

**Why it makes the project obviously better.**
1. **It attacks the top-ranked failure directly.** B5's earliest PM-1 signal is "> 10 crates created before G-FC-0/G-FC-1 executes one complete molecule → matdb → PcmComposite → Virtual-DSC round-trip". The spine turns that signal into a merge gate from week 4.
2. **It finds the known seam defects on day one.** X1 I-1 to I-9, X3 E-1 to E-4 and X5 E-2 are all interface incompatibilities. An end-to-end run trips over them immediately; unit tests never will.
3. **It makes the substrate risk visible early.** Loss-function item #1 is a posture that forces a rewrite. The worker boundary (G-B1-3) and the asupersync singleton (G-B1-1) get exercised in M0 instead of being discovered at M2.
4. **It is cheap.** Each step uses the simplest rung that exists, and the harness is the CLI itself.

**Why I am confident (C = 5).** The precedent is in the constellation itself. FrankenSim's three programs "share leaf crates but do not yet share a composition layer" (`frankensim/AGENTS.md`, Workspace Map), and its convergence epic now has to join them after the fact. 0 of 27 capabilities are above L2 (E008). The cost is a few hundred lines of journey definitions plus an xtask check. The two journeys use only physics that already exists or is closed-form.

**Constraint check.** std plus planned crates. Determinism C0/C1. Under the default envelope. No FrankenSim edit. No ratchet impact.

**Plan placement:** §Build order, M0 exit gate G-FC-0, where "J0 green" replaces parser-only unit gates. §Verification adds it as a standing merge gate.

**Main risk:** the journey ossifies into a toy that stays green while the real work happens off-path. Mitigations are the reachability freeze, the "quantity not an input" rule, and milestone gates that require the journey to carry that milestone's hero protocol.

### 4.2 #2 · IW-02 Authority by admission only

**What it is (DESIGN).**
1. **Type rule.** No FrankenChemistry public type has a field of type `fs_evidence::Color`. Positive authority is `fs_evidence::AdmittedColor`. Every candidate colour is a `DeclaredColor(Color)` newtype. It is readable and renderable ("declared Estimated"), but it has no conversion path except through the verifier.
2. **`fchem-admit`.** This crate implements upstream's `AdmissionVerifier` with policy `P-FCHEM-ADMIT-1`. The policy fingerprint is the content hash of the policy text and the code version, as `from_receipt` requires.
   - It admits `Validated { regime, dataset }` only if all of the following hold:
     - (a) the dataset is a fs-vvreg `CorpusDataset` with its fifteen mandatory fields, graded from raw, with no `ModelTaint` from the model's calibration;
     - (b) a `PredictionSeal` precedes the dataset's ingest in ledger order, and the specimens carry nonces derived from that seal (IW-09). This closes X4's attack: "test first, seal a fitted prediction, then ingest the old raw file";
     - (c) the query point lies inside `regime`;
     - (d) the load-bearing observations have stated uncertainty;
     - (e) the backend is neither computed nor synthetic.
   - It admits `Verified` only for numerical enclosures from fs-ivl-backed paths over a stated conditional computation. B4 separates numerical rigour from physical correspondence, and this keeps them separate.
3. **Composition root.** The verifier is constructed only in `fchemd`, the single ledger writer (B3 §6.2). The MCP process and the FrankenSim worker hold none, consistent with INV-GYM-11. This matches upstream's own no-claim: "`AdmittedColor` is capability-gated, not cryptographically unforgeable".
4. **Wire.** An admitted value serializes as (colour, receipt). Deserialization yields `DeclaredColor + AdmissionReceipt` and must re-admit through the verifier at load. Caches re-admit when the corpus seal changes.
5. **Gates.**
   - An ast-grep rule rejects construction of `Color::Validated`/`Color::Verified` outside `fchem-admit` and tests.
   - Compile-fail fixtures, built with plain `rustc` on small files and no new dependency, prove that `SlotClaim`, `ObservationRecord` and passports cannot hold positive authority without a receipt.
   - A G3 battery of planted forgeries must each be refused with a stable code: forged JSON colour, late-ingested assay, calibration-tainted dataset, Shadow Lab backend, out-of-regime query, unstated-uncertainty anchor.
6. **Renderer.** The word "validated" is printed only when rendering an `AdmittedColor`. This enforces KILL-B5-05 at the last step rather than by review.

**How users perceive it.** Agents cannot emit "validated" by mistake: the code does not compile, or the verifier refuses with a reason. Formulators learn that the word means something, which is the system's whole value proposition. Reviewers stop hunting for laundering in diffs.

**Why it makes the project obviously better.**
1. **It addresses loss-function item #2 and B5's PM-2** ("The sticky coating that passed") with a structural guarantee instead of vigilance.
2. **It settles the passes' disagreement.** Three passes currently put raw `Color` in cross-pass structs (X1 I-1; X3 E-1, noting that B1, B2 and B3 all share the exposure). One rule replaces three conventions.
3. **It is consumption, not invention.** The type, its local gates (malformed payload, non-positive rank, stale algebra) and the deny-all default already exist and are tested upstream. Upstream's stage S1 note says consumer APIs "migrate to require `AdmittedColor` in later stages of bead 6pf9", so FrankenChemistry adopts early what FrankenSim is moving toward.
4. **It is cheap:** one small crate, one lint and a fixture battery, about 1–2 kLOC in total (estimate).

**Why I am confident (C = 5).** Verified in this pass: `admitted.rs:221` declares private fields, `:235` is the single constructor, and the contract states deny-all by default. FrankenSim's own `docs/CLAIM_INTEGRITY.md` exists because surfaces asserting a stronger epistemic state than their evidence are "worse than an ordinary wrong answer". In code written by an agent swarm, types hold where conventions drift.

**Constraint check.** It implements an upstream trait; there is no fs-evidence edit and no fork. No ratchet impact. Deterministic. Strengthens the evidence discipline.

**Plan placement:** §Claim and evidence model, the core data model and a first-quarter decision. Crates `fchem-claim` (declared forms and the unified claim vocabulary from X3 §2.5) and `fchem-admit` (the verifier), both in M0.

**Main risk:** an upstream stage-S2 change to the `AdmittedColor`/`AdmissionReceipt` API. Mitigation: a thin wrapper, tracking bead 6pf9, and recording the dependency as an upstream ask. The secondary risk is that frequent refusals frustrate users; IW-03 is the answer to that.

### 4.3 #3 · IW-05 Formulator-native design space (absorbs IW-27 and IW-22)

**What it is (DESIGN).**

1. **Semantic kinds** live in `fchem-recipe`, mapped onto fs-qty dimensions without editing fs-qty (E021):
   - `OhNumber` [mg KOH/g], `AcidNumber`, `NcoContent` [mass %], `EquivalentWeight` [g/eq], `IsocyanateIndex`, `Pphp`, `SolidsFraction`, `MixRatio{mass | volume @ T}`, and number-average `Functionality`.
   - Conversions are exact rational formulas with datasheet ranges as intervals:
     - EW = 56 105 / OH#, from M(KOH) = 56.105 g/mol (DERIVATION; standard atomic weights [U]);
     - EW_NCO = 4 201.7 / NCO%, from M(NCO) = 42.017 g/mol (DERIVATION [U]);
     - water counts at 9.008 g/eq in the index, because one water consumes two NCO (industry convention [U]);
     - index = 100 × eq NCO / Σ eq active H.
   - Each conversion emits a receipt, and B4's basis rules (as-supplied versus dry solids) are enforced.
2. **Real-ingredient catalogue (IW-27).** Ingredient cards carry:
   - a role: polyol, isocyanate, extender, crosslinker, catalyst, plasticizer, water/blowing agent, surfactant, solvent, or PCM capsule;
   - a functional-group inventory per mass, as an interval;
   - physical properties, a licence tier (supplier datasheets enter as T-FACTS), and B4's `IngredientRef` (opaque grades allowed).

   The design lane's alphabet is this catalogue plus controllable process knobs (cure schedule, post-cure, film thickness, capsule loading). De novo structures (SMILES or BigSMILES invention) live in an exploratory lane: NoClaim or Prior authority, and no `lab.sheet` without a sourcing record.
3. **Recipe compiler and reaction grammar.**
   - The compiler goes from recipe to exact equivalent balance (OH, NH, H₂O, NCO). From there it derives r and the functionality distribution, which are R1b's inputs.
   - It accounts for mass loss from H₂O + NCO → urea + CO₂ for foams, per B4's mass-balance rule.
   - Achieved state (ν_e, w_sol, Mc, conversion) is output as predicted slot claims, never accepted as an action. This fixes X1 I-3.
4. **Rendering (IW-22).** Candidates print as a pphp sheet, a 2K mix ratio or a formulation card. `diff` against an anchor is expressed in B3 edit classes ("index +5; polyester diol → polycarbonate diol").
5. **Scope.** PU and PCM families first, for the two flagships. Other chemistries enter only when a demonstrated consumer needs them (E044).

**Worked example (DERIVATION; typical values [U]).** A flexible foam uses 100 pphp polyol at OH# 56 and 3 pphp water.
- The polyol supplies 100/1 001.9 = 0.0998 eq of active H.
- The water supplies 3/9.008 = 0.333 eq, i.e. 77% of the active-H equivalents.
- At index 105 with an isocyanate of NCO 31.0% (EW 135.5), the charge is 1.05 × 0.433 × 135.5 = 61.6 pphp.

A recipe written as molecular mole fractions that forgets the water term would under-dose isocyanate about fourfold. A formulator would never make this error; an unconstrained agent easily could.

**How users perceive it.** Formulators read outputs as recipes they can mix tomorrow, in their own units, and can type their own recipes in. Agents cannot commit the water or index error, and cannot propose chemistry nobody sells. Product engineers get mix ratios they can hand to a line.

**Why it makes the project obviously better.**
1. **It fixes a confirmed cross-pass defect.** Crosslink-density and MW "targets" as actions (X1 I-3).
2. **It removes PM-5's main Goodhart route** ("inventing chemically unsynthesizable repeat units").
3. **It makes every design output actionable,** which the human half of the user base needs before they will care about anything else.
4. **It is the substance of a first-quarter, expensive-to-reverse decision.** The question of record lists "the core data model (structure / formulation / claim)" among the costliest to reverse.

**Why I am confident (C = 5).** The conversions are definitional. The controlled-input vocabulary is exactly what B4 and X1 already require. The B4 records (`FormulationSpec`, `IngredientRef`, `ProcessRoute`) provide the container, so this idea fills it in the user's language rather than inventing structure.

**Constraint check.** fchem crate. Exact rationals in-house, with i128 numerators as in fs-qty's `ElementalMatrix`. No FrankenSim edit. Deterministic C0.

**Plan placement:** §Material representation (B4 records) and §Gym action space (B3 §6.5, amended). M0 for the vocabulary and compiler; M1 for the Wedge 1A catalogue.

**Main risk:** catalogue curation cost and supplier-datasheet licensing. Mitigation: T-FACTS extraction only, a PU+PCM scope, and growth only on demonstrated consumers. The secondary risk is false precision from datasheet ranges, mitigated by carrying intervals throughout.

### 4.4 #4 · IW-09 Lab round-trip kit

**What it is (DESIGN).**

1. **Request bundle (`lab.sheet` v2).** It contains:
   - specimen identifiers with nonces derived from the seal, `nonce_i = H(seal_hash ‖ i)`, which are printed on the sheet and required at ingest;
   - the recipe sheet in formulator units (IW-05);
   - the preparation and conditioning route (B4 `ProcessRoute`, `ExposureHistory`);
   - the protocol card (`InspiredBy` a standard, OPEN-GYM-1);
   - a canonical raw-data template per kernel family:
     - DSC: t, T, heat flow, mass;
     - DMA: mode, f, T, strain amplitude, E′/E″ or G′/G″;
     - contact transient: T(t), q(t), pressure;
     - probe tack: force–displacement, dwell, rate;
     - mass tracking;
     - compression set: h₀, h_s, h_r, times;
   - a metadata block mapped one-to-one onto fs-vvreg's fifteen mandatory `CorpusDataset` fields (FACT: `fs-vvreg/CONTRACT.md:162-169`).
2. **Ingest.**
   - The template is validated, the nonces are bound and the raw payload is retained by hash.
   - The *same* `ExtractionRule` code runs as for virtual traces (B3 PO-GYM-05).
   - The result becomes B4's `ObservationRef`, with its licence tier recorded. Missing fields are refused with stable codes.
3. **Data-to-card fitters.** Each has declared regularization and refusals:
   - DMA isotherm → generalized Maxwell/Prony with non-negative weights and a causality (Kramers–Kronig) check, band-limited as FrankenSim's laws already are (`FS-MAT-VISCO-OUT-OF-BAND`, E101);
   - multi-temperature DMA → WLF or Arrhenius shift, after time–temperature-superposition validity tests (overlay checks of the van Gurp–Palmen / Cole–Cole type [U]). It refuses thermorheologically complex data such as the two-Tg waterborne PU of E087;
   - DSC → Tg by the protocol's extraction convention, and ΔH with a stated baseline;
   - PCM cycling → Q_N/Q₀ on the fixed original mass basis (B4).

   The output is *measured* packs, with observation rows, in `franken_chemistry/data/chemdb` (B1 corpus ownership). FrankenSim laws can consume them through the worker, and they are offered upstream once a FrankenSim calculation consumes them (E044; B1 I-M3).
4. **Score.** `predict.score` binds seal → observation → fs-vvreg grade → IW-02 verifier. The result is an `AdmittedColor` or a typed refusal.
5. **Open data.** Open raw datasets go through the same ingest. They cannot score predictions sealed after their publication, but they become anchors and calibration data with full provenance. The precedent is the raw replicate rows of `data/vv-corpus/acoustic/foam02-*` (B5 §5.2).
6. **Test backend.** Shadow Lab (IW-08) is a second backend behind the identical interface.

**How users perceive it.** A formulator gets a request a technician can execute, and a template their instrument export maps to. They get back cards that the virtual instruments then use. An agent gets a closed loop from prediction to physical verdict. The owner sees FrankenSim's materials database grow with measured, uncertainty-bearing, licence-clean cards, which is the literal "expand FrankenSim's materials database" of E002.

**Why it makes the project obviously better.**
1. It is the **only** path by which any FrankenChemistry claim can ever become "validated" (E067; MATURITY L4).
2. It fills the corpus holes that keep the hero protocols at Prior (0 WLF packs, 0 storage-modulus packs; X2 E-04).
3. It closes X4's late-ingest loophole.
4. It is useful even at zero lab spend, through open raw datasets.

**Why I am confident (C = 4).** The schema it targets (fs-vvreg) exists, and the verbs (`lab.sheet`, `predict.seal`, `ingest.observation`, `predict.score`) are already in B3's registry. The kit makes them executable. I gave Confidence 4 rather than 5 for two reasons. Instrument export formats are heterogeneous [U], so the plan starts with a canonical CSV template rather than vendor parsers. Prony inversion is ill-posed and sensitive to regularization [U], so the fitters must declare and freeze their regularization.

**Constraint check.** Pure Rust. Fitters use frankenscipy (`fsci-opt`, `fsci-linalg`), which B1 admits. Deterministic C1. MR47 is respected: fitters produce cards, never lifetimes. No FrankenSim edit.

**Plan placement:** §Gym lanes (physical confirmation) and §Data and corpus. M1 delivers the template, ingest and DSC/DMA fitters; M2 delivers WLF/TTS, PCM cycling and probe tack.

**Main risk:** no data arrives, so the kit sits idle. Mitigations: open raw datasets; a costed `lab.sheet` matrix for the OPEN-B5-LAB decision at Month 6; Shadow Lab exercising the path continuously. The secondary risk is fitter over-reach, mitigated by declared regularization and refusal on TTS failure.

### 4.5 #5 · IW-04 Spec audit with foil materials (absorbs IW-20 and IW-21)

**What it is (DESIGN).**

1. **Foil library** in `data/foils/`. Cards are marked `foil: true` and are never candidates; offering one to `opt.*` or `eval.qualify` is refused. The library holds:
   - an aluminium block;
   - a glassy hard coat;
   - a liquid PCM slab;
   - a PSA-like gel;
   - an ideal zero-sol network;
   - a water bag;
   - a near-perfect insulator;
   - an all-Unstated card (a control, which must yield Indeterminate);
   - a "relaxed family member": the current best candidate with its card bounds ×3 (robotics §24.20).
2. **`task.audit`** scores each foil with the task's own protocols and requirements. It reports three kinds of finding:
   - **loophole:** a foil satisfies the task;
   - **impossibility:** no foil, and not even the relaxed member, can satisfy some atom;
   - **coverage:** an atom no foil exercised.

   Each finding proposes a typed clause. Accepting it creates a new `TaskId` and adds the foil trace as a labelled example; alternatively the author marks the behaviour intended. `eval.qualify` is refused for a task with no audit record or an unresolved finding.
3. **Templates and duty cards (IW-20, IW-21).** Requirement templates cover tack, soft feel, touch cooling over a dwell, cooling duration and recharge, firmness, compression set, and latent-heat retention. Owner thresholds are blank. Duty cards are named, for example `handheld-device-v1` and `cushion-v1`. Until thresholds are set, a task runs in bounds-only mode, which is B4's fail-closed default.
4. **Learning from detectors.** Every exploit that B3's detectors catch during campaigns (§6.10) is added as a new foil, so the library grows from real attacks.
5. **TARGET cost:** at most 5% of a reference campaign's compute per audit, the robotics GATE-ARENA-11 figure.

**Worked loopholes (DERIVATION).** These use B3's synthetic skin card (e = 1 000 W·s½·m⁻²·K⁻¹ at 34 °C), materials at 24 °C, typical material values [U], and the contact formula T_c = (e₁T₁ + e₂T₂)/(e₁ + e₂) from B3 GF-2b.
- Aluminium (e ≈ 24 000) gives T_c = 24.4 °C. A dense PU elastomer (e ≈ 630) gives 30.1 °C. A flexible PU foam (e ≈ 55) gives 33.5 °C.
- So a "cool to the touch" atom written on T_c, say ≤ 31 °C, is passed by a metal block and by solid rubber, and failed by every foam. For a foam, "cool" can only mean heat absorbed over a dwell, and the task also needs a compliance atom. This agrees with B2 β5, which bounds instantaneous PCM benefit at ≲1 K.
- A glassy coating (G′ ~ 1 GPa [U]) trivially passes B3's worked tack atom, G′ ≥ 0.3 MPa over 15–40 °C and 0.1–10 Hz. The task needs a soft-feel atom.
- A liquid paraffin slab passes any latent-heat atom. The task needs form stability above T_m, and a leakage atom.
- An ideal zero-sol network passes every M1 coating atom because nothing can migrate. The task needs an exposure stage before readout.

**How users perceive it.** Formulators recognise the problem at once: "your spec is satisfied by a brick". The audit gives them a spec they can defend. Agents stop optimizing into loopholes. The owner gets a form for the thresholds that B4 says are missing.

**Why it makes the project obviously better.**
1. Every campaign run under a loophole is wasted, and every result from it is misleading. B5 PM-5 and KILL-B5-08 name exactly this.
2. It is product (better specifications), not process.
3. It is cheap, because foils are cards run through protocols that already exist.
4. It turns an OPEN item (owner thresholds and duty) into an artefact the owner can fill in.

**Why I am confident (C = 5).** The loopholes above are derived from the passes' own worked examples, not imagined. The sibling plan specifies the same mechanism with a gate and a kill criterion (robotics §24.20, GATE-ARENA-11, KILL-FOIL; read in this pass). Robotics records a published design loop in which 15.8% of trained candidates were degenerate (robotics §24.20; underlying source [U]).

**Constraint check.** Data plus existing protocols. Deterministic C0/C1. Under the default envelope. No FrankenSim edit.

**Plan placement:** §Gym: tasks and requirements (B3 §6.7), with a new gate, GATE-SPEC-01: every planted loophole found on a battery of seeded tasks, at most 5% of campaign compute. M1, before the first campaign.

**Main risk:** an incomplete foil library gives false assurance, or authors rubber-stamp findings. Mitigations: unresolved findings block qualification; detector exploits become foils; "coverage" findings show which atoms no foil probed.

---

## 5. The next ten, in order

### 5.1 #6 · IW-12 Flagship-faithful first gate

**What and why.** G-FC-1 currently scores linear-homopolymer Tg, n-alkane PCM data and alkane MD density. These are proxies that can all pass while flagship value stays zero, because both flagship matrices are crosslinked PU networks whose Tg and plateau move with Mc, index and conversion (X2 E-02). This is PM-1 built into the first gate.

The idea adds a crosslinked-PU network coupon series to G-FC-1: at least eight formulations varying index, polyol Mn and crosslinker functionality, with measured DSC Tg and DMA rubbery plateau. The R1b rung (Macosko–Miller with an ideal/kinetic-MC bracket, affine/phantom plateau, DiBenedetto-type Tg(p); B2 §5.1) must rank the series better than Null-0 and Null-R (IW-11).

**Statistics.** Eight formulations give 28 pairs, but the pairs share specimens. The gate therefore uses a grouped permutation rank test, not a naive pair count. X3 §2.4 shows that n = 8 independent pairs is underpowered, and X4 §2 E asks for a "controlled, powered grouped rank test".

**Sourcing.** Curate the series from licensed literature through IW-17. If none is admissible by M3, pull OPEN-B5-LAB forward for this one batch; IW-09's costed `lab.sheet` is the quote. Otherwise, restate Wedge 1A's claim as "tooling proven, flagship value untested". The same series is B2's K1 test, so it serves two gates.

**Why it is not in the top five.** It is X2's amendment (credit there), and its data source is uncertain: whether licensed literature series with DMA plateau data exist is [U].

**Plan placement:** §Build order, the G-FC-1 definition, and B2 K1. Curation in M1–M3; the OPEN-B5-LAB decision by M3 if curation fails.

**Main risk:** no licensed series exists and the owner declines the batch. The gate is then honestly reduced, which is better than a green proxy.

### 5.2 #7 · IW-03 Claim passport (absorbs IW-23 and IW-28)

**What and why.** A single schema, `fchem.passport.v1`, is attached to every emitted number, ranking and verdict. It holds:
- value and unit;
- `AdmittedColor`, or a declared rank;
- claim form and use class (the unified vocabulary from X3 §2.5);
- validity-domain status and determinism class;
- provenance hash;
- typed blockers (B4's cause list: `MissingAdmittedAnchor`, `UnstatedDecisionUncertainty`, `MechanismShift` and the rest; B3's refusal codes);
- the cheapest promotion steps, priced in core-seconds or lab tests.

`fchem explain --promote <id>` walks it. Human mode prints a short authority tag beside each number. Dossiers (IW-23) are rendered from passports, and the authority map (IW-28) is the spatial aggregation over a design region.

The reason is that an honest system feels obstructive unless every refusal says what to do. B3's own malformed-case fallback contemplates "≥ 90% of flagship requirement atoms Indeterminate". The passport keeps the system useful in that state.

**Why not top five.** It mostly unifies things B3 and B4 already compute (ranked repairs, flipping unknowns, typed causes), and it needs IW-02 first.

**Plan placement:** §Agent surface (verbs and refusals) and §Claim model. M1.

**Main risk:** passports become verbose and agents ignore them. Mitigations: a fixed small schema, and promotion steps capped at three ranked entries.

### 5.3 #8 · IW-07 Mechanism atlas and failure forensics

**What and why.** Flagship B's honest deliverable is not a lifetime (MR47, E007). It is a design that avoids known tack mechanisms, plus the cheapest tests that would tell them apart.

**Atlas content.** Each mechanism card carries a structural precondition checked exactly on the IW-05 recipe and the R1b network:
- ester-linkage density (mol/kg);
- the low-MW mobile inventory;
- the sol-fraction bracket;
- plasticizer Mw and Δδ;
- Tg against the use temperature at 1 Hz.

Each card also carries a sign signature over (exposure, readout): ΔG′ bulk, ΔTg, Δmass, extractables, surface film, and reversibility on drying. Every card has sources, or a typed "no source found".

**Evidence for the cards.**
- Ester hydrolysis has sources (E083, E084, E088).
- Lotion softening has a source (E086).
- The soft-feel versus chemical-resistance trade-off and the two-Tg PUD have a source (E087).
- Oligomer or sol migration causing tack, sebum-specific attack and photo-oxidation causing tack have **no fetched source** (E100). The atlas records them as hypothesis cards, which is itself useful knowledge.

**What it computes.**
- **Profile:** a per-candidate mechanism-exposure profile, as Rank or MechanismDiscrimination claims.
- **Test selection:** the smallest (exposure, readout) set whose sign vectors separate the live mechanisms. This is exact enumeration over at most 12 mechanisms and about 20 tests. Per X4, it is a deterministic ladder that does not depend on calibrated utilities.
- **Forensics mode:** given observed changes on a failed part, the mechanisms that are consistent, inconsistent or undetermined, plus the next discriminating test.

B3's GF-4 (Fox drift: 272.7 K → 285.7 K) is the first known answer.

**Why not top five.** It lands in Wedge 1B (M2), and X3 §2.3 downgraded the quantitative support for mechanism discrimination. Its qualitative structure is solid; its quantitative discrimination is open.

**Plan placement:** §Durability evidence (B4 ladder R0–R2) and Wedge 1B, M2.

**Main risk:** signatures confounded by co-occurring mechanisms. Mitigation: cards carry conditions and "ambiguous" entries, and the selector reports "not discriminable with available tests" rather than guessing.

### 5.4 #9 · IW-15 Machine law in the runtime

**What and why.** RULE 1.1 is enforced by mechanism, not by declared estimates:
- `ScenarioEnvelope { mem ≤ 16 GiB, threads ≤ 8, wall ≤ 3600 s }` is the default in `fchem-runtime`;
- thread pools are capped;
- worker processes run a std `GlobalAlloc` wrapper that refuses allocation past the cap;
- asupersync deadlines trigger request → drain → finalize, with partial ensembles reported as NoClaim (B2 §5.6);
- a cumulative ledger of resource use across resume and fork stops a long job from being chunked into compliant slices. Chunking to evade the cap is an explicit refusal;
- `estimate_cost` returns `ExceedsMachineLaw` with ranked cheaper methods: a coarser rung, a smaller box, fewer grid points, or a cached result;
- raising the envelope needs an owner-only `machine:override` capability, recorded in the ledger with the written-approval reference, which no agent can mint.

X4 shows that a p90 preflight cannot enforce runtime caps. The owner's ruling ("NOTHING EVEN REMOTELY LIKE THAT, EVER") makes this non-negotiable.

**Why not top five.** Budgets already appear on every run in B2 and B3, so the improvement is enforcement, and its marginal impact is 3.

**Plan placement:** §Substrate and runtime (`fchem-runtime`, B1 §5.5) and §Budgets (B3 §6.11). M0.

**Main risk:** OS-level memory limits behave differently on macOS and Linux [U]. Mitigation: the counting allocator is the primary mechanism and OS limits are a backstop.

### 5.5 #10 · IW-10 Load-bearing-unknowns census (absorbs part of IW-06)

**What and why.** `eval.census` aggregates, over a task battery, the flipping unknowns that `fs_evidence::assess_requirement` already returns (B3 §6.7). The output is ranked by the number of verdicts each unknown flips, weighted by campaign priority, with the cheapest resolving action for each:
- curate the source (IW-17);
- request supplier data, which covers hidden grade structure from IW-06;
- `lab.sheet` (IW-09);
- or accept it as permanent.

It uses only the identities of the flipping unknowns, not fs-voi's per-kind scores, which X4 §2 F shows are not calibrated utilities. With 97.2% of uncertainty rows unstated (E013), the question is never "fill the gaps" but "which gaps decide anything". This is "completeness by the calculation" (E044) made executable, and it feeds B5's MVC backlog and upstream data asks (the open frankensim-7sga6 polymer subtree, E066).

**Why not top five.** It is a planning instrument over existing outputs, with low irreversibility.

**Plan placement:** §Data strategy (curation backlog) and the gym verb registry. M1.

**Main risk:** weighting by campaign priority rewards whatever tasks happened to run. Mitigation: report the census per task family as well as pooled.

### 5.6 #11 · IW-30 Process-window robustness quantifier

**What and why.** A recipe that passes only at exactly index 105 and exactly 80 °C cure is worthless to a plant. The idea adds `(forall-tol Tol Formula)` to the requirement grammar (B3 §6.7). `Tol` is a declared tolerance box over the *controlled inputs*: per-component weighing error, index ± points, cure temperature ± K, and film thickness ± %. The values are owner- or process-defined [U].

It has the same min-margin semantics as `forall-cond`, evaluated on a declared grid, with no continuous-box claim without an fs-ivl enclosure (OPEN-GYM-8). Closed-form rungs make this cheap. Worker-evaluated laws pay per grid point through `estimate_cost`.

It differs from B3's `parameter-sensitive` detector, which perturbs card uncertainty and not the design's manufacturing tolerances. B4 already separates weighing tolerance from batch variation in its records, and this quantifier consumes that separation.

**Why not top five.** It extends the requirement language; it is not a structural decision.

**Plan placement:** §Gym requirement language (B3 §6.7) and the IW-04 templates. M1–M2.

**Main risk:** tolerance boxes multiply grid cost. Mitigation: closed-form rungs first, and declared sparse grids for worker laws.

### 5.7 #12 · IW-17 Two-key curation protocol

**What and why.** B5 identifies data curation and metrology quality, not code volume, as the real bottleneck. MVC-0/1 need 15–30 curated studies (B5 §5.3), and B5 reports that FrankenSim's level-C acquisition log rejected 5 of 8 open thermal datasets.

The protocol:
- pin each source by hash and record its licence tier (B5 firewall);
- two blinded, independent extractions (different agents or models);
- a deterministic diff over values, units, condition axes and uncertainty statements;
- conflicts resolved by a third pass or a human;
- figure-digitized values carry a typed `DigitizationBound` (reading resolution), which never substitutes for measurement uncertainty. A figure value with unstated measurement uncertainty stays Unstated plus the bound;
- per-pair agreement rates are kept as curation quality.

This turns the swarm's cheapest resource, parallel reading, against data error.

**Why not top five.** It is a procedure. Its value is real, but it shows up as fewer bad cards rather than as a new capability.

**Plan placement:** §Data strategy (curation protocol). M0, before the MVC-0 freeze.

**Main risk:** both extractors make the same systematic error, such as a units convention. Mitigation: unit and basis checks run on the diffed result, and occasional human spot audits.

### 5.8 #13 · IW-11 Null arms with teeth (absorbs IW-16 and IW-18)

**What and why.** X2 E-05 shows the coating gate's "≥ 80% pairwise accuracy on ester-vs-ether/carbonate" is met by the rule "ester is worse".

- **Null-R:** a sourced data pack of formulator rules of thumb. Examples: ester polyols hydrolyse faster (E041 [U]); higher crosslink density trades softness for resistance (E087); latent heat scales with PCM loading; open-cell foam modulus scales with density squared (E039 [U]). Each rule has a scope, and outside its scope it returns "undecided".
- **Gate rule:** every skill gate reports performance on pairs Null-R cannot decide.
- **Disagreement flags:** outputs flag every rung-versus-rule disagreement with the slot that drove it. This is the most interesting output for a formulator.
- **Telemetry (IW-16):** per property family, the share of decisions where bottom-up rungs changed the outcome against the best null. Zero over a declared window opens the K1 / KILL-B5-02 review.
- **Plan-review rule (IW-18):** every kill criterion names the planted input that would trip it. No standing harness is built (RULE 0.1).

**Why not top five.** It is incremental over B5's existing Null-0/1/2.

**Plan placement:** §Null baselines and kill criteria (B5 §5.3, §6.4). M1.

**Main risk:** rules of thumb are [U] and sometimes wrong. Mitigation: rules are sourced data with scope, and disagreement is reported, not resolved in the rule's favour.

### 5.9 #14 · IW-08 Shadow Lab

**What and why.** With wet-lab spend defaulting to zero, the physical-confirmation lane, IW-09's kit, the prediction seals and the VOI loop cannot be exercised end-to-end.

Shadow Lab is a lab backend behind the identical `lab.sheet` / `ingest` interface. Each sealed "world" draws a hidden truth from model families deliberately different from the rungs: a non-ideal network with dangling ends, a two-Tg morphology, a mechanism switch above a sealed temperature, lot-to-lot variation, instrument noise and drift, censoring and failed specimens. It returns raw-trace files in the canonical template, with priced cost and latency.

**Uses:**
- end-to-end tests of seal → ingest → score;
- B3's GATE-VOI-01 and GATE-QUAL-CHEM-01 on realistic worlds;
- an agent benchmark: did the agent find the truth within budget, and how many false promotions did it attempt?

**Safeguards.** Provenance is `Backend::Synthetic { world }`, which IW-02's verifier refuses. It has its own corpus seal and a SHADOW tag on every passport. Worlds rotate and are sealed from discovery.

**Why not top five.** It overlaps B3's planted-truth campaigns, and loosely scoped it becomes a second simulator (RULE 0.1).

**Plan placement:** §Gym lanes and §Verification (synthetic backend). M2.

**Main risk:** agents or rungs Goodhart to the shadow's model families. Mitigation: multiple sealed families, rotation, and never using Shadow results for rung admission.

### 5.10 #15 · IW-13 Knob-flip explanations (absorbs IW-26)

**What and why.** After "does it pass?", a formulator asks "what do I change?". For each violated or Indeterminate atom, `eval.flip`:
- reports, per controllable knob from IW-05 within catalogue bounds and the validity domain, the minimal change that flips the margin sign;
- computes it by deterministic bracketed root-finding on the cheapest admitted rung chain;
- reports multiple roots when the chain is non-monotone;
- lists the side effects of each flip on every other atom (the edit that fixes tack breaks softness);
- carries the authority of the chain, Rank or Prior: "the model predicts …";
- refuses with FCHEM-REF-301 when no in-domain flip exists.

Multi-knob minimal edits use fs-opt when it is admitted. IW-26's generic-scalar rungs supply exact derivatives (dual numbers) and enclosures (fs-ivl) from the same source.

**Why not top five.** It needs admitted cheap rung chains and validity domains first, and its suggestions carry only Rank or Prior authority.

**Plan placement:** §Agent surface (`explain` verbs). M2.

**Main risk:** users read a model-predicted flip as a promise. Mitigation: the passport authority tag on every suggestion, and side effects always shown.

---

## 6. Scores (Score = Impact × Confidence / Effort)

| Rank | IW | Idea | Impact | Confidence | Effort | Score | Score order |
|---|---|---|---|---|---|---|---|
| 1 | IW-01 | Journey-first spine | 5 | 5 | 2 | 12.5 | 1= |
| 2 | IW-02 | Authority by admission only | 5 | 5 | 2 | 12.5 | 1= |
| 3 | IW-05 | Formulator-native design space | 4 | 5 | 2 | 10.0 | 3= |
| 4 | IW-09 | Lab round-trip kit | 5 | 4 | 3 | 6.7 | 9= |
| 5 | IW-04 | Spec audit with foil materials | 4 | 5 | 2 | 10.0 | 3= |
| 6 | IW-12 | Flagship-faithful first gate | 5 | 4 | 3 | 6.7 | 9= |
| 7 | IW-03 | Claim passport | 4 | 4 | 2 | 8.0 | 5= |
| 8 | IW-07 | Mechanism atlas and failure forensics | 4 | 4 | 3 | 5.3 | 13 |
| 9 | IW-15 | Machine law in the runtime | 3 | 5 | 2 | 7.5 | 8 |
| 10 | IW-10 | Load-bearing-unknowns census | 4 | 4 | 2 | 8.0 | 5= |
| 11 | IW-30 | Process-window robustness quantifier | 4 | 4 | 2 | 8.0 | 5= |
| 12 | IW-17 | Two-key curation protocol | 3 | 4 | 2 | 6.0 | 11= |
| 13 | IW-11 | Null arms with teeth | 3 | 4 | 2 | 6.0 | 11= |
| 14 | IW-08 | Shadow Lab | 4 | 3 | 3 | 4.0 | 14= |
| 15 | IW-13 | Knob-flip explanations | 4 | 3 | 3 | 4.0 | 14= |

**Why the rank and the score order differ.** The score is the requested formula. The rank adds two things the formula does not see:
- the decision contract's preference for first-quarter, expensive-to-reverse decisions;
- the MOR loss function's ordering of harms.

IW-09 ranks above its score because it is the only route to "validated" and to measured matdb growth, which the owner asked for by name. IW-07 ranks above its score because Flagship B has no other honest deliverable. IW-10 and IW-30 rank below their scores because they are cheap and easy to add at any time.

---

## 7. Constraint conformance of the fifteen

| IW | Pure Rust, Franken-only | Evidence discipline | Ratchet (fs-material/fs-couple) | Determinism | Budgets | Consume, never fork |
|---|---|---|---|---|---|---|
| IW-01 | std + planned fchem crates | Journeys report Indeterminate honestly; null arms included | No code there | C0/C1 journeys | ≤ 120 s per journey (TARGET) | Uses the worker and existing laws |
| IW-02 | std + fs-evidence | Enforces it by type | None | Deterministic admission | n/a | Implements the upstream `AdmissionVerifier` trait unchanged |
| IW-05 | std, i128 rationals | Achieved state stays a prediction | None | C0 exact | Negligible | Maps onto fs-qty kinds without editing fs-qty |
| IW-09 | frankenscipy for fitting | Measured packs only from raw; computed stays observation-free (B1 I-M1) | Cards feed existing laws as data (B1 R-RAT-2) | C1 fitters | Fitting inside the envelope | Emits matdb-format packs; never writes `frankensim/data` |
| IW-04 | Data + protocols | Foils never candidates | None | C0/C1 | ≤ 5% of campaign (TARGET) | Robotics pattern adapted, not linked |
| IW-12 | Data | Grouped rank test; Estimated only | None | n/a | Curation | Same series as B2 K1 |
| IW-03 | std | Renders `AdmittedColor` only as positive | None | Passport is a pure function of the ledger | n/a | B3/B4 causes reused |
| IW-07 | Data + exact graph checks | MechanismDiscrimination and Rank only; MR47 refusals kept | None | C0 selection | Negligible | n/a |
| IW-15 | std allocator wrapper + asupersync | Partials NoClaim | None | n/a | Is the budget mechanism | asupersync budgets as is |
| IW-10 | std | Uses only flipping-unknown identities | None | Deterministic | Negligible | fs-evidence API as is |
| IW-30 | std | Same tri-state verdicts | None | Declared grids | Priced via `estimate_cost` | n/a |
| IW-17 | std | Digitization bound never replaces measurement uncertainty | None | Deterministic diff | n/a | n/a |
| IW-11 | Data | Rules are sourced data; disagreement reported | None | Deterministic | Negligible | n/a |
| IW-08 | Existing rungs, perturbed forms | Synthetic provenance refused by verifier | None | C1 seeded worlds | Inside the envelope | n/a |
| IW-13 | std + fs-ivl/fs-opt when admitted | Inherits chain authority (Rank/Prior) | None | Deterministic bracketing | Priced | n/a |

---

## 8. What the plan must not omit (beyond these fifteen)

1. **One canonical key schema and crate map across B1–B5**, before any code: `CandidateDesign`, `SpecimenRef`, `StateCheckpoint`, `ObservationRef`, `ProtocolId`, `TaskId`, `StudyId` and `RunReceipt`, each with one owning crate (X1 I-6, X4 §5). This was IW-29: mandatory hygiene, not an improvement idea.
2. **The fs-material closure is not asupersync-free.** It reaches asupersync via fs-exec and fs-fft (X2 E-01, X5 executive summary). Every continuum law, including `PcmComposite`, `visco` and `thermovisco`, goes through the worker until RECONV.
3. **Licences.** NIST Standard Reference Data is not U.S. public domain (X2 E-08), and PolyMetriX's dataset licence is unpinned (X2 E-08). Both stay out of T-OPEN until pinned by hash.
4. **Kill criteria that can fire.** The MD kill tied to the workload that justifies MD (X2 E-03, B2 K2). A coating gate that beats a rule of thumb (X2 E-05, IW-11).
5. **Maturity wording.** Keep L1–L5 verbatim; rank skill is a claim attribute, not "L3-RANK" (X2 E-07).
6. **Owner thresholds and duty definitions are OPEN and block verdicts.** Tasks run bounds-only until the owner fills in the IW-04 templates (B4 OPEN).
7. **Integrate the pending work before freezing the plan:** the ADJ files, B6 (gauntlet and chemistry invariants) and B7 (prior art).

---

## 9. Phase 4 overlap check against the research beads

The 27 open beads in `planning/brenner/.beads` are hypotheses (H-000, H-B1-A…E, H-B2-A…E, H-B3-A…F, H-B4-A…D, H-B5-A…E) and the parent Q-001. None of the fifteen ideas duplicates a hypothesis. Each is a plan element that implements or protects a surviving hypothesis:

| Idea | Relates to | Relation |
|---|---|---|
| IW-01 | H-B5-E `bb-zvu` | Makes the coupon-first wedge continuously end-to-end from M0 |
| IW-02 | H-000 `bb-cdm` | Enforces "a typed claim class that cannot be read as absolute prediction" by type |
| IW-05 | H-B4-D `bb-xaq`, H-B3-C `bb-9qn` | Fills B4's records in formulator units; fixes the action-space defect X1 I-3 |
| IW-09 | H-B3-F `bb-e4z`, H-B3-C | Makes the physical-confirmation lane and the measured record shape executable |
| IW-04 | H-B3-C, H-B3-F | Protects the requirement verdicts from loopholes |
| IW-12 | H-B5-E, H-B2-E `bb-rhm` | Amends G-FC-1; is B2's K1 series |
| IW-03 | H-B3-F | Presents evidence gaps as priced next steps |
| IW-07 | H-B4-D, H-000 | Mechanism discrimination as data |
| IW-15 | none | Owner rule |
| IW-10 | H-B3-F | Deterministic gap ladder (X4 §2 F) |
| IW-30 | H-B3-C | Extends the requirement language |
| IW-17 | H-B5-E | Data plan |
| IW-11 | H-B2-A `bb-ky3`, H-B5-A `bb-roe` (null arms) | Gives the surviving comparators teeth |
| IW-08 | H-B3-F | Synthetic backend for the lanes |
| IW-13 | H-B3-D `bb-olb` | `explain` verbs |

No bead was created or modified in this pass.
