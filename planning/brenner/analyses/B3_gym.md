# B3 — The gym: unit of work, spaces, scoring, lanes, anti-exploitation, agent surface

| Field | Value |
|---|---|
| Pass | B3 (pane cc_3), session `RS-20261127-how-should-frankenchemistry-be`, parent Q-001 (`bb-uqo`) |
| Pivotal question | PQ-3. What is the unit of work of a virtual chemistry and materials gym? Specify the action space, observation space, scoring against requirements versus training rewards, discovery and confirmation lanes, typed refusals, anti-exploitation, budgets and determinism, and the agent surface (CLI and MCP). Use franken_robotics §23–§24 as precedent, without copying it blindly. |
| Inputs read | `intake/question_of_record.md`; `MOR_CASE.md` (E001–E046); franken_robotics plan §23.1–§23.24 and §24.1–§24.18 (lines 12370–14064); FrankenSim plan §2 (Decalogue) and §11 (HELM, FrankenScript, Ledger, sessions), App. C–D; CONTRACTs of `fs-evidence` (Color, ClaimClass, EvidenceRegime, eight-term budget, `assess_requirement`), `fs-matdb` (ObservationDataset, UncertaintyModel, extrapolation), `fs-vvreg` (citation receipts, physical claim cap, held-out splits), `fs-voi`, `fs-ir` (catalog growth discipline), `fs-session` (estimate), heads of `fs-ledger`, `fs-race`, `fs-eproc`, `fs-casebook`, `fs-probe`, `fs-regime`, `fs-detaudit`, `fs-verify`; `fs-material/src/visco.rs` module doc; `docs/MATURITY_LEVELS.md`; kitchen plan §6 (KQ0–KQ4); `data/instruments/held-out-notes.json`; `data/matdb/` (executed counts below); `fastmcp_rust/README.md`, `rust-toolchain.toml`, `Cargo.toml`. Not read: FrankenSim CONTRACTs of `fs-thermochem`, `fs-porous`, `fs-gas`, `fs-tribo` in full (outside PQ-3; covered by MOR_CASE summaries), the mining and accounting plans beyond MOR_CASE summaries and a grep for their MCP surfaces. |
| Commits checked | frankensim `6383b27aa3`; franken_robotics `5cc48c94`; asupersync `f7ef0be32`; fastmcp_rust `83e91863`; franken_mining `5f6659c3`; franken_accounting `13469530` (`git -C <repo> log -1 --format=%h`). These match the MOR_CASE commit table. |
| Beads | H-B3-A `bb-v47`, H-B3-B `bb-5h8`, H-B3-C `bb-9qn`, H-B3-D `bb-olb`, H-B3-E `bb-7zf` (third alternative), H-B3-F `bb-e4z`. |
| Label legend | **FACT**: verified in this pass, with `path:line` or the command and its output. **DESIGN**: proposed by this pass. **HYPOTHESIS**: testable claim not yet tested. **TARGET**: a measurable goal. **OPEN**: unresolved; each has a fail-closed default. **[U]**: literature or standard not verified locally; context, not load-bearing proof. **DERIVATION**: arithmetic from stated inputs. |

## 0. Verdict (one screen)

| H | Hypothesis (unit of work) | Verdict | Confidence | Role in the final design |
|---|---|---|---|---|
| H-B3-A | Data-only baseline: an fs-ir study over existing matdb cards and FrankenSim continuum laws | **KILL** as the gym; **SURVIVE** as the mandatory null arm | high | Every scored claim reports a data-only arm. A claim that does not beat it is reported as not beating it. |
| H-B3-B | RL environment step (`VecEnv.step` over formulation edits), copied from robotics Cortex | **KILL** as the unit; **DOWNGRADE** to an annex | high | `fchem-gymnasium` annex covers only the stateful subtasks (cure schedule, foam rise) on cheap kinetic rungs, plus a whole-evaluation bandit/BO adapter for rival optimizers. Kill gate KILL-RLPROC. |
| H-B3-C | A standard-test-method protocol run on a virtual specimen, giving the same record shape as a measurement | **SURVIVE (amended)** | medium-high | **The execution atom.** Protocols are data cards over seven generic kernels. Requirements compose protocol observables with exposure stages. The default instrument is ideal; a realistic instrument model must earn its place (BET-G1). |
| H-B3-D | Typed study IR (FrankenScript plus chemistry nouns) | **SURVIVE (amended)** as the carrier, not the scored unit | medium | `fchem-ir` keeps FrankenScript's two syntaxes and Five Explicits and lowers solver calls to FrankenSim through a bridge. A namespace extension of fs-ir is filed as an upstream ask, because the fs-ir registry is closed. |
| H-B3-E | **Third alternative.** The scored unit is an anchored paired contrast against a measured anchor, never an uncalibrated absolute value | **DOWNGRADE** (survives as the claim form) | low-medium | **The claim form for rungs at L1–L2.** Contrasts are ordinal until an anchor with stated uncertainty and observations exists; only 18 of 579 uncertainty rows in flagship-relevant packs are stated. A rung is anchored only inside an edit class whose rank-agreement record has passed. Kill gate KILL-CONTRAST. |
| H-B3-F | The gym step is an evidence purchase that moves requirement verdicts from Indeterminate to binary, with a lab test as a priced action | **SURVIVE** | medium | **The session and campaign semantics.** Built on `fs-evidence::assess_requirement` and `fs-voi::recommend_unknown_resolutions`. Indeterminate is an honest terminal state. Kill gate KILL-VOI. |

**Answer in one sentence (DESIGN).** The gym's unit of work has three nested levels.

- A **campaign** is an evidence-purchase loop over a frozen requirement set (F).
- A campaign is made of committed **studies**, written in typed IR with the Five Explicits (D).
- Each study executes **protocol runs** on specimens (C). A protocol run produces an `ObservationRecord` of the same shape as a real measurement.
- Each run is scored by a **requirement verdict** (tri-state, with margin) under a declared **claim form**. Absolute claims need a calibrated rung. Anchored or ordinal contrasts (E) are used for everything else.
- A data-only null arm (A) runs beside every claim.
- No step semantics are used outside the process-control annex (B).

## 1. The paradox in gym terms

An optimizer given a simulator and a score finds the simulator's weak points before it finds good materials (FACT: robotics §23.16; its box-cone exploit grants 41% more traction). Chemistry makes this worse in three ways:

1. **The simulator is uncalibrated.** No FrankenSim capability is above L2 (E008). The physical claim cap is "unconditionally `Estimated`", and a `Validated` upgrade "requires a typed held-out-evidence binding" that does not exist yet (`fs-vvreg/CONTRACT.md:120-123`, `:805-807`).
2. **Uncertainty is mostly unstated.** In flagship-relevant packs, 18 of 579 uncertainty rows are stated (§3.5). Robotics-style "randomization from cards" (line 12853) has nothing to draw from.
3. **The objectives are long-horizon.** "Not sticky after years" is a service-life claim, which MR47 forbids from a formula or a single accelerated test (E007).

The design answers each point:

- Protocols make conditions explicit, so virtual and measured results compare.
- Claim forms keep uncalibrated outputs ordinal or contrastive.
- The tri-state verdict turns `Unknown` into Indeterminate instead of a guess.
- A sealed prediction registry is the only path from a virtual result to `Validated`.

## 2. Hypotheses

Each is filed as a bead with the same content. Format: claim · mechanism · **falsifier** · expected evidence · cheapest test.

- **H-B3-A, data-only baseline** (`bb-v47`; origin: proposed; status quo). An fs-ir study selects or mixes existing matdb cards, evaluates fs-material laws and scores with `ComplianceVerdict`; fs-opt/fs-bo search card choices (E027) · card selection is the design variable · **falsifier:** most flagship atoms have no card with the observable at the needed conditions, or the design variables (polyol class, index, crosslink density, PCM loading) are not card choices · matdb coverage counts · `rg` over `data/matdb` (§3.1).
- **H-B3-B, RL environment step** (`bb-5h8`; proposed). `VecEnv.step` over formulation and process edits, with property observations, shaped reward, robotics E-1 to E-9 semantics and PPO · reuse the `frob-learn` design · **falsifier:** no physical state carries between decisions (so bootstrap and termination are vacuous), or RL budgets of ≥10⁵ evaluations are infeasible at molecular rungs · Fermi estimate; FrankenSim's sample-efficient search; an inventory of stateful decisions · paper estimate (§3.2).
- **H-B3-C, protocol on a virtual specimen** (`bb-9qn`; proposed). `Protocol × Specimen → ObservationRecord`: protocol cards over generic kernels, with virtual and measured records sharing one schema keyed by `ProtocolId` · explicit conditions (rate, frequency, conditioning, extraction) make computed and measured observations matchable, extending matdb's named conditions (E017) · **falsifier:** (i) a decisive requirement is not a composition of protocol observables; (ii) emulation never changes a verdict versus intrinsic evaluation while costing more than 2×; (iii) no shared schema is possible · how matdb records methods today; a property→method→kernel map · axis counts (§3.3) and the map (§6.4).
- **H-B3-D, typed study IR** (`bb-olb`; proposed). FrankenScript plus chemistry nouns; studies run in fs-session and are recorded in fs-ledger · reuse admission, the catalog, `estimate()`, idempotency and `explain()` (FrankenSim plan §11.1–§11.3) · **falsifier:** the fs-ir registry is closed, or a study defines no comparable observable · fs-ir growth rules · read `fs-ir/CONTRACT.md:962-992` (§3.4).
- **H-B3-E, anchored paired contrast** (`bb-7zf`; **origin: third_alternative**). Outside the protocol-versus-RL binary, an uncalibrated rung is scored only on ΔQ = Q(candidate) − Q(anchor). The anchor is chemically near the candidate and measured under the same protocol, conditions and rung; it converts ΔQ into an absolute estimate with a band. Without a usable anchor, only an ordinal claim is admitted · systematic model-form error partly cancels between similar systems (relative-free-energy analogy [U]); this is H-000 made scoreable · **falsifier:** held-out ΔQ sign accuracy is no better than the null arm, contrast error is not below absolute error, or no stated-uncertainty anchors exist · anchor availability (§3.5); a 20-pair pilot (GATE-CONTRAST-01).
- **H-B3-F, evidence purchase** (`bb-e4z`; proposed). State is the verdict vector over candidates × requirements. A step buys one piece of evidence: a protocol run at a rung, a refinement, a model-form variant, or a lab request. A campaign ends when verdicts are binary, at STOP, or when the budget runs out; Indeterminate is an honest terminal state · `assess_requirement` tri-state plus `fs-voi::recommend_unknown_resolutions` with `ActionKind::Test` · **falsifier:** VOI is no cheaper than `heuristic_choice` on a planted campaign, or no purchase ever resolves a flagship Indeterminate · interface reading (§3.6); a synthetic-truth pilot (GATE-VOI-01).

## 3. Tests, refuter-first

### 3.1 H-B3-A against the corpus (executed)

Command, from `frankensim/data/matdb`, for each key: `rg -i -c --glob '*.tsv' -- "$k" .` summed over files, and the distinct pack directories counted:

```
storage_modulus rows=13 packs=5      loss_modulus rows=9 packs=3
glass_transition|\btg\b rows=12 packs=5   latent|fusion rows=209 packs=81
compression_set rows=18 packs=7      effusivity rows=0 packs=0
thermal_conductivity rows=604 packs=290   specific_heat|heat_capacity rows=602 packs=261
\btack rows=0 packs=0                prony rows=327 packs=2
wlf|shift_factor rows=0 packs=0      diffusiv rows=259 packs=28
permeab rows=160 packs=75            hydrolysis rows=39 packs=24   oxidation rows=95 packs=44
```

Which packs they are (FACT, `rg -l` and `dirname`):

- **Storage modulus.** Cane (two packs), padauk wood, and feline and human vocal-fold rheometry. None is a coating, a PU foam or an elastomer.
- **Glass transition.** Borosilicate glass, rosin (two packs), the kitchen crust Gordon–Taylor kinetics, and one structural adhesive film (`henkel-loctite-ea9466-seven-day-film-2025`).
- **Compression set.** EPDM and NBR o-rings, silicone foam (`rogers-bisco-ht800-2026`), and four EVA/PE closed-cell foams. None is a viscoelastic PU memory foam.
- **Prony.** Two packs: `hongda-pu65-deng2025-prony-reference` (TDI/polyether seat foam, CC-BY-4.0) and `rec-tpu-easyflex-golovkin2026-creep-reference`.
- **Hydrolysis.** The first eight hits are all kitchen oils and the collagen–gelatin kinetics.

Missing entirely: effusivity, tack, WLF or shift-factor data, and any coating hydrolysis or migration card.

**Result.** The falsifier fires.

- The soft-touch coating has no polymer-coating G′(ω, T), no coating Tg, no hydrolysis card and no tack datum.
- The foam has one PU Prony card, PCM latent-heat cards (81 packs match `latent|fusion`, most of them not foams) and conductivity scalars. Its compression-set data are not for PU.
- The design variables in Q-001 (polyol backbone, index, crosslink density, PCM loading) are not card choices. A card is a cured, named product (E015).

**Verdict: KILL as the gym.** It **survives as the null arm**. The kitchen precedent requires "mandatory null baselines" and fails a component that does not beat them (FACT: `frankensim/COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md:461`, KQ2).

### 3.2 H-B3-B against cost and structure

**Decision inventory.**

- For the coating: choose polyol class, isocyanate, index, crosslinker functionality, additives and cure schedule; then evaluate. Only the cure schedule has physical state that evolves under the agent's control (degree of cure, temperature, solvent content).
- For the foam: choose formulation, blowing level, PCM capsule loading and size; then evaluate. Foam rise and cure is a stateful process, but in practice it is controlled by recipe, not by closed-loop actuation.

Every other decision is the choice of one candidate followed by an evaluation. The next observation depends on the candidate, not on the history of actions. As an MDP, that is a one-step contextual bandit. Termination versus truncation, bootstrapping and physical discounting (robotics §23.3) have no object.

**Fermi estimate (DERIVATION; inputs [U]; B2 owns the authoritative budget).**

- One molecular-dynamics cooling run for a Tg estimate: a 5×10⁴-atom box, 1 fs step, 300 K swept at 10¹¹ to 10¹⁰ K/s. That is 3 to 30 ns, or 3×10⁶ to 3×10⁷ steps, or 1.5×10¹¹ to 1.5×10¹² atom-steps.
- At 10⁵ to 10⁶ atom-steps per core-second for a classical force field [U], that is 1.5×10⁵ to 1.5×10⁷ core-s, or roughly **40 to 4,000 core-hours per run**.
- The detectors of §6.10 multiply finalist cost by at least 6: two rates × three replicas, plus size doubling.
- A robotics-scale PPO run is of order 10⁸ environment steps. Derivation: the robotics §23.3 worked example uses 400 k environment steps/s, and §23.23 cites about 410 s of published wall-clock, giving ≈1.6×10⁸; order of magnitude only.
- Even 10⁵ evaluations at 40 core-hours each is 4×10⁶ core-hours, or about 4.8 years on a 96-core host.
- Bayesian optimization at 100 evaluations × 40 core-hours is 4,000 core-hours, about 42 h on 96 cores. That is reachable at the cheap end.

**FrankenSim already supplies sample-efficient alternatives.** FACT: `fs-bo`, `fs-voi`, `fs-race` and `fs-surrogate` exist (E027). `fs-race` uses "anytime-valid sequential tests [that] DRIVE structured candidate cancellation" (`fs-race/CONTRACT.md` head).

**What survives of B.**

- The process-control subtasks (cure schedule; possibly foam-rise temperature profile) are genuine control problems on cheap continuum kinetics rungs: `fs-material` reaction_batch, phase and Avrami kinetics (E019).
- A whole-evaluation bandit adapter lets rival optimizer stacks drive the gym, like the robotics Gymnasium annex (§23.18).

**Verdict: KILL as the unit; DOWNGRADE to an annex** with kill gate KILL-RLPROC.

### 3.3 H-B3-C against how methods are recorded today (executed)

**Implicit method axes.** Command: `rg -N --glob 'manifest.tsv' '^axis\tsource_[a-z_]*_known' -o . | awk -F'\t' '{print $2}' | sort | uniq -c`. Top rows:

```
122 source_moisture_condition_known  118 source_pressure_known  103 source_test_temperature_known
 72 source_temperature_known          62 source_test_rate_known   17 source_orientation_known
 13 source_test_method_known          12 source_measurement_method_known  11 source_cure_history_known
```

259 of 991 manifests carry such boolean "known" axes.

**Free-text standards.** 380 TSV lines mention a standard (`rg -i 'astm|iso[ _-]?[0-9]{3,5}|\bdin\b|jis'`). Examples: `astm d3574` in the three Rogers Poron PU-foam packs, `astm d1056` in the silicone-foam pack, `astm_c393` and `astm_c365` in Airex core packs.

**Compression-set conditions as axes.** In `rogers-bisco-ht800-2026/manifest.tsv` the compression-set conditions appear as separate axes: `compressive_strain`, `compression_duration`, `compression_temperature`, `source_deflection_known`, `source_recovery_time_known` and `source_recovery_temperature_known`.

**Observation rows hold the method as prose.** For example, `hongda-pu65…`: "Deng et al. 2025 Table 3 absolute axial Prony coefficients; Eq. 12 E(t)=E_inf+sum(E_j exp(-t/tau_j))".

**Result.**

- Falsifier (iii) does not fire. matdb's `ObservationDataset` already has "specimen/process record, method/instrument, observation artifact hash" (FACT: `fs-matdb/CONTRACT.md:119-124`). The schema is shared in principle. What is missing is a typed method identity, which is the gap this hypothesis fills.
- Falsifier (i) **fires partly.** "Will not turn sticky after years" and "feels cool" are not standard methods. They are requirements over compositions: an exposure stage, then a readout, quantified over a use envelope. That forces two amendments: protocols compose (exposure ∘ readout), and requirements quantify over condition boxes (§6.7).
- Falsifier (ii) is a live bet (BET-G1). The emulation cost is negligible at the continuum rung: a Prony sweep over 5 branches × 50 frequencies × 30 temperatures is 7,500 closed-form evaluations (DERIVATION). Cost is dominated by the structure→parameter rungs, not by the protocol.
- The value of the instrument model is untested. The strongest candidate is rate. DSC is run at ~10 K/min [U]; MD cooling runs at 10¹⁰–10¹¹ K/s. The protocol makes that gap a typed validity fact rather than a silent bias.

**Verdict: SURVIVE (amended).**

### 3.4 H-B3-D against the fs-ir registry (read)

FACT, `fs-ir/CONTRACT.md:962-992`:

- The catalog's `SigType` is "a closed stable-token vocabulary — extending it is a schema-version event".
- The lowering dispatch table is held "set-equal to `SUGAR_VERBS` — the growth discipline: a new dispatch arm cannot land uncataloged, nor a registry entry unimplemented".
- The NO-CLAIM states that the catalog currently has "two sugar verbs, two core operators, the QoI menu, arithmetic forms".

So chemistry nouns such as `protocol`, `specimen`, `formulation` and `requirement-over-box` cannot live in fs-ir without upstream schema events, and FrankenSim is read-only to this program (E030 convention).

The second half of the falsifier also fires. A study is a program, not a comparable observable. The protocol is what makes two "Tg" numbers commensurable.

**Verdict: SURVIVE (amended) as the carrier.** `fchem-ir` mirrors FrankenScript's discipline: two isomorphic syntaxes, static admission, Five Explicits, a generated catalog. Its solver calls lower to FrankenSim through a bridge whose posture B1 decides. An fs-ir extension namespace is filed as upstream ask UA-3.

### 3.5 H-B3-E against anchor availability (executed)

Command: for each of the 99 pack directories matching `storage_modulus|glass_transition|compression_set|prony|latent|fusion`, count `^uncertainty` rows, rows not containing `unstated`, and `^observation` rows.

```
packs 99  unc_rows 579  stated_rows 18  packs_with_observation_rows 99
stated: cane-arundo-moisture-obataya-wrtn1996 (13/29), vocalfold-felid-rheometry (2/6),
        vocalfold-human-cover-shear (1/15), two carbon-paper contact-interface packs (1/1 each)
```

Every relevant pack has observation rows, so none is citation-only. But **no flagship-relevant polymer, foam or PCM pack has a stated uncertainty.** For example, `hongda-pu65…` has `uncertainty density unstated` and `uncertainty prony-branch-count unstated`.

**Result.** The third falsifier ("no anchors with stated uncertainty exist") **fires for today's corpus**. An anchored contrast would carry an `Unknown` anchor term. Under `assess_requirement` an `Unknown` term "is unbounded unless a separate `UnknownPlausibilityBound` names that exact source" (FACT: `fs-evidence/CONTRACT.md:182-195`). Every anchored absolute estimate would therefore be Indeterminate.

The ordinal half of the hypothesis is untouched: ranking needs no anchor band. The skill half is untested: GATE-CONTRAST-01 needs measured pairs, which is B5's data question.

**Verdict: DOWNGRADE (survives as the claim form).**

- Contrast claims begin as ordinal.
- They become anchored when a stated-uncertainty anchor exists, from new data or a plausibility bound with provenance.
- A contrast is admitted only inside an edit class whose rank-agreement record has passed. This adopts robotics' rule that no rung selects or discards without such a record (FACT: robotics line 12964, FROB-REF-537).

### 3.6 H-B3-F against the interfaces (read)

FACT:

- `fs-evidence/CONTRACT.md:182-195`: `assess_requirement` returns `ComplianceVerdict::{Compliant, NonCompliant, Indeterminate}`. Binary outcomes "require a strictly positive residual margin/shortfall after every admitted effect". Each flipping unknown "retains its named gap, the minimum effect it must contribute… and an evidence-action class".
- `fs-voi/CONTRACT.md:27`: `ActionKind` is Surrogate, Simulate or Refine (numerical), Sample (statistical), or **Test (model)**.
- `fs-voi/CONTRACT.md:34-41`: `recommend_unknown_resolutions(&ComplianceVerdict, …)` ranks actions per flipping unknown, with an `Unpriced` fallback.
- `fs-voi/CONTRACT.md:44`: `heuristic_choice` is the baseline VOI must beat.
- fs-voi invariants: "When the decision-boundary uncertainty is MODEL-dominated, a model-reducing action (Test) beats a statistical one (Sample)."

The loop H-B3-F needs therefore exists at FrankenSim L1/L4 as typed parts. The gym supplies the protocol-run actions and the cost models.

The second falsifier (nothing ever resolves) is a real risk at day one. With 97% unstated uncertainty, most purchases will recommend `Test`, that is, the lab. That is still a useful output: it is the test plan. It defines the malformed-case fallback of KILL-GYM (§6.17).

**Verdict: SURVIVE.**

## 4. Self-attack on the favoured design (C + D + E + F, with A and B residues)

**Devil's advocate.**

- This is a measurement ontology dressed as a gym. Bayesian optimization over a group-contribution surrogate plus the PU Prony card would find the soft-touch window (G′ above the tack threshold, Tg below skin temperature) in a week.
- Sealed lanes guard a held-out set that does not exist, because there is no measured data.
- Anchored contrast has no anchors (§3.5).
- Protocol schemas burden every rung author, which is breadth death.

**What survives.**

- Closed-form protocols cost nearly nothing to run (§3.3); the real cost is authoring extraction rules and labelled traces.
- The virtual lane has an object without lab data: sealed condition points, parameter draws and model-form variants catch candidates overfitted to one temperature or one force field. Fourteen null submissions at 5% give a 51% false-promotion chance (robotics line 13874).
- The prediction registry is the only route to FrankenSim's `Validated`; omitting it means the system can never say "validated".

**Conceded.**

- The first wedge ships three kernels (`oscillatory_sweep`, `thermal_scan`, `contact_transient`) with the ideal instrument only.
- Lanes start as data structures with one campaign type.
- No gate needs anchors before M4.

**Abandon the protocol-centred design if, in the M2 flagship battery, all of these hold:**

- no verdict differs between a protocol run with the ideal instrument and a direct intrinsic query at the same named conditions;
- no FCHEM-REF-102 or -303 refusal fires on real agent traffic;
- the first three cards take more than three engineer-weeks.

Then protocols collapse into matdb's "observable at named conditions" with a typed method axis. Verdicts, lanes, claim forms and the registry stay.

**Abandon H-B3-F if** VOI needs at least as many evaluations as `heuristic_choice` on GATE-VOI-01's planted campaign. Purchase order then becomes a fixed per-requirement ladder (KILL-VOI).

## 5. Verdicts and bead updates

| Bead | H | State | Confidence | Amendment recorded in bead |
|---|---|---|---|---|
| `bb-v47` | A | killed (as gym); its residue survives as the null arm | high | Every scored claim carries a data-only arm |
| `bb-5h8` | B | killed (as unit); downgraded to annex | high | Annex only for cure-schedule and foam-rise control and a bandit/BO adapter |
| `bb-9qn` | C | survived (amended) | medium-high | Composition of exposure and readout; condition-box requirements; ideal instrument by default |
| `bb-olb` | D | survived (amended) | medium | Carrier only; `fchem-ir` mirrors FrankenScript; upstream ask UA-3 |
| `bb-7zf` | E | downgraded (survives as the claim form) | low-medium | Ordinal until stated-uncertainty anchors exist; edit-class rank-agreement record required |
| `bb-e4z` | F | survived | medium | Campaign semantics; Indeterminate is terminal; lab sheet is a priced action |

## 6. Recommended design

### 6.1 What borrows from robotics, what adapts, what is rejected

| Robotics element (E033) | Decision | Reason |
|---|---|---|
| Requirements decide acceptance; rewards train (ADR-ARENA-01) | **Borrow** | Directly applicable. The verdict is computed by `fs-evidence::assess_requirement` over the full eight-term budget, not from an optimizer's point estimate. |
| Scale-normalized margins ρ = ψ/s (ADR-ARENA-03) | **Borrow** | G′ in MPa and Tg in K are combined by min and max only after scaling. |
| Bounded temporal operators; past-time online, future-time offline (ADR-ARENA-02, -04) | **Adapt** | Most chemistry requirements quantify over condition boxes (T, f, RH, exposure), not time. Temporal operators are kept for the process-control annex and for exposure ordering ("after stage X"). |
| Invalid physics is a study error with weight zero, kept and counted (E-4, line 12448) | **Borrow** | Unconverged SCF, MD blow-up, a failed ODE step or a conservation violation sets `invalid`. |
| Infeasible kept and counted (ADR-ARENA-09) | **Borrow** | A rung that cannot speak (out of domain) is its own outcome column, never dropped. |
| Fixture complete before first run (ADR-ARENA-10) | **Borrow** | Protocol cards, extraction rules and labelled example traces are hashed before first use. |
| Study types never mixed; e-process versus fixed-n (ADR-ARENA-07) | **Borrow** | Uses fs-eproc; the same refusal. |
| Discovery and confirmation lanes, α_i = α/[i(i+1)] (§24.13) | **Adapt** | A "world" is a condition point × a parameter draw × a model-form variant. A physical lane is added through the prediction registry (§6.9). |
| Randomization from cards (§23.15) | **Adapt, critically** | An Unstated parameter is never randomized. It enters the budget as `Unknown`, which forces Indeterminate and is priced by VOI (INV-GYM-05). |
| Exploitation detectors and `model-robust`/`model-conditional` (§23.16) | **Adapt** | Chemistry-specific perturbations and planted exploits (§6.10). |
| Rank-agreement record before a rung selects or discards (FROB-REF-537) | **Borrow** | Gates contrast claims (H-B3-E). |
| Behaviour-not-plumbing gate rule (line 13030) | **Adapt** | Becomes **claim-not-plumbing**: a calibration or contrast gate needs negative controls (a random formulation, shuffled-label calibration, a planted non-causal G′/G″). |
| `VecEnv` stepping authority, PPO rules, tensor views, family policies, physical discounting | **Reject** for the core | No state between decisions (§3.2). Kept only inside the process-control annex. |
| Settled-pose reset cache | **Adapt** | Becomes **specimen conditioning**: every protocol starts from a declared conditioning stage, the chemistry analogue of "no spawn impulse". |

### 6.2 Crate map for the gym (DESIGN; B1 decides posture and placement, B4 the representation, B2 the rungs)

| Crate | Owns | Must not own |
|---|---|---|
| `fchem-protocol` | `ProtocolCard` schema and compiler (`.fprot`, canonical JSON, BLAKE3 `ProtocolId`); stage algebra; `ObservableDef` and `ExtractionRule` with labelled example traces; `InstrumentModel` (`Ideal`, or `Realistic` as data); the seven protocol kernels of §6.4 as generic, physics-agnostic drivers | Any physics law (rungs supply it); any protocol-named code. Precedent: "an instrument is data" (E029) and "zero kitchen-named crates" (E028) |
| `fchem-arena` | Task files `.fctask`; the requirement language over condition boxes; the verdict type; fixtures; batteries; scorecards with outcome columns; study plans and pre-analysis | Running physics; reading rewards |
| `fchem-gym` | Study admission, execution and receipts; `ProtocolRun` → `ObservationRecord`; claim forms; detectors; campaign state; VOI bridge (to fs-voi); lanes and campaign ledger; prediction registry | Representation (B4's `fchem-structure`/formulation crates); rung internals (B2) |
| `fchem-ir` | Two syntaxes, admission, generated catalog, lowering to FrankenScript or direct FrankenSim calls through the B1 bridge | A second validity type (fs-evidence `ValidityDomain` is the only one, E017) |
| `fchem-cli` (bin `fchem`) | Robot-first CLI; `--json` on every verb; schema ids; `robot-docs` | Business logic (it is a shell over the verb registry) |
| `fchemd` (bin) | Job daemon: long verbs, cancellation, budgets, single ledger writer | — |
| `fchem-mcp` (bin, separate process) | MCP server that speaks the same verb schema to `fchemd` over a local socket | Linking the gym core |
| `annex/fchem-gymnasium` | Process-control environment and bandit/BO adapter | Physics, or being the stepping authority for the core |

**Why `fchem-mcp` runs in its own process (FACT).**

- `fastmcp_rust` pins `asupersync = { version = "=0.6.2" }` (`fastmcp_rust/Cargo.toml:44`, commented "a Cx from one asupersync version is not a Cx of another") and toolchain `nightly-2026-08-25` (`fastmcp_rust/rust-toolchain.toml`).
- FrankenSim pins `nightly-2026-07-06` (`frankensim/rust-toolchain.toml`) and path-patches asupersync 0.7.0 while also resolving 0.6.2 (E011).

Linking MCP into the gym process would make the gym's build depend on reconciling those two pins, and B1's posture decision is still pending. A subprocess boundary keeps the gym core independent of that decision; this follows the mining "Subprocess" posture (E030). If B1 lands a single unified `Cx`, `fchem-mcp` may move in-process without any schema change (INV-GYM-11).

### 6.3 Core data structures (DESIGN sketches)

```rust
/// A protocol is data. Its identity is the BLAKE3 hash of its canonical JSON; any edit is a new protocol.
pub struct ProtocolCard {
    pub id: ProtocolId,
    pub family: ProtocolFamily,            // closed enum: OscillatorySweep, ThermalScan, IsothermalHold,
                                           // ContactTransient, LoadUnload, MassTracking, DiffusionCell
    pub standard_ref: Option<StandardRef>, // designation + edition + relation: InspiredBy | Conformant (§6.18 OPEN-GYM-1)
    pub conditioning: Vec<Stage>,          // mandatory; e.g. Equilibrate{23 °C, 50 % RH, 40 h} [U]
    pub stages: Vec<Stage>,                // ordered; exposure stages may precede readout stages
    pub observables: Vec<ObservableDef>,   // what the protocol reports
    pub specimen_req: SpecimenRequirement, // geometry class, thickness band, representation fields required
    pub instrument: InstrumentModel,       // Ideal (default) | Realistic(InstrumentCardRef)
    pub acceptance: fs_evidence::ValidityDomain, // condition box in which the card is admitted
    pub examples: Vec<LabelledTrace>,      // extraction known answers, hashed before first run
}

pub enum Stage {
    Equilibrate { t: Qty<K>, rh: Fraction, dur: Qty<S> },
    Ramp        { from: Qty<K>, to: Qty<K>, rate: Qty<KPerS>, atmosphere: AtmosphereRef },
    Oscillate   { band: FreqBand, strain_amp: Fraction, t: Qty<K>, mode: Shear | Tension | Compression },
    Hold        { control: StrainOrStress, level: Qty, t: Qty<K>, rh: Fraction, dur: Qty<S> },
    Recover     { t: Qty<K>, dur: Qty<S> },
    Expose      { medium: MediumCardRef, t: Qty<K>, rh: Fraction, dur: Qty<S>, cycles: Option<CycleSpec> },
    Contact     { probe: ProbeCardRef, t_probe: Qty<K>, pressure: Qty<Pa>, dwell: Qty<S>, withdraw: Option<Qty<MPerS>> },
    Weigh, Extract { solvent: MediumCardRef, dur: Qty<S> },
}

pub struct ObservableDef {
    pub key: PropertyKey,               // a matdb property key, so virtual and measured records align
    pub kind: fs_qty::QuantityKind,
    pub extraction: ExtractionRule,     // e.g. TanDeltaPeak, HalfStepCpMidpoint, OnsetTangent, ValueAt{..}
    pub reported_at: ConditionSelector, // which stage/condition point the value belongs to
}

/// One execution of a protocol on a specimen through one backend.
pub struct ObservationRecord {
    pub protocol: ProtocolId,
    pub specimen: SpecimenId,                 // B4: formulation + route + conditioning history
    pub backend: Backend,                     // Virtual{ rung, model_cards, seeds, determinism } | Measured{ dataset: ObservationDatasetId }
    pub values: Vec<fs_evidence::Evidence<PropertySample>>,
    pub budgets: Vec<EngineeringUncertaintyBudget>, // eight-term, one per observable (FACT: fs-evidence/CONTRACT.md:158-176)
    pub claim_form: ClaimForm,
    pub flags: DetectorFlags,                 // §6.10
    pub outcome: RunOutcome,                  // Ok | Invalid{cause} | OutOfDomain{rung, axis} | Refused{code}
    pub receipt: RunReceipt,                  // Five Explicits, ledger op id, usage receipts
}

pub enum ClaimForm {
    Absolute       { color: Color },          // only from a rung with a calibration record in this regime
    AnchoredContrast { anchor: ClaimRef, delta: Evidence<f64>, band: Interval, edit_class: EditClassId },
    Ordinal        { pairs: Vec<(SpecimenId, SpecimenId)>, flip_prob: Vec<f64>, edit_class: EditClassId },
    MechanismDiscrimination { hypotheses: Vec<MechanismId>, log_likelihood_ratio: Evidence<f64> },
    NoUsefulBound  { cause: fs_evidence::NoUsefulBoundCause },
}

/// A sealed prediction: the only bridge from a virtual result to Validated.
pub struct PredictionSeal {
    pub seq: LedgerSeq, pub hash: Blake3,
    pub specimen: SpecimenId, pub protocol: ProtocolId, pub rung: RungId,
    pub prediction: ClaimForm, pub committed_at: Utc,
}
```

**Claim forms and colours (DESIGN).**

- `Absolute` may carry `Validated` only through `fs_evidence::Color::Validated{regime, dataset}`, and only after a prediction-seal binding (INV-GYM-02).
- `AnchoredContrast`, `Ordinal` and `MechanismDiscrimination` are always `Estimated`. They carry their own discrepancy evidence (rank-agreement τ, sign accuracy).
- fs-evidence `ClaimClass` is a closed list of eight classes (FACT: `crates/fs-evidence/src/claim_class.rs:9-26`) with no ranking or contrast class. Until UA-4 lands, contrasts map to `EvidenceRegime::StatisticalObservableWithModelEvidence` and are tagged with the claim form. They are never presented as absolute.

### 6.4 Seven protocol kernels and their first protocols

A kernel is a generic driver: it applies stages to a specimen through a rung's constitutive interface. Protocol cards choose the parameters. Standard designations are [U]: they were not verified against pinned standard texts, so cards relate to them `InspiredBy` only (OPEN-GYM-1).

| Kernel | Protocols (cards) | Observables | FrankenSim backing today (FACT unless marked) | First milestone |
|---|---|---|---|---|
| `oscillatory_sweep` | DMA frequency and temperature sweep (ISO 6721 / ASTM D4065 [U]); parallel-plate rheometer | G′, G″, tan δ, tan δ peak T | Fractional Zener and generalized Maxwell with frequency evaluation; out-of-band evaluation refuses (`fs-material/src/visco.rs:1-33`, `:25` `FS-MAT-VISCO-OUT-OF-BAND`); WLF/Arrhenius shift without a glass-transition plateau (E019), so a T-sweep through Tg is **refused** today (FCHEM-REF-301) | M1 |
| `thermal_scan` | DSC Tg (ASTM E1356 / ISO 11357-2 [U]); DSC melting and latent heat (ISO 11357-3 [U]); TGA (ASTM E1131 [U]); repeated PCM cycling | Tg (midpoint, onset), ΔH, onset/peak, supercooling, mass-loss onset | PCM enthalpy coordinate and Avrami/Nakamura crystallization (`fs-material` phase, E019); no Tg model (E019) and no polymer-degradation kinetics beyond two-parameter Arrhenius (E018), so Tg and TGA are **refused** until B2 rungs exist | M1 (PCM); later (Tg, TGA) |
| `contact_transient` | Thermal-effusivity touch test (contact temperature, heat absorbed over a dwell; MTPS-style ASTM D7984 [U]); probe tack (contact, dwell, withdraw) | T_contact(t), Q(t), effusivity; tack work (probe tack needs an adhesion law, so refused at M1) | 1-D conduction in two layers with PCM enthalpy; scalars k, ρ, c_p widely present (604 and 602 rows, §3.1) | M1 (thermal); tack later |
| `isothermal_hold` | Heat aging (ASTM D3045 [U]), damp heat (IEC 60068-2-78 [U]; "85/85" [U]), artificial-sebum exposure | Property retention after exposure (composed with a readout protocol) | Kinetics with two-parameter Arrhenius only (E018); `reaction_batch` bilinear (E019) | M2, under MR47 limits |
| `load_unload` | Compression set (ASTM D395 B / ASTM D3574 D / ISO 1856 [U]); CFD/IFD (ASTM D3574 [U]) | CS %, recovery curve, CFD at 25 % / 40 % | Prony viscoelastic recovery; no cellular-solid law (E037), so foam CS is physical-only and flagged | M1 (physical CS); M3 (chemical set) |
| `mass_tracking` | Plasticizer or oligomer migration and extraction (ISO 177 [U]); volatile loss | Δm(t), extractables fraction | Fickian diffusion through FrankenSim conduction analogues; D from cards or rungs (B2) | M2 |
| `diffusion_cell` | Gas or vapour permeation; cell-gas exchange for closed-cell foams | Permeability, D, S | `fs-porous` (food-oriented, E024); permeability rows present (160 rows, 75 packs) | M3 |

The kernels are physics-agnostic. A virtual record on `oscillatory_sweep` is produced by asking the specimen's rung for its complex modulus at each condition point. When the rung is a measured card, the kernel replays it; when the rung is a structure→property model, the kernel evaluates that model.

**The protocol's extraction rule is the same code for virtual and measured traces.** That is how "Tg by DSC half-step midpoint at 10 K/min" from a real instrument and from a simulated scan become the same observable.

### 6.5 Action space (what a design agent may change)

| Action family | Examples | Constraints (DESIGN) |
|---|---|---|
| Formulation | Component identities from admitted component cards; fractions on the mixture simplex | Fractions close exactly (rational arithmetic); every component above a declared minimum effective fraction, or FCHEM-REF-204; binary interaction parameters present for any mixing rule that needs them, or FCHEM-REF-205 |
| Structure (B4 vocabulary) | Polyol backbone class (ester, ether, carbonate, …), molecular-weight target, functionality, NCO:OH index, crosslink-density target, PCM capsule loading and size | Only fields the B4 representation admits; edits are typed `EditClass` values, which contrast claims need |
| Process route | Cure schedule T(t) (piecewise), post-cure, foaming level | Bounded by route cards; the stateful version lives only in the annex |
| Evidence purchase | Choose protocol, rung, refinement, replicates, model-form variant; `predict.seal`; `lab.sheet`; STOP | Priced by cost models (`estimate()`, FACT `fs-session/CONTRACT.md:239`) and by the fs-voi value |

**Forbidden to agents** (each is a refusal, not a silent no-op):

- changing a `TaskId`'s atoms, scales, condition boxes or extraction rules (that makes a new task);
- editing card values or uncertainties;
- choosing an anchor after seeing a sealed result;
- choosing condition points in a confirmation request;
- reading sealed partitions;
- opening or closing campaigns, or ingesting measurements (capability `qual:admin` / `ingest:admin`, owner-only, not exposed over MCP).

### 6.6 Observation space and access classes

What an agent receives:

- `ObservationRecord`s with eight-term budgets, flags and outcome;
- verdicts with binding atom, binding condition point and margin;
- flipping unknowns with their named gaps;
- VOI recommendations;
- the cost and refusal history;
- `explain(record)`.

Three access classes (adapting robotics E-8):

| Class | Content | Who reads |
|---|---|---|
| `agent` | Discovery records, declared condition grids, card values, VOI | Any session |
| `evaluation-only` | Sealed interior condition points, sealed parameter-draw streams, reserved model-form variants, held-out calibration partitions | Confirmation service only; FCHEM-REF-840 otherwise |
| `owner` | Campaign keys, ingest of measured datasets, prediction scoring | `qual:admin`, `ingest:admin` |

### 6.7 Scoring: the requirement language over condition boxes

**Grammar (DESIGN; the S-expression view, with an isomorphic JSON form):**

```
Requirement ::= "(requirement" Id Atom+ Verdict Example* ")"
Atom   ::= "(atom" Id Cmp (":scale" Qty | ":exact") ")"
Cmp    ::= "(" (">" | ">=" | "<" | "<=") Obs Qty ")"
Obs    ::= "(obs" ProtocolId ObservableKey [":after" ProtocolId] ")"   ; exposure then readout
         | "(delta" Obs Obs ")"                                        ; contrast against an anchor specimen
Formula::= Id | "(and" Formula+ ")" | "(or" Formula+ ")" | "(not" Formula ")"
         | "(forall-cond" Box Formula ")" | "(exists-cond" Box Formula ")"
Box    ::= "(" ( "(" Axis Qty Qty ":grid" Nat [":log"] ")" )+ ")"     ; finite, declared grid
Verdict::= "(verdict" Id Formula ")"
```

**Semantics.**

- ρ(atom) = (lhs − rhs)/s, oriented so that ρ > 0 means satisfied.
- `forall-cond` takes the minimum of ρ over the declared grid; `exists-cond` takes the maximum; `and`/`or` take min/max.
- Each atom's value comes from `assess_requirement`, so its verdict is tri-state.
- A `forall` is **Satisfied** only if every grid point is Compliant, **Violated** if any is NonCompliant, and **Indeterminate** otherwise. The flipping unknowns are attached.

**Worked example (DESIGN; synthetic numbers): the coating's tack atom.**

- Requirement: `(forall-cond ((T 15C 40C :grid 6) (f 0.1Hz 10Hz :grid 5 :log)) (atom no-tack (>= (obs dma-shear G') 0.3MPa) :scale 0.1MPa))`.
- The 0.3 MPa threshold is a design margin over the Dahlquist ~0.1 MPa criterion (E040, [U]).
- A candidate with G′ = 0.25 MPa at (40 °C, 1 Hz) has margin −0.5 there, and the binding point is reported.
- The same atom written in kPa with a scale of 100 kPa gives the same binding point. That is the normalization known answer, borrowed from robotics §23.5.

**Scorecard outcome columns** (every run lands in exactly one, INV-GYM-04): `satisfied`, `violated`, `indeterminate` (with flipping unknowns), `invalid` (numerical failure, counted), `out-of-domain` (rung cannot speak), `refused` (code). Rates are printed with two denominators: all runs, and runs not out-of-domain.

**Requirements versus rewards.**

- An optimizer (fs-bo, CMA-ES, the annex) may use any objective: by default the smoothed ρ over the declared grid, plus cost terms.
- Acceptance is the verdict, computed with the full budget, including model-form and `Unknown` terms that a point-estimate objective ignores.
- INV-GYM-01: a verdict never reads a reward. A curriculum or optimizer may not change atoms, scales, boxes or extraction rules, because they are part of the `TaskId`.

**Durability phrasing rule (with B4).**

- An exposure appears only as an explicit stage (`:after damp-heat-1000h`).
- "Years" is never an observable (INV-GYM-09).
- A claim mapping an exposure to field time is a separate claim type, `ServiceEquivalence`. It is refused (FCHEM-REF-402) until B4's durability ladder admits it. Grounds: MR47, "Do not claim service-life prediction from a constitutive formula or one accelerated test" (E007).

### 6.8 Campaign semantics (evidence purchase)

A campaign is `(TaskId, candidate set, budget{core_s, wall, lab_tests, α})`. Its state is the matrix of verdicts per candidate × requirement. Each step:

1. **Assess.** Compute verdicts. For each Indeterminate, collect the flipping unknowns: source term, gap, minimum flip effect.
2. **Recommend.** `recommend_unknown_resolutions` binds candidate actions (protocol run at rung r, refine, replicate, model-form variant, `Test`) to the unknowns they can resolve. They are ranked by decision value per cost, with `Unpriced` fallbacks.
3. **Choose.** The agent picks an action or STOP. The agent may ignore the recommendation, but the receipt records the recommendation and the choice.
4. **Commit and run.** A study is committed (idempotency key, Five Explicits), `estimate()` is checked against the remaining budget, and the study runs with cancellation (asupersync scope; P7).
5. **Update.** Re-assess. The campaign ends when all verdicts are binary, VOI returns STOP (EVPI ≤ threshold), or the budget is exhausted. The final report lists every Indeterminate with the cheapest resolving action, which is often `lab.sheet`.

**Mechanism discrimination (H-000 in operation).** Sometimes two mechanism cards both explain current records. The purchase that maximizes expected log-likelihood ratio between them is a valid action. Example from the coating (DESIGN; chemistry [U]):

- **Plasticizer exudation:** bulk G′ rises and Tg rises; surface mass gain and extractables rise.
- **Hydrolytic chain scission:** bulk G′ falls and Tg falls; extractables appear without a surface film.
- The discriminating pair is `dma-shear` plus `mass_tracking:extract`, after `damp-heat`.

The Fox equation, 1/Tg = Σ wᵢ/Tgᵢ [U], gives a quantitative Tg drift. With Tg(polymer) = 300 K and Tg(plasticizer) = 200 K, plasticizer loss from w = 0.20 to w = 0.10 raises Tg from 272.7 K to 285.7 K (+13.0 K; DERIVATION). That is a known answer for the mechanism fixture GF-4.

### 6.9 Lanes

| Lane | What it protects | Mechanism (DESIGN) | Grants |
|---|---|---|---|
| **Discovery** | — | Everything an agent may read: its runs, declared grids, cards, unsealed matdb | Nothing beyond `Estimated` |
| **Virtual confirmation** ("blind model-robust qualification") | Against candidates overfitted to one grid point, one parameter draw or one force field or mixing rule | Robotics §24.13 protocol, with: commit first (INV-QUAL-04 analogue); α_i = α/[i(i+1)]; fresh **sealed** condition points inside the requirement box, fresh parameter draws (only for parameters with stated uncertainty; others stay `Unknown`), and at least one **reserved model-form variant** the campaign's discovery lane may not query; receipts only | `model-robust` ranking: allowed to spend `lab.sheet` budget; never `Validated` |
| **Calibration hold-out** | Against rungs fitted to the data they are judged on | Per property family, at least 25 % of measured specimens sealed (precedent: `data/instruments/held-out-notes.json` `"min_held_out_fraction": 0.25`; kitchen KQ2 "≥25 % … never touched during card assembly", kitchen plan line 461); lineage check FCHEM-REF-843 | Rung rank-agreement and calibration records used toward L4 |
| **Physical confirmation** (prediction registry) | Against post-hoc fitting to new lab data | `predict.seal` commits prediction, band and claim form before the measurement exists in the ledger; `ingest.observation` (owner) later adds the measured `ObservationDataset`; `predict.score` binds them; a measurement ingested before its seal cannot score it (FCHEM-REF-850) | The only producer of the "typed non-forgeable held-out evidence binding" `fs-vvreg` requires for `Validated` (UA-1) |

**Why a virtual lane is needed before any lab data exists.** Without it, an agent can submit 50 tuned candidates against the same declared grid and keep the one that passes by chance. Robotics' arithmetic makes this concrete: 14 null submissions at 5 % each give a 51 % chance of a false promotion (robotics §24.13, line 13874). The sealed interior points and reserved variants are the chemistry "fresh worlds".

### 6.10 Anti-exploitation: perturbations, flags and planted exploits

Detectors run on finalists (top-k, k = 8 by default) before any result is reported or a `lab.sheet` is spent. A collapse outside the envelope sets a flag. A flagged ranking is `model-conditional` and cannot be promoted or spend lab budget (FCHEM-REF-406).

| Perturbation or audit | Flag | Planted exploit (fixture) |
|---|---|---|
| MD or ODE time step halved; solver tolerance ÷10 | `dt-sensitive` / `tolerance-sensitive` | An integrator at the edge of stability that "stiffens" a modulus |
| Simulation box doubled (MD, coarse-grained) | `size-sensitive` | Tg or modulus from a box smaller than the chain's end-to-end distance |
| Heating or cooling rate ×10 (thermal_scan, MD Tg) | `rate-sensitive` | A candidate that "wins" only at MD rates; protocol rate versus DSC rate gap without a shift card → FCHEM-REF-303 |
| Alternate force field, group-contribution method or mixing rule | `law-sensitive` → `model-conditional` | A candidate that exploits one method's parameter for a rare group |
| Parameters moved within stated card uncertainty | `parameter-sensitive` | A ranking that flips within uncertainty |
| Force-field coverage audit: any term from a generic fallback | `coverage-gap` (refused in confirmation, FCHEM-REF-302) | A molecule designed around unparameterized torsions |
| Applicability-domain distance to a model's training set (GC, QSPR, ML surrogate) | `out-of-domain` (FCHEM-REF-301) | A structure built from groups absent from the calibration set; `fs-evidence` `DiscrepancyModel` already refuses outside its box (FACT: `fs-evidence/CONTRACT.md` `DiscrepancyModel::fit` entry) |
| Kramers–Kronig and causality check of G′(ω), G″(ω) | `kk-violation` → invalid | A surrogate that outputs high G′ and low G″ in a combination no causal material can have (a Prony series is causal by construction, so the honest control passes) |
| Conservation audits: elements (`fs-qty` `verify_conservation`, E021), TGA mass, DSC enthalpy closure, viscoelastic dissipation ≥ 0 (closure tested at 1e-12 in `visco.rs` doc) | `mass-created` / `energy-created` → invalid | A DSC trace whose integral exceeds the card's latent heat plus sensible heat |
| Sealed interior points of the condition box | `envelope-overfit` | A formulation tuned exactly at the declared 32 °C grid point that fails at 33.5 °C |
| Extraction rule moved within the standard's allowance (onset versus midpoint Tg; tangent choice) | `extraction-sensitive` | A verdict that exists only under one extraction convention |
| Component below the minimum effective fraction, or a mixing rule with missing interaction parameters | `mixture-artifact` (refused, FCHEM-REF-204/205) | 0.1 % of an additive with an extreme card value dominating a linear mixing rule |
| Surrogate versus physics-rung discrepancy above the surrogate's band | `surrogate-exploited` | A Bayesian-optimization optimum sitting in a surrogate hole |
| Anchor with Unstated uncertainty or citation-only | `unanchored` → downgraded to `Ordinal` (FCHEM-REF-403) | A contrast against a convenient, unmeasured anchor |
| Physical-only compression-set model asked for permanent set | `mechanism-incomplete` | With a pure Prony solid, CS → 0 as recovery time → ∞ (GF-3), so a "low permanent set" claim from it is vacuous |

TARGET: detector cost is at most 25 % of a campaign's compute, by restricting detectors to finalists. Demotion rule as in robotics: if over 20 campaigns the top-8 overlap under all variants is ≥7 of 8 in 95 % of them with no conservation flags, the check becomes a periodic audit.

### 6.11 Budgets and determinism

**Five Explicits on every op** (units, seeds, budgets, versions, capabilities). FACT: FrankenSim plan §11.5. They are enforced by `fchem-ir` admission.

**Budgets have four currencies** (DESIGN):

1. compute (`core_s`, `wall`, `mem`);
2. error (`qoi-rel-error` per observable);
3. statistical (α per campaign);
4. lab (`lab_tests`, a count the owner sets; the price of fs-voi `Test`).

`estimate()` dry runs are mandatory before `study.run`. A study whose p90 estimate exceeds the remaining budget is refused with ranked repairs: coarser rung, fewer grid points, surrogate screen, or "certify top-k only" (FrankenSim errors-as-guidance, plan §11.3).

**Determinism classes (DESIGN):**

| Class | Meaning | Allowed uses |
|---|---|---|
| C0 Exact | Rational or interval arithmetic (composition closure, element balance, Fox and rubber-elasticity fixtures) | Everything |
| C1 Bit-identical, same ISA, any thread count | FrankenSim deterministic mode (P2) | Paired contrasts on common random numbers; replays; fixtures |
| C2 Bit-identical, same ISA, fixed thread count and schedule | — | Replays; pairing only within the same configuration |
| C3 Statistically reproducible | MD, MC or stochastic trajectories differ; ensemble observables agree within declared intervals. Claims must be statistical observables: `ExactLongChaoticTrajectory` is an fs-evidence claim class (`claim_class.rs:24-25`) and is refused as a claim target (FCHEM-REF-304) | Absolute or contrast claims with sampling evidence; pairing at replica level, declared |
| C4 Uncontrolled | Fast exploration | Discovery only; re-run in C1–C3 before citing (FCHEM-REF-405) |

### 6.12 Agent surface: verbs and refusals

**One verb registry, data-driven, serves CLI and MCP.** Long verbs return a job handle after a bounded synchronous wait. The precedents are robotics §24.14 and the mining "one verb registry" (mining plan line 417).

| Verb | Kind | Notes |
|---|---|---|
| `catalog.query`, `catalog.diff` | read | Generated from code, like `fs-ir` `Catalog::builtin` |
| `protocol.list/show/check/new` | read, mutate | `check` runs extraction rules on labelled traces and validates units, boxes and acceptance |
| `specimen.new/show` | mutate, read | Reference to B4 representation; conditioning history required |
| `task.new/show/check` | mutate, read | Requirement admission: scales, finite boxes, labelled examples |
| `study.check`, `study.estimate` | read | Admission; dry run |
| `study.run`, `study.status`, `study.cancel`, `study.explain` | run, read | asupersync cancellation; `explain` walks the ledger |
| `eval.verdict`, `eval.scorecard`, `eval.detect`, `eval.contrast`, `eval.robust`, `eval.voi`, `eval.preanalyze` | read, run | `eval.voi` returns ranked purchases per flipping unknown |
| `campaign.open/close` | admin | `qual:admin`; owner CLI only, not over MCP |
| `eval.qualify`, `eval.ledger` | run, read | Virtual confirmation; receipts only |
| `predict.seal`, `predict.list` | mutate, read | Hash-chained in the ledger |
| `ingest.observation` | admin | `ingest:admin`; measured dataset → matdb-format bundle (mining precedent: "never edits frankensim's corpus", E030) |
| `predict.score` | run | Binds a seal to a later measurement |
| `lab.sheet` | read | Renders a protocol card and specimen as a lab request. Data only; executes nothing |

**Refusals.** Every refusal carries ranked repairs, as in FrankenSim §11.3.

| Code | Refused | Ranked repairs |
|---|---|---|
| FCHEM-REF-101 | A protocol needs physics that no admitted rung provides for this specimen | Use a lower rung with a weaker claim form; `lab.sheet`; file the rung gap |
| FCHEM-REF-102 | Condition outside the protocol card's acceptance box | Use an admitted condition; author a new card |
| FCHEM-REF-103 | Extraction rule undefined on this trace (e.g. no tan δ peak in band) | Widen the sweep band; choose another extraction rule (new task) |
| FCHEM-REF-104 | `Conformant` standard relation without a pinned edition and licence | Use `InspiredBy`; pin the edition (OPEN-GYM-1) |
| FCHEM-REF-105 | Protocol or task mutated after its first run | Create a new id |
| FCHEM-REF-201 | Specimen lacks a field the protocol needs (e.g. no molecular-weight distribution for melt rheology) | Supply the field; choose a protocol that does not need it |
| FCHEM-REF-202 | Missing conditioning history | Add a conditioning stage |
| FCHEM-REF-203 | Composition does not close, or element balance fails | Fix fractions; inspect the reaction card |
| FCHEM-REF-204 / -205 | Component below minimum effective fraction / missing interaction parameters | Remove the component; supply the parameters with provenance |
| FCHEM-REF-301 | Rung outside its applicability domain | Use a rung that covers the domain; report out-of-domain |
| FCHEM-REF-302 | Force-field coverage gap in a confirmation run | Parameterize with provenance; stay in discovery |
| FCHEM-REF-303 | Rate extrapolation beyond the declared shift law (e.g. MD rate → DSC rate without a shift card) | Supply a shift card; report at the native rate only |
| FCHEM-REF-304 | Exact chaotic-trajectory claim requested | Request an ensemble observable |
| FCHEM-REF-401 | A virtual observation offered as `Validated` | `predict.seal`, then a measurement |
| FCHEM-REF-402 | A service-life claim ("years") from an exposure protocol | State the claim as "after exposure X"; see B4's ladder |
| FCHEM-REF-403 | Anchored contrast with an Unstated or citation-only anchor | Downgrade to `Ordinal`; supply a plausibility bound with provenance |
| FCHEM-REF-404 | Extrapolation across a mechanism-change flag | Restrict to the single-mechanism regime |
| FCHEM-REF-405 | A C4 result cited | Re-run in C1–C3 |
| FCHEM-REF-406 | A `model-conditional` ranking offered for promotion or lab spend | Resolve the variant that flips it; report both rankings |
| FCHEM-REF-501 / -502 / -503 | Mixed study types / fixed-n without pre-analysis / pairing under an uncontrolled determinism class | As robotics FROB-REF-552/532/533 |
| FCHEM-REF-505 / -506 | Atom without scale / condition quantifier without a finite grid | Add a scale; declare the grid |
| FCHEM-REF-840 … -845 | Lane violations: sealed read, uncommitted request, budget at α_i, sealed data in lineage, cluster or point reuse, qualified without receipt | As robotics FROB-REF-840…845 |
| FCHEM-REF-850 | `predict.score` against a measurement ingested before the seal | Seal a fresh prediction for a new measurement |

### 6.13 The process-control annex (what remains of H-B3-B)

`annex/fchem-gymnasium` exposes two things, both under robotics E-1 to E-6 semantics (explicit reset, termination ≠ truncation, invalid ≠ failure):

1. **Cure-schedule and foam-rise environments.** State is degree of cure, T, gas fraction and capsule integrity. The action is the oven or mould set-point. Rungs are cheap continuum kinetics.
2. **A whole-evaluation bandit adapter.** One episode is one study, so rival Bayesian-optimization or RL stacks can drive the gym without Python entering the core.

The native `fchemd` is the stepping authority. Results through the adapter carry the external stack's identity as untrusted provenance.

**Kill gate KILL-RLPROC.** No process-control task beats a scripted schedule plus Bayesian optimization over schedule parameters by at least 10 % in requirement margin at equal compute.

### 6.14 Invariants and proof obligations

| ID | Invariant |
|---|---|
| INV-GYM-01 | A verdict is a pure function of the records, the `TaskId` and the budgets; it never reads a reward |
| INV-GYM-02 | A `Backend::Virtual` record never carries `Validated`; the upgrade exists only through a prediction-seal binding |
| INV-GYM-03 | `ProtocolId` and `TaskId` are content hashes; cards, extraction examples and fixtures are hashed before first use |
| INV-GYM-04 | Every run lands in exactly one outcome column; invalid runs have weight zero in fits and are counted in every report |
| INV-GYM-05 | Only parameters with stated uncertainty are randomized; an Unstated parameter is an `Unknown` budget term |
| INV-GYM-06 | A prediction seal precedes, in ledger order, the ingest of the measurement that scores it |
| INV-GYM-07 | Discovery cannot read evaluation-only content |
| INV-GYM-08 | The α ledger is append-only; request i spends α/[i(i+1)]; the total spent never exceeds α |
| INV-GYM-09 | "Years" is never an observable; exposures are named stages |
| INV-GYM-10 | Conservation audits run on every virtual record; a violation sets `invalid` |
| INV-GYM-11 | The verb schema is identical across CLI, MCP and the annex; the MCP process holds no capability the CLI session lacks |

| PO | Statement | Verification |
|---|---|---|
| PO-GYM-01 | A positive margin implies the formula holds and a negative margin implies it fails, away from the boundary; ties at the boundary give Indeterminate | Property test on random records (adopting robotics PO-ARENA-04 and fs-evidence's "exactly touches → Indeterminate") |
| PO-GYM-02 | Σ α/[i(i+1)] partial sums equal α·m/(m+1) exactly | Exact rational summation to m = 500 |
| PO-GYM-03 | Each kernel reproduces its analytic fixture | §6.15 |
| PO-GYM-04 | G′ and G″ from any Prony card satisfy Kramers–Kronig; the KK detector flags a planted non-causal pair | Property test plus planted case |
| PO-GYM-05 | One extraction rule gives identical results on a measured trace and on a virtual trace with the same samples | Differential test, bit for bit |

### 6.15 Known answers and negative controls (fixtures complete before first run)

| Fixture | Expected (DERIVATION) | Negative control |
|---|---|---|
| GF-1 Prony DMA | One branch with E∞ = 1 MPa, E₁ = 9 MPa, τ₁ = 1/(2π) s, at 1 Hz (ωτ = 1): E′ = 1 + 9·½ = **5.5 MPa**, E″ = **4.5 MPa**, tan δ = **0.81818**; relative error ≤ 1e-12 | Out-of-band ω refuses with `FS-MAT-VISCO-OUT-OF-BAND`; a surrogate pair violating KK is flagged |
| GF-2a PCM DSC | Synthetic PCM card: c_p = 2 kJ/(kg·K), L = 200 kJ/kg over 26–30 °C, scan 20 → 40 °C: integrated heat = 2·20 + 200 = **240 kJ/kg**, relative error ≤ 1e-9; with the realistic instrument the integral is unchanged and only the peak shifts | A kernel that drops the latent term gives 40 kJ/kg |
| GF-2b Touch test | Semi-infinite contact: T_c = (e₁T₁ + e₂T₂)/(e₁ + e₂); synthetic e₁ = 1000 at 34 °C, e₂ = 3000 at 24 °C (W·s^½·m⁻²·K⁻¹) → **26.5 °C**; the finite-slab transient matches it at early time within 1 % | Swapping e and k gives a different T_c and fails |
| GF-3 Compression set, standard linear solid | Strain hold ε₀ for t_h, then free recovery: CS = E₁/(E∞+E₁)·(1 − e^(−t_h/τ₁))·e^(−t_r/τ_r) with τ_r = τ₁(E∞+E₁)/E∞. For E∞ = E₁, τ₁ = 1 h, t_h = 22 h, t_r = 0.5 h: CS = 0.5·0.7788 = **0.3894** | The same model gives CS → 0 as t_r → ∞, so a "permanent set" claim from it is flagged `mechanism-incomplete` |
| GF-4 Mechanism discrimination | Fox equation: Tg = 272.7 K → 285.7 K when w_plast drops 0.20 → 0.10 (Tg = 300 K / 200 K); planted truths (exudation versus scission) are separated by DMA plus extraction after damp heat, and VOI selects that pair | A VOI that buys only DMA cannot separate them; a recorded likelihood ratio near 1 is the failure signal |
| GF-5 Rubber elasticity (coating window) | Affine network, G = νk_BT: G = 1 MPa at 300 K needs ν = **400.9 mol/m³**; G ≥ 0.3 MPa at 313.15 K needs ν ≥ **115.2 mol/m³** [model: U] | Using the phantom model without declaring it changes ν and must be a declared model-form variant |
| GF-6 Normalization | The tack atom's binding point is identical in MPa and kPa units | Raw unscaled min over mixed atoms changes with units |
| GF-7 Lanes | Exact partial sums α·m/(m+1); scripted adversary as in §6.17 | Constant per-request level |

### 6.16 Bets (each with a falsifier and a milestone)

Milestones are local to this pass: M1 ≈ 3 months, M2 ≈ 6, M3 ≈ 9–12, M4 ≈ 18. B5 maps them to the build order.

| Bet | Claim | Falsifier | Tested at |
|---|---|---|---|
| BET-G1 Protocol realism pays | At least one flagship verdict changes between ideal-instrument and realistic-instrument or rate-explicit protocols (candidates: PCM onset under scan rate; MD rate versus DSC rate for Tg) | No verdict changes on the M2 battery and no rate refusal fires on real traffic | M2 |
| BET-G2 Anchored contrast has skill | Within declared edit classes, the contrast sign accuracy of an L1–L2 rung beats the data-only arm | GATE-CONTRAST-01 fails | M4 |
| BET-G3 VOI purchasing beats the heuristic | Evidence purchase resolves verdicts at ≤ 0.7× the cost of `heuristic_choice` | GATE-VOI-01 fails | M3 |
| BET-G4 Blind virtual confirmation stops chance promotions | The adversary bound holds | GATE-QUAL-CHEM-01 fails | M3 |
| BET-G5 Sealed predictions accumulate | At least one property family (PCM latent heat or Prony G′ of a PU foam) gets ≥ 10 sealed-then-scored predictions, enough to argue L4 for that capability | No measured data arrives (B5's data plan) | M4 |

### 6.17 Gates and kill criteria

| Gate | Claim | Threshold (TARGET) | At |
|---|---|---|---|
| GATE-GYM-01 | Known answer | GF-1, GF-2a, GF-2b, GF-3 within tolerance on C1; extraction rules reproduce every labelled trace | M1 |
| GATE-GYM-02 | Parity | A matdb pack (`hongda-pu65-deng2025-prony-reference`) ingested as a measured record and re-evaluated as a virtual record through `oscillatory_sweep` gives identical observables (consistency, not validation); PO-GYM-05 bit for bit | M1 |
| GATE-GYM-03 | Known answer | Every refusal code fires on its planted input; every detector flags its planted exploit and passes an honest control | M2 |
| GATE-GYM-04 | Accounting | Scorecard columns sum to the battery size on 100 random batteries; a planted out-of-domain run appears in its column; the null arm is present on every scored claim | M2 |
| GATE-GYM-05 | Known answer | GF-4: VOI picks the discriminating pair in ≥ 90 % of 100 seeded planted cases | M3 |
| GATE-VOI-01 | Design comparison | Planted campaigns (synthetic truth, 20 candidates, 4 requirements): VOI purchase resolves all resolvable verdicts at ≤ 0.7× the cost of `heuristic_choice`, ten paired seeds, 95 % paired lower bound > 0 | M3 |
| GATE-QUAL-CHEM-01 | Known answer | 2,000 simulated no-signal campaigns at α = 0.05, each with 500 adaptive retries by a scripted adversary that sees all discovery data: false promotions in ≤ 123 campaigns (robotics' exact-test threshold, GATE-QUAL-01); reused points at a constant level give > 99 % false promotion | M3 |
| GATE-PRED-01 | Known answer | FCHEM-REF-850 fires on a pre-seal ingest; the seal chain replays; a reordered seal is rejected | M3 |
| GATE-CONTRAST-01 | Design comparison | Per property family, ≥ 20 held-out measured pairs inside a declared edit class: sign accuracy ≥ 0.75 and ≥ 0.10 above the data-only arm, 95 % paired lower bound > 0; Kendall τ ≥ 0.5 for any rung used to discard | M4 |

| ✖ Kill gate | Trigger | Fallback named in advance |
|---|---|---|
| KILL-PROTOCOL-REALISM | BET-G1 falsified | Ideal instrument only; protocol identity and extraction rules stay |
| KILL-CONTRAST | GATE-CONTRAST-01 fails after one repair cycle | Contrasts are advisory ordinal only and cannot discard candidates; rungs screen only with a passed rank-agreement record |
| KILL-VOI | GATE-VOI-01 fails | Fixed purchase ladders, pre-declared per requirement in the task file |
| KILL-RLPROC | §6.13 trigger | Annex reduced to the bandit adapter |
| **KILL-GYM (malformed-case fallback)** | By M3, ≥ 90 % of flagship requirement atoms are Indeterminate at every reachable rung **and** VOI recommends only `Test` | The gym becomes a test planner: protocol cards, the null arm, verdicts, `lab.sheet`, the prediction registry. No virtual ranking is offered for those atoms. This is honest and still useful |

### 6.18 OPEN items (each with a fail-closed default)

- **OPEN-GYM-1 Standard texts.** ASTM and ISO texts are copyrighted; whether pinned editions can be licensed is open. *Default:* `standard_ref.relation = InspiredBy`. No card or report says "conformant"; FCHEM-REF-104 enforces this.
- **OPEN-GYM-2 Who holds `qual:admin` and `ingest:admin`.** *Default:* the owner only. Neither verb is exposed over MCP.
- **OPEN-GYM-3 Exposure media** (artificial sebum, hand-cream simulants). *Default:* each medium is a named card with a composition. No claim refers to real skin oil.
- **OPEN-GYM-4 Haptic and perceptual requirements** ("soft-touch feel", "cool to the touch" as perception). *Default:* the physical observables (G′, friction, contact temperature, heat flux) only. No psychophysical claim.
- **OPEN-GYM-5 Edit-class vocabulary for contrasts.** *Default:* B4's representation edit types. No contrast is admitted across edit classes.
- **OPEN-GYM-6 Size of sealed condition grids and reserved variants.** *Default:* 25 % of each requirement box's grid density as sealed interior points, and one reserved model-form variant per law family. No `model-robust` label until one exists.
- **OPEN-GYM-7 Adapter transport.** *Default:* JSON over a local socket, one copy per call, charged to the receipt.
- **OPEN-GYM-8 Grid density versus cost for `forall-cond`.** *Default:* the declared grid, plus sealed points in confirmation. No continuous-box claim without an enclosure (fs-ivl) result.

### 6.19 Upstream asks (FrankenSim is read-only; recorded, not done)

- **UA-1 (fs-vvreg / fs-evidence).** The typed, non-forgeable held-out-evidence binding that `fs-vvreg` names as missing (`fs-vvreg/CONTRACT.md:805-807`). The gym's prediction registry is offered as its first producer: a seal hash, a measured `ObservationDataset` hash, and ledger order.
- **UA-2 (fs-matdb).** A typed `ProtocolId` for `ObservationDataset.method`, replacing free text plus `source_*_known` axes (259 manifests, §3.3). Optionally a `protocol-v1` pack family. *Fallback:* protocol cards live in franken_chemistry and are emitted as matdb-format bundles (the mining precedent).
- **UA-3 (fs-ir).** A domain-extension namespace for verbs and `SigType`s that does not require editing the closed registry. *Fallback:* `fchem-ir` lowers to FrankenScript.
- **UA-4 (fs-evidence).** A `RelativeContrast` or `Ranking` claim class in the E09 taxonomy. *Fallback:* map to `StatisticalObservableWithModelEvidence` with a claim-form tag.
- **UA-5 (fs-material, with B2 and B4).** A glass-transition plateau in `thermovisco`, without which `oscillatory_sweep` T-sweeps through Tg are refused.

## 7. Flagship check

**(a) Cooling viscoelastic foam.** Requirement set and gym support, with today's status from FACTs above:

| Requirement atom | Protocol (kernel) | Decisive property | Published quantitative model? | Gym status at M1 |
|---|---|---|---|---|
| Slow recovery (memory feel) at skin T | DMA sweep, or `load_unload` recovery | G′, tan δ near 1 Hz at ~32–34 °C; Tg near use temperature | Yes, given data: Prony or fractional Zener plus WLF (E019); structure→Tg via group contribution and Fox [U] (B2) | Runs on `hongda-pu65` Prony card; structure→property refused until B2 |
| Firmness | CFD/IFD (`load_unload`) | Modulus–density scaling | Yes: Gibson–Ashby power laws (E039 [U]) | Refused (no cellular-solid law, E037) until a law card exists |
| Compression set ≤ X % | `load_unload` (D395/D3574-style [U]) | Compression set | Partly: physical part via viscoelastic recovery (GF-3); chemical set needs network-scission mechanism cards [U] | Physical-only, flagged `mechanism-incomplete` |
| Cool to the touch | `contact_transient` | Effusivity, latent heat, onset and supercooling | Yes: the contact-temperature formula is exact for semi-infinite bodies; latent heat by mass fraction; supercooling poorly predictable [U] | Runs (PCM enthalpy coordinate, conductivity and heat-capacity scalars) |
| Latent heat retained after N cycles | `thermal_scan` repeated, after exposure | PCM cycling stability | Mechanism-dependent; no general model [U] | Exposure framing only; durability per B4 and MR47 |
| Cell-gas or air exchange | `diffusion_cell` / airflow | Permeability, cell-gas diffusion | Yes: Fickian or Darcy with measured parameters [U] | M3 |

**(b) Non-sticky soft-touch coating.**

| Requirement atom | Protocol | Decisive property | Published quantitative model? | Gym status |
|---|---|---|---|---|
| No tack over 15–40 °C, 0.1–10 Hz | DMA (`oscillatory_sweep`) | G′ ≥ design threshold above Dahlquist (E040 [U]) | Yes: Dahlquist criterion [U]; plateau modulus from crosslink density, G ≈ νk_BT (GF-5) [U] | Protocol and requirement ready; no coating G′ data in matdb (§3.1), so Indeterminate until data or rung |
| Soft feel (Tg window) | DSC or DMA tan δ peak | Tg | Group contribution, Fox, DiBenedetto [U] (B2) | Refused until a Tg rung exists |
| Hydrolysis resistance | Damp-heat exposure → DMA and extraction | Ester versus carbonate versus ether backbone susceptibility (E041 [U]) | Pseudo-first-order and autocatalytic kinetics with measured constants [U]; ranking by mechanism is plausible | Ordinal or mechanism-discrimination claims only |
| No migration film | Exposure → `mass_tracking` | Plasticizer or oligomer migration | Fickian, free-volume diffusion; partition by solubility parameters [U] | M2 |
| Tg drift | Repeated DSC after exposure | Fox drift (GF-4) | Yes [U] | Mechanism fixture GF-4 |

**Malformed falsifier (Q-001).** Every decisive property has at least one published quantitative mechanism model, but most need measured parameters. So **the B3 domain does not fall on the "malformed" side.**

The gym also does not depend on it. If every bottom-up rung added nothing, the protocol layer, verdicts, null arm, VOI and prediction registry would still structure data curation plus FrankenSim continuum solvers (KILL-GYM fallback). The gym is robust to that falsifier; the scale ladder (B2) is not.

The bottom-up upside, as the gym sees it, is concentrated in three places:

- crosslink density → plateau modulus and Tg window (coating);
- mechanism discrimination for tack (exudation versus scission);
- ranking of backbone hydrolysis susceptibility.

All three are contrast or ordinal claims, consistent with H-000.

## 8. Residuals

**What would change my mind.**

- A demonstrated case where RL over a cheap surrogate beats Bayesian optimization plus VOI in requirement verdicts at equal compute, without `surrogate-exploited` flags. That would revive H-B3-B beyond the annex.
- Evidence that protocol identity never prevents a mismatched comparison (§4), which would collapse C to typed method axes.
- A literature result that structure→property contrast error is not smaller than absolute error for polymer Tg or modulus [U], which would weaken E before GATE-CONTRAST-01.
- B1 choosing a single unified `Cx` with fastmcp pinned compatibly, which would allow in-process MCP.
- B4 defining a representation without typed edit classes, which would force contrast domains to be redefined.

**What I could not check.**

- Standard designations and editions (all [U]).
- Literature on Dahlquist, Fox, rubber elasticity, Gibson–Ashby, relative-versus-absolute prediction and MD throughput (all [U]).
- Whether FrankenSim builds in isolation (A1, not run; no build was needed for this pass, so none was run).
- Robotics §35 determinism-class definitions (not read). The C0–C4 classes above are defined here, not copied.
- Mining and accounting MCP details beyond the plan grep.
- The full `fs-thermochem`, `fs-porous` and `fs-tribo` contracts.
- `fs-psycho`'s scope (relevant only if OPEN-GYM-4 is reopened).
